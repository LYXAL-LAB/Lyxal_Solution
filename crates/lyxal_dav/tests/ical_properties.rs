// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés tirées au sort (plan du lot 14, §11.3 : 1, 2, 3 et 8).

use jiff::civil;
use lyxal_dav::{
    ical::{
        parse_calendar, parse_calendar_import, split_by_uid, write_calendar, Calendar,
        ComponentDraft, ComponentId, ComponentKind, DateTime, Duration, Entry, Period, Property,
        Value,
    },
    text::{Edit, Param},
    Limits,
};
use proptest::prelude::*;

/// Morceaux d'un fichier vraisemblable, mêlés à du bruit.
fn fragment() -> impl Strategy<Value = String> {
    prop_oneof![
        4 => proptest::sample::select(vec![
            "BEGIN:VCALENDAR", "END:VCALENDAR", "BEGIN:VEVENT", "END:VEVENT", "BEGIN:VALARM",
            "END:VALARM", "BEGIN:VTIMEZONE", "END:VTIMEZONE", "UID:1", "UID:2", "TZID:A",
            "DTSTART;TZID=A:20260101T000000", "RRULE:FREQ=DAILY", "METHOD:REQUEST",
            "ATTENDEE;CN=\"a;b\":mailto:a@example.org", "RDATE:20260101,20260102T000000Z",
        ]).prop_map(str::to_string),
        2 => "[A-Z-]{1,8}(;[A-Z]{1,3}(=[a-z\"^,]{0,6})?){0,3}:[ -~é]{0,90}",
        1 => "\\PC{0,20}",
        1 => any::<String>(),
    ]
}

fn ending() -> impl Strategy<Value = &'static str> {
    proptest::sample::select(vec![
        "\r\n", "\r\n", "\r\n", "\n", "\r\n ", "\n\t", "\r", "\r\n\r\n",
    ])
}

fn noise() -> impl Strategy<Value = String> {
    proptest::collection::vec((fragment(), ending()), 0..40).prop_map(|lines| {
        lines
            .into_iter()
            .flat_map(|(line, ending)| [line, ending.to_string()])
            .collect()
    })
}

