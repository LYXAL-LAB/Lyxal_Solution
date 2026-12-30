//! Reprise des suppressions chez le fournisseur restées en échec (PR A5, plan §5.5 et §15
//! point 4) contre le faux fournisseur : point d'arrivée retiré dont la suppression échoue
//! (reprise avec le jeton de la connexion), connexion supprimée dont le jeton est gardé jusqu'à
//! la fin des reprises puis révoqué et détruit par la tâche `connect.purge` (handler complet),
//! réservation concurrente (un seul essai), abandon à l'échéance (événement).

use lyxal_connect::models::ConnectRecordId;
use lyxal_connect::{PurgeHandler, RateLimits, StaticCredentials, WebhookRequest, TEST_ECHO};
use lyxal_crypto::SecretString;
use lyxal_outbound::CancellationToken;
use lyxal_scheduler::models::SchedulerValue;
use lyxal_scheduler::{RunContext, TaskHandler};
use lyxal_surreal::{Datetime, ToSql};
use serde_json::{json, Value};

use crate::execute::{world, World, TENANT};
use crate::provider::Reply;
use crate::support::{run, value};
use crate::webhook::{hooks, wanda, Hooks};

pub fn context() -> RunContext {
    RunContext {
        run: ConnectRecordId::new("scheduler_run", "essai"),
        tenant: None,
        schedule: None,
        scheduled_for: Datetime::now(),
        attempt: 1,
        max_attempts: 3,
        args: SchedulerValue::Object(Default::default()),
        cancellation: CancellationToken::new(),
    }
}

/// Exécution de la tâche `connect.purge` (handler complet) ; rend son résultat.
async fn purge(world: &World, hooks: &Hooks) -> Value {
    let handler = PurgeHandler::new(
        hooks.webhooks.clone(),
        world.connections().with_webhooks(hooks.webhooks.clone()),
        world.bench.store.clone(),
        "nœud-a",
    );
    handler
        .run(context())
        .await
        .unwrap_or_else(|failure| panic!("purge : {}", failure.code))
        .result
        .expect("résultat")
        .into_json_value()
}

/// Reprises rendues dues.
async fn due(world: &World) {
    run(
        &world.bench.client,
        "UPDATE connect_remote_cleanup SET next_attempt_at = time::now() - 1s;",
    )
    .await;
}

async fn count(world: &World, query: &str) -> i64 {
    value(&world.bench.client, &format!("RETURN count({query});")).await
}

