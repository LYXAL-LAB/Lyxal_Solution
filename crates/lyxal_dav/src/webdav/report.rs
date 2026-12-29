// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/dav-proto/src/requests/report.rs. Réécrit pour
// Lyxal d'après les RFC 3253 §3.8, 3744 §9, 6578 §3 et §6, 4791 §9.10 et 6352 §8.7.

//! Corps de `REPORT`.

use super::{
    addressbook::AddressbookQuery,
    calendar::{closed_period, CalendarQuery},
    error::{DavHeader, DavLimit, DavRequestError},
    grammar::{Body, DavLimits, RequestedProperty},
    headers::Depth,
    request::PropertyQuery,
};
use crate::xml::{XmlName, XmlNamespace, XmlStart};
use jiff::Timestamp;
use std::{borrow::Cow, fmt};

type Result<T> = std::result::Result<T, DavRequestError>;

/// Rapport demandé.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Report {
    /// `sync-collection` (RFC 6578).
    SyncCollection(SyncCollection),
    /// `calendar-query` (RFC 4791 §7.8).
    CalendarQuery(CalendarQuery),
    /// `calendar-multiget` (RFC 4791 §7.9).
    CalendarMultiget(Multiget),
    /// `free-busy-query` (RFC 4791 §7.10) : début et fin.
    FreeBusy(Timestamp, Timestamp),
    /// `addressbook-query` (RFC 6352 §8.6).
    AddressbookQuery(AddressbookQuery),
    /// `addressbook-multiget` (RFC 6352 §8.7).
    AddressbookMultiget(Multiget),
    /// `expand-property` (RFC 3253 §3.8).
    ExpandProperty(Vec<ExpandedProperty>),
    /// `acl-principal-prop-set` (RFC 3744 §9.2).
    AclPrincipals(Vec<RequestedProperty>),
    /// `principal-match` (RFC 3744 §9.3).
    PrincipalMatch(PrincipalMatch),
    /// `principal-property-search` (RFC 3744 §9.4).
    PrincipalSearch(PrincipalSearch),
    /// `principal-search-property-set` (RFC 3744 §9.5) : propriétés que l'on peut chercher.
    PrincipalSearchProperties,
    /// Autre rapport : `403` et `supported-report`.
    Unknown,
}

/// Changements d'une collection depuis un jeton.
#[derive(Clone, PartialEq, Eq)]
pub struct SyncCollection {
    /// Jeton rendu par la réponse précédente ; `None` : première synchronisation.
    pub token: Option<String>,
    /// Résultats au plus.
    pub limit: Option<u32>,
    /// Propriétés à rendre pour chaque membre changé.
    pub properties: Vec<RequestedProperty>,
    level: Option<SyncLevel>,
}

impl fmt::Debug for SyncCollection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SyncCollection")
            .field("token", &self.token.as_ref().map(String::len))
            .field("limit", &self.limit)
            .field("properties", &self.properties.len())
            .field("level", &self.level)
            .finish()
    }
}

/// `sync-level`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncLevel {
    /// `1` : membres directs.
    One,
    /// `infinite` : toute la hiérarchie.
    Infinite,
}

impl SyncCollection {
    /// Portée demandée. `sync-level` fait foi : Thunderbird l'écrit avec `Depth: 1`, que la RFC 6578
    /// §3.2 voudrait à `0`. Un vieux logiciel, qui ne l'écrit pas, met la portée dans `Depth`
    /// (annexe A).
    pub fn level(&self, depth: Option<Depth>) -> Result<SyncLevel> {
        match (self.level, depth) {
            (Some(level), _) => Ok(level),
            (None, Some(Depth::One)) => Ok(SyncLevel::One),
            (None, Some(Depth::Infinity)) => Ok(SyncLevel::Infinite),
            _ => Err(DavRequestError::Header(DavHeader::Depth)),
        }
    }
}

/// Lecture groupée.
#[derive(Clone, PartialEq, Eq)]
pub struct Multiget {
    /// Propriétés à rendre ; `allprop` si la requête n'en dit rien.
    pub properties: PropertyQuery,
    /// Adresses telles qu'écrites, dans l'ordre : chacune a sa réponse, `404` si elle est illisible
    /// ou absente ([`super::ResourcePath::resolve`]).
    pub addresses: Vec<String>,
}

impl fmt::Debug for Multiget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Multiget")
            .field("properties", &self.properties)
            .field("addresses", &self.addresses.len())
            .finish()
    }
}

/// Propriété à rendre, et ce qu'il faut rendre des ressources que nomment ses `href`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandedProperty {
    /// Nom.
    pub name: XmlName,
    /// Propriétés de chaque ressource nommée ; vide : ses `href` restent tels quels.
    pub nested: Vec<ExpandedProperty>,
}

/// Membres de la collection qui désignent la personne connectée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrincipalMatch {
    /// Propriété qui doit la nommer ; `None` : le membre est lui-même cette personne, ou un de ses
    /// groupes (`self`).
    pub property: Option<XmlName>,
    /// Propriétés à rendre.
    pub properties: Vec<RequestedProperty>,
}

