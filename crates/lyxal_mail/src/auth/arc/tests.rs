// SPDX-License-Identifier: AGPL-3.0-only

//! Essais ARC : chaînes du corpus de `mail-auth` 0.16.0 (copiées dans `lyxal_crypto`,
//! `Apache-2.0 OR MIT` : `001.txt` scellée par Google en `rsa-sha256`, `002.txt` à deux
//! instances `ed25519-sha256` puis `rsa-sha256`), chaînes scellées ici puis vérifiées, cas de
//! structure de la RFC 8617 §5.2 et dérogation DMARC.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::auth::{DmarcPolicy, MessageHeaders};
use crate::dkim::SigningIdentity;
use crate::dns::StaticResolver;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_crypto::{
    DkimBodyHasher, DkimCanonicalization, DkimSigningKey, Ed25519SigningKey, RsaModulusBits,
    RsaSigningKey,
};
use std::sync::Arc;

const MAIL_AUTH_001: &str =
    include_str!("../../../../lyxal_crypto/tests/fixtures/arc/mail_auth/001.txt");
const MAIL_AUTH_002: &str =
    include_str!("../../../../lyxal_crypto/tests/fixtures/arc/mail_auth/002.txt");

/// Heure des essais : après tous les horodatages des corpus.
const NOW: u64 = 1_800_000_000;
const HOST: &str = "mx.lyxal.test";

/// Format des corpus : enregistrements DNS, ligne vide, message en fins de ligne LF.
fn fixture(text: &str) -> (StaticResolver, String) {
    let (records, message) = text.split_once("\n\n").unwrap();
    let mut resolver = StaticResolver::new();
    for line in records.lines() {
        let (name, value) = line.split_once(' ').unwrap();
        resolver.set_txt(name, &[value]);
    }
    (resolver, message.replace('\n', "\r\n"))
}

async fn verify(resolver: &StaticResolver, message: &str) -> ArcOutput {
    let headers = MessageHeaders::parse(message.as_bytes()).unwrap();
    ArcVerifier::at(resolver, NOW)
        .verify_headers(&headers)
        .await
}

fn rsa_identity(domain: &str, selector: &str) -> SigningIdentity {
    SigningIdentity {
        domain: domain.to_string(),
        selector: selector.to_string(),
        key: Arc::new(DkimSigningKey::Rsa(
            RsaSigningKey::generate(RsaModulusBits::Rsa2048).unwrap(),
        )),
    }
}

fn publish(resolver: &mut StaticResolver, identity: &SigningIdentity) {
    resolver.set_txt(
        &format!("{}._domainkey.{}", identity.selector, identity.domain),
        &[&format!(
            "v=DKIM1; k=rsa; p={}",
            STANDARD.encode(identity.key.public_key_record_bytes())
        )],
    );
}

/// Ajoute `prefix` (notre `Authentication-Results`) puis scelle comme la préparation d'un
/// transfert ; rend le message scellé et l'issue.
fn forward(message: &str, prefix: &str, identity: &SigningIdentity) -> (String, SealOutcome) {
    let message = format!("{prefix}{message}");
    let headers = MessageHeaders::parse(message.as_bytes()).unwrap();
    let mut hasher = DkimBodyHasher::new(DkimCanonicalization::Relaxed, None);
    hasher.update(headers.body);
    let digest = hasher.finish().digest;
    let outcome = seal(identity, &headers.fields, &digest, HOST, NOW).unwrap();
    let sealed = match &outcome {
        SealOutcome::Sealed { headers, .. } => format!("{headers}{message}"),
        _ => message.clone(),
    };
    (sealed, outcome)
}

fn our_results(arc: &str) -> String {
    format!(
        "Authentication-Results: {HOST};\r\n\tspf=pass smtp.mailfrom=example.org;\r\n\tarc={arc}\r\n"
    )
}

const MESSAGE: &str = "From: Alice <alice@example.org>\r\nTo: bob@liste.test\r\n\
Subject: Essai ARC\r\nDate: Mon, 7 Dec 2026 10:00:00 +0000\r\n\r\nBonjour.\r\n";

