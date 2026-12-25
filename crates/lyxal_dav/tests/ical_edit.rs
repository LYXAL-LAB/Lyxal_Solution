// SPDX-License-Identifier: AGPL-3.0-only

//! Édition ciblée : les usages prévus par le plan du lot 14 (§4.2).

use lyxal_dav::{
    ical::{parse_calendar, Calendar, Component, ComponentKind, Entry, Property, Value},
    text::{Edit, Param},
    DavFormatError, Limits,
};

const INVITATION: &[u8] = include_bytes!("fixtures/ical/exchange_email_param.ics");
const APPLE: &[u8] = include_bytes!("fixtures/ical/apple_event.ics");

fn read(input: &[u8]) -> Calendar {
    parse_calendar(input, &Limits::default()).unwrap().value
}

fn event(calendar: &Calendar) -> &Component {
    calendar
        .top_level()
        .map(|(_, component)| component)
        .find(|component| *component.kind() == ComponentKind::VEvent)
        .unwrap()
}

/// Lignes du fichier qui diffèrent, par position.
fn removed_and_added<'t>(before: &'t str, after: &'t str) -> (Vec<&'t str>, Vec<&'t str>) {
    let (mut before, mut after): (Vec<_>, Vec<_>) = (
        before.split("\r\n").collect(),
        after.split("\r\n").collect(),
    );
    let common = before
        .iter()
        .zip(&after)
        .take_while(|(a, b)| a == b)
        .count();
    before.drain(..common);
    after.drain(..common);
    while before.last().is_some_and(|line| after.last() == Some(line)) {
        before.pop();
        after.pop();
    }
    (before, after)
}

#[test]
fn an_answer_changes_one_attendee_only() {
    let calendar = read(INVITATION);
    let bob = event(&calendar)
        .entries_named(&Property::Attendee)
        .find(|entry| entry.address().unwrap().as_str() == "bob@example.org")
        .unwrap();
    let line = bob.line().unwrap();
    let edited = calendar
        .apply(
            vec![
                Edit::set_param(line, Param::new("PARTSTAT", "ACCEPTED")),
                Edit::set_param(line, Param::new("SCHEDULE-STATUS", "2.0")),
                Edit::remove_param(line, "RSVP"),
            ],
            &Limits::default(),
        )
        .unwrap();
    assert!(edited.diagnostics.is_empty());
    let (removed, added) =
        removed_and_added(calendar.source().as_str(), edited.value.source().as_str());
    assert_eq!(
        removed,
        [
            "ATTENDEE;CN=Bob;PARTSTAT=NEEDS-ACTION;RSVP=TRUE;ROLE=REQ-PARTICIPANT:MAILTO:",
            " Bob@Example.org"
        ]
    );
    assert_eq!(
        added,
        [
            "ATTENDEE;CN=Bob;PARTSTAT=ACCEPTED;ROLE=REQ-PARTICIPANT;SCHEDULE-STATUS=2.0:",
            " MAILTO:Bob@Example.org"
        ]
    );
}

#[test]
fn alarms_of_someone_else_are_removed_whole() {
    let calendar = read(APPLE);
    let (id, _) = calendar
        .top_level()
        .find(|(_, component)| *component.kind() == ComponentKind::VEvent)
        .unwrap();
    let edits = calendar
        .children(id)
        .filter(|(_, child)| *child.kind() == ComponentKind::VAlarm)
        .map(|(_, alarm)| alarm.removal())
        .collect();
    let edited = calendar.apply(edits, &Limits::default()).unwrap().value;
    let text = calendar.source().as_str();
    let first = text.find("BEGIN:VALARM").unwrap();
    let last = text.rfind("END:VALARM\r\n").unwrap() + "END:VALARM\r\n".len();
    assert_eq!(
        edited.source().as_str(),
        format!("{}{}", &text[..first], &text[last..])
    );
}

#[test]
fn a_sequence_is_replaced_and_a_uid_added() {
    let calendar = read(APPLE);
    let event = event(&calendar);
    let sequence = event.entry(&Property::Sequence).unwrap().line().unwrap();
    let line = |name, value| Entry::new(name, value).to_line().unwrap();
    let edited = calendar
        .apply(
            vec![
                Edit::replace(sequence, line(Property::Sequence, Value::Integer(1))),
                Edit::insert_after(
                    event.begin(),
                    line(Property::Comment, Value::Text("ajouté".into())),
                ),
            ],
            &Limits::default(),
        )
        .unwrap()
        .value;
    assert_eq!(
        edited.source().as_str(),
        calendar
            .source()
            .as_str()
            .replace("SEQUENCE:0", "SEQUENCE:1")
            .replace("BEGIN:VEVENT\r\n", "BEGIN:VEVENT\r\nCOMMENT:ajouté\r\n")
    );
}

/// L'édition est relue : elle ne peut pas rendre un texte cassé ni dépasser les bornes.
#[test]
fn an_edit_that_breaks_the_text_is_refused() {
    let calendar = read(APPLE);
    let begin = event(&calendar).begin();
    assert!(matches!(
        calendar.apply(vec![Edit::remove(begin)], &Limits::default()),
        Err(DavFormatError::Malformed { .. })
    ));
    let limits = Limits {
        max_input_bytes: APPLE.len(),
        ..Limits::default()
    };
    let comment = Entry::new(Property::Comment, Value::Text("x".into()));
    assert!(matches!(
        calendar.apply(
            vec![Edit::insert_after(begin, comment.to_line().unwrap())],
            &limits
        ),
        Err(DavFormatError::TooLarge { .. })
    ));
    assert!(comment.line().is_none());
}
