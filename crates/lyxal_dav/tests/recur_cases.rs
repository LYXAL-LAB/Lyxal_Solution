// SPDX-License-Identifier: AGPL-3.0-only

//! Cas connus des séries et des fuseaux.

mod common;

use common::{at, calendar, event, expanded, kinds, paris, show, starts, window};
use lyxal_dav::{
    ical::{parse_calendar, Calendar, CalendarProjection},
    recur::{expand, expand_alarms, overlaps, series_bounds, Expansion, Overlap},
    tz::{Zone, ZoneOrigin, ZoneResolver},
    Budget,
    DiagnosticKind::{self, *},
    Limits,
};

const FAR: &str = "2100-01-01T00:00:00Z";

fn fixture(text: &str) -> Calendar {
    parse_calendar(text.as_bytes(), &Limits::default())
        .unwrap()
        .value
}

/// Débuts et fins, sur une ligne chacun.
fn spans(expansion: &Expansion) -> Vec<String> {
    expansion
        .occurrences
        .iter()
        .map(|occurrence| format!("{} > {}", show(&occurrence.start), show(&occurrence.end)))
        .collect()
}

fn all(calendar: &Calendar) -> Expansion {
    expanded(calendar, &window("", FAR))
}

fn meets(calendar: &Calendar, start: &str, end: &str) -> Overlap {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    overlaps(
        calendar,
        &window(start, end),
        &zones,
        &mut Budget::default(),
    )
}

fn bounds(calendar: &Calendar) -> (String, Option<String>) {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let bounds = series_bounds(calendar, &zones, &mut Budget::default());
    (
        bounds.first.to_string(),
        bounds.last.map(|last| last.to_string()),
    )
}

// ---------------------------------------------------------------- séries

#[test]
fn an_old_daily_series_is_still_visible_today() {
    let old = event("DTSTART;TZID=Europe/Paris:19950101T080000\nRRULE:FREQ=DAILY");
    let window = window("2026-03-28T00:00:00Z", "2026-03-31T00:00:00Z");
    let mut budget = Budget::new(200, 100);
    let zones = ZoneResolver::for_calendar(&old, &paris());
    let expansion = expand(&old, &window, &zones, &mut budget);
    assert!(
        expansion.complete,
        "les 31 ans écoulés ne sont pas parcourus"
    );
    // Le 29 mars 2026, Paris passe à l'heure d'été : toujours 8 h, une heure plus tôt en UTC.
    let instants: Vec<_> = expansion
        .occurrences
        .iter()
        .map(|occurrence| occurrence.start.timestamp.to_string())
        .collect();
    assert_eq!(
        instants,
        [
            "2026-03-28T07:00:00Z",
            "2026-03-29T06:00:00Z",
            "2026-03-30T06:00:00Z"
        ]
    );
}

#[test]
fn hours_skipped_and_doubled_by_the_clock() {
    let night = event(
        "DTSTART;TZID=Europe/Paris:20260328T023000\nDTEND;TZID=Europe/Paris:20260328T033000\n\
         RRULE:FREQ=DAILY;COUNT=3",
    );
    // 02:30 n'existe pas le 29 : décalage d'avant, donc 03:30 ; la durée reste d'une heure.
    assert_eq!(
        spans(&all(&night)),
        [
            "2026-03-28T02:30 > 2026-03-28T03:30",
            "2026-03-29T03:30 > 2026-03-29T04:30",
            "2026-03-30T02:30 > 2026-03-30T03:30"
        ]
    );
    let double = event("DTSTART;TZID=Europe/Paris:20261025T023000");
    let found = all(&double);
    let start = found.occurrences[0].start.timestamp;
    assert_eq!(start, at("2026-10-25T00:30:00Z"), "la première des deux");
}

/// Le début lui-même tombe dans l'heure sautée : les jours suivants gardent l'heure écrite.
#[test]
fn a_series_that_starts_in_a_skipped_hour() {
    for zone in [";TZID=Europe/Paris", ""] {
        let calendar = event(&format!(
            "DTSTART{zone}:20260329T023000\nDTEND{zone}:20260329T033000\nRRULE:FREQ=DAILY;COUNT=2"
        ));
        let expansion = all(&calendar);
        assert_eq!(expansion.occurrences[1].start.local.hour(), 2);
        assert_eq!(show(&expansion.occurrences[0].start), "2026-03-29T03:30");
        assert_eq!(kinds(&expansion), []);
        // Sans fuseau, l'identité d'une occurrence ne dépend pas de qui la lit.
        let origin = expansion.occurrences[0].recurrence_id.as_ref().unwrap();
        let written = if zone.is_empty() { 2 } else { 3 };
        assert_eq!(origin.local.hour(), written);
    }
    // Une exception posée sur l'heure sautée décale la suite depuis l'heure écrite.
    let calendar = calendar(
        "BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260328T023000\n\
         RRULE:FREQ=DAILY;COUNT=3\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\n\
         RECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Paris:20260329T023000\n\
         DTSTART;TZID=Europe/Paris:20260329T040000\nEND:VEVENT",
    );
    assert_eq!(
        starts(&calendar, &window("", FAR)),
        ["2026-03-28T02:30", "2026-03-29T04:00", "2026-03-30T04:00"]
    );
}

