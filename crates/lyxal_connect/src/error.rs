//! Erreurs du code Rust de `lyxal_connect` : refus d'une fonction SurrealQL (codes
//! `CONNECT_*` de la base) ou base injoignable, refus constaté en Rust (fichier de connecteur,
//! description de requête, fonction de connecteur hors contrat). Codes stables, jamais de secret,
//! de corps ni d'adresse dans les messages.

use lyxal_surreal::{LyxalCallError, LyxalSurrealError};

/// Erreur de `lyxal_connect`.
#[derive(Debug, thiserror::Error)]
// Même règle que lyxal_surreal : l'erreur commune de transport est grande par nature
#[allow(clippy::large_enum_variant)]
pub enum ConnectError {
    /// Fonction SurrealQL refusée (code `CONNECT_*`, `AUTH_*`) ou base injoignable.
    #[error(transparent)]
    Surreal(#[from] LyxalSurrealError),
    /// Refus constaté en Rust : code `CONNECT_*` et détail court, sans secret.
    #[error("{code} : {detail}")]
    Refused {
        /// Code `CONNECT_*` (master data de `lyxal_connect`).
        code: &'static str,
        /// Détail court (règle, ligne, champ), sans secret ni donnée.
        detail: String,
    },
}

/// Résultat du code Rust de `lyxal_connect`.
pub type ConnectResult<T> = Result<T, ConnectError>;

/// Fichier de connecteur refusé par le contrôle (liste blanche).
pub const FORBIDDEN_STATEMENT: &str = "CONNECT_DEFINITION_FORBIDDEN_STATEMENT";
/// Données d'un connecteur hors format, ou installation refusée par la base.
pub const DEFINITION_INVALID: &str = "CONNECT_DEFINITION_INVALID";
/// Description de requête refusée par Rust (rien n'est envoyé).
pub const REQUEST_INVALID: &str = "CONNECT_REQUEST_INVALID";
/// Fonction de connecteur en erreur, hors délai ou hors contrat.
pub const CONNECTOR_FAILED: &str = "CONNECT_CONNECTOR_FAILED";

impl ConnectError {
    /// Refus local de code `code`.
    pub fn refused(code: &'static str, detail: impl Into<String>) -> Self {
        Self::Refused {
            code,
            detail: detail.into(),
        }
    }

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
            Self::Refused { code, .. } => (*code).to_string(),
        }
    }

    /// Vrai si l'erreur porte le code `code`.
    pub fn is_code(&self, code: &str) -> bool {
        match self {
            Self::Surreal(error) => error.is_business_code(code),
            Self::Refused { code: own, .. } => *own == code,
        }
    }

    /// Vrai si une nouvelle tentative peut réussir : refus métier selon sa master data ; panne
    /// de la base toujours ; refus local jamais (le contenu doit changer).
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Surreal(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                business.retryable
            }
            Self::Surreal(_) => true,
            Self::Refused { .. } => false,
        }
    }
}
