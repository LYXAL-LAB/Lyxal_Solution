//! Autorisation et jetons (PR 2) contre un faux serveur d'autorisation sur la boucle locale :
//! parcours OAuth complet (PKCE S256, témoin du navigateur, `state` rejoué, autre compte à la
//! réautorisation), jetons rangés en `managed_token`, renouvellement réservé (deux demandes
//! simultanées : un seul appel au fournisseur), `invalid_grant`, connexion par clé, révocation
//! et suppression (secret détruit).

use lyxal_connect::models::{
    AppCreateParams, AppListParams, AppRefParams, ConnectionCreateParams, ConnectionRefParams,
    ConnectionState,
};
use lyxal_connect::{
    CallbackRequest, ConnectStore, Connections, DefinitionInstaller, Endpoints, OAuthFlow,
    StartRequest, StaticCredentials, TokenSettings, TokenSource, TEST_ECHO,
};
use lyxal_crypto::{EncryptionKey, KeyId, ResolvedKey, SecretBytes, SecretString};
use lyxal_outbound::{HttpSettings, OutboundClient, StaticResolver};
use lyxal_secrets::models::{SecretCreateParams, SecretGetParams};
use lyxal_secrets::{ClientWrite, MasterKeys, SecretsClient, SecretsStore};
use lyxal_surreal::ToSql;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

use crate::support::{bench, person, run, Bench};

const TENANT: &str = "auth_organization:alpha";
const PUBLIC: &str = "https://console.lyxal.test";

/// Requête reçue par le faux serveur.
#[derive(Debug, Clone)]
struct Seen {
    path: String,
    authorization: Option<String>,
    form: HashMap<String, String>,
}

/// Réponses préparées par chemin : statut et corps JSON.
/// Réponse préparée : statut, corps, délai et, facultativement, signal attendu avant de répondre.
type Prepared = (u16, String, Duration, Option<Arc<Notify>>);
type Replies = HashMap<String, VecDeque<Prepared>>;

/// Faux serveur d'autorisation : réponses servies dans l'ordre par chemin, puis `200 {}`.
#[derive(Clone)]
struct Fake {
    base: String,
    replies: Arc<Mutex<Replies>>,
    seen: Arc<Mutex<Vec<Seen>>>,
    /// Réveillé à chaque requête reçue (après son inscription dans `seen`).
    arrivals: Arc<Notify>,
}

impl Fake {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
        let fake = Self {
            base: format!("http://{}", listener.local_addr().expect("adresse")),
            replies: Arc::new(Mutex::new(HashMap::new())),
            seen: Arc::new(Mutex::new(Vec::new())),
            arrivals: Arc::new(Notify::new()),
        };
        let server = fake.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let server = server.clone();
                tokio::spawn(async move { server.serve(stream).await });
            }
        });
        fake
    }

    fn reply(&self, path: &str, status: u16, body: &str) {
        // Un peu de délai : deux renouvellements simultanés se recouvrent
        self.reply_after(path, status, body, Duration::from_millis(50));
    }

    /// Réponse servie après `delay` (fournisseur lent, reprises sur `429`).
    fn reply_after(&self, path: &str, status: u16, body: &str, delay: Duration) {
        self.replies
            .lock()
            .expect("verrou")
            .entry(path.to_string())
            .or_default()
            .push_back((status, body.to_string(), delay, None));
    }

    /// Réponse servie seulement après `gate.notify_one()` : la requête est reçue, puis tenue
    /// jusqu'au signal de l'essai (aucun délai fixe).
    fn reply_when(&self, path: &str, status: u16, body: &str, gate: Arc<Notify>) {
        self.replies
            .lock()
            .expect("verrou")
            .entry(path.to_string())
            .or_default()
            .push_back((status, body.to_string(), Duration::ZERO, Some(gate)));
    }

    /// Attend que `count` requêtes au moins aient été reçues sur `path`.
    async fn received(&self, path: &str, count: usize) {
        loop {
            let arrival = self.arrivals.notified();
            tokio::pin!(arrival);
            arrival.as_mut().enable();
            if self.seen(path).len() >= count {
                return;
            }
            arrival.await;
        }
    }

    fn seen(&self, path: &str) -> Vec<Seen> {
        self.seen
            .lock()
            .expect("verrou")
            .iter()
            .filter(|seen| seen.path == path)
            .cloned()
            .collect()
    }

    async fn serve(&self, mut stream: TcpStream) {
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 4096];
        let head_end = loop {
            if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                break at + 4;
            }
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            }
        };
        let head = String::from_utf8_lossy(&buffer[..head_end]).to_string();
        let mut lines = head.split("\r\n");
        let target = lines
            .next()
            .unwrap_or_default()
            .split(' ')
            .nth(1)
            .unwrap_or_default()
            .to_string();
        let headers: HashMap<String, String> = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
            .collect();
        let length: usize = headers
            .get("content-length")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        while buffer.len() < head_end + length {
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            }
        }
        let body = String::from_utf8_lossy(&buffer[head_end..head_end + length]).to_string();
        let form = body
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        let path = target.split('?').next().unwrap_or_default().to_string();
        self.seen.lock().expect("verrou").push(Seen {
            path: path.clone(),
            authorization: headers.get("authorization").cloned(),
            form,
        });
        self.arrivals.notify_waiters();
        let (status, body, delay, gate) = self
            .replies
            .lock()
            .expect("verrou")
            .get_mut(&path)
            .and_then(VecDeque::pop_front)
            .unwrap_or((200, "{}".to_string(), Duration::from_millis(50), None));
        // Signal attendu, puis délai de la réponse préparée (50 ms par défaut)
        if let Some(gate) = gate {
            gate.notified().await;
        }
        tokio::time::sleep(delay).await;
        let out = format!(
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(out.as_bytes()).await;
    }
}

