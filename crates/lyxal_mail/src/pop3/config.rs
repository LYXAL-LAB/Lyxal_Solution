// SPDX-License-Identifier: AGPL-3.0-only

//! Réglages de la session POP3 (section `[pop3]` de l'hôte, par nœud ; plan du lot 9, §6.2).

use std::ops::RangeInclusive;
use thiserror::Error;

/// Messages au plus de la photographie de la boîte (les plus anciens ; plan §6.2).
pub const DEFAULT_MAX_MESSAGES: u32 = 100_000;
/// Connexions par compte et par nœud (plan §6.2).
pub const DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT: u32 = 10;
/// Échecs d'authentification tolérés avant la fermeture (plan §6.2 : trois).
pub const MAX_AUTH_FAILURES: u32 = 3;
/// Essais d'une écriture refusée pour conflit de transaction (comme IMAP, décision I24).
pub const WRITE_ATTEMPTS: u32 = 5;

const MAX_MESSAGES: RangeInclusive<u32> = 1_000..=1_000_000;
const CONNECTIONS_PER_ACCOUNT: RangeInclusive<u32> = 1..=1_000;

/// Réglage hors bornes ; le message nomme le réglage fautif.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("pop3.{name} hors des bornes {min} à {max}")]
pub struct Pop3ConfigError {
    /// Réglage.
    pub name: &'static str,
    /// Borne basse.
    pub min: u64,
    /// Borne haute.
    pub max: u64,
}

/// Réglages de la session POP3 d'un nœud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pop3Config {
    /// Messages au plus de la photographie de `INBOX` (1 000 à 1 000 000) : au-delà, les plus
    /// anciens seuls (plus petits UID).
    pub max_messages: u32,
    /// `RETR` pose `\Seen` (vrai par défaut, comme Dovecot ; décision R8).
    pub mark_seen: bool,
    /// Connexions par compte, sur ce nœud (1 à 1 000).
    pub max_connections_per_account: u32,
}

impl Default for Pop3Config {
    fn default() -> Self {
        Self {
            max_messages: DEFAULT_MAX_MESSAGES,
            mark_seen: true,
            max_connections_per_account: DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT,
        }
    }
}

fn check(
    name: &'static str,
    value: u32,
    range: RangeInclusive<u32>,
) -> Result<(), Pop3ConfigError> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(Pop3ConfigError {
            name,
            min: (*range.start()).into(),
            max: (*range.end()).into(),
        })
    }
}

impl Pop3Config {
    /// Contrôle les bornes de chaque réglage.
    pub fn validate(&self) -> Result<(), Pop3ConfigError> {
        check("max_messages", self.max_messages, MAX_MESSAGES)?;
        check(
            "max_connections_per_account",
            self.max_connections_per_account,
            CONNECTIONS_PER_ACCOUNT,
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_bounds_name_the_setting() {
        assert_eq!(Pop3Config::default().validate(), Ok(()));
        let error = Pop3Config {
            max_messages: 999,
            ..Pop3Config::default()
        }
        .validate()
        .unwrap_err()
        .to_string();
        assert!(error.contains("pop3.max_messages"), "{error}");
        let error = Pop3Config {
            max_connections_per_account: 0,
            ..Pop3Config::default()
        }
        .validate()
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("pop3.max_connections_per_account"),
            "{error}"
        );
    }
}
