//! Autorisation et jetons (PR 2) contre un faux serveur d'autorisation sur la boucle locale :
//! parcours OAuth complet (PKCE S256, témoin du navigateur, `state` rejoué, autre compte à la
//! réautorisation), jetons rangés en `managed_token`, renouvellement réservé (deux demandes
//! simultanées : un seul appel au fournisseur), `invalid_grant`, connexion par clé, révocation
//! et suppression (secret détruit).

use lyxal_connect::models::{
    AppCreateParams, ConnectionCreateParams, ConnectionRefParams, ConnectionState,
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
type Replies = HashMap<String, VecDeque<(u16, String)>>;

/// Faux serveur d'autorisation : réponses servies dans l'ordre par chemin, puis `200 {}`.
#[derive(Clone)]
struct Fake {
    base: String,
    replies: Arc<Mutex<Replies>>,
    seen: Arc<Mutex<Vec<Seen>>>,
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
            while let Ok((stream, _)) = listener.accept().await {
                let server = server.clone();
                tokio::spawn(async move { server.serve(stream).await });
            }
        });
        fake
    }

    fn reply(&self, path: &str, status: u16, body: &str) {
        self.replies
            .lock()
            .expect("verrou")
            .entry(path.to_string())
            .or_default()
            .push_back((status, body.to_string()));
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
        let (status, body) = self
            .replies
            .lock()
            .expect("verrou")
            .get_mut(&path)
            .and_then(VecDeque::pop_front)
            .unwrap_or((200, "{}".to_string()));
        // Un peu de délai : deux renouvellements simultanés se recouvrent
        tokio::time::sleep(Duration::from_millis(50)).await;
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
            },
        )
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
        .install_release("test_echo", TEST_ECHO.source)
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

    // Suppression : secret ordinaire en suppression douce, aucune révocation chez le fournisseur
    connections
        .delete(&user, &created.id.to_sql())
        .await
        .expect("suppression");
    let fiche = world
        .vault
        .secret_get(SecretGetParams::by_id(fiche.id.to_sql()))
        .await
        .expect("fiche");
    assert_eq!(fiche.state, lyxal_secrets::models::SecretState::Deleted);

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
    use lyxal_connect::{declared_tables, ConnectHealthCheck};
    use lyxal_runtime::health::{HealthStatus, ModuleHealthCheck};
    use lyxal_runtime::{ModuleContext, ModuleId};

    let world = world().await;
    let declared = Arc::new(declared_tables([
        "DEFINE TABLE OVERWRITE connect_app SCHEMAFULL;",
    ]));
    let probe = ConnectHealthCheck::new(
        world.bench.store.clone(),
        world.bench.client.clone(),
        Some(declared),
    );
    let ctx = ModuleContext::new(ModuleId::new("lyxal_connect"));
    // Banc hors mode strict : dégradé, avec les tables non déclarées comptées
    let result = probe.check(&ctx).await.expect("sonde");
    assert_eq!(result.status, HealthStatus::Degraded);
    assert!(result
        .message
        .as_deref()
        .is_some_and(|m| m.contains("hors mode strict")));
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
