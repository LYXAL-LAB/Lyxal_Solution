//! Déclencheurs par interrogation (PR 5) contre un faux fournisseur sur la boucle locale :
//! premier passage silencieux, nouveautés signalées une fois, curseur gardé, pagination suivie,
//! curseur refusé repris neuf, passe en échec comptée, réservation concurrente (une seule passe),
//! garde de génération, déduplication par horodatage de pages triées des plus récents aux plus
//! anciens, réservation au fur et à mesure, interrogation de l'historique Gmail, et suppression
//! d'une connexion qui supprime d'abord ses abonnements chez le fournisseur (décision du CTO).

use std::sync::Arc;
use std::time::Duration;

use lyxal_connect::models::{
    InboxListParams, PollClaimParams, PollCommitParams, TriggerListParams, TriggerSubscribeParams,
};
use lyxal_connect::{
    ConnectStore, PollHandler, RateLimits, StaticCredentials, Triggers, WebhookReceiver,
    WebhookRequest, WebhookStats, Webhooks, GOOGLE, MICROSOFT, STRIPE, TEST_ECHO, YUMAN,
};
use lyxal_crypto::SecretString;
use lyxal_outbound::CancellationToken;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{world, World, TENANT};
use crate::provider::Reply;
use crate::support::{person, run, value, values};

const CHANGES: &str = "/v1/lists/commandes/changes";

/// Session de Paul : gère les déclencheurs et utilise les connexions d'alpha.
async fn paul(world: &World) -> ConnectStore {
    let session = person(
        &world.bench.client,
        "paul",
        &[
            "connect.catalog.read",
            "connect.connection.read",
            "connect.connection.create",
            "connect.connection.use",
            "connect.connection.manage",
            "connect.webhook.manage",
        ],
    )
    .await;
    run(
        &world.bench.client,
        "RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:paul LIMIT 1)->auth_has_role->auth_role:organization_admin;",
    )
    .await;
    ConnectStore::new(session)
}

fn handler(world: &World, node: &str) -> PollHandler {
    PollHandler::new(world.client.clone(), world.bench.store.clone(), node)
}

async fn echo_connection(world: &World, user: &ConnectStore) -> String {
    world
        .static_connection(
            user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("jeton-echo".into()).expect("secret")),
            json!({}),
        )
        .await
}

async fn subscribe(user: &ConnectStore, connection: &str, trigger: &str, config: Value) -> String {
    Triggers::new(None)
        .subscribe(
            user,
            TriggerSubscribeParams {
                tenant: TENANT.into(),
                connection: connection.into(),
                trigger: trigger.into(),
                config: Some(lyxal_surreal::SurrealValue::into_value(config)),
                ..Default::default()
            },
        )
        .await
        .expect("abonnement")
        .id
        .to_sql()
}

/// Rend dus tous les abonnements d'interrogation.
async fn due(world: &World) {
    run(
        &world.bench.client,
        "UPDATE connect_poll_state SET next_run_at = time::now() - 1s;",
    )
    .await;
}

async fn inbox_keys(world: &World, poll: &str) -> Vec<String> {
    let mut keys: Vec<String> = world
        .bench
        .store
        .inbox_list(InboxListParams {
            tenant: Some(TENANT.into()),
            poll: Some(poll.into()),
            ..Default::default()
        })
        .await
        .expect("boîte d'arrivée")
        .items
        .into_iter()
        .map(|item| item.provider_event_id)
        .collect();
    keys.sort();
    keys
}

async fn events(world: &World, kind: &str) -> i64 {
    value(
        &world.bench.client,
        &format!("RETURN count(SELECT id FROM event_outbox WHERE event_type = '{kind}');"),
    )
    .await
}

fn changes(items: &[&str], cursor: Option<&str>, next_page: Option<&str>) -> Reply {
    let mut body = json!({
        "changes": items.iter().map(|id| json!({ "id": id, "at": "2026-12-01T10:00:00Z", "kind": "created", "titre": format!("élément {id}") })).collect::<Vec<_>>(),
    });
    if let Some(cursor) = cursor {
        body["cursor"] = json!(cursor);
    }
    if let Some(next) = next_page {
        body["next_page"] = json!(next);
    }
    Reply::json(200, body)
}

#[tokio::test]
async fn the_first_pass_is_silent_then_new_items_are_reported_once() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let stop = CancellationToken::new();

    // Premier passage : curseur courant pris, l'existant n'est pas signalé
    world
        .provider
        .reply(CHANGES, changes(&["ancien"], Some("c1"), None));
    // Seconde lecture depuis ce curseur : l'existant rendu encore n'est pas signalé non plus
    world
        .provider
        .reply(CHANGES, changes(&["ancien", "borne"], Some("c1"), None));
    let first = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((first.claimed, first.done, first.emitted), (1, 1, 0));
    let seen = world.provider.received(CHANGES);
    assert_eq!(seen.len(), 2);
    assert_eq!(
        seen[0].query,
        vec![("current".to_string(), "true".to_string())]
    );
    assert_eq!(seen[1].query, vec![("since".to_string(), "c1".to_string())]);
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-echo"));
    assert!(inbox_keys(&world, &poll).await.is_empty());

    // Pas encore dû : rien
    let idle = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(idle.claimed, 0);
    assert_eq!(world.provider.received(CHANGES).len(), 2);

    // Passe suivante : depuis le curseur gardé ; nouveautés rangées une fois, lot signalé
    due(&world).await;
    world.provider.reply(
        CHANGES,
        changes(&["ancien", "borne", "b", "c"], Some("c2"), None),
    );
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(second.emitted, 2);
    let seen = world.provider.received(CHANGES);
    assert_eq!(seen[2].query, vec![("since".to_string(), "c1".to_string())]);
    assert_eq!(inbox_keys(&world, &poll).await, vec!["b", "c"]);
    assert_eq!(events(&world, "connect.trigger.items").await, 1);
    let payload: Vec<Value> = values(
        &world.bench.client,
        "SELECT VALUE payload FROM event_outbox WHERE event_type = 'connect.trigger.items';",
    )
    .await;
    let text = serde_json::to_string(&payload).expect("charge");
    assert!(!text.contains("élément"), "aucune donnée dans l'événement");
    assert!(!text.contains("jeton"), "aucun secret dans l'événement");

    // Mêmes éléments rendus de nouveau : rien de plus
    due(&world).await;
    world
        .provider
        .reply(CHANGES, changes(&["b", "c"], Some("c3"), None));
    let third = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(third.emitted, 0);
    assert_eq!(events(&world, "connect.trigger.items").await, 1);
    let cursor: Option<String> = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE cursor FROM ONLY {poll});"),
    )
    .await;
    assert_eq!(cursor.as_deref(), Some("c3"));
}

