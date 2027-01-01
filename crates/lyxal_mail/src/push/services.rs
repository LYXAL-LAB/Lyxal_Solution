// SPDX-License-Identifier: AGPL-3.0-only

//! État des services push, vu par ce nœud. Un service qui refuse tout le monde n'a rien contre un
//! abonnement : c'est une panne, ou la clé du nœud. Rien n'est alors compté contre personne ; les
//! envois à ce service s'arrêtent, sauf un essai de temps en temps.

use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use lyxal_outbound::auth::vapid::{PUSH_HOSTS, PUSH_HOST_SUFFIXES, PUSH_SERVICES};
use lyxal_outbound::{HostRule, OutboundError, Url};
use tokio::sync::Semaphore;

/// Envois à la fois à un service.
const PER_SERVICE: usize = 4;
/// Abonnements en échec, sans un seul envoi accepté depuis, qui suspendent leur service.
const SUSPENDED_AFTER: usize = 3;
/// Un envoi accepté depuis moins longtemps prouve que le service prend cette clé.
const PROOF_LIFETIME: Duration = Duration::from_secs(3_600);

#[derive(Default)]
struct Health {
    /// Dernier envoi accepté, et la version de la clé.
    accepted: Option<(Instant, i64)>,
    /// Abonnements en échec depuis.
    troubled: HashSet<String>,
    /// Suspendu : prochain essai.
    retry_at: Option<Instant>,
}

/// Un service push : un hôte listé, ou tous ceux d'un suffixe.
struct Service {
    name: String,
    suffix: bool,
    places: Semaphore,
    health: Mutex<Health>,
}

/// Services push où ce nœud envoie.
pub(crate) struct Services {
    list: Vec<Service>,
    /// Attente entre deux essais d'un service suspendu.
    retry: Duration,
}

/// Un service de [`Services`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ServiceId(usize);

/// Hôtes permis d'un envoi.
pub(crate) struct Names<'a> {
    exact: Vec<&'a str>,
    suffixes: Vec<&'a str>,
}

impl Names<'_> {
    /// Règle remise à `lyxal_outbound`.
    pub(crate) fn rule(&self) -> HostRule<'_> {
        HostRule::Listed {
            exact: &self.exact,
            suffixes: &self.suffixes,
        }
    }
}

impl Services {
    /// Services connus, et hôtes ajoutés par l'exploitant (noms exacts).
    pub(crate) fn new(added: &[String], retry: Duration) -> Self {
        let service = |name: &str, suffix| Service {
            name: name.to_ascii_lowercase(),
            suffix,
            places: Semaphore::new(PER_SERVICE),
            health: Mutex::default(),
        };
        let known = PUSH_HOSTS.iter().map(|host| service(host, false));
        let added = added.iter().map(|host| service(host, false));
        let suffixes = PUSH_HOST_SUFFIXES.iter().map(|end| service(end, true));
        Self {
            list: known.chain(added).chain(suffixes).collect(),
            retry,
        }
    }