#[test]
fn days_are_clock_days_and_hours_are_elapsed_time() {
    let lasting = |duration: &str| {
        let calendar = event(&format!(
            "DTSTART;TZID=Europe/Paris:20260328T120000\nDURATION:{duration}"
        ));
        spans(&all(&calendar)).remove(0)
    };
    assert_eq!(lasting("P1D"), "2026-03-28T12:00 > 2026-03-29T12:00");
    assert_eq!(lasting("PT24H"), "2026-03-28T12:00 > 2026-03-29T13:00");
    // `DTEND` fixe un temps écoulé, appliqué à toutes les dates (RFC 5545 §3.8.5.3).
    let nightly = event(
        "DTSTART;TZID=Europe/Paris:20260327T220000\nDTEND;TZID=Europe/Paris:20260328T060000\n\
         RRULE:FREQ=DAILY;COUNT=2",
    );
    assert_eq!(
        spans(&all(&nightly)),
        [
            "2026-03-27T22:00 > 2026-03-28T06:00",
            "2026-03-28T22:00 > 2026-03-29T07:00"
        ]
    );
}

#[test]
fn a_start_outside_its_rule_is_kept_and_counted() {
    let calendar =
        event("DTSTART;TZID=Europe/Paris:20260101T090000\nRRULE:FREQ=WEEKLY;BYDAY=MO;COUNT=3");
    let expansion = all(&calendar);
    assert_eq!(kinds(&expansion), [StartOutsideRule]);
    assert_eq!(
        starts(&calendar, &window("", FAR)),
        ["2026-01-01T09:00", "2026-01-05T09:00", "2026-01-12T09:00"]
    );
}

#[test]
fn until_as_a_date_or_as_a_time() {
    let timed = |until: &str| {
        let rule = format!("RRULE:FREQ=DAILY;UNTIL={until}");
        let calendar = event(&format!(
            "DTSTART;TZID=Europe/Paris:20260101T200000\n{rule}"
        ));
        all(&calendar).occurrences.len()
    };
    assert_eq!(timed("20260103"), 3, "jour entier compris");
    assert_eq!(timed("20260103T190000Z"), 3, "instant compris");
    assert_eq!(timed("20260103T185959Z"), 2);
    assert_eq!(timed("20260103T200000"), 3, "heure locale");
    let days = event("DTSTART;VALUE=DATE:20260101\nRRULE:FREQ=DAILY;UNTIL=20260103T000000Z");
    assert_eq!(all(&days).occurrences.len(), 3);
    // Une fin avant le début : le début reste.
    let past = event("DTSTART:20260101T200000Z\nRRULE:FREQ=DAILY;UNTIL=20250101");
    assert_eq!(all(&past).occurrences.len(), 1);
}

/// Sans fuseau, la fin en UTC se lit à l'horloge : la série est la même pour tout lecteur.
#[test]
fn until_of_a_floating_series() {
    let calendar = event("DTSTART:20260101T200000\nRRULE:FREQ=DAILY;UNTIL=20260103T193000Z");
    for zone in ["Pacific/Kiritimati", "Etc/GMT+12"] {
        let zones = ZoneResolver::for_calendar(&calendar, &Zone::iana(zone).unwrap());
        let window = window("", FAR);
        let expansion = expand(&calendar, &window, &zones, &mut Budget::default());
        assert_eq!(expansion.occurrences.len(), 2);
    }
}

#[test]
fn a_rule_that_cannot_be_read_keeps_the_start() {
    for rule in [
        "FREQ=DAILY;INTERVAL=0",
        "FREQ=DAILY;COUNT=0",
        "FREQ=DAILY;BYHOUR=25",
        "??",
    ] {
        let calendar = event(&format!("DTSTART:20260101T200000Z\nRRULE:{rule}"));
        let expansion = all(&calendar);
        assert_eq!(expansion.occurrences.len(), 1);
        assert_eq!(kinds(&expansion), [InvalidRule], "{rule}");
        assert!(expansion.occurrences[0].recurrence_id.is_some());
    }
    let hourly = event("DTSTART;VALUE=DATE:20260101\nRRULE:FREQ=HOURLY;COUNT=5");
    assert_eq!(kinds(&all(&hourly)), [InvalidRule]);
}

#[test]
fn several_rules_are_united() {
    let rules = "RRULE:FREQ=WEEKLY;COUNT=2\nRRULE:FREQ=DAILY;INTERVAL=7;COUNT=3";
    let calendar = event(&format!("DTSTART:20260101T200000Z\n{rules}"));
    let expansion = all(&calendar);
    assert_eq!(kinds(&expansion), [MultipleRules]);
    assert_eq!(expansion.occurrences.len(), 3, "sans doublon");
    // Au-delà de quatre, le résultat se dit incomplet et la série sans fin.
    let many = "RRULE:FREQ=DAILY;COUNT=2\n".repeat(5);
    let calendar = event(&format!("DTSTART:20260101T200000Z\n{many}"));
    assert!(!all(&calendar).complete);
    assert_eq!(bounds(&calendar).1, None);
}

