//! Adaptateurs Scaleway, écrits d'après le SDK Go officiel
//! (`scaleway/scaleway-sdk-go` : `api/domain/v2beta1`, `api/instance/v1`, `api/ipam/v1`,
//! `scw/errors.go`) :
//!
//! * [`dns`] : zones et enregistrements DNS (`/domain/v2beta1`) ;
//! * [`instance`] : adresses IP (`/instance/v1` pour IPv4, `/ipam/v1` pour IPv6), nom inverse,
//!   serveurs et groupes de sécurité (lecture seule, blocage SMTP).
//!
//! Les deux partagent la clé d'API (en-tête `X-Auth-Token`), le client HTTP à adresses fixes et
//! le seau de débit du compte ([`ScalewayClient`]).

pub(crate) mod dns;
pub(crate) mod instance;

use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_runtime::worker::CancellationToken;
use serde::Deserialize;
use serde_json::Value;
use std::fmt;
use std::sync::Arc;

use super::http::{ApiCall, ApiClient, RateLimiter};
use super::ProviderError;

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

/// Client des API Scaleway d'un compte : client HTTP commun, seau de débit du compte, clé et
/// jeton d'annulation de la passe.
pub(crate) struct ScalewayClient {
    http: Arc<ApiClient>,
    limiter: Arc<RateLimiter>,
    credentials: ScalewayCredentials,
    cancellation: CancellationToken,
}

impl ScalewayClient {
    pub(crate) fn new(
        http: Arc<ApiClient>,
        limiter: Arc<RateLimiter>,
        credentials: ScalewayCredentials,
        cancellation: CancellationToken,
    ) -> Self {
        Self {
            http,
            limiter,
            credentials,
            cancellation,
        }
    }

    /// Appel avec débit et reprises : corps de la réponse réussie.
    pub(crate) async fn send(&self, call: ApiCall<'_>) -> Result<Vec<u8>, ProviderError> {
        self.http
            .call(
                self.http.endpoints().scaleway(),
                &self.limiter,
                &self.credentials.secret_key,
                call,
                &self.cancellation,
            )
            .await
    }

    /// Appel dont la réponse est un document JSON.
    pub(crate) async fn call(&self, call: ApiCall<'_>) -> Result<Value, ProviderError> {
        let operation = call.operation;
        let body = self.send(call).await?;
        serde_json::from_slice(&body)
            .map_err(|_| ProviderError::invalid_response(format!("{operation} : JSON illisible")))
    }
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
}
