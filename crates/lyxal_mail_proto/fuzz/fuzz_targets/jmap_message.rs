// SPDX-License-Identifier: AGPL-3.0-only

//! `Email` à créer quelconque, écrit puis relu : aucun arrêt, message lisible, sujet et texte
//! gardés. Les mêmes octets sont aussi lus comme un message reçu, toutes propriétés demandées.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::jmap::core::fields::{Fields, FromJson};
use lyxal_mail_proto::jmap::core::json::{parse_json, JsonLimits};
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_mail_proto::jmap::mail::blob::BlobRef;
use lyxal_mail_proto::jmap::mail::body::{body_value, BodyStructure, RawPart};
use lyxal_mail_proto::jmap::mail::build::BuildOptions;
use lyxal_mail_proto::jmap::mail::draft::EmailCreate;
use lyxal_mail_proto::jmap::mail::email::{BodyArguments, EmailProperty};
use lyxal_mail_proto::jmap::mail::header::{HeaderFields, HeaderProperty};
use lyxal_mail_proto::mime::{parse, BodyPart, MimeLimits, ParsedMessage, PartBody};
use serde_json::json;
use time::OffsetDateTime;

const BOUNDARY: &str = "Zq7Zq7Zq7Zq7";

/// Lit un message comme `Email/get` : aucune propriété n'arrête la lecture.
fn read(raw: &[u8]) -> Option<ParsedMessage> {
    let fields = HeaderFields::parse(raw);
    for form in [
        "Raw",
        "Text",
        "Addresses",
        "GroupedAddresses",
        "MessageIds",
        "Date",
        "URLs",
    ] {
        let property = format!("header:X-A:as{form}:all");
        HeaderProperty::parse(&property).unwrap().json(&fields);
    }
    let message = parse(raw, &MimeLimits::default()).ok()?;
    let arguments = json!({"bodyProperties": [
        "partId", "blobId", "size", "name", "type", "charset", "disposition", "cid", "language",
        "location", "headers", "subParts", "header:X-A:asText"
    ]});
    let arguments = BodyArguments::read(&mut Fields::from_json(arguments).unwrap()).unwrap();
    let blob = BlobRef::parse(&Id::new("Ma").unwrap()).unwrap();
    if let Some(structure) = BodyStructure::new(&message.structure) {
        for name in [
            "bodyStructure",
            "textBody",
            "htmlBody",
            "attachments",
            "hasAttachment",
        ] {
            let property = EmailProperty::parse(name).unwrap();
            structure
                .property(&property, &arguments, &blob, |part| RawPart::of(raw, part))
                .unwrap();
        }
    }
    Some(message)
}

fn first_leaf(part: &BodyPart) -> &BodyPart {
    match &part.body {
        PartBody::Multipart(children) => children.first().map_or(part, first_leaf),
        _ => part,
    }
}

fuzz_target!(|text: &[u8]| {
    read(text);
    let Ok(email) = parse_json(text, &JsonLimits::default()) else {
        return;
    };
    // Le vrai séparateur est tiré au sort après avoir reçu le contenu
    if text.windows(3).any(|window| window == b"Zq7") {
        return;
    }
    let Some(create) = Fields::from_json(email.clone()).and_then(|f| EmailCreate::read(f).ok())
    else {
        return;
    };
    let options = BuildOptions {
        message_id: "a@b",
        date: OffsetDateTime::UNIX_EPOCH,
        boundary: BOUNDARY,
        max_bytes: 10_000_000,
    };
    // Chaque blob porte le texte de l'essai, sauf ceux qui n'existent pas
    let built = create.draft.build(&options, |id| {
        (!id.as_str().starts_with('_')).then_some(text)
    });
    let Ok(raw) = built else {
        return;
    };
    let message = read(&raw).expect("message écrit illisible");
    if let Some(subject) = email["subject"].as_str() {
        if subject.trim() == subject && subject.is_ascii() && !subject.contains("=?") {
            assert_eq!(message.envelope.subject.as_deref().unwrap_or(""), subject);
        }
    }
    let part_id = email["textBody"][0]["partId"].as_str();
    if let Some(value) = part_id.and_then(|id| email["bodyValues"][id]["value"].as_str()) {
        let part = first_leaf(&message.structure);
        let body = RawPart::of(&raw, part).body.unwrap();
        let expected = value.replace("\r\n", "\n").replace('\r', "\n");
        let read = body_value(part, body, None);
        assert_eq!((read.value, read.is_encoding_problem), (expected, false));
    }
});
