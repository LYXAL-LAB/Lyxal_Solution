// SPDX-License-Identifier: AGPL-3.0-only

//! `Schedule-Tag`, heures de travail et agenda par défaut, entre deux personnes.

use crate::{
    invitations::{listed, meeting, question, read, team, CALENDAR, DEPTH},
    support::{event, Bench, Person, Reply},
};

const MEETING: &str = "agenda/reunion.ics";
const TAG: &str = "If-Schedule-Tag-Match";

async fn tags(person: &Person, address: &str) -> (String, String) {
    let reply = person.send("GET", address, &[], "").await;
    let head = person.send("HEAD", address, &[], "").await;
    assert_eq!(head.header("schedule-tag"), reply.header("schedule-tag"));
    let tag = |name| reply.header(name).to_string();
    (tag("etag"), tag("schedule-tag"))
}

async fn put_if(person: &Person, address: &str, (name, tag): (&str, &str), text: &str) -> Reply {
    let headers = [(name, tag), CALENDAR[0]];
    person.send("PUT", address, &headers, text).await
}

/// Bruno répond à la réunion d'Anne ; la réponse n'est pas encore remise.
async fn answer(bruno: &Person, status: &str) {
    let copy = listed(bruno, "agenda/").await.remove(0);
    let text = read(bruno, &copy).await;
    let line = text
        .lines()
        .find(|line| line.ends_with("mailto:bruno@lyxal.test"));
    let said = format!("ATTENDEE;PARTSTAT={status}:mailto:bruno@lyxal.test");
    let done = bruno.put(&copy, &text.replace(line.unwrap(), &said)).await;
    assert_eq!(done.status, 204, "{}", done.body);
}

async fn invited() -> (Bench, Person, Person) {
    let (bench, anne, bruno) = team().await;
    let made = anne.put(MEETING, &meeting(&["bruno@lyxal.test"])).await;
    assert_eq!(made.status, 201, "{}", made.body);
    // L'`ETag` est tu (texte complété), pas le `Schedule-Tag`
    assert_eq!(made.header("etag"), "");
    assert_eq!(made.header("schedule-tag"), tags(&anne, MEETING).await.1);
    assert_eq!(bench.deliver().await, 1);
    (bench, anne, bruno)
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_arrived_meanwhile_is_kept() {
    let (bench, anne, bruno) = invited().await;
    let text = read(&anne, MEETING).await;
    let (etag, tag) = tags(&anne, MEETING).await;
    assert!(tag.starts_with('"') && tag.len() > 2, "{tag}");
    answer(&bruno, "ACCEPTED").await;
    assert_eq!(bench.deliver().await, 1);
    let (answered, same) = tags(&anne, MEETING).await;
    assert_ne!(answered, etag);
    assert_eq!(same, tag);

    // Le texte lu avant la réponse, changé par Anne
    let renamed = text.replace("SUMMARY:Chantier", "SUMMARY:Toiture");
    let late = put_if(&anne, MEETING, ("If-Match", &etag), &renamed).await;
    assert_eq!(late.status, 412);
    let done = put_if(&anne, MEETING, (TAG, &tag), &renamed).await;
    assert_eq!(done.status, 204, "{}", done.body);
    assert_eq!(done.header("etag"), "");
    let stored = read(&anne, MEETING).await;
    assert!(
        stored.contains("SUMMARY:Toiture") && stored.contains("PARTSTAT=ACCEPTED;"),
        "{stored}"
    );
    assert!(!stored.contains("NEEDS-ACTION"), "{stored}");
    let (_, new) = tags(&anne, MEETING).await;
    assert_ne!(new, tag);
    assert_eq!(done.header("schedule-tag"), new);
    assert_eq!(bench.deliver().await, 1);
    let copy = listed(&bruno, "agenda/").await.remove(0);
    let text = read(&bruno, &copy).await;
    assert!(text.contains("SUMMARY:Toiture") && text.contains("PARTSTAT=ACCEPTED"));

    // L'ancien tag ne vaut plus, pour aucune écriture
    let to = anne.destination("agenda/ailleurs.ics");
    for method in ["PUT", "DELETE", "COPY", "MOVE"] {
        let headers = [(TAG, tag.as_str()), ("Destination", &to), CALENDAR[0]];
        let refused = anne.send(method, MEETING, &headers, &renamed).await;
        assert_eq!(refused.status, 412, "{method}");
    }
    assert_eq!(listed(&anne, "agenda/").await.len(), 1);
}

/// Sans la condition, le texte du logiciel vaut tel quel, comme avec `If-Match`.
#[tokio::test(flavor = "multi_thread")]
async fn without_the_tag_the_text_is_taken_as_it_is() {
    let (bench, anne, bruno) = invited().await;
    let text = read(&anne, MEETING).await;
    answer(&bruno, "DECLINED").await;
    bench.deliver().await;
    assert_eq!(anne.put(MEETING, &text).await.status, 204);
    assert!(read(&anne, MEETING).await.contains("NEEDS-ACTION"));
}

/// Réponse et écriture en même temps : jamais refusée, jamais perdue.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_and_a_write_at_the_same_time() {
    let (bench, anne, bruno) = invited().await;
    for turn in 0..12 {
        let status = ["ACCEPTED", "DECLINED"][turn % 2];
        let text = read(&anne, MEETING).await;
        let (_, tag) = tags(&anne, MEETING).await;
        answer(&bruno, status).await;
        let line = text.lines().find(|line| line.starts_with("SUMMARY:"));
        let text = text.replace(line.unwrap(), &format!("SUMMARY:Tour {turn}"));
        let (done, _) = tokio::join!(put_if(&anne, MEETING, (TAG, &tag), &text), bench.deliver());
        assert_eq!(done.status, 204, "{}", done.body);
        bench.deliver().await;
        let stored = read(&anne, MEETING).await;
        assert!(
            stored.contains(&format!("SUMMARY:Tour {turn}")) && stored.contains(status),
            "{stored}"
        );
    }
}

