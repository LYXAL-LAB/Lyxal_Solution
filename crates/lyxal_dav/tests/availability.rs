// SPDX-License-Identifier: AGPL-3.0-only

//! Heures de travail (`VAVAILABILITY`, RFC 7953) : texte admis, et effet sur la réponse de la boîte
//! de départ.

mod support;

use lyxal_dav::webdav::{valid_availability, MAX_AVAILABILITY};
use std::sync::Arc;
use support::{
    client::{send, try_send, Budget},
    memory_store::{MemoryStore, Node, NodeKind},
};

const OUTBOX: &str = "/dav/alpha/calendars/jean/outbox/";
const ANNE: &str = "/dav/alpha/calendars/anne/pro/";

fn wrapped(content: &str) -> String {
    let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n{content}END:VCALENDAR\n");
    text.replace('\n', "\r\n")
}

fn hours(lines: &str, slots: &[&str]) -> String {
    let slots = slots.iter().enumerate().map(|(index, slot)| {
        format!("BEGIN:AVAILABLE\nUID:s{index}\nDTSTAMP:20260101T000000Z\n{slot}\nEND:AVAILABLE\n")
    });
    let slots: String = slots.collect();
    format!(
        "BEGIN:VAVAILABILITY\nUID:v\nDTSTAMP:20260101T000000Z\n{lines}{slots}END:VAVAILABILITY\n"
    )
}

/// Du lundi au vendredi, 9 h à 17 h à Paris.
const WEEK: &str = "DTSTART;TZID=Europe/Paris:20260105T090000\n\
     DTEND;TZID=Europe/Paris:20260105T170000\nRRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR";

/// Temps d'Anne entre deux dates, avec ces heures et ces événements.
fn asked(hours: &str, events: &[&str], from: &str, until: &str) -> (String, Vec<String>) {
    let store = MemoryStore::new();
    store.add(OUTBOX, Node::new(NodeKind::Outbox));
    store.add(ANNE, Node::new(NodeKind::Calendar { id: 1 }));
    store.add_person(&["jean@lyxal.test"], &[]);
    store.add_person(&["anne@lyxal.test"], &[ANNE]);
    store.set_hours(hours);
    for (index, event) in events.iter().enumerate() {
        let text = format!(
            "BEGIN:VEVENT\nUID:e{index}\nDTSTAMP:20260101T000000Z\nSUMMARY:Secret\n{event}\n\
             END:VEVENT\n"
        );
        store.add_object(&format!("{ANNE}{index}.ics"), &wrapped(&text));
    }
    let question = wrapped(&format!(
        "METHOD:REQUEST\nBEGIN:VFREEBUSY\nUID:q\nDTSTAMP:20260101T000000Z\nDTSTART:{from}\n\
         DTEND:{until}\nORGANIZER:mailto:jean@lyxal.test\nATTENDEE:mailto:anne@lyxal.test\n\
         END:VFREEBUSY\n"
    ));
    let kind = [("Content-Type", "text/calendar")];
    let reply = send(&Arc::new(store), "POST", OUTBOX, &kind, &question);
    assert_eq!(reply.status, 200);
    assert!(!reply.body.contains("Secret"));
    let status = reply.body.split("request-status>").nth(1).unwrap();
    let status = status.split("</").next().unwrap().to_string();
    let lines = reply.body.lines();
    let lines = lines.map(|line| line.trim_end_matches("&#13;").trim_end());
    let periods = lines.filter_map(|line| line.strip_prefix("FREEBUSY;FBTYPE="));
    (status, periods.map(str::to_string).collect())
}

/// Le lundi 1er juin 2026, à Paris en heure d'été.
fn monday(hours: &str, events: &[&str]) -> Vec<String> {
    let (status, periods) = asked(hours, events, "20260601T000000Z", "20260602T000000Z");
    assert_eq!(status, "2.0;Success");
    periods
}

#[test]
fn outside_working_hours_nobody_is_available() {
    let text = wrapped(&hours("", &[WEEK]));
    assert!(valid(&text));
    assert_eq!(
        monday(&text, &[]),
        [
            "BUSY-UNAVAILABLE:20260601T000000Z/20260601T070000Z",
            "BUSY-UNAVAILABLE:20260601T150000Z/20260602T000000Z",
        ]
    );
    // En hiver, la même heure de Paris ; le samedi et le dimanche, rien
    let (_, winter) = asked(&text, &[], "20260109T000000Z", "20260112T000000Z");
    assert_eq!(
        winter,
        [
            "BUSY-UNAVAILABLE:20260109T000000Z/20260109T080000Z",
            "BUSY-UNAVAILABLE:20260109T160000Z/20260112T000000Z",
        ]
    );
}

