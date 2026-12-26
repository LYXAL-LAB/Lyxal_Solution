// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/calcard/src/icalendar/timezone.rs (changements
// réguliers réunis en une règle annuelle). Réécrit pour Lyxal : l'horloge n'est pas lue, chaque
// règle est vérifiée avant d'être écrite.
// SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
// Licence d'origine : AGPL-3.0-only OR LicenseRef-SEL (option AGPL retenue).

//! `VTIMEZONE` d'un agenda créé par le serveur.

use super::Zone;
use crate::{
    civil::{self, DAY},
    ical::{ComponentDraft, ComponentKind, DateTime, Entry, Property, Value},
    recur::{rule::Rule, starts::RuleStarts},
    Budget,
};
use jiff::{tz::TimeZone, Timestamp};

/// Années décrites après la première date d'une série sans fin : le calendrier grégorien se répète
/// tous les 28 ans, une règle vraie si longtemps l'est toujours.
const HORIZON_YEARS: i64 = 60;

/// Changement d'heure.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    /// Heure locale, au décalage d'avant.
    onset: i64,
    from: i64,
    to: i64,
    daylight: bool,
    name: String,
}

/// Changements de même nature, d'une année sur l'autre.
struct Run {
    change: Change,
    onsets: Vec<i64>,
}

/// `VTIMEZONE` de `zone`, réduit à ce que demandent des dates entre `first` et `last` (`None` :
/// série sans fin). Il commence un an avant la première date et porte toujours un `STANDARD` au
/// moins : certains lecteurs échouent sans lui.
pub fn time_zone_component(
    tzid: &str,
    zone: &TimeZone,
    first: Timestamp,
    last: Option<Timestamp>,
) -> ComponentDraft {
    let first = first.as_second();
    let begin = first.saturating_sub(366 * DAY);
    let end = last.map_or(first.saturating_add(HORIZON_YEARS * 366 * DAY), |last| {
        last.as_second().max(first).saturating_add(DAY)
    });
    let mut runs: Vec<Run> = Vec::new();
    let mut before = offset(zone, begin);
    let mut covered = false;
    for transition in zone.following(civil::timestamp(begin)) {
        let at = transition.timestamp().as_second();
        if at > end {
            break;
        }
        let to = i64::from(transition.offset().seconds());
        let change = Change {
            onset: at + before,
            from: before,
            to,
            daylight: transition.dst().is_dst(),
            name: transition.abbreviation().to_string(),
        };
        before = to;
        covered |= at <= first;
        add(&mut runs, change);
    }
    let mut component = ComponentDraft::new(ComponentKind::VTimeZone);
    component.entries = vec![Entry::new(Property::Tzid, Value::Text(tzid.into()))];
    let has_standard = runs.iter().any(|run| !run.change.daylight);
    if !covered || !has_standard {
        // Aucun changement avant la première date, ou rien que des heures d'été : le décalage en
        // vigueur un an plus tôt est écrit comme une heure normale.
        let to = offset(zone, begin);
        component.children.push(observance(
            &Change {
                onset: begin + to,
                from: to,
                to,
                daylight: false,
                name: name(zone, begin),
            },
            &[],
            None,
        ));
    }
    let mut single: Vec<Run> = Vec::new();
    for run in runs {
        let open = last.is_none()
            && run.onsets.last().is_some_and(|onset| {
                // La règle vaut encore à l'horizon : elle est écrite sans fin.
                *onset > end - 366 * DAY && run.onsets.len() > 28
            });
        match yearly_rule(&run, open) {
            Some(rule) => component
                .children
                .push(observance(&run.change, &[], Some(rule))),
            None => {
                let same = single.iter_mut().find(|other| {
                    let (a, b) = (&other.change, &run.change);
                    (a.from, a.to, a.daylight, &a.name) == (b.from, b.to, b.daylight, &b.name)
                });
                match same {
                    Some(other) => other.onsets.extend(run.onsets),
                    None => single.push(run),
                }
            }
        }
    }
    for run in single {
        let others = run.onsets.get(1..).unwrap_or_default();
        component
            .children
            .push(observance(&run.change, others, None));
    }
    component
}

fn offset(zone: &TimeZone, at: i64) -> i64 {
    zone.to_offset(civil::timestamp(at)).seconds().into()
}

fn name(zone: &TimeZone, at: i64) -> String {
    zone.to_offset_info(civil::timestamp(at))
        .abbreviation()
        .to_string()
}

