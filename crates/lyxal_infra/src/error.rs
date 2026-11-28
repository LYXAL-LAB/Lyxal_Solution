//! Erreurs du code Rust de `lyxal_infra` : appel SurrealQL refusé ou base injoignable, appel à
//! l'hébergeur en échec. Codes stables (`INFRA_*`, codes de transport de `lyxal_surreal`), jamais
//! de secret ni de nom de domaine dans les messages.

use lyxal_surreal::{LyxalCallError, LyxalSurrealError};

use crate::provider::ProviderError;

/// Erreur d'une passe, d'un essai de compte ou d'une vérification.
#[derive(Debug, thiserror::Error)]
// Même règle que lyxal_surreal : l'erreur commune de transport est grande par nature
#[allow(clippy::large_enum_variant)]
pub enum InfraError {
    /// Fonction SurrealQL refusée (code `INFRA_*`) ou base injoignable.
    #[error(transparent)]
    Surreal(#[from] LyxalSurrealError),
    /// Appel à l'hébergeur en échec.
    #[error(transparent)]
    Provider(#[from] ProviderError),
}

/// Résultat du code Rust de `lyxal_infra`.
pub type InfraResult<T> = Result<T, InfraError>;

impl InfraError {
    /// Code stable de l'erreur.
    pub fn code(&self) -> String {
        match self {
            Self::Surreal(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                business.code.clone()
            }
            Self::Surreal(other) => other
                .transport_info()
                .map_or("ERROR_INVALID_FUNCTION_RESPONSE", |info| info.code)
                .to_string(),
            Self::Provider(error) => error.code.to_string(),
        }
    }

    /// Vrai si une nouvelle tentative peut réussir : refus métier selon sa master data ; panne
    /// de la base toujours ; hébergeur selon la classe de l'erreur.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Surreal(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                business.retryable
            }
            Self::Surreal(_) => true,
            Self::Provider(error) => error.is_retryable(),
        }
    }

    /// Vrai si l'erreur est le refus métier `code`.
    pub fn is_code(&self, code: &str) -> bool {
        match self {
            Self::Surreal(error) => error.is_business_code(code),
            Self::Provider(error) => error.code == code,
        }
    }
}
