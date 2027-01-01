// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs de l'hôte. Chaque code `GROUPWARE_*` a une définition identique dans
//! `error/groupware.surql` (vérifié par test) ; une erreur du runtime garde son propre code
//! `RUNTIME_*`. Une réponse HTTP suit le contrat `LyxalResult` (`{ ok, data, error }`) : le
//! client reçoit le message générique du code, le détail interne est journalisé.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use lyxal_error::{LyxalError, LyxalResult};
use lyxal_host::HostError;
use serde_json::json;
use thiserror::Error;

/// Erreur de l'hôte `lyxal-groupware`.
#[derive(Debug, Error)]
pub enum GroupwareError {
    /// Configuration absente, illisible ou incohérente.
    #[error("configuration invalide : {message}")]
    Configuration { message: String },

    /// Base injoignable ou sonde en échec.
    #[error("base de données indisponible : {message}")]
    Database { message: String },

    /// Erreur du runtime (code `RUNTIME_*`).
    #[error("erreur du runtime : {0}")]
    Runtime(#[from] lyxal_runtime::RuntimeError),

    /// Installation d'un module hébergé impossible.
    #[error("installation du module `{module}` impossible : {message}")]
    ModuleInstall { module: String, message: String },

    /// Adresse d'écoute indisponible (port de courrier ou port HTTP).
    #[error("adresse d'écoute `{address}` indisponible : {message}")]
    Bind { address: String, message: String },

    /// Certificat TLS illisible, invalide, ne couvrant pas son nom, ou clé lisible par d'autres
    /// comptes. `source_name` : chemin du fichier ou nom servi, jamais le contenu de la clé.
    #[error("certificat TLS `{source_name}` invalide : {message}")]
    TlsCertificate {
        source_name: String,
        message: String,
    },

    /// Clé maîtresse du coffre-fort absente alors qu'un bucket chiffré existe dans la base.
    #[error("un bucket chiffré existe : la clé maîtresse du coffre-fort est obligatoire (LYXAL_GROUPWARE__SECRETS__MASTER_KEY et secrets.master_key_id, même clé que lyxal-server)")]
    MasterKeyMissing,

    /// Écoute `submission`, `imap`, `pop3` ou `managesieve` déclarée, ou `[dav]` actif, sans la clé applicative
    /// partagée avec `lyxal-server` (mots de passe d'application, décisions E30 et I6).
    #[error("une écoute submission, imap, pop3 ou managesieve est déclarée, ou [dav] est actif : la clé applicative est obligatoire (LYXAL_GROUPWARE__CRYPTO__APPLICATION_KEY et crypto.application_key_id, même clé que lyxal-server)")]
    ApplicationKeyMissing,

    /// Résolveur DNS impossible à construire alors qu'une écoute `smtp` existe (configuration
    /// DNS du système illisible, ou aucun serveur DNS).
    #[error("résolveur DNS indisponible : {message}")]
    DnsUnavailable { message: String },

    /// Attente du signal d'arrêt impossible.
    #[error("signal d'arrêt indisponible : {message}")]
    ShutdownSignal { message: String },

    /// Journal non initialisé.
    #[error("journalisation non initialisée : {message}")]
    Telemetry { message: String },
}

/// Erreur du code commun des hôtes (`lyxal_host`), traduite dans le code `GROUPWARE_*`
/// correspondant ; une erreur du runtime garde son code `RUNTIME_*`.
impl From<HostError> for GroupwareError {
    fn from(error: HostError) -> Self {
        match error {
            HostError::Configuration { message } => Self::Configuration { message },
            HostError::Database { message } => Self::Database { message },
            HostError::ModuleInstall { module, message } => Self::ModuleInstall { module, message },
            HostError::Bind { address, message } => Self::Bind { address, message },
            HostError::ShutdownSignal { message } => Self::ShutdownSignal { message },
            HostError::Telemetry { message } => Self::Telemetry { message },
            HostError::Runtime(error) => Self::Runtime(error),
        }
    }
}

/// Description d'une erreur de l'hôte, identique à sa définition dans `error/groupware.surql`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupwareErrorInfo {
    pub code: &'static str,
    pub category: &'static str,
    pub http_status: u16,
    pub retryable: bool,
    /// Message générique (anglais), champ `message` de la définition.
    pub message: &'static str,
    /// Libellé français, champ `translations.fr.label` de la définition.
    pub label: &'static str,
}

