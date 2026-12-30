// SPDX-License-Identifier: AGPL-3.0-only

//! Dates, séries, exceptions et dates figées.

use super::*;

const WEEKLY: &str =
    "BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260105T100000\nDURATION:PT1H\n\
    RRULE:FREQ=WEEKLY;COUNT=4\nSUMMARY:Point\nX-A:1\nEND:VEVENT";

fn series(master: &str, exceptions: &[&str]) -> EventObject {
    let exceptions = exceptions
        .iter()
        .map(|lines| format!("\nBEGIN:VEVENT\nUID:1\n{lines}\nEND:VEVENT"));
    single(&calendar(
        &(master.to_string() + &exceptions.collect::<String>()),
    ))
}

fn patches(object: &EventObject) -> &Value {
    &object.object()["recurrenceOverrides"]
}

#[test]
fn an_exception_says_only_what_it_changes() {
    let one = series(
        WEEKLY,
        &[
            "RECURRENCE-ID;TZID=Europe/Paris:20260112T100000\nDTSTART;TZID=Europe/Paris:20260112T100000\nDURATION:PT1H\nSUMMARY:Point\nX-A:1",
            "RECURRENCE-ID:20260119T090000Z\nDTSTART;TZID=Europe/Paris:20260119T140000\nDURATION:PT2H\nSUMMARY:Autre\nLOCATION:Salle\nX-A:1",
        ],
    );
    let place = json!({"@type": "Location", "name": "Salle"});
    let patches = patches(&one);
    assert_eq!(patches["2026-01-12T10:00:00"], json!({}));
    let mut second = patches["2026-01-19T10:00:00"].clone();
    let locations = second.as_object_mut().unwrap().remove("locations").unwrap();
    assert_eq!(
        locations.as_object().unwrap().values().collect::<Vec<_>>(),
        [&place]
    );
    assert_eq!(
        second,
        json!({"start": "2026-01-19T14:00:00", "duration": "PT2H", "title": "Autre"})
    );
    assert_eq!(patches.as_object().unwrap().len(), 2);
    assert_eq!(one.fixed_dates(), None);
}

#[test]
fn renaming_the_place_of_one_occurrence_keeps_its_key() {
    let master = WEEKLY.replace("X-A:1", "LOCATION:Une salle au nom assez long\nGEO:1;2");
    let one = series(
        &master,
        &["RECURRENCE-ID;TZID=Europe/Paris:20260112T100000\nDURATION:PT1H\nSUMMARY:Point\nLOCATION:Autre\nGEO:1;2"],
    );
    let patch = patches(&one)["2026-01-12T10:00:00"].as_object().unwrap();
    let (path, value) = patch.iter().next().unwrap();
    assert!(patch.len() == 1 && path.starts_with("locations/") && path.ends_with("/name"));
    assert_eq!(value, "Autre");
}

#[test]
fn what_the_draft_forbids_to_patch_stays_that_of_the_series() {
    let one = series(
        &WEEKLY.replace("X-A:1", "ORGANIZER:mailto:a@example.org\nCLASS:PUBLIC"),
        &["RECURRENCE-ID;TZID=Europe/Paris:20260112T100000\nDURATION:PT1H\nORGANIZER:mailto:b@example.org\nCLASS:CONFIDENTIAL\nPRIORITY:1"],
    );
    // La plus restrictive de toute la série.
    assert_eq!(one.object()["privacy"], "secret");
    assert_eq!(
        one.object()["organizerCalendarAddress"],
        "mailto:a@example.org"
    );
    let patch = patches(&one)["2026-01-12T10:00:00"].as_object().unwrap();
    assert!(!patch.contains_key("privacy") && !patch.contains_key("organizerCalendarAddress"));
    assert_eq!(patch["priority"], 1);
}

