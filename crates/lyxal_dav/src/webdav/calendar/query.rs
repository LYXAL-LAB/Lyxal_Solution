// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/dav-proto/src/{parser/property.rs,
// requests/report.rs}. Réécrit pour Lyxal d'après la RFC 4791 §9.6 et §9.7.

//! `calendar-query` et `calendar-data`, lus.

use crate::{
    civil,
    ical::{ComponentKind, Value, ValueType},
    recur::Window,
    tz::{calendar_zone, Zone},
    webdav::{error::DavRequestError, grammar::Body, request::PropertyQuery, DavCondition},
    xml::{XmlNamespace, XmlNode, XmlStart, XmlValue},
};
use jiff::{SignedDuration, Timestamp};
use std::fmt;

type Result<T> = std::result::Result<T, DavRequestError>;

/// Période d'une expansion au plus.
pub(super) const MAX_EXPANSION: SignedDuration = SignedDuration::from_hours(366 * 24);
/// Éléments d'un filtre au plus.
const MAX_RULES: usize = 256;

/// Recherche dans un agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarQuery {
    /// Propriétés à rendre ; `allprop` si la requête n'en dit rien.
    pub properties: PropertyQuery,
    /// Objets cherchés.
    pub filter: CalendarFilter,
    /// Fuseau des heures flottantes ; `None` : celui de l'agenda.
    pub zone: Option<Zone>,
}

/// Filtre d'une recherche. Il porte sur `VCALENDAR`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarFilter(pub(super) ComponentFilter);

/// Ce qu'un magasin peut écarter sans lire un texte.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CalendarScope {
    /// Sorte des objets (`VEVENT`, `VTODO`, `VJOURNAL`) : le magasin n'en rend pas d'autre. `None` :
    /// toutes.
    pub component: Option<String>,
    /// Période : le magasin écarte les objets dont aucune occurrence ne peut la toucher.
    pub period: Option<TimeRange>,
}

/// Période, ouverte d'un côté au plus ; fin exclue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeRange {
    /// Début.
    pub start: Option<Timestamp>,
    /// Fin.
    pub end: Option<Timestamp>,
}

impl TimeRange {
    pub(super) fn window(&self) -> Window {
        Window {
            start: self.start,
            end: self.end.unwrap_or(Timestamp::MAX),
        }
    }
}

/// Composant cherché. `rule` à `None` : il doit manquer (`is-not-defined`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ComponentFilter {
    pub(super) name: String,
    pub(super) rule: Option<ComponentRule>,
}

/// Tout doit être vrai d'un même composant.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct ComponentRule {
    pub(super) period: Option<TimeRange>,
    pub(super) properties: Vec<PropertyFilter>,
    pub(super) components: Vec<ComponentFilter>,
}

/// Propriété cherchée. `rule` à `None` : elle doit manquer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PropertyFilter {
    pub(super) name: String,
    pub(super) rule: Option<PropertyRule>,
}

/// Tout doit être vrai d'une même propriété.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct PropertyRule {
    pub(super) period: Option<TimeRange>,
    pub(super) text: Option<TextMatch>,
    pub(super) params: Vec<ParamFilter>,
}

/// Paramètre cherché.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ParamFilter {
    pub(super) name: String,
    pub(super) rule: ParamRule,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ParamRule {
    Absent,
    Present,
    Text(TextMatch),
}

/// Texte contenu.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct TextMatch {
    /// En minuscules ASCII, sauf si `exact`.
    pub(super) text: String,
    /// `i;octet` ; sinon `i;ascii-casemap`.
    pub(super) exact: bool,
    pub(super) negate: bool,
}

impl fmt::Debug for TextMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (exact, negate) = (self.exact, self.negate);
        write!(f, "{} octets, {exact}, {negate}", self.text.len())
    }
}

/// Partie du texte à rendre (`calendar-data`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CalendarData {
    /// `None` : tout.
    pub(super) selection: Option<Selection>,
    pub(super) recurrence: Recurrence,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Recurrence {
    #[default]
    Whole,
    /// Occurrences de la période, une par une.
    Expand(Window),
    /// Série, et les seules exceptions qui touchent la période.
    Limit(Window),
}

