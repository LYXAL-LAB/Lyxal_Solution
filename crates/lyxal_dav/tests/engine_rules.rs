// SPDX-License-Identifier: AGPL-3.0-only

//! Règles R1 à R22 du serveur que porte le moteur (plan d'ensemble, §4.2), et ce que la norme exige
//! de chaque méthode. R3 (en-tête `DAV`), R4 (`OPTIONS`) et R5 (`401`) sont essayées avec l'hôte.

mod support;

use lyxal_dav::webdav::{DavFailure, DavResource};
use lyxal_dav::xml::{XmlName, XmlNamespace};
use std::sync::Arc;
use support::{
    client::{send, try_send, Budget, Reply, HOST, ME, PREFIX},
    memory_store::{MemoryStore, Node, NodeKind},
};

const CAL: &str = "/dav/alpha/calendars/jean/pro/";
const HOME: &str = "/dav/alpha/calendars/jean/";
const EVENT: &str = "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n";

fn store() -> Arc<MemoryStore> {
    filled(MemoryStore::new())
}

fn filled(store: MemoryStore) -> Arc<MemoryStore> {
    let home = XmlName::new(XmlNamespace::CalDav, "calendar-home-set");
    let mut jean = Node::new(NodeKind::Principal).named("Jean Essai");
    jean.addresses = vec![(home, vec![HOME.to_string()])];
    store.add(ME, jean);
    store.add(
        "/dav/alpha/principals/paul/",
        Node::new(NodeKind::Principal).named("Paul Essai"),
    );
    store.add(
        "/dav/beta/principals/lea/",
        Node::new(NodeKind::Principal).named("Léa Essai"),
    );
    store.add(
        CAL,
        Node::new(NodeKind::Calendar { id: 7 }).named("Travail"),
    );
    store.add_object(&format!("{CAL}a.ics"), EVENT);
    store.add_object(&format!("{CAL}b.ics"), EVENT);
    let mut hidden = Node::new(NodeKind::Calendar { id: 8 });
    hidden.hidden = true;
    store.add("/dav/alpha/calendars/paul/prive/", hidden);
    store.add_object("/dav/alpha/calendars/paul/prive/secret.ics", EVENT);
    let mut shared = Node::new(NodeKind::Calendar { id: 9 });
    shared.read_only = true;
    store.add("/dav/alpha/calendars/jean/partage/", shared);
    Arc::new(store)
}

fn prop(names: &str) -> String {
    format!(
        "<d:propfind xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop>{names}</d:prop></d:propfind>"
    )
}

fn sync(token: &str, extra: &str) -> String {
    format!(
        "<d:sync-collection xmlns:d=\"DAV:\"><d:sync-token>{token}</d:sync-token><d:sync-level>1</d:sync-level>{extra}<d:prop><d:getetag/></d:prop></d:sync-collection>"
    )
}

/// Texte entre deux balises.
fn between<'t>(text: &'t str, start: &str, end: &str) -> &'t str {
    let (_, rest) = text.split_once(start).unwrap_or_else(|| panic!("{text}"));
    rest.split_once(end).unwrap().0
}

fn token(reply: &Reply) -> String {
    between(&reply.body, "<d:sync-token>", "</d:sync-token>").to_string()
}

#[test]
fn r1_an_unknown_property_is_absent_and_the_others_are_given() {
    let reply = send(
        &store(),
        "PROPFIND",
        CAL,
        &[("Depth", "0")],
        &prop("<d:displayname/><d:inconnue/><x xmlns=\"urn:x\"/>"),
    );
    assert_eq!(reply.status, 207);
    assert!(reply.body.contains(
        "<d:propstat><d:prop><d:displayname>Travail</d:displayname></d:prop>\
         <d:status>HTTP/1.1 200 OK</d:status></d:propstat>\
         <d:propstat><d:prop><d:inconnue/><x xmlns=\"urn:x\"/></d:prop>\
         <d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>"
    ));
}

#[test]
fn r2_statuses_are_written_word_for_word() {
    let store = store();
    let body = "<d:propertyupdate xmlns:d=\"DAV:\"><d:set><d:prop><impossible xmlns=\"urn:x\"/><b xmlns=\"urn:x\"/></d:prop></d:set></d:propertyupdate>";
    let reply = send(&store, "PROPPATCH", CAL, &[], body);
    assert_eq!(reply.status, 207);
    for text in ["HTTP/1.1 409 Conflict", "HTTP/1.1 424 Failed Dependency"] {
        assert!(reply.body.contains(text), "{}", reply.body);
    }
}

