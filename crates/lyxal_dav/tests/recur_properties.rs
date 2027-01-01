// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés du calcul par fenêtre, tirées au sort, et écriture d'un `VTIMEZONE`.

mod common;

use common::{calendar, event};
use jiff::{civil, tz::TimeZoneDatabase, Timestamp};
use lyxal_dav::{
    ical::{parse_calendar, write_calendar, Calendar, ComponentDraft},
    recur::{expand, overlaps, series_bounds, Occurrence, Overlap, Window},
    tz::{time_zone_component, Zone, ZoneOrigin, ZoneResolver},
    Budget, Limits,
};
use proptest::{collection::vec, option, prelude::*, sample::select};

/// Règles de toutes les fréquences ; peu dense, pour que l'énumération entière tienne.
fn rule() -> impl Strategy<Value = String> {
    let list =
        |values: Vec<&'static str>| vec(select(values), 1..4).prop_map(|values| values.join(","));
    let days = || list(vec!["MO", "TU", "WE", "TH", "FR", "SA", "SU"]);
    let ranked = || {
        list(vec![
            "MO", "1TU", "-1WE", "2TH", "-2FR", "5SA", "SU", "20MO", "-53SU", "3MO",
        ])
    };
    let month = || list(vec!["1", "2", "3", "6", "10", "11", "12"]);
    let month_day = || list(vec!["1", "7", "13", "29", "30", "31", "-1", "-5", "-31"]);
    let year_day = || list(vec!["1", "60", "100", "366", "-1", "-366", "-200"]);
    let week = || list(vec!["1", "20", "52", "53", "-1", "-53"]);
    let position = || list(vec!["1", "2", "3", "-1", "-2", "7"]);
    let part = |name: &'static str, values: BoxedStrategy<String>| {
        option::weighted(
            0.35,
            values.prop_map(move |values| format!(";{name}={values}")),
        )
        .prop_map(Option::unwrap_or_default)
    };
    let hours = || list(vec!["0", "2", "3", "9", "23"]);
    let minutes = || list(vec!["0", "30", "59"]);
    let yearly = (
        part("BYMONTH", month().boxed()),
        part("BYMONTHDAY", month_day().boxed()),
        part("BYDAY", ranked().boxed()),
        part("BYYEARDAY", year_day().boxed()),
        part("BYWEEKNO", week().boxed()),
        part("BYHOUR", hours().boxed()),
    )
        .prop_map(|(a, b, c, d, e, f)| format!("FREQ=YEARLY{a}{b}{c}{d}{e}{f}"));
    let monthly = (
        part("BYMONTH", month().boxed()),
        part("BYMONTHDAY", month_day().boxed()),
        part("BYDAY", ranked().boxed()),
        part("BYHOUR", hours().boxed()),
    )
        .prop_map(|(a, b, c, d)| format!("FREQ=MONTHLY{a}{b}{c}{d}"));
    let shorter = (
        select(vec!["WEEKLY", "DAILY"]),
        part("BYMONTH", month().boxed()),
        part("BYDAY", days().boxed()),
        part("BYHOUR", hours().boxed()),
        part("BYMINUTE", minutes().boxed()),
    )
        .prop_map(|(freq, a, b, c, d)| format!("FREQ={freq}{a}{b}{c}{d}"));
    let short = (
        select(vec!["HOURLY", "MINUTELY"]),
        month(),
        month_day(),
        hours(),
        part("BYMINUTE", minutes().boxed()),
    )
        .prop_map(|(freq, a, b, c, d)| {
            let minutes = if freq == "MINUTELY" {
                ";BYMINUTE=0,7"
            } else {
                &d
            };
            format!("FREQ={freq};BYMONTH={a};BYMONTHDAY={b};BYHOUR={c}{minutes}")
        });
    (
        prop_oneof![yearly, monthly, shorter, short],
        select(vec![
            "",
            ";INTERVAL=2",
            ";INTERVAL=3",
            ";INTERVAL=7",
            ";INTERVAL=25",
            ";INTERVAL=4294967295",
        ]),
        select(vec!["", ";WKST=SU", ";WKST=TH"]),
        part("BYSETPOS", position().boxed()),
        select(vec![
            "",
            "",
            ";COUNT=1",
            ";COUNT=40",
            ";COUNT=4294967295",
            ";UNTIL=20050101",
            ";UNTIL=20080701T100000Z",
        ]),
        select(vec![
            "",
            "",
            ";RSCALE=GREGORIAN;SKIP=FORWARD",
            ";RSCALE=GREGORIAN;SKIP=BACKWARD",
        ]),
    )
        .prop_map(|(rule, a, b, c, d, e)| format!("{rule}{a}{b}{c}{d}{e}"))
}