#[test]
fn dates_added_and_removed() {
    let calendar = event(
        "DTSTART;TZID=Europe/Paris:20260101T090000\nDTEND;TZID=Europe/Paris:20260101T100000\n\
         RRULE:FREQ=DAILY;COUNT=6\nEXRULE:FREQ=DAILY;INTERVAL=5\n\
         EXDATE;VALUE=DATE:20260102\nEXDATE;TZID=America/New_York:20260103T030000\n\
         EXDATE:20260104T080001Z\n\
         RDATE;VALUE=PERIOD:20260201T080000Z/PT3H\nRDATE;VALUE=DATE:20260202\n\
         RDATE;TZID=Europe/Paris:20260104T090000",
    );
    let expansion = all(&calendar);
    assert_eq!(kinds(&expansion), [ExRulePresent]);
    assert_eq!(
        spans(&expansion),
        [
            // 1 et 6 : EXRULE ; 2 : jour local ; 3 : même instant depuis New York.
            "2026-01-04T09:00 > 2026-01-04T10:00",
            "2026-01-05T09:00 > 2026-01-05T10:00",
            "2026-02-01T08:00 > 2026-02-01T11:00",
            "2026-02-02T09:00 > 2026-02-02T10:00"
        ]
    );
}

#[test]
fn overrides_before_the_master_and_in_another_zone() {
    // RECURRENCE-ID en UTC, série à Paris ; l'exception est écrite avant le maître.
    let calendar = calendar(
        "BEGIN:VEVENT\nUID:1\nRECURRENCE-ID:20260702T070000Z\n\
         DTSTART;TZID=Europe/Paris:20260901T090000\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\nRECURRENCE-ID;TZID=America/New_York:20260715T030000\n\
         DTSTART;TZID=Europe/Paris:20260703T110000\nSTATUS:CANCELLED\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260701T090000\n\
         RRULE:FREQ=DAILY;COUNT=20\nEND:VEVENT",
    );
    let july = window("2026-07-01T00:00:00Z", "2026-07-04T00:00:00Z");
    assert_eq!(
        starts(&calendar, &july),
        // Le 2 a quitté la fenêtre, le 15 y est entré.
        ["2026-07-01T09:00", "2026-07-03T09:00", "2026-07-03T11:00"]
    );
    let expansion = all(&calendar);
    assert_eq!(expansion.occurrences.len(), 20);
    assert!(expansion.diagnostics.is_empty());
    let moved = expansion.occurrences.last().unwrap();
    assert_eq!(show(&moved.start), "2026-09-01T09:00");
    let origin = moved.recurrence_id.as_ref().unwrap();
    assert_eq!(origin.timestamp, at("2026-07-02T07:00:00Z"));
    assert_eq!(
        bounds(&calendar),
        (
            "2026-07-01T05:00:00Z".into(),
            Some("2026-09-01T09:00:00Z".into())
        )
    );
}

#[test]
fn overrides_without_a_place_in_the_series() {
    let alone = event("RECURRENCE-ID:20260702T070000Z\nDTSTART:20260702T090000Z");
    let expansion = all(&alone);
    assert_eq!(spans(&expansion), ["2026-07-02T09:00 > 2026-07-02T09:00"]);
    assert!(expansion.diagnostics.is_empty() && expansion.occurrences[0].recurrence_id.is_some());

    let series = |rule: &str| {
        calendar(&format!(
            "BEGIN:VEVENT\nUID:1\nDTSTART:20260701T090000Z\nRRULE:{rule}\nEND:VEVENT\n\
             BEGIN:VEVENT\nUID:1\nRECURRENCE-ID:20260702T070000Z\nDTSTART:20260702T100000Z\n\
             END:VEVENT\n\
             BEGIN:VEVENT\nUID:1\nRECURRENCE-ID;VALUE=DATE:20260703\nDTSTART:20260703T100000Z\n\
             END:VEVENT"
        ))
    };
    for rule in ["FREQ=DAILY;UNTIL=20260704", "FREQ=DAILY;COUNT=4"] {
        let expansion = all(&series(rule));
        assert_eq!(expansion.occurrences.len(), 5, "{rule}");
        assert_eq!(
            kinds(&expansion),
            [OrphanOverride],
            "la date seule désigne le 3"
        );
    }
}

#[test]
fn this_and_future() {
    let calendar = calendar(
        "BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260325T090000\n\
         DTEND;TZID=Europe/Paris:20260325T100000\nRRULE:FREQ=DAILY;COUNT=8\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\nRECURRENCE-ID;RANGE=THISANDFUTURE:20260328T080000Z\n\
         DTSTART;TZID=Europe/Paris:20260328T140000\nDURATION:PT2H\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\nRECURRENCE-ID;RANGE=THISANDPRIOR:20260331T070000Z\n\
         DTSTART;TZID=Europe/Paris:20260331T200000\nEND:VEVENT",
    );
    assert_eq!(
        spans(&all(&calendar)),
        [
            "2026-03-25T09:00 > 2026-03-25T10:00",
            "2026-03-26T09:00 > 2026-03-26T10:00",
            "2026-03-27T09:00 > 2026-03-27T10:00",
            "2026-03-28T14:00 > 2026-03-28T16:00",
            "2026-03-29T14:00 > 2026-03-29T16:00",
            "2026-03-30T14:00 > 2026-03-30T16:00",
            "2026-03-31T20:00 > 2026-03-31T20:00",
            "2026-04-01T14:00 > 2026-04-01T16:00"
        ]
    );
}

