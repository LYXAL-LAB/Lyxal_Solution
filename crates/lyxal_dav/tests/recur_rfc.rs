// SPDX-License-Identifier: AGPL-3.0-only

//! Exemples de la RFC 5545 §3.8.5.3, date par date, et de la RFC 7529 §4.3.

mod common;

use common::{event, expanded, kinds, starts, window};
use jiff::civil;
use lyxal_dav::{recur::Window, DiagnosticKind};

/// Dates écrites `1997 EDT 9:2-11 10:1,3-9/2` : année, décalage, puis mois et jours.
fn dates(text: &str) -> Vec<(civil::Date, i32)> {
    let mut found = Vec::new();
    let (mut year, mut offset) = (0, 0);
    for word in text.split_whitespace() {
        match word {
            "EDT" => offset = -4,
            "EST" => offset = -5,
            _ => match word.split_once(':') {
                None => year = word.parse().unwrap(),
                Some((month, days)) => {
                    for part in days.split(',') {
                        let (range, step) = part.split_once('/').unwrap_or((part, "1"));
                        let (from, to) = range.split_once('-').unwrap_or((range, range));
                        let (from, to): (i8, i8) = (from.parse().unwrap(), to.parse().unwrap());
                        for day in (from..=to).step_by(step.parse().unwrap()) {
                            let date = civil::date(year, month.parse().unwrap(), day);
                            found.push((date, offset * 3_600));
                        }
                    }
                }
            },
        }
    }
    found
}

/// Développe `rules` et compare. `...` à la fin de `expected` : la série continue.
fn check(start: &str, rules: &[&str], expected: &str) {
    let (expected, endless) = match expected.strip_suffix("...") {
        Some(text) => (dates(text), true),
        None => (dates(expected), false),
    };
    for rule in rules {
        let calendar = event(&format!(
            "DTSTART;TZID=America/New_York:{start}\nRRULE:{rule}"
        ));
        let last = expected.last().unwrap().0;
        let end = if endless {
            last.tomorrow().unwrap()
        } else {
            civil::date(2100, 1, 1)
        };
        let window = Window {
            start: None,
            end: end.to_zoned(jiff::tz::TimeZone::UTC).unwrap().timestamp(),
        };
        let expansion = expanded(&calendar, &window);
        assert!(expansion.complete, "{rule}");
        assert!(expansion.diagnostics.is_empty(), "{rule}");
        let found: Vec<_> = expansion
            .occurrences
            .iter()
            .map(|occurrence| {
                let start = &occurrence.start;
                assert_eq!(start.local.time(), civil::time(9, 0, 0, 0), "{rule}");
                let local = start.local.to_zoned(jiff::tz::TimeZone::UTC).unwrap();
                let offset = local.timestamp().as_second() - start.timestamp.as_second();
                (start.local.date(), i32::try_from(offset).unwrap())
            })
            .collect();
        assert_eq!(found, expected, "{rule}");
    }
}

#[test]
fn daily() {
    let start = "19970902T090000";
    check(start, &["FREQ=DAILY;COUNT=10"], "1997 EDT 9:2-11");
    check(
        start,
        &["FREQ=DAILY;UNTIL=19971224T000000Z"],
        "1997 EDT 9:2-30 10:1-25 EST 10:26-31 11:1-30 12:1-23",
    );
    check(
        start,
        &["FREQ=DAILY;INTERVAL=2"],
        "1997 EDT 9:2-30/2 10:2-24/2 EST 10:26-30/2 11:1-29/2 12:1,3 ...",
    );
    check(
        start,
        &["FREQ=DAILY;INTERVAL=10;COUNT=5"],
        "1997 EDT 9:2,12,22 10:2,12",
    );
    check(
        "19980101T090000",
        &[
            "FREQ=YEARLY;UNTIL=20000131T140000Z;BYMONTH=1;BYDAY=SU,MO,TU,WE,TH,FR,SA",
            "FREQ=DAILY;UNTIL=20000131T140000Z;BYMONTH=1",
        ],
        "EST 1998 1:1-31 1999 1:1-31 2000 1:1-31",
    );
}

