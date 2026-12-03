// SPDX-License-Identifier: AGPL-3.0-only

//! Interprète Sieve (sous-lot 10a, plan du lot 10 §4 à §6 et §11) : exemples des RFC par
//! extension du profil, extensions refusées, position des erreurs, bornes (aucun arrêt, garde
//! implicite seule), résumé, contrôles de la réponse d'absence, en-têtes protégés, motifs à
//! référence arrière refusés, sous-adressage coupé, demandes à l'appelant.

use lyxal_mail_proto::sieve::{
    Action, Arena, CompileError, CompileLimits, CompiledScript, Compiler, Execution,
    ExecutionParams, Input, MailboxName, MessageRef, Outcome, Profile, Request, RunError,
    RunLimits, Runtime, SeenKind, SpamVerdict, Step, VirusVerdict,
};
use mail_parser::MessageParser;
use std::time::Duration;

const MESSAGE: &str = "From: Alice <alice@example.org>\r\n\
To: User <user@example.com>\r\n\
Subject: Weekly report\r\n\
Message-ID: <1@example.org>\r\n\
X-Spam: no\r\n\
\r\n\
Hello, here is the weekly report.\r\n";

fn compile(script: &str) -> Result<CompiledScript, CompileError> {
    Compiler::new(&Profile::lyxal(), CompileLimits::default()).compile(script.as_bytes())
}

fn params() -> ExecutionParams<'static> {
    ExecutionParams {
        envelope_from: "alice@example.org",
        envelope_to: "user+reports@example.com",
        account_address: "user@example.com",
        account_name: "User",
        domain: "example.com",
        subaddress: true,
        spam: SpamVerdict::Unknown,
        virus: VirusVerdict::Unknown,
        now: 1_700_000_000,
    }
}

/// Exécute jusqu'au bout ; chaque demande reçoit la réponse de `answer` et est notée.
fn run_with(
    script: &CompiledScript,
    raw: &str,
    limits: RunLimits,
    params: ExecutionParams<'_>,
    mut answer: impl FnMut(&Request) -> Input,
) -> (Outcome, Vec<Request>) {
    let message = MessageParser::default()
        .parse(raw.as_bytes())
        .expect("message lisible");
    let runtime = Runtime::new(&Profile::lyxal(), limits, "mx.example.com");
    let mut arena = Arena::new();
    let mut execution = Execution::new(&runtime, script, &message, &mut arena, params);
    let mut requests = Vec::new();
    loop {
        match execution.step() {
            Step::Finished(outcome) => return (outcome, requests),
            Step::Pending(request) => {
                let input = answer(&request);
                requests.push(request);
                execution.resume(input);
            }
        }
    }
}

fn run(script: &str, raw: &str) -> Outcome {
    let script = compile(script).expect("script compilé");
    run_with(&script, raw, RunLimits::default(), params(), |_| {
        Input::Bool(false)
    })
    .0
}

fn keep() -> Action {
    Action::Keep {
        flags: Vec::new(),
        message: MessageRef::Original,
    }
}

#[test]
fn implicit_keep_when_nothing_decided() {
    let outcome = run("if false { discard; }", MESSAGE);
    assert_eq!(outcome.actions, vec![keep()]);
    assert!(outcome.error.is_none());
}

#[test]
fn rfc5228_discard_and_fileinto() {
    let outcome = run(
        r#"require "fileinto";
        if header :contains "subject" "report" { fileinto "Reports"; stop; }
        discard;"#,
        MESSAGE,
    );
    assert_eq!(
        outcome.actions,
        vec![Action::FileInto {
            mailbox: "Reports".to_string(),
            mailbox_id: None,
            special_use: None,
            create: false,
            flags: Vec::new(),
            message: MessageRef::Original,
        }]
    );
    assert_eq!(run("discard;", MESSAGE).actions, vec![Action::Discard]);
}

#[test]
fn rfc5232_flags_on_keep() {
    let outcome = run(
        r#"require "imap4flags"; addflag "\\Flagged"; addflag "work"; keep;"#,
        MESSAGE,
    );
    assert_eq!(
        outcome.actions,
        vec![Action::Keep {
            flags: vec!["\\Flagged".to_string(), "work".to_string()],
            message: MessageRef::Original,
        }]
    );
}

