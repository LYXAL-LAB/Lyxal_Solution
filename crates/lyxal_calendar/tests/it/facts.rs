// SPDX-License-Identifier: AGPL-3.0-only

//! Ce que l'hôte lit dans un texte, par chaque voie d'écriture : un événement secret le reste.

use crate::{
    import::import_now,
    invitations::{meeting, read, team},
    mailing::correspondents,
    proposals::{later, post},
    support::{bench, event, Bench},
};
use lyxal_calendar::{
    models::{Availability, CalendarUpdateParams, EventRow, ObjectScanParams, PersonRef},
    CalendarStore,
};
use lyxal_surreal::ToSql;
use surrealdb::types::RecordId;

const MEETING: &str = "agenda/reunion.ics";

fn secret(text: &str) -> String {
    text.replace("SUMMARY", "CLASS:CONFIDENTIAL\r\nSUMMARY")
}

/// Classe de tous les événements, par nom d'objet.
async fn classes(bench: &Bench) -> Vec<String> {
    bench
        .values(
            "SELECT VALUE privacy FROM (SELECT privacy, name FROM calendar_object ORDER BY name);",
        )
        .await
}

/// Événements légers d'une personne, triés par `UID`.
async fn rows(bench: &Bench, name: &str) -> Vec<EventRow> {
    let calendars = bench.values("SELECT VALUE id FROM calendar_collection;");
    let params = ObjectScanParams {
        calendars: calendars.await,
        person: Some(PersonRef {
            identity: format!("auth_identity:{name}"),
            tenant: "auth_organization:alpha".into(),
        }),
        ..Default::default()
    };
    let store = CalendarStore::new(bench.client.clone());
    let page = store.object_scan(params).await.unwrap();
    assert!(page.next.is_none());
    let mut rows = page.items;
    rows.sort_by(|a, b| a.uid.cmp(&b.uid));
    rows
}

#[tokio::test]
async fn a_secret_stays_secret_written_copied_moved_or_imported() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.send("MKCALENDAR", "pro/", &[], "").await;
    let text = secret(&event("a", "Visite"));
    assert_eq!(jean.put("agenda/a.ics", &text).await.status, 201);
    for (method, from, to) in [
        ("COPY", "agenda/a.ics", "pro/copie.ics"),
        ("MOVE", "pro/copie.ics", "pro/deplace.ics"),
    ] {
        let to = jean.destination(to);
        let done = jean.send(method, from, &[("destination", &to)], "").await;
        assert_eq!(done.status, 201, "{method} : {}", done.body);
    }
    let file = secret(&event("b", "Entretien"));
    assert_eq!(import_now(&bench, &jean, file.as_bytes()).await.created, 1);
    assert_eq!(classes(&bench).await, ["secret"; 3]);

    // Rouvert, puis de nouveau caché par une classe inconnue, qui vaut « privé »
    let open = event("a", "Visite");
    assert_eq!(jean.put("agenda/a.ics", &open).await.status, 204);
    assert!(classes(&bench).await.contains(&"public".to_string()));
    let odd = text.replace("CONFIDENTIAL", "X-DIRECTION");
    assert_eq!(jean.put("agenda/a.ics", &odd).await.status, 204);
    assert!(classes(&bench).await.contains(&"private".to_string()));
}