/// Partie d'un composant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Selection {
    pub(super) name: String,
    /// `None` : toutes. Vrai : le nom sans la valeur.
    pub(super) properties: Option<Vec<(String, bool)>>,
    /// `None` : tous.
    pub(super) components: Option<Vec<Selection>>,
}

impl CalendarQuery {
    /// Lit la requête, sa racine étant ouverte.
    pub(in crate::webdav) fn read(body: &mut Body<'_>) -> Result<Self> {
        let (mut properties, mut filter, mut zone) = (None, None, None);
        while let Some(start) = body.child()? {
            if start.name.is(&XmlNamespace::CalDav, "filter") {
                let value = body.value(start)?;
                body.once(&mut filter, CalendarFilter::read(&value)?)?;
            } else if start.name.is(&XmlNamespace::CalDav, "timezone") {
                let found = calendar_zone(&body.text()?);
                let found = found.ok_or(DavCondition::ValidCalendarData)?;
                body.once(&mut zone, found)?;
            } else {
                PropertyQuery::read(body, &start, &mut properties)?;
            }
        }
        Ok(Self {
            properties: properties.unwrap_or(PropertyQuery::All(Vec::new())),
            filter: body.required(filter)?,
            zone,
        })
    }
}

impl CalendarFilter {
    fn read(value: &XmlValue) -> Result<Self> {
        let mut rules = 0;
        let mut children = elements(value);
        let (Some(child), None) = (children.next(), children.next()) else {
            return Err(DavCondition::ValidFilter.into());
        };
        let filter = component_filter(child, &mut rules)?;
        if !filter.name.eq_ignore_ascii_case("VCALENDAR") || filter.rule.is_none() {
            return Err(DavCondition::ValidFilter.into());
        }
        Ok(Self(filter))
    }

    /// Composant cherché dans `VCALENDAR` : un objet n'en a que d'une sorte, le premier suffit.
    fn object(&self) -> Option<(&ComponentFilter, &ComponentRule)> {
        let rule = self.0.rule.as_ref()?;
        let mut all = rule.components.iter();
        all.find_map(|one| {
            let rule = one.rule.as_ref()?;
            is_object(&one.name).then_some((one, rule))
        })
    }

    /// Ce qu'un magasin peut écarter.
    pub fn scope(&self) -> CalendarScope {
        let object = self.object();
        CalendarScope {
            component: object.map(|(one, _)| one.name.to_ascii_uppercase()),
            period: object.and_then(|(_, rule)| rule.period),
        }
    }

    /// La sorte de l'objet ne suffit pas : son texte est à lire.
    pub(in crate::webdav) fn needs_text(&self) -> bool {
        let bare = |rule: &ComponentRule| rule.period.is_none() && rule.properties.is_empty();
        let Some(rule) = &self.0.rule else {
            return true;
        };
        let object = match rule.components.as_slice() {
            [] => true,
            [_] => self
                .object()
                .is_some_and(|(_, rule)| bare(rule) && rule.components.is_empty()),
            _ => false,
        };
        !(bare(rule) && object)
    }
}

fn is_object(name: &str) -> bool {
    matches!(
        ComponentKind::parse(name),
        ComponentKind::VEvent | ComponentKind::VTodo | ComponentKind::VJournal
    )
}

fn elements(value: &XmlValue) -> impl Iterator<Item = &XmlValue> {
    value.children.iter().filter_map(|child| match child {
        XmlNode::Element(child) => Some(child),
        XmlNode::Text(_) => None,
    })
}

/// Nom local d'un élément de CalDAV ; un autre n'est pas compris, donc pas ignoré.
fn local(value: &XmlValue) -> Result<&str> {
    match value.start.name.namespace() {
        XmlNamespace::CalDav => Ok(value.start.name.local()),
        _ => Err(DavCondition::SupportedFilter.into()),
    }
}

fn attribute<'v>(start: &'v XmlStart, name: &str) -> Option<&'v str> {
    start.attribute(&XmlNamespace::None, name)
}

