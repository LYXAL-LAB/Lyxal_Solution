// SPDX-License-Identifier: AGPL-3.0-only

//! Registre du nœud des rapports à émettre (lot 7, sous-lots 7b et 7c ; plan §7.1 à §7.3).
//!
//! Même schéma que le cumul de `lyxal_connect` (PR A6) : le worker d'envoi compte chaque
//! connexion neuve vers un MX (hors relais et route locale) **en mémoire** ([`ReportLedger`] :
//! jour UTC, domaine destinataire, type et identifiant de la politique, résultat, et pour un
//! échec MX et adresses IP du MX et de notre nœud ; jamais d'adresse de courrier) ; la session
//! du port 25 y compte aussi chaque message reçu dont la politique DMARC porte `rua=`
//! ([`ReportLedger::record_dmarc`] : jour, domaine de la politique, adresse IP source, domaines
//! `From` et d'enveloppe, disposition, résultats ; politique publiée notée). Le worker supervisé
//! `lyxal_mail:mail.report_ledger` ([`ReportLedgerWorker`]) écrit le cumul une fois par minute
//! par lots de [`FLUSH_BATCH`] d'une même sorte (`fn::mail_report_tally_flush`, session
//! système), puis une dernière fois à l'arrêt propre.
//!
//! Chaque lot porte un identifiant de 128 bits tiré par `OsRng` et gardé, avec son contenu,
//! jusqu'à la confirmation : après une panne (transport, délai : la base a pu ajouter le lot sans
//! que la réponse arrive), le lot est renvoyé tel quel et la base, qui inscrit l'identifiant dans
//! `mail_report_batch` dans la même transaction que les ajouts, ne compte rien deux fois. Un lot
//! refusé pour son contenu est écarté et compté. Le registre est borné ([`MAX_LEDGER_ENTRIES`]
//! clés, lots non confirmés compris) : au-delà, les nouvelles clés sont perdues et comptées, et
//! la sonde passe à « dégradé » pendant une heure ; une écriture en échec depuis plus de
//! 5 minutes la met aussi à « dégradé ». Une panne du nœud perd au plus une minute de comptes
//! (décision Q11).

use async_trait::async_trait;
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use lyxal_surreal::{LyxalCallError, LyxalSurrealError};
use rand_core::{OsRng, RngCore};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use crate::auth::{
    is_report_uri, Alignment, DkimOutput, DmarcDisposition, DmarcOutput, SpfIdentity, SpfOutput,
};
use crate::error::MailError;
use crate::models::{
    DmarcPublished, DmarcTallyAuth, DmarcTallyDkim, DmarcTallyFlushParams, DmarcTallyItem,
    DmarcTallyKey, DmarcTallySpf, MailDatetime, TallyFlushParams, TallyItem, TlsTallyKey,
};
use crate::store::MailStore;
use crate::tls_policy::TlsFailure;
use crate::MODULE_ID;

/// Intervalle d'écriture du registre.
pub const FLUSH_EVERY: Duration = Duration::from_secs(60);
/// Comptes écrits par appel de `fn::mail_report_tally_flush`.
pub const FLUSH_BATCH: usize = 500;
/// Clés gardées au plus dans le registre d'un nœud (lots non confirmés compris).
pub const MAX_LEDGER_ENTRIES: usize = 100_000;
/// Écriture en échec au-delà de laquelle la sonde passe à « dégradé ».
pub const FAILING_AFTER: Duration = Duration::from_secs(300);
/// Durée pendant laquelle des entrées perdues gardent la sonde à « dégradé ».
const DROPPED_WINDOW: Duration = Duration::from_secs(3600);
/// Lignes d'une politique gardées au plus (borne de `mail_report_tally.policy`).
const MAX_POLICY_LINES: usize = 40;
/// Secondes d'un jour.
const DAY: u64 = 86_400;

/// Politique d'une connexion comptée.
#[derive(Clone, Copy, Debug)]
pub enum TallyPolicy<'a> {
    /// Aucune politique (`no-policy-found`).
    NoPolicyFound,
    /// Politique MTA-STS : identifiant `id=` et lignes, s'ils sont connus (échec de lecture sans
    /// politique en cache : aucun).
    Sts {
        /// Identifiant de la politique.
        id: Option<&'a str>,
        /// Lignes de la politique.
        lines: Option<&'a [String]>,
    },
    /// Politique DANE d'un MX (sous-lot 7e) : identifiant (empreinte des TLSA) et
    /// enregistrements TLSA en forme de présentation, s'ils sont connus (lecture validée en
    /// échec : aucun).
    Tlsa {
        /// Identifiant de la politique.
        id: Option<&'a str>,
        /// Enregistrements TLSA.
        lines: Option<&'a [String]>,
    },
}

