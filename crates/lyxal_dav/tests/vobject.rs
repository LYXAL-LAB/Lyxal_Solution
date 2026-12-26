// SPDX-License-Identifier: AGPL-3.0-only

//! Comportements attendus des essais de sabre/vobject (commit `07b55f4`, BSD-3-Clause,
//! `LICENSES/BSD-3-Clause-vobject.txt`), repris avec notre propre code : séries, occurrences
//! déplacées, présence dans une fenêtre, fuseaux et cartes. Chaque écart est écrit avec sa raison ;
//! la norme l'emporte.

mod common;

use common::{at, calendar, event, kinds, window};
use lyxal_dav::{
    ical::{self, parse_calendar, Calendar},
    recur::{expand, expand_alarms, overlaps, Expansion, Overlap},
    tz::{Zone, ZoneOrigin, ZoneResolver},
    vcard::{parse_vcards_import, Property, Vcard, VcardVersion},
    Budget,
    DiagnosticKind::{InvalidLine, InvalidRule, StartOutsideRule, UnusualRule},
    Limits,
};

const FAR: &str = "2100-01-01T00:00:00Z";

fn found(calendar: &Calendar, zone: &str, from: &str, to: &str) -> Expansion {
    let zones = ZoneResolver::for_calendar(calendar, &Zone::iana(zone).unwrap());
    expand(calendar, &window(from, to), &zones, &mut Budget::default())
}

/// Débuts locaux, `20260131T100000`.
fn local(expansion: &Expansion) -> Vec<String> {
    let shown = |start: jiff::civil::DateTime| start.strftime("%Y%m%dT%H%M%S").to_string();
    let starts = expansion.occurrences.iter();
    starts.map(|found| shown(found.start.local)).collect()
}

/// `20260131T100000` en `2026-01-31T10:00:00Z`.
fn instant(text: &str) -> String {
    let (day, time) = text.split_once('T').unwrap();
    let (year, month, day) = (&day[..4], &day[4..6], &day[6..]);
    format!(
        "{year}-{month}-{day}T{}:{}:{}Z",
        &time[..2],
        &time[2..4],
        &time[4..]
    )
}

/// Écarts de `rules` : ce que Lyxal trouve, et la règle de la RFC 5545 §3.3.10 suivie.
const OTHER_READINGS: &[(&str, &str)] = &[
    // Heure sautée le 26 mars 2023 : l'occurrence existe, à l'heure d'après (sabre l'oublie).
    (
        "testWeeklyByDayByHourOnDstTransition",
        "20230311T020000 20230311T140000 20230312T020000 20230312T140000 20230325T020000 \
         20230325T140000 20230326T030000 20230326T140000 20230408T020000 20230408T140000 \
         20230409T020000",
    ),
    // Le 366e jour avant la fin n'existe que les années bissextiles (sabre prend le 365e).
    (
        "testYearlyByYearDayMaxNegative",
        "20010101T145311 20040101T145311 20080101T145311 20120101T145311 20160101T145311 \
         20200101T145311 20240101T145311 20280101T145311",
    ),
    // 2012 a 52 semaines ISO : la vingtième avant la fin est la 33e, du 13 au 19 août (sabre
    // compte une semaine de trop).
    (
        "testNegativeValidByWeekNo",
        "20110902T000000 20120814T000000 20120817T000000 20130813T000000 20130816T000000 \
         20140812T000000 20140815T000000 20150818T000000 20150821T000000 20160816T000000 \
         20160819T000000 20170815T000000",
    ),
    // Parties que la norme interdit avec `DAILY` : appliquées et signalées (sabre les ignore).
    ("testIgnoredStuff", "20140802T001500 20150101T000101"),
];

#[test]
fn rules() {
    let mut read = 0;
    let file = include_str!("fixtures/vobject/rules.txt");
    for line in file.lines().filter(|line| !line.starts_with('#')) {
        let parts: Vec<&str> = line.split(' ').collect();
        let [name, zone, start, from, rule, sign, dates @ ..] = parts.as_slice() else {
            panic!("{line}");
        };
        let calendar = event(&format!("DTSTART;TZID={zone}:{start}\nRRULE:{rule}"));
        let from = if *from == "-" {
            String::new()
        } else {
            instant(from)
        };
        let expansion = found(&calendar, zone, &from, FAR);
        let (got, noticed) = (local(&expansion), kinds(&expansion));
        read += 1;
        if *sign == "!" {
            // Sabre refuse le fichier ; Lyxal garde le début et signale la règle.
            if *name == "testUnsupportedPart" {
                assert_eq!(noticed, [UnusualRule], "partie inconnue passée");
                assert!(got.len() > 1);
            } else {
                assert_eq!(noticed, [InvalidRule], "{line}");
                let after = !from.is_empty() && at(&from) > at(&instant(start));
                assert_eq!(got.len(), usize::from(!after), "{line}");
            }
            continue;
        }
        let other = OTHER_READINGS.iter().find(|(other, _)| other == name);
        let expected = other.map_or(dates.to_vec(), |(_, dates)| dates.split(' ').collect());
        let finite = rule.contains("COUNT") || rule.contains("UNTIL");
        assert!(expansion.complete || !finite, "{line}");
        let shown = if finite || expected.is_empty() {
            got.len()
        } else {
            expected.len()
        };
        assert_eq!(got.get(..shown).unwrap_or(&got), expected, "{line}");
        let known = |kind| matches!(kind, &StartOutsideRule | &UnusualRule);
        assert!(noticed.iter().all(known), "{line} : {noticed:?}");
    }
    assert_eq!(read, 93, "cas relevés dans RRuleIteratorTest.php");
}

