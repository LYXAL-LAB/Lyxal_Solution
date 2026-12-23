//! Points d'arrivée (PR A4) : adresse réaffichée, rotation sans coupure du secret de signature
//! (point manuel, canal Google, point Stripe, échec abandonné), HMAC paramétré et signatures
//! asymétriques, poignées de main `GET` et `POST`, secret reçu à la poignée de main, abonnements
//! du lot B chez le faux fournisseur (GitHub, Brevo, Shopify, Qonto) ; ancien abonnement recréé
//! gardé et reçu pendant le chevauchement, supprimé à sa fin (échec compté puis repris), et au
//! retrait du point (décision du CTO du 2026-12-02).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_connect::models::{
    AuditListParams, PurgeParams, RenewDueParams, WebhookLearnParams, WebhookLearnStep,
    WebhookState,
};
use lyxal_connect::{
    Incoming, PreviousCounts, RateLimits, WebhookRequest, WebhookRotateRequest, TEST_ECHO, WEBHOOK,
};
use lyxal_crypto::{
    sign_external_hmac_sha256, Ed25519SigningKey, ExternalHmacKey, RsaModulusBits, RsaSigningKey,
    SecretBytes,
};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{world, TENANT};
use crate::provider::Reply as Answer;
use crate::support::{run, value, values};
use crate::webhook::{
    deliver, hmac_hex, hooks, inbox_count, incoming, key_of, now, secret, wanda, PUBLIC,
};

fn hmac_raw(secret: &str, data: &[u8]) -> [u8; 32] {
    let key =
        ExternalHmacKey::import(SecretBytes::new(secret.as_bytes().to_vec()).expect("octets"))
            .expect("clé");
    sign_external_hmac_sha256(&key, data).expect("signature")
}

/// En-têtes du webhook générique signé (`sha256=` du HMAC de « horodatage.corps »).
fn generic(secret: &str, body: &[u8], event: &str) -> Vec<(&'static str, String)> {
    let at = now();
    let mut data = format!("{at}.").into_bytes();
    data.extend_from_slice(body);
    vec![
        (
            "x-lyxal-signature",
            format!("sha256={}", hmac_hex(secret, &data)),
        ),
        ("x-lyxal-timestamp", at.to_string()),
        ("x-lyxal-event-id", event.to_string()),
    ]
}

fn message(headers: &[(&'static str, String)], body: &[u8]) -> Incoming {
    let pairs: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
    incoming(&pairs, &[], body)
}

fn get(query: &[(&str, &str)]) -> Incoming {
    Incoming {
        method: "GET".into(),
        ..incoming(&[], query, b"")
    }
}

async fn audit_actions(world: &crate::execute::World, target: &str) -> Vec<String> {
    world
        .bench
        .store
        .audit_list(AuditListParams {
            tenant: Some(TENANT.into()),
            limit: Some(500),
            ..Default::default()
        })
        .await
        .expect("journal")
        .items
        .iter()
        .map(|item| item.event.clone().into_json_value())
        .filter(|event| event["target"] == target)
        .filter_map(|event| event["action"].as_str().map(str::to_string))
        .collect()
}

#[tokio::test]
async fn a_manual_secret_is_rotated_without_interruption_and_the_old_one_destroyed() {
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
    let webhook = created.webhook.id.to_sql();
    let key = key_of(&created.url);
    let old = created.signing_secret.expect("secret");

    // Adresse réaffichée au nom de l'appelant : la même, comptée et journalisée
    let revealed = hooks
        .webhooks
        .reveal_url(&user, &webhook)
        .await
        .expect("adresse");
    assert_eq!(revealed.url.expose_secret(), created.url.expose_secret());
    assert!(revealed.verify_token.is_none() && revealed.verification_token.is_none());
    assert!(format!("{revealed:?}").contains("[REDACTED]"));
    assert!(!format!("{revealed:?}").contains(&key));
    assert!(audit_actions(&world, &webhook)
        .await
        .contains(&"webhook.url_reveal".to_string()));

    // Un secret saisi est refusé (tiré par Lyxal) ; la rotation est abandonnée, rien ne change
    let refused = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: webhook.clone(),
                signing_secret: Some(secret("saisi")),
                ..Default::default()
            },
        )
        .await
        .expect_err("secret saisi refusé");
    assert_eq!(refused.code(), "CONNECT_INVALID_PARAMETERS");

    // Rotation : nouveau secret rendu une fois ; les deux secrets acceptés pendant le chevauchement
    let rotated = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: webhook.clone(),
                overlap_seconds: Some(3600),
                ..Default::default()
            },
        )
        .await
        .expect("rotation");
    let new = rotated.signing_secret.expect("nouveau secret rendu");
    assert_ne!(new.expose_secret(), old.expose_secret());
    assert!(rotated.webhook.secret_path.ends_with("_r2"));
    assert!(rotated.webhook.previous_valid_until.is_some());
    let body = br#"{"n":1}"#;
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            message(&generic(old.expose_secret(), body, "a"), body)
        )
        .await
        .status,
        200,
        "ancien secret accepté pendant le chevauchement"
    );
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            message(&generic(new.expose_secret(), body, "b"), body)
        )
        .await
        .status,
        200
    );
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            message(&generic("autre", body, "c"), body)
        )
        .await
        .status,
        401
    );
    // Une seconde rotation attend la fin du chevauchement
    let busy = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: webhook.clone(),
                ..Default::default()
            },
        )
        .await
        .expect_err("rotation en cours");
    assert_eq!(busy.code(), "CONNECT_WEBHOOK_ROTATION_IN_PROGRESS");

    // Fin du chevauchement : l'ancien secret est refusé, puis détruit par la purge
    run(
        &world.bench.client,
        &format!("UPDATE {webhook} SET previous_valid_until = time::now() - 1s;"),
    )
    .await;
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            message(&generic(old.expose_secret(), body, "d"), body)
        )
        .await
        .status,
        401,
        "ancien secret refusé après le chevauchement"
    );
    let purged = world
        .bench
        .store
        .purge_due(PurgeParams::default())
        .await
        .expect("purge");
    assert_eq!((purged.rotations_finished, purged.rotations_failed), (1, 0));
    let fiches: i64 = value(
        &world.bench.client,
        &format!(
            "RETURN count(SELECT id FROM secrets_secret WHERE path = 'connect/webhooks/{}/signing_secret');",
            webhook.trim_start_matches("connect_webhook:")
        ),
    )
    .await;
    assert_eq!(fiches, 0, "ancien secret détruit");
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            message(&generic(new.expose_secret(), body, "e"), body)
        )
        .await
        .status,
        200
    );
    let actions = audit_actions(&world, &webhook).await;
    for action in [
        "webhook.rotate_begin",
        "webhook.rotate",
        "webhook.rotate_finish",
        "webhook.rotate_abort",
    ] {
        assert!(actions.contains(&action.to_string()), "{action}");
    }
    // Retrait : toutes les fiches du point détruites
    hooks
        .webhooks
        .delete(&user, &webhook)
        .await
        .expect("retrait");
    let left: i64 = value(
        &world.bench.client,
        &format!(
            "RETURN count(SELECT id FROM secrets_secret WHERE string::starts_with(path, 'connect/webhooks/{}/'));",
            webhook.trim_start_matches("connect_webhook:")
        ),
    )
    .await;
    assert_eq!(left, 0);
}

