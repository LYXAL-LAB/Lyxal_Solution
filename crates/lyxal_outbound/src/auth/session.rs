//! Jeton de session (plan des connecteurs, lot M1, décision L48) : un appel de connexion, fait
//! avec des valeurs saisies par une personne, rend un jeton de courte durée.
//!
//! 1. [`login`] : `POST` (ou `GET` sans corps) au point de connexion (destination déclarée par le connecteur, gabarit
//!    rempli par l'appelant), corps JSON ou formulaire et en-têtes **déjà composés** par
//!    l'appelant ([`SessionLogin`]) ; le jeton est lu au pointeur JSON déclaré, sa durée au
//!    pointeur d'une durée en secondes ou d'une échéance (date RFC 3339 ou secondes Unix), et
//!    rendu en [`TokenResponse`] comme un jeton OAuth (`extra` vide : rien d'autre de la réponse
//!    n'est gardé) ;
//! 2. [`logout`] : appel de déconnexion fait au mieux avec le jeton en cours.
//!
//! Sans état : l'appelant garde les valeurs saisies et le jeton obtenu. La connexion est une
//! écriture : reprise sur `429` seulement, jamais rejouée sur une issue inconnue. Un refus rend
//! [`TokenError::Refused`] (statut et classe, jamais le message du fournisseur) ; rien n'est
//! journalisé.

use lyxal_crypto::{SecretBytes, SecretString};
use reqwest::header::{HeaderName, HeaderValue, ACCEPT};
use reqwest::Method;
use serde_json::Value;
use std::fmt;
use zeroize::Zeroizing;

use super::clock::{now_unix, parse_utc};
use super::oauth2::{TokenError, TokenResponse};
use super::{sensitive_header, Auth};
use crate::client::{Body, BodyRead, Effect, OutboundClient, OutboundRequest};
use crate::destination::Destination;
use crate::error::ErrorClass;

/// Corps de l'appel de connexion, déjà composé par l'appelant.
pub enum SessionBody<'a> {
    /// Document JSON encodé (`application/json`).
    Json(&'a SecretBytes),
    /// Champs d'un formulaire (`application/x-www-form-urlencoded`), encodés ici.
    Form(&'a [(String, SecretString)]),
    /// Aucun corps : `GET`, valeurs saisies dans les en-têtes seulement.
    Get,
}

/// Appel de connexion : corps et en-têtes composés, pointeurs JSON de la réponse.
pub struct SessionLogin<'a> {
    /// Corps.
    pub body: SessionBody<'a>,
    /// En-têtes composés (valeurs marquées sensibles).
    pub headers: &'a [(HeaderName, SecretString)],
    /// Pointeur JSON du jeton dans la réponse (`/access_token`).
    pub token: &'a str,
    /// Pointeur JSON de la durée du jeton en secondes.
    pub expires_in: Option<&'a str>,
    /// Pointeur JSON de l'échéance du jeton (date RFC 3339 ou secondes Unix).
    pub expires_at: Option<&'a str>,
}

impl fmt::Debug for SessionLogin<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionLogin")
            .field("body", &"[REDACTED]")
            .field("headers", &"[REDACTED]")
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

/// Refus d'une réponse hors `2xx`.
fn refused(status: u16, class: Option<ErrorClass>) -> TokenError {
    TokenError::Refused {
        status,
        class: class.unwrap_or_else(|| ErrorClass::of_status(status)),
        error: None,
    }
}

/// Connexion au point `destination` : jeton lu au pointeur déclaré, durée lue ou absente
/// (`expires_in` : secondes restantes à la réponse). Réponse trop grande, illisible ou sans
/// jeton : [`TokenError::InvalidResponse`].
pub async fn login(
    http: &OutboundClient,
    destination: Destination<'_>,
    login: &SessionLogin<'_>,
) -> Result<TokenResponse, TokenError> {
    let body = match &login.body {
        SessionBody::Get => None,
        SessionBody::Json(bytes) => Some(Body::json_bytes(bytes.expose_secret().to_vec())),
        SessionBody::Form(fields) => {
            let pairs: Vec<(&str, &str)> = fields
                .iter()
                .map(|(name, value)| (name.as_str(), value.expose_secret()))
                .collect();
            Some(Body::form(&pairs))
        }
    };
    let method = if body.is_some() {
        Method::POST
    } else {
        Method::GET
    };
    let mut request = OutboundRequest::new("session_login", method, destination)
        .effect(Effect::Write)
        .header(ACCEPT, HeaderValue::from_static("application/json"))
        .read(BodyRead::Lenient);
    if let Some(body) = body {
        request = request.body(body);
    }
    for (name, value) in login.headers {
        request = request.header(name.clone(), sensitive_header(value.expose_secret())?);
    }
    let response = http.send(request).await?;
    if !response.is_success() {
        return Err(refused(response.status, response.class));
    }
    login_response(response.body, login, now_unix())
}

