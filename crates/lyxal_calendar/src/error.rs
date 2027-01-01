// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs du crate. Aucune ne contient de nom, d'`UID` ni de texte d'agenda.

use lyxal_crypto::CryptoError;
use lyxal_mail::MailError;
use lyxal_secrets::SecretsError;
use lyxal_surreal::{LyxalCallError, LyxalSurrealError};
use thiserror::Error;

/// Erreur d'un service de `lyxal_calendar`.
#[derive(Debug, Error)]
pub enum CalendarError {
    /// Refus d'une fonction SurrealQL (code `CALENDAR_*`), ou panne de la base.
    #[error("{0}")]
    Surreal(Box<LyxalSurrealError>),
    /// Coffre-fort, ou texte illisible (code `SECRETS_*`).
    #[error("{0}")]
    Secrets(Box<SecretsError>),
    /// Lecture d'un courrier (code `MAIL_*`).
    #[error("{0}")]
    Mail(Box<MailError>),
    /// Secret d'un rappel non scellé.
    #[error("{0}")]
    Crypto(#[from] CryptoError),
    /// Texte rangé que personne ne sait lire.
    #[error("texte illisible")]
    Unreadable,
    /// Budget mémoire du nœud épuisé.
    #[error("mémoire du nœud épuisée")]
    Memory,
    /// Calcul arrêté avant sa fin.
    #[error("calcul interrompu")]
    Interrupted,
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

    /// Vrai si refaire l'appel peut réussir.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Surreal(error) => match error.as_ref() {
                LyxalSurrealError::Call(LyxalCallError::Business(refusal)) => refusal.retryable,
                LyxalSurrealError::Call(_) => false,
                other => {
                    other.is_transient_conflict()
                        || other.transport_info().is_some_and(|info| info.retryable)
                }
            },
            Self::Secrets(error) => error.is_retryable(),
            Self::Memory => true,
            Self::Mail(_) | Self::Crypto(_) | Self::Unreadable | Self::Interrupted => false,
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
            Self::Mail(error) => error.code(),
            Self::Crypto(_) => "CRYPTO_ERROR".to_string(),
            Self::Unreadable => "UNREADABLE".to_string(),
            Self::Memory => "MEMORY".to_string(),
            Self::Interrupted => "INTERRUPTED".to_string(),
        }
    }
}

impl From<LyxalSurrealError> for CalendarError {
    fn from(error: LyxalSurrealError) -> Self {
        Self::Surreal(Box::new(error))
    }
}

impl From<MailError> for CalendarError {
    fn from(error: MailError) -> Self {
        Self::Mail(Box::new(error))
    }
}

impl From<SecretsError> for CalendarError {
    fn from(error: SecretsError) -> Self {
        Self::Secrets(Box::new(error))
    }
}
