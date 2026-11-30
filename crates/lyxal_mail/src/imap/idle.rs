// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications des sessions IMAP (plan du lot 8, §12 ; décision I9 ; sous-lot 8d).
//!
//! Toute écriture d'un message ou d'un dossier fait avancer le numéro de modification de son
//! compte (`mail_account.modseq`) dans la même transaction (garde du lot 4) : un seul signal
//! couvre les remises SMTP, les autres sessions IMAP et, plus tard, JMAP, sur n'importe quel
//! nœud. Le nœud tient **une** requête `LIVE SELECT id, modseq FROM mail_account` sur la
//! connexion fixe de sa session système ([`ImapChangesWorker`], `LyxalWorker` supervisé), sur le
//! modèle du fil temps réel de `lyxal_notification` (`FeedHubWorker` de `lyxal-server`) :
//!
//! * la requête ne porte que l'identifiant du compte et son numéro : **aucune donnée de la
//!   boîte** ne circule par elle ; une session réveillée relit ses changements par
//!   `fn::mail_message_changes`, **sous sa propre session** (permissions complètes, niveau
//!   d'assurance compris) ;
//! * le hub en mémoire ([`ChangeHub`]) réveille les seules sessions du compte, par un canal qui
//!   ne garde que le plus haut numéro reçu (aucune file qui grossit) ;
//! * la requête est rouverte après une coupure (erreur, fin du flux, requête supprimée par la
//!   base : contrôle `INFO FOR TABLE` toutes les minutes), et toutes les sessions sont alors
//!   réveillées (changements perdus pendant la coupure) ;
//! * sans requête active, les sessions en veille relisent le `HIGHESTMODSEQ` de leur dossier
//!   toutes les 30 s ([`ChangeHubSettings::fallback_interval`]) et la sonde du module passe à
//!   « dégradé » au-delà d'une minute ([`ChangeHubSettings::degraded_after`]).
//!
//! La requête est une chaîne constante, sans paramètre venu d'un client.

use async_trait::async_trait;
use futures::StreamExt;
use lyxal_runtime::worker::{
    CancellationToken, LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality,
    WorkerDescriptor, WorkerId, WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use lyxal_surreal::{RecordId, SurrealValue, ToSql};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;
use tokio::sync::{watch, Notify};

use crate::MODULE_ID;

/// Requête tenue par le worker : identifiant du compte et numéro de modification seulement.
const LIVE_QUERY: &str = "LIVE SELECT id, modseq FROM mail_account";
/// Contrôle de la requête par la base (`lives` de la table).
const INFO_QUERY: &str = "INFO FOR TABLE mail_account";

/// Réglages du hub et de son worker (constantes du plan, réglables pour les essais).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeHubSettings {
    /// Relecture du dossier d'une session en veille quand la requête `LIVE` est inactive, et
    /// contrôle du jeton de la session pendant une veille (30 s).
    pub fallback_interval: Duration,
    /// Contrôle de la requête `LIVE` par `INFO FOR TABLE` (1 min).
    pub probe_interval: Duration,
    /// Attente avant de rouvrir la requête après une coupure (2 s).
    pub reconnect_delay: Duration,
    /// Inactivité de la requête au-delà de laquelle la sonde passe à « dégradé » (1 min).
    pub degraded_after: Duration,
}

impl Default for ChangeHubSettings {
    fn default() -> Self {
        Self {
            fallback_interval: Duration::from_secs(30),
            probe_interval: Duration::from_secs(60),
            reconnect_delay: Duration::from_secs(2),
            degraded_after: Duration::from_secs(60),
        }
    }
}

/// État de la requête `LIVE` du nœud.
#[derive(Debug)]
struct LiveState {
    /// Identifiant (UUID) de la requête en cours.
    query: Option<String>,
    /// Depuis quand aucune requête n'est active (`None` : requête active).
    inactive_since: Option<Instant>,
}

