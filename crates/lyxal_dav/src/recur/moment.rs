// SPDX-License-Identifier: AGPL-3.0-only

//! Dates placées dans le temps, et ce que partagent les calculs d'une même demande.

use crate::{
    civil::{self, DAY},
    ical::{Calendar, Duration, Entry, Value},
    tz::{offset_differs, Zone, ZoneMatch, ZoneOrigin, ZoneResolver},
    Budget, Diagnostic, DiagnosticKind,
};
use jiff::{civil::DateTime, Timestamp};
use std::collections::{HashMap, HashSet};

/// Date d'une occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZonedMoment {
    /// Date et heure locales ; minuit pour une date sans heure. Une heure sautée par un changement
    /// d'heure est rendue telle qu'elle a lieu (02:30 devient 03:30).
    pub local: DateTime,
    /// Date sans heure.
    pub date_only: bool,
    /// Fuseau de la date ; [`Zone::Floating`] pour une date sans heure ou une heure flottante.
    pub zone: Zone,
    /// Instant ; une date sans fuseau est placée dans celui de l'agenda
    /// ([`ZoneResolver::default_zone`]).
    pub timestamp: Timestamp,
}

/// Même chose, en secondes.
#[derive(Debug, Clone)]
pub(crate) struct Moment {
    /// Heure locale écrite : c'est elle que prolonge une règle.
    pub local: i64,
    /// Heure locale à laquelle la date a lieu : une autre si `local` est sautée par un changement
    /// d'heure.
    pub clock: i64,
    pub date_only: bool,
    pub zone: Zone,
    pub at: i64,
}

impl Moment {
    pub(crate) fn is_floating(&self) -> bool {
        self.zone == Zone::Floating
    }

    /// Date d'origine d'une occurrence. Sans fuseau, l'heure écrite : l'identité ne dépend pas de
    /// qui la lit.
    pub(crate) fn identity(&self) -> ZonedMoment {
        let mut shown = self.shown();
        if self.is_floating() {
            shown.local = civil::date_time(self.local);
        }
        shown
    }

    pub(crate) fn shown(&self) -> ZonedMoment {
        ZonedMoment {
            local: civil::date_time(self.clock),
            date_only: self.date_only,
            zone: self.zone.clone(),
            timestamp: civil::timestamp(self.at),
        }
    }
}

impl From<&ZonedMoment> for Moment {
    fn from(moment: &ZonedMoment) -> Self {
        let local = civil::seconds(moment.local);
        Self {
            local,
            clock: local,
            date_only: moment.date_only,
            zone: moment.zone.clone(),
            at: moment.timestamp.as_second(),
        }
    }
}