/// Banc OAuth : base, connecteur d'essai publié, application de l'installation et son secret
/// client, coffre-fort, client sortant vers le faux serveur.
struct World {
    bench: Bench,
    fake: Fake,
    secrets: SecretsClient,
    vault: SecretsStore,
    http: Arc<OutboundClient>,
}

impl World {
    fn flow(&self) -> OAuthFlow {
        OAuthFlow::new(
            self.bench.store.clone(),
            self.secrets.clone(),
            self.http.clone(),
            Endpoints::local(self.fake.base.clone()),
            PUBLIC,
        )
    }

    fn tokens(&self, node: &str) -> TokenSource {
        self.tokens_with(node, Duration::from_secs(30), Duration::from_secs(10))
    }

    /// Source du nœud `node` avec une réservation de `claim`, prolongée toutes les `heartbeat`.
    fn tokens_with(&self, node: &str, claim: Duration, heartbeat: Duration) -> TokenSource {
        TokenSource::new(
            self.bench.store.clone(),
            self.secrets.clone(),
            self.http.clone(),
            Endpoints::local(self.fake.base.clone()),
            node,
            TokenSettings {
                margin: Duration::from_secs(300),
                wait: Duration::from_secs(5),
                poll: Duration::from_millis(20),
                claim,
                heartbeat,
            },
        )
    }

    /// Vue de la connexion (session système).
    async fn view(&self, connection: &str) -> lyxal_connect::models::ConnectionView {
        self.bench
            .store
            .connection_get(ConnectionRefParams {
                connection: connection.to_string(),
                language: None,
            })
            .await
            .expect("connexion")
    }

    /// Jetons rangés de la connexion (JSON) et numéro de leur version.
    async fn stored(&self, connection: &str) -> (serde_json::Value, i64) {
        let view = self.view(connection).await;
        let read = self
            .secrets
            .read_managed_token(Some(TENANT.into()), view.secret_path)
            .await
            .expect("jetons");
        (
            serde_json::from_slice(read.value.expose_secret()).expect("JSON"),
            read.number,
        )
    }

    /// Demandes de renouvellement reçues par le faux fournisseur.
    fn refreshes(&self) -> Vec<Seen> {
        self.fake
            .seen("/oauth/token")
            .into_iter()
            .filter(|seen| seen.form.get("grant_type").map(String::as_str) == Some("refresh_token"))
            .collect()
    }

    fn connections(&self) -> Connections {
        Connections::new(
            self.bench.store.clone(),
            self.vault.clone(),
            self.secrets.clone(),
            self.http.clone(),
            Endpoints::local(self.fake.base.clone()),
        )
    }
}

