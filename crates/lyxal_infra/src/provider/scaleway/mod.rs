//! Adaptateurs Scaleway, écrits d'après le SDK Go officiel
//! (`scaleway/scaleway-sdk-go` : `api/domain/v2beta1`, `api/instance/v1`, `api/ipam/v1`,
//! `scw/errors.go`) :
//!
//! * [`dns`] : zones et enregistrements DNS (`/domain/v2beta1`) ;
//! * [`instance`] : adresses IP (`/instance/v1` pour IPv4, `/ipam/v1` pour IPv6), nom inverse,
//!   serveurs et groupes de sécurité (lecture seule, blocage SMTP).
//!
//! Les deux partagent la clé d'API (en-tête `X-Auth-Token`, marqué sensible), le client sortant
//! commun (`lyxal_outbound` : adresse fixe, TLS de `lyxal_crypto`, aucune redirection, aucun
//! mandataire, connexion 10 s, requête 30 s, réponse de 4 Mio au plus, `User-Agent: lyxal-infra`)
//! et le seau de débit du compte ([`ScalewayClient`]). Reprises (décision I17, faites par
//! `lyxal_outbound`) : lecture (`GET`) reprise sur `429`, `5xx`, `transient_state`, `locked`,
//! panne de réseau, délai ou réponse interrompue ; écriture (`PATCH`) sur le seul `429` ; une
//! écriture partie sans réponse ou reçue en `5xx` porte `outcome_unknown` et n'est jamais
//! rejouée. Ce module traduit réponses et échecs en codes `INFRA_PROVIDER_*` ([`classify`]).

pub(crate) mod dns;
pub(crate) mod instance;

use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_outbound::header::HeaderName;
use lyxal_outbound::{
    Auth, Body, Destination, ErrorClass, Failure, FixedUrl, Method, OutboundClient, OutboundError,
    OutboundRequest, OutboundResponse, RateLimiter,
};
use lyxal_runtime::worker::CancellationToken;
use serde::Deserialize;
use serde_json::Value;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use super::CODE_UNAVAILABLE;
use super::{transport_class, ProviderError, ProviderErrorClass};
use super::{CODE_AUTH, CODE_NOT_FOUND, CODE_QUOTA, CODE_RATE_LIMITED, CODE_REJECTED};

/// Appel à une API : chemin en segments (encodés un à un), paramètres, corps JSON.
pub(crate) struct ApiCall<'a> {
    pub(crate) method: Method,
    pub(crate) path: &'a [&'a str],
    pub(crate) query: Vec<(&'static str, String)>,
    pub(crate) body: Option<Vec<u8>>,
    /// Opération, pour le détail des erreurs (jamais de nom).
    pub(crate) operation: &'static str,
}

/// Clé d'API Scaleway lue dans `lyxal_secrets` (valeur JSON
/// `{ "secret_key": "…", "access_key": "SCW…" }`, champs inconnus refusés). Jamais sérialisée,
/// jamais affichée (`Debug` masqué).
pub(crate) struct ScalewayCredentials {
    secret_key: SecretString,
    access_key: Option<String>,
}

impl fmt::Debug for ScalewayCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScalewayCredentials")
            .field("secret_key", &"[REDACTED]")
            .field(
                "access_key",
                &self.access_key.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCredentials {
    secret_key: String,
    #[serde(default)]
    access_key: Option<String>,
}

impl ScalewayCredentials {
    /// Lecture de la valeur du coffre-fort ; mal formée : `INFRA_CREDENTIALS_UNAVAILABLE` (sans
    /// rien de la valeur dans le détail).
    pub(crate) fn from_json(value: SecretBytes) -> Result<Self, ProviderError> {
        let raw: RawCredentials = serde_json::from_slice(value.expose_secret()).map_err(|_| {
            ProviderError::credentials("clé Scaleway : JSON attendu { secret_key, access_key }")
        })?;
        let key = &raw.secret_key;
        if key.is_empty() || key.len() > 256 || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(ProviderError::credentials(
                "clé Scaleway : secret_key mal formée",
            ));
        }
        // Chaîne lue déplacée (jamais copiée) dans SecretString, effacée à la libération
        let secret_key = SecretString::new(raw.secret_key)
            .map_err(|_| ProviderError::credentials("clé Scaleway illisible"))?;
        Ok(Self {
            secret_key,
            access_key: raw.access_key,
        })
    }
}

