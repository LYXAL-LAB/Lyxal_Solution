//! Jeton d'installation d'une application GitHub (plan des connecteurs, PR A7) :
//!
//! 1. jeton JWT de l'application, signé RS256 par `lyxal_crypto` (`RsaSigningKey::sign_rs256`) :
//!    `iss` = identifiant de l'application (numéro ou identifiant client), `iat` une minute dans
//!    le passé (décalage d'horloge), `exp` neuf minutes après (GitHub en refuse plus de dix) ;
//! 2. échange au point `POST /app/installations/{installation_id}/access_tokens` (destination
//!    déclarée par le connecteur, gabarit rempli par l'appelant) contre un jeton d'installation
//!    d'une heure (`token`, `expires_at`), rendu en [`TokenResponse`] comme un jeton OAuth.
//!
//! Sans état : l'appelant garde la clé et le jeton obtenu. Un refus rend [`TokenError::Refused`]
//! (statut et classe, jamais le message de GitHub).

use lyxal_crypto::{RsaSigningKey, SecretString};
use reqwest::header::{HeaderName, HeaderValue, ACCEPT, AUTHORIZATION};
use reqwest::Method;
use serde_json::{json, Value};
use zeroize::Zeroizing;

use super::clock::{now_unix, parse_utc};
use super::oauth2::{TokenError, TokenResponse};
use super::{bearer_header, jws_compact};
use crate::client::{BodyRead, OutboundClient, OutboundRequest};
use crate::destination::Destination;
use crate::error::{ErrorClass, OutboundError};

/// Décalage vers le passé de `iat` (horloges désaccordées, recommandation de GitHub).
pub const APP_JWT_BACKDATE_SECONDS: i64 = 60;
/// Durée de vie du jeton de l'application après `now` (GitHub : dix minutes au plus).
pub const APP_JWT_SECONDS: i64 = 540;
/// Durée de vie supposée d'un jeton d'installation sans `expires_at` lisible (une heure chez
/// GitHub ; 55 minutes gardées par prudence).
pub const INSTALLATION_TOKEN_FALLBACK_SECONDS: i64 = 3300;
/// Version de l'API demandée.
pub const API_VERSION: &str = "2022-11-28";

/// Jeton JWT de l'application GitHub `issuer` (identifiant de l'application ou son identifiant
/// client), signé RS256 par `key`, émis à `now` (secondes Unix).
pub fn app_jwt(key: &RsaSigningKey, issuer: &str, now: i64) -> Result<SecretString, OutboundError> {
    let header = json!({ "alg": "RS256", "typ": "JWT" });
    let claims = json!({
        "iat": now - APP_JWT_BACKDATE_SECONDS,
        "exp": now + APP_JWT_SECONDS,
        "iss": issuer,
    });
    jws_compact(&header, &claims, |data| {
        key.sign_rs256(data)
            .map_err(|_| OutboundError::credentials("signature RS256 impossible"))
    })
}

/// Échange le jeton de l'application `app_jwt` contre un jeton d'installation au point
/// `destination` (`…/app/installations/{id}/access_tokens`). `expires_in` est calculé depuis
/// `expires_at` (sinon [`INSTALLATION_TOKEN_FALLBACK_SECONDS`]) ; `extra` porte les autres
/// champs de la réponse (`permissions`, `repository_selection`), sans le jeton.
pub async fn installation_token(
    http: &OutboundClient,
    destination: Destination<'_>,
    app_jwt: &SecretString,
) -> Result<TokenResponse, TokenError> {
    let request = OutboundRequest::new("github_app_installation", Method::POST, destination)
        .header(
            ACCEPT,
            HeaderValue::from_static("application/vnd.github+json"),
        )
        .header(
            HeaderName::from_static("x-github-api-version"),
            HeaderValue::from_static(API_VERSION),
        )
        .header(AUTHORIZATION, bearer_header(app_jwt)?)
        .read(BodyRead::Lenient);
    let response = http.send(request).await?;
    if !response.is_success() {
        return Err(TokenError::Refused {
            status: response.status,
            class: response
                .class
                .unwrap_or_else(|| ErrorClass::of_status(response.status)),
            error: None,
        });
    }
    installation_response(response.body, now_unix())
}

/// Jeton lu d'une réponse acceptée, à l'heure `now`.
fn installation_response(body: Option<Vec<u8>>, now: i64) -> Result<TokenResponse, TokenError> {
    let body = Zeroizing::new(body.unwrap_or_default());
    let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let token = value
        .get("token")
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
        .ok_or(TokenError::InvalidResponse("jeton d'installation absent"))?;
    let access_token = SecretString::new(token.to_string())
        .map_err(|_| TokenError::InvalidResponse("jeton trop long"))?;
    let expires_in = value
        .get("expires_at")
        .and_then(Value::as_str)
        .and_then(parse_utc)
        .map_or(INSTALLATION_TOKEN_FALLBACK_SECONDS, |at| at - now);
    let extra = match &value {
        Value::Object(object) => Value::Object(
            object
                .iter()
                .filter(|(name, _)| name.as_str() != "token")
                .map(|(name, field)| (name.clone(), field.clone()))
                .collect(),
        ),
        _ => Value::Object(serde_json::Map::new()),
    };
    Ok(TokenResponse {
        access_token,
        refresh_token: None,
        token_type: Some("token".to_string()),
        expires_in: Some(expires_in),
        scope: None,
        extra,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine;
    use lyxal_crypto::RsaModulusBits;

    #[test]
    fn app_jwt_is_signed_and_short_lived() {
        let key = RsaSigningKey::generate(RsaModulusBits::Rsa2048).expect("clé");
        let jwt = app_jwt(&key, "123456", 1_700_000_000).expect("jeton");
        let parts: Vec<&str> = jwt.expose_secret().split('.').collect();
        assert_eq!(parts.len(), 3);
        let claims: Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).expect("revendications"))
                .expect("JSON");
        assert_eq!(claims["iss"], "123456");
        assert_eq!(claims["iat"], 1_700_000_000 - 60);
        assert_eq!(claims["exp"], 1_700_000_000 + 540);
        let signature = URL_SAFE_NO_PAD.decode(parts[2]).expect("signature");
        let input = format!("{}.{}", parts[0], parts[1]);
        assert!(key
            .public_key()
            .verify_rs256(input.as_bytes(), &signature)
            .expect("vérifiée"));
    }

    #[test]
    fn installation_responses_are_read() {
        let body = br#"{"token":"ghs_secret","expires_at":"2023-11-14T23:13:20Z","permissions":{"contents":"read"},"repository_selection":"all"}"#;
        let token = installation_response(Some(body.to_vec()), 1_700_000_000).expect("jeton");
        assert_eq!(token.access_token.expose_secret(), "ghs_secret");
        assert_eq!(token.expires_in, Some(3600));
        assert_eq!(token.extra["repository_selection"], "all");
        assert!(token.extra.get("token").is_none());
        assert!(!format!("{token:?}").contains("ghs_secret"));
        let token = installation_response(Some(br#"{"token":"t"}"#.to_vec()), 0).expect("jeton");
        assert_eq!(token.expires_in, Some(INSTALLATION_TOKEN_FALLBACK_SECONDS));
        for refused in [None, Some(b"{}".to_vec()), Some(b"pas du JSON".to_vec())] {
            assert!(matches!(
                installation_response(refused, 0),
                Err(TokenError::InvalidResponse(_))
            ));
        }
    }
}
