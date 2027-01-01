//! Lot M2 contre le faux fournisseur, avec le connecteur d'essai `test_auth` (hôte
//! `api.auth.lyxal.test`). En-têtes secrets joints à un jeton (décision L49) : une connexion
//! d'application (`oauth2_client_credentials`) saisit des parties rangées dans `lyxal_secrets`
//! seulement, dont un en-tête composé et encodé en Base64 est posé en plus du jeton à chaque
//! appel (façon Chorus Pro) ; un jeton de session porte de même un en-tête composé d'une de ses
//! parties (façon Bridge). Le jeton refusé est renouvelé sans relire les parties ; un en-tête
//! joint est refusé à une description de requête.

use std::collections::BTreeMap;

use lyxal_connect::models::{ConnectionActivateParams, ConnectionCreateParams};
use lyxal_connect::{
    composite, ConnectStore, ExecuteRequest, RequestDescription, RequestRules, StaticCredentials,
    TEST_AUTH,
};
use lyxal_crypto::SecretString;
use lyxal_secrets::ClientRead;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::addresses::app;
use crate::execute::{marie, world, World, TENANT};
use crate::provider::Reply;

const TOKEN_PATH: &str = "/oauth/token";
const LOGIN_PATH: &str = "/v1/login";
const LOGOUT_PATH: &str = "/v1/token";
const ME_PATH: &str = "/v1/me";
const LOGIN: &str = "compte-exemple";
const PASSWORD: &str = "mot de passe « exemple »";
/// Base64 standard, avec remplissage, de `compte-exemple:mot de passe « exemple »` (UTF-8).
const ACCOUNT_HEADER: &str = "Y29tcHRlLWV4ZW1wbGU6bW90IGRlIHBhc3NlIMKrIGV4ZW1wbGUgwrs=";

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

fn parts(list: &[(&str, &str)]) -> StaticCredentials {
    StaticCredentials::Composite(
        list.iter()
            .map(|(name, value)| ((*name).to_string(), secret(value)))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn create(app: &str) -> ConnectionCreateParams {
    ConnectionCreateParams {
        tenant: TENANT.into(),
        connector: "test_auth".into(),
        auth_mode: "oauth2_client_credentials".into(),
        label: "Compte du portail".into(),
        app: Some(app.to_string()),
        ..Default::default()
    }
}

/// Connexion d'application active de `user`, parties `login` et `password` saisies.
async fn application_connection(world: &World, user: &ConnectStore) -> String {
    let app = app(world, "test_auth", "lyxal-portail", json!({})).await;
    let created = world
        .connections()
        .create_with_credentials(
            user,
            create(&app),
            parts(&[("login", LOGIN), ("password", PASSWORD)]),
        )
        .await
        .expect("connexion d'application à parties");
    world
        .bench
        .store
        .connection_activate(ConnectionActivateParams {
            connection: created.id.to_sql(),
            ..Default::default()
        })
        .await
        .expect("activation");
    created.id.to_sql()
}

fn issued(token: &str) -> Reply {
    Reply::json(
        200,
        json!({ "access_token": token, "token_type": "Bearer", "expires_in": 3600 }),
    )
}

fn account() -> Reply {
    Reply::json(200, json!({ "login": "lyxal" }))
}

/// Lignes du journal du coffre-fort (une par lecture d'un secret ordinaire).
async fn vault_journal(world: &World) -> i64 {
    world
        .bench
        .client
        .query("RETURN count(SELECT id FROM secrets_audit)")
        .await
        .expect("requête")
        .take::<Option<i64>>(0)
        .expect("compte")
        .unwrap_or_default()
}

async fn row(world: &World, connection: &str) -> Value {
    world
        .bench
        .client
        .query("SELECT * FROM ONLY type::record($id)")
        .bind(("id", connection.to_string()))
        .await
        .expect("requête")
        .take::<lyxal_surreal::Value>(0)
        .expect("ligne")
        .into_json_value()
}

#[tokio::test]
async fn an_application_connection_joins_its_encoded_account_header_to_its_token() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = application_connection(&world, &user).await;
    // Parties dans le coffre-fort seulement, au chemin de la connexion ; jamais dans la base
    let line = row(&world, &connection).await;
    let text = line.to_string();
    assert!(!text.contains(LOGIN) && !text.contains("exemple »") && !text.contains(ACCOUNT_HEADER));
    let stored = world
        .secrets
        .read(ClientRead {
            tenant: Some(TENANT.into()),
            path: line["secret_path"].as_str().expect("chemin").to_string(),
            label: None,
        })
        .await
        .expect("parties rangées");
    let stored: Value = serde_json::from_slice(stored.value.expose_secret()).expect("JSON");
    assert_eq!(
        stored,
        json!({ "parts": { "login": LOGIN, "password": PASSWORD } })
    );

    // Premier appel : jeton demandé, puis jeton et en-tête composé posés ensemble
    world
        .provider
        .reply(TOKEN_PATH, issued("jeton-application-1"));
    world.provider.reply(ME_PATH, account());
    let before = vault_journal(&world).await;
    let output = world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel avec le jeton et l'en-tête joint");
    let first = vault_journal(&world).await - before;
    assert_eq!(output.output, json!({ "account": { "login": "lyxal" } }));
    let tokens = world.provider.received(TOKEN_PATH);
    assert_eq!(tokens.len(), 1);
    // La demande de jeton ne porte ni les parties ni l'en-tête joint
    assert_eq!(tokens[0].header("x-account"), None);
    let asked = String::from_utf8_lossy(&tokens[0].body).to_string();
    assert!(!asked.contains(LOGIN) && !asked.contains("exemple"));
    let seen = world.provider.received(ME_PATH);
    assert_eq!(
        seen[0].header("authorization"),
        Some("Bearer jeton-application-1")
    );
    assert_eq!(seen[0].header("x-account"), Some(ACCOUNT_HEADER));

    // Jeton gardé : aucune nouvelle demande, parties relues pour l'appel (jamais gardées)
    world.provider.reply(ME_PATH, account());
    let before = vault_journal(&world).await;
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("second appel");
    let kept = vault_journal(&world).await - before;
    assert_eq!(world.provider.received(TOKEN_PATH).len(), 1);
    assert!(kept >= 1 && kept < first, "lectures : {kept} puis {first}");

    // Jeton refusé : oublié, redemandé une fois, appel rejoué avec le nouveau jeton et le même
    // en-tête, sans relire les parties (autant de lectures du coffre-fort qu'au premier appel)
    world
        .provider
        .reply(ME_PATH, Reply::json(401, json!({ "message": "expired" })));
    world
        .provider
        .reply(TOKEN_PATH, issued("jeton-application-2"));
    world.provider.reply(ME_PATH, account());
    let before = vault_journal(&world).await;
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel après le renouvellement");
    let renewed = vault_journal(&world).await - before;
    assert_eq!(renewed, first, "parties relues au renouvellement");
    assert_eq!(world.provider.received(TOKEN_PATH).len(), 2);
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen.len(), 4);
    assert_eq!(
        seen[3].header("authorization"),
        Some("Bearer jeton-application-2")
    );
    assert!(seen
        .iter()
        .all(|call| call.header("x-account") == Some(ACCOUNT_HEADER)));

    // Suppression : parties détruites avec la connexion
    let deleted = world
        .connections()
        .with_client(world.client.clone())
        .delete(&user, &connection)
        .await
        .expect("suppression");
    assert!(deleted.secret_destroyed_at.is_some());
    assert!(world
        .secrets
        .read(ClientRead {
            tenant: Some(TENANT.into()),
            path: line["secret_path"].as_str().expect("chemin").to_string(),
            label: None,
        })
        .await
        .is_err());
}

