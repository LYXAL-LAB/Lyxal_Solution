//! Mesures et compteurs d'utilisation (PR A6, plan §5.6).
//!
//! * [`ConnectMetrics`] : mesures du nœud, exportées par le document `/metrics` de l'hôte —
//!   appels par connecteur, service, opération, version et classe d'issue, avec leurs durées
//!   (préparation, identifiants, fonctions de requête et de réponse, HTTP) et leurs octets ;
//!   appels refusés avant la préparation (par code) ; renouvellements de jetons ; passes
//!   d'interrogation ; webhooks reçus et refusés ([`WebhookStats`], partagés avec la réception et
//!   la sonde) ; état du cumul en mémoire. Aucune organisation, connexion, personne, adresse ni
//!   valeur : des noms de connecteurs et d'opérations du catalogue, des codes et des nombres.
//! * [`UsageLedger`] : compteurs par organisation **cumulés en mémoire par nœud** (jour UTC,
//!   organisation, connexion, service : appels réussis, refusés, en échec, octets envoyés et
//!   reçus), écrits une fois par minute dans `connect_usage` par [`UsageWorker`]
//!   (`fn::connect_usage_flush`, session système, lots de 500 ; jamais une écriture par appel) ;
//!   à l'arrêt du worker, puis par l'hôte après le drainage des requêtes HTTP, le cumul est
//!   vidé une dernière fois. Chaque lot porte un identifiant tiré par le nœud et gardé, avec son
//!   contenu, jusqu'à la confirmation : après une panne (transport, délai : la base a pu ajouter
//!   le lot sans que la réponse arrive), le lot est renvoyé tel quel à la minute suivante et la
//!   base, qui inscrit l'identifiant dans la même transaction que les ajouts
//!   (`connect_usage_batch`), n'ajoute rien une seconde fois. Un lot refusé pour son contenu est
//!   écarté et compté (jamais réécrit en boucle). Le cumul est borné ([`MAX_LEDGER_ENTRIES`],
//!   lots pas encore confirmés compris) : au-delà, les nouvelles clés sont comptées comme
//!   perdues.

use serde::Serialize;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use lyxal_surreal::{LyxalCallError, LyxalSurrealError};

use crate::client::CallTimings;
use crate::error::ConnectError;
use crate::models::{ConnectUuid, UsageFlushItem, UsageFlushParams};
use crate::store::ConnectStore;
use crate::tokens::{datetime_from_unix, now_unix};
use crate::webhook::{WebhookCounts, WebhookStats};
use crate::MODULE_ID;

/// Intervalle d'écriture du cumul.
pub const FLUSH_EVERY: Duration = Duration::from_secs(60);
/// Cumuls écrits par appel de `fn::connect_usage_flush`.
pub const FLUSH_BATCH: usize = 500;
/// Clés gardées au plus dans le cumul d'un nœud (au-delà : comptées perdues).
pub const MAX_LEDGER_ENTRIES: usize = 100_000;
/// Séries d'appels gardées au plus dans les mesures (au-delà : comptées à part).
pub const MAX_CALL_SERIES: usize = 10_000;
/// Codes distincts gardés au plus pour les refus avant la préparation.
const MAX_UNPREPARED_CODES: usize = 200;
/// Secondes d'un jour.
const DAY: i64 = 86_400;

/// Classe d'issue d'un appel d'opération.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CallOutcome {
    /// Réussi.
    Succeeded,
    /// Refusé par Lyxal avant tout envoi (droits, état, portées, entrées, identifiants,
    /// destination, fonction du connecteur).
    Refused,
    /// Débit dépassé chez le service.
    RateLimited,
    /// Service indisponible (réseau, délai, `5xx`).
    Unavailable,
    /// Identifiants refusés par le service.
    AuthFailed,
    /// Écriture partie sans issue connue.
    OutcomeUnknown,
    /// Autre échec après un envoi (refus du service, réponse hors contrat, arrêt).
    Failed,
}

