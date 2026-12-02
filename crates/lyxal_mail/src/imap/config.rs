// SPDX-License-Identifier: AGPL-3.0-only

//! Réglages de la session IMAP (section `[imap]` de l'hôte, par nœud ; plan du lot 8, §15,
//! décisions I22, I23, I31), veille (`IDLE`) et notifications comprises (sous-lot 8d), bornes
//! de la recherche (§13.2, décision I17, sous-lot 8e).

use lyxal_mail_proto::imap::{
    ImapLimits, LimitError, DEFAULT_APPEND_BYTES, DEFAULT_COMMAND_BYTES, DEFAULT_LINE_BYTES,
};
use std::ops::RangeInclusive;
use std::time::Duration;
use thiserror::Error;

/// Échecs d'authentification tolérés par défaut (Stalwart : 3).
pub const DEFAULT_MAX_AUTH_FAILURES: u32 = 3;
/// Délai par défaut avant l'authentification (Stalwart : 60 s).
pub const DEFAULT_UNAUTHENTICATED_TIMEOUT: Duration = Duration::from_secs(60);
/// Inactivité tolérée par défaut après l'authentification (RFC 9051 §5.4 : 30 min au moins).
pub const DEFAULT_AUTHENTICATED_TIMEOUT: Duration = Duration::from_secs(1_800);
/// Connexions par compte et par nœud (décision I31 ; Stalwart : 16).
pub const DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT: u32 = 20;
/// Commandes par minute et par compte au-delà desquelles les réponses sont retardées.
pub const DEFAULT_COMMANDS_PER_MINUTE_PER_ACCOUNT: u32 = 2_000;
/// Messages au plus d'un dossier sélectionné (§8.1).
pub const DEFAULT_MAX_SELECTED_MESSAGES: u32 = 2_000_000;
/// Messages lus par lot de `FETCH` (§9.1).
pub const DEFAULT_FETCH_BATCH: u32 = 500;
/// Partie décodée au plus pour `BINARY` (§9.4).
pub const DEFAULT_MAX_BINARY_BYTES: u64 = 64 << 20;
/// Messages au plus d'un `COPY` ou d'un `MOVE` (décision I13).
pub const DEFAULT_MAX_COPY_MESSAGES: u32 = 100_000;
/// Essais d'une écriture refusée pour conflit de transaction (décision I24).
pub const DEFAULT_WRITE_ATTEMPTS: u32 = 5;
/// Durée d'une veille (`IDLE`) avant `* BYE` (RFC 2177 ; Stalwart : 30 min).
pub const DEFAULT_IDLE_TIMEOUT: Duration = Duration::from_secs(1_800);
/// Signe de vie pendant une veille (`* OK Still here`, pratique de Dovecot).
pub const DEFAULT_IDLE_KEEPALIVE: Duration = Duration::from_secs(120);
/// Réveils regroupés d'une session : une relecture au plus par intervalle (§12.3).
pub const DEFAULT_NOTIFY_COALESCE: Duration = Duration::from_millis(100);
/// Messages parcourus en base au plus par une recherche (§13.2).
pub const DEFAULT_SEARCH_MAX_MESSAGES: u32 = 500_000;
/// Durée au plus d'une recherche (§13.2).
pub const DEFAULT_SEARCH_TIMEOUT: Duration = Duration::from_secs(30);
/// Messages lus au plus pour chercher dans le texte (`BODY`, `TEXT`, `HEADER` hors enveloppe ;
/// §13.2, question Q5).
pub const DEFAULT_SEARCH_CONTENT_MAX_MESSAGES: u32 = 2_000;
/// Octets lus au plus pour chercher dans le texte (§13.2).
pub const DEFAULT_SEARCH_CONTENT_MAX_BYTES: u64 = 256 << 20;
/// Messages trouvés au plus par un tri (`SORT`, plan du lot 9, §5.3).
pub const DEFAULT_SORT_MAX_MESSAGES: u32 = 200_000;
/// Messages trouvés au plus par un calcul de fils (`THREAD`, plan du lot 9, §5.3).
pub const DEFAULT_THREAD_MAX_MESSAGES: u32 = 100_000;

