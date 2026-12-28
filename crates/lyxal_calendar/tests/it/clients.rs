// SPDX-License-Identifier: AGPL-3.0-only

//! Suites de requêtes des logiciels d'agenda, telles que leur code public ou la documentation de
//! sabre/dav les décrivent, jouées contre la base. Aucun logiciel réel n'est lancé. Les règles
//! (R1 à R20) sont celles de `docs/14-roadmap/PLAN_AGENDAS_CONTACTS.md` §4.2.

use crate::support::{bench, event, Bench, Person, Reply};

const XML: (&str, &str) = ("content-type", "text/xml; charset=utf-8");

/// Jean, dont le logiciel a lu la liste des agendas : la première lecture crée « Agenda ».
async fn connected(bench: &Bench) -> Person {
    let jean = bench.person("jean").await;
    let home = jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert_eq!(home.status, 207);
    jean
}

async fn ask(person: &Person, method: &str, address: &str, depth: &str, body: &str) -> Reply {
    let headers = [XML, ("depth", depth)];
    person.send(method, address, &headers, body).await
}

/// Réponse d'une adresse dans un `207`.
fn part<'r>(reply: &'r Reply, address: &str) -> &'r str {
    assert_eq!(reply.status, 207, "{}", reply.body);
    let href = format!("/dav/alpha/calendars/jean/{address}</d:href>");
    let (_, rest) = reply.body.split_once(&href).unwrap_or_else(|| {
        panic!("{address} absent : {}", reply.body);
    });
    rest.split_once("</d:response>").unwrap().0
}

/// Propriétés rendues, puis propriétés absentes.
fn found_and_absent(part: &str) -> (&str, &str) {
    let absent = part
        .split("<d:propstat>")
        .find(|one| one.contains("HTTP/1.1 404 Not Found"));
    let found = part
        .split("<d:propstat>")
        .find(|one| one.contains("HTTP/1.1 200 OK"));
    (found.unwrap_or_default(), absent.unwrap_or_default())
}

fn has(text: &str, all: &[&str]) {
    for one in all {
        assert!(text.contains(one), "{one} : {text}");
    }
}