/// Extrémités d'une connexion (détail d'un échec seulement).
#[derive(Clone, Copy, Debug)]
pub struct Endpoints<'a> {
    /// Nom du MX joint.
    pub mx: &'a str,
    /// Adresse du MX.
    pub mx_ip: IpAddr,
    /// Adresse locale de notre nœud, si la connexion TCP a été établie.
    pub local_ip: Option<IpAddr>,
}

/// Clé d'un compte, selon la sorte du rapport.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum TallyKey {
    Tls(TlsTallyKey),
    Dmarc(DmarcTallyKey),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Key {
    day: u64,
    domain: String,
    key: TallyKey,
}

/// Politique notée avec un compte : la dernière vue remplace la précédente.
#[derive(Clone, Debug)]
enum Seen {
    None,
    Tls(Vec<String>),
    Dmarc(DmarcPublished),
}

#[derive(Clone, Debug)]
struct Entry {
    count: u64,
    policy: Seen,
    /// Rang de la dernière observation : les lots suivent l'ordre des observations, la
    /// politique DMARC gardée par un travail d'envoi est donc la dernière vue.
    seen: u64,
}

/// Comptes d'un lot, tous d'une même sorte.
#[derive(Clone, Debug)]
enum Items {
    Tls(Vec<TallyItem>),
    Dmarc(Vec<DmarcTallyItem>),
}

impl Items {
    fn len(&self) -> usize {
        match self {
            Items::Tls(items) => items.len(),
            Items::Dmarc(items) => items.len(),
        }
    }
}

/// Lot tiré du registre, pas encore confirmé : identifiant et contenu figés.
#[derive(Clone, Debug)]
struct Batch {
    id: String,
    items: Items,
}

/// Mesures du registre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LedgerStats {
    /// Connexions et messages comptés.
    pub recorded: u64,
    /// Lots écrits.
    pub batches: u64,
    /// Comptes ajoutés en base.
    pub written: u64,
    /// Lots renvoyés que la base avait déjà ajoutés (rien d'ajouté).
    pub replayed: u64,
    /// Comptes refusés pour leur contenu (écartés).
    pub discarded: u64,
    /// Écritures en panne (lot gardé et renvoyé).
    pub failures: u64,
    /// Connexions et messages perdus : registre plein.
    pub dropped: u64,
}

fn day_of(day: u64) -> Option<MailDatetime> {
    MailDatetime::from_timestamp(i64::try_from(day).ok()?, 0)
}

#[derive(Default)]
struct Ledger {
    entries: HashMap<Key, Entry>,
    observations: u64,
    unconfirmed: VecDeque<Batch>,
    unconfirmed_items: usize,
    stats: LedgerStats,
    failing_since: Option<Instant>,
    last_dropped: Option<Instant>,
}