#[test]
fn r6_r7_a_sync_token_is_an_address_and_a_refused_one_says_so() {
    let store = store();
    let reply = send(
        &store,
        "PROPFIND",
        CAL,
        &[("Depth", "0")],
        &prop("<d:sync-token/>"),
    );
    assert!(token(&reply).starts_with(PREFIX));
    for refused in [
        "http://sabre.io/ns/sync/1".to_string(),
        "illisible".to_string(),
        format!("{PREFIX}7-9999"),
        // Celui d'un autre agenda.
        format!("{PREFIX}8-1"),
        format!("{PREFIX}<"),
    ] {
        let body = sync(&refused.replace('<', "&lt;"), "");
        let reply = send(&store, "REPORT", CAL, &[], &body);
        assert_eq!(reply.status, 403, "{refused}");
        assert!(reply
            .body
            .contains("<d:error xmlns:d=\"DAV:\"><d:valid-sync-token/></d:error>"));
    }
}

#[test]
fn r8_a_truncated_answer_says_so_on_the_requested_address() {
    let store = store();
    let limit = "<d:limit><d:nresults>1</d:nresults></d:limit>";
    let first = send(&store, "REPORT", CAL, &[], &sync("", limit));
    assert_eq!(first.status, 207);
    assert!(first.body.contains("a.ics") && !first.body.contains("b.ics"));
    assert!(
        first.body.contains(&format!(
            "<d:response><d:href>{CAL}</d:href><d:status>HTTP/1.1 507 Insufficient Storage</d:status><d:error><d:number-of-matches-within-limits/></d:error></d:response>"
        )),
        "{}",
        first.body
    );
    let second = send(&store, "REPORT", CAL, &[], &sync(&token(&first), limit));
    assert!(second.body.contains("b.ics") && !second.body.contains("a.ics"));
    assert!(!second.body.contains("507"));
    let last = send(&store, "REPORT", CAL, &[], &sync(&token(&second), ""));
    assert!(!last.body.contains("<d:response>"), "{}", last.body);
    assert_eq!(token(&last), token(&second));
}

#[test]
fn r9_a_multiget_answers_for_each_address() {
    let store = filled(MemoryStore::paged(2));
    let mut hrefs = String::new();
    for index in 0..1_200 {
        hrefs.push_str(&format!("<d:href>{CAL}absent-{index}.ics</d:href>"));
    }
    let named = [
        format!("{CAL}a.ics"),
        format!("https://{HOST}{CAL}b.ics"),
        "https://ailleurs.test/a.ics".to_string(),
        "illisible&amp;".to_string(),
        "/dav/alpha/calendars/paul/prive/secret.ics".to_string(),
        format!("{CAL}a.ics"),
    ];
    for href in &named {
        hrefs.push_str(&format!("<d:href>{href}</d:href>"));
    }
    let body = format!("<c:calendar-multiget xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/><c:calendar-data/></d:prop>{hrefs}</c:calendar-multiget>");
    let reply = send(&store, "REPORT", CAL, &[("Depth", "1")], &body);
    assert_eq!(reply.status, 207);
    assert_eq!(reply.body.matches("<d:response>").count(), 1_206);
    assert_eq!(reply.body.matches("404 Not Found").count(), 1_203);
    assert_eq!(reply.body.matches("<cal:calendar-data>").count(), 3);
    assert!(reply
        .body
        .contains("<d:href>https://ailleurs.test/a.ics</d:href>"));
    assert!(reply
        .body
        .contains("BEGIN:VCALENDAR&#13;\nEND:VCALENDAR&#13;\n"));
}

#[test]
fn r10_a_member_created_then_deleted_is_reported_deleted() {
    let store = store();
    let first = token(&send(&store, "REPORT", CAL, &[], &sync("", "")));
    store.add_object(&format!("{CAL}bref.ics"), EVENT);
    store.remove(&format!("{CAL}bref.ics"));
    let reply = send(&store, "REPORT", CAL, &[], &sync(&first, ""));
    assert!(reply.body.contains(&format!(
        "<d:response><d:href>{CAL}bref.ics</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>"
    )));
    // Une première synchronisation n'en parle pas.
    let reply = send(&store, "REPORT", CAL, &[], &sync("", ""));
    assert!(!reply.body.contains("bref.ics"));
}

#[test]
fn r11_an_empty_answer_is_still_an_answer() {
    let reply = send(
        &store(),
        "PROPFIND",
        "/dav/alpha/calendars/jean/partage/",
        &[("Depth", "1"), ("Prefer", "depth-noroot")],
        "",
    );
    assert_eq!(reply.status, 207);
    assert!(reply.body.ends_with("\"/>"), "{}", reply.body);
    assert_eq!(reply.header("preference-applied"), Some("depth-noroot"));
}