#[test]
fn weekly() {
    let start = "19970902T090000";
    check(
        start,
        &["FREQ=WEEKLY;COUNT=10"],
        "1997 EDT 9:2,9,16,23,30 10:7,14,21 EST 10:28 11:4",
    );
    check(
        start,
        &["FREQ=WEEKLY;UNTIL=19971224T000000Z"],
        "1997 EDT 9:2,9,16,23,30 10:7,14,21 EST 10:28 11:4,11,18,25 12:2,9,16,23",
    );
    check(
        start,
        &["FREQ=WEEKLY;INTERVAL=2;WKST=SU"],
        "1997 EDT 9:2,16,30 10:14 EST 10:28 11:11,25 12:9,23 1998 1:6,20 2:3,17 ...",
    );
    check(
        start,
        &[
            "FREQ=WEEKLY;UNTIL=19971007T000000Z;WKST=SU;BYDAY=TU,TH",
            "FREQ=WEEKLY;COUNT=10;WKST=SU;BYDAY=TU,TH",
        ],
        "1997 EDT 9:2,4,9,11,16,18,23,25,30 10:2",
    );
    check(
        "19970901T090000",
        &["FREQ=WEEKLY;INTERVAL=2;UNTIL=19971224T000000Z;WKST=SU;BYDAY=MO,WE,FR"],
        "1997 EDT 9:1,3,5,15,17,19,29 10:1,3,13,15,17 \
         EST 10:27,29,31 11:10,12,14,24,26,28 12:8,10,12,22",
    );
    check(
        start,
        &["FREQ=WEEKLY;INTERVAL=2;COUNT=8;WKST=SU;BYDAY=TU,TH"],
        "1997 EDT 9:2,4,16,18,30 10:2,14,16",
    );
    check(
        "19970805T090000",
        &["FREQ=WEEKLY;INTERVAL=2;COUNT=4;BYDAY=TU,SU;WKST=MO"],
        "1997 EDT 8:5,10,19,24",
    );
    check(
        "19970805T090000",
        &["FREQ=WEEKLY;INTERVAL=2;COUNT=4;BYDAY=TU,SU;WKST=SU"],
        "1997 EDT 8:5,17,19,31",
    );
}

#[test]
fn monthly() {
    check(
        "19970905T090000",
        &["FREQ=MONTHLY;COUNT=10;BYDAY=1FR"],
        "1997 EDT 9:5 10:3 EST 11:7 12:5 1998 1:2 2:6 3:6 4:3 EDT 5:1 6:5",
    );
    check(
        "19970905T090000",
        &["FREQ=MONTHLY;UNTIL=19971224T000000Z;BYDAY=1FR"],
        "1997 EDT 9:5 10:3 EST 11:7 12:5",
    );
    check(
        "19970907T090000",
        &["FREQ=MONTHLY;INTERVAL=2;COUNT=10;BYDAY=1SU,-1SU"],
        "1997 EDT 9:7,28 EST 11:2,30 1998 1:4,25 3:1,29 EDT 5:3,31",
    );
    check(
        "19970922T090000",
        &["FREQ=MONTHLY;COUNT=6;BYDAY=-2MO"],
        "1997 EDT 9:22 10:20 EST 11:17 12:22 1998 1:19 2:16",
    );
    check(
        "19970928T090000",
        &["FREQ=MONTHLY;BYMONTHDAY=-3"],
        "1997 EDT 9:28 EST 10:29 11:28 12:29 1998 1:29 2:26 ...",
    );
    check(
        "19970902T090000",
        &["FREQ=MONTHLY;COUNT=10;BYMONTHDAY=2,15"],
        "1997 EDT 9:2,15 10:2,15 EST 11:2,15 12:2,15 1998 1:2,15",
    );
    check(
        "19970930T090000",
        &["FREQ=MONTHLY;COUNT=10;BYMONTHDAY=1,-1"],
        "1997 EDT 9:30 10:1 EST 10:31 11:1,30 12:1,31 1998 1:1,31 2:1",
    );
    check(
        "19970910T090000",
        &["FREQ=MONTHLY;INTERVAL=18;COUNT=10;BYMONTHDAY=10,11,12,13,14,15"],
        "1997 EDT 9:10-15 1999 EST 3:10-13",
    );
    check(
        "19970902T090000",
        &["FREQ=MONTHLY;INTERVAL=2;BYDAY=TU"],
        "1997 EDT 9:2,9,16,23,30 EST 11:4,11,18,25 1998 1:6,13,20,27 3:3,10,17,24,31 ...",
    );
    check(
        "19970913T090000",
        &["FREQ=MONTHLY;BYDAY=SA;BYMONTHDAY=7,8,9,10,11,12,13"],
        "1997 EDT 9:13 10:11 EST 11:8 12:13 1998 1:10 2:7 3:7 EDT 4:11 5:9 6:13 ...",
    );
    check(
        "19970904T090000",
        &["FREQ=MONTHLY;COUNT=3;BYDAY=TU,WE,TH;BYSETPOS=3"],
        "1997 EDT 9:4 10:7 EST 11:6",
    );
    check(
        "19970929T090000",
        &["FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-2"],
        "1997 EDT 9:29 EST 10:30 11:27 12:30 1998 1:29 2:26 3:30 ...",
    );
    check(
        "20070115T090000",
        &["FREQ=MONTHLY;BYMONTHDAY=15,30;COUNT=5"],
        "2007 EST 1:15,30 2:15 EDT 3:15,30",
    );
}

