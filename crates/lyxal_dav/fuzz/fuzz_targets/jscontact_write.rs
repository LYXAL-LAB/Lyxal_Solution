// SPDX-License-Identifier: AGPL-3.0-only

//! Objet JSON quelconque, écrit en carte neuve, posé sur une carte ou appliqué comme modification :
//! accepté ou refusé, jamais un arrêt. Entrée : une carte facultative, puis l'objet, qui commence à
//! la première ligne ouvrant une accolade.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    jscontact::{apply_patch, write_card, CardPhotos, CardView},
    json::{ReadOptions, WriteOptions},
    vcard::parse_vcards,
    Limits,
};

fuzz_target!(|data: &[u8]| {
    let start = if data.first() == Some(&b'{') {
        Some(0)
    } else {
        data.windows(2)
            .position(|pair| pair == b"\n{")
            .map(|at| at + 1)
    };
    let Some((text, object)) = start.map(|at| data.split_at(at)) else {
        return;
    };
    let Ok(wanted) = serde_json::from_slice(object) else {
        return;
    };
    if let Ok(text) = write_card(&wanted, &WriteOptions::default()) {
        let card = &parse_vcards(text.as_bytes(), &Limits::import())
            .expect("carte illisible")
            .value[0];
        CardView::read(card, &ReadOptions::default()).expect("carte non lue");
    }
    let Ok(parsed) = parse_vcards(text, &Limits::default()) else {
        return;
    };
    for card in &parsed.value {
        let Ok(read) = CardView::read(card, &ReadOptions::default()) else {
            continue;
        };
        let _ = read.value.edits(&wanted);
        let mut photos = CardPhotos::new("f", Some(card));
        let _ = photos.offer("a", text.to_vec());
        let _ = photos.offer("b", b"GIF89a".to_vec());
        let options = ReadOptions {
            blobs: &photos,
            ..ReadOptions::default()
        };
        let named = CardView::read(card, &options).expect("images illisibles");
        let _ = named.value.public_edits(&wanted);
        let mut patched = read.value.object().clone();
        if apply_patch(&mut patched, &wanted).is_ok() {
            let _ = read.value.edits(&patched);
        }
    }
});