const AUTH_FAILURES: RangeInclusive<u32> = 1..=10;
const UNAUTHENTICATED_TIMEOUT: RangeInclusive<u64> = 10..=600;
const AUTHENTICATED_TIMEOUT: RangeInclusive<u64> = 1_800..=7_200;
const CONNECTIONS_PER_ACCOUNT: RangeInclusive<u32> = 1..=1_000;
const COMMANDS_PER_MINUTE: RangeInclusive<u32> = 10..=100_000;
const SELECTED_MESSAGES: RangeInclusive<u32> = 1_000..=10_000_000;
const FETCH_BATCH: RangeInclusive<u32> = 50..=5_000;
const BINARY_BYTES: RangeInclusive<u64> = (1 << 20)..=(1 << 30);
const COPY_MESSAGES: RangeInclusive<u32> = 500..=10_000_000;
const WRITE_ATTEMPTS: RangeInclusive<u32> = 1..=10;
const IDLE_TIMEOUT: RangeInclusive<u64> = 300..=7_200;
const SORT_MESSAGES: RangeInclusive<u32> = 100..=2_000_000;
const THREAD_MESSAGES: RangeInclusive<u32> = 100..=1_000_000;
const IDLE_KEEPALIVE: RangeInclusive<u64> = 0..=600;
const NOTIFY_COALESCE: RangeInclusive<u64> = 10..=5_000;
const SEARCH_MESSAGES: RangeInclusive<u32> = 100..=10_000_000;
const SEARCH_TIMEOUT: RangeInclusive<u64> = 5..=600;
const SEARCH_CONTENT_MESSAGES: RangeInclusive<u32> = 0..=20_000;
const SEARCH_CONTENT_BYTES: RangeInclusive<u64> = 0..=(1 << 30);

/// Réglage hors bornes ; le message nomme le réglage fautif.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ImapConfigError {
    /// Borne de la syntaxe (`max_line_bytes`, `max_command_bytes`, `max_append_bytes`).
    #[error("{0}")]
    Syntax(#[from] LimitError),
    /// Autre réglage hors de ses bornes.
    #[error("imap.{name} hors des bornes {min} à {max}")]
    OutOfRange {
        /// Réglage.
        name: &'static str,
        /// Borne basse.
        min: u64,
        /// Borne haute.
        max: u64,
    },
}

/// Réglages de la session IMAP d'un nœud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImapConfig {
    /// Ligne de commande, littéraux exclus (8 192 à 1 Mio).
    pub max_line_bytes: usize,
    /// Commande entière, littéraux compris, message d'`APPEND` exclu (64 Kio à 16 Mio).
    pub max_command_bytes: usize,
    /// Message d'`APPEND` (1 Mio à 1 Gio) ; `APPENDLIMIT` est la plus petite de cette valeur et
    /// de la taille maximale d'un message de l'organisation.
    pub max_append_bytes: u32,
    /// Échecs d'authentification avant `* BYE` (1 à 10).
    pub max_auth_failures: u32,
    /// Délai avant l'authentification (10 à 600 s).
    pub unauthenticated_timeout: Duration,
    /// Inactivité tolérée après l'authentification (1 800 à 7 200 s).
    pub authenticated_timeout: Duration,
    /// Connexions par compte, sur ce nœud (1 à 1 000).
    pub max_connections_per_account: u32,
    /// Commandes par minute et par compte, sur ce nœud, au-delà desquelles les réponses sont
    /// retardées (10 à 100 000 ; aucun refus).
    pub commands_per_minute_per_account: u32,
    /// Messages au plus d'un dossier sélectionné (1 000 à 10 000 000).
    pub max_selected_messages: u32,
    /// Messages lus par lot de `FETCH` (50 à 5 000).
    pub fetch_batch: u32,
    /// Partie décodée au plus pour `BINARY` (1 Mio à 1 Gio).
    pub max_binary_bytes: u64,
    /// Messages au plus d'un `COPY` ou d'un `MOVE` (500 à 10 000 000).
    pub max_copy_messages: u32,
    /// Essais d'une écriture refusée pour conflit de transaction (1 à 10).
    pub write_attempts: u32,
    /// Durée d'une veille avant `* BYE` (300 à 7 200 s).
    pub idle_timeout: Duration,
    /// Signe de vie pendant une veille (0 à 600 s ; 0 : aucun).
    pub idle_keepalive: Duration,
    /// Intervalle minimal entre deux relectures d'une session réveillée (10 à 5 000 ms).
    pub notify_coalesce: Duration,
    /// Messages parcourus en base au plus par une recherche (100 à 10 000 000) ; au-delà,
    /// `NO [LIMIT]`.
    pub search_max_messages: u32,
    /// Durée au plus d'une recherche (5 à 600 s) ; au-delà, `NO [LIMIT]`.
    pub search_timeout: Duration,
    /// Messages lus au plus pour chercher dans le texte, après les autres critères (0 à
    /// 20 000 ; 0 : recherche dans le texte toujours refusée) ; au-delà, `NO [LIMIT]` sans rien
    /// lire.
    pub search_content_max_messages: u32,
    /// Octets lus au plus pour chercher dans le texte (0 à 1 Gio).
    pub search_content_max_bytes: u64,
    /// Messages trouvés au plus par `SORT` (100 à 2 000 000) ; au-delà, `NO [LIMIT]` sans rien
    /// lire.
    pub sort_max_messages: u32,
    /// Messages trouvés au plus par `THREAD` (100 à 1 000 000) ; au-delà, `NO [LIMIT]`.
    pub thread_max_messages: u32,
}