/// Range un changement à la suite de ceux de même mois et de même heure, une année plus tôt.
fn add(runs: &mut Vec<Run>, change: Change) {
    let shape = |onset: i64| {
        let (year, month, _) = civil::date(onset.div_euclid(DAY));
        let weekday = civil::weekday(onset.div_euclid(DAY));
        (year, month, weekday, onset.rem_euclid(DAY))
    };
    let (year, month, weekday, time) = shape(change.onset);
    let run = runs.iter_mut().rev().find(|run| {
        let same = (run.change.from, run.change.to, run.change.daylight)
            == (change.from, change.to, change.daylight)
            && run.change.name == change.name;
        same && run
            .onsets
            .last()
            .is_some_and(|last| shape(*last) == (year - 1, month, weekday, time))
    });
    match run {
        Some(run) if day_rule(run.onsets.iter().chain([&change.onset])).is_some() => {
            run.onsets.push(change.onset);
        }
        _ => runs.push(Run {
            onsets: vec![change.onset],
            change,
        }),
    }
}

/// Partie `BYDAY` d'une règle qui donne tous ces jours : dernier du mois, rang, ou premier jour de
/// la semaine à partir d'une date.
fn day_rule<'o>(onsets: impl Iterator<Item = &'o i64> + Clone) -> Option<String> {
    let days = onsets.map(|onset| civil::date(onset.div_euclid(DAY)));
    let is_last = days
        .clone()
        .all(|(year, month, day)| day + 7 > civil::month_length(year, month));
    let least = days.clone().map(|(.., day)| day).min()?;
    let most = days.map(|(.., day)| day).max()?;
    if is_last {
        Some("BYDAY=-1".into())
    } else if (least - 1) / 7 == (most - 1) / 7 {
        Some(format!("BYDAY={}", (least - 1) / 7 + 1))
    } else if most - least < 7 {
        let days: Vec<_> = (least..least + 7).map(|day| day.to_string()).collect();
        Some(format!("BYMONTHDAY={};BYDAY=", days.join(",")))
    } else {
        None
    }
}

/// Règle annuelle d'une suite de trois changements au moins, vérifiée contre eux.
fn yearly_rule(run: &Run, open: bool) -> Option<String> {
    let (&start, &last) = (run.onsets.first()?, run.onsets.last()?);
    if run.onsets.len() < 3 {
        return None;
    }
    let day = start.div_euclid(DAY);
    let weekday = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
        .get(usize::try_from(civil::weekday(day)).ok()?)?;
    let mut text = format!(
        "FREQ=YEARLY;BYMONTH={};{}{weekday}",
        civil::date(day).1,
        day_rule(run.onsets.iter())?
    );
    let (rule, _) = Rule::parse(&text).ok()?;
    let mut budget = Budget::new(100_000, 0);
    let mut starts = RuleStarts::new(&rule, start, &Zone::Utc, start, last, &mut budget);
    let given: Vec<i64> = std::iter::from_fn(|| starts.next(&mut budget)).collect();
    if given != run.onsets {
        return None;
    }
    if !open {
        let until = civil::date_time(last - run.change.from);
        text.push_str(&until.strftime(";UNTIL=%Y%m%dT%H%M%SZ").to_string());
    }
    Some(text)
}

fn observance(change: &Change, others: &[i64], rule: Option<String>) -> ComponentDraft {
    let local = |seconds: i64| {
        Value::DateTime(DateTime {
            local: civil::date_time(seconds),
            utc: false,
        })
    };
    let offset = |seconds: i64| Value::UtcOffset(i32::try_from(seconds).unwrap_or_default());
    let mut component = ComponentDraft::new(if change.daylight {
        ComponentKind::Daylight
    } else {
        ComponentKind::Standard
    });
    component.entries = vec![
        Entry::new(Property::Dtstart, local(change.onset)),
        Entry::new(Property::Tzname, Value::Text(change.name.clone())),
        Entry::new(Property::Tzoffsetfrom, offset(change.from)),
        Entry::new(Property::Tzoffsetto, offset(change.to)),
    ];
    component
        .entries
        .extend(rule.map(|rule| Entry::new(Property::Rrule, Value::Recur(rule))));
    if let Some((first, rest)) = others.split_first() {
        let dates = rest.iter().fold(
            Entry::new(Property::Rdate, local(*first)),
            |entry, onset| entry.with_value(local(*onset)),
        );
        component.entries.push(dates);
    }
    component
}
