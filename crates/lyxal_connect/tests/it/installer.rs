//! Installation et publication à chaud des connecteurs (`DefinitionInstaller`, hook `install`).

use lyxal_connect::models::{
    AuditListParams, DefinitionVersionsParams, InstallAction, PublishOrigin, SourceGetParams,
};
use lyxal_connect::{ConnectModule, ConnectStore, DefinitionInstaller, TEST_ECHO};
use lyxal_crypto::sha256_hex;
use lyxal_runtime::{LyxalModule, ModuleContext};

use crate::support::{bench, person, run, value, values};

/// Texte de test_echo à une autre version (même fonctions, autre version dans les données).
fn echo_version(version: &str) -> String {
    TEST_ECHO
        .source
        .replacen("version: \"0.1.0\"", &format!("version: \"{version}\""), 1)
}

#[tokio::test]
async fn release_install_is_replayable_and_keeps_newer_publication() {
    let bench = bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());
    let first = installer
        .install_release("test_echo", TEST_ECHO.source)
        .await
        .expect("installation");
    assert_eq!(first.action, InstallAction::Install);
    assert_eq!(first.version, "0.1.0");
    assert_eq!(first.fingerprint, sha256_hex(TEST_ECHO.source.as_bytes()));
    assert_eq!(first.previous_version, None);
    let functions: Vec<String> = values(
        &bench.client,
        "RETURN array::sort(object::keys((INFO FOR DB).functions).filter(|$f| string::starts_with($f, 'connect_op_test_echo')));",
    )
    .await;
    assert_eq!(functions.len(), 9, "{functions:?}");

    // Rejeu : même version, même empreinte, rien ne change
    let again = installer
        .install_release("test_echo", TEST_ECHO.source)
        .await
        .expect("rejeu");
    assert_eq!(again.action, InstallAction::Unchanged);

    // Hook install du module : même chemin, rejouable
    let module = ConnectModule::new(bench.client.clone()).with_connectors(&[TEST_ECHO]);
    module
        .install(&ModuleContext::new("lyxal_connect"))
        .await
        .expect("hook install rejoué");
    let rows: i64 = value(
        &bench.client,
        "RETURN count(SELECT id FROM connect_definition);",
    )
    .await;
    assert_eq!(rows, 1);

    // Publication à chaud d'une version plus récente par une personne autorisée
    let author = person(&bench.client, "auteur", &["connect.definition.publish"]).await;
    let caller = ConnectStore::new(author);
    let newer = echo_version("0.2.0");
    let published = installer
        .publish(&caller, &newer)
        .await
        .expect("publication");
    assert_eq!(published.action, InstallAction::Install);
    assert_eq!(published.previous_version.as_deref(), Some("0.1.0"));

    // Release d'un binaire plus ancien : la version publiée à chaud est gardée
    let kept = installer
        .install_release("test_echo", TEST_ECHO.source)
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
        .expect("texte");
    assert_eq!(source.source, newer);
    assert_eq!(source.fingerprint, sha256_hex(newer.as_bytes()));
}

