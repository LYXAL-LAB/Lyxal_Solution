// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de JSContact (objectifs et relevés au `README.md`), lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test jscontact_measures -- --ignored --nocapture
//! ```

use lyxal_dav::{
    jscontact::{write_card, CardView},
    json::{ReadOptions, WriteOptions},
    vcard::{parse_vcards, Vcard},
    Limits,
};
use serde_json::json;
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

const CONTACT: &str = include_str!("fixtures/vcard/v4_contact.vcf");
const APPLE: &str = include_str!("fixtures/vcard/apple_contact.vcf");

/// Médiane et 95ᵉ centile de `runs` essais.
fn times(runs: usize, mut work: impl FnMut()) -> (Duration, Duration) {
    let mut times: Vec<_> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .collect();
    times.sort();
    (times[runs / 2], times[runs * 95 / 100])
}

fn card(text: &str) -> Vcard {
    let mut cards = parse_vcards(text.as_bytes(), &Limits::default())
        .unwrap()
        .value;
    cards.remove(0)
}

fn show(name: &str, runs: usize, text: &str) {
    let card = card(text);
    let options = ReadOptions::default();
    let read = times(runs, || {
        black_box(CardView::read(&card, &options).is_ok());
    });
    let Ok(view) = CardView::read(&card, &options) else {
        println!(
            "{name}, {} octets : refusée (borne) en {read:?}",
            text.len()
        );
        return;
    };
    let view = view.value;
    let mut wanted = view.object().clone();
    wanted.insert("name".into(), json!({ "full": "Zoé Neuve" }));
    let mut edits = 0;
    let edit = times(runs, || edits = view.edits(&wanted).unwrap().len());
    let created = times(runs, || {
        black_box(write_card(view.object(), &WriteOptions::default()).is_ok());
    });
    println!(
        "{name}, {} octets : lue {read:?}, renommée {edit:?} ({edits} éditions), écrite {created:?}",
        text.len()
    );
}

#[test]
#[ignore = "mesure, en version optimisée"]
fn reading_and_writing() {
    show("carte courante 4.0", 2_000, CONTACT);
    show("carte courante 3.0", 2_000, APPLE);

    // Pires cartes que les bornes permettent.
    let card =
        |lines: String| format!("BEGIN:VCARD\r\nVERSION:4.0\r\nFN:x\r\n{lines}END:VCARD\r\n");
    let many = |line: &dyn Fn(usize) -> String| card((0..4_990).map(line).collect());
    let pad = "x".repeat(130);
    let photo = "A".repeat(1_000_000);
    show(
        "photo",
        20,
        &card(format!("PHOTO:data:image/png;base64,{photo}\r\n")),
    );
    show(
        "4 990 adresses électroniques",
        20,
        &many(&|n| format!("EMAIL:a{n}{pad}@example.org\r\n")),
    );
    show(
        "4 990 adresses électroniques égales",
        20,
        &many(&|_| format!("EMAIL:a{pad}@example.org\r\n")),
    );
    show(
        "4 990 traductions du nom",
        20,
        &many(&|n| format!("FN;LANGUAGE=x-{n}:{pad}\r\n")),
    );
    show(
        "4 990 noms de même langue",
        20,
        &many(&|_| format!("FN;LANGUAGE=fr:{pad}\r\n")),
    );
    show(
        "4 990 formes d'une adresse",
        20,
        &many(&|n| format!("ADR;ALTID=1;LANGUAGE=x-{n}:;;{pad};;;;\r\n")),
    );
    show(
        "4 990 numéros d'un même groupe",
        20,
        &many(&|n| format!("a.TEL:{n}{pad}\r\n")),
    );
    show(
        "2 495 libellés d'Apple",
        20,
        &many(&|n| match n % 2 {
            0 => format!("g{n}.TEL:{n}{pad}\r\n"),
            _ => format!("g{}.X-ABLABEL:{pad}\r\n", n - 1),
        }),
    );
    show(
        "4 990 propriétés inconnues",
        20,
        &many(&|n| format!("X-P{n}:{pad}\r\n")),
    );
    show("4 990 fuseaux", 20, &many(&|n| format!("TZ:{n}{pad}\r\n")));
    show(
        "250 extensions",
        20,
        &card(
            (0..250)
                .map(|n| format!("JSPROP;JSPTR=x{n}:\"{}\"\r\n", "x".repeat(3_000)))
                .collect(),
        ),
    );
    show(
        "mots clés",
        20,
        &card(format!(
            "CATEGORIES:{}\r\n",
            (0..4_000)
                .map(|n| format!("mot{n}"))
                .collect::<Vec<_>>()
                .join(",")
        )),
    );
    show(
        "note",
        20,
        &card(format!("NOTE:{}\r\n", "x".repeat(60_000))),
    );
}
