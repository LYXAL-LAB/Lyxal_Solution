//! Lot M1 contre le faux fournisseur, avec le connecteur d'essai `test_auth` (hôte
//! `api.auth.lyxal.test`). Gabarit de l'en-tête du jeton (décision L47) : jeton fixe appliqué
//! avec le préfixe déclaré. Jeton de session (décision L48) : appel de connexion composé des
//! parties saisies (rangées dans `lyxal_secrets` seulement) et de la configuration, jeton gardé
//! en mémoire jusqu'à son échéance, redemandé une fois après un `401`, un seul appel de connexion
//! pour des appels simultanés, recul après un refus, réponse sans jeton refusée, déconnexion au
//! mieux à la suppression.

use std::collections::BTreeMap;
use std::time::Duration;

use lyxal_connect::models::{ConnectionCreateParams, ConnectionUpdateParams};
use lyxal_connect::{ConnectStore, ExecuteRequest, StaticCredentials, TEST_AUTH};
use lyxal_crypto::SecretString;
use lyxal_secrets::ClientRead;
use serde_json::{json, Value};

use crate::execute::{marie, world, World, TENANT};
use crate::provider::Reply;

const LOGIN_PATH: &str = "/v1/login";
const LOGOUT_PATH: &str = "/v1/token";
const ME_PATH: &str = "/v1/me";
const PUBLIC_KEY: &str = "cle-publique-exemple";
const SECRET_KEY: &str = "clé secrète « exemple »";

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

fn me(connection: &str) -> ExecuteRequest {
    ExecuteRequest {
        tenant: TENANT.into(),
        connection: connection.into(),
        operation: "test_auth@0/me_get".into(),
        input: json!({}),
        ..Default::default()
    }
}

fn parts() -> StaticCredentials {
    StaticCredentials::Composite(BTreeMap::from([
        ("public_key".to_string(), secret(PUBLIC_KEY)),
        ("secret_key".to_string(), secret(SECRET_KEY)),
    ]))
}

/// Connexion `session` active de `user`.
async fn session_connection(world: &World, user: &ConnectStore) -> String {
    world
        .static_connection(
            user,
            "test_auth",
            "session",
            parts(),
            json!({ "account": "compte-1" }),
        )
        .await
}

fn logged_in(token: &str, expires_in: i64) -> Reply {
    Reply::json(
        200,
        json!({ "data": { "access_token": token, "expires_in": expires_in } }),
    )
}

fn account() -> Reply {
    Reply::json(200, json!({ "login": "lyxal" }))
}

#[tokio::test]
async fn a_fixed_token_is_applied_with_its_declared_template() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = world
        .static_connection(
            &user,
            "test_auth",
            "bearer",
            StaticCredentials::Bearer(secret("jeton-exemple")),
            json!({}),
        )
        .await;
    world.provider.reply(ME_PATH, account());
    let output = world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel au préfixe déclaré");
    assert_eq!(output.output, json!({ "account": { "login": "lyxal" } }));
    let seen = world.provider.received(ME_PATH);
    assert_eq!(
        seen[0].header("authorization"),
        Some("Lyxal-Auth jeton-exemple")
    );
}

#[tokio::test]
async fn a_session_logs_in_once_and_keeps_its_token() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = session_connection(&world, &user).await;
    // Parties dans le coffre-fort seulement, jamais dans la base
    let row: Value = world
        .bench
        .client
        .query("SELECT * FROM ONLY type::record($id)")
        .bind(("id", connection.clone()))
        .await
        .expect("requête")
        .take::<lyxal_surreal::Value>(0)
        .expect("ligne")
        .into_json_value();
    let text = row.to_string();
    assert!(!text.contains(PUBLIC_KEY) && !text.contains("exemple »"));
    assert_eq!(row["config"], json!({ "account": "compte-1" }));
    let stored = world
        .secrets
        .read(ClientRead {
            tenant: Some(TENANT.into()),
            path: row["secret_path"].as_str().expect("chemin").to_string(),
            label: None,
        })
        .await
        .expect("parties rangées");
    let stored: Value = serde_json::from_slice(stored.value.expose_secret()).expect("JSON");
    assert_eq!(stored["parts"]["secret_key"], SECRET_KEY);

    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-session-1", 1200));
    world.provider.reply(ME_PATH, account());
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel avec le jeton de session");
    let logins = world.provider.received(LOGIN_PATH);
    assert_eq!(logins.len(), 1);
    assert_eq!(logins[0].method, "POST");
    assert_eq!(logins[0].header("content-type"), Some("application/json"));
    assert_eq!(logins[0].header("authorization"), None);
    assert_eq!(
        logins[0].json(),
        json!({
            "public_key": PUBLIC_KEY,
            "secret_key": SECRET_KEY,
            "account": "compte-1",
            "grant": "session"
        })
    );
    let seen = world.provider.received(ME_PATH);
    assert_eq!(
        seen[0].header("authorization"),
        Some("Bearer jeton-session-1")
    );

    // Jeton gardé en mémoire : aucun nouvel appel de connexion
    world.provider.reply(ME_PATH, account());
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("second appel");
    assert_eq!(world.provider.received(LOGIN_PATH).len(), 1);

    // Jeton refusé : oublié, redemandé une fois, appel rejoué avec le nouveau jeton
    world
        .provider
        .reply(ME_PATH, Reply::json(401, json!({ "message": "expired" })));
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-session-2", 1200));
    world.provider.reply(ME_PATH, account());
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel après la nouvelle connexion");
    assert_eq!(world.provider.received(LOGIN_PATH).len(), 2);
    let seen = world.provider.received(ME_PATH);
    assert_eq!(
        seen.last().and_then(|last| last.header("authorization")),
        Some("Bearer jeton-session-2")
    );
}

