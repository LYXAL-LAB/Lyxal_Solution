//! Lot A3 contre le faux fournisseur : compte de service Google (moyen `oauth2_jwt_bearer`, plan
//! §5.3). Clé JSON lue en Rust et rangée dans `lyxal_secrets` (jamais en base) ; assertion RS256
//! signée par `lyxal_crypto` (émetteur, utilisateur incarné, portées de la connexion, audience =
//! point de jeton déclaré, jamais le `token_uri` du fichier) vérifiée par le faux point de jeton ;
//! jeton gardé en mémoire, redemandé après un `401` ; essai et activation par « qui suis-je » ;
//! clé mal formée refusée sans rien écrire ; délégation refusée traduite en
//! `CONNECT_SCOPE_MISSING` ; clé détruite avec la connexion.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use lyxal_connect::models::ConnectionState;
use lyxal_connect::{ConnectStore, ExecuteRequest, ServiceAccountConnectionParams, GOOGLE};
use lyxal_crypto::{RsaModulusBits, RsaSigningKey, SecretString};
use lyxal_secrets::ClientRead;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{marie, world, World, TENANT};
use crate::provider::Reply;

const ACCOUNT: &str = "robot@projet-lyxal.iam.gserviceaccount.com";
const KEY_ID: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f901234567";
const CALENDAR: &str = "https://www.googleapis.com/auth/calendar.events";

/// Clé RSA de 2048 bits (tirée hors de la boucle asynchrone) et son fichier JSON de compte de
/// service, tel que Google le rend (`token_uri` d'un autre hôte : jamais lu).
async fn key_file() -> (RsaSigningKey, String) {
    let key = tokio::task::spawn_blocking(|| RsaSigningKey::generate(RsaModulusBits::Rsa2048))
        .await
        .expect("tâche")
        .expect("clé RSA");
    let der = key.export_pkcs8();
    let body = STANDARD.encode(der.expose_secret());
    let lines: Vec<&str> = body
        .as_bytes()
        .chunks(64)
        .map(|chunk| std::str::from_utf8(chunk).expect("base64"))
        .collect();
    let pem = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
        lines.join("\n")
    );
    let file = json!({
        "type": "service_account",
        "project_id": "projet-lyxal",
        "private_key_id": KEY_ID,
        "private_key": pem,
        "client_email": ACCOUNT,
        "client_id": "108000000000000000001",
        "token_uri": "https://pirate.exemple.test/token"
    });
    (key, file.to_string())
}

fn params(key_json: &str, subject: Option<&str>) -> ServiceAccountConnectionParams {
    ServiceAccountConnectionParams {
        tenant: TENANT.into(),
        connector: "google".into(),
        major: None,
        label: "Agenda de Marie".into(),
        visibility: None,
        roles: None,
        key_json: SecretString::new(key_json.to_string()).expect("clé"),
        parts: Default::default(),
        subject: subject.map(str::to_string),
        scopes: vec![CALENDAR.into()],
        language: None,
    }
}

fn userinfo(world: &World) {
    world.provider.reply(
        "/oauth2/v3/userinfo",
        Reply::json(
            200,
            json!({ "sub": "108234567890", "email": "marie@alpha.test" }),
        ),
    );
}

/// En-tête et revendications d'une assertion, signature vérifiée par la clé publique.
fn verified(assertion: &str, key: &RsaSigningKey) -> (Value, Value) {
    let parts: Vec<&str> = assertion.split('.').collect();
    assert_eq!(parts.len(), 3, "JWS compact");
    let decode = |part: &str| -> Value {
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(part).expect("base64url")).expect("JSON")
    };
    let signature = URL_SAFE_NO_PAD.decode(parts[2]).expect("signature");
    let signed = format!("{}.{}", parts[0], parts[1]);
    assert!(
        key.public_key()
            .verify_rs256(signed.as_bytes(), &signature)
            .expect("vérification"),
        "signature RS256 de la clé du compte"
    );
    (decode(parts[0]), decode(parts[1]))
}

async fn row_text(world: &World, connection: &str) -> String {
    let rows: Vec<Value> = world
        .bench
        .client
        .query(format!("SELECT * FROM {connection}"))
        .await
        .expect("requête")
        .take::<lyxal_surreal::Value>(0)
        .map(|value| match value.into_json_value() {
            Value::Array(rows) => rows,
            other => vec![other],
        })
        .expect("ligne");
    serde_json::to_string(&rows).expect("texte")
}

