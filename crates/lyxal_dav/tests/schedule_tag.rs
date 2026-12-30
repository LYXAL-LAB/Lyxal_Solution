// SPDX-License-Identifier: AGPL-3.0-only

//! `Schedule-Tag` et `If-Schedule-Tag-Match` (RFC 6638 §3.2.10, §8.2 et §8.3).

mod support;

use std::sync::Arc;
use support::{
    client::{send, Reply, ME},
    memory_store::{MemoryStore, Node, NodeKind},
};

const CAL: &str = "/dav/alpha/calendars/jean/pro/";
const MEETING: &str = "/dav/alpha/calendars/jean/pro/r.ics";
const ALONE: &str = "/dav/alpha/calendars/jean/pro/s.ics";
const TEXT: &str = "BEGIN:VCALENDAR\r\nORGANIZER:mailto:jean@lyxal.test\r\nEND:VCALENDAR\r\n";
const ANSWERED: &str =
    "BEGIN:VCALENDAR\r\nORGANIZER:mailto:jean@lyxal.test\r\nX-A:1\r\nEND:VCALENDAR\r\n";

fn store() -> Arc<MemoryStore> {
    let store = MemoryStore::new();
    store.add(ME, Node::new(NodeKind::Principal).named("Jean"));
    store.add(CAL, Node::new(NodeKind::Calendar { id: 7 }));
    store.add_object(MEETING, TEXT);
    store.add_object(ALONE, "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n");
    Arc::new(store)
}

fn tag(reply: &Reply) -> String {
    reply.header("schedule-tag").unwrap().to_string()
}

fn tagged(store: &Arc<MemoryStore>) -> String {
    tag(&send(store, "GET", MEETING, &[], ""))
}

fn asked(store: &Arc<MemoryStore>, body: &str) -> Reply {
    send(store, "PROPFIND", CAL, &[("Depth", "1")], body)
}

/// Seule une réunion en a un, en en-tête et en propriété, jamais dans `allprop`.
#[test]
fn a_meeting_says_its_schedule_tag() {
    let store = store();
    let get = send(&store, "GET", MEETING, &[], "");
    let head = send(&store, "HEAD", MEETING, &[], "");
    assert_eq!(tag(&get), tag(&head));
    let alone = send(&store, "GET", ALONE, &[], "");
    assert_eq!(alone.header("schedule-tag"), None);
    let named = "<d:propfind xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop>\
                 <c:schedule-tag/></d:prop></d:propfind>";
    let found = asked(&store, named);
    let written = format!("<cal:schedule-tag>{}</cal:schedule-tag>", tag(&get));
    assert_eq!(found.body.matches(&written).count(), 1, "{}", found.body);
    assert_eq!(found.body.matches("<cal:schedule-tag/>").count(), 2);
    let all = "<d:propfind xmlns:d=\"DAV:\"><d:allprop/></d:propfind>";
    assert!(!asked(&store, all).body.contains("schedule-tag"));
    let update =
        "<d:propertyupdate xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:set>\
                  <d:prop><c:schedule-tag>x</c:schedule-tag></d:prop></d:set></d:propertyupdate>";
    let update = send(&store, "PROPPATCH", MEETING, &[], update);
    assert!(update.body.contains("403 Forbidden"), "{}", update.body);
}

#[test]
fn writes_say_the_new_tag() {
    let store = store();
    let before = tagged(&store);
    let put = send(&store, "PUT", MEETING, &[], TEXT);
    assert_ne!(tag(&put), before);
    assert_eq!(tag(&put), tagged(&store));
    // Texte rangé autrement que reçu : l'`ETag` est tu, pas le `Schedule-Tag`
    let put = send(&store, "PUT", MEETING, &[], TEXT.trim_end());
    assert_eq!(put.header("etag"), None);
    assert_eq!(tag(&put), tagged(&store));
    for (method, name) in [("COPY", "copie.ics"), ("MOVE", "ailleurs.ics")] {
        let to = format!("{CAL}{name}");
        let done = send(&store, method, MEETING, &[("Destination", &to)], "");
        assert_eq!(done.status, 201);
        assert_eq!(tag(&done), tag(&send(&store, "GET", &to, &[], "")));
    }
}

/// Une réponse d'invité change l'`ETag` et laisse passer l'écriture ; tout autre changement l'arrête.
#[test]
fn an_answer_does_not_stop_a_write_but_a_change_does() {
    let to = format!("{CAL}ailleurs.ics");
    for (method, body, status) in [
        ("PUT", TEXT, 204),
        ("DELETE", "", 204),
        ("COPY", "", 201),
        ("MOVE", "", 201),
    ] {
        let store = store();
        let etag = send(&store, "GET", MEETING, &[], "");
        let etag = etag.header("etag").unwrap().to_string();
        let old = tagged(&store);
        store.answer(MEETING, ANSWERED);
        assert_eq!(tagged(&store), old);
        let with = |name, value: &str| {
            let headers = [(name, value), ("Destination", to.as_str())];
            send(&store, method, MEETING, &headers, body).status
        };
        assert_eq!(with("If-Match", &etag), 412, "{method}");
        assert_eq!(with("If-Schedule-Tag-Match", "\"autre\""), 412, "{method}");
        assert_eq!(with("If-Schedule-Tag-Match", &old), status, "{method}");
    }
    let store = store();
    let old = tagged(&store);
    send(&store, "PUT", MEETING, &[], ANSWERED);
    let late = [("If-Schedule-Tag-Match", old.as_str())];
    assert_eq!(send(&store, "PUT", MEETING, &late, TEXT).status, 412);
    // Ni une ressource sans tag, ni une ressource absente n'y répond
    for other in [ALONE, "/dav/alpha/calendars/jean/pro/neuf.ics"] {
        assert_eq!(send(&store, "PUT", other, &late, TEXT).status, 412);
    }
}

/// Changée par un autre entre le contrôle et l'écriture : refusée ; répondue seulement : écrite.
#[test]
fn the_tag_is_checked_again_when_writing() {
    let store = store();
    let old = tagged(&store);
    let headers = [("If-Schedule-Tag-Match", old.as_str())];
    store.rival(MEETING, ANSWERED);
    assert_eq!(send(&store, "PUT", MEETING, &headers, TEXT).status, 412);
    assert_eq!(store.text(MEETING).unwrap(), ANSWERED);
}

#[test]
fn both_conditions_must_hold() {
    let store = store();
    let etag = send(&store, "GET", MEETING, &[], "");
    let etag = etag.header("etag").unwrap().to_string();
    let old = tagged(&store);
    store.answer(MEETING, ANSWERED);
    let both = [
        ("If-Schedule-Tag-Match", old.as_str()),
        ("If-Match", etag.as_str()),
    ];
    assert_eq!(send(&store, "PUT", MEETING, &both, TEXT).status, 412);
}

#[test]
fn a_malformed_tag_is_refused() {
    let store = store();
    for bad in ["", "abc", "*", "\"a\", \"b\"", "\"a"] {
        let headers = [("If-Schedule-Tag-Match", bad)];
        let reply = send(&store, "PUT", MEETING, &headers, TEXT);
        assert_eq!(reply.status, 400, "{bad}");
    }
    let twice = [
        ("If-Schedule-Tag-Match", "\"a\""),
        ("If-Schedule-Tag-Match", "\"a\""),
    ];
    assert_eq!(send(&store, "PUT", MEETING, &twice, TEXT).status, 400);
}
