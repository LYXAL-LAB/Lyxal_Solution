// SPDX-License-Identifier: AGPL-3.0-only

//! Module `lyxal_mail` pour `lyxal_runtime` et sonde de santé du courrier.

use async_trait::async_trait;
use lyxal_runtime::descriptor::{ModuleDescriptor, ModuleDescriptorBuilder};
use lyxal_runtime::health::{HealthCheckResult, ModuleHealthCheck};
use lyxal_runtime::presence::{PresenceConfig, PresenceStore};
use lyxal_runtime::types::ModuleId;
use lyxal_runtime::{LyxalModule, ModuleContext, RuntimeError};
use lyxal_storage::{ContentScanner, StorageService};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::changes::ChangeHub;
use crate::dns::{DnssecState, MailResolver};
use crate::models::{
    DkimPendingParams, MailDatetime, QueueStatsParams, SettingsGetParams, SpamTrainingBacklogParams,
};
use crate::outbound::OutboundMetrics;
use crate::report::ReportLedger;
use crate::smtp::SmtpMetrics;
use crate::store::MailStore;
use crate::tls_policy::StsCoverage;
use crate::MODULE_ID;

/// Module `lyxal_mail` : ses ressources SurrealQL sont installées par le runtime depuis le
/// manifeste ; ses services (dépôt, lecture, maintenance), ses écoutes et sa sonde sont
/// enregistrés par l'hôte `lyxal-groupware`, qui fait exécuter la maintenance par
/// `lyxal_scheduler`.
pub struct MailModule {
    descriptor: ModuleDescriptor,
}

impl Default for MailModule {
    fn default() -> Self {
        Self::new()
    }
}

impl MailModule {
    /// Descripteur conforme au manifeste.
    pub fn new() -> Self {
        let descriptor = ModuleDescriptorBuilder::new(ModuleId::new(MODULE_ID), "0.1.0")
            .name("Lyxal Mail")
            .description(
                "Serveur de courrier de Lyxal OS : domaines, comptes, adresses, dossiers, messages et quotas ; écoutes supervisées par l'hôte lyxal-groupware",
            )
            .capability("database")
            .capability("events")
            .capability("mail")
            .dependency(ModuleId::new("lyxal_core"))
            .dependency(ModuleId::new("lyxal_error"))
            .dependency(ModuleId::new("lyxal_event"))
            .dependency(ModuleId::new("lyxal_auth"))
            .dependency(ModuleId::new("lyxal_secrets"))
            .dependency(ModuleId::new("lyxal_storage"))
            .dependency(ModuleId::new("lyxal_infra"))
            .build();
        Self { descriptor }
    }
}