#[test]
fn ends_that_are_missing_equal_or_too_early() {
    for (lines, expected, noticed) in [
        (
            "DTSTART:20260101T090000Z",
            "2026-01-01T09:00 > 2026-01-01T09:00",
            None,
        ),
        (
            "DTSTART;VALUE=DATE:20260101",
            "2026-01-01 > 2026-01-02",
            None,
        ),
        (
            "DTSTART:20260101T090000Z\nDTEND:20260101T090000Z",
            "2026-01-01T09:00 > 2026-01-01T09:00",
            None,
        ),
        (
            "DTSTART;VALUE=DATE:20260101\nDTEND;VALUE=DATE:20260101",
            "2026-01-01 > 2026-01-02",
            Some(EndBeforeStart),
        ),
        (
            "DTSTART:20260101T090000Z\nDTEND:20260101T080000Z",
            "2026-01-01T09:00 > 2026-01-01T09:00",
            Some(EndBeforeStart),
        ),
        (
            "DTSTART:20260101T090000Z\nDURATION:-PT1H",
            "2026-01-01T09:00 > 2026-01-01T09:00",
            Some(EndBeforeStart),
        ),
    ] {
        let expansion = all(&event(lines));
        assert_eq!(spans(&expansion), [expected]);
        assert_eq!(kinds(&expansion), Vec::from_iter(noticed), "{lines}");
        assert!(expansion.occurrences[0].recurrence_id.is_none());
    }
}

#[test]
fn whole_days_follow_the_zone_of_the_agenda() {
    let day = event("DTSTART;VALUE=DATE:20260701");
    let meets = |zone: &str, start: &str, end: &str| {
        let zones = ZoneResolver::for_calendar(&day, &Zone::iana(zone).unwrap());
        overlaps(&day, &window(start, end), &zones, &mut Budget::default())
    };
    let evening = ("2026-06-30T22:00:00Z", "2026-06-30T23:00:00Z");
    assert_eq!(meets("Europe/Paris", evening.0, evening.1), Overlap::Yes);
    assert_eq!(meets("UTC", evening.0, evening.1), Overlap::No);
    assert_eq!(
        bounds(&day),
        (
            "2026-06-30T10:00:00Z".into(),
            Some("2026-07-02T12:00:00Z".into())
        ),
        "de UTC+14 à UTC-12"
    );
}

#[test]
fn the_birthday_of_1604() {
    let calendar = fixture(include_str!("fixtures/ical/apple_birthday_1604.ics"));
    let may = window("2026-01-01T00:00:00Z", "2027-01-01T00:00:00Z");
    let expansion = expanded(&calendar, &may);
    assert!(expansion.complete);
    assert_eq!(expansion.occurrences.len(), 1);
    assert_eq!(bounds(&calendar).1, None);
}

#[test]
fn a_budget_that_runs_out_is_never_silent() {
    let hostile = event("DTSTART:20260101T000000Z\nRRULE:FREQ=SECONDLY;BYMONTH=2;BYMONTHDAY=30");
    let zones = ZoneResolver::for_calendar(&hostile, &paris());
    let window = window("2026-01-02T00:00:00Z", "2199-01-01T00:00:00Z");
    let mut budget = Budget::new(10_000, 100);
    let expansion = expand(&hostile, &window, &zones, &mut budget);
    assert!(!expansion.complete && budget.is_exhausted());
    let mut budget = Budget::new(10_000, 100);
    let found = overlaps(&hostile, &window, &zones, &mut budget);
    assert_eq!(found, Overlap::Unknown);

    let counted = event("DTSTART:20260101T000000Z\nRRULE:FREQ=SECONDLY;COUNT=4000000000");
    let zones = ZoneResolver::for_calendar(&counted, &paris());
    let bounds = series_bounds(&counted, &zones, &mut Budget::new(10_000, 0));
    assert_eq!(bounds.last, None);

    let daily = event("DTSTART:20000101T000000Z\nRRULE:FREQ=DAILY");
    let expansion = all(&daily);
    assert!(!expansion.complete);
    assert_eq!(expansion.occurrences.len(), 3_000);
    let zones = ZoneResolver::for_calendar(&daily, &paris());
    let mut budget = Budget::new(10_000, 5);
    let expansion = expand(&daily, &window, &zones, &mut budget);
    assert_eq!(expansion.occurrences.len(), 5);
    assert!(!expansion.complete && budget.remaining_occurrences() == 0);
}

// ---------------------------------------------------------------- tâches, notes, disponibilités