#[test]
fn r14_r20_a_put_gives_its_etag_only_if_the_text_was_kept() {
    let store = store();
    let address = format!("{CAL}neuf.ics");
    let reply = send(&store, "PUT", &address, &[("If-None-Match", "*")], EVENT);
    assert_eq!((reply.status, reply.body.as_str()), (201, ""));
    let tag = reply.header("etag").unwrap().to_string();
    let read = send(&store, "GET", &address, &[], "");
    assert_eq!((read.status, read.body.as_str()), (200, EVENT));
    assert_eq!(read.header("etag"), Some(tag.as_str()));
    assert_eq!(
        read.header("content-type"),
        Some("text/calendar; charset=utf-8")
    );

    let reply = send(
        &store,
        "PUT",
        &address,
        &[("If-Match", &tag)],
        "sans fin de ligne",
    );
    assert_eq!((reply.status, reply.header("etag")), (204, None));
    // L'ancien `ETag` ne vaut plus rien.
    let reply = send(&store, "PUT", &address, &[("If-Match", &tag)], EVENT);
    assert_eq!(reply.status, 412);
    let reply = send(&store, "PUT", &address, &[("If-None-Match", "*")], EVENT);
    assert_eq!(reply.status, 412);
    assert_eq!(store.text(&address).unwrap(), "sans fin de ligne\n");
    for (address, headers, status) in [
        (address.as_str(), [("Content-Range", "bytes 0-1/9")], 400),
        (CAL, [("Accept", "*/*")], 405),
        (
            "/dav/alpha/calendars/jean/absent/a.ics",
            [("Accept", "*/*")],
            409,
        ),
        (
            "/dav/alpha/calendars/paul/prive/a.ics",
            [("Accept", "*/*")],
            409,
        ),
    ] {
        assert_eq!(
            send(&store, "PUT", address, &headers, EVENT).status,
            status,
            "{address}"
        );
    }
}

#[test]
fn r21_people_are_searched_in_one_organisation_and_bounded() {
    let store = store();
    let search = |text: &str, extra: &str| {
        format!("<d:principal-property-search xmlns:d=\"DAV:\">{extra}<d:property-search><d:prop><d:displayname/></d:prop><d:match>{text}</d:match></d:property-search><d:prop><d:displayname/></d:prop></d:principal-property-search>")
    };
    let people = "/dav/alpha/principals/";
    let reply = send(
        &store,
        "REPORT",
        people,
        &[("Depth", "0")],
        &search("essai", ""),
    );
    assert_eq!(reply.status, 207);
    assert!(reply.body.contains("Jean Essai") && reply.body.contains("Paul Essai"));
    assert!(!reply.body.contains("Léa"));
    // Depuis une autre adresse : seulement si la recherche porte sur toutes les personnes.
    let everywhere = "<d:apply-to-principal-collection-set/>";
    assert_eq!(
        send(&store, "REPORT", ME, &[], &search("jean", everywhere)).status,
        207
    );
    let reply = send(&store, "REPORT", ME, &[], &search("jean", ""));
    assert!(reply.status == 403 && reply.body.contains("supported-report"));
    for index in 0..100 {
        let address = format!("{people}p{index}/");
        store.add(&address, Node::new(NodeKind::Principal).named("Essai"));
    }
    let reply = send(&store, "REPORT", people, &[], &search("essai", ""));
    assert_eq!(reply.status, 403);
    assert!(reply.body.contains("number-of-matches-within-limits"));

    let set = "<d:principal-search-property-set xmlns:d=\"DAV:\"/>";
    let reply = send(&store, "REPORT", people, &[], set);
    assert_eq!(reply.status, 200);
    assert!(reply.body.contains(
        "<d:principal-search-property><d:prop><d:displayname/></d:prop><d:description>Nom</d:description></d:principal-search-property>"
    ));
}