fn batch_id() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn signed(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

impl Ledger {
    fn merge(&mut self, key: Key, count: u64, policy: Seen) {
        let full = self.entries.len() + self.unconfirmed_items >= MAX_LEDGER_ENTRIES;
        self.observations += 1;
        let seen = self.observations;
        match self.entries.get_mut(&key) {
            Some(entry) => {
                entry.count = entry.count.saturating_add(count);
                entry.seen = seen;
                if !matches!(policy, Seen::None) {
                    entry.policy = policy;
                }
                self.stats.recorded += count;
            }
            None if full => {
                self.stats.dropped += count;
                self.last_dropped = Some(Instant::now());
            }
            None => {
                self.entries.insert(
                    key,
                    Entry {
                        count,
                        policy,
                        seen,
                    },
                );
                self.stats.recorded += count;
            }
        }
    }

    /// Registre découpé en lots neufs d'une seule sorte, placés après les lots non confirmés.
    fn seal(&mut self) {
        let mut tls = Vec::new();
        let mut dmarc = Vec::new();
        let mut drained: Vec<(Key, Entry)> = self.entries.drain().collect();
        drained.sort_by_key(|(_, entry)| entry.seen);
        for (key, entry) in drained {
            let Some(day) = day_of(key.day) else { continue };
            let count = signed(entry.count);
            match (key.key, entry.policy) {
                (TallyKey::Tls(tally), policy) => tls.push(TallyItem {
                    day,
                    domain: key.domain,
                    key: tally,
                    count,
                    policy: match policy {
                        Seen::Tls(lines) => Some(lines),
                        _ => None,
                    },
                }),
                // Un compte DMARC porte toujours la politique publiée qui l'a fait compter
                (TallyKey::Dmarc(tally), Seen::Dmarc(published)) => dmarc.push(DmarcTallyItem {
                    day,
                    domain: key.domain,
                    key: tally,
                    count,
                    policy: published,
                }),
                (TallyKey::Dmarc(_), _) => {}
            }
        }
        let mut batches: Vec<Items> = Vec::new();
        batches.extend(tls.chunks(FLUSH_BATCH).map(|c| Items::Tls(c.to_vec())));
        batches.extend(dmarc.chunks(FLUSH_BATCH).map(|c| Items::Dmarc(c.to_vec())));
        for items in batches {
            self.unconfirmed_items += items.len();
            self.unconfirmed.push_back(Batch {
                id: batch_id(),
                items,
            });
        }
    }

    fn confirm(&mut self) {
        if let Some(batch) = self.unconfirmed.pop_front() {
            self.unconfirmed_items -= batch.items.len();
        }
    }
}

/// Registre des rapports à émettre du nœud. Une copie partage le registre de l'original.
#[derive(Clone, Default)]
pub struct ReportLedger {
    inner: Arc<Mutex<Ledger>>,
    /// Une écriture à la fois (worker, arrêt) : un lot n'est jamais envoyé deux fois en même
    /// temps.
    flushing: Arc<tokio::sync::Mutex<()>>,
}

impl std::fmt::Debug for ReportLedger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReportLedger")
            .field("pending", &self.pending())
            .finish()
    }
}

/// Bilan d'une écriture du registre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LedgerFlush {
    /// Lots écrits.
    pub batches: u64,
    /// Comptes ajoutés.
    pub written: u64,
    /// Lots déjà ajoutés par un envoi précédent (rien d'ajouté).
    pub replayed: u64,
    /// Comptes refusés pour leur contenu.
    pub discarded: u64,
}

fn today() -> u64 {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    now - now % DAY
}

/// Longueur maximale d'un domaine compté (RFC 1035).
const MAX_DOMAIN: usize = 253;
/// Adresses `rua=` notées (RFC 7489 n'en borne pas le nombre ; deux seront servies).
const MAX_RUA: usize = 8;
/// Longueur maximale d'une adresse `rua=` notée.
const MAX_RUA_LENGTH: usize = 512;
/// Longueur maximale du commentaire d'une dérogation (raison `local_policy`, sous-lot 7d).
const MAX_REASON_LENGTH: usize = 512;

fn bounded_domain(domain: &str) -> Option<String> {
    (!domain.is_empty() && domain.len() <= MAX_DOMAIN).then(|| domain.to_ascii_lowercase())
}

/// Domaine de la politique, clé et politique publiée d'un compte DMARC ; `None` sans
/// enregistrement, sans adresse `rua=` `mailto:`, pour une décision temporaire ou un domaine
/// `From` trop long.
pub(crate) fn dmarc_tally(
    output: &DmarcOutput,
    disposition: DmarcDisposition,
    source_ip: IpAddr,
    envelope: Option<&str>,
    spf: &SpfOutput,
    dkim: &[DkimOutput],
) -> Option<(String, DmarcTallyKey, DmarcPublished)> {
    let record = output.record.as_deref()?;
    let rua: Vec<String> = record
        .aggregate_reports
        .iter()
        .filter(|uri| uri.len() <= MAX_RUA_LENGTH && is_report_uri(uri))
        .take(MAX_RUA)
        .cloned()
        .collect();
    if rua.is_empty() {
        return None;
    }
    let disposition = match disposition {
        DmarcDisposition::Accept => "none",
        DmarcDisposition::Quarantine => "quarantine",
        DmarcDisposition::Reject => "reject",
        DmarcDisposition::TempFail => return None,
    };
    let policy_domain = bounded_domain(output.record_domain.as_deref()?)?;
    let alignment = |alignment: Alignment| match alignment {
        Alignment::Relaxed => "r",
        Alignment::Strict => "s",
    };
    let published = DmarcPublished {
        p: record.policy.as_str().to_string(),
        sp: record
            .subdomain_policy
            .map(|policy| policy.as_str().to_string()),
        pct: i64::from(record.percentage),
        adkim: alignment(record.dkim_alignment).to_string(),
        aspf: alignment(record.spf_alignment).to_string(),
        rua,
    };
    let auth = DmarcTallyAuth {
        dkim: dkim
            .iter()
            .filter_map(|signature| {
                Some(DmarcTallyDkim {
                    domain: bounded_domain(signature.domain.as_deref()?)?,
                    selector: signature
                        .selector
                        .as_deref()
                        .filter(|selector| selector.len() <= MAX_DOMAIN)
                        .map(str::to_string),
                    result: signature.result.as_str().to_string(),
                })
            })
            .take(5)
            .collect(),
        spf: spf
            .domain
            .as_deref()
            .and_then(bounded_domain)
            .map(|domain| DmarcTallySpf {
                domain,
                scope: match spf.identity {
                    SpfIdentity::MailFrom => "mfrom",
                    SpfIdentity::Helo => "helo",
                }
                .to_string(),
                result: spf.result.as_str().to_string(),
            }),
    };
    let pass = |aligned: bool| if aligned { "pass" } else { "fail" }.to_string();
    let key = DmarcTallyKey {
        source_ip: source_ip.to_canonical().to_string(),
        header_from: bounded_domain(&output.from_domain)?,
        envelope_from: envelope.and_then(bounded_domain),
        disposition: disposition.to_string(),
        dkim: pass(output.dkim_aligned),
        spf: pass(output.spf_aligned),
        auth,
        reason: output
            .local_override
            .clone()
            .filter(|comment| comment.len() <= MAX_REASON_LENGTH),
    };
    Some((policy_domain, key, published))
}