/// Attribut `name`, et un élément de plus au compte.
fn named(value: &XmlValue, rules: &mut usize) -> Result<String> {
    *rules += 1;
    if *rules > MAX_RULES {
        return Err(DavCondition::SupportedFilter.into());
    }
    let name = attribute(&value.start, "name").filter(|name| !name.is_empty());
    Ok(name.ok_or(DavCondition::ValidFilter)?.to_string())
}

/// Règle lue, `None` pour `is-not-defined`, qui n'admet rien d'autre.
fn defined<T: Default + PartialEq>(rule: T, absent: bool) -> Result<Option<T>> {
    match absent {
        false => Ok(Some(rule)),
        true if rule == T::default() => Ok(None),
        true => Err(DavCondition::ValidFilter.into()),
    }
}

fn set<T>(slot: &mut Option<T>, value: T) -> Result<()> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(DavCondition::ValidFilter.into()),
    }
}

fn component_filter(value: &XmlValue, rules: &mut usize) -> Result<ComponentFilter> {
    if local(value)? != "comp-filter" {
        return Err(DavCondition::ValidFilter.into());
    }
    let name = named(value, rules)?;
    let mut rule = ComponentRule::default();
    let mut absent = false;
    for child in elements(value) {
        match local(child)? {
            "is-not-defined" => absent = true,
            "time-range" => {
                // Les autres n'ont pas de période (RFC 4791 §9.9)
                if !is_object(&name) && ComponentKind::parse(&name) != ComponentKind::VAlarm {
                    return Err(DavCondition::SupportedFilter.into());
                }
                set(&mut rule.period, time_range(child)?)?;
            }
            "prop-filter" => rule.properties.push(property_filter(child, rules)?),
            "comp-filter" => rule.components.push(component_filter(child, rules)?),
            _ => return Err(DavCondition::SupportedFilter.into()),
        }
    }
    let rule = defined(rule, absent)?;
    Ok(ComponentFilter { name, rule })
}

fn property_filter(value: &XmlValue, rules: &mut usize) -> Result<PropertyFilter> {
    let name = named(value, rules)?;
    let mut rule = PropertyRule::default();
    let mut absent = false;
    for child in elements(value) {
        match local(child)? {
            "is-not-defined" => absent = true,
            "time-range" => set(&mut rule.period, time_range(child)?)?,
            "text-match" => set(&mut rule.text, text_match(child)?)?,
            "param-filter" => {
                let name = named(child, rules)?;
                let mut found = None;
                for child in elements(child) {
                    let rule = match local(child)? {
                        "is-not-defined" => ParamRule::Absent,
                        "text-match" => ParamRule::Text(text_match(child)?),
                        _ => return Err(DavCondition::SupportedFilter.into()),
                    };
                    set(&mut found, rule)?;
                }
                let found = found.unwrap_or(ParamRule::Present);
                rule.params.push(ParamFilter { name, rule: found });
            }
            _ => return Err(DavCondition::SupportedFilter.into()),
        }
    }
    let rule = defined(rule, absent)?;
    Ok(PropertyFilter { name, rule })
}

fn text_match(value: &XmlValue) -> Result<TextMatch> {
    let exact = match attribute(&value.start, "collation") {
        None | Some("i;ascii-casemap" | "default") => false,
        Some("i;octet") => true,
        Some(_) => return Err(DavCondition::SupportedCollation.into()),
    };
    let negate = match attribute(&value.start, "negate-condition") {
        None | Some("no") => false,
        Some("yes") => true,
        Some(_) => return Err(DavCondition::ValidFilter.into()),
    };
    let mut text = value.text().into_owned();
    if !exact {
        text.make_ascii_lowercase();
    }
    Ok(TextMatch {
        text,
        exact,
        negate,
    })
}

fn instant(value: &XmlValue, name: &str) -> Result<Option<Timestamp>> {
    let Some(text) = attribute(&value.start, name) else {
        return Ok(None);
    };
    match Value::read(ValueType::DateTime, text) {
        (Value::DateTime(at), None) if at.utc => {
            Ok(Some(civil::timestamp(civil::seconds(at.local))))
        }
        _ => Err(DavCondition::ValidFilter.into()),
    }
}

