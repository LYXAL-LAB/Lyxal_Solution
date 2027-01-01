//! Mécanismes d'authentification sans état (§5.5 du plan) : clé d'API en en-tête ou en
//! paramètre, Basic, Bearer, en-têtes à secrets composés (clé composée, PR A7), signature AWS
//! Signature Version 4 calculée à chaque essai ([`Auth`], [`sigv4`]), signature HTTP
//! `rsa-sha256` de chaque essai, en plus du jeton ([`http_signature`], lot M3), jeton compact JWS
//! ([`jws_compact`]), OAuth 2.0 ([`oauth2`] : `client_credentials`, assertion JWT RS256 d'un
//! compte de service, code d'autorisation avec PKCE S256, renouvellement, révocation, jetons
//! gardés en mémoire), jeton d'installation d'une application GitHub ([`github_app`] : JWT RS256
//! de l'application échangé contre un jeton d'une heure), identification VAPID auprès d'un service
//! Web Push ([`vapid`]).
//!
//! Les secrets restent en [`SecretString`] jusqu'au dernier moment ; chaque en-tête qui en porte
//! un est marqué sensible (jamais affiché par `reqwest` ni par `Debug`) ; rien n'est journalisé.

mod clock;

pub(crate) use clock::now_unix;
pub mod github_app;
pub mod http_signature;
pub mod oauth2;
pub mod session;
pub mod sigv4;
pub mod vapid;

pub use http_signature::HttpSignature;
pub use sigv4::SigV4Credentials;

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
    /// Champs secrets (nom, valeur) de premier niveau du corps, pour un service qui les lit dans
    /// le corps et jamais dans un en-tête : ajoutés à l'envoi à un formulaire
    /// `application/x-www-form-urlencoded` ou à un objet JSON, jamais dans l'adresse, donc absents
    /// des journaux d'accès du service et de ses mandataires. Une requête sans l'un de ces corps,
    /// ou dont l'adresse ou le corps porte déjà un de ces noms, est refusée avant l'envoi.
    BodyFields(Vec<(&'a str, &'a SecretString)>),
    /// `Authorization: Basic` (RFC 7617).
    Basic {
        /// Identifiant (`api` pour Mailgun, identifiant du compte pour Twilio).
        username: &'a str,
        /// Mot de passe ou jeton.
        password: &'a SecretString,
    },
    /// `Authorization: Bearer` (RFC 6750).
    Bearer(&'a SecretString),
    /// En-têtes dont la valeur est un secret composé par l'appelant (clé composée : Qonto
    /// `Authorization: <identifiant>:<clé>`, ou deux en-têtes à secret) ; chaque valeur est
    /// marquée sensible.
    Headers(Vec<(HeaderName, SecretString)>),
    /// Signature AWS Signature Version 4 (`AWS4-HMAC-SHA256`), calculée à chaque essai sur la
    /// méthode, l'adresse, l'heure et l'empreinte du corps ([`sigv4::sign`]).
    AwsSigV4(SigV4Credentials<'a>),
}

impl fmt::Debug for Auth<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ApiKeyHeader { .. } => "Auth::ApiKeyHeader([REDACTED])",
            Self::ApiKeyQuery { .. } => "Auth::ApiKeyQuery([REDACTED])",
            Self::BodyFields(_) => "Auth::BodyFields([REDACTED])",
            Self::Basic { .. } => "Auth::Basic([REDACTED])",
            Self::Bearer(_) => "Auth::Bearer([REDACTED])",
            Self::Headers(_) => "Auth::Headers([REDACTED])",
            Self::AwsSigV4(_) => "Auth::AwsSigV4([REDACTED])",
        })
    }
}

impl Auth<'_> {
    /// En-têtes fixes à ajouter (aucun pour une clé en paramètre ou des champs du corps ; la
    /// signature AWS, qui dépend de l'essai, est calculée par le client au moment de l'envoi).
    pub(crate) fn headers(&self) -> Result<Vec<(HeaderName, HeaderValue)>, OutboundError> {
        Ok(match self {
            Self::ApiKeyHeader { name, key } => {
                vec![(name.clone(), sensitive_header(key.expose_secret())?)]
            }
            Self::ApiKeyQuery { .. } | Self::BodyFields(_) | Self::AwsSigV4(_) => Vec::new(),
            Self::Basic { username, password } => vec![(
                AUTHORIZATION,
                basic_header(username, password.expose_secret())?,
            )],
            Self::Bearer(token) => vec![(AUTHORIZATION, bearer_header(token)?)],
            Self::Headers(headers) => headers
                .iter()
                .map(|(name, value)| Ok((name.clone(), sensitive_header(value.expose_secret())?)))
                .collect::<Result<_, OutboundError>>()?,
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
        .headers()
        .expect("en-tête")
        .remove(0);
        assert_eq!(name.as_str(), "api-key");
        assert!(value.is_sensitive());
        assert!(!format!("{value:?}").contains("secrète"));
        let (_, basic) = Auth::Basic {
            username: "api",
            password: &key,
        }
        .headers()
        .expect("en-tête")
        .remove(0);
        assert_eq!(
            basic.to_str().expect("texte"),
            format!("Basic {}", STANDARD.encode("api:cle-tres-secrete"))
        );
        assert!(basic.is_sensitive());
        let (_, bearer) = Auth::Bearer(&key).headers().expect("en-tête").remove(0);
        assert_eq!(bearer.to_str().expect("texte"), "Bearer cle-tres-secrete");
        assert!(format!("{:?}", Auth::Bearer(&key)).contains("[REDACTED]"));
        assert!(Auth::ApiKeyQuery {
            name: "key",
            key: &key
        }
        .headers()
        .expect("rien")
        .is_empty());
        let fields = Auth::BodyFields(vec![("key", &key)]);
        assert!(fields.headers().expect("rien").is_empty());
        assert_eq!(format!("{fields:?}"), "Auth::BodyFields([REDACTED])");
        let composed = Auth::Headers(vec![
            (
                HeaderName::from_static("authorization"),
                secret("login:cle"),
            ),
            (HeaderName::from_static("x-api-secret"), secret("deuxieme")),
        ]);
        let headers = composed.headers().expect("en-têtes");
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].1.to_str().expect("texte"), "login:cle");
        assert!(headers.iter().all(|(_, value)| value.is_sensitive()));
        assert_eq!(format!("{composed:?}"), "Auth::Headers([REDACTED])");
        assert!(
            Auth::Headers(vec![(HeaderName::from_static("x-a"), secret("a\nb"))])
                .headers()
                .is_err()
        );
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
