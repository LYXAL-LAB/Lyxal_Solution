// SPDX-License-Identifier: AGPL-3.0-only

// Banc du corpus d'essai anti-spam de Stalwart 0.15.5 (`tests/resources/smtp/antispam/*.test`,
// commit 9aecfc1, AGPL-3.0-only), transposé pour Lyxal OS (sous-lot 11a) d'après
// `tests/src/smtp/inbound/antispam.rs` du même commit : mêmes paramètres, mêmes analyses par
// fichier, mêmes réponses DNS simulées. Les écarts avec l'analyseur porté (commit 3adead9, jeu de
// règles v3.0.8, parties non portées) sont écrits un par un dans `DEVIATIONS` ; un écart nouveau
// ou disparu fait échouer l'essai.

use crate::spam::{
    analysis::{
        date, dmarc, domain, ehlo, from, headers, html, ip, messageid, mime, received, recipient,
        replyto, subject, url,
    },
    context::SpamContext,
    resolve::{self, ScoreVariables},
    rules, Answer, DkimResult, DkimSignature, DmarcPolicy, DmarcResult, IprevResult, MessageTexts,
    Question, RecordKind, RuleSet, SpamInput, SpfResult, TagScore, TextLimits,
};
use mail_parser::MessageParser;
use std::{collections::BTreeSet, net::Ipv4Addr};

/// Fichiers du corpus transposés (le classifieur, Pyzor et le LLM ne sont pas portés au 11a).
pub(super) const FILES: &[(&str, &str)] = &[
    (
        "combined",
        include_str!("../../../tests/corpus/stalwart-antispam/combined.test"),
    ),
    (
        "ip",
        include_str!("../../../tests/corpus/stalwart-antispam/ip.test"),
    ),
    (
        "helo",
        include_str!("../../../tests/corpus/stalwart-antispam/helo.test"),
    ),
    (
        "received",
        include_str!("../../../tests/corpus/stalwart-antispam/received.test"),
    ),
    (
        "messageid",
        include_str!("../../../tests/corpus/stalwart-antispam/messageid.test"),
    ),
    (
        "date",
        include_str!("../../../tests/corpus/stalwart-antispam/date.test"),
    ),
    (
        "from",
        include_str!("../../../tests/corpus/stalwart-antispam/from.test"),
    ),
    (
        "subject",
        include_str!("../../../tests/corpus/stalwart-antispam/subject.test"),
    ),
    (
        "replyto",
        include_str!("../../../tests/corpus/stalwart-antispam/replyto.test"),
    ),
    (
        "recipient",
        include_str!("../../../tests/corpus/stalwart-antispam/recipient.test"),
    ),
    (
        "headers",
        include_str!("../../../tests/corpus/stalwart-antispam/headers.test"),
    ),
    (
        "url",
        include_str!("../../../tests/corpus/stalwart-antispam/url.test"),
    ),
    (
        "html",
        include_str!("../../../tests/corpus/stalwart-antispam/html.test"),
    ),
    (
        "mime",
        include_str!("../../../tests/corpus/stalwart-antispam/mime.test"),
    ),
    (
        "bounce",
        include_str!("../../../tests/corpus/stalwart-antispam/bounce.test"),
    ),
    (
        "dmarc",
        include_str!("../../../tests/corpus/stalwart-antispam/dmarc.test"),
    ),
    (
        "rbl",
        include_str!("../../../tests/corpus/stalwart-antispam/rbl.test"),
    ),
    (
        "spamtrap",
        include_str!("../../../tests/corpus/stalwart-antispam/spamtrap.test"),
    ),
];

/// Heure de réception des essais (2026-12-21 00:00:00 UTC) : `date.test` attend une date
/// passée (2003) et une date future (2999).
const RECEIVED_AT: i64 = 1_797_811_200;

