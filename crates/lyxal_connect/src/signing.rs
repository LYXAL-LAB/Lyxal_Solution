//! Signature de chaque requête par la clé privée de l'application (lot M3, décision L50), côté
//! données du connecteur (`request_signature` d'un moyen de `connector.json`) :
//!
//! ```json
//! { "scheme": "http_signature_rsa_sha256", "key_id": "app.client_id",
//!   "digest": "sha-256", "request_id_header": "x-request-id" }
//! ```
//!
//! La signature s'ajoute au jeton du moyen (`oauth2_code`, `oauth2_client_credentials`, à hôtes
//! déclarés) ; les composants signés sont fixés par le schéma (`(request-target)`, `date`,
//! `digest` quand la requête a un corps, identifiant de requête s'il est déclaré). La clé privée
//! RSA appartient à l'application (`connect_app.signing_key_path`) : rangée dans `lyxal_secrets`,
//! lue pour l'appel, jamais gardée ; la signature (RSASSA-PKCS1-v1_5 SHA-256) est calculée par
//! `lyxal_crypto::RsaSigningKey::sign_rs256` dans `lyxal_outbound::HttpSignature`, à chaque essai.
//!
//! Contrôle de la forme ([`auth_problems`], appelé par `ConnectorPackage::check`) et lecture à
//! l'appel ([`declared`], [`headers`], [`RequestSigner`]). La demande de jeton n'est pas signée.

use std::fmt;

use lyxal_crypto::RsaSigningKey;
use lyxal_outbound::auth::http_signature::SIGNATURE_HEADERS;
use lyxal_outbound::header::HeaderName;
use lyxal_outbound::{HttpSignature, OutboundError};
use serde_json::Value;

use crate::composite::{self, header_name};
use crate::package::format::AuthEntry;
use crate::request::RESERVED_HEADERS;
use crate::schemes;

/// Identifiants de clé annoncés au service (`key_id`) : l'identifiant du client de
/// l'application.
pub const KEY_IDS: &[&str] = &["app.client_id"];
/// Empreintes du corps (`digest`).
pub const DIGESTS: &[&str] = &["sha-256"];
/// Moyens qui peuvent signer leurs requêtes : ceux d'une application OAuth.
pub const KINDS: &[&str] = &["oauth2_code", "oauth2_client_credentials"];

/// Problèmes de la signature des requêtes du moyen `auth` (position `index`) d'un connecteur de
/// destination `destination` (`declared` par défaut) : moyen d'une application à hôtes déclarés,
/// schéma, identifiant de clé et empreinte des listes fermées, en-tête de l'identifiant de
/// requête en minuscules, ni réservé, ni posé par la signature, le jeton ou un en-tête joint.
pub fn auth_problems(index: usize, auth: &AuthEntry, destination: Option<&str>) -> Vec<String> {
    let Some(signature) = &auth.request_signature else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    let mut refuse =
        |detail: &str| problems.push(format!("auth[{index}] : request_signature : {detail}"));
    if !KINDS.contains(&auth.kind.as_str()) {
        refuse("moyen oauth2_code ou oauth2_client_credentials seulement");
    }
    if destination.is_some_and(|destination| destination != "declared") {
        refuse("connecteur à hôtes déclarés seulement");
    }
    if !schemes::SIGNATURE.contains(&signature.scheme.as_str()) {
        refuse("schéma inconnu du binaire");
    }
    if !KEY_IDS.contains(&signature.key_id.as_str()) {
        refuse("key_id : app.client_id attendu");
    }
    if !DIGESTS.contains(&signature.digest.as_str()) {
        refuse("digest : sha-256 attendu");
    }
    // Le jeton d'un moyen signé s'applique dans `authorization` (réservé) ou dans son en-tête
    let token_header = auth.header.as_deref();
    let joined = |name: &str| {
        auth.headers
            .iter()
            .flatten()
            .any(|header| header.name == name)
    };
    if let Some(name) = signature.request_id_header.as_deref() {
        if !header_name(name)
            || RESERVED_HEADERS.contains(&name)
            || SIGNATURE_HEADERS.contains(&name)
            || composite::AWS_HEADERS.contains(&name)
            || matches!(name, "content-type" | "user-agent" | "accept")
            || token_header == Some(name)
            || joined(name)
        {
            refuse("request_id_header : nom refusé");
        }
    }
    for name in SIGNATURE_HEADERS {
        if token_header == Some(*name) || joined(name) {
            refuse("en-tête de la signature déjà posé par le moyen");
        }
    }
    problems
}

/// Signature déclarée par le moyen effectif d'un appel (`auth`) : en-tête de l'identifiant de
/// requête s'il y en a un ; `None` : le moyen ne signe pas ses requêtes.
pub fn declared(auth: &Value) -> Option<Option<&str>> {
    let signature = auth.get("request_signature")?.as_object()?;
    Some(signature.get("request_id_header").and_then(Value::as_str))
}