#[test]
fn rfc3894_redirect_copy_keeps() {
    let outcome = run(
        r#"require "copy"; redirect :copy "boss@example.net";"#,
        MESSAGE,
    );
    assert_eq!(
        outcome.actions,
        vec![
            Action::Redirect {
                address: "boss@example.net".to_string(),
                message: MessageRef::Original,
            },
            keep(),
        ]
    );
}

#[test]
fn rfc5429_reject_and_ereject() {
    let outcome = run(r#"require "reject"; reject "Not wanted";"#, MESSAGE);
    assert_eq!(
        outcome.actions,
        vec![Action::Reject {
            extended: false,
            reason: "Not wanted".to_string(),
        }]
    );
    let outcome = run(r#"require "ereject"; ereject "No";"#, MESSAGE);
    assert!(matches!(
        outcome.actions.as_slice(),
        [Action::Reject { extended: true, .. }]
    ));
}

#[test]
fn rfc5229_variables_and_rfc5231_relational() {
    let outcome = run(
        r#"require ["variables", "relational", "comparator-i;ascii-numeric", "fileinto"];
        if header :matches "subject" "* report" { set "kind" "${1}"; }
        if string :value "gt" :comparator "i;ascii-numeric" "10" "9" {
            fileinto "${kind}";
        }"#,
        MESSAGE,
    );
    assert!(matches!(
        outcome.actions.as_slice(),
        [Action::FileInto { mailbox, .. }] if mailbox == "Weekly"
    ));
}

#[test]
fn rfc5173_body_and_rfc5233_subaddress() {
    let outcome = run(
        r#"require ["body", "envelope", "subaddress", "fileinto"];
        if allof (body :contains "weekly", envelope :detail "to" "reports") {
            fileinto "Done";
        }"#,
        MESSAGE,
    );
    assert!(matches!(
        outcome.actions.as_slice(),
        [Action::FileInto { .. }]
    ));
}

#[test]
fn subaddress_off_keeps_the_whole_local_part() {
    let script = compile(
        r#"require ["envelope", "subaddress", "fileinto"];
        if envelope :detail "to" "reports" { fileinto "Detail"; }
        if envelope :user "to" "user+reports" { fileinto "User"; }"#,
    )
    .expect("script compilé");
    let params = ExecutionParams {
        subaddress: false,
        ..params()
    };
    let (outcome, _) = run_with(&script, MESSAGE, RunLimits::default(), params, |_| {
        Input::Bool(false)
    });
    assert!(matches!(
        outcome.actions.as_slice(),
        [Action::FileInto { mailbox, .. }] if mailbox == "User"
    ));
}

#[test]
fn rfc5235_spamtest_reads_the_verdict() {
    let script = compile(
        r#"require ["spamtestplus", "relational", "comparator-i;ascii-numeric", "fileinto"];
        if spamtest :percent :value "ge" :comparator "i;ascii-numeric" "80" { fileinto "Junk"; }"#,
    )
    .expect("script compilé");
    let params = ExecutionParams {
        spam: SpamVerdict::Probability(0.9),
        ..params()
    };
    let (outcome, _) = run_with(&script, MESSAGE, RunLimits::default(), params, |_| {
        Input::Bool(false)
    });
    assert!(matches!(
        outcome.actions.as_slice(),
        [Action::FileInto { mailbox, .. }] if mailbox == "Junk"
    ));
}

#[test]
fn rfc5490_mailboxexists_asks_the_caller() {
    let script = compile(
        r#"require ["mailbox", "fileinto"];
        if mailboxexists "Archive" { fileinto "Archive"; }"#,
    )
    .expect("script compilé");
    let (outcome, requests) = run_with(&script, MESSAGE, RunLimits::default(), params(), |_| {
        Input::Bool(true)
    });
    assert_eq!(
        requests,
        vec![Request::MailboxExists {
            mailboxes: vec![MailboxName::Path("Archive".to_string())],
            special_use: Vec::new(),
        }]
    );
    assert!(matches!(
        outcome.actions.as_slice(),
        [Action::FileInto { .. }]
    ));
}

#[test]
fn rfc7352_duplicate_asks_the_caller() {
    let script =
        compile(r#"require "duplicate"; if duplicate { discard; }"#).expect("script compilé");
    let (outcome, requests) = run_with(&script, MESSAGE, RunLimits::default(), params(), |_| {
        Input::Bool(true)
    });
    assert!(matches!(
        requests.as_slice(),
        [Request::Seen { kind: SeenKind::Duplicate, id, .. }] if id == "<1@example.org>"
            || id == "1@example.org"
    ));
    assert_eq!(outcome.actions, vec![Action::Discard]);
}

#[test]
fn rfc6609_include_asks_for_the_script() {
    let script = compile(r#"require "include"; include "rules";"#).expect("script compilé");
    let included = compile("discard;").expect("script inclus");
    let (outcome, requests) = run_with(&script, MESSAGE, RunLimits::default(), params(), |_| {
        Input::Script(Some(included.clone()))
    });
    assert_eq!(
        requests,
        vec![Request::Include {
            name: "rules".to_string()
        }]
    );
    assert_eq!(outcome.actions, vec![Action::Discard]);

    let (outcome, _) = run_with(&script, MESSAGE, RunLimits::default(), params(), |_| {
        Input::Script(None)
    });
    assert_eq!(
        outcome.error,
        Some(RunError::IncludeNotFound("rules".to_string()))
    );
    assert_eq!(outcome.actions, vec![keep()]);
}

#[test]
fn refused_extensions_fail_at_compile_time() {
    for extension in [
        "enotify",
        "extlists",
        "mboxmetadata",
        "servermetadata",
        "envelope-dsn",
        "envelope-deliverby",
        "redirect-dsn",
        "redirect-deliverby",
        "convert",
        "imapsieve",
        "vnd.stalwart.expressions",
        "vnd.dovecot.testsuite",
    ] {
        let error =
            compile(&format!("require \"{extension}\";\nkeep;")).expect_err("extension refusée");
        assert_eq!(error.line, 1, "{extension}");
        assert!(
            error.message.contains("is not supported"),
            "{extension}: {}",
            error.message
        );
        assert!(!Profile::lyxal().contains(extension));
    }
    let error = compile("require \"include\";\ninclude :global \"common\";")
        .expect_err("include :global refusé");
    assert_eq!(
        error.message,
        "Global scripts (include :global) are not supported"
    );
}

#[test]
fn profile_lists_and_removes_extensions() {
    let mut profile = Profile::lyxal();
    let extensions = profile.extensions();
    assert!(extensions.iter().any(|name| name == "vacation"));
    assert!(extensions.iter().any(|name| name == "fileinto"));
    assert!(profile.remove("vacation"));
    assert!(!profile.remove("vacation"));
    let compiler = Compiler::new(&profile, CompileLimits::default());
    assert!(compiler
        .compile(br#"require "vacation"; vacation "away";"#)
        .is_err());
}

#[test]
fn compile_errors_carry_line_and_column() {
    let error = compile("keep;\nif header :is \"subject\" {\n  discard;\n}").expect_err("erreur");
    assert_eq!(error.line, 2);
    assert!(error.column > 0);
    assert!(error.to_string().starts_with("line 2: "));

    let error = compile("keep;\n\nfoo;").expect_err("commande inconnue");
    assert_eq!(error.line, 3);
}

#[test]
fn script_size_limit() {
    let script = "keep;\n".repeat(64 * 1024 / 6 + 1);
    let error = compile(&script).expect_err("script trop long");
    assert_eq!(error.line, 0);
    assert_eq!(error.message, "Sieve script is too large");
}

#[test]
fn regex_back_references_are_refused_at_compile_time() {
    let error = compile(r#"require "regex"; if header :regex "subject" "(a)\\1" { discard; }"#)
        .expect_err("référence arrière refusée");
    assert!(error.message.starts_with("Invalid regular expression"));
    assert!(
        compile(r#"require "regex"; if header :regex "subject" "^we.*rt$" { discard; }"#).is_ok()
    );
}

#[test]
fn instruction_limit_leaves_the_implicit_keep() {
    let script = compile(&format!(
        "require \"fileinto\";\n{}",
        "fileinto \"A\";\n".repeat(200)
    ))
    .expect("script compilé");
    let limits = RunLimits {
        max_instructions: 50,
        ..RunLimits::default()
    };
    let (outcome, _) = run_with(&script, MESSAGE, limits, params(), |_| Input::Bool(false));
    assert_eq!(outcome.error, Some(RunError::Instructions));
    assert_eq!(outcome.actions, vec![keep()]);
}

#[test]
fn memory_limit_leaves_the_implicit_keep() {
    let mut script = String::from("require \"variables\";\nset \"a\" \"0123456789abcdef\";\n");
    for i in 0..400 {
        script.push_str(&format!(
            "set \"v{}\" \"${{a}}${{a}}${{a}}${{a}}{i}\";\n",
            i % 100
        ));
    }
    let script = compile(&script).expect("script compilé");
    let limits = RunLimits {
        max_memory_bytes: 4096,
        ..RunLimits::default()
    };
    let (outcome, _) = run_with(&script, MESSAGE, limits, params(), |_| Input::Bool(false));
    assert_eq!(outcome.error, Some(RunError::Memory));
    assert_eq!(outcome.actions, vec![keep()]);
}

#[test]
fn deadline_leaves_the_implicit_keep() {
    let script = compile(&format!(
        "require \"variables\";\n{}",
        "set \"a\" \"b\";\n".repeat(1000)
    ))
    .expect("script compilé");
    let limits = RunLimits {
        deadline: Duration::ZERO,
        ..RunLimits::default()
    };
    let (outcome, _) = run_with(&script, MESSAGE, limits, params(), |_| Input::Bool(false));
    assert_eq!(outcome.error, Some(RunError::Deadline));
    assert_eq!(outcome.actions, vec![keep()]);
}

#[test]
fn nested_include_limit() {
    let script = compile(r#"require "include"; include "self";"#).expect("script compilé");
    let again = script.clone();
    let (outcome, requests) = run_with(&script, MESSAGE, RunLimits::default(), params(), |_| {
        Input::Script(Some(again.clone()))
    });
    assert_eq!(outcome.error, Some(RunError::TooManyIncludes));
    assert_eq!(outcome.actions, vec![keep()]);
    assert!(requests.len() <= RunLimits::default().max_nested_includes + 1);
}

#[test]
fn redirect_limit_is_never_exceeded() {
    let script = compile(
        r#"redirect "a@example.net"; redirect "b@example.net"; redirect "c@example.net";
        redirect "d@example.net"; redirect "e@example.net";"#,
    )
    .expect("script compilé");
    let (outcome, _) = run_with(&script, MESSAGE, RunLimits::default(), params(), |_| {
        Input::Bool(false)
    });
    let redirects = outcome
        .actions
        .iter()
        .filter(|action| matches!(action, Action::Redirect { .. }))
        .count();
    assert!(redirects <= RunLimits::default().max_redirects);
}

#[test]
fn summary_reads_capabilities_from_the_code() {
    let script = compile(
        r#"require ["variables", "vacation", "reject", "editheader", "include"];
        set "to" "x@example.net";
        if false { redirect "${to}"; vacation "away"; reject "no"; addheader "X-A" "1"; include "rules"; }"#,
    )
    .expect("script compilé");
    let summary = script.summary();
    assert!(summary.redirect && summary.redirect_dynamic);
    assert!(summary.vacation && summary.reject && summary.editheader && summary.include);
    assert!(summary.requires.iter().any(|name| name == "vacation"));
    assert!(script.compiled_bytes() > 0);

    let summary = compile(r#"redirect "fixed@example.net";"#)
        .expect("script compilé")
        .summary();
    assert!(summary.redirect && !summary.redirect_dynamic);
    assert!(!summary.vacation && !summary.include);
}

const VACATION: &str = r#"require "vacation"; vacation :days 1 "I am away.";"#;

fn vacation_actions(raw: &str, envelope_from: &str) -> (Vec<Action>, Vec<Request>) {
    let script = compile(VACATION).expect("script compilé");
    let params = ExecutionParams {
        envelope_from,
        ..params()
    };
    let (outcome, requests) = run_with(&script, raw, RunLimits::default(), params, |_| {
        Input::Bool(false)
    });
    assert!(outcome.error.is_none());
    (outcome.actions, requests)
}

#[test]
fn rfc5230_vacation_answers_once_per_sender() {
    let (actions, requests) = vacation_actions(MESSAGE, "alice@example.org");
    assert!(actions
        .iter()
        .any(|action| matches!(action, Action::Vacation { to, .. } if to == "alice@example.org")));
    assert!(matches!(
        requests.as_slice(),
        [Request::Seen {
            kind: SeenKind::Vacation,
            ..
        }]
    ));
}

#[test]
fn vacation_skips_lists_bulk_and_automatic_messages() {
    for header in [
        "List-Id: <weekly.example.org>",
        "List-Unsubscribe: <mailto:leave@example.org>",
        "Precedence: bulk",
        "Precedence: list",
        "Precedence: junk",
        "Auto-Submitted: auto-replied",
    ] {
        let raw = MESSAGE.replacen("X-Spam: no", header, 1);
        let (actions, _) = vacation_actions(&raw, "alice@example.org");
        assert!(
            !actions
                .iter()
                .any(|action| matches!(action, Action::Vacation { .. })),
            "{header}"
        );
    }
    let (actions, _) = vacation_actions(MESSAGE, "");
    assert!(!actions
        .iter()
        .any(|action| matches!(action, Action::Vacation { .. })));
    let (actions, _) = vacation_actions(MESSAGE, "MAILER-DAEMON@example.org");
    assert!(!actions
        .iter()
        .any(|action| matches!(action, Action::Vacation { .. })));
    let raw = MESSAGE.replacen("To: User <user@example.com>", "To: other@example.com", 1);
    let (actions, _) = vacation_actions(&raw, "alice@example.org");
    assert!(!actions
        .iter()
        .any(|action| matches!(action, Action::Vacation { .. })));
}

#[test]
fn rfc5293_editheader_spares_protected_headers() {
    let raw = format!(
        "Received: from a by b\r\nDKIM-Signature: v=1; d=example.org\r\nARC-Seal: i=1\r\n{MESSAGE}"
    );
    let outcome = run(
        r#"require "editheader";
        deleteheader "Received"; deleteheader "dkim-signature"; deleteheader "ARC-Seal";
        addheader "Auto-Submitted" "no"; addheader "Return-Path" "<x@example.net>";"#,
        &raw,
    );
    assert!(outcome.messages.is_empty(), "aucune modification permise");
    assert_eq!(outcome.actions, vec![keep()]);

    let outcome = run(
        r#"require "editheader"; deleteheader "X-Spam"; addheader "X-Seen" "yes";"#,
        &raw,
    );
    assert_eq!(
        outcome.actions,
        vec![Action::Keep {
            flags: Vec::new(),
            message: MessageRef::Produced(0),
        }]
    );
    let produced = String::from_utf8_lossy(&outcome.messages[0]);
    assert!(!produced.contains("X-Spam"));
    assert!(produced.contains("X-Seen: yes"));
    assert!(produced.contains("Received: from a by b"));
}

#[test]
fn arbitrary_bytes_never_stop_the_compiler() {
    const ALPHABET: &[u8] = b"if{}[]();:\"\\ \n#/*anyofrequireheader${1}";
    let compiler = Compiler::new(&Profile::lyxal(), CompileLimits::default());
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for _ in 0..2000 {
        let len = (seed % 200) as usize;
        let mut bytes = Vec::with_capacity(len);
        for _ in 0..len {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            bytes.push(ALPHABET[(seed % ALPHABET.len() as u64) as usize]);
        }
        let _ = compiler.compile(&bytes);
    }
}
