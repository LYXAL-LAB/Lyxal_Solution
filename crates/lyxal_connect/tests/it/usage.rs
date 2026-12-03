//! Mesures et compteurs d'utilisation (PR A6) : appels classés (réussi, refusé, en échec),
//! octets, mesures du nœud sans donnée personnelle, cumul écrit par lots dans `connect_usage`,
//! lu par `fn::connect_usage_list`, et dernière écriture du worker à l'arrêt.

use std::sync::Arc;
use std::time::Duration;

use lyxal_connect::models::{ConnectUuid, UsageFlushItem, UsageFlushParams, UsageListParams};
use lyxal_connect::{
    CallOutcome, ConnectMetrics, ConnectStore, StaticCredentials, UsageWorker, TEST_ECHO,
};
use lyxal_crypto::SecretString;
use lyxal_runtime::worker::{LyxalWorker, WorkerContext};
use lyxal_runtime::{CancellationToken, ModuleContext};
use serde_json::json;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::execute::{marie, world, TENANT};
use crate::provider::Reply;
use crate::support::{person, run};

fn list(tenant: &str) -> UsageListParams {
    UsageListParams {
        tenant: tenant.into(),
        ..Default::default()
    }
}

#[tokio::test]
async fn calls_are_measured_counted_and_written_in_batches() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton".to_string()).expect("secret")),
            json!({}),
        )
        .await;
    let request = |operation: &str| lyxal_connect::ExecuteRequest {
        tenant: TENANT.into(),
        connection: id.clone(),
        operation: operation.into(),
        input: json!({}),
        ..Default::default()
    };

    // Deux réussites, un échec chez le fournisseur, un refus de la préparation
    for _ in 0..2 {
        world
            .provider
            .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
        world
            .client
            .execute(&user, request("test_echo@0/ping"))
            .await
            .expect("appel");
    }
    world
        .provider
        .reply("/v1/ping", Reply::json(401, json!({})));
    let failed = world
        .client
        .execute(&user, request("test_echo@0/ping"))
        .await
        .expect_err("échec");
    assert_eq!(failed.code(), "CONNECT_REMOTE_AUTH_FAILED");
    let reader =
        ConnectStore::new(person(&world.bench.client, "lecteur", &["connect.catalog.read"]).await);
    world
        .client
        .execute(&reader, request("test_echo@0/ping"))
        .await
        .expect_err("refus");
    // Connexion invisible du lecteur : mesurée par code, jamais comptée pour l'organisation
    // (totaux ci-dessous : un seul refus)
    assert!(world
        .client
        .metrics()
        .snapshot()
        .calls_unprepared
        .contains_key("CONNECT_CONNECTION_NOT_FOUND"));
    // Connexion à réautoriser : refus de la préparation compté pour l'organisation
    run(
        &world.bench.client,
        &format!("UPDATE {id} SET state = 'reauth_required'"),
    )
    .await;
    let reauth = world
        .client
        .execute(&user, request("test_echo@0/ping"))
        .await
        .expect_err("refus");
    assert_eq!(reauth.code(), "CONNECT_REAUTH_REQUIRED");
    run(
        &world.bench.client,
        &format!("UPDATE {id} SET state = 'active'"),
    )
    .await;

    // Mesures du nœud : séries par opération et classe, refus avant préparation par code,
    // sans organisation ni connexion
    let snapshot = world.client.metrics().snapshot();
    let calls = |outcome: CallOutcome| {
        snapshot
            .calls
            .iter()
            .filter(|series| series.operation == "ping" && series.outcome == outcome)
            .map(|series| series.calls)
            .sum::<u64>()
    };
    assert_eq!(calls(CallOutcome::Succeeded), 2, "{snapshot:?}");
    assert_eq!(calls(CallOutcome::AuthFailed), 1, "{snapshot:?}");
    assert_eq!(
        snapshot.calls_unprepared.values().sum::<u64>(),
        2,
        "{snapshot:?}"
    );
    let rendered = serde_json::to_string(&snapshot).expect("mesures");
    assert!(!rendered.contains("alpha"), "{rendered}");
    assert!(!rendered.contains(&id), "{rendered}");
    let series = snapshot
        .calls
        .iter()
        .find(|series| series.outcome == CallOutcome::Succeeded)
        .expect("série");
    assert_eq!(series.connector, "test_echo");
    assert!(series.bytes_received > 0);

    // Cumul : écrit en un lot, rien en attente ensuite
    let ledger = world.client.metrics().ledger();
    assert!(ledger.pending() >= 1);
    let report = ledger.flush(&world.bench.store).await.expect("écriture");
    assert_eq!(report.batches, 1);
    assert_eq!(report.discarded, 0);
    assert_eq!(ledger.pending(), 0);
    assert_eq!(ledger.metrics().written, report.written);

    let usage = world
        .bench
        .store
        .usage_list(list(TENANT))
        .await
        .expect("lecture");
    assert_eq!(usage.totals.succeeded, 2, "{usage:?}");
    assert_eq!(usage.totals.failed, 1, "{usage:?}");
    assert_eq!(usage.totals.refused, 1, "{usage:?}");
    assert!(usage.totals.bytes_received > 0);
    assert!(usage.items.iter().all(|row| row.connector == "test_echo"));
    assert!(usage.items.iter().any(|row| row.service.is_empty()));

    // Une seconde écriture ajoute aux compteurs du jour
    world
        .provider
        .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
    world
        .client
        .execute(&user, request("test_echo@0/ping"))
        .await
        .expect("appel");
    ledger.flush(&world.bench.store).await.expect("écriture");
    let usage = world
        .bench
        .store
        .usage_list(list(TENANT))
        .await
        .expect("lecture");
    assert_eq!(usage.totals.succeeded, 3, "{usage:?}");
    assert_eq!(usage.total, usage.items.len() as i64);

    // Lecture refusée sans `connect.audit.read`
    assert!(user.usage_list(list(TENANT)).await.is_err());
}

