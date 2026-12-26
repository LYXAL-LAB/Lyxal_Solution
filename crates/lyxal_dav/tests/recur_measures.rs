// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures (objectifs et relevés au `README.md`) pour les récurrences et les fuseaux, lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test recur_measures -- --ignored --nocapture
//! ```

mod common;

use common::{calendar, event, paris, window};
use lyxal_dav::{
    ical::Calendar,
    recur::{expand, Window},
    tz::ZoneResolver,
    Budget,
};
use std::time::{Duration, Instant};

/// 95ᵉ centile de `runs` essais.
fn p95(runs: usize, mut work: impl FnMut()) -> Duration {
    let mut times: Vec<_> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .collect();
    times.sort();
    times[runs * 95 / 100]
}

/// Occurrences trouvées ; `None` si le budget s'est épuisé.
fn count(calendar: &Calendar, window: &Window, budget: &mut Budget) -> Option<usize> {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let expansion = expand(calendar, window, &zones, budget);
    expansion.complete.then_some(expansion.occurrences.len())
}

fn show(name: &str, calendar: &Calendar, window: &Window, expected: Option<usize>) {
    let time = p95(1_000, || {
        let found = count(calendar, window, &mut Budget::default());
        assert_eq!(found, expected, "{name}");
    });
    println!("{name} : {time:?}");
}

#[test]
#[ignore = "mesure, en version optimisée"]
fn series_and_zones() {
    let month = window("2026-03-01T00:00:00Z", "2026-04-01T00:00:00Z");
    let series = |start: &str, rule: &str| {
        event(&format!(
            "DTSTART;TZID=Europe/Paris:{start}\nDURATION:PT1H\nRRULE:{rule}"
        ))
    };
    let weekly = series("20250106T090000", "FREQ=WEEKLY;BYDAY=MO,WE");
    show("un mois, série hebdomadaire", &weekly, &month, Some(9));
    let old = series("19960101T090000", "FREQ=DAILY");
    show("un mois, quotidienne de 30 ans", &old, &month, Some(31));
    let counted = series("19960101T090000", "FREQ=DAILY;COUNT=20000");
    show("la même, avec COUNT", &counted, &month, Some(31));

    let objects: Vec<_> = (0..650)
        .map(|index| match index % 3 {
            0 => series("20200106T090000", "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"),
            1 => series("20240110T140000", "FREQ=MONTHLY;BYDAY=2WE"),
            _ => event("DTSTART;TZID=Europe/Paris:20260312T090000\nDURATION:PT1H"),
        })
        .collect();
    let all = p95(50, || {
        let mut budget = Budget::default();
        for object in &objects {
            count(object, &month, &mut budget).unwrap();
        }
    });
    println!("650 objets sur un mois, un seul budget : {all:?}");

    let zone = "BEGIN:VTIMEZONE\nTZID:Propre\n\
         BEGIN:STANDARD\nDTSTART:16011028T030000\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10\n\
         TZOFFSETFROM:+0200\nTZOFFSETTO:+0100\nEND:STANDARD\n\
         BEGIN:DAYLIGHT\nDTSTART:16010325T020000\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=3\n\
         TZOFFSETFROM:+0100\nTZOFFSETTO:+0200\nEND:DAYLIGHT\nEND:VTIMEZONE";
    let custom = calendar(&format!(
        "{zone}\nBEGIN:VEVENT\nUID:1\nDTSTART;TZID=Propre:20260101T090000\n\
         RRULE:FREQ=WEEKLY\nEND:VEVENT"
    ));
    let year = window("2026-01-01T00:00:00Z", "2027-01-01T00:00:00Z");
    show("un an, VTIMEZONE propre", &custom, &year, Some(53));
}

/// Aucune règle, même absurde, ne dépasse son budget.
#[test]
#[ignore = "mesure, en version optimisée"]
fn hostile_rules() {
    let ages = Window {
        start: None,
        end: common::at("2199-01-01T00:00:00Z"),
    };
    let every = |name: &str, top: i32| {
        let values: Vec<_> = (1..=top).map(|value| value.to_string()).collect();
        format!("{name}={}", values.join(","))
    };
    let position = every("BYSETPOS", 366);
    for rule in [
        "FREQ=SECONDLY;BYMONTH=2;BYMONTHDAY=30".to_string(),
        "FREQ=SECONDLY;INTERVAL=7;BYHOUR=3;BYMINUTE=61".into(),
        "FREQ=SECONDLY;INTERVAL=86399;BYHOUR=3;BYMINUTE=1;BYSECOND=1;BYDAY=MO;BYMONTHDAY=31".into(),
        "FREQ=MINUTELY;BYYEARDAY=366;BYMONTH=1".into(),
        "FREQ=YEARLY;BYWEEKNO=53;BYMONTH=6;BYDAY=MO".into(),
        "FREQ=DAILY;BYMONTHDAY=31;BYMONTH=2".into(),
        format!(
            "FREQ=YEARLY;{};{};{};{position}",
            every("BYHOUR", 23),
            every("BYMINUTE", 59),
            every("BYSECOND", 59)
        ),
        format!("FREQ=YEARLY;{};{position}", every("BYYEARDAY", 366)),
        // Une position que l'intervalle n'atteint jamais : chaque seconde est lue pour rien.
        "FREQ=SECONDLY;BYSETPOS=2".into(),
        "FREQ=MINUTELY;BYSETPOS=2;COUNT=2".into(),
        "FREQ=HOURLY;BYMINUTE=1,2,3;BYSETPOS=4".into(),
        "FREQ=SECONDLY;COUNT=4000000000;BYMONTH=2;BYMONTHDAY=30".into(),
    ] {
        let calendar = event(&format!("DTSTART:19000101T000000Z\nRRULE:{rule}"));
        let mut budget = Budget::default();
        let start = Instant::now();
        let found = count(&calendar, &ages, &mut budget);
        let time = start.elapsed();
        let shown: String = rule.chars().take(70).collect();
        println!(
            "{time:?}, {found:?}, épuisé : {} — {shown}",
            budget.is_exhausted()
        );
        assert!(time < Duration::from_secs(1));
    }

    // Des millions de dates calculées, dont aucune n'est à rendre.
    let day = common::window("2060-01-01T00:00:00Z", "2060-01-02T00:00:00Z");
    let missed =
        "DTSTART;TZID=Europe/Paris:19000101T000000\nDURATION:P1DT1S\nRRULE:FREQ=SECONDLY\n\
                  END:VEVENT\nBEGIN:VEVENT\nUID:1\n\
                  RECURRENCE-ID;RANGE=THISANDFUTURE:21900102T000000Z\n\
                  DTSTART;TZID=Australia/Sydney:21900102T000000\nDURATION:P90000W";
    let excluded = "DTSTART;TZID=Europe/Paris:19900101T000000\nDURATION:P9000W\n\
                    EXRULE:FREQ=SECONDLY\nRRULE:FREQ=DAILY";
    for (name, lines) in [("hors de la fenêtre", missed), ("exclues", excluded)] {
        let mut budget = Budget::default();
        let start = Instant::now();
        let found = count(&event(lines), &day, &mut budget);
        println!("dates {name} : {:?}, {found:?}", start.elapsed());
        assert!(budget.is_exhausted());
    }
}