/// Occurrences déplacées, retirées ou ajoutées (`Recur/EventIterator`, `VCalendarTest.php`).
/// Une ligne `lignes de l'événement principal / occurrence / occurrence…`.
#[test]
fn series_with_exceptions() {
    let cases: &[(&str, &str, &str, &str, &str, &str)] = &[
        (
            "ByMonthInDaily",
            "UTC",
            "DTSTART:20070925T160000Z\nDTEND:20070925T183000Z\nRRULE:FREQ=DAILY;BYMONTH=9,10;BYDAY=SU",
            "2013-09-28T00:00:00Z",
            "2014-09-11T00:00:00Z",
            "20130929T160000 20131006T160000 20131013T160000 20131020T160000 20131027T160000 \
             20140907T160000",
        ),
        (
            "BySetPosHang",
            "Europe/Copenhagen",
            "DTSTART;TZID=Europe/Copenhagen:20150101T170000\nRRULE:FREQ=MONTHLY;BYDAY=TH;BYSETPOS=-2",
            "2015-01-01T00:00:00Z",
            "2016-01-01T00:00:00Z",
            "20150101T170000 20150122T170000 20150219T170000 20150319T170000 20150423T170000 \
             20150521T170000 20150618T170000 20150723T170000 20150820T170000 20150917T170000 \
             20151022T170000 20151119T170000 20151224T170000",
        ),
        (
            "ExpandFloatingTimes",
            "Europe/Berlin",
            "DTSTART:20150109T090000\nDTEND:20150109T100000\n\
             RRULE:FREQ=WEEKLY;INTERVAL=1;UNTIL=20191002T070000Z;BYDAY=FR",
            "2015-01-01T00:00:00Z",
            "2015-01-31T00:00:00Z",
            "20150109T090000 20150116T090000 20150123T090000 20150130T090000",
        ),
        (
            "HandleRDateExpand (fin avant le début, liste pliée)",
            "UTC",
            "DTSTART;VALUE=DATE-TIME;TZID=Europe/Berlin:20151012T020000\n\
             DTEND;VALUE=DATE-TIME;TZID=Europe/Berlin:20151012T013000\n\
             RDATE;VALUE=DATE-TIME;TZID=Europe/Berlin:20151015T020000,20151017T020000,20\n \
             151018T020000,20151020T020000",
            "2015-01-01T00:00:00Z",
            "2015-12-01T00:00:00Z",
            "20151012T020000 20151015T020000 20151017T020000 20151018T020000 20151020T020000",
        ),
        (
            "IncorrectExpand",
            "UTC",
            "DTSTART:20130711T050000Z\nDTEND:20130711T053000Z\nRRULE:FREQ=DAILY;COUNT=2\n/\
             DTSTART:20130719T050000Z\nRECURRENCE-ID:20130712T050000Z",
            "2011-01-01T00:00:00Z",
            "2014-01-01T00:00:00Z",
            "20130711T050000 20130719T050000",
        ),
        (
            "Issue48",
            "UTC",
            "DTSTART;TZID=Europe/Moscow:20130710T110000\nRRULE:FREQ=DAILY;UNTIL=20130712T195959Z\n/\
             DTSTART;TZID=Europe/Moscow:20130713T110000\n\
             RECURRENCE-ID;TZID=Europe/Moscow:20130711T110000",
            "",
            FAR,
            "20130710T110000 20130712T110000 20130713T110000",
        ),
        (
            "MissingOverridden",
            "UTC",
            "DTSTART:20130727T120000Z\nDURATION:PT1H\nRRULE:FREQ=DAILY;COUNT=2\n/\
             RECURRENCE-ID:20130728T120000Z\nDTSTART:20140101T120000Z\nDURATION:PT1H",
            "2011-01-01T00:00:00Z",
            "2015-01-01T00:00:00Z",
            "20130727T120000 20140101T120000",
        ),
        (
            "NoInstances (Google)",
            "UTC",
            "DTSTART;TZID=Europe/Berlin:20130329T140000\nDTEND;TZID=Europe/Berlin:20130329T153000\n\
             RRULE:FREQ=WEEKLY;BYDAY=FR;UNTIL=20130412T115959Z\n\
             EXDATE;TZID=Europe/Berlin:20130405T140000\nEXDATE;TZID=Europe/Berlin:20130329T140000",
            "",
            FAR,
            "",
        ),
        (
            "OverrideFirstEvent",
            "UTC",
            "DTSTART:20140803T120000Z\nRRULE:FREQ=WEEKLY\n/\
             RECURRENCE-ID:20140803T120000Z\nDTSTART:20140803T120000Z",
            "2014-08-01T00:00:00Z",
            "2014-09-01T00:00:00Z",
            "20140803T120000 20140810T120000 20140817T120000 20140824T120000 20140831T120000",
        ),
        (
            "RemoveFirstEvent",
            "UTC",
            "DTSTART:20140803T120000Z\nRRULE:FREQ=WEEKLY\nEXDATE:20140803T120000Z",
            "2014-08-01T00:00:00Z",
            "2014-08-19T00:00:00Z",
            "20140810T120000 20140817T120000",
        ),
        (
            "testComplexExclusions",
            "UTC",
            "DTSTART;TZID=Canada/Eastern:20110101T135020\nRRULE:FREQ=YEARLY;COUNT=10\n\
             EXDATE;TZID=Canada/Eastern:20120101T135020,20140101T135020\n\
             EXDATE;TZID=Canada/Eastern:20160101T135020",
            "",
            FAR,
            "20110101T135020 20130101T135020 20150101T135020 20170101T135020 20180101T135020 \
             20190101T135020 20200101T135020",
        ),
        (
            "testOverriddenEvent",
            "UTC",
            "DTSTART:20120107T120000Z\nRRULE:FREQ=DAILY;COUNT=10\n/\
             RECURRENCE-ID:20120110T120000Z\nDTSTART:20120110T140000Z\n/\
             RECURRENCE-ID:20120113T120000Z\nDTSTART:20120115T140000Z",
            "",
            FAR,
            "20120107T120000 20120108T120000 20120109T120000 20120110T140000 20120111T120000 \
             20120112T120000 20120114T120000 20120115T120000 20120115T140000 20120116T120000",
        ),
        (
            "testOverriddenEventNoValuesExpected (déplacée hors de la fenêtre)",
            "UTC",
            "DTSTART:20120124T120000Z\nRRULE:FREQ=WEEKLY;COUNT=3\n/\
             RECURRENCE-ID:20120131T120000Z\nDTSTART:20120125T120000Z",
            "2012-01-28T23:00:00Z",
            "2012-02-06T23:00:00Z",
            "",
        ),
        (
            "testRDATE",
            "UTC",
            "DTSTART:20111007T000000Z\nRDATE:20140807T000000Z,20140808T000000Z",
            "",
            FAR,
            "20111007T000000 20140807T000000 20140808T000000",
        ),
        (
            "testFastForwardTooFar",
            "UTC",
            "DTSTART:20090420T180000Z\nRRULE:FREQ=WEEKLY;BYDAY=MO;UNTIL=20090704T205959Z",
            "2012-01-01T12:00:00Z",
            FAR,
            "",
        ),
        (
            "VCalendar : semaine et occurrence déplacée",
            "UTC",
            "DTSTART:20111125T120000Z\nDTEND:20111125T130000Z\nRRULE:FREQ=WEEKLY\n/\
             RECURRENCE-ID:20111209T120000Z\nDTSTART:20111209T140000Z\nDTEND:20111209T150000Z",
            "2011-12-01T00:00:00Z",
            "2011-12-31T00:00:00Z",
            "20111202T120000 20111209T140000 20111216T120000 20111223T120000 20111230T120000",
        ),
        (
            "VCalendar : aucune occurrence",
            "UTC",
            "DTSTART:20111125T120000Z\nRRULE:FREQ=WEEKLY;COUNT=1\nEXDATE:20111125T120000Z",
            "2011-12-01T00:00:00Z",
            "2011-12-31T00:00:00Z",
            "",
        ),
        (
            "Issue36 (occurrence seule, avec sa règle et RANGE)",
            "UTC",
            "RRULE:FREQ=YEARLY\nRECURRENCE-ID;RANGE=THISANDFUTURE;VALUE=DATE:20131013\n\
             DTSTART;VALUE=DATE:20131013\nDURATION:P1D",
            "",
            FAR,
            "20131013T000000",
        ),
    ];
    for (name, zone, body, from, to, expected) in cases {
        let expansion = found(&events(body), zone, from, to);
        assert!(expansion.complete, "{name}");
        let expected: Vec<&str> = expected.split_whitespace().collect();
        assert_eq!(
            local(&expansion),
            expected,
            "{name} {:?}",
            kinds(&expansion)
        );
    }
}

