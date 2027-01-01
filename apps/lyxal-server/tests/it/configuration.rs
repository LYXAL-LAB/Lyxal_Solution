use lyxal_server::config::AppConfig;
use std::fs;

#[test]
fn loads_and_validates_configuration() {
    let directory = tempfile::tempdir().expect("tempdir");
    fs::write(
        directory.path().join("default.toml"),
        r#"
[application]
name = "Lyxal Test"
environment = "test"
instance_id = "test"
version = "0.1.0"

[server]
host = "127.0.0.1"
port = 0
request_timeout_seconds = 5
graceful_shutdown_seconds = 5
max_concurrency = 32
body_limit_bytes = 1024
trusted_proxies = ["10.0.0.0/8", "192.0.2.10"]

[database]
endpoint = "ws://127.0.0.1:8000"
namespace = "test"
database = "test"
username = "root"
password = "mot-de-passe-de-test"
connect_timeout_seconds = 1

[runtime]
module_install_timeout_seconds = 5
module_start_timeout_seconds = 5
module_stop_timeout_seconds = 5

[observability]
log_filter = "info"
json_logs = false
include_target = true
include_thread_ids = false

[cors]
enabled = false
allow_credentials = false
allowed_origins = []
allowed_methods = ["GET"]
allowed_headers = []

"#,
    )
    .expect("write config");

    let config = AppConfig::load_from(directory.path()).expect("valid config");
    assert_eq!(config.application.name, "Lyxal Test");
    assert_eq!(config.server.port, 0);
    assert_eq!(
        format!("{:?}", config.server.trusted_proxies),
        "[10.0.0.0/8, 192.0.2.10/32]"
    );

    // Le mot de passe n'apparaît jamais dans l'affichage de débogage de la configuration
    let debug = format!("{config:?}");
    assert!(!debug.contains("mot-de-passe-de-test"));
    assert!(debug.contains("[REDACTED]"));
}

#[test]
fn invalid_trusted_proxy_is_refused() {
    let directory = tempfile::tempdir().expect("tempdir");
    fs::write(
        directory.path().join("default.toml"),
        r#"
[application]
name = "Lyxal Test"
environment = "test"
instance_id = "test"
version = "0.1.0"

[server]
host = "127.0.0.1"
port = 0
request_timeout_seconds = 5
graceful_shutdown_seconds = 5
max_concurrency = 32
body_limit_bytes = 1024
trusted_proxies = ["proxy.local"]

[database]
endpoint = "mem://"
namespace = "test"
database = "test"
connect_timeout_seconds = 1

[runtime]
module_install_timeout_seconds = 5
module_start_timeout_seconds = 5
module_stop_timeout_seconds = 5

[observability]
log_filter = "info"
json_logs = false
include_target = true
include_thread_ids = false

[cors]
enabled = false
allow_credentials = false
allowed_origins = []
allowed_methods = []
allowed_headers = []
"#,
    )
    .expect("write config");
    let error = AppConfig::load_from(directory.path()).expect_err("réseau invalide refusé");
    assert!(error.to_string().contains("proxy.local"), "{error}");
}

/// Configuration minimale de test, complétée par `extra` (sections TOML supplémentaires).
fn write_config(directory: &std::path::Path, extra: &str) {
    fs::write(
        directory.join("default.toml"),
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
request_timeout_seconds = 5
graceful_shutdown_seconds = 5
max_concurrency = 32
body_limit_bytes = 1024

[database]
endpoint = "mem://"
namespace = "test"
database = "test"
connect_timeout_seconds = 1

[runtime]
module_install_timeout_seconds = 5
module_start_timeout_seconds = 5
module_stop_timeout_seconds = 5

[observability]
log_filter = "info"
json_logs = false
include_target = true
include_thread_ids = false

[cors]
enabled = false
allow_credentials = false
allowed_origins = []
allowed_methods = []
allowed_headers = []
{extra}
"#
        ),
    )
    .expect("write config");
}

/// `connect.packages` (réservé aux essais) : identifiant inconnu refusé au démarrage, liste lue du
/// fichier et de l'environnement ; absent, tous les connecteurs de la release.
#[test]
fn an_unknown_connector_of_the_reduced_catalogue_is_refused() {
    let directory = tempfile::tempdir().expect("tempdir");
    write_config(
        directory.path(),
        "[connect]\npackages = [\"http\", \"inconnu\"]",
    );
    let error = AppConfig::load_from(directory.path()).expect_err("connecteur inconnu refusé");
    assert!(
        error.to_string().contains("connecteur inconnu (inconnu)"),
        "{error}"
    );
    write_config(directory.path(), "");
    let config = AppConfig::load_from(directory.path()).expect("configuration");
    assert_eq!(
        config.connect.release_packages().expect("tous").len(),
        lyxal_connect::RELEASE_CONNECTORS.len()
    );
    let config = AppConfig::load_with_environment(
        directory.path(),
        variables(&[("LYXAL__CONNECT__PACKAGES", "http,webhook")]),
    )
    .expect("configuration");
    assert_eq!(config.connect.release_packages().expect("réduit").len(), 2);
}

