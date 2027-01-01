// SPDX-License-Identifier: AGPL-3.0-only

//! Connexions de notification, communes à EventSource et à WebSocket : ouverture, places et fin.
//! Le suivi lui-même est dans `lyxal_mail::jmap::push`.
//!
//! Une ouverture coûte une vérification de mot de passe et des lectures. Après un redémarrage, tous
//! les clients reviennent ensemble : [`OPENINGS`] ouvertures avancent à la fois, les suivantes
//! attendent un peu, puis reçoivent `503` et une attente tirée au hasard, pour ne pas revenir
//! ensemble une seconde fois.

use super::error::JmapError;
use super::JmapSite;
use crate::config::JmapSection;
use crate::login::UserSession;
use crate::web::metrics::WebMetrics;
use crate::web::Link;
use async_trait::async_trait;
use axum::http::HeaderMap;
use lyxal_mail::changes::ChangeHub;
use lyxal_mail::jmap::push::{Follower, Person, PushEnd};
use lyxal_mail::login::LoginRefusal;
use lyxal_mail::models::MailRecordId;
use lyxal_mail::net::{
    AccountGuard, AccountLimits, ConnectionLimiter, InFlight, MemoryBudget, MemoryClass,
    MemoryReservation, MEMORY_GRANULE,
};
use lyxal_surreal::SurrealPool;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Semaphore};

/// Ouvertures en même temps sur le nœud.
const OPENINGS: usize = 16;
/// Attente d'une ouverture au plus.
const OPENING_WAIT: Duration = Duration::from_secs(5);
/// Durée d'une ouverture au plus : une base qui ne répond pas ne garde pas la place des autres.
const OPENING_TIMEOUT: Duration = Duration::from_secs(20);
/// Attente demandée, en secondes : assez large pour étaler une vague.
const RETRY_SECONDS: std::ops::RangeInclusive<u64> = 5..=60;

/// Attente demandée, tirée au hasard.
pub(super) fn retry() -> Duration {
    Duration::from_secs(fastrand::u64(RETRY_SECONDS))
}

/// Sorte de connexion.
#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    EventSource,
    WebSocket,
}

/// Pourquoi une connexion s'est fermée.
#[derive(Clone, Copy, Debug)]
pub(super) enum Cause {
    /// Client parti, ou qui a demandé la fermeture.
    Client,
    /// Client qui ne répond plus.
    Silent,
    /// Client qui ne suit pas le protocole, ou envoie trop.
    Fault,
    /// Droits perdus.
    Denied,
    /// Droits ou changements invérifiables trop longtemps.
    Unreachable,
    /// Nœud qui s'arrête.
    Stopped,
    /// `closeafter=state`.
    Finished,
}

impl Cause {
    fn name(self) -> &'static str {
        match self {
            Self::Client => "push.ended.client",
            Self::Silent => "push.ended.silent",
            Self::Fault => "push.ended.fault",
            Self::Denied => "push.ended.denied",
            Self::Unreachable => "push.ended.unreachable",
            Self::Stopped => "push.ended.stopped",
            Self::Finished => "push.ended.finished",
        }
    }
}

impl From<PushEnd> for Cause {
    fn from(end: PushEnd) -> Self {
        match end {
            PushEnd::Denied => Self::Denied,
            PushEnd::Unreachable => Self::Unreachable,
        }
    }
}

/// Notifications du nœud.
pub(super) struct Push {
    pub(super) hub: ChangeHub,
    accounts: Arc<AccountLimits>,
    people: Arc<AccountLimits>,
    node: ConnectionLimiter,
    opening: Semaphore,
    metrics: Arc<WebMetrics>,
    budget: MemoryBudget,
}

/// Place d'une connexion ouverte : tout est rendu à sa libération, quelle que soit sa fin.
pub(super) struct Place {
    cause: Cause,
    metrics: Arc<WebMetrics>,
    _node: InFlight,
    _person: AccountGuard,
    _memory: MemoryReservation,
}

impl Place {
    pub(super) fn end(&mut self, cause: Cause) {
        self.cause = cause;
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.metrics.count(self.cause.name(), 1);
    }
}

/// Connexion de notification ouverte.
pub(super) struct Opened {
    pub(super) follower: Follower,
    pub(super) place: Place,
    /// Place du compte.
    pub(super) guard: AccountGuard,
    /// Personne connectée.
    pub(super) identity: String,
}

/// Session d'un mot de passe d'application, contrôlée et renouvelée pendant la connexion. Sa
/// session de base n'est pas gardée entre deux usages.
struct Connected {
    id: MailRecordId,
    app_password: MailRecordId,
    session: Mutex<UserSession>,
}

#[async_trait]
impl Person for Connected {
    async fn client(&self, renew: bool) -> Result<SurrealPool, LoginRefusal> {
        let mut session = self.session.lock().await;
        let client = if renew {
            session.renewed().await
        } else {
            session.client().await
        };
        session.release();
        client
    }

    fn session(&self) -> MailRecordId {
        self.id.clone()
    }

    fn credential(&self) -> MailRecordId {
        self.app_password.clone()
    }
}

impl Push {
    pub(super) fn new(
        section: &JmapSection,
        hub: ChangeHub,
        budget: MemoryBudget,
        metrics: Arc<WebMetrics>,
    ) -> Self {
        let limits = |max| Arc::new(AccountLimits::new(max, u32::MAX));
        Self {
            hub,
            accounts: limits(section.streams_per_account),
            people: limits(section.streams_per_person),
            node: ConnectionLimiter::new(section.streams_per_node),
            opening: Semaphore::new(OPENINGS),
            metrics,
            budget,
        }
    }

