// SPDX-License-Identifier: AGPL-3.0-only

//! Temps occupé de plusieurs personnes, demandé à la boîte de départ (RFC 6638 §5).

mod support;

use std::sync::Arc;
use support::{
    client::{send, try_send, Budget, Reply},
    memory_store::{MemoryStore, Node, NodeKind},
};

const OUTBOX: &str = "/dav/alpha/calendars/jean/outbox/";
const ANNE: &str = "/dav/alpha/calendars/anne/pro/";
const PERSO: &str = "/dav/alpha/calendars/anne/perso/";

fn wrapped(content: &str) -> String {
    let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n{content}END:VCALENDAR\n");
    text.replace('\n', "\r\n")
}

fn event(uid: &str, hour: u8, rest: &str) -> String {
    let (start, end) = (hour, hour + 1);
    wrapped(&format!(
        "BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20270101T000000Z\nDTSTART:20270110T{start:02}0000Z\n\
         DTEND:20270110T{end:02}0000Z\nSUMMARY:Secret\n{rest}END:VEVENT\n"
    ))
}

fn store(page: usize) -> Arc<MemoryStore> {
    let store = MemoryStore::paged(page);
    store.add(OUTBOX, Node::new(NodeKind::Outbox));
    store.add(ANNE, Node::new(NodeKind::Calendar { id: 1 }));
    store.add(PERSO, Node::new(NodeKind::Calendar { id: 2 }));
    store.add_person(&["jean@lyxal.test"], &[]);
    store.add_person(&["anne@lyxal.test", "anne.b@lyxal.test"], &[ANNE, PERSO]);
    Arc::new(store)
}

fn question(guests: &[&str]) -> String {
    let guests = guests.iter().map(|one| format!("ATTENDEE:{one}\n"));
    let guests: String = guests.collect();
    wrapped(&format!(
        "METHOD:REQUEST\nBEGIN:VFREEBUSY\nUID:question\nDTSTAMP:20270101T000000Z\n\
         DTSTART:20270110T000000Z\nDTEND:20270111T000000Z\nORGANIZER:mailto:jean@lyxal.test\n\
         {guests}END:VFREEBUSY\n"
    ))
}

fn post(store: &Arc<MemoryStore>, body: &str) -> Reply {
    send(
        store,
        "POST",
        OUTBOX,
        &[("Content-Type", "text/calendar; charset=utf-8")],
        body,
    )
}

/// Statut et périodes de chaque personne.
fn answers(reply: &Reply) -> Vec<(&str, Vec<&str>)> {
    assert_eq!(reply.status, 200, "{}", reply.body);
    let each = reply.body.split("request-status>").skip(1).step_by(2);
    let each = each.zip(reply.body.split("request-status>").skip(2).step_by(2));
    each.map(|(status, rest)| {
        let lines = rest
            .lines()
            .map(|line| line.trim_end_matches("&#13;").trim_end());
        let periods = lines.filter_map(|line| line.strip_prefix("FREEBUSY;FBTYPE="));
        (status.split("</").next().unwrap(), periods.collect())
    })
    .collect()
}

#[test]
fn each_person_answers_for_all_their_calendars() {
    for page in [0, 1] {
        let store = store(page);
        store.add_object(&format!("{ANNE}a.ics"), &event("a", 9, ""));
        store.add_object(
            &format!("{ANNE}b.ics"),
            &event("b", 13, "STATUS:TENTATIVE\n"),
        );
        store.add_object(&format!("{PERSO}c.ics"), &event("c", 10, "CLASS:PRIVATE\n"));
        let asked = question(&[
            "mailto:Anne@lyxal.test",
            "mailto:inconnu@lyxal.test",
            "mailto:jean@lyxal.test",
            "tel:+33561000000",
        ]);
        let reply = post(&store, &asked);
        assert_eq!(
            answers(&reply),
            [
                (
                    "2.0;Success",
                    vec![
                        "BUSY:20270110T090000Z/20270110T110000Z",
                        "BUSY-TENTATIVE:20270110T130000Z/20270110T140000Z",
                    ]
                ),
                ("3.7;Invalid calendar user", vec![]),
                ("2.0;Success", vec![]),
                ("3.7;Invalid calendar user", vec![]),
            ]
        );
        assert!(!reply.body.contains("Secret"));
        assert!(
            reply.body.contains("mailto:Anne@lyxal.test</"),
            "telle qu'écrite"
        );
        assert_eq!(reply.body.matches("METHOD:REPLY").count(), 2);
        assert_eq!(reply.body.matches("UID:question").count(), 2);
        assert_eq!(reply.header("cache-control"), Some("no-store"));
    }
}

