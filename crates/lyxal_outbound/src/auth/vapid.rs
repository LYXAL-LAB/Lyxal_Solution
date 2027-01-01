//! Web Push (RFC 8030) : services push connus et identification du serveur d'application par
//! VAPID (RFC 8292), jeton ES256 signé par `lyxal_crypto`. Le corps chiffré (RFC 8291) est celui
//! de `lyxal_crypto::webpush_encrypt`.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_crypto::{EcdsaP256SigningKey, SecretString};
use reqwest::header::HeaderValue;
use reqwest::Url;
use serde_json::json;
use zeroize::Zeroizing;

use super::{jws_compact, sensitive_header};
use crate::destination::HostRule;
use crate::error::OutboundError;

/// Hôtes des services push connus.
pub const PUSH_HOSTS: &[&str] = &[
    "fcm.googleapis.com",
    "updates.push.services.mozilla.com",
    "web.push.apple.com",
];

/// Fins des hôtes des services push connus.
pub const PUSH_HOST_SUFFIXES: &[&str] = &[".push.services.mozilla.com", ".notify.windows.com"];

/// Services push connus des navigateurs et des appareils.
pub const PUSH_SERVICES: HostRule<'static> = HostRule::Listed {
    exact: PUSH_HOSTS,
    suffixes: PUSH_HOST_SUFFIXES,
};

/// Durée de vie d'un jeton (24 h au plus, RFC 8292 §2).
pub const LIFETIME_SECONDS: i64 = 12 * 3600;

/// Jeton pour l'origine `audience` du service push ; `subject` : contact (`mailto:` ou `https:`).
///
/// # Errors
///
/// `Failure::Credentials` : signature impossible.
pub fn token(
    key: &EcdsaP256SigningKey,
    audience: &str,
    subject: &str,
    now: i64,
) -> Result<SecretString, OutboundError> {
    jws_compact(
        &json!({ "typ": "JWT", "alg": "ES256" }),
        &json!({ "aud": audience, "exp": now + LIFETIME_SECONDS, "sub": subject }),
        |data| {
            key.sign_es256(data)
                .map(|signature| signature.to_vec())
                .map_err(|_| OutboundError::credentials("signature ES256 impossible"))
        },
    )
}

/// Clé publique à donner aux clients (`applicationServerKey`), en Base64url sans remplissage.
pub fn public_key(key: &EcdsaP256SigningKey) -> String {
    URL_SAFE_NO_PAD.encode(key.public_key_uncompressed())
}

/// En-tête `Authorization` d'un envoi à `url`, marqué sensible.
///
/// # Errors
///
/// `Failure::Credentials` : signature impossible.
pub fn authorization(
    key: &EcdsaP256SigningKey,
    url: &Url,
    subject: &str,
    now: i64,
) -> Result<HeaderValue, OutboundError> {
    let token = token(key, &url.origin().ascii_serialization(), subject, now)?;
    let value = Zeroizing::new(format!(
        "vapid t={}, k={}",
        token.expose_secret(),
        public_key(key)
    ));
    sensitive_header(&value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn the_header_names_the_origin_and_carries_the_key() {
        let key = EcdsaP256SigningKey::generate().expect("clé");
        let url =
            Url::parse("https://updates.push.services.mozilla.com/wpush/v2/abc").expect("url");
        let header = authorization(&key, &url, "mailto:contact@alpha.test", 1_000).expect("jeton");
        assert!(header.is_sensitive());
        let text = header.to_str().expect("texte");
        let (token, public) = text
            .strip_prefix("vapid t=")
            .and_then(|rest| rest.split_once(", k="))
            .expect("forme");
        assert_eq!(public, public_key(&key));
        let parts: Vec<&str> = token.split('.').collect();
        let decode = |part: &str| URL_SAFE_NO_PAD.decode(part).expect("base64");
        let json = |part: &str| serde_json::from_slice::<Value>(&decode(part)).expect("json");
        assert_eq!(json(parts[0]), json!({ "typ": "JWT", "alg": "ES256" }));
        assert_eq!(
            json(parts[1]),
            json!({ "aud": "https://updates.push.services.mozilla.com", "exp": 1_000 + 12 * 3600, "sub": "mailto:contact@alpha.test" })
        );
        assert_eq!((parts.len(), decode(parts[2]).len()), (3, 64));
    }
}