/// Déconnexion au point `destination` (`POST` ou `DELETE`), le jeton en cours appliqué par
/// `auth` comme à un appel. Faite au mieux : l'appelant décide de ce qu'un échec empêche.
pub async fn logout(
    http: &OutboundClient,
    destination: Destination<'_>,
    method: Method,
    auth: Auth<'_>,
) -> Result<(), TokenError> {
    let request = OutboundRequest::new("session_logout", method, destination)
        .header(ACCEPT, HeaderValue::from_static("application/json"))
        .read(BodyRead::Lenient)
        .auth(auth);
    let response = http.send(request).await?;
    if !response.is_success() {
        return Err(refused(response.status, response.class));
    }
    Ok(())
}

/// Jeton lu d'une réponse acceptée, à l'heure `now`.
fn login_response(
    body: Option<Vec<u8>>,
    login: &SessionLogin<'_>,
    now: i64,
) -> Result<TokenResponse, TokenError> {
    let body = Zeroizing::new(body.unwrap_or_default());
    let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let token = value
        .pointer(login.token)
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
        .ok_or(TokenError::InvalidResponse("jeton de session absent"))?;
    let access_token = SecretString::new(token.to_string())
        .map_err(|_| TokenError::InvalidResponse("jeton trop long"))?;
    let seconds = |pointer: &str| match value.pointer(pointer)? {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => text.trim().parse::<i64>().ok(),
        _ => None,
    };
    let expires_in = match (login.expires_in, login.expires_at) {
        (Some(pointer), _) => seconds(pointer),
        (None, Some(pointer)) => match value.pointer(pointer) {
            Some(Value::String(text)) => parse_rfc3339(text)
                .or_else(|| text.trim().parse::<i64>().ok())
                .map(|at| at - now),
            Some(Value::Number(number)) => number.as_i64().map(|at| at - now),
            _ => None,
        },
        (None, None) => None,
    };
    Ok(TokenResponse {
        access_token,
        refresh_token: None,
        token_type: None,
        expires_in,
        scope: None,
        extra: Value::Object(serde_json::Map::new()),
    })
}

