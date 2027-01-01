// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs du crate. Aucune ne contient de nom, d'`UID` ni de texte de fiche.

use lyxal_secrets::SecretsError;
use lyxal_surreal::{LyxalCallError, LyxalSurrealError};
use thiserror::Error;

/// Erreur d'un service de `lyxal_contacts`.
#[derive(Debug, Error)]
pub enum ContactsError {
    /// Refus d'une fonction SurrealQL (code `CONTACTS_*`), ou panne de la base.
    #[error("{0}")]
    Surreal(Box<LyxalSurrealError>),
    /// Coffre-fort, ou texte illisible (code `SECRETS_*`).
    #[error("{0}")]
    Secrets(Box<SecretsError>),
    /// Calcul arrêté avant sa fin.
    #[error("calcul interrompu")]
    Interrupted,
}

impl ContactsError {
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

    /// Détails du refus d'une fonction SurrealQL.
    pub(crate) fn details(&self) -> Option<&serde_json::Value> {
        match self {
            Self::Surreal(error) => match error.as_ref() {
                LyxalSurrealError::Call(LyxalCallError::Business(refusal)) => {
                    Some(&refusal.details)
                }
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
            Self::Interrupted => "INTERRUPTED".to_string(),
        }
    }

    /// Vrai si le même appel, refait plus tard, peut aboutir.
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
            Self::Interrupted => false,
        }
    }
}

impl From<LyxalSurrealError> for ContactsError {
    fn from(error: LyxalSurrealError) -> Self {
        Self::Surreal(Box::new(error))
    }
}

impl From<SecretsError> for ContactsError {
    fn from(error: SecretsError) -> Self {
        Self::Secrets(Box::new(error))
    }
}
