// SPDX-License-Identifier: AGPL-3.0-only

//! Registre du nœud des rapports à émettre (lot 7, sous-lot 7b ; plan §7.2, §7.3).
//!
//! Même schéma que le cumul de `lyxal_connect` (PR A6) : le worker d'envoi compte chaque
//! connexion neuve vers un MX (hors relais et route locale) **en mémoire** ([`ReportLedger`] :
//! jour UTC, domaine destinataire, type et identifiant de la politique, résultat, et pour un
//! échec MX et adresses IP du MX et de notre nœud ; jamais d'adresse de courrier), et le worker
//! supervisé `lyxal_mail:mail.report_ledger` ([`ReportLedgerWorker`]) écrit le cumul une fois par
//! minute par lots de [`FLUSH_BATCH`] (`fn::mail_report_tally_flush`, session système), puis une
//! dernière fois à l'arrêt propre.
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

use crate::error::MailError;
use crate::models::{MailDatetime, TallyFlushParams, TallyItem, TlsTallyKey};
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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Key {
    day: u64,
    domain: String,
    key: TlsTallyKey,
}

#[derive(Clone, Debug)]
struct Entry {
    count: u64,
    policy: Option<Vec<String>>,
}

/// Lot tiré du registre, pas encore confirmé : identifiant et contenu figés.
#[derive(Clone, Debug)]
struct Batch {
    id: String,
    items: Vec<TallyItem>,
}

/// Mesures du registre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LedgerStats {
    /// Connexions comptées.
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
    /// Connexions perdues : registre plein.
    pub dropped: u64,
}

#[derive(Default)]
struct Ledger {
    entries: HashMap<Key, Entry>,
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
    fn merge(&mut self, key: Key, count: u64, policy: Option<Vec<String>>) {
        let full = self.entries.len() + self.unconfirmed_items >= MAX_LEDGER_ENTRIES;
        match self.entries.get_mut(&key) {
            Some(entry) => {
                entry.count = entry.count.saturating_add(count);
                if policy.is_some() {
                    entry.policy = policy;
                }
                self.stats.recorded += count;
            }
            None if full => {
                self.stats.dropped += count;
                self.last_dropped = Some(Instant::now());
            }
            None => {
                self.entries.insert(key, Entry { count, policy });
                self.stats.recorded += count;
            }
        }
    }

    /// Registre découpé en lots neufs, placés après les lots non confirmés.
    fn seal(&mut self) {
        let entries: Vec<(Key, Entry)> = self.entries.drain().collect();
        for chunk in entries.chunks(FLUSH_BATCH) {
            let items: Vec<TallyItem> = chunk
                .iter()
                .filter_map(|(key, entry)| {
                    Some(TallyItem {
                        day: MailDatetime::from_timestamp(i64::try_from(key.day).ok()?, 0)?,
                        domain: key.domain.clone(),
                        key: key.key.clone(),
                        count: signed(entry.count),
                        policy: entry.policy.clone(),
                    })
                })
                .collect();
            if items.is_empty() {
                continue;
            }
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
            TallyPolicy::NoPolicyFound => ("no-policy-found", None, None),
            TallyPolicy::Sts { id, lines } => (
                "sts",
                id.map(str::to_string),
                lines.map(|lines| lines.iter().take(MAX_POLICY_LINES).cloned().collect()),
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
                key,
            },
            1,
            lines,
        );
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
                "registre des rapports TLS à émettre plein ({MAX_LEDGER_ENTRIES} clés) : {} connexions non comptées",
                ledger.stats.dropped
            ));
        }
        if let Some(since) = ledger.failing_since {
            if since.elapsed() > FAILING_AFTER {
                return Some(format!(
                    "écriture du registre des rapports TLS à émettre en échec depuis {} s ({} comptes en attente)",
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
            match store
                .report_tally_flush(TallyFlushParams {
                    batch: batch.id,
                    kind: "tls".to_string(),
                    items: batch.items,
                })
                .await
            {
                Ok(flushed) if flushed.duplicate => report.replayed += 1,
                Ok(flushed) => {
                    report.batches += 1;
                    report.written += u64::try_from(flushed.applied).unwrap_or(0);
                }
                // Refus pour le contenu du lot : réécrit, il serait refusé de nouveau
                Err(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                    tracing::warn!(code = %business.code, items = size, "comptes des rapports TLS refusés : lot écarté");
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
            .with_description("Écriture des comptes des rapports TLS à émettre cumulés par le nœud")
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
            tracing::warn!(code = %error.code(), "comptes des rapports TLS non écrits : repris à la minute suivante");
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
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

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
            .find(|(key, _)| key.key.result == "success" && key.domain == "exemple.test")
            .expect("succès");
        assert_eq!(success.1.count, 2);
        // Un succès ne garde aucune extrémité
        assert_eq!(success.0.key.receiving_ip, None);
        let failure = inner
            .entries
            .keys()
            .find(|key| key.key.result == "certificate-expired")
            .expect("échec");
        assert_eq!(failure.key.receiving_mx.as_deref(), Some("mx.exemple.test"));
        assert_eq!(failure.key.sending_ip.as_deref(), Some("2001:db8::1"));
        assert_eq!(inner.stats.recorded, 4);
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
                        key: TlsTallyKey {
                            policy_type: "no-policy-found".into(),
                            policy_id: None,
                            result: "success".into(),
                            receiving_mx: None,
                            receiving_ip: None,
                            sending_ip: None,
                        },
                    },
                    1,
                    None,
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
