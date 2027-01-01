// SPDX-License-Identifier: AGPL-3.0-only

//! Agenda partagé entre deux personnes : droits, événements privés masqués.

use crate::support::{bench, event, Bench, Person};
use lyxal_calendar::models::{
    AccessGrantParams, AccessLevel, AccessListParams, AccessRevokeParams, SharedListParams,
    SharedSetParams,
};

const SECRETS: [&str; 6] = [
    "Rendez-vous médical",
    "Cabinet",
    "dossier",
    "medecin@",
    "X-NOTE",
    "Rappel",
];

fn private(uid: &str) -> String {
    let lines =
        "SUMMARY:Rendez-vous médical\r\nLOCATION:Cabinet\r\nDESCRIPTION:Apporter le dossier\r\n\
         CLASS:CONFIDENTIAL\r\nORGANIZER;CN=Docteur:mailto:medecin@lyxal.test\r\nX-NOTE:x\r\n\
         RRULE:FREQ=WEEKLY;COUNT=3\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:Rappel\r\n\
         TRIGGER:-PT1H\r\nEND:VALARM\r\n";
    event(uid, "x").replace("SUMMARY:x\r\n", lines)
}

pub async fn share(jean: &Person, level: AccessLevel) {
    let params = AccessGrantParams {
        calendar: "agenda".into(),
        grantee: "auth_identity:marie".into(),
        level,
        name: Some("Agenda de Jean".into()),
    };
    jean.calendars.access_grant(params).await.unwrap();
}

/// Adresse de l'agenda de Jean chez Marie.
async fn shared(marie: &Person) -> Option<String> {
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let shared = marie.calendars.shared_list(SharedListParams::default());
    let shared = shared.await.unwrap().into_iter().next()?;
    (!shared.hidden).then(|| format!("{}/", shared.calendar.unwrap()))
}

async fn team() -> (Bench, Person, Person) {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    let marie = bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for (name, text) in [
        ("public", event("public", "Chantier")),
        ("prive", private("prive")),
    ] {
        let made = jean.put(&format!("agenda/{name}.ics"), &text).await;
        assert_eq!(made.status, 201, "{}", made.body);
    }
    (bench, jean, marie)
}

async fn sync(person: &Person, address: &str, token: &str) -> (u16, String, String) {
    let body = format!("<sync-collection xmlns=\"DAV:\"><sync-token>{token}</sync-token><sync-level>1</sync-level><prop><getetag/></prop></sync-collection>");
    let xml = [("content-type", "application/xml")];
    let reply = person.send("REPORT", address, &xml, &body).await;
    let token = reply.between("<d:sync-token>", "</d:sync-token>");
    (reply.status, token.to_string(), reply.body)
}

async fn search(person: &Person, address: &str, words: &str) -> String {
    let body = format!("<C:calendar-query xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><prop><C:calendar-data/></prop><C:filter><C:comp-filter name=\"VCALENDAR\"><C:comp-filter name=\"VEVENT\"><C:prop-filter name=\"SUMMARY\"><C:text-match>{words}</C:text-match></C:prop-filter></C:comp-filter></C:comp-filter></C:filter></C:calendar-query>");
    let headers = [("content-type", "application/xml"), ("depth", "1")];
    let reply = person.send("REPORT", address, &headers, &body).await;
    assert_eq!(reply.status, 207, "{}", reply.body);
    reply.body
}

fn hides(text: &str) {
    for secret in SECRETS {
        assert!(!text.contains(secret), "{secret} : {text}");
    }
}