#[tokio::test]
async fn a_session_token_is_requested_again_after_its_expiry() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = session_connection(&world, &user).await;
    // Durée de 2 s : gardé 1 s (marge de la moitié de la durée)
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-court", 2));
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-suivant", 1200));
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("premier appel");
    tokio::time::sleep(Duration::from_millis(2100)).await;
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel après l'échéance");
    assert_eq!(world.provider.received(LOGIN_PATH).len(), 2);
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-court"));
    assert_eq!(
        seen[1].header("authorization"),
        Some("Bearer jeton-suivant")
    );
}

#[tokio::test]
async fn a_changed_login_configuration_logs_in_again() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = session_connection(&world, &user).await;
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-compte-1", 1200));
    world.provider.reply(ME_PATH, account());
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("premier appel");
    // Champ lu par l'appel de connexion (`config.account`) modifié : le jeton gardé, rendu
    // pour l'ancien compte, n'est plus servi
    user.connection_update(ConnectionUpdateParams {
        connection: connection.clone(),
        config: Some(lyxal_surreal::SurrealValue::into_value(
            json!({ "account": "compte-2" }),
        )),
        ..Default::default()
    })
    .await
    .expect("configuration modifiée");
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-compte-2", 1200));
    world.provider.reply(ME_PATH, account());
    world.provider.reply(ME_PATH, account());
    for _ in 0..2 {
        world
            .client
            .execute(&user, me(&connection))
            .await
            .expect("appel après la modification");
    }
    let logins = world.provider.received(LOGIN_PATH);
    assert_eq!(logins.len(), 2);
    assert_eq!(logins[1].json()["account"], "compte-2");
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen.len(), 3);
    assert_eq!(
        seen[0].header("authorization"),
        Some("Bearer jeton-compte-1")
    );
    assert!(seen[1..]
        .iter()
        .all(|call| call.header("authorization") == Some("Bearer jeton-compte-2")));
    // L'ancien jeton n'est pas déconnecté : il expire seul chez le fournisseur
    assert!(world.provider.received(LOGOUT_PATH).is_empty());
}

#[tokio::test]
async fn simultaneous_calls_share_a_single_login() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = session_connection(&world, &user).await;
    // Un seul jeton servi, lentement : tout autre appel de connexion recevrait `{}` et échouerait
    world.provider.reply(
        LOGIN_PATH,
        logged_in("jeton-partage", 1200).after(Duration::from_millis(300)),
    );
    let call = || world.client.execute(&user, me(&connection));
    let outputs = tokio::join!(call(), call(), call(), call(), call(), call());
    for output in [
        outputs.0, outputs.1, outputs.2, outputs.3, outputs.4, outputs.5,
    ] {
        output.expect("appel simultané");
    }
    assert_eq!(world.provider.received(LOGIN_PATH).len(), 1);
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen.len(), 6);
    assert!(seen
        .iter()
        .all(|call| call.header("authorization") == Some("Bearer jeton-partage")));
}

#[tokio::test]
async fn refused_credentials_are_not_sent_again_before_the_backoff() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = session_connection(&world, &user).await;
    world.provider.reply(
        LOGIN_PATH,
        Reply::json(401, json!({ "message": "clé secrète refusée" })),
    );
    let error = world
        .client
        .execute(&user, me(&connection))
        .await
        .expect_err("identifiants refusés");
    assert_eq!(error.code(), "CONNECT_REMOTE_AUTH_FAILED");
    let shown = format!("{error:?} {error}");
    assert!(!shown.contains(PUBLIC_KEY) && !shown.contains("exemple »"));
    assert!(!shown.contains("api.auth.lyxal.test") && !shown.contains("refusée\""));
    // Recul : le même code, sans rien envoyer au fournisseur
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-jamais-demande", 1200));
    let error = world
        .client
        .execute(&user, me(&connection))
        .await
        .expect_err("recul après le refus");
    assert_eq!(error.code(), "CONNECT_REMOTE_AUTH_FAILED");
    assert_eq!(world.provider.received(LOGIN_PATH).len(), 1);
    assert!(world.provider.received(ME_PATH).is_empty());
}