#[test]
fn tasks_follow_the_table_of_caldav() {
    let task = |lines: &str| calendar(&format!("BEGIN:VTODO\nUID:1\n{lines}\nEND:VTODO"));
    let day = ("2026-01-02T00:00:00Z", "2026-01-03T00:00:00Z");
    for (lines, expected) in [
        ("DUE:20260102T000000Z", Overlap::No),
        ("DUE:20260103T000000Z", Overlap::Yes),
        (
            "DTSTART:20260101T000000Z\nDUE:20260102T000000Z",
            Overlap::No,
        ),
        (
            "DTSTART:20260101T000000Z\nDUE:20260102T000001Z",
            Overlap::Yes,
        ),
        ("DTSTART:20260101T000000Z\nDURATION:P1D", Overlap::Yes),
        ("DTSTART:20260103T000000Z", Overlap::No),
        ("SUMMARY:sans date", Overlap::Yes),
        ("COMPLETED:20260101T000000Z", Overlap::No),
        ("CREATED:20260101T000000Z", Overlap::Yes),
        ("CREATED:20260103T000000Z", Overlap::No),
        (
            "CREATED:20260101T000000Z\nCOMPLETED:20260105T000000Z",
            Overlap::Yes,
        ),
    ] {
        assert_eq!(meets(&task(lines), day.0, day.1), expected, "{lines}");
    }
    let undated = task("SUMMARY:sans date");
    assert!(all(&undated).occurrences.is_empty());
    assert_eq!(bounds(&undated), ("-009999-01-02T01:59:59Z".into(), None));
}

#[test]
fn notes_and_busy_times() {
    let day = ("2026-01-02T00:00:00Z", "2026-01-03T00:00:00Z");
    let note = |lines: &str| calendar(&format!("BEGIN:VJOURNAL\nUID:1\n{lines}\nEND:VJOURNAL"));
    assert_eq!(
        meets(&note("DTSTART;VALUE=DATE:20260102"), day.0, day.1),
        Overlap::Yes
    );
    assert_eq!(meets(&note("SUMMARY:x"), day.0, day.1), Overlap::No);
    let busy = |lines: &str| calendar(&format!("BEGIN:VFREEBUSY\nUID:1\n{lines}\nEND:VFREEBUSY"));
    assert_eq!(
        meets(
            &busy("FREEBUSY:20250101T000000Z/PT1H,20260102T230000Z/20260103T010000Z"),
            day.0,
            day.1
        ),
        Overlap::Yes
    );
    assert_eq!(
        meets(&busy("FREEBUSY:20260101T000000Z/P1D"), day.0, day.1),
        Overlap::No
    );
    let broken = event("DTSTART:demain");
    assert_eq!(meets(&broken, day.0, day.1), Overlap::Unknown);
    assert_eq!(kinds(&all(&broken)), [MissingStart]);
}

#[test]
fn a_task_with_a_due_date_only() {
    let calendar = fixture(include_str!("fixtures/ical/todo_due_only.ics"));
    let expansion = all(&calendar);
    assert_eq!(expansion.occurrences.len(), 1);
    let occurrence = &expansion.occurrences[0];
    assert_eq!(occurrence.start, occurrence.end);
}

// ---------------------------------------------------------------- alarmes

fn alarms(lines: &str, start: &str, end: &str) -> Vec<String> {
    let calendar = event(lines);
    let zones = ZoneResolver::for_calendar(&calendar, &paris());
    let window = window(start, end);
    let found = expand_alarms(&calendar, &window, &zones, &mut Budget::default());
    assert!(found.complete);
    found
        .alarms
        .iter()
        .map(|alarm| alarm.trigger.to_string())
        .collect()
}

#[test]
fn alarms_ring_before_after_and_again() {
    let series = "DTSTART;TZID=Europe/Paris:20260101T090000\nDURATION:PT1H\nRRULE:FREQ=DAILY\n";
    let alarm = |lines: &str| format!("{series}BEGIN:VALARM\nACTION:DISPLAY\n{lines}\nEND:VALARM");
    let day = ("2026-03-28T00:00:00Z", "2026-03-29T00:00:00Z");
    // Un jour avant : la veille à la même heure d'horloge, changement d'heure compris.
    assert_eq!(
        alarms(&alarm("TRIGGER:-P1D"), day.0, day.1),
        ["2026-03-28T08:00:00Z"]
    );
    assert_eq!(
        alarms(&alarm("TRIGGER:-PT24H"), day.0, day.1),
        ["2026-03-28T07:00:00Z"]
    );
    assert_eq!(
        alarms(
            &alarm("TRIGGER;RELATED=END:PT5M\nREPEAT:2\nDURATION:PT10M"),
            day.0,
            day.1
        ),
        [
            "2026-03-28T09:05:00Z",
            "2026-03-28T09:15:00Z",
            "2026-03-28T09:25:00Z"
        ]
    );
    // Date fixe : une fois pour toute la série.
    assert_eq!(
        alarms(
            &alarm("TRIGGER;VALUE=DATE-TIME:20260328T120000Z"),
            day.0,
            day.1
        ),
        ["2026-03-28T12:00:00Z"]
    );
    // La fin de la fenêtre est exclue, son début compris.
    let edges = |start, end| alarms(&alarm("TRIGGER:PT0S"), start, end).len();
    assert_eq!(edges("2026-01-05T08:00:00Z", "2026-01-06T08:00:00Z"), 1);
}

