// SPDX-License-Identifier: AGPL-3.0-only

//! Durées de bout en bout, base et chiffrement compris :
//! `cargo test -p lyxal_calendar --release --test it measures -- --ignored --nocapture`.

use crate::support::{bench, Person, Reply};
use std::time::{Duration, Instant};

/// Un rendez-vous d'1 Kio par heure de travail, 10 par jour.
fn object(number: usize) -> String {
    let day = date(number / 10);
    let hour = 8 + number % 10;
    let filler = "x".repeat(700);
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nBEGIN:VEVENT\r\nUID:n{number}\r\nDTSTAMP:20250101T000000Z\r\nDTSTART:{day}T{hour:02}0000Z\r\nDURATION:PT1H\r\nSUMMARY:{number}\r\nX-REMPLISSAGE:{filler}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n")
}

/// Jour écrit `AAAAMMJJ`, des mois de 28 jours.
fn date(day: usize) -> String {
    let (year, month) = (2025 + day / 336, day / 28 % 12 + 1);
    format!("{year}{month:02}{:02}", day % 28 + 1)
}

fn show(name: &str, mut times: Vec<Duration>) {
    times.sort();
    let at = |part: usize| times[(times.len() - 1) * part / 100];
    println!("{name} : médiane {:.1?}, 95e {:.1?}", at(50), at(95));
}

async fn timed(name: &str, times: usize, person: &Person, method: &str, body: &str) -> Reply {
    let headers = [("content-type", "application/xml"), ("depth", "1")];
    let headers = if method == "GET" { &[] } else { &headers[..] };
    let mut spent = Vec::new();
    let mut last = None;
    for _ in 0..times {
        let start = Instant::now();
        let reply = person.send(method, "agenda/", headers, body).await;
        spent.push(start.elapsed());
        assert!([200, 207].contains(&reply.status), "{name}");
        last = Some(reply);
    }
    let last = last.unwrap();
    println!("{} Kio, {} objets", last.body.len() / 1024, {
        last.body
            .matches("BEGIN:VEVENT")
            .count()
            .max(last.body.matches(".ics<").count())
    });
    show(name, spent);
    last
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, en version optimisée"]
async fn a_calendar_of_ten_thousand_objects() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let mut writes = Vec::new();
    for number in 0..10_000 {
        let text = object(number);
        let start = Instant::now();
        let made = jean.put(&format!("agenda/n{number}.ics"), &text).await;
        writes.push(start.elapsed());
        assert_eq!(made.status, 201);
    }
    show("PUT, 500 premiers", writes[..500].to_vec());
    show("PUT, 500 derniers", writes[9_500..].to_vec());

    let mut reads = Vec::new();
    for number in (0..10_000).step_by(100) {
        let start = Instant::now();
        let read = jean
            .send("GET", &format!("agenda/n{number}.ics"), &[], "")
            .await;
        reads.push(start.elapsed());
        assert_eq!(read.status, 200);
    }
    show("GET d'un objet", reads);

    let sync = |token: &str| {
        format!("<sync-collection xmlns=\"DAV:\"><sync-token>{token}</sync-token><sync-level>1</sync-level><prop><getetag/></prop></sync-collection>")
    };
    let whole = timed("première synchronisation", 3, &jean, "REPORT", &sync("")).await;
    let token = whole
        .between("<d:sync-token>", "</d:sync-token>")
        .to_string();
    jean.put(
        "agenda/n1.ics",
        &object(1).replace("SUMMARY:1", "SUMMARY:un"),
    )
    .await;
    let small = timed(
        "synchronisation d'un changement",
        50,
        &jean,
        "REPORT",
        &sync(&token),
    )
    .await;
    assert_eq!(small.body.matches(".ics<").count(), 1);
    let month = |start: &str, end: &str| {
        format!("<C:calendar-query xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><prop><getetag/><C:calendar-data/></prop><C:filter><C:comp-filter name=\"VCALENDAR\"><C:comp-filter name=\"VEVENT\"><C:time-range start=\"{start}T000000Z\" end=\"{end}T000000Z\"/></C:comp-filter></C:comp-filter></C:filter></C:calendar-query>")
    };
    for (name, start, end) in [
        ("mois récent, avec les textes", "20271101", "20271201"),
        ("mois ancien, avec les textes", "20250301", "20250401"),
    ] {
        timed(name, 20, &jean, "REPORT", &month(start, end)).await;
    }
    timed(
        "PROPFIND de l'agenda",
        3,
        &jean,
        "PROPFIND",
        "<propfind xmlns=\"DAV:\"><prop><getetag/></prop></propfind>",
    )
    .await;
    timed("export", 3, &jean, "GET", "").await;
}
