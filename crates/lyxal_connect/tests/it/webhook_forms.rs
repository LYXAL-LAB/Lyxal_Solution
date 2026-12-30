//! Formes de webhooks du lot F5, avec les déclencheurs des connecteurs livrés : corps en
//! tableau à la racine (un message rangé et dédoublonné par élément, signature du corps entier
//! d'abord), contenus signés `body+url`, `body+timestamp`, `timestamp:body` et horodatage en date
//! RFC 3339, contrôle de l'adresse par `HEAD`, requête d'activation de WooCommerce.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_connect::models::AppCreateParams;
use lyxal_connect::{Incoming, RateLimits, WebhookRequest};
use lyxal_crypto::{sign_external_hmac_sha256, ExternalHmacKey, SecretBytes};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{package, world, World, TENANT};
use crate::support::{run, values};
use crate::webhook::{deliver, hooks, inbox_count, incoming, key_of, now, secret, wanda, Hooks};

const SECRET: &str = "secret-de-signature-essai";
/// Adresse appelée par le fournisseur (contenus signés avec l'adresse).
const URL: &str = "https://console.lyxal.test/crochet";

fn tag(secret: &str, data: &[u8]) -> [u8; 32] {
    let key =
        ExternalHmacKey::import(SecretBytes::new(secret.as_bytes().to_vec()).expect("octets"))
            .expect("clé");
    sign_external_hmac_sha256(&key, data).expect("signature")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Date RFC 3339 de l'instant `at` (secondes Unix).
fn date(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0)
        .expect("date")
        .to_rfc3339()
}

/// Banc du connecteur `connector`, connexion de l'organisation, point d'arrivée de son
/// déclencheur `trigger`, clé d'adresse.
async fn endpoint(connector: &str, trigger: &str, signing: &str) -> (World, Hooks, String) {
    let world = world(&[package(connector)]).await;
    let user = wanda(&world).await;
    run(
        &world.bench.client,
        &format!(
            "CREATE connect_connection:essai CONTENT {{ tenant: {TENANT}, connector: '{connector}', major: 0, auth_mode: 'bearer', visibility: 'organization', label: '{connector}', secret_path: 'connect/connections/essai/credentials', state: 'active', created_by: 'system' }};",
        ),
    )
    .await;
    let hooks = hooks(&world, RateLimits::default());
    let created = hooks
        .webhooks
        .create(
            &user,
            WebhookRequest {
                tenant: Some(TENANT.into()),
                connection: Some("connect_connection:essai".into()),
                trigger: trigger.into(),
                signing_secret: Some(secret(signing)),
                ..Default::default()
            },
        )
        .await
        .expect("point d'arrivée");
    let key = key_of(&created.url);
    (world, hooks, key)
}

fn post(headers: &[(&str, &str)], body: &[u8]) -> Incoming {
    Incoming {
        method: "POST".into(),
        url: Some(URL.into()),
        ..incoming(headers, &[], body)
    }
}

fn head() -> Incoming {
    Incoming {
        method: "HEAD".into(),
        ..incoming(&[], &[], b"")
    }
}

/// Identifiants, types et corps des messages rangés, dans l'ordre des identifiants.
async fn stored(world: &World) -> Vec<Value> {
    values(
        &world.bench.client,
        "SELECT VALUE [provider_event_id, event_type, body] FROM (SELECT provider_event_id, event_type, body FROM connect_inbox ORDER BY provider_event_id ASC);",
    )
    .await
}

