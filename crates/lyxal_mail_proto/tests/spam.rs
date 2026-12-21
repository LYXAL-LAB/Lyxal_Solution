// SPDX-License-Identifier: AGPL-3.0-only

//! Anti-spam (sous-lot 11a) par son API publique : analyse en trois temps, questions bornées,
//! listes DNS, route locale, échéance, score et verdict, expressions refusées, messages
//! hostiles sans panique. Le corpus de Stalwart et le déclenchement de chaque règle sont
//! éprouvés dans le crate (`src/spam/tests/`).

use lyxal_mail_proto::spam::{
    expr::{Expression, MAX_EXPRESSION_LEN},
    Analysis, Answer, MessageTexts, Question, RecordKind, RuleSet, SpamInput, TagScore, Tags,
    TextLimits, Thresholds, Verdict, DNSBL_MAX_CHECKS, MAX_QUESTIONS,
};
use mail_parser::MessageParser;
use std::{
    net::Ipv4Addr,
    time::{Duration, Instant},
};

const RECEIVED_AT: i64 = 1_797_811_200;

fn input<'x>() -> SpamInput<'x> {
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

/// Analyse `raw` ; `answer` répond à chaque question.
fn run(
    rules: &RuleSet,
    raw: &[u8],
    input: SpamInput<'_>,
    answer: impl Fn(&Question) -> Answer,
) -> (Vec<Question>, Tags) {
    let message = MessageParser::new().parse(raw).unwrap_or_else(|| {
        MessageParser::new()
            .parse(b"X: y\r\n\r\n".as_slice())
            .unwrap()
    });
    let texts = MessageTexts::new(&message, TextLimits::default());
    let analysis = Analysis::new(rules, &message, &texts, input);
    let questions = analysis.questions().to_vec();
    let answers: Vec<Answer> = questions.iter().map(answer).collect();
    let tags = analysis.finish(&answers);
    (questions, tags)
}

const SIMPLE: &[u8] = b"From: Alice <alice@sender.example>\r\nTo: user@example.net\r\n\
Subject: Lunch\r\nDate: Sun, 20 Dec 2026 10:00:00 +0000\r\nMessage-ID: <1@sender.example>\r\n\r\n\
Shall we meet at noon? See https://www.example.com/menu\r\n";

#[test]
fn three_steps() {
    let rules = RuleSet::embedded().unwrap();
    let (questions, tags) = run(&rules, SIMPLE, input(), |_| Answer::Exists(false));
    for (name, kind) in [
        ("example.org", RecordKind::Address),
        ("example.org", RecordKind::Mx),
        ("mx.example.org", RecordKind::Address),
        ("mx.example.org", RecordKind::Mx),
    ] {
        assert!(
            questions.contains(&Question::Exists {
                name: name.into(),
                kind
            }),
            "{name} {kind:?} absent de {questions:?}"
        );
    }
    assert!(tags.contains("FROMHOST_NORES_A_OR_MX"));
    assert!(tags.contains("HELO_NORES_A_OR_MX"));
    // Sans réponse : aucune étiquette DNS.
    let (_, tags) = run(&rules, SIMPLE, input(), |_| Answer::Unknown);
    assert!(!tags.contains("FROMHOST_NORES_A_OR_MX"));
    assert!(!tags.contains("HELO_NORES_A_OR_MX"));
    // Réponses manquantes : même chose.
    let message = MessageParser::new().parse(SIMPLE).unwrap();
    let texts = MessageTexts::new(&message, TextLimits::default());
    let tags = Analysis::new(&rules, &message, &texts, input()).finish(&[]);
    assert!(!tags.contains("FROMHOST_NORES_A_OR_MX"));
    assert!(!tags.timed_out());
}

#[test]
fn local_route_asks_nothing() {
    let rules = RuleSet::embedded().unwrap();
    let local = SpamInput {
        local_route: true,
        ehlo_domain: Some("localhost"),
        iprev: Some(lyxal_mail_proto::spam::IprevResult::Fail),
        ..input()
    };
    let (questions, tags) = run(&rules, SIMPLE, local, |_| Answer::Exists(false));
    assert!(questions.is_empty());
    for tag in tags.iter() {
        assert!(
            !tag.starts_with("HELO_") && !tag.starts_with("RDNS_"),
            "{tag} sur la route locale"
        );
    }
}

#[test]
fn dnsbl_disabled_by_default_and_refused_codes() {
    let mut rules = RuleSet::embedded().unwrap();
    let (questions, _) = run(&rules, SIMPLE, input(), |_| Answer::Unknown);
    assert!(
        !questions
            .iter()
            .any(|q| matches!(q, Question::Dnsbl { .. })),
        "listes DNS désactivées par défaut (J4)"
    );

    rules.enable_upstream_dnsbl();
    let (questions, tags) = run(&rules, SIMPLE, input(), |q| match q {
        Question::Dnsbl { .. } => Answer::Addresses(vec![Ipv4Addr::new(10, 0, 0, 1)]),
        Question::Exists { .. } => Answer::Exists(true),
    });
    let lists: Vec<&str> = questions
        .iter()
        .filter_map(|q| match q {
            Question::Dnsbl { list, .. } => Some(list.as_str()),
            _ => None,
        })
        .collect();
    assert!(!lists.is_empty());
    // Réponse hors de 127.0.0.0/8 : aucune étiquette, liste signalée.
    for list in &lists {
        assert!(tags.refused_dnsbl().iter().any(|l| l == list), "{list}");
    }
    let (_, refused_tags) = run(&rules, SIMPLE, input(), |q| match q {
        Question::Dnsbl { .. } => Answer::Addresses(vec![]),
        Question::Exists { .. } => Answer::Exists(true),
    });
    assert_eq!(
        tags.iter().collect::<std::collections::BTreeSet<_>>(),
        refused_tags.iter().collect()
    );

    // Une seule liste activée, code 127.0.0.2 de Spamhaus ZEN pour l'adresse du client.
    let mut rules = RuleSet::embedded().unwrap();
    assert!(rules.set_dnsbl_enabled("STWT_RBL_SPAMHAUS_IP", true));
    assert!(!rules.set_dnsbl_enabled("INCONNUE", true));
    let (questions, tags) = run(&rules, SIMPLE, input(), |q| match q {
        Question::Dnsbl { name, .. } if name == "1.2.0.192.zen.spamhaus.org" => {
            Answer::Addresses(vec![Ipv4Addr::new(127, 0, 0, 2)])
        }
        Question::Dnsbl { .. } => Answer::Addresses(vec![]),
        Question::Exists { .. } => Answer::Exists(true),
    });
    assert!(
        questions.contains(&Question::Dnsbl {
            list: "STWT_RBL_SPAMHAUS_IP".into(),
            name: "1.2.0.192.zen.spamhaus.org".into()
        }),
        "{questions:?}"
    );
    assert!(
        tags.contains("RBL_SPAMHAUS_SBL"),
        "{:?}",
        tags.iter().collect::<Vec<_>>()
    );
    assert!(tags.refused_dnsbl().is_empty());
}

#[test]
fn questions_are_bounded() {
    let mut rules = RuleSet::embedded().unwrap();
    rules.enable_upstream_dnsbl();
    let mut raw =
        String::from("From: a@example.org\r\nTo: user@example.net\r\nSubject: links\r\n\r\n");
    for i in 0..3_000 {
        raw.push_str(&format!(
            "https://host{i}.domain{i}.example/ user{i}@mail{i}.example\r\n"
        ));
    }
    let (questions, _) = run(&rules, raw.as_bytes(), input(), |_| Answer::Unknown);
    assert!(questions.len() <= MAX_QUESTIONS, "{}", questions.len());
    assert!(!questions.is_empty());
    // Plafond par sorte d'élément : DNSBL_MAX_CHECKS noms distincts au plus par sorte.
    let dnsbl = questions
        .iter()
        .filter(|q| matches!(q, Question::Dnsbl { .. }))
        .count();
    assert!(dnsbl <= 4 * DNSBL_MAX_CHECKS, "{dnsbl}");

    rules.set_dnsbl_max_checks(1_000);
    let (questions, _) = run(&rules, raw.as_bytes(), input(), |_| Answer::Unknown);
    assert!(questions.len() <= MAX_QUESTIONS);
}

#[test]
fn deadline_stops_the_analysis() {
    let rules = RuleSet::embedded().unwrap();
    let past = SpamInput {
        deadline: Some(Instant::now() - Duration::from_millis(1)),
        ..input()
    };
    let (questions, tags) = run(&rules, SIMPLE, past, |_| Answer::Exists(false));
    assert!(tags.timed_out());
    assert!(questions.is_empty());
    assert!(tags.is_empty(), "{:?}", tags.iter().collect::<Vec<_>>());

    let future = SpamInput {
        deadline: Some(Instant::now() + Duration::from_secs(60)),
        ..input()
    };
    let (_, tags) = run(&rules, SIMPLE, future, |_| Answer::Exists(false));
    assert!(!tags.timed_out());
    assert!(!tags.is_empty());
}

#[test]
fn score_and_verdict() {
    let rules = RuleSet::embedded().unwrap();
    let table = rules.scores();
    assert!(!table.is_empty());
    assert_eq!(table.get("PYZOR"), Some(TagScore::Score(3.5)));

    let mut tags = Tags::default();
    let score = tags.score(table);
    assert_eq!(score.total, 0.0);
    assert_eq!(score.verdict(&Thresholds::default()), Verdict::Ham);
    assert_eq!(score.percent(&Thresholds::default()), 0);

    tags.insert("ABUSE_SURBL");
    tags.insert("X_HDR_FROM");
    let score = tags.score(table);
    assert_eq!(score.total, 5.0);
    assert_eq!(score.result_list(), "ABUSE_SURBL (5.00)");
    assert_eq!(score.verdict(&Thresholds::default()), Verdict::Junk);
    assert_eq!(score.percent(&Thresholds::default()), 50);
    let strict = Thresholds {
        junk: 3.0,
        quarantine: Some(4.0),
        reject: Some(5.0),
    };
    assert_eq!(score.verdict(&strict), Verdict::Reject);
    assert_eq!(score.percent(&strict), 100);
    assert!(tags.remove("ABUSE_SURBL"));
    assert_eq!(tags.score(table).verdict(&strict), Verdict::Ham);

    let mut table = table.clone();
    table.set("X_HDR_FROM", TagScore::Reject);
    let score = tags.score(&table);
    assert_eq!(score.forced, Some(TagScore::Reject));
    assert_eq!(score.verdict(&Thresholds::default()), Verdict::Reject);
}

#[test]
fn expressions_are_closed() {
    assert!(Expression::parse("contains(subject, 'x')").is_ok());
    for refused in [
        "hash(subject, 'sha1')",
        "matches('a.*', subject)",
        "system('ls')",
        "unknown_function(1)",
        "no_such_variable == 1",
        "((1)",
        "'unterminated",
    ] {
        assert!(Expression::parse(refused).is_err(), "{refused}");
    }
    // Expression incomplète acceptée à la lecture (comme Stalwart) : évaluée sans panique.
    let arena = bumpalo::Bump::new();
    for partial in ["1 +", "!", "-", "[1, 2][9]", "count()"] {
        if let Ok(expr) = Expression::parse(partial) {
            let _ = expr.eval(&lyxal_mail_proto::spam::expr::EmptyResolver, &arena);
        }
    }
    let long = "1 + ".repeat(MAX_EXPRESSION_LEN) + "1";
    assert!(Expression::parse(&long).is_err());
    let depth = MAX_EXPRESSION_LEN / 2 - 1;
    let deep = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
    let _ = Expression::parse(&deep);
}

/// Générateur pseudo-aléatoire déterministe des essais (xorshift), sans usage cryptographique.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn hostile_messages_never_panic() {
    let mut rules = RuleSet::embedded().unwrap();
    rules.enable_upstream_dnsbl();
    let mut samples: Vec<Vec<u8>> = Vec::new();

    // 1 Mio de texte, de HTML et de liens.
    let mut big = String::from(
        "From: a@example.org\r\nTo: user@example.net\r\nSubject: big\r\nMIME-Version: 1.0\r\n\
         Content-Type: multipart/alternative; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\n",
    );
    while big.len() < 512 * 1024 {
        big.push_str("word https://a.example/p?q=1 ");
    }
    big.push_str("\r\n--b\r\nContent-Type: text/html\r\n\r\n<html><body>");
    while big.len() < 1024 * 1024 {
        big.push_str("<a href=\"https://b.example/\"><img src=\"cid:x\"></a><div style=\"display:none\">x</div>");
    }
    big.push_str("</body></html>\r\n--b--\r\n");
    samples.push(big.into_bytes());

    // Imbrication profonde, en-têtes nombreux, adresses en nombre, octets nuls.
    let mut deep = String::from("From: a@example.org\r\nSubject: deep\r\n");
    for i in 0..200 {
        deep.push_str(&format!(
            "Content-Type: multipart/mixed; boundary=\"b{i}\"\r\n\r\n--b{i}\r\n"
        ));
    }
    samples.push(deep.into_bytes());
    let mut headers = String::new();
    for i in 0..20_000 {
        headers.push_str(&format!("X-H{i}: v\r\nTo: u{i}@d{i}.example\r\n"));
    }
    headers.push_str("\r\nbody\r\n");
    samples.push(headers.into_bytes());
    samples.push(b"From: \0\0@\0\r\nSubject: =?utf-8?b?////?=\r\n\r\n\xff\xfe\0".to_vec());
    samples.push(
        "From: \u{202e}gpj.exe <x@xn--80ak6aa92e.com>\r\nReply-To: \"\" <>\r\n\
         Received: from [999.1.1.1] by [::ffff:1.2.3.4]\r\nDate: 99 Foo 99999\r\n\
         Subject: Re: Re: Fwd: \u{200b}\r\nContent-Type: text/html\r\n\r\n\
         <a href=\"javascript:alert(1)\">http://[::1]:99999/</a><a href=\"data:,\"></a>\
         <a href=\"https://xn--\">https://%%%</a>\r\n"
            .as_bytes()
            .to_vec(),
    );

    // Octets aléatoires et messages mutés.
    let mut rng = XorShift(0x9e37_79b9_7f4a_7c15);
    for _ in 0..200 {
        let len = (rng.next() % 4096) as usize;
        let mut bytes: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        if rng.next().is_multiple_of(2) {
            let mut base = SIMPLE.to_vec();
            for _ in 0..(rng.next() % 32) {
                let pos = (rng.next() as usize) % base.len();
                base[pos] = rng.next() as u8;
            }
            bytes = base;
        }
        samples.push(bytes);
    }

    for raw in &samples {
        let started = Instant::now();
        let (questions, tags) = run(&rules, raw, input(), |q| match q {
            Question::Dnsbl { .. } => Answer::Addresses(vec![Ipv4Addr::new(127, 0, 0, 2)]),
            Question::Exists { .. } => Answer::Exists(false),
        });
        assert!(questions.len() <= MAX_QUESTIONS);
        let _ = tags.score(rules.scores());
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "analyse trop longue : {:?}",
            started.elapsed()
        );
    }
}
