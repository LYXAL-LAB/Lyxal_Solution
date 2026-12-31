// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications d'une connexion JMAP ouverte (RFC 8620 §7, RFC 8887 §4.3.5 ; sous-lot 12h), sans
//! HTTP : l'hôte écrit ce que [`Follower::next`] rend.
//!
//! * Le hub du nœud ([`crate::changes`]) remet les numéros : aucune lecture par changement.
//! * Une remise change plusieurs types : les changements sont attendus [`GROUPING`], puis envoyés
//!   ensemble, un message par [`SPACING`] au plus. Seul le dernier état compte, il n'y a pas de
//!   file.
//! * Les droits sont contrôlés au nom de la personne à intervalle régulier. Refusés, ils le sont une
//!   seconde fois avec un jeton renouvelé : des droits changés mais encore suffisants ne ferment
//!   rien. Les connexions d'une même session partagent un seul contrôle.

mod states;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, PoisonError, Weak};
use std::time::Duration;

use async_trait::async_trait;
use lyxal_mail_proto::jmap::core::error::MethodError;
pub use lyxal_mail_proto::jmap::core::push::{
    ping_event, state_event, EventSourceParameters, PushTypes, StateChange,
};
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_surreal::{SurrealPool, ToSql};
use tokio::sync::{Mutex, Semaphore};
use tokio::task::{JoinError, JoinSet};
use tokio::time::Instant;

use super::error::method_error;
use super::MailJmap;
use crate::changes::{ChangeHub, StateSubscription};
use crate::login::LoginRefusal;
use crate::models::{ChangeStatesParams, MailRecordId};
use states::States;

/// Attente qui regroupe les changements d'une même remise.
const GROUPING: Duration = Duration::from_millis(100);
/// Temps entre deux messages d'une connexion au moins.
const SPACING: Duration = Duration::from_secs(1);
/// Réponse de la base à un contrôle ; au-delà, elle est injoignable.
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);

/// Contrôles en même temps sur le nœud : une base lente ne reçoit pas ceux de toutes les connexions à
/// la fois, qui prendraient les sessions des autres protocoles.
const CHECKS_AT_ONCE: usize = 16;

/// Personne connectée. Une connexion attend presque tout le temps : elle ne garde pas de session de
/// base, elle en demande une à chaque usage.
#[async_trait]
pub trait Person: Send + Sync {
    /// Session de base au nom de la personne. `renew` : ses droits ont pu changer, un nouveau jeton
    /// est demandé.
    async fn client(&self, renew: bool) -> Result<SurrealPool, LoginRefusal>;
    /// Session de la connexion (`auth_session:<clé>`), la même après un renouvellement. Deux
    /// connexions de la même ont les mêmes droits ; deux sessions d'un même mot de passe, non :
    /// l'une peut être révoquée ou expirer sans l'autre.
    fn session(&self) -> String;
}

/// Ce qui arrive à une connexion.
#[derive(Debug)]
pub enum PushEvent {
    /// États à envoyer.
    Changed {
        /// États changés, sans `pushState`.
        change: StateChange,
        /// Identifiant de l'ensemble.
        id: String,
        /// Temps depuis le premier changement regroupé.
        waited: Duration,
    },
    /// Les droits viennent d'être confirmés.
    Confirmed,
    /// Ils n'ont pas pu l'être : base ou clés injoignables. La connexion attend encore.
    Unconfirmed,
    /// La connexion doit se fermer.
    End(PushEnd),
}

/// Pourquoi une connexion se ferme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushEnd {
    /// Droit perdu : mot de passe révoqué, personne désactivée, permission retirée, compte supprimé.
    Denied,
    /// La base n'a pas pu confirmer les droits, ou des changements ont pu manquer, pendant trop
    /// longtemps.
    Unreachable,
}

/// Issue d'un contrôle des droits.
enum Check {
    Allowed(Confirmation),
    Denied,
    Unavailable,
}

/// Droits confirmés.
#[derive(Clone, Copy)]
struct Confirmation {
    at: Instant,
    /// Limite de l'organisation.
    default_quota: Option<i64>,
}

/// Dernière confirmation, commune aux connexions d'une même session sur un même compte.
type SharedCheck = Mutex<Option<Confirmation>>;

/// Contrôles du nœud.
pub(super) struct Checks {
    /// Par session et compte, tant qu'une connexion les suit.
    shared: std::sync::Mutex<HashMap<(String, String), Weak<SharedCheck>>>,
    turns: Semaphore,
}

impl Default for Checks {
    fn default() -> Self {
        Self {
            shared: std::sync::Mutex::default(),
            turns: Semaphore::new(CHECKS_AT_ONCE),
        }
    }
}