/// Événements d'un même `UID`, séparés par `/`.
fn events(body: &str) -> Calendar {
    let one = |lines: &str| {
        let lines = lines.trim_end_matches('\n');
        format!("BEGIN:VEVENT\nUID:1\nDTSTAMP:20260101T000000Z\n{lines}\nEND:VEVENT\n")
    };
    calendar(&body.split("\n/").map(one).collect::<String>())
}

/// Présence dans une fenêtre (`VEventTest`, `VTodoTest`, `VJournalTest`, `VAlarmTest`).
#[test]
fn presence_in_a_window() {
    let years = [("2011-01-01", "2012-01-01"), ("2011-01-01", "2011-11-01")];
    let twice = |kind: &str, lines: &str| (kind.to_string(), lines.to_string());
    for (kind, lines) in [
        twice("VEVENT", "DTSTART:20111223T120000Z"),
        twice("VEVENT", "DTSTART:20111223T120000Z\nDTEND:20111225T120000Z"),
        twice("VEVENT", "DTSTART:20111223T120000Z\nDURATION:P1D"),
        twice("VEVENT", "DTSTART;VALUE=DATE:20111225"),
        twice(
            "VEVENT",
            "DTSTART;VALUE=DATE:20111225\nDTEND;VALUE=DATE:20111225",
        ),
        twice(
            "VEVENT",
            "DTSTART:20111223T120000Z\nDURATION:P1D\nRRULE:FREQ=YEARLY",
        ),
        twice("VTODO", "DTSTART:20111223T120000Z"),
        twice("VTODO", "DTSTART:20111223T120000Z\nDURATION:P1D"),
        twice("VTODO", "DTSTART:20111223T120000Z\nDUE;VALUE=DATE:20111225"),
        twice("VTODO", "DUE;VALUE=DATE:20111225"),
        twice("VTODO", "COMPLETED:20111225T000000Z"),
        twice(
            "VTODO",
            "CREATED:20111225T000000Z\nCOMPLETED:20111226T000000Z",
        ),
        twice("VJOURNAL", "DTSTART:20111223T120000Z"),
        twice("VJOURNAL", "DTSTART;VALUE=DATE:20111223"),
    ] {
        let found = years.map(|(from, to)| meets(&kind, &lines, from, to));
        assert_eq!(found, [true, false], "{kind} {lines}");
    }
    for (kind, lines, from, to, expected) in [
        ("VEVENT", "DTSTART;VALUE=DATE:20111225", "2011-12-25T16", "2011-12-25T17", true),
        ("VEVENT", "DTSTART;VALUE=DATE:20111225", "2011-12-26", "2011-12-26T17", false),
        ("VEVENT", "DTSTART:20111223T120000Z\nDURATION:P1D\nRRULE:FREQ=YEARLY", "2013-12-01", "2013-12-31", true),
        ("VEVENT", "DTSTART;VALUE=DATE:20120101\nRRULE:FREQ=MONTHLY", "2012-02-01T15", "2012-02-02", true),
        (
            "VEVENT",
            "DTSTART:20130329T140000\nDTEND:20130329T153000\nRRULE:FREQ=WEEKLY;BYDAY=FR;UNTIL=20130412T115959Z\n\
             EXDATE:20130405T140000\nEXDATE:20130329T140000",
            "2013-03-01",
            "2013-04-01",
            false,
        ),
        ("VEVENT", "DTSTART;VALUE=DATE:20161027\nDTEND;VALUE=DATE:20161028\nRRULE:FREQ=DAILY", "2016-10-31", "2016-12-12", true),
        ("VEVENT", TWO_MORE, "2014-09-01", "2014-09-02", true),
        ("VEVENT", TWO_MORE, "2014-10-01", "2014-10-02", true),
        ("VEVENT", TWO_MORE, "2014-11-01", "2014-11-02", true),
        ("VEVENT", TWO_MORE, "2014-12-01", "2014-12-31", false),
        // Sans aucune date : la table de la RFC 4791 §9.9 répond oui pour une tâche, non pour une note.
        ("VTODO", "SUMMARY:x", "2011-01-01", "2011-11-01", true),
        ("VJOURNAL", "SUMMARY:x", "2011-01-01", "2012-01-01", false),
        // Créée le 25 décembre, sans fin : la même table la garde dès avant sa création.
        ("VTODO", "CREATED:20111225T000000Z", "2011-01-01", "2012-01-01", true),
    ] {
        assert_eq!(meets(kind, lines, from, to), expected, "{kind} {lines} {from}");
    }
}

