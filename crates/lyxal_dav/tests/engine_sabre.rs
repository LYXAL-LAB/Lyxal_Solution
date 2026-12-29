// SPDX-License-Identifier: AGPL-3.0-only
//
// Cas de sabre/dav (BSD-3-Clause ; voir SOURCES.md) : ServerPreconditionsTest, ServerMKCOLTest,
// Sync/PluginTest, DAVACL/ExpandPropertiesTest, PrincipalPropertySearchTest et PrincipalMatchTest.

//! Cas de sabre/dav transposés. Là où la norme veut autre chose, l'essai le dit.

mod support;

use lyxal_dav::xml::{XmlName, XmlNamespace};
use std::sync::Arc;
use support::{
    client::{send, Reply, ME, PREFIX},
    memory_store::{MemoryStore, Node, NodeKind},
};

const FOO: &str = "/dav/foo";

fn store() -> Arc<MemoryStore> {
    let store = MemoryStore::new();
    store.add_object(FOO, "abc\n");
    Arc::new(store)
}

fn status(method: &str, address: &str, header: (&str, &str)) -> u16 {
    send(&store(), method, address, &[header], "").status
}

#[test]
fn preconditions() {
    // `ETag` du magasin d'essai : `"e2"` ; date : 14 novembre 2023, 22:13:22 UTC.
    // RFC 9110 §13.2.1 : une condition ne compte pas si la réponse serait déjà un refus. sabre/dav
    // répond `412`.
    assert_eq!(status("GET", "/dav/bar", ("If-Match", "*")), 404);
    assert_eq!(status("PUT", "/dav/bar", ("If-Match", "*")), 412);
    assert_eq!(status("GET", FOO, ("If-Match", "*")), 200);
    // Sans guillemets : illisible, `400` ; `412` pour sabre/dav.
    assert_eq!(status("GET", FOO, ("If-Match", "1234")), 400);
    assert_eq!(status("GET", FOO, ("If-Match", "\"1234\"")), 412);
    assert_eq!(status("GET", FOO, ("If-Match", "\"e2\"")), 200);
    assert_eq!(status("GET", FOO, ("If-Match", "\\\"e2\\\"")), 200);
    assert_eq!(
        status("GET", FOO, ("If-Match", "\"hellothere\", \"e2\"")),
        200
    );
    assert_eq!(status("PUT", "/dav/bar", ("If-None-Match", "*")), 201);
    assert_eq!(status("PUT", FOO, ("If-None-Match", "*")), 412);
    assert_eq!(status("PUT", FOO, ("If-None-Match", "\"1234\"")), 204);
    assert_eq!(
        status("PUT", FOO, ("If-None-Match", "\"1234\", \"5678\"")),
        204
    );
    assert_eq!(status("PUT", FOO, ("If-None-Match", "\"e2\"")), 412);
    assert_eq!(
        status("PUT", FOO, ("If-None-Match", "\"1234\", \"e2\"")),
        412
    );
    let reply = send(&store(), "GET", FOO, &[("If-None-Match", "\"e2\"")], "");
    assert_eq!((reply.status, reply.body.as_str()), (304, ""));
    assert_eq!(reply.headers, [("etag", "\"e2\"".to_string())]);

    let (before, after) = (
        "Tue, 06 Nov 1984 08:49:37 GMT",
        "Fri, 06 Nov 2043 08:49:37 GMT",
    );
    let same = "Tue, 14 Nov 2023 22:13:22 GMT";
    assert_eq!(status("GET", FOO, ("If-Modified-Since", after)), 304);
    assert_eq!(status("GET", FOO, ("If-Modified-Since", same)), 304);
    assert_eq!(status("GET", FOO, ("If-Modified-Since", before)), 200);
    assert_eq!(status("PUT", FOO, ("If-Modified-Since", after)), 204);
    assert_eq!(status("GET", FOO, ("If-Unmodified-Since", after)), 200);
    assert_eq!(status("GET", FOO, ("If-Unmodified-Since", same)), 200);
    assert_eq!(status("GET", FOO, ("If-Unmodified-Since", before)), 412);
    assert_eq!(status("DELETE", FOO, ("If-Unmodified-Since", before)), 412);
    for invalid in [
        "Your mother",
        "Sun, 06 Nov 1984 08:49:37 EST",
        "Sun, 06 Nov 1984 08:49:37 CET",
    ] {
        assert_eq!(status("GET", FOO, ("If-Modified-Since", invalid)), 200);
        assert_eq!(status("GET", FOO, ("If-Unmodified-Since", invalid)), 200);
    }
    // `If-None-Match` et `If-Match` l'emportent sur les dates.
    let both = [("If-None-Match", "\"autre\""), ("If-Modified-Since", after)];
    assert_eq!(send(&store(), "GET", FOO, &both, "").status, 200);
    let both = [("If-Match", "\"e2\""), ("If-Unmodified-Since", before)];
    assert_eq!(send(&store(), "GET", FOO, &both, "").status, 200);
}