/// Un cas du corpus.
#[derive(Debug, Default)]
pub(super) struct Case {
    pub(super) file: &'static str,
    pub(super) index: usize,
    remote_ip: Option<&'static str>,
    helo: &'static str,
    authenticated_as: Option<&'static str>,
    spf: Option<SpfResult>,
    iprev: Option<IprevResult>,
    iprev_ptr: Option<&'static str>,
    dkim: Option<DkimResult>,
    dkim_domains: Vec<&'static str>,
    arc: Option<DkimResult>,
    env_from: String,
    env_to: Vec<String>,
    dmarc: Option<DmarcResult>,
    dmarc_policy: Option<DmarcPolicy>,
    pub(super) expected: BTreeSet<String>,
    pub(super) expect_header: String,
    smtputf8: bool,
    eightbit: bool,
    is_tls: bool,
    pub(super) message: String,
}

fn spf(value: &str) -> SpfResult {
    match value {
        "pass" => SpfResult::Pass,
        "fail" => SpfResult::Fail,
        "softfail" => SpfResult::SoftFail,
        "neutral" => SpfResult::Neutral,
        "temperror" => SpfResult::TempError,
        "permerror" => SpfResult::PermError,
        "none" => SpfResult::None,
        other => panic!("résultat SPF inconnu {other:?}"),
    }
}

fn dkim(value: &str) -> DkimResult {
    match value {
        "pass" => DkimResult::Pass,
        "fail" => DkimResult::Fail,
        "permerror" => DkimResult::PermError,
        "temperror" => DkimResult::TempError,
        "neutral" => DkimResult::Neutral,
        "none" => DkimResult::None,
        other => panic!("résultat DKIM inconnu {other:?}"),
    }
}

fn iprev(value: &str) -> IprevResult {
    match value {
        "pass" => IprevResult::Pass,
        "fail" => IprevResult::Fail,
        "temperror" => IprevResult::TempError,
        "permerror" => IprevResult::PermError,
        "none" => IprevResult::None,
        other => panic!("résultat iprev inconnu {other:?}"),
    }
}

fn dmarc_result(value: &str) -> DmarcResult {
    match value {
        "pass" => DmarcResult::Pass,
        "fail" => DmarcResult::Fail,
        "temperror" => DmarcResult::TempError,
        "permerror" => DmarcResult::PermError,
        "none" => DmarcResult::None,
        other => panic!("résultat DMARC inconnu {other:?}"),
    }
}

fn dmarc_policy(value: &str) -> DmarcPolicy {
    match value {
        "none" => DmarcPolicy::None,
        "quarantine" => DmarcPolicy::Quarantine,
        "reject" => DmarcPolicy::Reject,
        other => panic!("politique DMARC inconnue {other:?}"),
    }
}

/// Découpe un fichier en cas, comme le banc de Stalwart.
pub(super) fn parse_cases(file: &'static str, contents: &'static str) -> Vec<Case> {
    let mut cases = Vec::new();
    let mut lines = contents.lines();
    let mut has_more = true;
    while has_more {
        let mut case = Case {
            file,
            index: cases.len(),
            ..Default::default()
        };
        let mut in_params = true;
        has_more = false;
        for line in lines.by_ref() {
            if in_params {
                if line.is_empty() {
                    in_params = false;
                    continue;
                }
                let (param, value) = line.split_once(' ').unwrap_or((line, ""));
                let value = value.trim();
                match param {
                    "remote_ip" => case.remote_ip = Some(value),
                    "helo_domain" => case.helo = value,
                    "authenticated_as" => case.authenticated_as = Some(value),
                    "spf.result" | "spf_ehlo.result" => case.spf = Some(spf(value)),
                    "iprev.result" => case.iprev = Some(iprev(value)),
                    "iprev.ptr" => {
                        case.iprev.get_or_insert(IprevResult::None);
                        case.iprev_ptr = Some(value);
                    }
                    "dkim.result" => case.dkim = Some(dkim(value)),
                    "dkim.domains" => case.dkim_domains = value.split_ascii_whitespace().collect(),
                    "arc.result" => case.arc = Some(dkim(value)),
                    "envelope_from" => case.env_from = value.to_lowercase(),
                    "envelope_to" => case.env_to.push(value.to_lowercase()),
                    "dmarc.result" => case.dmarc = Some(dmarc_result(value)),
                    "dmarc.policy" => case.dmarc_policy = Some(dmarc_policy(value)),
                    "expect" => case
                        .expected
                        .extend(value.split_ascii_whitespace().map(str::to_uppercase)),
                    "expect_header" => {
                        if !value.is_empty() {
                            if !case.expect_header.is_empty() {
                                case.expect_header.push(' ');
                            }
                            case.expect_header.push_str(value);
                        }
                    }
                    "param.smtputf8" => case.smtputf8 = true,
                    "param.8bitmime" => case.eightbit = true,
                    "tls.version" => case.is_tls = true,
                    other => panic!("{file} : paramètre inconnu {other:?}"),
                }
            } else if line.trim().eq_ignore_ascii_case("<!-- NEXT TEST -->") {
                has_more = true;
                break;
            } else {
                case.message.push_str(line);
                case.message.push_str("\r\n");
            }
        }
        assert!(
            !case.message.is_empty(),
            "{file} : cas {} sans message",
            case.index
        );
        cases.push(case);
    }
    cases
}

