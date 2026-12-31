// SPDX-License-Identifier: AGPL-3.0-only

//! Ce que la base range à côté du texte (écrit pour Lyxal) : aucun titre, lieu ni note.

use super::{
    model::{Calendar, Component, Entry},
    names::{Classification, ComponentKind, Property, Status},
    resource::{check, ResourceError, ResourceKind},
    value::Value,
};
use crate::{
    recur::{outline, ExactDates, Outline, SeriesBounds},
    tz::ZoneResolver,
    Address, Budget,
};
use jiff::{civil, tz::Offset, Timestamp};
use std::fmt;

/// Projection d'une ressource.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CalendarProjection {
    /// `UID`, tel qu'écrit.
    pub uid: String,
    /// Sorte de la ressource.
    pub kind: ResourceKind,
    /// Bornes de la série.
    pub bounds: SeriesBounds,
    /// Début et fin de son unique occurrence, si elle a un fuseau : sans marge, à la différence des
    /// bornes, donc à recalculer si la règle du fuseau change.
    pub exact: Option<ExactDates>,
    /// Dates d'origine des exceptions reçues sans leur série, à l'heure écrite, triées, sans doublon.
    pub detached: Vec<civil::DateTime>,
    /// `CREATED` du maître.
    pub created: Option<Timestamp>,
    /// `DTSTAMP` du maître, sinon `LAST-MODIFIED`.
    pub updated: Option<Timestamp>,
    /// Règle, dates ajoutées ou exceptions.
    pub recurring: bool,
    /// N'occupe jamais le temps : tâche, note, ou événement dont chaque occurrence est
    /// `TRANSP:TRANSPARENT`.
    pub transparent: bool,
    /// Statut du maître ; `None` s'il est absent ou inconnu.
    pub status: Option<Status>,
    /// Confidentialité la plus restrictive du maître et des exceptions ; une valeur inconnue ou
    /// illisible vaut `PRIVATE` (RFC 5545 §3.8.1.3).
    pub class: Classification,
    /// `SEQUENCE` du maître ; 0 si elle est absente, négative ou illisible.
    pub sequence: i32,
    /// Au moins une alarme.
    pub has_alarm: bool,
    /// Plus grand nombre de participants d'une occurrence.
    pub attendee_count: u32,
    /// Adresse de l'organisateur du maître.
    pub organizer: Option<Address>,
}

/// N'écrit ni l'`UID` (il contient souvent une adresse), ni l'organisateur.
impl fmt::Debug for CalendarProjection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CalendarProjection")
            .field("kind", &self.kind)
            .field("bounds", &self.bounds)
            .field("recurring", &self.recurring)
            .field("status", &self.status)
            .field("attendee_count", &self.attendee_count)
            .finish_non_exhaustive()
    }
}

impl CalendarProjection {
    /// Projette une ressource, après les contrôles de [`super::check_resource`].
    pub fn of(
        calendar: &Calendar,
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> Result<Self, ResourceError> {
        let (kind, uid) = check(calendar)?;
        let instances: Vec<_> = calendar
            .top_level()
            .filter(|(_, component)| ResourceKind::of(component.kind()).is_some())
            .collect();
        let is_override =
            |component: &Component| component.entry(&Property::RecurrenceId).is_some();
        // Un invité à une seule date reçoit une exception sans maître : elle en tient lieu.
        let master = instances
            .iter()
            .map(|(_, component)| *component)
            .find(|component| !is_override(component))
            .or_else(|| instances.first().map(|(_, component)| *component))
            .ok_or(ResourceError::UnsupportedComponent)?;
        let recurs = |component: &Component| {
            component.entries().iter().any(|entry| {
                matches!(
                    entry.name(),
                    Property::Rrule | Property::Rdate | Property::Exrule | Property::RecurrenceId
                )
            })
        };
        let Outline {
            bounds,
            exact,
            detached,
        } = outline(calendar, zones, budget);
        let mut projection = Self {
            uid: uid.to_string(),
            kind,
            bounds,
            exact,
            detached,
            created: instant(master, &Property::Created),
            updated: instant(master, &Property::Dtstamp)
                .or_else(|| instant(master, &Property::LastModified)),
            recurring: false,
            transparent: kind != ResourceKind::FreeBusy,
            status: master
                .text(&Property::Status)
                .and_then(|text| Status::parse(text.trim())),
            class: Classification::Public,
            sequence: sequence(master),
            has_alarm: false,
            attendee_count: 0,
            organizer: master
                .entry(&Property::Organizer)
                .and_then(|entry| entry.address()),
        };
        for (id, component) in instances {
            projection.recurring |= recurs(component);
            projection.transparent &= kind != ResourceKind::Event || is_transparent(component);
            projection.class = projection.class.max(classification(component));
            projection.has_alarm |= calendar
                .children(id)
                .any(|(_, child)| *child.kind() == ComponentKind::VAlarm);
            let attendees = component.entries_named(&Property::Attendee).count();
            projection.attendee_count = projection
                .attendee_count
                .max(u32::try_from(attendees).unwrap_or(u32::MAX));
        }
        Ok(projection)
    }
}

fn is_transparent(component: &Component) -> bool {
    component
        .text(&Property::Transp)
        .is_some_and(|text| text.trim().eq_ignore_ascii_case("TRANSPARENT"))
}

/// Plusieurs lignes : la plus restrictive ; une ligne qui n'est pas du texte est illisible.
/// La plus restrictive ; illisible ou inconnue : privée (RFC 5545 §3.8.1.3).
pub(crate) fn classification(component: &Component) -> Classification {
    let read = |entry: &Entry| {
        let text = entry
            .text()
            .and_then(|text| Classification::parse(text.trim()));
        text.unwrap_or(Classification::Private)
    };
    let all = component.entries_named(&Property::Class).map(read);
    all.max().unwrap_or(Classification::Public)
}

/// Date en temps universel, comme l'exige la RFC 5545 pour ces propriétés.
fn instant(component: &Component, name: &Property) -> Option<Timestamp> {
    match component.entry(name)?.values().first()? {
        Value::DateTime(at) if at.utc => Offset::UTC.to_timestamp(at.local).ok(),
        _ => None,
    }
}

fn sequence(component: &Component) -> i32 {
    match component
        .entry(&Property::Sequence)
        .and_then(|entry| entry.values().first())
    {
        Some(Value::Integer(number)) if *number >= 0 => i32::try_from(*number).unwrap_or(i32::MAX),
        _ => 0,
    }
}
