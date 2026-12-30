// SPDX-License-Identifier: AGPL-3.0-only

//! `PatchObject` (première ligne) appliqué à un objet (la suite) : aucun arrêt, seules les
//! propriétés nommées changent, et l'appliquer une seconde fois ne change rien.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::jmap::core::json::{parse_json, JsonLimits};
use lyxal_mail_proto::jmap::core::patch::PatchObject;
use lyxal_mail_proto::jmap::core::request::CreatedIds;
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_mail_proto::jmap::mail::email::EmailUpdate;
use serde_json::{Map, Value};

fuzz_target!(|data: &[u8]| {
    let end = data
        .iter()
        .position(|byte| *byte == b'\n')
        .unwrap_or(data.len());
    let limits = JsonLimits::default();
    let Ok(Value::Object(patch)) = parse_json(&data[..end], &limits) else {
        return;
    };
    let Ok(patch) = PatchObject::parse(patch) else {
        return;
    };
    if let (Ok(update), Some(current)) = (EmailUpdate::read(&patch), Id::new("a")) {
        let _ = update.mailbox(&current, &CreatedIds::default());
    }
    let rest = data.get(end + 1..).unwrap_or_default();
    let Ok(Value::Object(mut object)) = parse_json(rest, &limits) else {
        return;
    };
    let Ok(changed) = patch.changes(&object, &["id"]) else {
        return;
    };
    for name in changed.keys() {
        assert_ne!(name, "id");
        assert!(patch.iter().any(|(path, _)| path.first() == Some(name)));
    }
    object.extend(changed);
    assert_eq!(patch.changes(&object, &["id"]), Ok(Map::new()));
});
