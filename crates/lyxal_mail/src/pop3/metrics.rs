// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de POP3 d'un nœud (plan du lot 9, §6.2, sur le modèle d'IMAP) : sessions ouvertes
//! et authentifiées, authentifications par issue, commandes par nom et par issue, octets,
//! messages lus (`RETR`), en-têtes lus (`TOP`), messages effacés à `QUIT`, boîtes coupées à
//! `pop3.max_messages`, conflits rejoués et refusés, codes inattendus. Aucune adresse, aucun
//! compte, aucun message.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::Mutex;

use crate::login::LoginRefusal;

/// Compteurs de POP3 d'un nœud.
#[derive(Debug, Default)]
pub struct Pop3Metrics {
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
    account_limit: AtomicU64,
    bytes_in: AtomicU64,
    bytes_out: AtomicU64,
    messages_read: AtomicU64,
    messages_top: AtomicU64,
    messages_deleted: AtomicU64,
    mailboxes_truncated: AtomicU64,
    conflicts_replayed: AtomicU64,
    conflicts_refused: AtomicU64,
    unexpected_codes: AtomicU64,
    /// Commandes par nom : `[ok, err]`, et durée cumulée en microsecondes.
    commands: Mutex<BTreeMap<&'static str, ([u64; 2], u64)>>,
}

fn bump(counter: &AtomicU64, amount: u64) {
    counter.fetch_add(amount, Ordering::Relaxed);
}

impl Pop3Metrics {
    pub(crate) fn session_opened(&self) {
        bump(&self.sessions, 1);
        self.open.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn session_closed(&self, authenticated: bool) {
        self.open.fetch_sub(1, Ordering::Relaxed);
        if authenticated {
            self.authenticated.fetch_sub(1, Ordering::Relaxed);
        }
    }

    pub(crate) fn auth_succeeded(&self) {
        bump(&self.auth_ok, 1);
        self.authenticated.fetch_add(1, Ordering::Relaxed);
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

    /// Échange `AUTH` illisible ou mécanisme inconnu.
    pub(crate) fn auth_malformed(&self) {
        bump(&self.auth_malformed, 1);
    }

    /// Authentification refusée : connexions du compte au plafond sur ce nœud.
    pub(crate) fn account_limit(&self) {
        bump(&self.account_limit, 1);
    }

    pub(crate) fn bytes(&self, received: u64, sent: u64) {
        bump(&self.bytes_in, received);
        bump(&self.bytes_out, sent);
    }

    /// Message envoyé par `RETR`.
    pub(crate) fn read(&self) {
        bump(&self.messages_read, 1);
    }

    /// Message envoyé par `TOP`.
    pub(crate) fn top(&self) {
        bump(&self.messages_top, 1);
    }

    /// Messages effacés à `QUIT`.
    pub(crate) fn deleted(&self, messages: u64) {
        bump(&self.messages_deleted, messages);
    }

    /// Boîte de plus de `pop3.max_messages` messages : les plus anciens seuls servis.
    pub(crate) fn truncated(&self) {
        bump(&self.mailboxes_truncated, 1);
    }

    pub(crate) fn conflict_replayed(&self) {
        bump(&self.conflicts_replayed, 1);
    }

    pub(crate) fn conflict_refused(&self) {
        bump(&self.conflicts_refused, 1);
    }

    /// Code d'erreur sans correspondance POP3 (`-ERR [SYS/TEMP]`, aucune erreur silencieuse).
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
        let mut values = BTreeMap::new();
        for (name, value) in [
            ("sessions", self.sessions.load(Ordering::Relaxed)),
            ("sessions_open", gauge(&self.open)),
            ("sessions_authenticated", gauge(&self.authenticated)),
            ("auth.ok", self.auth_ok.load(Ordering::Relaxed)),
            ("auth.invalid", self.auth_invalid.load(Ordering::Relaxed)),
            (
                "auth.forbidden",
                self.auth_forbidden.load(Ordering::Relaxed),
            ),
            ("auth.locked", self.auth_locked.load(Ordering::Relaxed)),
            (
                "auth.unavailable",
                self.auth_unavailable.load(Ordering::Relaxed),
            ),
            ("auth.full", self.auth_full.load(Ordering::Relaxed)),
            (
                "auth.malformed",
                self.auth_malformed.load(Ordering::Relaxed),
            ),
            (
                "auth.account_limit",
                self.account_limit.load(Ordering::Relaxed),
            ),
            ("bytes_received", self.bytes_in.load(Ordering::Relaxed)),
            ("bytes_sent", self.bytes_out.load(Ordering::Relaxed)),
            ("messages_read", self.messages_read.load(Ordering::Relaxed)),
            ("messages_top", self.messages_top.load(Ordering::Relaxed)),
            (
                "messages_deleted",
                self.messages_deleted.load(Ordering::Relaxed),
            ),
            (
                "mailboxes_truncated",
                self.mailboxes_truncated.load(Ordering::Relaxed),
            ),
            (
                "conflicts_replayed",
                self.conflicts_replayed.load(Ordering::Relaxed),
            ),
            (
                "conflicts_refused",
                self.conflicts_refused.load(Ordering::Relaxed),
            ),
            (
                "unexpected_codes",
                self.unexpected_codes.load(Ordering::Relaxed),
            ),
        ] {
            values.insert(name.to_string(), value);
        }
        let commands = self
            .commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for (name, (outcomes, micros)) in commands.iter() {
            let name = name.to_ascii_lowercase();
            for (outcome, value) in ["ok", "err"].iter().zip(outcomes) {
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
        let metrics = Pop3Metrics::default();
        metrics.session_opened();
        metrics.auth_succeeded();
        metrics.auth_refused(LoginRefusal::Invalid);
        metrics.command("RETR", true, 120);
        metrics.command("RETR", false, 30);
        metrics.read();
        metrics.deleted(4);
        let values = metrics.snapshot();
        assert_eq!(values["sessions_open"], 1);
        assert_eq!(values["sessions_authenticated"], 1);
        assert_eq!(values["auth.invalid"], 1);
        assert_eq!(values["commands.retr.ok"], 1);
        assert_eq!(values["commands.retr.err"], 1);
        assert_eq!(values["commands.retr.micros"], 150);
        assert_eq!(values["messages_read"], 1);
        assert_eq!(values["messages_deleted"], 4);
        metrics.session_closed(true);
        let values = metrics.snapshot();
        assert_eq!(values["sessions_open"], 0);
        assert_eq!(values["sessions_authenticated"], 0);
    }
}
