//! Webhooks entrants (PR 4) : création des points d'arrivée (secret rangé dans `lyxal_secrets`,
//! adresse et secret rendus une fois), réception par [`WebhookReceiver`] (signature bonne,
//! fausse ou trop vieille, doublon, taille dépassée, adresse inconnue ou retirée : même `404`,
//! poignées de main de Slack, Microsoft et Google), routage d'un webhook d'application,
//! abonnements chez un faux fournisseur (canal Google, abonnement Microsoft Graph et son cycle de
//! vie, point d'arrivée Stripe dont le secret est rendu une seule fois), renouvellement, et
//! destruction aussitôt du secret à la suppression.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use lyxal_connect::models::{
    AppCreateParams, InboxGetParams, InboxListParams, RenewDueParams, WebhookRefParams,
    WebhookState,
};
use lyxal_connect::{
    ConnectStore, Incoming, Opened, RateLimits, Reply, WebhookReceiver, WebhookRequest,
    WebhookStats, Webhooks, TEST_ECHO, WEBHOOK, WEBHOOK_PATH,
};
use lyxal_crypto::{sign_external_hmac_sha256, ExternalHmacKey, SecretBytes, SecretString};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{world, World, TENANT};
use crate::provider::Reply as Answer;
use crate::support::{person, run, value};

pub(crate) const PUBLIC: &str = "https://console.lyxal.test";
const IP: &str = "192.0.2.10";

pub(crate) fn now() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("horloge")
            .as_secs(),
    )
    .expect("secondes")
}

pub(crate) fn hmac_hex(secret: &str, data: &[u8]) -> String {
    let key =
        ExternalHmacKey::import(SecretBytes::new(secret.as_bytes().to_vec()).expect("octets"))
            .expect("clé");
    sign_external_hmac_sha256(&key, data)
        .expect("signature")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(crate) fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

/// Points d'arrivée et réception du banc.
pub(crate) struct Hooks {
    pub(crate) webhooks: Webhooks,
    pub(crate) receiver: Arc<WebhookReceiver>,
}

pub(crate) fn hooks(world: &World, limits: RateLimits) -> Hooks {
    let receiver = Arc::new(WebhookReceiver::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        limits,
        Arc::new(WebhookStats::new()),
    ));
    let webhooks = Webhooks::new(
        world.bench.store.clone(),
        world.vault.clone(),
        world.secrets.clone(),
        Some(world.client.clone()),
        Some(PUBLIC.to_string()),
    )
    .with_receiver(receiver.clone());
    Hooks { webhooks, receiver }
}

/// Session de Wanda, administratrice des webhooks et des connexions d'alpha (droits de la
/// session et rôle d'administratrice en base : le cycle de vie des abonnements est tenu en son
/// nom par la session système).
pub(crate) async fn wanda(world: &World) -> ConnectStore {
    let session = person(
        &world.bench.client,
        "wanda",
        &[
            "connect.catalog.read",
            "connect.connection.read",
            "connect.connection.use",
            "connect.connection.manage",
            "connect.webhook.manage",
        ],
    )
    .await;
    run(
        &world.bench.client,
        "RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:wanda LIMIT 1)->auth_has_role->auth_role:organization_admin;",
    )
    .await;
    ConnectStore::new(session)
}

pub(crate) fn key_of(url: &SecretString) -> String {
    let url = url.expose_secret();
    assert!(
        url.starts_with(&format!("{PUBLIC}{WEBHOOK_PATH}")),
        "adresse publique"
    );
    url.rsplit('/').next().expect("clé").to_string()
}

pub(crate) fn incoming(headers: &[(&str, &str)], query: &[(&str, &str)], body: &[u8]) -> Incoming {
    Incoming {
        headers: headers
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        query: query
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        body: body.to_vec(),
        ..Default::default()
    }
}

/// Réception complète d'un message.
pub(crate) async fn deliver(receiver: &WebhookReceiver, key: &str, message: Incoming) -> Reply {
    let opened: Opened = match receiver
        .open(key, IP, Some(message.body.len() as u64))
        .await
    {
        Ok(opened) => opened,
        Err(reply) => return reply,
    };
    receiver.handle(&opened, &message).await
}