/// Dates que porte une propriété, placées dans le temps ; une valeur qui n'en est pas une manque.
pub(crate) fn placed(
    calendar: &Calendar,
    entry: &Entry,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Vec<ZonedMoment> {
    let mut context = Context::new(calendar, zones, budget);
    let values = entry.values().iter();
    let dates = values.filter_map(|value| context.moment(entry, value));
    dates.map(|date| date.shown()).collect()
}

/// Fin d'une durée qui commence à la date `start`.
pub(crate) fn lasting(
    calendar: &Calendar,
    start: &Entry,
    length: &Duration,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Option<Timestamp> {
    let mut context = Context::new(calendar, zones, budget);
    let start = context.moment(start, start.values().first()?)?;
    let end = context.after(&start, Length::signed(length), &start.zone);
    Some(civil::timestamp(end.at))
}

/// Instants que couvrent les dates d'une propriété : un jour entier va jusqu'au minuit local
/// suivant, exclu ; une heure n'a pas de fin.
pub(crate) fn covered(
    calendar: &Calendar,
    entry: &Entry,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Vec<(Timestamp, Option<Timestamp>)> {
    const DAY_LONG: Length = Length::Nominal {
        days: 1,
        seconds: 0,
    };
    let mut context = Context::new(calendar, zones, budget);
    let mut found = Vec::new();
    for value in entry.values() {
        if let Some(date) = context.moment(entry, value) {
            let next = date
                .date_only
                .then(|| context.after(&date, DAY_LONG, &date.zone));
            let end = next.map(|next| civil::timestamp(next.at));
            found.push((civil::timestamp(date.at), end));
        }
    }
    found
}

/// Durée d'une occurrence, en secondes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Length {
    /// Temps écoulé : celui qui sépare `DTSTART` de `DTEND` (RFC 5545 §3.8.5.3).
    Exact(i64),
    /// `DURATION` : jours d'horloge, puis temps écoulé.
    Nominal { days: i64, seconds: i64 },
}

impl Length {
    pub(crate) const ZERO: Self = Self::Exact(0);

    /// Durée signée.
    pub(crate) fn signed(value: &Duration) -> Self {
        let sign = if value.negative { -1 } else { 1 };
        let days = i64::from(value.weeks) * 7 + i64::from(value.days);
        let seconds = i64::from(value.hours) * civil::HOUR
            + i64::from(value.minutes) * 60
            + i64::from(value.seconds);
        Self::Nominal {
            days: sign * days,
            seconds: sign * seconds,
        }
    }

    pub(crate) fn is_negative(self) -> bool {
        match self {
            Self::Exact(seconds) => seconds < 0,
            Self::Nominal { days, seconds } => days < 0 || seconds < 0,
        }
    }

    pub(crate) fn is_positive(self) -> bool {
        !self.is_negative()
            && self
                != Self::Nominal {
                    days: 0,
                    seconds: 0,
                }
            && self != Self::ZERO
    }

    /// Plus grand écart, en valeur absolue, entre un début et sa fin.
    pub(crate) fn reach(self) -> i64 {
        match self {
            Self::Exact(seconds) => seconds.saturating_abs(),
            Self::Nominal { days, seconds } => days
                .saturating_abs()
                .saturating_add(1)
                .saturating_mul(DAY)
                .saturating_add(seconds.saturating_abs()),
        }
    }

    /// `count` fois cette durée.
    pub(crate) fn times(self, count: i64) -> Self {
        match self {
            Self::Exact(seconds) => Self::Exact(seconds.saturating_mul(count)),
            Self::Nominal { days, seconds } => Self::Nominal {
                days: days.saturating_mul(count),
                seconds: seconds.saturating_mul(count),
            },
        }
    }
}

/// Calculs d'une demande sur un agenda.
pub(crate) struct Context<'c, 'z> {
    pub calendar: &'c Calendar,
    pub budget: &'z mut Budget,
    pub diagnostics: Vec<Diagnostic>,
    noted: HashSet<(DiagnosticKind, u32)>,
    zones: &'z ZoneResolver<'c>,
    /// Fuseau des dates sans fuseau.
    reader: Zone,
    /// Un nom inconnu vaut une heure flottante, au lieu du fuseau par défaut : le résultat ne
    /// dépend alors pas du lecteur.
    unknown_is_floating: bool,
    /// Un nom inconnu a été lu ainsi.
    guessed: bool,
    known: HashMap<&'c str, ZoneMatch>,
}

impl<'c, 'z> Context<'c, 'z> {
    pub(crate) fn new(
        calendar: &'c Calendar,
        zones: &'z ZoneResolver<'c>,
        budget: &'z mut Budget,
    ) -> Self {
        Self {
            calendar,
            budget,
            diagnostics: Vec::new(),
            noted: HashSet::new(),
            zones,
            reader: zones.default_zone().clone(),
            unknown_is_floating: false,
            guessed: false,
            known: HashMap::new(),
        }
    }

    /// Calculs qui ne dépendent pas du fuseau de l'agenda : les dates sans fuseau sont lues en
    /// UTC.
    pub(crate) fn without_reader(mut self) -> Self {
        self.reader = Zone::Utc;
        self.unknown_is_floating = true;
        self
    }

    /// Écart possible, en secondes, entre une date lue sans son fuseau et sa vraie place : un jour
    /// dans chaque sens, si un nom inconnu a été lu comme une heure flottante.
    pub(crate) fn doubt(&self) -> i64 {
        if self.guessed {
            DAY
        } else {
            0
        }
    }

    pub(crate) fn note(&mut self, kind: DiagnosticKind, entry: Option<&Entry>) {
        let line = entry
            .and_then(Entry::line)
            .map_or(1, |line| self.calendar.source().number(line));
        if self.noted.insert((kind, line)) {
            self.diagnostics.push(Diagnostic { kind, line });
        }
    }

    /// Fuseau que nomme le `TZID` d'une propriété ; heure flottante sans lui.
    fn zone_of(&mut self, entry: &'c Entry) -> Zone {
        let Some(tzid) = entry.param("TZID") else {
            return Zone::Floating;
        };
        if let Some(found) = self.known.get(tzid) {
            return found.zone.clone();
        }
        let mut found = self.zones.resolve(tzid, self.budget);
        if self.unknown_is_floating && found.origin == ZoneOrigin::Default {
            found.zone = Zone::Floating;
            self.guessed = true;
        }
        for &kind in &found.diagnostics {
            self.note(kind, Some(entry));
        }
        let zone = found.zone.clone();
        self.known.insert(tzid, found);
        zone
    }

    /// Le `TZID` de cette propriété, déjà lue, ne nomme aucun fuseau connu.
    pub(crate) fn is_unknown_zone(&self, entry: &Entry) -> bool {
        entry
            .param("TZID")
            .and_then(|tzid| self.known.get(tzid))
            .is_some_and(|found| found.origin == ZoneOrigin::Default)
    }

    /// Signale un `VTIMEZONE` qui contredit la base IANA à cette date.
    pub(crate) fn check_zone(&mut self, entry: &'c Entry, moment: &Moment) {
        let Some(tzid) = entry.param("TZID") else {
            return;
        };
        let named = self
            .known
            .get(tzid)
            .is_some_and(|found| !matches!(found.origin, ZoneOrigin::File | ZoneOrigin::Default));
        if named && offset_differs(self.zones, tzid, &moment.zone, moment.at, self.budget) {
            self.note(DiagnosticKind::TimeZoneMismatch, Some(entry));
        }
    }

    /// Fuseau dans lequel placer une date.
    pub(crate) fn effective<'x>(&'x self, zone: &'x Zone) -> &'x Zone {
        match zone {
            Zone::Floating => &self.reader,
            other => other,
        }
    }

    /// Place une heure locale.
    pub(crate) fn place(&self, local: i64, zone: &Zone, date_only: bool) -> Moment {
        let effective = self.effective(zone);
        let at = effective.instant(local);
        Moment {
            local,
            clock: if date_only {
                local
            } else {
                effective.local(at)
            },
            date_only,
            zone: zone.clone(),
            at,
        }
    }

    /// Place un instant dans un fuseau.
    pub(crate) fn place_instant(&self, at: i64, zone: &Zone) -> Moment {
        let local = self.effective(zone).local(at);
        Moment {
            local,
            clock: local,
            date_only: false,
            zone: zone.clone(),
            at,
        }
    }

    /// Lit une date ; `None` pour une valeur illisible, déjà signalée à la lecture du texte.
    pub(crate) fn moment(&mut self, entry: &'c Entry, value: &Value) -> Option<Moment> {
        match value {
            Value::Date(date) => {
                let midnight = date.to_datetime(jiff::civil::Time::midnight());
                Some(self.place(civil::seconds(midnight), &Zone::Floating, true))
            }
            Value::DateTime(value) => Some(self.date_time(entry, value)),
            _ => None,
        }
    }

    pub(crate) fn date_time(&mut self, entry: &'c Entry, value: &crate::ical::DateTime) -> Moment {
        let zone = if value.utc {
            Zone::Utc
        } else {
            self.zone_of(entry)
        };
        self.place(civil::seconds(value.local), &zone, false)
    }

    /// Fin d'une durée commencée en `start`.
    pub(crate) fn after(&self, start: &Moment, length: Length, zone: &Zone) -> Moment {
        let (days, seconds) = match length {
            Length::Exact(seconds) => (0, seconds),
            Length::Nominal { days, seconds } => (days, seconds),
        };
        let local = start.clock.saturating_add(days.saturating_mul(DAY));
        if start.is_floating() {
            let local = local.saturating_add(seconds);
            let date_only = start.date_only && local.rem_euclid(DAY) == 0;
            return self.place(local, &Zone::Floating, date_only);
        }
        let from = if days == 0 {
            start.at
        } else {
            self.place(local, &start.zone, false).at
        };
        self.place_instant(from.saturating_add(seconds), zone)
    }
}