#[tokio::test]
async fn a_removed_secret_reaches_neither_the_inbox_nor_the_database() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let stop = CancellationToken::new();
    let page = |items: &[&str], cursor: &str, next: Option<&str>| {
        let mut body = json!({
            "changes": items.iter().map(|id| json!({
                "id": id, "at": "2026-12-01T10:00:00Z", "kind": "created",
                "titre": "témoin-visible",
                "access_code": "secret-a-retirer",
                "links": { "self": id, "download": "secret-a-retirer" }
            })).collect::<Vec<_>>(),
            "access_code": "secret-a-retirer",
            "cursor": cursor,
        });
        if let Some(next) = next {
            body["next_page"] = json!(next);
        }
        Reply::json(200, body)
    };
    world.provider.reply(CHANGES, page(&["ancien"], "c1", None));
    world.provider.reply(CHANGES, page(&["ancien"], "c1", None));
    handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");
    due(&world).await;
    // Deux pages : le retrait vaut aussi pour la suite
    world
        .provider
        .reply(CHANGES, page(&["x"], "c2", Some("p2")));
    world.provider.reply(CHANGES, page(&["y"], "c2", None));
    let pass = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(pass.emitted, 2);
    assert_eq!(inbox_keys(&world, &poll).await, vec!["x", "y"]);

    // Toute la base, table par table (boîte d'arrivée, journaux, événements, mesures)
    let tables: Vec<String> = values(
        &world.bench.client,
        "RETURN object::keys((INFO FOR DB).tables);",
    )
    .await;
    let mut kept = 0;
    for table in &tables {
        let rows: Vec<lyxal_surreal::Value> = values(
            &world.bench.client,
            &format!("SELECT * FROM type::table('{table}');"),
        )
        .await;
        let text = rows.iter().map(ToSql::to_sql).collect::<String>();
        assert!(!text.contains("secret-a-retirer"), "{table}");
        kept += text.matches("témoin-visible").count();
    }
    assert!(kept >= 2, "les données utiles sont gardées ({kept})");
}

#[tokio::test]
async fn pages_are_followed_and_the_cursor_kept_at_the_end_of_the_pass() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let stop = CancellationToken::new();
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");

    due(&world).await;
    world
        .provider
        .reply(CHANGES, changes(&["x"], Some("ignoré"), Some("p2")));
    world
        .provider
        .reply(CHANGES, changes(&["y"], Some("c2"), None));
    let pass = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((pass.done, pass.emitted), (1, 2));
    let seen = world.provider.received(CHANGES);
    assert_eq!(seen.len(), 4);
    let mut query = seen[3].query.clone();
    query.sort();
    assert_eq!(
        query,
        vec![
            ("page_token".to_string(), "p2".to_string()),
            ("since".to_string(), "c1".to_string())
        ]
    );
    assert_eq!(inbox_keys(&world, &poll).await, vec!["x", "y"]);
    // Deux pages, deux lots ; curseur de la dernière page seulement
    assert_eq!(events(&world, "connect.trigger.items").await, 2);
    let cursor: Option<String> = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE cursor FROM ONLY {poll});"),
    )
    .await;
    assert_eq!(cursor.as_deref(), Some("c2"));
    let finished: bool = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE page FROM ONLY {poll}) IS NONE;"),
    )
    .await;
    assert!(finished, "page suivante effacée à la fin de la passe");
}

#[tokio::test]
async fn a_cursor_refused_by_the_provider_is_taken_fresh_without_reporting() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let stop = CancellationToken::new();
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");

    due(&world).await;
    world
        .provider
        .reply(CHANGES, Reply::json(410, json!({ "error": "gone" })));
    world
        .provider
        .reply(CHANGES, changes(&["a", "b"], Some("neuf"), None));
    world
        .provider
        .reply(CHANGES, changes(&["a", "b"], Some("neuf"), None));
    let pass = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((pass.resets, pass.done, pass.emitted), (1, 1, 0));
    let seen = world.provider.received(CHANGES);
    assert_eq!(seen[2].query, vec![("since".to_string(), "c1".to_string())]);
    assert_eq!(
        seen[3].query,
        vec![("current".to_string(), "true".to_string())]
    );
    assert!(inbox_keys(&world, &poll).await.is_empty());
    assert_eq!(events(&world, "connect.trigger.cursor_reset").await, 1);
    let cursor: Option<String> = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE cursor FROM ONLY {poll});"),
    )
    .await;
    assert_eq!(cursor.as_deref(), Some("neuf"));
}

#[tokio::test]
async fn a_failing_pass_is_counted_and_delayed() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let stop = CancellationToken::new();
    world
        .provider
        .reply(CHANGES, Reply::json(403, json!({ "error": "interdit" })));
    let pass = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((pass.claimed, pass.failed), (1, 1));
    let listed = Triggers::new(None)
        .list(
            &user,
            TriggerListParams {
                tenant: TENANT.into(),
                ..Default::default()
            },
        )
        .await
        .expect("liste");
    assert_eq!(listed.items[0].failures, 1);
    assert_eq!(
        listed.items[0].last_error_code.as_deref(),
        Some("CONNECT_REMOTE_REJECTED")
    );
    assert!(!listed.items[0].primed);
    // Réponse hors contrat : comptée aussi
    due(&world).await;
    world.provider.reply(
        CHANGES,
        Reply::json(200, json!({ "changes": [{ "titre": "sans identifiant" }] })),
    );
    let pass = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(pass.failed, 1);
    let failures: i64 = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE failures FROM ONLY {poll});"),
    )
    .await;
    assert_eq!(failures, 2);
}

