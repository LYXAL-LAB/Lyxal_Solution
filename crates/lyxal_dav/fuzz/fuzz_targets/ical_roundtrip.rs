// SPDX-License-Identifier: AGPL-3.0-only

//! Lire, écrire comme une production, relire : même modèle.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::{parse_calendar, write_calendar, Calendar, ComponentDraft, ComponentId},
    Limits,
};

fn draft(calendar: &Calendar, id: ComponentId) -> ComponentDraft {
    let component = calendar.component(id).expect("composant du même agenda");
    ComponentDraft {
        kind: component.kind().clone(),
        entries: component.entries().to_vec(),
        children: calendar
            .children(id)
            .map(|(child, _)| draft(calendar, child))
            .collect(),
    }
}

fuzz_target!(|data: &[u8]| {
    // Un `CR` isolé dans un texte est écrit `\n` : écart voulu, hors de cet essai.
    if data
        .windows(2)
        .any(|pair| pair[0] == b'\r' && pair[1] != b'\n')
    {
        return;
    }
    let limits = Limits::default();
    let Ok(first) = parse_calendar(data, &limits) else {
        return;
    };
    let first = draft(&first.value, first.value.roots()[0]);
    // Une valeur reçue peut être impossible à produire (caractère de contrôle, nom hors norme).
    let Ok(text) = write_calendar(&first, &limits) else {
        return;
    };
    let Ok(second) = parse_calendar(text.as_bytes(), &limits) else {
        // Seule raison permise : l'écriture normalisée dépasse une borne de ligne.
        assert!(data.len() > 1024, "production illisible");
        return;
    };
    assert_eq!(first, draft(&second.value, second.value.roots()[0]));
});
