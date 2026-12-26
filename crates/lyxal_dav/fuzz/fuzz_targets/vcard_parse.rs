// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'un fichier de cartes quelconque : aucun arrêt, et chaque carte garde son texte.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    vcard::{parse_vcards, parse_vcards_import},
    Limits,
};

fuzz_target!(|data: &[u8]| {
    if let Ok(parsed) = parse_vcards(data, &Limits::default()) {
        for card in &parsed.value {
            let source = card.source().as_str();
            if std::str::from_utf8(data).is_ok() {
                assert!(String::from_utf8_lossy(data).contains(source));
            }
            let _ = card.projection();
            // Le texte d'une carte d'un fichier est une carte à lui seul.
            let again = parse_vcards(source.as_bytes(), &Limits::default())
                .unwrap()
                .value;
            assert!(again.len() == 1 && again[0].entries() == card.entries());
            assert_eq!(again[0].projection(), card.projection());
        }
    }
    let _ = parse_vcards_import(data, &Limits::import());
});
