// SPDX-License-Identifier: AGPL-3.0-only

//! Fichiers `.ics` et `.vcf` importés à travers l'hôte : compte rendu, remise sans doublon,
//! personne d'invité, droits, bornes, arrêt du nœud.

use std::time::Duration;

use serde_json::{json, Value};
use tokio::time::sleep;
use tracing_subscriber::fmt::format;

use crate::dav::{Connection, Reply, EVENT, HOST};
use crate::imip::{meeting, Person, Site, CLIENT, JEAN};
use crate::submission::{run, value};

const ICS: &str = "Content-Type: text/calendar; charset=utf-8\r\n";
const VCF: &str = "Content-Type: text/vcard\r\n";
const PAUL: &str = "paul@alpha.test";

fn answer(reply: &Reply) -> Value {
    serde_json::from_str(&reply.body).unwrap_or_else(|_| panic!("{} {}", reply.status, reply.body))
}

/// Statut et code d'un refus.
pub(crate) fn refusal(reply: &Reply) -> (u16, String) {
    let answer = answer(reply);
    assert_eq!(
        (&answer["ok"], &answer["data"]),
        (&json!(false), &json!(null))
    );
    let code = answer["error"]["code"].as_str().unwrap();
    (reply.status, code.to_string())
}

/// Identifiant d'un import accepté.
fn accepted(reply: &Reply) -> String {
    assert_eq!(reply.status, 202, "{}", reply.body);
    let answer = answer(reply);
    answer["data"]["import"].as_str().unwrap().to_string()
}

async fn status(person: &Person, import: &str) -> Value {
    let path = format!("/api/v1/imports/{import}");
    let seen = person.ask("GET", &path, "", "").await;
    assert_eq!(seen.status, 200, "{}", seen.body);
    assert_eq!(seen.header("cache-control"), Some("private, no-store"));
    answer(&seen)["data"].clone()
}

/// Écrit dans la sortie de l'essai le message et le code des avertissements des imports, rien de
/// plus : un import interrompu ne dit pas pourquoi à la personne.
fn say_why() {
    let fields = format::debug_fn(|writer, field, value| match field.name() {
        "message" | "code" => write!(writer, "{field}={value:?} "),
        _ => Ok(()),
    });
    let _ = tracing_subscriber::fmt()
        .with_env_filter("off,lyxal_calendar::import=warn,lyxal_contacts::import=warn")
        .fmt_fields(fields)
        .with_test_writer()
        .try_init();
}

/// Remet un fichier et rend son suivi une fois fini.
async fn import(person: &Person, path: &str, kind: &str, file: &str) -> Value {
    say_why();
    let import = accepted(&person.ask("POST", path, kind, file).await);
    for _ in 0..300 {
        let seen = status(person, &import).await;
        if seen["state"] != "running" {
            return seen;
        }
        sleep(Duration::from_millis(100)).await;
    }
    panic!("import sans fin");
}

pub(crate) fn metric(site: &Site, name: &str) -> u64 {
    let dav = site.started.mail.snapshot().https.unwrap().dav.unwrap();
    dav.get(name).copied().unwrap_or_default()
}

/// Un agenda de `count` événements et d'une réunion avec un collègue et un client.
fn file(count: usize) -> String {
    of((0..count).map(|number| EVENT.replace("UID:rdv", &format!("UID:n{number}"))))
}

