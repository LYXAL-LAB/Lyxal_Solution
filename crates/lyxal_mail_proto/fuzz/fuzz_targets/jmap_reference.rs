// SPDX-License-Identifier: AGPL-3.0-only

//! Pointeur (première ligne) appliqué à une réponse (la suite), seul puis par une référence
//! `#ids` : aucun arrêt, résultat dans les bornes et le même des deux façons.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::jmap::core::json::{parse_json, JsonLimits};
use lyxal_mail_proto::jmap::core::pointer::{resolve_references, Pointer, MAX_REFERENCE_ITEMS};
use lyxal_mail_proto::jmap::core::request::Invocation;
use serde_json::{json, Value};

fuzz_target!(|data: &[u8]| {
    let Some(end) = data.iter().position(|byte| *byte == b'\n') else {
        return;
    };
    let (Ok(path), Ok(Value::Object(root))) = (
        std::str::from_utf8(&data[..end]),
        parse_json(&data[end + 1..], &JsonLimits::default()),
    ) else {
        return;
    };
    let direct = Pointer::parse(path).and_then(|pointer| pointer.evaluate(&root).ok());
    if let Some(Value::Array(items)) = &direct {
        assert!(items.len() <= MAX_REFERENCE_ITEMS);
    }
    let Value::Object(mut arguments) =
        json!({"#ids": {"resultOf": "0", "name": "Email/query", "path": path}})
    else {
        return;
    };
    let responses = [Invocation {
        name: "Email/query".into(),
        arguments: root,
        call_id: "0".into(),
    }];
    let resolved = resolve_references(&mut arguments, &responses);
    assert_eq!(resolved.is_ok(), direct.is_some());
    if let Some(value) = direct {
        assert_eq!(arguments.get("ids"), Some(&value));
    }
});
