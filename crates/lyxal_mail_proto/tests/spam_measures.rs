// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de l'anti-spam (plan du lot 11, §12, sous-lot 11a), hors CI : essais `#[ignore]`, à
//! lancer à la main sur un binaire optimisé,
//!
//! ```text
//! cargo test -p lyxal_mail_proto --release --test spam_measures -- --ignored --nocapture --test-threads 1
//! ```
//!
//! Les relevés sont reportés dans `README.md` (« Anti-spam », mesures).

use lyxal_mail_proto::spam::{Analysis, Answer, MessageTexts, RuleSet, SpamInput, TextLimits};
use mail_parser::MessageParser;
use std::time::{Duration, Instant};

fn input<'x>() -> SpamInput<'x> {
    SpamInput {
        remote_ip: [192, 0, 2, 1].into(),
        ehlo_domain: Some("mx.sender.example"),
        is_tls: true,
        env_from: "news@sender.example",
        env_rcpt_to: vec!["user@example.net"],
        received_at: 1_797_811_200,
        ..Default::default()
    }
}

/// Message en texte et HTML de `bytes` octets environ, avec 10 liens, et `attachment` octets de
/// pièce jointe en base64.
fn message(bytes: usize, attachment: usize) -> Vec<u8> {
    let mut raw = String::from(
        "Received: from mx.sender.example (mx.sender.example [192.0.2.1]) by mx.example.net \
         with ESMTPS id abc; Sun, 20 Dec 2026 10:00:00 +0000\r\n\
         From: Sender News <news@sender.example>\r\nTo: User <user@example.net>\r\n\
         Subject: Weekly news and offers\r\nDate: Sun, 20 Dec 2026 10:00:00 +0000\r\n\
         Message-ID: <weekly-1@sender.example>\r\nMIME-Version: 1.0\r\n\
         List-Unsubscribe: <https://sender.example/unsub>\r\n\
         Content-Type: multipart/mixed; boundary=\"outer\"\r\n\r\n--outer\r\n\
         Content-Type: multipart/alternative; boundary=\"alt\"\r\n\r\n--alt\r\n\
         Content-Type: text/plain; charset=utf-8\r\n\r\n",
    );
    let text_len = bytes / 2;
    let mut i = 0;
    while raw.len() < text_len {
        if i < 10 {
            raw.push_str(&format!(
                "Read more at https://www.site{i}.example/article/{i} "
            ));
        } else {
            raw.push_str("The quick brown fox jumps over the lazy dog near the river bank. ");
        }
        i += 1;
    }
    raw.push_str("\r\n--alt\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<html><body>");
    let mut i = 0;
    while raw.len() < bytes {
        if i < 10 {
            raw.push_str(&format!(
                "<p><a href=\"https://www.site{i}.example/article/{i}\">Article {i}</a></p>"
            ));
        } else {
            raw.push_str("<p>The quick brown fox jumps over the lazy dog near the river.</p>");
        }
        i += 1;
    }
    raw.push_str("</body></html>\r\n--alt--\r\n");
    if attachment > 0 {
        raw.push_str(
            "--outer\r\nContent-Type: application/pdf; name=\"report.pdf\"\r\n\
             Content-Disposition: attachment; filename=\"report.pdf\"\r\n\
             Content-Transfer-Encoding: base64\r\n\r\n",
        );
        let line =
            "JVBERi0xLjQKJcfsj6IKNSAwIG9iago8PC9MZW5ndGggNiAwIFIvRmlsdGVyIC9GbGF0ZURlY29kZT4+\r\n";
        while raw.len() < bytes + attachment {
            raw.push_str(line);
        }
    }
    raw.push_str("--outer--\r\n");
    raw.into_bytes()
}

/// Temps 1 et 3 (lecture du message comprise), sans attente DNS.
fn analyze(rules: &RuleSet, raw: &[u8]) -> Duration {
    let started = Instant::now();
    let message = MessageParser::new().parse(raw).expect("message");
    let texts = MessageTexts::new(&message, TextLimits::default());
    let analysis = Analysis::new(rules, &message, &texts, input());
    let answers = vec![Answer::Exists(true); analysis.questions().len()];
    let tags = analysis.finish(&answers);
    let _ = tags.score(rules.scores());
    started.elapsed()
}

fn report(label: &str, mut samples: Vec<Duration>) {
    samples.sort_unstable();
    let p = |q: f64| samples[((samples.len() as f64 - 1.0) * q).round() as usize];
    println!(
        "{label} : p50 {:?}, p95 {:?}, max {:?} ({} essais)",
        p(0.5),
        p(0.95),
        samples[samples.len() - 1],
        samples.len()
    );
}

#[test]
#[ignore]
fn rule_set_compilation() {
    let mut samples = Vec::new();
    for _ in 0..20 {
        let started = Instant::now();
        let rules = RuleSet::embedded().expect("jeu embarqué");
        samples.push(started.elapsed());
        assert!(rules.rule_count() > 0);
    }
    report("compilation du jeu de règles et des listes", samples);
}

#[test]
#[ignore]
fn message_10k() {
    let rules = RuleSet::embedded().expect("jeu embarqué");
    let raw = message(10 * 1024, 0);
    let samples = (0..1_000).map(|_| analyze(&rules, &raw)).collect();
    report("message de 10 Kio (texte et HTML, 10 liens)", samples);
}

#[test]
#[ignore]
fn message_1m() {
    let rules = RuleSet::embedded().expect("jeu embarqué");
    let raw = message(256 * 1024, 768 * 1024);
    let samples = (0..100).map(|_| analyze(&rules, &raw)).collect();
    report(
        "message de 1 Mio (256 Kio de texte et HTML, pièce jointe)",
        samples,
    );
}