#[tokio::test]
async fn a_google_channel_is_recreated_with_the_new_token_and_a_failure_is_abandoned() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("agenda", "test_echo", &["echo:read"], "jeton-agenda")
        .await;
    let expiration = ((now() + 7 * 24 * 3600) * 1000).to_string();
    world.provider.reply(
        "/v1/lists/chantiers/watch",
        Answer::json(
            200,
            json!({ "id": "canal-1", "resourceId": "ressource-1", "expiration": expiration }),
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
    let webhook = created.webhook.id.to_sql();
    let key = key_of(&created.url);
    let old_token = world.provider.received("/v1/lists/chantiers/watch")[0].json()["token"]
        .as_str()
        .expect("jeton")
        .to_string();

    // Échec chez le fournisseur : rotation abandonnée, nouveau secret détruit, canal inchangé
    // Écriture jamais reprise sur un 5xx : une seule réponse en panne suffit
    world
        .provider
        .reply("/v1/lists/chantiers/watch", Answer::json(500, json!({})));
    let failed = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: webhook.clone(),
                ..Default::default()
            },
        )
        .await
        .expect_err("fournisseur en panne");
    assert_eq!(failed.code(), "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED");
    let after = hooks
        .webhooks
        .reveal_url(&user, &webhook)
        .await
        .expect("adresse");
    assert_eq!(after.url.expose_secret(), created.url.expose_secret());
    let pending: i64 = value(
        &world.bench.client,
        "RETURN count(SELECT id FROM secrets_secret WHERE string::ends_with(path, '_r1'));",
    )
    .await;
    assert_eq!(pending, 0, "nouveau secret détruit à l'abandon");
    let state: Option<String> = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE subscription_id FROM ONLY {webhook});"),
    )
    .await;
    assert_eq!(state.as_deref(), Some("canal-1"));

    // Rotation : nouveau canal avec le nouveau jeton ; l'ancien reste ouvert jusqu'à la fin du
    // chevauchement (décision du CTO du 2026-12-02)
    world.provider.reply(
        "/v1/lists/chantiers/watch",
        Answer::json(
            200,
            json!({ "id": "canal-2", "resourceId": "ressource-2", "expiration": expiration }),
        ),
    );
    world
        .provider
        .reply("/v1/channels/stop", Answer::json(204, Value::Null));
    let rotated = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: webhook.clone(),
                ..Default::default()
            },
        )
        .await
        .expect("rotation");
    assert!(
        rotated.signing_secret.is_none(),
        "jeton du canal gardé par Lyxal"
    );
    assert_eq!(rotated.webhook.subscription_id.as_deref(), Some("canal-2"));
    assert_eq!(
        rotated.webhook.subscription_resource.as_deref(),
        Some("ressource-2")
    );
    let watches = world.provider.received("/v1/lists/chantiers/watch");
    let new_token = watches.last().expect("canal").json()["token"]
        .as_str()
        .expect("jeton")
        .to_string();
    assert_ne!(new_token, old_token);
    assert!(
        world.provider.received("/v1/channels/stop").is_empty(),
        "ancien canal gardé pendant le chevauchement"
    );
    assert_eq!(
        rotated.webhook.previous_subscription_id.as_deref(),
        Some("canal-1")
    );
    assert_eq!(
        rotated.webhook.previous_subscription_resource.as_deref(),
        Some("ressource-1")
    );
    // Les deux canaux livrent pendant le chevauchement : l'ancien avec l'ancien jeton
    for (token, channel, number) in [(&old_token, "canal-1", "7"), (&new_token, "canal-2", "8")] {
        let reply = deliver(
            &hooks.receiver,
            &key,
            incoming(
                &[
                    ("x-goog-channel-token", token),
                    ("x-goog-channel-id", channel),
                    ("x-goog-message-number", number),
                    ("x-goog-resource-state", "exists"),
                ],
                &[],
                b"",
            ),
        )
        .await;
        assert_eq!(reply.status, 200);
    }
    assert_eq!(inbox_count(&world).await, 2);
    // Le renouvellement ne touche que le canal en service
    let due = world
        .bench
        .store
        .webhook_renew_due(RenewDueParams {
            within: Some(std::time::Duration::from_secs(30 * 24 * 3600).into()),
            ..Default::default()
        })
        .await
        .expect("renouvellements");
    assert!(due
        .items
        .iter()
        .all(|item| item.subscription_id.as_deref() == Some("canal-2")));

    // Fin du chevauchement : l'ancien canal arrêté, puis l'ancien jeton détruit
    end_overlap(&world, &hooks, &webhook).await;
    let stop = world.provider.received("/v1/channels/stop");
    assert_eq!(stop.len(), 1);
    assert_eq!(
        stop[0].json(),
        json!({ "id": "canal-1", "resourceId": "ressource-1" })
    );
    assert_eq!(
        fiches(&world, "/signing_secret").await,
        0,
        "ancien jeton détruit"
    );
    let cleared: bool = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE previous_subscription IS NONE AND previous_secret_path IS NONE FROM ONLY {webhook});"),
    )
    .await;
    assert!(cleared, "ancien canal et ancien jeton oubliés");
}