const TWO_MORE: &str =
    "DTSTART:20140901T000000Z\nDTEND:20140901T010000Z\nRDATE:20141001T000000Z\nRDATE:20141101T000000Z";

/// Un jour, ou un jour et une heure.
fn moment(text: &str) -> String {
    match text.split_once('T') {
        Some((day, hour)) => format!("{day}T{hour}:00:00Z"),
        None => format!("{text}T00:00:00Z"),
    }
}

fn meets(kind: &str, lines: &str, from: &str, to: &str) -> bool {
    let calendar = calendar(&format!(
        "BEGIN:{kind}\nUID:1\nDTSTAMP:20110101T000000Z\n{lines}\nEND:{kind}"
    ));
    let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
    let window = window(&moment(from), &moment(to));
    match overlaps(&calendar, &window, &zones, &mut Budget::default()) {
        Overlap::Yes => true,
        Overlap::No => false,
        Overlap::Unknown => panic!("budget épuisé"),
    }
}

#[test]
fn alarms_in_a_window() {
    let ends = "DTSTART:20120301T130000Z\nDTEND:20120401T130000Z";
    let due = "DTSTART:20120301T130000Z\nDUE:20120401T130000Z";
    let before_end = "TRIGGER;VALUE=DURATION;RELATED=END:-P1D";
    let before = "TRIGGER;VALUE=DURATION:-P1D";
    for (kind, lines, alarm, from, to, expected) in [
        (
            "VEVENT",
            "DTSTART:20120312T130000Z",
            "TRIGGER;VALUE=DATE-TIME:20120312T130000Z",
            "2012-03-01T01",
            "2012-04-01T01",
            true,
        ),
        (
            "VEVENT",
            "DTSTART:20120312T130000Z",
            "TRIGGER;VALUE=DATE-TIME:20120312T130000Z",
            "2012-03-01T01",
            "2012-03-10T01",
            false,
        ),
        (
            "VEVENT",
            "DTSTART:20120313T130000Z",
            before,
            "2012-03-01T01",
            "2012-04-01T01",
            true,
        ),
        (
            "VEVENT",
            "DTSTART:20120313T130000Z",
            before,
            "2012-03-01T01",
            "2012-03-10T01",
            false,
        ),
        (
            "VEVENT",
            ends,
            before_end,
            "2012-02-25T01",
            "2012-03-05T01",
            false,
        ),
        (
            "VEVENT",
            ends,
            before_end,
            "2012-03-25T01",
            "2012-04-05T01",
            true,
        ),
        (
            "VTODO",
            due,
            before_end,
            "2012-02-25T01",
            "2012-03-05T01",
            false,
        ),
        (
            "VTODO",
            due,
            before_end,
            "2012-03-25T01",
            "2012-04-05T01",
            true,
        ),
        ("VTODO", due, before, "2012-02-25T01", "2012-03-05T01", true),
        (
            "VTODO",
            due,
            before,
            "2012-03-25T01",
            "2012-04-05T01",
            false,
        ),
        (
            "VEVENT",
            "DTSTART:20120301T130000Z",
            "TRIGGER:-P1D\nREPEAT:10\nDURATION:P1D",
            "2012-03-09T01",
            "2012-03-10T01",
            true,
        ),
        (
            "VEVENT",
            "DTSTART:20120313T130000Z",
            "TRIGGER:-P1D\nDURATION:P1D",
            "2012-03-01T01",
            "2012-04-01T01",
            true,
        ),
        (
            "VEVENT",
            "DTSTART:20120301T130000Z\nDURATION:P30D",
            before_end,
            "2012-03-25T01",
            "2012-04-05T01",
            true,
        ),
        (
            "VEVENT",
            "DTSTART:20120301T130000Z",
            before_end,
            "2012-02-25T01",
            "2012-03-05T01",
            true,
        ),
        (
            "VTODO",
            "STATUS:NEEDS-ACTION\nDTSTART:20121005T000000Z",
            "TRIGGER:-PT10M",
            "2012-10-01",
            "2012-11-01",
            true,
        ),
        // Outlook écrit `P` pour une durée nulle (`Issue467Test.php`).
        (
            "VEVENT",
            "DTSTART:20230328T120000Z",
            "TRIGGER;RELATED=START:P",
            "2023-03-28T12",
            "2023-03-28T13",
            true,
        ),
    ] {
        let calendar = calendar(&format!(
            "BEGIN:{kind}\nUID:1\nDTSTAMP:20110101T000000Z\n{lines}\n\
             BEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:x\n{alarm}\nEND:VALARM\nEND:{kind}"
        ));
        let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
        let window = window(&moment(from), &moment(to));
        let found = expand_alarms(&calendar, &window, &zones, &mut Budget::default());
        assert!(found.complete);
        assert_eq!(!found.alarms.is_empty(), expected, "{lines} {alarm} {from}");
    }
}