#[test]
fn an_exception_without_its_series_is_an_event() {
    let lines = "RECURRENCE-ID;TZID=Europe/Paris:20260112T100000\nDTSTART:20260112T110000Z";
    let mut one = said(lines);
    assert_eq!(one["recurrenceId"], "2026-01-12T10:00:00");
    assert_eq!(one["recurrenceIdTimeZone"], "Europe/Paris");
    assert_eq!(one["start"].take(), json!("2026-01-12T11:00:00"));
    // Un événement qui ne se répète pas n'a pas d'exception.
    let master = WEEKLY.replace("RRULE:FREQ=WEEKLY;COUNT=4\n", "");
    let both = calendar(&format!(
        "{master}\nBEGIN:VEVENT\nUID:1\n{lines}\nEND:VEVENT"
    ));
    assert_eq!(view(&both).objects().len(), 2);
    assert!(check(&both));
}

#[test]
fn an_exception_wins_over_a_removed_date_and_a_removed_date_over_an_added_one() {
    let master = WEEKLY.replace(
        "X-A:1",
        "EXDATE;TZID=Europe/Paris:20260112T100000,20260119T100000,20260301T100000\n\
         RDATE;TZID=Europe/Paris:20260301T100000,20260401T100000",
    );
    let text = format!(
        "{master}\nBEGIN:VEVENT\nUID:1\nRECURRENCE-ID;TZID=Europe/Paris:20260112T100000\nDTSTART;TZID=Europe/Paris:20260113T100000\nDURATION:PT1H\nEND:VEVENT"
    );
    let calendar = calendar(&text);
    let one = single(&calendar);
    assert_eq!(
        patches(&one)["2026-01-12T10:00:00"]["start"],
        "2026-01-13T10:00:00"
    );
    assert_eq!(
        patches(&one)["2026-01-19T10:00:00"],
        json!({"excluded": true})
    );
    assert_eq!(
        patches(&one)["2026-03-01T10:00:00"],
        json!({"excluded": true})
    );
    assert_eq!(patches(&one)["2026-04-01T10:00:00"], json!({}));
    assert!(check(&calendar));
}

#[test]
fn rules_are_said_without_their_defaults() {
    let start = "DTSTART;TZID=Europe/Paris:20260105T100000";
    for (rule, expected) in [
        (
            "FREQ=WEEKLY;INTERVAL=1;WKST=MO;BYDAY=TU,MO",
            json!({"frequency": "weekly",
            "byDay": [{"@type": "NDay", "day": "mo"}, {"@type": "NDay", "day": "tu"}]}),
        ),
        (
            "FREQ=MONTHLY;INTERVAL=2;BYDAY=-1FR;BYMONTH=1,3;WKST=SU;BYSETPOS=1",
            json!({
            "frequency": "monthly", "interval": 2, "firstDayOfWeek": "su", "byMonth": ["1", "3"],
            "byDay": [{"@type": "NDay", "day": "fr", "nthOfPeriod": -1}], "bySetPosition": [1]}),
        ),
        (
            "RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=FORWARD;BYMONTHDAY=29;BYMONTH=2;COUNT=3",
            json!({
            "frequency": "yearly", "skip": "forward", "byMonth": ["2"], "byMonthDay": [29], "count": 3}),
        ),
        // Fin en UTC : l'heure de la série.
        (
            "FREQ=DAILY;UNTIL=20260710T080000Z",
            json!({"frequency": "daily", "until": "2026-07-10T10:00:00"}),
        ),
        (
            "FREQ=DAILY;UNTIL=20260710",
            json!({"frequency": "daily", "until": "2026-07-10T23:59:59"}),
        ),
    ] {
        let calendar = event(&format!("{start}\nRRULE:{rule}"));
        let one = single(&calendar);
        let mut expected = expected;
        expected["@type"] = json!("RecurrenceRule");
        assert_eq!(one.object()["recurrenceRule"], expected, "{rule}");
        assert_eq!(one.fixed_dates(), None);
        assert!(check(&calendar));
    }
    let days = said("DTSTART;VALUE=DATE:20260105\nRRULE:FREQ=DAILY;UNTIL=20260107;BYHOUR=3");
    assert_eq!(
        days["recurrenceRule"],
        json!({"@type": "RecurrenceRule", "frequency": "daily", "until": "2026-01-07T00:00:00"})
    );
}