const CONFIGURATION_INVALID: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_CONFIGURATION_INVALID",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "Groupware host configuration is invalid",
    label: "Configuration de l'hôte groupware invalide",
};

const DATABASE_UNAVAILABLE: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_DATABASE_UNAVAILABLE",
    category: "dependency",
    http_status: 503,
    retryable: true,
    message: "Database is unavailable",
    label: "Base de données indisponible",
};

const MODULE_INSTALL_FAILED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_MODULE_INSTALL_FAILED",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "A hosted module could not be installed",
    label: "Installation d'un module impossible",
};

const BIND_FAILED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_BIND_FAILED",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "A listening address could not be bound",
    label: "Adresse d'écoute indisponible",
};

const TLS_CERTIFICATE_INVALID: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_TLS_CERTIFICATE_INVALID",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "A TLS certificate could not be loaded",
    label: "Certificat TLS invalide",
};

const MASTER_KEY_MISSING: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_MASTER_KEY_MISSING",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "An encrypted bucket exists: the vault master key is required",
    label: "Clé maîtresse du coffre-fort absente",
};

const APPLICATION_KEY_MISSING: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_APPLICATION_KEY_MISSING",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "A listener or DAV needs application passwords: the application key is required",
    label: "Clé applicative absente",
};

const DNS_UNAVAILABLE: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_DNS_UNAVAILABLE",
    category: "dependency",
    http_status: 500,
    retryable: false,
    message: "The DNS resolver could not be configured",
    label: "Résolveur DNS indisponible",
};

const SHUTDOWN_SIGNAL_FAILED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_SHUTDOWN_SIGNAL_FAILED",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "Shutdown signal handler could not be installed",
    label: "Signal d'arrêt indisponible",
};

const TELEMETRY_INIT_FAILED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_TELEMETRY_INIT_FAILED",
    category: "internal",
    http_status: 500,
    retryable: false,
    message: "Logging could not be initialized",
    label: "Journalisation non initialisée",
};

/// Requête DAV illisible.
pub(crate) const DAV_BAD_REQUEST: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_DAV_BAD_REQUEST",
    category: "validation",
    http_status: 400,
    retryable: false,
    message: "The DAV request is malformed",
    label: "Requête DAV illisible",
};

/// Connexion DAV refusée.
pub(crate) const DAV_UNAUTHORIZED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_DAV_UNAUTHORIZED",
    category: "authentication",
    http_status: 401,
    retryable: false,
    message: "DAV sign-in refused",
    label: "Connexion DAV refusée",
};

/// Trop de requêtes DAV pour ce compte.
pub(crate) const DAV_RATE_LIMITED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_DAV_RATE_LIMITED",
    category: "rate_limit",
    http_status: 429,
    retryable: true,
    message: "Too many DAV requests for this account",
    label: "Trop de requêtes DAV pour ce compte",
};

/// Requête DAV trop grande.
pub(crate) const DAV_TOO_LARGE: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_DAV_TOO_LARGE",
    category: "validation",
    http_status: 413,
    retryable: false,
    message: "The DAV request is too large",
    label: "Requête DAV trop grande",
};

/// Service DAV indisponible.
pub(crate) const DAV_UNAVAILABLE: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_DAV_UNAVAILABLE",
    category: "dependency",
    http_status: 503,
    retryable: true,
    message: "The DAV service is temporarily unavailable",
    label: "Service DAV indisponible",
};

/// Toutes les places des sessions des personnes sont prises.
pub(crate) const PERSON_SESSIONS_FULL: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_PERSON_SESSIONS_FULL",
    category: "dependency",
    http_status: 503,
    retryable: true,
    message: "Too many open sessions on this server, try again later",
    label: "Trop de sessions ouvertes sur ce nœud",
};