#[tokio::test]
async fn a_reader_sees_private_events_as_busy_only() {
    let (_bench, jean, marie) = team().await;
    assert_eq!(shared(&marie).await, None);
    share(&jean, AccessLevel::Read).await;
    let agenda = shared(&marie).await.unwrap();

    let body = "<propfind xmlns=\"DAV:\"><prop><displayname/><current-user-privilege-set/><owner/></prop></propfind>";
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    let seen = marie.send("PROPFIND", &agenda, &xml, body).await;
    assert!(seen.body.contains("Agenda de Jean"), "{}", seen.body);
    assert!(seen.body.contains("<d:read/>") && !seen.body.contains("<d:write/>"));
    assert!(!seen.body.contains("principals/marie"), "{}", seen.body);

    let open = marie
        .send("GET", &format!("{agenda}public.ics"), &[], "")
        .await;
    assert_eq!(
        (open.status, open.body.as_str()),
        (200, event("public", "Chantier").as_str())
    );

    // Toutes les lectures masquent : une adresse, une recherche, l'export
    let hidden = marie
        .send("GET", &format!("{agenda}prive.ics"), &[], "")
        .await;
    assert_eq!(hidden.status, 200);
    for kept in [
        "Occupé",
        "CLASS:PRIVATE",
        "UID:prive",
        "DTSTART:20270110T090000Z",
        "COUNT=3",
    ] {
        assert!(hidden.body.contains(kept), "{kept} : {}", hidden.body);
    }
    hides(&hidden.body);
    let export = marie.send("GET", &agenda, &[], "").await;
    assert_eq!(export.status, 200);
    assert!(export.body.contains("Chantier") && export.body.contains("Occupé"));
    hides(&export.body);
    let busy = search(&marie, &agenda, "Occupé").await;
    assert!(busy.contains("prive.ics"), "{busy}");
    hides(&busy);
    assert!(!search(&marie, &agenda, "médical").await.contains(".ics"));

    // Occupé ou libre : les heures d'un événement privé, rien d'autre
    let range = "<C:free-busy-query xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><C:time-range start=\"20270110T000000Z\" end=\"20270111T000000Z\"/></C:free-busy-query>";
    let xml = [("content-type", "application/xml")];
    let busy = marie.send("REPORT", &agenda, &xml, range).await;
    assert_eq!(busy.status, 200, "{}", busy.body);
    assert!(
        busy.body.contains("FBTYPE=BUSY:20270110T09"),
        "{}",
        busy.body
    );
    assert!(!busy.body.contains("Chantier") && !busy.body.contains("Occupé"));
    hides(&busy.body);

    // Le propriétaire garde tout, sous un autre `ETag`
    let own = jean.send("GET", "agenda/prive.ics", &[], "").await;
    assert_eq!(own.body, private("prive"));
    assert_ne!(own.header("etag"), hidden.header("etag"));
    let same = [("if-none-match", hidden.header("etag"))];
    let again = marie
        .send("GET", &format!("{agenda}prive.ics"), &same, "")
        .await;
    assert_eq!(again.status, 304);
}

#[tokio::test]
async fn a_date_the_owner_declined_is_free_for_a_reader() {
    let (_bench, jean, marie) = team().await;
    let guest = |lines: &str, answer: &str| {
        format!(
            "SUMMARY:x\r\nCLASS:PRIVATE\r\nORGANIZER:mailto:client@ailleurs.test\r\n\
             ATTENDEE;PARTSTAT={answer}:mailto:jean@lyxal.test\r\n{lines}"
        )
    };
    let series = event("r", "x").replace(
        "SUMMARY:x\r\n",
        &guest("RRULE:FREQ=DAILY;COUNT=2\r\n", "ACCEPTED"),
    );
    let date = event("r", "x")
        .replace(
            "SUMMARY:x\r\n",
            &guest("RECURRENCE-ID:20270111T090000Z\r\n", "DECLINED"),
        )
        .replace("DTSTART:20270110", "DTSTART:20270111")
        .replace("DTEND:20270110", "DTEND:20270111");
    let (_, date) = date.split_once("BEGIN:VEVENT").unwrap();
    let (head, end) = series.rsplit_once("END:VCALENDAR").unwrap();
    let (date, _) = date.rsplit_once("END:VCALENDAR").unwrap();
    let text = format!("{head}BEGIN:VEVENT{date}END:VCALENDAR{end}");
    let made = jean.put("agenda/r.ics", &text).await;
    assert_eq!(made.status, 201, "{} {text}", made.body);
    share(&jean, AccessLevel::Read).await;
    let agenda = shared(&marie).await.unwrap();

    let seen = marie.send("GET", &format!("{agenda}r.ics"), &[], "").await;
    assert_eq!(seen.status, 200);
    assert_eq!(
        seen.body.matches("TRANSP:TRANSPARENT").count(),
        1,
        "{}",
        seen.body
    );
    assert!(!seen.body.contains("PARTSTAT") && !seen.body.contains("jean@"));
    let range = "<C:free-busy-query xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><C:time-range start=\"20270111T000000Z\" end=\"20270112T000000Z\"/></C:free-busy-query>";
    let xml = [("content-type", "application/xml")];
    let busy = marie.send("REPORT", &agenda, &xml, range).await;
    assert_eq!(busy.status, 200, "{}", busy.body);
    assert!(!busy.body.contains("20270111T09"), "{}", busy.body);
}