/// Recherche de personnes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrincipalSearch {
    /// Critères, un au moins.
    pub criteria: Vec<PropertySearch>,
    /// Un seul critère vrai suffit (`test="anyof"`, extension de Calendar Server) ; sinon tous.
    pub any: bool,
    /// Propriétés à rendre.
    pub properties: Vec<RequestedProperty>,
    /// Chercher dans les collections que nomme `principal-collection-set`, et non dans celle de la
    /// requête.
    pub everywhere: bool,
}

/// Critère : ce texte, sans casse, dans chacune de ces propriétés.
#[derive(Clone, PartialEq, Eq)]
pub struct PropertySearch {
    /// Propriétés.
    pub properties: Vec<XmlName>,
    /// Texte cherché.
    pub text: String,
}

impl fmt::Debug for PropertySearch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}, {} octets", self.properties, self.text.len())
    }
}

/// Lit le corps d'un `REPORT`.
pub fn parse_report(body: &[u8], limits: &DavLimits) -> Result<Report> {
    let (mut body, root) = Body::open(body, limits)?;
    let report = match (root.name.namespace(), root.name.local()) {
        (XmlNamespace::Dav, "sync-collection") => Report::SyncCollection(sync(&mut body)?),
        (XmlNamespace::CalDav, "calendar-query") => {
            Report::CalendarQuery(CalendarQuery::read(&mut body)?)
        }
        (XmlNamespace::CalDav, "calendar-multiget") => {
            Report::CalendarMultiget(multiget(&mut body)?)
        }
        (XmlNamespace::CalDav, "free-busy-query") => {
            let mut period = None;
            while let Some(start) = body.child()? {
                if start.name.is(&XmlNamespace::CalDav, "time-range") {
                    let read = closed_period(&body.value(start)?)?;
                    body.once(&mut period, read)?;
                } else {
                    body.skip()?;
                }
            }
            let (start, end) = body.required(period)?;
            Report::FreeBusy(start, end)
        }
        (XmlNamespace::CardDav, "addressbook-query") => {
            Report::AddressbookQuery(AddressbookQuery::read(&mut body)?)
        }
        (XmlNamespace::CardDav, "addressbook-multiget") => {
            Report::AddressbookMultiget(multiget(&mut body)?)
        }
        (XmlNamespace::Dav, "expand-property") => Report::ExpandProperty(expand(&mut body)?),
        (XmlNamespace::Dav, "acl-principal-prop-set") => {
            let mut properties = None;
            while let Some(start) = body.child()? {
                requested(&mut body, &start, &mut properties)?;
            }
            Report::AclPrincipals(body.required(properties)?)
        }
        (XmlNamespace::Dav, "principal-match") => {
            Report::PrincipalMatch(principal_match(&mut body)?)
        }
        (XmlNamespace::Dav, "principal-property-search") => {
            let any = match root.attribute(&XmlNamespace::None, "test") {
                None | Some("allof") => false,
                Some("anyof") => true,
                Some(_) => return Err(body.refused()),
            };
            Report::PrincipalSearch(principal_search(&mut body, any)?)
        }
        (XmlNamespace::Dav, "principal-search-property-set") => {
            body.skip()?;
            Report::PrincipalSearchProperties
        }
        _ => {
            body.skip()?;
            Report::Unknown
        }
    };
    body.close()?;
    Ok(report)
}

/// Range le `prop` de la requête ; passe tout autre élément.
fn requested(
    body: &mut Body<'_>,
    start: &XmlStart,
    slot: &mut Option<Vec<RequestedProperty>>,
) -> Result<()> {
    if !start.name.is(&XmlNamespace::Dav, "prop") {
        return body.skip();
    }
    let properties = body.requested()?;
    body.once(slot, properties)
}

fn sync(body: &mut Body<'_>) -> Result<SyncCollection> {
    let (mut token, mut level, mut limit, mut properties) = (None, None, None, None);
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "sync-token") {
            let text = body.text()?;
            body.once(&mut token, text)?;
        } else if start.name.is(&XmlNamespace::Dav, "sync-level") {
            let value = match body.text()?.as_str() {
                "1" => SyncLevel::One,
                // `infinity` : la valeur de `Depth`, lue par sabre/dav et par RustiCal.
                "infinite" | "infinity" => SyncLevel::Infinite,
                _ => return Err(body.refused()),
            };
            body.once(&mut level, value)?;
        } else if start.name.is(&XmlNamespace::Dav, "limit") {
            let results = result_limit(body, &XmlNamespace::Dav)?;
            body.once(&mut limit, results)?;
        } else {
            requested(body, &start, &mut properties)?;
        }
    }
    Ok(SyncCollection {
        token: Some(body.required(token)?).filter(|token| !token.is_empty()),
        limit,
        properties: body.required(properties)?,
        level,
    })
}

