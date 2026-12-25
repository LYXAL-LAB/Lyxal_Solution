// SPDX-FileCopyrightText: 2021 Mechiel Lukkien <mechiel@ueber.net>
// SPDX-License-Identifier: MIT
//
// Cas d'essai transposés de Mox `smtpserver/reputation_test.go` (`TestReputation`, commit b32f0de,
// MIT, avis dans `LICENSES/MIT-Mox.txt`). Modifications pour Lyxal OS : réécrits en Rust sur nos
// compteurs (fiches tenues comme `fn::mail_spam_reputation_add`) ; messages trop anciens de Mox
// omis (aucune fenêtre de temps ici) ; résultats différents signalés « écart » ; essais propres
// ajoutés.

use std::collections::HashMap;

use super::*;

const ACCOUNT: &str = "mail_account:jean";

/// Message d'essai : auteur, authentifié ou non, signatures, expéditeur SPF, adresse du client.
#[derive(Clone)]
struct Mail {
    spam: bool,
    origin: Origin,
}

fn mail(spam: bool, sender: &str, from: &str, verified: bool, dkim: &[&str], ip: &str) -> Mail {
    let author = author(from).unwrap();
    Mail {
        spam,
        origin: Origin {
            several: false,
            authenticated: verified,
            dkim: dkim
                .iter()
                .take(MAX_DKIM)
                .map(|d| format!("{d}.example"))
                .collect(),
            spf: super::author(sender).map(|sender| sender.domain),
            network: Some(network(ip.parse().unwrap())),
            author: Some(author),
        },
    }
}

struct Book {
    key: FeatureKey,
    rows: HashMap<String, SpamReputation>,
}

impl Book {
    fn new(messages: &[Mail]) -> Self {
        let mut book = Self {
            key: FeatureKey::random().unwrap(),
            rows: HashMap::new(),
        };
        for message in messages {
            let label = if message.spam {
                SpamLabel::Spam
            } else {
                SpamLabel::Ham
            };
            for identity in message.origin.identities(&book.key, ACCOUNT).unwrap() {
                book.add(identity.hash, label);
            }
        }
        book
    }

    fn add(&mut self, hash: String, label: SpamLabel) {
        let row = self.rows.entry(hash.clone()).or_insert(SpamReputation {
            account: lyxal_surreal::RecordId::parse_simple("mail_account:essai").unwrap(),
            hash,
            ham: 0,
            spam: 0,
            last: Vec::new(),
        });
        match label {
            SpamLabel::Ham => row.ham += 1,
            SpamLabel::Spam => row.spam += 1,
        }
        row.last.push(label);
        if row.last.len() > 2 {
            row.last.remove(0);
        }
    }

    fn wrote_to(mut self, address: &str) -> Self {
        let hash = sent_to(&self.key, ACCOUNT, address).unwrap().unwrap();
        self.add(hash, SpamLabel::Ham);
        self
    }

    fn tag(&self, message: &Mail, freemail: bool) -> Option<&'static str> {
        let lookup = message.origin.lookup(&self.key, ACCOUNT).unwrap();
        let hashes = lookup.hashes();
        assert!(hashes.len() <= 8, "{} lectures", hashes.len());
        let known: Vec<_> = hashes
            .iter()
            .filter_map(|hash| self.rows.get(hash))
            .collect();
        lookup.tag(&known, freemail)
    }
}

const IP: &str = "10.0.0.1";

fn check(message: Mail, history: &[Mail], expected: Option<&'static str>) {
    assert_eq!(Book::new(history).tag(&message, false), expected);
}

fn other(spam: bool, verified: bool) -> Mail {
    mail(
        spam,
        "",
        "other@remote.example",
        verified,
        &["othersite"],
        IP,
    )
}

#[test]
fn mox_the_same_sender_is_judged_on_its_last_two_messages() {
    check(
        other(false, true),
        &[
            other(false, true),
            other(true, true),
            other(false, true),
            other(true, true),
        ],
        Some("REP_SENDER_HAM"),
    );
    check(
        other(false, true),
        &[other(false, true), other(true, true), other(true, true)],
        Some("REP_SENDER_SPAM"),
    );
    // Les autres auteurs du domaine ne comptent pas
    check(
        other(false, true),
        &[
            other(true, true),
            other(true, true),
            mail(false, "", "b@remote.example", true, &["othersite"], IP),
        ],
        Some("REP_SENDER_SPAM"),
    );
    // Messages non authentifiés : jamais concluant
    check(
        other(false, false),
        &[other(true, false), other(true, false)],
        Some("REP_SPAM_LOW"),
    );
}

#[test]
fn mox_an_unverified_message_from_a_verified_sender_is_suspect() {
    let forged = || mail(false, "", "other@remote.example", false, &[], "10.10.0.1");
    let known = |spam| mail(spam, "", "other@remote.example", true, &["remote"], IP);
    check(
        forged(),
        &[known(false), known(false)],
        Some("REP_SPAM_LOW"),
    );
    check(forged(), &[known(false)], Some("REP_SPAM_LOW"));
    check(forged(), &[known(true)], Some("REP_SENDER_SPOOF"));
}

