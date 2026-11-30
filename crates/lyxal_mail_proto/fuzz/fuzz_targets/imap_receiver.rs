// SPDX-License-Identifier: AGPL-3.0-only

//! Récepteur IMAP sur des octets quelconques (lot 8) : aucun arrêt ; consommation jamais
//! au-delà de l'entrée ; même suite de résultats quel que soit le découpage (premier octet :
//! taille des morceaux) ; littéraux synchronisés acceptés ou refusés selon le deuxième octet ;
//! réponses d'erreur d'une seule ligne.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::imap::{ImapLimits, Received, Receiver};

fn run(input: &[u8], chunk: usize, accept: bool) -> Vec<String> {
    let limits = ImapLimits::new(8_192, 65_536, 1 << 20).unwrap_or_default();
    let mut receiver = Receiver::new(&limits);
    receiver.set_authenticated(true);
    let mut seen = Vec::new();
    for piece in input.chunks(chunk) {
        let mut rest = piece;
        loop {
            let ingested = receiver.ingest(rest);
            assert!(ingested.consumed <= rest.len());
            rest = &rest[ingested.consumed..];
            match ingested.item {
                Some(Ok(Received::LiteralWanted { size, .. })) => {
                    seen.push(format!("literal {size}"));
                    if accept {
                        receiver.accept_literal();
                    } else {
                        assert!(receiver.refuse_literal().is_some());
                    }
                }
                Some(Ok(Received::Request(request))) => {
                    seen.push(format!("{} {:?}", request.tag, request));
                }
                Some(Ok(Received::Line(_))) => seen.push("line".to_owned()),
                Some(Err(error)) => {
                    let bytes = error.response().into_bytes();
                    assert!(bytes.ends_with(b"\r\n"));
                    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1);
                    seen.push(format!("error {:?}", error.reason));
                    if error.is_fatal() {
                        return seen;
                    }
                }
                None => {}
            }
            if rest.is_empty() {
                break;
            }
        }
    }
    seen
}

fuzz_target!(|raw: &[u8]| {
    let [split, mode, input @ ..] = raw else {
        return;
    };
    let accept = mode & 1 == 0;
    let whole = run(input, input.len().max(1), accept);
    let pieces = run(input, usize::from(*split).max(1), accept);
    assert_eq!(whole, pieces);
});