/// Un événement l'emporte ; deux périodes ne se recouvrent jamais.
#[test]
fn an_event_wins_over_working_hours() {
    let text = wrapped(&hours("", &[WEEK]));
    let events = [
        "DTSTART:20260601T060000Z\nDTEND:20260601T080000Z",
        "DTSTART:20260601T200000Z\nDTEND:20260601T210000Z\nSTATUS:TENTATIVE",
    ];
    assert_eq!(
        monday(&text, &events),
        [
            "BUSY:20260601T060000Z/20260601T080000Z",
            "BUSY-TENTATIVE:20260601T200000Z/20260601T210000Z",
            "BUSY-UNAVAILABLE:20260601T000000Z/20260601T060000Z",
            "BUSY-UNAVAILABLE:20260601T150000Z/20260601T200000Z",
            "BUSY-UNAVAILABLE:20260601T210000Z/20260602T000000Z",
        ]
        .map(String::from)
        .to_vec()
        .sorted()
    );
}

trait Sorted {
    fn sorted(self) -> Self;
}

impl Sorted for Vec<String> {
    /// Par date, comme la réponse.
    fn sorted(mut self) -> Self {
        self.sort_by_key(|one| one.split(':').nth(1).map(str::to_string));
        self
    }
}

/// RFC 7953 §4 : une priorité recouvre les plus basses sur toute sa plage ; 1 est la plus haute,
/// l'absence la plus basse, quel que soit l'ordre du texte.
#[test]
fn a_higher_priority_covers_the_others() {
    let usual = hours("", &[WEEK]);
    let morning = "DTSTART:20260601T070000Z\nDTEND:20260601T080000Z";
    let day = "DTSTART:20260601T060000Z\nDTEND:20260601T120000Z\n";
    let away = hours(&format!("PRIORITY:9\nBUSYTYPE:BUSY\n{day}"), &[]);
    let back = hours(
        &format!("PRIORITY:1\nBUSYTYPE:BUSY-TENTATIVE\nDTSTART:20260601T063000Z\nDURATION:PT2H\n"),
        &[morning],
    );
    let expected = [
        "BUSY-UNAVAILABLE:20260601T000000Z/20260601T060000Z",
        "BUSY:20260601T060000Z/20260601T063000Z",
        "BUSY-TENTATIVE:20260601T063000Z/20260601T070000Z",
        "BUSY-TENTATIVE:20260601T080000Z/20260601T083000Z",
        "BUSY:20260601T083000Z/20260601T120000Z",
        "BUSY-UNAVAILABLE:20260601T150000Z/20260602T000000Z",
    ];
    for order in [[&usual, &away, &back], [&back, &away, &usual]] {
        let text = wrapped(&order.map(String::as_str).concat());
        assert!(valid(&text));
        assert_eq!(monday(&text, &[]), expected);
    }
}

/// À priorité égale, libre si tous le disent ; sinon le plus occupé.
#[test]
fn equal_priorities_never_free_what_one_refuses() {
    let first = hours(
        "PRIORITY:5\nBUSYTYPE:BUSY-TENTATIVE\n",
        &["DTSTART:20260601T060000Z\nDTEND:20260601T100000Z"],
    );
    let second = hours(
        "PRIORITY:5\nBUSYTYPE:BUSY\nDTSTART:20260601T080000Z\n",
        &["DTSTART:20260601T090000Z\nDURATION:PT2H"],
    );
    for order in [[&first, &second], [&second, &first]] {
        assert_eq!(
            monday(&wrapped(&order.map(String::as_str).concat()), &[]),
            [
                "BUSY-TENTATIVE:20260601T000000Z/20260601T060000Z",
                "BUSY:20260601T080000Z/20260601T090000Z",
                "BUSY-TENTATIVE:20260601T100000Z/20260601T110000Z",
                "BUSY:20260601T110000Z/20260602T000000Z",
            ]
        );
    }
}

