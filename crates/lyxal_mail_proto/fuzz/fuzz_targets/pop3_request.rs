// SPDX-License-Identifier: AGPL-3.0-only

//! Récepteur POP3 sur des octets quelconques (sous-lot 9e) : aucun arrêt ; consommation jamais
//! au-delà de l'entrée ; même suite de résultats quel que soit le découpage (premier octet :
//! taille des morceaux) ; ligne SASL attendue après `AUTH` sans réponse initiale ; réponses
//! d'erreur d'une seule ligne ; bourrage en flux de l'entrée (deuxième octet : coupure de
//! `TOP`) : même réponse quel que soit le découpage, toujours terminée par `CRLF.CRLF`.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::pop3::{response, Command, DotStuffer, Received, Receiver, TopFilter};

fn run(input: &[u8], chunk: usize) -> Vec<String> {
    let mut receiver = Receiver::new();
    let mut seen = Vec::new();
    for piece in input.chunks(chunk) {
        let mut rest = piece;
        loop {
            let ingested = receiver.ingest(rest);
            assert!(ingested.consumed <= rest.len());
            rest = &rest[ingested.consumed..];
            match ingested.item {
                Some(Ok(Received::Command(command))) => {
                    if matches!(
                        command,
                        Command::Auth {
                            initial_response: None,
                            ..
                        }
                    ) {
                        receiver.expect_sasl_line();
                    }
                    seen.push(format!("{command:?}"));
                }
                Some(Ok(Received::SaslLine(line))) => {
                    seen.push(format!("sasl {}", line.as_bytes().len()));
                }
                Some(Err(error)) => {
                    let mut out = Vec::new();
                    response::err(&mut out, None, error.message());
                    assert_eq!(out.iter().filter(|&&b| b == b'\n').count(), 1);
                    seen.push(format!("error {error:?}"));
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

/// Réponse bourrée en flux, morceaux de `chunk` octets.
fn stuffed(input: &[u8], chunk: usize, lines: Option<u32>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut stuffer = DotStuffer::default();
    let mut filter = lines.map(TopFilter::new);
    for piece in input.chunks(chunk) {
        let part = match filter.as_mut() {
            Some(filter) => filter.take(piece),
            None => piece,
        };
        stuffer.push(&mut out, part);
        if filter.as_ref().is_some_and(TopFilter::is_done) {
            break;
        }
    }
    let end = filter
        .as_ref()
        .map_or(lyxal_mail_proto::pop3::MessageEnd::AsIs, TopFilter::end);
    stuffer.finish(&mut out, end);
    assert!(out.ends_with(b"\r\n.\r\n") || out == b".\r\n");
    out
}

fuzz_target!(|raw: &[u8]| {
    let [split, top, input @ ..] = raw else {
        return;
    };
    let chunk = usize::from(*split).max(1);
    assert_eq!(run(input, input.len().max(1)), run(input, chunk));
    let lines = (top & 1 == 1).then_some(u32::from(top >> 1));
    assert_eq!(
        stuffed(input, input.len().max(1), lines),
        stuffed(input, chunk, lines)
    );
});
