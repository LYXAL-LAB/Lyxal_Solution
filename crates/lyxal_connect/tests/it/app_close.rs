//! Fermeture d'une application avant la destruction de ses secrets, avec le connecteur d'essai
//! `test_auth` (connexion d'application `oauth2_client_credentials`). La destruction du secret
//! client ou de la clé de signature passe d'abord l'application à `disabled`, dans la
//! transaction où elle contrôle qu'aucune connexion non supprimée ne s'en sert ; une connexion
//! ne se rattache qu'à une application active et écrit sa ligne (garde
//! `connect_connection_app_guard`). La création d'une connexion et la suppression simultanée
//! de l'application ne réussissent donc jamais toutes les deux : une connexion ne garde pas
//! une application dont le secret est détruit.

use std::collections::BTreeMap;

use lyxal_connect::models::{AppRefParams, AppUpdateParams, ConnectionCreateParams};
use lyxal_connect::{ConnectError, ConnectStore, StaticCredentials, TEST_AUTH};
use lyxal_crypto::SecretString;
use lyxal_secrets::ClientRead;
use lyxal_surreal::ToSql;
use serde_json::json;

use crate::addresses::app;
use crate::execute::{marie, world, World, TENANT};
use crate::support::{run, value};

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

fn parts() -> StaticCredentials {
    StaticCredentials::Composite(
        [("login", "compte-exemple"), ("password", "passe-exemple")]
            .iter()
            .map(|(name, value)| ((*name).to_string(), secret(value)))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn create(app: &str) -> ConnectionCreateParams {
    ConnectionCreateParams {
        tenant: TENANT.into(),
        connector: "test_auth".into(),
        auth_mode: "oauth2_client_credentials".into(),
        label: "Compte du portail".into(),
        app: Some(app.to_string()),
        ..Default::default()
    }
}

fn reference(app: &str) -> AppRefParams {
    AppRefParams {
        app: app.to_string(),
        language: None,
    }
}

/// Connexions non supprimées qui se servent de l'application.
async fn live(world: &World, app: &str) -> i64 {
    value(
        &world.bench.client,
        &format!("RETURN count(SELECT id FROM connect_connection WHERE app = {app} AND state != 'deleted');"),
    )
    .await
}

/// État de l'application (`absente` si la ligne est supprimée).
async fn state(world: &World, app: &str) -> String {
    value(
        &world.bench.client,
        &format!("RETURN (SELECT VALUE state FROM ONLY {app}) ?? 'absente';"),
    )
    .await
}

async fn secret_is_stored(world: &World, path: &str) -> bool {
    world
        .secrets
        .read(ClientRead {
            tenant: None,
            path: path.to_string(),
            label: None,
        })
        .await
        .is_ok()
}

#[tokio::test]
async fn an_application_is_closed_before_its_secret_is_destroyed() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connections = world.connections();
    let app = app(&world, "test_auth", "lyxal-portail", json!({})).await;
    let secret_path = world
        .bench
        .store
        .app_get(reference(&app))
        .await
        .expect("application")
        .secret_path;

    // Application servie : rien n'est fermé ni détruit
    let served = connections
        .create_with_credentials(&user, create(&app), parts())
        .await
        .expect("connexion d'application");
    let error = connections
        .delete_app(&world.bench.store, &app)
        .await
        .expect_err("application servie");
    assert_eq!(error.code(), "CONNECT_APP_IN_USE");
    assert_eq!(state(&world, &app).await, "active");
    assert!(secret_is_stored(&world, &secret_path).await);

    // Fenêtre de la suppression : secret détruit en session système, ligne pas encore supprimée.
    // L'application est fermée dans l'écriture qui a contrôlé qu'elle n'est pas servie.
    run(
        &world.bench.client,
        &format!("UPDATE {} SET state = 'deleted';", served.id.to_sql()),
    )
    .await;
    let destroyed = world
        .bench
        .store
        .app_secret_destroy(reference(&app))
        .await
        .expect("secret client détruit");
    assert!(destroyed.destroyed);
    assert_eq!(state(&world, &app).await, "disabled");
    assert!(!secret_is_stored(&world, &secret_path).await);

    // Aucune connexion ne se rattache plus à l'application dont le secret est détruit
    let error = connections
        .create_with_credentials(&user, create(&app), parts())
        .await
        .expect_err("application fermée");
    assert_eq!(error.code(), "CONNECT_APP_DISABLED");
    assert_eq!(live(&world, &app).await, 0);

    // La suppression se termine : rien ne s'y est rattaché entre-temps
    connections
        .delete_app(&world.bench.store, &app)
        .await
        .expect("application supprimée");
    assert_eq!(state(&world, &app).await, "absente");
}

#[tokio::test]
async fn a_closed_application_is_reopened_by_its_manager() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let connections = world.connections();
    let app = app(&world, "test_auth", "lyxal-portail", json!({})).await;
    world
        .bench
        .store
        .app_secret_destroy(reference(&app))
        .await
        .expect("fermeture");
    assert_eq!(state(&world, &app).await, "disabled");
    let reopened = world
        .bench
        .store
        .app_update(AppUpdateParams {
            app: app.clone(),
            state: Some("active".into()),
            ..Default::default()
        })
        .await
        .expect("réactivation");
    assert_eq!(reopened.state, "active");
    connections
        .create_with_credentials(&user, create(&app), parts())
        .await
        .expect("connexion sur l'application rouverte");
    assert_eq!(live(&world, &app).await, 1);
}

