// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations. Les cas suivent ceux de sabre/vobject (commit `07b55f4`, `tests/VObject/ITip/`,
//! BSD-3-Clause, `LICENSES/BSD-3-Clause-vobject.txt`), écrits pour Lyxal ; les écarts sont
//! commentés.

mod common;

use common::{at, calendar, paris};
use lyxal_dav::{
    ical::{parse_calendar, Calendar},
    itip::{
        with_statuses, Applied, Changes, ItipError, Message, Method, Proposal, Received,
        Scheduling, MAX_ATTENDEES,
    },
    Address, Limits,
};

const ANNE: &str = "anne@example.org";
const BRUNO: &str = "bruno@example.org";
const CLAIRE: &str = "claire@example.org";
const GUESTS: &str = "ORGANIZER:mailto:anne@example.org\n\
    ATTENDEE;PARTSTAT=ACCEPTED:mailto:anne@example.org\n\
    ATTENDEE;PARTSTAT=ACCEPTED;RSVP=TRUE:mailto:bruno@example.org\n\
    ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:claire@example.org\n";
const DAILY: &str = "DTSTART;TZID=Europe/Paris:20260601T100000\n\
    DTEND;TZID=Europe/Paris:20260601T110000\nRRULE:FREQ=DAILY;COUNT=10\n";

fn address(text: &str) -> Address {
    Address::new(text).unwrap()
}

