//! PR A7 contre le faux fournisseur : authentifications du catalogue avec le connecteur d'essai
//! `test_auth` (hôte `api.auth.lyxal.test`). Installation d'application GitHub : clé PKCS#8 ou
//! PKCS#1 lue en Rust et rangée en PKCS#8 dans `lyxal_secrets`, jeton JWT RS256 de l'application
//! (émetteur = identifiant de l'application, dix minutes au plus) vérifié par le faux point de
//! jeton dont l'adresse porte l'installation, jeton d'installation gardé en mémoire et redemandé
//! après un `401`, clé illisible refusée sans rien écrire ; clé composée appliquée dans ses en-têtes
//! déclarés, valeur à saut de ligne refusée ; signature AWS SigV4 posée à chaque essai (portée
//! région / service, jeton de session, requête canonique).

use std::collections::BTreeMap;

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use lyxal_connect::models::{ConnectionActivateParams, ConnectionCreateParams};
use lyxal_connect::{
    AppInstallationConnectionParams, ConnectStore, ExecuteRequest, StaticCredentials, TEST_AUTH,
};
use lyxal_crypto::{RsaModulusBits, RsaSigningKey, SecretString};
use lyxal_secrets::ClientRead;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{marie, world, World, TENANT};
use crate::provider::Reply;

const TOKEN_PATH: &str = "/app/installations/42/access_tokens";
const ME_PATH: &str = "/v1/me";

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

fn call(connection: &str, operation: &str, input: Value) -> ExecuteRequest {
    ExecuteRequest {
        tenant: TENANT.into(),
        connection: connection.into(),
        operation: operation.into(),
        input,
        ..Default::default()
    }
}

/// PEM en lignes de 64 caractères.
fn pem(label: &str, der: &[u8]) -> String {
    let body = STANDARD.encode(der);
    let lines: Vec<&str> = body
        .as_bytes()
        .chunks(64)
        .map(|chunk| std::str::from_utf8(chunk).expect("base64"))
        .collect();
    format!(
        "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
        lines.join("\n")
    )
}

/// `RSAPrivateKey` (PKCS#1) contenu dans une clé PKCS#8 : la chaîne d'octets de sa séquence
/// (RFC 5208), la forme des clés que GitHub fait télécharger.
fn pkcs1_of(pkcs8: &[u8]) -> Vec<u8> {
    fn header(der: &[u8]) -> (usize, usize) {
        let first = der[1];
        if first < 0x80 {
            return (2, usize::from(first));
        }
        let count = usize::from(first & 0x7f);
        let len = der[2..2 + count]
            .iter()
            .fold(0, |len, byte| len << 8 | usize::from(*byte));
        (2 + count, len)
    }
    let (outer, _) = header(pkcs8);
    let mut rest = &pkcs8[outer..];
    loop {
        let (head, len) = header(rest);
        if rest[0] == 0x04 {
            return rest[head..head + len].to_vec();
        }
        rest = &rest[head + len..];
    }
}

/// Clé RSA de 2048 bits (tirée hors de la boucle asynchrone), son PEM PKCS#8 et son PEM PKCS#1.
async fn app_key() -> (RsaSigningKey, String, String) {
    let key = tokio::task::spawn_blocking(|| RsaSigningKey::generate(RsaModulusBits::Rsa2048))
        .await
        .expect("tâche")
        .expect("clé RSA");
    let der = key.export_pkcs8();
    let pkcs8 = pem("PRIVATE KEY", der.expose_secret());
    let pkcs1 = pem("RSA PRIVATE KEY", &pkcs1_of(der.expose_secret()));
    (key, pkcs8, pkcs1)
}

/// Valeur rangée dans `lyxal_secrets` pour une connexion.
async fn stored_key(world: &World, path: String) -> Value {
    let stored = world
        .secrets
        .read(ClientRead {
            tenant: Some(TENANT.into()),
            path,
            label: None,
        })
        .await
        .expect("clé rangée");
    serde_json::from_slice(stored.value.expose_secret()).expect("JSON")
}

fn installation(private_key: &str) -> AppInstallationConnectionParams {
    AppInstallationConnectionParams {
        tenant: TENANT.into(),
        connector: "test_auth".into(),
        major: None,
        label: "Dépôts".into(),
        visibility: None,
        roles: None,
        config: Some(lyxal_surreal::SurrealValue::into_value(
            json!({ "installation_id": "42" }),
        )),
        app_id: "123456".into(),
        private_key: secret(private_key),
        language: None,
    }
}

async fn activate(world: &World, connection: &str) {
    world
        .bench
        .store
        .connection_activate(ConnectionActivateParams {
            connection: connection.into(),
            ..Default::default()
        })
        .await
        .expect("activation");
}