const CUSTOM: &str = "BEGIN:VTIMEZONE\nTZID:Propre\n\
     BEGIN:STANDARD\nDTSTART:16011028T030000\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10\n\
     TZOFFSETFROM:+0200\nTZOFFSETTO:+0100\nEND:STANDARD\n\
     BEGIN:DAYLIGHT\nDTSTART:16010325T020000\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=3\n\
     TZOFFSETFROM:+0100\nTZOFFSETTO:+0200\nEND:DAYLIGHT\nEND:VTIMEZONE\n";

/// Série quelconque : fuseau, durée, dates retirées et ajoutées, exceptions.
fn series() -> impl Strategy<Value = String> {
    let start = (
        2000..2006i16,
        1..=12i8,
        1..=31i8,
        select(vec![0i8, 2, 9, 23]),
    )
        .prop_filter_map("date", |(year, month, day, hour)| {
            Some(civil::Date::new(year, month, day).ok()?.at(hour, 30, 0, 0))
        });
    let zone = select(vec![
        ";TZID=Europe/Paris:",
        ";TZID=America/New_York:",
        ";TZID=Australia/Lord_Howe:",
        ";TZID=Propre:",
        ";TZID=Inconnu:",
        "Z",
        ":",
        ";VALUE=DATE:",
    ]);
    let length = select(vec![
        "",
        "DURATION:PT1H\n",
        "DURATION:P3D\n",
        "DURATION:P1DT12H\n",
        "DURATION:P1DT4294967295H4294967295M\n",
    ]);
    let shift = (-40..40i64, any::<bool>());
    (
        start,
        zone,
        length,
        vec(rule(), 0..3),
        vec(shift, 0..3),
        0..400i64,
        any::<bool>(),
    )
        .prop_map(|(start, zone, length, rules, shifts, extra, exclude)| {
            let write = |name: &str, params: &str, at: civil::DateTime| match zone {
                "Z" => format!("{name}{params}:{}Z\n", at.strftime("%Y%m%dT%H%M%S")),
                ";VALUE=DATE:" => format!("{name}{params}{zone}{}\n", at.strftime("%Y%m%d")),
                _ => format!("{name}{params}{zone}{}\n", at.strftime("%Y%m%dT%H%M%S")),
            };
            let day = |days: i64| start.checked_add(jiff::Span::new().days(days)).unwrap();
            let mut text = format!(
                "BEGIN:VEVENT\nUID:1\n{}{length}",
                write("DTSTART", "", start)
            );
            for rule in &rules {
                text.push_str(&format!("RRULE:{rule}\n"));
            }
            text.push_str(&write("RDATE", "", day(extra)));
            if exclude {
                text.push_str(&write("EXDATE", "", start));
            }
            text.push_str("END:VEVENT\n");
            for (index, (shift, following)) in shifts.into_iter().enumerate() {
                let origin = day(7 * i64::try_from(index).unwrap());
                let range = if following {
                    ";RANGE=THISANDFUTURE"
                } else {
                    ""
                };
                let moved = origin
                    .checked_add(jiff::Span::new().hours(shift * 5))
                    .unwrap();
                text.push_str(&format!(
                    "BEGIN:VEVENT\nUID:1\n{}{}DURATION:PT5H\nEND:VEVENT\n",
                    write("RECURRENCE-ID", range, origin),
                    write("DTSTART", "", moved)
                ));
            }
            format!("{CUSTOM}{text}")
        })
}