#[tokio::test]
async fn a_stripe_endpoint_is_recreated_for_a_new_provider_secret() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("paiements", "test_echo", &["echo:read"], "jeton")
        .await;
    world.provider.reply(
        "/v1/webhook_endpoints",
        Answer::json(200, json!({ "id": "we_1", "secret": "whsec_ancien" })),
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
    let key = key_of(&created.url);
    world.provider.reply(
        "/v1/webhook_endpoints",
        Answer::json(200, json!({ "id": "we_2", "secret": "whsec_nouveau" })),
    );
    let webhook = created.webhook.id.to_sql();
    let rotated = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: webhook.clone(),
                ..Default::default()
            },
        )
        .await
        .expect("rotation");
    assert!(
        rotated.signing_secret.is_none(),
        "secret du fournisseur jamais rendu"
    );
    assert_eq!(rotated.webhook.subscription_id.as_deref(), Some("we_2"));
    assert_eq!(
        rotated.webhook.previous_subscription_id.as_deref(),
        Some("we_1")
    );
    // Ancien point gardé chez Stripe pendant le chevauchement (ses nouvelles tentatives, signées
    // avec l'ancien secret, sont reçues)
    assert!(world
        .provider
        .received("/v1/webhook_endpoints/we_1")
        .is_empty());
    let signed = |secret: &str, id: &str| {
        let body = format!(r#"{{"id":"{id}"}}"#);
        let at = now();
        let signature = format!(
            "t={at},v1={}",
            hmac_hex(secret, format!("{at}.{body}").as_bytes())
        );
        (signature, body)
    };
    for (secret, id) in [("whsec_ancien", "evt_1"), ("whsec_nouveau", "evt_2")] {
        let (signature, body) = signed(secret, id);
        let reply = deliver(
            &hooks.receiver,
            &key,
            incoming(&[("stripe-signature", &signature)], &[], body.as_bytes()),
        )
        .await;
        assert_eq!(reply.status, 200, "{secret}");
    }

    // Fin du chevauchement, suppression refusée par Stripe : échec compté, ancien secret gardé
    world
        .provider
        .reply("/v1/webhook_endpoints/we_1", Answer::json(500, json!({})));
    let previous = end_overlap(&world, &hooks, &webhook).await;
    assert_eq!((previous.removed, previous.failed), (0, 1));
    assert_eq!(
        world.provider.received("/v1/webhook_endpoints/we_1")[0].method,
        "DELETE"
    );
    let base = format!(
        "connect/webhooks/{}/signing_secret",
        webhook.trim_start_matches("connect_webhook:")
    );
    let old_fiche = format!("RETURN count(SELECT id FROM secrets_secret WHERE path = '{base}');");
    assert_eq!(
        value::<i64>(&world.bench.client, &old_fiche).await,
        1,
        "ancien secret gardé tant que l'ancien point existe chez Stripe"
    );
    let attempts: Option<i64> = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE previous_subscription.attempts FROM ONLY {webhook});"),
    )
    .await;
    assert_eq!(attempts, Some(1));
    assert_eq!(hooks.receiver.stats().counts().remote_delete_failed, 1);

    // Purge suivante : supprimé (réponse par défaut), puis l'ancien secret détruit
    let previous = end_overlap(&world, &hooks, &webhook).await;
    assert_eq!((previous.removed, previous.failed), (1, 0));
    assert_eq!(
        world.provider.received("/v1/webhook_endpoints/we_1").len(),
        2
    );
    assert_eq!(value::<i64>(&world.bench.client, &old_fiche).await, 0);
    let outcomes: Vec<String> = values(
        &world.bench.client,
        &format!(
            "SELECT VALUE event.details.outcome FROM connect_audit WHERE event.action = 'webhook.remote_delete' AND event.target = '{webhook}' AND event.details.previous = true ORDER BY seq ASC;"
        ),
    )
    .await;
    assert_eq!(outcomes, ["failed", "removed"]);
    let (signature, body) = signed("whsec_ancien", "evt_3");
    let reply = deliver(
        &hooks.receiver,
        &key,
        incoming(&[("stripe-signature", &signature)], &[], body.as_bytes()),
    )
    .await;
    assert_eq!(
        reply.status, 401,
        "ancien secret refusé après le chevauchement"
    );
}

#[tokio::test]
async fn a_point_removed_during_the_overlap_deletes_both_subscriptions() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("paiements", "test_echo", &["echo:read"], "jeton")
        .await;
    world.provider.reply(
        "/v1/webhook_endpoints",
        Answer::json(200, json!({ "id": "we_1", "secret": "whsec_ancien" })),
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
    let webhook = created.webhook.id.to_sql();
    world.provider.reply(
        "/v1/webhook_endpoints",
        Answer::json(200, json!({ "id": "we_2", "secret": "whsec_nouveau" })),
    );
    hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: webhook.clone(),
                ..Default::default()
            },
        )
        .await
        .expect("rotation");
    assert!(world
        .provider
        .received("/v1/webhook_endpoints/we_1")
        .is_empty());

    // Retrait pendant le chevauchement : le nouveau et l'ancien point supprimés chez Stripe
    let deleted = hooks
        .webhooks
        .delete(&user, &webhook)
        .await
        .expect("retrait");
    assert!(deleted.secret_destroyed_at.is_some());
    for path in ["/v1/webhook_endpoints/we_2", "/v1/webhook_endpoints/we_1"] {
        let calls = world.provider.received(path);
        assert_eq!(calls.len(), 1, "{path}");
        assert_eq!(calls[0].method, "DELETE");
    }
    let cleared: bool = value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE previous_subscription IS NONE AND previous_subscriptions_abandoned = 0 FROM ONLY {webhook});"),
    )
    .await;
    assert!(cleared, "ancien point supprimé, rien d'abandonné");
    let left: i64 = value(
        &world.bench.client,
        &format!(
            "RETURN count(SELECT id FROM secrets_secret WHERE string::starts_with(path, 'connect/webhooks/{}/'));",
            webhook.trim_start_matches("connect_webhook:")
        ),
    )
    .await;
    assert_eq!(left, 0);
    // Rien de plus pour la purge
    let previous = end_overlap(&world, &hooks, &webhook).await;
    assert_eq!(previous, PreviousCounts::default());
}

