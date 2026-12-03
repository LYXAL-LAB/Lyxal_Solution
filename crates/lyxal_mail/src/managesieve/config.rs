// SPDX-License-Identifier: AGPL-3.0-only

//! Réglages de la session ManageSieve (section `[managesieve]` de l'hôte, par nœud ; plan du
//! lot 10, §4.6).

use std::ops::RangeInclusive;
use thiserror::Error;

/// Connexions par compte et par nœud (plan §4.6 : cinq).
pub const DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT: u32 = 5;
/// Commandes par minute et par compte au-delà desquelles chaque commande attend (plan §4.6 :
/// 120 ; retard, aucun refus).
pub const DEFAULT_COMMANDS_PER_MINUTE_PER_ACCOUNT: u32 = 120;
/// Échecs d'authentification tolérés avant la fermeture (plan §4.6 : trois, puis `BYE`).
pub const MAX_AUTH_FAILURES: u32 = 3;

const CONNECTIONS_PER_ACCOUNT: RangeInclusive<u32> = 1..=1_000;
const COMMANDS_PER_MINUTE: RangeInclusive<u32> = 10..=100_000;

/// Réglage hors bornes ; le message nomme le réglage fautif.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("managesieve.{name} hors des bornes {min} à {max}")]
pub struct ManageSieveConfigError {
    /// Réglage.
    pub name: &'static str,
    /// Borne basse.
    pub min: u64,
    /// Borne haute.
    pub max: u64,
}

/// Réglages de la session ManageSieve d'un nœud. La taille d'un script et le nombre de
/// redirections annoncé viennent des réglages de l'organisation (`mail_settings`), lus à
/// l'authentification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManageSieveConfig {
    /// Connexions par compte, sur ce nœud (1 à 1 000).
    pub max_connections_per_account: u32,
    /// Commandes par minute et par compte, sur ce nœud, au-delà desquelles chaque commande
    /// attend la fin de la minute (10 à 100 000).
    pub commands_per_minute_per_account: u32,
}

impl Default for ManageSieveConfig {
    fn default() -> Self {
        Self {
            max_connections_per_account: DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT,
            commands_per_minute_per_account: DEFAULT_COMMANDS_PER_MINUTE_PER_ACCOUNT,
        }
    }
}

fn check(
    name: &'static str,
    value: u32,
    range: RangeInclusive<u32>,
) -> Result<(), ManageSieveConfigError> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(ManageSieveConfigError {
            name,
            min: (*range.start()).into(),
            max: (*range.end()).into(),
        })
    }
}

impl ManageSieveConfig {
    /// Contrôle les bornes de chaque réglage.
    pub fn validate(&self) -> Result<(), ManageSieveConfigError> {
        check(
            "max_connections_per_account",
            self.max_connections_per_account,
            CONNECTIONS_PER_ACCOUNT,
        )?;
        check(
            "commands_per_minute_per_account",
            self.commands_per_minute_per_account,
            COMMANDS_PER_MINUTE,
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_bounds_name_the_setting() {
        assert_eq!(ManageSieveConfig::default().validate(), Ok(()));
        let error = ManageSieveConfig {
            max_connections_per_account: 0,
            ..ManageSieveConfig::default()
        }
        .validate()
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("managesieve.max_connections_per_account"),
            "{error}"
        );
        let error = ManageSieveConfig {
            commands_per_minute_per_account: 9,
            ..ManageSieveConfig::default()
        }
        .validate()
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("managesieve.commands_per_minute_per_account"),
            "{error}"
        );
    }
}