/// Les événements `events`, puis la réunion et un élément sans fin.
fn of(events: impl Iterator<Item = String>) -> String {
    let inside = |text: &str| {
        let from = text.find("BEGIN:VEVENT").unwrap();
        text[from..text.find("END:VCALENDAR").unwrap()].to_string()
    };
    let guests = [("NEEDS-ACTION", PAUL), ("NEEDS-ACTION", CLIENT)];
    let mut items: String = events.map(|event| inside(&event)).collect();
    items += &*inside(&meeting("reunion", JEAN, &guests));
    // Un élément sans fin est refusé seul
    items += "BEGIN:VEVENT\r\nUID:casse\r\n";
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nMETHOD:PUBLISH\r\n{items}END:VCALENDAR\r\n")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_calendar_file_is_imported_and_nobody_is_told() {
    let site = Site::start("imports_calendar").await;
    let jean = site.jean();
    let paul = Person::new(&site, "imports_calendar", "paul", "alpha").await;
    let path = "/api/v1/calendars/agenda/import";

    let first = import(&jean, path, ICS, &file(3)).await;
    assert_eq!(
        (&first["state"], &first["total"]),
        (&json!("done"), &json!(5)),
        "{first}"
    );
    assert_eq!(
        (&first["counts"]["created"], &first["counts"]["refused"]),
        (&json!(4), &json!(1))
    );
    let issue = json!([{ "rank": 5, "code": "CALENDAR_IMPORT_ITEM_INVALID" }]);
    assert_eq!(first["issues"], issue);
    assert_eq!(jean.members(&jean.agenda).await.len(), 4);

    // Remis, avec l'un ou l'autre choix : rien de plus
    for choice in ["", "?duplicates=replace&elsewhere=import"] {
        let again = import(&jean, &format!("{path}{choice}"), ICS, &file(3)).await;
        assert_eq!(again["counts"]["unchanged"], 4, "{again}");
        assert_eq!(jean.members(&jean.agenda).await.len(), 4);
    }

    // La réunion se modifie et se supprime sans que personne l'apprenne
    let mut found = None;
    for one in jean.members(&jean.agenda).await {
        let text = jean.read(&one).await;
        if text.contains("UID:reunion") {
            found = Some((one, text));
        }
    }
    let (address, text) = found.unwrap();
    let moved = text.replace("20270110T090000Z", "20270111T090000Z");
    assert_ne!(moved, text);
    assert_eq!(jean.put(&address, &moved).await.status, 204);
    assert_eq!(jean.ask("DELETE", &address, "", "").await.status, 204);
    let messages = "RETURN array::len(SELECT * FROM calendar_message)";
    assert_eq!(value::<i64>(&site.client, messages).await, 0);
    assert!(paul.members(&paul.agenda).await.is_empty());
    assert!(site.messages(0).await.is_empty());

    // Les mesures ne disent que des nombres
    assert_eq!(metric(&site, "imports.done"), 3);
    assert_eq!(
        (
            metric(&site, "imports.written"),
            metric(&site, "imports.refused")
        ),
        (4, 3)
    );
    site.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_contacts_file_is_imported_once() {
    let site = Site::start("imports_contacts").await;
    let jean = site.jean();
    let home = jean
        .agenda
        .replace("calendars", "contacts")
        .replace("agenda/", "");
    let listed = jean.ask("PROPFIND", &home, "Depth: 1\r\n", "").await;
    let mut books = listed.body.split(&home).skip(1);
    let book = books.find_map(|one| one.split_once("/</"));
    let book = book.unwrap_or_else(|| panic!("{}", listed.body)).0;
    let card = |number: usize| {
        format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:c{number}\r\nFN:Client {number}\r\nN:Client;{number};;;\r\nEMAIL:c{number}@ailleurs.test\r\nEND:VCARD\r\n")
    };
    let file: String = (0..5).map(card).collect();
    // Le sixième est le premier sous un autre `UID`
    let file = file + &*card(0).replace("UID:c0", "UID:autre");
    let path = format!("/api/v1/contacts/{book}/import");
    let first = import(&jean, &format!("{path}?similar=skip"), VCF, &file).await;
    let counts = |seen: &Value| {
        ["created", "unchanged", "similar", "refused"]
            .map(|one| seen["counts"][one].as_i64().unwrap())
    };
    assert_eq!(
        (&first["state"], counts(&first)),
        (&json!("done"), [5, 0, 1, 0]),
        "{first}"
    );
    let again = import(&jean, &path, "Content-Type: text/x-vcard\r\n", &file).await;
    assert_eq!(counts(&again), [1, 5, 1, 0], "{again}");
    // Un agenda n'est pas un carnet
    let wrong = jean.ask("POST", &path, ICS, &file).await;
    assert_eq!(
        refusal(&wrong),
        (415, "GROUPWARE_API_MEDIA_TYPE".to_string())
    );
    site.stop().await;
}

/// Paul et l'agenda de jean : son adresse chez lui.
pub(crate) async fn shared(site: &Site, paul: &Person, level: &str) -> String {
    run(
        &site.client,
        &format!("LET $agenda = (SELECT VALUE id FROM ONLY calendar_collection WHERE owner = (SELECT VALUE identity FROM ONLY auth_session:jean) LIMIT 1);
         LET $paul = (SELECT VALUE identity FROM ONLY auth_session:paul);
         DELETE calendar_access;
         RELATE $paul->calendar_access->$agenda CONTENT {{ tenant: auth_organization:alpha, level: '{level}', name: 'De Jean' }};"),
    )
    .await;
    let home = paul.agenda.trim_end_matches("agenda/");
    let listed = paul.ask("PROPFIND", home, "Depth: 1\r\n", "").await;
    let names = listed.body.split(home).skip(1);
    let mut names = names.filter_map(|one| Some(one.split_once("/</")?.0));
    let name = names.find(|one| !matches!(*one, "agenda" | "inbox" | "outbox"));
    name.unwrap_or_else(|| panic!("{}", listed.body))
        .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_who_writes_there_imports_there() {
    let site = Site::start("imports_rights").await;
    let jean = site.jean();
    let paul = Person::new(&site, "imports_rights", "paul", "alpha").await;
    let olga = crate::imip_received::olga(&site, "imports_rights").await;
    let path = "/api/v1/calendars/agenda/import";
    let done = import(&jean, path, ICS, &file(1)).await;
    let import_id = done["import"].as_str().unwrap();

    // Délégué, puis lecteur
    let theirs = shared(&site, &paul, "write").await;
    let theirs = format!("/api/v1/calendars/{theirs}/import");
    let more = file(2);
    let seen = import(&paul, &theirs, ICS, &more).await;
    assert_eq!(seen["counts"]["created"], 1, "{seen}");
    assert_eq!(jean.members(&jean.agenda).await.len(), 3);
    shared(&site, &paul, "read").await;
    let refused = paul.ask("POST", &theirs, ICS, &more).await;
    assert_eq!(
        refusal(&refused),
        (403, "GROUPWARE_API_FORBIDDEN".to_string())
    );
    // Partage retiré, autre organisation : l'agenda n'existe pas
    run(&site.client, "DELETE calendar_access;").await;
    for person in [&paul, &olga] {
        let refused = person.ask("POST", &theirs, ICS, &more).await;
        assert_eq!(refused.status, 404, "{}", refused.body);
        let status = format!("/api/v1/imports/{import_id}");
        let refused = person.ask("GET", &status, "", "").await;
        assert_eq!(
            refusal(&refused),
            (404, "CALENDAR_IMPORT_NOT_FOUND".to_string())
        );
    }

    // Sans mot de passe, sans type, adresses et choix inconnus
    let mut connection = Connection::open(site.https, HOST).await;
    connection.send("POST", path, ICS, &more).await;
    let refused = connection.reply().await;
    assert!(refused.header("www-authenticate").is_some());
    assert_eq!(
        refusal(&refused),
        (401, "GROUPWARE_DAV_UNAUTHORIZED".to_string())
    );
    let plain = "Content-Type: text/plain\r\n";
    for (method, path, headers, status, code) in [
        ("POST", path, plain, 415, "GROUPWARE_API_MEDIA_TYPE"),
        (
            "POST",
            "/api/v1/calendars/agenda/import?duplicates=both",
            ICS,
            400,
            "GROUPWARE_DAV_BAD_REQUEST",
        ),
        ("PUT", path, ICS, 404, "GROUPWARE_API_NOT_FOUND"),
        (
            "POST",
            "/api/v1/calendars/agenda",
            ICS,
            404,
            "GROUPWARE_API_NOT_FOUND",
        ),
        (
            "POST",
            "/api/v1/calendars/inconnu/import",
            ICS,
            404,
            "CALENDAR_NOT_FOUND",
        ),
        (
            "GET",
            "/api/v1/imports/auth_session:jean",
            "",
            404,
            "GROUPWARE_API_NOT_FOUND",
        ),
    ] {
        let refused = jean.ask(method, path, headers, "x").await;
        assert_eq!(
            refusal(&refused),
            (status, code.to_string()),
            "{method} {path}"
        );
    }
    let empty = jean.ask("POST", path, ICS, "").await;
    assert_eq!(refusal(&empty).0, 400);
    assert_eq!(jean.members(&jean.agenda).await.len(), 3);
    site.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_node_bounds_its_imports_and_stops_them() {
    let site = Site::start("imports_bounds").await;
    let jean = site.jean();
    let paul = Person::new(&site, "imports_bounds", "paul", "alpha").await;
    let olga = crate::imip_received::olga(&site, "imports_bounds").await;
    let path = "/api/v1/calendars/agenda/import";
    // Trop gros : refusé sans être lu
    let mut connection = Connection::open(site.https, HOST).await;
    let head = format!("{}{ICS}", site.basic());
    connection
        .announce("POST", path, &head, 20 * 1024 * 1024 + 1)
        .await;
    let refused = connection.reply().await;
    assert_eq!(
        refusal(&refused),
        (413, "GROUPWARE_DAV_TOO_LARGE".to_string())
    );

    // Un import par personne ; le nœud arrêté rend compte de ce qui est fait
    // Sans `UID`, chaque texte deux fois de suite : un lot s'arrête au texte qu'il a déjà lu, donc à
    // deux événements. L'arrêt du nœud attend la fin d'un lot, court ici même sur une machine chargée
    let twice = |number: usize| EVENT.replace("UID:rdv", &format!("X-NUMBER:{}", number / 2));
    let long = of((0..4_000).map(twice));
    let running = accepted(&jean.ask("POST", path, ICS, &long).await);
    let busy = jean.ask("POST", path, ICS, &file(1)).await;
    assert_eq!(refusal(&busy), (409, "CALENDAR_IMPORT_BUSY".to_string()));
    // Deux imports sur le nœud : le troisième attend, son fichier non lu
    let others = accepted(&paul.ask("POST", path, ICS, &long).await);
    let mut third = Connection::open(site.https, HOST).await;
    let head = format!("{}{ICS}", olga.basic());
    third.announce("POST", path, &head, long.len()).await;
    let refused = third.reply().await;
    assert_eq!(refused.header("retry-after"), Some("30"));
    assert_eq!(
        refusal(&refused),
        (429, "GROUPWARE_DAV_RATE_LIMITED".to_string())
    );
    assert_eq!(metric(&site, "limited.imports"), 1);
    // Arrêt pendant les écritures des deux, jamais pendant la lecture d'un fichier
    for (person, import) in [(&jean, &running), (&paul, &others)] {
        let begun = async {
            while status(person, import).await["counts"]["created"] == 0 {
                sleep(Duration::from_millis(100)).await;
            }
        };
        let begun = tokio::time::timeout(Duration::from_secs(120), begun).await;
        begun.expect("import sans écriture");
    }
    site.started.runtime.stop_all().await.unwrap();
    let mut created = 0;
    for import in [&running, &others] {
        let query = |field: &str| format!("SELECT VALUE {field} FROM ONLY {import}");
        let state: String = value(&site.client, &query("state")).await;
        assert_eq!(state, "interrupted");
        let written: i64 = value(&site.client, &query("counts.created")).await;
        assert!((1..2_001).contains(&written), "{written}");
        created += written;
    }
    let kept = "RETURN array::len(SELECT * FROM calendar_object)";
    assert_eq!(value::<i64>(&site.client, kept).await, created);
    assert_eq!(site.started.mail.snapshot().memory.used_bytes, 0);
    site.started.mail.close();
}

/// Mémoire du processus, en Mio.
fn memory(line: &str) -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|one| one.starts_with(line));
    let number = line.and_then(|line| line.split_whitespace().nth(1));
    number.unwrap().parse::<u64>().unwrap() / 1024
}

/// Durées et mémoire à travers l'hôte, base à part : `LYXAL_SURREAL_WS_URL`, `_USER`, `_PASS` ;
/// `cargo test -p lyxal-groupware --test it imports::measures -- --ignored --nocapture`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, lancée à la main"]
async fn measures() {
    let name = format!("imports{}", std::process::id());
    let database = crate::two_hosts::remote("lyxal_test", &name).await;
    let site = Site::start_on(database, &name, "").await;
    let jean = site.jean();
    let home = jean.agenda.replace("calendars", "contacts");
    jean.ask(
        "PROPFIND",
        home.trim_end_matches("agenda/"),
        "Depth: 1\r\n",
        "",
    )
    .await;
    let book: String = value(
        &site.client,
        "SELECT VALUE key FROM ONLY contacts_view LIMIT 1",
    )
    .await;
    let filler = "x".repeat(700);
    let events = file(999).replace("END:VEVENT", &format!("DESCRIPTION:{filler}\r\nEND:VEVENT"));
    let cards: String = (0..10_000)
        .map(|n| format!("BEGIN:VCARD\r\nVERSION:3.0\r\nUID:c{n}\r\nFN:Client {n}\r\nN:Client;{n};;;\r\nEMAIL:c{n}@ailleurs.test\r\nNOTE:{filler}\r\nEND:VCARD\r\n"))
        .collect();
    for (path, kind, file) in [
        ("/api/v1/calendars/agenda/import".to_string(), ICS, events),
        (format!("/api/v1/contacts/{book}/import"), VCF, cards),
    ] {
        for again in [false, true] {
            // Sommet remis à zéro
            std::fs::write("/proc/self/clear_refs", "5").unwrap();
            let before = memory("VmRSS");
            let start = std::time::Instant::now();
            let import = accepted(&jean.ask("POST", &path, kind, &file).await);
            let seen = loop {
                sleep(Duration::from_millis(500)).await;
                let seen = status(&jean, &import).await;
                if seen["state"] != "running" {
                    break seen;
                }
            };
            println!(
                "{path} remis={again} {} Kio : {:.1?} ; {} ; mémoire de l'hôte {before} puis {} Mio au plus",
                file.len() / 1024,
                start.elapsed(),
                seen["counts"],
                memory("VmHWM"),
            );
        }
    }
    let outbox = "RETURN array::len(SELECT VALUE id FROM event_outbox WHERE event_type = 'calendar.object.changed')";
    println!(
        "calendar.object.changed : {}",
        value::<i64>(&site.client, outbox).await
    );
    site.stop().await;
}