/// Une invitation refusée laisse libre ; sans réponse ou peut-être, elle occupe peut-être.
#[test]
fn their_answer_to_an_invitation_counts() {
    let store = store(0);
    let invited = |status: &str| {
        format!(
            "ORGANIZER:mailto:paul@lyxal.test\nATTENDEE;PARTSTAT=ACCEPTED:mailto:paul@lyxal.test\n\
             ATTENDEE{status}:mailto:anne.b@lyxal.test\n"
        )
    };
    let all = [
        ";PARTSTAT=ACCEPTED",
        ";PARTSTAT=DECLINED",
        ";PARTSTAT=TENTATIVE",
        "",
    ];
    for (hour, status) in (8..).step_by(2).zip(all) {
        let uid = format!("u{hour}");
        store.add_object(
            &format!("{ANNE}{uid}.ics"),
            &event(&uid, hour, &invited(status)),
        );
    }
    let own =
        "ORGANIZER:mailto:anne@lyxal.test\nATTENDEE;PARTSTAT=DECLINED:mailto:anne@lyxal.test\n";
    store.add_object(&format!("{ANNE}own.ics"), &event("own", 18, own));
    let reply = post(&store, &question(&["mailto:anne@lyxal.test"]));
    let found = answers(&reply).remove(0).1;
    assert_eq!(
        found,
        [
            "BUSY:20270110T080000Z/20270110T090000Z",
            "BUSY-TENTATIVE:20270110T120000Z/20270110T130000Z",
            "BUSY-TENTATIVE:20270110T140000Z/20270110T150000Z",
            "BUSY:20270110T180000Z/20270110T190000Z",
        ]
    );
}

/// Un agenda réglé sur « mes réunions » ne compte que celles qu'elle a acceptées, sûrement ou non.
#[test]
fn a_calendar_may_count_only_the_meetings_attended() {
    const MEETINGS: &str = "/dav/alpha/calendars/anne/reunions/";
    let store = MemoryStore::paged(0);
    store.add(OUTBOX, Node::new(NodeKind::Outbox));
    store.add(MEETINGS, Node::new(NodeKind::Calendar { id: 1 }));
    store.add(PERSO, Node::new(NodeKind::Calendar { id: 2 }));
    store.add_person(&["jean@lyxal.test"], &[]);
    store.add_person(&["anne@lyxal.test"], &[MEETINGS, PERSO]);
    let store = Arc::new(store);
    let guest = |answer: &str| {
        format!("ORGANIZER:mailto:paul@lyxal.test\nATTENDEE{answer}:mailto:anne@lyxal.test\n")
    };
    for (hour, rest) in [
        (8, String::new()),
        (9, guest("")),
        (10, guest(";PARTSTAT=accepted")),
        (12, guest(";PARTSTAT=TENTATIVE")),
        (14, guest(";PARTSTAT=DECLINED")),
        (
            15,
            "ATTENDEE;PARTSTAT=ACCEPTED:mailto:paul@lyxal.test\n".to_string(),
        ),
    ] {
        let uid = format!("u{hour}");
        store.add_object(&format!("{MEETINGS}{uid}.ics"), &event(&uid, hour, &rest));
    }
    store.add_object(&format!("{PERSO}seul.ics"), &event("seul", 17, ""));
    let reply = post(&store, &question(&["mailto:anne@lyxal.test"]));
    assert_eq!(
        answers(&reply).remove(0).1,
        [
            "BUSY:20270110T100000Z/20270110T110000Z",
            "BUSY-TENTATIVE:20270110T120000Z/20270110T130000Z",
            "BUSY:20270110T170000Z/20270110T180000Z",
        ]
    );
}

/// Ce qui n'a pas pu être lu n'est pas donné pour libre, et ne gêne pas les autres.
#[test]
fn what_cannot_be_read_is_not_free() {
    let store = store(0);
    store.add_object(&format!("{ANNE}a.ics"), "illisible");
    store.add_person(&["bob@lyxal.test"], &[PERSO]);
    store.add_object(&format!("{PERSO}b.ics"), &event("b", 9, ""));
    let asked = question(&["mailto:anne@lyxal.test", "mailto:bob@lyxal.test"]);
    let reply = post(&store, &asked);
    let found = answers(&reply);
    assert_eq!(found[0].0, "5.1;Service unavailable");
    assert_eq!(found[1].0, "2.0;Success");
    // À bout de calcul, ceux qui restent sont indisponibles
    store.remove(&format!("{ANNE}a.ics"));
    let endless = event("long", 9, "RRULE:FREQ=SECONDLY\n");
    store.add_object(&format!("{ANNE}long.ics"), &endless);
    let reply = post(&store, &asked);
    let found = answers(&reply);
    assert!(
        found.iter().all(|one| one.0 == "5.1;Service unavailable"),
        "{found:?}"
    );
}

