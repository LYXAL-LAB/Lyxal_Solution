// SPDX-License-Identifier: AGPL-3.0-only

//! Cas connus des logiciels d'agenda : fichiers écrits pour Lyxal, sans
//! aucune donnée réelle. Ici, ce qui vaut sans fuseau ni récurrence (sous-lot 14a).

use lyxal_dav::{
    ical::{
        check_resource, parse_calendar, parse_calendar_import, split_by_uid, Calendar,
        CalendarProjection, Classification, Component, ComponentKind, Property, ResourceError,
        ResourceKind, Status, Value,
    },
    recur::ExactDates,
    tz::{Zone, ZoneResolver},
    Budget, Diagnostic, DiagnosticKind, Limits, Parsed,
};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("fixtures/ical/", $name)).as_slice()
    };
}

fn read(input: &[u8]) -> Parsed<Calendar> {
    let parsed = parse_calendar(input, &Limits::default()).unwrap();
    assert_eq!(parsed.value.source().as_str().as_bytes(), input);
    parsed
}

fn first(calendar: &Calendar, kind: ComponentKind) -> &Component {
    calendar
        .top_level()
        .map(|(_, component)| component)
        .find(|component| *component.kind() == kind)
        .unwrap()
}

fn kinds(diagnostics: &[Diagnostic]) -> Vec<DiagnosticKind> {
    diagnostics.iter().map(|d| d.kind).collect()
}

fn param<'c>(component: &'c Component, name: &Property, param: &str) -> Option<&'c str> {
    component.entry(name).and_then(|entry| entry.param(param))
}

#[test]
fn apple_event_keeps_its_private_properties() {
    let parsed = read(fixture!("apple_event.ics"));
    assert!(parsed.diagnostics.is_empty());
    let event = first(&parsed.value, ComponentKind::VEvent);
    assert_eq!(
        event.entry(&Property::Location).unwrap().text(),
        Some("Atelier des Lilas\n12 rue de l'Exemple, 75000 Paris")
    );
    let place = event
        .entry(&Property::parse("X-APPLE-STRUCTURED-LOCATION"))
        .unwrap();
    assert_eq!(
        place.values(),
        [Value::Uri("geo:48.850000,2.350000".into())]
    );
    assert_eq!(
        place.param("x-address"),
        Some("12 rue de l'Exemple\\\\n75000 Paris")
    );
    let projection = project(&parsed.value).unwrap();
    assert!(projection.recurring && projection.has_alarm && !projection.transparent);
    assert_eq!(projection.kind, ResourceKind::Event);
}

#[test]
fn apple_birthday_starts_in_1604() {
    let parsed = read(fixture!("apple_birthday_1604.ics"));
    let event = first(&parsed.value, ComponentKind::VEvent);
    let Value::Date(date) = event.entry(&Property::Dtstart).unwrap().values()[0] else {
        panic!("date attendue");
    };
    assert_eq!((date.year(), date.month(), date.day()), (1604, 4, 12));
    let projection = project(&parsed.value).unwrap();
    assert!(projection.transparent && projection.recurring);
}

#[test]
fn outlook_zone_names_keep_their_trailing_space() {
    let parsed = read(fixture!("outlook_windows_zone.ics"));
    assert_eq!(
        parsed.diagnostics,
        [Diagnostic {
            kind: DiagnosticKind::MethodPresent,
            line: 4
        }]
    );
    let zone = first(&parsed.value, ComponentKind::VTimeZone);
    let event = first(&parsed.value, ComponentKind::VEvent);
    let name = "W. Europe Standard Time ";
    assert_eq!(zone.entry(&Property::Tzid).unwrap().text(), Some(name));
    assert_eq!(param(event, &Property::Dtstart, "TZID"), Some(name));
    // L'objet découpé garde son fuseau et perd `METHOD`.
    let groups = split_by_uid(&parsed.value);
    let text = groups[0].render(&Limits::default()).unwrap();
    assert!(text.contains("BEGIN:VTIMEZONE") && !text.contains("METHOD"));
}

#[test]
fn an_organizer_without_an_address_is_accepted() {
    let parsed = read(fixture!("outlook_custom_zone.ics"));
    assert!(parsed.diagnostics.is_empty());
    let projection = project(&parsed.value).unwrap();
    assert_eq!(projection.organizer, None);
}

#[test]
fn addresses_are_found_outside_mailto() {
    let parsed = read(fixture!("exchange_email_param.ics"));
    let projection = project(&parsed.value).unwrap();
    assert_eq!(projection.attendee_count, 2);
    assert_eq!(projection.organizer.unwrap().as_str(), "alice@example.org");
    let event = first(&parsed.value, ComponentKind::VEvent);
    let addresses: Vec<_> = event
        .entries_named(&Property::Attendee)
        .map(|entry| entry.address().unwrap().as_str().to_string())
        .collect();
    assert_eq!(addresses, ["bob@example.org", "chloe@example.org"]);
}