#[test]
fn yearly() {
    check(
        "19970610T090000",
        &["FREQ=YEARLY;COUNT=10;BYMONTH=6,7"],
        "EDT 1997 6:10 7:10 1998 6:10 7:10 1999 6:10 7:10 2000 6:10 7:10 2001 6:10 7:10",
    );
    check(
        "19970310T090000",
        &["FREQ=YEARLY;INTERVAL=2;COUNT=10;BYMONTH=1,2,3"],
        "EST 1997 3:10 1999 1:10 2:10 3:10 2001 1:10 2:10 3:10 2003 1:10 2:10 3:10",
    );
    check(
        "19970101T090000",
        &["FREQ=YEARLY;INTERVAL=3;COUNT=10;BYYEARDAY=1,100,200"],
        "1997 EST 1:1 EDT 4:10 7:19 2000 EST 1:1 EDT 4:9 7:18 \
         2003 EST 1:1 EDT 4:10 7:19 2006 EST 1:1",
    );
    check(
        "19970519T090000",
        &["FREQ=YEARLY;BYDAY=20MO"],
        "EDT 1997 5:19 1998 5:18 1999 5:17 ...",
    );
    check(
        "19970512T090000",
        &["FREQ=YEARLY;BYWEEKNO=20;BYDAY=MO"],
        "EDT 1997 5:12 1998 5:11 1999 5:17 ...",
    );
    check(
        "19970313T090000",
        &["FREQ=YEARLY;BYMONTH=3;BYDAY=TH"],
        "EST 1997 3:13,20,27 1998 3:5,12,19,26 1999 3:4,11,18,25 ...",
    );
    check(
        "19970605T090000",
        &["FREQ=YEARLY;BYDAY=TH;BYMONTH=6,7,8"],
        "EDT 1997 6:5,12,19,26 7:3,10,17,24,31 8:7,14,21,28 \
         1998 6:4,11,18,25 7:2,9,16,23,30 8:6,13,20,27 \
         1999 6:3,10,17,24 7:1,8,15,22,29 8:5,12,19,26 ...",
    );
    check(
        "19961105T090000",
        &["FREQ=YEARLY;INTERVAL=4;BYMONTH=11;BYDAY=TU;BYMONTHDAY=2,3,4,5,6,7,8"],
        "EST 1996 11:5 2000 11:7 2004 11:2 ...",
    );
    // Hors des exemples : avec `BYMONTH`, un rang se compte dans le mois, même filtré.
    check(
        "19830214T090000",
        &["FREQ=YEARLY;BYMONTH=2;BYYEARDAY=45;BYDAY=-3MO;COUNT=3"],
        "EST 1983 2:14 1994 2:14 2000 2:14",
    );
}

#[test]
fn friday_the_thirteenth() {
    // Le début n'est pas un vendredi 13 : `EXDATE` le retire.
    let calendar = event(
        "DTSTART;TZID=America/New_York:19970902T090000\n\
         EXDATE;TZID=America/New_York:19970902T090000\n\
         RRULE:FREQ=MONTHLY;BYDAY=FR;BYMONTHDAY=13",
    );
    let window = window("", "2000-10-14T00:00:00Z");
    assert_eq!(
        starts(&calendar, &window),
        [
            "1998-02-13T09:00",
            "1998-03-13T09:00",
            "1998-11-13T09:00",
            "1999-08-13T09:00",
            "2000-10-13T09:00"
        ]
    );
    let found = kinds(&expanded(&calendar, &window));
    assert_eq!(found, [DiagnosticKind::StartOutsideRule]);
}

