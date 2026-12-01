//! Débit des webhooks reçus, par nœud (plan §9.1, §12 « déni de service ») : une fenêtre d'une
//! minute par adresse IP de l'expéditeur et une par point d'arrivée (empreinte de sa clé),
//! chacune avec son plafond. Au-delà : `429`, le fournisseur réessaie. Les fenêtres sont gardées
//! en mémoire, 10 000 au plus par sorte : pleine, la table oublie les fenêtres échues ; si aucune
//! ne l'est, une nouvelle clé passe sans être comptée (la table ne grossit jamais), l'autre
//! plafond s'appliquant toujours.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

/// Fenêtres gardées au plus par sorte.
const MAX_WINDOWS: usize = 10_000;
/// Durée d'une fenêtre, en secondes.
const WINDOW_SECONDS: u64 = 60;

/// Plafonds par minute (0 : sans plafond).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimits {
    /// Messages par minute et par adresse IP de l'expéditeur.
    pub per_ip: u32,
    /// Messages par minute et par point d'arrivée.
    pub per_address: u32,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            per_ip: 600,
            per_address: 1200,
        }
    }
}

struct Windows {
    started: Instant,
    counts: HashMap<String, (u64, u32)>,
}

impl Windows {
    fn new() -> Self {
        Self {
            started: Instant::now(),
            counts: HashMap::new(),
        }
    }

    /// Vrai si `key` peut encore passer dans la fenêtre courante (et le compte).
    fn allow(&mut self, key: &str, limit: u32) -> bool {
        if limit == 0 {
            return true;
        }
        let window = self.started.elapsed().as_secs() / WINDOW_SECONDS;
        if !self.counts.contains_key(key) && self.counts.len() >= MAX_WINDOWS {
            self.counts.retain(|_, (start, _)| *start == window);
            if self.counts.len() >= MAX_WINDOWS {
                return true;
            }
        }
        let entry = self.counts.entry(key.to_string()).or_insert((window, 0));
        if entry.0 != window {
            *entry = (window, 0);
        }
        if entry.1 >= limit {
            return false;
        }
        entry.1 += 1;
        true
    }
}

/// Débit des webhooks reçus.
pub struct InboundLimiter {
    limits: RateLimits,
    ips: Mutex<Windows>,
    addresses: Mutex<Windows>,
}

impl std::fmt::Debug for InboundLimiter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InboundLimiter")
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl InboundLimiter {
    /// Débit aux plafonds `limits`.
    pub fn new(limits: RateLimits) -> Self {
        Self {
            limits,
            ips: Mutex::new(Windows::new()),
            addresses: Mutex::new(Windows::new()),
        }
    }

    /// Vrai si un message de l'adresse IP `ip` peut passer.
    pub fn allow_ip(&self, ip: &str) -> bool {
        self.ips
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .allow(ip, self.limits.per_ip)
    }

    /// Vrai si un message pour le point d'arrivée `key_hash` peut passer.
    pub fn allow_address(&self, key_hash: &str) -> bool {
        self.addresses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .allow(key_hash, self.limits.per_address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_own_ceiling() {
        let limiter = InboundLimiter::new(RateLimits {
            per_ip: 2,
            per_address: 3,
        });
        assert!(limiter.allow_ip("192.0.2.1"));
        assert!(limiter.allow_ip("192.0.2.1"));
        assert!(!limiter.allow_ip("192.0.2.1"));
        assert!(limiter.allow_ip("192.0.2.2"));
        for _ in 0..3 {
            assert!(limiter.allow_address("a"));
        }
        assert!(!limiter.allow_address("a"));
        let open = InboundLimiter::new(RateLimits {
            per_ip: 0,
            per_address: 0,
        });
        assert!((0..100).all(|_| open.allow_ip("x") && open.allow_address("y")));
    }

    #[test]
    fn a_full_table_never_grows() {
        let mut windows = Windows::new();
        for index in 0..MAX_WINDOWS {
            assert!(windows.allow(&index.to_string(), 1));
        }
        assert!(windows.allow("nouvelle", 1));
        assert_eq!(windows.counts.len(), MAX_WINDOWS);
    }
}