#[tokio::test]
async fn concurrent_passes_reserve_a_subscription_once() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    world.provider.reply(
        CHANGES,
        changes(&[], Some("c1"), None).after(Duration::from_millis(300)),
    );
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    let stop = CancellationToken::new();
    let (a, b) = (handler(&world, "nœud-a"), handler(&world, "nœud-b"));
    let (first, second) = tokio::join!(a.poll(None, &stop), b.poll(None, &stop));
    // Réservations au même instant : l'une prend l'abonnement, l'autre ne le voit plus dû (ou
    // perd la transaction en conflit) ; jamais deux passes
    let claimed = first.as_ref().map(|c| c.claimed).unwrap_or(0)
        + second.as_ref().map(|c| c.claimed).unwrap_or(0);
    assert_eq!(claimed, 1, "{first:?} {second:?}");
    assert_eq!(world.provider.received(CHANGES).len(), 2);
    // Passe lancée tout de suite pendant qu'une autre tourne : rien
    let busy = Arc::new(handler(&world, "nœud-c"));
    let poll: String = value(
        &world.bench.client,
        "RETURN <string> (SELECT VALUE id FROM connect_poll_state LIMIT 1)[0];",
    )
    .await;
    run(
        &world.bench.client,
        &format!("UPDATE {poll} SET claim_until = time::now() + 1m;"),
    )
    .await;
    let skipped = busy.poll(Some(poll), &stop).await.expect("passe");
    assert_eq!(skipped.claimed, 0);
}

#[tokio::test]
async fn a_stale_generation_cannot_commit() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let store = &world.bench.store;
    let first = store
        .poll_claim(PollClaimParams {
            node: "nœud-a".into(),
            ..Default::default()
        })
        .await
        .expect("réservation");
    assert_eq!(first.items.len(), 1);
    // Réservation échue (nœud a figé), reprise par le nœud b
    run(
        &world.bench.client,
        &format!("UPDATE {poll} SET claim_until = time::now() - 1s;"),
    )
    .await;
    let second = store
        .poll_claim(PollClaimParams {
            node: "nœud-b".into(),
            ..Default::default()
        })
        .await
        .expect("réservation");
    assert_eq!(second.items[0].generation, first.items[0].generation + 1);
    let stale = store
        .poll_commit(PollCommitParams {
            poll: poll.clone(),
            generation: first.items[0].generation,
            cursor: Some("périmé".into()),
            ..Default::default()
        })
        .await
        .expect_err("génération dépassée");
    assert!(lyxal_connect::ConnectError::from(stale).is_code("CONNECT_POLL_FENCED"));
    store
        .poll_commit(PollCommitParams {
            poll: poll.clone(),
            generation: second.items[0].generation,
            cursor: Some("c1".into()),
            ..Default::default()
        })
        .await
        .expect("génération courante");
    let cursor: Option<String> = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE cursor FROM ONLY {poll});"),
    )
    .await;
    assert_eq!(cursor.as_deref(), Some("c1"));
}

#[tokio::test]
async fn gmail_history_is_polled_from_the_profile_history_id() {
    let world = world(&[GOOGLE]).await;
    let user = paul(&world).await;
    let connection = world
        .oauth_connection(
            "gmail",
            "google",
            &["https://www.googleapis.com/auth/gmail.readonly"],
            "jeton-gmail",
        )
        .await;
    let poll = subscribe(&user, &connection, "gmail_messages", json!({})).await;
    let stop = CancellationToken::new();
    world.provider.reply(
        "/gmail/v1/users/me/profile",
        Reply::json(
            200,
            json!({ "emailAddress": "marie@dupont.test", "historyId": "1000" }),
        ),
    );
    world.provider.reply(
        "/gmail/v1/users/me/history",
        Reply::json(200, json!({ "historyId": "1000" })),
    );
    let first = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((first.done, first.emitted), (1, 0));
    assert_eq!(
        world.provider.received("/gmail/v1/users/me/profile")[0].header("authorization"),
        Some("Bearer jeton-gmail")
    );

    due(&world).await;
    world.provider.reply(
        "/gmail/v1/users/me/history",
        Reply::json(
            200,
            json!({
                "history": [
                    { "id": "1001", "messagesAdded": [{ "message": { "id": "m1", "threadId": "t1", "labelIds": ["INBOX"] } }] },
                    { "id": "1002", "messagesAdded": [{ "message": { "id": "m2", "threadId": "t2", "labelIds": ["INBOX"] } }] }
                ],
                "historyId": "1002"
            }),
        ),
    );
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(second.emitted, 2);
    let request = &world.provider.received("/gmail/v1/users/me/history")[1];
    let mut query = request.query.clone();
    query.sort();
    assert_eq!(
        query,
        vec![
            ("historyTypes".to_string(), "messageAdded".to_string()),
            ("labelId".to_string(), "INBOX".to_string()),
            ("maxResults".to_string(), "100".to_string()),
            ("startHistoryId".to_string(), "1000".to_string()),
        ]
    );
    assert_eq!(inbox_keys(&world, &poll).await, vec!["m1", "m2"]);

    // Historique trop ancien (404) : curseur repris par le profil, rien de signalé
    due(&world).await;
    world.provider.reply(
        "/gmail/v1/users/me/history",
        Reply::json(
            404,
            json!({ "error": { "code": 404, "status": "NOT_FOUND" } }),
        ),
    );
    world.provider.reply(
        "/gmail/v1/users/me/profile",
        Reply::json(200, json!({ "historyId": "5000" })),
    );
    world.provider.reply(
        "/gmail/v1/users/me/history",
        Reply::json(200, json!({ "historyId": "5000" })),
    );
    let third = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((third.resets, third.emitted), (1, 0));
    let cursor: Option<String> = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE cursor FROM ONLY {poll});"),
    )
    .await;
    assert_eq!(cursor.as_deref(), Some("5000"));
}