#[test]
fn a_series_that_json_cannot_say_has_fixed_dates() {
    let extra = Some(FixedDates::ExtraRules);
    for (lines, fixed) in [
        ("RRULE:FREQ=DAILY;COUNT=3\nRRULE:FREQ=WEEKLY;COUNT=2", extra),
        (
            "RRULE:FREQ=DAILY;COUNT=9\nEXRULE:FREQ=WEEKLY;COUNT=2",
            extra,
        ),
        ("RRULE:FREQ=DAILY;COUNT=9;UNTIL=20260107T000000Z", extra),
        ("RRULE:RSCALE=HEBREW;FREQ=YEARLY", extra),
        ("RRULE:FREQ=JAMAIS", extra),
        ("RRULE:FREQ=DAILY\nEXDATE:demain", extra),
        // Un jour retiré d'une série qui a plusieurs dates par jour.
        (
            "RRULE:FREQ=HOURLY;COUNT=90\nEXDATE;VALUE=DATE:20260106",
            extra,
        ),
        // 02:30 a lieu deux fois ; l'exception vise la seconde.
        (
            "RRULE:FREQ=DAILY;UNTIL=20271031T003000Z\nEXDATE:20261025T013000Z",
            extra,
        ),
        ("RRULE:FREQ=DAILY\nEXDATE;VALUE=DATE:20260106", None),
    ] {
        let one = single(&event(&format!(
            "DTSTART;TZID=Europe/Paris:20260105T023000\n{lines}"
        )));
        assert_eq!(one.fixed_dates(), fixed, "{lines}");
        let kept = one
            .object()
            .get("iCalendar")
            .is_some_and(|kept| kept.get("properties").is_some());
        // L'heure double n'a pas de ligne sans équivalent, et une date écartée est dite.
        assert!(
            kept == fixed.is_some() || lines.contains("013000Z"),
            "{lines}"
        );
    }
    let one = series(
        WEEKLY,
        &["RECURRENCE-ID;RANGE=THISANDFUTURE;TZID=Europe/Paris:20260112T100000\nDTSTART;TZID=Europe/Paris:20260112T120000\nDURATION:PT1H\nSUMMARY:Point\nX-A:1"],
    );
    assert_eq!(one.fixed_dates(), Some(FixedDates::ThisAndFuture));
    let patch = &patches(&one)["2026-01-12T10:00:00"];
    assert!(patch.to_string().contains("THISANDFUTURE"), "{patch}");
    // Deux exceptions d'une même date.
    let again = "RECURRENCE-ID;TZID=Europe/Paris:20260112T100000\nSUMMARY:b";
    let one = series(WEEKLY, &[again, again]);
    assert_eq!(one.fixed_dates(), extra);
    assert_eq!(one.object()["iCalendar"]["components"][0][0], "vevent");
}

const CUSTOM: &str = "BEGIN:VTIMEZONE\nTZID:Maison\nBEGIN:STANDARD\nDTSTART:19700101T000000\n\
    TZOFFSETFROM:+0530\nTZOFFSETTO:+0530\nEND:STANDARD\nEND:VTIMEZONE";

#[test]
fn a_zone_without_a_name_is_said_in_utc() {
    let text = |rest: &str| {
        calendar(&format!(
            "{CUSTOM}\nBEGIN:VEVENT\nUID:1\nDTSTART;TZID=Maison:20260105T100000\nDTEND;TZID=Maison:20260105T110000\n{rest}\nEND:VEVENT"
        ))
    };
    let alone = text("SUMMARY:x");
    let one = single(&alone);
    assert_eq!(one.object()["start"], "2026-01-05T04:30:00");
    assert_eq!(one.object()["timeZone"], "Etc/UTC");
    assert_eq!(one.object()["duration"], "PT1H");
    let mut start = from("dtstart");
    start["parameters"] = json!({"tzid": "Maison"});
    assert_eq!(
        one.object()["iCalendar"]["convertedProperties"]["start"],
        start
    );
    // Ses instants sont justes : rien n'est figé.
    assert_eq!(one.fixed_dates(), None);
    assert!(check(&alone));
    let one = single(&text("RRULE:FREQ=DAILY;UNTIL=20260110T043000Z"));
    assert_eq!(one.fixed_dates(), Some(FixedDates::UnknownZone));
    assert_eq!(
        one.object()["recurrenceRule"]["until"],
        "2026-01-10T04:30:00"
    );
}

