// SPDX-License-Identifier: AGPL-3.0-only

//! Refus et bornes de la lecture iCalendar (plan du lot 14, §5.1 et §6).

use lyxal_dav::{
    ical::{parse_calendar, write_calendar, ComponentDraft, ComponentKind, Entry, Property, Value},
    text::Param,
    DavFormatError, Limit, Limits, MalformedReason,
};

fn error(text: &str, limits: &Limits) -> Option<DavFormatError> {
    parse_calendar(text.replace('|', "\r\n").as_bytes(), limits).err()
}

fn malformed(reason: MalformedReason, line: u32) -> Option<DavFormatError> {
    Some(DavFormatError::Malformed { reason, line })
}

#[test]
fn only_broken_structures_are_refused() {
    let limits = Limits::default();
    for text in [
        "",
        "bonjour",
        "BEGIN:VEVENT|UID:1|END:VEVENT",
        "BEGIN:VCARD|END:VCARD",
    ] {
        assert_eq!(error(text, &limits), Some(DavFormatError::NotCalendar));
    }
    assert_eq!(
        error("BEGIN:VCALENDAR|VERSION:2.0|END:VCALENDAR", &limits),
        malformed(MalformedReason::NoComponent, 1)
    );
    assert_eq!(
        error("BEGIN:VCALENDAR|BEGIN:VEVENT|END:VCALENDAR", &limits),
        malformed(MalformedReason::UnexpectedEnd, 3)
    );
    assert_eq!(
        error(
            "BEGIN:VCALENDAR|BEGIN:VEVENT|END:VEVENT|END:VCALENDAR|END:VCALENDAR",
            &limits
        ),
        malformed(MalformedReason::UnexpectedEnd, 5)
    );
    assert_eq!(
        error("BEGIN:VCALENDAR|BEGIN:VEVENT|UID:1", &limits),
        malformed(MalformedReason::UnterminatedComponent, 2)
    );
    let invalid = b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nX:\xff";
    assert_eq!(
        parse_calendar(invalid, &limits).err(),
        malformed(MalformedReason::InvalidUtf8, 3)
    );
    // Lignes hors de tout composant : gardées, signalées, jamais refusées.
    assert_eq!(
        error(
            "A:1|BEGIN:VCALENDAR|BEGIN:VEVENT|END:VEVENT|END:VCALENDAR|B:2",
            &limits
        ),
        None
    );
}

fn event(body: &str) -> String {
    format!("BEGIN:VCALENDAR|BEGIN:VEVENT|{body}|END:VEVENT|END:VCALENDAR")
}

#[test]
fn every_bound_is_applied() {
    let base = Limits::default();
    let check = |text: &str, limits: Limits, limit: Limit| {
        assert_eq!(
            error(text, &limits),
            Some(DavFormatError::TooLarge { limit })
        );
    };
    let ok = event("SUMMARY;X=1;Y=2:a|CATEGORIES:a,b,c");
    assert_eq!(error(&ok, &base), None);
    check(
        &ok,
        Limits {
            max_input_bytes: 50,
            ..base.clone()
        },
        Limit::InputBytes,
    );
    check(
        &ok,
        Limits {
            max_line_bytes: 16,
            ..base.clone()
        },
        Limit::LineBytes,
    );
    check(
        &ok,
        Limits {
            max_text_line_bytes: 16,
            ..base.clone()
        },
        Limit::LineBytes,
    );
    check(
        &ok,
        Limits {
            max_lines: 5,
            ..base.clone()
        },
        Limit::Lines,
    );
    check(
        &ok,
        Limits {
            max_components: 1,
            ..base.clone()
        },
        Limit::Components,
    );
    check(
        &ok,
        Limits {
            max_component_depth: 1,
            ..base.clone()
        },
        Limit::ComponentDepth,
    );
    check(
        &ok,
        Limits {
            max_entries_per_component: 1,
            ..base.clone()
        },
        Limit::EntriesPerComponent,
    );
    check(
        &ok,
        Limits {
            max_params_per_entry: 1,
            ..base.clone()
        },
        Limit::ParamsPerEntry,
    );
    check(
        &ok,
        Limits {
            max_values_per_entry: 2,
            ..base.clone()
        },
        Limit::ValuesPerEntry,
    );
    check(
        &ok,
        Limits {
            max_total_values: 7,
            ..base.clone()
        },
        Limit::TotalValues,
    );
    assert_eq!(
        error(
            &ok,
            &Limits {
                max_total_values: 8,
                ..base
            }
        ),
        None
    );
}

