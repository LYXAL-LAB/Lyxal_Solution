// SPDX-License-Identifier: AGPL-3.0-only

//! Deux objets réunis en un fichier : il se relit, et rien n'y manque.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, Calendar, CalendarMerge, ComponentKind},
    Limits,
};

/// Composants autres que les fuseaux.
fn kept(calendar: &Calendar) -> usize {
    let zone = |kind: &ComponentKind| *kind == ComponentKind::VTimeZone;
    let all = calendar.top_level();
    all.filter(|(_, component)| !zone(component.kind())).count()
}

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    let half = data.windows(4).position(|end| end == b"\n--\n");
    let (first, second) = half.map_or((data, data), |at| (&data[..at + 1], &data[at + 4..]));
    let mut merge = CalendarMerge::new(Some("Agenda"), limits.clone()).expect("en-tête");
    let mut expected = 0;
    for text in [first, second] {
        let Ok(calendar) = parse_calendar(text, &limits) else {
            return;
        };
        expected += kept(&calendar.value);
        // Un nom de fuseau reçu peut être impossible à récrire : l'export s'arrête
        if merge.add(calendar.value.source().as_str()).is_err() {
            return;
        }
    }
    let file = merge.finish();
    let Ok(read) = parse_calendar(file.as_bytes(), &limits) else {
        // Seule raison permise : les deux ensemble dépassent une borne
        assert!(data.len() > 1024, "export illisible");
        return;
    };
    assert_eq!(kept(&read.value), expected);
});
