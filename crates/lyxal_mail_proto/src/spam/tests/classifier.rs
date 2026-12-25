// SPDX-License-Identifier: AGPL-3.0-only

// Classifieur sur le corpus de Stalwart 0.15.5 (`classifier*.{test,ham,spam}`, commit 9aecfc1,
// AGPL-3.0-only), transposé pour Lyxal OS (sous-lot 11d) d'après `classifier_features` et
// `classifier` de `tests/src/smtp/inbound/antispam.rs`. L'empreinte à clé est simulée : ce crate
// n'a aucune cryptographie. Les écarts de jetons sont écrits un par un dans `DEVIATIONS`.

use super::corpus::test_rules;
use crate::spam::{
    classifier::{
        epochs, Classifier, MessageFeatures, MessageTokens, Trainer, TrainingSample, MAX_TOKENS,
    },
    probability_tag, MessageTexts, RuleSet, SpamInput, TextLimits,
};
use mail_parser::MessageParser;
use std::{collections::BTreeSet, hash::Hasher, time::Instant};

const FEATURES: &str =
    include_str!("../../../tests/corpus/stalwart-antispam/classifier_features.test");
const HAM: &str = include_str!("../../../tests/corpus/stalwart-antispam/classifier.ham");
const SPAM: &str = include_str!("../../../tests/corpus/stalwart-antispam/classifier.spam");
const CASES: &str = include_str!("../../../tests/corpus/stalwart-antispam/classifier.test");
const NEXT: &str = "<!-- NEXT TEST -->";

/// Écart connu avec les jetons de la source.
struct Deviation {
    index: usize,
    missing: &'static [&'static str],
    unexpected: &'static [&'static str],
    reason: &'static str,
}

const DEVIATIONS: &[Deviation] = &[
    Deviation {
        index: 3,
        missing: &["asn:[0, 0, 0, 123]"],
        unexpected: &[],
        reason: "numéro d'AS non repris",
    },
    Deviation {
        index: 5,
        missing: &["word:اسمارترمی"],
        unexpected: &["word:اسمارترمیل"],
        reason: "mot de moins de seize caractères plus amputé",
    },
    Deviation {
        index: 6,
        missing: &[
            "word:bankdirektør",
            "word:betaling",
            "word:bland",
            "word:donation",
            "word:gennemga",
            "word:hør",
            "word:ind",
            "word:information",
            "word:kredit",
            "word:kræv",
            "word:modtag",
            "word:nog",
            "word:optegn",
            "word:peng",
            "word:sam",
            "word:send",
            "word:suc",
            "word:tim",
            "word:velsign",
            "word:ven",
            "word:yder",
            "word:ønsk",
        ],
        unexpected: &[
            "word:af",
            "word:alt",
            "word:bankdirektøren",
            "word:betal",
            "word:blandt",
            "word:de",
            "word:der",
            "word:det",
            "word:dett",
            "word:dig",
            "word:dine",
            "word:donat",
            "word:donationen",
            "word:du",
            "word:efter",
            "word:en",
            "word:er",
            "word:et",
            "word:fra",
            "word:gennemgaet",
            "word:har",
            "word:havd",
            "word:hvad",
            "word:høre",
            "word:ikk",
            "word:inden",
            "word:informered",
            "word:jeg",
            "word:krediter",
            "word:kræves",
            "word:med",
            "word:meget",
            "word:mig",
            "word:mine",
            "word:modtagern",
            "word:modtaget",
            "word:nogen",
            "word:og",
            "word:om",
            "word:optegnels",
            "word:pa",
            "word:pengen",
            "word:samm",
            "word:sender",
            "word:skal",
            "word:succ",
            "word:til",
            "word:timer",
            "word:var",
            "word:velsignet",
            "word:venligst",
            "word:yderliger",
            "word:ønsker",
        ],
        reason: "langue danoise peu sûre pour `whatlang` : texte lu comme de l'anglais",
    },
    Deviation {
        index: 10,
        missing: &[
            "attachment:_信",
            "attachment:_全",
            "attachment:_学",
            "attachment:_硕",
            "attachment:_网",
            "word:双",
            "word:证",
        ],
        unexpected: &[
            "attachment:_久查",
            "attachment:_信网",
            "attachment:_全搞",
            "attachment:_办学",
            "attachment:_升职",
            "attachment:_历学",
            "attachment:_士高",
            "attachment:_学信",
            "attachment:_家速",
            "attachment:_松快",
            "attachment:_硕博",
            "attachment:_科硕",
            "attachment:_称轻",
            "attachment:_网永",
            "attachment:_薪晋",
            "attachment:_速全",
            "word:位双",
            "word:办本",
            "word:历学",
            "word:双证",
            "word:国独",
            "word:士博",
            "word:家速",
            "word:科硕",
            "word:证全",
        ],
        reason: "bigrammes à la place du dictionnaire chinois",
    },
];