/// Noms de fuseaux (`TimeZoneUtilTest.php`).
#[test]
fn zone_names() {
    let paris_hours = "BEGIN:STANDARD\nDTSTART:16010101T030000\nTZOFFSETFROM:+0200\n\
                       TZOFFSETTO:+0100\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\nEND:STANDARD\n\
                       BEGIN:DAYLIGHT\nDTSTART:16010101T020000\nTZOFFSETFROM:+0100\n\
                       TZOFFSETTO:+0200\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\nEND:DAYLIGHT";
    let calendar = calendar(&format!(
        "BEGIN:VTIMEZONE\nTZID:vide\nX-MICROSOFT-CDO-TZID:2\nEND:VTIMEZONE\n\
         BEGIN:VTIMEZONE\nTZID:foo\nX-MICROSOFT-CDO-TZID:2\n{paris_hours}\nEND:VTIMEZONE\n\
         BEGIN:VTIMEZONE\nTZID:inconnu\nX-MICROSOFT-CDO-TZID:2000\n{paris_hours}\nEND:VTIMEZONE\n\
         BEGIN:VTIMEZONE\nTZID:(GMT+01.00) Sarajevo/Warsaw/Zagreb\nX-MICROSOFT-CDO-TZID:2\n\
         {paris_hours}\nEND:VTIMEZONE\n\
         BEGIN:VTIMEZONE\nTZID:/freeassociation.sourceforge.net/Tzfile/SystemV/EST5EDT\n\
         X-LIC-LOCATION:SystemV/EST5EDT\nEND:VTIMEZONE"
    ));
    let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
    let resolve = |tzid: &str| {
        let found = zones.resolve(tzid, &mut Budget::default());
        (found.zone, found.origin)
    };
    for (tzid, zone, origin) in [
        ("vide", "Europe/Lisbon", ZoneOrigin::Windows),
        (
            "Eastern Standard Time",
            "America/New_York",
            ZoneOrigin::Windows,
        ),
        (
            "(UTC-05:00) Eastern Time (US & Canada)",
            "America/New_York",
            ZoneOrigin::Windows,
        ),
        (
            "/freeassociation.sourceforge.net/Tzfile/Europe/Ljubljana",
            "Europe/Ljubljana",
            ZoneOrigin::Alias,
        ),
        (
            "/freeassociation.sourceforge.net/Tzfile/SystemV/EST5EDT",
            "EST5EDT",
            ZoneOrigin::Alias,
        ),
    ] {
        assert_eq!(resolve(tzid), (Zone::iana(zone).unwrap(), origin), "{tzid}");
    }
    // Le numéro 2 est ambigu : la définition du fichier l'emporte. Sabre lit « foo » à l'heure de
    // Lisbonne, une heure trop tard, et « inconnu » à l'heure du serveur.
    for tzid in ["foo", "inconnu", "(GMT+01.00) Sarajevo/Warsaw/Zagreb"] {
        assert_eq!(resolve(tzid).1, ZoneOrigin::File, "{tzid}");
        let event =
            format!("BEGIN:VEVENT\nUID:1\nDTSTART;TZID=\"{tzid}\":20120418T100000\nEND:VEVENT");
        let mut text = calendar.source().as_str().replace("\r\n", "\n");
        text = text.replace("END:VCALENDAR", &format!("{event}\nEND:VCALENDAR"));
        let body = text.split_once("BEGIN:VTIMEZONE").unwrap().1;
        let body = body.rsplit_once("END:VCALENDAR").unwrap().0;
        let expansion = found(
            &common::calendar(&format!("BEGIN:VTIMEZONE{body}")),
            "UTC",
            "",
            FAR,
        );
        assert_eq!(
            expansion.occurrences[0].start.timestamp,
            at("2012-04-18T08:00:00Z")
        );
    }
    for (tzid, seconds) in [
        ("GMT-0400", -4 * 3600),
        ("UTC-04:00", -4 * 3600),
        ("UTC-0400", -4 * 3600),
        ("UTC+05:30", 5 * 3600 + 1800),
        ("UTC+0545", 5 * 3600 + 2700),
        ("utc-03:30", -3 * 3600 - 1800),
        ("UTC+00:00", 0),
        ("UTC-00:00", 0),
        ("UTC+23:59", 24 * 3600 - 60),
    ] {
        let offset = jiff::tz::Offset::from_seconds(seconds).unwrap();
        assert_eq!(
            resolve(tzid),
            (Zone::Fixed(offset), ZoneOrigin::Offset),
            "{tzid}"
        );
    }
    for tzid in [
        "",
        "FooBar",
        "UTC-24:00",
        "UTC+04:60",
        "UTC+4:00",
        "UTC+04",
        "UTC04:00",
        "UTC+ab:cd",
        "UTC+04:00extra",
        "UTC+04:00\n.",
        "UTC+04::00",
        "UTC+",
        "UTC++4:00",
        "éa+0400",
        "UTC+é1:00",
    ] {
        assert_eq!(resolve(tzid).1, ZoneOrigin::Default, "{tzid}");
    }
}