#[tokio::test]
async fn corpus_publies() {
    let (resolver, message) = fixture(MAIL_AUTH_001);
    let output = verify(&resolver, &message).await;
    assert_eq!(output.result, ArcResult::Pass);
    assert_eq!(output.instances, 1);
    let sealer = output.sealer.clone().unwrap();
    assert_eq!(
        (sealer.domain.as_str(), sealer.selector.as_str()),
        ("google.com", "arc-20160816")
    );
    // dmarc=fail dans les résultats du scelleur : aucune dérogation possible
    assert!(output.sealer_dmarc_pass.is_empty());
    assert_eq!(
        output.override_comment("stalw.art", &["google.com".to_string()]),
        None
    );

    let (resolver, message) = fixture(MAIL_AUTH_002);
    let output = verify(&resolver, &message).await;
    assert_eq!(output.result, ArcResult::Pass);
    assert_eq!(output.instances, 2);
    assert_eq!(output.sealer.unwrap().domain, "manchego.org");
}

#[tokio::test]
async fn chaines_alterees() {
    let (resolver, message) = fixture(MAIL_AUTH_002);
    // Corps modifié : dernière signature du message fausse
    let altered = message.replace("tastier", "saltier");
    assert_eq!(verify(&resolver, &altered).await.result, ArcResult::Fail);
    // Résultats de l'instance 1 modifiés : sceaux faux
    let altered = message.replacen(
        "ARC-Authentication-Results: i=1; scamorza.org;",
        "ARC-Authentication-Results: i=1; scamorza.org ;",
        1,
    );
    assert_eq!(verify(&resolver, &altered).await.result, ArcResult::Fail);
    // Clé absente : échec (jamais d'erreur temporaire, §5.2)
    let (_, message) = fixture(MAIL_AUTH_002);
    let output = verify(&StaticResolver::new(), &message).await;
    assert_eq!(output.result, ArcResult::Fail);
    assert_eq!(output.instances, 2);
    // Sans ARC
    assert_eq!(verify(&resolver, MESSAGE).await, ArcOutput::none());
}

#[tokio::test]
async fn structure() {
    let (resolver, message) = fixture(MAIL_AUTH_002);
    // Sceau de l'instance 1 retiré : ensemble incomplet
    let start = message.find("ARC-Seal: i=1").unwrap();
    let end = message.find("ARC-Message-Signature: i=1").unwrap();
    let mut broken = message.clone();
    broken.replace_range(start..end, "");
    assert_eq!(verify(&resolver, &broken).await.result, ArcResult::Fail);
    // Instance en double
    let doubled = format!("ARC-Authentication-Results: i=2; autre.test; none\r\n{message}");
    assert_eq!(verify(&resolver, &doubled).await.result, ArcResult::Fail);
    // Instance illisible ou au-delà de 50
    for value in ["i=51; x.test; none", "x.test; none", "i=0; x.test; none"] {
        let odd = format!("ARC-Authentication-Results: {value}\r\n{message}");
        assert_eq!(verify(&resolver, &odd).await.result, ArcResult::Fail);
    }
    // h= dans un sceau, cv= faux
    for (from, to) in [("cv=pass;", "cv=pass; h=from;"), ("cv=pass;", "cv=none;")] {
        let odd = message.replacen(from, to, 1);
        assert_eq!(verify(&resolver, &odd).await.result, ArcResult::Fail);
    }
}

#[tokio::test]
async fn scellement_puis_verification() {
    let first = rsa_identity("liste.test", "arc");
    let second = rsa_identity("relais.test", "arc");
    let mut resolver = StaticResolver::new();
    publish(&mut resolver, &first);
    publish(&mut resolver, &second);

    // Première instance : cv=none
    let (sealed, outcome) = forward(MESSAGE, &our_results("none"), &first);
    assert!(matches!(
        outcome,
        SealOutcome::Sealed {
            cv: ArcResult::None,
            ..
        }
    ));
    assert!(sealed.starts_with("ARC-Seal: i=1; a=rsa-sha256; d=liste.test; s=arc;"));
    assert!(sealed.contains("ARC-Authentication-Results: i=1; mx.lyxal.test;\r\n\tspf=pass"));
    let output = verify(&resolver, &sealed).await;
    assert_eq!(output.result, ArcResult::Pass);
    assert_eq!(output.instances, 1);

    // Deuxième instance sur une chaîne réussie : cv=pass
    let (resealed, outcome) = forward(&sealed, &our_results("pass"), &second);
    assert!(matches!(
        outcome,
        SealOutcome::Sealed {
            cv: ArcResult::Pass,
            ..
        }
    ));
    let output = verify(&resolver, &resealed).await;
    assert_eq!(output.result, ArcResult::Pass);
    assert_eq!(output.instances, 2);
    assert_eq!(output.sealer.unwrap().domain, "relais.test");

    // Chaîne du corpus prolongée (troisième instance, clés des deux premières dans le DNS)
    let (mut corpus, message) = fixture(MAIL_AUTH_002);
    publish(&mut corpus, &first);
    let (extended, _) = forward(&message, &our_results("pass"), &first);
    let output = verify(&corpus, &extended).await;
    assert_eq!(output.result, ArcResult::Pass);
    assert_eq!(output.instances, 3);

    // Notre réception a vu une chaîne en échec : cv=fail, le sceau ne couvre que notre
    // instance ; la chaîne reste en échec et n'est plus prolongée
    let (failed, outcome) = forward(&message, &our_results("fail"), &first);
    assert!(matches!(
        outcome,
        SealOutcome::Sealed {
            cv: ArcResult::Fail,
            ..
        }
    ));
    assert_eq!(verify(&corpus, &failed).await.result, ArcResult::Fail);
    assert_eq!(
        forward(&failed, &our_results("fail"), &first).1,
        SealOutcome::Closed
    );
    // Sans notre Authentication-Results sur une chaîne reçue : cv=fail
    assert!(matches!(
        forward(&message, "", &first).1,
        SealOutcome::Sealed {
            cv: ArcResult::Fail,
            ..
        }
    ));
}

