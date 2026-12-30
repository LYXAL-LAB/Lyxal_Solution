// SPDX-License-Identifier: AGPL-3.0-only

//! Méthode et corps d'une requête.

use crate::{
    webdav::{
        parse_mkcalendar, parse_mkcol, parse_propfind, parse_proppatch, parse_report, DavHeaders,
        DavLimits, DavRequestError, PropertyChange, PropertyQuery, Report,
    },
    xml::XmlValue,
};

/// Méthodes servies, pour l'en-tête `Allow` d'une réponse à `OPTIONS`.
pub const METHODS: &str =
    "OPTIONS, GET, HEAD, PUT, POST, DELETE, PROPFIND, PROPPATCH, REPORT, MKCOL, \
                           MKCALENDAR, COPY, MOVE";

/// Méthode, connue avant de lire le corps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DavMethod {
    /// `PROPFIND`.
    Propfind,
    /// `PROPPATCH`.
    Proppatch,
    /// `REPORT`.
    Report,
    /// `GET`.
    Get,
    /// `HEAD`.
    Head,
    /// `PUT`.
    Put,
    /// `POST`, sur la boîte de départ des invitations seule.
    Post,
    /// `DELETE`.
    Delete,
    /// `MKCOL`.
    Mkcol,
    /// `MKCALENDAR` (RFC 4791 §5.3.1).
    Mkcalendar,
    /// `COPY`.
    Copy,
    /// `MOVE`.
    Move,
    /// `ACL` : les droits se modifient ailleurs, `403`.
    Acl,
    /// Toute autre, verrous compris : `405`.
    Other,
}

/// Méthode et son corps, lu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DavCall {
    /// `PROPFIND`.
    Propfind(PropertyQuery),
    /// `PROPPATCH`.
    Proppatch(Vec<PropertyChange>),
    /// `REPORT`.
    Report(Report),
    /// `GET`.
    Get,
    /// `HEAD`.
    Head,
    /// `PUT`.
    Put(Vec<u8>),
    /// `POST`.
    Post(Vec<u8>),
    /// `DELETE`.
    Delete,
    /// `MKCOL`, et les propriétés demandées ; `None` sans corps.
    Mkcol(Option<Vec<XmlValue>>),
    /// `MKCALENDAR`, et les propriétés demandées.
    Mkcalendar(Vec<XmlValue>),
    /// `COPY`.
    Copy,
    /// `MOVE`.
    Move,
    /// `ACL`.
    Acl,
    /// Autre méthode.
    Other,
}

impl DavMethod {
    /// Méthode de ce nom, sensible à la casse.
    pub fn parse(name: &str) -> Self {
        match name {
            "PROPFIND" => Self::Propfind,
            "PROPPATCH" => Self::Proppatch,
            "REPORT" => Self::Report,
            "GET" => Self::Get,
            "HEAD" => Self::Head,
            "PUT" => Self::Put,
            "POST" => Self::Post,
            "DELETE" => Self::Delete,
            "MKCOL" => Self::Mkcol,
            "MKCALENDAR" => Self::Mkcalendar,
            "COPY" => Self::Copy,
            "MOVE" => Self::Move,
            "ACL" => Self::Acl,
            _ => Self::Other,
        }
    }

    /// Son corps se lit. Celui de toute autre méthode n'est pas lu.
    pub fn has_body(self) -> bool {
        self.has_document() || matches!(self, Self::Put | Self::Post)
    }

    /// Son corps est un document XML, dont la lecture demande de la mémoire en plus
    /// ([`DavLimits::memory_for`]).
    pub fn has_document(self) -> bool {
        matches!(
            self,
            Self::Propfind | Self::Proppatch | Self::Report | Self::Mkcol | Self::Mkcalendar
        )
    }

    /// Lit le corps ; vide si [`DavMethod::has_body`] est faux.
    pub fn read(
        self,
        headers: &DavHeaders,
        body: Vec<u8>,
        limits: &DavLimits,
    ) -> Result<DavCall, DavRequestError> {
        Ok(match self {
            Self::Propfind => DavCall::Propfind(parse_propfind(&body, limits)?),
            Self::Proppatch => DavCall::Proppatch(parse_proppatch(&body, limits)?),
            Self::Report => DavCall::Report(parse_report(&body, limits)?),
            Self::Get => DavCall::Get,
            Self::Head => DavCall::Head,
            Self::Put => DavCall::Put(body),
            Self::Post => DavCall::Post(body),
            Self::Delete => DavCall::Delete,
            Self::Mkcol if body.is_empty() => DavCall::Mkcol(None),
            Self::Mkcol if !headers.content_type.as_deref().is_some_and(is_xml) => {
                return Err(DavRequestError::MediaType)
            }
            Self::Mkcalendar => DavCall::Mkcalendar(parse_mkcalendar(&body, limits)?),
            Self::Mkcol => DavCall::Mkcol(Some(parse_mkcol(&body, limits)?)),
            Self::Copy => DavCall::Copy,
            Self::Move => DavCall::Move,
            Self::Acl => DavCall::Acl,
            Self::Other => DavCall::Other,
        })
    }
}

fn is_xml(content_type: &str) -> bool {
    let kind = content_type.split(';').next().unwrap_or_default().trim();
    let known = ["application/xml", "text/xml"];
    known.iter().any(|known| kind.eq_ignore_ascii_case(known))
}