/// Client des API Scaleway d'un compte : client sortant commun, adresse de base, seau de débit
/// du compte, clé et jeton d'annulation de la passe.
pub(crate) struct ScalewayClient {
    http: Arc<OutboundClient>,
    base: FixedUrl,
    limiter: Arc<RateLimiter>,
    credentials: ScalewayCredentials,
    cancellation: CancellationToken,
}

impl ScalewayClient {
    pub(crate) fn new(
        http: Arc<OutboundClient>,
        base: FixedUrl,
        limiter: Arc<RateLimiter>,
        credentials: ScalewayCredentials,
        cancellation: CancellationToken,
    ) -> Self {
        Self {
            http,
            base,
            limiter,
            credentials,
            cancellation,
        }
    }

    /// Appel avec débit et reprises : corps de la réponse réussie. Le jeton d'annulation arrête
    /// l'appel avant un envoi ou pendant une attente (`INFRA_PASS_CANCELLED`) et abandonne une
    /// lecture en cours ; une écriture partie est attendue jusqu'à sa réponse ou son délai.
    pub(crate) async fn send(&self, call: ApiCall<'_>) -> Result<Vec<u8>, ProviderError> {
        let operation = call.operation;
        let query: Vec<(&str, &str)> = call
            .query
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        let url = self
            .base
            .with_segments(call.path)
            .map_err(|_| ProviderError::invalid_response("adresse d'API invalide"))?
            .with_query(&query);
        let mut request = OutboundRequest::new(operation, call.method, Destination::Fixed(&url))
            .auth(Auth::ApiKeyHeader {
                name: HeaderName::from_static("x-auth-token"),
                key: &self.credentials.secret_key,
            })
            .classifier(status_class)
            .limiter(&self.limiter)
            .cancellation(&self.cancellation);
        if let Some(body) = call.body {
            request = request.body(Body::json_bytes(body));
        }
        let result = match self.http.send(request).await {
            Ok(response) if response.is_success() => Ok(response.body.unwrap_or_default()),
            Ok(response) => {
                let mut error = classify(
                    operation,
                    response.status,
                    response.body_bytes(),
                    response.retry_after,
                );
                // 5xx : l'hébergeur a pu appliquer l'écriture avant d'échouer
                error.outcome_unknown = response.outcome_unknown;
                Err(error)
            }
            Err(error) => Err(transport_error(operation, &error)),
        };
        if let Err(error) = &result {
            if error.outcome_unknown {
                tracing::warn!(
                    operation,
                    code = error.code,
                    status = error.status,
                    "écriture chez l'hébergeur d'issue inconnue : non rejouée, relue à la passe suivante"
                );
            } else if !error.is_cancelled() {
                tracing::warn!(
                    operation,
                    code = error.code,
                    status = error.status,
                    "appel à l'hébergeur en échec"
                );
            }
        }
        result
    }

    /// Appel dont la réponse est un document JSON.
    pub(crate) async fn call(&self, call: ApiCall<'_>) -> Result<Value, ProviderError> {
        let operation = call.operation;
        let body = self.send(call).await?;
        serde_json::from_slice(&body)
            .map_err(|_| ProviderError::invalid_response(format!("{operation} : JSON illisible")))
    }
}

/// Traduction d'un échec sans réponse complète en code `INFRA_*`.
fn transport_error(operation: &str, error: &OutboundError) -> ProviderError {
    let mut translated = match error.failure {
        Failure::Cancelled => return ProviderError::cancelled(operation),
        Failure::Credentials => return ProviderError::credentials("clé d'API mal formée"),
        Failure::TooLarge | Failure::Unreadable => {
            ProviderError::invalid_response(format!("{operation} : {}", error.detail))
        }
        _ => {
            let class = transport_class(error);
            let code = match class {
                ProviderErrorClass::Permanent => CODE_REJECTED,
                _ => CODE_UNAVAILABLE,
            };
            ProviderError::new(class, code, format!("{operation} : {}", error.detail))
        }
    };
    translated.status = error.status;
    translated.outcome_unknown = error.outcome_unknown;
    translated
}

