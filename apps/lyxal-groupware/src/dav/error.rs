// SPDX-License-Identifier: AGPL-3.0-only

//! Refus d'une requête DAV et réponse HTTP rendue. Le logiciel ne reçoit que le statut et la
//! précondition de la norme ; le code Lyxal va au journal.

use crate::error::{
    GroupwareErrorInfo, DAV_BAD_REQUEST, DAV_RATE_LIMITED, DAV_TOO_LARGE, DAV_UNAUTHORIZED,
    DAV_UNAVAILABLE,
};
use axum::body::Body;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use lyxal_dav::webdav::{DavCondition, DavLimit, DavRequestError};
use std::time::Duration;

/// Attente demandée quand la mémoire, la base ou les clés manquent.
const RETRY_UNAVAILABLE: Duration = Duration::from_secs(5);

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
    /// Corps non reçu dans le délai.
    Timeout,
    /// Adresse inconnue, ou que la personne ne peut pas voir.
    NotFound,
    /// Méthode sans effet ici.
    MethodNotAllowed,
    /// Destination sur un autre serveur (RFC 4918 §9.8.5).
    OtherServer,
    /// Refus de la norme : `403`, et la précondition s'il y en a une.
    Forbidden(Option<DavCondition>),
}

impl DavError {
    /// Code Lyxal, pour les erreurs qui en ont un.
    pub(super) fn info(&self) -> Option<GroupwareErrorInfo> {
        match self {
            Self::BadRequest => Some(DAV_BAD_REQUEST),
            Self::Unauthorized => Some(DAV_UNAUTHORIZED),
            Self::RateLimited(_) => Some(DAV_RATE_LIMITED),
            Self::TooLarge | Self::Forbidden(Some(DavCondition::MatchesWithinLimits)) => {
                Some(DAV_TOO_LARGE)
            }
            Self::Unavailable => Some(DAV_UNAVAILABLE),
            Self::Timeout
            | Self::NotFound
            | Self::MethodNotAllowed
            | Self::OtherServer
            | Self::Forbidden(_) => None,
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::Timeout => StatusCode::REQUEST_TIMEOUT,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::OtherServer => StatusCode::BAD_GATEWAY,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
        }
    }
}

impl From<DavRequestError> for DavError {
    fn from(error: DavRequestError) -> Self {
        match error {
            DavRequestError::OtherServer => Self::OtherServer,
            DavRequestError::TooLarge(DavLimit::Addresses) => {
                Self::Forbidden(Some(DavCondition::MatchesWithinLimits))
            }
            _ => Self::BadRequest,
        }
    }
}

impl IntoResponse for DavError {
    fn into_response(self) -> Response {
        let mut response = self.status().into_response();
        let headers = response.headers_mut();
        match &self {
            Self::Unauthorized => {
                headers.insert(
                    header::WWW_AUTHENTICATE,
                    HeaderValue::from_static("Basic realm=\"Lyxal\", charset=\"UTF-8\""),
                );
            }
            Self::RateLimited(delay) => {
                headers.insert(header::RETRY_AFTER, retry_after(*delay));
            }
            Self::Unavailable => {
                headers.insert(header::RETRY_AFTER, retry_after(RETRY_UNAVAILABLE));
            }
            Self::MethodNotAllowed => {
                headers.insert(header::ALLOW, HeaderValue::from_static(super::ALLOW));
            }
            Self::Forbidden(Some(condition)) => match condition.document() {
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

/// Secondes entières, une au moins.
fn retry_after(delay: Duration) -> HeaderValue {
    HeaderValue::from(
        delay
            .as_secs()
            .saturating_add(u64::from(delay.subsec_nanos() > 0))
            .max(1),
    )
}
