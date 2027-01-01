// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures d'IMAP d'un nœud (plan du lot 8, §18.3) : sessions ouvertes et par état,
//! authentifications par issue, commandes par nom et par issue, octets, messages lus, déposés,
//! copiés, déplacés et effacés, conflits rejoués et refusés, codes inattendus ; veilles en cours,
//! relectures après une notification et relectures de repli (sous-lot 8d) ; recherches,
//! messages parcourus en base, messages lus pour le texte et recherches refusées par une borne
//! (sous-lot 8e). Aucune adresse, aucun compte, aucun dossier, aucun critère.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::Mutex;

use crate::login::LoginRefusal;

/// Issue d'une commande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Ok,
    No,
    Bad,
}

/// État d'une session ouverte, pour la jauge des sessions par état.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gauge {
    NotAuthenticated,
    Authenticated,
    Selected,
}

/// Compteurs d'IMAP d'un nœud.
#[derive(Debug, Default)]
pub struct ImapMetrics {
    sessions: AtomicU64,
    open: AtomicI64,
    not_authenticated: AtomicI64,
    authenticated: AtomicI64,
    selected: AtomicI64,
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
    messages_appended: AtomicU64,
    messages_copied: AtomicU64,
    messages_moved: AtomicU64,
    messages_expunged: AtomicU64,
    conflicts_replayed: AtomicU64,
    conflicts_refused: AtomicU64,
    unexpected_codes: AtomicU64,
    commands_delayed: AtomicU64,
    idle: AtomicI64,
    idle_timeouts: AtomicU64,
    notified_reads: AtomicU64,
    refresh_failures: AtomicU64,
    fallback_reads: AtomicU64,
    searches: AtomicU64,
    search_scanned: AtomicU64,
    search_content_read: AtomicU64,
    search_limited: AtomicU64,
    /// Commandes par nom : `[ok, no, bad]`, et durée cumulée en microsecondes.
    commands: Mutex<BTreeMap<&'static str, ([u64; 3], u64)>>,
}

fn bump(counter: &AtomicU64, amount: u64) {
    counter.fetch_add(amount, Ordering::Relaxed);
}