    /// Hôtes permis.
    pub(crate) fn names(&self) -> Names<'_> {
        let names = |suffix| {
            let named = self.list.iter().filter(move |one| one.suffix == suffix);
            named.map(|one| one.name.as_str()).collect()
        };
        Names {
            exact: names(false),
            suffixes: names(true),
        }
    }

    /// Service d'une adresse permise. Un service connu n'est joint qu'au port HTTPS.
    ///
    /// # Errors
    ///
    /// `Failure::Forbidden`, sans l'adresse.
    pub(crate) fn find(&self, url: &str) -> Result<(ServiceId, Url), OutboundError> {
        let url = self.names().rule().check(url, &[])?;
        let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
        let found = self.list.iter().position(|one| {
            if one.suffix {
                host.ends_with(&one.name)
            } else {
                host == one.name
            }
        });
        let known = PUSH_SERVICES.accepts(&host, &[]);
        match found {
            Some(index) if !known || url.port().is_none() => Ok((ServiceId(index), url)),
            _ => Err(OutboundError::forbidden("port d'un service push")),
        }
    }

    fn service(&self, id: ServiceId) -> &Service {
        &self.list[id.0]
    }

    fn health(&self, id: ServiceId) -> MutexGuard<'_, Health> {
        let health = &self.service(id).health;
        health.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Places du service.
    pub(crate) fn places(&self, id: ServiceId) -> &Semaphore {
        &self.service(id).places
    }

    /// Faux si le service est suspendu et que ce n'est pas l'heure d'un essai.
    pub(crate) fn may_send(&self, id: ServiceId) -> bool {
        let mut health = self.health(id);
        let now = Instant::now();
        match health.retry_at {
            Some(at) if now < at => false,
            Some(_) => {
                health.retry_at = Some(now + self.retry);
                true
            }
            None => true,
        }
    }

    /// Envoi accepté sous la clé `key`.
    pub(crate) fn accepted(&self, id: ServiceId, key: i64) {
        *self.health(id) = Health {
            accepted: Some((Instant::now(), key)),
            ..Health::default()
        };
    }

    /// Envoi à `subscription` en échec. Vrai si le service prend cette clé par ailleurs : l'échec
    /// vise cet abonnement.
    pub(crate) fn failed(&self, id: ServiceId, key: i64, subscription: &str) -> bool {
        let mut health = self.health(id);
        if health.troubled.len() < SUSPENDED_AFTER {
            health.troubled.insert(subscription.to_owned());
        }
        if health.troubled.len() >= SUSPENDED_AFTER {
            if health.retry_at.is_none() {
                health.retry_at = Some(Instant::now() + self.retry);
            }
            return false;
        }
        health
            .accepted
            .is_some_and(|(at, with)| with == key && at.elapsed() < PROOF_LIFETIME)
    }

    /// Services suspendus.
    pub(crate) fn suspended(&self) -> usize {
        let ids = (0..self.list.len()).map(ServiceId);
        ids.filter(|id| self.health(*id).retry_at.is_some()).count()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn services(retry: Duration) -> Services {
        Services::new(&["push.exemple.fr".to_owned()], retry)
    }

    #[test]
    fn only_listed_services_are_reached() {
        let services = services(Duration::ZERO);
        let named = |url: &str| {
            let found = services.find(url).ok();
            found.map(|(id, _)| services.service(id).name.clone())
        };
        for (url, name) in [
            (
                "https://fcm.googleapis.com/fcm/send/a",
                "fcm.googleapis.com",
            ),
            ("https://FCM.googleapis.com:443/a", "fcm.googleapis.com"),
            (
                "https://db5p.notify.windows.com/w/?token=a",
                ".notify.windows.com",
            ),
            ("https://push.exemple.fr/a", "push.exemple.fr"),
            // Port choisi par l'exploitant, qui répond de cet hôte
            ("https://push.exemple.fr:8443/a", "push.exemple.fr"),
        ] {
            assert_eq!(named(url).as_deref(), Some(name), "{url}");
        }
        for url in [
            "http://fcm.googleapis.com/a",
            "https://fcm.googleapis.com:8443/a",
            "https://moi:secret@fcm.googleapis.com/a",
            "https://127.0.0.1/a",
            "https://[::1]/a",
            "https://localhost/a",
            "https://sous.push.exemple.fr/a",
            "https://notify.windows.com/a",
            "https://fcm.googleapis.com.exemple.net/a",
            "https://exemple.net/fcm.googleapis.com",
            "pas une adresse",
        ] {
            assert_eq!(named(url), None, "{url}");
        }
    }

    #[test]
    fn a_failure_counts_only_against_a_subscription_of_a_working_service() {
        let services = services(Duration::from_secs(3_600));
        let (fcm, _) = services.find("https://fcm.googleapis.com/a").unwrap();
        let (own, _) = services.find("https://push.exemple.fr/a").unwrap();
        // Rien n'a encore prouvé que le service prend la clé
        assert!(!services.failed(fcm, 1, "a"));
        services.accepted(fcm, 1);
        assert!(services.failed(fcm, 1, "a"));
        assert!(services.failed(fcm, 1, "a"));
        // La preuve vaut pour une clé, et pour un service
        assert!(!services.failed(fcm, 2, "a"));
        assert!(!services.failed(own, 1, "a"));
        assert_eq!((services.suspended(), services.may_send(fcm)), (0, true));
        // Trois abonnements de suite : c'est le service
        assert!(services.failed(fcm, 1, "b"));
        assert!(!services.failed(fcm, 1, "c"));
        assert!(!services.failed(fcm, 1, "a"));
        assert_eq!((services.suspended(), services.may_send(fcm)), (1, false));
        assert!(services.may_send(own));
        services.accepted(fcm, 1);
        assert_eq!((services.suspended(), services.may_send(fcm)), (0, true));
    }

    #[test]
    fn a_suspended_service_is_tried_again() {
        let services = services(Duration::from_millis(20));
        let (fcm, _) = services.find("https://fcm.googleapis.com/a").unwrap();
        for one in ["a", "b", "c"] {
            services.failed(fcm, 1, one);
        }
        assert!(!services.may_send(fcm));
        std::thread::sleep(Duration::from_millis(30));
        // Un seul essai à la fois
        assert!(services.may_send(fcm));
        assert!(!services.may_send(fcm));
    }
}