#[test]
fn r22_an_unknown_property_is_kept_as_received() {
    let store = store();
    let card = "<cs:me-card xmlns:cs=\"http://calendarserver.org/ns/\"><d:href xmlns:d=\"DAV:\">/moi.vcf</d:href></cs:me-card>";
    let title = "<t xmlns=\"urn:x\" xml:lang=\"fr\">été &amp; hiver</t>";
    let body = format!("<d:propertyupdate xmlns:d=\"DAV:\"><d:set><d:prop>{card}{title}</d:prop></d:set></d:propertyupdate>");
    let reply = send(
        &store,
        "PROPPATCH",
        HOME,
        &[("Prefer", "return=minimal")],
        &body,
    );
    assert_eq!((reply.status, reply.body.as_str()), (204, ""));
    assert_eq!(reply.header("preference-applied"), Some("return=minimal"));
    let names = "<x:me-card xmlns:x=\"http://calendarserver.org/ns/\"/><t xmlns=\"urn:x\"/>";
    let reply = send(&store, "PROPFIND", HOME, &[("Depth", "0")], &prop(names));
    assert!(reply.body.contains("<cs:me-card"), "{}", reply.body);
    assert!(reply
        .body
        .contains("<d:href>/moi.vcf</d:href></cs:me-card>"));
    assert!(
        reply.body.contains("xml:lang=\"fr\">été &amp; hiver</t>"),
        "{}",
        reply.body
    );
    // `allprop` la rend, `propname` la nomme, `remove` la retire.
    assert!(send(&store, "PROPFIND", HOME, &[("Depth", "0")], "")
        .body
        .contains("hiver"));
    let body = "<d:propertyupdate xmlns:d=\"DAV:\"><d:remove><d:prop><t xmlns=\"urn:x\"/></d:prop></d:remove></d:propertyupdate>";
    let reply = send(&store, "PROPPATCH", HOME, &[], body);
    assert!(reply.status == 207 && reply.body.contains("200 OK"));
    assert!(!send(&store, "PROPFIND", HOME, &[("Depth", "0")], "")
        .body
        .contains("hiver"));
}

#[test]
fn protected_properties_and_acl_are_refused() {
    let store = store();
    let body = "<d:propertyupdate xmlns:d=\"DAV:\"><d:set><d:prop><d:getetag>x</d:getetag><d:displayname>Autre</d:displayname></d:prop></d:set></d:propertyupdate>";
    let reply = send(&store, "PROPPATCH", CAL, &[], body);
    assert_eq!(reply.status, 207);
    assert!(reply.body.contains("<d:prop><d:getetag/></d:prop><d:status>HTTP/1.1 403 Forbidden</d:status><d:error><d:cannot-modify-protected-property/></d:error>"));
    assert!(reply.body.contains(
        "<d:prop><d:displayname/></d:prop><d:status>HTTP/1.1 424 Failed Dependency</d:status>"
    ));
    let names = prop("<d:displayname/>");
    assert!(send(&store, "PROPFIND", CAL, &[("Depth", "0")], &names)
        .body
        .contains("Travail"));
    assert_eq!(send(&store, "ACL", CAL, &[], "").status, 403);
    let reply = send(&store, "LOCK", CAL, &[], "");
    assert_eq!(reply.status, 405);
    assert!(!reply.header("allow").unwrap().contains("LOCK"));
    let acl = "<d:acl-principal-prop-set xmlns:d=\"DAV:\"><d:prop/></d:acl-principal-prop-set>";
    let reply = send(&store, "REPORT", CAL, &[], acl);
    assert!(
        reply.status == 403 && reply.body.contains("<d:read-acl/>"),
        "{}",
        reply.body
    );
}

#[test]
fn depth_infinity_is_refused_where_there_are_collections() {
    let store = store();
    for (address, depth, status, responses) in [
        (HOME, None, 403, 0),
        (HOME, Some("infinity"), 403, 0),
        (HOME, Some("1"), 207, 3),
        (HOME, Some("0"), 207, 1),
        (CAL, None, 207, 3),
        (CAL, Some("infinity"), 207, 3),
        (ME, Some("infinity"), 207, 1),
    ] {
        let headers: Vec<_> = depth.map(|depth| ("Depth", depth)).into_iter().collect();
        let reply = send(&store, "PROPFIND", address, &headers, "");
        let found = reply.body.matches("<d:response>").count();
        assert_eq!(
            (reply.status, found),
            (status, responses),
            "{address} {depth:?}"
        );
        assert_eq!(status == 403, reply.body.contains("propfind-finite-depth"));
    }
    let infinite = sync("", "").replace(">1<", ">infinite<");
    let reply = send(&store, "REPORT", CAL, &[], &infinite);
    assert!(reply.status == 403 && reply.body.contains("sync-traversal-supported"));
    // `sync-level` l'emporte sur `Depth` (Thunderbird écrit les deux) ; sans aucun des deux, refus
    let deep = [("Depth", "1")];
    let reply = send(&store, "REPORT", CAL, &deep, &sync("", ""));
    assert_eq!(reply.status, 207);
    let reply = send(&store, "REPORT", CAL, &deep, &infinite);
    assert_eq!(reply.status, 403);
    let bare = sync("", "").replace("<d:sync-level>1</d:sync-level>", "");
    assert_ne!(bare, sync("", ""));
    assert_eq!(send(&store, "REPORT", CAL, &[], &bare).status, 400);
}