#[tokio::test]
async fn get_handshakes_answer_only_what_their_trigger_declares() {
    let world = world(&[WEBHOOK, TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("poignees", "test_echo", &["echo:read"], "jeton")
        .await;
    let create = |trigger: &str, supplied: Option<&str>| WebhookRequest {
        tenant: Some(TENANT.into()),
        connection: Some(connection.clone()),
        trigger: trigger.to_string(),
        signing_secret: supplied.map(secret),
        ..Default::default()
    };
    // Meta : jeton de vérification tiré par Lyxal, rendu une fois et réaffiché
    let meta = hooks
        .webhooks
        .create(&user, create("meta", Some("secret-app-meta")))
        .await
        .expect("Meta");
    let verify = meta.verify_token.expect("jeton de vérification");
    let meta_key = key_of(&meta.url);
    let ok = deliver(
        &hooks.receiver,
        &meta_key,
        get(&[
            ("hub.mode", "subscribe"),
            ("hub.verify_token", verify.expose_secret()),
            ("hub.challenge", "1158201444"),
        ]),
    )
    .await;
    assert_eq!((ok.status, ok.body.as_slice()), (200, &b"1158201444"[..]));
    let wrong = deliver(
        &hooks.receiver,
        &meta_key,
        get(&[
            ("hub.mode", "subscribe"),
            ("hub.verify_token", "faux"),
            ("hub.challenge", "1"),
        ]),
    )
    .await;
    assert_eq!((wrong.status, wrong.body.is_empty()), (403, true));
    let revealed = hooks
        .webhooks
        .reveal_url(&user, &meta.webhook.id.to_sql())
        .await
        .expect("adresse");
    assert_eq!(
        revealed
            .verify_token
            .expect("jeton réaffiché")
            .expose_secret(),
        verify.expose_secret()
    );
    // Message signé de Meta (HMAC du corps avec le secret de l'application)
    let body = br#"{"id":"m1","object":"whatsapp_business_account"}"#;
    let signature = format!("sha256={}", hmac_hex("secret-app-meta", body));
    assert_eq!(
        deliver(
            &hooks.receiver,
            &meta_key,
            incoming(&[("x-hub-signature-256", &signature)], &[], body)
        )
        .await
        .status,
        200
    );

    // Dropbox : défi renvoyé en texte, sans interprétation
    let dropbox = hooks
        .webhooks
        .create(&user, create("dropbox", Some("secret-app-dropbox")))
        .await
        .expect("Dropbox");
    let echoed = deliver(
        &hooks.receiver,
        &key_of(&dropbox.url),
        get(&[("challenge", "abc-123")]),
    )
    .await;
    assert_eq!(
        (echoed.status, echoed.body.as_slice()),
        (200, &b"abc-123"[..])
    );
    assert!(echoed
        .headers
        .iter()
        .any(|(name, value)| *name == "x-content-type-options" && value == "nosniff"));
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key_of(&dropbox.url),
            get(&[("challenge", "a\nb")])
        )
        .await
        .status,
        400
    );

    // X : réponse HMAC du jeton CRC
    let crc = hooks
        .webhooks
        .create(&user, create("crc", Some("secret-x")))
        .await
        .expect("X");
    let answer = deliver(
        &hooks.receiver,
        &key_of(&crc.url),
        get(&[("crc_token", "jeton-crc")]),
    )
    .await;
    assert_eq!(answer.status, 200);
    let answer: Value = serde_json::from_slice(&answer.body).expect("JSON");
    assert_eq!(
        answer["response_token"],
        format!(
            "sha256={}",
            STANDARD.encode(hmac_raw("secret-x", b"jeton-crc"))
        )
    );

    // GET d'un point sans poignée de main GET : 404 identique
    let manual = hooks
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
        .expect("générique");
    let refused = deliver(
        &hooks.receiver,
        &key_of(&manual.url),
        get(&[("challenge", "x")]),
    )
    .await;
    assert_eq!((refused.status, refused.body.is_empty()), (404, true));
}

#[tokio::test]
async fn post_handshakes_validate_zoom_and_learn_asana_and_notion_secrets_once() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("apprises", "test_echo", &["echo:read"], "jeton")
        .await;
    let create = |trigger: &str, supplied: Option<&str>| WebhookRequest {
        tenant: Some(TENANT.into()),
        connection: Some(connection.clone()),
        trigger: trigger.to_string(),
        signing_secret: supplied.map(secret),
        ..Default::default()
    };

    // Zoom : défi signé vérifié, puis jeton chiffré rendu
    let zoom = hooks
        .webhooks
        .create(&user, create("zoom", Some("secret-zoom")))
        .await
        .expect("Zoom");
    let body = br#"{"event":"endpoint.url_validation","payload":{"plainToken":"plain-1"}}"#;
    let at = now().to_string();
    let signed = format!(
        "v0={}",
        hmac_hex(
            "secret-zoom",
            format!("v0:{at}:{}", String::from_utf8_lossy(body)).as_bytes()
        )
    );
    let reply = deliver(
        &hooks.receiver,
        &key_of(&zoom.url),
        incoming(
            &[("x-zm-signature", &signed), ("x-zm-request-timestamp", &at)],
            &[],
            body,
        ),
    )
    .await;
    assert_eq!(reply.status, 200);
    let answer: Value = serde_json::from_slice(&reply.body).expect("JSON");
    assert_eq!(answer["plainToken"], "plain-1");
    assert_eq!(
        answer["encryptedToken"],
        hmac_hex("secret-zoom", b"plain-1")
    );
    assert_eq!(inbox_count(&world).await, 0, "défi jamais rangé");
    let unsigned = deliver(
        &hooks.receiver,
        &key_of(&zoom.url),
        incoming(&[], &[], body),
    )
    .await;
    assert_eq!(unsigned.status, 401, "défi non signé refusé");

    // Asana : secret reçu dans X-Hook-Secret, renvoyé, rangé une fois ; messages signés ensuite
    let asana = hooks
        .webhooks
        .create(&user, create("asana", None))
        .await
        .expect("Asana");
    assert!(asana.signing_secret.is_none());
    let asana_key = key_of(&asana.url);
    let early = deliver(
        &hooks.receiver,
        &asana_key,
        incoming(&[("x-hook-signature", "00")], &[], b"{}"),
    )
    .await;
    assert_eq!(early.status, 401, "aucun message avant le secret");
    let handshake = deliver(
        &hooks.receiver,
        &asana_key,
        incoming(&[("x-hook-secret", "secret-asana")], &[], b""),
    )
    .await;
    assert_eq!(handshake.status, 200);
    assert!(handshake
        .headers
        .contains(&("x-hook-secret", "secret-asana".to_string())));
    let again = deliver(
        &hooks.receiver,
        &asana_key,
        incoming(&[("x-hook-secret", "secret-voleur")], &[], b""),
    )
    .await;
    assert_eq!(again.status, 401, "second secret jamais accepté");
    let body = br#"{"events":[]}"#;
    let ok = deliver(
        &hooks.receiver,
        &asana_key,
        incoming(
            &[("x-hook-signature", &hmac_hex("secret-asana", body))],
            &[],
            body,
        ),
    )
    .await;
    assert_eq!(ok.status, 200);
    let forged = deliver(
        &hooks.receiver,
        &asana_key,
        incoming(
            &[("x-hook-signature", &hmac_hex("secret-voleur", body))],
            &[],
            body,
        ),
    )
    .await;
    assert_eq!(forged.status, 401);
    let rotation = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: asana.webhook.id.to_sql(),
                ..Default::default()
            },
        )
        .await
        .expect_err("secret de la poignée de main jamais changé par Lyxal");
    assert_eq!(rotation.code(), "CONNECT_WEBHOOK_STATE_INVALID");

    // Notion : jeton de vérification reçu dans le corps, rangé, réaffiché pour Notion
    let notion = hooks
        .webhooks
        .create(&user, create("notion", None))
        .await
        .expect("Notion");
    let notion_key = key_of(&notion.url);
    let token = deliver(
        &hooks.receiver,
        &notion_key,
        incoming(&[], &[], br#"{"verification_token":"secret_notion_1"}"#),
    )
    .await;
    assert_eq!(token.status, 200);
    let revealed = hooks
        .webhooks
        .reveal_url(&user, &notion.webhook.id.to_sql())
        .await
        .expect("adresse");
    assert_eq!(
        revealed
            .verification_token
            .expect("jeton Notion")
            .expose_secret(),
        "secret_notion_1"
    );
    let body = br#"{"id":"n1","type":"page.created"}"#;
    let ok = deliver(
        &hooks.receiver,
        &notion_key,
        incoming(
            &[(
                "x-notion-signature",
                &format!("sha256={}", hmac_hex("secret_notion_1", body)),
            )],
            &[],
            body,
        ),
    )
    .await;
    assert_eq!(ok.status, 200);
    // Aucun secret reçu dans la base
    let leaked: i64 = value(
        &world.bench.client,
        "RETURN count(SELECT id FROM connect_webhook WHERE string::contains(<string> $this, 'secret_notion_1') OR string::contains(<string> $this, 'secret-asana'));",
    )
    .await;
    assert_eq!(leaked, 0);
}

