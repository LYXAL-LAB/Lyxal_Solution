// SPDX-License-Identifier: AGPL-3.0-only

//! Rappels : de l'écriture d'une alarme à l'événement publié.

use crate::support::{bench, Bench};
use lyxal_calendar::models::RemindersSetParams;
use lyxal_surreal::SurrealValue;
use std::time::{Duration, Instant};

#[derive(Debug, SurrealValue)]
struct Due {
    event_id: String,
    identity: String,
    secret: String,
    alarm_id: String,
}

/// Événement d'une heure, qui commence dans `minutes` minutes et sonne un quart d'heure avant.
async fn event(bench: &Bench, uid: &str, minutes: i64, lines: &str) -> String {
    let date = |minutes: i64| {
        format!(
            "RETURN [time::format(time::now() - 1d + {}m, '%Y%m%dT%H%M%SZ')];",
            1_440 + minutes
        )
    };
    let [start, end] = [minutes, minutes + 60].map(date);
    let start = bench.values::<String>(&start).await.remove(0);
    let end = bench.values::<String>(&end).await.remove(0);
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:{start}\r\nDTEND:{end}\r\nSUMMARY:Coulage dalle\r\nLOCATION:Lyon\r\n{lines}BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n")
}

async fn published(bench: &Bench) -> Vec<Due> {
    bench
        .values("SELECT <string> event_id AS event_id, payload.identity AS identity, payload.secret AS secret, payload.alarm_id AS alarm_id, created_at FROM event_outbox WHERE event_type = 'calendar.alarm.due' ORDER BY created_at;")
        .await
}

fn on(calendar: &str) -> RemindersSetParams {
    RemindersSetParams {
        calendar: calendar.to_string(),
        enabled: true,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_nodes_send_a_reminder_once_and_make_up_for_an_outage() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.calendars.reminders_set(on("agenda")).await.unwrap();
    // Déjà passée à l'écriture : elle ne sonne pas ; plus tard : pas encore
    for (uid, minutes) in [("passe", 5), ("demain", 1_440)] {
        let text = event(&bench, uid, minutes, "").await;
        assert_eq!(
            jean.put(&format!("agenda/{uid}.ics"), &text).await.status,
            201
        );
    }
    let nodes = [bench.reminders(), bench.reminders()];
    for node in &nodes {
        node.pass().await.unwrap();
    }
    assert!(published(&bench).await.is_empty());

    // Hôte arrêté deux heures : ce qui a sonné sans être fini est rappelé
    let text = event(&bench, "arret", -10, "").await;
    jean.put("agenda/arret.ics", &text).await;
    bench
        .run("UPDATE calendar_alarm SET since = time::now() - 2h, due_at = time::now() - 2h WHERE object.uid = 'arret';")
        .await;
    let (one, two) = tokio::join!(nodes[0].pass(), nodes[1].pass());
    one.unwrap();
    two.unwrap();
    for node in &nodes {
        node.pass().await.unwrap();
    }
    let sent = published(&bench).await;
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].identity, "auth_identity:jean");
    let secret = bench.opened(&sent[0].event_id, &sent[0].secret);
    assert_eq!(
        secret,
        serde_json::json!({ "title": "Coulage dalle", "place": "Lyon" })
    );
    // L'objet terminé n'est plus suivi, celui de demain attend
    let rows: Vec<String> = bench
        .values("SELECT VALUE object.uid FROM calendar_alarm;")
        .await;
    assert_eq!(rows, ["demain"]);

    // Un nœud arrêté entre sa réservation et sa conclusion : le rappel part quand le bail expire
    let text = event(&bench, "repris", 10, "").await;
    jean.put("agenda/repris.ics", &text).await;
    let row = "UPDATE calendar_alarm SET since = time::now() - 1h, due_at = time::now() WHERE object.uid = 'repris';";
    bench.run(row).await;
    bench
        .run("fn::calendar_alarm_claim({ lease_seconds: 60 });")
        .await;
    nodes[1].pass().await.unwrap();
    assert_eq!(published(&bench).await.len(), 1);
    bench
        .run("UPDATE calendar_alarm SET due_at = time::now() WHERE object.uid = 'repris';")
        .await;
    nodes[1].pass().await.unwrap();
    assert_eq!(published(&bench).await.len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_person_is_told_what_their_rights_allow() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    let marie = bench.colleague("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let grant = lyxal_calendar::models::AccessGrantParams {
        calendar: "agenda".to_string(),
        grantee: "auth_identity:marie".to_string(),
        level: lyxal_calendar::models::AccessLevel::Read,
        name: None,
    };
    jean.calendars.access_grant(grant).await.unwrap();
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let shared: Vec<String> = bench
        .values("SELECT VALUE key FROM calendar_view WHERE identity = auth_identity:marie AND collection.owner = auth_identity:jean;")
        .await;
    marie.calendars.reminders_set(on(&shared[0])).await.unwrap();
    jean.calendars.reminders_set(on("agenda")).await.unwrap();

    let ring = "UPDATE calendar_alarm SET since = time::now() - 1h, due_at = time::now();";
    let node = bench.reminders();
    for (uid, lines, told) in [
        (
            "public",
            "",
            &["auth_identity:jean", "auth_identity:marie"][..],
        ),
        ("prive", "CLASS:PRIVATE\r\n", &["auth_identity:jean"]),
        ("annule", "STATUS:CANCELLED\r\n", &[]),
    ] {
        let text = event(&bench, uid, 10, lines).await;
        jean.put(&format!("agenda/{uid}.ics"), &text).await;
        bench.run(ring).await;
        node.pass().await.unwrap();
        let mut found: Vec<_> = published(&bench).await;
        found.sort_by(|a, b| a.identity.cmp(&b.identity));
        let people: Vec<_> = found.iter().map(|due| due.identity.as_str()).collect();
        assert_eq!(people, told, "{uid}");
        // Le même rappel pour tous
        assert!(found
            .windows(2)
            .all(|two| two[0].alarm_id == two[1].alarm_id));
        bench.run("DELETE event_outbox;").await;
    }

    // Partage retiré : plus rien pour Marie
    bench.run("DELETE calendar_access;").await;
    let text = event(&bench, "seul", 10, "").await;
    jean.put("agenda/seul.ics", &text).await;
    bench.run(ring).await;
    node.pass().await.unwrap();
    let sent = published(&bench).await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].identity, "auth_identity:jean");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_unreadable_text_is_retried_later() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.calendars.reminders_set(on("agenda")).await.unwrap();
    let text = event(&bench, "a", 10, "").await;
    jean.put("agenda/a.ics", &text).await;
    bench
        .run("UPDATE calendar_body SET content = <bytes> 'abime';")
        .await;
    let node = bench.reminders();
    node.pass().await.unwrap();
    let attempts: Vec<i64> = bench
        .values("SELECT VALUE attempts FROM calendar_alarm WHERE due_at > time::now() + 8s;")
        .await;
    assert_eq!(attempts, [1]);
    assert!(published(&bench).await.is_empty());
}

