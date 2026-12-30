//! Routes `/api/v1/connect/*` de bout en bout sur une base embarquée en mode strict : module
//! hébergé (connecteurs de la V1 au catalogue sans installation, tâches planifiées, sonde),
//! installation d'un connecteur à sa première connexion, parcours OAuth complet
//! contre un faux serveur d'autorisation (cookie `__Host-` du témoin, redirection vers la
//! console, `state` sans témoin refusé), connexion par jeton activée par son opération d'essai,
//! essai d'une connexion, publication à chaud d'un connecteur (version installée, fichier refusé
//! avec sa règle et sa ligne, droit propre exigé), révocation et suppression, refus sans jeton,
//! `no-store`.
//!
//! Exécutable de tests séparé : il fournit la clé maîtresse du coffre-fort
//! (`LYXAL__SECRETS__MASTER_KEY`) et la clé de l'accès des fonctions de connecteurs
//! (`LYXAL__CONNECT__RUNNER_KEY`) par des variables d'environnement du processus.

use axum::body::{to_bytes, Body};
use axum::http::{HeaderMap, Request, StatusCode};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_connect::models::AppCreateParams;
use lyxal_connect::package::{files_from_bundle, fingerprint};
use lyxal_connect::{ConnectStore, DefinitionInstaller, Endpoints, TEST_AUTH, TEST_ECHO};
use lyxal_crypto::{
    CryptoEngine, EncryptionKey, KeyId, KeyRingBuilder, KeyUse, RsaModulusBits, RsaSigningKey,
    SecretBytes, StaticKeyResolver,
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
module_install_timeout_seconds = 120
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

/// Requête `POST` d'un texte (fichier de connecteur) au nom de la session `token`.
/// Publication à chaud d'un paquet (`{ files }`).
async fn publish(
    router: &axum::Router,
    token: &str,
    files: &std::collections::BTreeMap<String, String>,
) -> Reply {
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/connect/definitions")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::from(json!({ "files": files }).to_string()))
        .expect("requête");
    let response = tower::ServiceExt::oneshot(router.clone(), request)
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

/// Requête `POST` brute sur l'adresse d'un webhook (sans session).
async fn send_raw(
    router: &axum::Router,
    uri: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> Reply {
    send_with(router, "POST", uri, headers, body).await
}

/// Comme [`send_raw`], avec la méthode choisie (vérification de l'adresse par `HEAD`).
async fn send_with(
    router: &axum::Router,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> Reply {
    let mut request = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = tower::ServiceExt::oneshot(
        router.clone(),
        request.body(Body::from(body.to_vec())).expect("requête"),
    )
    .await
    .expect("réponse");
    let (status, headers) = (response.status(), response.headers().clone());
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("corps");
    Reply {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).to_string(),
    }
}

fn hmac_hex(secret: &str, data: &[u8]) -> String {
    let key = lyxal_crypto::ExternalHmacKey::import(
        SecretBytes::new(secret.as_bytes().to_vec()).expect("octets"),
    )
    .expect("clé");
    lyxal_crypto::sign_external_hmac_sha256(&key, data)
        .expect("signature")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn unix_now() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("horloge")
            .as_secs(),
    )
    .expect("secondes")
}

/// En-têtes d'un message signé du webhook générique (HMAC-SHA256 de « horodatage.corps »).
fn generic_signature(secret: &str, body: &[u8], at: i64) -> (String, String) {
    let mut data = format!("{at}.").into_bytes();
    data.extend_from_slice(body);
    (
        format!("sha256={}", hmac_hex(secret, &data)),
        at.to_string(),
    )
}

/// Routes des webhooks : point d'arrivée générique créé par la route (adresse et secret rendus
/// une fois), message signé (`200`), doublon (`200`, rien de plus), signature fausse ou trop
/// vieille (`401` sans corps), taille dépassée (`413`), adresse inconnue ou retirée (même
/// `404`), défi de Slack et poignée de main de Microsoft, abonnement créé chez le faux
/// fournisseur, retrait.
async fn webhooks(
    router: &axum::Router,
    token: &str,
    fake: &Fake,
    host: &connect::ConnectHost,
    system: &ConnectStore,
    location: &str,
) {
    let created = send(
        router,
        "POST",
        "/api/v1/connect/endpoints",
        Some(token),
        None,
        Some(json!({ "connector": "webhook", "trigger": "received", "subscriber": { "module": "lyxal_essai" } })),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.header("cache-control"), "no-store");
    let url = created.json()["data"]["url"]
        .as_str()
        .expect("adresse")
        .to_string();
    let secret = created.json()["data"]["signing_secret"]
        .as_str()
        .expect("secret rendu une fois")
        .to_string();
    let id = created.json()["data"]["webhook"]["id"]
        .as_str()
        .expect("identifiant")
        .to_string();
    let path = url.trim_start_matches(PUBLIC).to_string();
    assert!(path.starts_with("/api/v1/connect/webhooks/"), "{path}");

    let body = br#"{"commande":42}"#;
    let (signature, at) = generic_signature(&secret, body, unix_now());
    let signed = [
        ("content-type", "application/json"),
        ("x-lyxal-signature", signature.as_str()),
        ("x-lyxal-timestamp", at.as_str()),
        ("x-lyxal-event-id", "evt-1"),
    ];
    let accepted = send_raw(router, &path, &signed, body).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.body);
    assert!(accepted.body.is_empty());
    assert_eq!(accepted.header("cache-control"), "no-store");
    let duplicate = send_raw(router, &path, &signed, body).await;
    assert_eq!(duplicate.status, StatusCode::OK);
    let mut response = system
        .inbox_list(lyxal_connect::models::InboxListParams {
            tenant: Some("auth_organization:alpha".into()),
            ..Default::default()
        })
        .await
        .expect("boîte d'arrivée");
    assert_eq!(response.items.len(), 1);
    assert_eq!(response.items.remove(0).provider_event_id, "evt-1");

    let (forged, at) = generic_signature("autre-secret", body, unix_now());
    let refused = send_raw(
        router,
        &path,
        &[("x-lyxal-signature", &forged), ("x-lyxal-timestamp", &at)],
        body,
    )
    .await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    assert!(refused.body.is_empty(), "aucun détail");
    let (old, at) = generic_signature(&secret, body, unix_now() - 3600);
    let expired = send_raw(
        router,
        &path,
        &[("x-lyxal-signature", &old), ("x-lyxal-timestamp", &at)],
        body,
    )
    .await;
    assert_eq!(expired.status, StatusCode::UNAUTHORIZED);
    let large = vec![b' '; 300 * 1024];
    let too_large = send_raw(router, &path, &[("content-length", "307200")], &large).await;
    assert_eq!(too_large.status, StatusCode::PAYLOAD_TOO_LARGE);

    let unknown = send_raw(router, "/api/v1/connect/webhooks/inconnue", &signed, body).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert!(unknown.body.is_empty());

    // Vérification de l'adresse par HEAD : 404 identique d'une adresse inconnue et d'une adresse
    // dont le déclencheur ne déclare pas cette poignée de main
    for address in [path.as_str(), "/api/v1/connect/webhooks/inconnue"] {
        let head = send_with(router, "HEAD", address, &[], b"").await;
        assert_eq!(head.status, StatusCode::NOT_FOUND, "{address}");
        assert!(head.body.is_empty());
    }

    // Défi de Slack d'un webhook d'application (secret de l'application saisi)
    let app = system
        .app_list(lyxal_connect::models::AppListParams::default())
        .await
        .expect("applications")
        .items
        .into_iter()
        .find(|app| app.connector == "test_echo")
        .expect("application du connecteur d'essai");
    let slack = host
        .webhooks
        .create(
            system,
            lyxal_connect::WebhookRequest {
                app: Some(lyxal_surreal::ToSql::to_sql(&app.id)),
                trigger: "app_event".into(),
                signing_secret: Some(
                    lyxal_crypto::SecretString::new("secret-slack".to_string()).expect("secret"),
                ),
                ..Default::default()
            },
        )
        .await
        .expect("webhook d'application");
    let slack_path = slack
        .url
        .expose_secret()
        .trim_start_matches(PUBLIC)
        .to_string();
    let challenge = br#"{"type":"url_verification","challenge":"defi-42"}"#;
    let at = unix_now().to_string();
    let mut data = format!("v0:{at}:").into_bytes();
    data.extend_from_slice(challenge);
    let signature = format!("v0={}", hmac_hex("secret-slack", &data));
    let answered = send_raw(
        router,
        &slack_path,
        &[
            ("x-slack-request-timestamp", &at),
            ("x-slack-signature", &signature),
        ],
        challenge,
    )
    .await;
    assert_eq!(answered.status, StatusCode::OK, "{}", answered.body);
    assert_eq!(answered.body, "defi-42");
    assert!(answered.header("content-type").starts_with("text/plain"));

    // Abonnement Microsoft Graph (connecteur d'essai) créé chez le faux fournisseur, poignée de
    // main validationToken renvoyée en texte
    let oauth = location
        .split("connection=")
        .nth(1)
        .expect("connexion")
        .replace("%5F", "_")
        .replace("%3A", ":");
    fake.reply(
        "/v1/subscriptions",
        r#"{"id":"abonnement-1","expirationDateTime":"2099-01-01T00:00:00Z"}"#,
    );
    let graph = send(
        router,
        "POST",
        "/api/v1/connect/endpoints",
        Some(token),
        None,
        Some(json!({ "connection": oauth, "trigger": "graph" })),
    )
    .await;
    assert_eq!(graph.status, StatusCode::CREATED, "{}", graph.body);
    assert_eq!(fake.count("/v1/subscriptions"), 1);
    assert_eq!(
        graph.json()["data"]["webhook"]["subscription_id"],
        "abonnement-1"
    );
    assert!(
        graph.json()["data"]["signing_secret"].is_null(),
        "clientState gardé par Lyxal"
    );
    let graph_path = graph.json()["data"]["url"]
        .as_str()
        .expect("adresse")
        .trim_start_matches(PUBLIC)
        .to_string();
    let validation = send_raw(
        router,
        &format!("{graph_path}?validationToken=Validation%3A%20jeton"),
        &[],
        b"",
    )
    .await;
    assert_eq!(validation.status, StatusCode::OK);
    assert_eq!(validation.body, "Validation: jeton");

    // Adresse réaffichée par la route, au nom de l'appelant (session exigée) : la même adresse
    let shown = send(
        router,
        "GET",
        &format!("/api/v1/connect/endpoints/{id}/url"),
        Some(token),
        None,
        None,
    )
    .await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    assert_eq!(shown.header("cache-control"), "no-store");
    assert_eq!(shown.json()["data"]["url"], url.as_str());
    let anonymous = send(
        router,
        "GET",
        &format!("/api/v1/connect/endpoints/{id}/url"),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(anonymous.json()["error"]["code"], "AUTH_SESSION_REQUIRED");

    // Rotation par la route : nouveau secret rendu une fois ; ancien et nouveau acceptés pendant
    // le chevauchement ; une seconde rotation attend la fin du chevauchement
    let rotated = send(
        router,
        "POST",
        &format!("/api/v1/connect/endpoints/{id}/rotate"),
        Some(token),
        None,
        Some(json!({ "overlap_seconds": 3600 })),
    )
    .await;
    assert_eq!(rotated.status, StatusCode::OK, "{}", rotated.body);
    let new_secret = rotated.json()["data"]["signing_secret"]
        .as_str()
        .expect("nouveau secret rendu une fois")
        .to_string();
    assert_ne!(new_secret, secret);
    assert!(rotated.json()["data"]["webhook"]["previous_valid_until"].is_string());
    for (key, event) in [(&secret, "evt-r1"), (&new_secret, "evt-r2")] {
        let (signature, at) = generic_signature(key, body, unix_now());
        let reply = send_raw(
            router,
            &path,
            &[
                ("x-lyxal-signature", &signature),
                ("x-lyxal-timestamp", &at),
                ("x-lyxal-event-id", event),
            ],
            body,
        )
        .await;
        assert_eq!(reply.status, StatusCode::OK, "{event}");
    }
    let busy = send(
        router,
        "POST",
        &format!("/api/v1/connect/endpoints/{id}/rotate"),
        Some(token),
        None,
        None,
    )
    .await;
    assert_eq!(busy.status, StatusCode::CONFLICT, "{}", busy.body);
    assert_eq!(
        busy.json()["error"]["code"],
        "CONNECT_WEBHOOK_ROTATION_IN_PROGRESS"
    );
    // GET sur une adresse sans poignée de main GET : même 404, sans corps
    let get = send(router, "GET", &path, None, None, None).await;
    assert_eq!(get.status, StatusCode::NOT_FOUND);
    assert!(get.body.is_empty());

    // Retrait : l'adresse répond le même 404 qu'une adresse inconnue
    let deleted = send(
        router,
        "DELETE",
        &format!("/api/v1/connect/endpoints/{id}"),
        Some(token),
        None,
        None,
    )
    .await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.body);
    assert_eq!(deleted.json()["data"]["state"], "deleted");
    assert!(deleted.json()["data"]["secret_destroyed_at"].is_string());
    let gone = send_raw(router, &path, &signed, body).await;
    assert_eq!(gone.status, unknown.status);
    assert_eq!(gone.body, unknown.body);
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
    std::env::set_var(
        "LYXAL__CONNECT__RUNNER_KEY",
        "cle-de-l-executant-des-essais-32",
    );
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
    assert_eq!(
        schedules,
        vec![
            "connect-catalog-install",
            "connect-poll",
            "connect-purge",
            "connect-refresh",
            "connect-webhook-renew"
        ]
    );
    // Connecteurs publiés par la release enregistrés au catalogue par le hook, aucun installé
    let mut response = client
        .query("RETURN array::sort((SELECT VALUE connector FROM connect_package WHERE origin = 'release'));")
        .await
        .expect("catalogue");
    let connectors: Vec<String> = response.take(0).expect("catalogue");
    assert_eq!(
        connectors,
        vec![
            "abby",
            "activecampaign",
            "acuity",
            "agorapulse",
            "aircall",
            "airtable",
            "algolia",
            "alma",
            "ankorstore",
            "annuaire_administration",
            "api_carto",
            "api_geo",
            "asana",
            "attio",
            "axonaut",
            "bamboohr",
            "baserow",
            "bdnb",
            "bitbucket",
            "bitly",
            "boamp",
            "bodacc",
            "box",
            "boxtal",
            "brevo",
            "bridge",
            "cal_com",
            "calendly",
            "chargebee",
            "chift",
            "chorus_pro",
            "clickup",
            "close",
            "confluence",
            "crisp",
            "dashdoc",
            "data_ademe",
            "data_economie",
            "data_fair",
            "data_laposte",
            "discord",
            "dolibarr",
            "dropbox",
            "dropcontact",
            "evoliz",
            "factorial",
            "fathom",
            "figma",
            "fintecture",
            "folk",
            "freshdesk",
            "freshservice",
            "front",
            "geoplateforme",
            "github",
            "gitlab",
            "gocardless",
            "google",
            "grist",
            "helloasso",
            "http",
            "hubspot",
            "hunter",
            "iadvize",
            "info_financiere",
            "infomaniak",
            "inpi_rne",
            "inqom",
            "insee_melodi",
            "insee_metadonnees",
            "insee_series",
            "insee_sirene",
            "intercom",
            "jira",
            "jotform",
            "journal_officiel",
            "jours_feries",
            "judilibre",
            "kizeo_forms",
            "klaviyo",
            "la_bonne_alternance",
            "legifrance",
            "lemlist",
            "linear",
            "livestorm",
            "lucca",
            "magento",
            "mailchimp",
            "mailerlite",
            "mailgun",
            "mailjet",
            "mapotempo",
            "microsoft",
            "miro",
            "mollie",
            "mon_entreprise",
            "monday",
            "myunisoft",
            "nocrm",
            "notion",
            "odoo",
            "open_urssaf",
            "opendatasoft",
            "ovhcloud",
            "pandadoc",
            "payfit",
            "paypal",
            "payplug",
            "pennylane",
            "pipedrive",
            "posthog",
            "prestashop",
            "procore",
            "qonto",
            "quickbooks",
            "recherche_entreprises",
            "ringover",
            "rnb",
            "sage_accounting",
            "sage_active",
            "salesforce",
            "samsara",
            "scaleway",
            "sellsy",
            "sendcloud",
            "sendgrid",
            "shopify",
            "slack",
            "smartsheet",
            "spendesk",
            "square",
            "stancer",
            "stripe",
            "sumup",
            "surveymonkey",
            "swan",
            "synchroteam",
            "taleez",
            "tally",
            "todoist",
            "trello",
            "twilio",
            "typeform",
            "urssaf_tiers_prestation",
            "vosfactures",
            "webflow",
            "webhook",
            "webstat",
            "weezevent",
            "whatsapp",
            "woocommerce",
            "wordpress",
            "xero",
            "yousign",
            "yuman",
            "zendesk",
            "zoho_crm",
            "zoom",
        ]
    );
    let mut response = client
        .query("RETURN count((SELECT id FROM connect_definition WHERE state = 'in_service'));")
        .await
        .expect("connecteurs installés");
    let installed: Option<i64> = response.take(0).expect("connecteurs installés");
    assert_eq!(installed, Some(0));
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
    // L'hôte déclaré du connecteur d'essai mène au faux serveur (opérations d'essai)
    let address: std::net::SocketAddr = fake
        .base
        .trim_start_matches("http://")
        .parse()
        .expect("adresse du faux serveur");
    let http = Arc::new(
        OutboundClient::for_local_tests(
            "lyxal-connect",
            HttpSettings::default(),
            StaticResolver::new()
                .with("echo.lyxal.test", address)
                .with("api.auth.lyxal.test", address)
                .with("graph.microsoft.com", address)
                .with("www.googleapis.com", address)
                .with("sso.crm.exemple.test", address)
                .with("api.crm.exemple.test", address),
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
    assert!(host.client.is_some(), "exécution des opérations hébergée");
    connect::install_runner_access(&client.clone().into(), &host)
        .await
        .expect("accès des fonctions de connecteurs");
    // Connecteur d'essai enregistré au catalogue seulement, comme une release : l'application
    // OAuth est créée avant son installation, faite par la route du parcours OAuth
    DefinitionInstaller::new(client.clone())
        .registry()
        .register_embedded(&TEST_ECHO)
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
        CREATE auth_role:auteur_connecteurs CONTENT { scope_key: "installation", key: "auteur_connecteurs", name: "Auteur de connecteurs", scope: "installation", system: false };
        RELATE auth_role:auteur_connecteurs->auth_role_grants->auth_permission:⟨connect.definition.publish⟩;
        CREATE auth_identity:paul CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "paul@lyxal.test" } };
        LET $paul = (RELATE auth_identity:paul->auth_member_of->auth_organization:alpha RETURN AFTER)[0].id;
        RELATE $paul->auth_has_role->auth_role:organization_admin SET granted_at = time::now();
        RELATE auth_identity:paul->auth_has_role->auth_role:auteur_connecteurs SET granted_at = time::now();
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
        .with_connect(host.clone()),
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
    // Paquet installé par la route avant le parcours
    let mut response = client
        .query("RETURN (SELECT VALUE version FROM connect_definition WHERE connector = 'test_echo' AND state = 'in_service');")
        .await
        .expect("connecteur installé");
    let installed: Vec<String> = response.take(0).expect("connecteur installé");
    assert_eq!(installed, vec!["0.1.0"]);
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
    // Opération d'essai réussie (ping du faux serveur) : connexion active
    assert_eq!(
        created.json()["data"]["state"],
        "active",
        "{}",
        created.body
    );
    assert_eq!(created.json()["data"]["last_test_ok"], true);
    assert_eq!(fake.count("/v1/ping"), 1);
    assert!(!created.body.contains("jeton-fixe"));
    let id = created.json()["data"]["id"]
        .as_str()
        .expect("identifiant")
        .to_string();

    // --- Essai d'une connexion ----------------------------------------------------------------
    let tested = send(
        &router,
        "POST",
        &format!("/api/v1/connect/connections/{id}/test"),
        Some(&token),
        None,
        None,
    )
    .await;
    assert_eq!(tested.status, StatusCode::OK, "{}", tested.body);
    assert_eq!(tested.json()["data"]["ok"], true);
    assert_eq!(tested.json()["data"]["connection"]["state"], "active");
    assert_eq!(fake.count("/v1/ping"), 2);

    // --- Connexion d'application Microsoft (client_credentials, lot A2) -----------------------
    // Application de l'installation : locataire dans ses réglages (étiquette d'adresse app) ;
    // la connexion n'a pas d'identifiant propre, l'essai lit l'organisation (compte = locataire)
    let tenant_id = "8c1d2c7e-0b6a-4f5e-9a51-3c2d1e0f9a8b";
    let graph = system
        .app_create(AppCreateParams {
            connector: "microsoft".into(),
            label: "Lyxal Graph".into(),
            client_id: "lyxal-graph".into(),
            settings: Some(lyxal_surreal::SurrealValue::into_value(
                json!({ "tenant": tenant_id }),
            )),
            ..Default::default()
        })
        .await
        .expect("application Microsoft");
    let mut fiche = SecretCreateParams::new(None, graph.secret_path.clone(), "oauth_client");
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
            path: graph.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-graph"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client");
    fake.reply(
        &format!("/{tenant_id}/oauth2/v2.0/token"),
        r#"{"access_token":"jeton-application","token_type":"Bearer","expires_in":3600}"#,
    );
    fake.reply(
        "/v1.0/organization",
        &json!({ "value": [{ "id": tenant_id, "displayName": "Dupont BTP" }] }).to_string(),
    );
    let application = send(
        &router,
        "POST",
        "/api/v1/connect/connections",
        Some(&token),
        None,
        Some(json!({
            "connector": "microsoft",
            "auth_mode": "oauth2_client_credentials",
            "label": "Locataire Dupont",
            "app": lyxal_surreal::ToSql::to_sql(&graph.id)
        })),
    )
    .await;
    assert_eq!(
        application.status,
        StatusCode::CREATED,
        "{}",
        application.body
    );
    assert_eq!(
        application.json()["data"]["state"],
        "active",
        "{}",
        application.body
    );
    assert_eq!(application.json()["data"]["account_id"], tenant_id);
    assert_eq!(fake.count(&format!("/{tenant_id}/oauth2/v2.0/token")), 1);
    assert_eq!(fake.count("/v1.0/organization"), 1);

    // --- Connexion d'application à en-tête secret joint (lot M2) -------------------------------
    // Le moyen oauth2_client_credentials de test_auth déclare des parties : la route les reçoit
    // dans `credentials.parts`, les range dans le coffre-fort et active la connexion par l'essai
    DefinitionInstaller::new(client.clone())
        .registry()
        .register_embedded(&TEST_AUTH)
        .await
        .expect("connecteur d'essai des authentifications");
    let portal = system
        .app_create(AppCreateParams {
            connector: "test_auth".into(),
            label: "Portail".into(),
            client_id: "lyxal-portail".into(),
            ..Default::default()
        })
        .await
        .expect("application du portail");
    let mut fiche = SecretCreateParams::new(None, portal.secret_path.clone(), "oauth_client");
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
            path: portal.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-portail"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client");
    let joined = |credentials: Option<Value>| {
        let mut body = json!({
            "connector": "test_auth",
            "auth_mode": "oauth2_client_credentials",
            "label": "Compte du portail",
            "app": lyxal_surreal::ToSql::to_sql(&portal.id)
        });
        if let Some(credentials) = credentials {
            body["credentials"] = credentials;
        }
        send(
            &router,
            "POST",
            "/api/v1/connect/connections",
            Some(&token),
            None,
            Some(body),
        )
    };
    // Parties absentes ou incomplètes : refusées, rien n'est créé ni appelé
    for refused in [
        None,
        Some(json!({ "parts": { "login": "compte-exemple" } })),
    ] {
        let refused = joined(refused).await;
        assert_eq!(
            refused.json()["error"]["code"],
            "CONNECT_INVALID_PARAMETERS",
            "{}",
            refused.body
        );
    }
    assert_eq!(fake.count("/v1/me"), 0);
    fake.reply(
        "/oauth/token",
        r#"{"access_token":"jeton-portail","token_type":"Bearer","expires_in":3600}"#,
    );
    fake.reply("/v1/me", r#"{"login":"lyxal"}"#);
    let portal_connection = joined(Some(json!({
        "parts": { "login": "compte-exemple", "password": "mot-de-passe-exemple" }
    })))
    .await;
    assert_eq!(
        portal_connection.status,
        StatusCode::CREATED,
        "{}",
        portal_connection.body
    );
    assert_eq!(
        portal_connection.json()["data"]["state"],
        "active",
        "{}",
        portal_connection.body
    );
    assert!(!portal_connection.body.contains("mot-de-passe-exemple"));
    assert_eq!(fake.count("/v1/me"), 1);

    // --- Compte de service Google (oauth2_jwt_bearer, lot A3) --------------------------------
    // Clé JSON dans le corps, rangée dans lyxal_secrets ; assertion échangée au point de jeton
    // déclaré ; essai par « qui suis-je » (compte = utilisateur incarné)
    let rsa = tokio::task::spawn_blocking(|| RsaSigningKey::generate(RsaModulusBits::Rsa2048))
        .await
        .expect("tâche")
        .expect("clé RSA");
    let pem = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
        STANDARD.encode(rsa.export_pkcs8().expose_secret())
    );
    // --- Clé de signature des requêtes d'une application (lot M3) -----------------------------
    // Le moyen oauth2_code de test_auth signe ses requêtes : la clé de l'application est remise
    // par sa route, importée par lyxal_crypto et rangée dans le coffre-fort ; jamais rendue
    let signed_app = ConnectStore::new(client.clone())
        .app_create(AppCreateParams {
            tenant: Some("auth_organization:alpha".into()),
            connector: "test_auth".into(),
            label: "Signée".into(),
            client_id: "lyxal-signe".into(),
            ..Default::default()
        })
        .await
        .expect("application signée");
    let signed_id = lyxal_surreal::ToSql::to_sql(&signed_app.id);
    let signed_key = signed_id.split(':').nth(1).expect("clé").to_string();
    assert!(!signed_app.signing_key_configured);
    let unreadable = send(
        &router,
        "PUT",
        &format!("/api/v1/connect/apps/{signed_key}/signing-key"),
        Some(&token),
        None,
        Some(json!({ "private_key": "pas une clé" })),
    )
    .await;
    assert_eq!(
        unreadable.json()["error"]["code"],
        "CONNECT_SIGNING_KEY_INVALID",
        "{}",
        unreadable.body
    );
    let anonymous_key = send(
        &router,
        "PUT",
        &format!("/api/v1/connect/apps/{signed_key}/signing-key"),
        None,
        None,
        Some(json!({ "private_key": pem })),
    )
    .await;
    assert_eq!(
        anonymous_key.json()["error"]["code"],
        "AUTH_SESSION_REQUIRED"
    );
    let stored_key = send(
        &router,
        "PUT",
        &format!("/api/v1/connect/apps/{signed_key}/signing-key"),
        Some(&token),
        None,
        Some(json!({ "private_key": pem })),
    )
    .await;
    assert_eq!(stored_key.status, StatusCode::OK, "{}", stored_key.body);
    assert_eq!(stored_key.header("cache-control"), "no-store");
    assert_eq!(stored_key.json()["data"]["signing_key_configured"], true);
    assert!(!stored_key.body.contains("PRIVATE KEY"));
    // Secret client de l'application, rangé comme un administrateur le fait
    let mut client_fiche = SecretCreateParams::new(
        Some("auth_organization:alpha".into()),
        signed_app.secret_path.clone(),
        "oauth_client",
    );
    client_fiche.consumers = vec!["lyxal_connect".into()];
    client_fiche.visibility = Some("restricted".into());
    SecretsStore::new(client.clone())
        .secret_create(client_fiche)
        .await
        .expect("fiche du secret client de l'application signée");
    started
        .secrets
        .client("lyxal_connect")
        .write(ClientWrite {
            tenant: Some("auth_organization:alpha".into()),
            path: signed_app.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-client-signe"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client de l'application signée");
    // Suppression de l'application : clé et secret client détruits d'abord, puis application
    // retirée ; aucun chemin de secret rendu
    let removed_app = send(
        &router,
        "DELETE",
        &format!("/api/v1/connect/apps/{signed_key}"),
        Some(&token),
        None,
        None,
    )
    .await;
    assert_eq!(removed_app.status, StatusCode::OK, "{}", removed_app.body);
    assert!(removed_app.json()["data"]["app"].is_string());
    assert!(!removed_app.body.contains("secret_path"));
    let mut response = client
        .query("RETURN !record::exists(type::record($app)) AND count(SELECT id FROM secrets_secret WHERE path = $path) = 0 AND count(SELECT id FROM secrets_secret WHERE path = $client) = 0 AND count(SELECT id FROM secrets_version WHERE secret.path = $client) = 0;")
        .bind(("app", signed_id.clone()))
        .bind(("client", signed_app.secret_path.clone()))
        .bind(("path", signed_app.signing_key_path.clone().expect("chemin de la clé")))
        .await
        .expect("application supprimée");
    let gone: Option<bool> = response.take(0).expect("application supprimée");
    assert_eq!(gone, Some(true));

    let key_file = json!({
        "type": "service_account",
        "private_key_id": "k1",
        "private_key": pem,
        "client_email": "robot@projet-lyxal.iam.gserviceaccount.com"
    });
    let malformed = send(
        &router,
        "POST",
        "/api/v1/connect/connections",
        Some(&token),
        None,
        Some(json!({
            "connector": "google",
            "auth_mode": "oauth2_jwt_bearer",
            "label": "Robot",
            "credentials": { "service_account_key": "pas une clé" }
        })),
    )
    .await;
    assert_eq!(
        malformed.json()["error"]["code"],
        "CONNECT_SERVICE_ACCOUNT_INVALID",
        "{}",
        malformed.body
    );
    fake.reply(
        "/token",
        r#"{"access_token":"jeton-compte","token_type":"Bearer","expires_in":3600}"#,
    );
    fake.reply(
        "/oauth2/v3/userinfo",
        r#"{"sub":"108234567890","email":"marie@alpha.test"}"#,
    );
    let robot = send(
        &router,
        "POST",
        "/api/v1/connect/connections",
        Some(&token),
        None,
        Some(json!({
            "connector": "google",
            "auth_mode": "oauth2_jwt_bearer",
            "label": "Agenda de Marie",
            "credentials": { "service_account_key": key_file },
            "subject": "marie@alpha.test",
            "scopes": ["https://www.googleapis.com/auth/calendar.events"]
        })),
    )
    .await;
    assert_eq!(robot.status, StatusCode::CREATED, "{}", robot.body);
    assert_eq!(robot.json()["data"]["state"], "active", "{}", robot.body);
    assert_eq!(robot.json()["data"]["account_id"], "108234567890");
    assert_eq!(
        robot.json()["data"]["service_account"]["subject"],
        "marie@alpha.test"
    );
    assert!(!robot.body.contains("PRIVATE KEY"));
    assert_eq!(fake.count("/token"), 1);
    assert_eq!(fake.count("/oauth2/v3/userinfo"), 1);

    // --- HTTP générique : connexion d'application à son application propre (objet oauth) -----
    run(
        &client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test', 'sso.crm.exemple.test'], suffixes: [] } };",
    )
    .await;
    fake.reply(
        "/crm/token",
        r#"{"access_token":"jeton-crm","token_type":"Bearer","expires_in":3600}"#,
    );
    fake.reply("/crm-v2", r#"{"ok":true}"#);
    let refused = send(
        &router,
        "POST",
        "/api/v1/connect/connections",
        Some(&token),
        None,
        Some(json!({
            "connector": "http",
            "auth_mode": "oauth2_client_credentials",
            "label": "CRM pirate",
            "config": { "base_url": "https://api.crm.exemple.test/crm-v2" },
            "oauth": { "client_id": "crm", "client_secret": "secret-crm", "token_url": "https://pirate.exemple.test/token" }
        })),
    )
    .await;
    assert_eq!(
        refused.json()["error"]["code"],
        "CONNECT_DESTINATION_FORBIDDEN",
        "{}",
        refused.body
    );
    let generic = send(
        &router,
        "POST",
        "/api/v1/connect/connections",
        Some(&token),
        None,
        Some(json!({
            "connector": "http",
            "auth_mode": "oauth2_client_credentials",
            "label": "CRM robot",
            "config": { "base_url": "https://api.crm.exemple.test/crm-v2" },
            "oauth": {
                "client_id": "crm",
                "client_secret": "secret-crm",
                "token_url": "https://sso.crm.exemple.test/crm/token",
                "client_auth": "client_secret_post"
            }
        })),
    )
    .await;
    assert_eq!(generic.status, StatusCode::CREATED, "{}", generic.body);
    assert_eq!(
        generic.json()["data"]["state"],
        "active",
        "{}",
        generic.body
    );
    assert!(!generic.body.contains("secret-crm"));
    assert_eq!(fake.count("/crm/token"), 1);
    assert_eq!(fake.count("/crm-v2"), 1);
    // L'application propre refusée n'est pas restée ; celle de la connexion lui est propre
    let apps: Vec<String> = client
        .query("SELECT VALUE client_id FROM connect_app WHERE connector = 'http'")
        .await
        .expect("requête")
        .take(0)
        .expect("applications");
    assert_eq!(apps, vec!["crm".to_string()]);

    // --- Publication à chaud d'un connecteur ---------------------------------------------------
    let mut newer = files_from_bundle(TEST_ECHO.bundle).expect("paquet d'essai");
    let header = newer.get_mut("connector.json").expect("en-tête");
    *header = header.replace("\"0.1.0\"", "\"0.2.0\"");
    let forbidden = publish(&router, &token, &newer).await;
    assert_eq!(
        forbidden.json()["error"]["code"],
        "CONNECT_PERMISSION_DENIED",
        "{}",
        forbidden.body
    );
    let author = session_token(
        &auth_host,
        &config,
        "auth_identity:paul",
        "auth_organization:alpha",
    )
    .await;
    let published = publish(&router, &author, &newer).await;
    assert_eq!(published.status, StatusCode::CREATED, "{}", published.body);
    assert_eq!(published.json()["data"]["version"], "0.2.0");
    assert_eq!(published.json()["data"]["action"], "install");
    assert_eq!(published.json()["data"]["previous_version"], "0.1.0");
    assert_eq!(published.json()["data"]["fingerprint"], fingerprint(&newer));
    assert_eq!(published.header("cache-control"), "no-store");
    let mut hostile = newer.clone();
    let header = hostile.get_mut("connector.json").expect("en-tête");
    *header = header.replace("\"0.2.0\"", "\"0.3.0\"");
    let functions = hostile
        .get_mut("functions/test_echo.surql")
        .expect("fonctions propres");
    *functions = functions.replace(
        "message_send_request($p: object) -> object {\n    RETURN {",
        "message_send_request($p: object) -> object {\n    CREATE connect_audit SET x = 1;\n    RETURN {",
    );
    let refused = publish(&router, &author, &hostile).await;
    assert_eq!(
        refused.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        refused.body
    );
    assert_eq!(
        refused.json()["error"]["code"],
        "CONNECT_DEFINITION_FORBIDDEN_STATEMENT"
    );
    assert_eq!(
        refused.json()["error"]["details"]["fields"]["rule"],
        "keyword"
    );
    assert_eq!(
        refused.json()["error"]["details"]["fields"]["file"],
        "functions/test_echo.surql"
    );
    assert!(refused.json()["error"]["details"]["fields"]["line"]
        .as_u64()
        .is_some());

    // --- Webhooks entrants ---------------------------------------------------------------------
    webhooks(&router, &token, &fake, &host, &system, &location).await;

    // --- Déclencheurs par interrogation --------------------------------------------------------
    let subscribed = send(
        &router,
        "POST",
        "/api/v1/connect/triggers",
        Some(&token),
        None,
        Some(json!({ "connection": id, "trigger": "changes", "config": { "list": "commandes" }, "interval_seconds": 600, "subscriber": { "module": "lyxal_essai" } })),
    )
    .await;
    assert_eq!(
        subscribed.status,
        StatusCode::CREATED,
        "{}",
        subscribed.body
    );
    assert_eq!(subscribed.header("cache-control"), "no-store");
    assert_eq!(subscribed.json()["data"]["interval_seconds"], 600);
    assert_eq!(subscribed.json()["data"]["primed"], false);
    assert!(subscribed.json()["data"].get("cursor").is_none());
    let poll = subscribed.json()["data"]["id"]
        .as_str()
        .expect("abonnement")
        .to_string();
    // Première passe lancée tout de suite par le planificateur
    let mut response = client
        .query("RETURN count(SELECT id FROM scheduler_run WHERE task = scheduler_task:⟨connect.poll⟩ AND args.poll = $poll);")
        .bind(("poll", poll.clone()))
        .await
        .expect("exécutions");
    let launched: Option<i64> = response.take(0).expect("exécutions");
    assert_eq!(launched, Some(1));
    let twice = send(
        &router,
        "POST",
        "/api/v1/connect/triggers",
        Some(&token),
        None,
        Some(json!({ "connection": id, "trigger": "changes", "config": { "list": "commandes" } })),
    )
    .await;
    assert_eq!(twice.status, StatusCode::CONFLICT, "{}", twice.body);
    assert_eq!(twice.json()["error"]["code"], "CONNECT_TRIGGER_EXISTS");
    let unknown = send(
        &router,
        "POST",
        "/api/v1/connect/triggers",
        Some(&token),
        None,
        Some(json!({ "connection": id, "trigger": "event" })),
    )
    .await;
    assert_eq!(unknown.json()["error"]["code"], "CONNECT_TRIGGER_NOT_FOUND");
    let listed = send(
        &router,
        "GET",
        &format!("/api/v1/connect/triggers?connection={id}&limit=10"),
        Some(&token),
        None,
        None,
    )
    .await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    assert_eq!(listed.json()["data"]["total"], 1);
    // Intervalle modifié (PR A5)
    let updated = send(
        &router,
        "PATCH",
        &format!("/api/v1/connect/triggers/{poll}"),
        Some(&token),
        None,
        Some(json!({ "interval_seconds": 1800 })),
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK, "{}", updated.body);
    assert_eq!(updated.json()["data"]["interval_seconds"], 1800);
    let refused = send(
        &router,
        "PATCH",
        &format!("/api/v1/connect/triggers/{poll}"),
        Some(&token),
        None,
        Some(json!({ "interval_seconds": 5 })),
    )
    .await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{}", refused.body);
    let malformed = send(
        &router,
        "PATCH",
        &format!("/api/v1/connect/triggers/{poll}"),
        Some(&token),
        None,
        Some(json!({ "interval_seconds": "souvent" })),
    )
    .await;
    assert_eq!(
        malformed.status,
        StatusCode::BAD_REQUEST,
        "{}",
        malformed.body
    );
    let anonymous = send(
        &router,
        "PATCH",
        &format!("/api/v1/connect/triggers/{poll}"),
        None,
        None,
        Some(json!({ "interval_seconds": 1800 })),
    )
    .await;
    assert_eq!(anonymous.json()["error"]["code"], "AUTH_SESSION_REQUIRED");
    let removed = send(
        &router,
        "DELETE",
        &format!("/api/v1/connect/triggers/{poll}"),
        Some(&token),
        None,
        None,
    )
    .await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.body);
    let again = send(
        &router,
        "DELETE",
        &format!("/api/v1/connect/triggers/{poll}"),
        Some(&token),
        None,
        None,
    )
    .await;
    assert_eq!(again.status, StatusCode::NOT_FOUND, "{}", again.body);
    // Abonnement gardé jusqu'à la suppression de sa connexion (vérifié plus bas)
    let kept = send(
        &router,
        "POST",
        "/api/v1/connect/triggers",
        Some(&token),
        None,
        Some(json!({ "connection": id, "trigger": "recent", "config": { "list": "commandes" } })),
    )
    .await;
    assert_eq!(kept.status, StatusCode::CREATED, "{}", kept.body);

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
    // Abonnements d'interrogation supprimés avec la connexion
    let mut response = client
        .query("RETURN count(SELECT id FROM connect_poll_state);")
        .await
        .expect("abonnements");
    let polls: Option<i64> = response.take(0).expect("abonnements");
    assert_eq!(polls, Some(0));

    started.runtime.stop_all().await.expect("arrêt");
}