#[async_trait]
impl LyxalModule for MailModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    async fn install(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn start(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn stop(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }
}

/// Absence tolérée des nœuds d'un hôte requis avant que la sonde du courrier ne passe à
/// « dégradé » : 10 minutes.
pub const REQUIRED_HOST_ABSENCE_LIMIT: Duration = Duration::from_secs(600);

/// Hôte dont des nœuds doivent tourner sur la même base que le courrier : `lyxal_server`, qui
/// exécute `storage.cleanup` (octets des messages effacés retirés des supports) et
/// `secrets.maintenance` (clés des fichiers rescellées après une rotation). La présence est lue
/// dans `runtime_node` (`fn::runtime_node_list`, nœud vivant : battement de moins de 30 s).
///
/// L'absence est comptée par ce nœud depuis le dernier nœud vivant de l'hôte qu'il a vu, ou
/// depuis la création de la sonde s'il n'en a vu aucun.
pub struct RequiredHost {
    presence: PresenceStore,
    host: String,
    absence_limit: Duration,
    last_alive: Mutex<Instant>,
}

impl RequiredHost {
    /// Hôte `host` (rôle d'un binaire, par exemple `lyxal_server`), lu par `presence` (session
    /// système), toléré absent [`REQUIRED_HOST_ABSENCE_LIMIT`].
    pub fn new(presence: PresenceStore, host: impl Into<String>) -> Self {
        Self {
            presence,
            host: host.into(),
            absence_limit: REQUIRED_HOST_ABSENCE_LIMIT,
            last_alive: Mutex::new(Instant::now()),
        }
    }

    /// Absence tolérée (essais).
    pub fn with_absence_limit(mut self, limit: Duration) -> Self {
        self.absence_limit = limit;
        self
    }

    /// Durée de l'absence si elle dépasse la limite ; `None` si un nœud vivant de l'hôte est
    /// listé, ou si l'absence est encore tolérée.
    async fn absence(&self) -> Result<Option<Duration>, RuntimeError> {
        let nodes = self
            .presence
            .list_nodes(PresenceConfig::default().alive_within)
            .await?;
        let alive = nodes
            .iter()
            .any(|node| node.host == self.host && node.alive == Some(true));
        let mut last_alive = self
            .last_alive
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if alive {
            *last_alive = Instant::now();
            return Ok(None);
        }
        let absent = last_alive.elapsed();
        Ok((absent > self.absence_limit).then_some(absent))
    }
}

/// Sonde du courrier : base joignable (réglages lus par la session système), support de
/// stockage configuré et service de clés des fichiers présent (sans eux, aucun message n'est
/// déposé ni lu : « dégradé »), et, si un hôte requis est déclaré ([`RequiredHost`]), un de ses
/// nœuds vivant depuis moins de 10 minutes (sinon « dégradé » : octets des messages effacés et
/// rescellement des clés en attente). L'écriture effective sur chaque support est vérifiée par
/// la sonde de `lyxal_storage`.
pub struct MailHealthCheck {
    module_id: ModuleId,
    store: MailStore,
    storage: StorageService,
    required_host: Option<RequiredHost>,
    scanner: Option<Arc<dyn ContentScanner>>,
    dns: Option<DnsProbe>,
    outbound: Option<OutboundProbe>,
    forwards: ForwardLimitProbe,
    changes: Option<ChangeHub>,
    ledger: Option<ReportLedger>,
    sts_coverage: Option<StsCoverage>,
    dnssec: Option<Arc<dyn MailResolver>>,
    spam: Option<crate::spam::SpamEngine>,
    push: Option<crate::push::PushService>,
}

/// Retard de la plus ancienne échéance de la file d'envoi au-delà duquel la sonde passe à
/// « dégradé » (file bloquée ou trop lente, plan du lot 6 §16.3).
pub const QUEUE_LATE_AFTER: Duration = Duration::from_secs(15 * 60);
/// Âge d'une clé DKIM en attente de publication au-delà duquel la sonde passe à « dégradé ».
pub const DKIM_PENDING_AFTER: Duration = Duration::from_secs(24 * 3_600);
/// Durée pendant laquelle un contenu illisible garde la sonde à « dégradé ».
pub const UNREADABLE_DEGRADED_FOR: Duration = Duration::from_secs(3_600);

/// Partie « envoi » de la sonde : file en retard, clé DKIM non publiée, contenu illisible.
struct OutboundProbe {
    metrics: Arc<OutboundMetrics>,
    unreadable: Mutex<(u64, Option<Instant>)>,
}

impl OutboundProbe {
    /// Vrai si un contenu illisible a été vu depuis moins de [`UNREADABLE_DEGRADED_FOR`].
    fn unreadable_recently(&self) -> bool {
        let count = self.metrics.unreadable();
        let mut state = self
            .unreadable
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if count > state.0 {
            *state = (count, Some(Instant::now()));
        }
        state
            .1
            .is_some_and(|seen| seen.elapsed() < UNREADABLE_DEGRADED_FOR)
    }
}

/// Durée pendant laquelle un transfert non fait (limite des transferts atteinte) garde la sonde à
/// « dégradé ».
pub const FORWARD_LIMITED_DEGRADED_FOR: Duration = Duration::from_secs(3_600);

/// Partie « transferts » de la sonde : transferts vers l'extérieur non faits faute de place dans
/// la limite de l'organisation (`forward_messages_per_day`, plan du lot 6 §13), à la réception du
/// port 25 comme sur la route locale du worker d'envoi.
#[derive(Default)]
struct ForwardLimitProbe {
    smtp: Option<Arc<SmtpMetrics>>,
    outbound: Option<Arc<OutboundMetrics>>,
    limited: Mutex<(u64, Option<Instant>)>,
}

impl ForwardLimitProbe {
    /// Vrai si un transfert a été refusé par la limite depuis moins de
    /// [`FORWARD_LIMITED_DEGRADED_FOR`].
    fn limited_recently(&self) -> bool {
        let count = self.smtp.as_ref().map_or(0, |m| m.forwards_limited())
            + self.outbound.as_ref().map_or(0, |m| m.forwards_limited());
        let mut state = self.limited.lock().unwrap_or_else(PoisonError::into_inner);
        if count > state.0 {
            *state = (count, Some(Instant::now()));
        }
        state
            .1
            .is_some_and(|seen| seen.elapsed() < FORWARD_LIMITED_DEGRADED_FOR)
    }
}

/// Questions aux listes DNS en cinq minutes en deçà desquelles la sonde ne juge pas leur taux
/// d'échec (anti-spam, lot 11).
pub const SPAM_DNSBL_MIN_ASKED: u64 = 10;

/// Attente au plus d'un échantillon anti-spam à apprendre avant « dégradé », en secondes (sous-lot
/// 11d).
const SPAM_BACKLOG_ALERT_SECONDS: i64 = 3_600;

/// Intervalle entre deux requêtes DNS de la sonde (nom témoin de l'installation).
pub const DNS_PROBE_INTERVAL: Duration = Duration::from_secs(60);

/// Requête DNS témoin de la sonde : le nom de l'hôte (`smtp.hostname`), interrogé une fois par
/// minute au plus ; une absence (`NXDOMAIN`, aucun enregistrement) est une réponse, seule une
/// panne fait passer la sonde à « dégradé ».
struct DnsProbe {
    resolver: Arc<dyn MailResolver>,
    name: String,
    last: Mutex<Option<(Instant, bool)>>,
}

impl DnsProbe {
    async fn answers(&self) -> bool {
        let cached = *self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, answers)) = cached {
            if at.elapsed() < DNS_PROBE_INTERVAL {
                return answers;
            }
        }
        let answers = match self.resolver.ipv4(&self.name).await {
            Ok(_) => true,
            Err(error) => !error.is_temporary(),
        };
        *self.last.lock().unwrap_or_else(PoisonError::into_inner) = Some((Instant::now(), answers));
        answers
    }
}

