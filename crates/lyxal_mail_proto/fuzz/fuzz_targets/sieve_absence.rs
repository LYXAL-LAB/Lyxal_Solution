// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse d'absence (sous-lot 12g) : trois octets de découpage, puis le sujet, le texte, le HTML
//! et le message reçu. Quels que soient les textes, le script engendré compile et n'a qu'une
//! action ; la réponse est tout ASCII, relue par le lecteur MIME, et ses en-têtes sont ceux que
//! nous écrivons, chacun une fois.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::sieve::{
    absence::{runtime, Absence, MAX_ENTITY_BYTES},
    Action, Arena, Execution, ExecutionParams, Input, MessageRef, Request, RunLimits, SeenKind,
    SpamVerdict, Step, VirusVerdict,
};
use mail_parser::MessageParser;

const HEADERS: [&str; 11] = [
    "from",
    "to",
    "subject",
    "date",
    "message-id",
    "in-reply-to",
    "references",
    "auto-submitted",
    "mime-version",
    "content-type",
    "content-transfer-encoding",
];

fuzz_target!(|raw: &[u8]| {
    let [subject, text, html, rest @ ..] = raw else {
        return;
    };
    let mut rest = rest;
    let mut part = |size: &u8| {
        let (part, left) = rest.split_at(usize::from(*size).saturating_mul(4).min(rest.len()));
        rest = left;
        String::from_utf8_lossy(part).into_owned()
    };
    // La fiche refuse un sujet sur plusieurs lignes ; le moteur ne s'y fie pas
    let (subject, text, html) = (part(subject), part(text), part(html));
    let Some(received) = MessageParser::default().parse(rest) else {
        return;
    };
    let addresses = ["user@example.com".to_string(), "team@example.com".to_string()];
    let script = Absence {
        episode: 1,
        subject: Some(&subject),
        text: Some(&text),
        html: Some(&html),
        addresses: &addresses,
    }
    .compile()
    .expect("script engendré compilé");
    let runtime = runtime(RunLimits::default(), "mx.example.com");
    let mut arena = Arena::new();
    let params = ExecutionParams {
        envelope_from: "sender@example.org",
        envelope_to: "user@example.com",
        account_address: "user@example.com",
        account_name: "",
        domain: "example.com",
        subaddress: true,
        spam: SpamVerdict::Unknown,
        virus: VirusVerdict::Unknown,
        now: 1_700_000_000,
    };
    let mut execution = Execution::new(&runtime, &script, &received, &mut arena, params);
    match execution.step() {
        // Silence (liste, automatique, adresse non citée) : seule la garde implicite
        Step::Finished(outcome) => {
            assert!(matches!(outcome.actions.as_slice(), [Action::Keep { .. }]));
            return;
        }
        Step::Pending(Request::Seen {
            kind: SeenKind::Vacation,
            ..
        }) => execution.resume(Input::Bool(false)),
        Step::Pending(_) => panic!("demande inattendue"),
    }
    let Step::Finished(outcome) = execution.step() else {
        panic!("seconde demande");
    };
    if outcome.error.is_some() {
        return;
    }
    let replies: Vec<&Vec<u8>> = outcome
        .actions
        .iter()
        .filter_map(|action| match action {
            Action::Vacation {
                to,
                message: MessageRef::Produced(index),
            } => {
                assert_eq!(to, "sender@example.org");
                outcome.messages.get(*index)
            }
            Action::Keep { .. } => None,
            _ => panic!("action inattendue"),
        })
        .collect();
    let [reply] = replies.as_slice() else {
        panic!("une seule réponse");
    };
    assert!(reply.is_ascii() && reply.len() <= MAX_ENTITY_BYTES + 64 * 1024);
    let reply = MessageParser::default().parse(reply.as_slice()).expect("réponse relue");
    let mut names: Vec<String> = reply
        .headers()
        .iter()
        .map(|header| header.name().as_str().to_ascii_lowercase())
        .collect();
    assert!(names.iter().all(|name| HEADERS.contains(&name.as_str())), "{names:?}");
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count, "en-tête en double");
});
