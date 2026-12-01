//! Base embarquée (`mem://`, session système) avec le socle (`lyxal_core`, `lyxal_error`), le
//! schéma du runtime, `lyxal_event`, `lyxal_auth`, `lyxal_i18n`, `lyxal_secrets`,
//! `lyxal_scheduler` et `lyxal_connect` installés depuis leurs manifestes, comme le fait l'hôte.

use lyxal_connect::ConnectStore;
use lyxal_runtime::manifest::{ManifestParser, ModuleManifest};
use lyxal_runtime::resource::ResourceProvider;
use std::path::PathBuf;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

/// Banc : client de la base installée (session système) et store sur ce client.
pub struct Bench {
    pub client: Surreal<Any>,
    pub store: ConnectStore,
}

pub async fn bench() -> Bench {
    let client = surrealdb::engine::any::connect("mem://")
        .await
        .expect("connexion");
    client
        .use_ns("connect")
        .use_db("test")
        .await
        .expect("ns/db");
    install(&client).await;
    Bench {
        store: ConnectStore::new(client.clone()),
        client,
    }
}

/// Banc sur un serveur SurrealDB (`ws://…`, session racine : `LYXAL_SURREAL_USER` et
/// `LYXAL_SURREAL_PASS`, `root` par défaut), base `connect/test` recréée (mesure des allers-retours).
pub async fn bench_at(endpoint: &str) -> Bench {
    let username = std::env::var("LYXAL_SURREAL_USER").unwrap_or_else(|_| "root".into());
    let password = std::env::var("LYXAL_SURREAL_PASS").unwrap_or_else(|_| "root".into());
    let client = surrealdb::engine::any::connect(endpoint)
        .await
        .expect("connexion");
    client
        .signin(surrealdb::opt::auth::Root { username, password })
        .await
        .expect("authentification racine");
    client.use_ns("connect").await.expect("ns");
    run(
        &client,
        "REMOVE DATABASE IF EXISTS test; DEFINE DATABASE test;",
    )
    .await;
    client.use_db("test").await.expect("db");
    install(&client).await;
    Bench {
        store: ConnectStore::new(client.clone()),
        client,
    }
}

async fn install(client: &Surreal<Any>) {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("dossier crates")
        .to_path_buf();
    let load = |name: &str| {
        let dir = crates.join(name);
        (
            ManifestParser::parse_file(dir.join("manifest.toml")).expect("manifeste"),
            DirResourceProvider(dir),
        )
    };
    let foundation = [load("lyxal_core"), load("lyxal_error")];
    let batch: Vec<(&ModuleManifest, &dyn ResourceProvider)> = foundation
        .iter()
        .map(|(m, p)| (m, p as &dyn ResourceProvider))
        .collect();
    lyxal_runtime::schema::install_batch(client, &batch)
        .await
        .expect("socle");
    lyxal_runtime::schema::install_runtime_schema(client)
        .await
        .expect("schéma du runtime");
    for name in [
        "lyxal_event",
        "lyxal_auth",
        "lyxal_i18n",
        "lyxal_secrets",
        "lyxal_scheduler",
        "lyxal_connect",
    ] {
        client
            .query("fn::runtime_module_upsert({ module_id: $id, name: $id }); fn::runtime_release_register({ module_id: $id, version: '0.1.0', manifest_version: 1, status: 'Installing' });")
            .bind(("id", name.to_string()))
            .await
            .and_then(|r| r.check())
            .unwrap_or_else(|e| panic!("release de {name} : {e}"));
        let (manifest, provider) = load(name);
        lyxal_runtime::schema::install_resources(client, &manifest, &provider)
            .await
            .unwrap_or_else(|e| panic!("{name} : {e}"));
    }
}

/// Empreinte du paquet d'essai `test_echo` embarqué.
pub fn echo_fingerprint() -> String {
    lyxal_connect::ConnectorPackage::from_bundle(lyxal_connect::TEST_ECHO.bundle, Some("test_echo"))
        .expect("paquet test_echo")
        .fingerprint
}

/// Exécute une requête de préparation (session système) et vérifie qu'elle a réussi.
pub async fn run(client: &Surreal<Any>, query: &str) {
    client
        .query(query)
        .await
        .expect("requête")
        .check()
        .expect("requête de préparation");
}

/// Valeur rendue par une requête d'une instruction (session système).
pub async fn value<T: lyxal_surreal::SurrealValue>(client: &Surreal<Any>, query: &str) -> T {
    let mut response = client.query(query.to_string()).await.expect("requête");
    let found: Option<T> = response.take(0).expect("résultat");
    found.expect("valeur")
}

/// Valeurs rendues par une requête d'une instruction qui rend une liste (session système).
pub async fn values<T: lyxal_surreal::SurrealValue>(client: &Surreal<Any>, query: &str) -> Vec<T> {
    let mut response = client.query(query.to_string()).await.expect("requête");
    response.take(0).expect("résultats")
}

/// Session d'une personne (jeton de l'accès d'essai) : identité de l'organisation alpha.
pub async fn person(client: &Surreal<Any>, name: &str, permissions: &[&str]) -> Surreal<Any> {
    run(
        client,
        &format!(
            "IF !record::exists(auth_organization:alpha) {{ CREATE auth_organization:alpha CONTENT {{ slug: 'alpha', name: 'Alpha' }}; }};
             CREATE auth_identity:{name} CONTENT {{ schema: auth_identity_schema:default_v1, traits: {{ email: '{name}@lyxal.test' }} }};
             RELATE auth_identity:{name}->auth_member_of->auth_organization:alpha;
             CREATE auth_session:{name} CONTENT {{ identity: auth_identity:{name}, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d }};
             DEFINE ACCESS OVERWRITE lyxal_test ON DATABASE TYPE RECORD WITH JWT ALGORITHM HS256 KEY '{TEST_KEY}';"
        ),
    )
    .await;
    let user = client.clone();
    user.authenticate(test_token(&format!("auth_session:{name}"), permissions))
        .await
        .expect("jeton de test accepté");
    user
}

/// Clé de l'accès d'essai des personnes (32 caractères).
const TEST_KEY: &str = "cle-d-essai-des-personnes-000032";

fn test_token(session: &str, permissions: &[&str]) -> String {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine;
    use lyxal_crypto::{sign_hmac_sha256, HmacKey, SecretBytes};
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("horloge")
        .as_secs();
    let payload = serde_json::json!({
        "ns": "connect", "db": "test", "ac": "lyxal_test",
        "iat": now, "nbf": now, "exp": now + 900,
        "id": session, "pv": 1, "permissions": permissions,
    });
    let signing_input = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","typ":"JWT"}"#),
        URL_SAFE_NO_PAD.encode(payload.to_string().as_bytes())
    );
    let key = HmacKey::import(SecretBytes::new(TEST_KEY.as_bytes().to_vec()).expect("clé"))
        .expect("clé HMAC");
    let signature = sign_hmac_sha256(&key, signing_input.as_bytes()).expect("signature");
    format!("{signing_input}.{}", URL_SAFE_NO_PAD.encode(signature))
}

/// Lecteur de test : ressource lue sous le dossier source d'un module.
pub struct DirResourceProvider(PathBuf);

#[async_trait::async_trait]
impl ResourceProvider for DirResourceProvider {
    async fn read(&self, logical_path: &str) -> Result<String, lyxal_runtime::RuntimeError> {
        std::fs::read_to_string(self.0.join(logical_path)).map_err(|_| {
            lyxal_runtime::RuntimeError::ResourceNotFound {
                path: logical_path.to_string(),
            }
        })
    }
}
