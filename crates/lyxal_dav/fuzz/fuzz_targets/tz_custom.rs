// SPDX-License-Identifier: AGPL-3.0-only

//! `VTIMEZONE` quelconque : l'entrée est le contenu du composant, relu sous un nom inconnu.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::parse_calendar,
    recur::{expand, Window},
    tz::{Zone, ZoneOrigin, ZoneResolver},
    Budget, Limits,
};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let text = format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VTIMEZONE\r\nTZID:Propre\r\n{text}\r\nEND:VTIMEZONE\r\n\
         BEGIN:VEVENT\r\nUID:1\r\nDTSTART;TZID=Propre:20260101T023000\r\n\
         RRULE:FREQ=DAILY;COUNT=400\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    );
    let Ok(parsed) = parse_calendar(text.as_bytes(), &Limits::default()) else {
        return;
    };
    let zones = ZoneResolver::for_calendar(&parsed.value, &Zone::Utc);
    let mut budget = Budget::new(200_000, 500);
    let zone = zones.resolve("Propre", &mut budget);
    let signalled = !zone.diagnostics.is_empty();
    assert!(
        signalled || !matches!(zone.origin, ZoneOrigin::File | ZoneOrigin::Default),
        "un fuseau deviné est toujours signalé"
    );
    let window = Window {
        start: None,
        end: "2100-01-01T00:00:00Z".parse().expect("instant"),
    };
    let found = expand(&parsed.value, &window, &zones, &mut budget);
    for occurrence in &found.occurrences {
        // Une heure locale et son instant ne s'écartent jamais de plus d'un jour.
        let local = occurrence.start.local.to_zoned(jiff::tz::TimeZone::UTC);
        let local = local.expect("date permise").timestamp().as_second();
        let gap = local - occurrence.start.timestamp.as_second();
        assert!(gap.abs() <= 86_400, "décalage hors bornes");
    }
});