/// Calendrier de macOS : liste des agendas, création, réglages, abonnement.
#[tokio::test]
async fn the_calendar_of_macos() {
    let bench = bench().await;
    let jean = connected(&bench).await;
    let list = r#"<?xml version='1.0' encoding='UTF-8'?>
<A:propfind xmlns:A="DAV:"><A:prop><A:add-member/><C:allowed-sharing-modes xmlns:C="http://calendarserver.org/ns/"/><D:autoprovisioned xmlns:D="http://apple.com/ns/ical/"/><E:bulk-requests xmlns:E="http://me.com/_namespace/"/><D:calendar-color xmlns:D="http://apple.com/ns/ical/"/><B:calendar-description xmlns:B="urn:ietf:params:xml:ns:caldav"/><B:calendar-free-busy-set xmlns:B="urn:ietf:params:xml:ns:caldav"/><D:calendar-order xmlns:D="http://apple.com/ns/ical/"/><B:calendar-timezone xmlns:B="urn:ietf:params:xml:ns:caldav"/><A:current-user-privilege-set/><B:default-alarm-vevent-date xmlns:B="urn:ietf:params:xml:ns:caldav"/><B:default-alarm-vevent-datetime xmlns:B="urn:ietf:params:xml:ns:caldav"/><A:displayname/><C:getctag xmlns:C="http://calendarserver.org/ns/"/><D:language-code xmlns:D="http://apple.com/ns/ical/"/><D:location-code xmlns:D="http://apple.com/ns/ical/"/><A:owner/><C:pre-publish-url xmlns:C="http://calendarserver.org/ns/"/><C:publish-url xmlns:C="http://calendarserver.org/ns/"/><C:push-transports xmlns:C="http://calendarserver.org/ns/"/><C:pushkey xmlns:C="http://calendarserver.org/ns/"/><A:quota-available-bytes/><A:quota-used-bytes/><D:refreshrate xmlns:D="http://apple.com/ns/ical/"/><A:resource-id/><A:resourcetype/><B:schedule-calendar-transp xmlns:B="urn:ietf:params:xml:ns:caldav"/><B:schedule-default-calendar-URL xmlns:B="urn:ietf:params:xml:ns:caldav"/><C:source xmlns:C="http://calendarserver.org/ns/"/><C:subscribed-strip-alarms xmlns:C="http://calendarserver.org/ns/"/><C:subscribed-strip-attachments xmlns:C="http://calendarserver.org/ns/"/><C:subscribed-strip-todos xmlns:C="http://calendarserver.org/ns/"/><B:supported-calendar-component-set xmlns:B="urn:ietf:params:xml:ns:caldav"/><B:supported-calendar-component-sets xmlns:B="urn:ietf:params:xml:ns:caldav"/><A:supported-report-set/><A:sync-token/></A:prop></A:propfind>"#;
    let create = |kind: &str, more: &str| {
        format!(
            r##"<B:mkcalendar xmlns:B="urn:ietf:params:xml:ns:caldav"><A:set xmlns:A="DAV:"><A:prop><B:supported-calendar-component-set><B:comp name="VEVENT"/></B:supported-calendar-component-set>{kind}<D:calendar-color xmlns:D="http://apple.com/ns/ical/" symbolic-color="custom">#1C4587FF</D:calendar-color><D:calendar-order xmlns:D="http://apple.com/ns/ical/">19</D:calendar-order><A:displayname>Chantiers &amp; visites</A:displayname>{more}</A:prop></A:set></B:mkcalendar>"##
        )
    };
    let uuid = "B1C2D3E4-0000-4000-8000-1234567890AB/";
    let made = ask(&jean, "MKCALENDAR", uuid, "0", &create("", "")).await;
    assert_eq!(made.status, 201, "{}", made.body);

    // R1, R2 : rien n'échoue pour une propriété inconnue
    let listed = ask(&jean, "PROPFIND", "", "1", list).await;
    has(part(&listed, ""), &["<d:collection/>"]);
    let (found, absent) = found_and_absent(part(&listed, uuid));
    has(
        found,
        &[
            ">#1C4587FF<",
            ">19<",
            ">Chantiers &amp; visites<",
            "<cal:calendar/>",
            r#"<cal:comp name="VEVENT"/>"#,
            "<cal:opaque/>",
            "<d:write/>",
            "sync-collection",
            "getctag",
            "sync-token",
        ],
    );
    has(
        absent,
        &[
            "autoprovisioned",
            "bulk-requests",
            "pushkey",
            "quota-used-bytes",
            "source",
        ],
    );

    // Alarmes par défaut et couleur, gardées telles quelles
    let alarm = "BEGIN:VALARM&#13;\nX-WR-ALARMUID:1&#13;\nTRIGGER:-PT15H&#13;\nACTION:DISPLAY&#13;\nEND:VALARM&#13;\n";
    let change = format!(
        r##"<A:propertyupdate xmlns:A="DAV:"><A:set><A:prop><B:default-alarm-vevent-date xmlns:B="urn:ietf:params:xml:ns:caldav">{alarm}</B:default-alarm-vevent-date></A:prop></A:set><A:set><A:prop><D:calendar-color xmlns:D="http://apple.com/ns/ical/" symbolic-color="red">#FF2968FF</D:calendar-color></A:prop></A:set></A:propertyupdate>"##
    );
    let changed = ask(&jean, "PROPPATCH", uuid, "0", &change).await;
    assert!(!changed.body.contains("HTTP/1.1 4"), "{}", changed.body);
    let listed = ask(&jean, "PROPFIND", "", "1", list).await;
    let (found, _) = found_and_absent(part(&listed, uuid));
    has(found, &["TRIGGER:-PT15H", ">#FF2968FF<"]);

    // Abonnement à un agenda publié : refusé, jamais rendu comme un agenda vide
    let subscribed = r#"<A:resourcetype><A:collection/><C:subscribed xmlns:C="http://calendarserver.org/ns/"/></A:resourcetype>"#;
    let source = r#"<C:source xmlns:C="http://calendarserver.org/ns/"><A:href>webcal://exemple.test/feries.ics</A:href></C:source>"#;
    let body = create(subscribed, source);
    let refused = ask(&jean, "MKCALENDAR", "feries/", "0", &body).await;
    assert_eq!(refused.status, 403, "{}", refused.body);
    has(
        &refused.body,
        &["mkcalendar-response", "valid-resourcetype"],
    );
    let old = format!(
        r#"<A:mkcol xmlns:A="DAV:"><A:set><A:prop>{subscribed}{source}</A:prop></A:set></A:mkcol>"#
    );
    let refused = ask(&jean, "MKCOL", "feries/", "0", &old).await;
    assert_eq!(refused.status, 403, "{}", refused.body);
    has(&refused.body, &["valid-resourcetype"]);
    let absent = ask(&jean, "PROPFIND", "feries/", "0", list).await;
    assert_eq!(absent.status, 404);
}

