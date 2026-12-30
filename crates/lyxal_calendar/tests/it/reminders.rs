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

/// Alarme retirée puis remise pendant qu'un nœud l'examine : son examen périmé ne dit plus rien.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_alarm_removed_and_set_again_makes_an_old_examination_stale() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.calendars.reminders_set(on("agenda")).await.unwrap();
    let ringing = event(&bench, "a", 60, "").await;
    let (head, rest) = ringing.split_once("BEGIN:VALARM").unwrap();
    let quiet = format!("{head}{}", rest.split_once("END:VALARM\r\n").unwrap().1);
    let claim = "SELECT VALUE data.items[0].generation FROM [fn::calendar_alarm_claim({})];";
    jean.put("agenda/a.ics", &ringing).await;
    let old = bench.values::<i64>(claim).await[0];
    jean.put("agenda/a.ics", &quiet).await;
    jean.put("agenda/a.ics", &ringing).await;
    let new = bench.values::<i64>(claim).await[0];
    let conclude = format!(
        "SELECT VALUE error.code ?? 'accepté' FROM [fn::calendar_alarm_commit({{ object: <string> (SELECT VALUE object FROM ONLY calendar_alarm LIMIT 1), generation: {old}, until: time::now() }})];"
    );
    assert_eq!(
        bench.values::<String>(&conclude).await,
        ["CALENDAR_ALARM_STALE"]
    );
    let rows = "SELECT VALUE generation FROM calendar_alarm;";
    assert_eq!(bench.values::<i64>(rows).await, [new]);
    assert!(new > old, "{new} après {old}");
}

/// `total` collègues abonnés à l'agenda de jean, partagé à toute l'organisation ; les premiers, dans
/// l'ordre des identifiants, n'ont plus le droit d'avoir un agenda.
async fn subscribers(bench: &Bench, total: usize, without: usize) {
    bench
        .run(&format!(
            "LET $home = (SELECT VALUE id FROM ONLY calendar_collection WHERE owner = auth_identity:jean LIMIT 1);
             RELATE auth_organization:alpha->calendar_access->$home SET tenant = auth_organization:alpha, level = 'read', name = 'A';
             FOR $n IN 0..{total} {{
                 LET $who = type::record('auth_identity', 'p' + <string> (10000 + $n));
                 CREATE $who CONTENT {{ schema: auth_identity_schema:default_v1, traits: {{ email: 'p' + <string> $n + '@lyxal.test' }} }} RETURN NONE;
                 LET $member = (RELATE ONLY $who->auth_member_of->auth_organization:alpha);
                 IF $n >= {without} {{ LET $role = $member.id; RELATE $role->auth_has_role->auth_role:agenda RETURN NONE; }};
                 CREATE calendar_view CONTENT {{ tenant: auth_organization:alpha, identity: $who, collection: $home, key: 'partage', name: 'A', reminders: 'on' }} RETURN NONE;
             }};"
        ))
        .await;
}

/// Tout abonné est prévenu, une fois, même si la première page n'a que des personnes sans droit.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_subscriber_of_a_large_calendar_is_told() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let text = event(&bench, "a", 10, "").await;
    jean.put("agenda/a.ics", &text).await;
    subscribers(&bench, 1_250, 500).await;
    bench
        .run("UPDATE calendar_alarm SET since = time::now() - 1h, due_at = time::now();")
        .await;
    bench.reminders().pass().await.unwrap();
    let sent = published(&bench).await;
    let people: std::collections::BTreeSet<_> = sent.iter().map(|due| &due.identity).collect();
    assert_eq!((people.len(), sent.len()), (750, 750));
    assert!(bench
        .values::<String>("SELECT VALUE <string> id FROM calendar_alarm;")
        .await
        .is_empty());
}

/// Un nœud s'arrête après cinq cents personnes : le suivant reprend à la suivante, avec le même examen.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_outage_between_two_pages_tells_nobody_twice() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let text = event(&bench, "a", 10, "").await;
    jean.put("agenda/a.ics", &text).await;
    subscribers(&bench, 620, 0).await;
    bench
        .run("UPDATE calendar_alarm SET since = time::now() - 1h, due_at = time::now();")
        .await;
    // Arrêt : ni la suite, ni l'échec ne sont écrits
    let broken = ["publish($row: any, $one: any)", "fail($params: object)"].map(|name| {
        format!("DEFINE FUNCTION OVERWRITE fn::calendar_alarm_{name} {{ THROW 'arrêt'; }};")
    });
    let files = [
        include_str!("../../functions/calendar_reminder.surql"),
        &format!(
            "DEFINE FUNCTION OVERWRITE fn::essai_publish($row: any, $one: any) {{ {} }};",
            "fn::event_publish({ event_id: $one.event_id, event_type: 'calendar.alarm.due', producer: 'lyxal_calendar', source: $row.object, payload: { alarm_id: $one.alarm_id, identity: <string> $one.identity, secret: $one.secret }, metadata: {} })"
        ),
    ];
    bench.run(files[1]).await;
    let stops = broken[0].replace(
        "THROW 'arrêt';",
        "IF count(SELECT id FROM event_outbox WHERE event_type = 'calendar.alarm.due') >= 500 { THROW 'arrêt'; }; fn::essai_publish($row, $one);",
    );
    bench.run(&stops).await;
    bench.run(&broken[1]).await;
    let node = bench.reminders();
    node.pass().await.unwrap();
    let first = published(&bench).await;
    assert_eq!(first.len(), 500);

    // Le bail est encore tenu, puis il expire
    bench.run(files[0]).await;
    node.pass().await.unwrap();
    assert_eq!(published(&bench).await.len(), 500);
    bench
        .run("UPDATE calendar_alarm SET due_at = time::now();")
        .await;
    bench.reminders().pass().await.unwrap();
    let sent = published(&bench).await;
    let people: std::collections::BTreeSet<_> = sent.iter().map(|due| &due.identity).collect();
    let alarms: std::collections::BTreeSet<_> = sent.iter().map(|due| &due.alarm_id).collect();
    assert_eq!((people.len(), sent.len(), alarms.len()), (620, 620, 1));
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