impl Default for ImapConfig {
    fn default() -> Self {
        Self {
            max_line_bytes: DEFAULT_LINE_BYTES,
            max_command_bytes: DEFAULT_COMMAND_BYTES,
            max_append_bytes: DEFAULT_APPEND_BYTES,
            max_auth_failures: DEFAULT_MAX_AUTH_FAILURES,
            unauthenticated_timeout: DEFAULT_UNAUTHENTICATED_TIMEOUT,
            authenticated_timeout: DEFAULT_AUTHENTICATED_TIMEOUT,
            max_connections_per_account: DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT,
            commands_per_minute_per_account: DEFAULT_COMMANDS_PER_MINUTE_PER_ACCOUNT,
            max_selected_messages: DEFAULT_MAX_SELECTED_MESSAGES,
            fetch_batch: DEFAULT_FETCH_BATCH,
            max_binary_bytes: DEFAULT_MAX_BINARY_BYTES,
            max_copy_messages: DEFAULT_MAX_COPY_MESSAGES,
            write_attempts: DEFAULT_WRITE_ATTEMPTS,
            idle_timeout: DEFAULT_IDLE_TIMEOUT,
            idle_keepalive: DEFAULT_IDLE_KEEPALIVE,
            notify_coalesce: DEFAULT_NOTIFY_COALESCE,
            search_max_messages: DEFAULT_SEARCH_MAX_MESSAGES,
            search_timeout: DEFAULT_SEARCH_TIMEOUT,
            search_content_max_messages: DEFAULT_SEARCH_CONTENT_MAX_MESSAGES,
            search_content_max_bytes: DEFAULT_SEARCH_CONTENT_MAX_BYTES,
            sort_max_messages: DEFAULT_SORT_MAX_MESSAGES,
            thread_max_messages: DEFAULT_THREAD_MAX_MESSAGES,
        }
    }
}

fn check<T: Copy + Into<u64> + PartialOrd>(
    name: &'static str,
    value: T,
    range: RangeInclusive<T>,
) -> Result<(), ImapConfigError> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(ImapConfigError::OutOfRange {
            name,
            min: (*range.start()).into(),
            max: (*range.end()).into(),
        })
    }
}