#[test]
fn google_lists_of_dates_and_an_empty_duration_are_read() {
    let parsed = read(fixture!("google_until_date.ics"));
    assert!(parsed.diagnostics.is_empty());
    let event = first(&parsed.value, ComponentKind::VEvent);
    assert_eq!(event.entry(&Property::Exdate).unwrap().values().len(), 2);
    assert_eq!(
        event.entry(&Property::Rrule).unwrap().values(),
        [Value::Recur("FREQ=DAILY;UNTIL=20260120".into())]
    );
    assert_eq!(
        project(&parsed.value).unwrap().status,
        Some(Status::Confirmed)
    );
}

#[test]
fn an_override_may_come_before_its_master() {
    let parsed = read(fixture!("evolution_override_first.ics"));
    let projection = project(&parsed.value).unwrap();
    assert_eq!(projection.sequence, 2, "SEQUENCE du maître");
    assert_eq!(projection.class, Classification::Confidential);
    assert!(projection.recurring);
}

#[test]
fn tasks_need_no_start_date() {
    for (input, bare) in [
        (fixture!("todo_due_only.ics"), true),
        (fixture!("todo_undated.ics"), false),
    ] {
        let parsed = read(input);
        assert_eq!(
            kinds(&parsed.diagnostics),
            if bare {
                vec![DiagnosticKind::BareLineFeed]
            } else {
                vec![]
            }
        );
        let projection = project(&parsed.value).unwrap();
        assert_eq!(projection.kind, ResourceKind::Todo);
        assert!(projection.transparent && !projection.recurring);
    }
}

#[test]
fn extensions_and_unknown_parts_are_read_and_kept() {
    let parsed = read(fixture!("extensions.ics"));
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let event = first(&parsed.value, ComponentKind::VEvent);
    let values = |name: &str| {
        event
            .entry(&Property::parse(name))
            .unwrap()
            .values()
            .to_vec()
    };
    assert_eq!(
        values("CATEGORIES"),
        [
            Value::Text("Musique".into()),
            Value::Text("Sortie, soirée".into())
        ]
    );
    assert_eq!(values("GEO"), [Value::Float(48.8566), Value::Float(2.3522)]);
    assert_eq!(values("IMAGE"), [Value::Base64("iVBORw0KGgo=".into())]);
    assert_eq!(values("REQUEST-STATUS").len(), 2);
    assert_eq!(
        values("X-TYPE-INCONNU"),
        [Value::Raw("a\\,b;c".into())],
        "type inconnu : tel quel"
    );
    assert_eq!(
        param(event, &Property::Conference, "LABEL"),
        Some("Salle \"A\"")
    );
    let (id, _) = parsed.value.top_level().next().unwrap();
    let children: Vec<_> = parsed
        .value
        .children(id)
        .map(|(_, child)| child.kind().as_str().to_string())
        .collect();
    assert_eq!(children, ["PARTICIPANT", "X-COMPOSANT-MAISON", "VALARM"]);
}

#[test]
fn sloppy_files_are_accepted_and_reported() {
    let parsed = read(fixture!("sloppy.ics"));
    let found: Vec<_> = parsed
        .diagnostics
        .iter()
        .map(|d| (d.kind, d.line))
        .collect();
    assert_eq!(
        found,
        [
            (DiagnosticKind::BareLineFeed, 1),
            (DiagnosticKind::EmptyLine, 3),
            (DiagnosticKind::InvalidDateValue, 6),
            (DiagnosticKind::InvalidDateValue, 7),
            (DiagnosticKind::DuplicateSingleProperty, 9),
            (DiagnosticKind::InvalidLine, 10),
            (DiagnosticKind::ControlCharacter, 11),
            (DiagnosticKind::InvalidValue, 12),
        ]
    );
    let event = first(&parsed.value, ComponentKind::VEvent);
    assert_eq!(
        event.entry(&Property::Summary).unwrap().text(),
        Some("Première")
    );
    assert_eq!(project(&parsed.value).unwrap().sequence, 0);
}