#[test]
fn an_override_rings_with_its_own_alarms() {
    let calendar = calendar(
        "BEGIN:VEVENT\nUID:1\nDTSTART:20260101T090000Z\nRRULE:FREQ=DAILY;COUNT=2\n\
         BEGIN:VALARM\nTRIGGER:-PT10M\nEND:VALARM\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\nRECURRENCE-ID:20260102T090000Z\nDTSTART:20260102T150000Z\n\
         BEGIN:VALARM\nTRIGGER:-PT30M\nEND:VALARM\nEND:VEVENT",
    );
    let zones = ZoneResolver::for_calendar(&calendar, &paris());
    let window = window("", FAR);
    let found = expand_alarms(&calendar, &window, &zones, &mut Budget::default());
    let triggers: Vec<_> = found
        .alarms
        .iter()
        .map(|alarm| alarm.trigger.to_string())
        .collect();
    assert_eq!(triggers, ["2026-01-01T08:50:00Z", "2026-01-02T14:30:00Z"]);
}

// ---------------------------------------------------------------- fuseaux

const NEW_YORK: &str = "BEGIN:VTIMEZONE\nTZID:Est\n\
     BEGIN:STANDARD\nDTSTART:19671029T020000\nRRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10;UNTIL=20061029T060000Z\n\
     TZOFFSETFROM:-0400\nTZOFFSETTO:-0500\nTZNAME:EST\nEND:STANDARD\n\
     BEGIN:DAYLIGHT\nDTSTART:19870405T020000\nRRULE:FREQ=YEARLY;BYDAY=1SU;BYMONTH=4;UNTIL=20060402T070000Z\n\
     TZOFFSETFROM:-0500\nTZOFFSETTO:-0400\nTZNAME:EDT\nEND:DAYLIGHT\n\
     BEGIN:DAYLIGHT\nDTSTART:20070311T020000\nRRULE:FREQ=YEARLY;BYDAY=2SU;BYMONTH=3\n\
     TZOFFSETFROM:-0500\nTZOFFSETTO:-0400\nTZNAME:EDT\nEND:DAYLIGHT\n\
     BEGIN:STANDARD\nDTSTART:20071104T020000\nRRULE:FREQ=YEARLY;BYDAY=1SU;BYMONTH=11\n\
     TZOFFSETFROM:-0400\nTZOFFSETTO:-0500\nTZNAME:EST\nEND:STANDARD\nEND:VTIMEZONE";

fn resolve(calendar: &Calendar, tzid: &str) -> (Zone, ZoneOrigin, Vec<DiagnosticKind>) {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let found = zones.resolve(tzid, &mut Budget::default());
    (found.zone, found.origin, found.diagnostics)
}

/// RFC 5545 §3.6.5, sous un nom que la base IANA ne connaît pas (« Est » en est un alias).
#[test]
fn the_zone_of_the_standard() {
    let text = NEW_YORK.replace("TZID:Est", "TZID:New York propre");
    let body = "BEGIN:VEVENT\nUID:1\nDTSTART;TZID=New York propre:19880101T120000\n\
         RRULE:FREQ=WEEKLY\nEND:VEVENT";
    let calendar = calendar(&format!("{text}\n{body}"));
    let (_, origin, noticed) = resolve(&calendar, "New York propre");
    assert_eq!(origin, ZoneOrigin::File);
    assert_eq!(noticed, [CustomTimeZone]);
    for year in 1988..2036 {
        let window = window(
            &format!("{year}-01-02T00:00:00Z"),
            &format!("{year}-12-31T00:00:00Z"),
        );
        for occurrence in expanded(&calendar, &window).occurrences {
            let start = occurrence.start;
            let expected = common::iana_offset("America/New_York", start.timestamp);
            let utc = start.timestamp.as_second() + i64::from(expected);
            let local = start.local.to_zoned(jiff::tz::TimeZone::UTC).unwrap();
            assert_eq!(local.timestamp().as_second(), utc, "{start:?}");
        }
    }
}

#[test]
fn gaps_and_folds_of_a_custom_zone() {
    let text = NEW_YORK.replace("TZID:Est", "TZID:Propre");
    let instant = |local: &str| {
        let body = format!("BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Propre:{local}\nEND:VEVENT");
        let calendar = calendar(&format!("{text}\n{body}"));
        all(&calendar).occurrences[0].start.timestamp.to_string()
    };
    assert_eq!(instant("20260308T015959"), "2026-03-08T06:59:59Z");
    assert_eq!(instant("20260308T023000"), "2026-03-08T07:30:00Z", "sautée");
    assert_eq!(instant("20260308T030000"), "2026-03-08T07:00:00Z");
    assert_eq!(instant("20261101T013000"), "2026-11-01T05:30:00Z", "double");
    assert_eq!(instant("20261101T020000"), "2026-11-01T07:00:00Z");
}

#[test]
fn names_of_windows_with_and_without_a_definition() {
    let calendar = fixture(include_str!("fixtures/ical/outlook_windows_zone.ics"));
    let berlin = Zone::iana("Europe/Berlin").unwrap();
    for (tzid, noticed) in [
        ("W. Europe Standard Time", vec![]),
        ("w. europe standard time  ", vec![TrailingSpaceInTzid]),
    ] {
        let expected = (berlin.clone(), ZoneOrigin::Windows, noticed);
        assert_eq!(resolve(&calendar, tzid), expected);
        assert_eq!(resolve(&event("DTSTART:20260101T000000Z"), tzid), expected);
    }
    let shown = resolve(&calendar, "(UTC+01:00) W. Europe");
    assert_eq!(shown.1, ZoneOrigin::Windows);
    let expansion = all(&calendar);
    assert!(!kinds(&expansion).contains(&TimeZoneMismatch));
    assert!(!kinds(&expansion).contains(&UnknownTimeZone));
}