#[test]
fn a_person_reads_what_the_engine_computes() {
    let store = store();
    let names = prop("<d:resourcetype/><d:current-user-principal/><d:principal-URL/><d:principal-collection-set/><d:current-user-privilege-set/><d:supported-report-set/><c:calendar-home-set/>");
    let reply = send(&store, "PROPFIND", ME, &[("Depth", "0")], &names);
    for text in [
        "<d:resourcetype><d:principal/></d:resourcetype>".to_string(),
        format!("<d:current-user-principal><d:href>{ME}</d:href></d:current-user-principal>"),
        format!("<d:principal-URL><d:href>{ME}</d:href></d:principal-URL>"),
        "<d:principal-collection-set><d:href>/dav/alpha/principals/</d:href></d:principal-collection-set>".to_string(),
        format!("<cal:calendar-home-set><d:href>{HOME}</d:href></cal:calendar-home-set>"),
        "<d:supported-report><d:report><d:expand-property/></d:report></d:supported-report>".to_string(),
    ] {
        assert!(reply.body.contains(&text), "{text}\n{}", reply.body);
    }
    let names = prop("<d:resourcetype/><d:current-user-privilege-set/><d:supported-report-set/><cs:getctag xmlns:cs=\"http://calendarserver.org/ns/\"/><d:getcontentlength/><d:getlastmodified/>");
    let own = send(&store, "PROPFIND", CAL, &[("Depth", "0")], &names).body;
    assert!(own.contains("<d:resourcetype><d:collection/><cal:calendar/></d:resourcetype>"));
    for name in [
        "read",
        "write",
        "write-content",
        "write-properties",
        "bind",
        "unbind",
    ] {
        let text = format!("<d:privilege><d:{name}/></d:privilege>");
        assert!(own.contains(&text), "{name}");
    }
    assert!(own.contains("<cal:read-free-busy/>") && own.contains("<d:sync-collection/>"));
    assert!(own.contains(&format!("ns/\">{PREFIX}7-")), "{own}");
    let shared = "/dav/alpha/calendars/jean/partage/";
    let shared = send(&store, "PROPFIND", shared, &[("Depth", "0")], &names).body;
    assert!(shared.contains("<d:read/>") && !shared.contains("<d:write"));
    let object = send(
        &store,
        "PROPFIND",
        &format!("{CAL}a.ics"),
        &[("Depth", "0")],
        "",
    )
    .body;
    assert!(object.contains("<d:resourcetype/>"), "{object}");
    assert!(
        object.contains("<d:getcontentlength>32</d:getcontentlength>"),
        "{object}"
    );
    assert!(!object.contains("calendar-data"));
    let propname = "<propfind xmlns=\"DAV:\"><propname/></propfind>";
    let object = send(
        &store,
        "PROPFIND",
        &format!("{CAL}a.ics"),
        &[("Depth", "0")],
        propname,
    )
    .body;
    // Le texte n'est pas une propriété (RFC 4791 §9.6)
    assert!(object.contains("<d:getetag/>") && !object.contains("calendar-data"));
}

#[test]
fn copies_moves_and_deletions_follow_the_standard() {
    let store = store();
    let a = format!("{CAL}a.ics");
    let b = format!("{CAL}b.ics");
    let c = format!("{CAL}c.ics");
    let to = |address: &str| format!("https://{HOST}{address}");
    let (to_b, to_c) = (to(&b), to(&c));
    let run = |method: &str, from: &str, headers: &[(&str, &str)]| {
        send(&store, method, from, headers, "").status
    };
    assert_eq!(run("COPY", &a, &[("Destination", &to_c)]), 201);
    assert_eq!(run("COPY", &a, &[("Destination", &to_c)]), 204);
    assert_eq!(
        run("COPY", &a, &[("Destination", &to_c), ("Overwrite", "F")]),
        412
    );
    assert_eq!(
        run("MOVE", &a, &[("Destination", &to_b), ("Overwrite", "F")]),
        412
    );
    assert_eq!(
        run("MOVE", &a, &[("Destination", &to_b), ("Depth", "0")]),
        400
    );
    assert_eq!(
        run("COPY", &a, &[("Destination", &to_b), ("Depth", "1")]),
        400
    );
    assert_eq!(run("COPY", &a, &[]), 400);
    assert_eq!(run("COPY", &a, &[("Destination", &to(&a))]), 403);
    let inside = to("/dav/alpha/calendars/jean/pro/dedans/");
    assert_eq!(run("COPY", CAL, &[("Destination", &inside)]), 403);
    assert_eq!(run("MOVE", &a, &[("Destination", &to_b)]), 204);
    assert_eq!(run("GET", &a, &[]), 404);
    assert_eq!(run("MOVE", &a, &[("Destination", &to_b)]), 404);
    let absent = to("/dav/alpha/calendars/jean/absent/a.ics");
    assert_eq!(run("COPY", &b, &[("Destination", &absent)]), 409);
    // Collection sans ses membres, puis avec eux.
    let copy = "/dav/alpha/calendars/jean/copie/";
    let to_copy = to(copy);
    assert_eq!(
        run("COPY", CAL, &[("Destination", &to_copy), ("Depth", "0")]),
        201
    );
    assert!(store.members_of(copy).is_empty());
    assert_eq!(run("COPY", CAL, &[("Destination", &to_copy)]), 204);
    assert_eq!(store.members_of(copy).len(), 2);
    assert_eq!(run("DELETE", copy, &[]), 204);
    assert_eq!(run("DELETE", copy, &[]), 404);
    assert_eq!(run("GET", HOME, &[]), 405);
    assert_eq!(run("HEAD", CAL, &[]), 200);
    assert_eq!(run("DELETE", ME, &[]), 405);
    let shared = "/dav/alpha/calendars/jean/partage/a.ics";
    let reply = send(&store, "PUT", shared, &[], EVENT);
    assert_eq!(reply.status, 403);
    assert!(reply.body.contains("<d:need-privileges><d:resource><d:href>/dav/alpha/calendars/jean/partage/</d:href><d:privilege><d:bind/></d:privilege></d:resource></d:need-privileges>"));
}

