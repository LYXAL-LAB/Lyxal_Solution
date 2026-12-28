// SPDX-License-Identifier: AGPL-3.0-only

//! Opérations d'un logiciel d'agenda.

use crate::support::{bench, event, Person};
use surrealdb::types::Bytes;

const CALENDAR: &str = r#"<D:mkcol xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:caldav" xmlns:A="http://apple.com/ns/ical/" xmlns:X="http://exemple.test/"><D:set><D:prop><D:resourcetype><D:collection/><C:calendar/></D:resourcetype>"#;

async fn make(person: &Person, name: &str, properties: &str) -> crate::support::Reply {
    let body = format!("{CALENDAR}{properties}</D:prop></D:set></D:mkcol>");
    let xml = [("content-type", "application/xml")];
    person.send("MKCOL", &format!("{name}/"), &xml, &body).await
}

async fn sync(person: &Person, token: &str, limit: Option<u32>) -> crate::support::Reply {
    let limit = limit.map_or(String::new(), |limit| {
        format!("<D:limit><D:nresults>{limit}</D:nresults></D:limit>")
    });
    let body = format!(
        r#"<D:sync-collection xmlns:D="DAV:"><D:sync-token>{token}</D:sync-token><D:sync-level>1</D:sync-level>{limit}<D:prop><D:getetag/></D:prop></D:sync-collection>"#
    );
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    person.send("REPORT", "agenda/", &xml, &body).await
}

fn token(reply: &crate::support::Reply) -> String {
    assert_eq!(reply.status, 207, "{}", reply.body);
    reply
        .between("<d:sync-token>", "</d:sync-token>")
        .to_string()
}

#[tokio::test]
async fn an_event_is_written_read_changed_and_deleted() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let home = jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert!(home
        .body
        .contains("<d:href>/dav/alpha/calendars/jean/agenda/</d:href>"));

    let text = event("rdv-1", "Chantier");
    let made = jean.put("agenda/rdv.ics", &text).await;
    let etag = made.header("etag").to_string();
    assert_eq!((made.status, etag.is_empty()), (201, false));
    let read = jean.send("GET", "agenda/rdv.ics", &[], "").await;
    assert_eq!((read.status, read.body.as_str()), (200, text.as_str()));
    assert_eq!(read.header("etag"), etag);
    assert_eq!(
        read.header("content-type"),
        "text/calendar; charset=utf-8; component=vevent"
    );
    let head = jean.send("HEAD", "agenda/rdv.ics", &[], "").await;
    assert_eq!((head.status, head.body.as_str()), (200, ""));

    // La base ne garde aucun texte en clair
    let stored: Vec<Bytes> = bench
        .values("SELECT VALUE content FROM calendar_body")
        .await;
    let stored = stored[0].clone().into_inner();
    assert!(!stored.windows(8).any(|part| part == b"Chantier"));

    let second = event("rdv-1", "Chantier déplacé");
    let changed = jean
        .send("PUT", "agenda/rdv.ics", &[("if-match", &etag)], &second)
        .await;
    assert_eq!(changed.status, 204);
    assert_ne!(changed.header("etag"), etag);
    let late = jean
        .send("PUT", "agenda/rdv.ics", &[("if-match", &etag)], &text)
        .await;
    assert_eq!(late.status, 412);
    let only_new = jean
        .send("PUT", "agenda/rdv.ics", &[("if-none-match", "*")], &text)
        .await;
    assert_eq!(only_new.status, 412);
    let read = jean.send("GET", "agenda/rdv.ics", &[], "").await;
    assert_eq!(read.body, second);

    let gone = jean.send("DELETE", "agenda/rdv.ics", &[], "").await;
    assert_eq!(gone.status, 204);
    for method in ["GET", "DELETE"] {
        let again = jean.send(method, "agenda/rdv.ics", &[], "").await;
        assert_eq!(again.status, 404, "{method}");
    }
}

