//! Routes `/api/v1/connect/*` de bout en bout sur une base embarquée en mode strict : module
//! hébergé (tâches planifiées, sonde), parcours OAuth complet contre un faux serveur
//! d'autorisation (cookie `__Host-` du témoin, redirection vers la console, `state` sans témoin
//! refusé), connexion par jeton, révocation et suppression, refus sans jeton, `no-store`.
//!
//! Exécutable de tests séparé : il fournit la clé maîtresse du coffre-fort par
//! `LYXAL__SECRETS__MASTER_KEY` (variable d'environnement du processus).

use axum::body::{to_bytes, Body};
use axum::http::{HeaderMap, Request, StatusCode};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_connect::models::AppCreateParams;
use lyxal_connect::{ConnectStore, DefinitionInstaller, Endpoints, TEST_ECHO};
use lyxal_crypto::{
    CryptoEngine, EncryptionKey, KeyId, KeyRingBuilder, KeyUse, SecretBytes, StaticKeyResolver,
};
use lyxal_host::{health::HealthRegistry, metrics::Metrics};
use lyxal_outbound::{HttpSettings, OutboundClient, StaticResolver};
use lyxal_secrets::models::SecretCreateParams;
use lyxal_secrets::{ClientWrite, SecretsStore};
use lyxal_server::modules::{auth, connect};
use lyxal_server::{config::AppConfig, context::AppContext, http::build_router, runtime};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::sync::{Arc, Mutex};
use surrealdb::engine::any::{connect as surreal_connect, Any};
use surrealdb::Surreal;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const PUBLIC: &str = "https://console.lyxal.test";

fn ephemeral_key() -> String {
    let mut bytes = uuid::Uuid::new_v4().as_bytes().to_vec();
    bytes.extend_from_slice(uuid::Uuid::new_v4().as_bytes());
    STANDARD.encode(&bytes)
}

fn crypto() -> Arc<CryptoEngine<StaticKeyResolver>> {
    let mut builder = KeyRingBuilder::new();
    builder
        .insert(
            KeyId::parse("server-test").expect("id"),
            EncryptionKey::generate().expect("clé"),
            KeyUse::Active,
        )
        .expect("trousseau");
    Arc::new(CryptoEngine::new(StaticKeyResolver::new(Arc::new(
        builder.build().expect("trousseau"),
    ))))
}

fn config() -> AppConfig {
    let directory = tempfile::tempdir().expect("tempdir");
    fs::write(
        directory.path().join("default.toml"),
        format!(
            r#"
[application]
name = "Lyxal Test"
environment = "test"
instance_id = "test"
version = "0.1.0"

[server]
host = "127.0.0.1"
port = 0
request_timeout_seconds = 30
graceful_shutdown_seconds = 5
max_concurrency = 32
body_limit_bytes = 1048576

[database]
endpoint = "mem://"
namespace = "lyxal_test"
database = "connect_http"
connect_timeout_seconds = 5

[runtime]
module_install_timeout_seconds = 60
module_start_timeout_seconds = 10
module_stop_timeout_seconds = 10

[observability]
log_filter = "info"
json_logs = false
include_target = false
include_thread_ids = false

[cors]
enabled = false
allow_credentials = false
allowed_origins = []
allowed_methods = []
allowed_headers = []

[auth]
public_url = "https://lyxal.test/"

[secrets]
master_key_id = "vault-test"

[connect]
public_base_url = "{PUBLIC}"
"#
        ),
    )
    .expect("écriture de la configuration");
    AppConfig::load_from(directory.path()).expect("configuration valide")
}