/// En-têtes que la signature du moyen `auth` pose, refusés aux fonctions de requête :
/// `signature`, `digest`, `date` et l'en-tête de l'identifiant de requête.
pub fn headers(auth: &Value) -> Vec<String> {
    let Some(request_id) = declared(auth) else {
        return Vec::new();
    };
    SIGNATURE_HEADERS
        .iter()
        .copied()
        .chain(request_id)
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Ce qu'il faut pour signer les requêtes d'un appel : clé de l'application lue pour lui,
/// identifiant de la clé (identifiant du client) et en-tête de l'identifiant de requête.
pub(crate) struct RequestSigner {
    key: RsaSigningKey,
    key_id: String,
    request_id_header: Option<HeaderName>,
}

impl fmt::Debug for RequestSigner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RequestSigner([REDACTED])")
    }
}

impl RequestSigner {
    /// Signataire de la clé `key` annoncée sous `key_id` ; `request_id_header` : en-tête déclaré
    /// de l'identifiant de requête (contrôlé avec le paquet).
    pub fn new(
        key: RsaSigningKey,
        key_id: String,
        request_id_header: Option<&str>,
    ) -> Result<Self, OutboundError> {
        let request_id_header = request_id_header
            .map(|name| {
                HeaderName::from_bytes(name.as_bytes())
                    .map_err(|_| OutboundError::invalid("en-tête de l'identifiant de requête"))
            })
            .transpose()?;
        Ok(Self {
            key,
            key_id,
            request_id_header,
        })
    }

    /// Signature d'une requête (un identifiant de requête neuf, le même à chaque essai de son
    /// envoi). Identifiant de clé hors forme : `Failure::Credentials`.
    pub fn signature(&self) -> Result<HttpSignature<'_>, OutboundError> {
        HttpSignature::rsa_sha256(&self.key, &self.key_id, self.request_id_header.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(value: Value) -> AuthEntry {
        serde_json::from_value(value).unwrap_or_else(|error| panic!("moyen : {error}"))
    }

    fn signature() -> Value {
        json!({
            "scheme": "http_signature_rsa_sha256",
            "key_id": "app.client_id",
            "digest": "sha-256",
            "request_id_header": "x-request-id"
        })
    }

    #[test]
    fn a_signed_application_mode_is_accepted() {
        for kind in KINDS {
            let auth = entry(json!({ "kind": kind, "request_signature": signature() }));
            assert!(auth_problems(0, &auth, None).is_empty());
            assert!(auth_problems(0, &auth, Some("declared")).is_empty());
        }
        let mut bare = signature();
        bare.as_object_mut()
            .unwrap_or_else(|| unreachable!())
            .remove("request_id_header");
        let auth = entry(json!({ "kind": "oauth2_code", "request_signature": bare }));
        assert!(auth_problems(0, &auth, None).is_empty());
        let unsigned = entry(json!({ "kind": "bearer" }));
        assert!(auth_problems(0, &unsigned, Some("user_chosen")).is_empty());
    }

    #[test]
    fn other_modes_destinations_and_values_are_refused() {
        let with = |name: &str, value: Value| {
            let mut changed = signature();
            changed[name] = value;
            changed
        };
        let refused = |auth: Value, destination: Option<&str>| {
            let problems = auth_problems(2, &entry(auth), destination);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(problems[0].starts_with("auth[2] : request_signature : "));
        };
        for kind in [
            "bearer",
            "api_key_header",
            "session",
            "oauth2_jwt_bearer",
            "github_app_installation",
            "composite_key",
            "body_key",
        ] {
            refused(
                json!({ "kind": kind, "request_signature": signature() }),
                None,
            );
        }
        refused(
            json!({ "kind": "oauth2_code", "request_signature": signature() }),
            Some("user_chosen"),
        );
        for changed in [
            with("scheme", json!("http_signature_hmac")),
            with("key_id", json!("config.key")),
            with("digest", json!("sha-512")),
            with("request_id_header", json!("X-Request-ID")),
            with("request_id_header", json!("authorization")),
            with("request_id_header", json!("digest")),
            with("request_id_header", json!("date")),
            with("request_id_header", json!("content-type")),
            with("request_id_header", json!("x-amz-date")),
        ] {
            refused(
                json!({ "kind": "oauth2_client_credentials", "request_signature": changed }),
                None,
            );
        }
        // En-tête joint au jeton du même nom que l'identifiant de requête ou qu'un en-tête signé
        for name in ["x-request-id", "digest"] {
            refused(
                json!({
                    "kind": "oauth2_client_credentials",
                    "parts": ["login"],
                    "headers": [{ "name": name, "template": "{login}" }],
                    "request_signature": signature()
                }),
                None,
            );
        }
        // Clé inconnue de la déclaration : refusée à la lecture
        assert!(serde_json::from_value::<AuthEntry>(json!({
            "kind": "oauth2_code",
            "request_signature": with("headers", json!(["host"]))
        }))
        .is_err());
    }

    #[test]
    fn signature_headers_are_refused_to_request_functions() {
        let auth = json!({ "kind": "oauth2_code", "request_signature": signature() });
        assert_eq!(
            headers(&auth),
            ["signature", "digest", "date", "x-request-id"]
        );
        assert_eq!(declared(&auth), Some(Some("x-request-id")));
        let unsigned = json!({ "kind": "oauth2_code" });
        assert!(headers(&unsigned).is_empty());
        assert_eq!(declared(&unsigned), None);
    }
}
