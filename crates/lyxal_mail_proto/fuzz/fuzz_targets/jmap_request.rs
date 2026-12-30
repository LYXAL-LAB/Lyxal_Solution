// SPDX-License-Identifier: AGPL-3.0-only

//! Requêtes JMAP et messages WebSocket quelconques : aucun arrêt, une requête lue se réécrit et se
//! relit à l'identique, un identifiant de blob lu s'écrit comme il a été reçu.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::jmap::core::fields::Fields;
use lyxal_mail_proto::jmap::core::method::{GetArguments, QueryArguments, SetArguments};
use lyxal_mail_proto::jmap::core::request::{CoreLimits, Request, Response};
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_mail_proto::jmap::core::websocket::ClientMessage;
use lyxal_mail_proto::jmap::mail::blob::BlobRef;
use lyxal_mail_proto::jmap::mail::email::{BodyArguments, ImportArguments, ParseArguments};
use serde_json::{json, Value};

const CAPABILITIES: [&str; 2] = ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"];

fuzz_target!(|text: &[u8]| {
    let limits = CoreLimits::default();
    if let Some(id) = std::str::from_utf8(text).ok().and_then(Id::new) {
        if let Some(blob) = BlobRef::parse(&id) {
            assert_eq!(blob.id(), Some(id));
        }
    }
    if let Err(error) = ClientMessage::parse(text, &limits, &CAPABILITIES) {
        serde_json::to_vec(&error).unwrap();
    }
    let Ok(request) = Request::parse(text, &limits, &CAPABILITIES) else {
        return;
    };
    assert!(request.method_calls.len() <= limits.max_calls_in_request);
    for call in &request.method_calls {
        let fields = || Fields::new(call.arguments.clone());
        let _ = GetArguments::read(&mut fields(), &limits);
        let _ = SetArguments::read(&mut fields(), &limits);
        let _ = QueryArguments::read(&mut fields()).page(&[], 10);
        let _ = BodyArguments::read(&mut fields());
        let _ = ParseArguments::read(&mut fields(), &limits);
        let _ = ImportArguments::read(&mut fields(), &limits);
    }
    let response = Response {
        method_responses: request.method_calls.clone(),
        created_ids: request.created_ids.clone(),
        session_state: String::new(),
    };
    let written: Value = serde_json::to_value(&response).unwrap();
    let mut again = json!({"using": request.using, "methodCalls": written["methodResponses"]});
    if let Some(ids) = written.get("createdIds") {
        again["createdIds"] = ids.clone();
    }
    let again = Request::parse(again.to_string().as_bytes(), &limits, &CAPABILITIES);
    assert_eq!(again, Ok(request));
});
