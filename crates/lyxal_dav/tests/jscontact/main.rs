// SPDX-License-Identifier: AGPL-3.0-only

//! JSContact et vCard (sous-lot 20e).

mod corpus;
mod edits;
mod photos;
mod random;
mod rfc9555;

use lyxal_dav::{
    jscontact::{write_card, CardView},
    json::{ConvertError, ReadOptions, WriteOptions},
    vcard::{parse_vcards, Vcard},
    Diagnostic, DiagnosticKind, Limits,
};
use serde_json::{json, Map, Value};

type Object = Map<String, Value>;

fn object(value: Value) -> Object {
    match value {
        Value::Object(object) => object,
        _ => panic!("un objet est attendu"),
    }
}

fn card(text: &str) -> Vcard {
    let mut cards = parse_vcards(text.as_bytes(), &Limits::default())
        .unwrap()
        .value;
    assert_eq!(cards.len(), 1);
    cards.remove(0)
}

/// Carte 4.0 de ces lignes.
fn v4(lines: &str) -> Vcard {
    card(&format!(
        "BEGIN:VCARD\r\nVERSION:4.0\r\n{}\r\nEND:VCARD\r\n",
        crlf(lines)
    ))
}

fn crlf(lines: &str) -> String {
    lines.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn view(card: &Vcard) -> CardView<'static> {
    CardView::read(card, &ReadOptions::default()).unwrap().value
}

fn diagnostics(card: &Vcard) -> Vec<Diagnostic> {
    CardView::read(card, &ReadOptions::default())
        .unwrap()
        .diagnostics
}

/// Texte de la carte devenue `wanted`, déjà relu par la conversion ; relu encore ici.
fn edited(view: &CardView, wanted: &Object) -> Result<Vcard, ConvertError> {
    let edits = view.edits(wanted)?;
    let card = view.card().apply(edits, &Limits::default()).unwrap().value;
    let options = ReadOptions {
        fallback_uid: wanted.get("uid").and_then(Value::as_str),
        ..ReadOptions::default()
    };
    let again = CardView::read(&card, &options).unwrap().value;
    // Le voisinage d'une ligne groupée change ce qu'elle dit : la conversion en tient compte.
    let grouped = |object: &Object| {
        serde_json::to_string(object)
            .unwrap()
            .contains("\"group\":")
    };
    let labels = |view: &CardView| {
        view.card()
            .source()
            .as_str()
            .to_uppercase()
            .contains("X-ABLABEL")
    };
    // Une traduction dont la modification a retiré ou changé l'objet est partie avec lui.
    let mut same = wanted.clone();
    let changed = |path: &str| {
        let top = path.split('/').next().unwrap();
        view.object().get(top) != wanted.get(top)
    };
    let left = again.object().get("localizations");
    if let Some(languages) = same.get_mut("localizations").and_then(Value::as_object_mut) {
        for (language, patch) in languages.iter_mut() {
            let left = left.and_then(|left| left.get(language));
            if let Some(patch) = patch.as_object_mut() {
                patch.retain(|path, _| {
                    left.is_some_and(|left| left.get(path).is_some()) || !changed(path)
                });
            }
        }
        languages.retain(|_, patch| patch != &json!({}));
        if languages.is_empty() {
            same.remove("localizations");
        }
    }
    assert!(
        grouped(wanted) || labels(view) || again.edits(&same).unwrap().is_empty(),
        "la relecture diffère :\n{}\n{}\n{:#?}",
        card.source().as_str(),
        serde_json::to_string_pretty(wanted).unwrap(),
        again.object()
    );
    Ok(card)
}

fn created(wanted: &Object) -> Result<String, ConvertError> {
    write_card(wanted, &WriteOptions::default())
}