/// Invitation neuve, réponse rangée dans la réunion, échec d'envoi noté.
#[tokio::test(flavor = "multi_thread")]
async fn a_secret_meeting_stays_secret_for_its_guests() {
    let (bench, anne, bruno) = team().await;
    let sent = secret(&meeting(&["bruno@lyxal.test", "client@ailleurs.test"]));
    assert_eq!(anne.put(MEETING, &sent).await.status, 201);
    bench.deliver().await;
    assert_eq!(bench.worker().note_failures().await.unwrap(), 1);
    assert_eq!(classes(&bench).await, ["secret"; 2]);

    let copy = crate::invitations::listed(&bruno, "agenda/")
        .await
        .remove(0);
    let yes = read(&bruno, &copy).await.replace(
        "PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:bruno",
        "PARTSTAT=ACCEPTED:mailto:bruno",
    );
    assert_eq!(bruno.put(&copy, &yes).await.status, 204);
    assert_eq!(bench.deliver().await, 1);
    assert!(read(&anne, MEETING).await.contains("PARTSTAT=ACCEPTED"));
    assert_eq!(classes(&bench).await, ["secret"; 2]);

    // Une contre-proposition ne récrit aucun des deux textes
    let asked = post(&bruno, &later("Plus tard ?")).await;
    assert_eq!(asked.status, 200, "{}", asked.body);
    bench.deliver().await;
    assert_eq!(classes(&bench).await, ["secret"; 2]);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_update_by_mail_keeps_a_meeting_secret() {
    let (bench, _, bruno) = correspondents().await;
    let client = "client@ailleurs.test";
    let first = meeting(&["bruno@lyxal.test"]).replace("anne@lyxal.test", client);
    assert_eq!(bruno.put(MEETING, &secret(&first)).await.status, 201);
    assert_eq!(classes(&bench).await, ["secret"]);
    let text = first
        .replace("SUMMARY", "SEQUENCE:1\r\nSUMMARY")
        .replace("BEGIN:VEVENT", "METHOD:REQUEST\r\nBEGIN:VEVENT");
    let id = RecordId::new("calendar_message", "courrier");
    let tenant = RecordId::new("auth_organization", "alpha");
    let sealed = bench.bodies.seal(&tenant, &id, text.as_bytes()).await;
    let sealed = sealed.unwrap();
    let query = "LET $account = (SELECT VALUE id FROM ONLY mail_account WHERE identity = auth_identity:bruno LIMIT 1);
        LET $done = fn::calendar_mail_receive({ account: <string> $account, uid: 'reunion', message: { message: $id, method: 'REQUEST', sender: $sender, size: $size, content: $content, sealed_key: $sealed_key } });
        RETURN $done.data.outcome ?? $done.error.code;";
    let answer = bench.client.query(query).bind(("id", id.to_sql()));
    let answer = answer
        .bind(("sender", client))
        .bind(("size", i64::try_from(text.len()).unwrap()))
        .bind(("content", surrealdb::types::Bytes::from(sealed.content)))
        .bind(("sealed_key", sealed.sealed_key));
    let outcome: Option<String> = answer.await.unwrap().take(2).unwrap();
    assert_eq!(outcome.as_deref(), Some("queued"));
    assert_eq!(bench.deliver().await, 1);
    let text = read(&bruno, MEETING).await;
    assert!(text.contains("SEQUENCE:1"), "{text}");
    assert_eq!(classes(&bench).await, ["secret"]);
}

#[tokio::test]
async fn dates_are_read_once_and_for_all() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let paris = event("paris", "x")
        .replace(
            "DTSTART:20270110T090000Z",
            "DTSTART;TZID=Europe/Paris:20270110T100000",
        )
        .replace(
            "DTEND:20270110T100000Z",
            "DTEND;TZID=Europe/Paris:20270110T110000",
        );
    let day = event("jour", "x")
        .replace("DTSTART:20270110T090000Z", "DTSTART;VALUE=DATE:20270110")
        .replace("DTEND:20270110T100000Z", "DTEND;VALUE=DATE:20270111");
    let one = event("dates", "x").replace("SUMMARY", "RECURRENCE-ID:20270111T090000Z\r\nSUMMARY");
    let start = one.find("BEGIN:VEVENT").unwrap();
    let end = one.find("END:VCALENDAR").unwrap();
    let second = one[start..end].replace("20270111", "20270112");
    let dates = format!("{}{second}{}", &one[..end], &one[end..]);
    for (name, text) in [("paris", paris), ("jour", day), ("dates", dates)] {
        let made = jean.put(&format!("agenda/{name}.ics"), &text).await;
        assert_eq!(made.status, 201, "{name} : {}", made.body);
    }
    let rows = rows(&bench, "jean").await;
    let [dates, day, paris] = &rows[..] else {
        panic!("trois événements attendus : {rows:?}");
    };
    let instances = dates.instances.clone().unwrap();
    assert_eq!(instances, ["20270111T090000", "20270112T090000"]);
    assert!(dates.exact.is_none() && day.exact.is_none() && day.instances.is_none());
    let exact = paris.exact.clone().unwrap();
    let exact: Vec<String> = exact.iter().map(ToSql::to_sql).collect();
    assert_eq!(
        exact,
        ["d'2027-01-10T09:00:00Z'", "d'2027-01-10T10:00:00Z'"]
    );
    // La recherche de CalDAV garde sa marge
    assert!(paris.starts_at.to_sql() < exact[0]);
    assert_eq!(
        paris.event_updated.as_ref().map(ToSql::to_sql).as_deref(),
        Some("d'2027-01-01T00:00:00Z'")
    );
}

/// CalDAV n'a que « opaque » et « transparent ».
#[tokio::test]
async fn a_caldav_client_keeps_a_finer_availability() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let set = CalendarUpdateParams {
        calendar: Some("agenda".into()),
        availability: Some(Availability::Attending),
        ..Default::default()
    };
    let store = &jean.calendars;
    assert_eq!(
        store.collection_update(set).await.unwrap().availability,
        Availability::Attending
    );
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    for (said, kept) in [
        ("opaque", Availability::Attending),
        ("transparent", Availability::None),
        ("opaque", Availability::All),
    ] {
        let body = format!("<D:propertyupdate xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><D:set><D:prop><C:schedule-calendar-transp><C:{said}/></C:schedule-calendar-transp></D:prop></D:set></D:propertyupdate>");
        let done = jean.send("PROPPATCH", "agenda/", &xml, &body).await;
        assert!(!done.body.contains("HTTP/1.1 4"), "{}", done.body);
        let found = store.home_open(Default::default()).await.unwrap();
        assert_eq!(found[0].availability, kept, "{said}");
    }
}
