// SPDX-License-Identifier: AGPL-3.0-only

//! Agenda quelconque lu en JSCalendar : l'objet public ne montre rien du texte, et chaque patch
//! s'applique à la date qu'il change.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::parse_calendar,
    jscalendar::EventView,
    json::{apply_patch, JsonLimits, ReadOptions},
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};

fuzz_target!(|data: &[u8]| {
    let Ok(parsed) = parse_calendar(data, &Limits::default()) else {
        return;
    };
    let zones = ZoneResolver::for_calendar(&parsed.value, &Zone::Utc);
    // Un budget réduit s'épuise en chemin.
    let mut budget = match data.len() % 4 {
        0 => Budget::new(data.len() as u64, 10),
        _ => Budget::default(),
    };
    let Ok(read) = EventView::read(&parsed.value, &zones, &mut budget, &ReadOptions::default())
    else {
        return;
    };
    for one in read.value.objects() {
        let public = serde_json::to_string(&one.public_object()).expect("objet illisible");
        assert!(!public.contains("\"@type\":\"ICalComponent\""));
        let mut base = one.object().clone();
        base.remove("recurrenceRule");
        let overrides = base.remove("recurrenceOverrides").unwrap_or_default();
        for (id, patch) in overrides.as_object().into_iter().flatten().take(20) {
            let mut patched = base.clone();
            patched.insert("start".into(), id.as_str().into());
            let patch = patch.as_object().expect("patch");
            apply_patch(&mut patched, patch, &JsonLimits::default()).expect("patch inapplicable");
        }
    }
});