/// Un vieux logiciel compte les octets : il coupe un accent dans une valeur et dans un paramètre.
#[test]
fn a_fold_inside_a_character_is_repaired() {
    let input = b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:1\r\nATTENDEE;CN=Chlo\xc3\r\n \xa9:mailto:c@example.org\r\nSUMMARY:R\xc3\r\n \xa9union\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let parsed = parse_calendar(input, &Limits::default()).unwrap();
    assert_eq!(
        parsed.diagnostics,
        [Diagnostic {
            kind: DiagnosticKind::FoldInsideCharacter,
            line: 4
        }]
    );
    let event = first(&parsed.value, ComponentKind::VEvent);
    assert_eq!(param(event, &Property::Attendee, "CN"), Some("Chloé"));
    let summary = event.entry(&Property::Summary).unwrap();
    assert_eq!(summary.text(), Some("Réunion"));
    assert!(parsed.value.source().as_str().contains("Ré\r\n union"));
}

#[test]
fn an_import_replaces_invalid_bytes_that_a_deposit_refuses() {
    let input = b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:1\r\nSUMMARY:caf\xe9\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    assert!(parse_calendar(input, &Limits::default()).is_err());
    let parsed = parse_calendar_import(input, &Limits::import()).unwrap();
    assert_eq!(
        parsed.diagnostics,
        [Diagnostic {
            kind: DiagnosticKind::InvalidUtf8Replaced,
            line: 4
        }]
    );
    assert!(parsed.value.source().as_str().contains("caf\u{fffd}"));
}

/// Un objet : composants donnés sous forme de lignes séparées par `|`.
fn object(body: &str) -> String {
    format!("BEGIN:VCALENDAR|VERSION:2.0|{body}|END:VCALENDAR|").replace('|', "\r\n")
}

#[test]
fn resource_rules_of_caldav() {
    let check = |body: &str| check_resource(&read(object(body).as_bytes()).value);
    let event = "BEGIN:VEVENT|UID:1|END:VEVENT";
    assert_eq!(check(event), Ok(ResourceKind::Event));
    assert_eq!(
        check("BEGIN:VEVENT|UID:1|END:VEVENT|BEGIN:VTODO|UID:1|END:VTODO"),
        Err(ResourceError::MixedComponents)
    );
    assert_eq!(
        check("BEGIN:VEVENT|UID:1|END:VEVENT|BEGIN:VEVENT|UID:2|END:VEVENT"),
        Err(ResourceError::MixedUids)
    );
    assert_eq!(
        check("BEGIN:VEVENT|UID: |END:VEVENT"),
        Err(ResourceError::MissingUid)
    );
    assert_eq!(
        check("BEGIN:VTIMEZONE|TZID:x|END:VTIMEZONE"),
        Err(ResourceError::UnsupportedComponent)
    );
    let two = object(event).repeat(2);
    assert_eq!(
        check_resource(&read(two.as_bytes()).value),
        Err(ResourceError::MultipleCalendars)
    );
}

#[test]
fn an_import_is_split_by_uid() {
    let zone = |name: &str, offset: &str| {
        format!("BEGIN:VTIMEZONE|TZID:{name}|BEGIN:STANDARD|TZOFFSETTO:{offset}|END:STANDARD|END:VTIMEZONE")
    };
    let event = |uid: &str, zone: &str, extra: &str| {
        format!("BEGIN:VEVENT|{uid}DTSTART;TZID={zone}:20260113T140000|{extra}END:VEVENT")
    };
    let one = object(&format!(
        "METHOD:PUBLISH|X-WR-CALNAME:Travail|{}|{}|{}|{}|{}",
        zone("A", "+0100"),
        zone("B", "+0200"),
        event("UID:1|", "A", ""),
        event("UID:2|", "B", ""),
        event("", "A", ""),
    ));
    let two = object(&format!(
        "{}|{}",
        zone("A", "+0300"),
        event("UID:1|", "A", "RECURRENCE-ID:20260120T140000Z|"),
    ));
    let parsed = parse_calendar_import(format!("{one}{two}").as_bytes(), &Limits::import());
    let parsed = parsed.unwrap();
    let groups = split_by_uid(&parsed.value);
    let uids: Vec<_> = groups.iter().map(|group| group.uid()).collect();
    assert_eq!(uids, [Some("1"), Some("2"), None]);
    assert_eq!(
        kinds(groups[0].diagnostics()),
        [DiagnosticKind::ConflictingTimeZones]
    );
    assert!(groups[1].diagnostics().is_empty());

    let limits = Limits::default();
    let first = groups[0].render(&limits).unwrap();
    assert_eq!(first.matches("BEGIN:VEVENT").count(), 2);
    assert_eq!(first.matches("BEGIN:VTIMEZONE").count(), 1);
    assert!(first.contains("TZOFFSETTO:+0100") && first.contains("X-WR-CALNAME:Travail"));
    assert_eq!(
        check_resource(&read(first.as_bytes()).value),
        Ok(ResourceKind::Event)
    );
    let second = groups[1].render(&limits).unwrap();
    assert!(second.contains("TZID:B") && !second.contains("TZID:A"));

    let small = Limits {
        max_input_bytes: 100,
        ..limits
    };
    assert!(groups[0].render(&small).is_err());
}