fn mkcol(store: &Arc<MemoryStore>, address: &str, body: &str) -> Reply {
    let headers = [("Content-Type", "application/xml")];
    send(store, "MKCOL", address, &headers, body)
}

fn wanted(kinds: &str, others: &str) -> String {
    format!("<?xml version=\"1.0\"?>\n<mkcol xmlns=\"DAV:\">\n  <set>\n    <prop>\n        <resourcetype>{kinds}</resourcetype>{others}\n    </prop>\n  </set>\n</mkcol>")
}

/// RFC 4791 §4.2 : aucun agenda dans un agenda, créé, copié ou déplacé.
#[test]
fn a_calendar_holds_no_collection() {
    let store = MemoryStore::new();
    store.add("/dav/alpha/cal/", Node::new(NodeKind::Calendar { id: 1 }));
    store.add("/dav/alpha/cal2/", Node::new(NodeKind::Calendar { id: 2 }));
    let store = Arc::new(store);
    let inside = "/dav/alpha/cal/b/";
    let to = [("Destination", inside)];
    for (method, path, headers) in [
        ("MKCALENDAR", inside, &[][..]),
        ("MKCOL", inside, &[]),
        ("COPY", "/dav/alpha/cal2/", &to),
        ("MOVE", "/dav/alpha/cal2/", &to),
    ] {
        let reply = send(&store, method, path, headers, "");
        assert_eq!(reply.status, 403, "{method}");
        assert!(reply.body.contains("calendar-collection-location-ok"));
    }
}