impl CallOutcome {
    /// Classe d'un échec après la préparation : `sent` vrai si une requête est partie.
    pub(crate) fn of_failure(code: &str, sent: bool, outcome_unknown: bool) -> Self {
        if !sent {
            return Self::Refused;
        }
        if outcome_unknown {
            return Self::OutcomeUnknown;
        }
        match code {
            crate::error::REMOTE_RATE_LIMITED => Self::RateLimited,
            crate::error::REMOTE_UNAVAILABLE => Self::Unavailable,
            crate::error::REMOTE_AUTH_FAILED => Self::AuthFailed,
            crate::error::OUTCOME_UNKNOWN => Self::OutcomeUnknown,
            _ => Self::Failed,
        }
    }

    fn usage(self) -> UsageClass {
        match self {
            Self::Succeeded => UsageClass::Succeeded,
            Self::Refused => UsageClass::Refused,
            _ => UsageClass::Failed,
        }
    }
}

/// Classe d'un appel dans les compteurs par organisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UsageClass {
    Succeeded,
    Refused,
    Failed,
}

/// Noms d'un appel préparé (catalogue seulement : aucune donnée de l'organisation).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct CallLabels {
    pub connector: String,
    pub service: String,
    pub operation: String,
    pub version: String,
}

/// Ce que l'organisation verra d'un appel (clé du cumul).
#[derive(Debug, Clone)]
pub(crate) struct CallOwner<'a> {
    pub tenant: &'a str,
    pub connection: &'a str,
    pub service: Option<&'a str>,
}

/// Octets d'un appel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CallBytes {
    pub sent: u64,
    pub received: u64,
}

#[derive(Debug, Clone, Copy, Default)]
struct SeriesStats {
    calls: u64,
    prepare_ms: u64,
    credentials_ms: u64,
    request_ms: u64,
    response_ms: u64,
    http_ms: u64,
    bytes_sent: u64,
    bytes_received: u64,
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

#[derive(Default)]
struct Calls {
    series: HashMap<(CallLabels, CallOutcome), SeriesStats>,
    dropped: u64,
    unprepared: BTreeMap<String, u64>,
    unprepared_other: u64,
}

#[derive(Default)]
struct Counters {
    refresh_refreshed: AtomicU64,
    refresh_failed: AtomicU64,
    refresh_fenced: AtomicU64,
    refresh_superseded: AtomicU64,
    poll_done: AtomicU64,
    poll_failed: AtomicU64,
    poll_fenced: AtomicU64,
    poll_stopped: AtomicU64,
    poll_emitted: AtomicU64,
    poll_resets: AtomicU64,
}

/// Issue d'un renouvellement de jeton (mesures).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefreshMetric {
    Refreshed,
    Failed,
    Fenced,
    Superseded,
}

/// Issue d'une passe d'interrogation (mesures).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PollMetric {
    Done,
    Failed,
    Fenced,
    Stopped,
}

struct Inner {
    calls: Mutex<Calls>,
    counters: Counters,
    webhooks: Arc<WebhookStats>,
    ledger: UsageLedger,
}

/// Mesures de `lyxal_connect` sur le nœud. Une copie partage les compteurs de l'original.
#[derive(Clone)]
pub struct ConnectMetrics {
    inner: Arc<Inner>,
}

impl std::fmt::Debug for ConnectMetrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectMetrics").finish_non_exhaustive()
    }
}

impl Default for ConnectMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Série d'appels du document `/metrics`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CallSeries {
    /// Connecteur.
    pub connector: String,
    /// Service du paquet.
    pub service: String,
    /// Opération.
    pub operation: String,
    /// Version du connecteur en service.
    pub version: String,
    /// Classe d'issue.
    pub outcome: CallOutcome,
    /// Appels.
    pub calls: u64,
    /// Durée cumulée de la préparation, en millisecondes.
    pub prepare_ms: u64,
    /// Durée cumulée de la lecture des identifiants, en millisecondes.
    pub credentials_ms: u64,
    /// Durée cumulée des fonctions de requête, en millisecondes.
    pub request_ms: u64,
    /// Durée cumulée des fonctions de réponse, en millisecondes.
    pub response_ms: u64,
    /// Durée cumulée des appels HTTP (reprises comprises), en millisecondes.
    pub http_ms: u64,
    /// Octets des corps envoyés.
    pub bytes_sent: u64,
    /// Octets des corps reçus.
    pub bytes_received: u64,
}

