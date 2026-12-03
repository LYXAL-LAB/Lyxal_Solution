// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de l'interprète Sieve (plan du lot 10, §12, sous-lot 10a), hors CI : essais
//! `#[ignore]`, à lancer à la main sur un binaire optimisé,
//!
//! ```text
//! cargo test -p lyxal_mail_proto --release --test sieve_measures -- --ignored --nocapture --test-threads 1
//! ```
//!
//! Les relevés sont reportés dans `README.md` (« Interprète Sieve », mesures).

use lyxal_mail_proto::sieve::{
    Arena, CompileLimits, CompiledScript, Compiler, Execution, ExecutionParams, Input, Outcome,
    Profile, RunLimits, Runtime, SpamVerdict, Step, VirusVerdict,
};
use mail_parser::{Message, MessageParser};
use std::time::{Duration, Instant};

/// Script de `rules` règles `header` / `address` / `fileinto`, sans correspondance sauf la
/// dernière.
fn rules_script(rules: usize) -> String {
    let mut script = String::from(
        "require [\"fileinto\", \"imap4flags\", \"variables\", \"relational\", \"subaddress\"];\n",
    );
    for i in 0..rules {
        match i % 4 {
            0 => script.push_str(&format!(
                "if header :contains \"subject\" [\"invoice {i}\", \"order {i}\"] {{ fileinto \"Folder{i}\"; stop; }}\n"
            )),
            1 => script.push_str(&format!(
                "if address :domain :is \"from\" \"vendor{i}.example\" {{ addflag \"\\\\Flagged\"; fileinto \"Vendors/{i}\"; }}\n"
            )),
            2 => script.push_str(&format!(
                "if anyof (header :matches \"list-id\" \"*list{i}.example*\", address :localpart \"to\" \"team{i}\") {{ fileinto \"Lists/{i}\"; }}\n"
            )),
            _ => script.push_str(&format!(
                "if allof (header :is \"x-priority\" \"{i}\", not exists \"x-skip-{i}\") {{ set \"p\" \"{i}\"; fileinto \"Prio${{p}}\"; }}\n"
            )),
        }
    }
    script.push_str("if header :contains \"subject\" \"report\" { fileinto \"Reports\"; }\n");
    script
}

/// Script d'environ `bytes` octets.
fn sized_script(bytes: usize) -> String {
    let mut rules = 1;
    loop {
        let script = rules_script(rules);
        if script.len() >= bytes {
            return rules_script(rules - 1);
        }
        rules += 1;
    }
}

fn message(body_bytes: usize) -> Vec<u8> {
    let mut raw = String::from(
        "Received: from mx.example.org by mx.example.com; Tue, 1 Dec 2026 10:00:00 +0000\r\n\
         From: Alice <alice@example.org>\r\n\
         To: User <user@example.com>\r\n\
         Subject: Weekly report\r\n\
         Message-ID: <1@example.org>\r\n\
         Date: Tue, 1 Dec 2026 10:00:00 +0000\r\n\
         Content-Type: text/plain; charset=utf-8\r\n\r\n",
    );
    let line = "The quick brown fox jumps over the lazy dog, again and again and again.\r\n";
    while raw.len() < body_bytes {
        raw.push_str(line);
    }
    raw.into_bytes()
}

fn params() -> ExecutionParams<'static> {
    ExecutionParams {
        envelope_from: "alice@example.org",
        envelope_to: "user@example.com",
        account_address: "user@example.com",
        account_name: "User",
        domain: "example.com",
        subaddress: true,
        spam: SpamVerdict::Ham,
        virus: VirusVerdict::Clean,
        now: 1_700_000_000,
    }
}

fn execute(
    runtime: &Runtime,
    script: &CompiledScript,
    message: &Message<'_>,
    arena: &mut Arena,
) -> Outcome {
    let mut execution = Execution::new(runtime, script, message, arena, params());
    loop {
        match execution.step() {
            Step::Finished(outcome) => return outcome,
            Step::Pending(_) => execution.resume(Input::Bool(false)),
        }
    }
}

fn percentile(samples: &mut [Duration], p: f64) -> Duration {
    samples.sort_unstable();
    let index = ((samples.len() as f64 - 1.0) * p).round() as usize;
    samples[index]
}