impl ImapMetrics {
    pub(crate) fn session_opened(&self) {
        bump(&self.sessions, 1);
        self.open.fetch_add(1, Ordering::Relaxed);
        self.gauge(Gauge::NotAuthenticated)
            .fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn session_closed(&self, state: Gauge) {
        self.open.fetch_sub(1, Ordering::Relaxed);
        self.gauge(state).fetch_sub(1, Ordering::Relaxed);
    }

    /// Passage d'une session d'un état à un autre.
    pub(crate) fn transition(&self, from: Gauge, to: Gauge) {
        if from != to {
            self.gauge(from).fetch_sub(1, Ordering::Relaxed);
            self.gauge(to).fetch_add(1, Ordering::Relaxed);
        }
    }

    fn gauge(&self, state: Gauge) -> &AtomicI64 {
        match state {
            Gauge::NotAuthenticated => &self.not_authenticated,
            Gauge::Authenticated => &self.authenticated,
            Gauge::Selected => &self.selected,
        }
    }

    pub(crate) fn auth_succeeded(&self) {
        bump(&self.auth_ok, 1);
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

    /// Échange `AUTHENTICATE` illisible, annulé, ou mécanisme inconnu.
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

    pub(crate) fn read(&self, messages: u64) {
        bump(&self.messages_read, messages);
    }

    pub(crate) fn appended(&self) {
        bump(&self.messages_appended, 1);
    }

    pub(crate) fn copied(&self, messages: u64) {
        bump(&self.messages_copied, messages);
    }

    pub(crate) fn moved(&self, messages: u64) {
        bump(&self.messages_moved, messages);
    }

    pub(crate) fn expunged(&self, messages: u64) {
        bump(&self.messages_expunged, messages);
    }

    pub(crate) fn conflict_replayed(&self) {
        bump(&self.conflicts_replayed, 1);
    }

    pub(crate) fn conflict_refused(&self) {
        bump(&self.conflicts_refused, 1);
    }

    /// Code d'erreur sans correspondance IMAP (`NO [SERVERBUG]`, aucune erreur silencieuse).
    pub(crate) fn unexpected(&self) {
        bump(&self.unexpected_codes, 1);
    }

    /// Commande retardée (cadence du compte dépassée).
    pub(crate) fn delayed(&self) {
        bump(&self.commands_delayed, 1);
    }

    /// Veille commencée (`IDLE`).
    pub(crate) fn idle_started(&self) {
        self.idle.fetch_add(1, Ordering::Relaxed);
    }

    /// Veille finie (`DONE`, délai, fermeture).
    pub(crate) fn idle_ended(&self) {
        self.idle.fetch_sub(1, Ordering::Relaxed);
    }

    /// Veille fermée au bout de `imap.idle_timeout_seconds`.
    pub(crate) fn idle_timeout(&self) {
        bump(&self.idle_timeouts, 1);
    }

    /// Vue relue après une notification du hub.
    pub(crate) fn notified_read(&self) {
        bump(&self.notified_reads, 1);
    }

    /// Relecture de la vue pendant une veille en échec (base indisponible, lecture refusée) ;
    /// elle est reprise après un délai.
    pub(crate) fn refresh_failed(&self) {
        bump(&self.refresh_failures, 1);
    }

    /// Dossier relu par le repli (requête `LIVE` inactive).
    pub(crate) fn fallback_read(&self) {
        bump(&self.fallback_reads, 1);
    }

    /// Recherche menée à son terme : messages parcourus en base, messages lus pour le texte.
    pub(crate) fn searched(&self, scanned: u64, content_read: u64) {
        bump(&self.searches, 1);
        bump(&self.search_scanned, scanned);
        bump(&self.search_content_read, content_read);
    }

    /// Recherche refusée par une borne (`NO [LIMIT]`).
    pub(crate) fn search_limited(&self) {
        bump(&self.search_limited, 1);
    }

    pub(crate) fn command(&self, name: &'static str, outcome: Outcome, micros: u64) {
        let mut commands = self
            .commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let entry = commands.entry(name).or_default();
        let index = match outcome {
            Outcome::Ok => 0,
            Outcome::No => 1,
            Outcome::Bad => 2,
        };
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
            ("sessions_not_authenticated", gauge(&self.not_authenticated)),
            ("sessions_authenticated", gauge(&self.authenticated)),
            ("sessions_selected", gauge(&self.selected)),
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
            (
                "messages_appended",
                self.messages_appended.load(Ordering::Relaxed),
            ),
            (
                "messages_copied",
                self.messages_copied.load(Ordering::Relaxed),
            ),
            (
                "messages_moved",
                self.messages_moved.load(Ordering::Relaxed),
            ),
            (
                "messages_expunged",
                self.messages_expunged.load(Ordering::Relaxed),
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
            (
                "commands_delayed",
                self.commands_delayed.load(Ordering::Relaxed),
            ),
            ("sessions_idle", gauge(&self.idle)),
            ("idle.timeouts", self.idle_timeouts.load(Ordering::Relaxed)),
            (
                "idle.notified_reads",
                self.notified_reads.load(Ordering::Relaxed),
            ),
            (
                "idle.refresh_failures",
                self.refresh_failures.load(Ordering::Relaxed),
            ),
            (
                "idle.fallback_reads",
                self.fallback_reads.load(Ordering::Relaxed),
            ),
            ("search.done", self.searches.load(Ordering::Relaxed)),
            (
                "search.scanned",
                self.search_scanned.load(Ordering::Relaxed),
            ),
            (
                "search.content_read",
                self.search_content_read.load(Ordering::Relaxed),
            ),
            (
                "search.limited",
                self.search_limited.load(Ordering::Relaxed),
            ),
        ] {
            values.insert(name.to_string(), value);
        }
        let commands = self
            .commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for (name, (outcomes, micros)) in commands.iter() {
            let name = name.to_ascii_lowercase().replace(' ', "_");
            for (outcome, value) in ["ok", "no", "bad"].iter().zip(outcomes) {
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
        let metrics = ImapMetrics::default();
        metrics.session_opened();
        metrics.transition(Gauge::NotAuthenticated, Gauge::Authenticated);
        metrics.auth_succeeded();
        metrics.auth_refused(LoginRefusal::Forbidden);
        metrics.command("UID FETCH", Outcome::Ok, 120);
        metrics.command("UID FETCH", Outcome::No, 30);
        metrics.searched(5_000, 12);
        metrics.search_limited();
        let values = metrics.snapshot();
        assert_eq!(values["sessions_open"], 1);
        assert_eq!(values["sessions_authenticated"], 1);
        assert_eq!(values["sessions_not_authenticated"], 0);
        assert_eq!(values["auth.forbidden"], 1);
        assert_eq!(values["commands.uid_fetch.ok"], 1);
        assert_eq!(values["commands.uid_fetch.no"], 1);
        assert_eq!(values["commands.uid_fetch.micros"], 150);
        assert_eq!(values["search.done"], 1);
        assert_eq!(values["search.scanned"], 5_000);
        assert_eq!(values["search.content_read"], 12);
        assert_eq!(values["search.limited"], 1);
        metrics.session_closed(Gauge::Authenticated);
        assert_eq!(metrics.snapshot()["sessions_open"], 0);
    }
}