#[tokio::test]
async fn a_failed_deletion_at_connection_removal_keeps_the_token_until_the_retries_end() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("partie", "test_echo", &["echo:read"], "jeton-partie")
        .await;
    world.provider.reply(
        "/v1/subscriptions",
        Reply::json(
            201,
            json!({ "id": "abo-1", "expirationDateTime": "2099-01-01T00:00:00Z" }),
        ),
    );
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "graph".into(),
                ..Default::default()
            },
        )
        .await
        .expect("abonnement");
    let webhook = created.webhook.id.to_sql();
    let signing = format!(
        "SELECT id FROM secrets_secret WHERE string::starts_with(path, 'connect/webhooks/{}/')",
        webhook.trim_start_matches("connect_webhook:")
    );
    let token =
        "SELECT id FROM secrets_secret WHERE path = 'connect/connections/partie/credentials'";
    let revocations =
        "SELECT id FROM connect_audit WHERE event.action = 'connection.remote_revoke'";

    // Suppression refusée par le fournisseur : reprise ouverte, jeton gardé (ni révocation ni
    // destruction), secret de signature du point détruit aussitôt
    world.provider.reply(
        "/v1/subscriptions/abo-1",
        Reply::json(503, json!({ "error": { "code": "indisponible" } })),
    );
    let connections = world.connections().with_webhooks(hooks.webhooks.clone());
    let deleted = connections
        .delete(&user, &connection)
        .await
        .expect("suppression");
    assert!(deleted.secret_destroyed_at.is_none());
    assert!(deleted.cleanup_until.is_some());
    assert_eq!(count(&world, token).await, 1, "jeton gardé");
    assert_eq!(
        count(&world, &signing).await,
        0,
        "secret de signature détruit"
    );
    assert_eq!(count(&world, revocations).await, 0, "aucune révocation");
    assert_eq!(
        count(&world, "SELECT id FROM connect_remote_cleanup").await,
        1
    );
    // Suppression rejouée pendant la garde : rien de plus (ni révocation ni destruction)
    let replayed = connections
        .delete(&user, &connection)
        .await
        .expect("suppression rejouée");
    assert!(replayed.secret_destroyed_at.is_none());
    assert_eq!(count(&world, revocations).await, 0);

    // Purge avant le recul : rien de dû ; la connexion reste gardée
    let early = purge(&world, &hooks).await;
    assert_eq!(early["cleanups_removed"], 0);
    assert_eq!(early["connections_finished"], 0);
    assert_eq!(count(&world, token).await, 1);

    // Reprise en échec : comptée, jeton toujours gardé
    due(&world).await;
    world.provider.reply(
        "/v1/subscriptions/abo-1",
        Reply::json(503, json!({ "error": { "code": "indisponible" } })),
    );
    let failed = purge(&world, &hooks).await;
    assert_eq!(failed["cleanups_failed"], 1);
    assert_eq!(failed["connections_finished"], 0);
    let attempts: i64 = value(
        &world.bench.client,
        "RETURN (SELECT VALUE attempts FROM connect_remote_cleanup)[0];",
    )
    .await;
    assert_eq!(attempts, 2);
    assert_eq!(count(&world, token).await, 1);

    // Reprise réussie avec le jeton gardé : abonnement supprimé, puis révocation au mieux et
    // destruction du jeton dans la même purge
    due(&world).await;
    let done = purge(&world, &hooks).await;
    assert_eq!(done["cleanups_removed"], 1);
    assert_eq!(done["connections_finished"], 1);
    let deletes = world.provider.received("/v1/subscriptions/abo-1");
    assert_eq!(deletes.len(), 3);
    assert!(deletes.iter().all(|seen| seen.method == "DELETE"));
    assert_eq!(
        deletes[2].header("authorization"),
        Some("Bearer jeton-partie")
    );
    assert_eq!(count(&world, token).await, 0, "jeton détruit");
    assert_eq!(count(&world, revocations).await, 1, "révocation tentée");
    let destroyed: bool = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE secret_destroyed_at IS NOT NONE AND cleanup_until IS NONE FROM ONLY {connection});"),
    )
    .await;
    assert!(destroyed);
    assert_eq!(
        count(&world, "SELECT id FROM connect_remote_cleanup").await,
        0
    );
}

#[tokio::test]
async fn an_endpoint_whose_deletion_failed_is_retried_with_the_connection_token() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton-echo".into()).expect("secret")),
            json!({}),
        )
        .await;
    world.provider.reply(
        "/v1/lists/commandes/watch",
        Reply::json(
            200,
            json!({ "id": "canal-1", "resourceId": "ressource-1", "expiration": "4102444800000" }),
        ),
    );
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "watch".into(),
                config: Some(json!({ "list": "commandes" })),
                ..Default::default()
            },
        )
        .await
        .expect("canal");
    let webhook = created.webhook.id.to_sql();
    world
        .provider
        .reply("/v1/channels/stop", Reply::json(500, json!({})));
    let deleted = hooks
        .webhooks
        .delete(&user, &webhook)
        .await
        .expect("retrait");
    assert!(
        deleted.secret_destroyed_at.is_some(),
        "secret détruit aussitôt"
    );
    let pending: lyxal_connect::models::ConnectValue = value(
        &world.bench.client,
        "SELECT subscription_id, subscription_resource, previous, attempts FROM connect_remote_cleanup;",
    )
    .await;
    assert_eq!(
        pending.into_json_value(),
        json!({ "subscription_id": "canal-1", "subscription_resource": "ressource-1", "previous": false, "attempts": 1 })
    );

    // Reprise : canal arrêté avec le jeton de la connexion (toujours active), reprise finie
    due(&world).await;
    let counts = hooks
        .webhooks
        .retry_remote_cleanups("nœud-a", None)
        .await
        .expect("reprise");
    assert_eq!((counts.removed, counts.failed, counts.fenced), (1, 0, 0));
    assert!(
        counts.released.is_empty(),
        "connexion active : rien à finir"
    );
    let stops = world.provider.received("/v1/channels/stop");
    assert_eq!(stops.len(), 2);
    assert_eq!(stops[1].header("authorization"), Some("Bearer jeton-echo"));
    assert_eq!(
        stops[1].json(),
        json!({ "id": "canal-1", "resourceId": "ressource-1" })
    );
    assert_eq!(
        count(&world, "SELECT id FROM connect_remote_cleanup").await,
        0
    );
    assert_eq!(hooks.receiver.stats().counts().remote_deleted, 1);
}