#[tokio::test]
async fn refused_texts_say_why() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.put("agenda/a.ics", &event("meme", "A")).await;

    let same = jean.put("agenda/b.ics", &event("meme", "B")).await;
    assert_eq!(same.status, 403, "{}", same.body);
    assert!(
        same.body.contains(
            "<d:href>/dav/alpha/calendars/jean/agenda/a.ics</d:href></cal:no-uid-conflict>"
        ),
        "{}",
        same.body
    );
    let two = event("un", "A").replace(
        "END:VCALENDAR",
        "BEGIN:VEVENT\r\nUID:deux\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270110T090000Z\r\n\
         END:VEVENT\r\nEND:VCALENDAR",
    );
    let busy = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nBEGIN:VFREEBUSY\r\nUID:f\r\n\
                DTSTAMP:20270101T000000Z\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n";
    let long = event(&"u".repeat(2_000), "A");
    let heavy = event("lourd", &"x".repeat(1024 * 1024));
    for (text, condition) in [
        ("bonjour", "valid-calendar-data"),
        (two.as_str(), "valid-calendar-object-resource"),
        (long.as_str(), "valid-calendar-object-resource"),
        (busy, "supported-calendar-component"),
        (heavy.as_str(), "max-resource-size"),
    ] {
        let refused = jean.put("agenda/c.ics", text).await;
        assert_eq!(refused.status, 403, "{condition}");
        assert!(refused.body.contains(condition), "{}", refused.body);
    }
    let card = [("content-type", "text/vcard")];
    let refused = jean.send("PUT", "agenda/c.ics", &card, "x").await;
    assert!(refused.body.contains("supported-calendar-data"));
    let lost = jean.put("ailleurs/c.ics", &event("c", "C")).await;
    assert_eq!(lost.status, 409);
    let folder = jean.put("agenda", &event("c", "C")).await;
    assert_eq!(folder.status, 405);
}

#[tokio::test]
async fn unusual_names_are_exact_and_long_ones_do_not_exist() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for (name, uid) in [("a.ics", "a"), ("%20a.ics", "b"), ("%20", "c")] {
        let made = jean.put(&format!("agenda/{name}"), &event(uid, uid)).await;
        assert_eq!(made.status, 201, "{name}");
        let read = jean.send("GET", &format!("agenda/{name}"), &[], "").await;
        assert_eq!(read.body, event(uid, uid), "{name}");
    }
    let long = format!("agenda/{}", "n".repeat(300));
    assert_eq!(jean.send("GET", &long, &[], "").await.status, 404);
    assert_eq!(jean.put(&long, &event("d", "d")).await.status, 409);
    let blank = jean.put("agenda/e.ics", &event(" ", "e")).await;
    assert_eq!(blank.status, 403);
}

#[tokio::test]
async fn an_invitation_saved_as_is_loses_its_method() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let sent = event("rdv", "A").replace("PRODID", "METHOD:REQUEST\r\nPRODID");
    let made = jean.put("agenda/rdv.ics", &sent).await;
    // Texte changé : pas d'ETag, le logiciel relit
    assert_eq!((made.status, made.header("etag")), (201, ""));
    let read = jean.send("GET", "agenda/rdv.ics", &[], "").await;
    assert_eq!(read.body, event("rdv", "A"));
}

#[tokio::test]
async fn synchronisation_returns_what_changed() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for name in ["a", "b", "c"] {
        let made = jean
            .put(&format!("agenda/{name}.ics"), &event(name, name))
            .await;
        assert_eq!(made.status, 201);
    }
    let first = sync(&jean, "", None).await;
    let known = token(&first);
    assert_eq!(first.body.matches("<d:getetag>").count(), 3);

    jean.put("agenda/a.ics", &event("a", "changé")).await;
    jean.send("DELETE", "agenda/b.ics", &[], "").await;
    let next = sync(&jean, &known, None).await;
    assert_eq!(
        next.body.matches("<d:response>").count(),
        2,
        "{}",
        next.body
    );
    assert!(next
        .body
        .contains("agenda/b.ics</d:href><d:status>HTTP/1.1 404"));
    let last = token(&next);
    let empty = sync(&jean, &last, None).await;
    assert_eq!(
        (empty.body.contains("<d:response>"), token(&empty)),
        (false, last)
    );

    // Page par page, une suppression au milieu : rien d'oublié, les absents tus à la première fois
    let page = sync(&jean, "", Some(1)).await;
    assert!(page.body.contains("507"), "{}", page.body);
    let rest = token(&page);
    jean.send("DELETE", "agenda/a.ics", &[], "").await;
    let page = sync(&jean, &rest, None).await;
    let rest = token(&page);
    let page = sync(&jean, &rest, None).await;
    assert_eq!(token(&sync(&jean, &token(&page), None).await), token(&page));
    let whole = sync(&jean, &known, None).await;
    assert_eq!(token(&whole), token(&page));

    for wrong in ["https://dav.example.test/ns/sync/", "x"] {
        let refused = sync(&jean, &format!("{wrong}-zz-1"), None).await;
        assert_eq!(refused.status, 403);
        assert!(refused.body.contains("valid-sync-token"));
    }
    bench.run("fn::calendar_sync_reset({ limit: 10 });").await;
    let reset = sync(&jean, &known, None).await;
    assert!(reset.body.contains("valid-sync-token"), "{}", reset.body);
}