fn cards(text: &str) -> Vec<Vcard> {
    let text = text.replace('\n', "\r\n");
    let read = parse_vcards_import(text.as_bytes(), &Limits::default());
    read.unwrap().value
}

/// Valeurs de cartes d'anciens logiciels (`GoogleColonEscapingTest`, `QuotedPrintableTest`,
/// `Issue96Test`, `MimeDirTest`).
#[test]
fn values_of_old_cards() {
    let encoded = "LABEL;ENCODING=QUOTED-PRINTABLE:";
    for (line, name, expected) in [
        (
            "item7.URL:http\\://www.example.org/".to_string(),
            Property::Url,
            "http://www.example.org/",
        ),
        (format!("{encoded}Aach=65n"), Property::Label, "Aachen"),
        (
            format!("{encoded}Aa=\n ch=\n en"),
            Property::Label,
            "Aachen",
        ),
        (
            format!("{encoded}Aachen=0D=0A=\nBonn:oui"),
            Property::Label,
            "Aachen\nBonn:oui",
        ),
        (
            "URL;CHARSET=utf-8;ENCODING=QUOTED-PRINTABLE:=\nhttp://www.example.org".into(),
            Property::Url,
            "http://www.example.org",
        ),
        (
            "NOTE;CHARSET=iSo-8859-1:Euro".into(),
            Property::Note,
            "Euro",
        ),
        (
            "NOTE;CHARSET=Windows-1252;ENCODING=QUOTED-PRINTABLE:Euro =80".into(),
            Property::Note,
            "Euro €",
        ),
    ] {
        let read = cards(&format!("BEGIN:VCARD\nVERSION:2.1\n{line}\nEND:VCARD\n"));
        let value = read[0]
            .entry(&name)
            .and_then(|entry| entry.value().as_str());
        assert_eq!(value, Some(expected), "{line}");
    }
    // Trois cartes, malgré des lignes sans valeur et un texte illisible (`Splitter/VCardTest`).
    let several =
        "BEGIN:VCARD\nUID:1\nCATEGORIES:foo1\\,foo3\nEND:VCARD\n\n\nBEGIN:VCARD\nFN;card\n\
                   TITLE;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:=D0=D0=\nEND:VCARD\n\
                   BEGIN:VCARD\nFN;card\nEND:VCARD";
    assert_eq!(cards(several).len(), 3);
}

