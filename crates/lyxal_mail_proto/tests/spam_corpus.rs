// SPDX-License-Identifier: AGPL-3.0-only

//! Conformité de l'anti-spam sur un corpus public de messages réels (plan du lot 11, §11.3,
//! sous-lot 11f), hors CI : essai `#[ignore]`, à lancer à la main sur un binaire optimisé,
//!
//! ```text
//! scripts/sources/fetch_sources.sh --spam-corpus
//! LYXAL_SPAM_CORPUS=.sources/spam_corpus \
//!     cargo test -p lyxal_mail_proto --release --test spam_corpus -- --ignored --nocapture
//! ```
//!
//! Le dossier contient un sous-dossier par jeu (`easy_ham`, `hard_ham`, `spam`…) ; un nom qui
//! contient `ham` désigne des messages sains. Les messages restent sur la machine : jamais
//! versés dans le dépôt, jamais envoyés, aucune question DNS posée (les domaines d'il y a vingt
//! ans ont changé de mains) ; toute existence demandée est tenue pour vraie, aucune liste n'est
//! simulée. Le corpus ne dit pas ce qu'un serveur d'aujourd'hui aurait vu de la connexion : tous
//! les messages, sains ou non, sont jugés deux fois, venus d'un serveur correct sans aucune
//! authentification, puis du même avec SPF, DKIM et DMARC réussis. Les relevés sont reportés dans le `README.md` de `lyxal_mail`.

use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::path::Path;

use lyxal_mail_proto::spam::classifier::{
    epochs, Classifier, MessageFeatures, MessageTokens, Trainer, TrainingSample,
};
use lyxal_mail_proto::spam::{
    probability_tag, Analysis, Answer, DkimResult, DkimSignature, DmarcResult, IprevResult,
    MessageTexts, RuleSet, SpamInput, SpfResult, Tags, TextLimits,
};
use mail_parser::MessageParser;

/// Seuil « indésirable » par défaut.
const THRESHOLD: f32 = 5.0;
/// Compte des essais (le modèle porte un trait par compte).
const ACCOUNT: u64 = 1;

struct Judged {
    set: String,
    spam: bool,
    tags: Tags,
    features: MessageFeatures,
}

/// Première adresse d'un en-tête (première ligne du champ).
fn address(raw: &[u8], name: &str) -> String {
    let text = String::from_utf8_lossy(raw);
    text.lines()
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_once(':'))
        .find(|(field, _)| field.eq_ignore_ascii_case(name))
        .and_then(|(_, value)| {
            value
                .split(|c: char| c.is_whitespace() || "<>,;\"".contains(c))
                .find(|word| word.contains('@'))
        })
        .unwrap_or_default()
        .to_string()
}

fn judge(rules: &RuleSet, set: &str, raw: &[u8], authenticated: bool) -> Option<Judged> {
    let message = MessageParser::new().parse(raw)?;
    let texts = MessageTexts::new(&message, TextLimits::default());
    let from = address(raw, "Return-Path");
    let to = match address(raw, "Delivered-To") {
        found if !found.is_empty() => found,
        _ => address(raw, "To"),
    };
    let author = address(raw, "From");
    let domain = author.rsplit_once('@').map_or("", |(_, domain)| domain);
    let pass = authenticated && !domain.is_empty();
    let input = || SpamInput {
        ehlo_domain: Some("mx.example.com"),
        is_tls: true,
        iprev: Some(IprevResult::Pass),
        iprev_ptr: Some("mx.example.com"),
        spf_mail_from: Some(if pass {
            SpfResult::Pass
        } else {
            SpfResult::None
        }),
        dkim: if pass {
            vec![DkimSignature {
                domain,
                result: DkimResult::Pass,
            }]
        } else {
            Vec::new()
        },
        dmarc: Some(if pass {
            DmarcResult::Pass
        } else {
            DmarcResult::None
        }),
        remote_ip: [192, 0, 2, 1].into(),
        env_from: &from,
        env_rcpt_to: vec![&to],
        // Reçu quand il a été écrit : l'âge du corpus n'est pas un signe
        received_at: message.date().map_or(0, |date| date.to_timestamp()),
        ..Default::default()
    };
    let analysis = Analysis::new(rules, &message, &texts, input());
    let answers = vec![Answer::Exists(true); analysis.questions().len()];
    let tags = analysis.finish(&answers);
    let features = MessageTokens::read(rules, &message, &texts, input())
        .features(|token| {
            let mut hasher = DefaultHasher::new();
            token.hash(&mut hasher);
            Ok::<_, std::convert::Infallible>(hasher.finish())
        })
        .expect("traits");
    Some(Judged {
        set: set.to_string(),
        spam: !set.contains("ham"),
        tags,
        features,
    })
}

fn tags_of(message: &Judged, model: Option<&Classifier>) -> Tags {
    let mut tags = message.tags.clone();
    if let Some(probability) = model.and_then(|model| {
        model.probability(model.base(&message.features), &message.features, ACCOUNT)
    }) {
        tags.insert(probability_tag(probability));
    }
    tags
}