async fn world() -> World {
    let bench = bench().await;
    DefinitionInstaller::new(bench.client.clone())
        .install_release(&TEST_ECHO)
        .await
        .expect("connecteur d'essai");
    let master = MasterKeys::from_keys(
        ResolvedKey::new(
            KeyId::parse("vault-1").expect("identifiant"),
            Arc::new(EncryptionKey::generate().expect("clé")),
        ),
        None,
    )
    .expect("trousseau maître");
    let vault = SecretsStore::new(bench.client.clone());
    let secrets = SecretsClient::new(vault.clone(), Some(master), "lyxal_connect");
    let app = bench
        .store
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
    vault
        .secret_create(fiche)
        .await
        .expect("fiche du secret client");
    secrets
        .write(ClientWrite {
            tenant: None,
            path: app.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-client"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client");
    let fake = Fake::start().await;
    let http = Arc::new(
        OutboundClient::for_local_tests(
            "lyxal-connect",
            HttpSettings::default(),
            StaticResolver::default(),
        )
        .expect("client sortant"),
    );
    World {
        bench,
        fake,
        secrets,
        vault,
        http,
    }
}

/// Session de Marie, qui crée et gère ses connexions.
async fn marie(world: &World) -> ConnectStore {
    ConnectStore::new(
        person(
            &world.bench.client,
            "marie",
            &[
                "connect.catalog.read",
                "connect.connection.read",
                "connect.connection.create",
                "connect.connection.use",
            ],
        )
        .await,
    )
}

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

fn query(url: &str) -> HashMap<String, String> {
    let parsed = lyxal_outbound::Url::parse(url).expect("adresse");
    parsed.query_pairs().into_owned().collect()
}

const TOKENS: &str = r#"{"access_token":"acces-1","refresh_token":"renouv-1","token_type":"Bearer","expires_in":3600,"scope":"echo:read","account":{"id":"compte-1","name":"Compte Écho"}}"#;

/// Parcours complet : rend la connexion créée et le témoin du navigateur.
async fn authorize(world: &World, user: &ConnectStore) -> String {
    let flow = world.flow();
    let started = flow
        .start(
            user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                return_to: Some("/connexions".into()),
                ..Default::default()
            },
        )
        .await
        .expect("début du parcours");
    let pairs = query(&started.authorize_url);
    world.fake.reply("/oauth/token", 200, TOKENS);
    let outcome = flow
        .callback(CallbackRequest {
            state: Some(secret(&pairs["state"])),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    assert_eq!(outcome.return_to, "/connexions");
    let connection = outcome.result.expect("connexion active");
    assert_eq!(connection.state, ConnectionState::Active);
    connection.id.to_sql()
}

#[tokio::test]
async fn the_full_flow_uses_pkce_and_stores_the_tokens_as_a_managed_token() {
    let world = world().await;
    let user = marie(&world).await;
    let flow = world.flow();
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                return_to: Some("/connexions".into()),
                ..Default::default()
            },
        )
        .await
        .expect("début du parcours");
    assert!(!format!("{started:?}").contains(started.browser_token.expose_secret()));
    let pairs = query(&started.authorize_url);
    assert!(started.authorize_url.starts_with(&world.fake.base));
    assert_eq!(pairs["response_type"], "code");
    assert_eq!(pairs["client_id"], "lyxal-echo");
    assert_eq!(
        pairs["redirect_uri"],
        format!("{PUBLIC}/api/v1/connect/oauth/callback")
    );
    assert_eq!(pairs["scope"], "echo:read");
    assert_eq!(pairs["code_challenge_method"], "S256");
    assert_eq!(pairs["state"].len(), 43);

    // Sans le témoin du navigateur : refusé, et le parcours est consommé
    let stolen = flow
        .callback(CallbackRequest {
            state: Some(secret(&pairs["state"])),
            code: Some(secret("code-vole")),
            browser_token: Some(secret("autre-navigateur")),
            ..Default::default()
        })
        .await;
    assert_eq!(
        stolen.result.err().as_deref(),
        Some("CONNECT_OAUTH_STATE_INVALID")
    );
    assert!(world.fake.seen("/oauth/token").is_empty(), "aucun échange");

    // Parcours complet
    let connection = authorize(&world, &user).await;
    let exchange = world.fake.seen("/oauth/token");
    assert_eq!(exchange.len(), 1);
    assert_eq!(exchange[0].form["grant_type"], "authorization_code");
    assert_eq!(exchange[0].form["code"], "code-1");
    assert_eq!(exchange[0].form["code_verifier"].len(), 43);
    // Champ fixe du connecteur (token_params), à l'échange du code seulement
    assert_eq!(exchange[0].form["expiring"], "1");
    assert!(exchange[0]
        .authorization
        .as_deref()
        .is_some_and(|value| value.starts_with("Basic ")));
    let view = world
        .bench
        .store
        .connection_get(ConnectionRefParams {
            connection: connection.clone(),
            language: None,
        })
        .await
        .expect("connexion");
    assert_eq!(view.account_id.as_deref(), Some("compte-1"));
    assert_eq!(view.account_label.as_deref(), Some("Compte Écho"));
    assert_eq!(view.scopes, vec!["echo:read".to_string()]);
    assert!(view.token_expires_at.is_some());
    let fiche = world
        .vault
        .secret_get(SecretGetParams::by_path(
            Some(TENANT.into()),
            view.secret_path.clone(),
        ))
        .await
        .expect("fiche des jetons");
    assert_eq!(fiche.kind, "managed_token");
    let stored = world
        .secrets
        .read_managed_token(Some(TENANT.into()), view.secret_path.clone())
        .await
        .expect("jetons");
    let stored: serde_json::Value =
        serde_json::from_slice(stored.value.expose_secret()).expect("JSON");
    assert_eq!(stored["access_token"], "acces-1");
    assert_eq!(stored["refresh_token"], "renouv-1");

    // Jeton d'accès servi par la source, depuis le secret puis le cache
    let tokens = world.tokens("n1");
    let access = tokens.access_token(&connection).await.expect("jeton");
    assert_eq!(access.token.expose_secret(), "acces-1");
    assert!(!format!("{access:?}").contains("acces-1"));
}