#[test]
fn collections_are_created_whole_or_not_at_all() {
    let store = store();
    let reply = send(&store, "MKCOL", "/dav/testcol", &[], "");
    assert_eq!((reply.status, reply.body.as_str()), (201, ""));
    assert_eq!(send(&store, "GET", "/dav/testcol/", &[], "").status, 405);
    // Corps d'un autre type.
    let headers = [("Content-Type", "text/plain")];
    assert_eq!(
        send(&store, "MKCOL", "/dav/a", &headers, "Hello").status,
        415
    );
    assert_eq!(mkcol(&store, "/dav/a", "Hello").status, 400);
    assert_eq!(
        mkcol(&store, "/dav/a", "<?xml version=\"1.0\"?><html></html>").status,
        400
    );
    let untyped =
        "<mkcol xmlns=\"DAV:\"><set><prop><displayname>x</displayname></prop></set></mkcol>";
    assert_eq!(mkcol(&store, "/dav/a", untyped).status, 400);
    // Types inconnus : `403` et `mkcol-response`.
    let kinds = "<collection/><blabla/>";
    let reply = mkcol(
        &store,
        "/dav/a",
        &wanted(kinds, "<displayname>x</displayname>"),
    );
    assert_eq!(reply.status, 403);
    assert!(reply.body.contains("<d:mkcol-response"), "{}", reply.body);
    assert!(reply.body.contains("<d:prop><d:resourcetype/></d:prop><d:status>HTTP/1.1 403 Forbidden</d:status><d:error><d:valid-resourcetype/></d:error>"));
    assert!(reply.body.contains(
        "<d:prop><d:displayname/></d:prop><d:status>HTTP/1.1 424 Failed Dependency</d:status>"
    ));
    assert_eq!(
        mkcol(&store, "/dav/a", &wanted("<blabla/>", "")).status,
        403
    );
    let reply = mkcol(
        &store,
        "/dav/a",
        &wanted("<collection/>", "<getetag>x</getetag>"),
    );
    assert!(reply.status == 403 && reply.body.contains("cannot-modify-protected-property"));
    let refused = "<x:impossible xmlns:x=\"urn:x\"/>";
    let reply = mkcol(&store, "/dav/a", &wanted("<collection/>", refused));
    assert!(reply.status == 403 && reply.body.contains("409 Conflict"));
    assert_eq!(send(&store, "GET", "/dav/a", &[], "").status, 404);
    // Accepté.
    let calendar = "<collection/><calendar xmlns=\"urn:ietf:params:xml:ns:caldav\"/>";
    let named = "<displayname>  Agenda  </displayname>";
    assert_eq!(
        mkcol(&store, "/dav/a", &wanted(calendar, named)).status,
        201
    );
    let reply = send(&store, "PROPFIND", "/dav/a/", &[("Depth", "0")], "");
    assert!(reply.body.contains("<cal:calendar/>") && reply.body.contains(">  Agenda  <"));

    // Sans parent, parent qui n'est pas une collection, adresse déjà prise.
    assert_eq!(
        send(&store, "MKCOL", "/dav/noparent/a", &[], "").status,
        409
    );
    assert_eq!(send(&store, "MKCOL", "/dav/foo/a", &[], "").status, 409);
    let reply = send(&store, "MKCOL", FOO, &[], "");
    assert_eq!(reply.status, 405);
    assert!(reply.header("allow").unwrap().contains("PUT"));
}

const COLL: &str = "/dav/coll/";

fn synced() -> Arc<MemoryStore> {
    let store = MemoryStore::new();
    store.add(COLL, Node::new(NodeKind::Calendar { id: 5 }));
    for index in 1..4 {
        store.add_object(&format!("{COLL}file{index}.txt"), "foo\n");
    }
    store.add_object("/dav/plain/file.txt", "foo\n");
    Arc::new(store)
}

fn report(store: &Arc<MemoryStore>, address: &str, headers: &[(&str, &str)], inner: &str) -> Reply {
    let body = format!("<?xml version=\"1.0\" encoding=\"utf-8\" ?><D:sync-collection xmlns:D=\"DAV:\">{inner}</D:sync-collection>");
    send(store, "REPORT", address, headers, &body)
}