impl ReportLedger {
    /// Registre vide.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Ledger> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Compte une connexion TLS vers un MX de `domain` (domaine destinataire, en minuscules) :
    /// réussie (`failure` absent) ou en échec ; les extrémités ne sont gardées que pour un échec
    /// (RFC 8460 §4.3).
    pub fn record_tls(
        &self,
        domain: &str,
        policy: TallyPolicy<'_>,
        failure: Option<TlsFailure>,
        endpoints: Endpoints<'_>,
    ) {
        let (policy_type, policy_id, lines) = match policy {
            TallyPolicy::NoPolicyFound => ("no-policy-found", None, Seen::None),
            TallyPolicy::Sts { id, lines } | TallyPolicy::Tlsa { id, lines } => (
                if matches!(policy, TallyPolicy::Tlsa { .. }) {
                    "tlsa"
                } else {
                    "sts"
                },
                id.map(str::to_string),
                lines.map_or(Seen::None, |lines| {
                    Seen::Tls(lines.iter().take(MAX_POLICY_LINES).cloned().collect())
                }),
            ),
        };
        let key = TlsTallyKey {
            policy_type: policy_type.to_string(),
            policy_id,
            result: failure.map_or("success", TlsFailure::as_str).to_string(),
            receiving_mx: failure.map(|_| endpoints.mx.to_string()),
            receiving_ip: failure.map(|_| endpoints.mx_ip.to_string()),
            sending_ip: failure.and(endpoints.local_ip).map(|ip| ip.to_string()),
        };
        self.lock().merge(
            Key {
                day: today(),
                domain: domain.to_ascii_lowercase(),
                key: TallyKey::Tls(key),
            },
            1,
            lines,
        );
    }

    /// Compte un message reçu au port 25 pour le rapport DMARC du domaine de la politique
    /// `domain` (en minuscules), avec la politique publiée qui porte `rua=` ; la clé ne garde
    /// que des domaines et l'adresse IP source (RFC 7489 annexe C).
    pub fn record_dmarc(&self, domain: &str, key: DmarcTallyKey, published: DmarcPublished) {
        self.lock().merge(
            Key {
                day: today(),
                domain: domain.to_ascii_lowercase(),
                key: TallyKey::Dmarc(key),
            },
            1,
            Seen::Dmarc(published),
        );
    }