#[test]
fn known_zones_have_their_iana_name() {
    for (tzid, zone) in [
        ("Romance Standard Time", "Europe/Paris"),
        ("/mozilla.org/20050126_1/Europe/Berlin", "Europe/Berlin"),
        ("Europe/Paris", "Europe/Paris"),
    ] {
        let one = said(&format!(
            "DTSTART;TZID={tzid}:20260105T100000\nRRULE:FREQ=DAILY"
        ));
        assert_eq!(one["timeZone"], zone, "{tzid}");
        assert_eq!(one.get("iCalendar").is_some(), tzid != zone);
    }
    // Inconnu : celui de l'agenda sert à placer l'instant, et n'est pas donné pour le sien.
    let calendar = event("DTSTART;TZID=Nulle part:20260105T100000");
    let (view, kinds) = read(&calendar).unwrap();
    let one = view.objects()[0].object();
    assert_eq!(
        (&one["start"], &one["timeZone"]),
        (&json!("2026-01-05T09:00:00"), &json!("Etc/UTC"))
    );
    assert!(kinds.contains(&DiagnosticKind::UnknownTimeZone));
    // Le jour du changement d'heure dure 25 heures ; l'UTC ne le saurait pas.
    for (start, length) in [("20261025T023000", "PT25H"), ("20260105T100000", "P1D")] {
        let calendar = event(&format!("DTSTART;TZID=Nulle part:{start}\nDURATION:P1D"));
        let (view, _) = read(&calendar).unwrap();
        assert_eq!(view.objects()[0].object()["duration"], length);
    }
}

#[test]
fn odd_ends_keep_their_line() {
    let start = "DTSTART;TZID=Europe/Paris:20260328T100000";
    for (lines, duration, line) in [
        // L'heure d'été raccourcit la journée : temps écoulé.
        (
            format!("{start}\nDTEND;TZID=Europe/Paris:20260329T100000"),
            Some("PT23H"),
            false,
        ),
        (format!("{start}\nDURATION:P1D"), Some("P1D"), false),
        (
            format!("{start}\nDTEND;TZID=Europe/Paris:20260328T090000"),
            None,
            true,
        ),
        (
            format!("{start}\nDTEND;TZID=Europe/Paris:20260328T100000"),
            Some("PT0S"),
            false,
        ),
        (format!("{start}\nDURATION:-PT1H"), None, true),
        (
            format!("{start}\nDTEND:demain\nDURATION:PT1H"),
            Some("PT1H"),
            true,
        ),
        (
            format!("{start}\nDTEND:20260328T100000Z\nDURATION:PT9H"),
            Some("PT1H"),
            true,
        ),
        (
            "DTSTART;VALUE=DATE:20260328\nDTEND;VALUE=DATE:20260328".into(),
            Some("P1D"),
            false,
        ),
        (
            "DTSTART;VALUE=DATE:20260328\nDTEND:20260329T120000".into(),
            Some("P2D"),
            true,
        ),
    ] {
        let one = said(&lines);
        assert_eq!(
            one.get("duration").and_then(Value::as_str),
            duration,
            "{lines}"
        );
        let kept = one["iCalendar"].get("properties").is_some();
        assert_eq!(kept, line, "{lines}\n{one:#}");
        assert!(check(&event(&lines)), "{lines}");
    }
}

#[test]
fn an_event_without_a_start_is_still_an_event() {
    let one = said("SUMMARY:x\nRRULE:FREQ=DAILY");
    assert_eq!(one["title"], "x");
    assert_eq!(one.get("start"), None);
    assert_eq!(one.get("recurrenceRule"), None);
    // Exception dont la date d'origine est illisible : gardée avec la série.
    let one = series(WEEKLY, &["RECURRENCE-ID:hier\nDTSTART:20260105T100000Z"]);
    assert_eq!(one.fixed_dates(), Some(FixedDates::ExtraRules));
    assert_eq!(one.object()["iCalendar"]["components"][0][0], "vevent");
    let one = said("RECURRENCE-ID:hier\nDTSTART:20260105T100000Z");
    assert_eq!(one["start"], "2026-01-05T10:00:00");
}