#[tokio::test]
async fn a_flow_opened_before_its_application_is_closed_concludes_no_connection() {
    let world = world().await;
    let user = marie(&world).await;
    let flow = world.flow();
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                return_to: Some("/connexions".into()),
                ..Default::default()
            },
        )
        .await
        .expect("début du parcours");
    // Suppression de l'application commencée pendant que l'utilisateur est chez le fournisseur :
    // secret client détruit en session système, application fermée dans la même écriture
    let app = world
        .bench
        .store
        .app_list(AppListParams::default())
        .await
        .expect("applications")
        .items[0]
        .id
        .to_sql();
    let destroyed = world
        .bench
        .store
        .app_secret_destroy(AppRefParams {
            app: app.clone(),
            language: None,
        })
        .await
        .expect("secret client détruit");
    assert!(destroyed.destroyed);
    world.fake.reply("/oauth/token", 200, TOKENS);
    let outcome = flow
        .callback(CallbackRequest {
            state: Some(secret(&query(&started.authorize_url)["state"])),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    assert_eq!(
        outcome.result.err().as_deref(),
        Some("CONNECT_APP_DISABLED")
    );
    assert!(world.fake.seen("/oauth/token").is_empty(), "aucun échange");
    let connections: i64 = crate::support::value(
        &world.bench.client,
        "RETURN count(SELECT id FROM connect_connection);",
    )
    .await;
    assert_eq!(connections, 0);
    // Aucun parcours ne s'ouvre plus sur l'application fermée
    let refused = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                ..Default::default()
            },
        )
        .await
        .expect_err("application fermée");
    assert_eq!(refused.code(), "CONNECT_APP_DISABLED");
}

