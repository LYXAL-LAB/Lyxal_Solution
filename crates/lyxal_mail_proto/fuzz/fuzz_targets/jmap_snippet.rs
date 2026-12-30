// SPDX-License-Identifier: AGPL-3.0-only

//! Extrait d'un texte quelconque pour des mots quelconques (première ligne) : aucun arrêt, borne
//! tenue, marques fermées, aucun autre HTML.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::jmap::mail::highlight::Needles;
use lyxal_mail_proto::text::{Criterion, CriterionKind, Field, Language};

const LANGUAGES: [Language; 2] = [Language::French, Language::English];

fn check(shown: &str, max: usize) {
    assert!(shown.len() <= max);
    let mut rest = shown;
    while let Some((before, after)) = rest.split_once("<mark>") {
        let (marked, after) = after.split_once("</mark>").expect("marque fermée");
        assert!(!marked.is_empty());
        for text in [before, marked] {
            assert!(!text.contains(['<', '>', '"', '\'']));
        }
        rest = after;
    }
    assert!(!rest.contains(['<', '>', '"', '\'']));
}

fuzz_target!(|text: &str| {
    let (searched, text) = text.split_once('\n').unwrap_or((text, text));
    let mut needles = Needles::new(&LANGUAGES);
    if let Some(criterion) = Criterion::new(CriterionKind::Text, searched, &LANGUAGES) {
        needles.whole(&criterion);
    }
    let start = CriterionKind::Prefix(Field::Subject);
    if let Some(criterion) = Criterion::new(start, searched, &LANGUAGES) {
        needles.prefixes(&criterion);
    }
    for max in [40, 255, 4096] {
        for shown in [needles.passage(text, max), needles.mark(text, max)] {
            if let Some(shown) = shown {
                check(&shown, max);
            }
        }
    }
});
