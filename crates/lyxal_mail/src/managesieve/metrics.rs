// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de ManageSieve d'un nœud (plan du lot 10, §4.6, sur le modèle de POP3) : sessions
//! ouvertes et authentifiées, authentifications par issue, commandes par nom et par issue,
//! commandes retardées par la cadence du compte, octets, scripts écrits, vérifiés, refusés à la
//! compilation, activés, supprimés, littéraux refusés, codes inattendus. Aucune adresse, aucun
//! compte, aucun nom ni texte de script.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::Mutex;

use crate::login::LoginRefusal;

/// Compteurs de ManageSieve d'un nœud.
#[derive(Debug, Default)]
pub struct ManageSieveMetrics {
    sessions: AtomicU64,
    open: AtomicI64,
    authenticated: AtomicI64,
    auth_ok: AtomicU64,
    auth_invalid: AtomicU64,
    auth_forbidden: AtomicU64,
    auth_locked: AtomicU64,
    auth_unavailable: AtomicU64,
    auth_full: AtomicU64,
    auth_malformed: AtomicU64,
    auth_encrypt_needed: AtomicU64,
    account_limit: AtomicU64,
    commands_delayed: AtomicU64,
    bytes_in: AtomicU64,
    bytes_out: AtomicU64,
    scripts_put: AtomicU64,
    scripts_checked: AtomicU64,
    scripts_invalid: AtomicU64,
    scripts_activated: AtomicU64,
    scripts_deleted: AtomicU64,
    literals_refused: AtomicU64,
    unexpected_codes: AtomicU64,
    /// Commandes par nom : `[ok, no]`, et durée cumulée en microsecondes.
    commands: Mutex<BTreeMap<&'static str, ([u64; 2], u64)>>,
}

fn bump(counter: &AtomicU64, amount: u64) {
    counter.fetch_add(amount, Ordering::Relaxed);
}