/// Jeu de règles des essais : listes du banc de Stalwart, listes DNS du jeu d'origine.
pub(super) fn test_rules() -> RuleSet {
    let mut rules = RuleSet::embedded().expect("jeu de règles embarqué");
    rules.enable_upstream_dnsbl();
    assert!(rules.replace_list("trusted-domains", ["stalw.art"]));
    assert!(rules.replace_list(
        "url-redirectors",
        [
            "bit.ly",
            "redirect.io",
            "redirect.me",
            "redirect.org",
            "redirect.com",
            "redirect.net",
            "t.ly",
            "tinyurl.com",
        ],
    ));
    // Liste des messageries gratuites du banc (`STWT_FREE_DOMAINS`, liste du jour chez
    // Stalwart, aucune liste embarquée chez Lyxal) : domaines employés par le corpus.
    assert!(rules.replace_list(
        "stwt_free_domains",
        ["gmail.com", "outlook.com", "yahoomail.com"]
    ));
    rules
        .replace_file_extensions(
            "html = text/html, BAD\npdf = application/pdf, NZ\n\
             txt = text/plain, message/disposition-notification, text/rfc822-headers\n\
             zip = AR\njs = BAD, NZ\nhta = BAD, NZ\n",
        )
        .expect("extensions des essais");
    rules
}

/// Adresses simulées du banc de Stalwart (`ipv4_add` et `dnsbl_add`).
const MOCK_A: &[(&str, [u8; 4])] = &[
    ("bank.com", [127, 0, 0, 1]),
    ("apple.com", [127, 0, 0, 1]),
    ("youtube.com", [127, 0, 0, 1]),
    ("twitter.com", [127, 0, 0, 3]),
    ("dkimtrusted.org.dwl.dnswl.org", [127, 0, 0, 3]),
    ("sh-malware.com.dbl.spamhaus.org", [127, 0, 1, 5]),
    ("surbl-abuse.com.multi.surbl.org", [127, 0, 0, 64]),
    ("uribl-grey.com.multi.uribl.com", [127, 0, 0, 4]),
    ("sem-uribl.com.uribl.spameatingmonkey.net", [127, 0, 0, 2]),
    (
        "sem-fresh15.com.fresh15.spameatingmonkey.net",
        [127, 0, 0, 2],
    ),
];

/// `MX` simulés du banc de Stalwart.
const MOCK_MX: &[&str] = &[
    "domain.org",
    "domain.co.uk",
    "gmail.com",
    "custom.disposable.org",
];