impl MailHealthCheck {
    /// Sonde sur la session système de l'hôte (`store`) et le stockage des messages.
    pub fn new(store: MailStore, storage: StorageService) -> Self {
        Self {
            module_id: ModuleId::new(MODULE_ID),
            store,
            storage,
            required_host: None,
            scanner: None,
            dns: None,
            outbound: None,
            forwards: ForwardLimitProbe::default(),
            changes: None,
            ledger: None,
            sts_coverage: None,
            dnssec: None,
            spam: None,
            push: None,
        }
    }

    /// Registre des rapports TLS à émettre du nœud (sous-lot 7b) : « dégradé » si des connexions
    /// n'ont pas pu être comptées dans l'heure (registre plein) ou si son écriture échoue depuis
    /// plus de 5 minutes.
    pub fn with_report_ledger(mut self, ledger: ReportLedger) -> Self {
        self.ledger = Some(ledger);
        self
    }

    /// Couverture des noms `mta-sts.<domaine>` par les certificats de l'hôte (sous-lot 7b) :
    /// « dégradé » si un domaine en MTA-STS `testing` ou `enforce` n'en a pas (rien n'est publié
    /// pour lui), d'après le dernier passage complet de la publication DNS.
    pub fn with_sts_coverage(mut self, coverage: StsCoverage) -> Self {
        self.sts_coverage = Some(coverage);
        self
    }

    /// Résolveur du nœud qui valide DNSSEC (`[dns] dnssec = "trust_ad"`, sous-lot 7e) :
    /// « dégradé » quand la dernière sonde n'a pas vu de réponse validée (DANE suspendu jusqu'au
    /// retour d'une réponse validée).
    pub fn with_dnssec(mut self, resolver: Arc<dyn MailResolver>) -> Self {
        self.dnssec = Some(resolver);
        self
    }

    /// Anti-spam du nœud (lot 11, sous-lot 11c) : « dégradé » si plus de la moitié des
    /// questions posées aux listes DNS dans les cinq dernières minutes ([`SPAM_DNSBL_MIN_ASKED`]
    /// au moins) sont restées sans réponse utilisable (délai, panne du résolveur, réponse hors
    /// de `127.0.0.0/8` : refus de l'opérateur ou zone détournée). Les messages restent remis,
    /// sans les étiquettes de ces listes. « Dégradé » aussi, quand le nœud apprend (sous-lot
    /// 11d), si un échantillon attend d'être appris depuis plus d'une heure, ou si le
    /// réentraînement a échoué trois fois de suite.
    pub fn with_spam(mut self, engine: crate::spam::SpamEngine) -> Self {
        self.spam = Some(engine);
        self
    }

