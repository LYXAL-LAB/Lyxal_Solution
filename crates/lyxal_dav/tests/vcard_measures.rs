// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures (objectifs et relevés au `README.md`), lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test vcard_measures -- --ignored --nocapture
//! ```

use lyxal_dav::{
    vcard::{parse_vcards, parse_vcards_import, VcardVersion},
    Limits,
};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

const CONTACT: &str = include_str!("fixtures/vcard/apple_contact.vcf");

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

#[test]
#[ignore = "mesure, en version optimisée"]
fn reading_and_converting() {
    let limits = Limits::default();
    let read = |text: &str| {
        let parsed = parse_vcards(text.as_bytes(), &limits).unwrap();
        black_box(parsed.value[0].projection());
    };
    let convert = |text: &str| {
        let parsed = parse_vcards(text.as_bytes(), &limits).unwrap();
        black_box(parsed.value[0].render(VcardVersion::V4));
    };
    let show = |name: &str, runs, text: &str| {
        let (one, both) = (p95(runs, || read(text)), p95(runs, || convert(text)));
        println!(
            "{name}, {} octets : lu et projeté {one:?}, lu et converti {both:?}",
            text.len()
        );
    };
    show("carte courante", 2_000, CONTACT);

    // 500 Kio de photo en lignes de 74 caractères.
    let photo = format!(" {}\r\n", "A".repeat(74)).repeat(500 * 1024 * 4 / 3 / 74);
    let photo = CONTACT.replace(" YEBAQEBAgGBgUGCQgKCgkICQkKDA8M\r\n", &photo);
    show("carte à photo de 500 Kio", 100, &photo);

    // Pires cartes que les bornes permettent.
    let card = |lines: String| format!("BEGIN:VCARD\r\nVERSION:3.0\r\n{lines}END:VCARD\r\n");
    let many = |line: &str, count| card(line.repeat(count));
    let related = "a.X-ABRELATEDNAMES:x\r\na.X-ABLABEL:y\r\n";
    show("5 000 lignes d'un même groupe", 20, &many(related, 2_490));
    show("5 000 KIND", 20, &many("KIND:x\r\n", 4_990));
    let emails: String = (0..4_990)
        .map(|n| format!("EMAIL:a{n}@example.org\r\n"))
        .collect();
    show("5 000 adresses", 20, &card(emails));

    let import = CONTACT.repeat(10_000);
    let time = p95(10, || {
        let parsed = parse_vcards_import(import.as_bytes(), &Limits::import()).unwrap();
        assert_eq!(parsed.value.len(), 10_000);
    });
    println!(
        "import de 10 000 cartes, {} octets : {time:?}",
        import.len()
    );
}