#[tokio::test]
async fn deleting_a_connection_removes_its_provider_subscriptions_first() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let receiver = Arc::new(WebhookReceiver::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        RateLimits::default(),
        Arc::new(WebhookStats::new()),
    ));
    let webhooks = Webhooks::new(
        world.bench.store.clone(),
        world.vault.clone(),
        world.secrets.clone(),
        Some(world.client.clone()),
        Some("https://console.lyxal.test".to_string()),
    )
    .with_receiver(receiver.clone());
    let connection = echo_connection(&world, &user).await;
    let expiration = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("horloge")
        .as_secs()
        + 86400)
        * 1000;
    world.provider.reply(
        "/v1/lists/commandes/watch",
        Reply::json(
            200,
            json!({ "id": "canal-1", "resourceId": "ressource-1", "expiration": expiration.to_string() }),
        ),
    );
    let created = webhooks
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
    assert_eq!(created.webhook.subscription_id.as_deref(), Some("canal-1"));
    subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;

    // Le fournisseur refuse d'abord l'arrêt : échec journalisé, compté et confié aux reprises,
    // jamais bloquant ; le jeton est gardé pour la reprise (plan §5.5)
    world.provider.reply(
        "/v1/channels/stop",
        Reply::json(500, json!({ "error": "indisponible" })),
    );
    let connections = world.connections().with_webhooks(webhooks.clone());
    let deleted = connections
        .delete(&user, &connection)
        .await
        .expect("suppression");
    assert!(
        deleted.secret_destroyed_at.is_none() && deleted.cleanup_until.is_some(),
        "jeton gardé tant que la suppression chez le fournisseur reste à reprendre"
    );
    let stops = world.provider.received("/v1/channels/stop");
    assert_eq!(stops.len(), 1, "abonnement supprimé chez le fournisseur");
    // L'arrêt est parti avec le jeton encore en place : avant la destruction des secrets
    assert_eq!(stops[0].header("authorization"), Some("Bearer jeton-echo"));
    assert_eq!(stops[0].json()["id"], "canal-1");
    assert_eq!(stops[0].json()["resourceId"], "ressource-1");
    assert_eq!(receiver.stats().counts().remote_delete_failed, 1);
    let polls: i64 = value(
        &world.bench.client,
        &format!(
            "RETURN count(SELECT id FROM connect_poll_state WHERE connection = {connection});"
        ),
    )
    .await;
    assert_eq!(polls, 0, "abonnements d'interrogation supprimés");
    let journal: Vec<String> = values(
        &world.bench.client,
        "SELECT VALUE event.outcome FROM connect_audit WHERE event.action = 'webhook.remote_delete';",
    )
    .await;
    assert_eq!(journal, vec!["failure".to_string()]);

    // Reprise par la purge avec le jeton gardé : canal arrêté, puis connexion finie (secrets
    // détruits)
    run(
        &world.bench.client,
        "UPDATE connect_remote_cleanup SET next_attempt_at = time::now() - 1s;",
    )
    .await;
    let counts = webhooks
        .retry_remote_cleanups("nœud-a", None)
        .await
        .expect("reprise");
    assert_eq!(counts.removed, 1);
    assert_eq!(counts.released, vec![connection.clone()]);
    let retried = world.provider.received("/v1/channels/stop");
    assert_eq!(retried.len(), 2);
    assert_eq!(
        retried[1].header("authorization"),
        Some("Bearer jeton-echo")
    );
    assert_eq!(retried[1].json()["id"], "canal-1");
    assert_eq!(retried[1].json()["resourceId"], "ressource-1");
    let finished = connections
        .finish_held(&connection)
        .await
        .expect("fin de la connexion");
    assert!(
        finished.secret_destroyed_at.is_some(),
        "secrets détruits ensuite"
    );
}

#[tokio::test]
async fn a_removed_subscription_is_recorded_when_the_provider_accepts() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let receiver = Arc::new(WebhookReceiver::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        RateLimits::default(),
        Arc::new(WebhookStats::new()),
    ));
    let webhooks = Webhooks::new(
        world.bench.store.clone(),
        world.vault.clone(),
        world.secrets.clone(),
        Some(world.client.clone()),
        Some("https://console.lyxal.test".to_string()),
    )
    .with_receiver(receiver.clone());
    let connection = echo_connection(&world, &user).await;
    world.provider.reply(
        "/v1/subscriptions",
        Reply::json(
            201,
            json!({ "id": "abonnement-1", "expirationDateTime": "2099-01-01T00:00:00Z" }),
        ),
    );
    let created = webhooks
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
    assert_eq!(
        created.webhook.subscription_id.as_deref(),
        Some("abonnement-1")
    );
    world.provider.reply(
        "/v1/subscriptions/abonnement-1",
        Reply::json(204, Value::Null),
    );
    world
        .connections()
        .with_webhooks(webhooks)
        .delete(&user, &connection)
        .await
        .expect("suppression");
    let removed = world.provider.received("/v1/subscriptions/abonnement-1");
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].method, "DELETE");
    assert_eq!(receiver.stats().counts().remote_deleted, 1);
}

/// Page de changements horodatés (`(clé, horodatage)`).
fn stamped(items: &[(&str, &str)], cursor: Option<&str>, next_page: Option<&str>) -> Reply {
    let mut body = json!({
        "changes": items.iter().map(|(id, at)| json!({ "id": id, "at": at, "kind": "updated" })).collect::<Vec<_>>(),
    });
    if let Some(cursor) = cursor {
        body["cursor"] = json!(cursor);
    }
    if let Some(next) = next_page {
        body["next_page"] = json!(next);
    }
    Reply::json(200, body)
}

/// Repère et maximum de la passe en cours d'un abonnement (horodatages en texte).
async fn marks(world: &World, poll: &str) -> Vec<Option<String>> {
    values(
        &world.bench.client,
        &format!(
            "RETURN (SELECT VALUE [<string> high_water, IF pass_high_water IS NONE {{ NONE }} ELSE {{ <string> pass_high_water }}] FROM ONLY {poll});"
        ),
    )
    .await
}

#[tokio::test]
async fn timestamp_pages_sorted_newest_first_keep_older_unseen_items() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(&user, &connection, "recent", json!({ "list": "commandes" })).await;
    let stop = CancellationToken::new();
    // Premier passage : repère à 10 h
    world.provider.reply(
        CHANGES,
        stamped(&[("ancien", "2026-12-01T10:00:00Z")], Some("c1"), None),
    );
    world.provider.reply(
        CHANGES,
        stamped(&[("ancien", "2026-12-01T10:00:00Z")], Some("c1"), None),
    );
    handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");

    // Passe paginée des plus récents aux plus anciens, sur deux exécutions de la tâche :
    // page 1 (14 h, 13 h), pages vides jusqu'au plafond, puis page 11 (12 h, et 9 h, déjà
    // dépassé par la passe précédente)
    due(&world).await;
    world.provider.reply(
        CHANGES,
        stamped(
            &[
                ("r3", "2026-12-01T14:00:00Z"),
                ("r2", "2026-12-01T13:00:00Z"),
            ],
            None,
            Some("p2"),
        ),
    );
    for page in 3..=11 {
        world
            .provider
            .reply(CHANGES, stamped(&[], None, Some(&format!("p{page}"))));
    }
    world.provider.reply(
        CHANGES,
        stamped(
            &[
                ("r1", "2026-12-01T12:00:00Z"),
                ("r0", "2026-12-01T09:00:00Z"),
            ],
            Some("c2"),
            None,
        ),
    );
    let first = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    // Passe arrêtée au plafond : pas reprise dans la même exécution
    assert_eq!((first.claimed, first.done, first.emitted), (1, 1, 2));
    assert_eq!(
        world.provider.received(CHANGES).len(),
        2 + lyxal_connect::PAGES_PER_PASS as usize
    );
    assert_eq!(
        marks(&world, &poll).await,
        vec![
            Some("2026-12-01T10:00:00Z".to_string()),
            Some("2026-12-01T14:00:00Z".to_string())
        ],
        "repère fixe pendant la passe, maximum gardé à part"
    );

    // Exécution suivante : la page 11 garde r1 (plus ancien que la page 1, plus récent que la
    // passe précédente) et écarte r0
    let second = handler(&world, "nœud-b")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((second.claimed, second.emitted), (1, 1));
    assert_eq!(inbox_keys(&world, &poll).await, vec!["r1", "r2", "r3"]);
    assert_eq!(
        marks(&world, &poll).await,
        vec![Some("2026-12-01T14:00:00Z".to_string()), None],
        "maximum promu à la fin de la passe complète"
    );
}