/// Une course : création d'une connexion et suppression de l'application lancées ensemble.
/// Rend (connexion créée, application supprimée).
async fn race(world: &World, user: &ConnectStore, app: &str, creation_first: bool) -> (bool, bool) {
    let connections = world.connections();
    let creating = async {
        connections
            .create_with_credentials(user, create(app), parts())
            .await
    };
    let deleting = async { connections.delete_app(&world.bench.store, app).await };
    let (created, deleted) = if creation_first {
        tokio::join!(creating, deleting)
    } else {
        let (deleted, created) = tokio::join!(deleting, creating);
        (created, deleted)
    };
    let refusal = |error: &ConnectError| error.code().to_string();
    if let Err(error) = &created {
        assert!(
            ["CONNECT_APP_DISABLED", "CONNECT_APP_NOT_FOUND"].contains(&refusal(error).as_str()),
            "création refusée pour une autre raison : {}",
            refusal(error)
        );
    }
    if let Err(error) = &deleted {
        assert_eq!(refusal(error), "CONNECT_APP_IN_USE");
    }
    (created.is_ok(), deleted.is_ok())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_connection_and_the_deletion_of_its_application_never_both_succeed() {
    let world = world(&[TEST_AUTH]).await;
    let user = marie(&world).await;
    let (mut created_wins, mut deleted_wins) = (0, 0);
    for round in 0..24 {
        let app = app(
            &world,
            "test_auth",
            &format!("lyxal-course-{round}"),
            json!({}),
        )
        .await;
        let secret_path = world
            .bench
            .store
            .app_get(reference(&app))
            .await
            .expect("application")
            .secret_path;
        let (created, deleted) = race(&world, &user, &app, round % 2 == 0).await;
        assert!(
            created != deleted,
            "course {round} : connexion créée = {created}, application supprimée = {deleted}"
        );
        if created {
            // La connexion garde une application active, au secret intact
            created_wins += 1;
            assert_eq!(live(&world, &app).await, 1);
            assert_eq!(state(&world, &app).await, "active");
            assert!(secret_is_stored(&world, &secret_path).await);
        } else {
            deleted_wins += 1;
            assert_eq!(state(&world, &app).await, "absente");
            assert!(!secret_is_stored(&world, &secret_path).await);
            let orphans: i64 = value(
                &world.bench.client,
                &format!("RETURN count(SELECT id FROM connect_connection WHERE app = {app});"),
            )
            .await;
            assert_eq!(orphans, 0);
        }
    }
    assert_eq!(created_wins + deleted_wins, 24);
}
