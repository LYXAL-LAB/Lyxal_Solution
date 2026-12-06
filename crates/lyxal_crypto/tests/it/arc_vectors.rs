//! ARC (RFC 8617) : vecteurs publiés vérifiés avec les seules primitives DKIM (décision Q4 du
//! lot 7 du courrier : aucune primitive nouvelle).
//!
//! Le découpage des ensembles ARC et la lecture des balises sont écrits ici pour les tests
//! seulement : ils appartiennent aux crates du courrier. Vecteurs : `tests/fixtures/arc/`
//! (provenance : `SOURCES.md`, `tests/fixtures/README.md`).
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_crypto::{
    DkimAlgorithm, DkimBodyHasher, DkimCanonicalization, DkimHeaderCanonicalizer, DkimKeyType,
    DkimPublicKey,
};
use std::collections::HashMap;

use crate::dkim_vectors::{canonicalization, fixture, tags, Fixture, Header};

const MAIL_AUTH_001: &str = include_str!("../fixtures/arc/mail_auth/001.txt");
const MAIL_AUTH_002: &str = include_str!("../fixtures/arc/mail_auth/002.txt");

const AAR: &[u8] = b"ARC-Authentication-Results";
const AMS: &[u8] = b"ARC-Message-Signature";
const AS: &[u8] = b"ARC-Seal";

fn named(name: &[u8], wanted: &[u8]) -> bool {
    String::from_utf8_lossy(name)
        .trim()
        .eq_ignore_ascii_case(&String::from_utf8_lossy(wanted))
}

/// Instance `i=` en tête de la valeur d'un en-tête ARC.
fn instance(value: &[u8]) -> u32 {
    let text = String::from_utf8_lossy(value);
    let (_, rest) = text.split_once("i=").unwrap();
    rest.trim()
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

/// Ensembles ARC par instance : (AAR, AMS, AS).
fn sets(fixture: &Fixture) -> HashMap<u32, [Header; 3]> {
    let mut found: HashMap<u32, [Option<Header>; 3]> = HashMap::new();
    for header in &fixture.headers {
        let slot = [AAR, AMS, AS]
            .iter()
            .position(|wanted| named(&header.0, wanted));
        if let Some(slot) = slot {
            let entry = found.entry(instance(&header.1)).or_default();
            assert!(entry[slot].is_none(), "un en-tête de chaque sorte");
            entry[slot] = Some(header.clone());
        }
    }
    found
        .into_iter()
        .map(|(i, set)| (i, set.map(|header| header.unwrap())))
        .collect()
}

fn public_key(fixture: &Fixture, t: &HashMap<String, String>) -> DkimPublicKey {
    let record = tags(fixture.records[&format!("{}._domainkey.{}", t["s"], t["d"])].as_bytes());
    let key_type = match record.get("k").map(String::as_str) {
        None | Some("rsa") => DkimKeyType::Rsa,
        Some("ed25519") => DkimKeyType::Ed25519,
        Some(other) => panic!("unknown key type {other}"),
    };
    DkimPublicKey::from_record(key_type, &STANDARD.decode(&record["p"]).unwrap()).unwrap()
}

/// `ARC-Message-Signature` vérifiée comme une signature DKIM (RFC 8617 §5.2 étape 4).
fn verify_message_signature(fixture: &Fixture, ams: &Header) -> bool {
    let t = tags(&ams.1);
    let (header_c, body_c) = t["c"]
        .split_once('/')
        .unwrap_or((t["c"].as_str(), "simple"));
    let mut hasher = DkimBodyHasher::new(canonicalization(body_c), None);
    hasher.update(&fixture.body);
    assert_eq!(STANDARD.encode(hasher.finish().digest), t["bh"]);
    let mut available: Vec<&Header> = fixture.headers.iter().collect();
    let mut canonicalizer = DkimHeaderCanonicalizer::new(canonicalization(header_c));
    for wanted in t["h"].split(':') {
        if let Some(index) = available
            .iter()
            .rposition(|(name, _)| named(name, wanted.trim().as_bytes()))
        {
            let (name, value) = available.remove(index);
            canonicalizer.push_header(name, value).unwrap();
        }
    }
    let data = canonicalizer.finish(&ams.0, &ams.1).unwrap();
    let algorithm = DkimAlgorithm::from_tag(&t["a"]).unwrap();
    let signature = STANDARD.decode(&t["b"]).unwrap();
    public_key(fixture, &t)
        .verify(algorithm, &data, &signature)
        .unwrap()
}

/// `ARC-Seal` d'instance `i` (RFC 8617 §5.1.1) : ensembles 1 à `i` (AAR, AMS, AS) en
/// `relaxed`, le `b=` du sceau vérifié vidé.
fn verify_seal(fixture: &Fixture, sets: &HashMap<u32, [Header; 3]>, i: u32) -> bool {
    let mut canonicalizer = DkimHeaderCanonicalizer::new(DkimCanonicalization::Relaxed);
    for n in 1..=i {
        let [aar, ams, seal] = &sets[&n];
        canonicalizer.push_header(&aar.0, &aar.1).unwrap();
        canonicalizer.push_header(&ams.0, &ams.1).unwrap();
        if n < i {
            canonicalizer.push_header(&seal.0, &seal.1).unwrap();
        }
    }
    let seal = &sets[&i][2];
    let data = canonicalizer.finish(&seal.0, &seal.1).unwrap();
    let t = tags(&seal.1);
    let algorithm = DkimAlgorithm::from_tag(&t["a"]).unwrap();
    let signature = STANDARD.decode(&t["b"]).unwrap();
    public_key(fixture, &t)
        .verify(algorithm, &data, &signature)
        .unwrap()
}

/// Vérifie une chaîne complète : dernière AMS, puis chaque sceau de `n` à 1.
fn verify_chain(text: &str) -> u32 {
    let fixture = fixture(text);
    let sets = sets(&fixture);
    let n = u32::try_from(sets.len()).unwrap();
    assert!(
        (1..=n).all(|i| sets.contains_key(&i)),
        "instances continues"
    );
    assert!(verify_message_signature(&fixture, &sets[&n][1]));
    for i in (1..=n).rev() {
        let cv = &tags(&sets[&i][2].1)["cv"];
        assert_eq!(cv, if i == 1 { "none" } else { "pass" });
        assert!(verify_seal(&fixture, &sets, i), "sceau {i}");
    }
    n
}

#[test]
fn published_arc_chains_verify() {
    // mail-auth 001 : une instance scellée par Google (rsa-sha256) ; 002 : deux instances,
    // ed25519-sha256 puis rsa-sha256
    assert_eq!(verify_chain(MAIL_AUTH_001), 1);
    assert_eq!(verify_chain(MAIL_AUTH_002), 2);
}

#[test]
fn an_altered_seal_or_set_fails() {
    let fixture_text = MAIL_AUTH_002.replacen("cv=pass", "cv=none", 1);
    let altered = fixture(&fixture_text);
    let sets = sets(&altered);
    assert!(!verify_seal(&altered, &sets, 2));
    // Résultats d'authentification de l'instance 1 modifiés : les deux sceaux échouent
    let original = fixture(MAIL_AUTH_002);
    let mut sets = self::sets(&original);
    let aar = &mut sets.get_mut(&1).unwrap()[0];
    aar.1.extend_from_slice(b" x");
    assert!(!verify_seal(&original, &sets, 1));
    assert!(!verify_seal(&original, &sets, 2));
}
