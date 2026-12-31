// SPDX-License-Identifier: AGPL-3.0-only

//! Carte quelconque lue en JSContact : la rendre telle quelle ne change rien, la renommer réussit
//! toujours, et une carte neuve dit le même objet.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    jscontact::{write_card, CardView},
    json::{ReadOptions, WriteOptions},
    vcard::parse_vcards,
    DiagnosticKind, Limits,
};
use serde_json::json;

fuzz_target!(|data: &[u8]| {
    let Ok(parsed) = parse_vcards(data, &Limits::default()) else {
        return;
    };
    for card in &parsed.value {
        let Ok(read) = CardView::read(card, &ReadOptions::default()) else {
            continue;
        };
        let view = read.value;
        assert!(view
            .edits(view.object())
            .expect("carte inchangée")
            .is_empty());
        let _ = view.public_object();
        let mut wanted = view.object().clone();
        wanted.insert("name".into(), json!({ "full": "Zoé Neuve" }));
        let edits = view.edits(&wanted).expect("carte non renommée");
        view.card()
            .apply(edits, &Limits::import())
            .expect("éditions inapplicables");
        // Une ligne que le JSON ne sait pas dire peut en changer une autre.
        let whole = |kind| kind != DiagnosticKind::UnconvertedProperty;
        if read
            .diagnostics
            .iter()
            .all(|diagnostic| whole(diagnostic.kind))
        {
            write_card(view.object(), &WriteOptions::default()).expect("carte non recréée");
        }
    }
});