    /// Compte un message reçu au port 25 pour chaque domaine d'auteur dont l'enregistrement
    /// DMARC lu porte une adresse `rua=` `mailto:` (RFC 7489 §7.2, annexe C). Une décision
    /// temporaire (`451`) n'est pas comptée : le message sera présenté de nouveau. `envelope` :
    /// domaine de `MAIL FROM`, ou nom HELO pour un expéditeur vide.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_dmarc_outputs(
        &self,
        outputs: &[DmarcOutput],
        enforce: bool,
        roll: u8,
        source_ip: IpAddr,
        envelope: Option<&str>,
        spf: &SpfOutput,
        dkim: &[DkimOutput],
    ) {
        for output in outputs {
            let disposition = output.disposition(enforce, roll);
            if let Some((domain, key, published)) =
                dmarc_tally(output, disposition, source_ip, envelope, spf, dkim)
            {
                self.record_dmarc(&domain, key, published);
            }
        }
    }

    /// Comptes en attente d'écriture (clés du registre et comptes des lots non confirmés).
    pub fn pending(&self) -> usize {
        let ledger = self.lock();
        ledger.entries.len() + ledger.unconfirmed_items
    }

    /// Mesures du registre.
    pub fn stats(&self) -> LedgerStats {
        self.lock().stats
    }

    /// Mesures nommées (`/metrics`, section de l'envoi).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let ledger = self.lock();
        let stats = ledger.stats;
        let mut values = BTreeMap::new();
        for (name, value) in [
            (
                "pending",
                (ledger.entries.len() + ledger.unconfirmed_items) as u64,
            ),
            ("unconfirmed_batches", ledger.unconfirmed.len() as u64),
            ("recorded", stats.recorded),
            ("batches", stats.batches),
            ("written", stats.written),
            ("replayed", stats.replayed),
            ("discarded", stats.discarded),
            ("failures", stats.failures),
            ("dropped", stats.dropped),
        ] {
            values.insert(format!("report_ledger.{name}"), value);
        }
        values
    }

    /// Raison de « dégradé » de la sonde : entrées perdues dans l'heure, ou écriture en échec
    /// depuis plus de [`FAILING_AFTER`].
    pub fn problem(&self) -> Option<String> {
        let ledger = self.lock();
        if ledger
            .last_dropped
            .is_some_and(|at| at.elapsed() < DROPPED_WINDOW)
        {
            return Some(format!(
                "registre des rapports à émettre plein ({MAX_LEDGER_ENTRIES} clés) : {} connexions ou messages non comptés",
                ledger.stats.dropped
            ));
        }
        if let Some(since) = ledger.failing_since {
            if since.elapsed() > FAILING_AFTER {
                return Some(format!(
                    "écriture du registre des rapports à émettre en échec depuis {} s ({} comptes en attente)",
                    since.elapsed().as_secs(),
                    ledger.entries.len() + ledger.unconfirmed_items
                ));
            }
        }
        None
    }

    /// Écrit tout le registre par lots de [`FLUSH_BATCH`] (session système `store`) : d'abord les
    /// lots non confirmés, renvoyés avec le même identifiant, puis le registre découpé en lots
    /// neufs. Un lot refusé pour son contenu est écarté et compté ; une panne garde le lot en
    /// cours et les suivants, tels quels, et rend l'erreur.
    pub async fn flush(&self, store: &MailStore) -> Result<LedgerFlush, MailError> {
        let _turn = self.flushing.lock().await;
        self.lock().seal();
        let mut report = LedgerFlush::default();
        loop {
            let Some(batch) = self.lock().unconfirmed.front().cloned() else {
                break;
            };
            let size = batch.items.len() as u64;
            let (kind, flushed) = match batch.items {
                Items::Tls(items) => (
                    "tls",
                    store
                        .report_tally_flush(TallyFlushParams {
                            batch: batch.id,
                            kind: "tls".to_string(),
                            items,
                        })
                        .await,
                ),
                Items::Dmarc(items) => (
                    "dmarc",
                    store
                        .report_tally_flush_dmarc(DmarcTallyFlushParams {
                            batch: batch.id,
                            kind: "dmarc".to_string(),
                            items,
                        })
                        .await,
                ),
            };
            match flushed {
                Ok(flushed) if flushed.duplicate => report.replayed += 1,
                Ok(flushed) => {
                    report.batches += 1;
                    report.written += u64::try_from(flushed.applied).unwrap_or(0);
                }
                // Refus pour le contenu du lot : réécrit, il serait refusé de nouveau
                Err(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                    tracing::warn!(code = %business.code, kind, items = size, "comptes des rapports à émettre refusés : lot écarté");
                    report.discarded += size;
                }
                Err(error) => {
                    let mut ledger = self.lock();
                    ledger.stats.failures += 1;
                    ledger.failing_since.get_or_insert_with(Instant::now);
                    Self::add(&mut ledger.stats, &report);
                    return Err(error.into());
                }
            }
            self.lock().confirm();
        }
        let mut ledger = self.lock();
        ledger.failing_since = None;
        Self::add(&mut ledger.stats, &report);
        Ok(report)
    }

    fn add(stats: &mut LedgerStats, report: &LedgerFlush) {
        stats.batches += report.batches;
        stats.written += report.written;
        stats.replayed += report.replayed;
        stats.discarded += report.discarded;
    }
}

