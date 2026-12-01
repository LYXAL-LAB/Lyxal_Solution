//! Mesures à l'échelle du catalogue (plan §5.1, A1 bis), ignorées par défaut :
//! `cargo test -p lyxal_connect --release --test it scale -- --ignored --nocapture --test-threads 1`
//! (avec `LYXAL_SURREAL_WS_URL=ws://…` pour un serveur). Paquets synthétiques à opérations
//! déclarées : enregistrement et installation d'un paquet de 1 500 opérations (schéma d'entrée
//! commun, puis schémas distincts), 33 autres paquets enregistrés, recherche sur 51 000 lignes
//! d'opérations cherchables ; sur un serveur, paquet de taille maximale (3 000 opérations, près de
//! 16 Mio) installé en une requête WebSocket.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use lyxal_connect::models::{OperationSearchParams, PublishOrigin};
use lyxal_connect::{ConnectorPackage, DefinitionInstaller};
use serde_json::{json, Value};

use crate::support::{bench, bench_at, Bench};

/// Champs d'entrée d'une opération synthétique.
#[derive(Clone, Copy)]
enum Input {
    /// Un champ `limit`, le même pour toutes les opérations (définition commune).
    Shared,
    /// Cinq champs dont deux propres à l'opération (définitions distinctes, cas réaliste).
    Distinct,
    /// Vingt-six champs communs (paquet de près de 16 Mio).
    Wide,
}

fn input(kind: Input, i: usize) -> Value {
    let limit = json!({ "pipeline": [{ "rule": "integer", "options": { "min_value": 1, "max_value": 100 } }], "default": 20 });
    match kind {
        Input::Shared => json!({ "fields": { "limit": limit }, "unknown_keys": "reject" }),
        Input::Distinct => json!({ "fields": {
            "limit": limit,
            "cursor": { "pipeline": [{ "rule": "optional_string", "options": { "min_length": 1, "max_length": 500 } }] },
            format!("dossier_{i}"): { "pipeline": [{ "rule": "required_string", "options": { "min_length": 1, "max_length": 64 + i } }], "required": true },
            "email": { "pipeline": [{ "rule": "email", "options": { "max_length": 254 } }] },
            "status": { "pipeline": [{ "rule": "enum", "options": { "allowed": ["open", "paid", format!("state_{}", i % 7)], "case_sensitive": true } }] }
        }, "unknown_keys": "reject" }),
        Input::Wide => {
            let fields: serde_json::Map<String, Value> = (0..26)
                .map(|f| {
                    (
                        format!("champ_numero_{f}"),
                        json!({ "pipeline": [{ "rule": "enum", "options": { "allowed": ["valeur_alpha", "valeur_beta", "valeur_gamma", "valeur_delta"], "case_sensitive": true } }] }),
                    )
                })
                .collect();
            json!({ "fields": fields, "unknown_keys": "reject" })
        }
    }
}

/// Paquet synthétique `<id>` à la version `<major>.0.0` : `count` opérations déclarées réparties
/// en services de 50 opérations.
fn synthetic(id: &str, major: u32, count: usize, kind: Input) -> ConnectorPackage {
    let services = count.div_ceil(50);
    let header = json!({
        "id": id,
        "version": format!("{major}.0.0"),
        "labels": { "name": format!("connect.{id}.name"), "description": format!("connect.{id}.description") },
        "categories": ["developer_tools"],
        "hosts": { "exact": ["api.mesure.lyxal.test"], "suffixes": [] },
        "base_url": "https://api.mesure.lyxal.test/v1",
        "auth": [{ "kind": "bearer", "apply": "bearer" }],
        "services": (0..services).map(|s| json!({
            "id": format!("service_n{s}"),
            "labels": { "fr": format!("Service {s}"), "en": format!("Service {s}") }
        })).collect::<Vec<_>>(),
    });
    let mut files = BTreeMap::new();
    files.insert(
        "connector.json".to_string(),
        serde_json::to_string_pretty(&header).expect("en-tête"),
    );
    for s in 0..services {
        let operations: Vec<_> = (s * 50..((s + 1) * 50).min(count))
            .map(|i| {
                json!({
                    "id": format!("facture_liste_n{i}"),
                    "effect": "read",
                    "scopes": [],
                    "labels": { "fr": format!("Lister les factures du dossier {i}"), "en": format!("List invoices of folder {i}") },
                    "input": input(kind, i),
                    "http": { "method": "GET", "path": ["folders", format!("{i}"), "invoices"], "query": { "limit": "input.limit" } },
                    "pagination": { "style": "cursor_param", "param": "cursor", "next": "/next" },
                    "output": { "pointer": "/items" },
                    "errors": { "style": "http_status" },
                    "max_pages": 5
                })
            })
            .collect();
        files.insert(
            format!("services/service_n{s}.json"),
            serde_json::to_string(&json!({ "operations": operations })).expect("service"),
        );
    }
    ConnectorPackage::check(files, Some(id)).expect("paquet synthétique contrôlé")
}

