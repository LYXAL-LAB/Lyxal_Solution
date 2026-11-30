//! Mécanismes d'authentification sans état (§5.5 du plan) : clé d'API en en-tête ou en
//! paramètre, Basic, Bearer ([`Auth`]), jeton compact JWS ([`jws_compact`]), OAuth 2.0
//! ([`oauth2`] : `client_credentials`, assertion JWT RS256 d'un compte de service, code
//! d'autorisation avec PKCE S256, renouvellement, révocation, jetons gardés en mémoire).
//!
//! Les secrets restent en [`SecretString`] jusqu'au dernier moment ; chaque en-tête qui en porte
//! un est marqué sensible (jamais affiché par `reqwest` ni par `Debug`) ; rien n'est journalisé.

pub mod oauth2;

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use lyxal_crypto::SecretString;
use reqwest::header::{HeaderName, HeaderValue, AUTHORIZATION};
use serde_json::Value;
use std::fmt;
use zeroize::Zeroizing;

use crate::error::OutboundError;

/// Authentification appliquée à une requête, au dernier moment.
pub enum Auth<'a> {
    /// Clé d'API dans un en-tête (`api-key`, `X-Auth-Token`, `X-Postmark-Server-Token`…).
    ApiKeyHeader {
        /// Nom de l'en-tête.
        name: HeaderName,
        /// Clé.
        key: &'a SecretString,
    },
    /// Clé d'API en paramètre de l'adresse (seulement si le service l'exige ; l'adresse n'est
    /// jamais journalisée).
    ApiKeyQuery {
        /// Nom du paramètre.
        name: &'a str,
        /// Clé.
        key: &'a SecretString,
    },
    /// `Authorization: Basic` (RFC 7617).
    Basic {
        /// Identifiant (`api` pour Mailgun, identifiant du compte pour Twilio).
        username: &'a str,
        /// Mot de passe ou jeton.
        password: &'a SecretString,
    },
    /// `Authorization: Bearer` (RFC 6750).
    Bearer(&'a SecretString),
}

impl fmt::Debug for Auth<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ApiKeyHeader { .. } => "Auth::ApiKeyHeader([REDACTED])",
            Self::ApiKeyQuery { .. } => "Auth::ApiKeyQuery([REDACTED])",
            Self::Basic { .. } => "Auth::Basic([REDACTED])",
            Self::Bearer(_) => "Auth::Bearer([REDACTED])",
        })
    }
}

impl Auth<'_> {
    /// En-tête à ajouter (aucun pour une clé en paramètre).
    pub(crate) fn header(&self) -> Result<Option<(HeaderName, HeaderValue)>, OutboundError> {
        Ok(match self {
            Self::ApiKeyHeader { name, key } => {
                Some((name.clone(), sensitive_header(key.expose_secret())?))
            }
            Self::ApiKeyQuery { .. } => None,
            Self::Basic { username, password } => Some((
                AUTHORIZATION,
                basic_header(username, password.expose_secret())?,
            )),
            Self::Bearer(token) => Some((AUTHORIZATION, bearer_header(token)?)),
        })
    }
}

/// Valeur d'en-tête marquée sensible ; inutilisable dans un en-tête : `Failure::Credentials`.
pub fn sensitive_header(value: &str) -> Result<HeaderValue, OutboundError> {
    let mut header = HeaderValue::from_str(value)
        .map_err(|_| OutboundError::credentials("secret inutilisable dans un en-tête"))?;
    header.set_sensitive(true);
    Ok(header)
}

/// `Bearer <jeton>`, marqué sensible.
pub fn bearer_header(token: &SecretString) -> Result<HeaderValue, OutboundError> {
    let value = Zeroizing::new(format!("Bearer {}", token.expose_secret()));
    sensitive_header(&value)
}

/// `Basic base64(identifiant:mot de passe)`, marqué sensible.
pub fn basic_header(username: &str, password: &str) -> Result<HeaderValue, OutboundError> {
    let pair = Zeroizing::new(format!("{username}:{password}"));
    let value = Zeroizing::new(format!("Basic {}", STANDARD.encode(pair.as_bytes())));
    sensitive_header(&value)
}

/// Jeton JWS compact (`en-tête.revendications.signature`, Base64url sans remplissage, RFC 7515) :
/// `sign` signe l'entrée (`en-tête.revendications`) par `lyxal_crypto` (RS256, ES256).
pub fn jws_compact<E: From<OutboundError>>(
    header: &Value,
    claims: &Value,
    sign: impl FnOnce(&[u8]) -> Result<Vec<u8>, E>,
) -> Result<SecretString, E> {
    let encode = |value: &Value| {
        serde_json::to_vec(value)
            .map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
            .map_err(|_| OutboundError::invalid("jeton impossible à encoder"))
    };
    let signing_input = format!("{}.{}", encode(header)?, encode(claims)?);
    let signature = sign(signing_input.as_bytes())?;
    SecretString::new(format!(
        "{signing_input}.{}",
        URL_SAFE_NO_PAD.encode(signature)
    ))
    .map_err(|_| OutboundError::invalid("jeton trop long").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> SecretString {
        SecretString::new(text.to_string()).expect("secret")
    }

    #[test]
    fn headers_are_sensitive_and_never_shown() {
        let key = secret("cle-tres-secrete");
        let (name, value) = Auth::ApiKeyHeader {
            name: HeaderName::from_static("api-key"),
            key: &key,
        }
        .header()
        .expect("en-tête")
        .expect("présent");
        assert_eq!(name.as_str(), "api-key");
        assert!(value.is_sensitive());
        assert!(!format!("{value:?}").contains("secrète"));
        let (_, basic) = Auth::Basic {
            username: "api",
            password: &key,
        }
        .header()
        .expect("en-tête")
        .expect("présent");
        assert_eq!(
            basic.to_str().expect("texte"),
            format!("Basic {}", STANDARD.encode("api:cle-tres-secrete"))
        );
        assert!(basic.is_sensitive());
        let (_, bearer) = Auth::Bearer(&key)
            .header()
            .expect("en-tête")
            .expect("présent");
        assert_eq!(bearer.to_str().expect("texte"), "Bearer cle-tres-secrete");
        assert!(format!("{:?}", Auth::Bearer(&key)).contains("[REDACTED]"));
        assert!(Auth::ApiKeyQuery {
            name: "key",
            key: &key
        }
        .header()
        .expect("rien")
        .is_none());
        let error = sensitive_header("a\nb").expect_err("retour à la ligne");
        assert_eq!(error.class(), crate::ErrorClass::Auth);
    }

    #[test]
    fn compact_tokens_are_base64url_parts() {
        let token = jws_compact::<OutboundError>(
            &serde_json::json!({ "alg": "none" }),
            &serde_json::json!({ "sub": "x" }),
            |input| Ok(input.to_vec()),
        )
        .expect("jeton");
        let parts: Vec<&str> = token.expose_secret().split('.').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(
            URL_SAFE_NO_PAD.decode(parts[0]).expect("en-tête"),
            br#"{"alg":"none"}"#
        );
        assert_eq!(
            URL_SAFE_NO_PAD.decode(parts[2]).expect("signature"),
            format!("{}.{}", parts[0], parts[1]).as_bytes()
        );
    }
}
