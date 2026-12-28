// SPDX-License-Identifier: AGPL-3.0-only

//! Export d'un agenda en un fichier : `GET` à son adresse.

mod support;

use lyxal_dav::{
    ical::{parse_calendar_import, split_by_uid},
    webdav::DavFailure,
    Limits,
};
use std::sync::Arc;
use support::{
    client::{send, try_send, Budget},
    memory_store::{MemoryStore, Node, NodeKind},
};

const CAL: &str = "/dav/alpha/calendars/jean/pro/";

fn zone(name: &str, offset: &str) -> String {
    format!("BEGIN:VTIMEZONE\nTZID:{name}\nBEGIN:STANDARD\nDTSTART:16010101T000000\nTZOFFSETFROM:{offset}\nTZOFFSETTO:{offset}\nEND:STANDARD\nEND:VTIMEZONE\n")
}

fn event(uid: &str, zones: &str, tzid: &str) -> String {
    format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\nX-WR-CALNAME:autre\n{zones}BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20270101T000000Z\nDTSTART;TZID=\"{tzid}\";X-A=1:20270104T090000\nEXDATE;TZID={tzid}:20270105T090000\nSUMMARY:Été\\, {uid}\nEND:VEVENT\nEND:VCALENDAR\n")
}

fn store(page: usize, objects: &[String]) -> Arc<MemoryStore> {
    let store = MemoryStore::paged(page);
    store.add(
        CAL,
        Node::new(NodeKind::Calendar { id: 7 }).named("Pro; Été"),
    );
    for (index, text) in objects.iter().enumerate() {
        store.add_object(&format!("{CAL}{index}.ics"), text);
    }
    Arc::new(store)
}

#[test]
fn a_calendar_is_exported_in_one_file() {
    let same = zone("Bureau", "+0100");
    let objects = [
        event("a", &same, "Bureau"),
        event("b", &same, "Bureau").replace('\n', "\r\n"),
        // Même nom, autres règles : deux heures d'écart
        event("c", &zone("Bureau", "+0300"), "Bureau"),
        event("d", &zone("Bureau 2", "+0500"), "Bureau 2"),
        event("e", &zone("Bureau", "+0300"), "Bureau"),
        // Un fuseau connu garde son nom, quelle que soit la définition reçue
        event("f", &zone("Europe/Paris", "+0100"), "Europe/Paris"),
        event("g", &zone("Europe/Paris", "+0200"), "Europe/Paris"),
    ];
    for page in [1, 3, 100] {
        let store = store(page, &objects);
        let reply = send(&store, "GET", CAL, &[], "");
        assert_eq!(reply.status, 200);
        assert_eq!(
            reply.header("content-type"),
            Some("text/calendar; charset=utf-8")
        );
        assert_eq!(
            reply.header("content-disposition"),
            Some("attachment; filename=\"calendar.ics\"; filename*=UTF-8''Pro%3B%20%C3%89t%C3%A9.ics")
        );
        let file = &reply.body;
        assert!(
            file.starts_with("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Lyxal//Lyxal OS//FR\r\nX-WR-CALNAME:Pro\\; Été\r\nBEGIN:VTIMEZONE\r\n"),
            "{file}"
        );
        assert!(file.ends_with("END:VEVENT\r\nEND:VCALENDAR\r\n"));
        assert_eq!(file.matches('\n').count(), file.matches("\r\n").count());
        assert_eq!(file.matches("BEGIN:VTIMEZONE").count(), 4, "{file}");
        assert!(!file.contains("autre"));

        // Relu par l'import, chaque rendez-vous retrouve son heure
        let read = parse_calendar_import(file.as_bytes(), &Limits::default()).unwrap();
        assert!(read.diagnostics.is_empty(), "{:?}", read.diagnostics);
        let groups = split_by_uid(&read.value);
        let offset = |uid: &str| {
            let group = groups
                .iter()
                .find(|group| group.uid() == Some(uid))
                .unwrap();
            assert!(group.diagnostics().is_empty());
            let text = group.render(&Limits::default()).unwrap();
            assert_eq!(text.matches("BEGIN:VTIMEZONE").count(), 1);
            let name = text.split_once("TZID:").unwrap().1.lines().next().unwrap();
            for line in [
                format!("DTSTART;TZID={name};X-A=1:"),
                format!("EXDATE;TZID={name}:"),
            ] {
                assert!(text.replace('"', "").contains(&line), "{line} {text}");
            }
            let offset = text.split_once("TZOFFSETTO:").unwrap().1;
            (name.to_string(), offset.lines().next().unwrap().to_string())
        };
        let expected = [
            ("a", "Bureau", "+0100"),
            ("b", "Bureau", "+0100"),
            ("c", "Bureau 2", "+0300"),
            ("d", "Bureau 2 2", "+0500"),
            ("e", "Bureau 2", "+0300"),
            ("f", "Europe/Paris", "+0100"),
            ("g", "Europe/Paris", "+0100"),
        ];
        for (uid, name, hours) in expected {
            assert_eq!(offset(uid), (name.to_string(), hours.to_string()), "{uid}");
        }
    }
}

#[test]
fn an_export_is_whole_or_cut() {
    let empty = send(&store(1, &[]), "GET", CAL, &[], "");
    assert_eq!(empty.status, 200);
    assert!(empty.body.ends_with("Été\r\nEND:VCALENDAR\r\n"));
    let head = send(&store(1, &[]), "HEAD", CAL, &[], "");
    assert_eq!((head.status, head.body.as_str()), (200, ""));
    assert_eq!(head.header("content-type"), empty.header("content-type"));

    let broken = store(9, &[event("a", "", "UTC"), "illisible".to_string()]);
    let failed = try_send(&broken, "GET", CAL, &[], "", &mut Budget::unlimited());
    assert_eq!(failed.err(), Some(DavFailure::Store));

    // Un dossier d'agendas ou l'agenda d'un autre ne s'exporte pas
    let store = store(9, &[event("a", "", "UTC")]);
    assert_eq!(
        send(&store, "GET", "/dav/alpha/calendars/jean/", &[], "").status,
        405
    );
    let other = "/dav/alpha/calendars/paul/prive/";
    assert_eq!(send(&store, "GET", other, &[], "").status, 404);
}

#[test]
fn a_long_export_stays_in_a_bounded_memory() {
    let objects: Vec<_> = (0..3_000)
        .map(|n| event(&format!("e{n}"), "", "UTC"))
        .collect();
    let store = store(1_000, &objects);
    let mut budget = Budget::unlimited();
    let reply = try_send(&store, "GET", CAL, &[], "", &mut budget).unwrap();
    assert_eq!(reply.body.matches("BEGIN:VEVENT").count(), 3_000);
    assert!(budget.held < 4 << 20, "{}", budget.held);
}