/// Revendications d'un jeton JWT, signature vérifiée par la clé publique de l'application.
fn verified_claims(jwt: &str, key: &RsaSigningKey) -> Value {
    let parts: Vec<&str> = jwt.split('.').collect();
    assert_eq!(parts.len(), 3, "JWS compact");
    let signature = URL_SAFE_NO_PAD.decode(parts[2]).expect("signature");
    let signed = format!("{}.{}", parts[0], parts[1]);
    assert!(
        key.public_key()
            .verify_rs256(signed.as_bytes(), &signature)
            .expect("vérification"),
        "signature RS256 de la clé de l'application"
    );
    let header: Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).expect("base64url"))
            .expect("JSON");
    assert_eq!(header["alg"], "RS256");
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).expect("base64url")).expect("JSON")
}

fn installation_token(token: &str) -> Reply {
    Reply::json(
        201,
        json!({ "token": token, "expires_at": "2099-01-01T00:00:00Z", "permissions": { "contents": "read" } }),
    )
}

#[tokio::test]
async fn a_github_app_installation_exchanges_its_jwt_for_an_installation_token() {
    let world = world(&[TEST_AUTH]).await;
    let user: ConnectStore = marie(&world).await;
    let (key, pem, _) = app_key().await;
    let created = world
        .connections()
        .create_app_installation(&user, installation(&pem))
        .await
        .expect("connexion à l'installation");
    let id = created.id.to_sql();
    assert_eq!(
        created
            .app_installation
            .as_ref()
            .map(|app| app.app_id.as_str()),
        Some("123456")
    );
    // Clé dans le coffre-fort seulement : identifiant et PEM PKCS#8, jamais dans la base
    let stored = stored_key(&world, created.secret_path.clone()).await;
    assert_eq!(stored["app_id"], "123456");
    assert_eq!(stored["private_key"].as_str(), Some(pem.as_str()));
    activate(&world, &id).await;

    world
        .provider
        .reply(TOKEN_PATH, installation_token("ghs_premier"));
    world
        .provider
        .reply(ME_PATH, Reply::json(200, json!({ "login": "lyxal" })));
    let output = world
        .client
        .execute(&user, call(&id, "test_auth@0/me_get", json!({})))
        .await
        .expect("appel avec le jeton d'installation");
    assert_eq!(output.output, json!({ "account": { "login": "lyxal" } }));
    let exchanged = world.provider.received(TOKEN_PATH);
    assert_eq!(exchanged.len(), 1);
    assert_eq!(exchanged[0].method, "POST");
    assert_eq!(
        exchanged[0].header("accept"),
        Some("application/vnd.github+json")
    );
    let jwt = exchanged[0]
        .header("authorization")
        .and_then(|value| value.strip_prefix("Bearer "))
        .expect("jeton de l'application");
    let claims = verified_claims(jwt, &key);
    assert_eq!(claims["iss"], "123456");
    let (iat, exp) = (
        claims["iat"].as_i64().expect("iat"),
        claims["exp"].as_i64().expect("exp"),
    );
    assert!(exp - iat <= 600, "dix minutes au plus");
    let seen = world.provider.received(ME_PATH);
    assert_eq!(seen[0].header("authorization"), Some("Bearer ghs_premier"));

    // Jeton gardé en mémoire : aucun nouvel échange
    world
        .provider
        .reply(ME_PATH, Reply::json(200, json!({ "login": "lyxal" })));
    world
        .client
        .execute(&user, call(&id, "test_auth@0/me_get", json!({})))
        .await
        .expect("second appel");
    assert_eq!(world.provider.received(TOKEN_PATH).len(), 1);

    // Jeton refusé : redemandé une fois, appel rejoué avec le nouveau jeton
    world.provider.reply(
        ME_PATH,
        Reply::json(401, json!({ "message": "Bad credentials" })),
    );
    world
        .provider
        .reply(TOKEN_PATH, installation_token("ghs_second"));
    world
        .provider
        .reply(ME_PATH, Reply::json(200, json!({ "login": "lyxal" })));
    world
        .client
        .execute(&user, call(&id, "test_auth@0/me_get", json!({})))
        .await
        .expect("appel après le renouvellement");
    assert_eq!(world.provider.received(TOKEN_PATH).len(), 2);
    let seen = world.provider.received(ME_PATH);
    assert_eq!(
        seen.last().and_then(|last| last.header("authorization")),
        Some("Bearer ghs_second")
    );
}

