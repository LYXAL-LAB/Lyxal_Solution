// SPDX-License-Identifier: AGPL-3.0-only

//! `RRULE` en `RecurrenceRule`.

use super::dates::local_text;
use crate::{
    civil::DAY,
    json::Object,
    recur::{
        moment::{Context, Moment},
        rule::{Rule, Skip, Until},
    },
};
use serde_json::{json, Value as Json};

/// Jours, dans l'ordre de `recur`.
pub(super) const DAYS: [&str; 7] = ["mo", "tu", "we", "th", "fr", "sa", "su"];
/// Fréquences, dans l'ordre de `recur`.
pub(super) const FREQUENCIES: [&str; 7] = [
    "yearly", "monthly", "weekly", "daily", "hourly", "minutely", "secondly",
];

/// Règle dite, et vrai si elle donne toutes les dates du texte. `named` : le fuseau du début a un
/// nom ; sinon la série est dite en UTC.
pub(super) fn to_json(
    context: &Context<'_, '_>,
    rule: &Rule,
    start: &Moment,
    named: bool,
) -> (Object, bool) {
    let mut out = Object::new();
    let mut exact = true;
    out.insert("@type".into(), "RecurrenceRule".into());
    let frequency = FREQUENCIES.get(rule.frequency as usize);
    out.insert("frequency".into(), frequency.copied().into());
    if rule.interval != 1 {
        out.insert("interval".into(), rule.interval.into());
    }
    match rule.skip {
        Skip::Omit => {}
        Skip::Backward => {
            out.insert("skip".into(), "backward".into());
        }
        Skip::Forward => {
            out.insert("skip".into(), "forward".into());
        }
    }
    if rule.week_start != 0 {
        out.insert("firstDayOfWeek".into(), day(rule.week_start));
    }
    if !rule.by_day.is_empty() {
        let days = rule.by_day.iter().map(|(rank, weekday)| {
            let mut one = json!({"@type": "NDay", "day": day(*weekday)});
            if let Some(one) = one.as_object_mut().filter(|_| *rank != 0) {
                one.insert("nthOfPeriod".into(), (*rank).into());
            }
            one
        });
        out.insert("byDay".into(), days.collect());
    }
    // Un mois est un texte : certains calendriers en ont des bissextiles (`5L`).
    if !rule.by_month.is_empty() {
        let months = rule.by_month.iter().map(i64::to_string);
        out.insert("byMonth".into(), months.collect());
    }
    for (name, values) in [
        ("byMonthDay", &rule.by_month_day),
        ("byYearDay", &rule.by_year_day),
        ("byWeekNo", &rule.by_week),
        ("byHour", &rule.by_hour),
        ("byMinute", &rule.by_minute),
        ("bySecond", &rule.by_second),
        ("bySetPosition", &rule.by_position),
    ] {
        if !values.is_empty() {
            out.insert(name.into(), values.as_slice().into());
        }
    }
    // Les deux ensemble sont interdits : l'autre reste dans le texte.
    match (rule.count, rule.until) {
        (Some(count), until) => {
            out.insert("count".into(), count.into());
            exact = until.is_none();
        }
        (None, Some(until)) => {
            let (until, same) = last(context, until, start, named);
            out.insert("until".into(), local_text(until).into());
            exact = same;
        }
        (None, None) => {}
    }
    (out, exact)
}

fn day(day: i64) -> Json {
    let name = usize::try_from(day).ok().and_then(|day| DAYS.get(day));
    name.copied().into()
}

/// Fin en heure locale de la série. Faux si cette heure a lieu deux fois, et désigne l'autre.
fn last(context: &Context<'_, '_>, until: Until, start: &Moment, named: bool) -> (i64, bool) {
    let end = match until {
        Until::Local(local) => context.place(local, &start.zone, false),
        Until::Instant(at) => context.place_instant(at, &start.zone),
    };
    if start.date_only {
        (end.local.div_euclid(DAY) * DAY, true)
    } else if named {
        let again = context.place(end.local, &start.zone, false);
        (end.local, again.at == end.at)
    } else {
        (end.at, true)
    }
}