/// Réponses simulées aux questions, y compris l'astuce des zones `.11.20.` du mode d'essai de
/// Stalwart (`modules/dnsbl.rs` : code `127.0.<2e>.<1re>` de l'adresse inversée ; aucune réponse
/// si une branche de la liste compare un octet seul et que la dernière partie n'est pas 2).
pub(super) fn answers(rules: &RuleSet, questions: &[Question]) -> Vec<Answer> {
    questions
        .iter()
        .map(|question| match question {
            Question::Exists { name, kind } => Answer::Exists(match kind {
                RecordKind::Address => MOCK_A.iter().any(|(n, _)| n == name),
                RecordKind::Mx => MOCK_MX.contains(&name.as_str()),
            }),
            Question::Dnsbl { list, name } => {
                if name.contains(".11.20.") {
                    let parts = name.split('.').collect::<Vec<_>>();
                    let short = rules
                        .dnsbl
                        .iter()
                        .find(|l| &l.id == list)
                        .is_some_and(|l| l.tag.if_then.iter().any(|(e, _)| e.items.len() == 3));
                    if short && parts[0] != "2" {
                        Answer::Addresses(vec![])
                    } else {
                        Answer::Addresses(vec![Ipv4Addr::new(
                            127,
                            0,
                            parts[1].parse().expect("octet"),
                            parts[0].parse().expect("octet"),
                        )])
                    }
                } else {
                    Answer::Addresses(
                        MOCK_A
                            .iter()
                            .filter(|(n, _)| n == name)
                            .map(|(_, ip)| Ipv4Addr::from(*ip))
                            .collect(),
                    )
                }
            }
        })
        .collect()
}

