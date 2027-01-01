// SPDX-License-Identifier: AGPL-3.0-only

//! Répartition en mémoire des changements des comptes. Voir [`super`].

use lyxal_surreal::ToSql;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tokio::sync::{watch, Notify};

use crate::models::{AccountChange, AccountRead, MailRecordId, ObjectChange};

/// Réglages du hub et de son worker (constantes des plans, réglables pour les essais).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeHubSettings {
    /// Relecture des comptes suivis et contrôle des droits des connexions JMAP ; relecture d'une
    /// session IMAP quand la requête `LIVE` est inactive (30 s).
    pub fallback_interval: Duration,
    /// Contrôle des requêtes `LIVE` par `INFO FOR TABLE` (1 min).
    pub probe_interval: Duration,
    /// Attente avant de rouvrir une requête après une coupure (2 s).
    pub reconnect_delay: Duration,
    /// Relecture de plus après chaque ouverture d'une requête (30 s). Une écriture commencée avant
    /// l'ouverture et validée après la première relecture n'est vue ni de l'une ni de l'autre.
    pub settle_delay: Duration,
    /// Inactivité d'une requête au-delà de laquelle la sonde passe à « dégradé » (1 min).
    pub degraded_after: Duration,
    /// Une connexion de notification se ferme quand ni requête `LIVE` ni relecture, ou aucun
    /// contrôle de ses droits, n'a réussi pendant ce temps (5 min) : son client se reconnecte, au
    /// lieu d'attendre sans le savoir.
    pub give_up_after: Duration,
}

impl Default for ChangeHubSettings {
    fn default() -> Self {
        Self {
            fallback_interval: Duration::from_secs(30),
            probe_interval: Duration::from_secs(60),
            reconnect_delay: Duration::from_secs(2),
            settle_delay: Duration::from_secs(30),
            degraded_after: Duration::from_secs(60),
            give_up_after: Duration::from_secs(300),
        }
    }
}

/// Requête `LIVE` du nœud, une par table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feed {
    /// `mail_account` : messages, dossiers et volume. La seule qu'attend IMAP.
    Accounts,
    /// `mail_object_state` : identités, envois, absence et scripts.
    Objects,
}

/// État d'une requête `LIVE`.
#[derive(Debug)]
struct LiveState {
    /// Identifiant (UUID) de la requête en cours.
    query: Option<String>,
    /// Depuis quand elle n'est pas active (`None` : active).
    inactive_since: Option<Instant>,
}

/// Requêtes `LIVE` du nœud.
#[derive(Debug)]
struct Live {
    accounts: LiveState,
    objects: LiveState,
    /// Depuis quand un changement a pu manquer ; `None` : rien n'a manqué.
    stale_since: Option<Instant>,
}

impl Live {
    fn feed(&mut self, feed: Feed) -> &mut LiveState {
        match feed {
            Feed::Accounts => &mut self.accounts,
            Feed::Objects => &mut self.objects,
        }
    }

    fn all_active(&self) -> bool {
        self.accounts.inactive_since.is_none() && self.objects.inactive_since.is_none()
    }
}

/// Signal d'une session IMAP : plus haut numéro de modification reçu du compte, et époque
/// (avancée quand la requête est rouverte : tout doit être relu).
type Signal = (i64, u64);

/// Sessions IMAP d'un compte : identifiant et canal.
type Subscribers = Vec<(u64, watch::Sender<Signal>)>;

/// États JMAP d'un compte : numéro du dernier changement de chaque type, et volume.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountState {
    /// Dossiers.
    pub mailbox: i64,
    /// Messages.
    pub email: i64,
    /// Fils.
    pub thread: i64,
    /// Messages remis.
    pub delivery: i64,
    /// Identités d'envoi.
    pub identity: i64,
    /// Envois.
    pub submission: i64,
    /// Réponse d'absence.
    pub vacation: i64,
    /// Scripts Sieve.
    pub sieve: i64,
    /// Octets pris.
    pub used_bytes: i64,
    /// Limite propre au compte.
    pub quota_bytes: Option<i64>,
    /// Limite de son organisation, relue à intervalle régulier : rien ne l'annonce.
    pub default_quota_bytes: Option<i64>,
    /// Compte supprimé.
    pub gone: bool,
}