fn variables(pairs: &[(&str, &str)]) -> Option<config::Map<String, String>> {
    Some(
        pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
    )
}

#[test]
fn s3_storage_backends_are_read_from_the_environment() {
    let directory = tempfile::tempdir().expect("tempdir");
    write_config(directory.path(), "");
    let config = AppConfig::load_with_environment(
        directory.path(),
        variables(&[
            (
                "LYXAL__STORAGE__S3__BUNNY__ENDPOINT",
                "https://de-s3.storage.bunnycdn.com",
            ),
            ("LYXAL__STORAGE__S3__BUNNY__REGION", "de"),
            ("LYXAL__STORAGE__S3__BUNNY__BUCKET", "zone-de-test"),
            ("LYXAL__STORAGE__S3__BUNNY__ACCESS_KEY_ID", "zone-de-test"),
            (
                "LYXAL__STORAGE__S3__BUNNY__SECRET_ACCESS_KEY",
                "mot-de-passe-de-zone",
            ),
            ("LYXAL__HTTP__TRANSFER_IDLE_TIMEOUT_SECONDS", "30"),
        ]),
    )
    .expect("configuration valide");
    let bunny = config.storage.s3.get("bunny").expect("support bunny");
    assert_eq!(bunny.endpoint, "https://de-s3.storage.bunnycdn.com");
    assert_eq!(bunny.bucket, "zone-de-test");
    assert!(bunny.path_style && !bunny.allow_http);
    assert_eq!(config.http.transfer_idle_timeout_seconds, 30);
    // La clé secrète n'apparaît jamais dans l'affichage de débogage
    let debug = format!("{config:?}");
    assert!(!debug.contains("mot-de-passe-de-zone"), "{debug}");

    // Champ manquant, champ inconnu, délai hors bornes, ancien emplacement du délai (section
    // `[storage]`, commune aux hôtes) : refus
    for (pairs, expected) in [
        (
            vec![("LYXAL__STORAGE__S3__BUNNY__ENDPOINT", "https://x.test")],
            "region",
        ),
        (
            vec![
                ("LYXAL__STORAGE__S3__BUNNY__ENDPOINT", "https://x.test"),
                ("LYXAL__STORAGE__S3__BUNNY__REGION", "de"),
                ("LYXAL__STORAGE__S3__BUNNY__BUCKET", "z"),
                ("LYXAL__STORAGE__S3__BUNNY__ACCESS_KEY_ID", "z"),
                ("LYXAL__STORAGE__S3__BUNNY__SECRET_ACCESS_KEY", "s"),
                ("LYXAL__STORAGE__S3__BUNNY__INCONNU", "1"),
            ],
            "inconnu",
        ),
        (
            vec![("LYXAL__HTTP__TRANSFER_IDLE_TIMEOUT_SECONDS", "2")],
            "http.transfer_idle_timeout_seconds",
        ),
        (
            vec![("LYXAL__STORAGE__IDLE_TIMEOUT_SECONDS", "30")],
            "idle_timeout_seconds",
        ),
    ] {
        let error = AppConfig::load_with_environment(directory.path(), variables(&pairs))
            .expect_err("configuration refusée");
        assert!(error.to_string().contains(expected), "{error}");
    }
}

#[test]
fn an_s3_secret_in_a_configuration_file_is_refused() {
    let directory = tempfile::tempdir().expect("tempdir");
    write_config(
        directory.path(),
        r#"
[storage.s3.bunny]
endpoint = "https://de-s3.storage.bunnycdn.com"
region = "de"
bucket = "zone-de-test"
access_key_id = "zone-de-test"
secret_access_key = "mot-de-passe-de-zone"
"#,
    );
    let error = AppConfig::load_with_environment(directory.path(), variables(&[]))
        .expect_err("clé secrète dans un fichier refusée");
    let message = error.to_string();
    assert!(
        message.contains("LYXAL__STORAGE__S3__BUNNY__SECRET_ACCESS_KEY"),
        "{message}"
    );
    assert!(!message.contains("mot-de-passe-de-zone"), "{message}");

    // Le reste du support peut être dans le fichier ; la clé secrète vient de l'environnement
    write_config(
        directory.path(),
        r#"
[storage.s3.bunny]
endpoint = "https://de-s3.storage.bunnycdn.com"
region = "de"
bucket = "zone-de-test"
access_key_id = "zone-de-test"
"#,
    );
    let config = AppConfig::load_with_environment(
        directory.path(),
        variables(&[(
            "LYXAL__STORAGE__S3__BUNNY__SECRET_ACCESS_KEY",
            "mot-de-passe-de-zone",
        )]),
    )
    .expect("configuration valide");
    assert!(config.storage.s3.contains_key("bunny"));
}