#[test]
fn within_a_day() {
    let times = |rule: &str, end: &str| -> Vec<String> {
        let calendar = event(&format!(
            "DTSTART;TZID=America/New_York:19970902T090000\nRRULE:{rule}"
        ));
        starts(&calendar, &window("", end))
            .iter()
            .map(|start| start.strip_prefix("1997-09-0").unwrap().to_string())
            .collect()
    };
    let far = "2100-01-01T00:00:00Z";
    assert_eq!(
        // La norme écrit 17:00 UTC pour « 17 h » : lue telle quelle, la règle s'arrête à 13 h
        // locales (erratum 3883). Avec la fin voulue, 21:00 UTC, elle donne ses trois dates.
        times("FREQ=HOURLY;INTERVAL=3;UNTIL=19970902T170000Z", far),
        ["2T09:00", "2T12:00"]
    );
    assert_eq!(
        times("FREQ=HOURLY;INTERVAL=3;UNTIL=19970902T210000Z", far),
        ["2T09:00", "2T12:00", "2T15:00"]
    );
    assert_eq!(
        times("FREQ=MINUTELY;INTERVAL=15;COUNT=6", far),
        ["2T09:00", "2T09:15", "2T09:30", "2T09:45", "2T10:00", "2T10:15"]
    );
    assert_eq!(
        times("FREQ=MINUTELY;INTERVAL=90;COUNT=4", far),
        ["2T09:00", "2T10:30", "2T12:00", "2T13:30"]
    );
    let expected: Vec<String> = (2..=3)
        .flat_map(|day| (9..=16).map(move |hour| (day, hour)))
        .flat_map(|(day, hour)| [0, 20, 40].map(|minute| format!("{day}T{hour:02}:{minute:02}")))
        .collect();
    for rule in [
        "FREQ=DAILY;BYHOUR=9,10,11,12,13,14,15,16;BYMINUTE=0,20,40",
        "FREQ=MINUTELY;INTERVAL=20;BYHOUR=9,10,11,12,13,14,15,16",
    ] {
        assert_eq!(times(rule, "1997-09-04T06:00:00Z"), expected, "{rule}");
    }
}

/// RFC 7529 §4.3.4, et les deux autres valeurs de `SKIP`.
#[test]
fn days_missing_from_a_month() {
    let dates = |rule: &str, end: &str| {
        let calendar = event(&format!("DTSTART;VALUE=DATE:20120229\nRRULE:{rule}"));
        starts(&calendar, &window("", end))
    };
    let end = "2017-06-01T00:00:00Z";
    assert_eq!(
        dates("RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=FORWARD", end),
        [
            "2012-02-29",
            "2013-03-01",
            "2014-03-01",
            "2015-03-01",
            "2016-02-29",
            "2017-03-01"
        ]
    );
    assert_eq!(
        dates("RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=BACKWARD", end),
        [
            "2012-02-29",
            "2013-02-28",
            "2014-02-28",
            "2015-02-28",
            "2016-02-29",
            "2017-02-28"
        ]
    );
    for rule in ["FREQ=YEARLY", "RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=OMIT"] {
        assert_eq!(dates(rule, end), ["2012-02-29", "2016-02-29"]);
    }
    let monthly = |skip: &str| {
        let calendar = event(&format!(
            "DTSTART;VALUE=DATE:20140131\nRRULE:RSCALE=GREGORIAN;FREQ=MONTHLY;SKIP={skip};COUNT=4"
        ));
        starts(&calendar, &window("", end))
    };
    assert_eq!(
        monthly("OMIT"),
        ["2014-01-31", "2014-03-31", "2014-05-31", "2014-07-31"]
    );
    assert_eq!(
        monthly("BACKWARD"),
        ["2014-01-31", "2014-02-28", "2014-03-31", "2014-04-30"]
    );
    assert_eq!(
        monthly("FORWARD"),
        ["2014-01-31", "2014-03-01", "2014-03-31", "2014-05-01"]
    );
}

/// Le 1ᵉʳ mars vient du 29 février et du mois de mars : une seule fois, dans l'ordre des heures.
#[test]
fn a_day_carried_over_meets_the_next_month() {
    let calendar = event(
        "DTSTART:20260128T000000Z\nRRULE:RSCALE=GREGORIAN;FREQ=MONTHLY;SKIP=FORWARD;\
         BYMONTHDAY=1,29;BYHOUR=0,3;COUNT=9",
    );
    assert_eq!(
        starts(&calendar, &window("", "2030-01-01T00:00:00Z")),
        [
            "2026-01-28T00:00",
            "2026-01-29T00:00",
            "2026-01-29T03:00",
            "2026-02-01T00:00",
            "2026-02-01T03:00",
            "2026-03-01T00:00",
            "2026-03-01T03:00",
            "2026-03-29T00:00",
            "2026-03-29T03:00"
        ]
    );
}

/// RFC 7529 §4.3.1 à §4.3.3 : calendriers non grégoriens, début seul.
#[test]
fn other_calendars_keep_their_start_only() {
    for rule in [
        "RSCALE=CHINESE;FREQ=YEARLY",
        "RSCALE=ETHIOPIC;FREQ=MONTHLY;BYMONTH=13",
        "RSCALE=HEBREW;FREQ=YEARLY;BYMONTH=5L;BYMONTHDAY=8;SKIP=FORWARD",
    ] {
        let calendar = event(&format!("DTSTART;VALUE=DATE:20130210\nRRULE:{rule}"));
        let expansion = expanded(&calendar, &window("", "2030-01-01T00:00:00Z"));
        assert_eq!(expansion.occurrences.len(), 1, "{rule}");
        assert_eq!(kinds(&expansion), [DiagnosticKind::UnsupportedScale]);
    }
}