/// Un rendez-vous sans invité n'a pas de tag ; chez l'invité, sa réponse le change, pas celle d'un
/// autre.
#[tokio::test(flavor = "multi_thread")]
async fn only_meetings_have_a_tag() {
    let (bench, anne, bruno) = team().await;
    let claire = bench.colleague("claire").await;
    claire.send("PROPFIND", "", DEPTH, "").await;
    assert_eq!(
        anne.put("agenda/s.ics", &event("s", "Seul")).await.status,
        201
    );
    assert_eq!(tags(&anne, "agenda/s.ics").await.1, "");
    let any = put_if(&anne, "agenda/s.ics", (TAG, "\"x\""), &event("s", "Seule")).await;
    assert_eq!(any.status, 412);

    let guests = ["bruno@lyxal.test", "claire@lyxal.test"];
    anne.put(MEETING, &meeting(&guests)).await;
    bench.deliver().await;
    let copy = listed(&bruno, "agenda/").await.remove(0);
    let (_, received) = tags(&bruno, &copy).await;
    answer(&bruno, "ACCEPTED").await;
    let (_, said) = tags(&bruno, &copy).await;
    assert_ne!(said, received);
    answer(&claire, "DECLINED").await;
    // Claire ne répond qu'à Anne
    bench.deliver().await;
    let text = read(&bruno, &copy).await;
    assert!(!text.contains("PARTSTAT=DECLINED"), "{text}");
    assert_eq!(tags(&bruno, &copy).await.1, said);

    // Propriété, et tag suivi d'un déplacement
    let asked = "<propfind xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><prop><C:schedule-tag/></prop></propfind>";
    let one = anne
        .send("PROPFIND", MEETING, &[("depth", "0")], asked)
        .await;
    let (_, tag) = tags(&anne, MEETING).await;
    assert!(
        one.body.contains(&format!("schedule-tag>{tag}<")),
        "{}",
        one.body
    );
    let to = anne.destination("agenda/ailleurs.ics");
    let headers = [(TAG, tag.as_str()), ("Destination", &to)];
    let moved = anne.send("MOVE", MEETING, &headers, "").await;
    assert_eq!(moved.status, 201);
    let (_, new) = tags(&anne, "agenda/ailleurs.ics").await;
    assert_ne!(new, tag);
    assert_eq!(moved.header("schedule-tag"), new);
}

