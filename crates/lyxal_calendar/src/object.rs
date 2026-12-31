// SPDX-License-Identifier: AGPL-3.0-only

//! Texte reçu d'un logiciel, contrôlé, et ce que la base en range.

use crate::models::{CalendarDatetime, ObjectFacts};
use jiff::{civil::DateTime, Timestamp};
use lyxal_dav::{
    ical::{parse_calendar, Calendar, CalendarProjection, Classification, Property, ResourceKind},
    jscalendar::RecurrenceKey,
    text::Edit,
    tz::{Zone, ZoneResolver},
    webdav::DavCondition,
    Budget, DavFormatError, Limits,
};

/// Au-delà, la lecture quitte la boucle asynchrone (règle de `lyxal_dav`).
const INLINE_BYTES: usize = 64 * 1024;

/// Participants d'un événement au plus.
pub(crate) const MAX_ATTENDEES: usize = 200;

/// Dates sans leur série au plus. Au-delà, l'objet est un seul événement.
const MAX_INSTANCES: usize = 1_000;

/// 1ᵉʳ janvier de l'an 1 et fin de l'an 9999, en secondes : ce qu'une date SurrealDB écrit.
const FIRST: i64 = -62_135_596_800;
const LAST: i64 = 253_402_300_799;

/// Objet prêt à ranger.
pub(crate) struct CalendarText {
    /// Texte à ranger.
    pub(crate) text: Vec<u8>,
    /// Ce texte, lu.
    pub(crate) calendar: Calendar,
    /// C'est le texte reçu, à l'octet près.
    pub(crate) unchanged: bool,
    pub(crate) uid: String,
    pub(crate) component: &'static str,
    pub(crate) starts_at: CalendarDatetime,
    pub(crate) ends_at: CalendarDatetime,
    pub(crate) recurring: bool,
    /// Porte une alarme.
    pub(crate) alarm: bool,
    pub(crate) facts: ObjectFacts,
}

impl CalendarText {
    /// Lit et contrôle `text`. `None` : lecture interrompue.
    pub(crate) async fn read(text: Vec<u8>) -> Option<Result<Self, DavCondition>> {
        if text.len() <= INLINE_BYTES {
            return Some(Self::parse(text));
        }
        let read = tokio::task::spawn_blocking(move || Self::parse(text));
        read.await.ok()
    }

    pub(crate) fn parse(text: Vec<u8>) -> Result<Self, DavCondition> {
        let limits = Limits::default();
        let refuse = |error| match error {
            DavFormatError::TooLarge { .. } => DavCondition::MaxResourceSize,
            _ => DavCondition::ValidCalendarData,
        };
        let mut calendar = parse_calendar(&text, &limits).map_err(refuse)?.value;
        // Une invitation enregistrée telle quelle porte `METHOD`, interdit dans un agenda (RFC 4791
        // §4.1) : la ligne est retirée, l'objet gardé.
        let roots = calendar.roots().iter();
        let roots = roots.filter_map(|&root| calendar.component(root));
        let methods: Vec<Edit> = roots
            .flat_map(|root| root.entries_named(&Property::Method))
            .filter_map(|entry| entry.line())
            .map(Edit::remove)
            .collect();
        let unchanged = methods.is_empty();
        if !unchanged {
            calendar = calendar.apply(methods, &limits).map_err(refuse)?.value;
        }
        let crowded = calendar.top_level().any(|(_, component)| {
            component.entries_named(&Property::Attendee).count() > MAX_ATTENDEES
        });
        if crowded {
            return Err(DavCondition::MaxAttendees);
        }
        let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
        // Un budget épuisé laisse des bornes trop larges, jamais trop étroites
        let projection = CalendarProjection::of(&calendar, &zones, &mut Budget::default())
            .map_err(|_| DavCondition::ValidCalendarObject)?;
        let component = match projection.kind {
            ResourceKind::Event => "VEVENT",
            ResourceKind::Todo => "VTODO",
            ResourceKind::Journal => "VJOURNAL",
            _ => return Err(DavCondition::SupportedCalendarComponent),
        };
        let first = projection.bounds.first;
        let last = projection.bounds.last.unwrap_or(Timestamp::MAX).max(first);
        let date = |at| datetime(at).ok_or(DavCondition::ValidCalendarObject);
        Ok(Self {
            facts: facts(&projection),
            uid: projection.uid,
            component,
            starts_at: date(first)?,
            ends_at: date(last)?,
            recurring: projection.recurring,
            alarm: projection.has_alarm,
            text: if unchanged {
                text
            } else {
                calendar.source().as_str().as_bytes().to_vec()
            },
            unchanged,
            calendar,
        })
    }
}

/// Ce que JMAP voit de l'objet ; le seul endroit qui le dise, pour toutes les voies d'écriture.
fn facts(projection: &CalendarProjection) -> ObjectFacts {
    let privacy = match projection.class {
        Classification::Public => "public",
        Classification::Private => "private",
        Classification::Confidential => "secret",
    };
    let detached = &projection.detached;
    let named = detached.len() <= MAX_INSTANCES;
    let instances = detached.iter().filter(|_| named);
    let exact = projection.exact;
    let exact = exact.and_then(|(start, end)| Some(vec![datetime(start)?, datetime(end)?]));
    ObjectFacts {
        privacy: privacy.to_string(),
        instances: instances.map(instance_key).collect(),
        exact: exact.unwrap_or_default(),
        created: projection.created.and_then(datetime),
        updated: projection.updated.and_then(datetime),
    }
}

/// Date d'origine d'une occurrence, telle que l'écrit son identifiant.
pub(crate) fn instance_key(at: &DateTime) -> String {
    RecurrenceKey::from(*at).to_string()
}

/// Nom de la base IANA.
pub(crate) fn zone_name(zone: &Zone) -> Option<String> {
    match zone {
        Zone::Utc => Some("UTC".to_string()),
        Zone::Iana(zone) => zone.iana_name().map(str::to_string),
        _ => None,
    }
}

/// Date de la base, ramenée entre les années 1 et 9999.
pub(crate) fn datetime(at: Timestamp) -> Option<CalendarDatetime> {
    let second = at.as_second();
    if (FIRST..=LAST).contains(&second) {
        // Avant 1970, jiff compte la fraction en négatif
        let nanoseconds = at.as_nanosecond();
        let second = i64::try_from(nanoseconds.div_euclid(1_000_000_000)).ok()?;
        let rest = u32::try_from(nanoseconds.rem_euclid(1_000_000_000)).ok()?;
        return CalendarDatetime::from_timestamp(second, rest);
    }
    CalendarDatetime::from_timestamp(second.clamp(FIRST, LAST), 0)
}

/// Date du moteur DAV.
pub(crate) fn timestamp(at: &CalendarDatetime) -> Option<Timestamp> {
    let rest = i32::try_from(at.timestamp_subsec_nanos()).ok()?;
    Timestamp::new(at.timestamp(), rest).ok()
}
