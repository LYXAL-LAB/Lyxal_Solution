//! Pilotage de l'hébergeur (`lyxal_infra`) hébergé par le serveur, avec la clé maîtresse du
//! coffre-fort : installation (module démarré, planifications, handlers inscrits, sonde saine),
//! puis bout en bout contre le faux fournisseur Scaleway par le code d'hébergement de l'hôte
//! (`modules::infra::register_services_with`) : essai du compte par `infra.tick`, passe d'une
//! zone par `infra.zone_reconcile`, écriture chez le fournisseur, inventaire (adresses IP,
//! serveurs, blocage SMTP) par `infra.inventory`, mesures du document `/metrics`.
//!
//! Exécutable de tests séparé : il fournit la clé maîtresse du coffre-fort par
//! `LYXAL__SECRETS__MASTER_KEY` (variable d'environnement du processus).

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_crypto::SecretBytes;
use lyxal_host::{health::HealthRegistry, metrics::Metrics};
use lyxal_infra::models::{
    AccountCreateParams, AccountRefParams, AccountState, DeclaredRecord, IpListParams, RecordMode,
    RecordType, RecordsDeclareParams, ScalewaySettings, ServerListParams, ZoneAttachParams,
    ZoneMode,
};
use lyxal_infra::provider::fake::{FakeInstanceIp, FakeScaleway, FakeServer};
use lyxal_infra::provider::Endpoints;
use lyxal_infra::tasks::{INVENTORY_TASK, TICK_TASK, ZONE_RECONCILE_TASK};
use lyxal_infra::verify::StaticProbe;
use lyxal_infra::InfraStore;
use lyxal_runtime::health::HealthStatus;
use lyxal_runtime::worker::CancellationToken;
use lyxal_runtime::{LyxalRuntime, ModuleContext, ModuleId, RuntimeConfig};
use lyxal_scheduler::models::{ScheduleListParams, SchedulePauseParams, SchedulerValue};
use lyxal_scheduler::{RunContext, SchedulerStore};
use lyxal_secrets::models::{SecretCreateParams, Stage};
use lyxal_secrets::{ClientWrite, SecretsStore};
use lyxal_server::context::AppContext;
use lyxal_server::http::build_router;
use lyxal_server::modules::{host_id, infra, scheduler};
use lyxal_server::{config::AppConfig, runtime};
use lyxal_surreal::{Datetime, RecordId};
use std::fs;
use std::sync::Arc;
use surrealdb::engine::any::connect;
use surrealdb::types::{Object, SurrealValue};

const SECRET: &str = "11111111-2222-3333-4444-555555555555";
const PROJECT: &str = "0b3a6f1e-3c1d-4f2a-9a55-6f3f0a7b2c11";

/// Clé éphémère : 32 octets aléatoires, Base64 canonique (jamais une vraie clé).
fn ephemeral_key() -> String {
    let mut bytes = uuid::Uuid::new_v4().as_bytes().to_vec();
    bytes.extend_from_slice(uuid::Uuid::new_v4().as_bytes());
    STANDARD.encode(&bytes)
}

fn config() -> AppConfig {
    let directory = tempfile::tempdir().expect("tempdir");
    fs::write(
        directory.path().join("default.toml"),
        r#"
[application]
name = "Lyxal Test"
environment = "test"
instance_id = "test"
version = "0.1.0"

[connect]
packages = ["http"]

[server]
host = "127.0.0.1"
port = 0
request_timeout_seconds = 10
graceful_shutdown_seconds = 5
max_concurrency = 32
body_limit_bytes = 1048576

[database]
endpoint = "mem://"
namespace = "lyxal_test"
database = "infra"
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

[secrets]
master_key_id = "vault-test"

[infra]
dns_servers = ["192.0.2.53"]
dns_timeout_seconds = 2
"#,
    )
    .expect("écriture de la configuration");
    AppConfig::load_from(directory.path()).expect("configuration valide")
}

fn context(args: SchedulerValue) -> RunContext {
    RunContext {
        run: RecordId::new("scheduler_run", "essai"),
        tenant: None,
        schedule: None,
        scheduled_for: Datetime::now(),
        attempt: 1,
        max_attempts: 3,
        args,
        cancellation: CancellationToken::new(),
    }
}