#[tokio::test]
async fn the_worker_writes_the_ledger_on_shutdown() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton".to_string()).expect("secret")),
            json!({}),
        )
        .await;
    let metrics: ConnectMetrics = world.client.metrics().clone();
    let worker = Arc::new(
        UsageWorker::new(world.bench.store.clone(), &metrics)
            .expect("worker")
            .with_interval(Duration::from_secs(3600)),
    );
    let descriptor = worker.descriptor().clone();
    let token = CancellationToken::new();
    let context = WorkerContext::new(
        descriptor.module_id.clone(),
        descriptor.id.clone(),
        ModuleContext::new(descriptor.module_id.clone()),
        token.clone(),
    );
    let running = {
        let worker = worker.clone();
        tokio::spawn(async move { worker.run(context).await })
    };

    world
        .provider
        .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
    world.client.execute(&user, ping(&id)).await.expect("appel");
    assert_eq!(metrics.ledger().pending(), 1);

    // Arrêt : dernière écriture avant la fin du worker
    token.cancel();
    running.await.expect("tâche").expect("worker");
    assert_eq!(metrics.ledger().pending(), 0);
    let usage = world
        .bench
        .store
        .usage_list(list(TENANT))
        .await
        .expect("lecture");
    assert_eq!(usage.totals.succeeded, 1, "{usage:?}");

    // Requête encore servie pendant le drainage HTTP, après l'arrêt des modules : comptée, puis
    // écrite par la dernière écriture de l'hôte (après le drainage)
    world
        .provider
        .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
    world.client.execute(&user, ping(&id)).await.expect("appel");
    assert_eq!(metrics.ledger().pending(), 1);
    metrics
        .ledger()
        .flush(&world.bench.store)
        .await
        .expect("dernière écriture");
    assert_eq!(metrics.ledger().pending(), 0);
    let usage = world
        .bench
        .store
        .usage_list(list(TENANT))
        .await
        .expect("lecture");
    assert_eq!(usage.totals.succeeded, 2, "{usage:?}");
}

fn ping(connection: &str) -> lyxal_connect::ExecuteRequest {
    lyxal_connect::ExecuteRequest {
        tenant: TENANT.into(),
        connection: connection.into(),
        operation: "test_echo@0/ping".into(),
        input: json!({}),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_batch_kept_after_a_transport_failure_is_written_once() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton".to_string()).expect("secret")),
            json!({}),
        )
        .await;
    for _ in 0..3 {
        world
            .provider
            .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
        world.client.execute(&user, ping(&id)).await.expect("appel");
    }
    let ledger = world.client.metrics().ledger();

    // Panne de transport (client jamais connecté) : le lot est gardé tel quel, rien n'est perdu
    let unreachable = ConnectStore::new(Surreal::<Any>::init());
    assert!(ledger.flush(&unreachable).await.is_err());
    let metrics = ledger.metrics();
    assert_eq!(metrics.failures, 1);
    assert_eq!(metrics.unconfirmed_batches, 1);
    assert_eq!(ledger.pending(), 1);

    // Un appel de plus pendant la panne : cumulé à part, le lot gardé ne change pas
    world
        .provider
        .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
    world.client.execute(&user, ping(&id)).await.expect("appel");

    // Base revenue : le lot gardé puis le nouveau, chacun ajouté une fois
    let report = ledger.flush(&world.bench.store).await.expect("écriture");
    assert_eq!(report.batches, 2);
    assert_eq!(report.replayed, 0);
    assert_eq!(ledger.pending(), 0);
    assert_eq!(ledger.metrics().unconfirmed_batches, 0);
    let usage = world
        .bench
        .store
        .usage_list(list(TENANT))
        .await
        .expect("lecture");
    assert_eq!(usage.totals.succeeded, 4, "{usage:?}");

    // Réponse perdue : le même lot renvoyé n'ajoute rien (identifiant inscrit par la base)
    let params = UsageFlushParams {
        batch: ConnectUuid::new_v7(),
        items: vec![UsageFlushItem {
            tenant: TENANT.into(),
            connection: id.clone(),
            service: Some("echo".into()),
            day: usage.to,
            succeeded: 5,
            ..Default::default()
        }],
        language: None,
    };
    let first = world
        .bench
        .store
        .usage_flush(params.clone())
        .await
        .expect("lot");
    let again = world.bench.store.usage_flush(params).await.expect("lot");
    assert!(!first.replayed);
    assert!(again.replayed);
    assert_eq!(again.written, 0);
    let usage = world
        .bench
        .store
        .usage_list(list(TENANT))
        .await
        .expect("lecture");
    assert_eq!(usage.totals.succeeded, 9, "{usage:?}");
}