/// Signal d'un abonné : plus haut numéro de modification reçu du compte, et époque (avancée
/// quand la requête est rouverte : tout doit être relu).
type Signal = (i64, u64);

/// Abonnés d'un compte : identifiant et canal.
type Subscribers = Vec<(u64, watch::Sender<Signal>)>;

struct HubInner {
    settings: ChangeHubSettings,
    accounts: Mutex<HashMap<String, Subscribers>>,
    next_id: AtomicU64,
    live: Mutex<LiveState>,
    probe: Notify,
    notifications: AtomicU64,
    wakeups: AtomicU64,
    reopened: AtomicU64,
}

/// Répartition en mémoire des changements des comptes vers les sessions IMAP du nœud.
/// Clonable : les clones partagent l'état.
#[derive(Clone)]
pub struct ChangeHub {
    inner: Arc<HubInner>,
}

impl Default for ChangeHub {
    fn default() -> Self {
        Self::new(ChangeHubSettings::default())
    }
}

impl std::fmt::Debug for ChangeHub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChangeHub")
            .field("live", &self.is_live())
            .finish_non_exhaustive()
    }
}

impl ChangeHub {
    /// Hub sans requête active (elle est ouverte par [`ImapChangesWorker`]).
    pub fn new(settings: ChangeHubSettings) -> Self {
        Self {
            inner: Arc::new(HubInner {
                settings,
                accounts: Mutex::new(HashMap::new()),
                next_id: AtomicU64::new(1),
                live: Mutex::new(LiveState {
                    query: None,
                    inactive_since: Some(Instant::now()),
                }),
                probe: Notify::new(),
                notifications: AtomicU64::new(0),
                wakeups: AtomicU64::new(0),
                reopened: AtomicU64::new(0),
            }),
        }
    }

    /// Réglages.
    pub fn settings(&self) -> &ChangeHubSettings {
        &self.inner.settings
    }

    fn accounts(&self) -> MutexGuard<'_, HashMap<String, Subscribers>> {
        // Un verrou empoisonné ne contient que des canaux : il reste utilisable
        self.inner
            .accounts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn live(&self) -> MutexGuard<'_, LiveState> {
        self.inner
            .live
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Abonne une session aux changements du compte `account` (`mail_account:<clé>`).
    pub fn subscribe(&self, account: &str) -> ChangeSubscription {
        let (sender, receiver) = watch::channel((0, 0));
        let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
        self.accounts()
            .entry(account.to_string())
            .or_default()
            .push((id, sender));
        ChangeSubscription {
            hub: self.clone(),
            account: account.to_string(),
            id,
            receiver,
            epoch: 0,
        }
    }

    fn unsubscribe(&self, account: &str, id: u64) {
        let mut accounts = self.accounts();
        if let Some(subscribers) = accounts.get_mut(account) {
            subscribers.retain(|(known, _)| *known != id);
            if subscribers.is_empty() {
                accounts.remove(account);
            }
        }
    }

    /// Sessions abonnées sur ce nœud.
    pub fn subscriptions(&self) -> usize {
        self.accounts().values().map(Vec::len).sum()
    }