#[test]
fn a_customized_zone_of_outlook() {
    let calendar = fixture(include_str!("fixtures/ical/outlook_custom_zone.ics"));
    let expansion = all(&calendar);
    assert_eq!(kinds(&expansion), [CustomTimeZone]);
    let start = &expansion.occurrences[0].start;
    assert_eq!(start.timestamp, at("2026-01-13T08:15:00Z"), "UTC+5:45");
}

#[test]
fn names_derived_from_an_iana_name() {
    let calendar = calendar(
        "BEGIN:VTIMEZONE\nTZID:Bureau\nX-LIC-LOCATION:Europe/Paris\nEND:VTIMEZONE\n\
         BEGIN:VTIMEZONE\nTZID:Agence\nTZID-ALIAS-OF:Europe/Paris\nEND:VTIMEZONE\n\
         BEGIN:VTIMEZONE\nTZID:Exchange\nX-MICROSOFT-CDO-TZID:3\nEND:VTIMEZONE",
    );
    for tzid in [
        "/freeassociation.sourceforge.net/Tzfile/Europe/Paris",
        "/freeassociation.sourceforge.net/Europe/Paris",
        "/mozilla.org/20050126_1/Europe/Paris",
        "Bureau",
        "Agence",
    ] {
        assert_eq!(
            resolve(&calendar, tzid),
            (paris(), ZoneOrigin::Alias, vec![])
        );
    }
    let (zone, origin, _) = resolve(&calendar, "Exchange");
    assert_eq!((zone, origin), (paris(), ZoneOrigin::Windows));
    let long = "/mozilla.org/20050126_1/America/Argentina/Buenos_Aires";
    assert_eq!(
        resolve(&calendar, long).0,
        Zone::iana("America/Argentina/Buenos_Aires").unwrap()
    );
    assert_eq!(resolve(&calendar, "europe/paris").1, ZoneOrigin::Iana);
    assert_eq!(resolve(&calendar, "UTC").0, Zone::Utc);
}

#[test]
fn an_unknown_zone_is_signalled() {
    let calendar = event("DTSTART;TZID=Nulle part:20260101T090000\nRRULE:FREQ=DAILY;COUNT=2");
    let expansion = all(&calendar);
    assert_eq!(kinds(&expansion), [UnknownTimeZone]);
    assert_eq!(
        expansion.occurrences[0].start.timestamp,
        at("2026-01-01T08:00:00Z"),
        "fuseau de l'agenda"
    );
    // Les bornes ne dépendent pas du fuseau de l'agenda, qui peut changer.
    assert_eq!(
        bounds(&calendar),
        (
            "2025-12-29T19:00:00Z".into(),
            Some("2026-01-04T21:00:00Z".into())
        )
    );
}

#[test]
fn the_embedded_database_wins_over_a_divergent_definition() {
    let zone = |to: &str| {
        calendar(&format!(
            "BEGIN:VTIMEZONE\nTZID:Europe/Paris\nBEGIN:STANDARD\nDTSTART:16010101T000000\n\
             TZOFFSETFROM:{to}\nTZOFFSETTO:{to}\nEND:STANDARD\nEND:VTIMEZONE\n\
             BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260101T090000\nEND:VEVENT"
        ))
    };
    let expansion = all(&zone("+0300"));
    assert_eq!(kinds(&expansion), [TimeZoneMismatch]);
    let start = expansion.occurrences[0].start.timestamp;
    assert_eq!(start, at("2026-01-01T08:00:00Z"));
    assert!(all(&zone("+0100")).diagnostics.is_empty());
}

#[test]
fn a_zone_without_standard_time() {
    let calendar = calendar(
        "BEGIN:VTIMEZONE\nTZID:Propre\nBEGIN:DAYLIGHT\nDTSTART:20200101T000000\n\
         TZOFFSETFROM:+0100\nTZOFFSETTO:+0230\nEND:DAYLIGHT\nEND:VTIMEZONE\n\
         BEGIN:VTIMEZONE\nTZID:Vide\nEND:VTIMEZONE\n\
         BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Propre:20260101T090000\nEND:VEVENT",
    );
    let expansion = all(&calendar);
    assert_eq!(kinds(&expansion), [CustomTimeZone]);
    let start = expansion.occurrences[0].start.timestamp;
    assert_eq!(start, at("2026-01-01T06:30:00Z"));
    assert_eq!(resolve(&calendar, "Vide").1, ZoneOrigin::Default);
}