#[tokio::test]
async fn asymmetric_signatures_and_form_bodies_are_verified() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("signes", "test_echo", &["echo:read"], "jeton")
        .await;
    let create = |trigger: &str, supplied: &str| WebhookRequest {
        tenant: Some(TENANT.into()),
        connection: Some(connection.clone()),
        trigger: trigger.to_string(),
        signing_secret: Some(secret(supplied)),
        ..Default::default()
    };
    // Clé publique illisible : refusée, point retiré
    let refused = hooks
        .webhooks
        .create(&user, create("discord", "pas une clé"))
        .await
        .expect_err("clé illisible");
    assert_eq!(refused.code(), "CONNECT_INVALID_PARAMETERS");

    // Discord (Ed25519 de « horodatage + corps »)
    let signing = Ed25519SigningKey::generate().expect("clé");
    let public: String = signing
        .public_key()
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let discord = hooks
        .webhooks
        .create(&user, create("discord", &public))
        .await
        .expect("Discord");
    let body = br#"{"type":1,"id":"d1"}"#;
    let at = now().to_string();
    let data = [at.as_bytes(), body].concat();
    let signature: String = signing
        .sign(&data)
        .expect("signature")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let ok = deliver(
        &hooks.receiver,
        &key_of(&discord.url),
        incoming(
            &[
                ("x-signature-ed25519", &signature),
                ("x-signature-timestamp", &at),
            ],
            &[],
            body,
        ),
    )
    .await;
    assert_eq!(ok.status, 200);
    let tampered = deliver(
        &hooks.receiver,
        &key_of(&discord.url),
        incoming(
            &[
                ("x-signature-ed25519", &signature),
                ("x-signature-timestamp", &at),
            ],
            &[],
            br#"{"type":2}"#,
        ),
    )
    .await;
    assert_eq!(tampered.status, 401);

    // Wise (RS256 du corps, clé publique PEM)
    let rsa = RsaSigningKey::generate(RsaModulusBits::Rsa2048).expect("clé RSA");
    let pem = format!(
        "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----",
        STANDARD.encode(rsa.public_key().to_spki_der())
    );
    let wise = hooks
        .webhooks
        .create(&user, create("wise", &pem))
        .await
        .expect("Wise");
    let body = br#"{"event_type":"transfers#state-change"}"#;
    let signature = STANDARD.encode(rsa.sign_rs256(body).expect("signature"));
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key_of(&wise.url),
            incoming(&[("x-signature-sha256", &signature)], &[], body)
        )
        .await
        .status,
        200
    );

    // Twilio (HMAC-SHA1 de l'adresse et des paramètres triés), corps de formulaire rangé en objet
    let twilio = hooks
        .webhooks
        .create(&user, create("twilio", "tw"))
        .await
        .expect("Twilio");
    assert!(twilio.url.expose_secret().starts_with(PUBLIC));
    let form = b"MessageSid=SM1&From=%2B33600000000&Body=Bonjour";
    // Adresse publique telle que l'hôte la remet (fixée ici) ; signature de référence calculée
    // hors de Lyxal (HMAC-SHA1 de l'adresse puis Body, From, MessageSid triés, clé « tw ») :
    // lyxal_crypto vérifie le SHA-1 sans le signer
    let url = "https://console.lyxal.test/api/v1/connect/webhooks/cle";
    let expected = "P+HwUXJJXrID20ccUa/+cCXSMf8=";
    let mut signed = incoming(&[("x-twilio-signature", expected)], &[], form);
    signed.url = Some(url.to_string());
    assert_eq!(
        deliver(&hooks.receiver, &key_of(&twilio.url), signed)
            .await
            .status,
        200
    );
    let stored: Value = value(
        &world.bench.client,
        "RETURN (SELECT VALUE body FROM ONLY connect_inbox WHERE provider_event_id = 'SM1' LIMIT 1);",
    )
    .await;
    assert_eq!(
        stored,
        json!({ "MessageSid": "SM1", "From": "+33600000000", "Body": "Bonjour" })
    );
    let mut without_url = incoming(&[("x-twilio-signature", expected)], &[], form);
    without_url.url = None;
    assert_eq!(
        deliver(&hooks.receiver, &key_of(&twilio.url), without_url)
            .await
            .status,
        401
    );

    // Svix (PayFit) : HMAC-SHA256 de « identifiant.horodatage.corps », clé décodée du secret
    // saisi en Base64 (préfixe whsec_ facultatif), liste « v1,<signature> » séparée par des espaces
    let signing_key = "cle-de-signature-svix-d-essai-32";
    let whsec = format!("whsec_{}", STANDARD.encode(signing_key));
    let unreadable = hooks
        .webhooks
        .create(&user, create("svix", "whsec_pas du base64 !"))
        .await
        .expect_err("secret mal encodé");
    assert_eq!(unreadable.code(), "CONNECT_INVALID_PARAMETERS");
    let svix = hooks
        .webhooks
        .create(&user, create("svix", &whsec))
        .await
        .expect("Svix");
    let body = br#"{"type":"contract.created","id":"evt_1"}"#;
    let at = now().to_string();
    let signed = |id: &str, at: &str| {
        let data = [id.as_bytes(), b".", at.as_bytes(), b".", body.as_slice()].concat();
        STANDARD.encode(hmac_raw(signing_key, &data))
    };
    let good = format!("v1,AAAA v1,{}", signed("msg_1", &at));
    let send = |id: &str, at: &str, signature: &str| {
        incoming(
            &[
                ("svix-id", id),
                ("svix-timestamp", at),
                ("svix-signature", signature),
            ],
            &[],
            body,
        )
    };
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key_of(&svix.url),
            send("msg_1", &at, &good)
        )
        .await
        .status,
        200
    );
    // Message redélivré (même svix-id) : accepté, rangé une seule fois
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key_of(&svix.url),
            send("msg_1", &at, &good)
        )
        .await
        .status,
        200
    );
    let stored: i64 = value(
        &world.bench.client,
        "RETURN count(SELECT id FROM connect_inbox WHERE provider_event_id = 'msg_1');",
    )
    .await;
    assert_eq!(stored, 1);
    // Identifiant changé, horodatage ancien, signature d'une autre version : refusés
    let old = (now() - 3600).to_string();
    for refused in [
        send("msg_2", &at, &good),
        send("msg_1", &old, &format!("v1,{}", signed("msg_1", &old))),
        send("msg_1", &at, &format!("v2,{}", signed("msg_1", &at))),
    ] {
        assert_eq!(
            deliver(&hooks.receiver, &key_of(&svix.url), refused)
                .await
                .status,
            401
        );
    }
}