#[test]
fn a_write_judged_on_an_old_state_is_judged_again() {
    let store = store();
    let address = format!("{CAL}a.ics");
    let tag = send(&store, "HEAD", &address, &[], "");
    let tag = tag.header("etag").unwrap().to_string();
    // Un autre téléphone écrit entre la lecture de l'`ETag` et l'écriture.
    store.rival(&address, "autre\n");
    assert_eq!(
        send(&store, "PUT", &address, &[("If-Match", &tag)], EVENT).status,
        412
    );
    assert_eq!(store.text(&address).unwrap(), "autre\n");
    // La condition tient encore après le changement : écrit au second essai.
    store.rival(&address, "encore\n");
    assert_eq!(
        send(&store, "PUT", &address, &[("If-Match", "*")], EVENT).status,
        204
    );
    // Création concurrente.
    let new = format!("{CAL}neuf.ics");
    store.rival(&new, "autre\n");
    assert_eq!(
        send(&store, "PUT", &new, &[("If-None-Match", "*")], EVENT).status,
        412
    );
    assert_eq!(store.text(&new).unwrap(), "autre\n");
    // Un changement sans fin finit par un refus, jamais par une écriture à tort.
    for _ in 0..3 {
        store.rival(&new, "toujours\n");
    }
    assert_eq!(
        send(&store, "PUT", &new, &[("If-Match", "*")], EVENT).status,
        412
    );
    assert_eq!(store.text(&new).unwrap(), "toujours\n");
}

/// Une collection n'a pas d'`ETag` : c'est sa date que le magasin recontrôle.
#[test]
fn a_date_condition_holds_until_the_write() {
    let store = store();
    let find = prop("<d:getlastmodified/>");
    let reply = send(&store, "PROPFIND", CAL, &[("Depth", "0")], &find);
    let (_, date) = reply.body.split_once("<d:getlastmodified>").unwrap();
    let (date, _) = date.split_once('<').unwrap();
    let rival = || Node::new(NodeKind::Calendar { id: 7 }).named("Autre");
    let patch = "<d:propertyupdate xmlns:d=\"DAV:\"><d:set><d:prop><d:displayname>x</d:displayname></d:prop></d:set></d:propertyupdate>";
    for (method, body) in [("PROPPATCH", patch), ("DELETE", "")] {
        store.rival_node(CAL, rival());
        let condition = [("If-Unmodified-Since", date)];
        let reply = send(&store, method, CAL, &condition, body);
        assert_eq!(reply.status, 412, "{method}");
    }
    let reply = send(
        &store,
        "PROPFIND",
        CAL,
        &[("Depth", "0")],
        &prop("<d:displayname/>"),
    );
    assert!(reply.body.contains("Autre"));
}

/// Page des personnes trouvées : réservée avant d'être lue, et bornée en octets.
#[test]
fn a_search_reserves_its_page_and_stops_at_its_weight() {
    let store = store();
    let people = "/dav/alpha/principals/";
    let search = "<d:principal-property-search xmlns:d=\"DAV:\"><d:property-search><d:prop><d:displayname/></d:prop><d:match>essai</d:match></d:property-search><d:prop><d:displayname/></d:prop></d:principal-property-search>";
    let mut small = Budget {
        limit: DavResource::MAX_WEIGHT,
        held: 0,
    };
    let refused = try_send(&store, "REPORT", people, &[], search, &mut small);
    assert_eq!(refused.err(), Some(DavFailure::Memory));
    let long = format!("Essai {}", "x".repeat(64 * 1024));
    for index in 0..30 {
        let address = format!("{people}p{index}/");
        store.add(&address, Node::new(NodeKind::Principal).named(&long));
    }
    let reply = send(&store, "REPORT", people, &[], search);
    assert_eq!(reply.status, 403);
    assert!(reply.body.contains("number-of-matches-within-limits"));
}