pub(crate) async fn inbox_count(world: &World) -> usize {
    world
        .bench
        .store
        .inbox_list(InboxListParams {
            tenant: Some(TENANT.into()),
            ..Default::default()
        })
        .await
        .expect("boîte d'arrivée")
        .items
        .len()
}

async fn received_events(world: &World) -> i64 {
    value(
        &world.bench.client,
        "RETURN count(SELECT id FROM event_outbox WHERE event_type = 'connect.webhook.received');",
    )
    .await
}

fn signed_generic(secret: &str, body: &[u8], at: i64, event: &str) -> Vec<(String, String)> {
    let mut data = format!("{at}.").into_bytes();
    data.extend_from_slice(body);
    vec![
        (
            "x-lyxal-signature".into(),
            format!("sha256={}", hmac_hex(secret, &data)),
        ),
        ("x-lyxal-timestamp".into(), at.to_string()),
        ("x-lyxal-event-id".into(), event.into()),
        ("x-lyxal-event-type".into(), "commande.creee".into()),
    ]
}

fn with_headers(headers: Vec<(String, String)>, body: &[u8]) -> Incoming {
    Incoming {
        headers,
        body: body.to_vec(),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_generic_webhook_is_signed_verified_stored_once_and_its_secret_destroyed() {
    let world = world(&[WEBHOOK]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connector: Some("webhook".into()),
                trigger: "received".into(),
                ..Default::default()
            },
        )
        .await
        .expect("point d'arrivée");
    let key = key_of(&created.url);
    assert_eq!(key.len(), 43, "clé de 256 bits");
    let signing = created.signing_secret.expect("secret rendu une fois");
    assert_eq!(signing.expose_secret().len(), 43);
    // La clé n'est jamais rangée en clair
    let stored: Option<String> = value(
        &world.bench.client,
        &format!(
            "RETURN (SELECT VALUE key_hash FROM ONLY {});",
            created.webhook.id.to_sql()
        ),
    )
    .await;
    assert_eq!(
        stored.as_deref(),
        Some(lyxal_crypto::sha256_hex(key.as_bytes()).as_str())
    );

    // Message signé : rangé, événement publié
    let body = br#"{"commande":42}"#;
    let reply = deliver(
        &hooks.receiver,
        &key,
        with_headers(
            signed_generic(signing.expose_secret(), body, now(), "evt-1"),
            body,
        ),
    )
    .await;
    assert_eq!(reply.status, 200);
    assert!(reply.body.is_empty());
    assert_eq!(inbox_count(&world).await, 1);
    assert_eq!(received_events(&world).await, 1);
    let items = world
        .bench
        .store
        .inbox_list(InboxListParams {
            tenant: Some(TENANT.into()),
            ..Default::default()
        })
        .await
        .expect("liste");
    assert_eq!(items.items[0].provider_event_id, "evt-1");
    assert_eq!(items.items[0].event_type.as_deref(), Some("commande.creee"));
    let read = world
        .bench
        .store
        .inbox_get(InboxGetParams {
            inbox: items.items[0].id.to_sql(),
            language: None,
        })
        .await
        .expect("message");
    assert_eq!(
        read.body.expect("corps").into_json_value(),
        json!({ "commande": 42 })
    );

    // Doublon : 200, aucun nouveau message ni événement
    let reply = deliver(
        &hooks.receiver,
        &key,
        with_headers(
            signed_generic(signing.expose_secret(), body, now(), "evt-1"),
            body,
        ),
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(inbox_count(&world).await, 1);
    assert_eq!(received_events(&world).await, 1);

    // Signature fausse, horodatage trop vieux, signature absente : 401, rien de rangé
    let forged = deliver(
        &hooks.receiver,
        &key,
        with_headers(signed_generic("autre-secret", body, now(), "evt-2"), body),
    )
    .await;
    assert_eq!(forged.status, 401);
    assert!(forged.body.is_empty());
    let old = deliver(
        &hooks.receiver,
        &key,
        with_headers(
            signed_generic(signing.expose_secret(), body, now() - 600, "evt-3"),
            body,
        ),
    )
    .await;
    assert_eq!(old.status, 401);
    let tampered = deliver(
        &hooks.receiver,
        &key,
        with_headers(
            signed_generic(signing.expose_secret(), body, now(), "evt-4"),
            br#"{"commande":43}"#,
        ),
    )
    .await;
    assert_eq!(tampered.status, 401);
    assert_eq!(
        deliver(&hooks.receiver, &key, incoming(&[], &[], body))
            .await
            .status,
        401
    );
    assert_eq!(inbox_count(&world).await, 1);
    let counts = hooks.receiver.stats().counts();
    assert_eq!(counts.accepted, 1);
    assert_eq!(counts.duplicates, 1);
    assert_eq!(counts.rejected, 4);

    // Corps illisible (bien signé) : 400
    let text = b"pas du json";
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            with_headers(
                signed_generic(signing.expose_secret(), text, now(), "evt-5"),
                text
            ),
        )
        .await
        .status,
        400
    );

    // Taille annoncée au-delà du réglage (256 Kio) : 413 avant toute lecture ; corps plus gros
    // que l'annonce : 413 aussi
    assert_eq!(
        hooks
            .receiver
            .open(&key, IP, Some(300 * 1024))
            .await
            .expect_err("trop gros")
            .status,
        413
    );
    let opened = hooks.receiver.open(&key, IP, None).await.expect("ouvert");
    assert_eq!(opened.max_bytes, 262_144);
    let large = vec![b' '; 262_145];
    assert_eq!(
        hooks
            .receiver
            .handle(&opened, &incoming(&[], &[], &large))
            .await
            .status,
        413
    );

    // Adresse inconnue et adresse retirée : même 404, sans corps
    let unknown = deliver(&hooks.receiver, "inconnue", incoming(&[], &[], body)).await;
    assert_eq!(
        unknown,
        Reply {
            status: 404,
            content_type: None,
            headers: Vec::new(),
            body: Vec::new()
        }
    );
    let path = created.webhook.secret_path.clone();
    let fiches = format!("RETURN count(SELECT id FROM secrets_secret WHERE path = '{path}');");
    let fiche: i64 = value(&world.bench.client, &fiches).await;
    assert_eq!(fiche, 1, "secret rangé");
    let deleted = hooks
        .webhooks
        .delete(&user, &created.webhook.id.to_sql())
        .await
        .expect("retrait");
    assert_eq!(deleted.state, WebhookState::Deleted);
    assert!(deleted.secret_destroyed_at.is_some());
    let gone = deliver(
        &hooks.receiver,
        &key,
        with_headers(
            signed_generic(signing.expose_secret(), body, now(), "evt-6"),
            body,
        ),
    )
    .await;
    assert_eq!(gone, unknown);
    let fiche: i64 = value(&world.bench.client, &fiches).await;
    assert_eq!(fiche, 0, "secret détruit aussitôt");
}