#[test]
fn projection_defaults_to_the_safest_reading() {
    let project = |body: &str| {
        project(&read(object(&format!("BEGIN:VEVENT|UID:1|{body}END:VEVENT")).as_bytes()).value)
            .unwrap()
    };
    let plain = project("");
    assert_eq!(plain.class, Classification::Public);
    assert!(!plain.transparent && !plain.recurring && !plain.has_alarm);
    assert_eq!(project("CLASS:X-INTERNE|").class, Classification::Private);
    assert_eq!(project("SEQUENCE:-4|").sequence, 0);
    assert_eq!(project("STATUS:X-ATTENTE|").status, None);
    assert!(project("TRANSP:transparent|").transparent);
    let debug = format!("{:?}", project("ORGANIZER:mailto:alice@example.org|"));
    assert!(!debug.contains("alice") && !debug.contains("uid"));
}

#[test]
fn several_classes_or_an_unreadable_one_hide_the_event() {
    let class = |lines: &str| {
        let text = object(&format!("BEGIN:VEVENT|UID:1|{lines}END:VEVENT"));
        project(&read(text.as_bytes()).value).unwrap().class
    };
    assert_eq!(class("CLASS:|"), Classification::Private);
    assert_eq!(class("CLASS;VALUE=BINARY:PUBLIC|"), Classification::Private);
    assert_eq!(
        class("CLASS:PUBLIC|CLASS:confidential|"),
        Classification::Confidential
    );
    assert_eq!(
        class("CLASS:CONFIDENTIAL|CLASS:PUBLIC|"),
        Classification::Confidential
    );
}

/// Dates exactes et exceptions reçues sans leur série.
#[test]
fn dates_a_base_can_judge_alone() {
    let project = |body: &str| project(&read(object(body).as_bytes()).value).unwrap();
    let event = |body: &str| project(&format!("BEGIN:VEVENT|UID:1|{body}END:VEVENT"));
    let exact = |body: &str| {
        let ExactDates { start, end } = event(body).exact?;
        Some((start.to_string(), end.to_string()))
    };
    let day = |hour: u8| format!("2025-03-05T{hour:02}:00:00Z");
    let paris = "DTSTART;TZID=Europe/Paris:20250305T100000|DURATION:PT1H|";
    assert_eq!(exact(paris), Some((day(9), day(10))));
    assert_eq!(exact("DTSTART:20250305T090000Z|"), Some((day(9), day(9))));
    for unsure in [
        "DTSTART:20250305T090000|",
        "DTSTART;VALUE=DATE:20250305|",
        "DTSTART;TZID=Inconnu:20250305T090000|",
        "DTSTART:20250305T090000Z|RRULE:FREQ=DAILY;COUNT=1|",
        "DTSTART:20250305T090000Z|RECURRENCE-ID:20250305T090000Z|",
        "",
    ] {
        assert_eq!(exact(unsure), None, "{unsure}");
    }
    assert!(event(paris).detached.is_empty());

    let date = |at: &str| {
        format!("BEGIN:VEVENT|UID:1|RECURRENCE-ID;TZID=Europe/Paris:{at}|DTSTART:20250101T000000Z|END:VEVENT|")
    };
    let two = date("20250312T100000") + &date("20250305T100000") + &date("20250305T100000");
    let two = two.trim_end_matches('|');
    let detached = project(two).detached;
    let detached: Vec<String> = detached.iter().map(ToString::to_string).collect();
    assert_eq!(detached, ["2025-03-05T10:00:00", "2025-03-12T10:00:00"]);
    let series = format!("BEGIN:VEVENT|UID:1|{paris}RRULE:FREQ=WEEKLY|END:VEVENT|{two}");
    assert!(project(&series).detached.is_empty());

    let dated = event("CREATED:20250101T000000Z|LAST-MODIFIED:20250102T000000Z|");
    assert_eq!(dated.created.unwrap().to_string(), "2025-01-01T00:00:00Z");
    assert_eq!(dated.updated.unwrap().to_string(), "2025-01-02T00:00:00Z");
    let stamped = event("DTSTAMP:20250103T000000Z|LAST-MODIFIED:20250102T000000Z|");
    assert_eq!(stamped.updated.unwrap().to_string(), "2025-01-03T00:00:00Z");
}

fn project(calendar: &Calendar) -> Result<CalendarProjection, ResourceError> {
    let zones = ZoneResolver::for_calendar(calendar, &Zone::Utc);
    CalendarProjection::of(calendar, &zones, &mut Budget::default())
}
