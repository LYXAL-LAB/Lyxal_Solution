//! Mesures du pilotage de l'hébergeur (plan §6.5) : compteurs en mémoire du nœud, sans nom de
//! domaine, sans adresse, sans valeur. Une copie partage les compteurs de l'original ; l'hôte les
//! ajoute à son document `/metrics`.

use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::models::PassOutcome;
use crate::provider::{ProviderError, ProviderErrorClass};

#[derive(Default)]
struct Counters {
    calls_ok: AtomicU64,
    calls_rate_limited: AtomicU64,
    calls_transient: AtomicU64,
    calls_permanent: AtomicU64,
    calls_auth: AtomicU64,
    call_milliseconds: AtomicU64,
    passes_noop: AtomicU64,
    passes_applied: AtomicU64,
    passes_observed: AtomicU64,
    passes_blocked: AtomicU64,
    passes_failed: AtomicU64,
    passes_skipped: AtomicU64,
    changes_add: AtomicU64,
    changes_set: AtomicU64,
    changes_delete: AtomicU64,
    changes_failed: AtomicU64,
    conflicts: AtomicU64,
    verify_published: AtomicU64,
    verify_pending: AtomicU64,
    verify_timeout: AtomicU64,
    verify_unavailable: AtomicU64,
    accounts_tested: AtomicU64,
}

/// Compteurs partagés du pilotage de l'hébergeur.
#[derive(Clone, Default)]
pub struct InfraMetrics {
    counters: Arc<Counters>,
}

impl std::fmt::Debug for InfraMetrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InfraMetrics").finish_non_exhaustive()
    }
}

/// Photo des mesures (document `/metrics` de l'hôte).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct InfraMetricsSnapshot {
    /// Appels à l'hébergeur réussis.
    pub provider_calls_ok: u64,
    /// Appels refusés pour débit (`429`).
    pub provider_calls_rate_limited: u64,
    /// Appels en échec passager (`5xx`, réseau, délai).
    pub provider_calls_transient: u64,
    /// Appels refusés définitivement (`4xx`).
    pub provider_calls_permanent: u64,
    /// Appels refusés pour la clé (`401`, `403`).
    pub provider_calls_auth: u64,
    /// Durée cumulée des appels, en millisecondes.
    pub provider_call_milliseconds: u64,
    /// Passes sans changement.
    pub passes_noop: u64,
    /// Passes avec écriture.
    pub passes_applied: u64,
    /// Passes d'une zone en observation.
    pub passes_observed: u64,
    /// Passes bloquées par les seuils de prudence.
    pub passes_blocked: u64,
    /// Passes en échec.
    pub passes_failed: u64,
    /// Passes non faites (clé maîtresse absente, zone déjà réservée ou disparue).
    pub passes_skipped: u64,
    /// Ajouts écrits.
    pub changes_add: u64,
    /// Modifications écrites.
    pub changes_set: u64,
    /// Suppressions écrites.
    pub changes_delete: u64,
    /// Changements refusés par l'hébergeur.
    pub changes_failed: u64,
    /// Conflits relevés par les plans.
    pub conflicts: u64,
    /// Vérifications : publiés.
    pub verify_published: u64,
    /// Vérifications : pas encore servis.
    pub verify_pending: u64,
    /// Vérifications : délai dépassé (`INFRA_DNS_NOT_PUBLISHED`).
    pub verify_timeout: u64,
    /// Vérifications : serveurs faisant autorité injoignables.
    pub verify_unavailable: u64,
    /// Essais de comptes.
    pub accounts_tested: u64,
}

fn add(counter: &AtomicU64, value: u64) {
    counter.fetch_add(value, Ordering::Relaxed);
}

fn read(counter: &AtomicU64) -> u64 {
    counter.load(Ordering::Relaxed)
}

impl InfraMetrics {
    /// Compteurs à zéro.
    pub fn new() -> Self {
        Self::default()
    }

    /// Un appel à l'hébergeur, son issue et sa durée.
    pub(crate) fn provider_call(&self, outcome: Result<(), &ProviderError>, elapsed: Duration) {
        let c = &self.counters;
        match outcome {
            Ok(()) => add(&c.calls_ok, 1),
            Err(error) => match error.class {
                ProviderErrorClass::RateLimited => add(&c.calls_rate_limited, 1),
                ProviderErrorClass::Transient => add(&c.calls_transient, 1),
                ProviderErrorClass::Permanent => add(&c.calls_permanent, 1),
                ProviderErrorClass::Auth => add(&c.calls_auth, 1),
            },
        }
        add(
            &c.call_milliseconds,
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
        );
    }

    /// Une passe terminée (`None` : passe non faite).
    pub(crate) fn pass(&self, outcome: Option<PassOutcome>) {
        let c = &self.counters;
        let counter = match outcome {
            Some(PassOutcome::Noop) => &c.passes_noop,
            Some(PassOutcome::Applied) => &c.passes_applied,
            Some(PassOutcome::Observed) => &c.passes_observed,
            Some(PassOutcome::Blocked) => &c.passes_blocked,
            Some(PassOutcome::Failed) => &c.passes_failed,
            None => &c.passes_skipped,
        };
        add(counter, 1);
    }

    /// Changements écrits d'une passe et refusés.
    pub(crate) fn changes(&self, add_count: u64, set: u64, delete: u64, failed: u64) {
        let c = &self.counters;
        add(&c.changes_add, add_count);
        add(&c.changes_set, set);
        add(&c.changes_delete, delete);
        add(&c.changes_failed, failed);
    }

    /// Conflits relevés par un plan.
    pub(crate) fn conflicts(&self, count: u64) {
        add(&self.counters.conflicts, count);
    }

    /// Une vérification et son issue.
    pub(crate) fn verification(&self, published: bool, timeout: bool, unavailable: bool) {
        let c = &self.counters;
        let counter = if published {
            &c.verify_published
        } else if timeout {
            &c.verify_timeout
        } else if unavailable {
            &c.verify_unavailable
        } else {
            &c.verify_pending
        };
        add(counter, 1);
    }

    /// Un essai de compte.
    pub(crate) fn account_tested(&self) {
        add(&self.counters.accounts_tested, 1);
    }

    /// Photo des compteurs.
    pub fn snapshot(&self) -> InfraMetricsSnapshot {
        let c = &self.counters;
        InfraMetricsSnapshot {
            provider_calls_ok: read(&c.calls_ok),
            provider_calls_rate_limited: read(&c.calls_rate_limited),
            provider_calls_transient: read(&c.calls_transient),
            provider_calls_permanent: read(&c.calls_permanent),
            provider_calls_auth: read(&c.calls_auth),
            provider_call_milliseconds: read(&c.call_milliseconds),
            passes_noop: read(&c.passes_noop),
            passes_applied: read(&c.passes_applied),
            passes_observed: read(&c.passes_observed),
            passes_blocked: read(&c.passes_blocked),
            passes_failed: read(&c.passes_failed),
            passes_skipped: read(&c.passes_skipped),
            changes_add: read(&c.changes_add),
            changes_set: read(&c.changes_set),
            changes_delete: read(&c.changes_delete),
            changes_failed: read(&c.changes_failed),
            conflicts: read(&c.conflicts),
            verify_published: read(&c.verify_published),
            verify_pending: read(&c.verify_pending),
            verify_timeout: read(&c.verify_timeout),
            verify_unavailable: read(&c.verify_unavailable),
            accounts_tested: read(&c.accounts_tested),
        }
    }
}