/// Ressource d'un autre et ressource inventée : réponses comparées en entier.
#[test]
fn an_invisible_resource_answers_exactly_like_an_absent_one() {
    let store = store();
    let own = format!("{CAL}a.ics");
    let multiget = |address: &str| {
        format!("<c:calendar-multiget xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/></d:prop><d:href>{address}</d:href></c:calendar-multiget>")
    };
    let report = |_: &str| sync("", "");
    let find = |_: &str| prop("<d:getetag/>");
    let patch = |_: &str| {
        "<d:propertyupdate xmlns:d=\"DAV:\"><d:set><d:prop><d:displayname>x</d:displayname></d:prop></d:set></d:propertyupdate>".to_string()
    };
    let guard = |_: &str| {
        "<d:propertyupdate xmlns:d=\"DAV:\"><d:set><d:prop><d:getetag>x</d:getetag></d:prop></d:set></d:propertyupdate>".to_string()
    };
    let empty = |_: &str| String::new();
    let event = |_: &str| EVENT.to_string();
    type Pairs<'p> = &'p [(&'p str, &'p str)];
    type Body<'b> = &'b dyn Fn(&str) -> String;
    let direct: &[(&str, Pairs, Body)] = &[
        ("PROPFIND", &[("Depth", "0")], &find),
        ("PROPFIND", &[("Depth", "1")], &empty),
        ("PROPFIND", &[], &empty),
        ("PROPFIND", &[("If", "([\"e1\"])")], &empty),
        ("REPORT", &[], &report),
        ("REPORT", &[], &multiget),
        ("PROPPATCH", &[], &patch),
        ("PROPPATCH", &[], &guard),
        ("PROPPATCH", &[("If-Match", "*")], &patch),
        ("GET", &[], &empty),
        ("GET", &[("If-None-Match", "*")], &empty),
        ("GET", &[("If-Match", "\"e1\"")], &empty),
        ("HEAD", &[], &empty),
        ("PUT", &[], &event),
        ("PUT", &[("If-Match", "*")], &event),
        ("PUT", &[("If-None-Match", "*")], &event),
        (
            "PUT",
            &[("If-Unmodified-Since", "Sun, 06 Nov 1994 08:49:37 GMT")],
            &event,
        ),
        ("DELETE", &[], &empty),
        ("DELETE", &[("If-Match", "*")], &empty),
        ("MKCOL", &[], &empty),
        (
            "COPY",
            &[("Destination", "/dav/alpha/calendars/jean/pro/z.ics")],
            &empty,
        ),
        (
            "MOVE",
            &[("Destination", "/dav/alpha/calendars/jean/pro/z.ics")],
            &empty,
        ),
        ("LOCK", &[], &empty),
        ("ACL", &[], &empty),
    ];
    // Même longueur : l'adresse elle-même ne change rien d'autre dans la réponse.
    let pairs = [
        (
            "/dav/alpha/calendars/paul/prive/",
            "/dav/alpha/calendars/paul/vide_/",
        ),
        (
            "/dav/alpha/calendars/paul/prive/secret.ics",
            "/dav/alpha/calendars/paul/prive/invent.ics",
        ),
        (
            "/dav/alpha/calendars/paul/prive/secret.ics",
            "/dav/alpha/calendars/paul/vide_/secret.ics",
        ),
    ];
    for (hidden, absent) in pairs {
        let same = |hidden_reply: Reply, absent_reply: Reply, what: &str| {
            let text = absent_reply.body.replace(absent, hidden);
            let absent_reply = Reply {
                body: text,
                ..absent_reply
            };
            assert_eq!(hidden_reply, absent_reply, "{what} {hidden}");
            assert!(hidden_reply.status != 500);
        };
        for (method, headers, body) in direct {
            // `MKCOL` et `PUT` à la place de l'agenda lui-même : son dossier est modifiable, le
            // refus se voit donc ; un magasin réel ne range rien d'invisible à cet endroit.
            if matches!(*method, "MKCOL" | "PUT") && hidden.ends_with("prive/") {
                continue;
            }
            same(
                send(&store, method, hidden, headers, &body(hidden)),
                send(&store, method, absent, headers, &body(absent)),
                method,
            );
        }
        // Nommée par `If`, par `Destination`, par une lecture groupée et par `expand-property`.
        for condition in [
            "([\"e1\"])",
            "(Not [\"e1\"])",
            &format!("(<{PREFIX}8-1>)"),
            "(<opaquelocktoken:x>)",
        ] {
            for method in ["PUT", "GET", "DELETE", "PROPFIND", "MOVE"] {
                let run = |target: &str| {
                    let condition = format!("<{target}> {condition}");
                    let store = self::store();
                    let headers = [
                        ("If", condition.as_str()),
                        ("Depth", "infinity"),
                        ("Destination", "/dav/alpha/calendars/jean/pro/z.ics"),
                    ];
                    send(
                        &store,
                        method,
                        &own,
                        &headers,
                        if method == "PUT" { EVENT } else { "" },
                    )
                };
                same(
                    run(hidden),
                    run(absent),
                    &format!("{method} If {condition}"),
                );
            }
        }
        if !hidden.ends_with('/') {
            for method in ["COPY", "MOVE"] {
                for overwrite in ["T", "F"] {
                    let run = |target: &str| {
                        send(
                            &store,
                            method,
                            &own,
                            &[("Destination", target), ("Overwrite", overwrite)],
                            "",
                        )
                    };
                    same(run(hidden), run(absent), &format!("{method} Destination"));
                }
            }
        }
        same(
            send(&store, "REPORT", CAL, &[], &multiget(hidden)),
            send(&store, "REPORT", CAL, &[], &multiget(absent)),
            "calendar-multiget",
        );
        let expand = "<d:expand-property xmlns:d=\"DAV:\"><d:property name=\"calendar-home-set\" namespace=\"urn:ietf:params:xml:ns:caldav\"><d:property name=\"getetag\"/></d:property></d:expand-property>";
        let run = |target: &str| {
            store.edit(ME, |node| node.addresses[0].1 = vec![target.to_string()]);
            send(&store, "REPORT", ME, &[], expand)
        };
        same(run(hidden), run(absent), "expand-property");
        // `principal-match` et listes : rien ne la montre.
        let list = send(
            &store,
            "PROPFIND",
            "/dav/alpha/calendars/paul/",
            &[("Depth", "1")],
            "",
        );
        assert!(list.status == 207 && !list.body.contains("prive"));
    }
}