#[tokio::test]
async fn concurrent_purges_retry_a_deletion_once() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton-echo".into()).expect("secret")),
            json!({}),
        )
        .await;
    world.provider.reply(
        "/v1/webhook_endpoints",
        Reply::json(200, json!({ "id": "we_1", "secret": "whsec_essai" })),
    );
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection),
                trigger: "payments".into(),
                ..Default::default()
            },
        )
        .await
        .expect("point Stripe");
    world
        .provider
        .reply("/v1/webhook_endpoints/we_1", Reply::json(500, json!({})));
    hooks
        .webhooks
        .delete(&user, &created.webhook.id.to_sql())
        .await
        .expect("retrait");
    due(&world).await;
    // Réponse lente : la seconde passe trouve la reprise réservée par la première
    world.provider.reply(
        "/v1/webhook_endpoints/we_1",
        Reply::json(200, json!({ "deleted": true })).after(std::time::Duration::from_millis(300)),
    );
    let (first, second) = tokio::join!(
        hooks.webhooks.retry_remote_cleanups("nœud-a", None),
        hooks.webhooks.retry_remote_cleanups("nœud-b", None)
    );
    let (first, second) = (first.expect("nœud a"), second.expect("nœud b"));
    assert_eq!(first.removed + second.removed, 1);
    assert_eq!(
        world.provider.received("/v1/webhook_endpoints/we_1").len(),
        2
    );
}

#[tokio::test]
async fn a_retry_past_its_deadline_is_abandoned_with_an_event() {
    let world = world(&[TEST_ECHO]).await;
    let hooks = hooks(&world, RateLimits::default());
    let user = wanda(&world).await;
    let connection = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton-echo".into()).expect("secret")),
            json!({}),
        )
        .await;
    run(
        &world.bench.client,
        &format!(
            "CREATE connect_webhook:ancien CONTENT {{ tenant: {TENANT}, connection: {connection}, connector: 'test_echo', major: 0, trigger: 'watch', kind: 'webhook_subscription', verification: 'shared_token', key_hash: string::repeat('5', 64), config: {{ list: 'x' }}, secret_path: 'connect/webhooks/ancien/signing_secret', subscription_id: 'canal-z', state: 'deleted', created_by: 'auth_identity:wanda' }};
             CREATE connect_remote_cleanup:echue CONTENT {{ tenant: {TENANT}, connection: {connection}, webhook: connect_webhook:ancien, connector: 'test_echo', major: 0, trigger: 'watch', subscription: 'google_watch', trigger_data: {{ id: 'watch', subscription: 'google_watch', subscription_options: {{ stop_path: ['channels', 'stop'] }} }}, subscription_id: 'canal-z', attempts: 9, next_attempt_at: time::now(), deadline: time::now() - 1s, last_code: 'CONNECT_REMOTE_UNAVAILABLE' }};"
        ),
    )
    .await;
    let result = purge(&world, &hooks).await;
    assert_eq!(result["cleanups_abandoned"], 1);
    assert!(
        world.provider.received("/v1/channels/stop").is_empty(),
        "aucun essai après l'échéance"
    );
    assert_eq!(
        count(&world, "SELECT id FROM connect_remote_cleanup").await,
        0
    );
    let payload: lyxal_connect::models::ConnectValue = value(
        &world.bench.client,
        "RETURN (SELECT VALUE payload FROM event_outbox WHERE event_type = 'connect.webhook.remote_cleanup_failed')[0];",
    )
    .await;
    let payload = payload.into_json_value();
    assert_eq!(payload["code"], "CONNECT_CLEANUP_EXHAUSTED");
    assert_eq!(payload["last_code"], "CONNECT_REMOTE_UNAVAILABLE");
    assert_eq!(payload["webhook"], "connect_webhook:ancien");
    assert!(
        !payload.to_string().contains("canal-z"),
        "sans identifiant chez le fournisseur"
    );
}

