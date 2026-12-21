// SPDX-License-Identifier: AGPL-3.0-only

//! Analyse anti-spam (sous-lot 11a) : premier octet, réglages de l'entrée (route locale,
//! authentification, TLS) ; deuxième octet, graine des réponses DNS ; puis le message. Aucun
//! arrêt ; questions toujours bornées ; les réponses sont tirées des octets, codes des listes
//! DNS hors de `127.0.0.0/8` compris.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::spam::{
    Analysis, Answer, MAX_QUESTIONS, MessageTexts, Question, RuleSet, SpamInput, TextLimits,
    Thresholds,
};
use mail_parser::MessageParser;
use std::{net::Ipv4Addr, sync::OnceLock};

static RULES: OnceLock<RuleSet> = OnceLock::new();

fuzz_target!(|raw: &[u8]| {
    let [flags, seed, message @ ..] = raw else {
        return;
    };
    let rules = RULES.get_or_init(|| {
        let mut rules = RuleSet::embedded().expect("jeu embarqué");
        rules.enable_upstream_dnsbl();
        rules
    });
    let Some(message) = MessageParser::default().parse(message) else {
        return;
    };
    let texts = MessageTexts::new(&message, TextLimits::default());
    let input = SpamInput {
        remote_ip: [192, 0, 2, *seed].into(),
        ehlo_domain: (flags & 1 == 0).then_some("mx.example.org"),
        authenticated_as: (flags & 2 != 0).then_some("user@example.org"),
        is_tls: flags & 4 != 0,
        env_from: if flags & 8 != 0 { "" } else { "sender@example.org" },
        env_rcpt_to: vec!["user@example.net", "spamtrap@example.net"],
        local_route: flags & 16 != 0,
        spam_trap: flags & 32 != 0,
        received_at: 1_797_811_200,
        ..Default::default()
    };
    let analysis = Analysis::new(rules, &message, &texts, input);
    let questions = analysis.questions();
    assert!(questions.len() <= MAX_QUESTIONS);
    let answers: Vec<Answer> = questions
        .iter()
        .enumerate()
        .map(|(idx, question)| {
            let pick = seed.wrapping_add(idx as u8);
            match question {
                Question::Exists { .. } => match pick % 3 {
                    0 => Answer::Exists(true),
                    1 => Answer::Exists(false),
                    _ => Answer::Unknown,
                },
                Question::Dnsbl { .. } => {
                    Answer::Addresses(vec![Ipv4Addr::new(pick | 1, 0, pick >> 4, pick)])
                }
            }
        })
        .collect();
    let tags = analysis.finish(&answers);
    let score = tags.score(rules.scores());
    let percent = score.percent(&Thresholds::default());
    assert!(percent <= 100);
    let _ = score.verdict(&Thresholds::default());
});