/// Calendrier d'iOS : jeton comparé, période sans fin, lecture groupée, écritures.
#[tokio::test]
async fn the_calendar_of_ios() {
    let bench = bench().await;
    let jean = connected(&bench).await;
    let tokens = r#"<A:propfind xmlns:A="DAV:"><A:prop><C:getctag xmlns:C="http://calendarserver.org/ns/"/><A:sync-token/></A:prop></A:propfind>"#;
    let before = ask(&jean, "PROPFIND", "agenda/", "0", tokens).await;
    let new = [("content-type", "text/calendar"), ("if-none-match", "*")];
    let file = "agenda/524022B0-8AA8-44BD-8E6A-F1B41FBBC9E2.ics";
    let text = event("524022B0", "Réunion").replace(
        "END:VEVENT",
        "X-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC\r\nX-APPLE-STRUCTURED-LOCATION;VALUE=URI;X-TITLE=\"Bureau\":geo:43.6,1.4\r\nEND:VEVENT",
    );
    assert_eq!(jean.send("PUT", file, &new, &text).await.status, 201);
    assert_eq!(jean.send("PUT", file, &new, &text).await.status, 412);
    let after = ask(&jean, "PROPFIND", "agenda/", "0", tokens).await;
    assert_ne!(before.body, after.body);

    let query = |start: &str| {
        format!(
            r#"<x0:calendar-query xmlns:x0="urn:ietf:params:xml:ns:caldav" xmlns:x1="DAV:"><x1:prop><x1:getetag/><x1:resourcetype/></x1:prop><x0:filter><x0:comp-filter name="VCALENDAR"><x0:comp-filter name="VEVENT"><x0:time-range start="{start}"/></x0:comp-filter></x0:comp-filter></x0:filter></x0:calendar-query>"#
        )
    };
    let found = ask(&jean, "REPORT", "agenda/", "1", &query("20270101T000000Z")).await;
    has(part(&found, file), &["<d:getetag>"]);
    let none = ask(&jean, "REPORT", "agenda/", "1", &query("20280101T000000Z")).await;
    assert_eq!(
        (none.status, none.body.contains("<d:response>")),
        (207, false)
    );

    // R9 : une réponse par adresse ; X-APPLE-* rendus tels quels
    let many = r#"<x0:calendar-multiget xmlns:x0="urn:ietf:params:xml:ns:caldav" xmlns:x1="DAV:"><x1:prop><x1:getetag/><x0:calendar-data/></x1:prop><x1:href>/dav/alpha/calendars/jean/agenda/524022B0-8AA8-44BD-8E6A-F1B41FBBC9E2.ics</x1:href><x1:href>/dav/alpha/calendars/jean/agenda/parti.ics</x1:href></x0:calendar-multiget>"#;
    let read = ask(&jean, "REPORT", "agenda/", "1", many).await;
    has(
        part(&read, file),
        &[
            "X-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC",
            "X-APPLE-STRUCTURED-LOCATION",
        ],
    );
    has(part(&read, "agenda/parti.ics"), &["404 Not Found"]);
}