#[tokio::test]
async fn a_service_account_signs_its_assertion_and_is_activated_by_whoami() {
    let world = world(&[GOOGLE]).await;
    let user: ConnectStore = marie(&world).await;
    let (key, file) = key_file().await;
    let created = world
        .connections()
        .create_service_account(&user, params(&file, Some("marie@alpha.test")))
        .await
        .expect("connexion au compte de service");
    let id = created.id.to_sql();
    assert_eq!(created.state, ConnectionState::Pending);
    let account = created.service_account.clone().expect("compte de service");
    assert_eq!(account.client_email, ACCOUNT);
    assert_eq!(account.key_id.as_deref(), Some(KEY_ID));
    assert_eq!(account.subject.as_deref(), Some("marie@alpha.test"));
    assert_eq!(created.scopes, vec!["openid", "email", CALENDAR]);
    // Clé dans le coffre-fort seulement, jamais dans la base
    let stored = world
        .secrets
        .read(ClientRead {
            tenant: Some(TENANT.into()),
            path: created.secret_path.clone(),
            label: None,
        })
        .await
        .expect("clé rangée");
    let stored: Value = serde_json::from_slice(stored.value.expose_secret()).expect("JSON");
    assert_eq!(stored["client_email"], ACCOUNT);
    assert!(stored["private_key"]
        .as_str()
        .is_some_and(|pem| pem.contains("PRIVATE KEY")));
    assert!(stored.get("token_uri").is_none(), "seuls les champs utiles");
    let text = row_text(&world, &id).await;
    assert!(
        !text.contains("PRIVATE KEY") && !text.contains("pirate"),
        "{text}"
    );

    world.provider.reply(
        "/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-compte", "token_type": "Bearer", "expires_in": 3600 }),
        ),
    );
    userinfo(&world);
    let tested = world.client.test(&user, &id, None).await.expect("essai");
    assert!(tested.ok, "{:?}", tested.code);
    assert_eq!(tested.connection.state, ConnectionState::Active);
    assert_eq!(
        tested.connection.account_id.as_deref(),
        Some("108234567890")
    );
    assert_eq!(
        tested.connection.account_label.as_deref(),
        Some("marie@alpha.test")
    );

    // Assertion reçue au point de jeton déclaré (jamais au token_uri du fichier)
    let token = world.provider.received("/token");
    assert_eq!(token.len(), 1);
    let form = token[0].form();
    assert_eq!(
        form.get("grant_type").map(String::as_str),
        Some("urn:ietf:params:oauth:grant-type:jwt-bearer")
    );
    assert!(!form.contains_key("client_secret"));
    let (header, claims) = verified(form.get("assertion").expect("assertion"), &key);
    assert_eq!(header["alg"], "RS256");
    assert_eq!(header["kid"], KEY_ID);
    assert_eq!(claims["iss"], ACCOUNT);
    assert_eq!(claims["sub"], "marie@alpha.test");
    assert_eq!(claims["aud"], "https://oauth2.googleapis.com/token");
    assert_eq!(claims["scope"], format!("openid email {CALENDAR}"));
    assert_eq!(
        claims["exp"].as_i64().expect("exp") - claims["iat"].as_i64().expect("iat"),
        3600
    );
    let seen = world.provider.received("/oauth2/v3/userinfo");
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-compte"));

    // Jeton gardé en mémoire : aucun nouvel échange
    userinfo(&world);
    let request = || ExecuteRequest {
        tenant: TENANT.into(),
        connection: id.clone(),
        operation: "google@0/userinfo".into(),
        input: json!({}),
        ..Default::default()
    };
    world
        .client
        .execute(&user, request())
        .await
        .expect("appel avec le jeton gardé");
    assert_eq!(world.provider.received("/token").len(), 1);

    // Jeton refusé par le service (401) : redemandé une fois, appel rejoué
    world
        .provider
        .reply("/oauth2/v3/userinfo", Reply::json(401, json!({})));
    userinfo(&world);
    world.provider.reply(
        "/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-neuf", "token_type": "Bearer", "expires_in": 3600 }),
        ),
    );
    world
        .client
        .execute(&user, request())
        .await
        .expect("appel après un nouveau jeton");
    assert_eq!(world.provider.received("/token").len(), 2);
    let seen = world.provider.received("/oauth2/v3/userinfo");
    assert_eq!(
        seen.last().expect("appel").header("authorization"),
        Some("Bearer jeton-neuf")
    );

    // Portée absente de la connexion : refusée avant tout échange
    let refused = world
        .client
        .execute(
            &user,
            ExecuteRequest {
                operation: "google@0/gmail_message_list".into(),
                ..request()
            },
        )
        .await
        .expect_err("portée absente");
    assert_eq!(refused.code(), "CONNECT_SCOPE_MISSING");
    assert_eq!(world.provider.received("/token").len(), 2);

    // Suppression : clé détruite aussitôt dans le coffre-fort
    let deleted = world
        .connections()
        .delete(&user, &id)
        .await
        .expect("suppression");
    assert!(deleted.secret_destroyed_at.is_some());
    assert!(world
        .secrets
        .read(ClientRead {
            tenant: Some(TENANT.into()),
            path: created.secret_path.clone(),
            label: None,
        })
        .await
        .is_err());
}