#[tokio::test]
async fn a_root_array_is_stored_item_by_item_after_its_signature() {
    let token = "quickbooks-test-verifier-token";
    let (world, hooks, key) = endpoint("quickbooks", "events", token).await;
    // Corps et signature d'un exemple public de vérification du jeton d'Intuit
    let body = br#"[{"specversion":"1.0","id":"88cd52aa-33b6-4351-9aa4-47572edbd068","type":"qbo.account.created.v1","intuitentityid":"1234","intuitaccountid":"310687"}]"#;
    let signature = "PTs9BSwjYqOgFhLMBnVFCOlBZ+EC6WWqVDBTUoSfxH8=";
    let sent = |signature: &str, body: &[u8]| {
        post(
            &[
                ("intuit-signature", signature),
                (
                    "content-type",
                    "application/cloudevents-batch+json; charset=utf-8",
                ),
            ],
            body,
        )
    };
    let reply = deliver(&hooks.receiver, &key, sent(signature, body)).await;
    assert_eq!(reply.status, 200);
    let rows = stored(&world).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0][0], "88cd52aa-33b6-4351-9aa4-47572edbd068");
    assert_eq!(rows[0][1], "qbo.account.created.v1");
    // L'élément est rangé, pas le tableau
    assert_eq!(rows[0][2]["intuitaccountid"], "310687");

    // Lot qui répète l'élément déjà rangé : seul le nouveau est ajouté
    let batch = br#"[{"id":"88cd52aa-33b6-4351-9aa4-47572edbd068","type":"qbo.account.created.v1"},{"id":"evt-2","type":"qbo.invoice.created.v1"}]"#;
    let signed = STANDARD.encode(tag(token, batch));
    let reply = deliver(&hooks.receiver, &key, sent(&signed, batch)).await;
    assert_eq!(reply.status, 200);
    assert_eq!(inbox_count(&world).await, 2);
    assert_eq!(hooks.receiver.stats().counts().duplicates, 1);

    // Un octet changé dans un seul élément : tout le lot est refusé
    let tampered = br#"[{"id":"evt-3","type":"a"},{"id":"evt-4","type":"b"}]"#;
    let reply = deliver(&hooks.receiver, &key, sent(&signed, tampered)).await;
    assert_eq!(reply.status, 401);
    // Lots refusés même bien signés : vide, plus de 500 éléments, élément qui n'est pas un objet,
    // objet au lieu du tableau déclaré
    let many = serde_json::to_vec(&vec![json!({ "id": "x" }); 501]).expect("JSON");
    for refused in [
        b"[]".as_slice(),
        many.as_slice(),
        br#"[{"id":"evt-5"},"texte"]"#.as_slice(),
        br#"{"id":"evt-6"}"#.as_slice(),
    ] {
        let signed = STANDARD.encode(tag(token, refused));
        let reply = deliver(&hooks.receiver, &key, sent(&signed, refused)).await;
        assert_eq!(reply.status, 400);
    }
    assert_eq!(inbox_count(&world).await, 2, "rien d'un lot refusé");
}

/// Xero contrôle l'adresse par des lots vides (« intent to receive ») : `200` si la signature est
/// bonne, `401` sinon ; rien n'est rangé. Un lot vide sans signature vérifiable reste refusé.
#[tokio::test]
async fn xero_checks_its_address_with_a_signed_empty_batch() {
    let (world, hooks, key) = endpoint("xero", "events", SECRET).await;
    let sent = |signature: &str, body: &[u8]| post(&[("x-xero-signature", signature)], body);
    let empty =
        br#"{"events":[],"firstEventSequence":0,"lastEventSequence":0,"entropy":"EXEMPLE"}"#;
    let signed = STANDARD.encode(tag(SECRET, empty));
    let reply = deliver(&hooks.receiver, &key, sent(&signed, empty)).await;
    assert_eq!(reply.status, 200);
    let wrong = STANDARD.encode(tag("autre-secret-de-signature", empty));
    let reply = deliver(&hooks.receiver, &key, sent(&wrong, empty)).await;
    assert_eq!(reply.status, 401);
    // Liste absente, même bien signée : refusée
    let absent = br#"{"firstEventSequence":0,"lastEventSequence":0}"#;
    let signed = STANDARD.encode(tag(SECRET, absent));
    let reply = deliver(&hooks.receiver, &key, sent(&signed, absent)).await;
    assert_eq!(reply.status, 400);
    assert_eq!(inbox_count(&world).await, 0);

    let batch = br#"{"events":[{"resourceId":"55d84274-a3da-4829-a7c0-0cab601b95cc","tenantId":"aef86862-2015-4b6b-88bc-d89032cecc50","eventCategory":"INVOICE","eventType":"CREATE","eventDateUtc":"2026-12-02T00:44:09.923"},{"resourceId":"717f2bfc-c6d4-41fd-b238-3f2f0c0cf777","tenantId":"aef86862-2015-4b6b-88bc-d89032cecc50","eventCategory":"CONTACT","eventType":"UPDATE","eventDateUtc":"2026-12-02T00:44:10.120"}],"firstEventSequence":1,"lastEventSequence":2,"entropy":"EXEMPLE"}"#;
    let signed = STANDARD.encode(tag(SECRET, batch));
    for _ in 0..2 {
        let reply = deliver(&hooks.receiver, &key, sent(&signed, batch)).await;
        assert_eq!(reply.status, 200);
    }
    let mut kinds: Vec<_> = stored(&world)
        .await
        .into_iter()
        .map(|r| r[1].clone())
        .collect();
    kinds.sort_by_key(ToString::to_string);
    assert_eq!(kinds, [json!("CONTACT"), json!("INVOICE")]);
}