fn report(name: &str, samples: &mut [Duration]) {
    let p50 = percentile(samples, 0.50);
    let p95 = percentile(samples, 0.95);
    let p99 = percentile(samples, 0.99);
    let max = percentile(samples, 1.0);
    println!(
        "{name}: p50 {p50:?}, p95 {p95:?}, p99 {p99:?}, max {max:?} ({} essais)",
        samples.len()
    );
}

#[test]
#[ignore = "mesure, binaire optimisé"]
fn compile_5k_and_64k() {
    let compiler = Compiler::new(&Profile::lyxal(), CompileLimits::default());
    for (name, bytes, runs) in [
        ("compilation 5 Kio", 5 * 1024, 2000),
        ("compilation 64 Kio", 63 * 1024, 200),
    ] {
        let script = sized_script(bytes);
        let mut samples = Vec::with_capacity(runs);
        let mut compiled_bytes = 0;
        for _ in 0..runs {
            let started = Instant::now();
            let compiled = compiler.compile(script.as_bytes()).expect("script compilé");
            samples.push(started.elapsed());
            compiled_bytes = compiled.compiled_bytes();
        }
        report(
            &format!(
                "{name} ({} octets, code {compiled_bytes} octets)",
                script.len()
            ),
            &mut samples,
        );
    }
}

#[test]
#[ignore = "mesure, binaire optimisé"]
fn run_100_rules_on_10k() {
    let compiler = Compiler::new(&Profile::lyxal(), CompileLimits::default());
    let script = compiler
        .compile(rules_script(100).as_bytes())
        .expect("script compilé");
    let raw = message(10 * 1024);
    let message = MessageParser::default().parse(&raw).expect("message");
    let runtime = Runtime::new(&Profile::lyxal(), RunLimits::default(), "mx.example.com");
    let mut arena = Arena::new();
    let mut samples = Vec::with_capacity(20_000);
    let mut instructions = 0;
    for _ in 0..20_000 {
        let started = Instant::now();
        let outcome = execute(&runtime, &script, &message, &mut arena);
        samples.push(started.elapsed());
        assert!(outcome.error.is_none(), "{:?}", outcome.error);
        instructions = outcome.instructions;
    }
    report(
        &format!(
            "exécution 100 règles, message 10 Kio ({instructions} instructions, arène {} octets)",
            arena.allocated_bytes()
        ),
        &mut samples,
    );
}

#[test]
#[ignore = "mesure, binaire optimisé"]
fn worst_cases_stay_under_the_deadline() {
    let compiler = Compiler::new(&Profile::lyxal(), CompileLimits::default());
    let runtime = Runtime::new(&Profile::lyxal(), RunLimits::default(), "mx.example.com");
    let raw = message(1024 * 1024);
    let message = MessageParser::default().parse(&raw).expect("message");
    let mut arena = Arena::new();
    let cases = [
        (
            "10 000 instructions",
            format!("if allof ({}) {{ keep; }}\n", vec!["true"; 100].join(",")).repeat(120),
        ),
        (
            "body sur 1 Mio, 600 tests",
            format!(
                "require \"body\";\n{}",
                (0..600)
                    .map(|i| format!("if body :text :contains \"absent-{i}\" {{ discard; }}\n"))
                    .collect::<String>()
            ),
        ),
        (
            "regex sur le corps, 100 tests",
            format!(
                "require [\"body\", \"regex\"];\n{}",
                (0..100)
                    .map(|i| format!(
                        "if body :text :regex \"[a-z]+ [a-z]+ zq{i}\" {{ discard; }}\n"
                    ))
                    .collect::<String>()
            ),
        ),
    ];
    for (name, script) in cases {
        let script = compiler.compile(script.as_bytes()).expect("script compilé");
        let mut samples = Vec::with_capacity(20);
        let mut last = None;
        for _ in 0..20 {
            let started = Instant::now();
            let outcome = execute(&runtime, &script, &message, &mut arena);
            samples.push(started.elapsed());
            last = Some((outcome.error, outcome.instructions));
        }
        report(&format!("pire cas : {name} ({last:?})"), &mut samples);
        assert!(percentile(&mut samples, 1.0) < Duration::from_millis(250));
    }
}