#[tokio::test]
async fn a_supplied_secret_is_required_or_refused_by_the_trigger() {
    let world = world(&[WEBHOOK, TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    // Secret tiré par Lyxal : un secret saisi est refusé, et le point retiré
    let refused = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connector: Some("webhook".into()),
                trigger: "received_token".into(),
                signing_secret: Some(secret("saisi")),
                ..Default::default()
            },
        )
        .await
        .expect_err("secret saisi refusé");
    assert_eq!(refused.code(), "CONNECT_INVALID_PARAMETERS");
    let active: i64 = value(
        &world.bench.client,
        "RETURN count(SELECT id FROM connect_webhook WHERE state = 'active');",
    )
    .await;
    assert_eq!(active, 0);

    // Jeton partagé : comparé à l'en-tête déclaré
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connector: Some("webhook".into()),
                trigger: "received_token".into(),
                ..Default::default()
            },
        )
        .await
        .expect("point d'arrivée");
    let key = key_of(&created.url);
    let token = created.signing_secret.expect("jeton");
    let body = br#"{"id":"m-1"}"#;
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            incoming(&[("x-lyxal-token", token.expose_secret())], &[], body),
        )
        .await
        .status,
        200
    );
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            incoming(&[("x-lyxal-token", "mauvais")], &[], body),
        )
        .await
        .status,
        401
    );
}