/// MyUnisoft signe « corps + date » (en-tête `date` en millisecondes, signature hexadécimale) et
/// remet un tableau d'événements sans identifiant propre : l'empreinte de l'élément écarte un renvoi.
#[tokio::test]
async fn myunisoft_signs_the_body_followed_by_the_date_header() {
    let (world, hooks, key) = endpoint("myunisoft", "events", SECRET).await;
    let body = br#"[{"name":"connector","operation":"CREATE","scope":{"schemaId":1,"accountingFolderId":409},"data":{"id":1,"code":"JFAC"},"webhookId":"83c22567-fd2f-4a50-abbb-48aedefdcfa5","createdAt":1678457043533},{"name":"document","operation":"CREATE","scope":{"schemaId":1},"data":{"id":"7"},"webhookId":"83c22567-fd2f-4a50-abbb-48aedefdcfa5","createdAt":1678457043534}]"#;
    let at = |shift: i64| (chrono::Utc::now().timestamp_millis() + shift).to_string();
    let signed = |date: &str| {
        let mut content = body.to_vec();
        content.extend_from_slice(date.as_bytes());
        hex(&tag(SECRET, &content))
    };
    let date = at(0);
    let signature = signed(&date);
    for _ in 0..2 {
        let sent = post(&[("date", &date), ("signature", &signature)], body);
        assert_eq!(deliver(&hooks.receiver, &key, sent).await.status, 200);
    }
    assert_eq!(inbox_count(&world).await, 2);
    // Date changée après la signature, ou trop ancienne : refusée
    let other = at(1000);
    let sent = post(&[("date", &other), ("signature", &signature)], body);
    assert_eq!(deliver(&hooks.receiver, &key, sent).await.status, 401);
    let old = at(-3_600_000);
    let signature = signed(&old);
    let sent = post(&[("date", &old), ("signature", &signature)], body);
    assert_eq!(deliver(&hooks.receiver, &key, sent).await.status, 401);
    assert_eq!(inbox_count(&world).await, 2);
}

