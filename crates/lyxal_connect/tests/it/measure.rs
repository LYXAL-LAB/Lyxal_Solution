//! Mesure des allers-retours vers la base d'un appel d'opération (mesure des allers-retours) : durée médiane et
//! 99ᵉ centile de la préparation, de la lecture des identifiants, des fonctions de requête et de
//! réponse du connecteur, de l'appel HTTP (faux fournisseur local) et de l'appel entier.
//!
//! Lancée à la main (résultats notés dans le `README.md`) :
//!
//! ```text
//! cargo test -p lyxal_connect --test it measure -- --ignored --nocapture
//! LYXAL_SURREAL_WS_URL=ws://127.0.0.1:8000 cargo test -p lyxal_connect --test it measure -- --ignored --nocapture
//! ```
//!
//! Sans `LYXAL_SURREAL_WS_URL` : base embarquée (`mem://`) seulement.

use std::time::Duration;

use lyxal_connect::{CallTimings, ExecuteRequest, StaticCredentials, TEST_ECHO};
use lyxal_crypto::SecretString;
use serde_json::json;

use crate::execute::{marie, world_on, TENANT};
use crate::provider::Reply;
use crate::support::{bench, bench_at};

/// Appels mesurés (après 20 appels de mise en train).
const CALLS: usize = 300;

fn percentile(values: &mut [Duration], rank: f64) -> Duration {
    values.sort();
    let index = ((values.len() as f64 - 1.0) * rank).round() as usize;
    values[index]
}

fn line(label: &str, mut values: Vec<Duration>) -> String {
    let median = percentile(&mut values, 0.5);
    let p99 = percentile(&mut values, 0.99);
    format!(
        "{label:<28} médiane {:>8.3} ms   99e centile {:>8.3} ms",
        median.as_secs_f64() * 1000.0,
        p99.as_secs_f64() * 1000.0
    )
}

async fn measure(label: &str, bench: crate::support::Bench) {
    let world = world_on(bench, &[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton".into()).expect("secret")),
            json!({}),
        )
        .await;
    let mut timings: Vec<CallTimings> = Vec::new();
    let mut totals = Vec::new();
    for round in 0..CALLS + 20 {
        world.provider.reply(
            "/v1/ping",
            Reply::json(200, json!({ "account": "a-1" })).after(Duration::ZERO),
        );
        let started = std::time::Instant::now();
        let output = world
            .client
            .execute(
                &user,
                ExecuteRequest {
                    tenant: TENANT.into(),
                    connection: id.clone(),
                    operation: "test_echo@0/ping".into(),
                    input: json!({}),
                    ..Default::default()
                },
            )
            .await
            .expect("appel");
        if round >= 20 {
            totals.push(started.elapsed());
            timings.push(output.timings);
        }
    }
    let pick = |f: fn(&CallTimings) -> Duration| timings.iter().map(f).collect::<Vec<_>>();
    let database: Vec<Duration> = timings
        .iter()
        .map(|t| t.prepare + t.credentials + t.request_functions + t.response_functions)
        .collect();
    println!("--- {label} : {CALLS} appels de test_echo@0/ping (clé Bearer) ---");
    println!("{}", line("préparation", pick(|t| t.prepare)));
    println!(
        "{}",
        line("identifiants (coffre-fort)", pick(|t| t.credentials))
    );
    println!(
        "{}",
        line("fonction de requête", pick(|t| t.request_functions))
    );
    println!(
        "{}",
        line("fonction de réponse", pick(|t| t.response_functions))
    );
    println!("{}", line("base, total", database));
    println!("{}", line("HTTP (faux fournisseur)", pick(|t| t.http)));
    println!("{}", line("appel entier", totals));
    println!(
        "allers-retours par appel : {:?}",
        timings.iter().map(|t| t.round_trips).max()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure manuelle (mesure des allers-retours), résultats dans le README"]
async fn measure_round_trips() {
    measure("base embarquée (mem://)", bench().await).await;
    if let Ok(endpoint) = std::env::var("LYXAL_SURREAL_WS_URL") {
        measure(&format!("serveur ({endpoint})"), bench_at(&endpoint).await).await;
    }
}