#[test]
fn a_bad_question_is_refused() {
    let store = store(0);
    let good = question(&["mailto:anne@lyxal.test"]);
    let refused = |body: &str, status: u16, condition: &str| {
        let reply = post(&store, body);
        assert_eq!(reply.status, status, "{body}");
        assert!(reply.body.contains(condition), "{}", reply.body);
    };
    refused("rien", 403, "valid-calendar-data");
    for (from, to) in [
        ("METHOD:REQUEST", "METHOD:PUBLISH"),
        ("VFREEBUSY", "VEVENT"),
        ("DTEND:20270111", "DTEND:20290111"),
        ("DTEND:20270111", "DTEND:20260111"),
        ("UID:question\r\n", ""),
        ("ORGANIZER:mailto:jean@lyxal.test\r\n", ""),
        ("ATTENDEE:mailto:anne@lyxal.test\r\n", ""),
    ] {
        refused(&good.replace(from, to), 400, "valid-scheduling-message");
    }
    let many: Vec<_> = (0..201)
        .map(|n| format!("mailto:p{n}@lyxal.test"))
        .collect();
    let many: Vec<_> = many.iter().map(String::as_str).collect();
    refused(&question(&many), 400, "valid-scheduling-message");
    refused(
        &good.replace("ORGANIZER:mailto:jean", "ORGANIZER:mailto:anne"),
        403,
        "valid-organizer",
    );
    let json = send(
        &store,
        "POST",
        OUTBOX,
        &[("Content-Type", "application/json")],
        &good,
    );
    assert_eq!(json.status, 403);
    assert!(json.body.contains("supported-calendar-data"));
}

#[test]
fn only_the_outbox_takes_a_question() {
    let store = store(0);
    let good = question(&["mailto:anne@lyxal.test"]);
    let reply = send(&store, "POST", ANNE, &[], &good);
    assert_eq!(reply.status, 405);
    assert!(!reply.header("allow").unwrap().contains("POST"));
    assert_eq!(
        send(&store, "POST", "/dav/alpha/rien/", &[], &good).status,
        404
    );
    let allowed = send(&store, "PUT", OUTBOX, &[], &good);
    assert_eq!(allowed.status, 405);
    let options = send(&store, "GET", OUTBOX, &[], "");
    assert_eq!(
        options.header("allow"),
        Some("OPTIONS, HEAD, POST, PROPFIND, REPORT")
    );
    let poor = &mut Budget {
        limit: 100_000,
        held: 0,
    };
    assert!(
        try_send(&store, "POST", OUTBOX, &[], &good, poor).is_err(),
        "mémoire comptée"
    );
}

/// Extension de Lyxal : la boîte de départ prend aussi les contre-propositions.
#[test]
fn the_outbox_takes_a_proposal() {
    let store = store(0);
    let asked = |method: &str, title: &str| {
        let lines = "BEGIN:VEVENT\nUID:u\nDTSTAMP:20270101T000000Z\nDTSTART:20270110T100000Z\n";
        wrapped(&format!(
            "METHOD:{method}\n{lines}SUMMARY:{title}\nEND:VEVENT\n"
        ))
    };
    for method in ["COUNTER", "declinecounter"] {
        let reply = post(&store, &asked(method, "Point"));
        assert_eq!(reply.status, 200);
        for part in ["mailto:anne@lyxal.test", "1.2;Delivered"] {
            assert!(reply.body.contains(part), "{}", reply.body);
        }
    }
    assert_eq!(post(&store, &asked("COUNTER", "inconnue")).status, 404);
    assert_eq!(post(&store, &asked("COUNTER", "trop")).status, 507);
    for (title, status, condition) in [
        ("interdite", 400, "valid-scheduling-message"),
        ("autre", 403, "valid-organizer"),
    ] {
        let reply = post(&store, &asked("COUNTER", title));
        assert_eq!(reply.status, status);
        assert!(reply.body.contains(condition));
    }
    // Une invitation ne s'envoie pas par là
    for method in ["REQUEST", "REPLY", "CANCEL", "PUBLISH"] {
        assert_eq!(
            post(&store, &asked(method, "Point")).status,
            400,
            "{method}"
        );
    }
}

/// Trop de périodes pour une réponse : cette personne seule est indisponible.
#[test]
fn an_oversized_answer_spares_the_others() {
    let store = store(0);
    let mut all = String::new();
    for n in 0..18_000 {
        let (hour, minute, second) = (n / 720, n % 720 / 12, n % 12 * 5);
        all += &format!(
            "BEGIN:VEVENT\nUID:u\nDTSTAMP:20270101T000000Z\nRECURRENCE-ID:20270110T{hour:02}{minute:02}{second:02}Z\n\
             DTSTART:20270110T{hour:02}{minute:02}{second:02}Z\nDURATION:PT1S\nSTATUS:TENTATIVE\nEND:VEVENT\n"
        );
    }
    let events = all.split_inclusive("END:VEVENT\n").collect::<Vec<_>>();
    for (n, some) in events.chunks(1_000).enumerate() {
        let text = wrapped(&some.concat().replace("UID:u\n", &format!("UID:u{n}\n")));
        store.add_object(&format!("{ANNE}{n:02}.ics"), &text);
    }
    let asked = question(&["mailto:anne@lyxal.test", "mailto:jean@lyxal.test"]);
    let asked = asked.replace("DTEND:20270111", "DTEND:20270112");
    let reply = post(&store, &asked);
    let statuses: Vec<_> = answers(&reply).iter().map(|one| one.0).collect();
    assert_eq!(statuses, ["5.1;Service unavailable", "2.0;Success"]);
}
