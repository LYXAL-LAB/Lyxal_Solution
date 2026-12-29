// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures (relevés au `README.md`), lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test webdav_measures -- --ignored --nocapture
//! ```
//!
//! Mémoire d'une requête : la même commande, avec `LYXAL_DAV_DOCUMENT=<nom affiché>`.

use lyxal_dav::{
    webdav::{
        parse_propfind, parse_proppatch, parse_report, DavBody, DavLimits, DavStatus, Multistatus,
        ResourcePath,
    },
    xml::{XmlName, XmlNamespace},
};
mod support;

use std::{
    hint::black_box,
    sync::Arc,
    time::{Duration, Instant},
};

use support::{
    client::{ask, now, Budget},
    memory_store::{MemoryStore, Node, NodeKind},
};

/// 95ᵉ centile de `runs` essais.
fn p95(runs: usize, mut work: impl FnMut()) -> Duration {
    let mut times: Vec<_> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .collect();
    times.sort();
    times[runs * 95 / 100]
}

/// Mémoire résidente la plus haute du processus, en kibioctets (Linux).
fn peak_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("VmHWM:"));
    let number = line.unwrap().split_whitespace().nth(1).unwrap();
    number.parse().unwrap()
}

#[test]
#[ignore = "mesure, en version optimisée"]
fn requests_and_responses() {
    let only = std::env::var("LYXAL_DAV_DOCUMENT").ok();
    let limits = DavLimits::default();
    let show = |name: &str, text: &str, read: &dyn Fn(&[u8]) -> bool| {
        if only.as_ref().is_some_and(|only| only != name) {
            return;
        }
        let before = peak_kib();
        let accepted = read(text.as_bytes());
        let memory = peak_kib() - before;
        let time = p95(20, || {
            assert_eq!(black_box(read(text.as_bytes())), accepted)
        });
        println!(
            "{name}, {} octets, acceptée : {accepted} ; {time:?}, {memory} Kio, {} Kio à réserver",
            text.len(),
            limits.memory_for(text.len()) / 1024
        );
    };
    let propfind = |body: &[u8]| parse_propfind(body, &limits).map(black_box).is_ok();
    let proppatch = |body: &[u8]| parse_proppatch(body, &limits).map(black_box).is_ok();
    let report = |body: &[u8]| parse_report(body, &limits).map(black_box).is_ok();

    let names: String = (0..35).map(|n| format!("<A:property-{n}/>")).collect();
    let text = format!("<A:propfind xmlns:A=\"DAV:\"><A:prop>{names}</A:prop></A:propfind>");
    show("PROPFIND de 35 propriétés", &text, &propfind);
    let addresses: String = (0..5_000)
        .map(|n| format!("<A:href>/dav/calendars/essai/{n:032x}.ics</A:href>"))
        .collect();
    let text = format!(
        "<B:calendar-multiget xmlns:A=\"DAV:\" xmlns:B=\"urn:ietf:params:xml:ns:caldav\">\
         {addresses}</B:calendar-multiget>"
    );
    show("REPORT de 5 000 adresses", &text, &report);

    // Pires requêtes que les bornes permettent.
    let set = |value: &str| {
        format!(
            "<propertyupdate xmlns=\"DAV:\"><set><prop><a>{value}</a></prop></set></propertyupdate>"
        )
    };
    let empty = set(&"<b/>".repeat(19_900));
    show("PROPPATCH d'éléments vides", &empty, &proppatch);
    let spaces = set(&"<b> </b> ".repeat(19_900));
    show("PROPPATCH d'espaces", &spaces, &proppatch);
    let attributes = format!(
        "<b{}/>",
        (0..50).map(|n| format!(" a{n}='x'")).collect::<String>()
    );
    let attributes = attributes.repeat(990);
    show("PROPPATCH d'attributs", &set(&attributes), &proppatch);
    let mixed = "<b a='x' c='x'> </b> ".repeat(19_900);
    show(
        "PROPPATCH d'attributs et d'espaces",
        &set(&mixed),
        &proppatch,
    );
    let text = format!("<b>{}</b>", "x".repeat(200 * 1024)).repeat(2);
    let worst = mixed + &"<c/>".repeat(50) + &text;
    show("PROPPATCH, tout à la fois", &set(&worst), &proppatch);
    let nested = "<b a='x'> ".repeat(28) + &"</b> ".repeat(28);
    let nested = set(&nested.repeat(710));
    show("PROPPATCH imbriqué", &nested, &proppatch);

    if only.is_some() {
        return;
    }
    let dav = |local: &'static str| XmlName::new(XmlNamespace::Dav, local);
    let path = ResourcePath::parse("/dav/org/calendars/personne/agenda/objet.ics").unwrap();
    let write = p95(20, || {
        let mut all = Multistatus::new(&[XmlNamespace::Dav], false).unwrap();
        for _ in 0..5_000 {
            let mut response = all.response(&path.to_string()).unwrap();
            let statuses = response.properties();
            statuses
                .found(&dav("getetag"), |xml| xml.text("\"0123456789abcdef\""))
                .unwrap();
            statuses.refused(dav("displayname"), DavStatus::NotFound, None);
            response.finish().unwrap();
            if all.pending() > 64 * 1024 {
                black_box(all.take());
            }
        }
        black_box(all.finish(None).unwrap());
    });
    println!("207 de 5 000 ressources : {write:?}");
}