#[test]
fn memory_is_asked_for_before_reading() {
    let store = store();
    let list = |limit| {
        let mut budget = Budget { limit, held: 0 };
        let done = try_send(&store, "PROPFIND", CAL, &[("Depth", "1")], "", &mut budget);
        (done.map(|reply| reply.status), budget.held)
    };
    assert_eq!(list(1 << 20).0, Err(lyxal_dav::webdav::DavFailure::Memory));
    // Assez pour la collection, pas pour ses membres.
    assert_eq!(
        list(1_400_000).0,
        Err(lyxal_dav::webdav::DavFailure::Memory)
    );
    let (status, held) = list(4 << 20);
    assert_eq!(status, Ok(207));
    assert!(held < 2 << 20, "{held}");
    // Un objet de 1 Mio fait des seuls caractères à remplacer : la place de son texte écrit est
    // demandée avant de l'écrire.
    let address = format!("{CAL}lourd.ics");
    store.add_object(&address, &"&".repeat(1 << 20));
    let body = format!("<c:calendar-multiget xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><c:calendar-data/></d:prop><d:href>{address}</d:href></c:calendar-multiget>");
    let mut budget = Budget::unlimited();
    let reply = try_send(&store, "REPORT", CAL, &[], &body, &mut budget).unwrap();
    assert!(
        reply.body.len() > 5 << 20 && budget.held > 6 << 20,
        "{}",
        budget.held
    );
}

/// Trouvé par le fuzzing : `COPY` remplaçait un agenda que la personne ne voyait pas.
#[test]
fn nothing_invisible_is_replaced_or_deleted() {
    let store = MemoryStore::new();
    store.add("/dav/a/", Node::new(NodeKind::Calendar { id: 1 }));
    store.add_object("/dav/a/x.ics", "x\n");
    let mut hidden = Node::new(NodeKind::Calendar { id: 2 });
    hidden.hidden = true;
    store.add("/dav/d/cache/", hidden);
    store.add_object("/dav/d/cache/s.ics", "s\n");
    let store = Arc::new(store);
    let onto = |to| [("Destination", to)];
    for (method, address, headers) in [
        ("COPY", "/dav/a/", onto("/dav/d/cache/")),
        ("MOVE", "/dav/a/", onto("/dav/d/")),
        ("MOVE", "/dav/d/", onto("/dav/e/")),
        ("DELETE", "/dav/d/", onto("/dav/d/")),
        ("MKCOL", "/dav/d/cache/", onto("/dav/d/")),
    ] {
        let reply = send(&store, method, address, &headers, "");
        assert_eq!(reply.status, 403, "{method} {address}");
    }
    assert!(store.text("/dav/d/cache/s.ics").is_some() && store.text("/dav/a/x.ics").is_some());
}
