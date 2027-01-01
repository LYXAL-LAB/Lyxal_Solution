//! Catalogue publié et installation des paquets (`PackageRegistry`, `DefinitionInstaller`,
//! hook `install`) : annonce, enregistrement sans installation, installation à l'activation, rejeu,
//! publication à chaud, réinstallation d'un paquet changé, refus qui laissent la version
//! précédente en place.

use std::collections::BTreeMap;

use lyxal_connect::models::{
    AuditListParams, DefinitionVersionsParams, InstallAction, PackageAction, PublishOrigin,
    SourceGetParams,
};
use lyxal_connect::package::{files_from_bundle, files_from_bundle_base64};
use lyxal_connect::{
    ConnectModule, ConnectStore, ConnectorPackage, DefinitionInstaller, TEST_ECHO,
};
use lyxal_outbound::CancellationToken;
use lyxal_runtime::{LyxalModule, ModuleContext};

use crate::support::{bench, person, value, values};

/// Fichiers du paquet d'essai.
pub fn echo_files() -> BTreeMap<String, String> {
    files_from_bundle(TEST_ECHO.bundle).expect("liasse de test_echo")
}

/// Fichiers du paquet d'essai à une autre version.
pub fn echo_version(version: &str) -> BTreeMap<String, String> {
    let mut files = echo_files();
    let header = files["connector.json"].replacen(
        "\"version\": \"0.1.0\"",
        &format!("\"version\": \"{version}\""),
        1,
    );
    files.insert("connector.json".into(), header);
    files
}

/// Paquet contrôlé.
fn checked(files: BTreeMap<String, String>) -> ConnectorPackage {
    ConnectorPackage::check(files, Some("test_echo")).expect("paquet contrôlé")
}

async fn own_functions(client: &surrealdb::Surreal<surrealdb::engine::any::Any>) -> Vec<String> {
    values(
        client,
        "RETURN array::sort(object::keys((INFO FOR DB).functions).filter(|$f| string::starts_with($f, 'connect_op_test_echo')));",
    )
    .await
}

#[tokio::test]
async fn the_release_registers_without_installing_and_activation_installs() {
    let bench = bench().await;
    // Hook install du module : annonce seulement, rejouable ; enregistrement par la tâche
    let module = ConnectModule::new(bench.client.clone()).with_packages(&[TEST_ECHO]);
    for _ in 0..2 {
        module
            .install(&ModuleContext::new("lyxal_connect"))
            .await
            .expect("hook install");
    }
    let installer = DefinitionInstaller::new(bench.client.clone()).with_embedded(&[TEST_ECHO]);
    let status = installer.registry().status().await.expect("annonce");
    assert_eq!(status.pending.len(), 1);
    let absent: i64 = value(
        &bench.client,
        "RETURN count(SELECT id FROM connect_package);",
    )
    .await;
    assert_eq!(absent, 0);
    for expected in [1, 0] {
        let counts = installer
            .registry()
            .register_pending(&CancellationToken::new())
            .await
            .expect("enregistrement");
        assert_eq!(counts.registered, expected);
    }
    let (packages, definitions, operations): (i64, i64, i64) = (
        value(
            &bench.client,
            "RETURN count(SELECT id FROM connect_package);",
        )
        .await,
        value(
            &bench.client,
            "RETURN count(SELECT id FROM connect_definition);",
        )
        .await,
        value(
            &bench.client,
            "RETURN count(SELECT id FROM connect_operation WHERE listed = true);",
        )
        .await,
    );
    assert_eq!((packages, definitions, operations), (1, 0, 16));
    assert!(own_functions(&bench.client).await.is_empty());

    // Activation : installation du paquet enregistré, une fois
    let installed = installer
        .ensure_installed("test_echo", None)
        .await
        .expect("installation")
        .expect("installé");
    assert_eq!(installed.action, InstallAction::Install);
    assert_eq!(installed.fingerprint, checked(echo_files()).fingerprint);
    assert_eq!(own_functions(&bench.client).await.len(), 5);
    assert!(installer
        .ensure_installed("test_echo", Some(0))
        .await
        .expect("rien à faire")
        .is_none());
    let replay = installer
        .install_package("test_echo", Some(0))
        .await
        .expect("rejeu");
    assert_eq!(replay.action, InstallAction::Unchanged);
    let declared: i64 = value(
        &bench.client,
        "RETURN count(SELECT id FROM connect_operation WHERE installed_at IS NOT NONE AND declaration IS NOT NONE);",
    )
    .await;
    assert_eq!(declared, 16);

    // Nouvelle release (empreinte changée) : réinstallation par connect.catalog_install
    let registry = installer.registry();
    let newer = checked(echo_version("0.1.1"));
    let registered = registry
        .register(&newer, PublishOrigin::Release, None)
        .await
        .expect("enregistrement");
    assert_eq!(registered.action, PackageAction::Registered);
    let counts = installer.reinstall_stale().await.expect("réinstallation");
    assert_eq!((counts.installed, counts.failed), (1, 0));
    let current: String = value(
        &bench.client,
        "RETURN (SELECT VALUE version FROM ONLY connect_definition WHERE service_key = 'test_echo@0' LIMIT 1);",
    )
    .await;
    assert_eq!(current, "0.1.1");
    assert_eq!(
        installer.reinstall_stale().await.expect("rien").installed,
        0
    );
}