#[tokio::test]
async fn the_server_hosts_lyxal_infra_end_to_end_with_the_fake_provider() {
    std::env::set_var("LYXAL__SECRETS__MASTER_KEY", ephemeral_key());
    let config = config();
    assert_eq!(config.infra.dns_timeout_seconds, 2);
    let client = connect("mem://").await.expect("connexion");
    client
        .use_ns("lyxal_test")
        .use_db("infra")
        .await
        .expect("ns/db");
    let database: lyxal_host::database::Database = client.clone().into();
    let started = runtime::start(&config, &database).await.expect("démarrage");

    // Installation : planifications, handlers inscrits, sonde saine (aucun compte encore)
    let schedules = SchedulerStore::new(client.clone())
        .schedule_list(ScheduleListParams::default())
        .await
        .expect("planifications");
    let mut names: Vec<_> = schedules
        .items
        .iter()
        .map(|s| s.name.clone())
        .filter(|n| n.starts_with("infra-"))
        .collect();
    names.sort();
    assert_eq!(names, ["infra-inventory", "infra-purge", "infra-tick"]);
    // Le passage périodique et l'inventaire du serveur (API de production) sont suspendus
    // pendant l'essai : aucun appel réel à l'hébergeur
    for name in ["infra-tick", "infra-inventory"] {
        let schedule = schedules
            .items
            .iter()
            .find(|s| s.name == name)
            .expect("planification")
            .id
            .clone();
        SchedulerStore::new(client.clone())
            .schedule_pause(SchedulePauseParams {
                schedule,
                reason: Some("essai".into()),
                language: None,
            })
            .await
            .expect("suspension");
    }
    let tasks = started.scheduler.handlers().tasks();
    assert!(tasks.iter().any(|t| t == TICK_TASK), "{tasks:?}");
    assert!(tasks.iter().any(|t| t == ZONE_RECONCILE_TASK), "{tasks:?}");
    assert!(tasks.iter().any(|t| t == INVENTORY_TASK), "{tasks:?}");
    let probe = started
        .runtime
        .health_registry()
        .get_check(&ModuleId::new("lyxal_infra"))
        .expect("sonde")
        .check(&ModuleContext::new("lyxal_infra"))
        .await
        .expect("sonde");
    assert_eq!(probe.status, HealthStatus::Healthy, "{probe:?}");

    // Bout en bout : code d'hébergement de l'hôte sur le faux fournisseur et des réponses DNS
    // fixées, dans un registre de handlers propre à l'essai
    let fake = FakeScaleway::start(SECRET).await.expect("faux fournisseur");
    fake.add_zone("exemple.fr", "active", PROJECT);
    let probe = Arc::new(StaticProbe::new());
    probe.set_delegation("exemple.fr", &["ns0.dom.scw.cloud", "ns1.dom.scw.cloud"]);
    let side = LyxalRuntime::new(RuntimeConfig::new(host_id().expect("hôte")));
    let side_scheduler =
        scheduler::register_services(&side, &database, &config).expect("planificateur d'essai");
    let host = infra::register_services_with(
        &side,
        &database,
        &started.secrets,
        &side_scheduler,
        Endpoints::local(&fake.base_url()).expect("adresse locale"),
        probe,
    )
    .expect("hébergement de lyxal_infra");
    let registry = side_scheduler.handlers();
    let tick = registry.get(TICK_TASK).expect("handler infra.tick");
    let reconcile = registry
        .get(ZONE_RECONCILE_TASK)
        .expect("handler infra.zone_reconcile");
    let inventory = registry
        .get(INVENTORY_TASK)
        .expect("handler infra.inventory");

    // Clé d'API rangée dans le coffre-fort, compte créé : essai par infra.tick
    SecretsStore::new(client.clone())
        .secret_create(SecretCreateParams::new(None, "infra/scaleway", "api_key"))
        .await
        .expect("fiche");
    started
        .secrets
        .client(lyxal_infra::SECRETS_CONSUMER)
        .write(ClientWrite {
            tenant: None,
            path: "infra/scaleway".into(),
            value: SecretBytes::new(format!(r#"{{"secret_key":"{SECRET}"}}"#).into_bytes())
                .expect("valeur"),
            stage: Stage::Current,
        })
        .await
        .expect("clé d'API");
    let store = InfraStore::new(client.clone());
    store
        .account_create(AccountCreateParams {
            key: "scw".into(),
            name: "Scaleway".into(),
            provider: None,
            credentials_path: "infra/scaleway".into(),
            settings: ScalewaySettings {
                project_id: Some(PROJECT.parse().expect("UUID")),
                ..ScalewaySettings::default()
            },
            language: None,
        })
        .await
        .expect("compte");
    tick.run(context(SchedulerValue::None))
        .await
        .expect("passage");
    let account = store
        .account_get(AccountRefParams {
            account: "infra_account:scw".into(),
            language: None,
        })
        .await
        .expect("compte");
    assert_eq!(account.state, AccountState::Active);

    // Zone rattachée en mode géré, enregistrement déclaré : passe par infra.zone_reconcile
    let zone = store
        .zone_attach(ZoneAttachParams {
            account: "infra_account:scw".into(),
            name: "exemple.fr".into(),
            mode: Some(ZoneMode::Managed),
            tenants: Vec::new(),
            language: None,
        })
        .await
        .expect("zone");
    store
        .records_declare(RecordsDeclareParams {
            owner: "manual".into(),
            subject: "site".into(),
            tenant: None,
            records: vec![DeclaredRecord {
                fqdn: "www.exemple.fr".into(),
                r#type: RecordType::A,
                values: vec!["192.0.2.10".into()],
                ttl: None,
                mode: RecordMode::Exclusive,
                singleton_prefix: None,
            }],
            language: None,
        })
        .await
        .expect("déclaration");
    let mut args = Object::new();
    args.insert("zone", lyxal_surreal::ToSql::to_sql(&zone.id).into_value());
    reconcile
        .run(context(SchedulerValue::Object(args)))
        .await
        .expect("passe");
    let written = fake.records("exemple.fr");
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(written[0].data, "192.0.2.10");
    assert!(written[0]
        .comment
        .as_deref()
        .is_some_and(|c| c.starts_with("lyxal:")));

    // Inventaire par infra.inventory : adresse, serveur et blocage SMTP lus
    fake.set_hosting_project(PROJECT);
    fake.put_security_group("sg-1", true);
    fake.put_server(FakeServer {
        id: "srv-1".into(),
        name: "courrier-1".into(),
        public_ips: vec!["192.0.2.25".into()],
        security_group: Some("sg-1".into()),
    });
    fake.put_ip(FakeInstanceIp {
        id: "ip-v4".into(),
        address: "192.0.2.25".into(),
        reverse: None,
        server: Some("srv-1".into()),
        zone: "fr-par-1".into(),
    });
    inventory
        .run(context(SchedulerValue::None))
        .await
        .expect("inventaire");
    let ips = store
        .ip_list(IpListParams::default())
        .await
        .expect("adresses");
    assert_eq!(ips.total, 1);
    assert_eq!(ips.items[0].address, "192.0.2.25");
    let servers = store
        .server_list(ServerListParams::default())
        .await
        .expect("serveurs");
    assert!(servers.items[0].smtp_blocked);

    // Mesures du document /metrics, sans nom
    let router = build_router(
        AppContext::new(
            Arc::new(config.clone()),
            database.clone(),
            HealthRegistry::default(),
            Metrics::default(),
            started.runtime.clone(),
            None,
            Default::default(),
        )
        .with_infra(host),
    )
    .expect("routeur");
    let response = tower::ServiceExt::oneshot(
        router,
        Request::builder()
            .uri("/metrics")
            .body(Body::empty())
            .expect("requête"),
    )
    .await
    .expect("réponse");
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 64 * 1024)
        .await
        .expect("corps");
    let metrics: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
    assert_eq!(metrics["infra"]["passes_applied"], 1, "{metrics}");
    assert_eq!(metrics["infra"]["changes_add"], 1, "{metrics}");
    assert_eq!(metrics["infra"]["accounts_tested"], 1, "{metrics}");
    assert_eq!(metrics["infra"]["inventories_done"], 1, "{metrics}");
    assert!(metrics["requests_total"].is_number(), "{metrics}");
    assert!(!String::from_utf8_lossy(&body).contains("exemple.fr"));
    assert!(!String::from_utf8_lossy(&body).contains("192.0.2.25"));

    started.runtime.stop_all().await.expect("arrêt");
}