async fn measure_bench() -> Bench {
    match std::env::var("LYXAL_SURREAL_WS_URL") {
        Ok(endpoint) => bench_at(&endpoint).await,
        Err(_) => bench().await,
    }
}

/// Enregistre puis installe un paquet ; durées des deux étapes.
async fn register_and_install(
    installer: &DefinitionInstaller,
    package: &ConnectorPackage,
) -> (Duration, Duration) {
    let started = Instant::now();
    installer
        .registry()
        .register(package, PublishOrigin::Release, None)
        .await
        .expect("enregistrement");
    let registered = started.elapsed();
    let started = Instant::now();
    installer
        .ensure_installed(&package.id, Some(package.major))
        .await
        .expect("installation")
        .expect("installé");
    (registered, started.elapsed())
}

#[tokio::test]
#[ignore = "mesure : --ignored --nocapture"]
async fn scale_install_and_search() {
    let bench = measure_bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());

    // Paquet de 1 500 opérations à schéma d'entrée commun : contrôle, enregistrement, installation
    let started = Instant::now();
    let package = synthetic("mesure_a", 0, 1_500, Input::Shared);
    println!(
        "paquet de 1 500 opérations : {} octets compressés, contrôle Rust {:?}",
        package.bundle().len(),
        started.elapsed()
    );
    let (registered, installed) = register_and_install(&installer, &package).await;
    println!("enregistrement au catalogue : {registered:?} ; installation : {installed:?}");

    // Même taille, cinq champs d'entrée dont deux propres à chaque opération
    let package = synthetic("mesure_b", 0, 1_500, Input::Distinct);
    let (registered, installed) = register_and_install(&installer, &package).await;
    println!(
        "schémas d'entrée distincts : enregistrement {registered:?} ; installation {installed:?}"
    );

    // 51 000 lignes cherchables : 32 connecteurs de 1 500 opérations, plus les deux premiers
    let started = Instant::now();
    let mut each = Vec::new();
    for c in 1..=32 {
        let package = synthetic(&format!("mesure_n{c}"), 0, 1_500, Input::Shared);
        let one = Instant::now();
        installer
            .registry()
            .register(&package, PublishOrigin::Release, None)
            .await
            .expect("enregistrement");
        each.push(one.elapsed());
    }
    println!(
        "enregistrement de 32 paquets de 1 500 opérations : {:?} (premier {:?}, dernier {:?}, plus long {:?})",
        started.elapsed(),
        each.first().copied().unwrap_or_default(),
        each.last().copied().unwrap_or_default(),
        each.iter().max().copied().unwrap_or_default()
    );
    let rows: Option<i64> = bench
        .client
        .query("RETURN count((SELECT id FROM connect_operation WHERE listed = true));")
        .await
        .expect("compte")
        .take(0)
        .expect("compte");
    println!("lignes cherchables : {rows:?}");
    let (registered, installed) =
        register_and_install(&installer, &synthetic("mesure_z", 0, 1_500, Input::Shared)).await;
    println!(
        "table pleine : enregistrement {registered:?} ; installation {installed:?} d'un paquet de 1 500 opérations"
    );

    let reader = bench.store.clone();
    for query in [
        "factures dossier 1234",
        "invoices",
        "lister",
        "mesure n17",
        "zzz introuvable",
    ] {
        let mut times = Vec::new();
        let mut found = 0;
        for _ in 0..3 {
            let started = Instant::now();
            found = reader
                .operation_search(OperationSearchParams {
                    query: query.into(),
                    limit: Some(50),
                    ..Default::default()
                })
                .await
                .expect("recherche")
                .items
                .len();
            times.push(started.elapsed());
        }
        println!("recherche « {query} » : {found} résultats en {times:?}");
    }
}

#[tokio::test]
#[ignore = "mesure : --ignored --nocapture (serveur : LYXAL_SURREAL_WS_URL)"]
async fn scale_largest_package() {
    let bench = measure_bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());
    let package = synthetic("mesure_max", 0, 3_000, Input::Wide);
    let operations = serde_json::to_string(&package.operations)
        .expect("opérations")
        .len();
    println!(
        "paquet de 3 000 opérations : {} octets compressés, {} octets d'opérations",
        package.bundle().len(),
        operations
    );
    let (registered, installed) = register_and_install(&installer, &package).await;
    println!("enregistrement {registered:?} ; installation {installed:?}");
}
