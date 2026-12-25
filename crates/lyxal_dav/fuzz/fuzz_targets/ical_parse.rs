// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture, contrôle, projection et découpage d'un texte quelconque : aucun arrêt, et un objet
//! découpé se relit.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, parse_calendar_import, split_by_uid, CalendarProjection},
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    if let Ok(parsed) = parse_calendar(data, &limits) {
        let source = parsed.value.source().as_str().as_bytes();
        if std::str::from_utf8(data).is_ok() {
            assert_eq!(source, data);
        } else {
            // Des replis ont quitté un caractère : la suite des octets utiles est la même.
            let useful = |text: &[u8]| -> Vec<u8> {
                let white = |byte: &u8| b" \t\r\n".contains(byte);
                text.iter().copied().filter(|byte| !white(byte)).collect()
            };
            assert_eq!(useful(source), useful(data));
        }
        let zones = ZoneResolver::for_calendar(&parsed.value, &Zone::Utc);
        let mut budget = Budget::new(200_000, 0);
        let _ = CalendarProjection::of(&parsed.value, &zones, &mut budget);
    }
    if let Ok(parsed) = parse_calendar_import(data, &Limits::import()) {
        for group in split_by_uid(&parsed.value).iter().take(20) {
            if let Ok(text) = group.render(&limits) {
                parse_calendar(text.as_bytes(), &limits).expect("objet découpé illisible");
            }
        }
    }
});