/// Analyse un cas avec les analyses de son fichier ; rend les étiquettes posées.
pub(super) fn run_case(rules: &RuleSet, case: &Case) -> BTreeSet<String> {
    let message = MessageParser::new()
        .parse(case.message.as_bytes())
        .expect("message du corpus");
    let texts = MessageTexts::new(&message, TextLimits::default());
    let dkim = case.dkim.map_or_else(Vec::new, |result| {
        let domains = if case.dkim_domains.is_empty() {
            vec!["unknown.org"]
        } else {
            case.dkim_domains.clone()
        };
        domains
            .into_iter()
            .map(|domain| DkimSignature { domain, result })
            .collect()
    });
    let input = SpamInput {
        remote_ip: case
            .remote_ip
            .map_or([127, 0, 0, 1].into(), |ip| ip.parse().expect("adresse")),
        ehlo_domain: Some(case.helo),
        authenticated_as: case.authenticated_as,
        // Banc de Stalwart : `tls.version` n'est appliqué qu'aux analyses isolées ; `combined`
        // garde la session de test, sans TLS.
        is_tls: case.is_tls && case.file != "combined",
        env_from: &case.env_from,
        env_from_smtputf8: case.smtputf8,
        env_from_8bit: case.eightbit,
        env_rcpt_to: case.env_to.iter().map(String::as_str).collect(),
        spf_mail_from: case.spf,
        spf_ehlo: None,
        dkim,
        arc: case.arc,
        dmarc: case.dmarc,
        dmarc_policy: case.dmarc_policy,
        iprev: case.iprev,
        iprev_ptr: case.iprev_ptr,
        received_at: RECEIVED_AT,
        local_domains: Vec::new(),
        // Liste `spam-traps` du banc de Stalwart : `spamtrap@*`.
        spam_trap: case.env_to.iter().any(|rcpt| rcpt.starts_with("spamtrap@")),
        local_route: false,
        deadline: None,
    };

    if case.file == "combined" {
        let analysis = crate::spam::Analysis::new(rules, &message, &texts, input);
        let answers = answers(rules, analysis.questions());
        let tags = analysis.finish(&answers);
        // `X-Spam-Result` omet les étiquettes `X_*` sans point.
        return tags
            .iter()
            .filter(|tag| {
                !tag.starts_with("X_")
                    || rules
                        .scores()
                        .get(tag)
                        .is_some_and(|s| s != TagScore::Score(0.0))
            })
            .map(str::to_string)
            .collect();
    }

    let mut ctx = SpamContext::new(rules, &message, &texts, input);
    let retain_hdr = |ctx: &mut SpamContext<'_>, keep: bool| {
        ctx.result
            .tags
            .retain(|tag| tag.starts_with("X_HDR_") == keep);
    };
    let mut with_rules = true;
    match case.file {
        "html" => html::analyze_html(&mut ctx),
        "subject" => {
            headers::analyze_headers(&mut ctx);
            retain_hdr(&mut ctx, true);
            subject::analyze_subject(&mut ctx);
        }
        "received" => {
            headers::analyze_headers(&mut ctx);
            retain_hdr(&mut ctx, true);
            received::analyze_received(&mut ctx);
        }
        "messageid" => {
            messageid::analyze_message_id(&mut ctx);
            with_rules = false;
        }
        "date" => {
            date::analyze_date(&mut ctx);
            with_rules = false;
        }
        "from" => {
            from::analyze_from(&mut ctx);
            domain::analyze_domain(&mut ctx);
        }
        "replyto" => {
            replyto::analyze_reply_to(&mut ctx);
            domain::analyze_domain(&mut ctx);
        }
        "recipient" => {
            headers::analyze_headers(&mut ctx);
            retain_hdr(&mut ctx, true);
            recipient::analyze_recipient(&mut ctx);
            domain::analyze_domain(&mut ctx);
            subject::analyze_subject(&mut ctx);
            url::analyze_url(&mut ctx);
        }
        "mime" => {
            mime::analyze_mime(&mut ctx);
            with_rules = false;
        }
        "headers" => headers::analyze_headers(&mut ctx),
        "url" => url::analyze_url(&mut ctx),
        "dmarc" => {
            dmarc::analyze_dmarc(&mut ctx);
            headers::analyze_headers(&mut ctx);
        }
        "ip" => {
            ip::analyze_ip(&mut ctx);
            with_rules = false;
        }
        "helo" => {
            ehlo::analyze_ehlo(&mut ctx);
            with_rules = false;
        }
        "bounce" => {
            mime::analyze_mime(&mut ctx);
            headers::analyze_headers(&mut ctx);
        }
        "rbl" => {
            url::analyze_url(&mut ctx);
            ip::analyze_ip(&mut ctx);
            domain::analyze_domain(&mut ctx);
            with_rules = false;
        }
        "spamtrap" => {
            crate::spam::analysis::analyze_spam_trap(&mut ctx);
            with_rules = false;
        }
        other => panic!("fichier inconnu {other:?}"),
    }
    let answers = answers(rules, &ctx.pending.questions);
    resolve::apply_answers(&mut ctx, &answers);
    if with_rules {
        rules::analyze_rules(&mut ctx, ScoreVariables::default());
    }
    if matches!(
        case.file,
        "subject" | "received" | "recipient" | "headers" | "dmarc" | "bounce"
    ) {
        retain_hdr(&mut ctx, false);
    }
    ctx.result.tags.into_iter().collect()
}

/// Étiquettes attendues d'un cas `combined` (lues dans `X-Spam-Result`).
pub(super) fn header_tags(header: &str) -> BTreeSet<String> {
    let list = header
        .strip_prefix("X-Spam-Result: ")
        .and_then(|rest| rest.split(" X-Spam-Score: ").next())
        .unwrap_or_default();
    list.split(", ")
        .filter_map(|entry| entry.split_once(" (").map(|(tag, _)| tag.to_string()))
        .collect()
}