#[tokio::test]
async fn objects_are_moved_and_copied() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert_eq!(make(&jean, "pro", "").await.status, 201);
    jean.put("agenda/a.ics", &event("a", "A")).await;
    jean.put("agenda/b.ics", &event("b", "B")).await;
    let to = |address: &str| jean.destination(address);
    let relocate = async |method: &str, from: &str, target: String, overwrite: &str| {
        let headers = [("destination", target.as_str()), ("overwrite", overwrite)];
        jean.send(method, from, &headers, "").await.status
    };

    // Copie dans le même agenda : l'`UID` y est déjà
    let same = relocate("COPY", "agenda/a.ics", to("agenda/c.ics"), "T").await;
    assert_eq!(same, 403);
    let copied = relocate("COPY", "agenda/a.ics", to("pro/a.ics"), "F").await;
    assert_eq!(copied, 201);
    let again = relocate("COPY", "agenda/a.ics", to("pro/a.ics"), "F").await;
    assert_eq!(again, 412);
    let over = relocate("COPY", "agenda/a.ics", to("pro/a.ics"), "T").await;
    assert_eq!(over, 204);
    let moved = relocate("MOVE", "agenda/b.ics", to("pro/b.ics"), "F").await;
    assert_eq!(moved, 201);
    let read = jean.send("GET", "pro/b.ics", &[], "").await;
    assert_eq!(read.body, event("b", "B"));
    assert_eq!(jean.send("GET", "agenda/b.ics", &[], "").await.status, 404);
    let lost = relocate("MOVE", "agenda/a.ics", to("absent/a.ics"), "T").await;
    assert_eq!(lost, 409);
    let whole = relocate("MOVE", "pro/", to("autre/"), "T").await;
    assert_eq!(whole, 403);

    assert_eq!(jean.send("DELETE", "pro/", &[], "").await.status, 204);
    assert_eq!(jean.send("GET", "pro/b.ics", &[], "").await.status, 404);
}