#[test]
fn the_antivirus_is_configured_by_one_address() {
    let directory = tempfile::tempdir().expect("tempdir");
    write_config(directory.path(), "");
    let config = AppConfig::load_with_environment(
        directory.path(),
        variables(&[("LYXAL__STORAGE__ANTIVIRUS__ADDRESS", "127.0.0.1:3310")]),
    )
    .expect("configuration valide");
    let antivirus = config.storage.antivirus.expect("antivirus");
    assert_eq!(antivirus.address.as_deref(), Some("127.0.0.1:3310"));
    assert_eq!(antivirus.timeout_seconds, 30);

    for pairs in [
        // Ni adresse ni socket ; les deux ; délai hors bornes
        vec![("LYXAL__STORAGE__ANTIVIRUS__TIMEOUT_SECONDS", "10")],
        vec![
            ("LYXAL__STORAGE__ANTIVIRUS__ADDRESS", "127.0.0.1:3310"),
            ("LYXAL__STORAGE__ANTIVIRUS__SOCKET", "/run/clamav/clamd.ctl"),
        ],
        vec![
            ("LYXAL__STORAGE__ANTIVIRUS__ADDRESS", "127.0.0.1:3310"),
            ("LYXAL__STORAGE__ANTIVIRUS__TIMEOUT_SECONDS", "0"),
        ],
    ] {
        let error = AppConfig::load_with_environment(directory.path(), variables(&pairs))
            .expect_err("configuration refusée");
        assert!(error.to_string().contains("storage.antivirus"), "{error}");
    }
}

/// Serveur SurrealDB réel (`LYXAL_SURREAL_BIN`, à défaut `surreal` dans le `PATH`), arrêté à la
/// fin du test.
pub(crate) struct SurrealServer(std::process::Child);