fn time_range(value: &XmlValue) -> Result<TimeRange> {
    let (start, end) = (instant(value, "start")?, instant(value, "end")?);
    let ordered = match (start, end) {
        (Some(start), Some(end)) => start < end,
        (None, None) => false,
        _ => true,
    };
    if !ordered {
        return Err(DavCondition::ValidFilter.into());
    }
    Ok(TimeRange { start, end })
}

impl CalendarData {
    /// Lit l'élément `calendar-data` d'une demande.
    pub(in crate::webdav) fn read(value: &XmlValue) -> Result<Self> {
        let kind = attribute(&value.start, "content-type").unwrap_or("text/calendar");
        let version = attribute(&value.start, "version").unwrap_or("2.0");
        if !kind.eq_ignore_ascii_case("text/calendar") || version != "2.0" {
            return Err(DavCondition::SupportedCalendarData.into());
        }
        let mut data = Self::default();
        for child in elements(value) {
            if *child.start.name.namespace() != XmlNamespace::CalDav {
                continue;
            }
            match child.start.name.local() {
                "comp" => data.selection = Some(selection(child)),
                "expand" => data.recurrence = Recurrence::Expand(closed(child)?),
                "limit-recurrence-set" => data.recurrence = Recurrence::Limit(closed(child)?),
                // `limit-freebusy-set` : aucun objet n'est un `VFREEBUSY`
                _ => {}
            }
        }
        let named = |one: &Selection| one.name.eq_ignore_ascii_case("VCALENDAR");
        if !data.selection.as_ref().is_none_or(named) {
            return Err(DavCondition::ValidFilter.into());
        }
        if let Recurrence::Expand(Window {
            start: Some(start),
            end,
        }) = data.recurrence
        {
            if end.duration_since(start) > MAX_EXPANSION {
                return Err(DavCondition::MatchesWithinLimits.into());
            }
        }
        Ok(data)
    }

    /// Le texte rangé, tel quel.
    pub(in crate::webdav) fn is_whole(&self) -> bool {
        *self == Self::default()
    }
}

/// Période fermée d'une `free-busy-query`, d'un an au plus.
pub(in crate::webdav) fn closed_period(value: &XmlValue) -> Result<(Timestamp, Timestamp)> {
    match closed(value)? {
        Window {
            start: Some(start),
            end,
        } if end.duration_since(start) <= MAX_EXPANSION => Ok((start, end)),
        _ => Err(DavCondition::MatchesWithinLimits.into()),
    }
}

/// Période fermée des deux côtés.
fn closed(value: &XmlValue) -> Result<Window> {
    match time_range(value)? {
        TimeRange {
            start: start @ Some(_),
            end: Some(end),
        } => Ok(Window { start, end }),
        _ => Err(DavCondition::ValidFilter.into()),
    }
}

/// Un composant nommé seul est rendu entier (exemple de la RFC 4791 §7.8.1). Sinon, ses propriétés
/// et ses composants sont ceux qui sont nommés ; sans aucune propriété nommée, toutes.
fn selection(value: &XmlValue) -> Selection {
    let name = |value: &XmlValue| {
        let name = attribute(&value.start, "name");
        name.unwrap_or_default().to_string()
    };
    let (mut properties, mut components) = (Vec::new(), Vec::new());
    let (mut all_properties, mut all_components) = (false, elements(value).next().is_none());
    for child in elements(value) {
        match child.start.name.local() {
            "allprop" => all_properties = true,
            "allcomp" => all_components = true,
            "prop" => {
                let bare = attribute(&child.start, "novalue") == Some("yes");
                properties.push((name(child), bare));
            }
            "comp" => components.push(selection(child)),
            _ => {}
        }
    }
    Selection {
        name: name(value),
        properties: (!all_properties && !properties.is_empty()).then_some(properties),
        components: (!all_components).then_some(components),
    }
}
