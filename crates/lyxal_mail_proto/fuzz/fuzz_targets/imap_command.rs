// SPDX-License-Identifier: AGPL-3.0-only

//! Analyseurs des commandes IMAP (lot 8) sur des commandes quelconques : aucun arrêt ; un refus
//! donne une réponse d'une seule ligne, étiquetée.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::imap::{ImapLimits, ParseContext, ProtocolVersion, Received, Receiver};

fuzz_target!(|raw: &[u8]| {
    let Some((&mode, input)) = raw.split_first() else {
        return;
    };
    let ctx = ParseContext {
        version: if mode & 1 == 0 {
            ProtocolVersion::Rev1
        } else {
            ProtocolVersion::Rev2
        },
        utf8_accept: mode & 2 != 0,
    };
    let mut receiver = Receiver::new(&ImapLimits::default());
    receiver.set_authenticated(true);
    let mut rest = input;
    while !rest.is_empty() {
        let ingested = receiver.ingest(rest);
        rest = &rest[ingested.consumed..];
        if ingested.consumed == 0 && ingested.item.is_none() {
            return;
        }
        match ingested.item {
            Some(Ok(Received::LiteralWanted { .. })) => receiver.accept_literal(),
            Some(Ok(Received::Request(request))) => {
                if let Err(failure) = request.parse(ctx) {
                    let bytes = failure.response().into_bytes();
                    assert!(bytes.ends_with(b"\r\n"));
                    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1);
                }
            }
            Some(Ok(Received::Line(_))) => {}
            Some(Err(error)) if error.is_fatal() => return,
            Some(Err(_)) => {}
            None => {}
        }
    }
});