#[tokio::test]
async fn release_install_is_replayable_and_keeps_newer_publication() {
    let bench = bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());
    let first = installer
        .install_release(&TEST_ECHO)
        .await
        .expect("installation");
    assert_eq!(first.action, InstallAction::Install);
    assert_eq!(first.version, "0.1.0");
    assert_eq!(first.previous_version, None);
    let again = installer.install_release(&TEST_ECHO).await.expect("rejeu");
    assert_eq!(again.action, InstallAction::Unchanged);

    // Publication à chaud d'une version plus récente par une personne autorisée
    let author = person(&bench.client, "auteur", &["connect.definition.publish"]).await;
    let caller = ConnectStore::new(author);
    let newer = echo_version("0.2.0");
    let published = installer
        .publish(&caller, newer.clone())
        .await
        .expect("publication");
    assert_eq!(published.action, InstallAction::Install);
    assert_eq!(published.previous_version.as_deref(), Some("0.1.0"));

    // Release d'un binaire plus ancien : la version publiée à chaud est gardée
    let kept = installer
        .install_release(&TEST_ECHO)
        .await
        .expect("release plus ancienne");
    assert_eq!(kept.action, InstallAction::KeepNewer);
    assert_eq!(kept.previous_version.as_deref(), Some("0.2.0"));

    let versions = bench
        .store
        .definition_versions(DefinitionVersionsParams {
            connector: "test_echo".into(),
            ..Default::default()
        })
        .await
        .expect("versions");
    assert_eq!(versions.total, 2);
    assert_eq!(versions.items[0].version, "0.2.0");
    assert_eq!(versions.items[0].author, "auth_identity:auteur");
    assert_eq!(versions.items[1].state, "superseded");
    let source = bench
        .store
        .definition_source_get(SourceGetParams {
            connector: "test_echo".into(),
            version: "0.2.0".into(),
            language: None,
        })
        .await
        .expect("liasse");
    assert_eq!(
        files_from_bundle_base64(&source.bundle).expect("liasse lisible"),
        newer
    );
    assert_eq!(source.fingerprint, checked(newer).fingerprint);
}