/// Compte suivi par des connexions JMAP.
struct Followed {
    id: MailRecordId,
    connections: usize,
    state: watch::Sender<AccountState>,
    /// Numéro de modification du dernier volume reçu.
    modseq: i64,
    /// Rang de sa réception ([`HubInner::received`]).
    received: u64,
}

/// Issue d'un contrôle des droits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rights {
    Allowed,
    Denied,
    /// La base n'a pas répondu.
    Unknown,
}

/// Dernier contrôle d'une session, et quand sa lecture a commencé.
type Verdict = (tokio::time::Instant, Rights);

/// Session dont les droits sont contrôlés, commune à ses connexions.
struct Watched {
    id: MailRecordId,
    connections: usize,
    verdict: watch::Sender<Option<Verdict>>,
}

/// Comptes qui ont un abonnement aux notifications, application fermée.
#[derive(Default)]
struct Pushes {
    /// Compte, et le balayage qui l'a vu en dernier.
    followed: HashMap<String, (MailRecordId, u64)>,
    sweep: u64,
    /// Parmi eux, ceux qui ont changé depuis la dernière prise.
    changed: HashSet<String>,
}

struct HubInner {
    settings: ChangeHubSettings,
    sessions: Mutex<HashMap<String, Subscribers>>,
    followed: Mutex<HashMap<String, Followed>>,
    watched: Mutex<HashMap<String, Watched>>,
    /// Sessions à contrôler sans attendre l'intervalle.
    doubted: Mutex<HashSet<String>>,
    doubt: Notify,
    pushes: Mutex<Pushes>,
    push: Notify,
    next_id: AtomicU64,
    live: Mutex<Live>,
    probe: [Notify; 2],
    /// Une relecture des comptes suivis est due.
    reread: Notify,
    /// Rang de la dernière notification : départage une notification et une relecture commencée
    /// avant elle.
    received: AtomicU64,
    notifications: AtomicU64,
    wakeups: AtomicU64,
    opened: AtomicU64,
    rereads: AtomicU64,
}

/// Changements des comptes du nœud, répartis en mémoire. Clonable : les clones partagent l'état.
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

