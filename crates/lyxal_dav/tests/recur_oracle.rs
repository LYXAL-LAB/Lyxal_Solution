// SPDX-License-Identifier: AGPL-3.0-only

//! Comparaison à `python-dateutil`, à la demande : voir `oracle/recur_dateutil.py`.
//!
//! Les écarts connus sont comptés par sorte ; tout autre écart est un échec. Pour juger ces écarts,
//! `oracle/recur_direct.py` recalcule les mêmes règles jour par jour, selon la seule norme : il ne
//! doit en rester aucun.

mod common;

use common::event;
use lyxal_dav::{
    recur::{expand, Window},
    tz::{Zone, ZoneResolver},
    Budget,
};
use std::collections::BTreeMap;

/// Dates gardées par l'oracle.
const KEPT: usize = 60;

fn part<'r>(rule: &'r str, name: &str) -> Option<&'r str> {
    rule.split(';')
        .filter_map(|part| part.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

/// Sorte d'un écart connu ; `None` s'il est inexpliqué.
fn known(rule: &str) -> Option<&'static str> {
    let has = |name| part(rule, name).is_some();
    let freq = part(rule, "FREQ")?;
    if has("BYWEEKNO") && !has("BYDAY") && !has("BYMONTHDAY") && !has("BYYEARDAY") {
        return Some("BYWEEKNO seul : jour du début (RFC 5545), et non toute la semaine");
    }
    let weeks = || {
        part(rule, "BYWEEKNO")
            .into_iter()
            .flat_map(|weeks| weeks.split(','))
    };
    if weeks().any(|week| ["52", "53", "-52", "-53"].contains(&week)) {
        return Some("BYWEEKNO 52, 53, -52 ou -53 : jours d'une semaine à cheval sur deux années");
    }
    let ranked = |day: &str| day.len() > 2;
    let days = || {
        part(rule, "BYDAY")
            .into_iter()
            .flat_map(|days| days.split(','))
    };
    if days().any(ranked) && !days().all(ranked) {
        return Some("BYDAY mêlé (MO,1TU) : union des jours, et non intersection toujours vide");
    }
    if freq == "WEEKLY" && has("BYSETPOS") {
        return Some("BYSETPOS par semaine : semaine entière, et non à partir du début");
    }
    None
}

#[test]
#[ignore = "oracle extérieur : tests/oracle/recur_dateutil.py"]
fn dates_agree_with_dateutil() {
    let path = std::env::var("LYXAL_RECUR_ORACLE").unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let (mut compared, mut unfinished) = (0, 0);
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut unknown = Vec::new();
    for line in text.lines() {
        let mut words = line.split(' ');
        let start = words.next().unwrap();
        let rule = words.next().unwrap();
        let mut expected: Vec<&str> = words
            .next()
            .unwrap()
            .split(',')
            .filter(|date| !date.is_empty())
            .collect();
        // `dateutil` ne garde pas un début hors de la règle ; ici, il est rendu et compté.
        if expected.first() != Some(&start) {
            expected.insert(0, start);
            if let Some(count) = part(rule, "COUNT") {
                expected.truncate(count.parse().unwrap());
            }
        }
        expected.truncate(KEPT);
        let calendar = event(&format!("DTSTART:{start}\nRRULE:{rule}"));
        let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
        let window = Window {
            start: None,
            end: common::at("2200-01-01T00:00:00Z"),
        };
        let mut budget = Budget::new(20_000_000, 100_000);
        let expansion = expand(&calendar, &window, &zones, &mut budget);
        if budget.is_exhausted() {
            unfinished += 1;
            continue;
        }
        compared += 1;
        let found: Vec<String> = expansion
            .occurrences
            .iter()
            .take(KEPT)
            .map(|occurrence| occurrence.start.local.strftime("%Y%m%dT%H%M%S").to_string())
            .collect();
        if found != expected {
            match known(rule) {
                Some(kind) => *kinds.entry(kind).or_default() += 1,
                None => {
                    let first = (0..KEPT).find(|at| {
                        found.get(*at).map(String::as_str) != expected.get(*at).copied()
                    });
                    let at = first.unwrap_or_default();
                    unknown.push(format!(
                        "{start} {rule} : ici {:?}, oracle {:?}",
                        found.get(at),
                        expected.get(at)
                    ));
                }
            }
        }
    }
    println!("{compared} règles comparées, {unfinished} hors budget");
    for (kind, count) in kinds {
        println!("{count} écarts — {kind}");
    }
    for line in unknown.iter().take(30) {
        println!("inexpliqué : {line}");
    }
    assert!(unknown.is_empty(), "{} écarts inexpliqués", unknown.len());
}