/// Android avec DAVx5 : création, tâches sans date, synchronisation, écritures conditionnelles.
#[tokio::test]
async fn android_with_davx5() {
    let bench = bench().await;
    let jean = connected(&bench).await;
    let zone = "BEGIN:VCALENDAR&#13;\nVERSION:2.0&#13;\nPRODID:+//IDN bitfire.at//ical4j&#13;\nBEGIN:VTIMEZONE&#13;\nTZID:Europe/Paris&#13;\nBEGIN:STANDARD&#13;\nDTSTART:19961027T030000&#13;\nTZOFFSETFROM:+0200&#13;\nTZOFFSETTO:+0100&#13;\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU&#13;\nEND:STANDARD&#13;\nEND:VTIMEZONE&#13;\nEND:VCALENDAR&#13;\n";
    let make = format!(
        r##"<?xml version='1.0' encoding='UTF-8' ?><CAL:mkcalendar xmlns="DAV:" xmlns:CAL="urn:ietf:params:xml:ns:caldav"><set><prop><resourcetype><collection /><CAL:calendar /></resourcetype><displayname>Tâches</displayname><n0:calendar-color xmlns:n0="http://apple.com/ns/ical/">#C3EA6EFF</n0:calendar-color><CAL:calendar-timezone-id>Europe/Paris</CAL:calendar-timezone-id><CAL:calendar-timezone>{zone}</CAL:calendar-timezone><CAL:supported-calendar-component-set><CAL:comp name="VEVENT" /><CAL:comp name="VTODO" /></CAL:supported-calendar-component-set></prop></set></CAL:mkcalendar>"##
    );
    let made = ask(&jean, "MKCALENDAR", "android/", "0", &make).await;
    assert_eq!(made.status, 201, "{}", made.body);
    let todo = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:DAVx5\r\nBEGIN:VTODO\r\nUID:t\r\nDTSTAMP:20270101T000000Z\r\nSUMMARY:Rappeler\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let made = jean.put("android/t.ics", todo).await;
    let etag = made.header("etag").to_string();
    assert_eq!((made.status, etag.is_empty()), (201, false));

    // R13 : une tâche sans date est rendue
    let todos = r#"<CAL:calendar-query xmlns="DAV:" xmlns:CAL="urn:ietf:params:xml:ns:caldav"><prop><getetag /></prop><CAL:filter><CAL:comp-filter name="VCALENDAR"><CAL:comp-filter name="VTODO"><CAL:time-range start="20260928T000000Z"/></CAL:comp-filter></CAL:comp-filter></CAL:filter></CAL:calendar-query>"#;
    let found = ask(&jean, "REPORT", "android/", "1", todos).await;
    has(part(&found, "android/t.ics"), &[&etag]);

    // R20, et modification perdue refusée
    let known = [("if-match", etag.as_str())];
    let changed = todo.replace("Rappeler", "Rappeler Paul");
    assert_eq!(
        jean.send("PUT", "android/t.ics", &known, &changed)
            .await
            .status,
        204
    );
    assert_eq!(
        jean.send("PUT", "android/t.ics", &known, todo).await.status,
        412
    );
    assert_eq!(
        jean.send("DELETE", "android/t.ics", &known, "")
            .await
            .status,
        412
    );
}

/// Thunderbird : découverte du type, synchronisation avec `Depth: 1`, `UID` déjà pris.
#[tokio::test]
async fn thunderbird() {
    let bench = bench().await;
    let jean = connected(&bench).await;
    let check = r#"<D:propfind xmlns:D="DAV:" xmlns:CS="http://calendarserver.org/ns/" xmlns:C="urn:ietf:params:xml:ns:caldav"><D:prop><D:resourcetype/><D:owner/><D:current-user-principal/><D:current-user-privilege-set/><D:supported-report-set/><C:supported-calendar-component-set/><CS:getctag/></D:prop></D:propfind>"#;
    let read = ask(&jean, "PROPFIND", "agenda/", "0", check).await;
    let (found, absent) = found_and_absent(part(&read, "agenda/"));
    let person = "<d:href>/dav/alpha/principals/jean/</d:href>";
    has(
        found,
        &[
            "<cal:calendar/>",
            &format!("<d:owner>{person}</d:owner>"),
            &format!("<d:current-user-principal>{person}"),
            "<d:write-content/>",
            "<d:sync-collection/>",
        ],
    );
    assert_eq!(absent, "");

    let sync = |token: &str| {
        format!(
            r#"<sync-collection xmlns="DAV:"><sync-token>{token}</sync-token><sync-level>1</sync-level><prop><getcontenttype/><getetag/></prop></sync-collection>"#
        )
    };
    jean.put("agenda/a.ics", &event("a", "A")).await;
    let first = ask(&jean, "REPORT", "agenda/", "1", &sync("")).await;
    has(
        part(&first, "agenda/a.ics"),
        &["text/calendar", "<d:getetag>"],
    );
    let token = first.between("<d:sync-token>", "</d:sync-token>");
    // R6 : Evolution ignore un jeton sans `:`
    assert!(token.contains(':'), "{token}");
    let same = jean.put("agenda/b.ics", &event("a", "B")).await;
    assert_eq!(same.status, 409);
    has(&same.body, &["no-uid-conflict", "/agenda/a.ics</d:href>"]);
    assert_eq!(
        jean.send("DELETE", "agenda/a.ics", &[], "").await.status,
        204
    );
    let next = ask(&jean, "REPORT", "agenda/", "1", &sync(token)).await;
    has(part(&next, "agenda/a.ics"), &["404 Not Found"]);
    // R7
    let lost = ask(&jean, "REPORT", "agenda/", "1", &sync("urn:autre:1")).await;
    assert_eq!(lost.status, 403);
    has(&lost.body, &["<d:valid-sync-token/>"]);
}

