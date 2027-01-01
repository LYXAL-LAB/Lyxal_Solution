// SPDX-License-Identifier: AGPL-3.0-only

//! Refus d'une requête JMAP entière : statut HTTP et « problem details » (RFC 7807, RFC 8620
//! §3.6.1). Le code Lyxal ne va qu'au journal.

use super::problem;
use crate::error::{
    GroupwareErrorInfo, JMAP_BAD_REQUEST, JMAP_RATE_LIMITED, JMAP_TOO_LARGE, JMAP_UNAUTHORIZED,
    JMAP_UNAVAILABLE, PERSON_SESSIONS_FULL,
};
use crate::web::body::BodyError;
use crate::web::{retry_after, Refused, CHALLENGE, RETRY_UNAVAILABLE};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use lyxal_jmap::error::{MethodError, MethodErrorKind, RequestError};
use lyxal_jmap::websocket::Refusal;
use lyxal_mail::jmap::UploadError;
use serde_json::json;
use std::time::Duration;

/// Requête refusée.
#[derive(Debug)]
pub(super) enum JmapError {
    /// Refus que la norme décrit.
    Request(RequestError),
    /// Corps coupé ou mal découpé.
    Broken,
    /// Aucun mot de passe, ou connexion refusée : une seule réponse pour toutes les raisons.
    Unauthorized,
    /// Trop de requêtes en cours pour ce compte ; attente demandée.
    Concurrent(Duration),
    /// Trop de téléversements en cours pour ce compte ; attente demandée.
    ConcurrentUpload(Duration),
    /// Trop de requêtes en une minute ; attente demandée.
    RateLimited(Duration),
    /// La réponse ne tient pas dans sa borne.
    ResponseTooLarge,
    /// Fichier téléversé au-delà de la taille permise.
    UploadTooLarge,
    /// Plus de place pour ce fichier dans le compte.
    OverQuota,
    /// Corps non reçu dans le délai.
    Timeout,
    /// Adresse ou contenu inconnu, ou que la personne ne peut pas voir.
    NotFound,
    /// Méthode HTTP : celle qui est permise.
    Method(Method),
    /// Mémoire, base ou clés indisponibles.
    Unavailable,
    /// Plus de place pour la session d'une personne ; attente demandée.
    SessionsFull(Duration),
    /// Nœud plein de connexions de notification, ou trop occupé à en ouvrir ; attente demandée.
    Busy(Duration),
    /// Trop de connexions de notification pour ce compte ou cette personne : limite, et attente
    /// demandée.
    TooManyStreams(&'static str, Duration),
    /// WebSocket demandé par un navigateur.
    Origin,
    /// Demande qui n'est pas une ouverture de WebSocket version 13 en HTTP/1.1.
    Upgrade,
    /// Échec imprévu, déjà au journal.
    Failed,
}

impl JmapError {
    /// Code Lyxal, pour les erreurs qui en ont un.
    pub(super) fn info(&self) -> Option<GroupwareErrorInfo> {
        match self {
            Self::Request(RequestError::Limit(_))
            | Self::ResponseTooLarge
            | Self::UploadTooLarge => Some(JMAP_TOO_LARGE),
            Self::Request(_) | Self::Broken => Some(JMAP_BAD_REQUEST),
            Self::Unauthorized => Some(JMAP_UNAUTHORIZED),
            Self::Concurrent(_)
            | Self::ConcurrentUpload(_)
            | Self::RateLimited(_)
            | Self::TooManyStreams(..) => Some(JMAP_RATE_LIMITED),
            Self::Unavailable | Self::Busy(_) | Self::Failed => Some(JMAP_UNAVAILABLE),
            Self::SessionsFull(_) => Some(PERSON_SESSIONS_FULL),
            Self::OverQuota
            | Self::Timeout
            | Self::NotFound
            | Self::Method(_)
            | Self::Origin
            | Self::Upgrade => None,
        }
    }

