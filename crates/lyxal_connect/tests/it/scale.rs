//! Mesures à l'échelle du catalogue (plan §5.1), ignorées par défaut :
//! `cargo test -p lyxal_connect --release --test it scale -- --ignored --nocapture`
//! (avec `LYXAL_SURREAL_WS_URL=ws://…` pour un serveur). Paquets synthétiques à opérations
//! déclarées : enregistrement et installation d'un paquet de 1 500 opérations, puis recherche
//! sur 50 000 lignes d'opérations cherchables.

use std::collections::BTreeMap;
use std::time::Instant;

use lyxal_connect::models::{OperationSearchParams, PublishOrigin};
use lyxal_connect::{ConnectorPackage, DefinitionInstaller};
use serde_json::json;

use crate::support::{bench, bench_at, Bench};

/// Paquet synthétique `<id>` à la version `<major>.0.0` : `count` opérations déclarées réparties
/// en services de 50 opérations.
fn synthetic(id: &str, major: u32, count: usize) -> ConnectorPackage {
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
                    "input": { "fields": {
                        "limit": { "pipeline": [{ "rule": "integer", "options": { "min_value": 1, "max_value": 100 } }], "default": 20 }
                    }, "unknown_keys": "reject" },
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
            serde_json::to_string_pretty(&json!({ "operations": operations })).expect("service"),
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

#[tokio::test]
#[ignore = "mesure : --ignored --nocapture"]
async fn scale_install_and_search() {
    let bench = measure_bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());

    // Paquet de 1 500 opérations : contrôle, enregistrement, installation
    let started = Instant::now();
    let package = synthetic("mesure_a", 0, 1_500);
    let checked = started.elapsed();
    println!(
        "paquet de 1 500 opérations : {} octets compressés, contrôle Rust {:?}",
        package.bundle().len(),
        checked
    );
    let started = Instant::now();
    installer
        .registry()
        .register(&package, PublishOrigin::Release, None)
        .await
        .expect("enregistrement");
    println!("enregistrement au catalogue : {:?}", started.elapsed());
    let started = Instant::now();
    installer
        .ensure_installed("mesure_a", Some(0))
        .await
        .expect("installation")
        .expect("installé");
    println!("installation : {:?}", started.elapsed());

    // 50 000 lignes cherchables : 33 connecteurs de 1 500 opérations, plus le premier
    let started = Instant::now();
    for c in 1..=33 {
        installer
            .registry()
            .register(
                &synthetic(&format!("mesure_n{c}"), 0, 1_500),
                PublishOrigin::Release,
                None,
            )
            .await
            .expect("enregistrement");
    }
    println!(
        "enregistrement de 33 paquets de 1 500 opérations : {:?}",
        started.elapsed()
    );
    let rows: Option<i64> = bench
        .client
        .query("RETURN count((SELECT id FROM connect_operation WHERE listed = true));")
        .await
        .expect("compte")
        .take(0)
        .expect("compte");
    println!("lignes cherchables : {rows:?}");

    let reader = bench.store.clone();
    for query in ["factures dossier 1234", "invoices", "zzz introuvable"] {
        let started = Instant::now();
        let found = reader
            .operation_search(OperationSearchParams {
                query: query.into(),
                limit: Some(50),
                ..Default::default()
            })
            .await
            .expect("recherche");
        println!(
            "recherche « {query} » : {} résultats en {:?}",
            found.items.len(),
            started.elapsed()
        );
    }
}
