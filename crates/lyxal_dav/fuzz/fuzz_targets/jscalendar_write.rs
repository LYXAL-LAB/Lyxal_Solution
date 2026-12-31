// SPDX-License-Identifier: AGPL-3.0-only

//! Objet JSON quelconque, écrit en événement neuf, posé sur un agenda ou appliqué comme patch :
//! accepté ou refusé, jamais un arrêt. Changer le seul titre et ajouter une propriété au nom à
//! échapper réussit toujours, et se relit. Entrée : un agenda
//! facultatif, puis l'objet, qui commence à la première ligne ouvrant une accolade.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::parse_calendar,
    jscalendar::{write_event, EventView},
    json::{apply_patch, ConvertError, JsonLimits, ReadOptions, WriteOptions},
    tz::{Zone, ZoneResolver},
    Budget, DavFormatError, Limits,
};
use serde_json::{Map, Value};

const EXTENSION: &str = "example.org:a/b~c~1";

fuzz_target!(|data: &[u8]| {
    let start = if data.first() == Some(&b'{') {
        Some(0)
    } else {
        data.windows(2)
            .position(|pair| pair == b"\n{")
            .map(|at| at + 1)
    };
    let (text, object) = data.split_at(start.unwrap_or(data.len()));
    let wanted: Option<Map<String, Value>> = serde_json::from_slice(object).ok();
    let budget = || match data.len() % 4 {
        0 => Budget::new(data.len() as u64, 10),
        _ => Budget::default(),
    };
    if let Some(wanted) = &wanted {
        if let Ok(text) = write_event(wanted, &WriteOptions::default(), &mut budget()) {
            parse_calendar(text.as_bytes(), &Limits::default()).expect("agenda illisible");
        }
    }
    let Ok(parsed) = parse_calendar(text, &Limits::default()) else {
        return;
    };
    let zones = ZoneResolver::for_calendar(&parsed.value, &Zone::Utc);
    let options = ReadOptions::default();
    let Ok(read) = EventView::read(&parsed.value, &zones, &mut Budget::default(), &options) else {
        return;
    };
    for (rank, one) in read.value.objects().iter().enumerate().take(4) {
        let mut titled = one.object().clone();
        titled.insert("title".into(), "Titre".into());
        titled.insert(EXTENSION.into(), 1.into());
        match read.value.edits(rank, &titled, &mut Budget::default()) {
            Ok(edits) => {
                let Ok(after) = parsed.value.apply(edits, &Limits::default()) else {
                    continue;
                };
                let zones = ZoneResolver::for_calendar(&after.value, &Zone::Utc);
                let mut budget = Budget::default();
                let after = EventView::read(&after.value, &zones, &mut budget, &options);
                if let Ok(after) = after {
                    let one = after.value.objects().get(rank).expect("événement perdu");
                    assert_eq!(one.object().get(EXTENSION), Some(&1.into()), "propriété perdue");
                }
            }
            // Un agenda déjà aux bornes n'a pas de place pour une ligne de plus.
            Err(
                ConvertError::TooLarge { .. }
                | ConvertError::Format(DavFormatError::TooLarge { .. }),
            ) => {}
            Err(error) => panic!("titre refusé : {error:?}"),
        }
        if let Some(wanted) = &wanted {
            let _ = read.value.edits(rank, wanted, &mut budget());
            let mut patched = one.object().clone();
            if apply_patch(&mut patched, wanted, &JsonLimits::default()).is_ok() {
                let _ = read.value.edits(rank, &patched, &mut budget());
            }
        }
    }
});