/// Renouvellements de jetons du nœud.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct RefreshMetrics {
    /// Renouvelés par ce nœud.
    pub refreshed: u64,
    /// En échec (enregistrés sur la connexion).
    pub failed: u64,
    /// Réservation perdue.
    pub fenced: u64,
    /// Jeton remplacé pendant le renouvellement (valeur plus récente gardée).
    pub superseded: u64,
}

/// Passes d'interrogation du nœud.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct PollMetrics {
    /// Passes enregistrées.
    pub done: u64,
    /// Passes en échec.
    pub failed: u64,
    /// Réservations perdues.
    pub fenced: u64,
    /// Passes interrompues par l'arrêt.
    pub stopped: u64,
    /// Nouveautés signalées.
    pub emitted: u64,
    /// Curseurs refusés, repris neufs.
    pub resets: u64,
}

/// Webhooks reçus par le nœud.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct WebhookMetrics {
    /// Messages vérifiés et rangés.
    pub accepted: u64,
    /// Doublons.
    pub duplicates: u64,
    /// Poignées de main servies.
    pub handshakes: u64,
    /// Refus de signature ou d'horodatage.
    pub rejected: u64,
    /// Corps trop gros.
    pub too_large: u64,
    /// Corps illisibles.
    pub invalid: u64,
    /// Débit dépassé.
    pub rate_limited: u64,
    /// Adresses inconnues.
    pub not_found: u64,
    /// Messages d'application sans connexion routée.
    pub unrouted: u64,
    /// Indisponibilités.
    pub unavailable: u64,
    /// Abonnements supprimés chez le fournisseur.
    pub remote_deleted: u64,
    /// Suppressions chez le fournisseur en échec.
    pub remote_delete_failed: u64,
}

impl From<WebhookCounts> for WebhookMetrics {
    fn from(counts: WebhookCounts) -> Self {
        Self {
            accepted: counts.accepted,
            duplicates: counts.duplicates,
            handshakes: counts.handshakes,
            rejected: counts.rejected,
            too_large: counts.too_large,
            invalid: counts.invalid,
            rate_limited: counts.rate_limited,
            not_found: counts.not_found,
            unrouted: counts.unrouted,
            unavailable: counts.unavailable,
            remote_deleted: counts.remote_deleted,
            remote_delete_failed: counts.remote_delete_failed,
        }
    }
}

/// Cumul en mémoire et ses écritures.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct LedgerMetrics {
    /// Cumuls en attente d'écriture (cumul et lots pas encore confirmés).
    pub pending: u64,
    /// Lots écrits.
    pub batches: u64,
    /// Cumuls ajoutés à leur ligne.
    pub written: u64,
    /// Cumuls écartés par la base (connexion inconnue ou d'une autre organisation).
    pub skipped: u64,
    /// Écritures en panne (lot gardé et renvoyé tel quel).
    pub failures: u64,
    /// Lots tirés du cumul et pas encore confirmés par la base.
    pub unconfirmed_batches: u64,
    /// Lots renvoyés que la base avait déjà ajoutés (réponse perdue) : rien d'ajouté.
    pub replayed: u64,
    /// Cumuls refusés pour leur contenu (écartés, jamais réécrits).
    pub discarded: u64,
    /// Cumuls perdus : cumul plein.
    pub dropped: u64,
}

/// Photo des mesures (document `/metrics` de l'hôte, section `connect`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConnectMetricsSnapshot {
    /// Appels préparés, par connecteur, service, opération, version et classe d'issue.
    pub calls: Vec<CallSeries>,
    /// Appels refusés avant la préparation (ou sans préparation lisible), par code.
    pub calls_unprepared: BTreeMap<String, u64>,
    /// Appels refusés avant la préparation dont le code n'est plus gardé (trop de codes).
    pub calls_unprepared_other: u64,
    /// Appels non comptés par série (trop de séries).
    pub calls_series_dropped: u64,
    /// Renouvellements de jetons.
    pub refreshes: RefreshMetrics,
    /// Passes d'interrogation.
    pub polls: PollMetrics,
    /// Webhooks reçus.
    pub webhooks: WebhookMetrics,
    /// Cumul des compteurs par organisation.
    pub usage: LedgerMetrics,
}

fn add(counter: &AtomicU64, value: u64) {
    counter.fetch_add(value, Ordering::Relaxed);
}