/// Ce qui doit tenir pour toute carte, si bizarre soit-elle.
fn check(card: &Vcard) {
    let view = view(card);
    let text = card.source().as_str();
    assert!(view.edits(view.object()).unwrap().is_empty(), "{text}");
    // Ce que le client n'a pas vu revient : rendre tel quel l'objet reçu ne change rien.
    let seen = view.public_edits(&view.public_object());
    assert!(seen.is_ok_and(|edits| edits.is_empty()), "{text}");
    replace_elements(&view);
    // Une ligne que le JSON ne sait pas dire peut en changer une autre.
    let is_whole = |d: &Diagnostic| d.kind != DiagnosticKind::UnconvertedProperty;
    let is_whole = diagnostics(card).iter().all(is_whole);
    photos::check_photos(card, is_whole);
    if is_whole {
        recreate(&view);
    }
    for name in [
        json!({ "full": "Zoé Neuve" }),
        json!({ "components": [
            { "kind": "surname", "value": "Neuve" }, { "kind": "given", "value": "Zoé" }
        ] }),
    ] {
        let mut wanted = view.object().clone();
        wanted.insert("name".into(), name);
        rename(&view, &wanted);
    }
    // Un client qui ne change que le nom affiché laisse le reste du nom en place.
    let mut wanted = view.object().clone();
    let name = wanted.entry("name").or_insert_with(|| json!({}));
    name["full"] = json!("Zoé Neuve");
    rename(&view, &wanted);
}

/// Une carte neuve dit le même objet.
fn recreate(view: &CardView) {
    let text = view.card().source().as_str();
    let again = created(view.object()).unwrap_or_else(|error| {
        panic!(
            "{error:?} : {}\n{text}\n{:#?}",
            property(&error),
            view.object()
        )
    });
    let again = self::view(&self::card(&again));
    assert!(
        again
            .edits(view.object())
            .is_ok_and(|edits| edits.is_empty()),
        "la carte neuve diffère :\n{text}\n{}\n{:#?}\n{:#?}",
        again.card().source().as_str(),
        view.object(),
        again.object()
    );
}

/// Changer le nom réussit, et ne touche que ses lignes.
fn rename(view: &CardView, wanted: &Object) {
    let renamed = edited(view, wanted).unwrap_or_else(|error| {
        panic!(
            "{error:?} : {}\n{}\n{wanted:#?}",
            property(&error),
            view.card().source().as_str()
        )
    });
    let rest = |card: &Vcard| -> Vec<String> {
        let text = card
            .source()
            .as_str()
            .replace("\r\n", "\n")
            .replace("\n ", "")
            .replace("\n\t", "");
        let is_name = |line: &&str| {
            let name = line.split([':', ';']).next().unwrap().to_ascii_uppercase();
            let name = name.rsplit('.').next().unwrap().to_string();
            !["FN", "N", "UID", "JSPROP", ""].contains(&name.as_str())
        };
        text.split('\n')
            .filter(is_name)
            .map(str::to_string)
            .collect()
    };
    assert_eq!(rest(view.card()), rest(&renamed));
}

fn property(error: &ConvertError) -> String {
    match error {
        ConvertError::Invalid(rejected)
        | ConvertError::Unwritable(rejected)
        | ConvertError::UnknownBlob(rejected) => rejected.property().to_string(),
        _ => String::new(),
    }
}

/// Remplacer un élément sous sa clé réussit aussi avec ce que le client n'a pas vu.
fn replace_elements(view: &CardView) {
    let news = [
        ("phones", json!({ "number": "+33999" })),
        ("emails", json!({ "address": "neuf@exemple.test" })),
        ("onlineServices", json!({ "uri": "https://neuf.test/" })),
        (
            "onlineServices",
            json!({ "service": "Neuf", "user": "zoe" }),
        ),
        ("addresses", json!({ "full": "1 rue Neuve" })),
        ("nicknames", json!({ "name": "Neuf" })),
        ("notes", json!({ "note": "Neuve" })),
        ("links", json!({ "uri": "https://neuf.test/" })),
        (
            "media",
            json!({ "kind": "photo", "uri": "https://neuf.test/" }),
        ),
        ("titles", json!({ "name": "Neuf" })),
        ("organizations", json!({ "name": "Neuve" })),
        (
            "anniversaries",
            json!({ "kind": "birth", "date": { "year": 1980 } }),
        ),
    ];
    for (collection, new) in news {
        let public = view.public_object();
        let keys = public.get(collection).and_then(Value::as_object);
        for key in keys.into_iter().flat_map(Object::keys).take(1) {
            let mut wanted = public.clone();
            wanted[collection][key] = new.clone();
            let restored = view.public_edits(&wanted);
            let plain = || {
                let mut whole = wanted.clone();
                let lines = view.object().get("vCardProps").cloned();
                whole.extend(lines.map(|lines| ("vCardProps".to_string(), lines)));
                view.edits(&whole)
            };
            assert!(
                restored.is_ok() || plain().is_err(),
                "{collection}/{key} : {restored:?}\n{}",
                view.card().source().as_str()
            );
        }
    }
}