/// GitLab : jeton de signature au format « Standard Webhooks » (`whsec_` et Base64), ou jeton secret
/// des anciennes installations ; un renvoi porte le même identifiant et n'est rangé qu'une fois.
#[tokio::test]
async fn gitlab_signs_its_events_or_sends_its_secret_token() {
    let signing_key = "cle-de-signature-de-32-caracteres";
    let whsec = format!("whsec_{}", STANDARD.encode(signing_key));
    let (world, hooks, key) = endpoint("gitlab", "events", &whsec).await;
    let body = br#"{"object_kind":"issue","object_attributes":{"id":76,"iid":3,"action":"open"}}"#;
    let id = "f7b6a4c2-0000-4000-8000-000000000001";
    let signed = |at: i64| {
        let mut content = format!("{id}.{at}.").into_bytes();
        content.extend_from_slice(body);
        format!("v1,{}", STANDARD.encode(tag(signing_key, &content)))
    };
    let at = now();
    let (stamp, signature) = (at.to_string(), signed(at));
    let sent = |stamp: &str, signature: &str| {
        post(
            &[
                ("x-gitlab-event", "Issue Hook"),
                ("webhook-id", id),
                ("webhook-timestamp", stamp),
                ("webhook-signature", signature),
            ],
            body,
        )
    };
    for _ in 0..2 {
        let reply = deliver(&hooks.receiver, &key, sent(&stamp, &signature)).await;
        assert_eq!(reply.status, 200);
    }
    let later = (at + 1).to_string();
    let reply = deliver(&hooks.receiver, &key, sent(&later, &signature)).await;
    assert_eq!(reply.status, 401);
    let old = (at - 3600).to_string();
    let reply = deliver(&hooks.receiver, &key, sent(&old, &signed(at - 3600))).await;
    assert_eq!(reply.status, 401);
    let kept = stored(&world).await;
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0][1], json!("Issue Hook"));

    let (world, hooks, key) = endpoint("gitlab", "events_token", SECRET).await;
    let sent = |given: &str| {
        post(
            &[
                ("x-gitlab-event", "Push Hook"),
                ("idempotency-key", id),
                ("x-gitlab-token", given),
            ],
            br#"{"object_kind":"push"}"#,
        )
    };
    let reply = deliver(&hooks.receiver, &key, sent("autre-jeton")).await;
    assert_eq!(reply.status, 401);
    let reply = deliver(&hooks.receiver, &key, sent(SECRET)).await;
    assert_eq!(reply.status, 200);
    assert_eq!(inbox_count(&world).await, 1);
}

#[tokio::test]
async fn an_array_is_refused_by_a_trigger_that_does_not_declare_it() {
    let (world, hooks, key) = endpoint("quickbooks", "events_legacy", SECRET).await;
    let array = br#"[{"id":"evt-1"}]"#;
    let signed = STANDARD.encode(tag(SECRET, array));
    let reply = deliver(
        &hooks.receiver,
        &key,
        post(&[("intuit-signature", &signed)], array),
    )
    .await;
    assert_eq!(reply.status, 400);
    // Ancien format d'Intuit : un message par entreprise notifiée, renvoi du même lot sans doublon
    let legacy = br#"{"eventNotifications":[{"realmId":"310687","dataChangeEvent":{"entities":[{"id":"1"}]}},{"realmId":"310688","dataChangeEvent":{"entities":[{"id":"2"}]}}]}"#;
    let signed = STANDARD.encode(tag(SECRET, legacy));
    for _ in 0..2 {
        let reply = deliver(
            &hooks.receiver,
            &key,
            post(&[("intuit-signature", &signed)], legacy),
        )
        .await;
        assert_eq!(reply.status, 200);
    }
    assert_eq!(inbox_count(&world).await, 2);
}