#[tokio::test]
async fn lot_b_subscriptions_are_created_rotated_and_deleted_at_the_provider() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection(
            "lotb",
            "test_echo",
            &["echo:read", "echo:write"],
            "jeton-lotb",
        )
        .await;

    // GitHub : crochet créé avec le secret tiré par Lyxal, secret changé en place, crochet supprimé
    world.provider.reply(
        "/v1/repos/lyxal/os/hooks",
        Answer::json(201, json!({ "id": 77 })),
    );
    let repo = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "repo".into(),
                config: Some(json!({ "owner": "lyxal", "repo": "os" })),
                ..Default::default()
            },
        )
        .await
        .expect("crochet GitHub");
    assert_eq!(repo.webhook.subscription_id.as_deref(), Some("77"));
    let hook = world.provider.received("/v1/repos/lyxal/os/hooks")[0].json();
    assert_eq!(hook["events"], json!(["push"]));
    assert_eq!(hook["config"]["url"], repo.url.expose_secret());
    let first_secret = hook["config"]["secret"]
        .as_str()
        .expect("secret")
        .to_string();
    let body = br#"{"zen":"ok"}"#;
    let key = key_of(&repo.url);
    let signature = format!("sha256={}", hmac_hex(&first_secret, body));
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key,
            incoming(
                &[
                    ("x-hub-signature-256", &signature),
                    ("x-github-delivery", "g1"),
                    ("x-github-event", "ping")
                ],
                &[],
                body
            ),
        )
        .await
        .status,
        200
    );
    world.provider.reply(
        "/v1/repos/lyxal/os/hooks/77",
        Answer::json(200, json!({ "id": 77 })),
    );
    let rotated = hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: repo.webhook.id.to_sql(),
                ..Default::default()
            },
        )
        .await
        .expect("rotation GitHub");
    assert_eq!(
        rotated.webhook.subscription_id.as_deref(),
        Some("77"),
        "crochet modifié en place"
    );
    let patch = &world.provider.received("/v1/repos/lyxal/os/hooks/77")[0];
    assert_eq!(patch.method, "PATCH");
    let second_secret = patch.json()["config"]["secret"]
        .as_str()
        .expect("secret")
        .to_string();
    assert_ne!(second_secret, first_secret);
    for (secret, id) in [(&first_secret, "g2"), (&second_secret, "g3")] {
        let signature = format!("sha256={}", hmac_hex(secret, body));
        assert_eq!(
            deliver(
                &hooks.receiver,
                &key,
                incoming(
                    &[
                        ("x-hub-signature-256", &signature),
                        ("x-github-delivery", id)
                    ],
                    &[],
                    body
                )
            )
            .await
            .status,
            200
        );
    }
    world.provider.reply(
        "/v1/repos/lyxal/os/hooks/77",
        Answer::json(204, Value::Null),
    );
    hooks
        .webhooks
        .delete(&user, &repo.webhook.id.to_sql())
        .await
        .expect("retrait");
    let calls = world.provider.received("/v1/repos/lyxal/os/hooks/77");
    assert_eq!(calls.last().expect("suppression").method, "DELETE");

    // Brevo : jeton porteur envoyé à la création, rendu en Authorization ; changé par PUT
    world
        .provider
        .reply("/v1/webhooks", Answer::json(201, json!({ "id": 12 })));
    let brevo = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "brevo".into(),
                ..Default::default()
            },
        )
        .await
        .expect("webhook Brevo");
    let sent = world.provider.received("/v1/webhooks")[0].json();
    assert_eq!(sent["auth"]["type"], "bearer");
    assert_eq!(sent["type"], "transactional");
    let token = sent["auth"]["token"].as_str().expect("jeton").to_string();
    let body = br#"{"event":"delivered","message-id":"b1"}"#;
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key_of(&brevo.url),
            incoming(&[("authorization", &format!("Bearer {token}"))], &[], body)
        )
        .await
        .status,
        200
    );
    world
        .provider
        .reply("/v1/webhooks/12", Answer::json(204, Value::Null));
    hooks
        .webhooks
        .rotate(
            &user,
            WebhookRotateRequest {
                webhook: brevo.webhook.id.to_sql(),
                ..Default::default()
            },
        )
        .await
        .expect("rotation Brevo");
    assert_eq!(world.provider.received("/v1/webhooks/12")[0].method, "PUT");

    // Shopify : mutation GraphQL, secret de l'application saisi et jamais envoyé
    world.provider.reply(
        "/v1/graphql.json",
        Answer::json(200, json!({ "data": { "webhookSubscriptionCreate": { "webhookSubscription": { "id": "gid://shopify/WebhookSubscription/5" }, "userErrors": [] } } })),
    );
    let shop = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "shop".into(),
                signing_secret: Some(secret("secret-app-shopify")),
                ..Default::default()
            },
        )
        .await
        .expect("abonnement Shopify");
    assert_eq!(
        shop.webhook.subscription_id.as_deref(),
        Some("gid://shopify/WebhookSubscription/5")
    );
    let mutation = world.provider.received("/v1/graphql.json")[0].json();
    assert_eq!(mutation["variables"]["topic"], "ORDERS_CREATE");
    assert!(!mutation.to_string().contains("secret-app-shopify"));
    let body = br#"{"id":1001}"#;
    let signature = STANDARD.encode(hmac_raw("secret-app-shopify", body));
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key_of(&shop.url),
            incoming(
                &[
                    ("x-shopify-hmac-sha256", &signature),
                    ("x-shopify-webhook-id", "s1")
                ],
                &[],
                body
            )
        )
        .await
        .status,
        200
    );
    // Erreur de la mutation : point retiré
    world.provider.reply(
        "/v1/graphql.json",
        Answer::json(200, json!({ "data": { "webhookSubscriptionCreate": { "webhookSubscription": null, "userErrors": [{ "field": ["topic"], "message": "invalid" }] } } })),
    );
    let failed = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "shop".into(),
                signing_secret: Some(secret("secret-app-shopify")),
                ..Default::default()
            },
        )
        .await
        .expect_err("mutation refusée");
    assert_eq!(failed.code(), "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED");

    // Qonto : secret rendu une fois par le fournisseur
    world.provider.reply(
        "/v1/v2/webhook_subscriptions",
        Answer::json(
            201,
            json!({ "webhook_subscription": { "id": "ws_1", "secret": "secret-qonto" } }),
        ),
    );
    let bank = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "bank".into(),
                ..Default::default()
            },
        )
        .await
        .expect("abonnement Qonto");
    assert_eq!(bank.webhook.subscription_id.as_deref(), Some("ws_1"));
    assert_eq!(
        world.provider.received("/v1/v2/webhook_subscriptions")[0].json()["types"],
        json!(["transaction.created"])
    );
    let body = br#"{"id":"q1"}"#;
    assert_eq!(
        deliver(
            &hooks.receiver,
            &key_of(&bank.url),
            incoming(
                &[("x-qonto-signature", &hmac_hex("secret-qonto", body))],
                &[],
                body
            )
        )
        .await
        .status,
        200
    );
    let state: Vec<WebhookState> = vec![bank.webhook.state];
    assert_eq!(state, vec![WebhookState::Active]);
}