#[tokio::test]
async fn an_app_webhook_answers_the_slack_challenge_and_routes_by_team() {
    let world = world(&[TEST_ECHO]).await;
    let system = world.bench.store.clone();
    let hooks = hooks(&world, RateLimits::default());
    let app = system
        .app_create(AppCreateParams {
            connector: "test_echo".into(),
            label: "Lyxal".into(),
            client_id: "lyxal-echo".into(),
            ..Default::default()
        })
        .await
        .expect("application");
    run(
        &world.bench.client,
        &format!(
            "CREATE connect_connection:espace CONTENT {{ tenant: {TENANT}, connector: 'test_echo', major: 0, auth_mode: 'oauth2_code', app: {}, label: 'Espace', account_id: 'T0123', secret_path: 'connect/connections/espace/credentials', state: 'active', created_by: 'system' }};",
            app.id.to_sql()
        ),
    )
    .await;
    // Secret de signature de l'application exigé
    let missing = hooks
        .webhooks
        .create(
            &system,
            WebhookRequest {
                app: Some(app.id.to_sql()),
                trigger: "app_event".into(),
                ..Default::default()
            },
        )
        .await
        .expect_err("secret exigé");
    assert_eq!(missing.code(), "CONNECT_INVALID_PARAMETERS");
    let created = hooks
        .webhooks
        .create(
            &system,
            WebhookRequest {
                app: Some(app.id.to_sql()),
                trigger: "app_event".into(),
                signing_secret: Some(secret("secret-de-signature-slack")),
                ..Default::default()
            },
        )
        .await
        .expect("webhook d'application");
    assert!(
        created.signing_secret.is_none(),
        "secret saisi jamais rendu"
    );
    let key = key_of(&created.url);
    let slack = |body: &[u8], secret: &str, at: i64| {
        let mut data = format!("v0:{at}:").into_bytes();
        data.extend_from_slice(body);
        vec![
            ("x-slack-request-timestamp".to_string(), at.to_string()),
            (
                "x-slack-signature".to_string(),
                format!("v0={}", hmac_hex(secret, &data)),
            ),
        ]
    };
    // Défi url_verification : renvoyé après la vérification de la signature
    let challenge = br#"{"type":"url_verification","challenge":"defi-123","token":"ancien"}"#;
    let reply = deliver(
        &hooks.receiver,
        &key,
        with_headers(
            slack(challenge, "secret-de-signature-slack", now()),
            challenge,
        ),
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, b"defi-123");
    assert_eq!(reply.content_type, Some("text/plain; charset=utf-8"));
    let unsigned = deliver(&hooks.receiver, &key, incoming(&[], &[], challenge)).await;
    assert_eq!(unsigned.status, 401);
    assert!(unsigned.body.is_empty(), "aucun défi sans signature");

    // Événement routé vers la connexion de l'espace ; espace inconnu : 200, rien de rangé
    let event = br#"{"type":"event_callback","team_id":"T0123","event_id":"Ev1","event":{"type":"message"}}"#;
    let reply = deliver(
        &hooks.receiver,
        &key,
        with_headers(slack(event, "secret-de-signature-slack", now()), event),
    )
    .await;
    assert_eq!(reply.status, 200);
    let routed: Vec<Value> = crate::support::values(
        &world.bench.client,
        "SELECT VALUE [tenant, connection, provider_event_id, event_type] FROM connect_inbox;",
    )
    .await;
    assert_eq!(
        routed,
        vec![json!([
            TENANT,
            "connect_connection:espace",
            "Ev1",
            "message"
        ])]
    );
    let stray = br#"{"type":"event_callback","team_id":"T9999","event_id":"Ev2","event":{"type":"message"}}"#;
    let reply = deliver(
        &hooks.receiver,
        &key,
        with_headers(slack(stray, "secret-de-signature-slack", now()), stray),
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(hooks.receiver.stats().counts().unrouted, 1);
    let total: i64 = value(
        &world.bench.client,
        "RETURN count(SELECT id FROM connect_inbox);",
    )
    .await;
    assert_eq!(total, 1);
}

#[tokio::test]
async fn a_google_channel_is_watched_synced_notified_and_renewed() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("agenda", "test_echo", &["echo:read"], "jeton-agenda")
        .await;
    let expiration = (now() + 7 * 24 * 3600) * 1000;
    world.provider.reply(
        "/v1/lists/chantiers/watch",
        Answer::json(
            200,
            json!({ "kind": "api#channel", "id": "canal-1", "resourceId": "ressource-1", "expiration": expiration.to_string() }),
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
                config: Some(json!({ "list": "chantiers" })),
                ..Default::default()
            },
        )
        .await
        .expect("canal");
    assert!(
        created.signing_secret.is_none(),
        "jeton du canal gardé par Lyxal"
    );
    assert_eq!(created.webhook.subscription_id.as_deref(), Some("canal-1"));
    assert_eq!(
        created.webhook.subscription_resource.as_deref(),
        Some("ressource-1")
    );
    assert!(created.webhook.expires_at.is_some());
    let watch = world.provider.received("/v1/lists/chantiers/watch");
    assert_eq!(watch.len(), 1);
    assert_eq!(
        watch[0].header("authorization"),
        Some("Bearer jeton-agenda")
    );
    let request = watch[0].json();
    assert_eq!(request["type"], "web_hook");
    assert_eq!(request["address"], created.url.expose_secret());
    assert_eq!(request["params"]["ttl"], "86400");
    let token = request["token"]
        .as_str()
        .expect("jeton du canal")
        .to_string();
    let key = key_of(&created.url);

    // Message sync de création : accepté, rien de rangé
    let sync = deliver(
        &hooks.receiver,
        &key,
        incoming(
            &[
                ("x-goog-channel-token", &token),
                ("x-goog-channel-id", "canal-1"),
                ("x-goog-message-number", "1"),
                ("x-goog-resource-state", "sync"),
            ],
            &[],
            b"",
        ),
    )
    .await;
    assert_eq!(sync.status, 200);
    assert_eq!(inbox_count(&world).await, 0);
    // Changement : rangé avec ses en-têtes gardés ; jeton faux : 401
    let change = incoming(
        &[
            ("x-goog-channel-token", &token),
            ("x-goog-channel-id", "canal-1"),
            ("x-goog-message-number", "2"),
            ("x-goog-resource-state", "exists"),
            ("x-goog-resource-id", "ressource-1"),
        ],
        &[],
        b"",
    );
    assert_eq!(deliver(&hooks.receiver, &key, change).await.status, 200);
    let items = world
        .bench
        .store
        .inbox_list(InboxListParams {
            tenant: Some(TENANT.into()),
            ..Default::default()
        })
        .await
        .expect("liste");
    assert_eq!(items.items.len(), 1);
    assert_eq!(items.items[0].provider_event_id, "canal-1:2");
    assert_eq!(items.items[0].event_type.as_deref(), Some("exists"));
    let read = world
        .bench
        .store
        .inbox_get(InboxGetParams {
            inbox: items.items[0].id.to_sql(),
            language: None,
        })
        .await
        .expect("message");
    let kept = read.headers.expect("en-têtes gardés").into_json_value();
    assert_eq!(kept["x-goog-resource-id"], "ressource-1");
    assert!(
        kept.get("x-goog-channel-token").is_none(),
        "jeton jamais gardé"
    );
    let forged = deliver(
        &hooks.receiver,
        &key,
        incoming(
            &[
                ("x-goog-channel-token", "faux"),
                ("x-goog-channel-id", "canal-1"),
                ("x-goog-message-number", "3"),
                ("x-goog-resource-state", "exists"),
            ],
            &[],
            b"",
        ),
    )
    .await;
    assert_eq!(forged.status, 401);

    // Renouvellement : nouveau canal (même adresse, même jeton), l'ancien arrêté
    run(
        &world.bench.client,
        &format!(
            "UPDATE {} SET expires_at = time::now() + 2h;",
            created.webhook.id.to_sql()
        ),
    )
    .await;
    let due = world
        .bench
        .store
        .webhook_renew_due(RenewDueParams::default())
        .await
        .expect("à renouveler");
    assert_eq!(due.items.len(), 1);
    world.provider.reply(
        "/v1/lists/chantiers/watch",
        Answer::json(
            200,
            json!({ "id": "canal-2", "resourceId": "ressource-2", "expiration": expiration.to_string() }),
        ),
    );
    world
        .provider
        .reply("/v1/channels/stop", Answer::json(204, Value::Null));
    let renewed = hooks
        .webhooks
        .renew(&due.items[0])
        .await
        .expect("renouvelé");
    assert_eq!(renewed.subscription_id.as_deref(), Some("canal-2"));
    let watch = world.provider.received("/v1/lists/chantiers/watch");
    assert_eq!(watch.len(), 2);
    assert_eq!(watch[1].json()["token"], token.as_str());
    assert_eq!(watch[1].json()["address"], created.url.expose_secret());
    assert_ne!(watch[1].json()["id"], watch[0].json()["id"]);
    let stop = world.provider.received("/v1/channels/stop");
    assert_eq!(stop.len(), 1);
    assert_eq!(
        stop[0].json(),
        json!({ "id": "canal-1", "resourceId": "ressource-1" })
    );

    // Retrait : canal arrêté chez le fournisseur, secret détruit
    world
        .provider
        .reply("/v1/channels/stop", Answer::json(204, Value::Null));
    let deleted = hooks
        .webhooks
        .delete(&user, &created.webhook.id.to_sql())
        .await
        .expect("retrait");
    assert!(deleted.secret_destroyed_at.is_some());
    let stop = world.provider.received("/v1/channels/stop");
    assert_eq!(stop.len(), 2);
    assert_eq!(stop[1].json()["id"], "canal-2");
}