#[test]
fn mox_a_recipient_of_the_account_is_ham() {
    let history = [(); 3].map(|()| mail(true, "", "a@remote.example", true, &["remote"], IP));
    let book = Book::new(&history).wrote_to("Other@Remote.example");
    let message = |verified| {
        mail(
            false,
            "",
            "other@remote.example",
            verified,
            &[],
            "10.10.0.1",
        )
    };
    assert_eq!(book.tag(&message(true), false), Some("REP_SENT_TO"));
    // Écart : l'adresse d'un correspondant se falsifie, signal faible sans authentification
    assert_eq!(book.tag(&message(false), false), Some("REP_HAM_LOW"));
}

#[test]
fn mox_a_domain_speaks_for_an_unknown_sender() {
    let second = |spam| mail(spam, "", "second@remote.example", true, &["othersite"], IP);
    let mixed: Vec<_> = [
        true, false, true, false, true, false, false, false, true, false,
    ]
    .map(second)
    .to_vec();
    check(other(false, true), &mixed, None);
    let mostly_ham: Vec<_> = (0..10).map(|n| second(n == 9)).collect();
    check(other(false, true), &mostly_ham, Some("REP_DOMAIN_HAM"));
    check(
        other(false, true),
        &[second(true), second(true), second(true), second(false)],
        None,
    );
}

#[test]
fn mox_a_domain_is_condemned_on_enough_spam_only() {
    let from = |address: &str| mail(true, "", address, true, &["othersite"], IP);
    let four = [
        from("a@remote.example"),
        from("b@remote.example"),
        from("c@remote.example"),
        from("c@remote.example"),
    ];
    // Écart : Mox conclut dès trois auteurs distincts ; ici, cinq messages
    check(other(false, true), &four, Some("REP_SPAM_LOW"));
    let mut five = four.to_vec();
    five.push(from("a@remote.example"));
    check(other(false, true), &five, Some("REP_DOMAIN_SPAM"));
    // Domaine d'organisation
    let org: Vec<_> = ["a@a", "b@b", "c@c", "c@c", "d@e"]
        .map(|who| from(&format!("{who}.remote.example")))
        .to_vec();
    let message = mail(
        false,
        "",
        "other@d.remote.example",
        true,
        &["othersite"],
        IP,
    );
    check(message.clone(), &org, Some("REP_DOMAIN_SPAM"));
    check(message, &org[..4], Some("REP_SPAM_LOW"));
}

#[test]
fn mox_signing_and_sending_domains_speak_when_the_author_is_unknown() {
    let esp = |spam, from: &str, dkim: &[&str]| {
        mail(spam, "bulk@esp.example", from, false, dkim, "10.0.9.9")
    };
    let message = || {
        mail(
            false,
            "bulk@esp.example",
            "other@espcustomer3.example",
            false,
            &["espcustomer3", "esp"],
            IP,
        )
    };
    let history = |labels: [bool; 4]| {
        [
            esp(labels[0], "a@espcustomer1.example", &["esp"]),
            esp(labels[1], "b@espcustomer2.example", &["esp"]),
            esp(labels[2], "c@espcustomer2.example", &["esp"]),
            esp(
                labels[3],
                "d@espcustomer2.example",
                &["espcustomer2", "esp"],
            ),
        ]
    };
    check(message(), &history([false; 4]), Some("REP_AUTH_HAM"));
    check(message(), &history([true; 4]), Some("REP_AUTH_SPAM"));
    check(message(), &history([false, false, true, true]), None);
    let one = |spam| [esp(spam, "b@espcustomer2.example", &["esp"])];
    check(message(), &one(false), Some("REP_AUTH_HAM"));
    check(message(), &one(true), Some("REP_SPAM_LOW"));
}

#[test]
fn mox_the_network_speaks_last() {
    // Écart : un seul réseau (/24), cinq messages exigés
    let message = || {
        mail(
            false,
            "sender@different.example",
            "other@other.example",
            true,
            &[],
            IP,
        )
    };
    let from = |spam, ip: &str| {
        mail(
            spam,
            "s@othersite.example",
            "second@remote.example",
            true,
            &["othersite"],
            ip,
        )
    };
    let near = |spam, count| vec![from(spam, "10.0.0.77"); count];
    check(message(), &near(true, 2), None);
    check(message(), &near(true, 5), Some("REP_IP_SPAM"));
    check(message(), &near(false, 5), Some("REP_IP_HAM"));
    let mut mixed = near(true, 4);
    mixed.extend(near(false, 1));
    check(message(), &mixed, None);
    check(message(), &vec![from(true, "10.10.0.5"); 9], None);
}

#[test]
fn an_unverified_domain_is_suspect_when_it_usually_is_verified() {
    let colleague = mail(false, "", "a@remote.example", true, &["remote"], IP);
    let forged = mail(false, "", "patron@remote.example", false, &[], "10.10.0.1");
    check(forged, &[colleague], Some("REP_SPAM_LOW"));
}