#[tokio::test]
async fn simultaneous_calls_read_their_parts_one_at_a_time() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = application_connection(&world, &user).await;
    world.provider.reply(TOKEN_PATH, issued("jeton-partage"));
    world.provider.reply(ME_PATH, account());
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("premier appel");
    // Jeton gardé : six appels simultanés relisent chacun les parties, une lecture à la fois
    // pour la connexion (des lectures simultanées du même secret se gêneraient)
    for _ in 0..6 {
        world.provider.reply(ME_PATH, account());
    }
    let call = || world.client.execute(&user, me(&connection));
    let outputs = tokio::join!(call(), call(), call(), call(), call(), call());
    for output in [
        outputs.0, outputs.1, outputs.2, outputs.3, outputs.4, outputs.5,
    ] {
        output.expect("appel simultané");
    }
    assert_eq!(world.provider.received(TOKEN_PATH).len(), 1);
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen.len(), 7);
    assert!(seen.iter().all(|call| {
        call.header("authorization") == Some("Bearer jeton-partage")
            && call.header("x-account") == Some(ACCOUNT_HEADER)
    }));
}

#[tokio::test]
async fn joined_parts_are_checked_at_creation() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let app = app(&world, "test_auth", "lyxal-portail", json!({})).await;
    let connections = world.connections();
    // Partie manquante, partie inconnue : refusées par la base (noms comparés aux parties
    // déclarées par le moyen)
    for refused in [
        parts(&[("login", LOGIN)]),
        parts(&[("login", LOGIN), ("autre", "x")]),
    ] {
        let error = connections
            .create_with_credentials(&user, create(&app), refused)
            .await
            .expect_err("parties refusées");
        assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
    }
    // Sans parties : le moyen les exige
    let error = user
        .connection_create(create(&app))
        .await
        .expect_err("parties absentes");
    assert_eq!(
        lyxal_connect::ConnectError::from(error).code(),
        "CONNECT_INVALID_PARAMETERS"
    );
    // Caractère de contrôle : refusé avant toute écriture, sans la valeur
    let error = connections
        .create_with_credentials(
            &user,
            create(&app),
            parts(&[("login", LOGIN), ("password", "ligne\r\nsuite-exemple")]),
        )
        .await
        .expect_err("valeur refusée");
    assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
    assert!(!format!("{error:?}").contains("suite-exemple"));
    // Autres identifiants : sans rapport avec le moyen
    let error = connections
        .create_with_credentials(
            &user,
            create(&app),
            StaticCredentials::Bearer(secret("jeton-exemple")),
        )
        .await
        .expect_err("identifiants d'un autre moyen");
    assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
    let count: Option<i64> = world
        .bench
        .client
        .query("RETURN count(SELECT id FROM connect_connection)")
        .await
        .expect("requête")
        .take(0)
        .expect("compte");
    assert_eq!(count, Some(0));
}

