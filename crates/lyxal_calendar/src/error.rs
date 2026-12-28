// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs du crate. Aucune ne contient de nom, d'`UID` ni de texte d'agenda.

use lyxal_crypto::CryptoError;
use lyxal_secrets::SecretsError;
use lyxal_surreal::{LyxalCallError, LyxalSurrealError};
use thiserror::Error;

/// Erreur d'un service de `lyxal_calendar`.
#[derive(Debug, Error)]
pub enum CalendarError {
    /// Refus d'une fonction SurrealQL (code `CALENDAR_*`), ou panne de la base.
    #[error("{0}")]
    Surreal(Box<LyxalSurrealError>),
    /// Coffre-fort (code `SECRETS_*`).
    #[error("{0}")]
    Secrets(Box<SecretsError>),
    /// Texte altéré, ou chiffrement impossible.
    #[error("cryptographie : {0}")]
    Crypto(CryptoError),
}

impl CalendarError {
    /// Code du refus d'une fonction SurrealQL ; `None` pour une panne.
    pub fn refusal(&self) -> Option<&str> {
        match self {
            Self::Surreal(error) => match error.as_ref() {
                LyxalSurrealError::Call(LyxalCallError::Business(refusal)) => Some(&refusal.code),
                _ => None,
            },
            _ => None,
        }
    }

    /// Code stable, pour le journal.
    pub fn code(&self) -> String {
        match self {
            Self::Surreal(error) => match self.refusal() {
                Some(code) => code.to_string(),
                None => error.transport_info().map_or_else(
                    || "DATABASE_ERROR".to_string(),
                    |info| info.code.to_string(),
                ),
            },
            Self::Secrets(error) => error.code(),
            Self::Crypto(_) => "CALENDAR_CONTENT_UNREADABLE".to_string(),
        }
    }
}

impl From<LyxalSurrealError> for CalendarError {
    fn from(error: LyxalSurrealError) -> Self {
        Self::Surreal(Box::new(error))
    }
}

impl From<SecretsError> for CalendarError {
    fn from(error: SecretsError) -> Self {
        Self::Secrets(Box::new(error))
    }
}

impl From<CryptoError> for CalendarError {
    fn from(error: CryptoError) -> Self {
        Self::Crypto(error)
    }
}
