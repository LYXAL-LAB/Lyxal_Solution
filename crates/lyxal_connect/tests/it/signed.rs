//! Lot M3 contre le faux fournisseur, avec le connecteur d'essai `test_auth` (hôte
//! `api.auth.lyxal.test`). Signature HTTP de chaque requête (décision L50) : le moyen
//! `oauth2_code` du connecteur déclare `request_signature` ; la clé privée RSA de l'application
//! est importée par `lyxal_crypto`, rangée dans `lyxal_secrets` seulement, et chaque requête est
//! signée (`Signature`, `Digest`, `Date`, identifiant de requête) en plus de son jeton. Le faux
//! fournisseur vérifie la signature par la clé publique (`RsaPublicKey::verify_rs256`).

use std::collections::HashMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_connect::models::AppRefParams;
use lyxal_connect::{ExecuteRequest, TEST_AUTH};
use lyxal_crypto::{sha256, RsaSigningKey, SecretBytes, SecretString};
use lyxal_secrets::ClientRead;
use serde_json::{json, Value};

use crate::addresses::app;
use crate::execute::{marie, world, World, TENANT};
use crate::provider::{Received, Reply};
use crate::support::run;

const ME_PATH: &str = "/v1/me";
const NOTES_PATH: &str = "/v1/notes";
const CLIENT_ID: &str = "client-essai";
/// Clé RSA de 2048 bits réservée aux essais (PKCS#8 DER en Base64).
const RSA_PKCS8_B64: &str =
    include_str!("../../../lyxal_crypto/tests/fixtures/rsa2048_test_only.pkcs8.b64");

fn secret(text: String) -> SecretString {
    SecretString::new(text).expect("secret")
}

/// Clé d'essai en PEM PKCS#8, telle qu'une personne la remet.
pub fn signing_pem() -> SecretString {
    secret(format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
        RSA_PKCS8_B64.trim()
    ))
}

fn signing_key() -> RsaSigningKey {
    RsaSigningKey::import_pkcs8(
        SecretBytes::new(STANDARD.decode(RSA_PKCS8_B64.trim()).expect("Base64")).expect("clé"),
    )
    .expect("clé d'essai")
}

/// Range la clé de signature d'essai de l'application `app`.
pub async fn store_signing_key(world: &World, app: &str) {
    let view = world
        .connections()
        .store_app_signing_key(&world.bench.store, app, &signing_pem())
        .await
        .expect("clé de signature rangée");
    assert!(view.signing_key_configured);
}