/// Secondes Unix d'une date RFC 3339 : en UTC (`Z`) ou à décalage `±HH:MM` ; toute autre forme :
/// `None`.
fn parse_rfc3339(text: &str) -> Option<i64> {
    if let Some(unix) = parse_utc(text) {
        return Some(unix);
    }
    // Décalage `±HH:MM` : l'heure locale est lue comme une heure UTC, puis décalée
    let at = text.len().checked_sub(6)?;
    let (local, offset) = (text.get(..at)?, text.get(at..)?);
    let sign = match offset.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let digits = |range: std::ops::Range<usize>| -> Option<i64> {
        let part = offset.get(range)?;
        part.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    };
    if offset.as_bytes().get(3) != Some(&b':') {
        return None;
    }
    let (hours, minutes) = (digits(1..3)?, digits(4..6)?);
    if hours > 23 || minutes > 59 {
        return None;
    }
    parse_utc(&format!("{local}Z")).map(|unix| unix - sign * (hours * 3600 + minutes * 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login_at<'a>(
        body: &'a SecretBytes,
        token: &'a str,
        expires_in: Option<&'a str>,
        expires_at: Option<&'a str>,
    ) -> SessionLogin<'a> {
        SessionLogin {
            body: SessionBody::Json(body),
            headers: &[],
            token,
            expires_in,
            expires_at,
        }
    }

    fn read(
        response: &str,
        token: &str,
        expires_in: Option<&str>,
        expires_at: Option<&str>,
        now: i64,
    ) -> Result<TokenResponse, TokenError> {
        let body = SecretBytes::new(b"{}".to_vec()).expect("corps");
        login_response(
            Some(response.as_bytes().to_vec()),
            &login_at(&body, token, expires_in, expires_at),
            now,
        )
    }

    #[test]
    fn tokens_are_read_at_their_pointer() {
        let token = read(
            r#"{"access_token":"jeton-exemple"}"#,
            "/access_token",
            None,
            None,
            0,
        )
        .expect("jeton");
        assert_eq!(token.access_token.expose_secret(), "jeton-exemple");
        assert_eq!(token.expires_in, None);
        assert!(token.refresh_token.is_none());
        assert_eq!(token.extra, serde_json::json!({}));
        assert!(!format!("{token:?}").contains("jeton-exemple"));
        let nested = read(
            r#"{"data":{"token":"jeton-exemple","autre":"x"}}"#,
            "/data/token",
            None,
            None,
            0,
        )
        .expect("jeton imbriqué");
        assert_eq!(nested.access_token.expose_secret(), "jeton-exemple");
        for (response, pointer) in [
            ("{}", "/access_token"),
            (r#"{"access_token":""}"#, "/access_token"),
            (r#"{"access_token":12}"#, "/access_token"),
            (r#"{"access_token":"x"}"#, "/token"),
            ("pas du JSON", "/access_token"),
        ] {
            assert!(
                matches!(
                    read(response, pointer, None, None, 0),
                    Err(TokenError::InvalidResponse(_))
                ),
                "{response}"
            );
        }
        // Réponse trop grande ou interrompue (lecture souple) : corps absent
        let body = SecretBytes::new(b"{}".to_vec()).expect("corps");
        assert!(matches!(
            login_response(None, &login_at(&body, "/access_token", None, None), 0),
            Err(TokenError::InvalidResponse(_))
        ));
    }

    #[test]
    fn lifetimes_are_read_as_seconds_or_as_a_deadline() {
        let now = 1_700_000_000;
        let seconds = |response: &str, expires_in: Option<&str>, expires_at: Option<&str>| {
            read(response, "/t", expires_in, expires_at, now)
                .expect("jeton")
                .expires_in
        };
        assert_eq!(
            seconds(r#"{"t":"x","expires_in":1200}"#, Some("/expires_in"), None),
            Some(1200)
        );
        assert_eq!(
            seconds(r#"{"t":"x","expires_in":"900"}"#, Some("/expires_in"), None),
            Some(900)
        );
        assert_eq!(
            seconds(
                r#"{"t":"x","expires_at":"2023-11-14T22:33:20Z"}"#,
                None,
                Some("/expires_at")
            ),
            Some(1200)
        );
        assert_eq!(
            seconds(
                r#"{"t":"x","expires_at":"2023-11-15T00:33:20.040+02:00"}"#,
                None,
                Some("/expires_at")
            ),
            Some(1200)
        );
        assert_eq!(
            seconds(
                r#"{"t":"x","expires_at":1700003600}"#,
                None,
                Some("/expires_at")
            ),
            Some(3600)
        );
        assert_eq!(
            seconds(
                r#"{"t":"x","expires_at":"1700003600"}"#,
                None,
                Some("/expires_at")
            ),
            Some(3600)
        );
        // Durée absente ou illisible : à l'appelant de supposer la sienne
        for response in [
            r#"{"t":"x"}"#,
            r#"{"t":"x","expires_at":"demain"}"#,
            r#"{"t":"x","expires_at":true}"#,
        ] {
            assert_eq!(seconds(response, None, Some("/expires_at")), None);
        }
        assert_eq!(seconds(r#"{"t":"x"}"#, Some("/expires_in"), None), None);
    }

    #[test]
    fn dates_with_an_offset_are_read() {
        assert_eq!(parse_rfc3339("2015-08-30T12:36:00Z"), Some(1_440_938_160));
        assert_eq!(
            parse_rfc3339("2015-08-30T14:36:00+02:00"),
            Some(1_440_938_160)
        );
        assert_eq!(
            parse_rfc3339("2015-08-30T07:06:00-05:30"),
            Some(1_440_938_160)
        );
        for refused in [
            "",
            "+02:00",
            "2015-08-30T14:36:00+0200",
            "2015-08-30T14:36:00+24:00",
            "2015-08-30T14:36:00 02:00",
            "2015-08-30T14:36:0é+02:00",
        ] {
            assert_eq!(parse_rfc3339(refused), None, "{refused}");
        }
    }

    #[test]
    fn nothing_secret_is_shown() {
        let body =
            SecretBytes::new(br#"{"password":"mot-de-passe-exemple"}"#.to_vec()).expect("corps");
        let shown = format!("{:?}", login_at(&body, "/access_token", None, None));
        assert!(!shown.contains("mot-de-passe-exemple"));
        assert!(shown.contains("[REDACTED]"));
    }
}