/// Faux serveur d'autorisation : réponses servies dans l'ordre par chemin, puis `200 {}` ;
/// chemins reçus gardés.
#[derive(Clone)]
struct Fake {
    base: String,
    replies: Arc<Mutex<HashMap<String, VecDeque<String>>>>,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Fake {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
        let fake = Self {
            base: format!("http://{}", listener.local_addr().expect("adresse")),
            replies: Arc::new(Mutex::new(HashMap::new())),
            seen: Arc::new(Mutex::new(Vec::new())),
        };
        let server = fake.clone();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let server = server.clone();
                tokio::spawn(async move {
                    let mut buffer = Vec::new();
                    let mut chunk = [0u8; 4096];
                    loop {
                        match stream.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buffer.extend_from_slice(&chunk[..n]),
                        }
                        let text = String::from_utf8_lossy(&buffer).to_string();
                        if let Some(end) = text.find("\r\n\r\n") {
                            let length = text[..end]
                                .lines()
                                .filter_map(|line| line.split_once(':'))
                                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                                .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                                .unwrap_or(0);
                            if buffer.len() >= end + 4 + length {
                                break;
                            }
                        }
                    }
                    let text = String::from_utf8_lossy(&buffer).to_string();
                    let path = text
                        .split(' ')
                        .nth(1)
                        .unwrap_or_default()
                        .split('?')
                        .next()
                        .unwrap_or_default()
                        .to_string();
                    server.seen.lock().expect("verrou").push(path.clone());
                    let body = server
                        .replies
                        .lock()
                        .expect("verrou")
                        .get_mut(&path)
                        .and_then(VecDeque::pop_front)
                        .unwrap_or_else(|| "{}".to_string());
                    let out = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(out.as_bytes()).await;
                });
            }
        });
        fake
    }

    fn reply(&self, path: &str, body: &str) {
        self.replies
            .lock()
            .expect("verrou")
            .entry(path.to_string())
            .or_default()
            .push_back(body.to_string());
    }

    fn count(&self, path: &str) -> usize {
        self.seen
            .lock()
            .expect("verrou")
            .iter()
            .filter(|seen| *seen == path)
            .count()
    }
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }

    fn header(&self, name: &str) -> String {
        self.headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string()
    }
}

async fn send(
    router: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    cookie: Option<&str>,
    body: Option<Value>,
) -> Reply {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    if let Some(cookie) = cookie {
        request = request.header("cookie", cookie);
    }
    let body = body.map_or_else(Body::empty, |body| Body::from(body.to_string()));
    let response = tower::ServiceExt::oneshot(router.clone(), request.body(body).expect("requête"))
        .await
        .expect("réponse");
    let (status, headers) = (response.status(), response.headers().clone());
    let bytes = to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .expect("corps");
    Reply {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).to_string(),
    }
}

async fn run(client: &Surreal<Any>, query: &str) {
    client
        .query(query)
        .await
        .expect("requête")
        .check()
        .expect("requête refusée");
}

/// Jeton d'accès d'une session interactive ouverte par la session système.
async fn session_token(
    host: &auth::AuthHost,
    config: &AppConfig,
    identity: &str,
    organization: &str,
) -> String {
    let key = host.keys.signing_key().await.expect("clé");
    let issued = host
        .access
        .store()
        .session_create(lyxal_auth::models::SessionCreateParams {
            identity: identity.to_string(),
            organization: Some(organization.to_string()),
            amr: vec!["password".into()],
            client: lyxal_auth::models::ClientInfo::default(),
            access_slot: key.slot.clone(),
            refresh_token_hash: lyxal_crypto::hash::blake3_hex(identity.as_bytes()),
        })
        .await
        .expect("session");
    lyxal_auth::services::tokens::access_token(
        &key,
        &config.database.namespace,
        &config.database.database,
        &issued,
    )
    .expect("jeton")
    .expose_secret()
    .to_string()
}