#[tokio::test]
async fn a_graph_subscription_validates_receives_batches_and_follows_its_lifecycle() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("courrier", "test_echo", &["echo:read"], "jeton-graph")
        .await;
    world.provider.reply(
        "/v1/subscriptions",
        Answer::json(
            201,
            json!({ "id": "abonnement-1", "expirationDateTime": "2099-01-01T00:00:00.0000000Z" }),
        ),
    );
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection),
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
    let subscribed = world.provider.received("/v1/subscriptions");
    let request = subscribed[0].json();
    assert_eq!(request["resource"], "me/items");
    assert_eq!(request["changeType"], "created,updated");
    assert_eq!(request["notificationUrl"], created.url.expose_secret());
    assert_eq!(
        request["lifecycleNotificationUrl"],
        created.url.expose_secret()
    );
    let client_state = request["clientState"]
        .as_str()
        .expect("clientState")
        .to_string();
    let key = key_of(&created.url);

    // Poignée de main : le défi renvoyé en texte, sans vérification possible
    let reply = deliver(
        &hooks.receiver,
        &key,
        incoming(
            &[],
            &[("validationToken", "Validation: jeton à renvoyer")],
            b"",
        ),
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, "Validation: jeton à renvoyer".as_bytes());

    // Lot de deux notifications au bon clientState : deux messages ; un élément au mauvais
    // clientState : tout le lot refusé
    let batch = json!({ "value": [
        { "subscriptionId": "abonnement-1", "clientState": client_state, "changeType": "created", "resource": "me/items/1" },
        { "subscriptionId": "abonnement-1", "clientState": client_state, "changeType": "updated", "resource": "me/items/2" }
    ] })
    .to_string();
    assert_eq!(
        deliver(&hooks.receiver, &key, incoming(&[], &[], batch.as_bytes()))
            .await
            .status,
        200
    );
    assert_eq!(inbox_count(&world).await, 2);
    let mixed = json!({ "value": [
        { "clientState": client_state, "changeType": "created" },
        { "clientState": "autre", "changeType": "created" }
    ] })
    .to_string();
    assert_eq!(
        deliver(&hooks.receiver, &key, incoming(&[], &[], mixed.as_bytes()))
            .await
            .status,
        401
    );
    assert_eq!(inbox_count(&world).await, 2);

    // Cycle de vie : renouvellement demandé, rendu par la liste, fait par PATCH
    let lifecycle = json!({ "value": [
        { "subscriptionId": "abonnement-1", "clientState": client_state, "lifecycleEvent": "reauthorizationRequired" }
    ] })
    .to_string();
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            incoming(&[], &[], lifecycle.as_bytes())
        )
        .await
        .status,
        200
    );
    let due = world
        .bench
        .store
        .webhook_renew_due(RenewDueParams::default())
        .await
        .expect("à renouveler");
    assert_eq!(due.items.len(), 1);
    assert!(due.items[0].renew_requested_at.is_some());
    world.provider.reply(
        "/v1/subscriptions/abonnement-1",
        Answer::json(
            200,
            json!({ "id": "abonnement-1", "expirationDateTime": "2099-01-02T00:00:00Z" }),
        ),
    );
    let renewed = hooks
        .webhooks
        .renew(&due.items[0])
        .await
        .expect("renouvelé");
    assert!(renewed.renew_requested_at.is_none());
    let patch = world.provider.received("/v1/subscriptions/abonnement-1");
    assert_eq!(patch[0].method, "PATCH");
    assert!(patch[0].json()["expirationDateTime"].is_string());
    // « missed » : rangé pour que l'abonné relise la ressource
    let missed = json!({ "value": [
        { "subscriptionId": "abonnement-1", "clientState": client_state, "lifecycleEvent": "missed" }
    ] })
    .to_string();
    assert_eq!(
        deliver(&hooks.receiver, &key, incoming(&[], &[], missed.as_bytes()))
            .await
            .status,
        200
    );
    let kinds: Vec<Option<String>> = crate::support::values(
        &world.bench.client,
        "SELECT VALUE event_type FROM connect_inbox ORDER BY received_at;",
    )
    .await;
    assert!(kinds.contains(&Some("lifecycle.missed".to_string())));

    // Abonnement disparu chez Microsoft : recréé au renouvellement
    run(
        &world.bench.client,
        &format!(
            "UPDATE {} SET renew_requested_at = time::now();",
            created.webhook.id.to_sql()
        ),
    )
    .await;
    let due = world
        .bench
        .store
        .webhook_renew_due(RenewDueParams::default())
        .await
        .expect("à renouveler");
    world.provider.reply(
        "/v1/subscriptions/abonnement-1",
        Answer::json(404, json!({ "error": { "code": "ResourceNotFound" } })),
    );
    world.provider.reply(
        "/v1/subscriptions",
        Answer::json(
            201,
            json!({ "id": "abonnement-2", "expirationDateTime": "2099-01-03T00:00:00Z" }),
        ),
    );
    let recreated = hooks.webhooks.renew(&due.items[0]).await.expect("recréé");
    assert_eq!(recreated.subscription_id.as_deref(), Some("abonnement-2"));
}