/// Vérifie la signature HTTP de la requête reçue `seen` par la clé publique de la clé d'essai :
/// identifiant de clé `key_id`, composants signés `headers`, chaîne signée refaite depuis la
/// cible et les en-têtes reçus, `Digest` égal à l'empreinte du corps reçu.
pub fn verify(seen: &Received, key_id: &str, headers: &str) {
    let fields: HashMap<&str, &str> = seen
        .header("signature")
        .expect("en-tête signature")
        .split(',')
        .map(|field| {
            let (name, value) = field.split_once('=').expect("champ");
            (name, value.trim_matches('"'))
        })
        .collect();
    assert_eq!(fields["keyId"], key_id);
    assert_eq!(fields["algorithm"], "rsa-sha256");
    assert_eq!(fields["headers"], headers);
    let signed = headers
        .split(' ')
        .map(|name| match name {
            "(request-target)" => format!(
                "(request-target): {} {}",
                seen.method.to_ascii_lowercase(),
                seen.target
            ),
            name => format!("{name}: {}", seen.header(name).expect("en-tête signé")),
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(signing_key()
        .public_key()
        .verify_rs256(
            signed.as_bytes(),
            &STANDARD.decode(fields["signature"]).expect("Base64")
        )
        .expect("vérification"));
    match seen.header("digest") {
        Some(digest) => {
            assert!(headers.contains(" digest"));
            assert_eq!(
                digest,
                format!("SHA-256={}", STANDARD.encode(sha256(&seen.body)))
            );
        }
        None => assert!(seen.body.is_empty() && !headers.contains("digest")),
    }
    assert!(seen.header("date").expect("date").ends_with(" GMT"));
}

fn call(connection: &str, operation: &str, input: Value) -> ExecuteRequest {
    ExecuteRequest {
        tenant: TENANT.into(),
        connection: connection.into(),
        operation: format!("test_auth@0/{operation}"),
        input,
        ..Default::default()
    }
}

fn reference(app: &str) -> AppRefParams {
    AppRefParams {
        app: app.to_string(),
        language: None,
    }
}

#[tokio::test]
async fn an_application_key_signs_each_request_and_never_leaves_the_vault() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let app = app(&world, "test_auth", CLIENT_ID, json!({})).await;
    let connection = world
        .oauth_connection("signee", "test_auth", &[], "jeton-essai")
        .await;
    run(
        &world.bench.client,
        &format!("UPDATE {connection} SET app = {app};"),
    )
    .await;
    let created = world
        .bench
        .store
        .app_get(reference(&app))
        .await
        .expect("application");
    let path = created.signing_key_path.clone().expect("chemin de la clé");
    assert!(path.starts_with("connect/apps/") && path.ends_with("/signing_key"));
    assert!(!created.signing_key_configured);

    // Clé pas encore rangée : l'appel est refusé, rien n'est envoyé
    let error = world
        .client
        .execute(&user, call(&connection, "me_get", json!({})))
        .await
        .expect_err("clé absente");
    assert_eq!(error.code(), "CONNECT_SIGNING_KEY_INVALID");
    assert!(world.provider.received(ME_PATH).is_empty());

    // Clé illisible refusée, rien n'est rangé ; une personne sans le droit sur les
    // applications est refusée avant toute lecture de la clé
    let connections = world.connections();
    let error = connections
        .store_app_signing_key(&world.bench.store, &app, &secret("pas une clé".into()))
        .await
        .expect_err("clé illisible");
    assert_eq!(error.code(), "CONNECT_SIGNING_KEY_INVALID");
    let error = connections
        .store_app_signing_key(&user, &app, &signing_pem())
        .await
        .expect_err("sans le droit");
    assert_eq!(error.code(), "CONNECT_PERMISSION_DENIED");
    let read = |path: String| {
        world.secrets.read(ClientRead {
            tenant: None,
            path,
            label: None,
        })
    };
    assert!(read(path.clone()).await.is_err());

    // Clé rangée en PEM PKCS#8 dans le coffre-fort seulement ; jamais dans la base
    let stored = connections
        .store_app_signing_key(&world.bench.store, &app, &signing_pem())
        .await
        .expect("clé rangée");
    assert!(stored.signing_key_configured);
    assert!(!format!("{stored:?}").contains("PRIVATE KEY"));
    let row = world
        .bench
        .client
        .query("SELECT * FROM ONLY type::record($id)")
        .bind(("id", app.clone()))
        .await
        .expect("requête")
        .take::<lyxal_surreal::Value>(0)
        .expect("ligne")
        .into_json_value()
        .to_string();
    assert!(!row.contains("PRIVATE KEY") && !row.contains(&RSA_PKCS8_B64.trim()[..64]));
    let kept = read(path.clone()).await.expect("clé rangée");
    let kept: Value = serde_json::from_slice(kept.value.expose_secret()).expect("JSON");
    assert!(kept["private_key"]
        .as_str()
        .expect("clé")
        .starts_with("-----BEGIN PRIVATE KEY-----\n"));

    // Lecture sans corps : cible avec ses paramètres, date et identifiant de requête signés
    world
        .provider
        .reply(ME_PATH, Reply::json(200, json!({ "login": "lyxal" })));
    let output = world
        .client
        .execute(&user, call(&connection, "me_get", json!({})))
        .await
        .expect("appel signé");
    assert_eq!(output.output, json!({ "account": { "login": "lyxal" } }));
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-essai"));
    assert!(seen[0].target.starts_with("/v1/me?") && seen[0].target.contains("view=full"));
    verify(&seen[0], CLIENT_ID, "(request-target) date x-request-id");

    // Écriture avec corps : empreinte du corps envoyée et signée
    world.provider.reply(
        NOTES_PATH,
        Reply::json(201, json!({ "id": "n1", "text": "Devis signé" })),
    );
    world
        .client
        .execute(
            &user,
            call(&connection, "note_create", json!({ "text": "Devis signé" })),
        )
        .await
        .expect("écriture signée");
    let written = world.provider.received(NOTES_PATH);
    verify(
        &written[0],
        CLIENT_ID,
        "(request-target) date digest x-request-id",
    );
    assert_ne!(
        written[0].header("x-request-id"),
        seen[0].header("x-request-id")
    );

    // Reprise du transport : chaque essai est signé, avec le même identifiant de requête
    world.provider.reply(
        ME_PATH,
        Reply::json(429, json!({})).header("retry-after", "0"),
    );
    world
        .provider
        .reply(ME_PATH, Reply::json(200, json!({ "login": "lyxal" })));
    world
        .client
        .execute(&user, call(&connection, "me_get", json!({})))
        .await
        .expect("appel repris");
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen.len(), 3);
    for attempt in &seen[1..] {
        verify(attempt, CLIENT_ID, "(request-target) date x-request-id");
    }
    assert_eq!(
        seen[1].header("x-request-id"),
        seen[2].header("x-request-id")
    );

    // Requête refusée par le fournisseur (403) : refus rendu, sans reprise
    world.provider.reply(
        NOTES_PATH,
        Reply::json(403, json!({ "message": "invalid signature" })),
    );
    let error = world
        .client
        .execute(
            &user,
            call(&connection, "note_create", json!({ "text": "x" })),
        )
        .await
        .expect_err("requête refusée");
    assert_eq!(error.code(), "CONNECT_REMOTE_REJECTED");
    assert_eq!(world.provider.received(NOTES_PATH).len(), 2);

    // Application qui sert une connexion : ni la clé ni l'application ne partent
    let error = connections
        .delete_app(&world.bench.store, &app)
        .await
        .expect_err("application servie");
    assert_eq!(error.code(), "CONNECT_APP_IN_USE");
    assert!(read(path.clone()).await.is_ok());
    // Suppression directe refusée tant que la clé est rangée
    let error = world
        .bench
        .store
        .app_delete(reference(&app))
        .await
        .expect_err("clé encore rangée");
    assert_eq!(
        lyxal_connect::ConnectError::from(error).code(),
        "CONNECT_INVALID_PARAMETERS"
    );

    // Secret client rangé au chemin de l'application (fiche du seul consommateur lyxal_connect)
    let client_path = created.secret_path.clone();
    assert!(read(client_path.clone()).await.is_ok());
    // Connexion supprimée : la clé et le secret client sont détruits avec l'application
    run(
        &world.bench.client,
        &format!("UPDATE {connection} SET state = 'deleted';"),
    )
    .await;
    connections
        .delete_app(&world.bench.store, &app)
        .await
        .expect("application supprimée");
    assert!(read(path).await.is_err());
    assert!(read(client_path).await.is_err());
    assert!(world.bench.store.app_get(reference(&app)).await.is_err());
}