impl ManageSieveMetrics {
    pub(crate) fn session_opened(&self) {
        bump(&self.sessions, 1);
        self.open.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn session_closed(&self, authenticated: bool) {
        self.open.fetch_sub(1, Ordering::Relaxed);
        if authenticated {
            self.unauthenticated();
        }
    }

    pub(crate) fn auth_succeeded(&self) {
        bump(&self.auth_ok, 1);
        self.authenticated.fetch_add(1, Ordering::Relaxed);
    }

    /// Session authentifiée revenue à l'état non authentifié (`UNAUTHENTICATE`, fin).
    pub(crate) fn unauthenticated(&self) {
        self.authenticated.fetch_sub(1, Ordering::Relaxed);
    }

    pub(crate) fn auth_refused(&self, refusal: LoginRefusal) {
        bump(
            match refusal {
                LoginRefusal::Invalid => &self.auth_invalid,
                LoginRefusal::Forbidden => &self.auth_forbidden,
                LoginRefusal::Locked => &self.auth_locked,
                LoginRefusal::Unavailable => &self.auth_unavailable,
                LoginRefusal::Full => &self.auth_full,
            },
            1,
        );
    }

    /// Échange `AUTHENTICATE` illisible ou mécanisme inconnu.
    pub(crate) fn auth_malformed(&self) {
        bump(&self.auth_malformed, 1);
    }

    /// `AUTHENTICATE` avant TLS (`NO (ENCRYPT-NEEDED)`).
    pub(crate) fn encrypt_needed(&self) {
        bump(&self.auth_encrypt_needed, 1);
    }

    /// Authentification refusée : connexions du compte au plafond sur ce nœud.
    pub(crate) fn account_limit(&self) {
        bump(&self.account_limit, 1);
    }

    /// Commande retardée par la cadence du compte.
    pub(crate) fn delayed(&self) {
        bump(&self.commands_delayed, 1);
    }

    pub(crate) fn bytes(&self, received: u64, sent: u64) {
        bump(&self.bytes_in, received);
        bump(&self.bytes_out, sent);
    }

    /// Script écrit par `PUTSCRIPT`.
    pub(crate) fn put(&self) {
        bump(&self.scripts_put, 1);
    }

    /// Script vérifié par `CHECKSCRIPT` sans erreur.
    pub(crate) fn checked(&self) {
        bump(&self.scripts_checked, 1);
    }

    /// Script refusé à la compilation (`PUTSCRIPT`, `CHECKSCRIPT`).
    pub(crate) fn invalid(&self) {
        bump(&self.scripts_invalid, 1);
    }

    /// Script activé ou désactivé par `SETACTIVE`.
    pub(crate) fn activated(&self) {
        bump(&self.scripts_activated, 1);
    }

    /// Script supprimé par `DELETESCRIPT`.
    pub(crate) fn deleted(&self) {
        bump(&self.scripts_deleted, 1);
    }

    /// Littéral plus grand que la taille d'un script permise (lu sans être gardé).
    pub(crate) fn literal_refused(&self) {
        bump(&self.literals_refused, 1);
    }

    /// Code d'erreur sans correspondance ManageSieve (`NO (TRYLATER)`, aucune erreur
    /// silencieuse).
    pub(crate) fn unexpected(&self) {
        bump(&self.unexpected_codes, 1);
    }

    pub(crate) fn command(&self, name: &'static str, ok: bool, micros: u64) {
        let mut commands = self
            .commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let entry = commands.entry(name).or_default();
        let index = usize::from(!ok);
        entry.0[index] = entry.0[index].saturating_add(1);
        entry.1 = entry.1.saturating_add(micros);
    }

    /// Relevé des compteurs (noms stables, sans donnée personnelle).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let gauge = |value: &AtomicI64| u64::try_from(value.load(Ordering::Relaxed)).unwrap_or(0);
        let load = |value: &AtomicU64| value.load(Ordering::Relaxed);
        let mut values = BTreeMap::new();
        for (name, value) in [
            ("sessions", load(&self.sessions)),
            ("sessions_open", gauge(&self.open)),
            ("sessions_authenticated", gauge(&self.authenticated)),
            ("auth.ok", load(&self.auth_ok)),
            ("auth.invalid", load(&self.auth_invalid)),
            ("auth.forbidden", load(&self.auth_forbidden)),
            ("auth.locked", load(&self.auth_locked)),
            ("auth.unavailable", load(&self.auth_unavailable)),
            ("auth.full", load(&self.auth_full)),
            ("auth.malformed", load(&self.auth_malformed)),
            ("auth.encrypt_needed", load(&self.auth_encrypt_needed)),
            ("auth.account_limit", load(&self.account_limit)),
            ("commands_delayed", load(&self.commands_delayed)),
            ("bytes_received", load(&self.bytes_in)),
            ("bytes_sent", load(&self.bytes_out)),
            ("scripts_put", load(&self.scripts_put)),
            ("scripts_checked", load(&self.scripts_checked)),
            ("scripts_invalid", load(&self.scripts_invalid)),
            ("scripts_activated", load(&self.scripts_activated)),
            ("scripts_deleted", load(&self.scripts_deleted)),
            ("literals_refused", load(&self.literals_refused)),
            ("unexpected_codes", load(&self.unexpected_codes)),
        ] {
            values.insert(name.to_string(), value);
        }
        let commands = self
            .commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for (name, (outcomes, micros)) in commands.iter() {
            let name = name.to_ascii_lowercase();
            for (outcome, value) in ["ok", "no"].iter().zip(outcomes) {
                values.insert(format!("commands.{name}.{outcome}"), *value);
            }
            values.insert(format!("commands.{name}.micros"), *micros);
        }
        values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_and_gauges_are_reported_by_stable_names() {
        let metrics = ManageSieveMetrics::default();
        metrics.session_opened();
        metrics.auth_succeeded();
        metrics.auth_refused(LoginRefusal::Invalid);
        metrics.command("PUTSCRIPT", true, 120);
        metrics.command("PUTSCRIPT", false, 30);
        metrics.put();
        metrics.literal_refused();
        let values = metrics.snapshot();
        assert_eq!(values["sessions_open"], 1);
        assert_eq!(values["sessions_authenticated"], 1);
        assert_eq!(values["auth.invalid"], 1);
        assert_eq!(values["commands.putscript.ok"], 1);
        assert_eq!(values["commands.putscript.no"], 1);
        assert_eq!(values["commands.putscript.micros"], 150);
        assert_eq!(values["scripts_put"], 1);
        assert_eq!(values["literals_refused"], 1);
        metrics.session_closed(true);
        let values = metrics.snapshot();
        assert_eq!(values["sessions_open"], 0);
        assert_eq!(values["sessions_authenticated"], 0);
    }
}