    /// Réception du port 25 du nœud (lot 6) : « dégradé » si un transfert d'alias vers
    /// l'extérieur n'a pas été fait dans l'heure, la limite des transferts de son organisation
    /// étant atteinte (message remis aux comptes de l'alias seulement).
    pub fn with_reception(mut self, metrics: Arc<SmtpMetrics>) -> Self {
        self.forwards.smtp = Some(metrics);
        self
    }

    /// Envoi du nœud (lot 6) : « dégradé » si l'échéance la plus ancienne de la file a plus de
    /// 15 minutes de retard, si une clé DKIM attend sa publication depuis plus de 24 heures, ou
    /// si un contenu d'envoi a été illisible dans l'heure ; aussi si un transfert d'alias de la
    /// route locale n'a pas été fait dans l'heure (limite des transferts de l'organisation).
    pub fn with_outbound(mut self, metrics: Arc<OutboundMetrics>) -> Self {
        self.forwards.outbound = Some(metrics.clone());
        self.outbound = Some(OutboundProbe {
            metrics,
            unreadable: Mutex::new((0, None)),
        });
        self
    }

    /// Changements des comptes pour IMAP et JMAP : « dégradé » si une des requêtes `LIVE` est
    /// inactive depuis plus d'une minute (relectures toutes les 30 s).
    pub fn with_changes(mut self, hub: ChangeHub) -> Self {
        self.changes = Some(hub);
        self
    }

    /// Notifications JMAP application fermée : « dégradé » sans clé VAPID lisible, ou quand un
    /// service push refuse ou ne répond plus à personne (envois suspendus, aucun abonnement
    /// effacé).
    pub fn with_push(mut self, push: crate::push::PushService) -> Self {
        self.push = Some(push);
        self
    }

    /// Hôte dont un nœud doit tourner sur la même base (`lyxal_server`).
    pub fn with_required_host(mut self, host: RequiredHost) -> Self {
        self.required_host = Some(host);
        self
    }

    /// Antivirus de la chaîne de remise : injoignable, la sonde passe à « dégradé » (les
    /// messages sont refusés temporairement).
    pub fn with_scanner(mut self, scanner: Arc<dyn ContentScanner>) -> Self {
        self.scanner = Some(scanner);
        self
    }

    /// Résolveur DNS de la réception : une panne sur le nom témoin `name` (nom de l'hôte) fait
    /// passer la sonde à « dégradé ».
    pub fn with_dns_probe(mut self, resolver: Arc<dyn MailResolver>, name: String) -> Self {
        self.dns = Some(DnsProbe {
            resolver,
            name,
            last: Mutex::new(None),
        });
        self
    }
}

impl MailHealthCheck {
    async fn outbound_problem(&self, outbound: &OutboundProbe) -> Option<String> {
        let now = MailDatetime::now();
        let age = |at: &MailDatetime| {
            u64::try_from(now.timestamp().saturating_sub(at.timestamp())).unwrap_or(0)
        };
        match self.store.queue_stats(QueueStatsParams {}).await {
            Ok(stats) => {
                if let Some(oldest) = &stats.oldest_due_at {
                    if age(oldest) > QUEUE_LATE_AFTER.as_secs() {
                        return Some(format!(
                            "file d'envoi en retard : {} destinataires échus, plus ancienne échéance passée depuis {} s",
                            stats.due,
                            age(oldest)
                        ));
                    }
                }
            }
            Err(error) => return Some(format!("file d'envoi illisible : {error}")),
        }
        match self
            .store
            .dkim_pending(DkimPendingParams { limit: Some(100) })
            .await
        {
            Ok(pending) => {
                if let Some(late) = pending
                    .pending
                    .iter()
                    .find(|key| age(&key.created_at) > DKIM_PENDING_AFTER.as_secs())
                {
                    return Some(format!(
                        "domaine sans clé DKIM active depuis plus de 24 h : enregistrement {}._domainkey à publier (fn::mail_dkim_key_list), messages envoyés non signés",
                        late.selector
                    ));
                }
            }
            Err(error) => return Some(format!("clés DKIM illisibles : {error}")),
        }
        if outbound.metrics.waiting() > 0 {
            return Some(
                "résultats d'envoi gardés en mémoire : la base ne les prend pas".to_string(),
            );
        }
        if outbound.metrics.aside() > 0 {
            return Some(
                "résultats d'envoi refusés par la base et mis de côté : à corriger avant d'arrêter le nœud (code au journal)"
                    .to_string(),
            );
        }
        if outbound.unreadable_recently() {
            return Some(
                "contenu d'un envoi illisible dans l'heure (fichier altéré ou stockage indisponible)"
                    .to_string(),
            );
        }
        None
    }
}

