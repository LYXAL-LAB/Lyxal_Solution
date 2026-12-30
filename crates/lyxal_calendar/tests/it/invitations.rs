// SPDX-License-Identifier: AGPL-3.0-only

//! Réunion entre collègues, d'un agenda à l'autre.

use crate::support::{bench, event, Bench, Person, Reply};
use lyxal_calendar::models::{AccessGrantParams, AccessLevel, SharedListParams};
use std::time::Instant;

pub const DEPTH: &[(&str, &str)] = &[("depth", "1")];

/// Réunion d'Anne, avec `guests`.
pub fn meeting(guests: &[&str]) -> String {
    let mut lines = String::from(
        "SUMMARY:Chantier\r\nORGANIZER:mailto:anne@lyxal.test\r\n\
         ATTENDEE;PARTSTAT=ACCEPTED:mailto:anne@lyxal.test\r\n",
    );
    for guest in guests {
        lines.push_str(&format!(
            "ATTENDEE;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:{guest}\r\n"
        ));
    }
    event("reunion", "x").replace("SUMMARY:x\r\n", &lines)
}

pub async fn team() -> (Bench, Person, Person) {
    let bench = bench().await;
    let anne = bench.colleague("anne").await;
    let bruno = bench.colleague("bruno").await;
    for one in [&anne, &bruno] {
        one.send("PROPFIND", "", DEPTH, "").await;
    }
    (bench, anne, bruno)
}

/// Texte déplié d'un objet.
pub async fn read(person: &Person, address: &str) -> String {
    let reply = person.send("GET", address, &[], "").await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    reply.body.replace("\r\n ", "")
}

/// Adresses que rend une liste, sans la collection elle-même.
fn members(reply: &Reply) -> Vec<String> {
    let all = reply.body.split("href>").skip(1).step_by(2);
    let all = all.filter_map(|one| one.split_once("</").map(|(one, _)| one.to_string()));
    all.filter(|one| one.ends_with(".ics")).collect()
}