#[test]
fn synchronisation() {
    let store = synced();
    let first =
        "<D:sync-token/><D:sync-level>1</D:sync-level><D:prop><D:getcontentlength/></D:prop>";
    let reply = report(&store, COLL, &[], first);
    assert_eq!(reply.status, 207);
    assert_eq!(reply.body.matches("<d:getcontentlength>4<").count(), 3);
    let token = reply.body.split("<d:sync-token>").nth(1).unwrap();
    let token = token.split('<').next().unwrap().to_string();
    store.add_object(&format!("{COLL}file1.txt"), "autre\n");
    store.remove(&format!("{COLL}file2.txt"));
    let next = format!("<D:sync-token>{token}</D:sync-token><D:sync-level>1</D:sync-level><D:prop><D:getcontentlength/></D:prop>");
    let reply = report(&store, COLL, &[], &next);
    assert!(reply.body.contains("<d:getcontentlength>6<") && !reply.body.contains("file3"));
    assert!(reply.body.contains(
        "<d:href>/dav/coll/file2.txt</d:href><d:status>HTTP/1.1 404 Not Found</d:status>"
    ));
    // Ancienne forme : la portée dans `Depth`.
    let old = "<D:sync-token/><D:prop><D:getcontentlength/></D:prop>";
    assert_eq!(report(&store, COLL, &[("Depth", "1")], old).status, 207);
    assert_eq!(report(&store, COLL, &[], old).status, 400);
    // Collection qui ne se synchronise pas : `403` et `supported-report` (RFC 3253 §3.6) ; `415`
    // pour sabre/dav.
    let reply = report(&store, "/dav/plain/", &[], first);
    assert!(reply.status == 403 && reply.body.contains("supported-report"));
    for broken in [
        "<D:sync-level>1</D:sync-level><D:prop><D:getcontentlength/></D:prop>",
        "<D:sync-token/><D:sync-level>1</D:sync-level>",
    ] {
        assert_eq!(report(&store, COLL, &[], broken).status, 400);
    }

    // `If` et jeton de la collection.
    let state = send(
        &store,
        "PROPFIND",
        COLL,
        &[("Depth", "0")],
        "<propfind xmlns=\"DAV:\"><prop><sync-token/></prop></propfind>",
    );
    let current = state
        .body
        .split("<d:sync-token>")
        .nth(1)
        .unwrap()
        .split('<')
        .next()
        .unwrap();
    let file = format!("{COLL}file1.txt");
    let conditions = [
        (format!("</dav/coll/> (<{PREFIX}5-1>)"), 412),
        (format!("</dav/coll/> (<{current}>)"), 204),
        (format!("</dav/coll/> (Not <{PREFIX}5-1>)"), 204),
        ("</dav/coll/> (<opaquelocktoken:x>)".to_string(), 412),
        (
            "</dav/coll/> (<opaquelocktoken:x>) (Not <DAV:no-lock>)".to_string(),
            204,
        ),
    ];
    for (condition, status) in &conditions {
        let reply = send(&store, "PUT", &file, &[("If", condition)], "texte\n");
        assert_eq!(reply.status, *status, "{condition}");
        if condition.contains(current) {
            // L'écriture a changé le jeton : la même condition ne tient plus.
            let reply = send(&store, "PUT", &file, &[("If", condition)], "texte\n");
            assert_eq!(reply.status, 412);
        }
    }
}

fn people() -> Arc<MemoryStore> {
    let name = |local: &'static str| XmlName::new(XmlNamespace::CalendarServer, local);
    let store = MemoryStore::new();
    let people = "/dav/alpha/principals/";
    let mut jean = Node::new(NodeKind::Principal).named("Test Principal");
    jean.addresses = vec![(
        name("calendar-proxy-read-for"),
        vec![format!("{people}g1/"), format!("{people}absent/")],
    )];
    let mut g1 = Node::new(NodeKind::Principal).named("G 1");
    g1.addresses = vec![(
        name("group-member-set"),
        vec![ME.to_string(), format!("{people}g2/")],
    )];
    let mut g2 = Node::new(NodeKind::Principal).named("G 2");
    g2.addresses = vec![(name("group-member-set"), vec![format!("{people}g1/")])];
    for (id, node) in [("jean", jean), ("g1", g1), ("g2", g2)] {
        store.add(&format!("{people}{id}/"), node);
    }
    Arc::new(store)
}

fn expand(store: &Arc<MemoryStore>, inner: &str) -> Reply {
    let body = format!("<D:expand-property xmlns:D=\"DAV:\">{inner}</D:expand-property>");
    send(store, "REPORT", ME, &[("Depth", "0")], &body)
}

fn property(name: &str, nested: &str) -> String {
    format!("<D:property name=\"{name}\" namespace=\"http://calendarserver.org/ns/\">{nested}</D:property>")
}