#[async_trait]
impl ModuleHealthCheck for MailHealthCheck {
    fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    async fn check(&self, _ctx: &ModuleContext) -> Result<HealthCheckResult, RuntimeError> {
        let started = Instant::now();
        let elapsed = || u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        if let Err(error) = self.store.settings_get(SettingsGetParams::default()).await {
            return Ok(HealthCheckResult::unhealthy(
                self.module_id.clone(),
                Some(elapsed()),
                Some(format!("réglages du courrier illisibles : {error}")),
            ));
        }
        if !self.storage.is_configured() {
            return Ok(HealthCheckResult::degraded(
                self.module_id.clone(),
                elapsed(),
                Some(
                    "MAIL_CONTENT_UNAVAILABLE : aucun support de stockage, aucun message n'est déposé ni lu"
                        .to_string(),
                ),
            ));
        }
        if !self.storage.encryption_available() {
            return Ok(HealthCheckResult::degraded(
                self.module_id.clone(),
                elapsed(),
                Some(
                    "MAIL_CONTENT_UNAVAILABLE : clé maîtresse du coffre-fort absente, aucun message n'est déposé ni lu"
                        .to_string(),
                ),
            ));
        }
        if let Some(scanner) = &self.scanner {
            if let Err(error) = scanner.ping().await {
                return Ok(HealthCheckResult::degraded(
                    self.module_id.clone(),
                    elapsed(),
                    Some(format!(
                        "MAIL_SCANNER_UNAVAILABLE : antivirus injoignable, messages reçus refusés temporairement ({})",
                        error.code()
                    )),
                ));
            }
        }
        if let Some(dns) = &self.dns {
            if !dns.answers().await {
                return Ok(HealthCheckResult::degraded(
                    self.module_id.clone(),
                    elapsed(),
                    Some(format!(
                        "DNS en panne sur le nom témoin {} : contrôles SPF, DKIM et DMARC en « temperror »",
                        dns.name
                    )),
                ));
            }
        }
        if let Some(required) = &self.required_host {
            match required.absence().await {
                Ok(None) => {}
                Ok(Some(absent)) => {
                    return Ok(HealthCheckResult::degraded(
                        self.module_id.clone(),
                        elapsed(),
                        Some(format!(
                            "aucun nœud {} vivant depuis {} s : octets des messages effacés et rescellement des clés des fichiers en attente (storage.cleanup, secrets.maintenance)",
                            required.host,
                            absent.as_secs()
                        )),
                    ))
                }
                Err(error) => {
                    return Ok(HealthCheckResult::degraded(
                        self.module_id.clone(),
                        elapsed(),
                        Some(format!(
                            "présence des nœuds {} illisible : {error}",
                            required.host
                        )),
                    ))
                }
            }
        }
        if let Some(hub) = &self.changes {
            if let Some(inactive) = hub
                .inactive_for()
                .filter(|inactive| *inactive > hub.settings().degraded_after)
            {
                return Ok(HealthCheckResult::degraded(
                    self.module_id.clone(),
                    elapsed(),
                    Some(format!(
                        "requête LIVE des changements inactive depuis {} s : comptes suivis relus toutes les {} s",
                        inactive.as_secs(),
                        hub.settings().fallback_interval.as_secs()
                    )),
                ));
            }
        }
        if let Some(problem) = self.push.as_ref().and_then(|push| push.problem()) {
            return Ok(HealthCheckResult::degraded(
                self.module_id.clone(),
                elapsed(),
                Some(problem),
            ));
        }
        if self.forwards.limited_recently() {
            return Ok(HealthCheckResult::degraded(
                self.module_id.clone(),
                elapsed(),
                Some(
                    "limite des transferts d'une organisation atteinte dans l'heure : messages remis aux comptes des alias sans transfert vers l'extérieur (forward_messages_per_day)"
                        .to_string(),
                ),
            ));
        }
        if let Some(outbound) = &self.outbound {
            if let Some(problem) = self.outbound_problem(outbound).await {
                return Ok(HealthCheckResult::degraded(
                    self.module_id.clone(),
                    elapsed(),
                    Some(problem),
                ));
            }
        }
        if let Some(problem) = self.ledger.as_ref().and_then(ReportLedger::problem) {
            return Ok(HealthCheckResult::degraded(
                self.module_id.clone(),
                elapsed(),
                Some(problem),
            ));
        }
        if let Some(uncovered) = self
            .sts_coverage
            .as_ref()
            .and_then(StsCoverage::uncovered)
            .filter(|uncovered| *uncovered > 0)
        {
            return Ok(HealthCheckResult::degraded(
                self.module_id.clone(),
                elapsed(),
                Some(format!(
                    "{uncovered} domaine(s) en MTA-STS testing ou enforce sans certificat de l'hôte pour mta-sts.<domaine> : politique non publiée ([tls] certificates, [mta_sts])"
                )),
            ));
        }
        if let Some(resolver) = &self.dnssec {
            if resolver.dnssec_state() == DnssecState::NotValidating {
                return Ok(HealthCheckResult::degraded(
                    self.module_id.clone(),
                    elapsed(),
                    Some(
                        "DNSSEC : le résolveur du nœud ne rend pas de réponse validée (bit AD) : DANE suspendu, envoi en MTA-STS ou TLS opportuniste ([dns] servers, dnssec)"
                            .to_string(),
                    ),
                ));
            }
        }
        if let Some(engine) = &self.spam {
            let (asked, failed) = engine.metrics().dnsbl_health();
            if asked >= SPAM_DNSBL_MIN_ASKED && failed.saturating_mul(2) > asked {
                return Ok(HealthCheckResult::degraded(
                    self.module_id.clone(),
                    elapsed(),
                    Some(format!(
                        "anti-spam : {failed} question(s) sur {asked} aux listes DNS sans réponse utilisable en 5 minutes (délai, panne, refus de l'opérateur) : messages remis sans les étiquettes de ces listes ([dns] servers, réglage spam_dnsbl)"
                    )),
                ));
            }
            if let Some(trainer) = engine.trainer() {
                let late = self
                    .store
                    .spam_training_backlog(SpamTrainingBacklogParams {})
                    .await
                    .map(|backlog| {
                        Some(backlog.waiting_seconds)
                            .filter(|seconds| *seconds > SPAM_BACKLOG_ALERT_SECONDS)
                    });
                let reason = match late {
                    Err(error) => Some(format!(
                        "anti-spam : retard de l'apprentissage illisible ({})",
                        crate::error::MailError::from(error).code()
                    )),
                    Ok(Some(seconds)) => Some(format!(
                        "anti-spam : apprentissage en retard de {} minutes (worker mail.spam_train)",
                        seconds / 60
                    )),
                    Ok(None) if trainer.retraining_failing() => Some(
                        "anti-spam : trois réentraînements de suite en échec (tâche mail.spam_retrain)"
                            .to_string(),
                    ),
                    Ok(None) => None,
                };
                if let Some(reason) = reason {
                    return Ok(HealthCheckResult::degraded(
                        self.module_id.clone(),
                        elapsed(),
                        Some(reason),
                    ));
                }
            }
        }
        Ok(HealthCheckResult::healthy(
            self.module_id.clone(),
            elapsed(),
            Some("dépôt et lecture des messages disponibles".to_string()),
        ))
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use lyxal_runtime::manifest::ManifestParser;

    /// Le descripteur Rust est celui que le runtime tire de `manifest.toml`.
    #[test]
    fn descriptor_matches_manifest() {
        let from_manifest = ManifestParser::parse_to_descriptor(include_str!("../manifest.toml"))
            .expect("manifeste");
        assert_eq!(MailModule::new().descriptor(), &from_manifest);
    }
}