fn tokens_of(rules: &RuleSet, raw: &str, input: SpamInput<'_>) -> MessageTokens {
    let message = MessageParser::new().parse(raw).unwrap_or_default();
    let texts = MessageTexts::new(&message, TextLimits::default());
    MessageTokens::read(rules, &message, &texts, input)
}

/// Empreinte d'essai, à graine (la vraie est un HMAC-SHA256 de l'appelant).
fn keyed(seed: u64) -> impl FnMut(&[u8]) -> Result<u64, ()> {
    move |bytes| {
        let mut hasher = std::hash::DefaultHasher::new();
        hasher.write_u64(seed);
        hasher.write(bytes);
        Ok(hasher.finish())
    }
}

fn features(tokens: &MessageTokens, seed: u64) -> MessageFeatures {
    tokens.features(keyed(seed)).unwrap()
}

/// `emplacement:valeur` lisible d'un jeton.
fn readable(token: &[u8]) -> String {
    let (prefix, value) = token.split_at(2);
    let name = match prefix[1] {
        0 => "word",
        1 => "number",
        2 => "alphanumeric",
        3 => "unicode_category",
        4 => "sender",
        6 => "url",
        7 => "email",
        8 => "hostname",
        9 => "attachment",
        10 => "mime_type",
        11 => "html_image",
        12 => "html_anchor",
        _ => "?",
    };
    if prefix[1] == 1 || prefix[1] == 2 {
        format!("{name}:{value:?}")
    } else {
        format!("{name}:{}", String::from_utf8_lossy(value))
    }
}

fn expected_tokens(json: &str) -> BTreeSet<String> {
    let values: Vec<serde_json::Value> = serde_json::from_str(json).unwrap();
    values
        .iter()
        .map(|token| {
            let name = token["type"].as_str().unwrap();
            if let Some(code) = token.get("code").or_else(|| token.get("number")) {
                let code: Vec<u8> = serde_json::from_value(code.clone()).unwrap();
                return format!("{name}:{code:?}");
            }
            let value = ["value", "src", "href"]
                .iter()
                .find_map(|field| token.get(field))
                .and_then(|value| value.as_str())
                .unwrap();
            // Racines sans accents (`crate::text`)
            if name == "word" {
                format!("{name}:{}", crate::text::normalize(value))
            } else {
                format!("{name}:{value}")
            }
        })
        .collect()
}

#[test]
fn stalwart_token_corpus() {
    let rules = test_rules();
    let mut report = Vec::new();
    let mut total = 0;
    for (index, case) in FEATURES
        .split(NEXT)
        .map(str::trim)
        .filter(|case| !case.is_empty())
        .enumerate()
    {
        total += 1;
        let (raw, expected) = case.split_once("<!-- EXPECT -->").unwrap();
        let expected = expected_tokens(expected.trim());
        let actual: BTreeSet<String> = tokens_of(&rules, raw.trim(), SpamInput::default())
            .tokens
            .iter()
            .map(|(token, _)| readable(token))
            .collect();
        let missing: Vec<&str> = expected.difference(&actual).map(String::as_str).collect();
        let unexpected: Vec<&str> = actual.difference(&expected).map(String::as_str).collect();
        let known = DEVIATIONS.iter().find(|known| known.index == index);
        let (known_missing, known_unexpected, reason) = known
            .map_or((&[][..], &[][..], "aucun écart écrit"), |known| {
                (known.missing, known.unexpected, known.reason)
            });
        if missing != known_missing || unexpected != known_unexpected {
            report.push(format!(
                "#{index} ({reason}) : manquants {missing:?}, inattendus {unexpected:?}"
            ));
        }
    }
    assert_eq!(total, 11);
    assert!(report.is_empty(), "{}", report.join("\n"));
}