/// Compare l'en-tête attendu d'un cas `combined` (liste triée et points, puis score total) à
/// celui que donneraient nos étiquettes, les étiquettes manquantes retirées de l'attendu.
fn combined_header(
    rules: &RuleSet,
    case: &Case,
    actual: &BTreeSet<String>,
    missing: &[&str],
) -> Option<String> {
    let score = rules.scores().score(actual.iter().map(String::as_str));
    let (list, total) = case.expect_header.split_once(" X-Spam-Score: ")?;
    let expected_list = list
        .trim_start_matches("X-Spam-Result: ")
        .split(", ")
        .filter(|entry| {
            !missing
                .iter()
                .any(|tag| entry.split_once(" (").is_some_and(|(t, _)| t == *tag))
        })
        .collect::<Vec<_>>()
        .join(", ");
    let missing_points: f32 = missing
        .iter()
        .map(|tag| match rules.scores().get(tag) {
            Some(TagScore::Score(points)) => points,
            _ => 0.0,
        })
        .sum();
    let expected_total: f32 = total
        .rsplit_once("score=")
        .and_then(|(_, points)| points.parse().ok())
        .unwrap_or(f32::NAN);
    if score.result_list() != expected_list
        || (score.total + missing_points - expected_total).abs() > 0.005
    {
        Some(format!(
            "combined#{} : en-tête {:?} score {:.2}, attendu {expected_list:?} score {expected_total:.2} (manquantes {missing_points:.2})",
            case.index,
            score.result_list(),
            score.total
        ))
    } else {
        None
    }
}

/// Écart d'un cas : étiquettes attendues absentes, étiquettes posées inattendues, raison.
pub(super) struct Deviation {
    pub(super) file: &'static str,
    pub(super) index: usize,
    pub(super) missing: &'static [&'static str],
    pub(super) unexpected: &'static [&'static str],
    pub(super) reason: &'static str,
}

/// Écarts connus, classés (plan §11.2) ; chaque écart est expliqué.
pub(super) const DEVIATIONS: &[Deviation] = &[
    Deviation {
        file: "combined",
        index: 0,
        missing: &["PYZOR"],
        unexpected: &[],
        reason: "Pyzor non porté (réseau ; plan §3.2)",
    },
    Deviation {
        file: "received",
        index: 3,
        missing: &[],
        unexpected: &["DISPOSABLE_TO"],
        reason: "liste des domaines jetables figée (gh-pages 2a4b519) : `domain.com` y figure, le banc de Stalwart lisait la liste du jour (J28)",
    },
    Deviation {
        file: "received",
        index: 4,
        missing: &[],
        unexpected: &["DISPOSABLE_TO"],
        reason: "liste des domaines jetables figée (gh-pages 2a4b519) : `domain.com` y figure, le banc de Stalwart lisait la liste du jour (J28)",
    },
    Deviation {
        file: "received",
        index: 5,
        missing: &[],
        unexpected: &["DISPOSABLE_TO"],
        reason: "liste des domaines jetables figée (gh-pages 2a4b519) : `domain.com` y figure, le banc de Stalwart lisait la liste du jour (J28)",
    },
    Deviation {
        file: "from",
        index: 23,
        missing: &["DISPOSABLE_ENV_FROM"],
        unexpected: &[],
        reason: "`custom.disposable.org`, domaine fictif du banc, absent de la liste figée des domaines jetables (J28)",
    },
    Deviation {
        file: "from",
        index: 24,
        missing: &["DISPOSABLE_FROM"],
        unexpected: &[],
        reason: "`custom.disposable.org`, domaine fictif du banc, absent de la liste figée des domaines jetables (J28)",
    },
    Deviation {
        file: "replyto",
        index: 12,
        missing: &["DISPOSABLE_FROM", "DISPOSABLE_REPLY_TO"],
        unexpected: &[],
        reason: "`custom.disposable.org`, domaine fictif du banc, absent de la liste figée des domaines jetables (J28)",
    },
    Deviation {
        file: "recipient",
        index: 7,
        missing: &[],
        unexpected: &["DISPOSABLE_TO"],
        reason: "liste des domaines jetables figée (gh-pages 2a4b519) : `domain.com` y figure, le banc de Stalwart lisait la liste du jour (J28)",
    },
    Deviation {
        file: "recipient",
        index: 16,
        missing: &[],
        unexpected: &["DISPOSABLE_CC", "DISPOSABLE_TO"],
        reason: "liste des domaines jetables figée (gh-pages 2a4b519) : `domain.com` y figure, le banc de Stalwart lisait la liste du jour (J28)",
    },
    Deviation {
        file: "recipient",
        index: 17,
        missing: &[],
        unexpected: &["DISPOSABLE_CC", "DISPOSABLE_TO"],
        reason: "liste des domaines jetables figée (gh-pages 2a4b519) : `domain.com` y figure, le banc de Stalwart lisait la liste du jour (J28)",
    },
    Deviation {
        file: "recipient",
        index: 18,
        missing: &[],
        unexpected: &["DISPOSABLE_CC", "DISPOSABLE_TO"],
        reason: "liste des domaines jetables figée (gh-pages 2a4b519) : `domain.com` y figure, le banc de Stalwart lisait la liste du jour (J28)",
    },
    Deviation {
        file: "url",
        index: 6,
        missing: &["URL_REDIRECTOR_NESTED"],
        unexpected: &[],
        reason: "redirections non suivies : aucune requête HTTP depuis le crate (J3)",
    },
    Deviation {
        file: "url",
        index: 7,
        missing: &["HOMOGRAPH_URL"],
        unexpected: &[],
        reason: "le nom à homoglyphes n'est atteint qu'en suivant la redirection (J3)",
    },
    Deviation {
        file: "url",
        index: 13,
        missing: &["PHISHED_OPENPHISH", "PHISHED_PHISHTANK"],
        unexpected: &[],
        reason: "règles STWT_PHISHED_OPEN et STWT_PHISHED_TANK écartées : listes HTTP téléchargées (J28)",
    },
    Deviation {
        file: "rbl",
        index: 5,
        missing: &["MSBL_EBL", "MSBL_EBL_GREY"],
        unexpected: &[],
        reason: "liste STWT_MSBL_EBL_EMAIL écartée : zone calculée par `hash()` (J25, J28)",
    },
    Deviation {
        file: "rbl",
        index: 6,
        missing: &["SURBL_HASHBL_ABUSE", "SURBL_HASHBL_MALWARE", "SURBL_HASHBL_PHISH"],
        unexpected: &[],
        reason: "liste STWT_SURBL_HASHBL_DOMAIN écartée : zone calculée par `hash()` (J25, J28)",
    },
];

