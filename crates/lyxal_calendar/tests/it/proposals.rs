// SPDX-License-Identifier: AGPL-3.0-only

//! Contre-propositions entre collègues et par courrier : l'organisateur les voit, décide, et rien ne
//! change sans lui.

use crate::{
    invitations::{listed, meeting, read, team},
    mailing::{correspondents, last},
    support::{Bench, Person, Reply},
};
use lyxal_surreal::ToSql;
use surrealdb::types::RecordId;

const MEETING: &str = "agenda/reunion.ics";
const BRUNO: &str = "bruno@lyxal.test";
const CLIENT: &str = "client@ailleurs.test";
const CALENDAR: &[(&str, &str)] = &[("content-type", "text/calendar")];

/// Ce que l'interface dépose dans la boîte de départ.
fn asked(method: &str, lines: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Lyxal//UI//FR\r\nMETHOD:{method}\r\n\
         BEGIN:VEVENT\r\nUID:reunion\r\nDTSTAMP:20270101T000000Z\r\n{lines}\
         END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

pub(crate) fn later(comment: &str) -> String {
    let dates = "DTSTART:20270110T140000Z\r\nDTEND:20270110T150000Z\r\n";
    asked("COUNTER", &format!("{dates}COMMENT:{comment}\r\n"))
}

fn declined(guest: &str) -> String {
    let lines = format!("ATTENDEE:mailto:{guest}\r\nCOMMENT:Salle prise\r\n");
    asked("DECLINECOUNTER", &lines)
}

pub(crate) async fn post(person: &Person, text: &str) -> Reply {
    person.send("POST", "outbox/", CALENDAR, text).await
}

/// Messages de cette méthode dans la boîte d'arrivée.
async fn arrived(person: &Person, method: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for one in listed(person, "inbox/").await {
        let text = read(person, &one).await;
        if text.contains(&format!("METHOD:{method}\r\n")) {
            found.push((one, text));
        }
    }
    found
}

async fn invited(bench: &Bench, anne: &Person, guests: &[&str]) {
    let made = anne.put(MEETING, &meeting(guests)).await;
    assert_eq!(made.status, 201, "{}", made.body);
    bench.deliver().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_colleague_proposes_and_the_organizer_decides() {
    let (bench, anne, bruno) = team().await;
    invited(&bench, &anne, &[BRUNO]).await;
    let mine = read(&anne, MEETING).await;

    let sent = post(&bruno, &later("Plutôt à 14 h")).await;
    assert_eq!(sent.status, 200, "{}", sent.body);
    assert!(
        sent.body.contains("mailto:anne@lyxal.test"),
        "{}",
        sent.body
    );
    assert!(sent.body.contains("1.2;Delivered"));
    assert_eq!(bench.deliver().await, 1);
    let [(_, text)] = &arrived(&anne, "COUNTER").await[..] else {
        panic!("une contre-proposition attendue");
    };
    for line in [
        "DTSTART:20270110T140000Z",
        "COMMENT:Plutôt à 14 h",
        "SUMMARY:Chantier",
        "X-MS-OLK-ORIGINALSTART:20270110T090000Z",
    ] {
        assert!(text.contains(line), "{line} : {text}");
    }
    // Ni la date, ni la réponse de Bruno
    assert_eq!(read(&anne, MEETING).await, mine);

    // Une seconde remplace la première
    post(&bruno, &later("Ou alors à 14 h")).await;
    bench.deliver().await;
    let open = arrived(&anne, "COUNTER").await;
    assert!(open.len() == 1 && open[0].1.contains("Ou alors"));

    // Refusée : Bruno lit pourquoi, sa copie ne change pas
    let [copy] = &listed(&bruno, "agenda/").await[..] else {
        panic!("une copie attendue");
    };
    let theirs = read(&bruno, copy).await;
    let sent = post(&anne, &declined(BRUNO)).await;
    assert_eq!(sent.status, 200, "{}", sent.body);
    assert!(arrived(&anne, "COUNTER").await.is_empty());
    assert_eq!(bench.deliver().await, 1);
    let refused = arrived(&bruno, "DECLINECOUNTER").await;
    assert!(refused.len() == 1 && refused[0].1.contains("COMMENT:Salle prise"));
    assert_eq!(read(&bruno, copy).await, theirs);
    assert_eq!(read(&anne, MEETING).await, mine);

    // Acceptée : Anne déplace la réunion, Bruno la reçoit, la proposition disparaît
    post(&bruno, &later("Vraiment")).await;
    bench.deliver().await;
    let renamed = mine.replace("Chantier", "Toiture");
    assert_eq!(anne.put(MEETING, &renamed).await.status, 204);
    assert_eq!(arrived(&anne, "COUNTER").await.len(), 1);
    let moved = renamed
        .replace("T090000Z", "T140000Z")
        .replace("T100000Z", "T150000Z");
    assert_eq!(anne.put(MEETING, &moved).await.status, 204);
    assert!(arrived(&anne, "COUNTER").await.is_empty());
    bench.deliver().await;
    assert!(read(&bruno, copy)
        .await
        .contains("DTSTART:20270110T140000Z"));

    // Réunion supprimée avec une proposition ouverte ; l'invité ne la connaît plus ensuite
    post(&bruno, &later("Encore")).await;
    bench.deliver().await;
    assert_eq!(arrived(&anne, "COUNTER").await.len(), 1);
    anne.send("DELETE", MEETING, &[], "").await;
    assert!(arrived(&anne, "COUNTER").await.is_empty());
    let types: Vec<String> = bench
        .values("SELECT VALUE payload.method FROM event_outbox WHERE event_type = 'calendar.schedule.received' AND payload.method = 'COUNTER';")
        .await;
    assert_eq!(types.len(), 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_proposal_that_may_not_be_made_is_refused() {
    let (bench, anne, bruno) = team().await;
    invited(&bench, &anne, &[BRUNO]).await;
    let other = later("x").replace("UID:reunion", "UID:autre");
    for (person, text, status, reason) in [
        // L'organisateur change la date lui-même
        (&anne, later("x"), 403, "valid-organizer"),
        (&bruno, declined("anne@lyxal.test"), 403, "valid-organizer"),
        (&anne, declined(CLIENT), 403, "valid-organizer"),
        (&bruno, other, 404, ""),
        (
            &bruno,
            asked("COUNTER", "COMMENT:sans date\r\n"),
            400,
            "valid-scheduling-message",
        ),
    ] {
        let reply = post(person, &text).await;
        assert_eq!(reply.status, status, "{text}\n{}", reply.body);
        assert!(reply.body.contains(reason), "{}", reply.body);
    }
    assert_eq!(bench.deliver().await, 0);

    // Interdite par l'organisateur dès l'invitation, comme le fait Outlook
    anne.send("DELETE", MEETING, &[], "").await;
    let [gone] = &listed(&bruno, "agenda/").await[..] else {
        panic!("une copie attendue");
    };
    bench.deliver().await;
    bruno.send("DELETE", gone, &[], "").await;
    let closed = meeting(&[BRUNO]).replace(
        "SUMMARY:Chantier\r\n",
        "SUMMARY:Chantier\r\nX-MICROSOFT-DISALLOW-COUNTER:TRUE\r\n",
    );
    anne.put(MEETING, &closed).await;
    bench.deliver().await;
    assert_eq!(post(&bruno, &later("x")).await.status, 400);

    // Trop de messages dans la journée
    let own = meeting(&[BRUNO]).replace("UID:reunion", "UID:autre");
    anne.put("agenda/autre.ics", &own).await;
    bench.deliver().await;
    bench
        .run("UPSERT fn::calendar_message_day(auth_identity:bruno) SET origin = auth_identity:bruno, sent = 1000;")
        .await;
    let asked = later("x").replace("UID:reunion", "UID:autre");
    assert_eq!(post(&bruno, &asked).await.status, 507);
}

/// Une réunion d'une organisation d'ailleurs, et un invité d'ailleurs.
#[tokio::test(flavor = "multi_thread")]
async fn a_proposal_and_its_refusal_go_by_mail() {
    let (bench, anne, bruno) = correspondents().await;
    let theirs = meeting(&[BRUNO]).replace("anne@lyxal.test", CLIENT);
    assert_eq!(bruno.put(MEETING, &theirs).await.status, 201);
    let sent = post(&bruno, &later("Plutôt à 14 h")).await;
    assert!(sent.body.contains("1.1;"), "{}", sent.body);
    assert_eq!(bench.deliver().await, 1);
    let mail = last(&bench, 1).await;
    assert_eq!(
        (mail.method.as_str(), mail.subject.as_str(), &mail.to[..]),
        (
            "COUNTER",
            "Autre date proposée : Chantier",
            &[CLIENT.to_string()][..]
        )
    );
    assert!(mail.attached.is_none());
    for part in [
        "bruno@lyxal.test propose une autre date.",
        "10 janvier 2027 14:00 – 15:00 (UTC)",
        "Plutôt à 14 h",
    ] {
        assert!(
            mail.text.replace('\u{202f}', " ").contains(part),
            "{}",
            mail.text
        );
    }

    let own = meeting(&[CLIENT]).replace("UID:reunion", "UID:chez-nous");
    assert_eq!(anne.put("agenda/chez-nous.ics", &own).await.status, 201);
    bench.deliver().await;
    let refusal = declined(CLIENT).replace("UID:reunion", "UID:chez-nous");
    assert!(post(&anne, &refusal).await.body.contains("1.1;"));
    assert_eq!(bench.deliver().await, 1);
    let mail = last(&bench, 3).await;
    assert_eq!(
        (mail.method.as_str(), mail.subject.as_str()),
        ("DECLINECOUNTER", "Date maintenue : Chantier")
    );
    assert!(mail.text.contains("n'a pas retenu la date") && mail.text.contains("Salle prise"));

    // L'échec du refus se lit dans la réunion
    bench
        .run("LET $sent = (SELECT VALUE id FROM calendar_message WHERE method = 'DECLINECOUNTER');
              LET $told = fn::calendar_message_outcome({ message: <string> $sent[0], status: '5.2', reason: 'mail_failed' });
              IF !$told.ok OR !$told.data.noted { THROW 'refus'; };")
        .await;
    assert_eq!(bench.worker().note_failures().await.unwrap(), 1);
    let mine = read(&anne, "agenda/chez-nous.ics").await;
    assert!(mine.contains("SCHEDULE-STATUS=5.2:mailto:client@ailleurs.test"));
}

/// Occurrence du `day` janvier, proposée à 14 h.
fn later_on(day: u32) -> String {
    let lines = format!(
        "RECURRENCE-ID:202701{day}T090000Z\r\nDTSTART:202701{day}T140000Z\r\nDTEND:202701{day}T150000Z\r\n"
    );
    asked("COUNTER", &lines)
}

/// Occurrences proposées, `-` pour la réunion entière.
async fn open(anne: &Person) -> Vec<String> {
    let found = arrived(anne, "COUNTER").await.into_iter();
    let dates = found.map(|(_, text)| {
        let date = text.split("RECURRENCE-ID:").nth(1);
        date.map_or("-", |rest| &rest[6..8]).to_string()
    });
    let mut dates: Vec<_> = dates.collect();
    dates.sort();
    dates
}

/// Réunion de tous les jours : une date changée n'emporte que ses propositions.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_of_one_date_keeps_the_proposals_for_the_others() {
    let (bench, anne, bruno) = team().await;
    let daily = meeting(&[BRUNO]).replace("SUMMARY", "RRULE:FREQ=DAILY;COUNT=9\r\nSUMMARY");
    assert_eq!(anne.put(MEETING, &daily).await.status, 201);
    bench.deliver().await;
    for text in [
        later("Toujours à 14 h"),
        later_on(11),
        later_on(12),
        later_on(13),
    ] {
        assert_eq!(post(&bruno, &text).await.status, 200);
    }
    bench.deliver().await;
    assert_eq!(open(&anne).await, ["-", "11", "12", "13"]);

    // Le 11 à 14 h ; puis la même, autrement nommée
    let mine = read(&anne, MEETING).await;
    let head = mine.find("BEGIN:VEVENT").unwrap();
    let one = mine[head..]
        .replace(
            "RRULE:FREQ=DAILY;COUNT=9\r\n",
            "RECURRENCE-ID:20270111T090000Z\r\n",
        )
        .replace("20270110T09", "20270111T14")
        .replace("20270110T10", "20270111T15");
    let moved = mine.replace("END:VCALENDAR\r\n", &one);
    assert_eq!(anne.put(MEETING, &moved).await.status, 204);
    assert_eq!(open(&anne).await, ["-", "12", "13"]);

    // Le 12 annulé
    let rule = "RRULE:FREQ=DAILY;COUNT=9\r\n";
    let mine = read(&anne, MEETING).await;
    let cancelled = mine.replace(rule, &format!("{rule}EXDATE:20270112T090000Z\r\n"));
    assert_eq!(anne.put(MEETING, &cancelled).await.status, 204);
    assert_eq!(open(&anne).await, ["-", "13"]);

    // La règle change : plus aucune ne vaut
    let mine = read(&anne, MEETING).await;
    let every = mine.replace("FREQ=DAILY;COUNT=9", "FREQ=DAILY;INTERVAL=2;COUNT=9");
    assert_eq!(anne.put(MEETING, &every).await.status, 204);
    assert!(open(&anne).await.is_empty());
}

/// Ce que le handler de `mail.message.received` range pour Anne : le courrier `key` du client.
async fn received(bench: &Bench, key: &str, text: &str) -> String {
    let id = RecordId::new("calendar_message", key);
    let tenant = RecordId::new("auth_organization", "alpha");
    let sealed = bench.bodies.seal(&tenant, &id, text.as_bytes()).await;
    let sealed = sealed.unwrap();
    let query = "LET $account = (SELECT VALUE id FROM ONLY mail_account WHERE identity = auth_identity:anne LIMIT 1);
        LET $done = fn::calendar_mail_receive({ account: <string> $account, uid: 'reunion', message: { message: $id, method: 'COUNTER', sender: 'client@ailleurs.test', size: $size, content: $content, sealed_key: $sealed_key } });
        RETURN $done.data.outcome ?? $done.error.code;";
    let answer = bench.client.query(query).bind(("id", id.to_sql()));
    let answer = answer
        .bind(("size", i64::try_from(text.len()).unwrap()))
        .bind(("content", surrealdb::types::Bytes::from(sealed.content)))
        .bind(("sealed_key", sealed.sealed_key));
    let outcome: Option<String> = answer.await.unwrap().take(2).unwrap();
    outcome.unwrap()
}

/// Un événement relivré, ou la copie du courrier dans un autre dossier.
#[tokio::test(flavor = "multi_thread")]
async fn a_closed_proposal_does_not_come_back_with_the_same_mail() {
    let (bench, anne, _) = correspondents().await;
    invited(&bench, &anne, &[CLIENT]).await;
    let text = later("Plutôt à 14 h").replace(
        "COMMENT",
        &format!("ORGANIZER:mailto:anne@lyxal.test\r\nATTENDEE:mailto:{CLIENT}\r\nCOMMENT"),
    );
    assert_eq!(received(&bench, "premier", &text).await, "queued");
    assert_eq!(bench.deliver().await, 1);
    assert_eq!(arrived(&anne, "COUNTER").await.len(), 1);
    assert_eq!(received(&bench, "premier", &text).await, "duplicate");

    // Refusée
    assert_eq!(post(&anne, &declined(CLIENT)).await.status, 200);
    bench.deliver().await;
    assert_eq!(received(&bench, "premier", &text).await, "duplicate");
    bench.deliver().await;
    assert!(arrived(&anne, "COUNTER").await.is_empty());

    // Effacée de la boîte d'arrivée
    assert_eq!(received(&bench, "second", &text).await, "queued");
    bench.deliver().await;
    let [(address, _)] = &arrived(&anne, "COUNTER").await[..] else {
        panic!("une contre-proposition attendue");
    };
    assert_eq!(anne.send("DELETE", address, &[], "").await.status, 204);
    assert_eq!(received(&bench, "second", &text).await, "duplicate");
    bench.deliver().await;
    assert!(arrived(&anne, "COUNTER").await.is_empty());
}