#[tokio::test]
async fn busy_time_follows_the_answer_of_the_owner() {
    let (_bench, jean, marie) = team().await;
    let answers = [
        ("refuse", "PUBLIC", "DECLINED", "03"),
        ("masque", "PRIVATE", "DECLINED", "05"),
        ("peut", "PUBLIC", "TENTATIVE", "11"),
        ("secret", "PRIVATE", "TENTATIVE", "13"),
        ("oui", "PUBLIC", "ACCEPTED", "15"),
    ];
    for (name, class, answer, hour) in answers {
        let text = event(name, "x")
            .replace(
                "SUMMARY:x\r\n",
                &format!(
                    "SUMMARY:x\r\nCLASS:{class}\r\nORGANIZER:mailto:client@ailleurs.test\r\n\
                     ATTENDEE;PARTSTAT={answer}:mailto:jean@lyxal.test\r\n"
                ),
            )
            .replace("20270110T09", &format!("20270112T{hour}"))
            .replace("20270110T10", &format!("20270112T{hour}"));
        let text = text.replace("DTEND:20270112", "DURATION:PT30M\r\nX-FIN:20270112");
        let made = jean.put(&format!("agenda/{name}.ics"), &text).await;
        assert_eq!(made.status, 201, "{} {text}", made.body);
    }
    share(&jean, AccessLevel::Read).await;
    let agenda = shared(&marie).await.unwrap();
    let range = "<C:free-busy-query xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><C:time-range start=\"20270112T000000Z\" end=\"20270113T000000Z\"/></C:free-busy-query>";
    let xml = [("content-type", "application/xml")];
    for busy in [
        marie.send("REPORT", &agenda, &xml, range).await,
        jean.send("REPORT", "agenda/", &xml, range).await,
    ] {
        assert_eq!(busy.status, 200, "{}", busy.body);
        for (hour, kind) in [("11", "-TENTATIVE"), ("13", "-TENTATIVE"), ("15", "")] {
            let period = format!("FBTYPE=BUSY{kind}:20270112T{hour}");
            assert!(busy.body.contains(&period), "{period} {}", busy.body);
        }
        assert_eq!(busy.body.matches("FREEBUSY;").count(), 3, "{}", busy.body);
    }
}

#[tokio::test]
async fn a_reader_changes_nothing() {
    let (_bench, jean, marie) = team().await;
    share(&jean, AccessLevel::Read).await;
    let agenda = shared(&marie).await.unwrap();
    let (public, new) = (format!("{agenda}public.ics"), format!("{agenda}n.ics"));
    assert_eq!(
        marie.put(&public, &event("public", "Autre")).await.status,
        403
    );
    assert_eq!(marie.put(&new, &event("n", "Nouveau")).await.status, 403);
    assert_eq!(marie.send("DELETE", &public, &[], "").await.status, 403);
    marie.put("agenda/a.ics", &event("a", "À moi")).await;

    let into = marie.destination(&new);
    let into = [("destination", into.as_str())];
    let mine = marie.destination("agenda/pris.ics");
    let mine = [("destination", mine.as_str())];
    for method in ["MOVE", "COPY"] {
        let refused = marie.send(method, "agenda/a.ics", &into, "").await;
        assert_eq!(refused.status, 403, "{method} : {}", refused.body);
    }
    let taken = marie.send("MOVE", &public, &mine, "").await;
    assert_eq!(taken.status, 403);
    assert!(taken.body.contains("unbind") && taken.body.contains("public.ics"));
    // Une copie chez soi n'emporte que ce qu'on voit
    let copied = marie
        .send("COPY", &format!("{agenda}prive.ics"), &mine, "")
        .await;
    assert_eq!(copied.status, 201, "{}", copied.body);
    hides(&marie.send("GET", "agenda/pris.ics", &[], "").await.body);
    let stale = [mine[0], ("if-match", "\"ancien-1\"")];
    let source = format!("{agenda}prive.ics");
    assert_eq!(marie.send("COPY", &source, &stale, "").await.status, 412);
    let kept = jean.send("GET", "agenda/public.ics", &[], "").await;
    assert_eq!(kept.body, event("public", "Chantier"));
}