fn found(calendar: &Calendar, window: &Window) -> Option<Vec<Occurrence>> {
    let zones = ZoneResolver::for_calendar(calendar, &common::paris());
    let mut budget = Budget::new(5_000_000, 100_000);
    let expansion = expand(calendar, window, &zones, &mut budget);
    expansion.complete.then_some(expansion.occurrences)
}

fn meets(occurrence: &Occurrence, window: &Window) -> bool {
    let (start, end) = (occurrence.start.timestamp, occurrence.end.timestamp);
    let from = window.start.unwrap_or(Timestamp::MIN);
    if end > start {
        end > from && start < window.end
    } else {
        start >= from && start < window.end
    }
}

fn instant(day: i64, second: i64) -> Timestamp {
    let origin = common::at("2000-01-01T00:00:00Z").as_second();
    Timestamp::from_second(origin + day * 86_400 + second).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(
        std::env::var("PROPTEST_CASES").ok().and_then(|n| n.parse().ok()).unwrap_or(400)
    ))]

    /// 4 : une fenêtre rend ce que donnerait l'énumération entière ; 5 : tout est dans les bornes ;
    /// 6 : deux moitiés font la fenêtre entière.
    #[test]
    fn windows_agree_with_the_whole_series(
        text in series(),
        first in 0..4_000i64,
        length in prop_oneof![0..3i64, 20..60i64, 300..800i64],
        cut in 0.0..1.0f64,
        second in 0..86_400i64,
    ) {
        let calendar = calendar(&text);
        let window = Window {
            start: Some(instant(first, second)),
            end: instant(first + length, second + 3_600),
        };
        let everything = Window { start: None, end: window.end };
        let Some(whole) = found(&calendar, &everything) else {
            // Plus de 3 000 dates : rien à comparer.
            return Ok(());
        };
        let expected: Vec<_> = whole.iter().filter(|o| meets(o, &window)).cloned().collect();
        let part = found(&calendar, &window).unwrap();
        prop_assert_eq!(&part, &expected);

        let zones = ZoneResolver::for_calendar(&calendar, &common::paris());
        let answer = overlaps(&calendar, &window, &zones, &mut Budget::default());
        prop_assert_eq!(answer == Overlap::Yes, !expected.is_empty());

        // Bornes : quel que soit le fuseau du lecteur.
        for zone in ["Pacific/Kiritimati", "Etc/GMT+12", "Europe/Paris"] {
            let zones = ZoneResolver::for_calendar(&calendar, &Zone::iana(zone).unwrap());
            let mut budget = Budget::new(5_000_000, 100_000);
            let bounds = series_bounds(&calendar, &zones, &mut budget);
            let far = Window { start: None, end: common::at("2040-01-01T00:00:00Z") };
            for occurrence in expand(&calendar, &far, &zones, &mut budget).occurrences {
                prop_assert!(occurrence.start.timestamp >= bounds.first);
                prop_assert!(bounds.last.is_none_or(|last| occurrence.end.timestamp <= last));
            }
        }

        let middle = instant(first, second + (cut * 86_400.0 * length as f64) as i64);
        let left = found(&calendar, &Window { start: window.start, end: middle }).unwrap();
        let right = found(&calendar, &Window { start: Some(middle), end: window.end }).unwrap();
        let mut union = left;
        for occurrence in right {
            if !union.contains(&occurrence) {
                union.push(occurrence);
            }
        }
        prop_assert_eq!(union.len(), part.len());
        prop_assert!(part.iter().all(|occurrence| union.contains(occurrence)));
    }

    /// Un texte quelconque dans une règle : ni panique, ni oubli du début.
    #[test]
    fn any_text_as_a_rule(rule in "[A-Z=;,0-9+-]{0,60}") {
        let calendar = event(&format!("DTSTART:20260101T090000Z\nRRULE:FREQ=DAILY;{rule}"));
        let window = common::window("", "2027-01-01T00:00:00Z");
        let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
        let mut budget = Budget::new(100_000, 1_000);
        prop_assert!(!expand(&calendar, &window, &zones, &mut budget).occurrences.is_empty());
    }
}

