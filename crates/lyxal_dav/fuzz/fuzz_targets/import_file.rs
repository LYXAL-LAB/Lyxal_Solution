// SPDX-License-Identifier: AGPL-3.0-only

#![no_main]

//! Découpage d'un fichier d'import : aucun arrêt, et un objet rendu est lisible seul.

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, CalendarFile},
    vcard::{parse_vcards_import, CardFile},
    Limits,
};

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    if let Ok(file) = CalendarFile::scan(data.to_vec(), &Limits::import(), 1_000) {
        for index in 0..file.len() {
            if let Ok(text) = file.object(index, &limits) {
                assert!(parse_calendar(text.as_bytes(), &limits).is_ok());
            }
        }
    }
    if let Ok(file) = CardFile::scan(data.to_vec(), &Limits::import(), 1_000) {
        for card in (0..file.len()).filter_map(|index| file.card(index)) {
            let _ = parse_vcards_import(card, &limits);
        }
    }
});