impl Checks {
    fn of(&self, session: String, account: String) -> Arc<SharedCheck> {
        let mut all = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|_, shared| shared.strong_count() > 0);
        let shared = all.entry((session, account)).or_default();
        shared.upgrade().unwrap_or_else(|| {
            let new = Arc::new(SharedCheck::default());
            *shared = Arc::downgrade(&new);
            new
        })
    }
}

/// Notifications d'une connexion, pour un compte dont le titulaire a été contrôlé.
pub struct Follower {
    mail: MailJmap,
    account: Id,
    record: MailRecordId,
    subscription: StateSubscription,
    default_quota: Option<i64>,
    /// Types voulus ; `None` : notifications coupées.
    types: Option<PushTypes>,
    /// États que le client connaît ; `None` s'il n'en connaît aucun.
    known: Option<States>,
    /// Premier changement pas encore envoyé, et quand l'envoyer.
    due: Option<(Instant, Instant)>,
    last_sent: Option<Instant>,
    person: Arc<dyn Person>,
    /// Contrôle partagé avec les autres connexions de la même session.
    shared: Arc<SharedCheck>,
    /// Contrôle en cours, un au plus. Il avance seul : gardé par une connexion que son client ne lit
    /// plus, il retiendrait ceux de la même session et sa place parmi [`CHECKS_AT_ONCE`]. Abandonné
    /// avec la connexion.
    checking: JoinSet<Check>,
    next_check: Instant,
    /// Une confirmation partagée d'avant cet instant ne suffit pas.
    since: Instant,
    /// Dernière confirmation des droits.
    confirmed: Instant,
}

impl MailJmap {
    /// Suit les changements du compte de `person` ; `None` si elle n'en a pas ici.
    ///
    /// # Errors
    ///
    /// `serverUnavailable` ou `serverFail` : la base n'a pas pu répondre.
    pub async fn follow(
        &self,
        hub: &ChangeHub,
        user: SurrealPool,
        person: Arc<dyn Person>,
    ) -> Result<Option<Follower>, MethodError> {
        let Some((account, grant)) = self.grant(user).await? else {
            return Ok(None);
        };
        // Suivi d'abord, lecture ensuite : un changement entre les deux n'est pas perdu
        let record = grant.account().clone();
        let subscription = hub.follow(&record);
        let mark = hub.mark();
        let params = ChangeStatesParams {
            accounts: vec![record.clone()],
        };
        let read = self.0.store.change_states(params).await;
        let read = read.map_err(method_error)?.by_account();
        let name = record.to_sql();
        let found = read.get(&name);
        hub.observe(&name, found.map(|(c, o)| (c, o.as_ref())), mark);
        // Contrôles des connexions ouvertes ensemble étalés sur tout l'intervalle
        let now = Instant::now();
        let interval = hub.settings().fallback_interval;
        Ok(Some(Follower {
            mail: self.clone(),
            account,
            record,
            subscription,
            default_quota: grant.default_quota_bytes(),
            types: None,
            known: None,
            due: None,
            last_sent: None,
            shared: self.0.checks.of(person.session(), name),
            person,
            checking: JoinSet::new(),
            next_check: now + interval.mul_f64(fastrand::f64()),
            since: now,
            confirmed: now,
        }))
    }
}

impl Follower {
    /// Compte suivi : `mail_account:<clé>`.
    pub fn account(&self) -> String {
        self.record.to_sql()
    }

    /// Personne suivie, pour répondre à ses requêtes sur la même connexion.
    pub fn person(&self) -> Arc<dyn Person> {
        self.person.clone()
    }

    /// Active les notifications de ces types. `since` : identifiant que le client a gardé ;
    /// différent, ou illisible, un changement est rendu aussitôt. Sinon, rend l'identifiant des
    /// états présents, à donner au client.
    pub fn enable(&mut self, types: PushTypes, since: Option<&str>) -> Option<String> {
        let now = self.states();
        self.known = match since {
            Some(id) => States::parse(id),
            None => Some(now),
        };
        self.types = Some(types);
        self.due = None;
        if self.pending(&now).is_empty() {
            self.known = Some(now);
            return Some(now.id());
        }
        let at = Instant::now();
        self.due = Some((at, at));
        None
    }

    /// Coupe les notifications ; les droits restent contrôlés.
    pub fn disable(&mut self) {
        self.types = None;
        self.due = None;
    }

    /// Contrôle les droits sans attendre l'intervalle.
    pub fn check_now(&mut self) {
        self.next_check = Instant::now();
        self.since = self.next_check;
    }

    fn states(&mut self) -> States {
        States::of(&self.subscription.state(), self.default_quota)
    }

