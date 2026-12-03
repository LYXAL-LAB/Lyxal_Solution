// SPDX-License-Identifier: AGPL-3.0-only

//! Exécution Sieve (sous-lot 10a) : premier octet, longueur du script (par 16 octets) ; puis le
//! script et le message. Aucun arrêt ; l'exécution se termine toujours dans les bornes
//! (instructions, mémoire, échéance) ; chaque demande reçoit une réponse tirée des octets ; une
//! erreur d'exécution ne laisse que la garde implicite.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::sieve::{
    Action, Arena, CompileLimits, Compiler, Execution, ExecutionParams, Input, Profile, Request,
    RunLimits, Runtime, SpamVerdict, Step, VirusVerdict,
};
use mail_parser::MessageParser;

fuzz_target!(|raw: &[u8]| {
    let [split, rest @ ..] = raw else {
        return;
    };
    let split = usize::from(*split).saturating_mul(16).min(rest.len());
    let (script, message) = rest.split_at(split);
    let profile = Profile::lyxal();
    let Ok(compiled) = Compiler::new(&profile, CompileLimits::default()).compile(script) else {
        return;
    };
    let Some(message) = MessageParser::default().parse(message) else {
        return;
    };
    let runtime = Runtime::new(&profile, RunLimits::default(), "mx.example.com");
    let mut arena = Arena::new();
    let params = ExecutionParams {
        envelope_from: "sender@example.org",
        envelope_to: "user+tag@example.com",
        account_address: "user@example.com",
        account_name: "User \"Name\"",
        domain: "example.com",
        subaddress: true,
        spam: SpamVerdict::Probability(0.5),
        virus: VirusVerdict::Clean,
        now: 1_700_000_000,
    };
    let mut execution = Execution::new(&runtime, &compiled, &message, &mut arena, params);
    let mut answers = raw.iter().cycle();
    for _ in 0..64 {
        match execution.step() {
            Step::Finished(outcome) => {
                if outcome.error.is_some() {
                    assert!(matches!(outcome.actions.as_slice(), [Action::Keep { .. }]));
                }
                assert!(outcome.instructions <= RunLimits::default().max_instructions + 1);
                return;
            }
            Step::Pending(Request::Include { .. }) => {
                let include = answers.next().is_some_and(|byte| byte & 1 == 1);
                execution.resume(Input::Script(include.then(|| compiled.clone())));
            }
            Step::Pending(_) => {
                let answer = answers.next().is_some_and(|byte| byte & 1 == 1);
                execution.resume(Input::Bool(answer));
            }
        }
    }
});