#[tokio::test]
async fn hubspot_events_are_routed_to_the_connection_of_their_account() {
    let world = world(&[package("hubspot")]).await;
    let system = world.bench.store.clone();
    let hooks = hooks(&world, RateLimits::default());
    let app = system
        .app_create(AppCreateParams {
            connector: "hubspot".into(),
            label: "Lyxal".into(),
            client_id: "client-essai".into(),
            ..Default::default()
        })
        .await
        .expect("application");
    run(
        &world.bench.client,
        &format!(
            "CREATE connect_connection:portail CONTENT {{ tenant: {TENANT}, connector: 'hubspot', major: 0, auth_mode: 'oauth2_code', app: {}, label: 'Portail', account_id: '33', secret_path: 'connect/connections/portail/credentials', state: 'active', created_by: 'system' }};",
            app.id.to_sql()
        ),
    )
    .await;
    let created = hooks
        .webhooks
        .create(
            &system,
            WebhookRequest {
                app: Some(app.id.to_sql()),
                trigger: "events".into(),
                signing_secret: Some(secret(SECRET)),
                ..Default::default()
            },
        )
        .await
        .expect("webhook d'application");
    let key = key_of(&created.url);
    let send = |body: String, at_millis: i64| {
        let mut data = format!("POST{URL}{body}").into_bytes();
        data.extend_from_slice(at_millis.to_string().as_bytes());
        let signature = STANDARD.encode(tag(SECRET, &data));
        post(
            &[
                ("x-hubspot-signature-v3", &signature),
                ("x-hubspot-request-timestamp", &at_millis.to_string()),
            ],
            body.as_bytes(),
        )
    };
    let event = |portal: i64, object: i64, attempt: i64| {
        json!({ "eventId": 100, "subscriptionId": 25, "portalId": portal, "objectId": object,
                "occurredAt": 1462216307945_i64, "subscriptionType": "contact.creation",
                "attemptNumber": attempt })
    };
    // Deux portails dans le même lot : celui sans connexion n'est pas rangé
    let batch = json!([event(33, 1, 0), event(33, 2, 0), event(99, 3, 0)]).to_string();
    let reply = deliver(&hooks.receiver, &key, send(batch, now() * 1000)).await;
    assert_eq!(reply.status, 200);
    let rows = stored(&world).await;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][0], "33:25:100:1:1462216307945");
    assert_eq!(rows[0][1], "contact.creation");
    assert_eq!(hooks.receiver.stats().counts().unrouted, 1);
    // Renvoi du même événement (attemptNumber changé) : doublon
    let again = json!([event(33, 1, 1)]).to_string();
    let reply = deliver(&hooks.receiver, &key, send(again.clone(), now() * 1000)).await;
    assert_eq!(reply.status, 200);
    assert_eq!(inbox_count(&world).await, 2);
    // Horodatage de plus de 5 minutes : refusé
    let reply = deliver(&hooks.receiver, &key, send(again, (now() - 301) * 1000)).await;
    assert_eq!(reply.status, 401);
}