/// Parts de messages jugés indésirables, par jeu, et étiquettes des sains jugés indésirables.
fn report(label: &str, rules: &RuleSet, messages: &[&Judged], model: Option<&Classifier>) {
    let mut sets: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut wrong: BTreeMap<String, usize> = BTreeMap::new();
    let (mut ham, mut false_junk, mut spam, mut found) = (0_usize, 0_usize, 0_usize, 0_usize);
    for message in messages {
        let tags = tags_of(message, model);
        let score = tags.score(rules.scores());
        let junk = score.total >= THRESHOLD;
        let entry = sets.entry(message.set.as_str()).or_default();
        entry.0 += 1;
        entry.1 += usize::from(junk);
        if message.spam {
            spam += 1;
            found += usize::from(junk);
        } else {
            ham += 1;
            false_junk += usize::from(junk);
            if junk {
                for (tag, points) in &score.entries {
                    if *points >= 1.0 {
                        *wrong.entry(format!("{tag} ({points})")).or_default() += 1;
                    }
                }
            }
        }
    }
    let share = |part: usize, whole: usize| 100.0 * part as f64 / whole.max(1) as f64;
    println!(
        "{label} : sains en Junk {false_junk}/{ham} ({:.2} %), indésirables reconnus {found}/{spam} ({:.1} %)",
        share(false_junk, ham),
        share(found, spam)
    );
    for (set, (total, junk)) in sets {
        println!("  {set} : {junk}/{total} en Junk");
    }
    let mut wrong: Vec<_> = wrong.into_iter().collect();
    wrong.sort_by_key(|entry| std::cmp::Reverse(entry.1));
    for (tag, count) in wrong.iter().take(15) {
        println!("  sain en Junk : {count} × {tag}");
    }
}

#[test]
#[ignore = "corpus public à récupérer (LYXAL_SPAM_CORPUS)"]
fn public_corpus() {
    let Ok(root) = std::env::var("LYXAL_SPAM_CORPUS") else {
        panic!("LYXAL_SPAM_CORPUS : dossier du corpus");
    };
    let rules = RuleSet::embedded().expect("jeu embarqué");
    for authenticated in [false, true] {
        println!(
            "\n== {} ==",
            if authenticated {
                "SPF, DKIM et DMARC réussis"
            } else {
                "aucune authentification"
            }
        );
        corpus(&rules, &root, authenticated);
    }
}

fn corpus(rules: &RuleSet, root: &str, authenticated: bool) {
    let mut messages = Vec::new();
    let mut unreadable = 0;
    let mut sets: Vec<_> = std::fs::read_dir(Path::new(root))
        .expect("corpus")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .collect();
    sets.sort_by_key(|entry| entry.file_name());
    for set in sets {
        let name = set.file_name().to_string_lossy().into_owned();
        let mut files: Vec<_> = std::fs::read_dir(set.path())
            .expect("jeu")
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.file_name().is_some_and(|name| name != "cmds"))
            .collect();
        files.sort();
        for file in files {
            let raw = std::fs::read(&file).expect("message");
            // Ligne « From » d'une boîte mbox : pas un en-tête
            let raw = match raw.strip_prefix(b"From ") {
                Some(rest) => {
                    let end = rest.iter().position(|byte| *byte == b'\n').unwrap_or(0);
                    rest[end + 1..].to_vec()
                }
                None => raw,
            };
            match judge(rules, &name, &raw, authenticated) {
                Some(judged) => messages.push(judged),
                None => unreadable += 1,
            }
        }
    }
    println!("{} messages, {unreadable} illisible(s)", messages.len());
    let all: Vec<&Judged> = messages.iter().collect();
    report("règles seules", rules, &all, None);

    // Un message sur deux apprend, l'autre éprouve
    let (learned, kept): (Vec<_>, Vec<_>) = messages
        .iter()
        .enumerate()
        .partition(|(index, _)| index % 2 == 0);
    let kept: Vec<&Judged> = kept.into_iter().map(|(_, message)| message).collect();
    // Classes à égalité, comme l'entraîneur : la plus petite est reprise à tour de rôle
    let (ham, spam): (Vec<&Judged>, Vec<&Judged>) = learned
        .into_iter()
        .map(|(_, message)| message)
        .partition(|message| !message.spam);
    let mut trainer = Trainer::new(20).expect("modèle");
    trainer.count(ham.len() as u64, spam.len() as u64);
    let passes = epochs(ham.len().min(spam.len()) as u64);
    let size = ham.len().max(spam.len());
    let pairs: Vec<TrainingSample<'_>> = (0..size)
        .flat_map(|index| [ham[index % ham.len()], spam[index % spam.len()]])
        .map(|message| TrainingSample {
            features: &message.features,
            account: ACCOUNT,
            spam: message.spam,
        })
        .collect();
    for chunk in pairs.chunks(200) {
        trainer.fit(chunk, passes);
    }
    let model = trainer.classifier();
    report("seconde moitié, règles seules", rules, &kept, None);
    report(
        "seconde moitié, classifieur entraîné sur la première",
        rules,
        &kept,
        Some(&model),
    );
}