#[tokio::test]
async fn a_replayed_state_a_denial_and_another_account_are_refused() {
    let world = world().await;
    let user = marie(&world).await;
    let flow = world.flow();
    let connection = authorize(&world, &user).await;

    // Refus de l'utilisateur chez le fournisseur
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                ..Default::default()
            },
        )
        .await
        .expect("début");
    let state = query(&started.authorize_url)["state"].clone();
    let denied = flow
        .callback(CallbackRequest {
            state: Some(secret(&state)),
            error: Some("access_denied".into()),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    assert_eq!(denied.result.err().as_deref(), Some("CONNECT_OAUTH_DENIED"));
    // Rejoué : usage unique
    let replayed = flow
        .callback(CallbackRequest {
            state: Some(secret(&state)),
            code: Some(secret("code-2")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    assert_eq!(
        replayed.result.err().as_deref(),
        Some("CONNECT_OAUTH_STATE_INVALID")
    );

    // Réautorisation revenue avec un autre compte : refusée avant d'écrire sur le secret
    let again = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                connection: Some(connection.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("réautorisation");
    world.fake.reply(
        "/oauth/token",
        200,
        r#"{"access_token":"acces-tiers","expires_in":3600,"account":{"id":"compte-tiers"}}"#,
    );
    let mismatch = flow
        .callback(CallbackRequest {
            state: Some(secret(&query(&again.authorize_url)["state"])),
            code: Some(secret("code-3")),
            browser_token: Some(secret(again.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    assert_eq!(
        mismatch.result.err().as_deref(),
        Some("CONNECT_OAUTH_ACCOUNT_MISMATCH")
    );
    let access = world
        .tokens("n1")
        .access_token(&connection)
        .await
        .expect("jeton");
    assert_eq!(access.token.expose_secret(), "acces-1", "secret inchangé");
}

#[tokio::test]
async fn two_simultaneous_refreshes_call_the_provider_once() {
    let world = world().await;
    let user = marie(&world).await;
    let connection = authorize(&world, &user).await;
    world.fake.reply(
        "/oauth/token",
        200,
        r#"{"access_token":"acces-2","refresh_token":"renouv-2","expires_in":3600}"#,
    );
    let (a, b) = (world.tokens("n1"), world.tokens("n2"));
    let (first, second) = tokio::join!(a.refresh(&connection), b.refresh(&connection));
    first.expect("premier");
    second.expect("second");
    let refreshes: Vec<Seen> = world
        .fake
        .seen("/oauth/token")
        .into_iter()
        .filter(|seen| seen.form.get("grant_type").map(String::as_str) == Some("refresh_token"))
        .collect();
    assert_eq!(
        refreshes.len(),
        1,
        "un seul renouvellement chez le fournisseur"
    );
    assert_eq!(refreshes[0].form["refresh_token"], "renouv-1");
    let access = a.access_token(&connection).await.expect("jeton");
    assert_eq!(access.token.expose_secret(), "acces-2");

    // Jeton refusé (invalid_grant) : connexion à réautoriser
    world.fake.reply(
        "/oauth/token",
        400,
        r#"{"error":"invalid_grant","error_description":"x"}"#,
    );
    let refused = a.refresh(&connection).await.expect_err("refus");
    assert_eq!(refused.code(), "CONNECT_REAUTH_REQUIRED");
    let view = world
        .bench
        .store
        .connection_get(ConnectionRefParams {
            connection: connection.clone(),
            language: None,
        })
        .await
        .expect("connexion");
    assert_eq!(view.state, ConnectionState::ReauthRequired);
}

#[tokio::test]
async fn an_expiring_token_is_refreshed_before_use() {
    let world = world().await;
    let user = marie(&world).await;
    world.fake.reply(
        "/oauth/token",
        200,
        r#"{"access_token":"acces-court","refresh_token":"renouv-1","expires_in":60,"account":{"id":"compte-1"}}"#,
    );
    let flow = world.flow();
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                ..Default::default()
            },
        )
        .await
        .expect("début");
    let outcome = flow
        .callback(CallbackRequest {
            state: Some(secret(&query(&started.authorize_url)["state"])),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    let connection = outcome.result.expect("connexion").id.to_sql();
    world.fake.reply(
        "/oauth/token",
        200,
        r#"{"access_token":"acces-neuf","expires_in":3600}"#,
    );
    let access = world
        .tokens("n1")
        .access_token(&connection)
        .await
        .expect("jeton renouvelé");
    assert_eq!(access.token.expose_secret(), "acces-neuf");
}

#[tokio::test]
async fn key_connections_store_their_secret_and_deletion_destroys_it() {
    let world = world().await;
    let user = marie(&world).await;
    let connections = world.connections();

    // Moyen sans rapport avec les identifiants : refusé avant toute écriture
    let mismatch = connections
        .create_with_credentials(
            &user,
            ConnectionCreateParams {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                auth_mode: "bearer".into(),
                label: "Écho".into(),
                ..Default::default()
            },
            StaticCredentials::ApiKey(secret("cle")),
        )
        .await
        .expect_err("refus");
    assert_eq!(mismatch.code(), "CONNECT_INVALID_PARAMETERS");

    let created = connections
        .create_with_credentials(
            &user,
            ConnectionCreateParams {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                auth_mode: "bearer".into(),
                label: "Écho par jeton".into(),
                ..Default::default()
            },
            StaticCredentials::Bearer(secret("jeton-fixe")),
        )
        .await
        .expect("connexion par jeton");
    assert_eq!(created.state, ConnectionState::Pending);
    let fiche = world
        .vault
        .secret_get(SecretGetParams::by_path(
            Some(TENANT.into()),
            created.secret_path.clone(),
        ))
        .await
        .expect("fiche");
    assert_eq!(fiche.kind, "token");
    assert_eq!(fiche.consumers, vec!["lyxal_connect".to_string()]);

    // Suppression : secret ordinaire détruit aussitôt (décision du CTO), aucune
    // révocation chez le fournisseur
    connections
        .delete(&user, &created.id.to_sql())
        .await
        .expect("suppression");
    let purged = world
        .vault
        .secret_get(SecretGetParams::by_id(fiche.id.to_sql()))
        .await
        .expect_err("fiche purgée");
    assert!(purged.is_business_code("SECRETS_SECRET_NOT_FOUND"));

    // Connexion OAuth : révocation chez le fournisseur, puis jetons purgés
    let oauth = authorize(&world, &user).await;
    let revoked = connections.revoke(&user, &oauth).await.expect("révocation");
    assert_eq!(revoked.state, ConnectionState::Revoked);
    let revocations = world.fake.seen("/oauth/revoke");
    assert_eq!(revocations.len(), 1);
    assert_eq!(revocations[0].form["token"], "renouv-1");
    assert_eq!(revocations[0].form["token_type_hint"], "refresh_token");
    connections
        .delete(&user, &oauth)
        .await
        .expect("suppression");
    assert_eq!(world.fake.seen("/oauth/revoke").len(), 1, "déjà révoquée");
    let gone = world
        .vault
        .secret_get(SecretGetParams::by_path(
            Some(TENANT.into()),
            revoked.secret_path.clone(),
        ))
        .await;
    assert!(gone.is_err(), "jetons purgés");
    run(
        &world.bench.client,
        "IF array::len(SELECT * FROM connect_audit WHERE event.action = 'connection.remote_revoke' AND event.details.outcome = 'revoked') != 1 { THROW 'journal'; };",
    )
    .await;
}

#[tokio::test]
async fn the_probe_follows_strict_mode_and_abandoned_connections() {
    use lyxal_connect::ConnectHealthCheck;
    use lyxal_runtime::health::{HealthStatus, ModuleHealthCheck};
    use lyxal_runtime::{ModuleContext, ModuleId};

    let world = world().await;
    let probe = ConnectHealthCheck::new(world.bench.store.clone(), world.bench.client.clone());
    let ctx = ModuleContext::new(ModuleId::new("lyxal_connect"));
    // Banc hors mode strict : dégradé, tables du module toutes présentes (INFO FOR TABLE)
    let result = probe.check(&ctx).await.expect("sonde");
    assert_eq!(result.status, HealthStatus::Degraded);
    assert!(result
        .message
        .as_deref()
        .is_some_and(|m| m.contains("hors mode strict (0 table(s) de lyxal_connect absente(s))")));
    let missing = lyxal_connect::health::missing_tables(&world.bench.client)
        .await
        .expect("tables");
    assert!(missing.is_empty(), "{missing:?}");
    lyxal_runtime::schema::enable_strict_mode(&world.bench.client)
        .await
        .expect("mode strict");
    let result = probe.check(&ctx).await.expect("sonde");
    assert_eq!(result.status, HealthStatus::Healthy, "{:?}", result.message);
    // Connexion abandonnée : dégradé
    let user = marie(&world).await;
    let connection = authorize(&world, &user).await;
    run(
        &world.bench.client,
        &format!("UPDATE {connection} SET refresh_exhausted = true, state = 'error';"),
    )
    .await;
    let result = probe.check(&ctx).await.expect("sonde");
    assert_eq!(result.status, HealthStatus::Degraded);
    assert!(result
        .message
        .as_deref()
        .is_some_and(|m| m.contains("abandonnée")));
}

const RENEWED: &str = r#"{"access_token":"acces-2","refresh_token":"renouv-2","expires_in":3600}"#;

#[tokio::test]
async fn a_long_exchange_keeps_its_reservation() {
    let world = world().await;
    let user = marie(&world).await;
    let connection = authorize(&world, &user).await;
    // Fournisseur lent (reprises sur 429 et Retry-After) : 2,5 s pour une réservation de 1 s
    world
        .fake
        .reply_after("/oauth/token", 200, RENEWED, Duration::from_millis(2500));
    let a = world.tokens_with("n1", Duration::from_secs(1), Duration::from_millis(200));
    let b = world.tokens_with("n2", Duration::from_secs(1), Duration::from_millis(200));
    let other = async {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        b.refresh_once(&connection).await
    };
    let (first, second) = tokio::join!(a.refresh(&connection), other);
    assert_eq!(
        first.expect("renouvelé"),
        lyxal_connect::RefreshOutcome::Refreshed
    );
    assert_eq!(
        second.expect_err("réservation toujours tenue").code(),
        "CONNECT_REFRESH_IN_PROGRESS"
    );
    assert_eq!(world.refreshes().len(), 1, "un seul échange");
    let (stored, number) = world.stored(&connection).await;
    assert_eq!(stored["access_token"], "acces-2");
    assert_eq!(stored["refresh_token"], "renouv-2");
    assert_eq!(number, 2);
    let view = world.view(&connection).await;
    assert!(view.refresh.last_success.is_some());
    assert_eq!(view.refresh.attempts, 0);
}

#[tokio::test]
async fn a_stale_reservation_writes_nothing() {
    let world = world().await;
    let user = marie(&world).await;
    let connection = authorize(&world, &user).await;
    // Réservation de 1 s jamais prolongée à temps : échue quand le fournisseur répond
    world
        .fake
        .reply_after("/oauth/token", 200, RENEWED, Duration::from_millis(2000));
    let late = world.tokens_with("n1", Duration::from_secs(1), Duration::from_secs(60));
    let before = world.view(&connection).await.refresh;
    let refused = late
        .refresh(&connection)
        .await
        .expect_err("écriture refusée");
    assert_eq!(refused.code(), "CONNECT_REFRESH_FENCED");
    assert_eq!(world.refreshes().len(), 1);
    let (stored, number) = world.stored(&connection).await;
    assert_eq!(stored["access_token"], "acces-1", "secret inchangé");
    assert_eq!(stored["refresh_token"], "renouv-1");
    assert_eq!(number, 1);
    // Rien n'est enregistré au nom d'une réservation perdue
    let view = world.view(&connection).await;
    assert_eq!(view.refresh.last_success, before.last_success);
    assert_eq!(view.refresh.last_failure, before.last_failure);
    assert_eq!(view.refresh.attempts, 0);
    assert_eq!(view.state, ConnectionState::Active);
}

#[tokio::test]
async fn an_unusable_connection_never_serves_its_token() {
    let world = world().await;
    let user = marie(&world).await;
    let connections = world.connections();
    let tokens = world.tokens("n1");

    // Jeton gardé en cache, puis connexion révoquée : refus, cache vidé
    let revoked = authorize(&world, &user).await;
    let access = tokens.access_token(&revoked).await.expect("jeton");
    assert_eq!(access.token.expose_secret(), "acces-1");
    connections
        .revoke(&user, &revoked)
        .await
        .expect("révocation");
    assert_eq!(
        tokens
            .access_token(&revoked)
            .await
            .expect_err("révoquée")
            .code(),
        "CONNECT_CONNECTION_STATE_INVALID"
    );

    // Connexion supprimée : refus avant le coffre-fort
    connections
        .delete(&user, &revoked)
        .await
        .expect("suppression");
    assert_eq!(
        tokens
            .access_token(&revoked)
            .await
            .expect_err("supprimée")
            .code(),
        "CONNECT_CONNECTION_STATE_INVALID"
    );

    // Connexion à réautoriser
    let other = authorize(&world, &user).await;
    tokens.access_token(&other).await.expect("jeton");
    run(
        &world.bench.client,
        &format!("UPDATE {other} SET state = 'reauth_required';"),
    )
    .await;
    assert_eq!(
        tokens
            .access_token(&other)
            .await
            .expect_err("réautoriser")
            .code(),
        "CONNECT_REAUTH_REQUIRED"
    );
    // En erreur de renouvellement : le jeton reste servi jusqu'à son échéance
    run(
        &world.bench.client,
        &format!("UPDATE {other} SET state = 'error';"),
    )
    .await;
    assert_eq!(
        tokens
            .access_token(&other)
            .await
            .expect("jeton")
            .token
            .expose_secret(),
        "acces-1"
    );
}

#[tokio::test]
async fn a_refresh_finished_elsewhere_is_seen_at_once() {
    let world = world().await;
    let user = marie(&world).await;
    let connection = authorize(&world, &user).await;
    let a = world.tokens("n1");
    let hold = format!(
        "UPDATE {connection} SET claim_node = 'autre', claim_until = time::now() + 30s, claim_generation += 1;"
    );
    let finish = format!(
        "UPDATE {connection} SET last_refresh_success = time::now(), claim_node = NONE, claim_until = NONE;"
    );

    // L'autre nœud termine pendant l'attente
    run(&world.bench.client, &hold).await;
    let started = std::time::Instant::now();
    let finished = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        run(&world.bench.client, &finish).await;
    };
    let (outcome, ()) = tokio::join!(a.refresh(&connection), finished);
    assert_eq!(
        outcome.expect("renouvelé ailleurs"),
        lyxal_connect::RefreshOutcome::RefreshedElsewhere
    );
    assert!(started.elapsed() < Duration::from_secs(2));

    // L'autre nœud termine au même instant que la tentative de réservation : jamais d'attente
    // jusqu'au délai (l'issue est comparée à l'état lu avant la tentative)
    for _ in 0..10 {
        world.fake.reply("/oauth/token", 200, RENEWED);
    }
    for _ in 0..10 {
        run(&world.bench.client, &hold).await;
        let started = std::time::Instant::now();
        let (outcome, ()) = tokio::join!(a.refresh(&connection), run(&world.bench.client, &finish));
        outcome.expect("renouvelé ici ou ailleurs");
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "attente inutile jusqu'au délai"
        );
    }
}

#[tokio::test]
async fn a_failed_secret_destruction_is_replayed_and_resumed_by_the_purge() {
    use lyxal_connect::models::PurgeParams;

    let world = world().await;
    let user = marie(&world).await;
    let connections = world.connections();
    let block = |path: &str, consumer: &str| {
        format!("UPDATE secrets_secret SET consumers = ['{consumer}'] WHERE path = '{path}';")
    };

    // Coffre-fort qui refuse (consommateur changé) : connexion supprimée, secret en place
    let connection = authorize(&world, &user).await;
    let path = world.view(&connection).await.secret_path;
    run(&world.bench.client, &block(&path, "autre")).await;
    let refused = connections
        .delete(&user, &connection)
        .await
        .expect_err("destruction refusée");
    assert_eq!(refused.code(), "CONNECT_SECRET_UNAVAILABLE");
    let view = world.view(&connection).await;
    assert_eq!(view.state, ConnectionState::Deleted);
    assert!(view.secret_destroyed_at.is_none());
    // Suppression rejouée : toujours refusée, puis menée à terme une fois le coffre-fort réparé
    assert_eq!(
        connections
            .delete(&user, &connection)
            .await
            .expect_err("toujours refusée")
            .code(),
        "CONNECT_SECRET_UNAVAILABLE"
    );
    run(&world.bench.client, &block(&path, "lyxal_connect")).await;
    let deleted = connections
        .delete(&user, &connection)
        .await
        .expect("suppression rejouée");
    assert!(deleted.secret_destroyed_at.is_some());
    assert_eq!(
        world.fake.seen("/oauth/revoke").len(),
        1,
        "révoquée chez le fournisseur dès que le secret est lisible"
    );
    let gone = world
        .vault
        .secret_get(SecretGetParams::by_path(Some(TENANT.into()), path))
        .await;
    assert!(gone.is_err(), "jetons purgés");
    assert_eq!(
        connections
            .delete(&user, &connection)
            .await
            .expect_err("close")
            .code(),
        "CONNECT_CONNECTION_STATE_INVALID"
    );

    // Reprise par la tâche connect.purge
    let second = authorize(&world, &user).await;
    let path = world.view(&second).await.secret_path;
    run(&world.bench.client, &block(&path, "autre")).await;
    connections
        .delete(&user, &second)
        .await
        .expect_err("destruction refusée");
    run(&world.bench.client, &block(&path, "lyxal_connect")).await;
    let fresh = world
        .bench
        .store
        .purge_due(PurgeParams::default())
        .await
        .expect("purge");
    assert_eq!(
        fresh.secrets_destroyed, 0,
        "suppression récente laissée à l'hôte"
    );
    run(
        &world.bench.client,
        &format!("UPDATE {second} SET deleted_at = time::now() - 1h;"),
    )
    .await;
    let purged = world
        .bench
        .store
        .purge_due(PurgeParams::default())
        .await
        .expect("purge");
    assert_eq!((purged.secrets_destroyed, purged.secrets_failed), (1, 0));
    assert!(world.view(&second).await.secret_destroyed_at.is_some());
    let gone = world
        .vault
        .secret_get(SecretGetParams::by_path(Some(TENANT.into()), path))
        .await;
    assert!(gone.is_err(), "jetons purgés par la tâche");
}

#[tokio::test]
async fn a_token_replaced_during_its_renewal_is_not_a_failure() {
    let world = world().await;
    let user = marie(&world).await;
    let connection = authorize(&world, &user).await;
    // Pendant l'échange chez le fournisseur (version du jeton déjà lue : la requête est partie),
    // une nouvelle autorisation écrit une valeur plus récente (SECRETS_VERSION_CONFLICT à
    // l'écriture gardée) ; le fournisseur ne répond qu'ensuite
    let gate = Arc::new(Notify::new());
    world
        .fake
        .reply_when("/oauth/token", 200, RENEWED, gate.clone());
    let tokens = world.tokens("n1");
    let before = world.view(&connection).await;
    let exchanges = world.fake.seen("/oauth/token").len();
    let refresh = tokens.refresh(&connection);
    let replace = async {
        world.fake.received("/oauth/token", exchanges + 1).await;
        world
            .secrets
            .write_managed_token(
                Some(TENANT.into()),
                before.secret_path.clone(),
                SecretBytes::new(
                    br#"{"access_token":"acces-reautorise","refresh_token":"renouv-reautorise","expires_in":3600}"#
                        .to_vec(),
                )
                .expect("valeur"),
            )
            .await
            .expect("valeur plus récente");
        gate.notify_one();
    };
    let (refreshed, ()) = tokio::join!(refresh, replace);
    refreshed.expect("ni succès ni échec : pas d'erreur");
    // La valeur plus récente reste en place ; rien n'est compté ; la réservation est libérée
    let (stored, number) = world.stored(&connection).await;
    assert_eq!(stored["access_token"], "acces-reautorise");
    assert_eq!(number, 2);
    let view = world.view(&connection).await;
    assert_eq!(view.refresh.attempts, 0);
    assert_eq!(view.refresh.last_failure, before.refresh.last_failure);
    assert!(view.last_error_code.is_none());
    assert_eq!(view.state, ConnectionState::Active);
    // Réservation libérée : un autre nœud renouvelle aussitôt
    world.fake.reply("/oauth/token", 200, RENEWED);
    world
        .tokens("n2")
        .refresh_once(&connection)
        .await
        .expect("réservation libre");
}

#[tokio::test]
async fn scopes_returned_with_commas_are_read_one_by_one() {
    let world = world().await;
    let user = marie(&world).await;
    let flow = world.flow();
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                scopes: vec!["echo:read".into(), "echo:admin".into()],
                ..Default::default()
            },
        )
        .await
        .expect("début du parcours");
    // Portées demandées avec des espaces, rendues avec des virgules (GitHub) ; une portée non
    // rendue n'est jamais ajoutée
    world.fake.reply(
        "/oauth/token",
        200,
        r#"{"access_token":"acces-1","refresh_token":"renouv-1","expires_in":3600,"scope":"echo:read,echo:lire","account":{"id":"compte-1"}}"#,
    );
    let outcome = flow
        .callback(CallbackRequest {
            state: Some(secret(&query(&started.authorize_url)["state"])),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    let connection = outcome.result.expect("connexion").id.to_sql();
    assert_eq!(
        world.view(&connection).await.scopes,
        vec!["echo:read".to_string(), "echo:lire".to_string()]
    );
}

#[tokio::test]
async fn a_refresh_refused_in_a_200_asks_for_a_new_authorization() {
    // Slack et Zoho rendent leur refus dans un 200, GitHub aussi : jamais un jeton
    let world = world().await;
    let user = marie(&world).await;
    for body in [
        r#"{"error":"invalid_grant"}"#,
        r#"{"ok":false,"error":"invalid_refresh_token"}"#,
        r#"{"error":"bad_refresh_token","error_description":"expired"}"#,
    ] {
        let connection = authorize(&world, &user).await;
        let renewals = world.refreshes().len();
        world.fake.reply("/oauth/token", 200, body);
        let refused = world
            .tokens("n1")
            .refresh(&connection)
            .await
            .expect_err("refus rendu en 200");
        assert_eq!(refused.code(), "CONNECT_REAUTH_REQUIRED", "{body}");
        assert_eq!(world.refreshes().len(), renewals + 1, "{body}");
        assert!(!world
            .refreshes()
            .last()
            .expect("renouvellement")
            .form
            .contains_key("expiring"));
        assert_eq!(
            world.view(&connection).await.state,
            ConnectionState::ReauthRequired,
            "{body}"
        );
    }
}