/// Un verrou empoisonné ne contient que des canaux et des instants : il reste utilisable.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ChangeHub {
    /// Hub sans requête active (elles sont ouvertes par [`super::ChangesWorker`]).
    pub fn new(settings: ChangeHubSettings) -> Self {
        let now = Instant::now();
        let closed = || LiveState {
            query: None,
            inactive_since: Some(now),
        };
        Self {
            inner: Arc::new(HubInner {
                settings,
                sessions: Mutex::new(HashMap::new()),
                followed: Mutex::new(HashMap::new()),
                watched: Mutex::default(),
                doubted: Mutex::default(),
                doubt: Notify::new(),
                pushes: Mutex::default(),
                push: Notify::new(),
                next_id: AtomicU64::new(1),
                live: Mutex::new(Live {
                    accounts: closed(),
                    objects: closed(),
                    stale_since: Some(now),
                }),
                probe: [Notify::new(), Notify::new()],
                reread: Notify::new(),
                received: AtomicU64::new(0),
                notifications: AtomicU64::new(0),
                wakeups: AtomicU64::new(0),
                opened: AtomicU64::new(0),
                rereads: AtomicU64::new(0),
            }),
        }
    }

    /// Réglages.
    pub fn settings(&self) -> &ChangeHubSettings {
        &self.inner.settings
    }

    /// Abonne une session IMAP aux changements du compte `account` (`mail_account:<clé>`).
    pub fn subscribe(&self, account: &str) -> ChangeSubscription {
        let (sender, receiver) = watch::channel((0, 0));
        let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
        lock(&self.inner.sessions)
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
        let mut sessions = lock(&self.inner.sessions);
        if let Some(subscribers) = sessions.get_mut(account) {
            subscribers.retain(|(known, _)| *known != id);
            if subscribers.is_empty() {
                sessions.remove(account);
            }
        }
    }

    /// Suit les états JMAP du compte `account`. L'appelant lit ensuite les états en base et les
    /// remet au hub ([`Self::observe`]) : un changement entre les deux n'est pas perdu.
    pub(crate) fn follow(&self, id: &MailRecordId) -> StateSubscription {
        let account = id.to_sql();
        let mut followed = lock(&self.inner.followed);
        let entry = followed.entry(account.clone()).or_insert_with(|| Followed {
            id: id.clone(),
            connections: 0,
            state: watch::Sender::new(AccountState::default()),
            modseq: 0,
            received: 0,
        });
        entry.connections += 1;
        StateSubscription {
            hub: self.clone(),
            account,
            state: entry.state.subscribe(),
        }
    }

    fn unfollow(&self, account: &str) {
        let mut followed = lock(&self.inner.followed);
        if let Some(entry) = followed.get_mut(account) {
            entry.connections -= 1;
            if entry.connections == 0 {
                followed.remove(account);
            }
        }
    }

    /// Comptes suivis par des connexions JMAP.
    pub(super) fn followed(&self) -> Vec<MailRecordId> {
        let followed = lock(&self.inner.followed);
        followed.values().map(|entry| entry.id.clone()).collect()
    }

    /// Suit les droits d'une session (`auth_session:<clé>`), contrôlés par le worker.
    pub(crate) fn watch(&self, session: &MailRecordId) -> RightsSubscription {
        let name = session.to_sql();
        let mut watched = lock(&self.inner.watched);
        let entry = watched.entry(name.clone()).or_insert_with(|| Watched {
            id: session.clone(),
            connections: 0,
            verdict: watch::Sender::new(None),
        });
        entry.connections += 1;
        RightsSubscription {
            hub: self.clone(),
            session: name,
            verdict: entry.verdict.subscribe(),
        }
    }

    fn unwatch(&self, session: &str) {
        let mut watched = lock(&self.inner.watched);
        if let Some(entry) = watched.get_mut(session) {
            entry.connections -= 1;
            if entry.connections == 0 {
                watched.remove(session);
                lock(&self.inner.doubted).remove(session);
            }
        }
    }

    /// Sessions suivies.
    pub(super) fn watched(&self) -> Vec<MailRecordId> {
        let watched = lock(&self.inner.watched);
        watched.values().map(|entry| entry.id.clone()).collect()
    }

    /// Attend qu'une connexion doute de ses droits.
    pub(super) async fn doubted(&self) {
        self.inner.doubt.notified().await;
    }

    /// Sessions dont une connexion doute, prises.
    pub(super) fn take_doubted(&self) -> Vec<MailRecordId> {
        let watched = lock(&self.inner.watched);
        let doubted = std::mem::take(&mut *lock(&self.inner.doubted));
        let known = doubted.iter().filter_map(|name| watched.get(name));
        known.map(|entry| entry.id.clone()).collect()
    }

    /// Droits d'une session, lus par un contrôle commencé à `at`.
    pub(super) fn judged(&self, session: &str, at: tokio::time::Instant, rights: Rights) {
        if let Some(entry) = lock(&self.inner.watched).get(session) {
            entry.verdict.send_replace(Some((at, rights)));
        }
    }

    fn push_changed(&self, account: &str) {
        let mut pushes = lock(&self.inner.pushes);
        if pushes.followed.contains_key(account) {
            pushes.changed.insert(account.to_owned());
            self.inner.push.notify_one();
        }
    }

    /// Un abonnement du compte vient d'être prouvé : ses changements comptent, celui-ci compris.
    pub(crate) fn push_follow(&self, account: &MailRecordId) {
        self.push_seen(std::slice::from_ref(account));
        self.push_changed(&account.to_sql());
    }

    /// Commence un balayage des comptes à abonnement.
    pub(crate) fn push_sweep_begin(&self) {
        lock(&self.inner.pushes).sweep += 1;
    }

    /// Comptes à abonnement vus par le balayage en cours.
    pub(crate) fn push_seen(&self, accounts: &[MailRecordId]) {
        let mut pushes = lock(&self.inner.pushes);
        let sweep = pushes.sweep;
        let seen = accounts.iter().map(|id| (id.to_sql(), (id.clone(), sweep)));
        pushes.followed.extend(seen);
    }

    /// Fin du balayage : les comptes ni vus ni ajoutés depuis son début n'ont plus d'abonnement.
    pub(crate) fn push_sweep_end(&self) {
        let mut pushes = lock(&self.inner.pushes);
        let sweep = pushes.sweep;
        pushes.followed.retain(|_, (_, seen)| *seen == sweep);
    }

    /// Attend qu'un compte à abonnement change.
    pub(crate) async fn push_due(&self) {
        self.inner.push.notified().await;
    }

    /// Comptes à abonnement qui ont changé, pris.
    pub(crate) fn take_pushes(&self) -> Vec<MailRecordId> {
        let mut pushes = lock(&self.inner.pushes);
        let changed = std::mem::take(&mut pushes.changed);
        let known = changed.iter().filter_map(|name| pushes.followed.get(name));
        known.map(|(id, _)| id.clone()).collect()
    }

    /// Nombre de comptes à abonnement connus du nœud.
    pub(crate) fn push_followed(&self) -> usize {
        lock(&self.inner.pushes).followed.len()
    }

    /// Connexions abonnées sur ce nœud : sessions IMAP et connexions JMAP.
    pub fn subscriptions(&self) -> usize {
        let sessions: usize = lock(&self.inner.sessions).values().map(Vec::len).sum();
        let followed = lock(&self.inner.followed);
        sessions + followed.values().map(|f| f.connections).sum::<usize>()
    }

    /// Changement d'un compte reçu de sa requête `LIVE`.
    pub(super) fn notified(&self, account: &str, change: &AccountChange) {
        let received = self.count_notification();
        if let Some(modseq) = change.modseq {
            self.wake(account, modseq);
        }
        self.merge(account, change, received);
        self.push_changed(account);
    }

    /// Réveille les sessions IMAP du compte dont le numéro connu est plus petit que `modseq`.
    fn wake(&self, account: &str, modseq: i64) {
        let sessions = lock(&self.inner.sessions);
        for (_, sender) in sessions.get(account).into_iter().flatten() {
            let woken = sender.send_if_modified(|(known, _)| {
                let newer = modseq > *known;
                if newer {
                    *known = modseq;
                }
                newer
            });
            if woken {
                self.inner.wakeups.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Changement des identités, envois, absence ou scripts d'un compte. IMAP n'en est jamais
    /// réveillé.
    pub(super) fn objects_notified(&self, account: &str, change: &ObjectChange) {
        self.count_notification();
        self.merge_objects(account, change);
        self.push_changed(account);
    }

    /// Compte supprimé : ses connexions JMAP se ferment.
    pub(super) fn removed(&self, account: &str) {
        self.count_notification();
        self.update(account, |_, state| state.gone = true);
    }

    fn count_notification(&self) -> u64 {
        self.inner.notifications.fetch_add(1, Ordering::Relaxed);
        self.inner.received.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Rang à prendre **avant** une lecture en base, à rendre à [`Self::observe`].
    pub(crate) fn mark(&self) -> u64 {
        self.inner.received.load(Ordering::SeqCst)
    }

    /// États d'un compte lus en base par une lecture commencée à `mark` ; `None` : compte absent.
    pub(crate) fn observe(&self, account: &str, read: Option<&AccountRead>, mark: u64) {
        match read {
            Some(read) => {
                self.merge(account, &read.change, mark);
                if let Some(objects) = &read.objects {
                    self.merge_objects(account, objects);
                }
                self.update(account, |_, state| {
                    state.default_quota_bytes = read.default_quota;
                });
            }
            None => self.update(account, |_, state| state.gone = true),
        }
    }

    /// Les numéros ne font qu'avancer : le plus haut est gardé. Un volume, qui monte et descend,
    /// n'est remplacé que par un volume au moins aussi récent.
    fn merge(&self, account: &str, change: &AccountChange, received: u64) {
        self.update(account, |entry, state| {
            if let Some(states) = &change.states {
                state.mailbox = state.mailbox.max(states.mailbox);
                state.email = state.email.max(states.email);
                state.thread = state.thread.max(states.thread);
                state.delivery = state.delivery.max(states.delivery);
            }
            if let (Some(modseq), Some(used)) = (change.modseq, change.used_bytes) {
                if (modseq, received) >= (entry.modseq, entry.received) {
                    (entry.modseq, entry.received) = (modseq, received);
                    state.used_bytes = used;
                    state.quota_bytes = change.quota_bytes;
                }
            }
        });
    }

    fn merge_objects(&self, account: &str, change: &ObjectChange) {
        self.update(account, |_, state| {
            for (known, read) in [
                (&mut state.identity, change.identity),
                (&mut state.submission, change.submission),
                (&mut state.vacation, change.vacation),
                (&mut state.sieve, change.sieve),
            ] {
                *known = (*known).max(read.unwrap_or_default());
            }
        });
    }

    fn update(&self, account: &str, change: impl FnOnce(&mut Received, &mut AccountState)) {
        let mut followed = lock(&self.inner.followed);
        let Some(entry) = followed.get_mut(account) else {
            return;
        };
        let mut received = Received {
            modseq: entry.modseq,
            received: entry.received,
        };
        let woken = entry.state.send_if_modified(|state| {
            let known = *state;
            change(&mut received, state);
            *state != known
        });
        (entry.modseq, entry.received) = (received.modseq, received.received);
        if woken {
            self.inner.wakeups.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Réveille toutes les sessions IMAP (requête rouverte : des changements ont pu être manqués).
    pub(super) fn wake_all(&self) {
        for subscribers in lock(&self.inner.sessions).values() {
            for (_, sender) in subscribers {
                sender.send_modify(|(_, epoch)| *epoch = epoch.wrapping_add(1));
                self.inner.wakeups.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Vrai si la requête des comptes, la seule qu'attend IMAP, est active.
    pub fn is_live(&self) -> bool {
        lock(&self.inner.live).accounts.inactive_since.is_none()
    }

    /// Vrai si les deux requêtes sont actives.
    pub(super) fn all_live(&self) -> bool {
        lock(&self.inner.live).all_active()
    }

    /// Durée depuis laquelle une des requêtes n'est pas active, la plus longue (`None` : les deux
    /// sont actives).
    pub fn inactive_for(&self) -> Option<Duration> {
        let live = lock(&self.inner.live);
        let since = [live.accounts.inactive_since, live.objects.inactive_since];
        since.into_iter().flatten().min().map(|at| at.elapsed())
    }

    /// Durée depuis laquelle un changement a pu manquer aux connexions JMAP, ni requête `LIVE` ni
    /// relecture ne l'ayant rattrapé.
    pub fn stale_for(&self) -> Option<Duration> {
        let live = lock(&self.inner.live);
        live.stale_since.map(|since| since.elapsed())
    }

    /// Identifiant (UUID) d'une requête `LIVE` en cours, s'il y en a une.
    pub fn live_query(&self, feed: Feed) -> Option<String> {
        lock(&self.inner.live).feed(feed).query.clone()
    }

    /// Ouvertures réussies de la requête des comptes depuis le démarrage.
    pub fn generation(&self) -> u64 {
        self.inner.opened.load(Ordering::Relaxed)
    }

    /// Requête ouverte : ce qui a manqué pendant la coupure doit être relu.
    pub(super) fn opened(&self, feed: Feed, query: String) {
        {
            let mut live = lock(&self.inner.live);
            *live.feed(feed) = LiveState {
                query: Some(query),
                inactive_since: None,
            };
        }
        if feed == Feed::Accounts {
            self.inner.opened.fetch_add(1, Ordering::Relaxed);
            self.wake_all();
        }
        self.inner.reread.notify_one();
    }

    /// Requête perdue.
    pub(super) fn lost(&self, feed: Feed) {
        let now = Instant::now();
        let mut live = lock(&self.inner.live);
        let state = live.feed(feed);
        state.query = None;
        state.inactive_since.get_or_insert(now);
        live.stale_since.get_or_insert(now);
    }

    /// Relecture réussie de tous les comptes suivis, commencée à `started`, les deux requêtes étant
    /// alors actives ou non.
    pub(super) fn reread_done(&self, started: Instant, live_before: bool) {
        self.inner.rereads.fetch_add(1, Ordering::Relaxed);
        let mut live = lock(&self.inner.live);
        live.stale_since = (!(live_before && live.all_active())).then_some(started);
    }

    /// Attend une demande de relecture.
    pub(super) async fn reread_due(&self) {
        self.inner.reread.notified().await;
    }

    /// Demande au worker de vérifier tout de suite que ses requêtes sont toujours enregistrées par
    /// la base (sinon il les rouvre).
    pub fn probe_live(&self) {
        for probe in &self.inner.probe {
            probe.notify_one();
        }
    }

    pub(super) async fn probe_due(&self, feed: Feed) {
        let [accounts, objects] = &self.inner.probe;
        match feed {
            Feed::Accounts => accounts.notified().await,
            Feed::Objects => objects.notified().await,
        }
    }

    /// Mesures du hub (aucun compte) : notifications reçues, réveils, ouvertures de la requête des
    /// comptes, requêtes actives, relectures, connexions abonnées.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let read = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
        let inner = &self.inner;
        let objects = lock(&inner.live).objects.inactive_since.is_none();
        [
            ("changes.notifications", read(&inner.notifications)),
            ("changes.wakeups", read(&inner.wakeups)),
            ("changes.live_opened", self.generation()),
            ("changes.live", u64::from(self.is_live())),
            ("changes.objects_live", u64::from(objects)),
            ("changes.rereads", read(&inner.rereads)),
            (
                "changes.subscriptions",
                u64::try_from(self.subscriptions()).unwrap_or(u64::MAX),
            ),
        ]
        .map(|(name, count)| (name.to_string(), count))
        .into()
    }
}

/// Numéro et rang du dernier volume reçu d'un compte suivi.
struct Received {
    modseq: i64,
    received: u64,
}

/// Abonnement d'une session IMAP aux changements de son compte ; retiré du hub à la libération.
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

/// Suivi des états JMAP d'un compte ; retiré du hub à la libération.
pub struct StateSubscription {
    hub: ChangeHub,
    account: String,
    state: watch::Receiver<AccountState>,
}

impl StateSubscription {
    /// États connus du compte.
    pub(crate) fn state(&mut self) -> AccountState {
        *self.state.borrow_and_update()
    }

    /// Attend que les états changent. Sans perte si l'attente est abandonnée.
    pub(crate) async fn changed(&mut self) {
        if self.state.changed().await.is_err() {
            // Canal fermé : impossible tant que l'abonnement vit (le hub garde l'émetteur)
            std::future::pending::<()>().await;
        }
    }

    /// Hub de l'abonnement.
    pub(crate) fn hub(&self) -> &ChangeHub {
        &self.hub
    }
}

impl Drop for StateSubscription {
    fn drop(&mut self) {
        self.hub.unfollow(&self.account);
    }
}

/// Suivi des droits d'une session ; retiré du hub à la libération.
pub(crate) struct RightsSubscription {
    hub: ChangeHub,
    session: String,
    verdict: watch::Receiver<Option<Verdict>>,
}

impl RightsSubscription {
    /// Prochain contrôle. Sans perte si l'attente est abandonnée.
    pub(crate) async fn next(&mut self) -> Verdict {
        loop {
            if self.verdict.changed().await.is_err() {
                // Canal fermé : impossible tant que l'abonnement vit (le hub garde l'émetteur)
                std::future::pending::<()>().await;
            }
            if let Some(verdict) = *self.verdict.borrow_and_update() {
                return verdict;
            }
        }
    }

    /// Demande un contrôle sans attendre l'intervalle.
    pub(crate) fn doubt(&self) {
        lock(&self.hub.inner.doubted).insert(self.session.clone());
        self.hub.inner.doubt.notify_one();
    }
}

impl Drop for RightsSubscription {
    fn drop(&mut self) {
        self.hub.unwatch(&self.session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::MailStates;

    fn change(modseq: i64) -> AccountChange {
        AccountChange {
            modseq: Some(modseq),
            ..AccountChange::default()
        }
    }

    #[tokio::test]
    async fn sessions_of_the_account_keep_only_the_highest_number() {
        let hub = ChangeHub::default();
        let notify = |modseq| hub.notified("mail_account:jean", &change(modseq));
        let mut jean = hub.subscribe("mail_account:jean");
        let other = hub.subscribe("mail_account:marie");
        assert_eq!(hub.subscriptions(), 2);
        assert!(!jean.has_changed());
        notify(5);
        notify(3);
        notify(7);
        assert!(jean.has_changed());
        assert!(!other.has_changed());
        jean.changed().await;
        assert!(jean.take(6));
        assert!(!jean.has_changed());
        notify(8);
        // Numéro déjà couvert par la vue (écriture de la session) : aucune lecture
        assert!(!jean.take(8));
        // Numéro déjà connu : aucun réveil
        notify(7);
        assert!(!jean.has_changed());
        // Identités, envois, absence, scripts : jamais pour IMAP
        let objects = ObjectChange {
            identity: Some(4),
            ..ObjectChange::default()
        };
        hub.objects_notified("mail_account:jean", &objects);
        hub.opened(Feed::Objects, "o".into());
        assert!(!jean.has_changed() && !other.has_changed());
        hub.opened(Feed::Accounts, "a".into());
        assert!(jean.has_changed() && other.has_changed());
        // Requête rouverte : relecture même sans numéro nouveau
        assert!(jean.take(100));
        assert!(!jean.take(100));
        drop(other);
        assert_eq!(hub.subscriptions(), 1);
        assert_eq!(hub.snapshot()["changes.notifications"], 6);
    }

    #[tokio::test]
    async fn only_accounts_with_a_subscription_wake_the_sender() {
        let hub = ChangeHub::default();
        let id = |key: &str| MailRecordId::new("mail_account", key);
        let taken = || {
            let mut taken: Vec<String> = hub.take_pushes().iter().map(ToSql::to_sql).collect();
            taken.sort();
            taken
        };
        hub.notified("mail_account:a", &change(1));
        assert!(taken().is_empty());
        hub.push_sweep_begin();
        hub.push_seen(&[id("a"), id("b")]);
        hub.push_sweep_end();
        hub.notified("mail_account:a", &change(2));
        hub.notified("mail_account:a", &change(3));
        hub.notified("mail_account:c", &change(3));
        hub.push_due().await;
        assert_eq!(taken(), ["mail_account:a"]);
        assert!(taken().is_empty());
        // `c` est prouvé pendant un balayage qui ne le voit pas ; `b` n'a plus d'abonnement
        hub.push_sweep_begin();
        hub.push_follow(&id("c"));
        hub.push_seen(&[id("a")]);
        hub.push_sweep_end();
        assert_eq!(
            (hub.push_followed(), taken()),
            (2, vec!["mail_account:c".to_owned()])
        );
        hub.notified("mail_account:b", &change(9));
        assert!(taken().is_empty());
    }

    #[test]
    fn a_late_reading_never_takes_a_state_back() {
        let hub = ChangeHub::default();
        let mut jean = hub.follow(&MailRecordId::new("mail_account", "jean"));
        let full = |modseq, email, used| AccountChange {
            modseq: Some(modseq),
            states: Some(MailStates {
                email,
                ..MailStates::default()
            }),
            used_bytes: Some(used),
            quota_bytes: Some(1_000),
        };
        let before = hub.mark();
        hub.notified("mail_account:jean", &full(5, 5, 50));
        // Lecture commencée avant la notification, finie après elle
        for late in [full(4, 4, 40), full(5, 5, 10)] {
            let late = AccountRead {
                change: late,
                ..AccountRead::default()
            };
            hub.observe("mail_account:jean", Some(&late), before);
        }
        let state = jean.state();
        assert_eq!((state.email, state.used_bytes), (5, 50));
        // Limite ou volume changés sans numéro nouveau : la notification suivante compte
        hub.notified("mail_account:jean", &full(5, 5, 45));
        assert_eq!(jean.state().used_bytes, 45);
        let objects = ObjectChange {
            sieve: Some(3),
            ..ObjectChange::default()
        };
        hub.objects_notified("mail_account:jean", &objects);
        hub.objects_notified("mail_account:jean", &ObjectChange::default());
        assert_eq!(jean.state().sieve, 3);
        // Rien pour un autre compte
        hub.removed("mail_account:marie");
        assert!(!jean.state().gone);
        let other = hub.follow(&MailRecordId::new("mail_account", "jean"));
        hub.observe("mail_account:jean", None, hub.mark());
        assert!(jean.state().gone);
        drop(jean);
        assert_eq!(hub.followed().len(), 1);
        drop(other);
        assert!(hub.followed().is_empty() && hub.subscriptions() == 0);
    }

    #[tokio::test]
    async fn a_verdict_reaches_every_connection_of_its_session_only() {
        let hub = ChangeHub::default();
        let id = |key| MailRecordId::new("auth_session", key);
        let (mut one, mut two) = (hub.watch(&id("a")), hub.watch(&id("a")));
        let mut other = hub.watch(&id("b"));
        assert_eq!(hub.watched().len(), 2);
        one.doubt();
        two.doubt();
        hub.doubted().await;
        assert_eq!(hub.take_doubted(), [id("a")]);
        assert!(hub.take_doubted().is_empty());
        let at = tokio::time::Instant::now();
        hub.judged("auth_session:a", at, Rights::Denied);
        for connection in [&mut one, &mut two] {
            assert_eq!(connection.next().await, (at, Rights::Denied));
        }
        assert!(!other.verdict.has_changed().unwrap_or(true));
        // Une connexion neuve n'hérite d'aucun contrôle passé
        assert!(!hub.watch(&id("a")).verdict.has_changed().unwrap_or(true));
        hub.judged("auth_session:b", at, Rights::Allowed);
        assert_eq!(other.next().await, (at, Rights::Allowed));
        // Doute d'une connexion partie : rien à contrôler
        two.doubt();
        drop((one, two, other));
        assert!(hub.watched().is_empty() && hub.take_doubted().is_empty());
    }

    #[test]
    fn what_may_be_missing_is_known_until_a_full_reading() {
        let hub = ChangeHub::default();
        assert!(hub.stale_for().is_some() && !hub.is_live());
        let read = |live| hub.reread_done(Instant::now(), live);
        hub.opened(Feed::Accounts, "a".into());
        assert!(hub.is_live() && !hub.all_live());
        read(hub.all_live());
        assert!(hub.stale_for().is_some());
        // Requête ouverte pendant la relecture : ce qu'elle a manqué reste à relire
        let live_before = hub.all_live();
        hub.opened(Feed::Objects, "o".into());
        read(live_before);
        assert!(hub.stale_for().is_some() && hub.inactive_for().is_none());
        read(hub.all_live());
        assert!(hub.stale_for().is_none());
        assert_eq!(hub.live_query(Feed::Objects).as_deref(), Some("o"));
        hub.lost(Feed::Objects);
        assert!(hub.is_live() && hub.inactive_for().is_some());
        assert!(hub.stale_for().is_some() && hub.live_query(Feed::Objects).is_none());
    }
}