/// Nombre de fiches du coffre-fort dont le chemin finit par `suffix`.
async fn fiches(world: &crate::execute::World, suffix: &str) -> i64 {
    value(
        &world.bench.client,
        &format!("RETURN count(SELECT id FROM secrets_secret WHERE string::ends_with(path, '{suffix}'));"),
    )
    .await
}

/// Fin du chevauchement simulée, puis purge comme la tâche `connect.purge` : anciens
/// abonnements recréés supprimés chez le fournisseur, puis `fn::connect_purge_due`.
async fn end_overlap(
    world: &crate::execute::World,
    hooks: &crate::webhook::Hooks,
    webhook: &str,
) -> PreviousCounts {
    run(
        &world.bench.client,
        &format!("UPDATE {webhook} SET previous_valid_until = time::now() - 1m WHERE previous_valid_until IS NOT NONE;"),
    )
    .await;
    let previous = hooks
        .webhooks
        .remove_previous_subscriptions(None)
        .await
        .expect("anciens abonnements");
    world
        .bench
        .store
        .purge_due(PurgeParams::default())
        .await
        .expect("purge");
    previous
}

/// Statut de la réception d'un message GitHub signé par `secret`.
async fn github_status(
    hooks: &crate::webhook::Hooks,
    key: &str,
    secret: &str,
    delivery: &str,
) -> u16 {
    let body = br#"{"zen":"ok"}"#;
    let signature = format!("sha256={}", hmac_hex(secret, body));
    deliver(
        &hooks.receiver,
        key,
        incoming(
            &[
                ("x-hub-signature-256", &signature),
                ("x-github-delivery", delivery),
            ],
            &[],
            body,
        ),
    )
    .await
    .status
}

/// Secret envoyé dans le `PATCH` d'un crochet GitHub.
fn patched_secret(call: &crate::provider::Received) -> String {
    assert_eq!(call.method, "PATCH");
    call.json()["config"]["secret"]
        .as_str()
        .expect("secret")
        .to_string()
}