/// Écriture non permise.
pub(crate) const API_FORBIDDEN: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_API_FORBIDDEN",
    category: "authorization",
    http_status: 403,
    retryable: false,
    message: "This collection cannot be written",
    label: "Écriture non permise",
};

/// Adresse inconnue.
pub(crate) const API_NOT_FOUND: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_API_NOT_FOUND",
    category: "not_found",
    http_status: 404,
    retryable: false,
    message: "Unknown address",
    label: "Adresse inconnue",
};

/// Type de contenu refusé.
pub(crate) const API_MEDIA_TYPE: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_API_MEDIA_TYPE",
    category: "validation",
    http_status: 415,
    retryable: false,
    message: "The content type is not accepted",
    label: "Type de contenu refusé",
};

/// Fichier non reçu à temps.
pub(crate) const API_TIMEOUT: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_API_TIMEOUT",
    category: "timeout",
    http_status: 408,
    retryable: true,
    message: "The file was not received in time",
    label: "Fichier non reçu à temps",
};

/// Requête JMAP illisible.
pub(crate) const JMAP_BAD_REQUEST: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_JMAP_BAD_REQUEST",
    category: "validation",
    http_status: 400,
    retryable: false,
    message: "The JMAP request is malformed",
    label: "Requête JMAP illisible",
};

/// Connexion JMAP refusée.
pub(crate) const JMAP_UNAUTHORIZED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_JMAP_UNAUTHORIZED",
    category: "authentication",
    http_status: 401,
    retryable: false,
    message: "JMAP sign-in refused",
    label: "Connexion JMAP refusée",
};

/// Trop de requêtes JMAP pour ce compte.
pub(crate) const JMAP_RATE_LIMITED: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_JMAP_RATE_LIMITED",
    category: "rate_limit",
    http_status: 429,
    retryable: true,
    message: "Too many JMAP requests for this account",
    label: "Trop de requêtes JMAP pour ce compte",
};

/// Requête JMAP, ou réponse, trop grande.
pub(crate) const JMAP_TOO_LARGE: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_JMAP_TOO_LARGE",
    category: "validation",
    http_status: 413,
    retryable: false,
    message: "The JMAP request or its response is too large",
    label: "Requête JMAP trop grande",
};

/// Service JMAP indisponible.
pub(crate) const JMAP_UNAVAILABLE: GroupwareErrorInfo = GroupwareErrorInfo {
    code: "GROUPWARE_JMAP_UNAVAILABLE",
    category: "dependency",
    http_status: 503,
    retryable: true,
    message: "The JMAP service is temporarily unavailable",
    label: "Service JMAP indisponible",
};

/// Toutes les erreurs de l'hôte.
pub const GROUPWARE_ERROR_CATALOG: &[GroupwareErrorInfo] = &[
    CONFIGURATION_INVALID,
    DATABASE_UNAVAILABLE,
    MODULE_INSTALL_FAILED,
    BIND_FAILED,
    TLS_CERTIFICATE_INVALID,
    MASTER_KEY_MISSING,
    APPLICATION_KEY_MISSING,
    DNS_UNAVAILABLE,
    SHUTDOWN_SIGNAL_FAILED,
    TELEMETRY_INIT_FAILED,
    DAV_BAD_REQUEST,
    DAV_UNAUTHORIZED,
    DAV_RATE_LIMITED,
    DAV_TOO_LARGE,
    DAV_UNAVAILABLE,
    PERSON_SESSIONS_FULL,
    API_FORBIDDEN,
    API_NOT_FOUND,
    API_MEDIA_TYPE,
    API_TIMEOUT,
    JMAP_BAD_REQUEST,
    JMAP_UNAUTHORIZED,
    JMAP_RATE_LIMITED,
    JMAP_TOO_LARGE,
    JMAP_UNAVAILABLE,
];

impl GroupwareErrorInfo {
    /// Erreur au format `LyxalError`, sans détail interne : message générique du code.
    pub fn to_lyxal_error(&self) -> LyxalError {
        LyxalError {
            code: self.code.to_string(),
            message: self.message.to_string(),
            label: self.label.to_string(),
            description: None,
            resolution: None,
            category: self.category.to_string(),
            severity: "error".to_string(),
            http_status: Some(self.http_status),
            retryable: self.retryable,
            documentation: json!({}),
            metadata: json!({}),
            details: json!({}),
        }
    }
}