fn with<T>(owner: &str, now: &str, run: impl FnOnce(Scheduling<'_>) -> T) -> T {
    run(Scheduling {
        owner: &[address(owner)],
        zone: &paris(),
        now: at(now),
        limits: &Limits::default(),
    })
}

const NOW: &str = "2026-05-01T08:00:00Z";

fn changes(owner: &str, old: Option<&Calendar>, new: Option<&Calendar>) -> Changes {
    with(owner, NOW, |one| one.changes(old, new)).unwrap()
}

fn receive(
    owner: &str,
    stored: Option<&Calendar>,
    message: &str,
    sender: &str,
) -> Result<Applied, ItipError> {
    with(owner, NOW, |one| {
        one.receive(stored, &read(message), &address(sender))
    })
}

fn stored(applied: Result<Applied, ItipError>, expected: Received) -> Calendar {
    match applied {
        Ok(Applied::Store { change, text }) if change == expected => read(&text),
        other => panic!("{expected:?} attendu, {other:?} rendu"),
    }
}

fn read(text: &str) -> Calendar {
    parse_calendar(text.as_bytes(), &Limits::default())
        .unwrap()
        .value
}

/// Texte déplié, pour y chercher une ligne.
fn plain(text: &str) -> String {
    text.replace("\r\n ", "").replace("\r\n", "\n")
}

fn text(calendar: &Calendar) -> String {
    plain(calendar.source().as_str())
}

fn one(lines: &str) -> String {
    format!(
        "BEGIN:VEVENT\nUID:u1\nDTSTAMP:20260101T000000Z\n{}\nEND:VEVENT\n",
        lines.trim()
    )
}

fn event(lines: &str) -> Calendar {
    calendar(&one(lines))
}

fn meeting(lines: &str) -> Calendar {
    event(&format!("{GUESTS}{lines}"))
}

const SINGLE: &str = "SUMMARY:Réunion\nDTSTART:20260601T080000Z\nDTEND:20260601T090000Z";

fn sent(message: &Message) -> (Method, Vec<&str>, bool) {
    let recipients = message.recipients.iter().map(Address::as_str).collect();
    (message.method, recipients, message.significant)
}

fn has(text: &str, lines: &[&str]) {
    let text = plain(text);
    for line in lines {
        assert!(
            text.lines().any(|one| one == *line),
            "{line} absent de\n{text}"
        );
    }
}

fn lacks(text: &str, words: &[&str]) {
    let text = plain(text);
    for word in words {
        assert!(!text.contains(word), "{word} présent dans\n{text}");
    }
}

// --- L'organisateur ---

#[test]
fn a_new_meeting_invites_everyone_but_its_organizer() {
    let new = meeting(&format!(
        "{SINGLE}\nBEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-PT15M\nEND:VALARM"
    ));
    let found = changes(ANNE, None, Some(&new));
    let [message] = &found.messages[..] else {
        panic!("{found:?}")
    };
    assert_eq!(sent(message), (Method::Request, vec![BRUNO, CLAIRE], true));
    assert_eq!(message.sender.as_str(), ANNE);
    has(
        &message.text,
        &[
            "METHOD:REQUEST",
            "DTSTAMP:20260501T080000Z",
            "SUMMARY:Réunion",
        ],
    );
    lacks(&message.text, &["VALARM", "20260101T000000Z"]);
}

#[test]
fn nothing_is_sent_without_a_meeting() {
    let alone = event(SINGLE);
    let nobody_organizes = event(&format!("ATTENDEE:mailto:bruno@example.org\n{SINGLE}"));
    let elsewhere = meeting(SINGLE);
    let journal = calendar(
        "BEGIN:VJOURNAL\nUID:u1\nORGANIZER:mailto:anne@example.org\n\
         ATTENDEE:mailto:bruno@example.org\nEND:VJOURNAL",
    );
    for (owner, new) in [
        (ANNE, &alone),
        (ANNE, &nobody_organizes),
        ("david@example.org", &elsewhere),
        (ANNE, &journal),
    ] {
        assert_eq!(changes(owner, None, Some(new)), Changes::default());
        assert_eq!(changes(owner, Some(new), None), Changes::default());
    }
}

#[test]
fn the_server_stays_silent_when_the_client_sends() {
    let new = event(&format!(
        "ORGANIZER:mailto:anne@example.org\n\
         ATTENDEE;SCHEDULE-AGENT=CLIENT:mailto:bruno@example.org\n\
         ATTENDEE;SCHEDULE-AGENT=NONE:mailto:claire@example.org\n\
         ATTENDEE:urn:uuid:sans-adresse\n{SINGLE}"
    ));
    let found = changes(ANNE, None, Some(&new));
    assert!(found.messages.is_empty());
    // Une personne sans adresse n'est pas oubliée en silence
    assert_eq!(found.unreachable, 1);
    assert!(changes(ANNE, Some(&new), None).messages.is_empty());
}

/// Table du §3.2.1.2 de la RFC 6638, et cas de `implicitscheduleagent.xml` (CalDAVTester).
#[test]
fn the_organizer_may_take_over_or_let_go() {
    let agent = |agent: &str| {
        event(&format!(
            "ORGANIZER:mailto:anne@example.org\n\
             ATTENDEE;PARTSTAT=ACCEPTED{agent}:mailto:bruno@example.org\n{SINGLE}"
        ))
    };
    let nobody = event(&format!("ORGANIZER:mailto:anne@example.org\n{SINGLE}"));
    let (server, client, none) = (
        agent(""),
        agent(";SCHEDULE-AGENT=CLIENT"),
        agent(";SCHEDULE-AGENT=NONE"),
    );
    for (old, new, expected) in [
        (&nobody, &server, Some(Method::Request)),
        (&nobody, &client, None),
        (&server, &server, None),
        (&server, &nobody, Some(Method::Cancel)),
        (&server, &client, Some(Method::Cancel)),
        (&server, &none, Some(Method::Cancel)),
        (&client, &nobody, None),
        (&client, &server, Some(Method::Request)),
        (&client, &none, None),
        (&none, &server, Some(Method::Request)),
        (&none, &client, None),
    ] {
        let found = changes(ANNE, Some(old), Some(new));
        let methods: Vec<_> = found.messages.iter().map(|one| one.method).collect();
        assert_eq!(methods, Vec::from_iter(expected), "{old:?}\n{new:?}");
        assert!(found
            .messages
            .iter()
            .all(|one| one.first == (one.method == Method::Request)));
    }
}

#[test]
fn a_new_time_asks_everyone_again() {
    let old = meeting(SINGLE);
    let new = meeting(&SINGLE.replace("T080000Z", "T070000Z"));
    let found = changes(ANNE, Some(&old), Some(&new));
    let [message] = &found.messages[..] else {
        panic!("{found:?}")
    };
    assert_eq!(sent(message), (Method::Request, vec![BRUNO, CLAIRE], true));
    for text in [&message.text, found.text.as_ref().unwrap()] {
        has(
            text,
            &[
                "SEQUENCE:1",
                "ATTENDEE;PARTSTAT=ACCEPTED:mailto:anne@example.org",
                "ATTENDEE;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:bruno@example.org",
            ],
        );
    }
}

/// Seul un invité répond pour lui (RFC 6638 §3.2.1), sauf à qui le logiciel écrit lui-même.
#[test]
fn an_answer_written_for_a_new_guest_is_forgotten() {
    let anne = "ORGANIZER:mailto:anne@example.org\n";
    let own = "ATTENDEE;PARTSTAT=ACCEPTED;SCHEDULE-AGENT=CLIENT:mailto:claire@example.org\n";
    let yes = "ATTENDEE;PARTSTAT=ACCEPTED:mailto:bruno@example.org\n";
    let new = event(&format!("{anne}{own}{yes}{SINGLE}"));
    let alone = event(&format!("{anne}{own}{SINGLE}"));
    for old in [None, Some(&alone)] {
        let found = changes(ANNE, old, Some(&new));
        let asked = "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:bruno@example.org";
        has(found.text.as_ref().unwrap(), &[asked, own.trim()]);
        has(&found.messages[0].text, &[asked]);
    }
    // Déjà invité : l'organisateur peut noter ce qu'il lui a dit
    let waiting = event(&format!("{anne}{own}{yes}{SINGLE}").replace("ACCEPTED:", "NEEDS-ACTION:"));
    assert_eq!(changes(ANNE, Some(&waiting), Some(&new)).text, None);
}

/// CalDAVTester, `implicitsequence.xml` : un logiciel renvoie la `SEQUENCE` d'avant.
#[test]
fn a_sequence_never_goes_back() {
    let old = meeting(&format!("SEQUENCE:3\n{SINGLE}"));
    let new = meeting(&format!("SEQUENCE:0\n{SINGLE}"));
    let found = changes(ANNE, Some(&old), Some(&new));
    assert!(found.messages.is_empty());
    has(&found.text.unwrap(), &["SEQUENCE:3"]);
}

#[test]
fn a_huge_sequence_stops_growing() {
    let huge = format!("SEQUENCE:{}\n{SINGLE}", i64::MAX);
    let new = meeting(&huge.replace("T080000Z", "T070000Z"));
    for new in [Some(&new), None] {
        let found = changes(ANNE, Some(&meeting(&huge)), new);
        assert_eq!(found.messages.len(), 1);
    }
}

#[test]
fn a_new_title_is_sent_without_asking_again() {
    let old = meeting(SINGLE);
    let new = meeting(&SINGLE.replace("Réunion", "Point"));
    let found = changes(ANNE, Some(&old), Some(&new));
    assert_eq!(found.text, None);
    assert_eq!(
        sent(&found.messages[0]),
        (Method::Request, vec![BRUNO, CLAIRE], false)
    );
    assert!(plain(&found.messages[0].text).contains("PARTSTAT=ACCEPTED;RSVP=TRUE"));
}

#[test]
fn a_rewritten_but_equal_meeting_sends_nothing() {
    let old = meeting(&format!(
        "{DAILY}EXDATE;TZID=Europe/Paris:20260603T100000,20260604T100000"
    ));
    // Ordre des dates, de la règle et des lignes, fin écrite en durée, fuseau en UTC, champs du client
    let new = event(
        "X-MOZ-GENERATION:4\nLAST-MODIFIED:20260401T000000Z\nTRANSP:TRANSPARENT\n\
         RRULE:COUNT=10;FREQ=DAILY\nDURATION:PT1H\n\
         EXDATE:20260604T080000Z\nEXDATE:20260603T080000Z\n\
         DTSTART;TZID=Europe/Paris:20260601T100000\n\
         ATTENDEE:mailto:anne@example.org\n\
         ATTENDEE:mailto:claire@example.org\n\
         ATTENDEE;PARTSTAT=ACCEPTED:MAILTO:Bruno@example.org\n\
         ORGANIZER;CN=Anne:mailto:ANNE@example.org",
    );
    assert_eq!(changes(ANNE, Some(&old), Some(&new)), Changes::default());
}

#[test]
fn a_forced_message_is_sent_and_the_request_forgotten() {
    let old = meeting(SINGLE);
    let new = calendar(
        &text(&old)
            .lines()
            .filter(|line| {
                !["BEGIN:VCALENDAR", "END:VCALENDAR", "VERSION:2.0"].contains(line)
                    && !line.starts_with("PRODID")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replace(
                "ATTENDEE;PARTSTAT=NEEDS-ACTION",
                "ATTENDEE;PARTSTAT=NEEDS-ACTION;SCHEDULE-FORCE-SEND=REQUEST;SCHEDULE-STATUS=1.2",
            ),
    );
    let found = changes(ANNE, Some(&old), Some(&new));
    assert_eq!(
        sent(&found.messages[0]),
        (Method::Request, vec![CLAIRE], true)
    );
    lacks(&found.messages[0].text, &["SCHEDULE-"]);
    lacks(found.text.as_ref().unwrap(), &["FORCE-SEND"]);
}

#[test]
fn a_removed_guest_is_told_and_the_others_get_the_new_list() {
    let old = meeting(SINGLE);
    let guests = GUESTS.replace(
        "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:claire@example.org\n",
        "",
    );
    let new = event(&format!("{guests}{SINGLE}"));
    let found = changes(ANNE, Some(&old), Some(&new));
    let [cancel, request] = &found.messages[..] else {
        panic!("{found:?}")
    };
    assert_eq!(sent(cancel), (Method::Cancel, vec![CLAIRE], true));
    has(
        &cancel.text,
        &["METHOD:CANCEL", "STATUS:CANCELLED", "SEQUENCE:1", "UID:u1"],
    );
    lacks(&cancel.text, &["bruno"]);
    assert_eq!(sent(request), (Method::Request, vec![BRUNO], false));
}

#[test]
fn deleting_or_cancelling_tells_everyone_once() {
    let old = meeting(SINGLE);
    let cancelled = meeting(&format!("{SINGLE}\nSTATUS:CANCELLED"));
    let private = event(SINGLE);
    for new in [None, Some(&cancelled), Some(&private)] {
        let found = changes(ANNE, Some(&old), new);
        assert_eq!(found.messages.len(), 1);
        assert_eq!(
            sent(&found.messages[0]),
            (Method::Cancel, vec![BRUNO, CLAIRE], true)
        );
    }
    assert!(changes(ANNE, Some(&cancelled), None).messages.is_empty());
}

#[test]
fn removing_a_date_asks_nobody_again() {
    let old = meeting(DAILY);
    for lines in [
        format!("{DAILY}EXDATE;TZID=Europe/Paris:20260603T100000"),
        DAILY.replace("COUNT=10", "UNTIL=20260603T080000Z"),
    ] {
        let old = match lines.contains("UNTIL") {
            true => meeting(&DAILY.replace(";COUNT=10", "")),
            false => old.clone(),
        };
        let found = changes(ANNE, Some(&old), Some(&meeting(&lines)));
        assert!(found.messages[0].significant);
        let kept = found.text.unwrap();
        has(&kept, &["SEQUENCE:1"]);
        assert!(plain(&kept).contains("ACCEPTED;RSVP"), "{kept}");
    }
    // Rendre une date, ou en ajouter, redemande une réponse
    let fewer = meeting(&format!("{DAILY}EXDATE;TZID=Europe/Paris:20260603T100000"));
    let more = meeting(&DAILY.replace("COUNT=10", "COUNT=11"));
    for (old, new) in [(&fewer, &old), (&old, &more)] {
        let kept = changes(ANNE, Some(old), Some(new)).text.unwrap();
        assert!(!plain(&kept).contains("ACCEPTED;RSVP"), "{kept}");
    }
}

/// Un nouvel invité reçoit sa première invitation, les autres une mise à jour.
#[test]
fn a_first_invitation_is_told_from_an_update() {
    let old = meeting(SINGLE);
    let more = "\nATTENDEE:mailto:david@example.org\nLOCATION:Salle 2";
    let new = meeting(&format!("{SINGLE}{more}"));
    assert!(changes(ANNE, None, Some(&old)).messages[0].first);
    let found = changes(ANNE, Some(&old), Some(&new));
    let of = |message: &Message| (message.first, message.recipients.len());
    let found: Vec<_> = found.messages.iter().map(of).collect();
    assert_eq!(found, [(false, 2), (true, 1)]);
}

/// Le 2 juin : Claire n'y est pas, David seulement là.
fn with_exception() -> Calendar {
    let exception = "ORGANIZER:mailto:anne@example.org\n\
        ATTENDEE;PARTSTAT=ACCEPTED:mailto:bruno@example.org\n\
        ATTENDEE:mailto:david@example.org\n\
        RECURRENCE-ID;TZID=Europe/Paris:20260602T100000\n\
        DTSTART;TZID=Europe/Paris:20260602T100000\nDTEND;TZID=Europe/Paris:20260602T110000";
    calendar(&format!(
        "{}{}",
        one(&format!("{GUESTS}{DAILY}")),
        one(exception)
    ))
}

#[test]
fn a_guest_only_gets_the_dates_he_is_invited_to() {
    let found = changes(ANNE, None, Some(&with_exception()));
    let by = |name: &str| {
        let mut all = found.messages.iter();
        let one = all.find(|one| one.recipients.contains(&address(name)));
        one.unwrap()
    };
    assert_eq!(found.messages.len(), 3);
    assert_eq!(by(BRUNO).text.matches("BEGIN:VEVENT").count(), 2);
    lacks(&by(BRUNO).text, &["EXDATE"]);
    let claire = &by(CLAIRE).text;
    assert_eq!(claire.matches("BEGIN:VEVENT").count(), 1);
    has(
        claire,
        &[
            "EXDATE;TZID=Europe/Paris:20260602T100000",
            "RRULE:FREQ=DAILY;COUNT=10",
        ],
    );
    let david = &by("david@example.org").text;
    lacks(david, &["RRULE"]);
    has(david, &["RECURRENCE-ID;TZID=Europe/Paris:20260602T100000"]);
}

#[test]
fn a_moved_date_only_asks_again_for_itself() {
    let old = meeting(DAILY);
    let exception = format!(
        "{GUESTS}RECURRENCE-ID;TZID=Europe/Paris:20260602T100000\n\
         DTSTART;TZID=Europe/Paris:20260602T150000\nDTEND;TZID=Europe/Paris:20260602T160000"
    );
    let new = calendar(&format!(
        "{}{}",
        one(&format!("{GUESTS}{DAILY}")),
        one(&exception)
    ));
    let found = changes(ANNE, Some(&old), Some(&new));
    assert_eq!(
        sent(&found.messages[0]),
        (Method::Request, vec![BRUNO, CLAIRE], true)
    );
    let kept = plain(found.text.as_ref().unwrap());
    assert_eq!(kept.matches("PARTSTAT=ACCEPTED;RSVP").count(), 1);
    assert_eq!(kept.matches("SEQUENCE:1").count(), 1);
    // L'occurrence retirée ensuite : les invités de la série la perdent, David est prévenu
    let found = changes(ANNE, Some(&with_exception()), Some(&old));
    assert_eq!(
        sent(&found.messages[0]),
        (Method::Cancel, vec!["david@example.org"], true)
    );
    has(
        &found.messages[0].text,
        &["RECURRENCE-ID;TZID=Europe/Paris:20260602T100000"],
    );
    assert_eq!(
        sent(&found.messages[1]),
        (Method::Request, vec![BRUNO, CLAIRE], true)
    );
}

#[test]
fn too_many_guests_and_a_replaced_organizer_are_refused() {
    let guests: String = (0..=MAX_ATTENDEES)
        .map(|n| format!("ATTENDEE:mailto:n{n}@example.org\n"))
        .collect();
    let many = event(&format!(
        "ORGANIZER:mailto:anne@example.org\n{guests}{SINGLE}"
    ));
    let refused = with(ANNE, NOW, |one| one.changes(None, Some(&many)));
    assert_eq!(refused, Err(ItipError::TooManyAttendees));
    let old = meeting(SINGLE);
    let taken = event(&format!(
        "ORGANIZER:mailto:bruno@example.org\nATTENDEE:mailto:anne@example.org\n{SINGLE}"
    ));
    for owner in [ANNE, BRUNO] {
        let refused = with(owner, NOW, |one| one.changes(Some(&old), Some(&taken)));
        assert_eq!(refused, Err(ItipError::OrganizerMismatch));
    }
}

// --- L'invité ---

fn answered(calendar: &Calendar, status: &str) -> Calendar {
    let text = calendar.source().as_str();
    read(&text.replace(
        "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:claire",
        &format!("ATTENDEE;PARTSTAT={status}:mailto:claire"),
    ))
}

#[test]
fn an_answer_goes_to_the_organizer() {
    let old = meeting(&format!("SEQUENCE:3\n{SINGLE}"));
    let new = answered(&old, "TENTATIVE");
    let found = changes(CLAIRE, Some(&old), Some(&new));
    let [message] = &found.messages[..] else {
        panic!("{found:?}")
    };
    assert_eq!(sent(message), (Method::Reply, vec![ANNE], true));
    assert_eq!(message.sender.as_str(), CLAIRE);
    has(
        &message.text,
        &[
            "METHOD:REPLY",
            "SEQUENCE:3",
            "ATTENDEE;PARTSTAT=TENTATIVE:mailto:claire@example.org",
        ],
    );
    lacks(&message.text, &["bruno"]);
    assert!(changes(CLAIRE, Some(&new), Some(&new)).messages.is_empty());
    // Un titre changé chez soi ne regarde personne
    let renamed = read(&new.source().as_str().replace("Réunion", "Avec Anne"));
    assert!(changes(CLAIRE, Some(&new), Some(&renamed))
        .messages
        .is_empty());
}

#[test]
fn deleting_an_invitation_declines_it() {
    let open = meeting(SINGLE);
    let found = changes(CLAIRE, Some(&open), None);
    has(
        &found.messages[0].text,
        &["ATTENDEE;PARTSTAT=DECLINED:mailto:claire@example.org"],
    );
    let declined = answered(&open, "DECLINED");
    let cancelled = meeting(&format!("{SINGLE}\nSTATUS:CANCELLED"));
    let by_client = read(
        &open
            .source()
            .as_str()
            .replace("ORGANIZER:", "ORGANIZER;SCHEDULE-AGENT=CLIENT:"),
    );
    for old in [declined, cancelled, by_client] {
        assert!(changes(CLAIRE, Some(&old), None).messages.is_empty());
    }
}

#[test]
fn a_date_removed_by_a_guest_is_declined() {
    let old = answered(&meeting(DAILY), "ACCEPTED");
    let new = read(
        &old.source()
            .as_str()
            .replace("RRULE", "EXDATE;TZID=Europe/Paris:20260603T100000\r\nRRULE"),
    );
    let found = changes(CLAIRE, Some(&old), Some(&new));
    has(
        &found.messages[0].text,
        &[
            "RECURRENCE-ID;TZID=Europe/Paris:20260603T100000",
            "ATTENDEE;PARTSTAT=DECLINED:mailto:claire@example.org",
        ],
    );
    lacks(&found.messages[0].text, &["RRULE", "EXDATE"]);
    // Et l'inverse : la date remise reprend la réponse de la série
    let back = changes(CLAIRE, Some(&new), Some(&old));
    has(
        &back.messages[0].text,
        &[
            "RECURRENCE-ID;TZID=Europe/Paris:20260603T100000",
            "ATTENDEE;PARTSTAT=ACCEPTED:mailto:claire@example.org",
        ],
    );
}

#[test]
fn an_answer_for_one_date_names_it() {
    let old = meeting(DAILY);
    let exception = format!(
        "{}RECURRENCE-ID;TZID=Europe/Paris:20260602T100000\n\
         DTSTART;TZID=Europe/Paris:20260602T100000",
        GUESTS.replace("NEEDS-ACTION", "DECLINED")
    );
    let new = calendar(&format!(
        "{}{}",
        one(&format!("{GUESTS}{DAILY}")),
        one(&exception)
    ));
    let found = changes(CLAIRE, Some(&old), Some(&new));
    assert_eq!(found.messages[0].text.matches("BEGIN:VEVENT").count(), 1);
    has(
        &found.messages[0].text,
        &["RECURRENCE-ID;TZID=Europe/Paris:20260602T100000"],
    );
}

// --- Messages reçus ---

/// Message que reçoit `to` quand Anne passe de `old` à `new`.
fn message_to(to: &str, old: Option<&Calendar>, new: Option<&Calendar>) -> String {
    let all = changes(ANNE, old, new).messages;
    let mut all = all
        .into_iter()
        .filter(|one| one.recipients.contains(&address(to)));
    all.next_back().unwrap().text
}

/// draft-ietf-jmap-calendars-36 §5.9 : la classe de la copie est celle de son titulaire.
#[test]
fn an_update_never_changes_the_class_its_guest_chose() {
    let said = |title: &str, class: &str| {
        let class = match class {
            "" => String::new(),
            class => format!("\nCLASS:{class}"),
        };
        let title = format!("SUMMARY:{title}{class}");
        meeting(&SINGLE.replace("SUMMARY:Réunion", &title))
    };
    for (mine, theirs) in [
        ("CONFIDENTIAL", ""),
        ("CONFIDENTIAL", "PUBLIC"),
        ("X-DIRECTION", "PUBLIC"),
        ("", "CONFIDENTIAL"),
    ] {
        let first = said("Réunion", mine);
        let invitation = message_to(CLAIRE, None, Some(&first));
        let copy = receive(CLAIRE, None, &invitation, ANNE);
        let copy = stored(copy, Received::Invitation);
        let again = receive(CLAIRE, Some(&copy), &invitation, ANNE);
        assert_eq!(again, Ok(Applied::Unchanged));

        let update = message_to(CLAIRE, Some(&first), Some(&said("Point", theirs)));
        let copy = stored(
            receive(CLAIRE, Some(&copy), &update, ANNE),
            Received::Update,
        );
        let copy = text(&copy);
        has(&copy, &["SUMMARY:Point"]);
        let class = copy.lines().find_map(|line| line.strip_prefix("CLASS:"));
        assert_eq!(class.unwrap_or_default(), mine, "{copy}");
    }
}

#[test]
fn an_invitation_is_stored_then_updated_with_what_its_guest_added() {
    let first = meeting(SINGLE);
    let invitation = message_to(CLAIRE, None, Some(&first));
    let copy = stored(
        receive(CLAIRE, None, &invitation, ANNE),
        Received::Invitation,
    );
    lacks(&text(&copy), &["METHOD"]);
    assert_eq!(
        receive(CLAIRE, Some(&copy), &invitation, ANNE),
        Ok(Applied::Unchanged)
    );

    let mine = read(&answered(&copy, "ACCEPTED").source().as_str().replace(
        "END:VEVENT",
        "TRANSP:TRANSPARENT\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT",
    ));
    // Le titre change : réponse, rappel et temps libre sont gardés
    let second = meeting(&SINGLE.replace("Réunion", "Point"));
    let update = message_to(CLAIRE, Some(&first), Some(&second));
    let copy = stored(
        receive(CLAIRE, Some(&mine), &update, ANNE),
        Received::Update,
    );
    has(
        &text(&copy),
        &[
            "SUMMARY:Point",
            "TRANSP:TRANSPARENT",
            "TRIGGER:-PT5M",
            "ATTENDEE;PARTSTAT=ACCEPTED:mailto:claire@example.org",
        ],
    );
    assert_eq!(
        receive(CLAIRE, Some(&copy), &update, ANNE),
        Ok(Applied::Unchanged)
    );
    // L'heure change : il faut répondre de nouveau, le rappel reste
    let third = meeting(&format!(
        "SEQUENCE:1\n{}",
        SINGLE.replace("T080000Z", "T070000Z")
    ));
    let update = message_to(CLAIRE, Some(&second), Some(&third));
    let copy = stored(
        receive(CLAIRE, Some(&copy), &update, ANNE),
        Received::Update,
    );
    has(
        &text(&copy),
        &[
            "TRIGGER:-PT5M",
            "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:claire@example.org",
        ],
    );
    // L'ancien message, arrivé en retard, ne revient pas en arrière
    assert_eq!(
        receive(CLAIRE, Some(&copy), &invitation, ANNE),
        Ok(Applied::Outdated)
    );
}

#[test]
fn an_invitation_to_one_date_leaves_the_others() {
    let series = meeting(DAILY);
    let copy = stored(
        receive(CLAIRE, None, &message_to(CLAIRE, None, Some(&series)), ANNE),
        Received::Invitation,
    );
    let one_date = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nMETHOD:REQUEST\r\n{}END:VCALENDAR\r\n",
        one(&format!(
            "{GUESTS}SEQUENCE:1\nRECURRENCE-ID:20260602T080000Z\n\
             DTSTART;TZID=Europe/Paris:20260602T180000\nDTEND;TZID=Europe/Paris:20260602T190000"
        ))
        .replace("20260101T000000Z", "20260601T000000Z")
        .replace('\n', "\r\n")
    );
    let copy = stored(
        receive(CLAIRE, Some(&copy), &one_date, ANNE),
        Received::Update,
    );
    assert_eq!(text(&copy).matches("BEGIN:VEVENT").count(), 2);
    assert_eq!(
        receive(CLAIRE, Some(&copy), &one_date, ANNE),
        Ok(Applied::Unchanged)
    );
}

#[test]
fn a_cancellation_marks_the_copy() {
    let series = meeting(DAILY);
    let invitation = message_to(CLAIRE, None, Some(&series));
    let copy = stored(
        receive(CLAIRE, None, &invitation, ANNE),
        Received::Invitation,
    );
    let cancel = message_to(CLAIRE, Some(&series), None);
    let gone = stored(
        receive(CLAIRE, Some(&copy), &cancel, ANNE),
        Received::Cancellation,
    );
    has(&text(&gone), &["STATUS:CANCELLED", "SEQUENCE:1"]);
    assert_eq!(
        receive(CLAIRE, Some(&gone), &cancel, ANNE),
        Ok(Applied::Unchanged)
    );
    assert_eq!(
        receive(CLAIRE, None, &cancel, ANNE),
        Err(ItipError::Unknown)
    );
    // Créée de nouveau, à partir de zéro, elle revient ; l'ancienne invitation, non
    // (CalDAVTester, implicitsequence.xml)
    let again = message_to(CLAIRE, None, Some(&meeting(SINGLE)));
    assert!(!again.contains("SEQUENCE"));
    let late = receive(CLAIRE, Some(&gone), &again, ANNE);
    assert_eq!(late, Ok(Applied::Outdated));
    let again = again.replace("DTSTAMP:20260501T080000Z", "DTSTAMP:20260501T080001Z");
    let back = receive(CLAIRE, Some(&gone), &again, ANNE);
    lacks(&text(&stored(back, Received::Update)), &["CANCELLED"]);
    // Supprimer ensuite l'événement annulé ne répond rien
    assert!(changes(CLAIRE, Some(&gone), None).messages.is_empty());
    // Une seule date
    let cancel = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nMETHOD:CANCEL\r\nBEGIN:VEVENT\r\n\
        UID:u1\r\nDTSTAMP:20260601T000000Z\r\nSEQUENCE:1\r\nORGANIZER:mailto:anne@example.org\r\n\
        RECURRENCE-ID:20260602T080000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let copy = stored(
        receive(CLAIRE, Some(&copy), cancel, ANNE),
        Received::Cancellation,
    );
    has(
        &text(&copy),
        &["EXDATE;X-LYXAL-REVOKED=1.1780272000:20260602T080000Z"],
    );
    // La première invitation, rejouée, ne rétablit pas cette date
    let again = receive(CLAIRE, Some(&copy), &invitation, ANNE);
    assert!(
        matches!(again, Ok(Applied::Unchanged | Applied::Outdated)),
        "{again:?}"
    );
    assert_eq!(
        receive(CLAIRE, Some(&copy), cancel, ANNE),
        Ok(Applied::Unchanged)
    );
}

fn reply(status: &str, stamp: &str, more: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nMETHOD:REPLY\r\nBEGIN:VEVENT\r\nUID:u1\r\n\
         DTSTAMP:{stamp}\r\nORGANIZER:mailto:anne@example.org\r\n{more}\
         ATTENDEE;PARTSTAT={status}:mailto:claire@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

#[test]
fn an_answer_changes_only_its_line() {
    let event = meeting(&format!("SEQUENCE:2\n{SINGLE}"));
    let accepted = reply("ACCEPTED", "20260502T000000Z", "SEQUENCE:2\r\n");
    let after = stored(
        receive(ANNE, Some(&event), &accepted, CLAIRE),
        Received::Reply,
    );
    let changed: Vec<_> = text(&after)
        .lines()
        .zip(text(&event).lines())
        .filter(|(after, before)| after != before)
        .map(|(after, _)| after.to_string())
        .collect();
    assert_eq!(changed.len(), 1);
    assert!(changed[0].starts_with("ATTENDEE;PARTSTAT=ACCEPTED;X-LYXAL-REPLIED="));
    assert_eq!(
        receive(ANNE, Some(&after), &accepted, CLAIRE),
        Ok(Applied::Unchanged)
    );
    // Une réponse écrite avant, arrivée après, ou donnée à une version dépassée
    for late in [
        reply("DECLINED", "20260501T000000Z", "SEQUENCE:2\r\n"),
        reply("DECLINED", "20260503T000000Z", "SEQUENCE:1\r\n"),
        // Sans numéro, c'est la première version (RFC 5545 §3.8.7.4)
        reply("DECLINED", "20260503T000000Z", ""),
    ] {
        assert_eq!(
            receive(ANNE, Some(&after), &late, CLAIRE),
            Ok(Applied::Outdated)
        );
    }
    // La marque interne ne sort pas
    let renamed = read(&after.source().as_str().replace("Réunion", "Point"));
    lacks(
        &changes(ANNE, Some(&after), Some(&renamed)).messages[0].text,
        &["X-LYXAL"],
    );
}

#[test]
fn an_answer_for_one_date_describes_it_apart() {
    let series = meeting(&format!(
        "SUMMARY:Point\n{DAILY}BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-PT5M\nEND:VALARM"
    ));
    // Date écrite en UTC par l'invité, en heure de Paris chez l'organisateur
    let declined = reply(
        "DECLINED",
        "20260502T000000Z",
        "RECURRENCE-ID:20260603T080000Z\r\n",
    );
    let after = stored(
        receive(ANNE, Some(&series), &declined, CLAIRE),
        Received::Reply,
    );
    let all = text(&after);
    let apart = all.split("BEGIN:VEVENT").nth(2).unwrap();
    has(
        apart,
        &[
            "RECURRENCE-ID;TZID=Europe/Paris:20260603T100000",
            "DTSTART;TZID=Europe/Paris:20260603T100000",
            "DTEND;TZID=Europe/Paris:20260603T110000",
            "SUMMARY:Point",
            "TRIGGER:-PT5M",
            "ATTENDEE;PARTSTAT=DECLINED;X-LYXAL-REPLIED=1777680000;SCHEDULE-STATUS=2.0:mailto:claire@example.org",
        ],
    );
    lacks(apart, &["RRULE"]);
    let again = receive(ANNE, Some(&after), &declined, CLAIRE);
    assert_eq!(again, Ok(Applied::Unchanged));
    assert_eq!(all.matches("PARTSTAT=NEEDS-ACTION").count(), 1);
    // Cette description n'annonce rien aux autres : leurs occurrences sont les mêmes
    let unknown = reply(
        "DECLINED",
        "20260502T000000Z",
        "RECURRENCE-ID:20260603T090000Z\r\n",
    );
    assert_eq!(
        receive(ANNE, Some(&series), &unknown, CLAIRE),
        Err(ItipError::Unknown)
    );
    // Toute la journée
    let days = meeting("DTSTART;VALUE=DATE:20260601\nRRULE:FREQ=DAILY;COUNT=3");
    let declined = reply(
        "DECLINED",
        "20260502T000000Z",
        "RECURRENCE-ID;VALUE=DATE:20260602\r\n",
    );
    let after = stored(
        receive(ANNE, Some(&days), &declined, CLAIRE),
        Received::Reply,
    );
    has(
        &text(&after),
        &[
            "RECURRENCE-ID;VALUE=DATE:20260602",
            "DTSTART;VALUE=DATE:20260602",
        ],
    );
}

#[test]
fn an_answer_for_the_series_and_one_date_are_read_together() {
    // Déjà accepté ; la réponse refuse la série, sauf une date
    let series = answered(&meeting(DAILY), "ACCEPTED");
    let declined = reply("DECLINED", "20260502T000000Z", "");
    let but_one = reply(
        "ACCEPTED",
        "20260502T000000Z",
        "RECURRENCE-ID:20260603T080000Z\r\n",
    );
    let (_, date) = but_one.split_once("METHOD:REPLY\r\n").unwrap();
    let both = declined.replace("END:VCALENDAR\r\n", date);
    let after = stored(receive(ANNE, Some(&series), &both, CLAIRE), Received::Reply);
    let all = text(&after);
    assert_eq!(all.matches("PARTSTAT=DECLINED;X-LYXAL").count(), 1);
    assert_eq!(all.matches("PARTSTAT=ACCEPTED;X-LYXAL").count(), 1);
    assert_eq!(
        receive(ANNE, Some(&after), &both, CLAIRE),
        Ok(Applied::Unchanged)
    );
}

#[test]
fn a_guest_removed_then_invited_again_gets_the_meeting_back() {
    let first = meeting(SINGLE);
    let invitation = message_to(CLAIRE, None, Some(&first));
    let copy = stored(
        receive(CLAIRE, None, &invitation, ANNE),
        Received::Invitation,
    );
    let guests = GUESTS.replace(
        "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:claire@example.org\n",
        "",
    );
    let without = event(&format!("{guests}{SINGLE}"));
    let found = changes(ANNE, Some(&first), Some(&without));
    let cancel = &found.messages[0].text;
    let copy = stored(
        receive(CLAIRE, Some(&copy), cancel, ANNE),
        Received::Cancellation,
    );
    let kept = read(found.text.as_ref().unwrap());
    has(&text(&kept), &["SEQUENCE:1"]);
    let back = read(
        &kept
            .source()
            .as_str()
            .replace("DTSTART", "ATTENDEE:mailto:claire@example.org\r\nDTSTART"),
    );
    let copy = receive(
        CLAIRE,
        Some(&copy),
        &message_to(CLAIRE, Some(&kept), Some(&back)),
        ANNE,
    );
    lacks(&text(&stored(copy, Received::Update)), &["CANCELLED"]);
    // Bruno avait répondu à la version d'avant ; les dates sont les mêmes, sa réponse vaut
    let late = reply("DECLINED", "20260502T000000Z", "").replace(CLAIRE, BRUNO);
    stored(receive(ANNE, Some(&back), &late, BRUNO), Received::Reply);
    lacks(&message_to(BRUNO, Some(&kept), Some(&back)), &["X-LYXAL"]);
}

#[test]
fn a_late_exception_does_not_come_back() {
    let series = meeting(&format!("SEQUENCE:2\n{DAILY}"));
    let copy = read(
        &series
            .source()
            .as_str()
            .replace("20260101T000000Z", "20260301T000000Z"),
    );
    let late = |stamp: &str| {
        let lines = "SEQUENCE:1\nRECURRENCE-ID:20260602T080000Z\nDTSTART:20260602T120000Z";
        let part = one(&format!("{GUESTS}{lines}")).replace("20260101T000000Z", stamp);
        format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\nMETHOD:REQUEST\n{part}END:VCALENDAR\n")
    };
    let applied = receive(CLAIRE, Some(&copy), &late("20260201T000000Z"), ANNE);
    assert_eq!(applied, Ok(Applied::Outdated));
    stored(
        receive(CLAIRE, Some(&copy), &late("20260401T000000Z"), ANNE),
        Received::Update,
    );
}

#[test]
fn a_message_from_someone_else_is_refused() {
    let event = meeting(SINGLE);
    let accepted = reply("ACCEPTED", "20260502T000000Z", "");
    // sabre ajoute à la liste celui qui répond sans être invité ; Lyxal le refuse
    let crasher = accepted.replace(CLAIRE, "david@example.org");
    let invitation = message_to(CLAIRE, None, Some(&event));
    let replaced = invitation.replace("ORGANIZER:mailto:anne", "ORGANIZER:mailto:david");
    for (owner, stored, message, sender, refusal) in [
        (ANNE, Some(&event), &accepted, BRUNO, ItipError::NotInvited),
        (
            ANNE,
            Some(&event),
            &crasher,
            "david@example.org",
            ItipError::NotInvited,
        ),
        (ANNE, None, &accepted, CLAIRE, ItipError::Unknown),
        (
            BRUNO,
            Some(&event),
            &accepted,
            CLAIRE,
            ItipError::OrganizerMismatch,
        ),
        (
            CLAIRE,
            None,
            &invitation,
            BRUNO,
            ItipError::OrganizerMismatch,
        ),
        (
            CLAIRE,
            Some(&event),
            &replaced,
            "david@example.org",
            ItipError::OrganizerMismatch,
        ),
        (
            "david@example.org",
            None,
            &invitation,
            ANNE,
            ItipError::NotInvited,
        ),
    ] {
        assert_eq!(receive(owner, stored, message, sender), Err(refusal));
    }
    for method in ["PUBLISH", "ADD", "REFRESH"] {
        let other = invitation.replace("METHOD:REQUEST", &format!("METHOD:{method}"));
        assert_eq!(
            receive(CLAIRE, None, &other, ANNE),
            Err(ItipError::Unsupported)
        );
    }
}

#[test]
fn a_whole_exchange_settles() {
    let event = meeting(DAILY);
    let invitation = message_to(CLAIRE, None, Some(&event));
    let copy = stored(
        receive(CLAIRE, None, &invitation, ANNE),
        Received::Invitation,
    );
    let yes = answered(&copy, "ACCEPTED");
    let answer = changes(CLAIRE, Some(&copy), Some(&yes)).messages.remove(0);
    let event = stored(
        receive(ANNE, Some(&event), &answer.text, CLAIRE),
        Received::Reply,
    );
    assert!(text(&event).contains("ATTENDEE;PARTSTAT=ACCEPTED;X-LYXAL"));
    let found = with(CLAIRE, NOW, |one| one.changes(Some(&yes), None)).unwrap();
    let event = stored(
        receive(ANNE, Some(&event), &found.messages[0].text, CLAIRE),
        Received::Reply,
    );
    assert!(text(&event).contains("ATTENDEE;PARTSTAT=DECLINED"));
}

#[test]
fn a_delivery_is_noted_on_its_lines() {
    let event = meeting(DAILY);
    let limits = Limits::default();
    let status = |one: &Address| match one.as_str() {
        BRUNO => Some("1.2"),
        CLAIRE => Some("5.2"),
        _ => None,
    };
    let sent = with_statuses(&event, Method::Request, status, &limits).unwrap();
    assert!(plain(&sent).contains("SCHEDULE-STATUS=1.2:mailto:bruno@example.org"));
    assert!(plain(&sent).contains("SCHEDULE-STATUS=5.2:mailto:claire@example.org"));
    assert_eq!(plain(&sent).matches("SCHEDULE-STATUS").count(), 2);
    let again = with_statuses(&read(&sent), Method::Request, status, &limits).unwrap();
    assert_eq!(again, sent);
    let reply = with_statuses(&event, Method::Reply, |_| Some("1.2"), &limits).unwrap();
    assert!(plain(&reply).contains("ORGANIZER;SCHEDULE-STATUS=1.2:mailto:anne@example.org"));
    assert_eq!(plain(&reply).matches("SCHEDULE-STATUS").count(), 1);
    // Rien n'en sort
    let moved = read(&sent.replace("COUNT=10", "COUNT=9"));
    let message = message_to(CLAIRE, Some(&read(&sent)), Some(&moved));
    assert!(!plain(&message).contains("SCHEDULE-STATUS"));
}

#[test]
fn only_a_meeting_of_the_owner_concerns_them() {
    let shared = meeting(DAILY);
    let concerns = |owner| with(owner, NOW, |one| one.concerns(&shared));
    assert!(concerns(ANNE) && concerns(CLAIRE) && !concerns("david@example.org"));
    let alone = event("DTSTART:20260601T100000Z\n");
    assert!(!with(ANNE, NOW, |one| one.concerns(&alone)));
}

// --- Réponses gardées par une écriture (RFC 6638 §3.2.10.1) ---

fn kept(owner: &str, stored: &Calendar, new: &Calendar) -> Option<Calendar> {
    let text = with(owner, NOW, |one| one.keep_answers(stored, new)).unwrap();
    text.map(|text| read(&text))
}

const BRUNO_SAID: &str = "ATTENDEE;PARTSTAT=ACCEPTED;RSVP=TRUE:mailto:bruno@example.org";

#[test]
fn a_write_keeps_the_answers_it_had_not_read() {
    let before = meeting(SINGLE);
    let accepted = reply("ACCEPTED", "20260502T000000Z", "");
    let answered = stored(
        receive(ANNE, Some(&before), &accepted, CLAIRE),
        Received::Reply,
    );
    let renamed = read(&before.source().as_str().replace("Réunion", "Point"));
    let merged = kept(ANNE, &answered, &renamed).unwrap();
    has(
        &text(&merged),
        &[
            "SUMMARY:Point",
            "ATTENDEE;PARTSTAT=ACCEPTED;X-LYXAL-REPLIED=1777680000;SCHEDULE-STATUS=2.0:mailto:claire@example.org",
            BRUNO_SAID,
        ],
    );
    // Rien à reprendre
    assert!(kept(ANNE, &answered, &merged).is_none());
    // Une réponse plus ancienne, arrivée ensuite, est toujours reconnue
    let late = reply("DECLINED", "20260501T000000Z", "");
    assert_eq!(
        receive(ANNE, Some(&merged), &late, CLAIRE),
        Ok(Applied::Outdated)
    );
}

/// L'invité décide de sa ligne, le serveur garde celles des autres ; ajouts et retraits restent.
#[test]
fn only_the_others_lines_are_kept() {
    let before = meeting(SINGLE);
    let other = "ATTENDEE;PARTSTAT=TENTATIVE:mailto:david@example.org\n";
    let mine = event(&format!(
        "ORGANIZER:mailto:anne@example.org\nATTENDEE;PARTSTAT=DECLINED:mailto:claire@example.org\n\
         ATTENDEE;PARTSTAT=DECLINED;CN=B:mailto:bruno@example.org\n{other}{SINGLE}"
    ));
    let merged = text(&kept(CLAIRE, &before, &mine).unwrap());
    has(
        &merged,
        &[
            "ATTENDEE;PARTSTAT=DECLINED:mailto:claire@example.org",
            "ATTENDEE;PARTSTAT=ACCEPTED;CN=B:mailto:bruno@example.org",
            other.trim(),
        ],
    );
    assert_eq!(merged.matches("mailto:anne@").count(), 1);
}

/// La réponse à une seule date, décrite à part entre-temps, suit la série écrite.
#[test]
fn an_answer_for_one_date_is_kept() {
    let before = meeting(&format!("SUMMARY:Point\n{DAILY}"));
    let day = "RECURRENCE-ID:20260603T080000Z\r\n";
    let declined = reply("DECLINED", "20260502T000000Z", day);
    let answered = stored(
        receive(ANNE, Some(&before), &declined, CLAIRE),
        Received::Reply,
    );
    let source = before.source().as_str();
    let renamed = read(&source.replace("SUMMARY:Point", "SUMMARY:Revue"));
    let merged = text(&kept(ANNE, &answered, &renamed).unwrap());
    let apart = merged.split("BEGIN:VEVENT").nth(2).unwrap();
    has(
        apart,
        &[
            "RECURRENCE-ID;TZID=Europe/Paris:20260603T100000",
            "SUMMARY:Revue",
            "ATTENDEE;PARTSTAT=DECLINED;X-LYXAL-REPLIED=1777680000;SCHEDULE-STATUS=2.0:mailto:claire@example.org",
        ],
    );
    // Date retirée, série déplacée, invitée retirée : la réponse n'a plus d'objet
    let removed = source.replace(
        "SUMMARY:Point",
        "SUMMARY:Point\r\nEXDATE;TZID=Europe/Paris:20260603T100000",
    );
    let moved = source
        .replace("T100000", "T140000")
        .replace("T110000", "T150000");
    let uninvited: String = source
        .split_inclusive("\r\n")
        .filter(|line| !line.contains("claire"))
        .collect();
    for new in [removed, moved, uninvited] {
        assert!(kept(ANNE, &answered, &read(&new)).is_none(), "{new}");
    }
    // Sa propre date à part, que la personne supprime, ne revient pas
    let mine = format!(
        "{}{}",
        one(&format!("{GUESTS}SUMMARY:Point\n{DAILY}")),
        one(&format!(
            "RECURRENCE-ID;TZID=Europe/Paris:20260603T100000\n{}SUMMARY:Point\n\
             DTSTART;TZID=Europe/Paris:20260603T100000\nDTEND;TZID=Europe/Paris:20260603T110000",
            GUESTS.replace("NEEDS-ACTION", "DECLINED")
        ))
    );
    assert!(kept(CLAIRE, &calendar(&mine), &before).is_none());
}

/// Un message qui n'apporte que des réponses ne change pas le `Schedule-Tag`.
#[test]
fn an_invitation_with_new_answers_only_is_told_apart() {
    let invitation = |lines: &str| {
        let changes = changes(ANNE, None, Some(&meeting(lines)));
        changes.messages[0].text.clone()
    };
    let copy = stored(
        receive(CLAIRE, None, &invitation(SINGLE), ANNE),
        Received::Invitation,
    );
    let said = plain(&invitation(SINGLE)).replace(
        "PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:bruno",
        "PARTSTAT=DECLINED:mailto:bruno",
    );
    let said = said.replace("DTSTAMP:20260501", "DTSTAMP:20260502");
    let after = stored(receive(CLAIRE, Some(&copy), &said, ANNE), Received::Answers);
    assert!(Received::Answers.keeps_schedule_tag() && Received::Reply.keeps_schedule_tag());
    for changed in [
        said.replace("SUMMARY:Réunion", "SUMMARY:Point"),
        said.replace("END:VEVENT", "X-SALLE:12\nEND:VEVENT"),
        said.replace(
            "PARTSTAT=DECLINED:mailto:bruno",
            "PARTSTAT=DECLINED;CN=B:mailto:bruno",
        ),
    ] {
        stored(
            receive(CLAIRE, Some(&after), &changed, ANNE),
            Received::Update,
        );
    }
}

// --- Réponses telles que les écrivent d'autres logiciels ---

#[test]
fn an_answer_without_its_organizer_is_understood() {
    // Outlook ne nomme pas l'organisateur ([MS-STANOICAL] §2.2.118)
    let event = meeting(SINGLE);
    let bare = reply("ACCEPTED", "20260502T000000Z", "SEQUENCE:0\r\n");
    let bare = bare.replace("ORGANIZER:mailto:anne@example.org\r\n", "");
    let after = stored(receive(ANNE, Some(&event), &bare, CLAIRE), Received::Reply);
    assert!(text(&after).contains("ATTENDEE;PARTSTAT=ACCEPTED;"));
    // Chez un autre invité, elle ne vaut toujours rien ; une invitation sans organisateur non plus
    assert_eq!(
        receive(BRUNO, Some(&event), &bare, CLAIRE),
        Err(ItipError::OrganizerMismatch)
    );
    let invitation = message_to(CLAIRE, None, Some(&event));
    let invitation = invitation.replace("ORGANIZER:mailto:anne@example.org\r\n", "");
    for known in [None, Some(&event)] {
        assert_eq!(
            receive(CLAIRE, known, &invitation, ANNE),
            Err(ItipError::OrganizerMismatch)
        );
    }
}

#[test]
fn an_answer_says_how_it_was_received() {
    let event = meeting(SINGLE);
    for (written, expected) in [
        ("", "2.0"),
        ("REQUEST-STATUS:2.0;Success\r\n", "2.0"),
        (
            "REQUEST-STATUS:2.0;Success\r\nREQUEST-STATUS:2.4;Ignored\r\n",
            "\"2.0,2.4\"",
        ),
        ("REQUEST-STATUS:<x>;y\r\n", "2.0"),
    ] {
        let answer = reply("DECLINED", "20260502T000000Z", written);
        let after = stored(
            receive(ANNE, Some(&event), &answer, CLAIRE),
            Received::Reply,
        );
        let expected = format!("SCHEDULE-STATUS={expected}:mailto:claire@example.org");
        assert!(text(&after).contains(&expected), "{}", text(&after));
    }
    // Pour une seule date aussi
    let series = meeting(DAILY);
    let more = "RECURRENCE-ID:20260603T080000Z\r\nREQUEST-STATUS:2.8;Seule\r\n";
    let answer = reply("DECLINED", "20260502T000000Z", more);
    let after = stored(
        receive(ANNE, Some(&series), &answer, CLAIRE),
        Received::Reply,
    );
    assert_eq!(text(&after).matches("SCHEDULE-STATUS=2.8").count(), 1);
}

#[test]
fn a_comment_goes_with_the_answer() {
    let old = meeting(&format!("{SINGLE}\nCOMMENT:Déjà là"));
    let new = answered(&old, "DECLINED");
    let new = read(&new.source().as_str().replace(
        "COMMENT:Déjà là",
        "COMMENT:Déjà là\r\nCOMMENT:En déplacement",
    ));
    let found = changes(CLAIRE, Some(&old), Some(&new));
    has(&found.messages[0].text, &["COMMENT:En déplacement"]);
    lacks(&found.messages[0].text, &["Déjà là"]);
}

#[test]
fn a_forced_message_it_does_not_know_is_ignored_and_said() {
    let old = meeting(SINGLE);
    let force = |value: &str, who: &str| {
        let line = format!(":mailto:{who}");
        let forced = format!(";SCHEDULE-FORCE-SEND={value}:mailto:{who}");
        read(&old.source().as_str().replace(&line, &forced))
    };
    let found = changes(ANNE, Some(&old), Some(&force("REFRESH", CLAIRE)));
    assert!(found.messages.is_empty());
    let text = found.text.unwrap();
    lacks(&text, &["FORCE-SEND"]);
    has(
        &text,
        &["ATTENDEE;PARTSTAT=NEEDS-ACTION;SCHEDULE-STATUS=2.3:mailto:claire@example.org"],
    );
    let found = changes(CLAIRE, Some(&old), Some(&force("REQUEST", ANNE)));
    assert!(found.messages.is_empty());
    assert!(plain(&found.text.unwrap()).contains("ORGANIZER;SCHEDULE-STATUS=2.3:"));
    let found = changes(CLAIRE, Some(&old), Some(&force("REPLY", ANNE)));
    assert_eq!(found.messages.len(), 1);
}

// --- Contre-propositions ---

fn counter(more: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nMETHOD:COUNTER\r\nBEGIN:VEVENT\r\nUID:u1\r\n\
         DTSTAMP:20260502T000000Z\r\n{more}\
         ATTENDEE;PARTSTAT=TENTATIVE:mailto:claire@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

const LATER: &str = "DTSTART:20260601T140000Z\r\nDTEND:20260601T150000Z\r\n";

fn propose(owner: &str, stored: &Calendar, asked: &str) -> Result<Proposal, ItipError> {
    with(owner, NOW, |one| one.proposal(stored, &read(asked)))
}

#[test]
fn a_proposal_is_shown_and_changes_nothing() {
    let event = meeting(&format!("SEQUENCE:2\n{SINGLE}"));
    let asked = counter(&format!("SEQUENCE:2\r\nCOMMENT:Plutôt après\r\n{LATER}"));
    let shown = Ok(Applied::Proposed { instance: None });
    // Outlook n'écrit pas d'organisateur, Thunderbird le relit avec
    assert_eq!(receive(ANNE, Some(&event), &asked, CLAIRE), shown);
    let named = asked.replace("DTSTAMP", "ORGANIZER:mailto:anne@example.org\r\nDTSTAMP");
    assert_eq!(receive(ANNE, Some(&event), &named, CLAIRE), shown);

    let old = asked.replace("SEQUENCE:2", "SEQUENCE:1");
    assert_eq!(
        receive(ANNE, Some(&event), &old, CLAIRE),
        Ok(Applied::Outdated)
    );
    let twice = asked.replace(
        "END:VCALENDAR",
        "BEGIN:VEVENT\r\nUID:u1\r\nRECURRENCE-ID:20260602T080000Z\r\nEND:VEVENT\r\nEND:VCALENDAR",
    );
    let undated = asked.replace(LATER, "");
    let closed = meeting(&format!(
        "SEQUENCE:2\n{SINGLE}\nX-MICROSOFT-DISALLOW-COUNTER:TRUE"
    ));
    let cancelled = meeting(&format!("SEQUENCE:2\n{SINGLE}\nSTATUS:CANCELLED"));
    for (owner, stored, message, sender, refusal) in [
        (ANNE, Some(&event), &asked, BRUNO, ItipError::NotInvited),
        (
            BRUNO,
            Some(&event),
            &asked,
            CLAIRE,
            ItipError::OrganizerMismatch,
        ),
        (ANNE, None, &asked, CLAIRE, ItipError::Unknown),
        (ANNE, Some(&event), &twice, CLAIRE, ItipError::Unsupported),
        (ANNE, Some(&event), &undated, CLAIRE, ItipError::Unsupported),
        (ANNE, Some(&closed), &asked, CLAIRE, ItipError::Forbidden),
        (ANNE, Some(&cancelled), &asked, CLAIRE, ItipError::Unknown),
    ] {
        assert_eq!(receive(owner, stored, message, sender), Err(refusal));
    }
}

#[test]
fn a_proposal_for_one_date_names_it() {
    let series = meeting(DAILY);
    let moved = LATER.replace("20260601", "20260603");
    let asked = counter(&format!("RECURRENCE-ID:20260603T080000Z\r\n{moved}"));
    let instance = Some(at("2026-06-03T08:00:00Z").as_second());
    assert_eq!(
        receive(ANNE, Some(&series), &asked, CLAIRE),
        Ok(Applied::Proposed { instance })
    );
    let nowhere = asked.replace("RECURRENCE-ID:20260603T08", "RECURRENCE-ID:20260603T09");
    assert_eq!(
        receive(ANNE, Some(&series), &nowhere, CLAIRE),
        Err(ItipError::Unknown)
    );
    let sent = propose(CLAIRE, &series, &asked).unwrap();
    assert_eq!(sent.instance, instance);
    has(
        &sent.message.text,
        &[
            "RECURRENCE-ID:20260603T080000Z",
            "X-MS-OLK-ORIGINALSTART:20260603T080000Z",
            "X-MS-OLK-ORIGINALEND:20260603T090000Z",
        ],
    );
    lacks(&sent.message.text, &["RRULE"]);
}

#[test]
fn a_guest_proposes_and_the_organizer_declines() {
    let lines = format!("SEQUENCE:2\nLOCATION:Salle 4\nDESCRIPTION:Ordre du jour\n{SINGLE}");
    let event = meeting(&lines);
    let copy = stored(
        receive(CLAIRE, None, &message_to(CLAIRE, None, Some(&event)), ANNE),
        Received::Invitation,
    );
    // Ce que la demande dit d'autre n'est pas pris
    let forged =
        "ORGANIZER:mailto:david@example.org\r\nSEQUENCE:99\r\nSUMMARY:Autre\r\nATTACH:http://x\r\n";
    let asked = counter(&format!("{forged}COMMENT:Plutôt après\r\n{LATER}"));
    let sent = propose(CLAIRE, &copy, &asked).unwrap().message;
    assert_eq!(sent.sender.as_str(), CLAIRE);
    assert_eq!(sent.recipients, [address(ANNE)]);
    has(
        &sent.text,
        &[
            "METHOD:COUNTER",
            "UID:u1",
            "SEQUENCE:2",
            "SUMMARY:Réunion",
            "LOCATION:Salle 4",
            "COMMENT:Plutôt après",
            "DTSTART:20260601T140000Z",
            "ORGANIZER:mailto:anne@example.org",
            "ATTENDEE;PARTSTAT=TENTATIVE:mailto:claire@example.org",
            "X-MS-OLK-ORIGINALSTART:20260601T080000Z",
            "X-MS-OLK-ORIGINALEND:20260601T090000Z",
        ],
    );
    lacks(
        &sent.text,
        &["bruno", "ATTACH", "Autre", "Ordre du jour", "X-LYXAL"],
    );
    assert_eq!(
        receive(ANNE, Some(&event), &sent.text, CLAIRE),
        Ok(Applied::Proposed { instance: None })
    );

    let refusal = counter("COMMENT:Salle prise\r\n").replace("COUNTER", "DECLINECOUNTER");
    let refused = propose(ANNE, &event, &refusal).unwrap().message;
    assert_eq!(refused.recipients, [address(CLAIRE)]);
    has(
        &refused.text,
        &[
            "METHOD:DECLINECOUNTER",
            "SEQUENCE:2",
            "COMMENT:Salle prise",
            "DTSTART:20260601T080000Z",
            "ORGANIZER:mailto:anne@example.org",
        ],
    );
    lacks(&refused.text, &["bruno", "X-MS-OLK"]);
    let read_by = |owner, sender| receive(owner, Some(&copy), &refused.text, sender);
    assert_eq!(read_by(CLAIRE, ANNE), Ok(Applied::Unchanged));
    assert_eq!(read_by(CLAIRE, BRUNO), Err(ItipError::OrganizerMismatch));
    assert_eq!(
        read_by("david@example.org", ANNE),
        Err(ItipError::NotInvited)
    );

    for (owner, stored, asked, expected) in [
        (ANNE, &event, &asked, ItipError::NotInvited),
        (BRUNO, &event, &asked, ItipError::NotInvited),
        (CLAIRE, &copy, &refusal, ItipError::OrganizerMismatch),
        (
            ANNE,
            &event,
            &refusal.replace(CLAIRE, "david@example.org"),
            ItipError::NotInvited,
        ),
        (
            CLAIRE,
            &copy,
            &asked.replace("COUNTER", "REPLY"),
            ItipError::Unsupported,
        ),
        (
            CLAIRE,
            &copy,
            &asked.replace("UID:u1", "UID:u2"),
            ItipError::UidMismatch,
        ),
    ] {
        assert_eq!(propose(owner, stored, asked).unwrap_err(), expected);
    }
}

// --- Dates qu'un changement touche ---

#[test]
fn a_change_names_the_dates_it_touches() {
    let day = |day: u32| at(&format!("2026-06-{day:02}T08:00:00Z")).as_second();
    let series = |more: &str| one(&format!("{GUESTS}{DAILY}SUMMARY:Point\n{more}"));
    // Le 3 juin, à cette heure
    let apart = |guests: &str, hour: u32, more: &str| {
        one(&format!(
            "{guests}RECURRENCE-ID;TZID=Europe/Paris:20260603T100000\n\
             DTSTART;TZID=Europe/Paris:20260603T{hour}0000\n\
             DTEND;TZID=Europe/Paris:20260603T{}0000\n{more}",
            hour + 1
        ))
    };
    let without_claire = GUESTS.rsplit_once("ATTENDEE").unwrap().0;
    let both = [BRUNO, CLAIRE];
    let touched = |old: &str, new: Option<&str>| -> Vec<(Vec<String>, Option<Vec<i64>>)> {
        let (old, new) = (calendar(old), new.map(calendar));
        let found = changes(ANNE, Some(&old), new.as_ref()).rescheduled;
        let found = found.into_iter().map(|one| {
            let guests = one.guests.iter().map(|one| one.as_str().to_string());
            (
                guests.collect(),
                one.instances.map(|all| all.into_iter().collect()),
            )
        });
        found.collect()
    };
    let names = |all: &[&str]| all.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    let base = series("");
    let moved = format!("{base}{}", apart(GUESTS, 14, ""));
    for (case, old, new, expected) in [
        ("titre", &base, series("LOCATION:Ici"), None),
        (
            "une date déplacée",
            &base,
            moved.clone(),
            Some(vec![day(3)]),
        ),
        ("la même, revenue", &moved, base.clone(), Some(vec![day(3)])),
        (
            "la même, autrement décrite",
            &moved,
            format!("{base}{}", apart(GUESTS, 14, "LOCATION:Ici")),
            None,
        ),
        (
            "une date décrite, à la même heure",
            &base,
            format!("{base}{}", apart(GUESTS, 10, "LOCATION:Ici")),
            None,
        ),
        (
            "une date annulée",
            &base,
            format!("{base}{}", apart(GUESTS, 10, "STATUS:CANCELLED")),
            Some(vec![day(3)]),
        ),
        (
            "deux dates retirées",
            &base,
            series("EXDATE;TZID=Europe/Paris:20260604T100000,20260605T100000"),
            Some(vec![day(4), day(5)]),
        ),
        (
            "une date ajoutée",
            &base,
            series("RDATE;TZID=Europe/Paris:20260620T100000"),
            Some(vec![day(20)]),
        ),
    ] {
        let expected: Vec<_> = expected
            .into_iter()
            .map(|days| (names(&both), Some(days)))
            .collect();
        assert_eq!(touched(old, Some(&new)), expected, "{case}");
    }
    let whole = vec![(names(&both), None)];
    for (case, new) in [
        ("règle", base.replace("COUNT=10", "COUNT=5")),
        ("heure", base.replace("T10", "T09")),
        ("série annulée", series("STATUS:CANCELLED")),
        (
            "cette date et les suivantes",
            moved.replace("RECURRENCE-ID;", "RECURRENCE-ID;RANGE=THISANDFUTURE;"),
        ),
    ] {
        assert_eq!(touched(&base, Some(&new)), whole, "{case}");
    }
    assert_eq!(touched(&base, None), whole);

    // Claire quitte une date ; Bruno, rien n'a changé pour lui
    let left = format!("{base}{}", apart(without_claire, 10, ""));
    let expected = vec![(names(&[CLAIRE]), Some(vec![day(3)]))];
    assert_eq!(touched(&base, Some(&left)), expected);
    // Claire quitte la série
    let gone = base.replace(GUESTS, without_claire);
    assert_eq!(touched(&base, Some(&gone)), [(names(&[CLAIRE]), None)]);
}
