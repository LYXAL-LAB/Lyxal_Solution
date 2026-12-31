// SPDX-License-Identifier: AGPL-3.0-only

//! Refus d'une requête DAV et réponse HTTP rendue. Le logiciel ne reçoit que le statut et la
//! précondition de la norme ; le code Lyxal va au journal.

use crate::error::{
    GroupwareErrorInfo, DAV_BAD_REQUEST, DAV_RATE_LIMITED, DAV_TOO_LARGE, DAV_UNAUTHORIZED,
    DAV_UNAVAILABLE, PERSON_SESSIONS_FULL,
};
use crate::web::body::BodyError;
use crate::web::{retry_after, Refused, CHALLENGE, RETRY_UNAVAILABLE};
use axum::body::Body;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use lyxal_dav::webdav::{DavCondition, DavLimit, DavRequestError};
use std::time::Duration;

/// Requête refusée.
#[derive(Debug)]
pub(super) enum DavError {
    /// Requête illisible.
    BadRequest,
    /// Aucun mot de passe, ou connexion refusée : une seule réponse pour toutes les raisons.
    Unauthorized,
    /// Limite du compte ; attente demandée.
    RateLimited(Duration),
    /// Corps trop grand.
    TooLarge,
    /// Mémoire, base ou clés indisponibles.
    Unavailable,
    /// Plus de place pour la session d'une personne ; attente demandée.
    SessionsFull(Duration),
    /// Corps non reçu dans le délai.
    Timeout,
    /// Adresse inconnue, ou que la personne ne peut pas voir.
    NotFound,
    /// Corps d'un type non pris en charge.
    MediaType,
    /// Destination sur un autre serveur (RFC 4918 §9.8.5).
    OtherServer,
    /// Demande que la norme refuse : `403` et sa condition.
    Condition(DavCondition),
}

impl DavError {
    /// Code Lyxal, pour les erreurs qui en ont un.
    pub(super) fn info(&self) -> Option<GroupwareErrorInfo> {
        match self {
            Self::BadRequest => Some(DAV_BAD_REQUEST),
            Self::Unauthorized => Some(DAV_UNAUTHORIZED),
            Self::RateLimited(_) => Some(DAV_RATE_LIMITED),
            Self::TooLarge | Self::Condition(DavCondition::MatchesWithinLimits) => {
                Some(DAV_TOO_LARGE)
            }
            Self::Unavailable => Some(DAV_UNAVAILABLE),
            Self::SessionsFull(_) => Some(PERSON_SESSIONS_FULL),
            Self::Condition(_)
            | Self::Timeout
            | Self::NotFound
            | Self::MediaType
            | Self::OtherServer => None,
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Unavailable | Self::SessionsFull(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Timeout => StatusCode::REQUEST_TIMEOUT,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::OtherServer => StatusCode::BAD_GATEWAY,
            Self::Condition(_) => StatusCode::FORBIDDEN,
        }
    }
}

impl From<DavRequestError> for DavError {
    fn from(error: DavRequestError) -> Self {
        match error {
            DavRequestError::OtherServer => Self::OtherServer,
            DavRequestError::MediaType => Self::MediaType,
            DavRequestError::Condition(condition) => Self::Condition(condition),
            DavRequestError::TooLarge(DavLimit::Addresses) => {
                Self::Condition(DavCondition::MatchesWithinLimits)
            }
            _ => Self::BadRequest,
        }
    }
}

impl From<Refused> for DavError {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::Unauthorized => Self::Unauthorized,
            Refused::NoIdentity => Self::NotFound,
            Refused::Concurrent(delay) | Refused::Requests(delay) => Self::RateLimited(delay),
            Refused::Unavailable => Self::Unavailable,
            Refused::SessionsFull(delay) => Self::SessionsFull(delay),
        }
    }
}

impl From<BodyError> for DavError {
    fn from(error: BodyError) -> Self {
        match error {
            BodyError::TooLarge => Self::TooLarge,
            BodyError::Memory => Self::Unavailable,
            BodyError::Broken => Self::BadRequest,
            BodyError::Timeout => Self::Timeout,
        }
    }
}

impl IntoResponse for DavError {
    fn into_response(self) -> Response {
        let mut response = self.status().into_response();
        let headers = response.headers_mut();
        match &self {
            Self::Unauthorized => {
                headers.insert(header::WWW_AUTHENTICATE, CHALLENGE);
            }
            Self::RateLimited(delay) => {
                headers.insert(header::RETRY_AFTER, retry_after(*delay));
            }
            Self::Unavailable => {
                headers.insert(header::RETRY_AFTER, retry_after(RETRY_UNAVAILABLE));
            }
            Self::SessionsFull(delay) => {
                headers.insert(header::RETRY_AFTER, retry_after(*delay));
                let text = HeaderValue::from_static("text/plain; charset=utf-8");
                headers.insert(header::CONTENT_TYPE, text);
                *response.body_mut() = Body::from(PERSON_SESSIONS_FULL.message);
            }
            Self::Condition(condition) => match condition.document() {
                Ok(document) => {
                    headers.insert(
                        header::CONTENT_TYPE,
                        HeaderValue::from_static(super::XML_CONTENT),
                    );
                    *response.body_mut() = Body::from(document);
                }
                // Le statut suffit ; seule la précondition manque
                Err(error) => tracing::warn!(%error, "DAV : précondition non écrite"),
            },
            _ => {}
        }
        response
    }
}