/// Une exception d'une disponibilité, et une date retirée.
#[test]
fn a_slot_repeats_with_its_exceptions() {
    let slot = "DTSTART:20260601T080000Z\nDTEND:20260601T100000Z\nRRULE:FREQ=DAILY;COUNT=3\n\
                EXDATE:20260602T080000Z";
    let moved = "RECURRENCE-ID:20260603T080000Z\nDTSTART:20260603T120000Z\nDTEND:20260603T130000Z";
    let text = wrapped(&hours("", &[slot, moved]).replace("UID:s1", "UID:s0"));
    let (_, found) = asked(&text, &[], "20260601T000000Z", "20260604T000000Z");
    assert_eq!(
        found,
        [
            "BUSY-UNAVAILABLE:20260601T000000Z/20260601T080000Z",
            "BUSY-UNAVAILABLE:20260601T100000Z/20260603T120000Z",
            "BUSY-UNAVAILABLE:20260603T130000Z/20260604T000000Z",
        ]
    );
}

fn valid(text: &str) -> bool {
    valid_availability(text, "2026-06-01T00:00:00Z".parse().unwrap())
}

#[test]
fn a_text_that_cannot_be_trusted_is_refused() {
    let slot = "DTSTART:20260601T080000Z\nDTEND:20260601T100000Z";
    let good = hours("", &[slot]);
    assert!(valid(&wrapped(&good)));
    assert!(valid(&wrapped(&hours("", &[]))), "jamais disponible");
    let event =
        "BEGIN:VEVENT\nUID:e\nDTSTAMP:20260101T000000Z\nDTSTART:20260601T080000Z\nEND:VEVENT\n";
    let long = format!("SUMMARY:{}\n", "a".repeat(60_000));
    for bad in [
        String::new(),
        "du texte".to_string(),
        wrapped(""),
        wrapped(event),
        wrapped(&format!("{good}{event}")),
        wrapped(&good.repeat(65)),
        wrapped(&hours(&long.repeat(2), &[slot])),
        // Heure sans fuseau, fuseau inconnu, date sans heure
        wrapped(&hours(
            "",
            &["DTSTART:20260601T080000\nDTEND:20260601T100000"],
        )),
        wrapped(&hours(
            "",
            &["DTSTART;TZID=Lune:20260601T080000\nDURATION:PT1H"],
        )),
        wrapped(&hours("DTSTART;TZID=Lune:20260601T080000\n", &[slot])),
        wrapped(&hours(
            "",
            &["DTSTART;VALUE=DATE:20260601\nDTEND;VALUE=DATE:20260602"],
        )),
        // Ni début ni fin, durée négative, durée sans début
        wrapped(&hours("", &["DTEND:20260601T100000Z"])),
        wrapped(&hours("", &["DTSTART:20260601T100000Z"])),
        wrapped(&hours("", &["DTSTART:20260601T100000Z\nDURATION:-PT1H"])),
        wrapped(&hours("DURATION:PT1H\n", &[slot])),
        wrapped(&good.replace("UID:v\n", "")),
        // Trop d'occurrences dans l'année
        wrapped(&hours(
            "",
            &["DTSTART:20260601T080000Z\nDURATION:PT1M\nRRULE:FREQ=MINUTELY"],
        )),
    ] {
        assert!(!valid(&bad), "{bad:.200}");
    }
}

/// Illisible, trop long à calculer ou retiré entre-temps : jamais « libre » à tort.
#[test]
fn what_cannot_be_read_is_not_free() {
    let endless = "DTSTART:20260601T080000Z\nDURATION:PT1S\nRRULE:FREQ=SECONDLY";
    for text in ["du texte".to_string(), wrapped(&hours("", &[endless]))] {
        let (status, periods) = asked(&text, &[], "20260601T000000Z", "20260602T000000Z");
        assert_eq!(status, "5.1;Service unavailable");
        assert!(periods.is_empty());
    }
}

/// Les heures ne sont lues qu'une fois la mémoire réservée.
#[test]
fn hours_are_read_within_the_memory_held() {
    let store = MemoryStore::new();
    store.add(OUTBOX, Node::new(NodeKind::Outbox));
    store.add_person(&["jean@lyxal.test"], &[]);
    store.set_hours(&wrapped(&hours("", &[WEEK])));
    let question = wrapped(
        "METHOD:REQUEST\nBEGIN:VFREEBUSY\nUID:q\nDTSTAMP:20260101T000000Z\n\
         DTSTART:20260601T000000Z\nDTEND:20260602T000000Z\nORGANIZER:mailto:jean@lyxal.test\n\
         ATTENDEE:mailto:jean@lyxal.test\nEND:VFREEBUSY\n",
    );
    let mut budget = Budget::unlimited();
    let store = Arc::new(store);
    try_send(&store, "POST", OUTBOX, &[], &question, &mut budget).unwrap();
    assert!(budget.held > 2 * MAX_AVAILABILITY);
}
