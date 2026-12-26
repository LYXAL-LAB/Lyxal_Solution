// SPDX-License-Identifier: AGPL-3.0-only

//! Limites par compte sur ce nœud : connexions ouvertes et cadence des commandes (décision I31),
//! communes à IMAP, POP3, ManageSieve et aux requêtes HTTP des agendas et des contacts.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Fenêtre de la cadence des commandes par compte.
const COMMAND_WINDOW: Duration = Duration::from_secs(60);
/// Comptes suivis au plus. Au-delà, les comptes sans connexion sont oubliés ; ceux qui en ont
/// une sont bornés par les plafonds de connexions du nœud.
const MAX_TRACKED_ACCOUNTS: usize = 100_000;

#[derive(Debug)]
struct AccountEntry {
    connections: u32,
    window_start: Instant,
    commands: u32,
}

impl AccountEntry {
    /// Vrai si l'oublier ne change rien : ni connexion, ni commande dans la fenêtre en cours.
    fn expired(&self, now: Instant) -> bool {
        self.connections == 0 && now.duration_since(self.window_start) >= COMMAND_WINDOW
    }
}

struct Accounts {
    entries: HashMap<String, AccountEntry>,
    /// Prochaine purge des comptes sans connexion dont la fenêtre est passée.
    purge_at: Instant,
}

/// Connexions et cadence des commandes par compte, sur ce nœud (sur plusieurs nœuds, les limites
/// s'additionnent). Le compte des commandes survit à la dernière connexion jusqu'à la fin de sa
/// fenêtre : en HTTP, chaque requête est une « connexion » de quelques millisecondes, et l'effacer
/// avec elle laisserait des requêtes à la suite sans aucune limite. Les entrées passées sont
/// purgées une fois par fenêtre, et leur nombre est borné.
pub struct AccountLimits {
    max_connections: u32,
    commands_per_window: u32,
    max_tracked: usize,
    accounts: Mutex<Accounts>,
}

impl AccountLimits {
    /// `max_connections` connexions ouvertes et `commands_per_window` commandes par minute.
    pub fn new(max_connections: u32, commands_per_window: u32) -> Self {
        Self::with_max_tracked(max_connections, commands_per_window, MAX_TRACKED_ACCOUNTS)
    }

    fn with_max_tracked(
        max_connections: u32,
        commands_per_window: u32,
        max_tracked: usize,
    ) -> Self {
        Self {
            max_connections,
            commands_per_window,
            max_tracked,
            accounts: Mutex::new(Accounts {
                entries: HashMap::new(),
                purge_at: Instant::now() + COMMAND_WINDOW,
            }),
        }
    }

    /// Réserve une connexion du compte ; `None` au plafond.
    pub fn acquire(self: &Arc<Self>, account: &str) -> Option<AccountGuard> {
        self.acquire_at(account, Instant::now())
    }

    fn acquire_at(self: &Arc<Self>, account: &str, now: Instant) -> Option<AccountGuard> {
        let mut accounts = self.accounts.lock().unwrap_or_else(PoisonError::into_inner);
        if now >= accounts.purge_at {
            accounts.entries.retain(|_, entry| !entry.expired(now));
            accounts.purge_at = now + COMMAND_WINDOW;
        }
        if accounts.entries.len() >= self.max_tracked && !accounts.entries.contains_key(account) {
            // Borne atteinte dans une même fenêtre : les cadences des comptes sans connexion
            // repartent de zéro, jamais un compte refusé ni une connexion oubliée
            accounts.entries.retain(|_, entry| entry.connections > 0);
        }
        let entry = accounts
            .entries
            .entry(account.to_string())
            .or_insert_with(|| AccountEntry {
                connections: 0,
                window_start: now,
                commands: 0,
            });
        if entry.connections >= self.max_connections {
            return None;
        }
        entry.connections += 1;
        Some(AccountGuard {
            limits: self.clone(),
            account: account.to_string(),
        })
    }

    /// Compte une commande du compte ; rend le retard à appliquer au-delà de la cadence.
    pub fn command(&self, account: &str) -> Option<Duration> {
        self.command_at(account, Instant::now())
    }

