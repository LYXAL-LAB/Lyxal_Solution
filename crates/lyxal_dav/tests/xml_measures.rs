// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures (objectifs et relevés au `README.md`), lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test xml_measures -- --ignored --nocapture
//! ```
//!
//! Mémoire d'un document : la même commande, avec `LYXAL_DAV_DOCUMENT=<nom affiché>`.

use lyxal_dav::xml::{XmlEvent, XmlLimits, XmlName, XmlNamespace, XmlReader, XmlWriter};
use std::{
    hint::black_box,
    time::{Duration, Instant},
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

/// Lit tout ; vrai si le document est accepté.
fn read(text: &str) -> bool {
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).unwrap();
    loop {
        match reader.next() {
            Ok(Some(event)) => drop(black_box(event)),
            Ok(None) => return true,
            Err(_) => return false,
        }
    }
}

fn keep(text: &str) {
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).unwrap();
    if let Ok(Some(XmlEvent::Start(start))) = reader.next() {
        black_box(reader.read_value(start).is_ok());
    }
}

/// Mémoire résidente la plus haute du processus, en kibioctets (Linux).
fn peak_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("VmHWM:"));
    let number = line.unwrap().split_whitespace().nth(1).unwrap();
    number.parse().unwrap()
}

fn report(addresses: usize) -> String {
    let hrefs: String = (0..addresses)
        .map(|n| format!("  <A:href>/dav/calendars/essai/{n:032x}.ics</A:href>\n"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<B:calendar-multiget \
         xmlns:A=\"DAV:\" xmlns:B=\"urn:ietf:params:xml:ns:caldav\">\n{hrefs}</B:calendar-multiget>"
    )
}

#[test]
#[ignore = "mesure, en version optimisée"]
fn reading_writing_and_memory() {
    // La mémoire n'est juste que pour un document lu seul : le système ne rend pas celle du précédent.
    let only = std::env::var("LYXAL_DAV_DOCUMENT").ok();
    let show = |name: &str, text: &str| {
        if only.as_ref().is_some_and(|only| only != name) {
            return;
        }
        let accepted = read(text);
        let time = p95(20, || assert_eq!(black_box(read(text)), accepted));
        let before = peak_kib();
        keep(text);
        let memory = peak_kib() - before;
        let kept = p95(20, || keep(text));
        println!(
            "{name}, {} Kio, accepté : {accepted} ; lu {time:?}, gardé {kept:?} en {memory} Kio",
            text.len() / 1024
        );
    };
    show("REPORT de 5 000 adresses", &report(5_000));

    // Pires documents que les bornes permettent.
    let bindings: String = (0..63)
        .map(|n| format!(" xmlns:p{n}=\"{}{n}\"", "u".repeat(1_000)))
        .collect();
    let children = "<p0:a p0:b='' p1:b='' p2:b='' p3:b='' p4:b='' p5:b='' p6:b=''/>".repeat(14_000);
    show(
        "mêmes noms, longs espaces",
        &format!("<a{bindings}>{children}</a>"),
    );
    show(
        "références de caractère",
        &format!("<a>{}</a>", "&#65;".repeat(200_000)),
    );
    show(
        "éléments vides",
        &format!("<a>{}</a>", "<b/>".repeat(49_000)),
    );
    let attributes = "<b a='' b='' c='' d='' e='' f='' g='' h=''/>".repeat(22_000);
    show("attributs vides", &format!("<a>{attributes}</a>"));

    let dav = |local: &'static str| XmlName::new(XmlNamespace::Dav, local);
    let write = p95(20, || {
        let mut writer = XmlWriter::document(String::new(), &[XmlNamespace::Dav]).unwrap();
        writer.start(&dav("multistatus"), &[]).unwrap();
        for _ in 0..5_000 {
            writer.start(&dav("response"), &[]).unwrap();
            for (name, text) in [
                ("href", "/dav/essai/1.ics"),
                ("getetag", "\"1\""),
                ("status", "HTTP/1.1 200 OK"),
            ] {
                writer.start(&dav(name), &[]).unwrap();
                writer.text(text).unwrap();
                writer.end().unwrap();
            }
            writer.end().unwrap();
        }
        writer.end().unwrap();
        black_box(writer.finish().unwrap());
    });
    println!("réponse de 5 000 ressources écrite : {write:?}");
}
