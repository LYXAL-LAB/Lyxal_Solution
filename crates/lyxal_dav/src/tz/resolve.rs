// SPDX-License-Identifier: AGPL-3.0-only
//
// Ordre de recherche écrit pour Lyxal ; formes de noms relevées dans Stalwart 1.1.1 (commit
// 3adead9), crates/calcard/src/common/timezone.rs.

//! Recherche du fuseau que nomme un `TZID`.

use super::{custom, names, CustomZone, Zone};
use crate::{
    ical::{parse_calendar, Calendar, Component, ComponentId, ComponentKind, Property, Value},
    Budget, DiagnosticKind, Limits,
};
use jiff::tz::Offset;
use std::{collections::HashMap, fmt};

/// Fuseaux d'un agenda : ses `VTIMEZONE`, et le fuseau de l'agenda pour ce qui n'en a pas.
pub struct ZoneResolver<'c> {
    calendar: &'c Calendar,
    by_name: HashMap<&'c str, ComponentId>,
    default: Zone,
}

/// N'écrit pas les noms : un fichier y met ce qu'il veut.
impl fmt::Debug for ZoneResolver<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ZoneResolver")
            .field("definitions", &self.by_name.len())
            .finish_non_exhaustive()
    }
}

/// Fuseau trouvé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneMatch {
    /// Fuseau.
    pub zone: Zone,
    /// D'où il vient.
    pub origin: ZoneOrigin,
    /// Anomalies relevées.
    pub diagnostics: Vec<DiagnosticKind>,
}

/// Provenance d'un fuseau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZoneOrigin {
    /// Nom de la base IANA.
    Iana,
    /// Nom IANA donné par un préfixe ou par le `VTIMEZONE`.
    Alias,
    /// Nom ou numéro de Windows.
    Windows,
    /// `VTIMEZONE` du fichier.
    File,
    /// Décalage écrit dans le nom (`UTC-04:00`).
    Offset,
    /// Fuseau par défaut de l'agenda : le nom est inconnu.
    Default,
}

/// Fuseau du premier `VTIMEZONE` de ce texte : celui qu'un logiciel donne à un agenda ou à une
/// recherche. `None` si le texte est illisible ou n'en définit aucun qui se comprenne.
pub fn calendar_zone(text: &str) -> Option<Zone> {
    let calendar = parse_calendar(text.trim().as_bytes(), &Limits::default()).ok()?;
    let calendar = calendar.value;
    let mut all = calendar.top_level();
    let name = all.find_map(|(_, component)| component.text(&Property::Tzid))?;
    let zones = ZoneResolver::for_calendar(&calendar, &Zone::Floating);
    let found = zones.resolve(name, &mut Budget::default());
    (found.origin != ZoneOrigin::Default).then_some(found.zone)
}

impl<'c> ZoneResolver<'c> {
    /// Fuseaux de `calendar`. `default` est le fuseau de l'agenda : il sert aux dates sans heure,
    /// aux heures flottantes et aux noms inconnus.
    pub fn for_calendar(calendar: &'c Calendar, default: &Zone) -> Self {
        let mut by_name = HashMap::new();
        for (id, component) in calendar.top_level() {
            if *component.kind() == ComponentKind::VTimeZone {
                if let Some(name) = component.text(&Property::Tzid) {
                    by_name.entry(name.trim_end()).or_insert(id);
                }
            }
        }
        Self {
            calendar,
            by_name,
            default: default.clone(),
        }
    }

    /// Fuseau par défaut.
    pub fn default_zone(&self) -> &Zone {
        &self.default
    }

    /// Fuseau nommé `tzid` : nom IANA, puis nom IANA dérivé, puis nom de Windows, puis
    /// `VTIMEZONE` du fichier (calculé sur `budget`), puis numéro d'Exchange, puis décalage écrit
    /// dans le nom, sinon fuseau par défaut.
    pub fn resolve(&self, tzid: &str, budget: &mut Budget) -> ZoneMatch {
        let name = tzid.trim_end();
        let mut diagnostics = Vec::new();
        if name.len() != tzid.len() {
            diagnostics.push(DiagnosticKind::TrailingSpaceInTzid);
        }
        let id = self.by_name.get(name).copied();
        let component = id.and_then(|id| self.calendar.component(id));
        let known = Zone::iana(name)
            .map(|zone| (zone, ZoneOrigin::Iana))
            .or_else(|| Some((alias(name, component)?, ZoneOrigin::Alias)))
            .or_else(|| Some((windows(name)?, ZoneOrigin::Windows)))
            .or_else(|| {
                let zone = CustomZone::read(self.calendar, id?, budget)?;
                diagnostics.push(DiagnosticKind::CustomTimeZone);
                Some((Zone::Custom(zone), ZoneOrigin::File))
            })
            .or_else(|| Some((exchange(component?)?, ZoneOrigin::Windows)))
            .or_else(|| Some((utc_offset(name)?, ZoneOrigin::Offset)));
        let (zone, origin) = known.unwrap_or_else(|| {
            diagnostics.push(DiagnosticKind::UnknownTimeZone);
            (self.default.clone(), ZoneOrigin::Default)
        });
        ZoneMatch {
            zone,
            origin,
            diagnostics,
        }
    }
}

