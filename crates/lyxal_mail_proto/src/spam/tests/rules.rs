// SPDX-License-Identifier: AGPL-3.0-only

//! Jeu de règles embarqué : compilation, règles écartées, déclenchement de chaque règle.

use super::corpus::{answers, parse_cases, run_case, test_rules, FILES};
use crate::spam::{
    analysis,
    context::SpamContext,
    resolve::{self, ScoreVariables},
    rules, DkimResult, DkimSignature, DmarcPolicy, DmarcResult, MessageTexts, RuleSet, SpamInput,
    SpfResult, TextLimits,
};
use mail_parser::MessageParser;
use std::collections::BTreeSet;

/// Heure de réception des messages construits (2026-12-21 00:00:00 UTC).
const RECEIVED_AT: i64 = 1_797_811_200;

/// Analyse complète d'un message construit ; `seed` : étiquettes posées avant les règles, pour
/// les règles composées dont une étiquette n'a aucun producteur dans l'analyseur porté.
pub(super) fn analyze(
    rules: &RuleSet,
    raw: &str,
    input: SpamInput<'_>,
    seed: &[&str],
) -> BTreeSet<String> {
    let message = MessageParser::new().parse(raw.as_bytes()).expect("message");
    let texts = MessageTexts::new(&message, TextLimits::default());
    let mut ctx = SpamContext::new(rules, &message, &texts, input);
    analysis::run(&mut ctx);
    for tag in seed {
        ctx.result.add_tag(*tag);
    }
    let answers = answers(rules, &ctx.pending.questions);
    resolve::apply_answers(&mut ctx, &answers);
    rules::analyze_rules(&mut ctx, ScoreVariables::default());
    ctx.result.tags.into_iter().collect()
}

/// Entrée de base des messages construits : port 25, sans TLS ni authentification.
fn base_input<'x>() -> SpamInput<'x> {
    SpamInput {
        remote_ip: [192, 0, 2, 1].into(),
        ehlo_domain: Some("mx.example.org"),
        is_tls: false,
        env_from: "sender@example.org",
        env_rcpt_to: vec!["user@example.net"],
        received_at: RECEIVED_AT,
        ..Default::default()
    }
}

/// Message construit pour une règle que le corpus ne déclenche pas.
struct Scenario {
    rule: &'static str,
    tag: &'static str,
    raw: &'static str,
    input: fn(&mut SpamInput<'static>),
    seed: &'static [&'static str],
}