#[tokio::test]
async fn subscriptions_are_reserved_one_at_a_time_just_before_their_pass() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let first = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let second = subscribe(&user, &connection, "changes", json!({ "list": "factures" })).await;
    let stop = CancellationToken::new();
    // Passes lentes : la réservation d'un abonnement ne court pas pendant la passe de l'autre
    world.provider.reply(
        CHANGES,
        changes(&[], Some("c1"), None).after(Duration::from_millis(300)),
    );
    world.provider.reply(
        "/v1/lists/factures/changes",
        changes(&[], Some("f1"), None).after(Duration::from_millis(300)),
    );
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    world
        .provider
        .reply("/v1/lists/factures/changes", changes(&[], Some("f1"), None));
    let counts = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((counts.claimed, counts.done, counts.fenced), (2, 2, 0));
    // Le second abonnement réservé est réservé après la fin de la passe du premier
    let reserved_after: bool = value(
        &world.bench.client,
        &format!(
            "RETURN (SELECT last_run_at FROM [{first}, {second}] ORDER BY last_run_at)[1].last_run_at >= (SELECT last_run_at, last_success_at FROM [{first}, {second}] ORDER BY last_run_at)[0].last_success_at;"
        ),
    )
    .await;
    assert!(reserved_after);
}

#[tokio::test]
async fn an_unsubscription_concurrent_with_a_claim_never_fails_on_a_conflict() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let triggers = Triggers::new(None);
    for round in 0..30 {
        let poll = subscribe(
            &user,
            &connection,
            "changes",
            json!({ "list": format!("commandes{round}") }),
        )
        .await;
        // Réservation de la passe (lancée tout de suite pour un abonnement neuf) pendant le
        // désabonnement : la suppression aboutit, jamais d'erreur de conflit de transaction
        let claim = world.bench.store.poll_claim(PollClaimParams {
            node: "nœud-a".into(),
            ..Default::default()
        });
        let removed = triggers.unsubscribe(&user, &poll);
        let (_, removed) = tokio::join!(claim, removed);
        let removed = removed.unwrap_or_else(|error| panic!("tour {round} : {error}"));
        assert_eq!(removed.id.to_sql(), poll);
    }
}

const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const MAIL_DELTA: &str = "/v1.0/me/mailFolders/inbox/messages/delta";

/// Curseur d'un abonnement d'interrogation.
async fn cursor_of(world: &World, poll: &str) -> Option<String> {
    value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE cursor FROM ONLY {poll});"),
    )
    .await
}

fn query_of(received: &crate::provider::Received) -> Vec<(String, String)> {
    let mut query = received.query.clone();
    query.sort();
    query
}

