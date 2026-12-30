// SPDX-License-Identifier: AGPL-3.0-only

//! Suite de requêtes quelconques sur le magasin d'essai : aucun arrêt, réponse toujours lisible,
//! rien de ce qui est caché n'est montré. Chaque requête tient sur une ligne : un octet choisit la
//! méthode, un l'adresse, un la destination, un la profondeur ; le reste, jusqu'à l'octet nul, va
//! dans l'en-tête `If`, `If-Match` ou `If-Schedule-Tag-Match` ; après lui, le corps.
#![no_main]

#[allow(dead_code)]
#[path = "../../tests/support/mod.rs"]
mod support;

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::CalendarMerge,
    webdav::DavFailure,
    xml::{XmlLimits, XmlReader},
    Limits,
};
use std::sync::Arc;
use support::{
    client::{try_send, Budget, ME},
    memory_store::{MemoryStore, Node, NodeKind},
};

const METHODS: [&str; 15] = [
    "PROPFIND",
    "PROPPATCH",
    "REPORT",
    "GET",
    "HEAD",
    "PUT",
    "DELETE",
    "MKCOL",
    "COPY",
    "MOVE",
    "ACL",
    "LOCK",
    "OPTIONS",
    "MKCALENDAR",
    "POST",
];
const PATHS: [&str; 10] = [
    "/",
    "/dav/",
    ME,
    "/dav/alpha/cal/",
    "/dav/alpha/cal/a.ics",
    "/dav/alpha/cal/b.ics",
    "/dav/alpha/cal2/",
    "/dav/alpha/cache/",
    "/dav/alpha/cache/tresor.ics",
    "/dav/alpha/outbox/",
];

const EVENT: &str = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:u\r\nDTSTART:20270105T090000Z\r\n\
                     RRULE:FREQ=DAILY\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:a@b.c\r\nBEGIN:VALARM\r\n\
                     TRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

fuzz_target!(|data: &[u8]| {
    let store = MemoryStore::paged(usize::from(data.first().copied().unwrap_or(1) % 4));
    store.add(ME, Node::new(NodeKind::Principal).named("Jean"));
    store.add("/dav/alpha/cal/", Node::new(NodeKind::Calendar { id: 1 }));
    store.add_object("/dav/alpha/cal/a.ics", EVENT);
    let mut hidden = Node::new(NodeKind::Calendar { id: 2 }).named("SECRET");
    hidden.hidden = true;
    store.add("/dav/alpha/cache/", hidden);
    store.add_object("/dav/alpha/cache/tresor.ics", "SECRET\n");
    store.add("/dav/alpha/outbox/", Node::new(NodeKind::Outbox));
    store.add_person(&["a@b.c"], &["/dav/alpha/cal/", "/dav/alpha/cal2/"]);
    // Des heures de travail illisibles, ou celles de l'essai
    store.set_hours(&String::from_utf8_lossy(data));
    let store = Arc::new(store);
    // Une requête peut avoir écrit le mot elle-même
    let written = data.windows(6).any(|word| word == b"SECRET");
    // Le magasin d'essai range tout ; un vrai magasin refuse un texte illisible au dépôt
    let mut unreadable = false;
    for request in data.split(|byte| *byte == b'\n').take(8) {
        let [method, path, destination, depth, rest @ ..] = request else {
            continue;
        };
        let pick = |all: &[&'static str], byte: u8| all[usize::from(byte) % all.len()];
        let mut parts = rest.splitn(2, |byte| *byte == 0);
        let condition = String::from_utf8_lossy(parts.next().unwrap_or_default());
        let body = String::from_utf8_lossy(parts.next().unwrap_or_default());
        let named = if condition.starts_with(['(', '<']) {
            "If"
        } else if condition.starts_with("\"s") {
            "If-Schedule-Tag-Match"
        } else {
            "If-Match"
        };
        let mut headers = vec![
            ("Depth", pick(&["0", "1", "infinity"], *depth)),
            ("Overwrite", pick(&["T", "F"], *depth / 3)),
            ("Destination", pick(&PATHS, *destination)),
        ];
        if !condition.is_empty() {
            headers.push((named, &condition));
        }
        let method = pick(&METHODS, *method);
        let kind = match method {
            "POST" => "text/calendar",
            _ => "text/xml",
        };
        headers.push(("Content-Type", kind));
        let budget = &mut Budget::unlimited();
        let path = pick(&PATHS, *path);
        if method == "PUT" {
            let mut file = CalendarMerge::new(None, Limits::default()).unwrap();
            unreadable |= file.add(&body).is_err();
        }
        let reply = match try_send(&store, method, path, &headers, &body, budget) {
            // Export ou temps occupé coupé plutôt qu'incomplet
            Err(DavFailure::Store)
                if matches!(method, "GET" | "REPORT") && path.ends_with('/') && unreadable =>
            {
                continue
            }
            reply => reply.unwrap(),
        };
        assert!((200..600).contains(&reply.status));
        assert!(written || !reply.body.contains("SECRET"));
        if method != "GET" && !reply.body.is_empty() {
            let mut limits = XmlLimits::default();
            limits.max_input_bytes = usize::MAX;
            let mut reader = XmlReader::new(reply.body.as_bytes(), limits).unwrap();
            while reader.next().unwrap().is_some() {}
        }
    }
    assert!(store.text("/dav/alpha/cache/tresor.ics").is_some());
});