#[test]
fn a_zone_with_too_many_changes_is_refused() {
    for (rule, budget) in [
        ("FREQ=HOURLY", Budget::default()),
        (
            "FREQ=SECONDLY;BYMONTH=2;BYMONTHDAY=30",
            Budget::new(1_000, 0),
        ),
    ] {
        let calendar = calendar(&format!(
            "BEGIN:VTIMEZONE\nTZID:Propre\nBEGIN:STANDARD\nDTSTART:20200101T000000\nRRULE:{rule}\n\
             TZOFFSETFROM:+0100\nTZOFFSETTO:+0200\nEND:STANDARD\nEND:VTIMEZONE"
        ));
        let zones = ZoneResolver::for_calendar(&calendar, &paris());
        let found = zones.resolve("Propre", &mut { budget });
        assert_eq!(found.origin, ZoneOrigin::Default);
        assert_eq!(found.diagnostics, [UnknownTimeZone]);
    }
}

#[test]
fn the_projection_carries_the_bounds() {
    let calendar = event(
        "DTSTART;TZID=Europe/Paris:20260101T090000\nDTEND;TZID=Europe/Paris:20260101T100000\n\
         RRULE:FREQ=WEEKLY;UNTIL=20260115T080000Z",
    );
    let zones = ZoneResolver::for_calendar(&calendar, &paris());
    let projection = CalendarProjection::of(&calendar, &zones, &mut Budget::default()).unwrap();
    assert_eq!(projection.bounds.first, at("2026-01-01T06:00:00Z"));
    assert_eq!(projection.bounds.last, Some(at("2026-01-15T11:00:00Z")));
}

// ---------------------------------------------------------------- bords

/// Nombres au bout de ce que lit le crate : ni arrêt, ni débordement, et les règles illisibles sont
/// signalées. Ce fichier est aussi une graine du fuzzing.
#[test]
fn extreme_numbers_are_harmless() {
    let calendar = fixture(include_str!("fixtures/ical/extreme_numbers.ics"));
    let zones = ZoneResolver::for_calendar(&calendar, &paris());
    for (start, end) in [
        ("", "9999-12-30T22:00:00Z"),
        ("-009999-01-02T01:59:59Z", "-009999-01-03T00:00:00Z"),
        ("2026-01-01T00:00:00Z", "2027-01-01T00:00:00Z"),
    ] {
        let window = window(start, end);
        let found = expand(&calendar, &window, &zones, &mut Budget::default());
        assert!(kinds(&found).contains(&InvalidRule));
        overlaps(&calendar, &window, &zones, &mut Budget::default());
        expand_alarms(&calendar, &window, &zones, &mut Budget::default());
    }
    series_bounds(&calendar, &zones, &mut Budget::default());
}

/// Un bord de fenêtre au milieu d'une seconde, avant comme après 1970.
#[test]
fn window_edges_keep_their_fraction() {
    for (day, before, after) in [
        ("20260101", "2025-12-31T23:59:59", "2026-01-01T00:00:0"),
        ("19600101", "1959-12-31T23:59:59", "1960-01-01T00:00:0"),
    ] {
        let instant = event(&format!("DTSTART:{day}T000000Z"));
        let lasting = event(&format!("DTSTART:{day}T000000Z\nDURATION:PT1S"));
        let far = "2100-01-01T00:00:00Z";
        let past = "1900-01-01T00:00:00Z";
        let zero = format!("{after}0Z");
        let half = format!("{after}0.5Z");
        let late = format!("{after}0.9Z");
        let one = format!("{after}1Z");
        let one_half = format!("{after}1.5Z");
        let early = format!("{before}.5Z");
        for (calendar, start, end, found) in [
            (&instant, early.as_str(), far, true),
            (&instant, &zero, far, true),
            (&instant, &half, far, false),
            (&instant, &half, &late, false),
            (&instant, past, &early, false),
            (&instant, past, &zero, false),
            (&instant, past, &half, true),
            (&lasting, &half, far, true),
            (&lasting, &half, &late, true),
            (&lasting, &one, far, false),
            (&lasting, &one_half, far, false),
        ] {
            let count = expanded(calendar, &window(start, end)).occurrences.len();
            assert_eq!(count, usize::from(found), "{start} {end}");
            let answer = if found { Overlap::Yes } else { Overlap::No };
            assert_eq!(meets(calendar, start, end), answer, "{start} {end}");
        }
        // Une échéance compte jusqu'à la fin comprise de la fenêtre.
        let due = calendar(&format!("BEGIN:VTODO\nUID:1\nDUE:{day}T000001Z\nEND:VTODO"));
        assert_eq!(meets(&due, past, &half), Overlap::No);
        assert_eq!(meets(&due, past, &one), Overlap::Yes);
        let finished = calendar(&format!(
            "BEGIN:VTODO\nUID:1\nCOMPLETED:{day}T000000Z\nEND:VTODO"
        ));
        assert_eq!(meets(&finished, &zero, far), Overlap::Yes);
        assert_eq!(meets(&finished, &half, far), Overlap::No);
        let alarm = event(&format!(
            "DTSTART:{day}T000000Z\nBEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:PT0S\nEND:VALARM"
        ));
        let zones = ZoneResolver::for_calendar(&alarm, &paris());
        for (start, end, count) in [
            (&early, &half, 1),
            (&zero, &half, 1),
            (&half, &one, 0),
            (&early, &zero, 0),
        ] {
            let window = window(start, end);
            let found = expand_alarms(&alarm, &window, &zones, &mut Budget::default());
            assert_eq!(found.alarms.len(), count, "{start} {end}");
        }
    }
}