/// Une photo passe la borne des lignes de texte, un texte de même longueur non.
#[test]
fn only_binary_lines_may_be_long() {
    let limits = Limits::default();
    let long = "A".repeat(100 * 1024);
    for line in [
        format!("ATTACH;ENCODING=BASE64;VALUE=BINARY:{long}"),
        format!("IMAGE;VALUE=URI:data:image/png;base64,{long}"),
    ] {
        assert_eq!(error(&event(&line), &limits), None);
    }
    assert_eq!(
        error(&event(&format!("DESCRIPTION:{long}")), &limits),
        Some(DavFormatError::TooLarge {
            limit: Limit::LineBytes
        })
    );
}

/// Textes conçus pour coûter cher : la lecture reste linéaire et bornée.
#[test]
fn hostile_texts_are_stopped_or_read_quickly() {
    let limits = Limits::default();
    let start = std::time::Instant::now();
    for body in [
        " |".repeat(300_000),
        "|".repeat(500_000),
        "A:|".repeat(200_000),
        "BEGIN:X|".repeat(100_000),
        format!("RDATE:{}", ",".repeat(60_000)),
        format!("X;A={}:1", "\"".repeat(60_000)),
        format!("X{}:1", ";".repeat(60_000)),
        format!("RDATE:{}|", ",".repeat(4_999)).repeat(200),
    ] {
        let _ = error(&event(&body), &limits);
    }
    assert!(start.elapsed().as_secs() < 10);
}

#[test]
fn a_production_is_strict() {
    let limits = Limits::default();
    let mut calendar = ComponentDraft::calendar("-//Lyxal//Essai//FR");
    assert!(
        write_calendar(&calendar, &limits).is_err(),
        "aucun composant"
    );
    let mut event = ComponentDraft::new(ComponentKind::VEvent);
    event.entries = vec![
        Entry::new(Property::Uid, Value::Text("1".into())),
        Entry::new(Property::Summary, Value::Text("Un, deux\ntrois".into())),
        Entry::new(
            Property::Attendee,
            Value::Uri("mailto:a@example.org".into()),
        )
        .with_param(Param::new("CN", "Exemple; \"A\""))
        .with_param(Param::new("cn", "Exemple: \"B\"")),
    ];
    calendar.children = vec![event.clone()];
    assert_eq!(
        write_calendar(&calendar, &limits).unwrap(),
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Lyxal//Essai//FR\r\nBEGIN:VEVENT\r\nUID:1\r\n\
         SUMMARY:Un\\, deux\\ntrois\r\nATTENDEE;cn=\"Exemple: ^'B^'\":mailto:a@example.org\r\n\
         END:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    for entry in [
        Entry::new(Property::Url, Value::Uri("https://x\r\nATTENDEE:y".into())),
        Entry::new(Property::Summary, Value::Text("a\u{0}b".into())),
        Entry::new(Property::Summary, Value::Text("a".into())).with_value(Value::Text("b".into())),
        Entry::new(Property::parse("X:Y"), Value::Text("a".into())),
        Entry::new(Property::Rdate, Value::Raw("a,b".into())),
        Entry::new(Property::Url, Value::Uri("x".into())).with_param(Param::new("A B", "x")),
    ] {
        let mut bad = calendar.clone();
        bad.children[0].entries.push(entry);
        assert_eq!(
            write_calendar(&bad, &limits),
            Err(DavFormatError::Unwritable)
        );
    }
    let mut deep = event;
    for _ in 0..8 {
        let mut parent = ComponentDraft::new(ComponentKind::VEvent);
        parent.children = vec![deep];
        deep = parent;
    }
    calendar.children = vec![deep];
    assert_eq!(
        write_calendar(&calendar, &limits),
        Err(DavFormatError::TooLarge {
            limit: Limit::ComponentDepth
        })
    );
}