impl ImapConfig {
    /// Contrôle les bornes de chaque réglage.
    pub fn validate(&self) -> Result<(), ImapConfigError> {
        self.syntax_limits()?;
        check("max_auth_failures", self.max_auth_failures, AUTH_FAILURES)?;
        check(
            "unauthenticated_timeout_seconds",
            self.unauthenticated_timeout.as_secs(),
            UNAUTHENTICATED_TIMEOUT,
        )?;
        check(
            "authenticated_timeout_seconds",
            self.authenticated_timeout.as_secs(),
            AUTHENTICATED_TIMEOUT,
        )?;
        check(
            "max_connections_per_account",
            self.max_connections_per_account,
            CONNECTIONS_PER_ACCOUNT,
        )?;
        check(
            "commands_per_minute_per_account",
            self.commands_per_minute_per_account,
            COMMANDS_PER_MINUTE,
        )?;
        check(
            "max_selected_messages",
            self.max_selected_messages,
            SELECTED_MESSAGES,
        )?;
        check("fetch_batch", self.fetch_batch, FETCH_BATCH)?;
        check("max_binary_bytes", self.max_binary_bytes, BINARY_BYTES)?;
        check("max_copy_messages", self.max_copy_messages, COPY_MESSAGES)?;
        check("write_attempts", self.write_attempts, WRITE_ATTEMPTS)?;
        check(
            "idle_timeout_seconds",
            self.idle_timeout.as_secs(),
            IDLE_TIMEOUT,
        )?;
        check(
            "idle_keepalive_seconds",
            self.idle_keepalive.as_secs(),
            IDLE_KEEPALIVE,
        )?;
        check(
            "notify_coalesce_ms",
            u64::try_from(self.notify_coalesce.as_millis()).unwrap_or(u64::MAX),
            NOTIFY_COALESCE,
        )?;
        check(
            "search_max_messages",
            self.search_max_messages,
            SEARCH_MESSAGES,
        )?;
        check(
            "search_timeout_seconds",
            self.search_timeout.as_secs(),
            SEARCH_TIMEOUT,
        )?;
        check(
            "search_content_max_messages",
            self.search_content_max_messages,
            SEARCH_CONTENT_MESSAGES,
        )?;
        check(
            "search_content_max_bytes",
            self.search_content_max_bytes,
            SEARCH_CONTENT_BYTES,
        )?;
        check("sort_max_messages", self.sort_max_messages, SORT_MESSAGES)?;
        check(
            "thread_max_messages",
            self.thread_max_messages,
            THREAD_MESSAGES,
        )?;
        Ok(())
    }

    /// Bornes de la syntaxe (`lyxal_mail_proto::imap`).
    pub fn syntax_limits(&self) -> Result<ImapLimits, ImapConfigError> {
        Ok(ImapLimits::new(
            self.max_line_bytes,
            self.max_command_bytes,
            self.max_append_bytes,
        )?)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_bounds_name_the_setting() {
        assert_eq!(ImapConfig::default().validate(), Ok(()));
        let config = ImapConfig {
            fetch_batch: 10,
            ..ImapConfig::default()
        };
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("imap.fetch_batch"), "{error}");
        let config = ImapConfig {
            authenticated_timeout: Duration::from_secs(60),
            ..ImapConfig::default()
        };
        assert!(config.validate().is_err());
        let config = ImapConfig {
            idle_timeout: Duration::from_secs(60),
            ..ImapConfig::default()
        };
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("imap.idle_timeout_seconds"), "{error}");
        let config = ImapConfig {
            notify_coalesce: Duration::from_millis(1),
            ..ImapConfig::default()
        };
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("imap.notify_coalesce_ms"), "{error}");
        let config = ImapConfig {
            idle_keepalive: Duration::ZERO,
            ..ImapConfig::default()
        };
        assert_eq!(config.validate(), Ok(()));
        let config = ImapConfig {
            search_timeout: Duration::from_secs(1),
            ..ImapConfig::default()
        };
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("imap.search_timeout_seconds"), "{error}");
        let config = ImapConfig {
            search_content_max_messages: 0,
            search_content_max_bytes: 0,
            ..ImapConfig::default()
        };
        assert_eq!(config.validate(), Ok(()));
        let config = ImapConfig {
            sort_max_messages: 99,
            ..ImapConfig::default()
        };
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("imap.sort_max_messages"), "{error}");
        let config = ImapConfig {
            thread_max_messages: 1_000_001,
            ..ImapConfig::default()
        };
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("imap.thread_max_messages"), "{error}");
        let config = ImapConfig {
            max_line_bytes: 10,
            ..ImapConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ImapConfigError::Syntax(LimitError::LineBytes))
        ));
    }
}
