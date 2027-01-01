// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas en JMAP dans l'hôte (sous-lot 20h-5), en HTTPS réel : réglage éteint par défaut, courrier et
//! agendas dans une même session, événement écrit par CalDAV puis lu, agenda partagé, privé caché.

use serde_json::{json, Value};

use crate::dav::DAV;
use crate::jmap::{key, Host, CORE, JSON, MAIL};
use crate::jmap_contacts::{client, identity, person};
use crate::submission::run;
use crate::support::eventually;

const CALENDARS: &str = "urn:ietf:params:jmap:calendars";

fn event(uid: &str, title: &str, lines: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nBEGIN:VEVENT\r\nUID:{uid}\r\n\
         DTSTAMP:20270101T000000Z\r\nDTSTART:20270110T090000Z\r\nDURATION:PT1H\r\n\
         SUMMARY:{title}\r\n{lines}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

fn request(calls: Value) -> String {
    json!({ "using": [CORE, MAIL, CALENDARS], "methodCalls": calls }).to_string()
}

#[tokio::test]
async fn calendars_are_off_until_the_section_opens_them() {
    let host = Host::start("jmap_calendars_off", "").await;
    let rights = ["mail.mailbox.access", "calendar.access"];
    let jean = client(&host, ("jean", "alpha"), &rights).await;
    let session = jean.session().await;
    assert!(!session.to_string().contains(CALENDARS), "{session}");
    let body = request(json!([["CalendarEvent/get", {}, "0"]]));
    let reply = jean.send("POST", "/jmap/api", JSON, &body).await;
    assert_eq!(reply.status, 400);
    assert!(reply.body.contains("unknownCapability"), "{}", reply.body);
    host.stop().await;
}

#[tokio::test]
async fn mail_and_calendars_share_a_session() {
    let host = Host::start("jmap_calendars", &format!("calendars = true\n{DAV}")).await;
    let account = key(&host.account);
    let rights = ["mail.mailbox.access", "calendar.access"];
    let jean = client(&host, ("jean", "alpha"), &rights).await;
    let owner = identity(&host, "jean").await;
    let home = format!("/dav/alpha/calendars/{owner}/");
    let listed = jean.send("PROPFIND", &home, "Depth: 1\r\n", "").await;
    assert_eq!(listed.status, 207, "{}", listed.body);
    for (uid, text) in [
        ("visite", event("visite", "Visite", "")),
        (
            "medecin",
            event("medecin", "Ordonnance", "CLASS:PRIVATE\r\n"),
        ),
    ] {
        let address = format!("{home}agenda/{uid}.ics");
        let kind = "Content-Type: text/calendar\r\n";
        let made = jean.send("PUT", &address, kind, &text).await;
        assert_eq!(made.status, 201, "{}", made.body);
    }

    // Un seul compte personnel, sous l'identifiant du courrier
    let session = jean.session().await;
    assert_eq!(
        session["accounts"].as_object().unwrap().len(),
        1,
        "{session}"
    );
    let account = account.as_str();
    assert_eq!(
        session["primaryAccounts"][CALENDARS],
        json!(account),
        "{session}"
    );
    // Le courrier s'écrit toujours
    assert_eq!(
        session["accounts"][account]["isReadOnly"], false,
        "{session}"
    );
    let period = json!({ "after": "2027-01-01T00:00:00", "before": "2027-02-01T00:00:00" });
    let both = |account: &str| {
        request(json!([
            ["CalendarEvent/query", { "accountId": account, "filter": period, "expandRecurrences": true }, "0"],
            ["CalendarEvent/get", { "accountId": account, "#ids": { "resultOf": "0", "name": "CalendarEvent/query", "path": "/ids" } }, "1"]
        ]))
    };
    let reply = jean.send("POST", "/jmap/api", JSON, &both(account)).await;
    assert!(
        reply.body.contains("Visite") && reply.body.contains("Ordonnance"),
        "{}",
        reply.body
    );

    // Léa, sans courrier, lit l'agenda partagé ; l'événement privé n'est qu'un créneau
    let lea = person(&host, "lea", "alpha").await;
    let lea_client = client(&host, ("lea", "alpha"), &["calendar.access"]).await;
    let refused = lea_client
        .send("POST", "/jmap/api", JSON, &both(&owner))
        .await;
    assert!(refused.body.contains("accountNotFound"), "{}", refused.body);
    run(
        &host.client,
        &format!(
            "LET $calendar = SELECT VALUE id FROM ONLY calendar_collection WHERE owner = auth_identity:`{owner}` LIMIT 1;
             RELATE auth_identity:`{lea}`->calendar_access->$calendar SET tenant = auth_organization:alpha, level = 'read', name = 'Jean', granted_by = auth_identity:`{owner}`;"
        ),
    )
    .await;
    let reply = lea_client
        .send("POST", "/jmap/api", JSON, &both(&owner))
        .await;
    assert!(reply.body.contains("Visite"), "{}", reply.body);
    assert!(reply.body.contains("medecin"), "{}", reply.body);
    assert!(!reply.body.contains("Ordonnance"), "{}", reply.body);

    assert_eq!(host.metric("calendars.unreadable"), 0);
    assert!(host.metric("calendars.search.done") >= 2);
    eventually("mémoire rendue", || host.memory() == 0).await;
    host.stop().await;
}