fn corpus(rules: &RuleSet, text: &str, seed: u64) -> Vec<MessageFeatures> {
    text.split(NEXT)
        .map(str::trim_start)
        .filter(|sample| !sample.is_empty())
        .map(|sample| features(&tokens_of(rules, sample, SpamInput::default()), seed))
        .collect()
}

fn train(bits: u8, ham: &[MessageFeatures], spam: &[MessageFeatures], account: u64) -> Trainer {
    let mut trainer = Trainer::new(bits).unwrap();
    let samples: Vec<TrainingSample<'_>> = ham
        .iter()
        .map(|features| (features, false))
        .chain(spam.iter().map(|features| (features, true)))
        .map(|(features, spam)| TrainingSample {
            features,
            account,
            spam,
        })
        .collect();
    trainer.count(ham.len() as u64, spam.len() as u64);
    let (ham, spam) = trainer.seen();
    trainer.fit(&samples, epochs(ham.min(spam)));
    trainer
}

fn judge(classifier: &Classifier, features: &MessageFeatures, account: u64) -> f32 {
    classifier
        .probability(classifier.base(features), features, account)
        .unwrap()
}

#[test]
fn stalwart_training_corpus() {
    let rules = test_rules();
    let ham = corpus(&rules, HAM, 7);
    let spam = corpus(&rules, SPAM, 7);
    assert_eq!((ham.len(), spam.len()), (10, 10));
    let classifier = train(20, &ham, &spam, 1).classifier();
    for (index, case) in CASES.split(NEXT).enumerate() {
        let (params, message) = case.trim_start().split_once("\n\n").unwrap();
        let expected = params
            .lines()
            .find_map(|line| line.strip_prefix("expect "))
            .unwrap();
        let features = features(&tokens_of(&rules, message, SpamInput::default()), 7);
        // Échantillons de la source sans compte : même note que ceux d'un seul compte ici
        let probability = judge(&classifier, &features, 1);
        assert_eq!(
            probability_tag(probability),
            expected,
            "cas {index} : {probability}"
        );
        // Compte jamais vu à l'entraînement : seuls les traits de l'organisation parlent, du même
        // côté mais avec moins d'assurance
        let stranger = judge(&classifier, &features, 99);
        assert!(
            expected == "PROB_SPAM_UNCERTAIN"
                || (stranger - 0.5).abs() <= (probability - 0.5).abs()
                    && (stranger > 0.5) == (probability > 0.5),
            "cas {index} : {stranger} contre {probability}"
        );
    }
}

#[test]
fn features_depend_on_the_key_and_training_is_reproducible() {
    let rules = test_rules();
    let one = corpus(&rules, HAM, 1);
    assert_eq!(one, corpus(&rules, HAM, 1));
    let other = corpus(&rules, HAM, 2);
    assert!(one.iter().zip(&other).all(|(a, b)| a != b));

    let spam = corpus(&rules, SPAM, 1);
    let trainer = train(16, &one, &spam, 5);
    let bytes = trainer.to_bytes();
    assert_eq!(bytes, train(16, &one, &spam, 5).to_bytes());
    let read = Trainer::from_bytes(&bytes, 16).unwrap();
    assert_eq!(read, trainer);
    assert_eq!(read.seen(), (10, 10));
    assert_eq!(read.classifier(), trainer.classifier());

    // Modèle d'une autre taille, tronqué, prolongé ou abîmé : refusé, jamais lu à moitié
    assert!(Trainer::from_bytes(&bytes, 17).is_err());
    assert!(Trainer::from_bytes(&bytes[..bytes.len() - 1], 16).is_err());
    assert!(Trainer::from_bytes(&[bytes.clone(), vec![0]].concat(), 16).is_err());
    let mut broken = bytes.clone();
    let last = broken.len() - 8;
    broken[last..].copy_from_slice(&f64::NAN.to_le_bytes());
    assert!(Trainer::from_bytes(&broken, 16).is_err());
    assert!(Trainer::from_bytes(b"", 16).is_err());
    assert!(Trainer::new(15).is_err() && Trainer::new(23).is_err());
}