    /// Changements voulus et pas encore envoyés.
    fn pending(&self, now: &States) -> BTreeMap<&'static str, String> {
        let filters = self.mail.0.filters;
        let types = self.types.as_ref();
        types.map_or_else(BTreeMap::new, |types| {
            now.changed(self.known.as_ref(), types, filters)
        })
    }

    /// Attend ce qui arrive ensuite. Sans perte si l'attente est abandonnée.
    pub async fn next(&mut self) -> PushEvent {
        loop {
            let state = self.subscription.state();
            if state.gone {
                return PushEvent::End(PushEnd::Denied);
            }
            let states = States::of(&state, self.default_quota);
            let changed = self.pending(&states);
            if changed.is_empty() {
                // Rien, ou un volume revenu à ce que le client connaît
                self.due = None;
            } else {
                let now = Instant::now();
                let (since, due) = *self.due.get_or_insert_with(|| {
                    let grouped = now + GROUPING;
                    let spaced = self.last_sent.map(|sent| sent + SPACING);
                    (now, spaced.map_or(grouped, |at| at.max(grouped)))
                });
                if due <= now {
                    self.due = None;
                    self.last_sent = Some(now);
                    self.known = Some(states);
                    return PushEvent::Changed {
                        change: StateChange {
                            changed: BTreeMap::from([(self.account.clone(), changed)]),
                            push_state: None,
                        },
                        id: states.id(),
                        waited: now - since,
                    };
                }
            }
            tokio::select! {
                Some(check) = self.checking.join_next() => {
                    if let Some(event) = self.checked(ended(check)) {
                        return event;
                    }
                }
                () = tokio::time::sleep_until(self.next_check), if self.checking.is_empty() => {
                    self.next_check = Instant::now() + self.interval();
                    self.checking.spawn(check(
                        self.mail.clone(),
                        self.person(),
                        self.record.clone(),
                        self.shared.clone(),
                        self.since,
                    ));
                }
                () = until(self.due.map(|(_, at)| at)) => {}
                () = self.subscription.changed() => {}
            }
        }
    }

    fn interval(&self) -> Duration {
        self.subscription.hub().settings().fallback_interval
    }

    fn checked(&mut self, check: Check) -> Option<PushEvent> {
        let hub = self.subscription.hub();
        let limit = hub.settings().give_up_after;
        let missed = hub.stale_for().is_some_and(|stale| stale > limit);
        match check {
            Check::Denied => Some(PushEvent::End(PushEnd::Denied)),
            _ if missed => Some(PushEvent::End(PushEnd::Unreachable)),
            Check::Unavailable => {
                if self.confirmed.elapsed() > limit {
                    return Some(PushEvent::End(PushEnd::Unreachable));
                }
                Some(PushEvent::Unconfirmed)
            }
            Check::Allowed(Confirmation { at, default_quota }) => {
                self.default_quota = default_quota;
                self.confirmed = at;
                if at < self.since {
                    // Un doute est né depuis : un autre contrôle suit aussitôt
                    return None;
                }
                self.since = at;
                // Confirmation d'une autre connexion : l'intervalle part d'elle
                self.next_check = self.next_check.min(at + self.interval());
                Some(PushEvent::Confirmed)
            }
        }
    }
}

/// Contrôle les droits de `person` sur le compte `record`, sans jamais durer. Une confirmation
/// obtenue après `since` par une autre connexion de la même session suffit ; un refus, jamais :
/// chaque connexion s'assure du sien.
async fn check(
    mail: MailJmap,
    person: Arc<dyn Person>,
    record: MailRecordId,
    shared: Arc<SharedCheck>,
    since: Instant,
) -> Check {
    let work = async {
        let mut shared = shared.lock().await;
        if let Some(confirmation) = shared.filter(|last| last.at > since) {
            return Check::Allowed(confirmation);
        }
        let _turn = mail.0.checks.turns.acquire().await;
        // Instant d'avant la lecture : jamais plus récent que ce qu'elle a vu
        let at = Instant::now();
        for renew in [false, true] {
            let user = match person.client(renew).await {
                Ok(user) => user,
                Err(LoginRefusal::Unavailable | LoginRefusal::Full) => return Check::Unavailable,
                Err(_) => return Check::Denied,
            };
            match mail.grant(user).await {
                Ok(Some((_, grant))) if *grant.account() == record => {
                    let default_quota = grant.default_quota_bytes();
                    return Check::Allowed(*shared.insert(Confirmation { at, default_quota }));
                }
                // Peut-être des droits changés : second essai avec un jeton neuf
                Ok(_) => {}
                Err(_) => return Check::Unavailable,
            }
        }
        Check::Denied
    };
    let check = tokio::time::timeout(CHECK_TIMEOUT, work).await;
    check.unwrap_or(Check::Unavailable)
}

/// Issue d'un contrôle fini. Interrompu, il n'a rien confirmé.
fn ended(check: Result<Check, JoinError>) -> Check {
    check.unwrap_or_else(|error| {
        tracing::error!(%error, "JMAP : contrôle des droits interrompu");
        Check::Unavailable
    })
}

/// Attend `at` ; toujours sans instant.
async fn until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at).await,
        None => std::future::pending().await,
    }
}