const WEEK: &str =
    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nBEGIN:VAVAILABILITY\r\n\
     UID:v\r\nDTSTAMP:20260101T000000Z\r\nBEGIN:AVAILABLE\r\nUID:a\r\nDTSTAMP:20260101T000000Z\r\n\
     SUMMARY:Bureau secret\r\nDTSTART:20270103T080000Z\r\nDTEND:20270103T160000Z\r\n\
     RRULE:FREQ=DAILY\r\nEND:AVAILABLE\r\nEND:VAVAILABILITY\r\nEND:VCALENDAR\r\n";

/// `PROPPATCH` de la boîte d'arrivée.
async fn settle(person: &Person, action: &str, properties: &str) -> Reply {
    let body = format!(
        "<propertyupdate xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><{action}><prop>\
         {properties}</prop></{action}></propertyupdate>"
    );
    person.send("PROPPATCH", "inbox/", &[], &body).await
}

fn hours(text: &str) -> String {
    format!("<C:calendar-availability><![CDATA[{text}]]></C:calendar-availability>")
}

fn favourite(address: &str) -> String {
    format!(
        "<C:schedule-default-calendar-URL><href>{address}</href></C:schedule-default-calendar-URL>"
    )
}

async fn settings(person: &Person) -> Reply {
    let asked = "<propfind xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><prop>\
                 <C:calendar-availability/><C:schedule-default-calendar-URL/></prop></propfind>";
    let reply = person
        .send("PROPFIND", "inbox/", &[("depth", "0")], asked)
        .await;
    assert_eq!(reply.status, 207);
    reply
}

#[tokio::test(flavor = "multi_thread")]
async fn working_hours_are_told_to_colleagues() {
    let (bench, anne, bruno) = team().await;
    let ask = || async {
        let asked = question(&["bruno@lyxal.test"]);
        anne.send("POST", "outbox/", CALENDAR, &asked).await.body
    };
    let set = settle(&bruno, "set", &hours(WEEK)).await;
    assert!(set.body.contains("200 OK"), "{}", set.body);
    assert!(settings(&bruno)
        .await
        .body
        .contains("SUMMARY:Bureau secret"));
    assert!(!settings(&anne).await.body.contains("Bureau"));
    // Rien en clair dans la base
    let clear: Vec<bool> = bench
        .values("SELECT VALUE string::contains(<string> encoding::base64::encode(content), 'QkVHSU46') FROM calendar_inbox")
        .await;
    assert_eq!(clear, [false]);

    let own = event("d", "Dentiste").replace("T100000Z", "T180000Z");
    assert_eq!(bruno.put("agenda/d.ics", &own).await.status, 201);
    let told = ask().await;
    for line in [
        "BUSY:20270110T090000Z/20270110T180000Z",
        "BUSY-UNAVAILABLE:20270110T000000Z/20270110T080000Z",
        "BUSY-UNAVAILABLE:20270110T180000Z/20270111T000000Z",
    ] {
        assert!(told.contains(line), "{told}");
    }
    assert!(!told.contains("Bureau") && !told.contains("Dentiste"));

    // Elles ne disent rien d'un agenda
    let query = "<C:free-busy-query xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><C:time-range \
                 start=\"20270110T000000Z\" end=\"20270111T000000Z\"/></C:free-busy-query>";
    let one = bruno.send("REPORT", "agenda/", DEPTH, query).await;
    assert!(
        one.body.contains("FREEBUSY") && !one.body.contains("UNAVAILABLE"),
        "{}",
        one.body
    );

    // Illisibles : refusées, les anciennes restent
    for bad in [
        "",
        "x",
        &WEEK.replace("20270103T080000Z", "20270103T080000"),
    ] {
        let refused = settle(&bruno, "set", &hours(bad)).await;
        assert!(
            refused.body.contains("valid-calendar-data"),
            "{}",
            refused.body
        );
    }
    assert!(ask().await.contains("BUSY-UNAVAILABLE"));

    // Devenues illisibles chez l'hôte : jamais « libre »
    bench
        .run("UPDATE calendar_inbox SET content = <bytes> 'autre chose';")
        .await;
    let asked = question(&["bruno@lyxal.test"]);
    let broken = anne.try_send("POST", "outbox/", CALENDAR, &asked).await;
    let broken = broken.map(|reply| reply.body).unwrap_or_default();
    assert!(!broken.contains("2.0;Success"), "{broken}");

    let gone = settle(&bruno, "remove", "<C:calendar-availability/>").await;
    assert!(gone.body.contains("200 OK"), "{}", gone.body);
    assert!(!ask().await.contains("UNAVAILABLE"));
    assert!(settings(&bruno).await.body.contains("404 Not Found"));
}