/// Type d'erreur d'une réponse Scaleway (`{ "type": "…" }`), réduit aux lettres et `_`.
fn error_type(body: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let kind = value.get("type")?.as_str()?;
    let kind: String = kind
        .chars()
        .filter(|c| c.is_ascii_lowercase() || *c == '_')
        .take(48)
        .collect();
    (!kind.is_empty()).then_some(kind)
}

/// Classe et code d'une réponse en échec : type d'erreur de l'API d'abord, statut HTTP ensuite.
fn class_and_code(status: u16, kind: Option<&str>) -> (ProviderErrorClass, &'static str) {
    let by_type = match kind {
        _ if status == 429 => Some((ProviderErrorClass::RateLimited, CODE_RATE_LIMITED)),
        Some("denied_authentication" | "permissions_denied") => {
            Some((ProviderErrorClass::Auth, CODE_AUTH))
        }
        Some("quotas_exceeded") => Some((ProviderErrorClass::Permanent, CODE_QUOTA)),
        Some("transient_state" | "locked") => {
            Some((ProviderErrorClass::Transient, CODE_UNAVAILABLE))
        }
        Some("not_found" | "unknown_resource") => {
            Some((ProviderErrorClass::Permanent, CODE_NOT_FOUND))
        }
        _ => None,
    };
    by_type.unwrap_or(match status {
        401 | 403 => (ProviderErrorClass::Auth, CODE_AUTH),
        404 => (ProviderErrorClass::Permanent, CODE_NOT_FOUND),
        500..=599 => (ProviderErrorClass::Transient, CODE_UNAVAILABLE),
        _ => (ProviderErrorClass::Permanent, CODE_REJECTED),
    })
}

/// Classement d'une réponse en échec.
pub(crate) fn classify(
    operation: &str,
    status: u16,
    body: &[u8],
    retry_after: Option<Duration>,
) -> ProviderError {
    let kind = error_type(body);
    let (class, code) = class_and_code(status, kind.as_deref());
    ProviderError {
        class,
        code,
        status: Some(status),
        retry_after: if class == ProviderErrorClass::RateLimited {
            retry_after
        } else {
            None
        },
        detail: match kind {
            Some(kind) => format!("{operation} : HTTP {status}, {kind}"),
            None => format!("{operation} : HTTP {status}"),
        },
        outcome_unknown: false,
    }
}

/// Classe d'une réponse en échec pour les reprises de `lyxal_outbound` (`transient_state` et
/// `locked` repris comme un `5xx`).
fn status_class(status: u16, body: &[u8]) -> ErrorClass {
    match class_and_code(status, error_type(body).as_deref()).0 {
        ProviderErrorClass::Permanent => ErrorClass::Permanent,
        ProviderErrorClass::Transient => ErrorClass::Transient,
        ProviderErrorClass::RateLimited => ErrorClass::RateLimited,
        ProviderErrorClass::Auth => ErrorClass::Auth,
    }
}