#[tokio::test]
async fn a_stripe_endpoint_is_created_by_the_api_and_its_secret_kept_once() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("paiements", "test_echo", &["echo:read"], "jeton-paiements")
        .await;
    let provider_secret = "secret-rendu-par-le-fournisseur";
    world.provider.reply(
        "/v1/webhook_endpoints",
        Answer::json(200, json!({ "id": "we_1", "secret": provider_secret })),
    );
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "payments".into(),
                ..Default::default()
            },
        )
        .await
        .expect("point Stripe");
    assert!(
        created.signing_secret.is_none(),
        "secret du fournisseur jamais rendu"
    );
    assert_eq!(created.webhook.subscription_id.as_deref(), Some("we_1"));
    let form = world.provider.received("/v1/webhook_endpoints")[0].form();
    assert_eq!(
        form.get("url").map(String::as_str),
        Some(created.url.expose_secret())
    );
    assert_eq!(form.get("enabled_events[0]").map(String::as_str), Some("*"));
    // Le secret rendu par le fournisseur ne passe jamais par la base en clair
    let leaked: i64 = value(
        &world.bench.client,
        &format!(
            "RETURN count(SELECT id FROM connect_webhook WHERE string::contains(<string> $this, '{provider_secret}'));"
        ),
    )
    .await;
    assert_eq!(leaked, 0);
    let key = key_of(&created.url);
    let body = br#"{"id":"evt_1","type":"payment_intent.succeeded"}"#;
    let at = now();
    let mut data = format!("{at}.").into_bytes();
    data.extend_from_slice(body);
    let signature = format!("t={at},v1={}", hmac_hex(provider_secret, &data));
    let reply = deliver(
        &hooks.receiver,
        &key,
        incoming(&[("stripe-signature", &signature)], &[], body),
    )
    .await;
    assert_eq!(reply.status, 200);
    let late = format!("t={},v1={}", at - 900, hmac_hex(provider_secret, &data));
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            incoming(&[("stripe-signature", &late)], &[], body),
        )
        .await
        .status,
        401
    );

    // Création refusée chez le fournisseur : point retiré, aucun secret gardé
    world.provider.reply(
        "/v1/webhook_endpoints",
        Answer::json(403, json!({ "error": { "type": "invalid_request_error" } })),
    );
    let refused = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "payments".into(),
                ..Default::default()
            },
        )
        .await
        .expect_err("refus du fournisseur");
    assert_eq!(refused.code(), "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED");
    let left: i64 = value(
        &world.bench.client,
        "RETURN count(SELECT id FROM connect_webhook WHERE state = 'active');",
    )
    .await;
    assert_eq!(left, 1);
    // Point créé à la main chez Stripe : secret saisi, aucun appel
    let calls = world.provider.received("/v1/webhook_endpoints").len();
    let manual = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection),
                trigger: "payments".into(),
                signing_secret: Some(secret("secret-saisi-a-la-main")),
                ..Default::default()
            },
        )
        .await
        .expect("point manuel");
    assert!(manual.webhook.subscription_id.is_none());
    assert_eq!(
        world.provider.received("/v1/webhook_endpoints").len(),
        calls
    );

    // Retrait : point supprimé chez Stripe, secret détruit
    world.provider.reply(
        "/v1/webhook_endpoints/we_1",
        Answer::json(200, json!({ "deleted": true })),
    );
    hooks
        .webhooks
        .delete(&user, &created.webhook.id.to_sql())
        .await
        .expect("retrait");
    let removed = world.provider.received("/v1/webhook_endpoints/we_1");
    assert_eq!(removed[0].method, "DELETE");
    let view = world
        .bench
        .store
        .webhook_get(WebhookRefParams {
            webhook: created.webhook.id.to_sql(),
            language: None,
        })
        .await
        .expect("point");
    assert_eq!(view.state, WebhookState::Deleted);
}