#[tokio::test]
async fn graph_mail_changes_follow_the_delta_link_and_restart_when_it_expires() {
    let world = world(&[MICROSOFT]).await;
    let user = paul(&world).await;
    let connection = world
        .oauth_connection("graphe", "microsoft", &["Mail.Read"], "jeton-graph")
        .await;
    let poll = subscribe(&user, &connection, "mail_changes", json!({})).await;
    let stop = CancellationToken::new();
    // Premier passage : synchronisation du dossier sur deux pages, rien de signalé
    world.provider.reply(
        MAIL_DELTA,
        Reply::json(
            200,
            json!({ "value": [{ "id": "m1", "changeKey": "k1" }], "@odata.nextLink": format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$skiptoken=s1") }),
        ),
    );
    world.provider.reply(
        MAIL_DELTA,
        Reply::json(
            200,
            json!({ "value": [{ "id": "m2", "changeKey": "k2" }], "@odata.deltaLink": format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$deltatoken=d1") }),
        ),
    );
    world.provider.reply(
        MAIL_DELTA,
        Reply::json(
            200,
            json!({ "value": [], "@odata.deltaLink": format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$deltatoken=d1") }),
        ),
    );
    let first = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");
    assert_eq!((first.done, first.emitted), (1, 0));
    let requests = world.provider.received(MAIL_DELTA);
    assert_eq!(requests.len(), 3);
    assert_eq!(
        requests[0].header("authorization"),
        Some("Bearer jeton-graph")
    );
    assert_eq!(requests[0].header("prefer"), Some("odata.maxpagesize=50"));
    assert!(requests[0].query.iter().any(|(name, _)| name == "$select"));
    assert_eq!(
        query_of(&requests[1]),
        vec![("$skiptoken".to_string(), "s1".to_string())]
    );
    assert_eq!(
        cursor_of(&world, &poll).await.as_deref(),
        Some(format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$deltatoken=d1").as_str())
    );

    // Passe suivante : le lien delta appelé tel quel ; message changé et message retiré signalés
    due(&world).await;
    world.provider.reply(
        MAIL_DELTA,
        Reply::json(
            200,
            json!({
                "value": [{ "id": "m3", "changeKey": "k3", "subject": "Devis" }, { "id": "m1", "@removed": { "reason": "deleted" } }],
                "@odata.deltaLink": format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$deltatoken=d2")
            }),
        ),
    );
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(second.emitted, 2);
    let requests = world.provider.received(MAIL_DELTA);
    assert_eq!(
        query_of(&requests[3]),
        vec![("$deltatoken".to_string(), "d1".to_string())]
    );
    assert_eq!(inbox_keys(&world, &poll).await.len(), 2);

    // Jeton d'état périmé (410) : synchronisation refaite sans rien signaler
    due(&world).await;
    world.provider.reply(
        MAIL_DELTA,
        Reply::json(410, json!({ "error": { "code": "SyncStateNotFound" } })),
    );
    world.provider.reply(
        MAIL_DELTA,
        Reply::json(
            200,
            json!({ "value": [{ "id": "m9", "changeKey": "k9" }], "@odata.deltaLink": format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$deltatoken=d3") }),
        ),
    );
    world.provider.reply(
        MAIL_DELTA,
        Reply::json(
            200,
            json!({ "value": [], "@odata.deltaLink": format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$deltatoken=d3") }),
        ),
    );
    let third = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((third.resets, third.emitted), (1, 0));
    assert_eq!(
        cursor_of(&world, &poll).await.as_deref(),
        Some(format!("{GRAPH}/me/mailFolders/inbox/messages/delta?$deltatoken=d3").as_str())
    );
    assert_eq!(events(&world, "connect.trigger.cursor_reset").await, 1);
}

#[tokio::test]
async fn onedrive_changes_start_from_the_latest_token() {
    let world = world(&[MICROSOFT]).await;
    let user = paul(&world).await;
    let connection = world
        .oauth_connection("lecteur", "microsoft", &["Files.Read"], "jeton-graph")
        .await;
    let poll = subscribe(&user, &connection, "drive_changes", json!({})).await;
    let stop = CancellationToken::new();
    let path = "/v1.0/me/drive/root/delta";
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [], "@odata.deltaLink": format!("{GRAPH}/me/drive/root/delta?token=t1") }),
        ),
    );
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [], "@odata.deltaLink": format!("{GRAPH}/me/drive/root/delta?token=t1") }),
        ),
    );
    handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");
    assert_eq!(
        query_of(&world.provider.received(path)[0]),
        vec![("token".to_string(), "latest".to_string())]
    );
    due(&world).await;
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({
                "value": [{ "id": "f1", "name": "plan.pdf", "eTag": "e1", "file": { "mimeType": "application/pdf" } }, { "id": "f2", "deleted": { "state": "deleted" } }],
                "@odata.deltaLink": format!("{GRAPH}/me/drive/root/delta?token=t2")
            }),
        ),
    );
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(second.emitted, 2);
    assert_eq!(
        query_of(&world.provider.received(path)[2]),
        vec![("token".to_string(), "t1".to_string())]
    );
    assert_eq!(
        cursor_of(&world, &poll).await.as_deref(),
        Some(format!("{GRAPH}/me/drive/root/delta?token=t2").as_str())
    );
}

/// Événement Stripe (`created` en secondes Unix).
fn stripe_event(id: &str, created: i64) -> Value {
    json!({ "id": id, "object": "event", "type": "invoice.paid", "created": created, "data": { "object": { "id": "in_1", "object": "invoice" } } })
}

#[tokio::test]
async fn stripe_events_are_polled_from_the_newest_created_seen() {
    let world = world(&[STRIPE]).await;
    let user = paul(&world).await;
    let connection = world
        .static_connection(
            &user,
            "stripe",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("cle-essai".into()).expect("secret")),
            json!({}),
        )
        .await;
    let poll = subscribe(
        &user,
        &connection,
        "events_polled",
        json!({ "types": ["invoice.paid"] }),
    )
    .await;
    let stop = CancellationToken::new();
    // Premier passage : une page, curseur = événement le plus récent
    world.provider.reply(
        "/v1/events",
        Reply::json(
            200,
            json!({ "data": [stripe_event("evt_2", 200), stripe_event("evt_1", 100)], "has_more": true }),
        ),
    );
    world.provider.reply(
        "/v1/events",
        Reply::json(
            200,
            json!({ "data": [stripe_event("evt_2", 200)], "has_more": false }),
        ),
    );
    let first = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");
    assert_eq!((first.done, first.emitted), (1, 0));
    assert_eq!(cursor_of(&world, &poll).await.as_deref(), Some("200"));
    assert_eq!(world.provider.received("/v1/events").len(), 2);

    // Passe suivante : depuis le curseur, deux pages des plus récents aux plus anciens ;
    // l'événement de la même seconde déjà vu est écarté par sa clé
    due(&world).await;
    world.provider.reply(
        "/v1/events",
        Reply::json(
            200,
            json!({ "data": [stripe_event("evt_4", 400), stripe_event("evt_3", 300)], "has_more": true }),
        ),
    );
    world.provider.reply(
        "/v1/events",
        Reply::json(
            200,
            json!({ "data": [stripe_event("evt_2", 200)], "has_more": false }),
        ),
    );
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(second.emitted, 2);
    assert_eq!(inbox_keys(&world, &poll).await, vec!["evt_3", "evt_4"]);
    assert_eq!(cursor_of(&world, &poll).await.as_deref(), Some("400"));
    let requests = world.provider.received("/v1/events");
    assert_eq!(
        query_of(&requests[2]),
        vec![
            ("created[gte]".to_string(), "200".to_string()),
            ("limit".to_string(), "100".to_string()),
            ("types[]".to_string(), "invoice.paid".to_string()),
        ]
    );
    assert!(requests[3]
        .query
        .contains(&("starting_after".to_string(), "evt_3".to_string())));
    assert_eq!(
        requests[3].header("authorization"),
        Some("Bearer cle-essai")
    );
}

