//! Erreurs du code Rust de `lyxal_connect` : refus d'une fonction SurrealQL (codes
//! `CONNECT_*` de la base) ou base injoignable, refus constaté en Rust (fichier de connecteur,
//! description de requête, fonction de connecteur hors contrat). Codes stables, jamais de secret,
//! de corps ni d'adresse dans les messages.

use lyxal_surreal::{LyxalCallError, LyxalSurrealError};

use crate::checker::Violation;

/// Erreur de `lyxal_connect`.
#[derive(Debug, thiserror::Error)]
// Même règle que lyxal_surreal : l'erreur commune de transport est grande par nature
#[allow(clippy::large_enum_variant)]
pub enum ConnectError {
    /// Fonction SurrealQL refusée (code `CONNECT_*`, `AUTH_*`) ou base injoignable.
    #[error(transparent)]
    Surreal(#[from] LyxalSurrealError),
    /// Paquet de connecteur refusé par le contrôle : première règle enfreinte, son fichier et
    /// sa ligne. Code `CONNECT_DEFINITION_FORBIDDEN_STATEMENT` pour une règle d'un fichier
    /// SurrealQL (liste blanche), `CONNECT_PACKAGE_INVALID` pour une règle du paquet
    /// (disposition, JSON, déclaration, taille du paquet).
    #[error("{} : règle {} fichier {} ligne {} : {}", forbidden_code(.0), .0.rule, .0.file, .0.line, .0.detail)]
    Forbidden(Violation),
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
/// Paquet de connecteur refusé (disposition, JSON fermé, déclaration, taille).
pub const PACKAGE_INVALID: &str = "CONNECT_PACKAGE_INVALID";
/// Paquet inconnu (aucun enregistrement pour ce connecteur et cette majeure).
pub const PACKAGE_NOT_FOUND: &str = "CONNECT_PACKAGE_NOT_FOUND";
/// Version qui n'est pas plus récente que celle en service.
pub const VERSION_NOT_NEWER: &str = "CONNECT_DEFINITION_VERSION_NOT_NEWER";
/// Paquet de la release annoncé, pas encore enregistré au catalogue.
pub const CATALOG_REGISTERING: &str = "CONNECT_CATALOG_REGISTERING";
/// Connecteur enregistré mais pas encore installé : l'hôte l'installe.
pub const INSTALL_REQUIRED: &str = "CONNECT_DEFINITION_INSTALL_REQUIRED";
/// Données d'un connecteur hors format, ou installation refusée par la base.
pub const DEFINITION_INVALID: &str = "CONNECT_DEFINITION_INVALID";
/// Description de requête refusée par Rust (rien n'est envoyé).
pub const REQUEST_INVALID: &str = "CONNECT_REQUEST_INVALID";
/// Fonction de connecteur en erreur, hors délai ou hors contrat.
pub const CONNECTOR_FAILED: &str = "CONNECT_CONNECTOR_FAILED";
/// Destination refusée (hôte non déclaré ou non permis, adresse interne) : rien n'est parti.
pub const DESTINATION_FORBIDDEN: &str = "CONNECT_DESTINATION_FORBIDDEN";
/// Service extérieur indisponible (réseau, délai, `5xx`).
pub const REMOTE_UNAVAILABLE: &str = "CONNECT_REMOTE_UNAVAILABLE";
/// Débit dépassé chez le service extérieur.
pub const REMOTE_RATE_LIMITED: &str = "CONNECT_REMOTE_RATE_LIMITED";
/// Identifiants refusés par le service extérieur.
pub const REMOTE_AUTH_FAILED: &str = "CONNECT_REMOTE_AUTH_FAILED";
/// Écriture partie sans réponse lisible : jamais rejouée.
pub const OUTCOME_UNKNOWN: &str = "CONNECT_OUTCOME_UNKNOWN";
/// Réponse plus grande que la limite.
pub const RESPONSE_TOO_LARGE: &str = "CONNECT_RESPONSE_TOO_LARGE";
/// Réponse illisible, ou d'une autre forme que celle que l'opération déclare.
pub const RESPONSE_INVALID: &str = "CONNECT_RESPONSE_INVALID";
/// Appel arrêté par le jeton d'annulation.
pub const CANCELLED: &str = "CONNECT_CANCELLED";
/// Secret de la connexion illisible ou inutilisable.
pub const SECRET_UNAVAILABLE: &str = "CONNECT_SECRET_UNAVAILABLE";
/// Clé de l'adresse d'un point d'arrivée illisible dans le coffre-fort (réaffichage).
pub const URL_UNAVAILABLE: &str = "CONNECT_WEBHOOK_URL_UNAVAILABLE";
/// Clé de compte de service mal formée (JSON, type, adresse, identifiant de clé, clé RSA).
pub const SERVICE_ACCOUNT_INVALID: &str = "CONNECT_SERVICE_ACCOUNT_INVALID";
/// Clé privée d'une application GitHub mal formée (PKCS#8 RSA attendu, PR A7).
pub const APP_KEY_INVALID: &str = "CONNECT_APP_KEY_INVALID";
/// Clé de signature des requêtes d'une application mal formée ou absente (lot M3).
pub const SIGNING_KEY_INVALID: &str = "CONNECT_SIGNING_KEY_INVALID";
/// Portées refusées par le fournisseur (délégation d'un compte de service non accordée).
pub const SCOPE_MISSING: &str = "CONNECT_SCOPE_MISSING";

/// Refus locaux qu'une nouvelle tentative peut lever (même règle que leur master data :
/// indisponibilité, débit, renouvellement en cours, secret momentanément illisible).
const RETRYABLE: &[&str] = &[
    REMOTE_UNAVAILABLE,
    REMOTE_RATE_LIMITED,
    CATALOG_REGISTERING,
    "CONNECT_REFRESH_IN_PROGRESS",
    "CONNECT_REFRESH_FAILED",
    SECRET_UNAVAILABLE,
];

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
            Self::Forbidden(violation) => forbidden_code(violation).to_string(),
        }
    }

    /// Vrai si l'erreur porte le code `code`.
    pub fn is_code(&self, code: &str) -> bool {
        match self {
            Self::Surreal(error) => error.is_business_code(code),
            Self::Refused { code: own, .. } => *own == code,
            Self::Forbidden(violation) => code == forbidden_code(violation),
        }
    }

    /// Vrai si une nouvelle tentative peut réussir : refus métier selon sa master data ; panne
    /// de la base toujours ; refus local selon son code (indisponibilité, débit, renouvellement
    /// en cours, secret momentanément illisible), jamais pour un contenu à changer.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Surreal(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                business.retryable
            }
            Self::Surreal(_) => true,
            Self::Refused { code, .. } => RETRYABLE.contains(code),
            Self::Forbidden(_) => false,
        }
    }
}

/// Code d'une règle enfreinte : fichier SurrealQL (liste blanche) ou paquet.
pub fn forbidden_code(violation: &Violation) -> &'static str {
    let package_rule = matches!(violation.rule, "layout" | "json" | "declaration")
        || (violation.rule == "size" && !violation.file.starts_with("functions/"));
    if package_rule {
        PACKAGE_INVALID
    } else {
        FORBIDDEN_STATEMENT
    }
}