fn query_pairs(url: &str) -> HashMap<String, String> {
    lyxal_outbound::Url::parse(url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect()
}

#[tokio::test]
async fn connectors_are_hosted_and_served_through_http() {
    std::env::set_var("LYXAL__SECRETS__MASTER_KEY", ephemeral_key());
    let config = Arc::new(config());
    let client = surreal_connect("mem://").await.expect("connexion");
    client
        .use_ns("lyxal_test")
        .use_db("connect_http")
        .await
        .expect("ns/db");
    let started = runtime::start(&config, &client.clone().into())
        .await
        .expect("démarrage");

    // --- Module hébergé : base stricte, planifications, sonde ----------------------------
    assert!(lyxal_runtime::schema::strict_mode_enabled(&client)
        .await
        .expect("sonde"));
    let mut response = client
        .query("RETURN array::sort((SELECT VALUE name FROM scheduler_schedule WHERE string::starts_with(name, 'connect-')));")
        .await
        .expect("planifications");
    let schedules: Vec<String> = response.take(0).expect("planifications");
    assert_eq!(schedules, vec!["connect-purge", "connect-refresh"]);
    // Sonde : base stricte, aucune connexion en difficulté
    let probe = started
        .runtime
        .health_registry()
        .get_check(&lyxal_runtime::ModuleId::new("lyxal_connect"))
        .expect("sonde de lyxal_connect");
    let result = probe
        .check(&lyxal_runtime::ModuleContext::new("lyxal_connect"))
        .await
        .expect("sonde");
    assert_eq!(
        result.status,
        lyxal_runtime::health::HealthStatus::Healthy,
        "{:?}",
        result.message
    );

    // --- Faux serveur d'autorisation, connecteur d'essai, application de l'installation ----
    let fake = Fake::start().await;
    let http = Arc::new(
        OutboundClient::for_local_tests(
            "lyxal-connect",
            HttpSettings::default(),
            StaticResolver::default(),
        )
        .expect("client sortant"),
    );
    let host = connect::host_with(
        &client.clone().into(),
        &config,
        &started.secrets,
        http,
        Endpoints::local(fake.base.clone()),
        "noeud-essai",
    )
    .expect("services des connecteurs");
    DefinitionInstaller::new(client.clone())
        .install_release("test_echo", TEST_ECHO.source)
        .await
        .expect("connecteur d'essai");
    let system = ConnectStore::new(client.clone());
    let app = system
        .app_create(AppCreateParams {
            connector: "test_echo".into(),
            label: "Lyxal".into(),
            client_id: "lyxal-echo".into(),
            ..Default::default()
        })
        .await
        .expect("application");
    let mut fiche = SecretCreateParams::new(None, app.secret_path.clone(), "oauth_client");
    fiche.consumers = vec!["lyxal_connect".into()];
    SecretsStore::new(client.clone())
        .secret_create(fiche)
        .await
        .expect("fiche du secret client");
    started
        .secrets
        .client("lyxal_connect")
        .write(ClientWrite {
            tenant: None,
            path: app.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-client"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client");

    // --- Personne administratrice de l'organisation alpha -----------------------------------
    run(
        &client,
        r#"
        CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
        CREATE auth_identity:marie CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "marie@lyxal.test" } };
        LET $membership = (RELATE auth_identity:marie->auth_member_of->auth_organization:alpha RETURN AFTER)[0].id;
        RELATE $membership->auth_has_role->auth_role:organization_admin SET granted_at = time::now();
        "#,
    )
    .await;
    let auth_host = auth::host(&client.clone().into(), &config, Some(crypto()))
        .expect("service")
        .expect("service configuré");
    auth::complete_services(Some(&auth_host))
        .await
        .expect("clés");
    let token = session_token(
        &auth_host,
        &config,
        "auth_identity:marie",
        "auth_organization:alpha",
    )
    .await;
    let router = build_router(
        AppContext::new(
            config.clone(),
            client.clone().into(),
            HealthRegistry::default(),
            Metrics::default(),
            started.runtime.clone(),
            Some(auth_host.clone()),
            Default::default(),
        )
        .with_secrets(started.secrets.clone())
        .with_connect(host),
    )
    .expect("routeur");

    // --- Sans jeton : refusé, jamais en cache ------------------------------------------------
    let anonymous = send(
        &router,
        "POST",
        "/api/v1/connect/oauth/start",
        None,
        None,
        Some(json!({ "connector": "test_echo" })),
    )
    .await;
    assert_eq!(
        anonymous.json()["error"]["code"],
        "AUTH_SESSION_REQUIRED",
        "{}",
        anonymous.body
    );
    assert_eq!(anonymous.header("cache-control"), "no-store");

    // --- Parcours OAuth complet ---------------------------------------------------------------
    let start = send(
        &router,
        "POST",
        "/api/v1/connect/oauth/start",
        Some(&token),
        None,
        Some(json!({ "connector": "test_echo", "return_to": "/connexions" })),
    )
    .await;
    assert_eq!(start.status, StatusCode::OK, "{}", start.body);
    assert_eq!(start.header("cache-control"), "no-store");
    let cookie = start.header("set-cookie");
    assert!(
        cookie.starts_with("__Host-lyxal_connect_oauth="),
        "{cookie}"
    );
    for attribute in [
        "Path=/",
        "HttpOnly",
        "Secure",
        "SameSite=Lax",
        "Max-Age=600",
    ] {
        assert!(cookie.contains(attribute), "{cookie}");
    }
    let witness = cookie.split(';').next().expect("témoin").to_string();
    let authorize = start.json()["data"]["authorize_url"]
        .as_str()
        .expect("adresse")
        .to_string();
    let pairs = query_pairs(&authorize);
    assert_eq!(
        pairs["redirect_uri"],
        format!("{PUBLIC}/api/v1/connect/oauth/callback")
    );
    fake.reply(
        "/oauth/token",
        r#"{"access_token":"acces-1","refresh_token":"renouv-1","expires_in":3600,"scope":"echo:read","account":{"id":"compte-1","name":"Compte"}}"#,
    );
    let callback = send(
        &router,
        "GET",
        &format!(
            "/api/v1/connect/oauth/callback?state={}&code=code-1",
            pairs["state"]
        ),
        None,
        Some(&witness),
        None,
    )
    .await;
    assert_eq!(callback.status, StatusCode::SEE_OTHER, "{}", callback.body);
    let location = callback.header("location");
    assert!(
        location.starts_with(&format!(
            "{PUBLIC}/connexions?connect=ok&connection=connect%5Fconnection"
        )),
        "{location}"
    );
    assert!(!location.contains("acces-1"));
    assert!(callback.header("set-cookie").contains("Max-Age=0"));
    assert_eq!(fake.count("/oauth/token"), 1);

    // Retour sans témoin : refusé, aucun échange
    let other = send(
        &router,
        "POST",
        "/api/v1/connect/oauth/start",
        Some(&token),
        None,
        Some(json!({ "connector": "test_echo" })),
    )
    .await;
    let state = query_pairs(
        other.json()["data"]["authorize_url"]
            .as_str()
            .expect("adresse"),
    )["state"]
        .clone();
    let refused = send(
        &router,
        "GET",
        &format!("/api/v1/connect/oauth/callback?state={state}&code=code-2"),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(refused.status, StatusCode::SEE_OTHER);
    assert_eq!(
        refused.header("location"),
        format!("{PUBLIC}/?connect_error=CONNECT%5FOAUTH%5FSTATE%5FINVALID")
    );
    assert_eq!(fake.count("/oauth/token"), 1);

    // --- Connexion par jeton ----------------------------------------------------------------
    let invalid = send(
        &router,
        "POST",
        "/api/v1/connect/connections",
        Some(&token),
        None,
        Some(json!({ "connector": "test_echo", "auth_mode": "bearer", "label": "Écho" })),
    )
    .await;
    assert_eq!(
        invalid.json()["error"]["code"],
        "SERVER_INVALID_REQUEST",
        "{}",
        invalid.body
    );
    let created = send(
        &router,
        "POST",
        "/api/v1/connect/connections",
        Some(&token),
        None,
        Some(json!({
            "connector": "test_echo",
            "auth_mode": "bearer",
            "label": "Écho par jeton",
            "credentials": { "token": "jeton-fixe" }
        })),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.json()["data"]["state"], "pending");
    assert!(!created.body.contains("jeton-fixe"));
    let id = created.json()["data"]["id"]
        .as_str()
        .expect("identifiant")
        .to_string();

    // --- Révocation et suppression -----------------------------------------------------------
    let oauth = location
        .split("connection=")
        .nth(1)
        .expect("connexion")
        .replace("%5F", "_")
        .replace("%3A", ":");
    let revoked = send(
        &router,
        "POST",
        &format!("/api/v1/connect/connections/{oauth}/revoke"),
        Some(&token),
        None,
        None,
    )
    .await;
    assert_eq!(revoked.status, StatusCode::OK, "{}", revoked.body);
    assert_eq!(revoked.json()["data"]["state"], "revoked");
    assert_eq!(fake.count("/oauth/revoke"), 1);
    let deleted = send(
        &router,
        "DELETE",
        &format!("/api/v1/connect/connections/{id}"),
        Some(&token),
        None,
        None,
    )
    .await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.body);
    assert_eq!(deleted.json()["data"]["state"], "deleted");

    started.runtime.stop_all().await.expect("arrêt");
}
