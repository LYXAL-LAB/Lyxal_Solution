// SPDX-License-Identifier: AGPL-3.0-only

//! Agenda quelconque développé sur une fenêtre : ni panique, ni dépassement du budget, et les
//! trois calculs (occurrences, recouvrement, bornes) s'accordent. Les quatre premiers octets
//! choisissent la fenêtre.
#![no_main]

use jiff::Timestamp;
use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, ComponentKind},
    recur::{expand, expand_alarms, overlaps, series_bounds, Overlap, Window},
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};

const OCCURRENCES: u32 = 500;

fuzz_target!(|data: &[u8]| {
    let [year, day, length, zone, text @ ..] = data else {
        return;
    };
    let Ok(parsed) = parse_calendar(text, &Limits::default()) else {
        return;
    };
    let calendar = parsed.value;
    let names = ["UTC", "Europe/Paris", "America/St_Johns", "Pacific/Apia"];
    let default = Zone::iana(names[usize::from(zone % 4)]).expect("fuseau connu");
    let zones = ZoneResolver::for_calendar(&calendar, &default);
    let start = (i64::from(*year) - 70) * 31_556_952 + i64::from(*day) * 86_400;
    let window = Window {
        start: (year % 8 != 0).then(|| Timestamp::from_second(start).expect("date permise")),
        end: Timestamp::from_second(start + i64::from(*length) * 90_000).expect("date permise"),
    };

    let mut budget = Budget::new(200_000, OCCURRENCES);
    let found = expand(&calendar, &window, &zones, &mut budget);
    assert!(found.occurrences.len() <= OCCURRENCES as usize);
    for pair in found.occurrences.windows(2) {
        assert!(pair[0].start.timestamp <= pair[1].start.timestamp, "ordre");
    }

    let bounds = series_bounds(&calendar, &zones, &mut Budget::new(200_000, OCCURRENCES));
    for occurrence in &found.occurrences {
        assert!(occurrence.start.timestamp <= occurrence.end.timestamp);
        assert!(
            occurrence.start.timestamp >= bounds.first,
            "avant les bornes"
        );
        assert!(
            bounds
                .last
                .is_none_or(|last| occurrence.end.timestamp <= last),
            "après les bornes"
        );
    }

    let answer = overlaps(
        &calendar,
        &window,
        &zones,
        &mut Budget::new(200_000, OCCURRENCES),
    );
    let events_only = calendar.top_level().all(|(_, component)| {
        matches!(
            component.kind(),
            ComponentKind::VEvent | ComponentKind::VTimeZone
        )
    });
    if events_only && found.complete && answer != Overlap::Unknown {
        assert_eq!(answer == Overlap::Yes, !found.occurrences.is_empty());
    }

    let alarms = expand_alarms(
        &calendar,
        &window,
        &zones,
        &mut Budget::new(200_000, OCCURRENCES),
    );
    for alarm in &alarms.alarms {
        assert!(alarm.trigger < window.end);
        assert!(window.start.is_none_or(|start| alarm.trigger >= start));
    }
});