/// Outlook avec CalDav Synchronizer : agenda entier, couleur, lecture groupée en un bloc.
#[tokio::test]
async fn outlook_with_caldav_synchronizer() {
    let bench = bench().await;
    let jean = connected(&bench).await;
    let query = r#"<?xml version="1.0"?>
<C:calendar-query xmlns:C="urn:ietf:params:xml:ns:caldav"><D:prop xmlns:D="DAV:"><D:getetag/></D:prop><C:filter><C:comp-filter name="VCALENDAR"><C:comp-filter name="VEVENT">
</C:comp-filter></C:comp-filter></C:filter></C:calendar-query>"#;
    // R11 : agenda vide
    let none = ask(&jean, "REPORT", "agenda/", "1", query).await;
    assert_eq!(
        (none.status, none.body.contains("<d:response>")),
        (207, false)
    );
    let names: Vec<_> = (0..120).map(|n| format!("agenda/o{n}.ics")).collect();
    for (n, name) in names.iter().enumerate() {
        assert_eq!(
            jean.put(name, &event(&format!("o{n}"), "O")).await.status,
            201
        );
    }
    let all = ask(&jean, "REPORT", "agenda/", "1", query).await;
    assert_eq!(all.body.matches("<d:getetag>").count(), names.len());
    let hrefs: String = names
        .iter()
        .map(|name| format!("<D:href>/dav/alpha/calendars/jean/{name}</D:href>"))
        .collect();
    let many = format!(
        r#"<C:calendar-multiget xmlns:C="urn:ietf:params:xml:ns:caldav" xmlns:D="DAV:"><D:prop><D:getetag/><D:displayname/><C:calendar-data/></D:prop>{hrefs}</C:calendar-multiget>"#
    );
    let read = ask(&jean, "REPORT", "agenda/", "1", &many).await;
    assert_eq!(read.body.matches("BEGIN:VEVENT").count(), names.len());
    let color = r##"<?xml version='1.0'?><D:propertyupdate xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:caldav" xmlns:E="http://apple.com/ns/ical/"><D:set><D:prop><E:calendar-color >#ff8c00ff</E:calendar-color></D:prop></D:set></D:propertyupdate>"##;
    let changed = ask(&jean, "PROPPATCH", "agenda/", "0", color).await;
    assert!(!changed.body.contains("HTTP/1.1 4"), "{}", changed.body);
}