#[tokio::test]
async fn login_failures_are_classified_without_backoff() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = session_connection(&world, &user).await;
    // Réponse acceptée sans jeton au pointeur déclaré
    world
        .provider
        .reply(LOGIN_PATH, Reply::json(200, json!({ "data": {} })));
    // Débit, puis panne : écriture jamais reprise sur une panne
    world.provider.reply(
        LOGIN_PATH,
        Reply::json(429, json!({})).header("retry-after", "0"),
    );
    world.provider.reply(
        LOGIN_PATH,
        Reply::json(429, json!({})).header("retry-after", "0"),
    );
    world.provider.reply(
        LOGIN_PATH,
        Reply::json(429, json!({})).header("retry-after", "0"),
    );
    world
        .provider
        .reply(LOGIN_PATH, Reply::json(503, json!({})));
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-session", 1200));
    let mut codes = Vec::new();
    for _ in 0..3 {
        let error = world
            .client
            .execute(&user, me(&connection))
            .await
            .expect_err("connexion en échec");
        codes.push(error.code());
    }
    assert_eq!(
        codes,
        [
            "CONNECT_RESPONSE_INVALID",
            "CONNECT_REMOTE_RATE_LIMITED",
            "CONNECT_REMOTE_UNAVAILABLE"
        ]
    );
    // Aucun recul : l'appel suivant se connecte
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("connexion après les échecs passagers");
    assert_eq!(world.provider.received(LOGIN_PATH).len(), 6);
}

#[tokio::test]
async fn a_session_is_logged_out_when_its_connection_is_deleted() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connections = world.connections().with_client(world.client.clone());
    let connection = session_connection(&world, &user).await;
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-a-fermer", 1200));
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel");
    world
        .provider
        .reply(LOGOUT_PATH, Reply::json(204, json!({})));
    let deleted = connections
        .delete(&user, &connection)
        .await
        .expect("suppression");
    assert!(deleted.secret_destroyed_at.is_some());
    let logouts = world.provider.received(LOGOUT_PATH);
    assert_eq!(logouts.len(), 1);
    assert_eq!(logouts[0].method, "DELETE");
    assert_eq!(
        logouts[0].header("authorization"),
        Some("Bearer jeton-a-fermer")
    );
    let journal: Value = world
        .bench
        .client
        .query("SELECT VALUE event.details.outcome FROM connect_audit WHERE event.action = 'connection.remote_revoke'")
        .await
        .expect("requête")
        .take::<lyxal_surreal::Value>(0)
        .expect("journal")
        .into_json_value();
    assert_eq!(journal, json!(["revoked"]));

    // Sans jeton gardé par ce nœud : rien à déconnecter, aucun appel
    let idle = session_connection(&world, &user).await;
    connections
        .delete(&user, &idle)
        .await
        .expect("suppression sans session ouverte");
    assert_eq!(world.provider.received(LOGOUT_PATH).len(), 1);
    assert_eq!(world.provider.received(LOGIN_PATH).len(), 1);
}

#[tokio::test]
async fn session_parts_are_checked_at_creation() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connections = world.connections();
    let create = |credentials: StaticCredentials| {
        connections.create_with_credentials(
            &user,
            ConnectionCreateParams {
                tenant: TENANT.into(),
                connector: "test_auth".into(),
                auth_mode: "session".into(),
                label: "Session".into(),
                config: Some(lyxal_surreal::SurrealValue::into_value(
                    json!({ "account": "compte-1" }),
                )),
                ..Default::default()
            },
            credentials,
        )
    };
    // Partie manquante ou inconnue : refusée par la base (noms comparés aux parties déclarées)
    let missing = StaticCredentials::Composite(BTreeMap::from([(
        "public_key".to_string(),
        secret(PUBLIC_KEY),
    )]));
    let unknown = StaticCredentials::Composite(BTreeMap::from([
        ("public_key".to_string(), secret(PUBLIC_KEY)),
        ("autre".to_string(), secret("x")),
    ]));
    for refused in [missing, unknown] {
        let error = create(refused).await.expect_err("parties refusées");
        assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
    }
    // Caractère de contrôle dans une partie : refusé avant toute écriture, sans la valeur
    let control = StaticCredentials::Composite(BTreeMap::from([
        ("public_key".to_string(), secret(PUBLIC_KEY)),
        ("secret_key".to_string(), secret("ligne\u{0}suite-exemple")),
    ]));
    let error = create(control).await.expect_err("valeur refusée");
    assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
    assert!(!format!("{error:?}").contains("suite-exemple"));
    // Autres identifiants : sans rapport avec le moyen
    let error = create(StaticCredentials::Bearer(secret("jeton-exemple")))
        .await
        .expect_err("identifiants d'un autre moyen");
    assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
}