pub async fn listed(person: &Person, address: &str) -> Vec<String> {
    members(&person.send("PROPFIND", address, DEPTH, "").await)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_meeting_lives_in_both_calendars() {
    let (bench, anne, bruno) = team().await;
    let sent = meeting(&["bruno@lyxal.test", "client@ailleurs.test"]);
    let made = anne.put("agenda/reunion.ics", &sent).await;
    assert_eq!(made.status, 201, "{}", made.body);
    // Le texte rangé n'est pas celui reçu : le logiciel doit le relire
    assert_eq!(made.header("etag"), "");
    let mine = read(&anne, "agenda/reunion.ics").await;
    assert!(
        mine.contains("SCHEDULE-STATUS=1.2:mailto:bruno@lyxal.test"),
        "{mine}"
    );
    assert!(mine.contains("SCHEDULE-STATUS=1.1:mailto:client@ailleurs.test"));

    assert!(listed(&bruno, "agenda/").await.is_empty());
    // Bruno et le client
    assert_eq!(bench.deliver().await, 2);
    let [copy] = &listed(&bruno, "agenda/").await[..] else {
        panic!("une copie attendue");
    };
    let text = read(&bruno, copy).await;
    assert!(
        text.contains("SUMMARY:Chantier") && !text.contains("SCHEDULE-STATUS"),
        "{text}"
    );

    // Elle est aussi dans sa boîte d'arrivée, jusqu'à ce que son logiciel l'efface
    let [arrived] = &listed(&bruno, "inbox/").await[..] else {
        panic!("un message attendu");
    };
    assert!(read(&bruno, arrived).await.contains("METHOD:REQUEST"));
    let ask = format!("<C:calendar-multiget xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><D:prop><D:getetag/><C:calendar-data/></D:prop><D:href>{arrived}</D:href></C:calendar-multiget>");
    let headers = [("content-type", "application/xml"), ("depth", "1")];
    let many = bruno.send("REPORT", "inbox/", &headers, &ask).await;
    assert_eq!(many.status, 207, "{}", many.body);
    assert!(many.body.contains("METHOD:REQUEST"), "{}", many.body);
    assert_eq!(bruno.put("inbox/autre.ics", &sent).await.status, 403);
    assert_eq!(bruno.send("DELETE", arrived, &[], "").await.status, 204);
    assert_eq!(bruno.send("DELETE", arrived, &[], "").await.status, 404);
    assert_eq!(listed(&bruno, "agenda/").await.len(), 1);

    // Réponse de Bruno
    let yes = text.replace(
        "PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:bruno",
        "PARTSTAT=ACCEPTED:mailto:bruno",
    );
    let answered = bruno.put(copy, &yes).await;
    assert_eq!(answered.status, 204, "{}", answered.body);
    assert!(read(&bruno, copy)
        .await
        .contains("ORGANIZER;SCHEDULE-STATUS=1.2:"));
    assert_eq!(bench.deliver().await, 1);
    let mine = read(&anne, "agenda/reunion.ics").await;
    assert!(mine.contains("ATTENDEE;PARTSTAT=ACCEPTED") && mine.contains(":mailto:bruno"));
    assert!(
        !mine.contains("NEEDS-ACTION;RSVP=TRUE;SCHEDULE-STATUS=1.2"),
        "{mine}"
    );

    // Nouvelle heure
    let later = mine
        .replace("T090000Z", "T130000Z")
        .replace("T100000Z", "T140000Z");
    assert_eq!(anne.put("agenda/reunion.ics", &later).await.status, 204);
    assert_eq!(bench.deliver().await, 2);
    let text = read(&bruno, copy).await;
    assert!(
        text.contains("DTSTART:20270110T130000Z") && text.contains("NEEDS-ACTION"),
        "{text}"
    );

    // Annulation
    let gone = anne.send("DELETE", "agenda/reunion.ics", &[], "").await;
    assert_eq!(gone.status, 204);
    assert_eq!(bench.deliver().await, 2);
    assert!(read(&bruno, copy).await.contains("STATUS:CANCELLED"));
    // Bruno efface une réunion annulée : personne n'est prévenu
    assert_eq!(bruno.send("DELETE", copy, &[], "").await.status, 204);
    assert_eq!(bench.deliver().await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_applied_twice_changes_nothing() {
    let (bench, anne, bruno) = team().await;
    anne.put("agenda/reunion.ics", &meeting(&["bruno@lyxal.test"]))
        .await;
    bench.deliver().await;
    let copy = listed(&bruno, "agenda/").await.remove(0);
    let before = bruno.send("GET", &copy, &[], "").await;
    bench
        .run("UPDATE calendar_message SET state = 'pending', due_at = time::now() - 1s, lease = NONE;")
        .await;
    assert_eq!(bench.deliver().await, 1);
    let after = bruno.send("GET", &copy, &[], "").await;
    assert_eq!(after.header("etag"), before.header("etag"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_first_invitation_opens_a_calendar() {
    let bench = bench().await;
    let anne = bench.colleague("anne").await;
    let claire = bench.colleague("claire").await;
    // Collègue sans droit d'avoir un agenda
    bench.person("denis").await;
    anne.send("PROPFIND", "", DEPTH, "").await;
    let sent = meeting(&["claire@lyxal.test", "denis@lyxal.test"]);
    assert_eq!(anne.put("agenda/reunion.ics", &sent).await.status, 201);
    let mine = read(&anne, "agenda/reunion.ics").await;
    // Par courrier, comme quelqu'un d'ailleurs
    assert!(mine.contains("SCHEDULE-STATUS=1.1:mailto:denis@lyxal.test"));
    assert_eq!(bench.deliver().await, 2);
    assert_eq!(listed(&claire, "agenda/").await.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_delegate_invites_for_the_owner() {
    let (bench, anne, bruno) = team().await;
    let claire = bench.colleague("claire").await;
    let grant = AccessGrantParams {
        calendar: "agenda".into(),
        grantee: "auth_identity:claire".into(),
        level: AccessLevel::Write,
        name: None,
    };
    anne.calendars.access_grant(grant).await.unwrap();
    claire.send("PROPFIND", "", DEPTH, "").await;
    let shared = claire.calendars.shared_list(SharedListParams::default());
    let shared = shared.await.unwrap().remove(0).calendar.unwrap();
    let sent = meeting(&["bruno@lyxal.test"]);
    let made = claire.put(&format!("{shared}/reunion.ics"), &sent).await;
    assert_eq!(made.status, 201, "{}", made.body);
    assert_eq!(bench.deliver().await, 1);
    let copy = listed(&bruno, "agenda/").await.remove(0);
    assert!(read(&bruno, &copy).await.contains("ORGANIZER:mailto:anne"));

    // Un lecteur seul n'invite personne
    let grant = AccessGrantParams {
        calendar: "agenda".into(),
        grantee: "auth_identity:claire".into(),
        level: AccessLevel::Read,
        name: None,
    };
    anne.calendars.access_grant(grant).await.unwrap();
    let later = sent.replace("T090000Z", "T093000Z");
    for name in ["reunion.ics", "autre.ics"] {
        let refused = claire.put(&format!("{shared}/{name}"), &later).await;
        assert_eq!(refused.status, 403, "{}", refused.body);
    }
    assert_eq!(bench.deliver().await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_meeting_has_one_place_and_one_organizer() {
    let (bench, anne, bruno) = team().await;
    let sent = meeting(&["bruno@lyxal.test"]);
    anne.put("agenda/reunion.ics", &sent).await;
    let made = anne.send("MKCALENDAR", "projets/", &[], "").await;
    assert_eq!(made.status, 201, "{}", made.body);
    let twice = anne.put("projets/reunion.ics", &sent).await;
    assert_eq!(twice.status, 403);
    assert!(twice.body.contains("unique-scheduling-object-resource"));
    assert!(twice.body.contains("/agenda/reunion.ics"), "{}", twice.body);
    bench.deliver().await;

    let copy = listed(&bruno, "agenda/").await.remove(0);
    let text = read(&bruno, &copy).await;
    let stolen = text.replace("ORGANIZER:mailto:anne", "ORGANIZER:mailto:bruno");
    let stolen = bruno.put(&copy, &stolen).await;
    assert_eq!(stolen.status, 403);
    assert!(
        stolen.body.contains("same-organizer-in-all-components"),
        "{}",
        stolen.body
    );
    assert_eq!(bench.deliver().await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn software_finds_the_boxes() {
    let (_bench, anne, _) = team().await;
    let asked = "<propfind xmlns=\"DAV:\"><prop><resourcetype/><current-user-privilege-set/></prop></propfind>";
    let headers = [("depth", "1"), ("content-type", "application/xml")];
    let home = anne.send("PROPFIND", "", &headers, asked).await;
    for name in [
        "inbox/",
        "outbox/",
        "schedule-inbox",
        "schedule-outbox",
        "schedule-deliver",
        "schedule-send",
    ] {
        assert!(home.body.contains(name), "{name}");
    }
    for name in ["inbox/", "outbox/"] {
        assert_eq!(anne.send("DELETE", name, &[], "").await.status, 403);
        assert_eq!(anne.send("MKCALENDAR", name, &[], "").await.status, 403);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, en version optimisée"]
async fn measures_of_a_large_meeting() {
    let bench = bench().await;
    let anne = bench.colleague("anne").await;
    anne.send("PROPFIND", "", DEPTH, "").await;
    let mut guests = Vec::new();
    for number in 0..199 {
        bench.colleague(&format!("p{number}")).await;
        guests.push(format!("p{number}@lyxal.test"));
    }
    let guests: Vec<_> = guests.iter().map(String::as_str).collect();
    let start = Instant::now();
    let made = anne.put("agenda/reunion.ics", &meeting(&guests)).await;
    assert_eq!(made.status, 201, "{}", made.body);
    println!("réunion de 200 personnes : {:.1?}", start.elapsed());
    let start = Instant::now();
    assert_eq!(bench.deliver().await, 199);
    println!("199 remises : {:.1?}", start.elapsed());
    let start = Instant::now();
    let alone = anne.put("agenda/seul.ics", &event("seul", "Seul")).await;
    assert_eq!(alone.status, 201);
    println!("rendez-vous sans invité : {:.1?}", start.elapsed());
}

/// Demande d'Anne sur la journée des essais.
pub fn question(guests: &[&str]) -> String {
    let guests = guests
        .iter()
        .map(|one| format!("ATTENDEE:mailto:{one}\r\n"));
    let guests: String = guests.collect();
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nMETHOD:REQUEST\r\n\
         BEGIN:VFREEBUSY\r\nUID:question\r\nDTSTAMP:20270101T000000Z\r\n\
         DTSTART:20270110T000000Z\r\nDTEND:20270111T000000Z\r\n\
         ORGANIZER:mailto:anne@lyxal.test\r\n{guests}END:VFREEBUSY\r\nEND:VCALENDAR\r\n"
    )
}

pub const CALENDAR: &[(&str, &str)] = &[("content-type", "text/calendar; charset=utf-8")];

/// Anne voit quand Bruno est pris, par ses événements et par ses réponses, sans aucun titre.
#[tokio::test(flavor = "multi_thread")]
async fn a_colleague_says_when_they_are_busy() {
    let (bench, anne, bruno) = team().await;
    let asked = question(&["bruno@lyxal.test", "client@ailleurs.test"]);
    let ask = || anne.send("POST", "outbox/", CALENDAR, &asked);
    let free = ask().await;
    assert_eq!(free.status, 200, "{}", free.body);
    assert!(free.body.contains("2.0;Success") && !free.body.contains("FREEBUSY;"));
    assert!(free.body.contains("3.7;Invalid calendar user"));

    assert_eq!(
        anne.put("agenda/r.ics", &meeting(&["bruno@lyxal.test"]))
            .await
            .status,
        201
    );
    assert_eq!(bench.deliver().await, 1);
    const HOUR: &str = "20270110T090000Z/20270110T100000Z";
    let waiting = ask().await;
    assert!(
        waiting.body.contains(&format!("BUSY-TENTATIVE:{HOUR}")),
        "{}",
        waiting.body
    );
    let own = event("dentiste", "Dentiste")
        .replace("T09", "T14")
        .replace("T10", "T15");
    assert_eq!(bruno.put("agenda/d.ics", &own).await.status, 201);
    let busy = ask().await.body;
    assert!(
        busy.contains("BUSY:20270110T140000Z/20270110T150000Z"),
        "{busy}"
    );
    assert!(!busy.contains("Dentiste") && !busy.contains("Chantier"));

    // On ne demande qu'en son nom
    let other = asked.replace("ORGANIZER:mailto:anne", "ORGANIZER:mailto:bruno");
    let refused = anne.send("POST", "outbox/", CALENDAR, &other).await;
    assert_eq!(refused.status, 403);
    assert!(refused.body.contains("valid-organizer"));
}

/// Vingt collègues, cent événements chacun, une semaine demandée.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "mesure"]
async fn measures_availability() {
    let bench = bench().await;
    let anne = bench.colleague("anne").await;
    anne.send("PROPFIND", "", DEPTH, "").await;
    let mut names = Vec::new();
    for n in 0..20 {
        let one = bench.colleague(&format!("c{n}")).await;
        one.send("PROPFIND", "", DEPTH, "").await;
        for i in 0..100 {
            let day = format!("202701{:02}T", 1 + i % 28);
            let text = event(&format!("e{i}"), "Essai").replace("20270110T", &day);
            assert_eq!(
                one.put(&format!("agenda/e{i}.ics"), &text).await.status,
                201
            );
        }
        names.push(format!("c{n}@lyxal.test"));
    }
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let asked = question(&names).replace("DTEND:20270111", "DTEND:20270117");
    let started = Instant::now();
    let reply = anne.send("POST", "outbox/", CALENDAR, &asked).await;
    println!(
        "20 collègues, 100 événements chacun, une semaine : {:?}",
        started.elapsed()
    );
    assert_eq!(reply.body.matches("2.0;Success").count(), 20);
}