impl GroupwareError {
    /// Description de l'erreur : celle du catalogue de l'hôte, ou celle du runtime pour une
    /// erreur du runtime (code `RUNTIME_*`).
    pub fn info(&self) -> GroupwareErrorInfo {
        match self {
            Self::Runtime(error) => {
                let info = error.info();
                GroupwareErrorInfo {
                    code: info.code,
                    category: info.category,
                    http_status: info.http_status,
                    retryable: info.retryable,
                    message: info.message,
                    label: info.label,
                }
            }
            Self::Configuration { .. } => CONFIGURATION_INVALID,
            Self::Database { .. } => DATABASE_UNAVAILABLE,
            Self::ModuleInstall { .. } => MODULE_INSTALL_FAILED,
            Self::Bind { .. } => BIND_FAILED,
            Self::TlsCertificate { .. } => TLS_CERTIFICATE_INVALID,
            Self::MasterKeyMissing => MASTER_KEY_MISSING,
            Self::ApplicationKeyMissing => APPLICATION_KEY_MISSING,
            Self::DnsUnavailable { .. } => DNS_UNAVAILABLE,
            Self::ShutdownSignal { .. } => SHUTDOWN_SIGNAL_FAILED,
            Self::Telemetry { .. } => TELEMETRY_INIT_FAILED,
        }
    }

    /// Code de l'erreur.
    pub fn code(&self) -> &'static str {
        self.info().code
    }

    /// Erreur au format `LyxalError`, sans détail interne : message générique du code.
    pub fn to_lyxal_error(&self) -> LyxalError {
        self.info().to_lyxal_error()
    }
}

impl IntoResponse for GroupwareError {
    fn into_response(self) -> Response {
        tracing::error!(code = self.code(), error = %self, "requête en échec");
        let error = self.to_lyxal_error();
        let status = error
            .http_status
            .and_then(|code| StatusCode::from_u16(code).ok())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let body: LyxalResult<String> = LyxalResult {
            ok: false,
            data: None,
            error: Some(error),
        };
        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// Chaque entrée du catalogue est définie à l'identique dans `error/groupware.surql`, sans
    /// code en plus ni en double.
    #[test]
    fn catalog_matches_master_data() {
        let definitions = include_str!("../error/groupware.surql");
        for info in GROUPWARE_ERROR_CATALOG {
            let start = definitions
                .find(&format!("CREATE error_definition:{} CONTENT", info.code))
                .unwrap_or_else(|| panic!("{} absent des définitions", info.code));
            let block = &definitions[start..];
            let block = &block[..block.find(") END;").unwrap_or(block.len())];
            for expected in [
                format!("code: \"{}\"", info.code),
                format!("category: \"{}\"", info.category),
                format!("http_status: {}", info.http_status),
                format!("retryable: {}", info.retryable),
                format!("message: \"{}\"", info.message),
                format!("label: \"{}\"", info.label),
            ] {
                assert!(block.contains(&expected), "{} : {expected}", info.code);
            }
            assert!(
                definitions.contains(&format!(
                    "IF !record::exists(error_definition:{}) THEN (",
                    info.code
                )),
                "{} : forme rejouable",
                info.code
            );
        }
        assert_eq!(
            definitions.matches("CREATE error_definition:").count(),
            GROUPWARE_ERROR_CATALOG.len()
        );
    }

    #[test]
    fn host_errors_are_translated_to_groupware_codes() {
        let error: GroupwareError = HostError::Bind {
            address: "127.0.0.1:25".into(),
            message: "occupé".into(),
        }
        .into();
        assert_eq!(error.code(), "GROUPWARE_BIND_FAILED");
        let error: GroupwareError = HostError::Configuration {
            message: "x".into(),
        }
        .into();
        assert_eq!(error.code(), "GROUPWARE_CONFIGURATION_INVALID");
        assert_eq!(error.to_lyxal_error().details, json!({}));
    }
}
