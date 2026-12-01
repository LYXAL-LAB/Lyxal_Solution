//! Compteurs des webhooks reçus par le nœud (plan §9.1 : « échec → compteur pour la sonde »),
//! sans organisation, adresse ni point d'arrivée : totaux depuis le démarrage et, pour la sonde,
//! messages acceptés et refusés (signature ou horodatage) des 5 dernières minutes ; abonnements
//! supprimés chez le fournisseur, ou dont la suppression a échoué (retrait d'un point d'arrivée,
//! suppression d'une connexion).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

/// Minutes gardées pour la sonde.
const RECENT_MINUTES: u64 = 5;

/// Issue d'une réception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Message vérifié et rangé.
    Accepted,
    /// Message vérifié, déjà reçu (aucun nouvel événement).
    Duplicate,
    /// Poignée de main servie.
    Handshake,
    /// Signature ou horodatage refusé (`401`).
    Rejected,
    /// Corps trop gros (`413`).
    TooLarge,
    /// Corps illisible (`400`).
    Invalid,
    /// Débit dépassé (`429`).
    RateLimited,
    /// Adresse inconnue, retirée ou expirée (`404`).
    NotFound,
    /// Webhook d'application sans connexion pour le compte routé (rangé nulle part, `200`).
    Unrouted,
    /// Base ou coffre-fort indisponible (`503`, le fournisseur réessaie).
    Unavailable,
}

/// Compteurs lus par la sonde.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WebhookCounts {
    /// Messages rangés.
    pub accepted: u64,
    /// Doublons.
    pub duplicates: u64,
    /// Poignées de main.
    pub handshakes: u64,
    /// Refus de signature ou d'horodatage.
    pub rejected: u64,
    /// Corps trop gros.
    pub too_large: u64,
    /// Corps illisibles.
    pub invalid: u64,
    /// Débit dépassé.
    pub rate_limited: u64,
    /// Adresses inconnues.
    pub not_found: u64,
    /// Messages d'application sans connexion routée.
    pub unrouted: u64,
    /// Indisponibilités.
    pub unavailable: u64,
    /// Messages rangés ou doublons des 5 dernières minutes.
    pub recent_accepted: u64,
    /// Refus de signature ou d'horodatage des 5 dernières minutes.
    pub recent_rejected: u64,
    /// Abonnements supprimés chez le fournisseur.
    pub remote_deleted: u64,
    /// Suppressions d'abonnements chez le fournisseur en échec (au mieux, jamais bloquantes).
    pub remote_delete_failed: u64,
}

/// Compteurs des webhooks reçus.
pub struct WebhookStats {
    started: Instant,
    totals: [AtomicU64; 10],
    recent: Mutex<VecDeque<(u64, u64, u64)>>,
    remote_deleted: AtomicU64,
    remote_delete_failed: AtomicU64,
}

impl std::fmt::Debug for WebhookStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhookStats")
            .field("counts", &self.counts())
            .finish()
    }
}

impl Default for WebhookStats {
    fn default() -> Self {
        Self::new()
    }
}

impl WebhookStats {
    /// Compteurs à zéro.
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            totals: Default::default(),
            recent: Mutex::new(VecDeque::new()),
            remote_deleted: AtomicU64::new(0),
            remote_delete_failed: AtomicU64::new(0),
        }
    }

    fn minute(&self) -> u64 {
        self.started.elapsed().as_secs() / 60
    }

    /// Compte une issue.
    pub fn record(&self, outcome: Outcome) {
        self.totals[outcome as usize].fetch_add(1, Ordering::Relaxed);
        let (accepted, rejected) = match outcome {
            Outcome::Accepted | Outcome::Duplicate => (1, 0),
            Outcome::Rejected => (0, 1),
            _ => return,
        };
        let minute = self.minute();
        let mut recent = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
        match recent.back_mut() {
            Some(last) if last.0 == minute => {
                last.1 += accepted;
                last.2 += rejected;
            }
            _ => recent.push_back((minute, accepted, rejected)),
        }
        while recent
            .front()
            .is_some_and(|first| first.0 + RECENT_MINUTES <= minute)
        {
            recent.pop_front();
        }
    }

    /// Compte la suppression d'un abonnement chez le fournisseur (réussie ou en échec).
    pub fn record_remote_delete(&self, removed: bool) {
        let counter = if removed {
            &self.remote_deleted
        } else {
            &self.remote_delete_failed
        };
        counter.fetch_add(1, Ordering::Relaxed);
    }

    /// Compteurs du moment.
    pub fn counts(&self) -> WebhookCounts {
        let total = |outcome: Outcome| self.totals[outcome as usize].load(Ordering::Relaxed);
        let minute = self.minute();
        let (recent_accepted, recent_rejected) = self
            .recent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|entry| entry.0 + RECENT_MINUTES > minute)
            .fold((0, 0), |sum, entry| (sum.0 + entry.1, sum.1 + entry.2));
        WebhookCounts {
            accepted: total(Outcome::Accepted),
            duplicates: total(Outcome::Duplicate),
            handshakes: total(Outcome::Handshake),
            rejected: total(Outcome::Rejected),
            too_large: total(Outcome::TooLarge),
            invalid: total(Outcome::Invalid),
            rate_limited: total(Outcome::RateLimited),
            not_found: total(Outcome::NotFound),
            unrouted: total(Outcome::Unrouted),
            unavailable: total(Outcome::Unavailable),
            recent_accepted,
            recent_rejected,
            remote_deleted: self.remote_deleted.load(Ordering::Relaxed),
            remote_delete_failed: self.remote_delete_failed.load(Ordering::Relaxed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcomes_are_counted_and_recent_refusals_kept() {
        let stats = WebhookStats::new();
        stats.record(Outcome::Accepted);
        stats.record(Outcome::Duplicate);
        stats.record(Outcome::Rejected);
        stats.record(Outcome::Rejected);
        stats.record(Outcome::NotFound);
        let counts = stats.counts();
        assert_eq!(counts.accepted, 1);
        assert_eq!(counts.duplicates, 1);
        assert_eq!(counts.rejected, 2);
        assert_eq!(counts.not_found, 1);
        assert_eq!(counts.recent_accepted, 2);
        assert_eq!(counts.recent_rejected, 2);
        stats.record_remote_delete(true);
        stats.record_remote_delete(false);
        stats.record_remote_delete(false);
        let counts = stats.counts();
        assert_eq!((counts.remote_deleted, counts.remote_delete_failed), (1, 2));
    }
}