#[tokio::test]
async fn a_pkcs1_app_key_is_accepted_and_kept_in_pkcs8() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let (key, pkcs8, pkcs1) = app_key().await;
    let created = world
        .connections()
        .create_app_installation(&user, installation(&pkcs1))
        .await
        .expect("clé PKCS#1 acceptée");
    // Rangée en PEM PKCS#8 (forme de `export_pkcs8`), jamais sous la forme saisie
    let stored = stored_key(&world, created.secret_path.clone()).await;
    assert_eq!(stored["private_key"].as_str(), Some(pkcs8.as_str()));
    let id = created.id.to_sql();
    activate(&world, &id).await;
    world
        .provider
        .reply(TOKEN_PATH, installation_token("ghs_pkcs1"));
    world
        .provider
        .reply(ME_PATH, Reply::json(200, json!({ "login": "lyxal" })));
    world
        .client
        .execute(&user, call(&id, "test_auth@0/me_get", json!({})))
        .await
        .expect("appel avec la clé importée en PKCS#1");
    let exchanged = world.provider.received(TOKEN_PATH);
    let jwt = exchanged[0]
        .header("authorization")
        .and_then(|value| value.strip_prefix("Bearer "))
        .expect("jeton de l'application");
    assert_eq!(verified_claims(jwt, &key)["iss"], "123456");
}

#[tokio::test]
async fn an_unreadable_app_key_is_refused_before_any_write() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let pkcs1 = "-----BEGIN RSA PRIVATE KEY-----\nMIIBOgIBAAJBAK\n-----END RSA PRIVATE KEY-----\n";
    for refused in [pkcs1, "pas une clé"] {
        let error = world
            .connections()
            .create_app_installation(&user, installation(refused))
            .await
            .expect_err("clé refusée");
        assert_eq!(error.code(), "CONNECT_APP_KEY_INVALID");
        assert!(!format!("{error:?}").contains("MIIBOgIBAAJBAK"));
    }
    let rows: Vec<Value> = world
        .bench
        .client
        .query("SELECT VALUE id FROM connect_connection")
        .await
        .expect("requête")
        .take::<lyxal_surreal::Value>(0)
        .map(|value| match value.into_json_value() {
            Value::Array(rows) => rows,
            other => vec![other],
        })
        .expect("lignes");
    assert!(rows.is_empty(), "aucune connexion écrite");
}

#[tokio::test]
async fn a_composite_key_is_applied_in_its_declared_headers() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let parts = |key: &str, token: &str| {
        let mut parts = BTreeMap::new();
        parts.insert("key".to_string(), secret(key));
        parts.insert("token".to_string(), secret(token));
        StaticCredentials::Composite(parts)
    };
    let connection = world
        .static_connection(
            &user,
            "test_auth",
            "composite_key",
            parts("cle-1", "jeton-1"),
            json!({}),
        )
        .await;
    world
        .provider
        .reply(ME_PATH, Reply::json(200, json!({ "id": 7 })));
    world
        .client
        .execute(&user, call(&connection, "test_auth@0/me_get", json!({})))
        .await
        .expect("appel par clé composée");
    let seen = world.provider.received(ME_PATH);
    assert_eq!(
        seen[0].header("authorization"),
        Some("Token key=cle-1, token=jeton-1")
    );
    assert_eq!(seen[0].header("x-auth-key"), Some("cle-1"));

    // Partie manquante : refusée par la base (noms comparés aux parties déclarées)
    let mut missing = BTreeMap::new();
    missing.insert("key".to_string(), secret("cle-1"));
    let connections = world.connections();
    let create = |credentials: StaticCredentials| {
        connections.create_with_credentials(
            &user,
            ConnectionCreateParams {
                tenant: TENANT.into(),
                connector: "test_auth".into(),
                auth_mode: "composite_key".into(),
                label: "Clé".into(),
                ..Default::default()
            },
            credentials,
        )
    };
    let error = create(StaticCredentials::Composite(missing))
        .await
        .expect_err("partie manquante");
    assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
    // Saut de ligne dans une partie : refusé avant toute écriture, sans la valeur
    let error = create(parts("cle\r\nx-injecte: 1", "jeton"))
        .await
        .expect_err("valeur d'en-tête refusée");
    assert_eq!(error.code(), "CONNECT_INVALID_PARAMETERS");
    assert!(!format!("{error:?}").contains("x-injecte"));
}

