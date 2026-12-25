// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture, contrôle, projection et découpage d'un texte quelconque : aucun arrêt, et un objet
//! découpé se relit.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, parse_calendar_import, split_by_uid, CalendarProjection},
    Limits,
};

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    if let Ok(parsed) = parse_calendar(data, &limits) {
        assert_eq!(parsed.value.source().as_str().as_bytes(), data);
        let _ = CalendarProjection::of(&parsed.value);
    }
    if let Ok(parsed) = parse_calendar_import(data, &Limits::import()) {
        for group in split_by_uid(&parsed.value).iter().take(20) {
            if let Ok(text) = group.render(&limits) {
                parse_calendar(text.as_bytes(), &limits).expect("objet découpé illisible");
            }
        }
    }
});