/// Nom IANA après un préfixe (`/mozilla.org/20050126_1/Europe/Berlin`), ou donné par le
/// `VTIMEZONE`.
fn alias(name: &str, component: Option<&Component>) -> Option<Zone> {
    let prefixed = |name: &str| {
        let name = name.trim();
        Zone::iana(name).or_else(|| {
            // Le plus long d'abord : `America/Argentina/Buenos_Aires` avant `Buenos_Aires`.
            let mut rest = name.strip_prefix('/')?;
            while let Some((_, tail)) = rest.split_once('/') {
                rest = tail;
                if rest.matches('/').count() < 3 {
                    if let Some(zone) = Zone::iana(rest) {
                        return Some(zone);
                    }
                }
            }
            None
        })
    };
    prefixed(name).or_else(|| {
        component?
            .entries()
            .iter()
            .filter(|entry| {
                let name = entry.name();
                *name == Property::TzidAliasOf
                    || name.as_str().eq_ignore_ascii_case("X-LIC-LOCATION")
            })
            .find_map(|entry| prefixed(entry.text()?))
    })
}

/// Fuseau qu'un nom ou les alias de son `VTIMEZONE` désignent, sans lire ses règles.
pub(crate) fn known_zone(name: &str, component: &Component) -> Option<Zone> {
    Zone::iana(name)
        .or_else(|| alias(name, Some(component)))
        .or_else(|| windows(name))
}

/// Nom de Windows, au besoin précédé de son décalage (`(UTC+01:00) Berlin`).
fn windows(name: &str) -> Option<Zone> {
    let shown = name
        .strip_prefix("(UTC")
        .or_else(|| name.strip_prefix("(GMT"))
        .and_then(|rest| rest.split_once(')'))
        .map(|(_, shown)| shown.trim());
    names::windows_name(name)
        .or_else(|| names::windows_name(shown?))
        .and_then(Zone::iana)
}

/// Numéro d'Exchange d'un `VTIMEZONE` qui ne définit rien. Une définition lisible l'emporte : le
/// même numéro 2 désigne Lisbonne ou Sarajevo selon les fichiers.
fn exchange(component: &Component) -> Option<Zone> {
    let entry = component.entries().iter().find(|entry| {
        let name = entry.name().as_str();
        name.eq_ignore_ascii_case("X-MICROSOFT-CDO-TZID")
    })?;
    let number = match entry.values().first()? {
        Value::Text(text) => text.trim().parse().ok(),
        Value::Integer(number) => u8::try_from(*number).ok(),
        _ => None,
    }?;
    names::exchange_number(number).and_then(Zone::iana)
}

/// Décalage fixe écrit `UTC-04:00`, `UTC-0400` ou `GMT-0400`, et rien d'autre.
fn utc_offset(name: &str) -> Option<Zone> {
    let (prefix, rest) = name.split_at_checked(3)?;
    if !prefix.eq_ignore_ascii_case("UTC") && !prefix.eq_ignore_ascii_case("GMT") {
        return None;
    }
    let (sign, digits) = match rest.strip_prefix('-') {
        Some(digits) => (-1, digits),
        None => (1, rest.strip_prefix('+')?),
    };
    let (hours, minutes) = digits
        .split_once(':')
        .or_else(|| digits.split_at_checked(2))?;
    let two = |text: &str, most: i32| {
        let digits = text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_digit());
        text.parse()
            .ok()
            .filter(|number: &i32| digits && *number <= most)
    };
    let seconds = sign * (two(hours, 23)? * 3600 + two(minutes, 59)? * 60);
    Offset::from_seconds(seconds).ok().map(Zone::Fixed)
}

/// Le `VTIMEZONE` nommé `tzid` contredit-il `zone` à cet instant ? Faux s'il n'y en a pas.
pub(crate) fn offset_differs(
    zones: &ZoneResolver<'_>,
    tzid: &str,
    zone: &Zone,
    instant: i64,
    budget: &mut Budget,
) -> bool {
    let local = zone.local(instant);
    zones
        .by_name
        .get(tzid.trim_end())
        .and_then(|id| custom::offset_at_local(zones.calendar, *id, local, budget))
        .is_some_and(|offset| offset != local - instant)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_of_the_tables_is_known_of_the_embedded_database() {
        let source = include_str!("names.rs");
        let mut count = 0;
        for line in source.lines() {
            let Some((name, zone)) = line.trim().split_once(" => ") else {
                continue;
            };
            let Some(zone) = zone.split('"').nth(1) else {
                continue;
            };
            assert!(Zone::iana(zone).is_some(), "{zone}");
            if let Some(name) = name.strip_prefix('"') {
                let name = name.trim_end_matches('"').to_uppercase();
                assert_eq!(names::windows_name(&name), Some(zone));
            }
            count += 1;
        }
        assert!(count > 370);
    }

    #[test]
    fn names_that_are_not_zones_stay_unknown() {
        for name in ["", "Etc/Unknown", "Paris", "/", "//", "/a/b/c/d", "é"] {
            assert!(Zone::iana(name).is_none(), "{name}");
            assert!(alias(name, None).is_none(), "{name}");
            assert!(windows(name).is_none(), "{name}");
        }
    }
}