#[tokio::test]
async fn refused_publication_keeps_previous_functions() {
    let bench = bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());
    installer
        .install_release(&TEST_ECHO)
        .await
        .expect("installation");
    let author = person(&bench.client, "auteur", &["connect.definition.publish"]).await;
    let caller = ConnectStore::new(author);

    // En-tête hors format (déclencheur à vérification inconnue du binaire) : refus par
    // l'enregistrement, transaction annulée, fonctions de 0.1.0 en place
    let mut broken = echo_version("0.3.0");
    let header = broken["connector.json"].replacen(
        "\"verification\": \"hmac\"",
        "\"verification\": \"inconnue\"",
        1,
    );
    broken.insert("connector.json".into(), header);
    let functions = broken["functions/test_echo.surql"].replacen(
        "RETURN fn::result_ok({ output: { pong: true",
        "RETURN fn::result_ok({ output: { pong: false",
        1,
    );
    broken.insert("functions/test_echo.surql".into(), functions);
    let error = installer.publish(&caller, broken).await.expect_err("refus");
    assert!(error.is_code("CONNECT_DEFINITION_INVALID"), "{error:?}");
    let pong: bool = value(
        &bench.client,
        "RETURN fn::connect_op_test_echo_v0_ping_response({ response: { status: 200, headers: {}, body: {} }, input: {}, language: 'fr' }).data.output.pong;",
    )
    .await;
    assert!(pong, "la fonction de 0.1.0 doit rester en place");
    let current: String = value(
        &bench.client,
        "RETURN (SELECT VALUE version FROM ONLY connect_definition WHERE service_key = 'test_echo@0' LIMIT 1);",
    )
    .await;
    assert_eq!(current, "0.1.0");

    // Schéma d'entrée refusé par lyxal_core : refus de l'installation, rien de changé
    let mut schema = echo_version("0.3.1");
    let service =
        schema["services/echo.json"].replacen("\"rule\": \"boolean\"", "\"rule\": \"inconnue\"", 1);
    schema.insert("services/echo.json".into(), service);
    let error = installer.publish(&caller, schema).await.expect_err("refus");
    assert!(error.is_code("CONNECT_DEFINITION_INVALID"), "{error:?}");

    // Fichier SurrealQL refusé par la liste blanche : rien n'est envoyé à la base, refus journalisé
    let mut hostile = echo_version("0.4.0");
    let functions = hostile["functions/test_echo.surql"].replacen(
        "LET $language = $p.language ?? \"fr\";",
        "LET $language = $p.language ?? \"fr\";\n    CREATE connect_audit SET seq = 99;",
        1,
    );
    hostile.insert("functions/test_echo.surql".into(), functions);
    let error = installer
        .publish(&caller, hostile)
        .await
        .expect_err("refus");
    assert!(
        error.is_code("CONNECT_DEFINITION_FORBIDDEN_STATEMENT"),
        "{error:?}"
    );

    // Paquet refusé (disposition) : CONNECT_PACKAGE_INVALID, journalisé avec le fichier
    let mut layout = echo_version("0.4.1");
    layout.insert("notes.txt".into(), "x".into());
    let error = installer.publish(&caller, layout).await.expect_err("refus");
    assert!(error.is_code("CONNECT_PACKAGE_INVALID"), "{error:?}");

    // Même numéro, autre empreinte : refusé à l'enregistrement
    let mut same_number = echo_files();
    let header = same_number["connector.json"].replacen("équipe noyau", "autre équipe", 1);
    same_number.insert("connector.json".into(), header);
    let error = installer
        .registry()
        .register(&checked(same_number), PublishOrigin::Release, None)
        .await
        .expect_err("refus");
    assert!(
        error.is_code("CONNECT_DEFINITION_CHECKSUM_MISMATCH"),
        "{error:?}"
    );

    // Publication sans le droit propre : refusée à l'ouverture
    let stranger = ConnectStore::new(person(&bench.client, "inconnu", &[]).await);
    let error = installer
        .publish(&stranger, echo_version("0.5.0"))
        .await
        .expect_err("refus");
    assert!(error.is_code("CONNECT_PERMISSION_DENIED"), "{error:?}");

    let journal = bench
        .store
        .audit_list(AuditListParams {
            action: Some("definition.publish".into()),
            ..Default::default()
        })
        .await
        .expect("journal");
    let failures: Vec<(String, String)> = journal
        .items
        .iter()
        .filter_map(|item| {
            let event = item.event.clone().into_json_value();
            (event["outcome"] == "failure").then(|| {
                (
                    event["details"]["code"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    event["details"]["file"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                )
            })
        })
        .collect();
    let codes: Vec<&str> = failures.iter().map(|(code, _)| code.as_str()).collect();
    assert!(
        codes.contains(&"CONNECT_DEFINITION_INVALID"),
        "{failures:?}"
    );
    assert!(
        failures.contains(&(
            "CONNECT_DEFINITION_FORBIDDEN_STATEMENT".into(),
            "functions/test_echo.surql".into()
        )),
        "{failures:?}"
    );
    assert!(
        failures.contains(&("CONNECT_PACKAGE_INVALID".into(), "notes.txt".into())),
        "{failures:?}"
    );
    // Aucun contenu de paquet dans le journal
    for item in &journal.items {
        assert!(!item
            .event
            .clone()
            .into_json_value()
            .to_string()
            .contains("fn::connect_op"));
    }
}

#[tokio::test]
async fn removed_operation_functions_disappear() {
    let bench = bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());
    installer
        .install_release(&TEST_ECHO)
        .await
        .expect("installation");
    // Version 0.2.0 réduite à l'opération ping : les fonctions propres de message_send et
    // changes_list sont retirées dans la même transaction
    let mut files = echo_version("0.2.0");
    let mut header: serde_json::Value =
        serde_json::from_str(&files["connector.json"]).expect("en-tête");
    header["triggers"] = serde_json::json!([]);
    files.insert("connector.json".into(), header.to_string());
    let mut service: serde_json::Value =
        serde_json::from_str(&files["services/echo.json"]).expect("service");
    let ping = service["operations"][0].clone();
    service["operations"] = serde_json::json!([ping]);
    files.insert("services/echo.json".into(), service.to_string());
    let source = &files["functions/test_echo.surql"];
    let start = source
        .find("-- message_send : écriture")
        .and_then(|at| source[..at].rfind("-- ----"))
        .expect("message_send");
    files.insert(
        "functions/test_echo.surql".into(),
        source[..start].to_string(),
    );
    let installed = installer
        .publish(
            &ConnectStore::new(
                person(&bench.client, "auteur", &["connect.definition.publish"]).await,
            ),
            files,
        )
        .await
        .expect("installation réduite");
    assert_eq!(installed.action, InstallAction::Install);
    assert_eq!(
        own_functions(&bench.client).await,
        vec!["connect_op_test_echo_v0_ping_response".to_string()]
    );
    let operations: i64 = value(
        &bench.client,
        "RETURN count(SELECT id FROM connect_operation WHERE version = '0.2.0' AND installed_at IS NOT NONE);",
    )
    .await;
    assert_eq!(operations, 1);
}