    pub(super) fn status(&self) -> StatusCode {
        match self {
            Self::Request(_) | Self::Broken => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Concurrent(_)
            | Self::ConcurrentUpload(_)
            | Self::RateLimited(_)
            | Self::TooManyStreams(..) => StatusCode::TOO_MANY_REQUESTS,
            Self::OverQuota => StatusCode::INSUFFICIENT_STORAGE,
            Self::ResponseTooLarge | Self::UploadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Timeout => StatusCode::REQUEST_TIMEOUT,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Method(_) => StatusCode::METHOD_NOT_ALLOWED,
            Self::Unavailable | Self::Busy(_) | Self::SessionsFull(_) => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            Self::Origin => StatusCode::FORBIDDEN,
            Self::Upgrade => StatusCode::UPGRADE_REQUIRED,
            Self::Failed => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl JmapError {
    /// Le même refus, dans un message WebSocket.
    pub(super) fn refusal(&self) -> Refusal {
        match self {
            Self::Request(error) => Refusal::Request(*error),
            Self::Concurrent(_) => Refusal::Request(RequestError::Limit("maxConcurrentRequests")),
            _ => Refusal::Status(self.status().as_u16()),
        }
    }
}

impl From<Refusal> for JmapError {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Request(error) => Self::Request(error),
            // Écrit par l'hôte seul, jamais lu d'un message
            Refusal::Status(_) => Self::Failed,
        }
    }
}

impl From<RequestError> for JmapError {
    fn from(error: RequestError) -> Self {
        Self::Request(error)
    }
}

/// Échec hors d'une méthode : ouverture du compte, écriture de la réponse, téléchargement.
impl From<MethodError> for JmapError {
    fn from(error: MethodError) -> Self {
        match error.kind {
            MethodErrorKind::RequestTooLarge => Self::ResponseTooLarge,
            MethodErrorKind::ServerUnavailable => Self::Unavailable,
            MethodErrorKind::AccountNotFound => Self::NotFound,
            _ => Self::Failed,
        }
    }
}

impl From<UploadError> for JmapError {
    fn from(error: UploadError) -> Self {
        match error {
            UploadError::NotFound => Self::NotFound,
            UploadError::TooLarge => Self::UploadTooLarge,
            UploadError::OverQuota => Self::OverQuota,
            // Rien n'est rendu ici : seule la mémoire du nœud manque
            UploadError::Method(error) if error.kind == MethodErrorKind::RequestTooLarge => {
                Self::Unavailable
            }
            UploadError::Method(error) => error.into(),
        }
    }
}

impl From<Refused> for JmapError {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::Unauthorized | Refused::NoIdentity => Self::Unauthorized,
            Refused::Concurrent(delay) => Self::Concurrent(delay),
            Refused::Requests(delay) => Self::RateLimited(delay),
            Refused::Unavailable => Self::Unavailable,
            Refused::SessionsFull(delay) => Self::SessionsFull(delay),
        }
    }
}

impl From<BodyError> for JmapError {
    fn from(error: BodyError) -> Self {
        match error {
            BodyError::TooLarge => Self::Request(RequestError::Limit("maxSizeRequest")),
            BodyError::Memory => Self::Unavailable,
            BodyError::Broken => Self::Broken,
            BodyError::Timeout => Self::Timeout,
        }
    }
}

impl IntoResponse for JmapError {
    fn into_response(self) -> Response {
        let status = self.status();
        let limit = |name: &str| {
            let details = json!({
                "type": "urn:ietf:params:jmap:error:limit",
                "status": status.as_u16(),
                "limit": name,
            });
            problem(status, &details)
        };
        let mut response = match &self {
            Self::Request(error) => problem(status, error),
            Self::Concurrent(_) => limit("maxConcurrentRequests"),
            Self::ConcurrentUpload(_) => limit("maxConcurrentUpload"),
            Self::UploadTooLarge => limit("maxSizeUpload"),
            Self::TooManyStreams(name, _) => limit(name),
            Self::SessionsFull(_) => problem(
                status,
                &json!({
                    "type": "about:blank",
                    "status": status.as_u16(),
                    "title": status.canonical_reason(),
                    "detail": PERSON_SESSIONS_FULL.message,
                }),
            ),
            _ => problem(
                status,
                &json!({
                    "type": "about:blank",
                    "status": status.as_u16(),
                    "title": status.canonical_reason(),
                }),
            ),
        };
        let headers = response.headers_mut();
        match self {
            Self::Unauthorized => {
                headers.insert(header::WWW_AUTHENTICATE, CHALLENGE);
            }
            Self::Concurrent(delay)
            | Self::ConcurrentUpload(delay)
            | Self::RateLimited(delay)
            | Self::TooManyStreams(_, delay)
            | Self::SessionsFull(delay)
            | Self::Busy(delay) => {
                headers.insert(header::RETRY_AFTER, retry_after(delay));
            }
            Self::Unavailable => {
                headers.insert(header::RETRY_AFTER, retry_after(RETRY_UNAVAILABLE));
            }
            Self::Upgrade => {
                headers.insert(header::CONNECTION, HeaderValue::from_static("Upgrade"));
                headers.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
                headers.insert(header::SEC_WEBSOCKET_VERSION, HeaderValue::from(13));
            }
            Self::Method(allowed) => {
                if let Ok(allowed) = HeaderValue::from_str(allowed.as_str()) {
                    headers.insert(header::ALLOW, allowed);
                }
            }
            _ => {}
        }
        response
    }
}
