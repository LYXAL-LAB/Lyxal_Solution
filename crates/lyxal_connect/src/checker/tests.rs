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

#[test]
fn test_echo_is_accepted() {
    let checked = ConnectorChecker::new()
        .check(crate::TEST_ECHO.source, Some("test_echo"))
        .expect("test_echo accepté");
    assert_eq!(checked.id, "test_echo");
    assert_eq!(checked.version, "0.1.0");
    assert_eq!(checked.major, 0);
    assert_eq!(checked.functions.len(), 7);
    assert_eq!(
        checked.definition_function(),
        "connect_op_test_echo_v0_definition"
    );
    assert!(checked
        .functions
        .contains(&"connect_op_test_echo_v0_items_list_response".to_string()));
}

#[test]
fn every_refused_fixture_is_refused_with_its_rule() {
    let checker = ConnectorChecker::new();
    let files = fixtures("connectors_refused");
    assert!(files.len() >= 20, "fichiers refusés : {}", files.len());
    for (name, text) in files {
        let rule = expected_rule(&text);
        let violations = checker
            .check(&text, Some("essai"))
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
        let checked = checker
            .check(&text, Some("essai"))
            .unwrap_or_else(|v| panic!("{name} refusé : {v:?}"));
        assert_eq!(checked.functions.len(), 3, "{name}");
    }
}

#[test]
fn identity_rules() {
    let checker = ConnectorChecker::new();
    let source = crate::TEST_ECHO.source;
    // Nom du fichier différent de l'identifiant des données
    let wrong = checker.check(source, Some("autre")).expect_err("refusé");
    assert!(wrong.iter().any(|v| v.rule == "prefix"), "{wrong:?}");
    // Sans fonction de données
    let without = source.replace(
        "fn::connect_op_test_echo_v0_definition()",
        "fn::connect_op_test_echo_v0_donnees()",
    );
    let refused = checker.check(&without, None).expect_err("refusé");
    assert!(
        refused.iter().any(|v| v.rule == "definition"),
        "{refused:?}"
    );
    // Version non numérique
    let version = source.replacen("version: \"0.1.0\"", "version: \"0.1\"", 1);
    let refused = checker.check(&version, None).expect_err("refusé");
    assert!(
        refused.iter().any(|v| v.rule == "definition"),
        "{refused:?}"
    );
    // Majeure différente du préfixe des fonctions
    let major = source.replacen("version: \"0.1.0\"", "version: \"1.0.0\"", 1);
    let refused = checker.check(&major, None).expect_err("refusé");
    assert!(refused.iter().any(|v| v.rule == "prefix"), "{refused:?}");
}

#[test]
fn syntax_and_size_rules() {
    let checker = ConnectorChecker::new();
    let open = checker
        .check(
            "DEFINE FUNCTION OVERWRITE fn::connect_op_x_v0_definition() { RETURN \"ouvert",
            None,
        )
        .expect_err("refusé");
    assert_eq!(open[0].rule, "syntax");
    let big = "-- ".to_string() + &"x".repeat(MAX_FILE_BYTES);
    assert_eq!(
        checker.check(&big, None).expect_err("refusé")[0].rule,
        "size"
    );
    let long_body = format!(
        "{}\nDEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_long() {{\n{}    RETURN 1;\n}} COMMENT \"long\";\n",
        crate::TEST_ECHO.source,
        "    LET $x = 1;\n".repeat(MAX_FUNCTION_LINES + 1)
    );
    let refused = checker.check(&long_body, None).expect_err("refusé");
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
    let source = crate::TEST_ECHO.source.replacen(
        "RETURN {\n        method: \"GET\",\n        path: [\"ping\"],",
        "RETURN {\n        method: \"GET\",\n        path: [\"ping\", <string> user:root],",
        1,
    );
    let refused = checker.check(&source, None).expect_err("refusé");
    assert!(
        refused.iter().any(|v| v.rule == "record_literal"),
        "{refused:?}"
    );
}