/// Mille rappels à la même minute, et ce qu'une alarme coûte à l'enregistrement.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, en version optimisée"]
async fn a_thousand_reminders_at_once() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.calendars.reminders_set(on("agenda")).await.unwrap();
    let ringing = event(&bench, "UID", 10, "").await;
    let (head, rest) = ringing.split_once("BEGIN:VALARM").unwrap();
    let (_, tail) = rest.split_once("END:VALARM\r\n").unwrap();
    let quiet = format!("{head}{tail}");
    let mut times = [Vec::new(), Vec::new()];
    for number in 0..1_000 {
        // L'un après l'autre : même taille d'agenda, même machine
        for (kind, text) in [(0, &quiet), (1, &ringing)] {
            let uid = format!("n{number}-{kind}");
            let text = text.replace("UID:UID", &format!("UID:{uid}"));
            let start = Instant::now();
            jean.put(&format!("agenda/{uid}.ics"), &text).await;
            times[kind].push(start.elapsed());
        }
    }
    for (name, mut times) in ["PUT sans alarme", "PUT avec alarme"].iter().zip(times) {
        times.sort();
        let at = |part: usize| times[(times.len() - 1) * part / 100];
        println!("{name} : médiane {:.2?}, 95e {:.2?}", at(50), at(95));
    }
    // Une personne ne reçoit pas mille rappels : la borne est levée pour la mesure
    bench
        .run("DEFINE FUNCTION OVERWRITE fn::calendar_reminder_take($identity: any) { RETURN true; };")
        .await;
    bench
        .run("UPDATE calendar_alarm SET since = time::now() - 1h, due_at = time::now();")
        .await;
    let start = Instant::now();
    let node = bench.reminders();
    while node.pass().await.unwrap() == Duration::ZERO {}
    println!("1 000 rappels : {:.2?}", start.elapsed());
    assert_eq!(published(&bench).await.len(), 1_000);
}
