// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications d'une connexion JMAP ouverte (RFC 8620 §7, RFC 8887 §4.3.5 ; sous-lot 12h), sans
//! HTTP : l'hôte écrit ce que [`Follower::next`] rend.
//!
//! * Le hub du nœud ([`crate::changes`]) remet les numéros : aucune lecture par changement.
//! * Une remise change plusieurs types : les changements sont attendus [`GROUPING`], puis envoyés
//!   ensemble, un message par [`SPACING`] au plus. Seul le dernier état compte, il n'y a pas de
//!   file.
//! * Les droits de toutes les sessions du nœud sont contrôlés ensemble, à intervalle régulier, par
//!   le worker du hub : une connexion n'attend que l'issue.

mod states;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use lyxal_jmap::error::MethodError;
use lyxal_jmap::push::{PushTypes, StateChange};
use lyxal_jmap::types::Id;
use lyxal_surreal::{SurrealPool, ToSql};
use tokio::time::Instant;

use super::error::method_error;
use super::MailJmap;
use crate::changes::{ChangeHub, Rights, RightsSubscription, StateSubscription};
use crate::login::LoginRefusal;
use crate::models::{ChangeStatesParams, MailRecordId};
use states::States;
pub(crate) use states::{served, since};

/// Attente qui regroupe les changements d'une même remise.
const GROUPING: Duration = Duration::from_millis(100);
/// Temps entre deux messages d'une connexion au moins.
const SPACING: Duration = Duration::from_secs(1);
/// Réponse à un doute au plus : au-delà, les droits sont invérifiables.
const DOUBT_TIMEOUT: Duration = Duration::from_secs(15);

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
    fn session(&self) -> MailRecordId;
    /// Mot de passe d'application de la connexion.
    fn credential(&self) -> MailRecordId;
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

/// Notifications d'une connexion, pour un compte dont le titulaire a été contrôlé.
pub struct Follower {
    mail: MailJmap,
    account: Id,
    record: MailRecordId,
    subscription: StateSubscription,
    rights: RightsSubscription,
    /// Types voulus ; `None` : notifications coupées.
    types: Option<PushTypes>,
    /// États que le client connaît ; `None` s'il n'en connaît aucun.
    known: Option<States>,
    /// Premier changement pas encore envoyé, et quand l'envoyer.
    due: Option<(Instant, Instant)>,
    last_sent: Option<Instant>,
    person: Arc<dyn Person>,
    /// Depuis quand les droits sont en doute : un contrôle commencé avant ne suffit pas.
    doubted: Option<Instant>,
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
        let rights = hub.watch(&person.session());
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
        hub.observe(&name, read.get(&name), mark);
        Ok(Some(Follower {
            mail: self.clone(),
            account,
            record,
            subscription,
            rights,
            types: None,
            known: None,
            due: None,
            last_sent: None,
            person,
            doubted: None,
            confirmed: Instant::now(),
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
        self.doubted = Some(Instant::now());
        self.rights.doubt();
    }

    fn states(&mut self) -> States {
        States::of(&self.subscription.state())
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
            let states = States::of(&state);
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
            let limit = self.hub().settings().give_up_after;
            let doubt = self.doubted.map(|since| since + DOUBT_TIMEOUT);
            tokio::select! {
                (at, rights) = self.rights.next() => {
                    if let Some(event) = self.judged(at, rights) {
                        return event;
                    }
                }
                () = until(doubt) => {
                    self.doubted = None;
                    return PushEvent::Unconfirmed;
                }
                () = tokio::time::sleep_until(self.confirmed + limit) => {
                    return PushEvent::End(PushEnd::Unreachable);
                }
                () = until(self.due.map(|(_, at)| at)) => {}
                () = self.subscription.changed() => {}
            }
        }
    }

    fn hub(&self) -> &ChangeHub {
        self.subscription.hub()
    }

    /// Issue d'un contrôle commencé à `at`.
    fn judged(&mut self, at: Instant, rights: Rights) -> Option<PushEvent> {
        let limit = self.hub().settings().give_up_after;
        let missed = self.hub().stale_for().is_some_and(|stale| stale > limit);
        match rights {
            Rights::Denied => Some(PushEvent::End(PushEnd::Denied)),
            _ if missed => Some(PushEvent::End(PushEnd::Unreachable)),
            Rights::Unknown => {
                self.doubted = None;
                Some(PushEvent::Unconfirmed)
            }
            Rights::Allowed => {
                self.confirmed = at;
                if self.doubted.is_some_and(|since| at < since) {
                    // Un doute est né depuis : un autre contrôle suit
                    return None;
                }
                self.doubted = None;
                Some(PushEvent::Confirmed)
            }
        }
    }
}

/// Attend `at` ; toujours sans instant.
async fn until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at).await,
        None => std::future::pending().await,
    }
}