/// Cartes entières converties (`VCardConverterTest`, `EmptyParameterTest`, `Issue64Test`,
/// `Issue153Test`). Écarts gardés : le libellé postal reste (sabre l'efface), un `TYPE` sans nom de
/// paramètre devient un type (sabre en fait un paramètre vide), une adresse `data:` sans Base64
/// reste une adresse, le genre `INDIVIDUAL` est gardé.
#[test]
fn whole_cards_converted() {
    let (v3, v4) = (VcardVersion::V3, VcardVersion::V4);
    for (from, received, to, expected) in [
        (
            "3.0",
            "FN;CHARSET=UTF-8:Steve\nTEL;TYPE=PREF,HOME:+1 555 666 777\nITEM1.TEL:+1 444 555 666\n\
             ITEM1.X-ABLABEL:CustomLabel\nPHOTO;ENCODING=b;TYPE=JPEG,HOME:Zm9v\n\
             PHOTO;X-PARAM=FOO;ENCODING=b;TYPE=PNG:Zm9v\nPHOTO;VALUE=URI:http://example.org/foo.png\n\
             X-ABShowAs:COMPANY",
            v4,
            "FN:Steve\nTEL;TYPE=HOME;PREF=1:+1 555 666 777\nITEM1.TEL:+1 444 555 666\n\
             ITEM1.X-ABLABEL:CustomLabel\nPHOTO;TYPE=HOME:data:image/jpeg;base64,Zm9v\n\
             PHOTO;X-PARAM=FOO:data:image/png;base64,Zm9v\nPHOTO:http://example.org/foo.png\nKIND:org",
        ),
        (
            "4.0",
            "FN:Steve\nTEL;PREF=1;TYPE=HOME:+1 555 666 777\nPHOTO:data:image/gif,foo\n\
             PHOTO;X-PARAM=FOO:data:image/png;base64,Zm9v\nPHOTO:http://example.org/foo.png\nKIND:ORG",
            v3,
            "N:;;;;\nFN:Steve\nTEL;TYPE=HOME;TYPE=PREF:+1 555 666 777\nPHOTO;VALUE=uri:data:image/gif,foo\n\
             PHOTO;X-PARAM=FOO;ENCODING=b;TYPE=PNG:Zm9v\nPHOTO;VALUE=uri:http://example.org/foo.png\n\
             X-ABShowAs:COMPANY",
        ),
        (
            "2.1",
            "N:Family;Johnson\nFN:Johnson Family\nTEL;HOME;VOICE:555-12345-345\n\
             ADR;HOME:;;100 Street Lane;Saubel Beach;ON;H0H0H0\n\
             LABEL;HOME;ENCODING=QUOTED-PRINTABLE:100 Street Lane=0D=0ASaubel Beach,\n ON H0H0H0\n\
             REV:20110731T040251Z\nUID:12345678",
            v4,
            "N:Family;Johnson\nFN:Johnson Family\nTEL;TYPE=HOME,VOICE:555-12345-345\n\
             ADR;TYPE=HOME;LABEL=\"100 Street Lane^nSaubel Beach, ON H0H0H0\":;;100 Street Lane;\
             Saubel Beach;ON;H0H0H0\nREV:20110731T040251Z\nUID;VALUE=text:12345678",
        ),
        (
            "3.0",
            "X-ADDRESSBOOKSERVER-KIND:GROUP\nX-ADDRESSBOOKSERVER-MEMBER:mailto:someone@example.com\n\
             X-ADDRESSBOOKSERVER-MEMBER:mailto:sometwo@example.com",
            v4,
            "KIND:GROUP\nMEMBER:mailto:someone@example.com\nMEMBER:mailto:sometwo@example.com",
        ),
        (
            "3.0",
            "UID:foo\nN:Doe;John;;;\nFN:John Doe\nitem1.X-ABDATE;type=pref:2008-12-11\n\
             TEL;TYPE=HOME;VALUE=PHONE-NUMBER:+1234\nBDAY;X-APPLE-OMIT-YEAR=1604:1604-04-16",
            v4,
            "UID;VALUE=text:foo\nN:Doe;John;;;\nFN:John Doe\nitem1.X-ABDATE;PREF=1:20081211\n\
             TEL;TYPE=HOME:+1234\nBDAY:--0416",
        ),
        (
            "2.1",
            "N:Doe;Jon;;;\nFN:Jon Doe\nEMAIL;X-INTERN:foo@example.org\nEMAIL;HOME;WORK:b@example.org",
            v3,
            "N:Doe;Jon;;;\nFN:Jon Doe\nEMAIL;TYPE=X-INTERN:foo@example.org\nEMAIL;TYPE=HOME,WORK:b@example.org",
        ),
        (
            "2.1",
            "N:Doe;John;;;\nFN:John Doe\nADR;WORK;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:;;M=C3=BCnster =\n\
             Str. 1;M=C3=BCnster;;48143;Deutschland",
            v3,
            "N:Doe;John;;;\nFN:John Doe\nADR;TYPE=WORK:;;Münster Str. 1;Münster;;48143;Deutschland",
        ),
        (
            "2.1",
            "N:x\nFN:x\nPHOTO;ENCODING=BASE64;JPEG:\n  Zm9v\n  Zm9v\n",
            v3,
            "N:x\nFN:x\nPHOTO;ENCODING=b;TYPE=JPEG:Zm9vZm9v",
        ),
        (
            "3.0",
            "N:Benutzer;Test;;;\nFN:Test Benutzer\nPHOTO;BASE64:\n  Zm9v\n  Zm9v",
            v4,
            "N:Benutzer;Test;;;\nFN:Test Benutzer\nPHOTO:data:application/octet-stream;base64,Zm9vZm9v",
        ),
    ] {
        let read = cards(&format!("BEGIN:VCARD\nVERSION:{from}\n{received}\nEND:VCARD\n"));
        let version = if to == v3 { "3.0" } else { "4.0" };
        let written = read[0].render(to).replace("\r\n ", "").replace("\r\n", "\n");
        assert_eq!(written, format!("BEGIN:VCARD\nVERSION:{version}\n{expected}\nEND:VCARD\n"));
    }
}

/// Lignes mal formées d'un agenda (`AttachIssueTest`, `EmptyValueIssueTest`, `MimeDirTest`) :
/// signalées, et le texte reçu reste octet pour octet.
#[test]
fn calendars_with_odd_lines() {
    let text = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTART:20160504T123000Z\r\n\
                ATTACH;FMTTYPE=;ENCODING=:Zm9v\r\nDESCRIPTION:une ligne\\net \\; \\, et :\r\n\
                X-APPLE-STRUCTURED-LOCATION;VALUE=URI;X-TITLE=Rue:5000 Rue\r\nOAKLAND, CA 94611\r\n\
                0:test\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let read = parse_calendar(text.as_bytes(), &Limits::default()).unwrap();
    assert_eq!(read.value.source().as_str(), text);
    let noticed: Vec<_> = read.diagnostics.iter().map(|d| (d.kind, d.line)).collect();
    assert!(noticed.contains(&(InvalidLine, 8)), "{noticed:?}");
    let (_, event) = read.value.top_level().next().unwrap();
    assert_eq!(
        event
            .entry(&ical::Property::Description)
            .and_then(|entry| entry.text()),
        Some("une ligne\net ; , et :")
    );
}