#[test]
fn an_empty_message_learns_and_says_nothing() {
    let mut trainer = Trainer::new(16).unwrap();
    let empty = MessageFeatures::default();
    trainer.fit(
        &[TrainingSample {
            features: &empty,
            account: 1,
            spam: true,
        }],
        3,
    );
    assert_eq!(trainer, Trainer::new(16).unwrap());
    let classifier = trainer.classifier();
    assert_eq!(
        classifier.probability(classifier.base(&empty), &empty, 1),
        None
    );
}

/// Un compte qui range en indésirable ce que les autres gardent ne change que son verdict.
#[test]
fn an_account_can_disagree_with_its_organisation() {
    let rules = test_rules();
    let letter = |n: usize| {
        features(
            &tokens_of(
                &rules,
                &format!("Subject: lettre {n}\n\nnewsletter promotion garden tools catalogue"),
                SpamInput::default(),
            ),
            3,
        )
    };
    let letters: Vec<MessageFeatures> = (0..40).map(letter).collect();
    let mut trainer = Trainer::new(18).unwrap();
    let samples: Vec<TrainingSample<'_>> = letters
        .iter()
        .enumerate()
        .map(|(index, features)| TrainingSample {
            features,
            account: 1 + (index % 4) as u64,
            spam: index % 4 == 0,
        })
        .collect();
    trainer.fit(&samples, 8);
    let classifier = trainer.classifier();
    let message = letter(1_000);
    let (own, other) = (
        judge(&classifier, &message, 1),
        judge(&classifier, &message, 2),
    );
    assert!(own > other + 0.3, "{own} contre {other}");
}

/// Aucune règle du jeu embarqué ne lit les étiquettes du classifieur : poser `PROB_*` après
/// l'évaluation des règles donne le même score que les réévaluer pour chaque compte (J30).
#[test]
fn no_embedded_rule_reads_the_classifier_tags() {
    for source in [
        include_str!("../data/rules/composites.toml"),
        include_str!("../data/rules/dnsbl.toml"),
        include_str!("../data/rules/from.toml"),
        include_str!("../data/rules/header.toml"),
        include_str!("../data/rules/recipient.toml"),
        include_str!("../data/rules/subject.toml"),
        include_str!("../data/rules/url.toml"),
    ] {
        assert!(!source.contains("PROB_"));
    }
}

#[test]
fn a_huge_message_keeps_a_bounded_number_of_tokens() {
    let rules = test_rules();
    let mut raw = String::from("Subject: many\n\n");
    let mut state = 1u64;
    for _ in 0..30_000 {
        for _ in 0..8 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            raw.push(char::from(b'a' + ((state >> 33) % 26) as u8));
        }
        raw.push(' ');
    }
    let tokens = tokens_of(&rules, &raw, SpamInput::default());
    assert_eq!(tokens.len(), MAX_TOKENS);
    assert_eq!(tokens, tokens_of(&rules, &raw, SpamInput::default()));
    assert!(features(&tokens, 1).to_bytes().len() <= 262_144);
}