/// Worker `lyxal_mail:mail.report_ledger` : un par nœud, construit seulement quand les rapports
/// à émettre sont activés (`[reports] enabled` de l'hôte), criticité `Required`. Écrit le
/// registre du nœud toutes les [`FLUSH_EVERY`] ; à l'arrêt, une dernière fois.
pub struct ReportLedgerWorker {
    descriptor: WorkerDescriptor,
    store: MailStore,
    ledger: ReportLedger,
    every: Duration,
}

impl ReportLedgerWorker {
    /// Worker sur la session système de l'hôte et le registre du nœud.
    pub fn new(store: MailStore, ledger: ReportLedger) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.report_ledger";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description(
                "Écriture des comptes des rapports DMARC et TLS à émettre cumulés par le nœud",
            )
            .with_criticality(WorkerCriticality::Required)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 10,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(Duration::from_secs(15));
        Ok(Self {
            descriptor,
            store,
            ledger,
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
            tracing::warn!(code = %error.code(), "comptes des rapports à émettre non écrits : repris à la minute suivante");
        }
    }
}

#[async_trait]
impl LyxalWorker for ReportLedgerWorker {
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
        // Arrêt propre : dernier registre écrit
        self.flush().await;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn tls(key: &Key) -> &TlsTallyKey {
        match &key.key {
            TallyKey::Tls(tally) => tally,
            TallyKey::Dmarc(_) => panic!("compte DMARC inattendu"),
        }
    }

    fn dmarc_key(source_ip: &str) -> DmarcTallyKey {
        DmarcTallyKey {
            source_ip: source_ip.to_string(),
            header_from: "expediteur.test".to_string(),
            envelope_from: Some("expediteur.test".to_string()),
            disposition: "none".to_string(),
            dkim: "pass".to_string(),
            spf: "fail".to_string(),
            auth: crate::models::DmarcTallyAuth::default(),
            reason: None,
        }
    }

    fn published(p: &str) -> DmarcPublished {
        DmarcPublished {
            p: p.to_string(),
            sp: None,
            pct: 100,
            adkim: "r".to_string(),
            aspf: "r".to_string(),
            rua: vec!["mailto:dmarc@expediteur.test".to_string()],
        }
    }

    #[test]
    fn compte_dmarc_d_un_message_recu() {
        use crate::auth::{DkimResult, DmarcPolicy, DmarcRecord, DmarcResult, SpfResult};
        let record = |rua: Vec<&str>| {
            Some(Box::new(DmarcRecord {
                policy: DmarcPolicy::Reject,
                subdomain_policy: None,
                dkim_alignment: Alignment::Strict,
                spf_alignment: Alignment::Relaxed,
                percentage: 100,
                aggregate_reports: rua.into_iter().map(str::to_string).collect(),
                failure_reports: Vec::new(),
            }))
        };
        let output = DmarcOutput {
            result: DmarcResult::Fail,
            from_domain: "Mail.Expediteur.test".to_string(),
            record_domain: Some("expediteur.test".to_string()),
            policy: Some(DmarcPolicy::Reject),
            percentage: 100,
            spf_aligned: false,
            dkim_aligned: true,
            record: record(vec![
                "https://refusee.test/",
                "mailto:dmarc@expediteur.test",
            ]),
            local_override: None,
        };
        let spf = SpfOutput {
            result: SpfResult::SoftFail,
            identity: SpfIdentity::Helo,
            domain: Some("relais.test".to_string()),
        };
        let dkim = [DkimOutput {
            result: DkimResult::Pass,
            domain: Some("Expediteur.test".to_string()),
            selector: Some("s1".to_string()),
            signature_prefix: None,
            testing: false,
        }];
        let ip: IpAddr = "::ffff:192.0.2.7".parse().expect("adresse");
        let (domain, key, published) = dmarc_tally(
            &output,
            DmarcDisposition::Reject,
            ip,
            Some("relais.test"),
            &spf,
            &dkim,
        )
        .expect("compte");
        assert_eq!(domain, "expediteur.test");
        assert_eq!(key.source_ip, "192.0.2.7");
        assert_eq!(key.header_from, "mail.expediteur.test");
        assert_eq!(key.disposition, "reject");
        assert_eq!((key.dkim.as_str(), key.spf.as_str()), ("pass", "fail"));
        assert_eq!(key.auth.dkim[0].domain, "expediteur.test");
        let spf_auth = key.auth.spf.expect("SPF");
        assert_eq!(
            (spf_auth.scope.as_str(), spf_auth.result.as_str()),
            ("helo", "softfail")
        );
        assert_eq!(
            published.rua,
            vec!["mailto:dmarc@expediteur.test".to_string()]
        );
        assert_eq!(
            (published.adkim.as_str(), published.p.as_str()),
            ("s", "reject")
        );
        // Décision temporaire, sans rua= mailto:, sans enregistrement : rien n'est compté
        assert!(dmarc_tally(&output, DmarcDisposition::TempFail, ip, None, &spf, &dkim).is_none());
        // Dérogation ARC (sous-lot 7d) : disposition none, raison local_policy commentée
        let overridden = DmarcOutput {
            local_override: Some("arc=pass as[1].d=liste.test as[1].s=arc".to_string()),
            ..output.clone()
        };
        let disposition = overridden.disposition(true, 0);
        let (_, key, _) =
            dmarc_tally(&overridden, disposition, ip, None, &spf, &dkim).expect("compte");
        assert_eq!(key.disposition, "none");
        assert_eq!(
            key.reason.as_deref(),
            Some("arc=pass as[1].d=liste.test as[1].s=arc")
        );
        let without = DmarcOutput {
            record: record(vec!["https://refusee.test/"]),
            ..output.clone()
        };
        assert!(dmarc_tally(&without, DmarcDisposition::Accept, ip, None, &spf, &dkim).is_none());
        let none = DmarcOutput {
            record: None,
            ..output
        };
        assert!(dmarc_tally(&none, DmarcDisposition::Accept, ip, None, &spf, &dkim).is_none());
    }