/// `<limit><nresults>…</nresults></limit>`, `limit` étant ouvert (RFC 5323 §5.17).
pub(super) fn result_limit(body: &mut Body<'_>, namespace: &XmlNamespace) -> Result<u32> {
    let mut found = None;
    while let Some(start) = body.child()? {
        if start.name.is(namespace, "nresults") {
            let text = body.text()?;
            if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(body.refused());
            }
            // Au-delà d'un `u32` : autant que le serveur en rend.
            body.once(&mut found, text.parse().unwrap_or(u32::MAX))?;
        } else {
            body.skip()?;
        }
    }
    let found = found.filter(|limit| *limit > 0);
    body.required(found)
}

fn multiget(body: &mut Body<'_>) -> Result<Multiget> {
    let mut properties = None;
    let mut addresses = Vec::new();
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "href") {
            if addresses.len() >= body.limits.max_addresses {
                return Err(DavRequestError::TooLarge(DavLimit::Addresses));
            }
            addresses.push(body.text()?);
        } else {
            PropertyQuery::read(body, &start, &mut properties)?;
        }
    }
    if addresses.is_empty() {
        return Err(body.refused());
    }
    Ok(Multiget {
        properties: properties.unwrap_or(PropertyQuery::All(Vec::new())),
        addresses,
    })
}

/// Lit les `property` de l'élément ouvert, imbriquées comprises.
fn expand(body: &mut Body<'_>) -> Result<Vec<ExpandedProperty>> {
    // Une liste par niveau ouvert, la dernière en cours ; à la fin d'un niveau, elle passe à la
    // propriété qui la contient.
    let mut levels: Vec<Vec<ExpandedProperty>> = vec![Vec::new()];
    loop {
        match body.child()? {
            Some(start) if start.name.is(&XmlNamespace::Dav, "property") => {
                if levels.len() > body.limits.max_expansion_depth {
                    return Err(DavRequestError::TooLarge(DavLimit::Expansion));
                }
                let attribute = |name| start.attribute(&XmlNamespace::None, name);
                let local = body.required(attribute("name"))?;
                let namespace = attribute("namespace").unwrap_or("DAV:");
                let name = XmlName::new(
                    XmlNamespace::from_uri(namespace),
                    Cow::Owned(local.to_string()),
                );
                body.count_property(&name)?;
                let property = ExpandedProperty {
                    name: body.required(Some(name).filter(XmlName::is_valid))?,
                    nested: Vec::new(),
                };
                if let Some(level) = levels.last_mut() {
                    level.push(property);
                }
                levels.push(Vec::new());
            }
            Some(_) => body.skip()?,
            None => {
                let nested = levels.pop().unwrap_or_default();
                let Some(parent) = levels.last_mut() else {
                    return Ok(nested);
                };
                if let Some(property) = parent.last_mut() {
                    property.nested = nested;
                }
            }
        }
    }
}

fn principal_match(body: &mut Body<'_>) -> Result<PrincipalMatch> {
    let (mut target, mut properties) = (None, None);
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "self") {
            body.skip()?;
            body.once(&mut target, None)?;
        } else if start.name.is(&XmlNamespace::Dav, "principal-property") {
            let mut named = body.requested()?.into_iter();
            let property = body.required(named.next())?;
            if named.next().is_some() {
                return Err(body.refused());
            }
            body.once(&mut target, Some(property.name))?;
        } else {
            requested(body, &start, &mut properties)?;
        }
    }
    Ok(PrincipalMatch {
        property: body.required(target)?,
        properties: properties.unwrap_or_default(),
    })
}

fn principal_search(body: &mut Body<'_>, any: bool) -> Result<PrincipalSearch> {
    let mut criteria = Vec::new();
    let mut properties = None;
    let mut everywhere = false;
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "property-search") {
            criteria.push(property_search(body)?);
        } else if start
            .name
            .is(&XmlNamespace::Dav, "apply-to-principal-collection-set")
        {
            body.skip()?;
            everywhere = true;
        } else {
            requested(body, &start, &mut properties)?;
        }
    }
    if criteria.is_empty() {
        return Err(body.refused());
    }
    Ok(PrincipalSearch {
        criteria,
        any,
        properties: properties.unwrap_or_default(),
        everywhere,
    })
}

fn property_search(body: &mut Body<'_>) -> Result<PropertySearch> {
    let (mut properties, mut text) = (None, None);
    while let Some(start) = body.child()? {
        if start.name.is(&XmlNamespace::Dav, "match") {
            let value = body.text()?;
            body.once(&mut text, value)?;
        } else if start.name.is(&XmlNamespace::Dav, "prop") {
            let names = body.requested()?.into_iter().map(|property| property.name);
            let names = names.collect::<Vec<_>>();
            body.once(&mut properties, names)?;
        } else {
            body.skip()?;
        }
    }
    let properties = properties.filter(|names| !names.is_empty());
    Ok(PropertySearch {
        properties: body.required(properties)?,
        text: body.required(text)?,
    })
}