/// Mesures du plan (§12), à lancer à la main :
/// `cargo test --release -p lyxal_mail_proto -- --ignored --nocapture classifier_measures`.
#[test]
#[ignore = "mesure"]
fn classifier_measures() {
    let rules = test_rules();
    let body = |seed: u64, words: usize| {
        let mut state = seed;
        let mut raw = String::from("Subject: measure\n\n");
        for _ in 0..words {
            for _ in 0..6 {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(11);
                raw.push(char::from(b'a' + ((state >> 33) % 26) as u8));
            }
            raw.push(' ');
        }
        raw
    };
    let raw = body(1, 5_000);
    let started = Instant::now();
    let tokens = tokens_of(&rules, &raw, SpamInput::default());
    println!(
        "lecture et jetons ({}) : {:?}",
        tokens.len(),
        started.elapsed()
    );
    let message = features(&tokens, 1);
    // Messages de 10 Kio (1 460 mots) pris dans un vocabulaire commun
    let samples: Vec<MessageFeatures> = (0..200)
        .map(|n| {
            features(
                &tokens_of(&rules, &body(n % 50, 1_460), SpamInput::default()),
                1,
            )
        })
        .collect();
    let batch: Vec<TrainingSample<'_>> = samples
        .iter()
        .enumerate()
        .map(|(index, features)| TrainingSample {
            features,
            account: index as u64 % 5,
            spam: index % 2 == 0,
        })
        .collect();
    for bits in [16, 20, 22] {
        let mut trainer = Trainer::new(bits).unwrap();
        let started = Instant::now();
        trainer.fit(&batch, 1);
        let fit = started.elapsed();
        let started = Instant::now();
        for _ in 0..50 {
            trainer.fit(&batch, 1);
        }
        let full = started.elapsed();
        let bytes = trainer.to_bytes();
        let started = Instant::now();
        let classifier = Trainer::from_bytes(&bytes, bits).unwrap().classifier();
        let load = started.elapsed();
        let started = Instant::now();
        let base = classifier.base(std::hint::black_box(&message));
        std::hint::black_box(classifier.probability(base, &message, 1));
        println!(
            "2^{bits} : état {} o, poids {} o, fichier {} o ; 200 échantillons {fit:?}, 10 000 {full:?}, lecture {load:?}, prédiction {:?}",
            trainer.memory_bytes(),
            classifier.memory_bytes(),
            bytes.len(),
            started.elapsed(),
        );
    }
}

/// Influence d'un jeton vu dans un seul compte sur les verdicts d'un autre compte de la même
/// organisation (plan du lot 11, §6) :
/// `cargo test --release -p lyxal_mail_proto -- --ignored --nocapture token_influence_measure`.
#[test]
#[ignore = "mesure"]
fn token_influence_measure() {
    let rules = test_rules();
    let words = |family: &str, rank: u64, extra: &str| {
        let mut raw = format!("Subject: note\n\n{extra} ");
        for index in 0..30_u64 {
            raw.push_str(&format!("{family}{} ", (rank * 7 + index * index) % 60));
        }
        features(&tokens_of(&rules, &raw, SpamInput::default()), 1)
    };
    // 150 messages de chaque sorte, cinq comptes (1 à 5) ; « rarissime » n'y figure pas
    let mut base: Vec<(MessageFeatures, u64, bool)> = Vec::new();
    for rank in 0..150 {
        base.push((words("chantier", rank, ""), rank % 5 + 1, false));
        base.push((words("casino", rank, ""), rank % 5 + 1, true));
    }
    let as_batch = |samples: &[(MessageFeatures, u64, bool)]| {
        let mut trainer = Trainer::new(18).unwrap();
        let batch: Vec<TrainingSample<'_>> = samples
            .iter()
            .map(|(features, account, spam)| TrainingSample {
                features,
                account: *account,
                spam: *spam,
            })
            .collect();
        trainer.count(150, 150);
        trainer.fit(&batch, 2);
        trainer.classifier()
    };
    // Message sain ordinaire qui porte le mot, message fait du mot seul
    let ordinary = words("chantier", 500, "rarissime");
    let alone = features(
        &tokens_of(&rules, "Subject: note\n\nrarissime", SpamInput::default()),
        1,
    );
    for marked in [0, 1, 5, 20, 50] {
        let mut samples = base.clone();
        for rank in 0..marked {
            samples.push((words("chantier", 1_000 + rank, "rarissime"), 1, true));
        }
        let classifier = as_batch(&samples);
        let read = |message: &MessageFeatures, account: u64| {
            classifier
                .probability(classifier.base(message), message, account)
                .unwrap_or(f32::NAN)
        };
        println!(
            "mot marqué indésirable {marked} fois par le compte 1 : message sain qui le porte, compte 1 {:.3}, compte 2 {:.3}, compte neuf {:.3} ; mot seul, compte 1 {:.3}, compte 2 {:.3}",
            read(&ordinary, 1),
            read(&ordinary, 2),
            read(&ordinary, 99),
            read(&alone, 1),
            read(&alone, 2),
        );
    }
}
