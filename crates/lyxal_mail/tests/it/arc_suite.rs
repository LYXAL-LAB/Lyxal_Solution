// SPDX-License-Identifier: AGPL-3.0-only

//! Conformité hors ligne d'ARC (plan du lot 7, §15.3) : suite de validation publique de ValiMail
//! (<https://github.com/ValiMail/arc_test_suite>, commit
//! `f137dcb9d6d5baeef1310024ce9ccca94a9a92c8`, `tests/arc-draft-validation-tests.yml`, licence
//! MIT, « Copyright <2017> ValiMail Inc. », avis : `tests/fixtures/arc_test_suite/LICENSE.txt`),
//! convertie en JSON par `tests/fixtures/arc_test_suite/convert.py`, données sans changement.
//!
//! Chaque cas : message (fins de ligne CRLF), enregistrements TXT des clés servis par le
//! résolveur statique, résultat attendu `cv` (`Pass`, `Fail`, `None`) comparé à
//! [`ArcVerifier`]. Trois cas de la suite attendent une sortie vide (dernier sceau `cv=fail`) :
//! lus comme `fail` (RFC 8617 §5.2, étape 2). Écarts entre la suite (écrite pour le projet
//! draft-ietf-dmarc-arc-protocol) et la RFC 8617 : liste [`DIVERGENCES`], chacune justifiée ;
//! un écart corrigé par cette suite : `ams_fields_h_includes_as` (ARC-Seal couvert par le `h=`
//! d'une ARC-Message-Signature, interdit par RFC 8617 §4.1.2, accepté avant la correction). La
//! suite couvre ARC-Authentication-Results par chaque ARC-Message-Signature (usage du brouillon,
//! interdit aux signataires par la même section) : admis à la vérification.

use lyxal_mail::auth::{ArcResult, ArcVerifier, MessageHeaders};
use lyxal_mail::dns::StaticResolver;
use serde_json::Value;

/// Heure de la vérification : après tous les `t=` de la suite (2017-2018), aucun `x=`.
const NOW: u64 = 1_800_000_000;

/// Cas dont le résultat attendu par la suite diffère de la RFC 8617, avec la raison.
const DIVERGENCES: &[(&str, &str)] = &[
    (
        "ams_fields_c_na",
        "c= absent : la suite attend relaxed/relaxed (choix du brouillon et de dkimpy) ; \
         RFC 8617 §4.1.2 reprend la syntaxe de DKIM, dont la valeur par défaut est \
         simple/simple (RFC 6376 §3.5) : signature fausse sous cette lecture, chaîne en échec",
    ),
    (
        "ams_fields_h_empty",
        "h= vide : la suite l'accepte ; la grammaire de RFC 6376 §3.5 (sig-h-tag), reprise par \
         RFC 8617 §4.1.2, exige au moins un nom : signature mal formée, chaîne en échec",
    ),
];

fn result(expected: &str) -> ArcResult {
    match expected {
        "Pass" => ArcResult::Pass,
        "None" => ArcResult::None,
        // `Fail`, ou sortie vide du banc de la suite quand le dernier sceau porte `cv=fail`
        "Fail" | "" => ArcResult::Fail,
        other => panic!("résultat inconnu : {other}"),
    }
}

#[tokio::test]
async fn valimail_arc_validation_suite() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/arc_test_suite/validation.json"
    );
    let scenarios: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(path).expect("suite")).expect("JSON");
    let mut total = 0;
    let mut failures = Vec::new();
    for scenario in &scenarios {
        let mut resolver = StaticResolver::new();
        for (name, record) in scenario["txt_records"].as_object().expect("txt") {
            let record = record.as_str().expect("texte").replace(['\n', '\r'], "");
            resolver.set_txt(name, &[record.as_str()]);
        }
        let verifier = ArcVerifier::at(&resolver, NOW);
        for test in scenario["tests"].as_array().expect("cas") {
            total += 1;
            let name = test["name"].as_str().expect("nom");
            let message = test["message"]
                .as_str()
                .expect("message")
                .replace("\r\n", "\n")
                .replace('\n', "\r\n");
            let expected = result(test["cv"].as_str().expect("cv"));
            let got = match MessageHeaders::parse(message.as_bytes()) {
                Ok(headers) => verifier.verify_headers(&headers).await.result,
                // Message illisible : la chaîne ne peut être que refusée
                Err(_) => ArcResult::Fail,
            };
            let divergent = DIVERGENCES.iter().any(|(case, _)| *case == name);
            if (got == expected) == divergent {
                failures.push(format!(
                    "{} / {name} ({}) : attendu {expected:?}, obtenu {got:?}{}",
                    scenario["description"].as_str().unwrap_or(""),
                    test["description"].as_str().unwrap_or(""),
                    if divergent { " (écart déclaré)" } else { "" }
                ));
            }
        }
    }
    assert_eq!(total, 171, "nombre de cas de la suite");
    assert!(
        failures.is_empty(),
        "{} cas sur {total} en écart :\n{}",
        failures.len(),
        failures.join("\n")
    );
}