/// Evolution : recherche d'un `UID`, texte réduit. KDE : trois recherches, déplacement.
#[tokio::test]
async fn evolution_and_kde() {
    let bench = bench().await;
    let jean = connected(&bench).await;
    let color = r##"<C:mkcalendar xmlns:C="urn:ietf:params:xml:ns:caldav" xmlns:D="DAV:"><D:set><D:prop><D:displayname>Pro</D:displayname><IC:calendar-color xmlns:IC="http://apple.com/ns/ical/">#62a0ea</IC:calendar-color><C:supported-calendar-component-set><C:comp name="VEVENT"/></C:supported-calendar-component-set></D:prop></D:set></C:mkcalendar>"##;
    assert_eq!(
        ask(&jean, "MKCALENDAR", "pro/", "0", color).await.status,
        201
    );
    for (uid, name) in [("rdv-1", "agenda/1.ics"), ("rdv-2", "agenda/2.ics")] {
        jean.put(name, &event(uid, "Rendez-vous")).await;
    }
    let search = r#"<C:calendar-query xmlns:C="urn:ietf:params:xml:ns:caldav" xmlns:D="DAV:"><D:prop><D:getetag/><C:calendar-data><C:comp name="VCALENDAR"><C:comp name="VEVENT"><C:prop name="UID"/></C:comp></C:comp></C:calendar-data></D:prop><C:filter><C:comp-filter name="VCALENDAR"><C:comp-filter name="VEVENT"><C:prop-filter name="UID"><C:text-match collation="i;octet">rdv-2</C:text-match></C:prop-filter></C:comp-filter></C:comp-filter></C:filter></C:calendar-query>"#;
    let found = ask(&jean, "REPORT", "agenda/", "1", search).await;
    let one = part(&found, "agenda/2.ics");
    has(one, &["UID:rdv-2"]);
    assert!(
        !one.contains("SUMMARY") && !found.body.contains("rdv-1"),
        "{}",
        found.body
    );

    for (kind, count) in [("VEVENT", 2), ("VTODO", 0), ("VJOURNAL", 0)] {
        let query = format!(
            r#"<calendar-query xmlns="urn:ietf:params:xml:ns:caldav"><prop xmlns="DAV:"><getetag/><resourcetype/></prop><filter><comp-filter name="VCALENDAR"><comp-filter name="{kind}"/></comp-filter></filter></calendar-query>"#
        );
        let found = ask(&jean, "REPORT", "agenda/", "1", &query).await;
        assert_eq!(found.body.matches("<d:response>").count(), count, "{kind}");
    }
    let target = jean.destination("pro/1.ics");
    let moved = [("destination", target.as_str()), ("overwrite", "F")];
    assert_eq!(
        jean.send("MOVE", "agenda/1.ics", &moved, "").await.status,
        201
    );
    assert_eq!(jean.send("GET", "agenda/1.ics", &[], "").await.status, 404);
}

/// Deux vues d'un même agenda : les réglages de l'un ne changent pas ceux de l'autre, et une vue ne
/// donne aucun droit.
#[tokio::test]
async fn settings_belong_to_each_person() {
    let bench = bench().await;
    let jean = connected(&bench).await;
    let paul = bench.person("paul").await;
    jean.put("agenda/a.ics", &event("a", "Secret")).await;
    let copied = "CREATE calendar_view CONTENT { tenant: auth_organization:alpha, identity: auth_identity:paul,
        collection: (SELECT VALUE collection FROM ONLY calendar_view WHERE identity = auth_identity:jean LIMIT 1),
        key: 'jean', name: 'Jean', color: '#111111' } RETURN VALUE name";
    assert_eq!(bench.values::<String>(copied).await, ["Jean"]);
    let change = r##"<A:propertyupdate xmlns:A="DAV:" xmlns:B="urn:ietf:params:xml:ns:caldav"><A:set><A:prop><A:displayname>Pro</A:displayname><D:calendar-color xmlns:D="http://apple.com/ns/ical/">#FF2968FF</D:calendar-color><B:default-alarm-vevent-date>BEGIN:VALARM</B:default-alarm-vevent-date></A:prop></A:set></A:propertyupdate>"##;
    let changed = ask(&jean, "PROPPATCH", "agenda/", "0", change).await;
    assert!(!changed.body.contains("HTTP/1.1 4"), "{}", changed.body);
    let views = "SELECT VALUE [name, color, <string> array::len(properties)] FROM calendar_view WHERE key IN ['agenda', 'jean'] ORDER BY key";
    let views = bench.values::<Vec<String>>(views).await;
    assert_eq!(views, [["Pro", "#FF2968FF", "1"], ["Jean", "#111111", "0"]]);
    let read = paul.send("GET", "jean/a.ics", &[], "").await;
    assert!(
        read.status >= 400 && !read.body.contains("Secret"),
        "{read:?}"
    );
    let refused = ask(&paul, "PROPPATCH", "jean/", "0", change).await;
    assert!(
        refused.status != 207 || refused.body.contains("HTTP/1.1 4"),
        "{refused:?}"
    );
}
