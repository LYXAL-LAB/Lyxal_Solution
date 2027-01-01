//! Enregistrement du catalogue de la release en arrière-plan (plan §17.52) : catalogue embarqué
//! entier sans refus, ancienne version servie pendant l'enregistrement de la nouvelle, activation
//! et tâche simultanées, reprise après un arrêt, paquet refusé, catalogue réduit.

use std::collections::BTreeMap;

use lyxal_connect::models::{AuditListParams, CatalogState};
use lyxal_connect::{
    release_packages, CatalogInstallHandler, ConnectHealthCheck, ConnectModule, ConnectorPackage,
    DefinitionInstaller, EmbeddedPackage, StaticCredentials, RELEASE_CONNECTORS, TEST_ECHO,
    TEST_SHOP,
};
use lyxal_outbound::CancellationToken;
use lyxal_runtime::health::{HealthStatus, ModuleHealthCheck};
use lyxal_runtime::{LyxalModule, ModuleContext};
use lyxal_scheduler::TaskHandler;
use serde_json::json;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::cleanup::context;
use crate::execute::{marie, request, secret, world};
use crate::installer::echo_version;
use crate::support::{bench, value, Bench};

/// Paquet embarqué d'essai construit ici (liasse gardée jusqu'à la fin du processus).
fn embedded(id: &'static str, files: BTreeMap<String, String>) -> EmbeddedPackage {
    let bundle = ConnectorPackage::check(files, Some(id))
        .expect("paquet contrôlé")
        .bundle();
    EmbeddedPackage {
        id,
        bundle: Box::leak(bundle.into_boxed_slice()),
    }
}

/// Hook `install` d'une release qui porte `packages`.
async fn announce(client: &Surreal<Any>, packages: &[EmbeddedPackage]) {
    ConnectModule::new(client.clone())
        .with_packages(packages)
        .install(&ModuleContext::new("lyxal_connect"))
        .await
        .expect("hook install");
}

/// Banc en mode strict, comme la base d'un hôte (la sonde l'exige).
async fn strict_bench() -> Bench {
    let bench = bench().await;
    lyxal_runtime::schema::enable_strict_mode(&bench.client)
        .await
        .expect("mode strict");
    bench
}

async fn registrations(bench: &Bench, connector: &str) -> usize {
    bench
        .store
        .audit_list(AuditListParams {
            action: Some("package.register".into()),
            ..Default::default()
        })
        .await
        .expect("journal")
        .items
        .iter()
        .filter(|item| {
            item.event.clone().into_json_value()["target"]
                .as_str()
                .is_some_and(|target| target.starts_with(connector))
        })
        .count()
}

async fn probe(bench: &Bench) -> (HealthStatus, String) {
    let result = ConnectHealthCheck::new(bench.store.clone(), bench.client.clone())
        .check(&ModuleContext::new("lyxal_connect"))
        .await
        .expect("sonde");
    (result.status, result.message.unwrap_or_default())
}

/// Seul essai qui paie le catalogue entier : un paquet refusé n'arrête plus un hôte, il arrête
/// la CI ici.
#[tokio::test]
async fn the_whole_embedded_catalogue_is_registered_without_refusal() {
    let bench = strict_bench().await;
    let module = ConnectModule::new(bench.client.clone());
    module
        .install(&ModuleContext::new("lyxal_connect"))
        .await
        .expect("hook install");
    let (status, message) = probe(&bench).await;
    assert_eq!(status, HealthStatus::Healthy, "{message}");
    assert!(
        message.contains("catalogue en cours d'enregistrement"),
        "{message}"
    );
    let registry = DefinitionInstaller::new(bench.client.clone())
        .with_embedded(RELEASE_CONNECTORS)
        .registry()
        .clone();
    registry
        .register_pending(&CancellationToken::new())
        .await
        .expect("enregistrement");
    let status = registry.status().await.expect("état");
    assert!(status.refused.is_empty(), "{:?}", status.refused);
    let progress = status.progress.expect("release annoncée");
    assert_eq!(progress.state, CatalogState::Ready, "{progress:?}");
    assert_eq!(progress.total, RELEASE_CONNECTORS.len() as i64);
    assert_eq!(progress.registered, progress.total);
    assert!(!status.reduced);
    let packages: i64 = value(
        &bench.client,
        "RETURN count(SELECT id FROM connect_package);",
    )
    .await;
    assert_eq!(packages, progress.total);

    // Release rejouée sans changement : rien n'est remis en attente
    module
        .install(&ModuleContext::new("lyxal_connect"))
        .await
        .expect("rejeu du hook");
    let again = registry.status().await.expect("état");
    assert_eq!(again.progress, Some(progress));
}