    /// Numéro de modification `modseq` du compte `account` reçu : réveille ses sessions dont le
    /// numéro connu est plus petit (rien n'est gardé au-delà du plus haut numéro).
    pub fn notify(&self, account: &str, modseq: i64) {
        self.inner.notifications.fetch_add(1, Ordering::Relaxed);
        let accounts = self.accounts();
        let Some(subscribers) = accounts.get(account) else {
            return;
        };
        for (_, sender) in subscribers {
            let woken = sender.send_if_modified(|(known, _)| {
                if modseq > *known {
                    *known = modseq;
                    true
                } else {
                    false
                }
            });
            if woken {
                self.inner.wakeups.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Réveille toutes les sessions (requête rouverte : des changements ont pu être manqués).
    pub fn wake_all(&self) {
        for subscribers in self.accounts().values() {
            for (_, sender) in subscribers {
                sender.send_modify(|(_, epoch)| *epoch = epoch.wrapping_add(1));
                self.inner.wakeups.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Vrai si une requête `LIVE` est active.
    pub fn is_live(&self) -> bool {
        self.live().inactive_since.is_none()
    }

    /// Durée depuis laquelle aucune requête n'est active (`None` : requête active).
    pub fn inactive_for(&self) -> Option<Duration> {
        self.live().inactive_since.map(|since| since.elapsed())
    }

    /// Identifiant (UUID) de la requête `LIVE` en cours, s'il y en a une.
    pub fn live_query(&self) -> Option<String> {
        self.live().query.clone()
    }

    /// Ouvertures réussies de la requête `LIVE` depuis le démarrage.
    pub fn generation(&self) -> u64 {
        self.inner.reopened.load(Ordering::Relaxed)
    }

    fn set_live(&self, query: Option<String>) {
        let mut live = self.live();
        match query {
            Some(query) => {
                live.query = Some(query);
                live.inactive_since = None;
            }
            None => {
                live.query = None;
                if live.inactive_since.is_none() {
                    live.inactive_since = Some(Instant::now());
                }
            }
        }
    }

    /// Demande au worker de vérifier tout de suite que sa requête est toujours enregistrée par
    /// la base (sinon il la rouvre).
    pub fn probe_live(&self) {
        self.inner.probe.notify_one();
    }

    /// Mesures du hub (aucun compte) : notifications reçues, réveils, ouvertures de la requête,
    /// requête active, sessions abonnées.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let mut values = BTreeMap::new();
        for (name, value) in [
            (
                "changes.notifications",
                self.inner.notifications.load(Ordering::Relaxed),
            ),
            (
                "changes.wakeups",
                self.inner.wakeups.load(Ordering::Relaxed),
            ),
            ("changes.live_opened", self.generation()),
            ("changes.live", u64::from(self.is_live())),
            (
                "changes.subscriptions",
                u64::try_from(self.subscriptions()).unwrap_or(u64::MAX),
            ),
        ] {
            values.insert(name.to_string(), value);
        }
        values
    }
}

/// Abonnement d'une session aux changements de son compte ; retiré du hub à la libération.
pub struct ChangeSubscription {
    hub: ChangeHub,
    account: String,
    id: u64,
    receiver: watch::Receiver<Signal>,
    /// Époque déjà relue.
    epoch: u64,
}

impl std::fmt::Debug for ChangeSubscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChangeSubscription")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl ChangeSubscription {
    /// Vrai si un changement est arrivé depuis le dernier [`Self::mark_seen`].
    pub fn has_changed(&self) -> bool {
        self.receiver.has_changed().unwrap_or(false)
    }

    /// Les changements reçus jusqu'ici sont pris en compte (la session relit sa vue).
    pub fn mark_seen(&mut self) {
        self.epoch = self.receiver.borrow_and_update().1;
    }

    /// Prend le signal reçu : vrai si la vue, à jour jusqu'au numéro `covered`, doit être
    /// relue (numéro du compte plus grand, ou requête rouverte depuis la dernière lecture).
    /// Un numéro déjà couvert (écriture de la session elle-même) ne coûte aucune lecture.
    pub fn take(&mut self, covered: i64) -> bool {
        let (modseq, epoch) = *self.receiver.borrow_and_update();
        let needed = modseq > covered || epoch != self.epoch;
        self.epoch = epoch;
        needed
    }

    /// Attend le prochain changement (sans le marquer vu).
    pub async fn changed(&mut self) {
        if self.has_changed() {
            return;
        }
        if self.receiver.changed().await.is_err() {
            // Canal fermé : impossible tant que l'abonnement vit (le hub garde l'émetteur)
            std::future::pending::<()>().await;
        }
    }

    /// Hub de l'abonnement.
    pub fn hub(&self) -> &ChangeHub {
        &self.hub
    }
}

impl Drop for ChangeSubscription {
    fn drop(&mut self) {
        self.hub.unsubscribe(&self.account, self.id);
    }
}

/// Changement reçu de la requête `LIVE` : compte et numéro de modification.
#[derive(Debug, Clone, SurrealValue)]
struct AccountChange {
    id: RecordId,
    #[surreal(default)]
    modseq: Option<i64>,
}

/// Worker supervisé qui tient la requête `LIVE SELECT` des comptes (session système, connexion
/// fixe) et alimente le hub ; il la rouvre après une coupure.
pub struct ImapChangesWorker {
    descriptor: WorkerDescriptor,
    hub: ChangeHub,
    client: Surreal<Any>,
}

impl ImapChangesWorker {
    /// Worker sur la connexion fixe de la session système de l'hôte (`client`).
    pub fn new(hub: ChangeHub, client: Surreal<Any>) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.imap_changes";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description(
                "Notifications des sessions IMAP : requête LIVE SELECT sur mail_account répartie en mémoire",
            )
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(Duration::from_secs(10));
        Ok(Self {
            descriptor,
            hub,
            client,
        })
    }

    /// Ouvre la requête ; rend son flux et son identifiant.
    async fn open(
        &self,
    ) -> Result<
        (
            surrealdb::method::QueryStream<surrealdb::Notification<AccountChange>>,
            Option<String>,
        ),
        surrealdb::Error,
    > {
        let mut response = self.client.query(LIVE_QUERY).await?;
        let stream = response.stream::<surrealdb::Notification<AccountChange>>(0)?;
        let id: Option<surrealdb::types::Uuid> = response.take(0)?;
        Ok((stream, id.map(|id| id.to_string())))
    }

    /// Vrai si la base tient toujours la requête `id`.
    async fn alive(&self, id: Option<&str>) -> Result<bool, surrealdb::Error> {
        let Some(id) = id else {
            return Ok(false);
        };
        let mut response = self.client.query(INFO_QUERY).await?;
        let info: Option<surrealdb::types::Value> = response.take(0)?;
        let info = info.map(surrealdb::types::Value::into_json_value);
        Ok(info
            .as_ref()
            .and_then(|info| info.get("lives"))
            .and_then(serde_json::Value::as_object)
            .is_some_and(|lives| lives.contains_key(id)))
    }

    /// Contrôle de la requête en cours ; faux s'il faut la rouvrir.
    async fn keep(&self, id: Option<&str>) -> bool {
        match self.alive(id).await {
            Ok(true) => true,
            Ok(false) => {
                tracing::warn!(
                    "requête LIVE des notifications IMAP supprimée par la base : reprise"
                );
                false
            }
            Err(error) => {
                tracing::warn!(error = %error, "requête LIVE des notifications IMAP invérifiable : reprise");
                false
            }
        }
    }

    /// Attente avant une reprise ; vrai si le worker est annulé entre-temps.
    async fn pause(&self, ctx: &WorkerContext) -> bool {
        tokio::select! {
            () = ctx.cancellation.cancelled() => true,
            () = tokio::time::sleep(self.hub.settings().reconnect_delay) => false,
        }
    }
}

/// `work` mis en course avec `cancellation` : `None` si l'annulation arrive d'abord (une base
/// bloquée ne retarde jamais l'arrêt).
async fn race<F: std::future::Future>(
    cancellation: &CancellationToken,
    work: F,
) -> Option<F::Output> {
    tokio::select! {
        () = cancellation.cancelled() => None,
        output = work => Some(output),
    }
}

/// Marque la requête inactive à la sortie du worker, même interrompu de force.
struct InactiveOnDrop<'a>(&'a ChangeHub);

impl Drop for InactiveOnDrop<'_> {
    fn drop(&mut self) {
        self.0.set_live(None);
    }
}