fn read(counter: &AtomicU64) -> u64 {
    counter.load(Ordering::Relaxed)
}

impl ConnectMetrics {
    /// Mesures à zéro, avec leurs compteurs de webhooks et leur cumul.
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                calls: Mutex::new(Calls::default()),
                counters: Counters::default(),
                webhooks: Arc::new(WebhookStats::new()),
                ledger: UsageLedger::new(),
            }),
        }
    }

    /// Compteurs des webhooks reçus (remis à la réception et à la sonde).
    pub fn webhook_stats(&self) -> &Arc<WebhookStats> {
        &self.inner.webhooks
    }

    /// Cumul des compteurs par organisation (écrit par [`UsageWorker`]).
    pub fn ledger(&self) -> &UsageLedger {
        &self.inner.ledger
    }

    /// Un appel préparé terminé : série des mesures et cumul de l'organisation.
    pub(crate) fn call(
        &self,
        owner: &CallOwner<'_>,
        labels: CallLabels,
        outcome: CallOutcome,
        timings: &CallTimings,
        bytes: CallBytes,
    ) {
        {
            let mut calls = self
                .inner
                .calls
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let full = calls.series.len() >= MAX_CALL_SERIES;
            let key = (labels, outcome);
            match calls.series.get_mut(&key) {
                Some(stats) => stats.add(timings, bytes),
                None if full => calls.dropped += 1,
                None => {
                    let mut stats = SeriesStats::default();
                    stats.add(timings, bytes);
                    calls.series.insert(key, stats);
                }
            }
        }
        self.inner.ledger.record(owner, outcome.usage(), bytes);
    }

    /// Un appel refusé avant la préparation : compté par code ; ajouté au cumul de
    /// l'organisation quand la préparation a lu des identifiants valides (`owner`).
    pub(crate) fn unprepared(&self, code: &str, owner: Option<&CallOwner<'_>>) {
        {
            let mut calls = self
                .inner
                .calls
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let full = calls.unprepared.len() >= MAX_UNPREPARED_CODES;
            match calls.unprepared.get_mut(code) {
                Some(count) => *count += 1,
                None if full => calls.unprepared_other += 1,
                None => {
                    calls.unprepared.insert(code.to_string(), 1);
                }
            }
        }
        if let Some(owner) = owner {
            self.inner
                .ledger
                .record(owner, UsageClass::Refused, CallBytes::default());
        }
    }

    /// Un renouvellement de jeton terminé.
    pub(crate) fn refresh(&self, outcome: RefreshMetric) {
        let c = &self.inner.counters;
        add(
            match outcome {
                RefreshMetric::Refreshed => &c.refresh_refreshed,
                RefreshMetric::Failed => &c.refresh_failed,
                RefreshMetric::Fenced => &c.refresh_fenced,
                RefreshMetric::Superseded => &c.refresh_superseded,
            },
            1,
        );
    }

    /// Une passe d'interrogation terminée, ses nouveautés et ses curseurs repris neufs.
    pub(crate) fn poll(&self, outcome: PollMetric, emitted: u64, resets: u64) {
        let c = &self.inner.counters;
        add(
            match outcome {
                PollMetric::Done => &c.poll_done,
                PollMetric::Failed => &c.poll_failed,
                PollMetric::Fenced => &c.poll_fenced,
                PollMetric::Stopped => &c.poll_stopped,
            },
            1,
        );
        add(&c.poll_emitted, emitted);
        add(&c.poll_resets, resets);
    }

    /// Photo des mesures.
    pub fn snapshot(&self) -> ConnectMetricsSnapshot {
        let (mut calls, calls_unprepared, calls_unprepared_other, calls_series_dropped) = {
            let guard = self
                .inner
                .calls
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let series: Vec<CallSeries> = guard
                .series
                .iter()
                .map(|((labels, outcome), stats)| CallSeries {
                    connector: labels.connector.clone(),
                    service: labels.service.clone(),
                    operation: labels.operation.clone(),
                    version: labels.version.clone(),
                    outcome: *outcome,
                    calls: stats.calls,
                    prepare_ms: stats.prepare_ms,
                    credentials_ms: stats.credentials_ms,
                    request_ms: stats.request_ms,
                    response_ms: stats.response_ms,
                    http_ms: stats.http_ms,
                    bytes_sent: stats.bytes_sent,
                    bytes_received: stats.bytes_received,
                })
                .collect();
            (
                series,
                guard.unprepared.clone(),
                guard.unprepared_other,
                guard.dropped,
            )
        };
        calls.sort_by(|a, b| {
            (
                &a.connector,
                &a.service,
                &a.operation,
                &a.version,
                a.outcome,
            )
                .cmp(&(
                    &b.connector,
                    &b.service,
                    &b.operation,
                    &b.version,
                    b.outcome,
                ))
        });
        let c = &self.inner.counters;
        ConnectMetricsSnapshot {
            calls,
            calls_unprepared,
            calls_unprepared_other,
            calls_series_dropped,
            refreshes: RefreshMetrics {
                refreshed: read(&c.refresh_refreshed),
                failed: read(&c.refresh_failed),
                fenced: read(&c.refresh_fenced),
                superseded: read(&c.refresh_superseded),
            },
            polls: PollMetrics {
                done: read(&c.poll_done),
                failed: read(&c.poll_failed),
                fenced: read(&c.poll_fenced),
                stopped: read(&c.poll_stopped),
                emitted: read(&c.poll_emitted),
                resets: read(&c.poll_resets),
            },
            webhooks: self.inner.webhooks.counts().into(),
            usage: self.inner.ledger.metrics(),
        }
    }
}