#[tokio::test]
async fn an_aws_access_key_signs_each_request_with_sigv4() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = world
        .static_connection(
            &user,
            "test_auth",
            "aws_sigv4",
            StaticCredentials::Aws {
                access_key_id: "AKIDEXAMPLE".into(),
                secret_access_key: secret("wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"),
                session_token: Some(secret("jeton-de-session")),
            },
            json!({ "region": "eu-west-3" }),
        )
        .await;
    world.provider.reply(
        ME_PATH,
        Reply::json(200, json!({ "arn": "arn:aws:iam::1:user/x" })),
    );
    world
        .provider
        .reply("/v1/notes", Reply::json(200, json!({ "id": "n1" })));
    world
        .client
        .execute(&user, call(&connection, "test_auth@0/me_get", json!({})))
        .await
        .expect("lecture signée");
    world
        .client
        .execute(
            &user,
            call(
                &connection,
                "test_auth@0/note_create",
                json!({ "text": "Devis signé" }),
            ),
        )
        .await
        .expect("écriture signée");
    for request in [
        &world.provider.received(ME_PATH)[0],
        &world.provider.received("/v1/notes")[0],
    ] {
        let date = request.header("x-amz-date").expect("x-amz-date");
        assert_eq!(date.len(), 16);
        let authorization = request.header("authorization").expect("signature");
        let prefix = format!(
            "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/{}/eu-west-3/execute-api/aws4_request, SignedHeaders=host;x-amz-date;x-amz-security-token, Signature=",
            &date[..8]
        );
        let signature = authorization
            .strip_prefix(&prefix)
            .unwrap_or_else(|| panic!("en-tête de signature : {authorization}"));
        assert_eq!(signature.len(), 64);
        assert!(signature.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(
            request.header("x-amz-security-token"),
            Some("jeton-de-session")
        );
        // Service autre que s3 : aucune empreinte du corps en en-tête
        assert_eq!(request.header("x-amz-content-sha256"), None);
    }
    // Requête envoyée telle qu'elle a été signée (forme canonique)
    let me = &world.provider.received(ME_PATH)[0];
    assert!(me
        .query
        .contains(&("prefix".to_string(), "x/y z".to_string())));
    assert!(me.query.contains(&("view".to_string(), "full".to_string())));
}

/// Champ secret du corps (`body_key`, façon Moodle) : dans le corps seulement, absent de
/// l'adresse, des erreurs, du journal et d'une réponse qui le répète ; une opération sans
/// formulaire ne part pas.
#[tokio::test]
async fn a_body_key_is_never_in_the_address_the_errors_nor_the_journal() {
    const FORMS: &str = "/v1/forms";
    const KEY: &str = "cle & très/secrète";
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connection = world
        .static_connection(
            &user,
            "test_auth",
            "body_key",
            StaticCredentials::Composite(BTreeMap::from([("token".to_string(), secret(KEY))])),
            json!({}),
        )
        .await;
    let write = || {
        call(
            &connection,
            "test_auth@0/form_note_create",
            json!({ "text": "Devis signé" }),
        )
    };
    world
        .provider
        .reply(FORMS, Reply::json(200, json!({ "id": "n1", "echo": KEY })));
    let done = world
        .client
        .execute(&user, write())
        .await
        .expect("écriture");
    // Refus du service
    world.provider.reply(
        FORMS,
        Reply::json(400, json!({ "error": format!("refus de {KEY}") })),
    );
    let refused = world
        .client
        .execute(&user, write())
        .await
        .expect_err("refus du service");
    // Opération du connecteur qui n'est pas un formulaire : refusée avant l'envoi
    let unsent = world
        .client
        .execute(&user, call(&connection, "test_auth@0/me_get", json!({})))
        .await
        .expect_err("opération sans formulaire");
    assert_eq!(unsent.code(), "CONNECT_REQUEST_INVALID");
    assert!(world.provider.received(ME_PATH).is_empty());

    let seen = world.provider.received(FORMS);
    assert_eq!(seen.len(), 2);
    for request in &seen {
        assert_eq!(
            request.query,
            vec![("function".to_string(), "note_create".to_string())]
        );
        assert!(request.header("authorization").is_none());
        let fields: Vec<(String, String)> =
            form_urlencoded::parse(&request.body).into_owned().collect();
        assert_eq!(
            fields,
            vec![
                ("text".to_string(), "Devis signé".to_string()),
                ("wstoken".to_string(), KEY.to_string())
            ]
        );
    }
    // Résultat, erreurs, journal et fiche de la connexion : jamais la clé
    let stored = world
        .bench
        .client
        .query("SELECT * FROM connect_audit; SELECT * FROM connect_connection;")
        .await
        .expect("requête");
    let texts = [
        format!("{done:?}"),
        format!("{refused:?} {refused}"),
        format!("{unsent:?} {unsent}"),
        format!("{stored:?}"),
    ];
    for text in texts {
        // En clair, puis encodée comme dans le corps envoyé
        assert!(
            !text.contains("crète") && !text.contains("cr%C3%A8te"),
            "clé rendue : {text}"
        );
    }
    assert_eq!(done.output["note"]["echo"], "[REDACTED]");
}