#[tokio::test]
async fn drive_changes_are_polled_from_the_start_page_token() {
    let world = world(&[GOOGLE]).await;
    let user = paul(&world).await;
    let connection = world
        .oauth_connection(
            "drive",
            "google",
            &["https://www.googleapis.com/auth/drive.metadata.readonly"],
            "jeton-drive",
        )
        .await;
    let poll = subscribe(&user, &connection, "drive_changes", json!({})).await;
    let stop = CancellationToken::new();
    world.provider.reply(
        "/drive/v3/changes/startPageToken",
        Reply::json(200, json!({ "startPageToken": "100" })),
    );
    world.provider.reply(
        "/drive/v3/changes",
        Reply::json(200, json!({ "changes": [], "newStartPageToken": "100" })),
    );
    handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");
    assert_eq!(cursor_of(&world, &poll).await.as_deref(), Some("100"));

    due(&world).await;
    world.provider.reply(
        "/drive/v3/changes",
        Reply::json(
            200,
            json!({ "changes": [{ "changeType": "file", "fileId": "f1", "time": "2026-12-01T10:00:00.000Z", "removed": false }], "nextPageToken": "101" }),
        ),
    );
    world.provider.reply(
        "/drive/v3/changes",
        Reply::json(
            200,
            json!({ "changes": [{ "changeType": "file", "fileId": "f2", "time": "2026-12-01T10:01:00.000Z", "removed": true }], "newStartPageToken": "102" }),
        ),
    );
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(second.emitted, 2);
    assert_eq!(cursor_of(&world, &poll).await.as_deref(), Some("102"));
    let tokens: Vec<String> = world
        .provider
        .received("/drive/v3/changes")
        .iter()
        .filter_map(|seen| {
            seen.query
                .iter()
                .find(|(name, _)| name == "pageToken")
                .map(|(_, token)| token.clone())
        })
        .collect();
    assert_eq!(tokens, vec!["100", "100", "101"]);

    // Jeton refusé (404) : jeton de départ repris, rien de signalé
    due(&world).await;
    world.provider.reply(
        "/drive/v3/changes",
        Reply::json(404, json!({ "error": { "code": 404 } })),
    );
    world.provider.reply(
        "/drive/v3/changes/startPageToken",
        Reply::json(200, json!({ "startPageToken": "500" })),
    );
    world.provider.reply(
        "/drive/v3/changes",
        Reply::json(200, json!({ "changes": [], "newStartPageToken": "500" })),
    );
    let third = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((third.resets, third.emitted), (1, 0));
    assert_eq!(cursor_of(&world, &poll).await.as_deref(), Some("500"));
}

#[tokio::test]
async fn the_interval_of_a_subscription_can_be_changed() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let triggers = Triggers::new(None);
    let updated = triggers
        .update(&user, &poll, 3600)
        .await
        .expect("intervalle");
    assert_eq!(updated.interval_seconds, 3600);
    let refused = triggers
        .update(&user, &poll, 10)
        .await
        .expect_err("intervalle hors bornes");
    assert_eq!(refused.code(), "CONNECT_INVALID_PARAMETERS");
    // Une passe réussie suit le nouvel intervalle
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    world
        .provider
        .reply(CHANGES, changes(&[], Some("c1"), None));
    handler(&world, "nœud-a")
        .poll(None, &CancellationToken::new())
        .await
        .expect("passe");
    let later: bool = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE next_run_at FROM ONLY {poll}) > time::now() + 50m;"),
    )
    .await;
    assert!(later, "prochaine passe dans une heure");
}

/// Minuit UTC d'il y a `days` jours, au format des fenêtres de l'agenda Microsoft.
fn day(days: i64) -> String {
    (chrono::Utc::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .expect("minuit")
        .and_utc()
        - chrono::Duration::days(days))
    .format("%Y-%m-%dT%H:%M:%SZ")
    .to_string()
}

#[tokio::test]
async fn graph_calendar_changes_follow_a_date_window_that_slides() {
    let world = world(&[MICROSOFT]).await;
    let user = paul(&world).await;
    let connection = world
        .oauth_connection("agenda", "microsoft", &["Calendars.Read"], "jeton-graph")
        .await;
    let poll = subscribe(
        &user,
        &connection,
        "calendar_changes",
        json!({ "past_days": 7, "future_days": 90 }),
    )
    .await;
    let stop = CancellationToken::new();
    let path = "/v1.0/me/calendarView/delta";
    // Premier passage : synchronisation de la fenêtre (il y a 7 jours, sur 97 jours), rien de
    // signalé ; curseur = début de la fenêtre et lien delta
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [{ "id": "e1", "changeKey": "k1" }], "@odata.deltaLink": format!("{GRAPH}/me/calendarView/delta?$deltatoken=d1") }),
        ),
    );
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [], "@odata.deltaLink": format!("{GRAPH}/me/calendarView/delta?$deltatoken=d1") }),
        ),
    );
    let first = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");
    assert_eq!((first.done, first.emitted), (1, 0));
    let requests = world.provider.received(path);
    assert_eq!(
        query_of(&requests[0]),
        vec![
            ("endDateTime".to_string(), day(-90)),
            ("startDateTime".to_string(), day(7)),
        ]
    );
    assert_eq!(
        cursor_of(&world, &poll).await,
        Some(format!(
            "{}|{GRAPH}/me/calendarView/delta?$deltatoken=d1",
            day(7)
        ))
    );

    // Passe suivante : lien delta appelé tel quel ; événement changé signalé
    due(&world).await;
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [{ "id": "e2", "changeKey": "k2", "subject": "Chantier" }], "@odata.deltaLink": format!("{GRAPH}/me/calendarView/delta?$deltatoken=d2") }),
        ),
    );
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!(second.emitted, 1);
    assert_eq!(
        query_of(&world.provider.received(path)[2]),
        vec![("$deltatoken".to_string(), "d1".to_string())]
    );

    // Fenêtre en retard de 2 jours : une passe qui apporte un changement le signale et garde la
    // fenêtre ; la passe calme suivante la fait glisser (curseur repris neuf, rien de signalé)
    run(
        &world.bench.client,
        &format!(
            "UPDATE {poll} SET cursor = '{}|{GRAPH}/me/calendarView/delta?$deltatoken=d2';",
            day(9)
        ),
    )
    .await;
    due(&world).await;
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [{ "id": "e3", "changeKey": "k3" }], "@odata.deltaLink": format!("{GRAPH}/me/calendarView/delta?$deltatoken=d3") }),
        ),
    );
    let busy = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((busy.resets, busy.emitted), (0, 1));
    assert_eq!(
        cursor_of(&world, &poll).await,
        Some(format!(
            "{}|{GRAPH}/me/calendarView/delta?$deltatoken=d3",
            day(9)
        ))
    );
    due(&world).await;
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [], "@odata.deltaLink": format!("{GRAPH}/me/calendarView/delta?$deltatoken=d4") }),
        ),
    );
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [{ "id": "e1", "changeKey": "k1" }, { "id": "e4", "changeKey": "k4" }], "@odata.deltaLink": format!("{GRAPH}/me/calendarView/delta?$deltatoken=d5") }),
        ),
    );
    world.provider.reply(
        path,
        Reply::json(
            200,
            json!({ "value": [], "@odata.deltaLink": format!("{GRAPH}/me/calendarView/delta?$deltatoken=d5") }),
        ),
    );
    let slid = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((slid.resets, slid.emitted), (1, 0));
    let requests = world.provider.received(path);
    assert_eq!(
        query_of(&requests[4]),
        vec![("$deltatoken".to_string(), "d3".to_string())]
    );
    assert_eq!(
        query_of(&requests[5]),
        vec![
            ("endDateTime".to_string(), day(-90)),
            ("startDateTime".to_string(), day(7)),
        ]
    );
    assert_eq!(
        cursor_of(&world, &poll).await,
        Some(format!(
            "{}|{GRAPH}/me/calendarView/delta?$deltatoken=d5",
            day(7)
        ))
    );
    assert_eq!(events(&world, "connect.trigger.cursor_reset").await, 1);
}

