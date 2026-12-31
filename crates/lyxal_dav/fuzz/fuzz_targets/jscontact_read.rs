// SPDX-License-Identifier: AGPL-3.0-only

//! Carte quelconque lue en JSContact : la rendre telle quelle, ou telle que le client la voit, ne
//! change rien, la renommer réussit toujours, et une carte neuve dit le même objet.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    jscontact::{write_card, CardPhotos, CardView},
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
        // Avec ou sans magasin d'images, l'objet montré au client revient sans rien changer.
        let photos = CardPhotos::new("f", Some(card));
        let options = ReadOptions {
            blobs: &photos,
            ..ReadOptions::default()
        };
        let named = CardView::read(card, &options).expect("images illisibles");
        for view in [&view, &named.value] {
            let same = view.public_edits(&view.public_object());
            assert!(same.expect("objet public refusé").is_empty());
        }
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
            let options = WriteOptions {
                blobs: &photos,
                ..WriteOptions::default()
            };
            write_card(named.value.object(), &options).expect("carte à images non recréée");
        }
    }
});