#[tokio::test]
async fn trello_and_intercom_check_their_address_with_head_and_sign_in_sha1() {
    // Signatures calculées hors de Lyxal (HMAC-SHA1 du corps suivi de l'adresse, puis du corps)
    let trello = br#"{"action":{"id":"51f9424bcd6e040f3c002412","type":"updateCard"},"model":{"id":"4d5ea62fd76aa1136000000c"}}"#;
    let intercom =
        br#"{"type":"notification_event","topic":"company.created","id":"notif_1","app_id":"abc"}"#;
    for (connector, signing, header, signature, body, id, kind) in [
        (
            "trello",
            "secret-trello-essai",
            "x-trello-webhook",
            "kRBVsDvw5t0C5SBUbcDJyxgQF3g=",
            trello.as_slice(),
            "51f9424bcd6e040f3c002412",
            "updateCard",
        ),
        (
            "intercom",
            "secret-intercom-essai",
            "x-hub-signature",
            "sha1=70464f50729e8eb1d023a1f2b963471b4e66e49e",
            intercom.as_slice(),
            "notif_1",
            "company.created",
        ),
    ] {
        let (world, hooks, key) = endpoint(connector, "events", signing).await;
        let reply = deliver(&hooks.receiver, &key, head()).await;
        assert_eq!(reply.status, 200, "{connector}");
        assert!(reply.body.is_empty() && reply.headers.is_empty());
        let reply = deliver(&hooks.receiver, &key, post(&[(header, signature)], body)).await;
        assert_eq!(reply.status, 200, "{connector}");
        let rows = stored(&world).await;
        assert_eq!(rows.len(), 1);
        assert_eq!((&rows[0][0], &rows[0][1]), (&json!(id), &json!(kind)));
        // Signature d'un autre corps, ou absente
        for headers in [vec![(header, signature)], vec![]] {
            let reply = deliver(&hooks.receiver, &key, post(&headers, br#"{"id":"autre"}"#)).await;
            assert_eq!(reply.status, 401, "{connector}");
        }
        assert_eq!(inbox_count(&world).await, 1);
    }
}

#[tokio::test]
async fn woocommerce_is_activated_by_its_unsigned_ping_only() {
    let (world, hooks, key) = endpoint("woocommerce", "events", SECRET).await;
    let reply = deliver(&hooks.receiver, &key, post(&[], b"webhook_id=42")).await;
    assert_eq!(reply.status, 200);
    assert!(reply.body.is_empty());
    assert_eq!(inbox_count(&world).await, 0, "rien de rangé");
    // Toute autre requête sans signature reste refusée
    for body in [
        b"webhook_id=42&status=active".as_slice(),
        b"webhook_id=".as_slice(),
        b"webhook_id=abc".as_slice(),
        br#"{"webhook_id":42}"#.as_slice(),
        b"".as_slice(),
    ] {
        let reply = deliver(&hooks.receiver, &key, post(&[], body)).await;
        assert_eq!(reply.status, 401);
    }
    // Une requête HEAD n'est servie que par un déclencheur qui la déclare
    let reply = deliver(&hooks.receiver, &key, head()).await;
    assert_eq!(reply.status, 404);
    let body = br#"{"id":7,"status":"processing"}"#;
    let signature = STANDARD.encode(tag(SECRET, body));
    let reply = deliver(
        &hooks.receiver,
        &key,
        post(
            &[
                ("x-wc-webhook-signature", &signature),
                ("x-wc-webhook-delivery-id", "d-1"),
                ("x-wc-webhook-topic", "order.updated"),
            ],
            body,
        ),
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(inbox_count(&world).await, 1);
}

#[tokio::test]
async fn webflow_box_and_zendesk_sign_their_timestamp() {
    let body = br#"{"id":"evt-1","type":"zen:event-type:ticket.created","trigger":"FILE.UPLOADED","triggerType":"form_submission"}"#;
    let text = std::str::from_utf8(body).expect("texte");
    for connector in ["webflow", "box", "zendesk"] {
        let (world, hooks, key) = endpoint(connector, "events", SECRET).await;
        // Message signé à l'instant `at` ; `stamp` : horodatage envoyé, signé tel quel
        let message = |stamp: &str| match connector {
            "webflow" => post(
                &[
                    ("x-webflow-timestamp", stamp),
                    (
                        "x-webflow-signature",
                        &hex(&tag(SECRET, format!("{stamp}:{text}").as_bytes())),
                    ),
                ],
                body,
            ),
            "box" => post(
                &[
                    ("box-delivery-timestamp", stamp),
                    (
                        "box-signature-primary",
                        &STANDARD.encode(tag(SECRET, format!("{text}{stamp}").as_bytes())),
                    ),
                ],
                body,
            ),
            _ => post(
                &[
                    ("x-zendesk-webhook-signature-timestamp", stamp),
                    (
                        "x-zendesk-webhook-signature",
                        &STANDARD.encode(tag(SECRET, format!("{stamp}{text}").as_bytes())),
                    ),
                ],
                body,
            ),
        };
        let stamp = |at: i64| {
            if connector == "webflow" {
                (at * 1000).to_string()
            } else {
                date(at)
            }
        };
        let reply = deliver(&hooks.receiver, &key, message(&stamp(now()))).await;
        assert_eq!(reply.status, 200, "{connector}");
        let rows = stored(&world).await;
        let kind = match connector {
            "webflow" => "form_submission",
            "box" => "FILE.UPLOADED",
            _ => "zen:event-type:ticket.created",
        };
        assert_eq!(rows[0][1], kind);
        // Bien signés, mais trop vieux, trop en avance, ou horodatage illisible
        for refused in [
            stamp(now() - 301),
            stamp(now() + 330),
            "demain".to_string(),
            "9223372036854775807".to_string(),
        ] {
            let reply = deliver(&hooks.receiver, &key, message(&refused)).await;
            assert_eq!(reply.status, 401, "{connector} : {refused}");
        }
        assert_eq!(inbox_count(&world).await, 1);
    }
}