#[test]
fn limite_de_cinquante_instances() {
    let identity = rsa_identity("liste.test", "arc");
    let mut message = MESSAGE.to_string();
    message.insert_str(
        0,
        "ARC-Seal: i=50; a=rsa-sha256; d=x.test; s=s; cv=pass; b=AAAA\r\n",
    );
    assert_eq!(
        forward(&message, &our_results("pass"), &identity).1,
        SealOutcome::Limit
    );
    // Clé Ed25519 refusée : scellement en RSA seulement
    let ed = SigningIdentity {
        domain: "liste.test".to_string(),
        selector: "ed".to_string(),
        key: Arc::new(DkimSigningKey::Ed25519(
            Ed25519SigningKey::generate().unwrap(),
        )),
    };
    let headers = MessageHeaders::parse(MESSAGE.as_bytes()).unwrap();
    assert!(seal(&ed, &headers.fields, &[0; 32], HOST, NOW).is_err());
}

#[test]
fn derogation_dmarc() {
    let output = ArcOutput {
        result: ArcResult::Pass,
        instances: 2,
        sealer: Some(ArcSealer {
            domain: "liste.test".to_string(),
            selector: "arc".to_string(),
        }),
        sealer_dmarc_pass: vec!["example.org".to_string()],
    };
    let trusted = vec!["Liste.test".to_string()];
    assert_eq!(
        output.override_comment("example.org", &trusted).as_deref(),
        Some("arc=pass as[2].d=liste.test as[2].s=arc")
    );
    // Fermée par défaut, autre domaine, chaîne en échec
    assert_eq!(output.override_comment("example.org", &[]), None);
    assert_eq!(output.override_comment("autre.test", &trusted), None);
    let failed = ArcOutput {
        result: ArcResult::Fail,
        ..output.clone()
    };
    assert_eq!(failed.override_comment("example.org", &trusted), None);

    let dmarc = |result, policy| DmarcOutput {
        result,
        from_domain: "example.org".to_string(),
        record_domain: Some("example.org".to_string()),
        policy,
        percentage: 100,
        spf_aligned: false,
        dkim_aligned: false,
        record: None,
        local_override: None,
    };
    let mut outputs = vec![
        dmarc(DmarcResult::Fail, Some(DmarcPolicy::Reject)),
        dmarc(DmarcResult::Pass, Some(DmarcPolicy::Reject)),
        dmarc(DmarcResult::Fail, None),
    ];
    assert_eq!(apply_arc_override(&mut outputs, &output, &trusted), 1);
    assert!(outputs[0].local_override.is_some());
    assert_eq!(
        outputs[0].disposition(true, 0),
        crate::auth::DmarcDisposition::Accept
    );
    assert!(outputs[1].local_override.is_none() && outputs[2].local_override.is_none());
}

#[test]
fn resultats_du_scelleur() {
    let value = b" i=2; mx.liste.test; spf=fail smtp.mailfrom=x.test;\r\n\
        dmarc=pass (p=reject) header.from=Example.ORG; dmarc=fail header.from=autre.test";
    assert_eq!(dmarc_pass_domains(value), vec!["example.org".to_string()]);
    assert_eq!(results_instance(value), Some(2));
    assert_eq!(results_instance(b" mx.liste.test; none"), None);
    assert!(dmarc_pass_domains(b" i=1; x.test; dmarc=pass (non ferme").is_empty());
}