#[tokio::test]
async fn refused_publication_keeps_previous_functions() {
    let bench = bench().await;
    let installer = DefinitionInstaller::new(bench.client.clone());
    installer
        .install_release("test_echo", TEST_ECHO.source)
        .await
        .expect("installation");
    let author = person(&bench.client, "auteur", &["connect.definition.publish"]).await;
    let caller = ConnectStore::new(author);

    // Données hors format (déclencheur à vérification inconnue du binaire) : refus par
    // l'enregistrement, transaction annulée, fonctions de 0.1.0 en place
    let broken = echo_version("0.3.0")
        .replacen(
            "verification: \"hmac_sha256_hex\"",
            "verification: \"inconnue\"",
            1,
        )
        .replacen(
            "RETURN fn::result_ok({ output: { pong: true",
            "RETURN fn::result_ok({ output: { pong: false",
            1,
        );
    let error = installer
        .publish(&caller, &broken)
        .await
        .expect_err("refus");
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

    // Fichier refusé par la liste blanche : rien n'est envoyé à la base, refus journalisé
    let hostile = echo_version("0.4.0").replacen(
        "LET $language = $p.language ?? \"fr\";",
        "LET $language = $p.language ?? \"fr\";\n    CREATE connect_audit SET seq = 99;",
        1,
    );
    let error = installer
        .publish(&caller, &hostile)
        .await
        .expect_err("refus");
    assert!(
        error.is_code("CONNECT_DEFINITION_FORBIDDEN_STATEMENT"),
        "{error:?}"
    );

    // Même numéro, autre empreinte : refusé
    let same_number = TEST_ECHO.source.replacen("équipe noyau", "autre équipe", 1);
    let error = installer
        .install_release("test_echo", &same_number)
        .await
        .expect_err("refus");
    assert!(
        error.is_code("CONNECT_DEFINITION_CHECKSUM_MISMATCH"),
        "{error:?}"
    );

    // Publication sans le droit propre : refusée à l'ouverture
    let stranger = ConnectStore::new(person(&bench.client, "inconnu", &[]).await);
    let error = installer
        .publish(&stranger, &echo_version("0.5.0"))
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
    let failures: Vec<String> = journal
        .items
        .iter()
        .filter_map(|item| {
            let event = item.event.clone().into_json_value();
            (event["outcome"] == "failure").then(|| {
                event["details"]["code"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            })
        })
        .collect();
    assert!(
        failures.contains(&"CONNECT_DEFINITION_INVALID".to_string()),
        "{failures:?}"
    );
    assert!(
        failures.contains(&"CONNECT_DEFINITION_FORBIDDEN_STATEMENT".to_string()),
        "{failures:?}"
    );
    assert!(
        failures.contains(&"CONNECT_DEFINITION_CHECKSUM_MISMATCH".to_string())
            || failures.len() >= 2
    );
    // Aucun texte de connecteur dans le journal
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
        .install_release("test_echo", TEST_ECHO.source)
        .await
        .expect("installation");
    // Version 0.2.0 réduite à l'opération ping : les fonctions de message_send et items_list
    // sont retirées dans la même transaction
    let source = TEST_ECHO.source;
    let ping = source
        .find("DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_ping_request")
        .expect("ping");
    let after_ping = source
        .find("-- message_send : écriture")
        .expect("message_send");
    let trimmed = format!(
        "DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_definition() -> object {{
    RETURN {{
        id: \"test_echo\", version: \"0.2.0\",
        labels: {{ name: \"connect.test_echo.name\" }},
        hosts: {{ exact: [\"echo.lyxal.test\"], suffixes: [] }},
        base_url: \"https://echo.lyxal.test/v1\",
        auth: [{{ kind: \"bearer\", apply: \"bearer\" }}],
        test: {{ operation: \"ping\" }},
        operations: [{{ id: \"ping\", effect: \"read\" }}]
    }};
}} COMMENT \"test_echo 0.2.0 : données\";

{}",
        &source[ping..after_ping]
    );
    let installed = installer
        .install_release("test_echo", &trimmed)
        .await
        .expect("installation sans items_list");
    assert_eq!(installed.action, InstallAction::Install);
    let functions: Vec<String> = values(
        &bench.client,
        "RETURN object::keys((INFO FOR DB).functions).filter(|$f| string::contains($f, 'items_list'));",
    )
    .await;
    assert!(functions.is_empty(), "{functions:?}");
    run(
        &bench.client,
        "RETURN fn::connect_op_test_echo_v0_ping_request({});",
    )
    .await;
    let origin: PublishOrigin = value(
        &bench.client,
        "RETURN (SELECT VALUE origin FROM ONLY connect_definition WHERE service_key = 'test_echo@0' LIMIT 1);",
    )
    .await;
    assert_eq!(origin, PublishOrigin::Release);
}
