// SPDX-License-Identifier: AGPL-3.0-only

//! Arguments du courrier et identifiants de blob quelconques : aucun arrêt, un identifiant lu
//! s'écrit comme il a été reçu.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_jmap::fields::Fields;
use lyxal_jmap::json::{parse_json, JsonLimits};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::request::{CoreLimits, CreatedIds};
use lyxal_jmap::types::Id;
use lyxal_mail_proto::jmap::mail::blob::BlobRef;
use lyxal_mail_proto::jmap::mail::email::{
    BodyArguments, EmailUpdate, ImportArguments, ParseArguments,
};
use serde_json::Value;

fuzz_target!(|text: &[u8]| {
    if let Some(id) = std::str::from_utf8(text).ok().and_then(Id::new) {
        if let Some(blob) = BlobRef::parse(&id) {
            assert_eq!(blob.id(), Some(id));
        }
    }
    let Ok(Value::Object(arguments)) = parse_json(text, &JsonLimits::default()) else {
        return;
    };
    let limits = CoreLimits::default();
    let fields = || Fields::new(arguments.clone());
    let _ = BodyArguments::read(&mut fields());
    let _ = ParseArguments::read(&mut fields(), &limits);
    let _ = ImportArguments::read(&mut fields(), &limits);
    let Ok(patch) = PatchObject::parse(arguments) else {
        return;
    };
    if let (Ok(update), Some(current)) = (EmailUpdate::read(&patch), Id::new("a")) {
        let _ = update.mailbox(&current, &CreatedIds::default());
    }
});