/// Mise à jour de release : l'ancienne version exécute les opérations jusqu'à ce que la nouvelle
/// soit enregistrée puis installée ; un paquet retiré de la release reste au catalogue et servi.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_installed_version_keeps_serving_while_the_next_one_is_registered() {
    let world = world(&[TEST_ECHO, TEST_SHOP]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("jeton-exemple")),
            json!({}),
        )
        .await;
    let version = "RETURN (SELECT VALUE version FROM ONLY connect_definition WHERE service_key = 'test_echo@0' AND state = 'in_service' LIMIT 1);";
    let next = [
        embedded("test_echo", echo_version("0.1.1")),
        release_packages(Some(&["google".to_string()])).expect("google")[0],
    ];
    announce(&world.bench.client, &next).await;
    let installer = DefinitionInstaller::new(world.bench.client.clone()).with_embedded(&next);

    // Annoncée, pas encore enregistrée
    let ping = || async {
        world
            .client
            .execute(&user, request(&id, "test_echo@0/ping", json!({})))
            .await
            .expect("opération servie pendant l'enregistrement")
    };
    ping().await;
    assert_eq!(value::<String>(&world.bench.client, version).await, "0.1.0");
    // Pendant l'enregistrement (paquet de Google : le plus gros du catalogue)
    let registry = installer.registry().clone();
    let task = tokio::spawn(async move {
        registry
            .register_pending(&CancellationToken::new())
            .await
            .expect("enregistrement")
    });
    let mut served = 0;
    while !task.is_finished() {
        ping().await;
        served += 1;
    }
    assert!(served > 0);
    assert_eq!(task.await.expect("tâche").registered, 2);
    // Enregistrée, pas encore installée : ancienne version ; puis la nouvelle
    ping().await;
    assert_eq!(value::<String>(&world.bench.client, version).await, "0.1.0");
    let counts = installer.reinstall_stale().await.expect("réinstallation");
    assert_eq!((counts.installed, counts.failed), (1, 0));
    ping().await;
    assert_eq!(value::<String>(&world.bench.client, version).await, "0.1.1");

    // test_shop n'est plus dans la release : toujours au catalogue, installé et en service
    let kept: i64 = value(
        &world.bench.client,
        "RETURN count(SELECT id FROM connect_definition WHERE connector = 'test_shop' AND state = 'in_service') + count(SELECT id FROM connect_catalog_entry WHERE connector = 'test_shop');",
    )
    .await;
    assert_eq!(kept, 1);
}

/// Activation par une personne et tâche de fond sur le même paquet au même instant : un seul
/// enregistrement, une seule installation, aucun conflit rendu.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_activation_and_the_task_on_one_package_never_conflict() {
    for _ in 0..4 {
        let bench = bench().await;
        let packages = [TEST_ECHO, TEST_SHOP];
        announce(&bench.client, &packages).await;
        let installer = DefinitionInstaller::new(bench.client.clone()).with_embedded(&packages);
        let handler = CatalogInstallHandler::new(installer.clone());
        let activate = || {
            let installer = installer.clone();
            tokio::spawn(async move { installer.ensure_installed("test_echo", None).await })
        };
        let (first, second, third) = (activate(), activate(), activate());
        let task = tokio::spawn(async move { handler.run(context()).await });
        for activation in [first, second, third] {
            activation
                .await
                .expect("tâche")
                .unwrap_or_else(|error| panic!("activation : {error}"));
        }
        task.await
            .expect("tâche")
            .unwrap_or_else(|failure| panic!("{} : {}", failure.code, failure.message));

        assert_eq!(registrations(&bench, "test_echo").await, 1);
        assert_eq!(registrations(&bench, "test_shop").await, 1);
        let (installed, failures): (i64, i64) = (
            value(
                &bench.client,
                "RETURN count(SELECT id FROM connect_definition WHERE connector = 'test_echo' AND state = 'in_service');",
            )
            .await,
            value(
                &bench.client,
                "RETURN count(SELECT id FROM connect_audit WHERE event.outcome = 'failure');",
            )
            .await,
        );
        assert_eq!((installed, failures), (1, 0));
        let status = installer.registry().status().await.expect("état");
        assert_eq!(status.progress.map(|p| p.state), Some(CatalogState::Ready));
    }
}

