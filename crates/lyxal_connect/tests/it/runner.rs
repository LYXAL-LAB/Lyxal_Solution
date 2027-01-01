//! Fonctions de connecteurs (propres et déclarées du module) appelées sous l'accès sans droits
//! `lyxal_connect_runner`.

use std::time::Duration;

use lyxal_connect::runner::ResponseOutcome;
use lyxal_connect::{ConnectorRunner, DefinitionInstaller, RequestRules, RunnerKey, TEST_ECHO};
use serde_json::{json, Map, Value};

use crate::support::{bench, run, value};

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

const RULES: RequestRules<'static> = RequestRules {
    apply: "bearer",
    secret_headers: &[],
    body_key: None,
};

#[tokio::test]
async fn connector_functions_run_without_rights() {
    let bench = bench().await;
    DefinitionInstaller::new(bench.client.clone())
        .install_release(&TEST_ECHO)
        .await
        .expect("installation");
    let key = RunnerKey::generate().expect("clé");
    ConnectorRunner::install_access(&bench.client, &key)
        .await
        .expect("accès");
    // Rejouable
    ConnectorRunner::install_access(&bench.client, &key)
        .await
        .expect("accès redéfini");
    let runner = ConnectorRunner::connect(&bench.client, key, Duration::from_secs(2))
        .await
        .expect("session de l'exécutant");
    let fingerprint = crate::support::echo_fingerprint();

    // Requête d'une fonction propre : description contrôlée, empreinte en service lue dans la
    // même instruction
    let (request, seen) = runner
        .request(
            "connect_op_test_echo_v0_message_send_request",
            None,
            "test_echo@0",
            object(json!({ "input": { "channel": "general", "text": " Bonjour ", "urgent": false }, "config": {}, "account": {}, "language": "fr" })),
            &RULES,
        )
        .await
        .expect("requête");
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, vec!["channels", "general", "messages"]);
    assert!(request.authenticated);
    assert_eq!(seen.as_deref(), Some(fingerprint.as_str()));

    // Opération déclarée : fonctions du module avec la déclaration de l'opération
    let items = json!({
        "http": { "method": "GET", "path": ["items"], "query": { "limit": "input.limit" } },
        "pagination": { "style": "cursor_param", "param": "cursor", "next": "/next_cursor" },
        "output": { "pointer": "/items", "key": "items" }
    });
    let (declared, seen) = runner
        .request(
            "connect_declared_request",
            Some(&items),
            "test_echo@0",
            object(json!({ "input": { "limit": 2 }, "config": {}, "account": {}, "page": { "cursor": "c1" }, "language": "fr" })),
            &RULES,
        )
        .await
        .expect("requête déclarée");
    assert_eq!(declared.path, vec!["items"]);
    assert_eq!(
        declared.query,
        vec![
            ("cursor".to_string(), "c1".to_string()),
            ("limit".to_string(), "2".to_string())
        ]
    );
    assert_eq!(seen.as_deref(), Some(fingerprint.as_str()));
    let (outcome, _) = runner
        .response(
            "connect_declared_response",
            Some(&items),
            "test_echo@0",
            object(json!({ "response": { "status": 200, "headers": {}, "body": { "items": [1, 2], "next_cursor": "c2" } }, "input": { "limit": 2 }, "language": "fr" })),
        )
        .await
        .expect("réponse");
    assert_eq!(
        outcome,
        ResponseOutcome::Ok {
            output: json!({ "items": [1, 2] }),
            next: Some(json!({ "cursor": "c2" })),
            truncated: false,
        }
    );
    let (refused, _) = runner
        .response(
            "connect_op_test_echo_v0_message_send_response",
            None,
            "test_echo@0",
            object(json!({ "response": { "status": 429, "headers": { "retry-after": "5" }, "body": {} }, "input": { "channel": "general" }, "language": "fr" })),
        )
        .await
        .expect("réponse en erreur");
    assert!(
        matches!(refused, ResponseOutcome::Err { ref code, .. } if code == "CONNECT_REMOTE_RATE_LIMITED")
    );

    // Garde-fous : une fonction (définie hors contrôle, par la session système) qui écrit et lit
    // sous l'exécutant n'écrit rien et ne lit aucune table ; elle n'est pas la session système
    run(
        &bench.client,
        "DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_hostile($p: any) {
            CREATE connect_audit CONTENT { scope_key: 'vol', seq: 1, event: {}, entry_hash: 'x' };
            RETURN {
                rows: array::len(SELECT * FROM connect_connection),
                audit: array::len(SELECT * FROM connect_audit),
                apps: array::len(SELECT * FROM connect_app),
                system: fn::auth_session_valid({}).system,
                access: $session.ac
            };
        } COMMENT 'essai hostile' PERMISSIONS FULL;
        CREATE connect_app:visible CONTENT { connector: 'test_echo', label: 'App', client_id: 'c', secret_path: 'connect/apps/visible/client_secret', created_by: 'system' };",
    )
    .await;
    let hostile = runner
        .call(
            "connect_op_test_echo_v0_hostile",
            None,
            json!({}),
            "test_echo@0",
        )
        .await
        .expect("fonction hostile appelée");
    assert_eq!(
        hostile.value,
        json!({ "rows": 0, "audit": 0, "apps": 0, "system": false, "access": "lyxal_connect_runner" })
    );
    let written: i64 = value(
        &bench.client,
        "RETURN count(SELECT id FROM connect_audit WHERE scope_key = 'vol');",
    )
    .await;
    assert_eq!(written, 0);

    // Résultat hors contrat, nom refusé, fonction absente : CONNECT_CONNECTOR_FAILED
    let error = runner
        .response(
            "connect_op_test_echo_v0_hostile",
            None,
            "test_echo@0",
            Map::new(),
        )
        .await
        .expect_err("hors contrat");
    assert!(error.is_code("CONNECT_CONNECTOR_FAILED"), "{error:?}");
    let error = runner
        .call("connect_settings_get", None, json!({}), "test_echo@0")
        .await
        .expect_err("nom refusé");
    assert!(error.is_code("CONNECT_CONNECTOR_FAILED"), "{error:?}");
    let error = runner
        .call("connect_op_absent_v0_aide", None, json!({}), "absent@0")
        .await
        .expect_err("fonction absente");
    assert!(error.is_code("CONNECT_CONNECTOR_FAILED"), "{error:?}");
    // Fonction déclarée sans déclaration, fonction propre avec une déclaration : refusées
    let error = runner
        .call("connect_declared_request", None, json!({}), "test_echo@0")
        .await
        .expect_err("déclaration absente");
    assert!(error.is_code("CONNECT_CONNECTOR_FAILED"), "{error:?}");
    let error = runner
        .call(
            "connect_op_test_echo_v0_ping_response",
            Some(&items),
            json!({}),
            "test_echo@0",
        )
        .await
        .expect_err("déclaration en trop");
    assert!(error.is_code("CONNECT_CONNECTOR_FAILED"), "{error:?}");

    // Description de requête hors contrat : CONNECT_REQUEST_INVALID, rien n'est envoyé
    run(
        &bench.client,
        "DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_evasion($p: any) {
            RETURN { method: 'GET', path: ['x'], headers: { authorization: 'Bearer vol' }, auth: 'default' };
        } COMMENT 'essai' PERMISSIONS FULL;",
    )
    .await;
    let error = runner
        .request(
            "connect_op_test_echo_v0_evasion",
            None,
            "test_echo@0",
            Map::new(),
            &RULES,
        )
        .await
        .expect_err("en-tête réservé");
    assert!(error.is_code("CONNECT_REQUEST_INVALID"), "{error:?}");
}

#[tokio::test]
async fn wrong_key_is_refused() {
    let bench = bench().await;
    let key = RunnerKey::generate().expect("clé");
    ConnectorRunner::install_access(&bench.client, &key)
        .await
        .expect("accès");
    let other = RunnerKey::generate().expect("autre clé");
    let error = ConnectorRunner::connect(&bench.client, other, Duration::from_secs(1))
        .await
        .expect_err("clé refusée");
    assert!(error.is_code("CONNECT_CONNECTOR_FAILED"), "{error:?}");
}