/// Interventions de Yuman, de la plus récente à la plus ancienne : page `page` (100 par page) de
/// l'état `state` du service (`(identifiant, seconde de la dernière modification)`).
fn yuman_page(state: &[(i64, i64)], page: usize) -> Reply {
    let mut sorted = state.to_vec();
    sorted.sort_by_key(|(_, second)| std::cmp::Reverse(*second));
    let stamp = |second: i64| {
        format!(
            "2026-12-02T{:02}:{:02}:{:02}.000Z",
            second / 3600,
            second / 60 % 60,
            second % 60
        )
    };
    let items: Vec<Value> = sorted
        .iter()
        .skip((page - 1) * 100)
        .take(100)
        .map(|(id, second)| json!({ "id": id, "number": format!("INT-{id}"), "created_at": "2026-11-02T08:00:00.000Z", "updated_at": stamp(*second) }))
        .collect();
    Reply::json(
        200,
        json!({ "page": page, "total_pages": sorted.len().div_ceil(100), "total_entries": sorted.len(), "items": items }),
    )
}

#[tokio::test]
async fn yuman_passes_resume_past_ten_pages_without_losing_a_modified_workorder() {
    const FILTER: &str = "/v1/workorders/filter";
    let world = world(&[YUMAN]).await;
    let user = paul(&world).await;
    let connection = world
        .static_connection(
            &user,
            "yuman",
            "bearer",
            StaticCredentials::Bearer(SecretString::new("cle-essai".into()).expect("secret")),
            json!({}),
        )
        .await;
    let poll = subscribe(&user, &connection, "workorders_polled", json!({})).await;
    let stop = CancellationToken::new();
    // Premier passage : l'intervention la plus récente donne le repère, rien signalé
    // (lue une seconde fois depuis ce repère : toujours rien)
    world.provider.reply(FILTER, yuman_page(&[(1, 0)], 1));
    world.provider.reply(FILTER, yuman_page(&[(1, 0)], 1));
    let first = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("premier passage");
    assert_eq!((first.done, first.emitted), (1, 0));

    // 1 150 interventions modifiées depuis : la passe s'arrête après 10 pages
    let mut state: Vec<(i64, i64)> = (1..=1150).map(|id| (id, id)).collect();
    due(&world).await;
    for page in 1..=10 {
        world.provider.reply(FILTER, yuman_page(&state, page));
    }
    let second = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe arrêtée au plafond");
    assert_eq!((second.done, second.emitted), (1, 1000));

    // Entre les deux passes : une intervention pas encore lue (5) et une déjà lue (1 140) sont
    // modifiées ; elles remontent en tête et décalent les pages d'un rang
    for (id, second) in [(5, 2000), (1140, 2001)] {
        state
            .iter_mut()
            .find(|(known, _)| *known == id)
            .expect("intervention")
            .1 = second;
    }
    world.provider.reply(FILTER, yuman_page(&state, 11));
    world.provider.reply(FILTER, yuman_page(&state, 12));
    let third = handler(&world, "nœud-b")
        .poll(None, &stop)
        .await
        .expect("suite");
    // 1 à 150 sans la 5, remontée
    assert_eq!((third.done, third.emitted), (1, 149));
    assert_eq!(
        cursor_of(&world, &poll).await.as_deref(),
        Some("2026-12-02T00:19:10Z"),
        "repère de la première page, pas des modifications survenues ensuite"
    );

    // Passe suivante : les deux modifications
    due(&world).await;
    world.provider.reply(FILTER, yuman_page(&state, 1));
    let fourth = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("modifications");
    assert_eq!((fourth.done, fourth.emitted), (1, 2));
    let distinct: i64 = value(
        &world.bench.client,
        &format!("RETURN array::len(array::distinct((SELECT VALUE body.id FROM connect_inbox WHERE poll = {poll})));"),
    )
    .await;
    assert_eq!(distinct, 1150, "aucune intervention perdue");
}

/// Curseur inclusif et plus d'éléments à la même date qu'un enregistrement n'en accepte : aucun
/// n'est pris pour une nouveauté aux passes suivantes.
#[tokio::test]
async fn every_item_of_the_boundary_is_remembered() {
    let world = world(&[TEST_ECHO]).await;
    let user = paul(&world).await;
    let connection = echo_connection(&world, &user).await;
    let poll = subscribe(
        &user,
        &connection,
        "changes",
        json!({ "list": "commandes" }),
    )
    .await;
    let stop = CancellationToken::new();
    let names: Vec<String> = (0..1200).map(|n| format!("saisie-{n}")).collect();
    let mut items: Vec<&str> = names.iter().map(String::as_str).collect();
    // Premier passage (deux lectures), puis une passe : les 1 200 éléments rendus chaque fois
    for _ in 0..3 {
        world
            .provider
            .reply(CHANGES, changes(&items, Some("c1"), None));
    }
    for _ in 0..2 {
        due(&world).await;
        let pass = handler(&world, "nœud-a")
            .poll(None, &stop)
            .await
            .expect("passe");
        assert_eq!((pass.done, pass.emitted), (1, 0));
    }
    assert_eq!(world.provider.received(CHANGES).len(), 3);
    // Un vrai nouvel élément
    items.push("nouvelle");
    due(&world).await;
    world
        .provider
        .reply(CHANGES, changes(&items, Some("c1"), None));
    let pass = handler(&world, "nœud-a")
        .poll(None, &stop)
        .await
        .expect("passe");
    assert_eq!((pass.done, pass.emitted), (1, 1));
    assert_eq!(inbox_keys(&world, &poll).await, vec!["nouvelle"]);
}