/// Tâche arrêtée (nœud qui s'éteint) : tentative à reprendre ; paquet refusé : noté, les autres
/// enregistrés ; annonce d'une autre release : laissée à un nœud qui la porte.
#[tokio::test]
async fn the_task_resumes_after_a_stop_and_notes_a_refused_package() {
    let bench = strict_bench().await;
    let broken = EmbeddedPackage {
        id: "test_shop",
        bundle: b"liasse illisible",
    };
    let packages = [broken, TEST_ECHO];
    announce(&bench.client, &packages).await;

    let task = |packages: &[EmbeddedPackage]| {
        CatalogInstallHandler::new(
            DefinitionInstaller::new(bench.client.clone()).with_embedded(packages),
        )
    };
    let stopped = context();
    stopped.cancellation.cancel();
    let failure = task(&packages).run(stopped).await.expect_err("arrêt");
    assert_eq!(failure.code, "CONNECT_CATALOG_REGISTERING");
    assert!(failure.retryable);
    // Nœud d'une release qui ne porte pas ces liasses
    let failure = task(&[TEST_SHOP])
        .run(context())
        .await
        .expect_err("autre release");
    assert_eq!(failure.code, "CONNECT_CATALOG_REGISTERING");
    assert_eq!(registrations(&bench, "test_echo").await, 0);

    let output = task(&packages)
        .run(context())
        .await
        .unwrap_or_else(|failure| panic!("{} : {}", failure.code, failure.message))
        .result
        .expect("résultat")
        .into_json_value();
    assert_eq!(
        (&output["registered"], &output["refused"]),
        (&json!(1), &json!(1)),
        "{output}"
    );
    let installer = DefinitionInstaller::new(bench.client.clone()).with_embedded(&packages);
    let status = installer.registry().status().await.expect("état");
    assert_eq!(status.progress.map(|p| p.state), Some(CatalogState::Failed));
    assert_eq!(status.refused[0].connector, "test_shop");
    assert_eq!(
        status.refused[0].code.as_deref(),
        Some("CONNECT_PACKAGE_INVALID")
    );
    let (status, message) = probe(&bench).await;
    assert_eq!(status, HealthStatus::Degraded, "{message}");
    assert!(message.contains("1 paquet(s)"), "{message}");
    // Activation du paquet refusé : introuvable, jamais « en cours » sans fin
    let error = installer
        .ensure_installed("test_shop", None)
        .await
        .expect_err("refusé");
    assert!(error.is_code("CONNECT_PACKAGE_NOT_FOUND"), "{error:?}");
}

/// Catalogue réduit (`connect.packages`) : identifiant inconnu refusé, sonde explicite.
#[tokio::test]
async fn a_reduced_catalogue_is_named_by_the_probe() {
    assert_eq!(
        release_packages(None).expect("tous").len(),
        RELEASE_CONNECTORS.len()
    );
    let ids = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        release_packages(Some(&ids(&["http", "inconnu"]))).expect_err("inconnu"),
        "inconnu"
    );
    // Connecteur d'essai : jamais dans une release
    assert!(release_packages(Some(&ids(&["test_echo"]))).is_err());
    let reduced = release_packages(Some(&ids(&["http"]))).expect("réduit");
    assert_eq!(reduced.len(), 1);

    let bench = strict_bench().await;
    announce(&bench.client, &reduced).await;
    let (status, message) = probe(&bench).await;
    assert_eq!(status, HealthStatus::Healthy, "{message}");
    assert!(
        message.contains("catalogue réduit à 1 connecteur(s)"),
        "{message}"
    );
}