impl SeriesStats {
    fn add(&mut self, timings: &CallTimings, bytes: CallBytes) {
        self.calls += 1;
        self.prepare_ms += millis(timings.prepare);
        self.credentials_ms += millis(timings.credentials);
        self.request_ms += millis(timings.request_functions);
        self.response_ms += millis(timings.response_functions);
        self.http_ms += millis(timings.http);
        self.bytes_sent += bytes.sent;
        self.bytes_received += bytes.received;
    }
}

/// Clé du cumul : jour (secondes Unix de minuit UTC), organisation, connexion, service.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct UsageKey {
    day: i64,
    tenant: String,
    connection: String,
    service: Option<String>,
}

/// Cumul d'une clé.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct UsageCounts {
    succeeded: u64,
    refused: u64,
    failed: u64,
    bytes_sent: u64,
    bytes_received: u64,
}

impl UsageCounts {
    fn merge(&mut self, other: UsageCounts) {
        self.succeeded += other.succeeded;
        self.refused += other.refused;
        self.failed += other.failed;
        self.bytes_sent += other.bytes_sent;
        self.bytes_received += other.bytes_received;
    }
}

/// Lot tiré du cumul et pas encore confirmé par la base : son identifiant et son contenu ne
/// changent plus, il est renvoyé tel quel jusqu'à la confirmation (écriture rejouable).
#[derive(Debug, Clone)]
struct Batch {
    id: ConnectUuid,
    items: Vec<UsageFlushItem>,
}

#[derive(Default)]
struct Ledger {
    entries: HashMap<UsageKey, UsageCounts>,
    unconfirmed: VecDeque<Batch>,
    unconfirmed_items: usize,
    stats: LedgerMetrics,
}

impl Ledger {
    fn merge(&mut self, key: UsageKey, counts: UsageCounts) {
        let full = self.entries.len() + self.unconfirmed_items >= MAX_LEDGER_ENTRIES;
        match self.entries.get_mut(&key) {
            Some(existing) => existing.merge(counts),
            None if full => self.stats.dropped += 1,
            None => {
                self.entries.insert(key, counts);
            }
        }
    }

    /// Cumul découpé en lots de [`FLUSH_BATCH`], chacun avec un identifiant neuf, placés après
    /// les lots pas encore confirmés.
    fn seal(&mut self) {
        let entries: Vec<(UsageKey, UsageCounts)> = self.entries.drain().collect();
        for chunk in entries.chunks(FLUSH_BATCH) {
            let items: Vec<UsageFlushItem> = chunk
                .iter()
                .filter_map(|(key, counts)| {
                    Some(UsageFlushItem {
                        tenant: key.tenant.clone(),
                        connection: key.connection.clone(),
                        service: key.service.clone(),
                        day: datetime_from_unix(key.day)?,
                        succeeded: signed(counts.succeeded),
                        refused: signed(counts.refused),
                        failed: signed(counts.failed),
                        bytes_sent: signed(counts.bytes_sent),
                        bytes_received: signed(counts.bytes_received),
                    })
                })
                .collect();
            if items.is_empty() {
                continue;
            }
            self.unconfirmed_items += items.len();
            self.unconfirmed.push_back(Batch {
                id: ConnectUuid::new_v7(),
                items,
            });
        }
    }