/// Régression (remarque de revue de la PR A5) : les reprises d'une passe étaient toutes réservées
/// d'avance avec la même échéance puis essayées en séquence ; un appel lent faisait échoir la
/// réservation des suivantes, dont l'issue était ensuite refusée (`CONNECT_CLEANUP_FENCED`) :
/// suppression réussie restée en attente, recul non avancé. Chaque reprise est désormais
/// réservée juste avant son appel. L'écoulement du bail est simulé pendant le premier appel
/// (lent) : toute réservation autre que la sienne est rendue échue.
#[tokio::test]
async fn a_slow_call_does_not_expire_the_reservation_of_the_next_retries() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton-echo".into()).expect("secret")),
            json!({}),
        )
        .await;
    let mut webhooks = Vec::new();
    for (list, channel) in [("commandes", "canal-1"), ("factures", "canal-2")] {
        world.provider.reply(
            &format!("/v1/lists/{list}/watch"),
            Reply::json(
                200,
                json!({ "id": channel, "resourceId": format!("ressource-{channel}"), "expiration": "4102444800000" }),
            ),
        );
        let created = hooks
            .webhooks
            .create(
                &user,
                WebhookRequest {
                    tenant: Some(TENANT.into()),
                    connection: Some(connection.clone()),
                    trigger: "watch".into(),
                    config: Some(json!({ "list": list })),
                    ..Default::default()
                },
            )
            .await
            .expect("canal");
        webhooks.push(created.webhook.id.to_sql());
    }
    for webhook in &webhooks {
        world
            .provider
            .reply("/v1/channels/stop", Reply::json(500, json!({})));
        hooks
            .webhooks
            .delete(&user, webhook)
            .await
            .expect("retrait");
    }
    assert_eq!(
        count(&world, "SELECT id FROM connect_remote_cleanup").await,
        2
    );
    // canal-1 d'abord (le plus ancien dû), arrêté lentement ; canal-2 ensuite
    run(
        &world.bench.client,
        "UPDATE connect_remote_cleanup SET next_attempt_at = time::now() - 2s WHERE subscription_id = 'canal-1';
         UPDATE connect_remote_cleanup SET next_attempt_at = time::now() - 1s WHERE subscription_id = 'canal-2';",
    )
    .await;
    world.provider.reply(
        "/v1/channels/stop",
        Reply::json(200, json!({})).after(std::time::Duration::from_millis(600)),
    );
    world
        .provider
        .reply("/v1/channels/stop", Reply::json(200, json!({})));
    let age = async {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        let waiting: i64 = value(
            &world.bench.client,
            "RETURN count(SELECT id FROM connect_remote_cleanup WHERE subscription_id = 'canal-2' AND claim_until IS NOT NONE);",
        )
        .await;
        run(
            &world.bench.client,
            "UPDATE connect_remote_cleanup SET claim_until = time::now() - 1s WHERE subscription_id != 'canal-1' AND claim_until IS NOT NONE;",
        )
        .await;
        waiting
    };
    let (counts, waiting) = tokio::join!(hooks.webhooks.retry_remote_cleanups("nœud-a", None), age);
    let counts = counts.expect("reprise");
    assert_eq!(
        waiting, 0,
        "reprise suivante non réservée pendant l'appel lent"
    );
    assert_eq!(
        (counts.removed, counts.failed, counts.fenced),
        (2, 0, 0),
        "les deux suppressions notées"
    );
    let stops = world.provider.received("/v1/channels/stop");
    assert_eq!(stops.len(), 4);
    assert_eq!(stops[2].json()["id"], "canal-1");
    assert_eq!(stops[3].json()["id"], "canal-2");
    assert_eq!(
        count(&world, "SELECT id FROM connect_remote_cleanup").await,
        0
    );
}