/// Classe d'une réponse en échec, pour les mesures.
pub(crate) fn response_class(response: &OutboundResponse) -> ProviderErrorClass {
    class_and_code(
        response.status,
        error_type(response.body_bytes()).as_deref(),
    )
    .0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> SecretBytes {
        SecretBytes::new(text.as_bytes().to_vec()).expect("valeur")
    }

    #[test]
    fn credentials_are_read_strictly_and_never_shown() {
        let credentials = ScalewayCredentials::from_json(secret(
            r#"{ "secret_key": "11111111-2222-3333-4444-555555555555", "access_key": "SCWXXXXXXXXXXXXXXXXX" }"#,
        ))
        .expect("clé");
        let shown = format!("{credentials:?}");
        assert!(
            !shown.contains("1111") && !shown.contains("SCWX"),
            "{shown}"
        );
        assert!(shown.contains("[REDACTED]"));
        for refused in [
            r#"{ "secret_key": "k", "extra": 1 }"#,
            r#"{ "access_key": "SCW" }"#,
            r#"{ "secret_key": "" }"#,
            r#"{ "secret_key": "a b" }"#,
            "secret",
        ] {
            let error = ScalewayCredentials::from_json(secret(refused)).expect_err(refused);
            assert_eq!(error.code, "INFRA_CREDENTIALS_UNAVAILABLE");
            assert!(!error.detail.contains("secret\""), "{}", error.detail);
        }
    }

    #[test]
    fn responses_are_classified_as_the_plan_says() {
        let body = |kind: &str| format!(r#"{{"type":"{kind}","message":"secret exemple.fr"}}"#);
        let cases = [
            (
                401,
                body("denied_authentication"),
                CODE_AUTH,
                ProviderErrorClass::Auth,
            ),
            (
                403,
                body("permissions_denied"),
                CODE_AUTH,
                ProviderErrorClass::Auth,
            ),
            (403, String::new(), CODE_AUTH, ProviderErrorClass::Auth),
            (
                400,
                body("invalid_arguments"),
                CODE_REJECTED,
                ProviderErrorClass::Permanent,
            ),
            (
                412,
                body("precondition_failed"),
                CODE_REJECTED,
                ProviderErrorClass::Permanent,
            ),
            (
                403,
                body("quotas_exceeded"),
                CODE_QUOTA,
                ProviderErrorClass::Permanent,
            ),
            (
                404,
                body("not_found"),
                CODE_NOT_FOUND,
                ProviderErrorClass::Permanent,
            ),
            (
                409,
                body("transient_state"),
                CODE_UNAVAILABLE,
                ProviderErrorClass::Transient,
            ),
            (
                409,
                body("locked"),
                CODE_UNAVAILABLE,
                ProviderErrorClass::Transient,
            ),
            (
                503,
                String::from("<html>"),
                CODE_UNAVAILABLE,
                ProviderErrorClass::Transient,
            ),
            (
                429,
                String::new(),
                CODE_RATE_LIMITED,
                ProviderErrorClass::RateLimited,
            ),
        ];
        for (status, body, code, class) in cases {
            let error = classify("records", status, body.as_bytes(), None);
            assert_eq!((error.code, error.class), (code, class), "{status} {body}");
            // Jamais le corps de la réponse ni un nom dans le détail
            assert!(!error.detail.contains("exemple.fr") && !error.detail.contains("secret"));
            // Reprises de lyxal_outbound : même classe
            let retried = status_class(status, body.as_bytes()).is_retryable();
            assert_eq!(retried, error.is_retryable(), "{status} {body}");
        }
    }

    #[test]
    fn retry_after_is_kept_for_rate_limits_only() {
        let error = classify("records", 429, b"", Some(Duration::from_secs(600)));
        assert_eq!(error.retry_after, Some(Duration::from_secs(600)));
        let error = classify("records", 503, b"", Some(Duration::from_secs(5)));
        assert_eq!(error.retry_after, None);
    }

    #[test]
    fn transport_failures_keep_their_codes() {
        use crate::provider::CODE_RESPONSE_INVALID;

        let failed = |failure, outcome_unknown| OutboundError {
            failure,
            status: None,
            outcome_unknown,
            detail: "délai dépassé",
        };
        let error = transport_error("records", &failed(Failure::Timeout, true));
        assert_eq!(
            (error.code, error.outcome_unknown),
            (CODE_UNAVAILABLE, true)
        );
        assert_eq!(error.detail, "records : délai dépassé");
        let error = transport_error("records", &failed(Failure::TooLarge, false));
        assert_eq!(error.code, CODE_RESPONSE_INVALID);
        assert!(transport_error("records", &failed(Failure::Cancelled, false)).is_cancelled());
        assert_eq!(
            transport_error("records", &failed(Failure::Credentials, false)).code,
            "INFRA_CREDENTIALS_UNAVAILABLE"
        );
    }
}