    /// Premier lot confirmé (écrit, déjà écrit ou écarté) : retiré.
    fn confirm(&mut self) {
        if let Some(batch) = self.unconfirmed.pop_front() {
            self.unconfirmed_items -= batch.items.len();
        }
    }

    fn add(&mut self, report: &FlushReport) {
        self.stats.batches += report.batches;
        self.stats.written += report.written;
        self.stats.skipped += report.skipped;
        self.stats.discarded += report.discarded;
        self.stats.replayed += report.replayed;
    }
}

/// Cumul des compteurs par organisation du nœud. Une copie partage le cumul de l'original.
#[derive(Clone, Default)]
pub struct UsageLedger {
    inner: Arc<Mutex<Ledger>>,
    /// Une écriture à la fois (worker, dernière écriture de l'hôte) : un lot n'est jamais envoyé
    /// deux fois en même temps.
    flushing: Arc<tokio::sync::Mutex<()>>,
}

impl std::fmt::Debug for UsageLedger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UsageLedger")
            .field("pending", &self.metrics().pending)
            .finish()
    }
}

/// Bilan d'une écriture du cumul.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlushReport {
    /// Lots écrits.
    pub batches: u64,
    /// Cumuls ajoutés à leur ligne.
    pub written: u64,
    /// Cumuls écartés par la base.
    pub skipped: u64,
    /// Cumuls refusés pour leur contenu.
    pub discarded: u64,
    /// Lots déjà ajoutés par un envoi précédent dont la réponse s'était perdue (rien d'ajouté).
    pub replayed: u64,
}

fn signed(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn unsigned(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

impl UsageLedger {
    /// Cumul vide.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Ledger> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn record(&self, owner: &CallOwner<'_>, class: UsageClass, bytes: CallBytes) {
        let now = now_unix();
        let key = UsageKey {
            day: now - now.rem_euclid(DAY),
            tenant: owner.tenant.to_string(),
            connection: owner.connection.to_string(),
            service: owner.service.map(str::to_string),
        };
        let counts = UsageCounts {
            succeeded: u64::from(class == UsageClass::Succeeded),
            refused: u64::from(class == UsageClass::Refused),
            failed: u64::from(class == UsageClass::Failed),
            bytes_sent: bytes.sent,
            bytes_received: bytes.received,
        };
        self.lock().merge(key, counts);
    }
    /// Cumuls en attente d'écriture (clés du cumul et cumuls des lots pas encore confirmés).
    pub fn pending(&self) -> usize {
        let ledger = self.lock();
        ledger.entries.len() + ledger.unconfirmed_items
    }

    /// Mesures du cumul.
    pub fn metrics(&self) -> LedgerMetrics {
        let ledger = self.lock();
        LedgerMetrics {
            pending: (ledger.entries.len() + ledger.unconfirmed_items) as u64,
            unconfirmed_batches: ledger.unconfirmed.len() as u64,
            ..ledger.stats
        }
    }

    /// Écrit tout le cumul par lots de [`FLUSH_BATCH`] (`fn::connect_usage_flush`, session
    /// système `store`) : d'abord les lots pas encore confirmés, renvoyés avec le même
    /// identifiant (la base reconnaît un lot déjà ajouté et n'ajoute rien), puis le cumul
    /// découpé en lots neufs. Un lot refusé pour son contenu est écarté et compté ; une panne
    /// (transport, délai : issue inconnue) garde le lot en cours et les suivants, tels quels,
    /// et rend l'erreur.
    pub async fn flush(&self, store: &ConnectStore) -> Result<FlushReport, ConnectError> {
        let _turn = self.flushing.lock().await;
        self.lock().seal();
        let mut report = FlushReport::default();
        loop {
            let Some(batch) = self.lock().unconfirmed.front().cloned() else {
                break;
            };
            let size = batch.items.len() as u64;
            match store
                .usage_flush(UsageFlushParams {
                    batch: batch.id,
                    items: batch.items,
                    language: None,
                })
                .await
            {
                Ok(flushed) if flushed.replayed => report.replayed += 1,
                Ok(flushed) => {
                    report.batches += 1;
                    report.written += unsigned(flushed.written);
                    report.skipped += unsigned(flushed.skipped);
                }
                // Refus pour le contenu du lot (paramètres, droits, écriture) : réécrit, il
                // serait refusé de nouveau ; écarté et compté
                Err(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                    tracing::warn!(code = %business.code, items = size, "compteurs d'utilisation refusés : lot écarté");
                    report.discarded += size;
                }
                Err(error) => {
                    let mut ledger = self.lock();
                    ledger.stats.failures += 1;
                    ledger.add(&report);
                    return Err(error.into());
                }
            }
            self.lock().confirm();
        }
        self.lock().add(&report);
        Ok(report)
    }
}

/// Worker `lyxal_connect:connect.usage_flush` : un par nœud, criticité `Optional` (des
/// compteurs en retard ne coupent aucun appel). Écrit le cumul du nœud toutes les
/// [`FLUSH_EVERY`] ; à l'arrêt, l'écrit une dernière fois.
pub struct UsageWorker {
    descriptor: WorkerDescriptor,
    store: ConnectStore,
    ledger: UsageLedger,
    every: Duration,
}

impl UsageWorker {
    /// Worker sur la session système de l'hôte et le cumul des mesures du nœud.
    pub fn new(store: ConnectStore, metrics: &ConnectMetrics) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "connect.usage_flush";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description(
                "Écriture des compteurs d'utilisation des connecteurs cumulés par le nœud",
            )
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(Duration::from_secs(15));
        Ok(Self {
            descriptor,
            store,
            ledger: metrics.ledger().clone(),
            every: FLUSH_EVERY,
        })
    }

    /// Intervalle d'écriture (essais).
    pub fn with_interval(mut self, every: Duration) -> Self {
        self.every = every;
        self
    }

    async fn flush(&self) {
        if self.ledger.pending() == 0 {
            return;
        }
        if let Err(error) = self.ledger.flush(&self.store).await {
            tracing::warn!(code = %error.code(), "compteurs d'utilisation non écrits : repris à la minute suivante");
        }
    }
}