    fn command_at(&self, account: &str, now: Instant) -> Option<Duration> {
        let mut accounts = self.accounts.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = accounts.entries.get_mut(account)?;
        if now.duration_since(entry.window_start) >= COMMAND_WINDOW {
            entry.window_start = now;
            entry.commands = 0;
        }
        entry.commands = entry.commands.saturating_add(1);
        (entry.commands > self.commands_per_window)
            .then(|| (entry.window_start + COMMAND_WINDOW).saturating_duration_since(now))
    }

    fn release(&self, account: &str) {
        let mut accounts = self.accounts.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = accounts.entries.get_mut(account) {
            entry.connections = entry.connections.saturating_sub(1);
        }
    }
}

/// Connexion réservée d'un compte, rendue à la libération.
pub struct AccountGuard {
    limits: Arc<AccountLimits>,
    account: String,
}

impl AccountGuard {
    /// Compte réservé.
    pub fn account(&self) -> &str {
        &self.account
    }
}

impl Drop for AccountGuard {
    fn drop(&mut self) {
        self.limits.release(&self.account);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    impl AccountLimits {
        fn tracked(&self) -> usize {
            self.accounts
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entries
                .len()
        }
    }

    #[test]
    fn account_connections_are_capped_and_released() {
        let limits = Arc::new(AccountLimits::new(2, 3));
        let first = limits.acquire("a").expect("première");
        let _second = limits.acquire("a").expect("deuxième");
        assert!(limits.acquire("a").is_none());
        assert!(limits.acquire("b").is_some());
        drop(first);
        let third = limits.acquire("a").expect("place rendue");
        assert_eq!(third.account(), "a");
        // Cadence : la quatrième commande de la fenêtre est retardée
        for _ in 0..3 {
            assert!(limits.command("a").is_none());
        }
        assert!(limits.command("a").is_some());
    }

    #[test]
    fn the_rate_survives_the_last_connection_until_its_window_ends() {
        let limits = Arc::new(AccountLimits::new(1, 3));
        let start = Instant::now();
        // Une connexion par commande, comme des requêtes HTTP à la suite
        for second in 0..3 {
            let now = start + Duration::from_secs(second);
            let _guard = limits.acquire_at("a", now).expect("connexion");
            assert!(limits.command_at("a", now).is_none());
        }
        let now = start + Duration::from_secs(10);
        {
            let _guard = limits.acquire_at("a", now).expect("connexion");
            assert_eq!(limits.command_at("a", now), Some(Duration::from_secs(50)));
        }
        let now = start + Duration::from_secs(60);
        let _guard = limits.acquire_at("a", now).expect("connexion");
        assert!(limits.command_at("a", now).is_none());
    }

    #[test]
    fn idle_accounts_are_purged_once_per_window() {
        let limits = Arc::new(AccountLimits::new(1, 3));
        let start = Instant::now();
        let held = limits.acquire_at("ouvert", start).expect("connexion");
        for rank in 0..1_000 {
            drop(limits.acquire_at(&format!("compte{rank}"), start));
        }
        assert_eq!(limits.tracked(), 1_001);
        let later = start + COMMAND_WINDOW + Duration::from_secs(1);
        drop(limits.acquire_at("nouveau", later));
        // Il reste le compte encore connecté et le nouveau
        assert_eq!(limits.tracked(), 2);
        assert!(limits.acquire_at("ouvert", later).is_none());
        drop(held);
        assert!(limits.acquire_at("ouvert", later).is_some());
    }

    #[test]
    fn the_number_of_accounts_is_bounded_within_a_window() {
        let limits = Arc::new(AccountLimits::with_max_tracked(1, 3, 100));
        let start = Instant::now();
        let held = limits.acquire_at("ouvert", start).expect("connexion");
        for rank in 0..10_000 {
            drop(
                limits
                    .acquire_at(&format!("compte{rank}"), start)
                    .expect("connexion"),
            );
            assert!(limits.tracked() <= 100);
        }
        // Une connexion ouverte n'est jamais oubliée
        assert!(limits.acquire_at("ouvert", start).is_none());
        drop(held);
    }
}