#[tokio::test]
async fn a_session_joins_a_header_composed_of_its_parts() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = world
        .static_connection(
            &user,
            "test_auth",
            "session",
            parts(&[
                ("public_key", "cle-publique-exemple"),
                ("secret_key", "secret-exemple"),
            ]),
            json!({ "account": "compte-1" }),
        )
        .await;
    let logged_in = |token: &str| {
        Reply::json(
            200,
            json!({ "data": { "access_token": token, "expires_in": 1200 } }),
        )
    };
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-session-1"));
    world.provider.reply(ME_PATH, account());
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel avec le jeton de session et l'en-tête joint");
    // Jeton refusé : nouvelle connexion avec les parties déjà lues pour l'appel
    world
        .provider
        .reply(ME_PATH, Reply::json(401, json!({ "message": "expired" })));
    world
        .provider
        .reply(LOGIN_PATH, logged_in("jeton-session-2"));
    world.provider.reply(ME_PATH, account());
    world
        .client
        .execute(&user, me(&connection))
        .await
        .expect("appel après la nouvelle connexion");
    let logins = world.provider.received(LOGIN_PATH);
    assert_eq!(logins.len(), 2);
    // L'appel de connexion ne porte que ce que `login` déclare
    assert!(logins
        .iter()
        .all(|call| call.header("x-client-id").is_none()));
    assert_eq!(logins[1].json()["secret_key"], "secret-exemple");
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen.len(), 3);
    assert_eq!(
        seen[0].header("authorization"),
        Some("Bearer jeton-session-1")
    );
    assert_eq!(
        seen[2].header("authorization"),
        Some("Bearer jeton-session-2")
    );
    assert!(seen
        .iter()
        .all(|call| call.header("x-client-id") == Some("cle-publique-exemple")));
    // Déconnexion au mieux : le jeton seul, sans relire les parties
    world
        .provider
        .reply(LOGOUT_PATH, Reply::json(204, json!({})));
    world
        .connections()
        .with_client(world.client.clone())
        .delete(&user, &connection)
        .await
        .expect("suppression");
    let logouts = world.provider.received(LOGOUT_PATH);
    assert_eq!(logouts.len(), 1);
    assert_eq!(
        logouts[0].header("authorization"),
        Some("Bearer jeton-session-2")
    );
    assert_eq!(logouts[0].header("x-client-id"), None);
}

#[tokio::test]
async fn a_joined_header_is_refused_to_a_request_description() {
    let world = world(&[TEST_AUTH]).await;
    // Moyens installés, tels que la base les rend à Rust pour un appel
    let data: Value = world
        .bench
        .client
        .query("RETURN (fn::connect_definition_current('test_auth', 0)).data.auth")
        .await
        .expect("requête")
        .take::<lyxal_surreal::Value>(0)
        .expect("moyens")
        .into_json_value();
    let mode = |kind: &str| {
        data.as_array()
            .expect("liste")
            .iter()
            .find(|auth| auth["kind"] == kind)
            .cloned()
            .expect("moyen")
    };
    for (kind, header) in [
        ("oauth2_client_credentials", "x-account"),
        ("session", "x-client-id"),
    ] {
        let secret_headers = composite::secret_headers("bearer", &mode(kind));
        assert_eq!(secret_headers, [header]);
        let names: Vec<&str> = secret_headers.iter().map(String::as_str).collect();
        let rules = RequestRules {
            apply: "bearer",
            secret_headers: &names,
            body_key: None,
        };
        // Code et détail du refus d'une description portant ces en-têtes ; aucun : acceptée
        let refusal = |headers: Value| {
            RequestDescription::parse(
                &json!({ "method": "GET", "path": ["me"], "headers": headers, "auth": "default" }),
                &rules,
            )
            .err()
            .map(|error| (error.code(), format!("{error:?}")))
        };
        let (code, detail) = refusal(json!({ header: "autre" })).expect("en-tête joint refusé");
        assert_eq!(code, "CONNECT_REQUEST_INVALID");
        assert!(detail.contains(header), "{detail}");
        assert_eq!(refusal(json!({ "x-libre": "valeur" })), None);
    }
}