#[test]
fn only_events_are_read_in_the_order_of_the_text() {
    let text = calendar(
        "BEGIN:VTODO\nUID:t\nEND:VTODO\n\
         BEGIN:VEVENT\nUID:b\nRECURRENCE-ID:20260101T000000Z\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:a\nDTSTART:20260101T000000Z\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:b\nDTSTART:20260102T000000Z\nEND:VEVENT\n\
         BEGIN:VEVENT\nDTSTART:20260102T000000Z\nEND:VEVENT",
    );
    let view = view(&text);
    let uids: Vec<_> = view
        .objects()
        .iter()
        .map(|one| one.object()["uid"].as_str().unwrap())
        .collect();
    assert_eq!(uids[..3], ["b", "a", "b"]);
    assert!(uids[3].starts_with("urn:uuid:"));
    assert!(super::view(&calendar("BEGIN:VTODO\nUID:t\nEND:VTODO"))
        .objects()
        .is_empty());
}

#[test]
fn an_exhausted_budget_is_an_error() {
    let text = calendar(WEEKLY);
    let zones = ZoneResolver::for_calendar(&text, &paris());
    let read = |work| {
        EventView::read(
            &text,
            &zones,
            &mut Budget::new(work, 0),
            &ReadOptions::default(),
        )
    };
    assert!(read(10_000).is_ok());
    for work in [0, 1, 5, 9] {
        let error = read(work).err();
        assert_eq!(
            error,
            Some(ConvertError::TooLarge {
                limit: JsonLimit::Work
            }),
            "{work}"
        );
    }
}

/// Cas trouvés par le modèle aléatoire.
#[test]
fn dates_written_in_another_form_are_the_same() {
    let start = "UID:1\nDTSTART;TZID=Europe/Paris:20260101T023000\n";
    let both = |first: &str, second: &str| {
        calendar(&format!(
            "BEGIN:VEVENT\n{first}\nEND:VEVENT\nBEGIN:VEVENT\nUID:1\n{second}\nEND:VEVENT"
        ))
    };
    // Une date retirée sans fuseau est dans celui de la série.
    let floating = event(&format!(
        "{start}RRULE:FREQ=DAILY;COUNT=3\nEXDATE:20260102T023000"
    ));
    assert!(check(&floating));
    let read = single(&floating);
    assert!(read.object()["recurrenceOverrides"]
        .get("2026-01-02T02:30:00")
        .is_some());
    // Un jour de New York dure une heure de plus que celui de Paris qui change d'heure.
    let abroad = event(&format!(
        "{start}DURATION:P1D\nRDATE;TZID=America/New_York:20260328T013000"
    ));
    assert!(check(&abroad));
    let read = single(&abroad);
    assert_eq!(
        read.object()["recurrenceOverrides"]["2026-03-28T06:30:00"]["duration"],
        "PT24H"
    );
    // Un instant n'a pas d'heure flottante.
    let instant = single(&event("DTSTART:20260101T023000\nRDATE:20260102T023000Z"));
    assert_eq!(instant.fixed_dates(), Some(FixedDates::ExtraRules));
    // Un jour ne désigne pas une date parmi plusieurs.
    let hourly = both(
        &format!("{start}RRULE:FREQ=HOURLY;COUNT=30"),
        "RECURRENCE-ID;VALUE=DATE:20260101",
    );
    assert_eq!(single(&hourly).fixed_dates(), Some(FixedDates::ExtraRules));
    // Il désigne la seule de l'événement.
    let one = both(
        start,
        "RECURRENCE-ID;VALUE=DATE:20260101\nDTSTART:20260105T100000Z",
    );
    assert!(check(&one));
    assert_eq!(
        view(&one).objects()[1].object()["recurrenceId"],
        "2026-01-01T02:30:00"
    );
}