    /// Connexions ouvertes.
    pub(super) fn open(&self) -> u32 {
        self.node.in_use()
    }

    fn refuse(&self, limit: &'static str, error: JmapError) -> JmapError {
        self.metrics.count(limit, 1);
        error
    }
}

impl JmapSite {
    /// Ouvre une connexion de notification pour la personne de la requête.
    pub(super) async fn follow(
        &self,
        kind: Kind,
        headers: &HeaderMap,
        link: &Link,
    ) -> Result<Opened, JmapError> {
        let push = &self.push;
        let busy = |limit| push.refuse(limit, JmapError::Busy(retry()));
        let hub = &push.hub;
        let missed = hub.stale_for();
        if missed.is_some_and(|missed| missed > hub.settings().give_up_after) {
            return Err(busy("push.refused.changes"));
        }
        let node = push.node.try_acquire();
        let node = node.ok_or_else(|| busy("push.refused.node"))?;
        let turn = tokio::time::timeout(OPENING_WAIT, push.opening.acquire()).await;
        let Ok(Ok(_turn)) = turn else {
            return Err(busy("push.refused.opening"));
        };
        let mut memory = push.budget.reservation(MemoryClass::Read, MEMORY_GRANULE);
        if !memory.reserve_to(MEMORY_GRANULE) {
            self.metrics.count("limited.memory", 1);
            return Err(busy("push.refused.memory"));
        }
        let opened = tokio::time::timeout(OPENING_TIMEOUT, self.open(headers, link));
        let opened = opened.await;
        let (follower, person, guard, identity) =
            opened.map_err(|_| busy("push.refused.opening"))??;
        self.metrics.count(
            match kind {
                Kind::EventSource => "push.opened.eventsource",
                Kind::WebSocket => "push.opened.websocket",
            },
            1,
        );
        Ok(Opened {
            follower,
            place: Place {
                cause: Cause::Client,
                metrics: self.metrics.clone(),
                _node: node,
                _person: person,
                _memory: memory,
            },
            guard,
            identity,
        })
    }

    /// Contrôle la personne et suit son compte : ses changements, sa place, celle du compte et
    /// son identité.
    async fn open(
        &self,
        headers: &HeaderMap,
        link: &Link,
    ) -> Result<(Follower, AccountGuard, AccountGuard, String), JmapError> {
        let push = &self.push;
        // La place d'une requête n'est tenue que pendant l'ouverture
        let (mut session, request) = self.door.admit(headers, link).await?;
        let identity = request.account().to_owned();
        let place = push.people.acquire(&identity).ok_or_else(|| {
            let error = JmapError::TooManyStreams("streamsPerPerson", retry());
            push.refuse("push.refused.person", error)
        })?;
        let user = session
            .client()
            .await
            .map_err(|refusal| self.door.refused(refusal, link))?;
        session.release();
        let person = Arc::new(Connected {
            id: session.session().session.clone(),
            app_password: session.app_password().clone(),
            session: Mutex::new(session),
        });
        let follower = self
            .mail
            .follow(&push.hub, user, person)
            .await?
            .ok_or(JmapError::NotFound)?;
        let guard = push.accounts.acquire(&follower.account()).ok_or_else(|| {
            let error = JmapError::TooManyStreams("streamsPerAccount", retry());
            push.refuse("push.refused.account", error)
        })?;
        Ok((follower, place, guard, identity))
    }

    /// Compte un changement envoyé, `waited` après son arrivée.
    pub(super) fn told(metrics: &WebMetrics, waited: Duration) {
        metrics.count("push.changes", 1);
        let micros = u64::try_from(waited.as_micros()).unwrap_or(u64::MAX);
        metrics.count("push.changes.micros", micros);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// Une tâche qui panique ou qu'on abandonne rend ses places et sa mémoire.
    #[tokio::test]
    async fn a_place_is_returned_even_after_a_panic() {
        let budget = MemoryBudget::new(1 << 20);
        let section = JmapSection {
            streams_per_node: 1,
            streams_per_person: 1,
            ..JmapSection::default()
        };
        let metrics = Arc::new(WebMetrics::new("JMAP", ""));
        let push = Push::new(
            &section,
            ChangeHub::default(),
            budget.clone(),
            metrics.clone(),
        );
        for panics in [true, false] {
            let mut memory = budget.reservation(MemoryClass::Read, MEMORY_GRANULE);
            assert!(memory.reserve_to(MEMORY_GRANULE));
            let place = Place {
                cause: Cause::Client,
                metrics: metrics.clone(),
                _node: push.node.try_acquire().unwrap(),
                _person: push.people.acquire("a").unwrap(),
                _memory: memory,
            };
            assert_eq!((push.open(), budget.used()), (1, MEMORY_GRANULE));
            assert!(push.people.acquire("a").is_none());
            let task = tokio::spawn(async move {
                let _place = place;
                tokio::task::yield_now().await;
                assert!(!panics, "panique voulue");
                std::future::pending::<()>().await;
            });
            if !panics {
                tokio::task::yield_now().await;
                task.abort();
            }
            assert_eq!(task.await.unwrap_err().is_panic(), panics);
            assert_eq!((push.open(), budget.used()), (0, 0));
            assert!(push.people.acquire("a").is_some());
        }
    }

    #[test]
    fn waits_are_spread() {
        let waits: std::collections::HashSet<_> = (0..200).map(|_| retry()).collect();
        assert!(waits.len() > 20);
        assert!(waits.iter().all(|wait| (5..=60).contains(&wait.as_secs())));
    }
}