/// Collection de 10 000 objets de 1 Kio : liste, synchronisation et lecture groupée, écrites
/// morceau par morceau. Le pic compte la réponse, pas le magasin, rempli avant.
#[test]
#[ignore = "mesure, en version optimisée"]
fn ten_thousand_objects() {
    const CAL: &str = "/dav/alpha/calendars/jean/pro/";
    let store = MemoryStore::new();
    store.add(CAL, Node::new(NodeKind::Calendar { id: 1 }));
    for index in 0..10_000 {
        // Un sur dix : une série sans fin de cinq ans
        let rule = if index % 10 == 0 {
            "RRULE:FREQ=WEEKLY;BYDAY=MO,WE\r\n"
        } else {
            ""
        };
        let (year, month, day) = (2022 + index % 5, 1 + index % 12, 1 + index % 28);
        let start = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nBEGIN:VEVENT\r\nUID:{index}\r\nDTSTAMP:20220101T000000Z\r\nDTSTART;TZID=Europe/Paris:{year}{month:02}{day:02}T090000\r\nDURATION:PT1H\r\n{rule}DESCRIPTION:");
        let end = "\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let filling = "x ".repeat((1_023 - start.len() - end.len()) / 2);
        store.add_object(&format!("{CAL}{index}.ics"), &(start + &filling + end));
    }
    let store = Arc::new(store);
    let addresses: String = (0..5_000)
        .map(|index| format!("<href xmlns=\"DAV:\">{CAL}{index}.ics</href>"))
        .collect();
    let multiget = format!("<c:calendar-multiget xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><prop xmlns=\"DAV:\"><getetag/><c:calendar-data/></prop>{addresses}</c:calendar-multiget>");
    let search = |data: &str| {
        format!("<c:calendar-query xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><prop xmlns=\"DAV:\"><getetag/>{data}</prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VEVENT\"><c:time-range start=\"20270101T000000Z\" end=\"20270201T000000Z\"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>")
    };
    let found = search("");
    let expanded = search("<c:calendar-data><c:expand start=\"20270101T000000Z\" end=\"20270201T000000Z\"/></c:calendar-data>");
    let sync = "<sync-collection xmlns=\"DAV:\"><sync-token/><sync-level>1</sync-level><prop><getetag/></prop></sync-collection>";
    for (name, method, body) in [
        ("PROPFIND Depth: 1", "PROPFIND", ""),
        ("sync-collection", "REPORT", sync),
        ("calendar-multiget de 5 000", "REPORT", &multiget),
        (
            "calendar-query d'un mois, 10 000 textes lus",
            "REPORT",
            &found,
        ),
        ("la même, développée", "REPORT", &expanded),
    ] {
        let mut budget = Budget::unlimited();
        let (mut length, mut longest, mut first) = (0, 0, None);
        let before = peak_kib();
        let start = Instant::now();
        let headers = [("Depth", if body.is_empty() { "1" } else { "0" })];
        let reply = ask(&store, method, CAL, &headers, body, &mut budget);
        let DavBody::Listing(mut listing) = reply.unwrap().unwrap().body else {
            panic!("réponse 207");
        };
        while let Some(chunk) = now(listing.next(&mut budget)).unwrap() {
            first.get_or_insert_with(|| start.elapsed());
            length += chunk.len();
            longest = longest.max(chunk.len());
        }
        println!(
            "{name} : {length} octets en {:?}, premier morceau en {:?}, plus long {longest} octets, réservé {} Kio, pic +{} Kio",
            start.elapsed(),
            first.unwrap(),
            budget.held / 1024,
            peak_kib() - before,
        );
    }
}