impl Drop for SurrealServer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(crate) async fn surreal_server(allow_guests: bool) -> (SurrealServer, String) {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("port libre")
        .port();
    let mut args = vec![
        "start".to_string(),
        "--bind".into(),
        format!("127.0.0.1:{port}"),
        "--user".into(),
        "root".into(),
        "--pass".into(),
        "root-de-test".into(),
    ];
    if allow_guests {
        args.push("--allow-guests".into());
    }
    args.push("memory".into());
    let child = std::process::Command::new(
        std::env::var("LYXAL_SURREAL_BIN").unwrap_or_else(|_| "surreal".into()),
    )
    .args(&args)
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .spawn()
    .expect("lancer `surreal` (LYXAL_SURREAL_BIN ou PATH)");
    let server = SurrealServer(child);
    let address = format!("127.0.0.1:{port}");
    let started = std::time::Instant::now();
    while tokio::net::TcpStream::connect(&address).await.is_err() {
        assert!(
            started.elapsed() < std::time::Duration::from_secs(30),
            "SurrealDB injoignable"
        );
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    (server, format!("ws://{address}"))
}

pub(crate) fn remote_config(endpoint: String) -> lyxal_host::config::DatabaseConfig {
    lyxal_host::config::DatabaseConfig {
        endpoint,
        namespace: "test".into(),
        database: "test".into(),
        username: Some("root".into()),
        password: Some(
            lyxal_host::config::SecretPassword::new("root-de-test".into()).expect("secret"),
        ),
        connect_timeout_seconds: 5,
        connections: std::num::NonZeroUsize::MIN,
        person_connections: lyxal_host::config::default_person_connections(),
        person_sessions: lyxal_host::config::default_person_sessions(),
    }
}

/// Une base qui accepte les invités est refusée : un invité y serait traité comme la session
/// système par `lyxal_auth`.
#[tokio::test]
async fn database_accepting_guests_is_refused() {
    let (_open, endpoint) = surreal_server(true).await;
    let error = lyxal_host::database::connect_database(&remote_config(endpoint))
        .await
        .expect_err("invités acceptés : refus");
    assert!(error.to_string().contains("--allow-guests"), "{error}");

    let (_closed, endpoint) = surreal_server(false).await;
    lyxal_host::database::connect_database(&remote_config(endpoint))
        .await
        .expect("invités refusés : connexion acceptée");
}

#[tokio::test]
async fn remote_database_without_credentials_is_refused() {
    let config = lyxal_host::config::DatabaseConfig {
        endpoint: "ws://127.0.0.1:9".into(),
        namespace: "test".into(),
        database: "test".into(),
        username: None,
        password: None,
        connect_timeout_seconds: 1,
        connections: std::num::NonZeroUsize::MIN,
        person_connections: lyxal_host::config::default_person_connections(),
        person_sessions: lyxal_host::config::default_person_sessions(),
    };
    let error = lyxal_host::database::connect_database(&config)
        .await
        .expect_err("ws:// sans identifiants refusé");
    assert!(
        error.to_string().contains("Missing Root credentials"),
        "{error}"
    );
}

/// Clés maîtresses du coffre-fort : jamais dans un fichier, identifiant obligatoire, ancienne
/// clé seulement à côté d'une clé active ; la clé elle-même est lue dans l'environnement du
/// processus par `EnvironmentKeyProvider`.
#[test]
fn the_vault_master_key_comes_from_the_environment_only() {
    use lyxal_server::modules::secrets::master_keys;

    let directory = tempfile::tempdir().expect("tempdir");
    for key in ["master_key", "previous_master_key"] {
        write_config(
            directory.path(),
            &format!("\n[secrets]\nmaster_key_id = \"vault-1\"\n{key} = \"cle-dans-un-fichier\"\n"),
        );
        let error = AppConfig::load_with_environment(directory.path(), variables(&[]))
            .expect_err("clé dans un fichier refusée");
        let message = error.to_string();
        assert!(
            message.contains(&format!("LYXAL__SECRETS__{}", key.to_uppercase())),
            "{message}"
        );
        assert!(!message.contains("cle-dans-un-fichier"), "{message}");
    }

    write_config(directory.path(), "");
    let without = AppConfig::load_with_environment(directory.path(), variables(&[]))
        .expect("configuration valide");
    assert!(master_keys(&without.secrets).expect("sans clé").is_none());

    // Clé fournie sans identifiant
    let config = AppConfig::load_with_environment(
        directory.path(),
        variables(&[("LYXAL__SECRETS__MASTER_KEY", "AAAA")]),
    )
    .expect("configuration chargée");
    let error = master_keys(&config.secrets).expect_err("identifiant obligatoire");
    assert!(
        error.to_string().contains("secrets.master_key_id"),
        "{error}"
    );
    assert!(!error.to_string().contains("AAAA"), "{error}");

    // Ancienne clé sans clé active
    let config = AppConfig::load_with_environment(
        directory.path(),
        variables(&[
            ("LYXAL__SECRETS__PREVIOUS_MASTER_KEY", "AAAA"),
            ("LYXAL__SECRETS__PREVIOUS_MASTER_KEY_ID", "vault-0"),
        ]),
    )
    .expect("configuration chargée");
    let error = master_keys(&config.secrets).expect_err("clé active obligatoire");
    assert!(
        error.to_string().contains("secrets.previous_master_key"),
        "{error}"
    );
}

#[test]
fn scheduler_workers_are_read_and_bounded() {
    let directory = tempfile::tempdir().expect("tempdir");
    write_config(directory.path(), "");
    let config = AppConfig::load_with_environment(directory.path(), variables(&[]))
        .expect("configuration valide");
    assert_eq!(config.scheduler.workers, 4);
    let config = AppConfig::load_with_environment(
        directory.path(),
        variables(&[("LYXAL__SCHEDULER__WORKERS", "16")]),
    )
    .expect("configuration valide");
    assert_eq!(config.scheduler.workers, 16);
    for value in ["0", "65"] {
        let error = AppConfig::load_with_environment(
            directory.path(),
            variables(&[("LYXAL__SCHEDULER__WORKERS", value)]),
        )
        .expect_err("hors bornes");
        assert!(error.to_string().contains("scheduler.workers"), "{error}");
    }
}

#[test]
fn the_host_smtp_relay_setting_no_longer_exists() {
    // D5 : le relais SMTP est une intégration de lyxal_notification, identifiants dans
    // lyxal_secrets ; l'ancien réglage de l'hôte est refusé comme toute clé inconnue
    let directory = tempfile::tempdir().expect("tempdir");
    write_config(
        directory.path(),
        "\n[notification]\npublic_url = \"https://lyxal.test/\"\n",
    );
    let refused = AppConfig::load_with_environment(
        directory.path(),
        variables(&[("LYXAL__NOTIFICATION__SMTP__HOST", "smtp.exemple.fr")]),
    );
    assert!(
        refused.is_err(),
        "variable LYXAL__NOTIFICATION__SMTP__* refusée"
    );
    let config = AppConfig::load_with_environment(directory.path(), variables(&[]))
        .expect("configuration sans relais");
    assert_eq!(
        config.notification.public_url.as_deref(),
        Some("https://lyxal.test/")
    );
}