#[tokio::test]
async fn senders_are_rate_limited_per_ip_and_per_address() {
    let world = world(&[WEBHOOK]).await;
    let user = wanda(&world).await;
    let hooks = hooks(
        &world,
        RateLimits {
            per_ip: 3,
            per_address: 100,
        },
    );
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connector: Some("webhook".into()),
                trigger: "received_token".into(),
                ..Default::default()
            },
        )
        .await
        .expect("point d'arrivée");
    let key = key_of(&created.url);
    let token = created.signing_secret.expect("jeton");
    for _ in 0..3 {
        let reply = deliver(
            &hooks.receiver,
            &key,
            incoming(&[("x-lyxal-token", token.expose_secret())], &[], b"{}"),
        )
        .await;
        assert_eq!(reply.status, 200);
    }
    let limited = deliver(
        &hooks.receiver,
        &key,
        incoming(&[("x-lyxal-token", token.expose_secret())], &[], b"{}"),
    )
    .await;
    assert_eq!(limited.status, 429);
    // Même adresse inconnue après le plafond : 429 aussi (aucune recherche en base)
    assert_eq!(
        deliver(&hooks.receiver, "inconnue", incoming(&[], &[], b"{}"))
            .await
            .status,
        429
    );
    assert_eq!(hooks.receiver.stats().counts().rate_limited, 2);
}