#[async_trait]
impl LyxalWorker for ImapChangesWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let _inactive = InactiveOnDrop(&self.hub);
        let period = self.hub.settings().probe_interval;
        'live: while !ctx.is_cancelled() {
            let Some(opened) = race(&ctx.cancellation, self.open()).await else {
                break;
            };
            let (mut stream, id) = match opened {
                Ok(opened) => opened,
                Err(error) => {
                    tracing::warn!(error = %error, "requête LIVE des notifications IMAP impossible : nouvel essai");
                    if self.pause(&ctx).await {
                        break;
                    }
                    continue;
                }
            };
            self.hub.set_live(Some(id.clone().unwrap_or_default()));
            self.hub.inner.reopened.fetch_add(1, Ordering::Relaxed);
            // Changements perdus pendant la coupure : toutes les sessions relisent
            self.hub.wake_all();
            let mut probe = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
            probe.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tokio::select! {
                    () = ctx.cancellation.cancelled() => break 'live,
                    _ = probe.tick() => match race(&ctx.cancellation, self.keep(id.as_deref())).await {
                        None => break 'live,
                        Some(false) => break,
                        Some(true) => {}
                    },
                    () = self.hub.inner.probe.notified() => match race(&ctx.cancellation, self.keep(id.as_deref())).await {
                        None => break 'live,
                        Some(false) => break,
                        Some(true) => {}
                    },
                    next = stream.next() => match next {
                        Some(Ok(notification)) => {
                            if let Some(modseq) = notification.data.modseq {
                                self.hub.notify(&notification.data.id.to_sql(), modseq);
                            }
                        }
                        Some(Err(error)) => {
                            tracing::warn!(error = %error, "requête LIVE des notifications IMAP en erreur : reprise");
                            break;
                        }
                        None => {
                            tracing::warn!("requête LIVE des notifications IMAP terminée : reprise");
                            break;
                        }
                    },
                }
            }
            drop(stream);
            self.hub.set_live(None);
            if self.pause(&ctx).await {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sessions_of_the_account_keep_only_the_highest_number() {
        let hub = ChangeHub::default();
        let mut jean = hub.subscribe("mail_account:jean");
        let other = hub.subscribe("mail_account:marie");
        assert_eq!(hub.subscriptions(), 2);
        assert!(!jean.has_changed());
        hub.notify("mail_account:jean", 5);
        hub.notify("mail_account:jean", 3);
        hub.notify("mail_account:jean", 7);
        assert!(jean.has_changed());
        assert!(!other.has_changed());
        jean.changed().await;
        assert!(jean.take(6));
        assert!(!jean.has_changed());
        hub.notify("mail_account:jean", 8);
        // Numéro déjà couvert par la vue (écriture de la session) : aucune lecture
        assert!(!jean.take(8));
        // Numéro déjà connu : aucun réveil
        hub.notify("mail_account:jean", 7);
        assert!(!jean.has_changed());
        hub.wake_all();
        assert!(jean.has_changed() && other.has_changed());
        // Requête rouverte : relecture même sans numéro nouveau
        assert!(jean.take(100));
        assert!(!jean.take(100));
        drop(other);
        assert_eq!(hub.subscriptions(), 1);
        let values = hub.snapshot();
        assert_eq!(values["changes.notifications"], 5);
        assert_eq!(values["changes.live"], 0);
    }

    #[test]
    fn live_state_is_tracked_for_the_probe() {
        let hub = ChangeHub::default();
        assert!(!hub.is_live());
        assert!(hub.inactive_for().is_some());
        hub.set_live(Some("q".into()));
        assert!(hub.is_live());
        assert_eq!(hub.live_query().as_deref(), Some("q"));
        assert!(hub.inactive_for().is_none());
        {
            let _guard = InactiveOnDrop(&hub);
        }
        assert!(!hub.is_live());
    }
}