#[test]
fn stalwart_corpus() {
    let rules = test_rules();
    let mut report = Vec::new();
    let mut seen = BTreeSet::new();
    let mut total = 0;
    for (file, contents) in FILES {
        for case in parse_cases(file, contents) {
            total += 1;
            let expected = if case.file == "combined" {
                header_tags(&case.expect_header)
            } else {
                case.expected.clone()
            };
            let actual = run_case(&rules, &case);
            let missing: Vec<&str> = expected.difference(&actual).map(String::as_str).collect();
            let unexpected: Vec<&str> = actual.difference(&expected).map(String::as_str).collect();
            if case.file == "combined" {
                if let Some(problem) = combined_header(&rules, &case, &actual, &missing) {
                    report.push(problem);
                }
            }
            let known = DEVIATIONS
                .iter()
                .find(|d| d.file == case.file && d.index == case.index);
            match known {
                Some(d) => {
                    seen.insert((d.file, d.index));
                    let mut want_missing = d.missing.to_vec();
                    want_missing.sort_unstable();
                    let mut want_unexpected = d.unexpected.to_vec();
                    want_unexpected.sort_unstable();
                    if want_missing != missing || want_unexpected != unexpected {
                        report.push(format!(
                            "{}#{} : écart changé ({}) : manquantes {missing:?}, inattendues {unexpected:?}",
                            case.file, case.index, d.reason
                        ));
                    }
                }
                None if !missing.is_empty() || !unexpected.is_empty() => report.push(format!(
                    "{}#{} : manquantes {missing:?}, inattendues {unexpected:?}",
                    case.file, case.index
                )),
                None => {}
            }
        }
    }
    for d in DEVIATIONS {
        if !seen.contains(&(d.file, d.index)) {
            report.push(format!(
                "{}#{} : écart écrit pour un cas absent",
                d.file, d.index
            ));
        }
    }
    assert!(
        report.is_empty(),
        "{} cas, {} écarts non classés :\n{}",
        total,
        report.len(),
        report.join("\n")
    );
}
