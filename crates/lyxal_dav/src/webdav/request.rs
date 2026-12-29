// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/dav-proto/src/requests/{propfind,propertyupdate,
// mkcol}.rs. Réécrit pour Lyxal d'après la RFC 4918 §9.1, §9.2, §14 et §17, et la RFC 5689.

//! Corps de `PROPFIND`, `PROPPATCH`, `MKCOL` et `MKCALENDAR`.

use super::{
    addressbook::CardData,
    calendar::CalendarData,
    error::DavRequestError,
    grammar::{Body, DavLimits, PropertyDetail, RequestedProperty},
};
use crate::xml::{XmlName, XmlNamespace, XmlStart, XmlValue};

type Result<T> = std::result::Result<T, DavRequestError>;

/// Propriétés à rendre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyQuery {
    /// `propname` : le nom de toutes, sans valeur.
    Names,
    /// `allprop` : celles de la RFC 4918 et les propriétés inconnues rangées, plus celles que
    /// nomme `include`.
    All(Vec<RequestedProperty>),
    /// `prop` : celles-là.
    Named(Vec<RequestedProperty>),
}

impl PropertyQuery {
    /// Partie demandée du texte d'un objet d'agenda ; `None` s'il n'est pas demandé.
    pub(super) fn calendar_data(&self) -> Option<&CalendarData> {
        let (Self::All(named) | Self::Named(named)) = self else {
            return None;
        };
        named.iter().find_map(|requested| match &requested.detail {
            Some(PropertyDetail::Calendar(data)) => Some(data),
            _ => None,
        })
    }

    /// Partie demandée du texte d'une fiche ; `None` s'il n'est pas demandé.
    pub(super) fn card_data(&self) -> Option<&CardData> {
        let (Self::All(named) | Self::Named(named)) = self else {
            return None;
        };
        named.iter().find_map(|requested| match &requested.detail {
            Some(PropertyDetail::Address(data)) => Some(data),
            _ => None,
        })
    }

    /// Une ressource qui range cette propriété doit la rendre. `in_all` : `allprop` la comprend.
    pub fn wants(&self, name: &XmlName, in_all: bool) -> bool {
        let (named, whole) = match self {
            Self::Names => return true,
            Self::All(include) => (include, in_all),
            Self::Named(named) => (named, false),
        };
        whole || named.iter().any(|requested| requested.name == *name)
    }

    /// Lit `start` s'il fait partie d'une demande de propriétés, et le range ; sinon le passe.
    pub(super) fn read(
        body: &mut Body<'_>,
        start: &XmlStart,
        slot: &mut Option<Self>,
    ) -> Result<()> {
        let query = if start.name.is(&XmlNamespace::Dav, "prop") {
            Self::Named(body.requested()?)
        } else if start.name.is(&XmlNamespace::Dav, "allprop") {
            body.skip()?;
            Self::All(Vec::new())
        } else if start.name.is(&XmlNamespace::Dav, "propname") {
            body.skip()?;
            Self::Names
        } else {
            return body.skip();
        };
        body.once(slot, query)
    }
}

/// Lit le corps d'un `PROPFIND`. Vide : `allprop` (RFC 4918 §9.1).
pub fn parse_propfind(body: &[u8], limits: &DavLimits) -> Result<PropertyQuery> {
    if body.is_empty() {
        return Ok(PropertyQuery::All(Vec::new()));
    }
    let (mut body, root) = Body::open(body, limits)?;
    if !root.name.is(&XmlNamespace::Dav, "propfind") {
        return Err(body.refused());
    }
    let (mut query, mut include) = (None, None);
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "include") {
            let requested = body.requested()?;
            body.once(&mut include, requested)?;
        } else {
            PropertyQuery::read(&mut body, &start, &mut query)?;
        }
    }
    let query = match (query, include) {
        (Some(PropertyQuery::All(_)), Some(include)) => PropertyQuery::All(include),
        (Some(query), None) => query,
        _ => return Err(body.refused()),
    };
    body.close()?;
    Ok(query)
}

/// Modification demandée par un `PROPPATCH`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyChange {
    /// `set` : donner cette valeur.
    Set(XmlValue),
    /// `remove` : retirer cette propriété.
    Remove(XmlName),
}

/// Lit le corps d'un `PROPPATCH` : modifications dans l'ordre du document, à appliquer toutes ou
/// aucune (RFC 4918 §9.2).
pub fn parse_proppatch(body: &[u8], limits: &DavLimits) -> Result<Vec<PropertyChange>> {
    let (mut body, root) = Body::open(body, limits)?;
    if !root.name.is(&XmlNamespace::Dav, "propertyupdate") {
        return Err(body.refused());
    }
    let mut changes = Vec::new();
    let mut found = false;
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "set") {
            changes.extend(set_values(&mut body)?.into_iter().map(PropertyChange::Set));
        } else if start.name.is(&XmlNamespace::Dav, "remove") {
            let removed = property_names(&mut body)?;
            changes.extend(removed.into_iter().map(PropertyChange::Remove));
        } else {
            body.skip()?;
            continue;
        }
        found = true;
    }
    if !found {
        return Err(body.refused());
    }
    body.close()?;
    Ok(changes)
}

/// Lit le corps d'un `MKCOL` étendu (RFC 5689) : propriétés de la nouvelle collection. Vide :
/// aucune.
pub fn parse_mkcol(body: &[u8], limits: &DavLimits) -> Result<Vec<XmlValue>> {
    created(body, limits, &XmlNamespace::Dav, "mkcol")
}

/// Lit le corps d'un `MKCALENDAR` (RFC 4791 §5.3.1) : propriétés du nouvel agenda. Vide : aucune.
pub fn parse_mkcalendar(body: &[u8], limits: &DavLimits) -> Result<Vec<XmlValue>> {
    created(body, limits, &XmlNamespace::CalDav, "mkcalendar")
}

fn created(
    body: &[u8],
    limits: &DavLimits,
    namespace: &XmlNamespace,
    name: &str,
) -> Result<Vec<XmlValue>> {
    if body.is_empty() {
        return Ok(Vec::new());
    }
    let (mut body, root) = Body::open(body, limits)?;
    if !root.name.is(namespace, name) {
        return Err(body.refused());
    }
    let mut properties = Vec::new();
    let mut found = false;
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "set") {
            properties.append(&mut set_values(&mut body)?);
            found = true;
        } else {
            body.skip()?;
        }
    }
    if !found {
        return Err(body.refused());
    }
    body.close()?;
    Ok(properties)
}

/// `<set><prop>…</prop></set>`, `set` étant ouvert.
fn set_values(body: &mut Body<'_>) -> Result<Vec<XmlValue>> {
    let mut found = None;
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "prop") {
            let values = body.values()?;
            body.once(&mut found, values)?;
        } else {
            body.skip()?;
        }
    }
    body.required(found)
}

/// Noms du seul `prop` de l'élément ouvert.
fn property_names(body: &mut Body<'_>) -> Result<Vec<XmlName>> {
    let mut found = None;
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "prop") {
            let names = body.requested()?.into_iter().map(|property| property.name);
            let names = names.collect();
            body.once(&mut found, names)?;
        } else {
            body.skip()?;
        }
    }
    body.required(found)
}