#[tokio::test]
async fn a_changed_level_makes_the_software_read_again() {
    let (_bench, jean, marie) = team().await;
    share(&jean, AccessLevel::Read).await;
    let agenda = shared(&marie).await.unwrap();
    let hidden = format!("{agenda}prive.ics");
    let (status, token, first) = sync(&marie, &agenda, "").await;
    assert_eq!(status, 207);
    assert!(first.contains("prive.ics"));
    let masked = marie.send("GET", &hidden, &[], "").await;
    let masked = masked.header("etag").to_string();
    assert!(first.contains(masked.trim_matches('"')), "{first}");
    let (status, token, none) = sync(&marie, &agenda, &token).await;
    assert!(status == 207 && !none.contains(".ics"), "{none}");

    share(&jean, AccessLevel::Write).await;
    let (status, _, stale) = sync(&marie, &agenda, &token).await;
    assert!(
        status == 403 && stale.contains("valid-sync-token"),
        "{stale}"
    );
    // La copie masquée, encore sur le téléphone, n'écrase pas l'événement
    let old = [("if-match", masked.as_str())];
    let refused = marie.send("PUT", &hidden, &old, &private("prive")).await;
    assert_eq!(refused.status, 412);
    let whole = marie.send("GET", &hidden, &[], "").await;
    assert_eq!(whole.body, private("prive"));
    assert_ne!(whole.header("etag"), masked);

    // Marie écrit chez Jean ; ce qu'il a déjà reçu reste valable
    let (_, before, _) = sync(&jean, "agenda/", "").await;
    let made = marie
        .put(&format!("{agenda}n.ics"), &event("n", "Réunion"))
        .await;
    assert_eq!(made.status, 201, "{}", made.body);
    let (_, _, changes) = sync(&jean, "agenda/", &before).await;
    assert!(changes.contains("n.ics") && !changes.contains("public.ics"));

    share(&jean, AccessLevel::Read).await;
    assert_eq!(
        marie
            .put(&format!("{agenda}n.ics"), &event("n", "x"))
            .await
            .status,
        403
    );
}

#[tokio::test]
async fn a_shared_calendar_leaves_with_its_share() {
    let (_bench, jean, marie) = team().await;
    share(&jean, AccessLevel::FreeBusy).await;
    // Occupé ou libre seulement : pas de dossier à lire
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let only = marie
        .calendars
        .shared_list(SharedListParams::default())
        .await
        .unwrap();
    assert!(only.len() == 1 && only[0].calendar.is_none() && only[0].owner.is_none());

    share(&jean, AccessLevel::Write).await;
    let agenda = shared(&marie).await.unwrap();
    let list = AccessListParams {
        calendar: "agenda".into(),
    };
    let list = jean.calendars.access_list(list).await.unwrap();
    assert!(list.len() == 1 && list[0].level == AccessLevel::Write);

    // Effacer l'agenda d'un autre l'ôte de chez soi, sans rien effacer chez lui
    assert_eq!(marie.send("DELETE", &agenda, &[], "").await.status, 204);
    assert_eq!(
        marie
            .send("PROPFIND", &agenda, &[("depth", "0")], "")
            .await
            .status,
        404
    );
    assert_eq!(shared(&marie).await, None);
    assert_eq!(
        jean.send("GET", "agenda/prive.ics", &[], "").await.status,
        200
    );
    let back = only[0].collection.clone();
    let back = SharedSetParams {
        collection: record(&back),
        hidden: false,
    };
    assert!(!marie.calendars.shared_set(back).await.unwrap().hidden);
    assert_eq!(shared(&marie).await, Some(agenda.clone()));

    let end = AccessRevokeParams {
        calendar: "agenda".into(),
        grantee: "auth_identity:marie".into(),
    };
    assert!(jean.calendars.access_revoke(end).await.unwrap().removed);
    for (method, address) in [
        ("PROPFIND", agenda.clone()),
        ("GET", format!("{agenda}public.ics")),
    ] {
        let gone = marie.send(method, &address, &[("depth", "0")], "").await;
        assert_eq!(gone.status, 404, "{method}");
    }
    let lost = marie.put(&format!("{agenda}z.ics"), &event("z", "z")).await;
    assert_eq!(lost.status, 409);
}

fn record(id: &lyxal_calendar::models::CalendarRecordId) -> String {
    let surrealdb::types::RecordIdKey::String(key) = &id.key else {
        panic!("clé inattendue")
    };
    format!("calendar_collection:{key}")
}
