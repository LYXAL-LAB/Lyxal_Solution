// SPDX-License-Identifier: AGPL-3.0-only

//! Récepteur POP3 (sous-lot 9e) : dialogue de la RFC 1939 (§10) lu sous chaque découpage,
//! propriétés `proptest` (aucun arrêt sur des octets quelconques ; consommation jamais au-delà
//! de l'entrée ; même suite de résultats quel que soit le découpage ; réponses d'erreur d'une
//! ligne, sans recopie de l'entrée).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use lyxal_mail_proto::pop3::{response, Command, Received, Receiver};
use proptest::prelude::*;

/// Éléments lus de `input` découpé en morceaux de `chunk` octets ; une ligne SASL est attendue
/// après chaque `AUTH` sans réponse initiale.
fn run(input: &[u8], chunk: usize) -> Vec<String> {
    let mut receiver = Receiver::new();
    let mut seen = Vec::new();
    for piece in input.chunks(chunk.max(1)) {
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

#[test]
fn the_rfc_1939_dialogue_is_read_under_every_split() {
    // RFC 1939 §10 (exemple de session), APOP remplacé par USER et PASS
    let dialogue = b"USER mrose\r\nPASS tanstaaf\r\nSTAT\r\nLIST\r\nRETR 1\r\nDELE 1\r\nRETR 2\r\nDELE 2\r\nQUIT\r\n";
    let whole = run(dialogue, dialogue.len());
    assert_eq!(whole.len(), 9);
    assert!(whole[0].starts_with("User"), "{whole:?}");
    assert!(!whole.concat().contains("tanstaaf"), "{whole:?}");
    for chunk in 1..dialogue.len() {
        assert_eq!(run(dialogue, chunk), whole, "découpage {chunk}");
    }
    // AUTH PLAIN avec continuation : la ligne suivante est l'échange SASL
    let auth = b"AUTH PLAIN\r\nAGplYW4AcGFzcw==\r\nSTAT\r\n";
    assert_eq!(
        run(auth, 3),
        vec![
            "Auth { mechanism: Plain, initial_response: None }".to_string(),
            "sasl 16".to_string(),
            "Stat".to_string()
        ]
    );
}

proptest! {
    /// Aucun arrêt ; même résultat quel que soit le découpage.
    #[test]
    fn any_bytes_under_any_split(
        input in proptest::collection::vec(prop_oneof![
            Just(b'\r'), Just(b'\n'), Just(b' '), Just(b'A'), Just(b'1'), any::<u8>()
        ], 0..2_000),
        chunk in 1usize..64,
    ) {
        prop_assert_eq!(run(&input, chunk), run(&input, input.len().max(1)));
    }

    /// Commandes connues assemblées de fragments : même résultat quel que soit le découpage.
    #[test]
    fn assembled_commands_under_any_split(
        lines in proptest::collection::vec(prop_oneof![
            Just("STAT\r\n".to_string()),
            Just("LIST 2\r\n".to_string()),
            Just("TOP 1 0\r\n".to_string()),
            Just("UIDL\r\n".to_string()),
            Just("AUTH PLAIN\r\n".to_string()),
            Just("PASS mot de passe\r\n".to_string()),
            Just("RETR 0\r\n".to_string()),
            Just("NOOP\n".to_string()),
            "[a-zA-Z0-9 .]{0,700}\r\n",
        ], 0..30),
        chunk in 1usize..40,
    ) {
        let input = lines.concat();
        prop_assert_eq!(run(input.as_bytes(), chunk), run(input.as_bytes(), input.len().max(1)));
    }
}