/// Événement bien fermé autour de lignes quelconques.
fn accepted() -> impl Strategy<Value = String> {
    let line = (
        "[A-Z][A-Z-]{0,7}(;[A-Z]{1,3}=[a-z^]{0,6}){0,2}:[ -~é]{0,120}",
        ending(),
    )
        .prop_filter("structure", |(line, _)| {
            !line.starts_with("BEGIN") && !line.starts_with("END")
        });
    proptest::collection::vec(line, 1..12).prop_map(|lines| {
        let mut text = String::from("BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\n");
        for (line, ending) in lines {
            text.push_str(&line);
            text.push_str(ending);
        }
        text.push_str("\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
        text
    })
}

fn date() -> impl Strategy<Value = civil::Date> {
    (1i16..=9999, 1i8..=12, 1i8..=28).prop_map(|(y, m, d)| civil::date(y, m, d))
}

fn date_time() -> impl Strategy<Value = DateTime> {
    (date(), 0i8..24, 0i8..60, 0i8..60, any::<bool>()).prop_map(|(date, h, m, s, utc)| DateTime {
        local: date.at(h, m, s, 0),
        utc,
    })
}

fn duration() -> impl Strategy<Value = Duration> {
    (any::<bool>(), any::<[u32; 5]>()).prop_map(
        |(negative, [weeks, days, hours, minutes, seconds])| Duration {
            negative,
            weeks,
            days,
            hours,
            minutes,
            seconds,
        },
    )
}

/// `CR` est ramené à un saut de ligne, les autres caractères de contrôle sont refusés.
fn text() -> impl Strategy<Value = String> {
    any::<String>().prop_map(|text| {
        text.chars()
            .filter(|c| !c.is_ascii_control() || matches!(c, '\n' | '\t'))
            .collect()
    })
}

fn entry() -> impl Strategy<Value = Entry> {
    let named = prop_oneof![
        text().prop_map(|v| Entry::new(Property::Summary, Value::Text(v))),
        (text(), text())
            .prop_map(|(a, b)| Entry::new(Property::Categories, Value::Text(a))
                .with_value(Value::Text(b))),
        "[!-~]{0,90}".prop_map(|v| Entry::new(Property::Url, Value::Uri(v))),
        date().prop_map(|v| Entry::new(Property::Dtstart, Value::Date(v))),
        (date_time(), date_time()).prop_map(|(a, b)| Entry::new(
            Property::Exdate,
            Value::DateTime(a)
        )
        .with_value(Value::DateTime(b))),
        duration().prop_map(|v| Entry::new(Property::Trigger, Value::Duration(v))),
        date_time().prop_map(|v| Entry::new(Property::Trigger, Value::DateTime(v))),
        (date_time(), duration()).prop_map(|(a, b)| Entry::new(
            Property::Rdate,
            Value::Period(Box::new(Period::Lasting(a, b)))
        )),
        (date_time(), date_time()).prop_map(|(a, b)| Entry::new(
            Property::Freebusy,
            Value::Period(Box::new(Period::Range(a, b)))
        )),
        (-86_399i32..86_400).prop_map(|v| Entry::new(Property::Tzoffsetto, Value::UtcOffset(v))),
        any::<i64>().prop_map(|v| Entry::new(Property::Priority, Value::Integer(v))),
        (-90f64..90.0, -180f64..180.0).prop_map(|(a, b)| Entry::new(
            Property::Geo,
            Value::Float(a)
        )
        .with_value(Value::Float(b))),
        any::<bool>().prop_map(|v| Entry::new(Property::parse("X-OUI"), Value::Boolean(v))),
    ];
    (named, proptest::option::of(text())).prop_map(|(entry, label)| match label {
        Some(label) => entry.with_param(Param::new("X-LABEL", label)),
        None => entry,
    })
}

fn draft() -> impl Strategy<Value = ComponentDraft> {
    let entries = || proptest::collection::vec(entry(), 0..6);
    (entries(), entries()).prop_map(|(event, alarm)| {
        let mut calendar = ComponentDraft::calendar("-//Lyxal//Essai//FR");
        calendar.children = vec![ComponentDraft {
            kind: ComponentKind::VEvent,
            entries: event,
            children: vec![ComponentDraft {
                kind: ComponentKind::VAlarm,
                entries: alarm,
                children: vec![],
            }],
        }];
        calendar
    })
}

fn as_draft(calendar: &Calendar, id: ComponentId) -> ComponentDraft {
    let component = calendar.component(id).unwrap();
    ComponentDraft {
        kind: component.kind().clone(),
        entries: component.entries().to_vec(),
        children: calendar
            .children(id)
            .map(|(child, _)| as_draft(calendar, child))
            .collect(),
    }
}

fn entries(calendar: &Calendar) -> Vec<Entry> {
    calendar
        .top_level()
        .flat_map(|(_, component)| component.entries().to_vec())
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn an_accepted_text_is_rendered_byte_for_byte(input in noise()) {
        if let Ok(parsed) = parse_calendar(input.as_bytes(), &Limits::default()) {
            prop_assert_eq!(parsed.value.source().as_str(), &input);
            for group in split_by_uid(&parsed.value) {
                let text = group.render(&Limits::default()).unwrap();
                prop_assert!(parse_calendar(text.as_bytes(), &Limits::default()).is_ok());
            }
        }
    }

    #[test]
    fn arbitrary_bytes_never_panic(input in proptest::collection::vec(any::<u8>(), 0..400)) {
        let _ = parse_calendar(&input, &Limits::default());
    }

    /// RFC 5545 §3.1 : un repli peut tomber n'importe où, même dans un caractère.
    #[test]
    fn folds_at_any_byte_do_not_change_the_model(
        lines in proptest::collection::vec(
            "[A-Z]{1,8}(;[A-Z]{1,3}=\"[ -!#-~éà€🎉]{0,20}\")?:[ -~éà€🎉]{0,60}", 1..6),
        cuts in proptest::collection::vec(any::<prop::sample::Index>(), 0..12),
        fold in proptest::sample::select(vec!["\r\n ", "\r\n\t"]),
    ) {
        let limits = Limits::default();
        let mut lines = lines;
        lines.retain(|line| !line.starts_with("BEGIN") && !line.starts_with("END"));
        prop_assume!(!lines.is_empty());
        let wrap = |body: &[u8]| {
            let head = b"BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\n".as_slice();
            [head, body, b"END:VEVENT\r\nEND:VCALENDAR\r\n"].concat()
        };
        let mut plain = Vec::new();
        let mut folded = Vec::new();
        for line in &lines {
            let mut positions: Vec<_> = cuts.iter().map(|cut| cut.index(line.len())).collect();
            positions.sort_unstable();
            for (position, byte) in line.bytes().enumerate() {
                for _ in positions.iter().filter(|&&cut| cut == position && cut > 0) {
                    folded.extend_from_slice(fold.as_bytes());
                }
                folded.push(byte);
            }
            folded.extend_from_slice(b"\r\n");
            plain.extend_from_slice(line.as_bytes());
            plain.extend_from_slice(b"\r\n");
        }
        let plain = parse_calendar(&wrap(&plain), &limits).unwrap();
        let input = wrap(&folded);
        let folded = parse_calendar(&input, &limits).unwrap();
        prop_assert_eq!(entries(&folded.value), entries(&plain.value));
        let imported = parse_calendar_import(&input, &limits).unwrap();
        prop_assert_eq!(imported.value.source().as_str(), folded.value.source().as_str());
        if std::str::from_utf8(&input).is_ok() {
            prop_assert_eq!(folded.value.source().as_str().as_bytes(), input);
        }
    }

    #[test]
    fn an_edit_leaves_the_other_lines_alone(
        input in accepted(),
        index in any::<prop::sample::Index>(),
        value in text(),
    ) {
        let limits = Limits::default();
        let calendar = parse_calendar(input.as_bytes(), &limits).unwrap().value;
        let before = entries(&calendar);
        prop_assume!(!before.is_empty());
        let index = index.index(before.len());
        let line = before[index].line().unwrap();
        let replacement = Entry::new(Property::Comment, Value::Text(value.clone()));

        let edits = vec![Edit::replace(line, replacement.to_line().unwrap())];
        let edited = calendar.apply(edits, &limits).unwrap().value;
        let mut expected = before.clone();
        expected[index] = replacement;
        prop_assert_eq!(entries(&edited), expected);

        let restored = calendar.apply(vec![Edit::insert_after(
            line,
            Entry::new(Property::Comment, Value::Text(value.clone())).to_line().unwrap(),
        )], &limits).unwrap().value;
        let added = entries(&restored)[index + 1].line().unwrap();
        let restored = restored.apply(vec![Edit::remove(added)], &limits).unwrap().value;
        prop_assert_eq!(restored.source().as_str(), &input);

        let edits = vec![Edit::set_param(line, Param::new("X-LABEL", value.clone()))];
        if let Ok(edited) = calendar.apply(edits, &limits) {
            let after = entries(&edited.value);
            prop_assert_eq!(after[index].param("X-LABEL"), Some(value.as_str()));
            prop_assert_eq!(after[index].values(), before[index].values());
            for (position, entry) in after.iter().enumerate() {
                prop_assert!(position == index || *entry == before[position]);
            }
        } else {
            // Seul refus permis : un `CR` isolé dans la ligne éditée.
            prop_assert!(input.contains('\r'));
        }
    }

    #[test]
    fn a_production_reads_back_the_same(draft in draft()) {
        let limits = Limits::default();
        let text = write_calendar(&draft, &limits).unwrap();
        prop_assert!(text.split("\r\n").all(|line| line.len() <= 75));
        let calendar = parse_calendar(text.as_bytes(), &limits).unwrap().value;
        prop_assert_eq!(as_draft(&calendar, calendar.roots()[0]), draft);
    }
}