#[test]
fn a_public_mail_service_has_no_domain_reputation() {
    let from = |who: &str| {
        mail(
            true,
            "x@gmail.com",
            &format!("{who}@gmail.com"),
            true,
            &["gmail"],
            IP,
        )
    };
    let book = Book::new(&["a", "b", "c", "d", "e"].map(from));
    let message = from("jean");
    assert_eq!(book.tag(&message, false), Some("REP_DOMAIN_SPAM"));
    // Reste le réseau du client
    assert_eq!(book.tag(&message, true), Some("REP_IP_SPAM"));
    assert_eq!(book.tag(&from("a"), true), Some("REP_SENDER_SPAM"));
}

fn read(raw: &str, sender: &str, checks: &Checks) -> Origin {
    let message = lyxal_mail_proto::sieve::parse_message(raw.as_bytes()).unwrap();
    Origin::read(&message, sender, checks)
}

#[test]
fn the_origin_is_read_from_the_message_and_its_checks() {
    let checks = Checks {
        dmarc: vec!["Mail.Fournisseur.FR".into()],
        dkim: vec![
            "esp.test".into(),
            "fournisseur.fr".into(),
            "tiers.test".into(),
        ],
        spf: true,
        ip: Some("192.0.2.55".parse().unwrap()),
    };
    let origin = read(
        "From: Jean <Jean@Mail.Fournisseur.fr>\r\n\r\nc\r\n",
        "bounce@ESP.test",
        &checks,
    );
    assert!(origin.authenticated());
    assert_eq!(origin.dkim, ["fournisseur.fr", "esp.test"]);
    assert_eq!(origin.spf.as_deref(), Some("esp.test"));
    assert_eq!(origin.network.as_deref(), Some("192.0.2.0/24"));
    let sender = origin.sender().unwrap();
    assert_eq!(sender.address.as_deref(), Some("jean@mail.fournisseur.fr"));
    assert_eq!(sender.org_domain.as_deref(), Some("fournisseur.fr"));
    // DMARC d'un autre domaine que l'auteur lu, aucune signature alignée
    let other = Checks {
        dmarc: vec!["ailleurs.test".into()],
        dkim: vec!["ailleurs.test".into()],
        ..Checks::default()
    };
    let origin = read("From: a@fournisseur.fr\r\n\r\nc\r\n", "", &other);
    assert!(!origin.authenticated());
    assert_eq!((origin.spf, origin.network), (None, None));
    // Signature alignée sur le domaine d'organisation, sans DMARC
    let signed = Checks {
        dkim: vec!["mail.fournisseur.fr".into()],
        ..Checks::default()
    };
    assert!(read("From: a@fournisseur.fr\r\n\r\nc\r\n", "", &signed).authenticated());
}

#[test]
fn several_authors_have_no_identity_and_are_never_verified() {
    let checks = Checks {
        dmarc: vec!["a.test".into(), "b.test".into()],
        dkim: vec!["a.test".into()],
        ..Checks::default()
    };
    let key = FeatureKey::random().unwrap();
    for raw in [
        "From: x@a.test, y@b.test\r\n\r\nc\r\n",
        "From: x@a.test\r\nFrom: y@b.test\r\n\r\nc\r\n",
    ] {
        let origin = read(raw, "", &checks);
        assert!(!origin.authenticated());
        assert_eq!(
            origin.sender().unwrap().address.as_deref(),
            Some("x@a.test")
        );
        let kinds: Vec<_> = origin
            .identities(&key, ACCOUNT)
            .unwrap()
            .into_iter()
            .map(|identity| identity.kind)
            .collect();
        assert_eq!(kinds, [SpamIdentityKind::Dkim]);
    }
    let empty = read("Subject: s\r\n\r\nc\r\n", "", &Checks::default());
    assert!(empty.sender().is_none() && empty.identities(&key, ACCOUNT).unwrap().is_empty());
}

#[test]
fn a_fingerprint_depends_on_the_key_the_account_the_sort_and_the_value() {
    let (key, other) = (FeatureKey::random().unwrap(), FeatureKey::random().unwrap());
    let of = |key, account, sort, verified, value| {
        fingerprint(key, account, sort, verified, value).unwrap()
    };
    let base = of(&key, ACCOUNT, Sort::From, true, "a@b.test");
    assert!(
        base.len() == 32
            && base
                .bytes()
                .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
    );
    assert_eq!(base, of(&key, ACCOUNT, Sort::From, true, "a@b.test"));
    for changed in [
        of(&other, ACCOUNT, Sort::From, true, "a@b.test"),
        of(&key, "mail_account:marie", Sort::From, true, "a@b.test"),
        of(&key, ACCOUNT, Sort::SentTo, true, "a@b.test"),
        of(&key, ACCOUNT, Sort::From, false, "a@b.test"),
        of(&key, ACCOUNT, Sort::From, true, "c@b.test"),
    ] {
        assert_ne!(base, changed);
    }
    assert_eq!(sent_to(&key, ACCOUNT, "illisible").unwrap(), None);
    assert_eq!(
        network("2001:db8:1:2::5".parse().unwrap()),
        "2001:db8:1::/48"
    );
    assert_eq!(network("::ffff:192.0.2.9".parse().unwrap()), "192.0.2.0/24");
}