#[async_trait]
impl LyxalWorker for UsageWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        while !ctx.is_cancelled() {
            tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                () = tokio::time::sleep(self.every) => self.flush().await,
            }
        }
        // Arrêt propre : dernier cumul écrit
        self.flush().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(operation: &str) -> CallLabels {
        CallLabels {
            connector: "test_echo".into(),
            service: "echo".into(),
            operation: operation.into(),
            version: "0.1.0".into(),
        }
    }

    #[test]
    fn calls_are_grouped_by_series_and_ledger_key() {
        let metrics = ConnectMetrics::new();
        let owner = CallOwner {
            tenant: "auth_organization:alpha",
            connection: "connect_connection:c1",
            service: Some("echo"),
        };
        let timings = CallTimings {
            prepare: Duration::from_millis(3),
            http: Duration::from_millis(10),
            ..CallTimings::default()
        };
        let bytes = CallBytes {
            sent: 12,
            received: 30,
        };
        metrics.call(
            &owner,
            labels("echo"),
            CallOutcome::Succeeded,
            &timings,
            bytes,
        );
        metrics.call(
            &owner,
            labels("echo"),
            CallOutcome::Succeeded,
            &timings,
            bytes,
        );
        metrics.call(
            &owner,
            labels("echo"),
            CallOutcome::Unavailable,
            &timings,
            bytes,
        );
        metrics.unprepared("CONNECT_PERMISSION_DENIED", Some(&owner));
        metrics.unprepared("CONNECT_INVALID_PARAMETERS", None);
        metrics.refresh(RefreshMetric::Refreshed);
        metrics.poll(PollMetric::Done, 3, 1);
        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.calls.len(), 2);
        let ok = &snapshot.calls[0];
        assert_eq!((ok.outcome, ok.calls), (CallOutcome::Succeeded, 2));
        assert_eq!((ok.prepare_ms, ok.http_ms), (6, 20));
        assert_eq!((ok.bytes_sent, ok.bytes_received), (24, 60));
        assert_eq!(snapshot.calls[1].outcome, CallOutcome::Unavailable);
        assert_eq!(snapshot.calls_unprepared.len(), 2);
        assert_eq!(snapshot.refreshes.refreshed, 1);
        assert_eq!((snapshot.polls.done, snapshot.polls.emitted), (1, 3));
        // Une clé pour l'appel préparé (service echo), une pour le refus avant la préparation
        assert_eq!(snapshot.usage.pending, 1);
        let ledger = metrics.ledger().lock();
        let counts = ledger.entries.values().next().copied().unwrap_or_default();
        assert_eq!((counts.succeeded, counts.refused, counts.failed), (2, 1, 1));
        assert_eq!((counts.bytes_sent, counts.bytes_received), (36, 90));
    }

    #[test]
    fn failures_are_classified() {
        assert_eq!(
            CallOutcome::of_failure("CONNECT_REMOTE_UNAVAILABLE", false, false),
            CallOutcome::Refused
        );
        assert_eq!(
            CallOutcome::of_failure("CONNECT_REMOTE_RATE_LIMITED", true, false),
            CallOutcome::RateLimited
        );
        assert_eq!(
            CallOutcome::of_failure("CONNECT_REMOTE_UNAVAILABLE", true, true),
            CallOutcome::OutcomeUnknown
        );
        assert_eq!(
            CallOutcome::of_failure("CONNECT_REMOTE_REFUSED", true, false),
            CallOutcome::Failed
        );
        assert_eq!(CallOutcome::Failed.usage(), UsageClass::Failed);
    }

    #[test]
    fn ledger_is_bounded() {
        let ledger = UsageLedger::new();
        {
            let mut inner = ledger.lock();
            for n in 0..MAX_LEDGER_ENTRIES {
                inner.entries.insert(
                    UsageKey {
                        day: 0,
                        tenant: "auth_organization:a".into(),
                        connection: format!("connect_connection:c{n}"),
                        service: None,
                    },
                    UsageCounts::default(),
                );
            }
        }
        let owner = CallOwner {
            tenant: "auth_organization:a",
            connection: "connect_connection:nouvelle",
            service: None,
        };
        ledger.record(&owner, UsageClass::Refused, CallBytes::default());
        let metrics = ledger.metrics();
        assert_eq!(metrics.pending, MAX_LEDGER_ENTRIES as u64);
        assert_eq!(metrics.dropped, 1);
    }

    #[test]
    fn unconfirmed_batches_keep_their_id_and_content() {
        let ledger = UsageLedger::new();
        let owner = CallOwner {
            tenant: "auth_organization:a",
            connection: "connect_connection:c1",
            service: Some("echo"),
        };
        ledger.record(&owner, UsageClass::Succeeded, CallBytes::default());
        ledger.lock().seal();
        let first = ledger.lock().unconfirmed.front().cloned().expect("lot");
        assert_eq!(first.items.len(), 1);
        assert_eq!(first.items[0].succeeded, 1);

        // Nouveaux appels pendant que le lot attend sa confirmation : cumul à part, lot inchangé
        ledger.record(&owner, UsageClass::Succeeded, CallBytes::default());
        ledger.lock().seal();
        {
            let inner = ledger.lock();
            assert_eq!(inner.unconfirmed.len(), 2);
            assert_eq!(inner.unconfirmed[0].id, first.id);
            assert_eq!(inner.unconfirmed[0].items[0].succeeded, 1);
            assert_ne!(inner.unconfirmed[1].id, first.id);
        }
        assert_eq!(ledger.pending(), 2);
        assert_eq!(ledger.metrics().unconfirmed_batches, 2);

        // Confirmation : le premier lot sort de la file
        ledger.lock().confirm();
        assert_eq!(ledger.pending(), 1);
        assert_ne!(ledger.lock().unconfirmed[0].id, first.id);

        // Les lots pas encore confirmés comptent dans la borne du cumul
        {
            let mut inner = ledger.lock();
            inner.unconfirmed_items = MAX_LEDGER_ENTRIES;
        }
        let other = CallOwner {
            connection: "connect_connection:c2",
            ..owner
        };
        ledger.record(&other, UsageClass::Refused, CallBytes::default());
        assert_eq!(ledger.metrics().dropped, 1);
    }
}
