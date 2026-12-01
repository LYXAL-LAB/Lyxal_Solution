use super::*;
use std::path::PathBuf;

fn fixtures(folder: &str) -> Vec<(String, String)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(folder);
    let mut files: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("dossier des fichiers d'essai")
        .map(|entry| {
            let path = entry.expect("entrée").path();
            (
                path.file_name().expect("nom").to_string_lossy().to_string(),
                std::fs::read_to_string(&path).expect("lecture"),
            )
        })
        .collect();
    files.sort();
    files
}

fn expected_rule(text: &str) -> String {
    text.lines()
        .find_map(|line| line.strip_prefix("-- refus attendu : "))
        .expect("ligne « refus attendu »")
        .trim()
        .to_string()
}

/// Fonctions propres du connecteur d'essai (`connectors/test_echo/functions/test_echo.surql`).
fn test_echo_functions() -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("connectors/test_echo/functions/test_echo.surql"),
    )
    .expect("fonctions de test_echo")
}

#[test]
fn test_echo_functions_are_accepted() {
    let functions = ConnectorChecker::new()
        .check_functions(&test_echo_functions(), "test_echo", 0)
        .expect("test_echo accepté");
    assert_eq!(
        functions,
        vec![
            "connect_op_test_echo_v0_changes_list_request",
            "connect_op_test_echo_v0_changes_list_response",
            "connect_op_test_echo_v0_message_send_request",
            "connect_op_test_echo_v0_message_send_response",
            "connect_op_test_echo_v0_ping_response",
        ]
    );
}

#[test]
fn every_refused_fixture_is_refused_with_its_rule() {
    let checker = ConnectorChecker::new();
    let files = fixtures("connectors_refused");
    assert!(files.len() >= 20, "fichiers refusés : {}", files.len());
    for (name, text) in files {
        let rule = expected_rule(&text);
        let violations = checker
            .check_functions(&text, "essai", 0)
            .expect_err(&format!("{name} aurait dû être refusé"));
        assert!(
            violations.iter().any(|v| v.rule == rule),
            "{name} : règle {rule} attendue, trouvé {violations:?}"
        );
    }
}

#[test]
fn hidden_keywords_are_accepted() {
    let checker = ConnectorChecker::new();
    for (name, text) in fixtures("connectors_accepted") {
        let functions = checker
            .check_functions(&text, "essai", 0)
            .unwrap_or_else(|v| panic!("{name} refusé : {v:?}"));
        assert_eq!(functions.len(), 3, "{name}");
    }
}

#[test]
fn prefix_rules() {
    let checker = ConnectorChecker::new();
    let source = test_echo_functions();
    // Autre connecteur ou autre majeure : fonctions hors du préfixe
    let other = checker
        .check_functions(&source, "autre", 0)
        .expect_err("refusé");
    assert!(other.iter().any(|v| v.rule == "prefix"), "{other:?}");
    let major = checker
        .check_functions(&source, "test_echo", 1)
        .expect_err("refusé");
    assert!(major.iter().any(|v| v.rule == "prefix"), "{major:?}");
}

#[test]
fn syntax_and_size_rules() {
    let checker = ConnectorChecker::new();
    let open = checker
        .check_functions(
            "DEFINE FUNCTION OVERWRITE fn::connect_op_x_v0_aide() { RETURN \"ouvert",
            "x",
            0,
        )
        .expect_err("refusé");
    assert_eq!(open[0].rule, "syntax");
    let big = "-- ".to_string() + &"x".repeat(MAX_FILE_BYTES);
    assert_eq!(
        checker.check_functions(&big, "x", 0).expect_err("refusé")[0].rule,
        "size"
    );
    let long_body = format!(
        "{}\nDEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_long() {{\n{}    RETURN 1;\n}} COMMENT \"long\";\n",
        test_echo_functions(),
        "    LET $x = 1;\n".repeat(MAX_FUNCTION_LINES + 1)
    );
    let refused = checker
        .check_functions(&long_body, "test_echo", 0)
        .expect_err("refusé");
    assert!(refused.iter().any(|v| v.rule == "size"), "{refused:?}");
}

#[test]
fn allowed_and_denied_paths() {
    let checker = ConnectorChecker::new();
    let own = "connect_op_essai_v0_";
    for path in [
        "string::trim",
        "array::map",
        "type::is_string",
        "encoding::base64::encode",
        "parse::url::host",
        "fn::result_ok",
        "fn::error_result",
        "fn::validation_email",
        "fn::sanitize_trim",
        "fn::connect_op_essai_v0_aide",
    ] {
        assert!(
            checker.path_allowed(path, own),
            "{path} devrait être permis"
        );
    }
    for path in [
        "http::get",
        "record::exists",
        "session::ns",
        "search::score",
        "rand::uuid",
        "crypto::sha256",
        "type::record",
        "type::thing",
        "fn::auth_has_permission",
        "fn::connect_settings_get",
        "fn::validation_exists",
        "fn::validation_unique",
        // Fabriquent un enregistrement : un accès à un champ lirait la ligne en base
        "fn::validation_record",
        "fn::validation_surql_record_string",
        "fn::validation_record_id",
        "fn::connect_op_autre_v0_x",
        "encoding::cbor::decode",
    ] {
        assert!(
            !checker.path_allowed(path, own),
            "{path} devrait être refusé"
        );
    }
    assert!(checker.core_allowlist().count() > 300);
}

#[test]
fn record_literal_needs_glued_colon() {
    let checker = ConnectorChecker::new();
    let source = test_echo_functions().replacen(
        "path: [\"lists\", $p.input.list, \"changes\"],",
        "path: [\"lists\", <string> user:root, \"changes\"],",
        1,
    );
    let refused = checker
        .check_functions(&source, "test_echo", 0)
        .expect_err("refusé");
    assert!(
        refused.iter().any(|v| v.rule == "record_literal"),
        "{refused:?}"
    );
}