#[tokio::test]
async fn an_in_place_rotation_with_an_unknown_outcome_never_destroys_a_secret_the_provider_may_use()
{
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection(
            "inconnue",
            "test_echo",
            &["echo:read", "echo:write"],
            "jeton-inconnue",
        )
        .await;
    world.provider.reply(
        "/v1/repos/lyxal/os/hooks",
        Answer::json(201, json!({ "id": 77 })),
    );
    let repo = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection.clone()),
                trigger: "repo".into(),
                config: Some(json!({ "owner": "lyxal", "repo": "os" })),
                ..Default::default()
            },
        )
        .await
        .expect("crochet GitHub");
    let webhook = repo.webhook.id.to_sql();
    let key = key_of(&repo.url);
    let first = world.provider.received("/v1/repos/lyxal/os/hooks")[0].json()["config"]["secret"]
        .as_str()
        .expect("secret")
        .to_string();
    let hook = "/v1/repos/lyxal/os/hooks/77";
    let request = || WebhookRotateRequest {
        webhook: webhook.clone(),
        ..Default::default()
    };

    // 1. Issue inconnue (5xx d'une écriture), écriture réémise et confirmée : bascule ordinaire
    world.provider.reply(hook, Answer::json(503, json!({})));
    world
        .provider
        .reply(hook, Answer::json(200, json!({ "id": 77 })));
    let rotated = hooks
        .webhooks
        .rotate(&user, request())
        .await
        .expect("écriture réémise et confirmée");
    assert!(rotated.webhook.rotation_unsettled_at.is_none());
    let calls = world.provider.received(hook);
    assert_eq!(calls.len(), 2, "même écriture réémise une fois");
    let second = patched_secret(&calls[1]);
    assert_eq!(patched_secret(&calls[0]), second, "écriture idempotente");
    assert_eq!(github_status(&hooks, &key, &second, "u1").await, 200);
    end_overlap(&world, &hooks, &webhook).await;
    hooks.receiver.forget(&webhook);
    assert_eq!(github_status(&hooks, &key, &first, "u2").await, 401);

    // 2. Issue inconnue, réémission en échec, ancien secret rendu et confirmé : abandon sûr
    world.provider.reply(hook, Answer::json(503, json!({})));
    world.provider.reply(hook, Answer::json(503, json!({})));
    world
        .provider
        .reply(hook, Answer::json(200, json!({ "id": 77 })));
    let failed = hooks
        .webhooks
        .rotate(&user, request())
        .await
        .expect_err("ancien secret rendu");
    assert_eq!(failed.code(), "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED");
    let calls = world.provider.received(hook);
    assert_eq!(calls.len(), 5);
    let tried = patched_secret(&calls[2]);
    assert_ne!(tried, second);
    assert_eq!(patched_secret(&calls[3]), tried);
    assert_eq!(patched_secret(&calls[4]), second, "ancien secret rendu");
    assert_eq!(fiches(&world, "_r2").await, 0, "nouveau secret détruit");
    assert_eq!(github_status(&hooks, &key, &second, "u3").await, 200);
    assert_eq!(github_status(&hooks, &key, &tried, "u4").await, 401);

    // 3. Rien de confirmé (écriture, réémission et rendu en échec) : bascule à issue inconnue,
    // les deux secrets acceptés, aucun détruit, même après la fin du chevauchement
    for _ in 0..3 {
        world.provider.reply(hook, Answer::json(503, json!({})));
    }
    let unsettled = hooks
        .webhooks
        .rotate(&user, request())
        .await
        .expect("bascule à issue inconnue");
    assert!(unsettled.webhook.rotation_unsettled_at.is_some());
    assert_eq!(unsettled.webhook.rotations_unsettled, 1);
    let calls = world.provider.received(hook);
    assert_eq!(calls.len(), 8);
    let third = patched_secret(&calls[5]);
    assert_eq!(patched_secret(&calls[6]), third);
    assert_eq!(patched_secret(&calls[7]), second, "rendu de l'ancien tenté");
    assert_eq!(fiches(&world, "_r3").await, 1, "nouveau secret gardé");
    assert_eq!(github_status(&hooks, &key, &second, "u5").await, 200);
    assert_eq!(github_status(&hooks, &key, &third, "u6").await, 200);
    end_overlap(&world, &hooks, &webhook).await;
    hooks.receiver.forget(&webhook);
    assert_eq!(
        github_status(&hooks, &key, &second, "u7").await,
        200,
        "ancien secret gardé tant que l'issue est inconnue"
    );
    assert_eq!(
        fiches(&world, "_r1").await,
        1,
        "ancien secret jamais détruit"
    );

    // Tâche connect.webhook_renew : nouveau secret réécrit chez le fournisseur, issue levée
    let due = world
        .bench
        .store
        .webhook_renew_due(RenewDueParams::default())
        .await
        .expect("à reprendre");
    let item = due
        .items
        .iter()
        .find(|item| item.webhook.to_sql() == webhook)
        .expect("bascule à issue inconnue reprise");
    assert!(item.unsettled);
    world
        .provider
        .reply(hook, Answer::json(200, json!({ "id": 77 })));
    let settled = hooks.webhooks.settle(item).await.expect("issue confirmée");
    assert!(settled.rotation_unsettled_at.is_none());
    assert_eq!(patched_secret(&world.provider.received(hook)[8]), third);
    let actions = audit_actions(&world, &webhook).await;
    assert!(actions.contains(&"webhook.rotate_unsettled".to_string()));
    assert!(actions.contains(&"webhook.rotate_settled".to_string()));
    // Ancien secret accepté encore une heure, puis détruit par la purge
    assert_eq!(github_status(&hooks, &key, &second, "u8").await, 200);
    end_overlap(&world, &hooks, &webhook).await;
    hooks.receiver.forget(&webhook);
    assert_eq!(fiches(&world, "_r1").await, 0);
    assert_eq!(github_status(&hooks, &key, &second, "u9").await, 401);
    assert_eq!(github_status(&hooks, &key, &third, "u10").await, 200);
}

#[tokio::test]
async fn a_handshake_secret_reservation_left_by_a_stopped_node_is_resumed() {
    let world = world(&[TEST_ECHO]).await;
    let user = wanda(&world).await;
    let hooks = hooks(&world, RateLimits::default());
    let connection = world
        .oauth_connection("arret", "test_echo", &["echo:read"], "jeton")
        .await;
    let asana = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some(connection),
                trigger: "asana".into(),
                ..Default::default()
            },
        )
        .await
        .expect("Asana");
    let webhook = asana.webhook.id.to_sql();
    let key = key_of(&asana.url);
    let handshake = |secret: &str| incoming(&[("x-hook-secret", secret)], &[], b"");
    // Nœud arrêté entre la réservation et le rangement du secret
    let reserved = world
        .bench
        .store
        .webhook_secret_learn(WebhookLearnParams::new(
            webhook.clone(),
            WebhookLearnStep::Reserve,
            None,
        ))
        .await
        .expect("réservation");
    assert!(reserved.token.is_some() && reserved.secret_learned_at.is_none());
    assert_eq!(
        deliver(&hooks.receiver, &key, handshake("secret-pendant"))
            .await
            .status,
        403,
        "réservation vivante"
    );
    // Réservation échue : la poignée de main suivante la reprend et range son secret
    run(
        &world.bench.client,
        &format!("UPDATE {webhook} SET secret_learning.until = time::now() - 1s;"),
    )
    .await;
    let resumed = deliver(&hooks.receiver, &key, handshake("secret-asana")).await;
    assert_eq!(resumed.status, 200, "réservation échue reprise");
    let body = br#"{"events":[]}"#;
    let signed = |secret: &str| {
        let signature = hmac_hex(secret, body);
        incoming(&[("x-hook-signature", &signature)], &[], body)
    };
    assert_eq!(
        deliver(&hooks.receiver, &key, signed("secret-asana"))
            .await
            .status,
        200
    );
    // Secret rangé et confirmé : plus aucun autre
    assert_eq!(
        deliver(&hooks.receiver, &key, handshake("secret-voleur"))
            .await
            .status,
        401
    );
    let late = world
        .bench
        .store
        .webhook_secret_learn(WebhookLearnParams::new(
            webhook.clone(),
            WebhookLearnStep::Confirm,
            reserved.token.clone(),
        ))
        .await
        .expect_err("réservation perdue");
    assert!(late.is_business_code("CONNECT_HANDSHAKE_INVALID"));
    assert_eq!(
        deliver(&hooks.receiver, &key, signed("secret-voleur"))
            .await
            .status,
        401
    );
}