fn no_change(_: &mut SpamInput<'static>) {}

const SCENARIOS: &[Scenario] = &[
    Scenario {
        rule: "STWT_HAS_PHPMAILER_SIG",
        tag: "HAS_PHPMAILER_SIG",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\
              X-Mailer: PHPMailer 6.9.1\r\n\r\nHello there, a plain body.\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_AUTOGEN_PHP_SPAMMY",
        tag: "AUTOGEN_PHP_SPAMMY",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: You won!\r\n\
              X-PHP-Originating-Script: 1000:mailer.php\r\n\r\nClaim it now.\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_SHORT_BAD_HEADERS",
        tag: "SHORT_PART_BAD_HEADERS",
        raw: "X-Foo: bar\r\n\r\nhi\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_FORGED_RCPT_LIST",
        tag: "FORGED_RECIPIENTS_MAILLIST",
        raw: "From: a@example.org\r\nTo: other@example.com\r\nSubject: list\r\n\
              List-Archive: <https://lists.example.org/a>\r\nList-Owner: <mailto:o@example.org>\r\n\
              List-Help: <mailto:h@example.org>\r\nList-Post: <mailto:p@example.org>\r\n\
              List-Subscribe: <mailto:s@example.org>\r\nPrecedence: list\r\n\r\nBody of the list post.\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_FORGED_SENDER_LIST",
        tag: "FORGED_SENDER_MAILLIST",
        raw: "From: a@example.com\r\nTo: user@example.net\r\nSubject: list\r\n\
              List-Archive: <https://lists.example.org/a>\r\nList-Owner: <mailto:o@example.org>\r\n\
              List-Help: <mailto:h@example.org>\r\nList-Post: <mailto:p@example.org>\r\n\
              List-Subscribe: <mailto:s@example.org>\r\nPrecedence: list\r\n\r\nBody of the list post.\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_DMARC_ALLOW_WITH_FAIL",
        tag: "DMARC_POLICY_ALLOW_WITH_FAILURES",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\r\nHello.\r\n",
        input: |input| {
            input.spf_mail_from = Some(SpfResult::Fail);
            input.dkim = vec![DkimSignature {
                domain: "example.org",
                result: DkimResult::Pass,
            }];
            input.dmarc = Some(DmarcResult::Pass);
            input.dmarc_policy = Some(DmarcPolicy::Reject);
        },
        seed: &[],
    },
    Scenario {
        rule: "STWT_BOUNCE_NO_AUTH",
        tag: "BOUNCE_NO_AUTH",
        raw: "From: Mail Delivery System <mailer-daemon@example.org>\r\nTo: user@example.net\r\n\
              Subject: Undelivered Mail Returned to Sender\r\n\r\nThe message could not be delivered.\r\n",
        input: |input| input.env_from = "",
        seed: &[],
    },
    Scenario {
        rule: "STWT_RCVD_UNAUTH_PBL",
        tag: "RCVD_UNAUTH_PBL",
        raw: "Received: from client (unknown [20.11.0.10]) by mx.example.org with ESMTP;\r\n \
              Mon, 21 Dec 2026 00:00:00 +0000\r\n\
              From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\r\nHello.\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_RCVD_DKIM_ARC_DNSWL_MED",
        tag: "RCVD_DKIM_ARC_DNSWL_MED",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\r\nHello.\r\n",
        input: |input| {
            input.remote_ip = [20, 11, 0, 2].into();
            input.dkim = vec![DkimSignature {
                domain: "example.org",
                result: DkimResult::Pass,
            }];
        },
        seed: &[],
    },
    Scenario {
        rule: "STWT_RCVD_DKIM_ARC_DNSWL_HI",
        tag: "RCVD_DKIM_ARC_DNSWL_HI",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\r\nHello.\r\n",
        input: |input| {
            input.remote_ip = [20, 11, 0, 3].into();
            input.dkim = vec![DkimSignature {
                domain: "example.org",
                result: DkimResult::Pass,
            }];
        },
        seed: &[],
    },
    Scenario {
        rule: "STWT_HACKED_WP_PHISHING",
        tag: "HACKED_WP_PHISHING",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: account\r\n\
              X-Mailer: PHPMailer 6.9.1\r\nContent-Type: text/html\r\n\r\n\
              <html><body><p>Please log in to your account to keep it active today.</p>\
              <a href=\"http://evil.example.com/wp-login.php\">https://www.bank.com/login</a>\
              </body></html>\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_PHISH_EMOTION",
        tag: "PHISH_EMOTION",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: Act now!\r\n\
              Content-Type: text/html\r\n\r\n\
              <html><body><p>Please log in to your account to keep it active today.</p>\
              <a href=\"http://evil.example.com/login\">https://www.bank.com/login</a>\
              </body></html>\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_FREEMAIL_AFF",
        tag: "FREEMAIL_AFF",
        raw: "From: Dr. John Smith <john@gmail.com>\r\nTo: Undisclosed recipients:;\r\n\
              Subject: business\r\n\r\nI have a business proposal for you.\r\n",
        input: |input| input.env_from = "john@gmail.com",
        seed: &[],
    },
    Scenario {
        rule: "STWT_REDIRECTOR_URL_ONLY",
        tag: "REDIRECTOR_URL_ONLY",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: link\r\n\r\n\
              https://bit.ly/abcdef\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_THREAD_HIJACKING",
        tag: "THREAD_HIJACKING_FROM_INJECTOR",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: Re: invoice\r\n\r\n\
              See the invoice.\r\n",
        input: |input| input.authenticated_as = Some("a@example.org"),
        seed: &[],
    },
    Scenario {
        rule: "STWT_FREEMAIL_RTO_NEQ_DOM",
        tag: "FREEMAIL_REPLY_TO_NEQ_FROM_DOM",
        raw: "From: a@example.org\r\nReply-To: b@gmail.com\r\nTo: user@example.net\r\n\
              Subject: hello\r\n\r\nHello.\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_SUSPICIOUS_MDN",
        tag: "SUSPICIOUS_MDN",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\
              Disposition-Notification-To: b@guerrillamail.com\r\n\r\nHello.\r\n",
        input: no_change,
        seed: &[],
    },
    Scenario {
        rule: "STWT_SUSPICIOUS_AUTH_ORIGIN",
        tag: "SUSPICIOUS_AUTH_ORIGIN",
        raw: "Received: from client (unknown [20.11.0.2]) by mx.example.org with ESMTPSA;\r\n \
              Mon, 21 Dec 2026 00:00:00 +0000\r\n\
              From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\r\nHello.\r\n",
        input: |input| input.authenticated_as = Some("a@example.org"),
        seed: &[],
    },
    Scenario {
        rule: "STWT_SABUSE_FROM_INJECTOR",
        tag: "ABUSE_FROM_INJECTOR",
        raw: "Received: from client (unknown [20.11.0.2]) by mx.example.org with ESMTPSA;\r\n \
              Mon, 21 Dec 2026 00:00:00 +0000\r\n\
              From: a@example.org\r\nTo: user@example.net\r\nSubject: Re: hello\r\n\r\nHello.\r\n",
        input: |input| input.authenticated_as = Some("a@example.org"),
        seed: &[],
    },
    Scenario {
        rule: "STWT_MIME_BAD_EXT_WITH_BAD_UNICODE",
        tag: "MIME_BAD_EXT_WITH_BAD_UNICODE",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: file\r\nMIME-Version: 1.0\r\n\
              Content-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\n\
              Content-Type: text/plain\r\n\r\nSee the attached file.\r\n--b\r\n\
              Content-Type: application/octet-stream\r\n\
              Content-Disposition: attachment; filename*=UTF-8''invoice%E2%80%AEgpj.js\r\n\r\n\
              AAAA\r\n--b--\r\n",
        input: no_change,
        seed: &[],
    },
    // `HAS_QR_CODE` n'a aucun producteur dans l'analyseur du commit 3adead9 (étiquette du jeu
    // v3.0.8 sans analyse correspondante) : posée à la main pour éprouver la règle.
    Scenario {
        rule: "STWT_QR_CODE_SHORT_BODY",
        tag: "QR_CODE_SHORT_BODY",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: scan\r\n\r\nhi\r\n",
        input: no_change,
        seed: &["HAS_QR_CODE"],
    },
    Scenario {
        rule: "STWT_QR_CODE_LURE",
        tag: "QR_CODE_LURE",
        raw: "From: a@example.org\r\nTo: user@example.net\r\nSubject: payroll update\r\n\r\n\
              Please scan the code to confirm.\r\n",
        input: no_change,
        seed: &["HAS_QR_CODE"],
    },
];

/// Étiquettes calculées (règles sans étiquette littérale).
const COMPUTED: &[(&str, &str)] = &[("STWT_FREE_OR_DISP", "DISPOSABLE_TO")];

#[test]
fn embedded_rule_set() {
    let rules = RuleSet::embedded().expect("jeu embarqué");
    assert_eq!(rules.rule_count(), 63);
    assert_eq!(rules.dnsbl_ids().count(), 16);
    let mut discarded: Vec<&str> = rules.discarded().iter().map(|d| d.id.as_str()).collect();
    discarded.sort_unstable();
    assert_eq!(
        discarded,
        [
            "STWT_BLOCKED_DOMAIN",
            "STWT_MSBL_EBL_EMAIL",
            "STWT_PHISHED_OPEN",
            "STWT_PHISHED_TANK",
            "STWT_SURBL_HASHBL_DOMAIN",
        ]
    );
    assert!(rules.discarded().iter().all(|d| !d.reason.is_empty()));
    // Listes DNS désactivées par défaut (J4).
    assert!(rules.dnsbl.iter().all(|list| !list.enabled));
    let tags = analyze(
        &rules,
        "From: a@example.org\r\nTo: b@example.net\r\nSubject: x\r\n\r\nhttps://bank.com/\r\n",
        base_input(),
        &[],
    );
    assert!(!tags.is_empty());
}

#[test]
fn every_rule_fires() {
    let rules = test_rules();
    let mut seen = BTreeSet::new();
    for (file, contents) in FILES {
        for case in parse_cases(file, contents) {
            seen.extend(run_case(&rules, &case));
        }
    }
    let mut missing = Vec::new();
    for scenario in SCENARIOS {
        let mut input = base_input();
        (scenario.input)(&mut input);
        let tags = analyze(&rules, scenario.raw, input, scenario.seed);
        if !tags.contains(scenario.tag) {
            missing.push(format!(
                "{} : {} absente de {tags:?}",
                scenario.rule, scenario.tag
            ));
        }
        seen.extend(tags);
    }
    for rule in rules.rules.all() {
        let fired = match COMPUTED.iter().find(|(id, _)| *id == rule.id) {
            Some((_, tag)) => seen.contains(*tag),
            None => rule.condition.constant_tags().any(|tag| seen.contains(tag)),
        };
        if !fired {
            missing.push(format!("{} jamais déclenchée", rule.id));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// Dimensions d'image démesurées : bornées, sans débordement, image liée vue comme grande.
#[test]
fn huge_image_dimensions_are_bounded() {
    let rules = test_rules();
    let raw = "From: a@example.org\r\nTo: user@example.net\r\nSubject: image\r\n\
               Content-Type: text/html\r\n\r\n<html><body><a href=\"https://example.org/\">\
               <img width=\"18446744073709551615\" height=\"1\"></a>\
               <img width=\"18446744073709551615%\" height=\"18446744073709551615%\">\
               </body></html>\r\n";
    let tags = analyze(&rules, raw, base_input(), &[]);
    assert!(tags.contains("HAS_LINK_TO_LARGE_IMG"), "{tags:?}");
}

/// Expéditeur d'enveloppe du même domaine que l'auteur, EHLO d'un hébergeur : pas de
/// `FORGED_SENDER` ; EHLO du domaine de l'auteur et enveloppe étrangère : `FORGED_SENDER`.
#[test]
fn sender_domain_compared_with_envelope() {
    let rules = test_rules();
    let raw = "From: alice@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\r\nHello.\r\n";
    let mut input = base_input();
    input.env_from = "bounce@example.org";
    input.ehlo_domain = Some("mx.provider.net");
    let tags = analyze(&rules, raw, input, &[]);
    assert!(tags.contains("FROMTLD_EQ_ENV_FROMTLD"), "{tags:?}");
    assert!(!tags.contains("FORGED_SENDER"), "{tags:?}");

    let mut input = base_input();
    input.env_from = "bounce@other.example";
    input.ehlo_domain = Some("mx.example.org");
    let tags = analyze(&rules, raw, input, &[]);
    assert!(tags.contains("FORGED_SENDER"), "{tags:?}");
}

/// L'attente du DNS entre les deux temps n'entame pas l'échéance de l'analyse.
#[test]
fn dns_wait_excluded_from_deadline() {
    use crate::spam::Analysis;
    use std::time::{Duration, Instant};

    let rules = test_rules();
    let raw = "From: a@example.org\r\nTo: user@example.net\r\nSubject: hello\r\n\r\nHello.\r\n";
    let message = MessageParser::new().parse(raw.as_bytes()).expect("message");
    let texts = MessageTexts::new(&message, TextLimits::default());
    let mut input = base_input();
    input.deadline = Some(Instant::now() + Duration::from_secs(2));
    let analysis = Analysis::new(&rules, &message, &texts, input);
    std::thread::sleep(Duration::from_millis(2_100));
    let tags = analysis.finish(&[]);
    assert!(!tags.timed_out());
}