#[tokio::test(flavor = "multi_thread")]
async fn invitations_arrive_in_the_chosen_calendar() {
    let (bench, anne, bruno) = team().await;
    let home = "/dav/alpha/calendars/bruno";
    assert!(settings(&bruno)
        .await
        .body
        .contains(&format!("{home}/agenda/")));
    assert_eq!(
        bruno.send("MKCALENDAR", "chantier/", &[], "").await.status,
        201
    );
    let tasks = "<C:mkcalendar xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><set><prop>\
                 <C:supported-calendar-component-set><C:comp name=\"VTODO\"/></C:supported-calendar-component-set>\
                 </prop></set></C:mkcalendar>";
    assert_eq!(
        bruno.send("MKCALENDAR", "taches/", &[], tasks).await.status,
        201
    );
    for wrong in [
        "taches/",
        "absent/",
        "inbox/",
        "",
        "chantier/a.ics",
        "../anne/agenda/",
    ] {
        let refused = settle(&bruno, "set", &favourite(&format!("{home}/{wrong}"))).await;
        assert!(
            refused.body.contains("valid-schedule-default-calendar-URL"),
            "{wrong} {}",
            refused.body
        );
    }
    // Tout ou rien
    let both = favourite(&format!("{home}/chantier/")) + hours("x").as_str();
    assert!(settle(&bruno, "set", &both).await.body.contains("424"));
    let other = favourite(&format!("{home}/chantier/")) + "<displayname>x</displayname>";
    assert!(settle(&bruno, "set", &other).await.body.contains("403"));
    assert!(settings(&bruno)
        .await
        .body
        .contains(&format!("{home}/agenda/")));

    let both =
        favourite(&format!("https://dav.example.test{home}/chantier/")) + hours(WEEK).as_str();
    let set = settle(&bruno, "set", &both).await;
    assert!(
        !set.body.contains("403") && set.body.contains("200 OK"),
        "{}",
        set.body
    );
    let read = settings(&bruno).await.body;
    assert!(read.contains(&format!("{home}/chantier/")) && read.contains("VAVAILABILITY"));

    let sent = meeting(&["bruno@lyxal.test"]);
    anne.put(MEETING, &sent).await;
    assert_eq!(bench.deliver().await, 1);
    assert_eq!(listed(&bruno, "chantier/").await.len(), 1);
    assert!(listed(&bruno, "agenda/").await.is_empty());

    // Supprimé : accepté, le premier le remplace
    assert_eq!(bruno.send("DELETE", "chantier/", &[], "").await.status, 204);
    assert!(settings(&bruno)
        .await
        .body
        .contains(&format!("{home}/agenda/")));
    let next = sent.replace("UID:reunion", "UID:autre");
    anne.put("agenda/autre.ics", &next).await;
    bench.deliver().await;
    assert_eq!(listed(&bruno, "agenda/").await.len(), 1);
    // Rendu au serveur
    assert!(settle(&bruno, "set", &favourite(""))
        .await
        .body
        .contains("200 OK"));
}