#[test]
fn properties_are_expanded() {
    let store = people();
    // Sans rien d'imbriqué, les `href` restent.
    let reply = expand(&store, &property("calendar-proxy-read-for", ""));
    assert_eq!(reply.status, 207);
    assert!(reply.body.contains("<d:href>/dav/alpha/principals/g1/</d:href><d:href>/dav/alpha/principals/absent/</d:href></cs:calendar-proxy-read-for>"), "{}", reply.body);
    // Deux niveaux ; une ressource absente ; une ressource sans la propriété.
    let names = "<D:property name=\"displayname\"/>";
    let deep = property(
        "calendar-proxy-read-for",
        &(property("group-member-set", names) + names),
    );
    let reply = expand(&store, &deep);
    let body = &reply.body;
    assert!(body.contains("<d:href>/dav/alpha/principals/absent/</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response></cs:calendar-proxy-read-for>"), "{body}");
    for text in ["G 1", "G 2", "Test Principal"] {
        assert_eq!(
            body.matches(&format!("<d:displayname>{text}</d:displayname>"))
                .count(),
            1
        );
    }
    let reply = expand(
        &store,
        &property("calendar-proxy-read-for", &property("inconnue", "")),
    );
    assert!(reply
        .body
        .contains("<cs:inconnue/></d:prop><d:status>HTTP/1.1 404 Not Found"));
    // Un groupe qui se contient ne se développe pas sans fin.
    let mut circle = names.to_string();
    for _ in 0..2 {
        circle = property("group-member-set", &circle);
    }
    let circle = property("calendar-proxy-read-for", &circle);
    assert_eq!(expand(&store, &circle).status, 207);
    let many: Vec<_> = (0..1_100).map(|_| ME.to_string()).collect();
    store.edit(ME, |node| node.addresses[0].1 = many);
    let reply = expand(&store, &deep);
    assert!(reply.status == 403 && reply.body.contains("number-of-matches-within-limits"));
}

#[test]
fn people_are_searched_and_matched() {
    let store = people();
    let search = |headers: &[(&str, &str)], attributes: &str, criteria: &[(&str, &str)]| {
        let criteria: String = criteria.iter().map(|(name, text)| format!("<d:property-search><d:prop><d:{name}/></d:prop><d:match>{text}</d:match></d:property-search>")).collect();
        let body = format!("<d:principal-property-search xmlns:d=\"DAV:\"{attributes}>{criteria}<d:prop><d:displayname/><d:getcontentlength/></d:prop></d:principal-property-search>");
        send(&store, "REPORT", "/dav/alpha/principals/", headers, &body)
    };
    let zero = [("Depth", "0")];
    assert_eq!(
        search(&[("Depth", "1")], "", &[("displayname", "x")]).status,
        400
    );
    let found = |reply: &Reply| reply.body.matches("<d:response>").count();
    let reply = search(&zero, "", &[("displayname", "principal")]);
    assert_eq!((reply.status, found(&reply)), (207, 1));
    assert!(reply.body.contains("200 OK") && reply.body.contains("404 Not Found"));
    let reply = search(&zero, "", &[("yourmom", "x")]);
    assert_eq!((reply.status, found(&reply)), (207, 0));
    let two = [("displayname", "g"), ("yourmom", "x")];
    assert_eq!(found(&search(&zero, "", &two)), 0);
    assert_eq!(found(&search(&zero, " test=\"allof\"", &two)), 0);
    assert_eq!(found(&search(&zero, " test=\"anyof\"", &two)), 2);

    let matched = |target: &str, address: &str| {
        let body = format!("<d:principal-match xmlns:d=\"DAV:\">{target}<d:prop><d:displayname/></d:prop></d:principal-match>");
        send(&store, "REPORT", address, &[], &body)
    };
    let reply = matched("<d:self/>", "/dav/alpha/principals/");
    assert_eq!((reply.status, found(&reply)), (207, 1));
    assert!(reply.body.contains("Test Principal"));
    let member = "<d:principal-property><cs:group-member-set xmlns:cs=\"http://calendarserver.org/ns/\"/></d:principal-property>";
    let reply = matched(member, "/dav/alpha/principals/");
    assert_eq!(found(&reply), 1);
    assert!(reply.body.contains("G 1") && !reply.body.contains("group-member-set"));
    let own = "<d:principal-property><d:principal-URL/></d:principal-property>";
    assert!(matched(own, "/dav/alpha/principals/")
        .body
        .contains("Test Principal"));
    assert_eq!(matched("<d:self/>", ME).status, 403);
}