/// Écrit le fuseau sous un nom inconnu, le relit et compare chaque décalage à la base IANA.
fn round_trip(name: &str, first: i16, last: Option<i16>, checked: std::ops::Range<i16>) {
    let zone = TimeZoneDatabase::bundled().get(name).unwrap();
    let new_year = |year: i16| {
        let date = civil::date(year, 1, 1).to_zoned(jiff::tz::TimeZone::UTC);
        date.unwrap().timestamp()
    };
    let component = time_zone_component("Essai écrit", &zone, new_year(first), last.map(new_year));
    let mut draft = ComponentDraft::calendar("-//Lyxal//Essai//FR");
    draft.children.push(component);
    let text = write_calendar(&draft, &Limits::default()).unwrap();
    assert!(text.contains("BEGIN:STANDARD"), "{name}");
    let calendar = parse_calendar(text.as_bytes(), &Limits::default()).unwrap();
    assert!(calendar.diagnostics.is_empty(), "{name}");
    let zones = ZoneResolver::for_calendar(&calendar.value, &Zone::Utc);
    let read = zones.resolve("Essai écrit", &mut Budget::default());
    assert_eq!(read.origin, ZoneOrigin::File, "{name}\n{text}");
    // Une heure locale sur sept, sur toute la période.
    let mut events = String::new();
    let mut expected = Vec::new();
    let from = new_year(checked.start).as_second();
    let to = new_year(checked.end).as_second();
    for at in (from..to).step_by(3_600 * 24 * 7 + 3_600) {
        let local = zone.to_datetime(Timestamp::from_second(at).unwrap());
        let ambiguous = zone.to_ambiguous_timestamp(local);
        expected.push(ambiguous.compatible().unwrap());
        events.push_str(&format!(
            "RDATE;TZID=Essai écrit:{}\r\n",
            local.strftime("%Y%m%dT%H%M%S")
        ));
    }
    let body = format!(
        "BEGIN:VEVENT\r\nUID:1\r\nDTSTART;TZID=Essai écrit:{}\r\n{events}END:VEVENT\r\nEND:VCALENDAR",
        zone.to_datetime(expected[0]).strftime("%Y%m%dT%H%M%S")
    );
    let text = text.replace("END:VCALENDAR", &body);
    let calendar = parse_calendar(text.as_bytes(), &Limits::default()).unwrap();
    let everything = Window {
        start: None,
        end: common::at("2200-01-01T00:00:00Z"),
    };
    let found = found(&calendar.value, &everything).unwrap();
    let found: Vec<_> = found.iter().map(|o| o.start.timestamp).collect();
    expected.dedup();
    assert_eq!(found, expected, "{name}");
}

#[test]
fn every_zone_is_written_and_read_back() {
    let names: Vec<String> = TimeZoneDatabase::bundled()
        .available()
        .map(|name| name.to_string())
        .collect();
    assert!(names.len() > 400);
    for name in names {
        round_trip(&name, 2020, Some(2030), 2020..2030);
        round_trip(&name, 1995, None, 1995..2050);
    }
}

#[test]
fn a_regular_zone_is_written_with_two_rules() {
    let zone = TimeZoneDatabase::bundled().get("Europe/Paris").unwrap();
    let first = common::at("2026-01-01T00:00:00Z");
    let write = |last| {
        let mut draft = ComponentDraft::calendar("-//Lyxal//Essai//FR");
        let component = time_zone_component("Europe/Paris", &zone, first, last);
        draft.children.push(component);
        write_calendar(&draft, &Limits::default()).unwrap()
    };
    let open = write(None);
    assert_eq!(open.matches("BEGIN:STANDARD").count(), 1, "{open}");
    assert_eq!(open.matches("BEGIN:DAYLIGHT").count(), 1);
    assert!(open.contains("RRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\n"));
    assert!(open.contains("RRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\n"));
    let short = write(Some(common::at("2026-01-02T00:00:00Z")));
    assert!(!short.contains("RRULE") && short.len() < 500, "{short}");
}