    #[test]
    fn comptes_dmarc_separes_des_comptes_tls() {
        let ledger = ReportLedger::new();
        ledger.record_dmarc("Expediteur.test", dmarc_key("192.0.2.7"), published("none"));
        ledger.record_dmarc(
            "expediteur.test",
            dmarc_key("192.0.2.7"),
            published("reject"),
        );
        ledger.record_dmarc(
            "expediteur.test",
            dmarc_key("192.0.2.8"),
            published("reject"),
        );
        ledger.record_tls(
            "exemple.test",
            TallyPolicy::NoPolicyFound,
            None,
            endpoints(),
        );
        assert_eq!(ledger.pending(), 3);
        let mut inner = ledger.lock();
        inner.seal();
        assert_eq!(inner.unconfirmed.len(), 2);
        let mut dmarc = None;
        for batch in &inner.unconfirmed {
            if let Items::Dmarc(items) = &batch.items {
                dmarc = Some(items.clone());
            }
        }
        let mut items = dmarc.expect("lot DMARC");
        items.sort_by(|a, b| a.key.cmp(&b.key));
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].count, 2);
        assert_eq!(items[0].domain, "expediteur.test");
        // La dernière politique vue est gardée
        assert_eq!(items[0].policy.p, "reject");
        assert_eq!(inner.stats.recorded, 4);
    }

    fn endpoints() -> Endpoints<'static> {
        Endpoints {
            mx: "mx.exemple.test",
            mx_ip: "192.0.2.25".parse().expect("ip"),
            local_ip: Some("2001:db8::1".parse().expect("ip")),
        }
    }

    #[test]
    fn comptes_groupes_par_cle() {
        let ledger = ReportLedger::new();
        let lines = vec!["version: STSv1".to_string(), "mode: enforce".to_string()];
        let sts = TallyPolicy::Sts {
            id: Some("abc"),
            lines: Some(&lines),
        };
        ledger.record_tls("Exemple.test", sts, None, endpoints());
        ledger.record_tls("exemple.test", sts, None, endpoints());
        ledger.record_tls(
            "exemple.test",
            sts,
            Some(TlsFailure::CertificateExpired),
            endpoints(),
        );
        ledger.record_tls("autre.test", TallyPolicy::NoPolicyFound, None, endpoints());
        assert_eq!(ledger.pending(), 3);
        let inner = ledger.lock();
        let success = inner
            .entries
            .iter()
            .find(|(key, _)| tls(key).result == "success" && key.domain == "exemple.test")
            .expect("succès");
        assert_eq!(success.1.count, 2);
        // Un succès ne garde aucune extrémité
        assert_eq!(tls(success.0).receiving_ip, None);
        let failure = inner
            .entries
            .keys()
            .find(|key| tls(key).result == "certificate-expired")
            .expect("échec");
        assert_eq!(
            tls(failure).receiving_mx.as_deref(),
            Some("mx.exemple.test")
        );
        assert_eq!(tls(failure).sending_ip.as_deref(), Some("2001:db8::1"));
        assert_eq!(inner.stats.recorded, 4);
    }

    #[test]
    fn politiques_dane() {
        let ledger = ReportLedger::new();
        let lines = vec![format!("3 1 1 {}", "ab".repeat(32))];
        ledger.record_tls(
            "exemple.test",
            TallyPolicy::Tlsa {
                id: Some("0123456789abcdef0123456789abcdef"),
                lines: Some(&lines),
            },
            None,
            endpoints(),
        );
        ledger.record_tls(
            "exemple.test",
            TallyPolicy::Tlsa {
                id: None,
                lines: None,
            },
            Some(TlsFailure::DnssecInvalid),
            endpoints(),
        );
        let inner = ledger.lock();
        let keys: Vec<&TlsTallyKey> = inner.entries.keys().map(tls).collect();
        assert_eq!(keys.len(), 2);
        assert!(keys.iter().all(|key| key.policy_type == "tlsa"));
        assert!(keys.iter().any(|key| key.result == "dnssec-invalid"
            && key.policy_id.is_none()
            && key.receiving_mx.as_deref() == Some("mx.exemple.test")));
    }

    #[test]
    fn lots_dans_l_ordre_des_observations() {
        let ledger = ReportLedger::new();
        let old = vec!["mode: testing".to_string()];
        let new = vec!["mode: enforce".to_string()];
        for index in 0..50 {
            ledger.record_tls(
                &format!("d{index}.test"),
                TallyPolicy::NoPolicyFound,
                None,
                endpoints(),
            );
        }
        ledger.record_tls(
            "exemple.test",
            TallyPolicy::Sts {
                id: Some("ancien"),
                lines: Some(&old),
            },
            None,
            endpoints(),
        );
        ledger.record_tls(
            "exemple.test",
            TallyPolicy::Sts {
                id: Some("nouveau"),
                lines: Some(&new),
            },
            None,
            endpoints(),
        );
        let mut inner = ledger.lock();
        inner.seal();
        let Some(Batch {
            items: Items::Tls(items),
            ..
        }) = inner.unconfirmed.back()
        else {
            panic!("lot TLS attendu");
        };
        // La politique observée en dernier est écrite en dernier : la base garde la plus récente
        let last = items.last().expect("élément");
        assert_eq!(last.key.policy_id.as_deref(), Some("nouveau"));
        assert_eq!(last.policy.as_deref(), Some(new.as_slice()));
    }

    #[test]
    fn registre_borne_et_lots_figes() {
        let ledger = ReportLedger::new();
        {
            let mut inner = ledger.lock();
            for index in 0..MAX_LEDGER_ENTRIES {
                inner.merge(
                    Key {
                        day: 0,
                        domain: format!("d{index}.test"),
                        key: TallyKey::Tls(TlsTallyKey {
                            policy_type: "no-policy-found".into(),
                            policy_id: None,
                            result: "success".into(),
                            receiving_mx: None,
                            receiving_ip: None,
                            sending_ip: None,
                        }),
                    },
                    1,
                    Seen::None,
                );
            }
        }
        ledger.record_tls("plein.test", TallyPolicy::NoPolicyFound, None, endpoints());
        assert_eq!(ledger.stats().dropped, 1);
        assert!(ledger.problem().is_some());
        // Une clé déjà présente s'additionne toujours
        ledger.record_tls("d0.test", TallyPolicy::NoPolicyFound, None, endpoints());
        let mut inner = ledger.lock();
        inner.seal();
        assert_eq!(inner.unconfirmed.len(), MAX_LEDGER_ENTRIES / FLUSH_BATCH);
        assert_eq!(inner.unconfirmed_items, MAX_LEDGER_ENTRIES);
        let first = inner.unconfirmed.front().cloned().expect("lot");
        assert_eq!(first.id.len(), 32);
        assert!(first.id.bytes().all(|b| b.is_ascii_hexdigit()));
        // Un nouveau découpage ne change ni l'identifiant ni le contenu d'un lot non confirmé
        inner.seal();
        let again = inner.unconfirmed.front().expect("lot");
        assert_eq!(again.id, first.id);
        assert_eq!(again.items.len(), first.items.len());
        inner.confirm();
        assert_eq!(inner.unconfirmed_items, MAX_LEDGER_ENTRIES - FLUSH_BATCH);
    }
}