#[tokio::test]
async fn a_service_account_without_delegation_acts_as_itself() {
    let world = world(&[GOOGLE]).await;
    let user = marie(&world).await;
    let (key, file) = key_file().await;
    let created = world
        .connections()
        .create_service_account(&user, params(&file, None))
        .await
        .expect("connexion");
    world.provider.reply(
        "/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-compte", "token_type": "Bearer" }),
        ),
    );
    world.provider.reply(
        "/oauth2/v3/userinfo",
        Reply::json(
            200,
            json!({ "sub": "108000000000000000001", "email": ACCOUNT }),
        ),
    );
    let tested = world
        .client
        .test(&user, &created.id.to_sql(), None)
        .await
        .expect("essai");
    assert!(tested.ok, "{:?}", tested.code);
    assert_eq!(tested.connection.account_label.as_deref(), Some(ACCOUNT));
    let token = world.provider.received("/token");
    let (_, claims) = verified(&token[0].form()["assertion"], &key);
    assert!(claims.get("sub").is_none(), "aucun utilisateur incarné");
}

#[tokio::test]
async fn a_malformed_service_account_key_is_refused_before_anything_is_written() {
    let world = world(&[GOOGLE]).await;
    let user = marie(&world).await;
    let (_, file) = key_file().await;
    let mut other_type: Value = serde_json::from_str(&file).expect("JSON");
    other_type["type"] = json!("authorized_user");
    let mut broken_key: Value = serde_json::from_str(&file).expect("JSON");
    broken_key["private_key"] =
        json!("-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n");
    let mut bad_email: Value = serde_json::from_str(&file).expect("JSON");
    bad_email["client_email"] = json!("pas une adresse");
    let mut blank_key_id: Value = serde_json::from_str(&file).expect("JSON");
    blank_key_id["private_key_id"] = json!("  ");
    for (case, text) in [
        ("JSON illisible", "pas du JSON".to_string()),
        ("autre type", other_type.to_string()),
        ("clé illisible", broken_key.to_string()),
        ("adresse refusée par le Core", bad_email.to_string()),
        ("identifiant de clé blanc", blank_key_id.to_string()),
    ] {
        let error = world
            .connections()
            .create_service_account(&user, params(&text, None))
            .await
            .expect_err(case);
        assert_eq!(error.code(), "CONNECT_SERVICE_ACCOUNT_INVALID", "{case}");
        assert!(!error.to_string().contains("PRIVATE KEY"), "{case}");
    }
    let shown = format!("{:?}", params(&file, None));
    assert!(!shown.contains("PRIVATE KEY") && shown.contains("[REDACTED]"));
    let rows: Vec<lyxal_surreal::RecordId> = world
        .bench
        .client
        .query("SELECT VALUE id FROM connect_connection")
        .await
        .expect("requête")
        .take(0)
        .expect("connexions");
    assert!(rows.is_empty(), "aucune connexion écrite");
}

#[tokio::test]
async fn a_refused_delegation_is_reported_as_a_missing_scope() {
    let world = world(&[GOOGLE]).await;
    let user = marie(&world).await;
    let (_, file) = key_file().await;
    let created = world
        .connections()
        .create_service_account(&user, params(&file, Some("marie@alpha.test")))
        .await
        .expect("connexion");
    let id = created.id.to_sql();
    // Délégation non accordée par l'administrateur du domaine
    world.provider.reply(
        "/token",
        Reply::json(
            401,
            json!({ "error": "unauthorized_client", "error_description": "Client is unauthorized" }),
        ),
    );
    let tested = world.client.test(&user, &id, None).await.expect("essai");
    assert!(!tested.ok);
    assert_eq!(tested.code.as_deref(), Some("CONNECT_SCOPE_MISSING"));
    assert_eq!(tested.connection.state, ConnectionState::Pending);
    // Clé retirée chez le fournisseur
    world.provider.reply(
        "/token",
        Reply::json(400, json!({ "error": "invalid_grant" })),
    );
    let tested = world.client.test(&user, &id, None).await.expect("essai");
    assert_eq!(tested.code.as_deref(), Some("CONNECT_REMOTE_AUTH_FAILED"));
    assert_eq!(
        tested.connection.last_error_code.as_deref(),
        Some("CONNECT_REMOTE_AUTH_FAILED")
    );
    assert!(world.provider.received("/oauth2/v3/userinfo").is_empty());
}

#[tokio::test]
async fn the_vault_keeps_the_account_values_validated_by_the_core() {
    let world = world(&[GOOGLE]).await;
    let user = marie(&world).await;
    let (_, file) = key_file().await;
    let mut padded: Value = serde_json::from_str(&file).expect("JSON");
    padded["client_email"] = json!(format!("  {ACCOUNT} "));
    let created = world
        .connections()
        .create_service_account(&user, params(&padded.to_string(), None))
        .await
        .expect("connexion au compte de service");
    let account = created.service_account.clone().expect("compte de service");
    let stored = world
        .secrets
        .read(ClientRead {
            tenant: Some(TENANT.into()),
            path: created.secret_path.clone(),
            label: None,
        })
        .await
        .expect("clé rangée");
    let stored: Value = serde_json::from_slice(stored.value.expose_secret()).expect("JSON");
    // Aucun nettoyage local : la valeur rangée est celle que le Core a rendue
    assert_eq!(stored["client_email"], json!(account.client_email));
    assert_eq!(stored["private_key_id"], json!(account.key_id));
}