#[tokio::test]
async fn calendar_properties_are_kept() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let made = make(
        &jean,
        "pro",
        r##"<D:displayname>Chantiers</D:displayname><C:supported-calendar-component-set><C:comp name="VEVENT"/></C:supported-calendar-component-set><A:calendar-color>#FF0000FF</A:calendar-color><X:note importance="1">à <X:b>garder</X:b></X:note>"##,
    )
    .await;
    assert_eq!(made.status, 201, "{}", made.body);
    let ask = r#"<D:propfind xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:caldav" xmlns:A="http://apple.com/ns/ical/" xmlns:X="http://exemple.test/"><D:prop><D:displayname/><D:resourcetype/><C:supported-calendar-component-set/><C:calendar-timezone/><C:calendar-timezone-id/><C:calendar-description/><A:calendar-color/><A:calendar-order/><X:note/></D:prop></D:propfind>"#;
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    let read = jean.send("PROPFIND", "pro/", &xml, ask).await;
    for expected in [
        "Chantiers",
        "#FF0000FF",
        r#"name="VEVENT""#,
        "garder",
        "importance",
    ] {
        assert!(read.body.contains(expected), "{expected} : {}", read.body);
    }
    assert!(!read.body.contains("VTODO"));

    let change = |set: &str| {
        format!(
            r#"<D:propertyupdate xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:caldav" xmlns:A="http://apple.com/ns/ical/" xmlns:X="http://exemple.test/">{set}</D:propertyupdate>"#
        )
    };
    let zone = "BEGIN:VCALENDAR&#13;\nVERSION:2.0&#13;\nPRODID:x&#13;\nBEGIN:VTIMEZONE&#13;\nTZID:Europe/Paris&#13;\nBEGIN:STANDARD&#13;\nDTSTART:19701025T030000&#13;\nTZOFFSETFROM:+0200&#13;\nTZOFFSETTO:+0100&#13;\nEND:STANDARD&#13;\nEND:VTIMEZONE&#13;\nEND:VCALENDAR&#13;\n";
    let body = change(&format!(
        "<D:set><D:prop><C:calendar-timezone>{zone}</C:calendar-timezone><C:calendar-description>Équipe</C:calendar-description><A:calendar-order>3</A:calendar-order></D:prop></D:set><D:remove><D:prop><X:note/><A:calendar-color/></D:prop></D:remove>"
    ));
    let changed = jean.send("PROPPATCH", "pro/", &xml, &body).await;
    assert_eq!(changed.status, 207);
    assert!(!changed.body.contains("HTTP/1.1 4"), "{}", changed.body);
    let read = jean.send("PROPFIND", "pro/", &xml, ask).await;
    for expected in [
        "TZID:Europe/Paris",
        ">Europe/Paris<",
        "Équipe",
        ">3<",
        "Chantiers",
    ] {
        assert!(read.body.contains(expected), "{expected} : {}", read.body);
    }
    assert!(!read.body.contains("garder") && !read.body.contains("#FF0000FF"));

    // Une propriété refusée : aucune n'est changée
    let long = "n".repeat(5_000);
    for (wrong, status) in [
        ("<A:calendar-color>rouge</A:calendar-color>".to_string(), "409"),
        ("<A:calendar-order>x</A:calendar-order>".to_string(), "409"),
        (format!("<D:displayname>{long}</D:displayname>"), "409"),
        ("<C:max-resource-size>1</C:max-resource-size>".to_string(), "403"),
        (r#"<C:supported-calendar-component-set><C:comp name="VTODO"/></C:supported-calendar-component-set>"#.to_string(), "403"),
        ("<C:calendar-timezone>rien</C:calendar-timezone>".to_string(), "403"),
    ] {
        let set = format!("<D:set><D:prop><C:calendar-description>Non</C:calendar-description>{wrong}</D:prop></D:set>");
        let refused = jean.send("PROPPATCH", "pro/", &xml, &change(&set)).await;
        assert!(refused.body.contains(status) && refused.body.contains("424"), "{wrong} : {}", refused.body);
    }
    let read = jean.send("PROPFIND", "pro/", &xml, ask).await;
    assert!(read.body.contains("Équipe") && !read.body.contains("Non"));

    // `allprop` n'a pas les propriétés de CalDAV
    let all = jean.send("PROPFIND", "pro/", &[("depth", "0")], "").await;
    assert!(all.body.contains("Chantiers") && !all.body.contains("Équipe"));

    assert_eq!(make(&jean, "pro", "").await.status, 405);
    let plain = jean.send("MKCOL", "simple/", &[], "").await;
    assert_eq!(plain.status, 403, "{}", plain.body);
    let todo = event("t", "T")
        .replace("VEVENT", "VTODO")
        .replace("DTEND", "DUE");
    let refused = jean.put("pro/t.ics", &todo).await;
    assert!(refused.body.contains("supported-calendar-component"));
}

#[tokio::test]
async fn a_person_sees_only_their_own_calendars() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let marie = bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert_eq!(make(&jean, "secret", "").await.status, 201);
    jean.put("secret/a.ics", &event("a", "A")).await;
    // Même adresse, chez Marie
    for method in ["GET", "DELETE"] {
        let reply = marie.send(method, "secret/a.ics", &[], "").await;
        assert_eq!(reply.status, 404);
    }
    let reply = marie.put("secret/a.ics", &event("a", "A")).await;
    assert_eq!(reply.status, 409);
    // Et l'adresse de Jean, avec le magasin de Marie
    let other = crate::support::path("/dav/alpha/calendars/jean/secret/a.ics");
    let found = marie.store.content(&other).await.unwrap();
    assert!(found.is_none());
}
