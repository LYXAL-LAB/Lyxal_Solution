// SPDX-License-Identifier: AGPL-3.0-only

//! Récepteur ManageSieve sur des octets quelconques (sous-lot 10d) : aucun arrêt ;
//! consommation jamais au-delà de l'entrée ; même suite de résultats quel que soit le découpage
//! (premier octet : taille des morceaux ; deuxième : session authentifiée, taille au-delà de
//! laquelle un littéral est refusé) ; réponse SASL attendue après `AUTHENTICATE` sans réponse
//! initiale ; réponses d'erreur d'une seule ligne ; lecture arrêtée à la première erreur fatale
//! (connexion fermée par la session).

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::managesieve::{response, Command, Received, Receiver, Status};

fn run(input: &[u8], chunk: usize, authenticated: bool, keep_up_to: u32) -> Vec<String> {
    let mut receiver = Receiver::new();
    receiver.set_authenticated(authenticated);
    let mut seen = Vec::new();
    for piece in input.chunks(chunk) {
        let mut rest = piece;
        loop {
            let ingested = receiver.ingest(rest);
            assert!(ingested.consumed <= rest.len());
            rest = &rest[ingested.consumed..];
            match ingested.item {
                Some(Ok(Received::Literal { size })) => {
                    assert!(authenticated);
                    if size <= keep_up_to {
                        receiver.accept_literal();
                    } else {
                        receiver.discard_literal();
                    }
                    seen.push(format!("literal {size}"));
                }
                Some(Ok(Received::Request(request))) => {
                    assert!(request.arguments.len() <= lyxal_mail_proto::managesieve::MAX_ARGUMENTS);
                    if request.command == Command::Authenticate && request.arguments.len() == 1 {
                        receiver.expect_sasl_response();
                    }
                    seen.push(format!("{request:?}"));
                }
                Some(Ok(Received::SaslResponse(data))) => {
                    seen.push(format!("sasl {}", data.as_bytes().len()));
                }
                Some(Err(error)) => {
                    let mut out = Vec::new();
                    let status = if error.is_fatal() { Status::Bye } else { Status::No };
                    response::status(&mut out, status, error.reason.code().as_ref(), error.reason.text());
                    assert_eq!(out.iter().filter(|&&b| b == b'\n').count(), 1);
                    seen.push(format!("error {error:?}"));
                    // Erreur fatale : la session ferme la connexion, le récepteur reste fermé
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
    let chunk = usize::from(*split).max(1);
    let authenticated = mode & 1 == 1;
    let keep_up_to = u32::from(mode >> 1) * 64;
    assert_eq!(
        run(input, input.len().max(1), authenticated, keep_up_to),
        run(input, chunk, authenticated, keep_up_to)
    );
});
