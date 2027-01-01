use super::*;
use crate::module::{
    RELEASE_CONNECTORS, TEST_AUTH, TEST_DISCOVERY, TEST_ECHO, TEST_GRAPHQL, TEST_OPENAPI,
    TEST_REGION, TEST_SHOP, TEST_STONE,
};

fn echo_files() -> BTreeMap<String, String> {
    files_from_bundle(TEST_ECHO.bundle).expect("liasse de test_echo")
}

fn refused(files: BTreeMap<String, String>) -> Vec<Violation> {
    ConnectorPackage::check(files, Some("test_echo")).expect_err("paquet refusé")
}

fn has(violations: &[Violation], rule: &str, detail: &str) -> bool {
    violations
        .iter()
        .any(|v| v.rule == rule && v.detail.contains(detail))
}

fn edit_service(files: &mut BTreeMap<String, String>, edit: impl FnOnce(&mut Value)) {
    let mut service: Value =
        serde_json::from_str(&files["services/echo.json"]).expect("services/echo.json");
    edit(&mut service);
    files.insert(
        "services/echo.json".into(),
        serde_json::to_string(&service).expect("JSON"),
    );
}

#[test]
fn embedded_packages_are_accepted() {
    for package in RELEASE_CONNECTORS.iter().chain([
        &TEST_ECHO,
        &TEST_SHOP,
        &TEST_REGION,
        &TEST_OPENAPI,
        &TEST_GRAPHQL,
        &TEST_DISCOVERY,
        &TEST_STONE,
    ]) {
        let checked =
            ConnectorPackage::from_bundle(package.bundle, Some(package.id)).expect(package.id);
        assert_eq!(checked.id, package.id);
        // Pré-production : versions 0.y.z, montées par la régénération
        assert!(checked.version.starts_with("0."), "{}", package.id);
        assert_eq!(checked.fingerprint.len(), 64);
    }
    // Fichiers de la chaîne de génération : hors de la liasse, refusés dans un paquet publié
    let generated = files_from_bundle(TEST_OPENAPI.bundle).expect("liasse de test_openapi");
    assert!(generated.contains_key("services/clients.json"));
    assert!(GENERATION_FILES
        .iter()
        .all(|file| !generated.contains_key(*file)));
    let mut published = generated;
    published.insert("coverage.md".into(), "# Couverture".into());
    let refused = ConnectorPackage::check(published, None).expect_err("coverage.md refusé");
    assert!(has(&refused, "layout", "disposition"));
    let echo = ConnectorPackage::check(echo_files(), Some("test_echo")).expect("test_echo");
    assert_eq!(echo.services, vec!["echo"]);
    assert_eq!(echo.operations.len(), 16);
    assert!(echo.operations.iter().all(|op| op["service"] == "echo"));
    assert_eq!(echo.summaries()[0]["id"], "ping");
    assert_eq!(echo.profiles()[3]["inputs"], json!(["cursor", "list"]));
    assert!(echo
        .surql()
        .contains("fn::connect_op_test_echo_v0_changes_list_request"));
}

#[test]
fn the_fingerprint_follows_every_file_and_the_bundle_round_trips() {
    let files = echo_files();
    let first = fingerprint(&files);
    let mut changed = files.clone();
    changed.insert(
        "functions/test_echo.surql".into(),
        format!("{}\n-- commentaire\n", files["functions/test_echo.surql"]),
    );
    assert_ne!(fingerprint(&changed), first);
    let package = ConnectorPackage::check(files.clone(), None).expect("paquet");
    assert_eq!(files_from_bundle(&package.bundle()).expect("liasse"), files);
    assert_eq!(
        files_from_bundle_base64(&package.bundle_base64()).expect("liasse"),
        files
    );
    assert!(files_from_bundle(b"pas une liasse").is_err());
}

#[test]
fn layout_rules() {
    let mut extra = echo_files();
    extra.insert("README.md".into(), "texte".into());
    assert!(has(&refused(extra), "layout", "disposition"));
    let mut missing = echo_files();
    missing.remove("services/echo.json");
    assert!(has(&refused(missing), "layout", "services/echo.json"));
    let mut undeclared = echo_files();
    undeclared.insert("services/autre.json".into(), "{\"operations\":[]}".into());
    assert!(has(&refused(undeclared), "layout", "service absent"));
    let mut header = echo_files();
    header.remove("connector.json");
    assert!(has(&refused(header), "layout", "absent"));
    assert!(has(
        &ConnectorPackage::check(echo_files(), Some("autre")).expect_err("refusé"),
        "declaration",
        "répertoire"
    ));
}

#[test]
fn closed_json_rules() {
    let mut unknown = echo_files();
    let header = unknown["connector.json"].replacen("\"id\":", "\"inconnu\": 1, \"id\":", 1);
    unknown.insert("connector.json".into(), header);
    let violations = refused(unknown);
    assert!(
        violations
            .iter()
            .any(|v| v.rule == "json" && v.file == "connector.json"),
        "{violations:?}"
    );
    let mut field = echo_files();
    edit_service(&mut field, |s| {
        s["operations"][0]["output_example"] = json!({})
    });
    assert!(refused(field).iter().any(|v| v.rule == "json"));
}

#[test]
fn declaration_rules() {
    let check = |edit: &dyn Fn(&mut Value), detail: &str| {
        let mut files = echo_files();
        edit_service(&mut files, |s| edit(s));
        let violations = refused(files);
        assert!(
            has(&violations, "declaration", detail),
            "{detail} : {violations:?}"
        );
    };
    // items_list : opération déclarée
    check(
        &|s| s["operations"][2]["http"]["method"] = json!("TRACE"),
        "method",
    );
    check(
        &|s| s["operations"][2]["http"]["headers"] = json!({ "authorization": "input.x" }),
        "en-tête refusé",
    );
    check(
        &|s| s["operations"][2]["pagination"]["style"] = json!("magique"),
        "pagination.style",
    );
    // Adresse de base propre à l'opération : hôte déclaré, HTTPS, sans étiquette ni paramètre
    for refused_base in [
        "https://autre.lyxal.test/v1",
        "http://echo.lyxal.test/v2",
        "https://echo.lyxal.test/{version}",
        "https://echo.lyxal.test/v2?cle=1",
        "https://jean@echo.lyxal.test/v2",
        "https://echo.lyxal.test:8443/v2",
    ] {
        check(
            &|s| s["operations"][2]["http"]["base_url"] = json!(refused_base),
            "http.base_url",
        );
    }
    let mut files = echo_files();
    edit_service(&mut files, |s| {
        s["operations"][2]["http"]["base_url"] = json!("https://ECHO.lyxal.test/v2");
    });
    ConnectorPackage::check(files, Some("test_echo")).expect("adresse de base d'un hôte déclaré");
    check(
        &|s| s["operations"][2]["pagination"] = json!({ "style": "cursor_param", "next": "/x" }),
        "pagination.param",
    );
    check(
        &|s| s["operations"][2]["errors"] = json!({ "style": "json_pointer" }),
        "errors.code",
    );
    check(
        &|s| s["operations"][2]["output"]["pointer"] = json!("data"),
        "output",
    );
    // Curseur d'un en-tête de réponse : cursor_param seulement, à la place de next, jamais un en-tête
    // qui porte un secret
    for refused_header in [
        json!({ "style": "cursor_param", "param": "cursor", "next": "/next_cursor", "next_header": "x-cursor-next" }),
        json!({ "style": "page_token", "param": "cursor", "next_header": "x-cursor-next" }),
        json!({ "style": "cursor_param", "param": "cursor", "next_header": "X-Cursor-Next" }),
        json!({ "style": "cursor_param", "param": "cursor", "next_header": "set-cookie" }),
        json!({ "style": "cursor_param", "param": "cursor", "next_header": "authorization" }),
        json!({ "style": "cursor_param", "param": "cursor", "next_header": "x-access-token" }),
    ] {
        check(
            &|s| s["operations"][2]["pagination"] = refused_header.clone(),
            "pagination.next_header",
        );
    }
    // Total d'une liste : numéro de page ou décalage seulement, taille d'une page connue
    check(
        &|s| s["operations"][2]["pagination"]["total"] = json!("/total"),
        "pagination.total",
    );
    for refused_total in [
        json!({ "style": "page_number", "param": "page", "size": 20, "total": "total" }),
        json!({ "style": "page_number", "param": "page", "size": 20, "total": "" }),
        json!({ "style": "page_number", "param": "page", "size": "input.cursor", "total": "/total" }),
        json!({ "style": "page_number", "param": "page", "size": "input.absent", "total": "/total" }),
    ] {
        check(
            &|s| s["operations"][2]["pagination"] = refused_total.clone(),
            "pagination.total",
        );
    }
    for accepted in [
        json!({ "style": "cursor_param", "param": "cursor", "next_header": "x-cursor-next" }),
        json!({ "style": "page_number", "param": "page", "size": 20, "total": "/meta/total" }),
        json!({ "style": "offset_limit", "param": "offset", "size": "input.cursor", "total": "/total" }),
        json!({ "style": "offset_limit", "param": "offset", "size": 20, "total": "/total", "step_by_size": true }),
        json!({ "style": "cursor_param", "param": "cursor", "next": "/next_cursor", "stop_on_empty": true, "items": "/items" }),
        json!({ "style": "next_url", "next": "/paging/next", "stop_on_empty": true, "items": "/items" }),
        json!({ "style": "cursor_param", "param": "cursor", "next": "/version/max", "increasing": true, "items": "/items" }),
    ] {
        let mut files = echo_files();
        edit_service(&mut files, |s| {
            s["operations"][2]["pagination"] = accepted.clone();
        });
        ConnectorPackage::check(files, Some("test_echo")).expect("pagination acceptée");
    }
    for (size_field, accepted) in [
        (
            json!({ "pipeline": [{ "rule": "is_int" }], "default": 20 }),
            true,
        ),
        (
            json!({ "pipeline": [{ "rule": "is_int" }], "required": true }),
            true,
        ),
        (json!({ "pipeline": [{ "rule": "is_int" }] }), false),
    ] {
        let mut files = echo_files();
        edit_service(&mut files, |s| {
            s["operations"][2]["input"]["fields"]["page_size"] = size_field.clone();
            s["operations"][2]["pagination"] = json!({ "style": "page_number", "param": "page", "size": "input.page_size", "total": "/total" });
        });
        let outcome = ConnectorPackage::check(files, Some("test_echo"));
        assert_eq!(outcome.is_ok(), accepted, "{size_field}");
    }
    // Décalage qui avance de la taille demandée : total déclaré et taille connue
    for (refused_step, reason) in [
        (
            json!({ "style": "offset_limit", "param": "offset", "size": 20, "step_by_size": true }),
            "pagination.step_by_size",
        ),
        (
            json!({ "style": "page_number", "param": "page", "size": 20, "total": "/total", "step_by_size": true }),
            "pagination.step_by_size",
        ),
        (
            json!({ "style": "offset_limit", "param": "offset", "total": "/total", "step_by_size": true }),
            "taille connue attendue",
        ),
    ] {
        check(
            &|s| s["operations"][2]["pagination"] = refused_step.clone(),
            reason,
        );
    }
    // Borne qui doit avancer : pointeur de cursor_param, sans fin par page vide
    for refused_increase in [
        json!({ "style": "page_token", "param": "cursor", "next": "/version/max", "increasing": true }),
        json!({ "style": "cursor_param", "param": "cursor", "next_header": "x-cursor-next", "increasing": true }),
        json!({ "style": "cursor_param", "param": "cursor", "next": "/version/max", "stop_on_empty": true, "increasing": true }),
    ] {
        check(
            &|s| s["operations"][2]["pagination"] = refused_increase.clone(),
            "pagination.increasing",
        );
    }
    // Page suivante posée dans le corps : champ ou variable GraphQL lié à une entrée (lot F8)
    let body = json!({ "json": { "page": "input.page_size", "text": "fixe" } });
    let graphql = json!({ "graphql": { "query": "query L($page: Int, $pages: Int) { l(page: $page) }",
                                       "variables": { "page": "input.page_size", "pages": "input.page_size", "autre": "input.page_size" } } });
    let paged = |s: &mut Value, body: &Value, pagination: &Value| {
        let op = &mut s["operations"][2];
        op["input"]["fields"]["page_size"] = json!({ "pipeline": [{ "rule": "is_int" }] });
        op["http"]["method"] = json!("POST");
        op["http"]["body"] = body.clone();
        op["pagination"] = pagination.clone();
    };
    for (body, accepted) in [
        (&body, json!({ "style": "page_number", "field": "page" })),
        (
            &body,
            json!({ "style": "offset_limit", "field": "page", "size": 20, "max_rank": 100 }),
        ),
        (&graphql, json!({ "style": "page_number", "field": "page" })),
        (
            &body,
            json!({ "style": "body_cursor", "field": "page", "next": "/next", "increasing": true }),
        ),
    ] {
        let mut files = echo_files();
        edit_service(&mut files, |s| paged(s, body, &accepted));
        ConnectorPackage::check(files, Some("test_echo")).expect("page dans le corps");
    }
    for (body, refused_page, reason) in [
        (
            &body,
            json!({ "style": "page_number", "field": "pagee" }),
            "pagination.field",
        ),
        (
            &body,
            json!({ "style": "page_number", "field": "text" }),
            "pagination.field",
        ),
        (
            &body,
            json!({ "style": "page_number", "field": "page", "param": "page" }),
            "pagination.param",
        ),
        (
            &body,
            json!({ "style": "next_url", "field": "page", "next": "/next" }),
            "pagination.field",
        ),
        // Variable que le document n'emploie pas
        (
            &graphql,
            json!({ "style": "page_number", "field": "autre" }),
            "pagination.field",
        ),
        (
            &graphql,
            json!({ "style": "graphql_cursor", "field": "page", "next": "/next", "increasing": true }),
            "pagination.increasing",
        ),
    ] {
        check(&|s| paged(s, body, &refused_page), reason);
    }
    // Champ du corps exigé : une lecture sans corps est refusée
    check(
        &|s| s["operations"][2]["pagination"] = json!({ "style": "page_number", "field": "page" }),
        "pagination.field",
    );
    // Départage : second paramètre distinct et son pointeur, avec cursor_param seulement
    let tied = |tie: Value, more: Value| {
        let mut pagination = json!({ "style": "cursor_param", "param": "start", "next": "/items/-1/date", "tie": tie });
        for (name, value) in more.as_object().into_iter().flatten() {
            pagination[name] = value.clone();
        }
        pagination
    };
    let mut files = echo_files();
    edit_service(&mut files, |s| {
        s["operations"][2]["pagination"] = tied(
            json!({ "param": "start_id", "next": "/items/-1/id" }),
            json!({}),
        );
    });
    ConnectorPackage::check(files, Some("test_echo")).expect("départage");
    for (tie, more) in [
        (
            json!({ "param": "start", "next": "/items/-1/id" }),
            json!({}),
        ),
        (json!({ "param": "", "next": "/items/-1/id" }), json!({})),
        (json!({ "param": "start_id", "next": "" }), json!({})),
        (
            json!({ "param": "start_id", "next": "/items/-1/id" }),
            json!({ "increasing": true }),
        ),
        (
            json!({ "param": "start_id", "next": "/items/-1/id" }),
            json!({ "style": "page_token" }),
        ),
    ] {
        check(
            &|s| s["operations"][2]["pagination"] = tied(tie.clone(), more.clone()),
            "pagination.tie",
        );
    }
    // Fin par page vide : curseur, jeton ou adresse suivante seulement
    check(
        &|s| {
            s["operations"][2]["pagination"] = json!({ "style": "page_number", "param": "page", "size": 20, "stop_on_empty": true })
        },
        "pagination.stop_on_empty",
    );
    // Code rendu dans un succès : valeur de réussite littérale ; réponse entière (pointeur vide)
    // avec la seule valeur vrai
    for refused_errors in [
        json!({ "style": "success_code", "code": "/codeRetour" }),
        json!({ "style": "success_code", "code": "", "success": 0 }),
        json!({ "style": "success_code", "code": "", "success": false }),
        json!({ "style": "success_code", "success": 0 }),
        json!({ "style": "success_code", "code": "/codeRetour", "success": [0] }),
        json!({ "style": "success_code", "code": "/codeRetour", "success": null }),
        json!({ "style": "http_status", "success": 0 }),
    ] {
        let mut files = echo_files();
        edit_service(&mut files, |s| {
            s["operations"][2]["errors"] = refused_errors.clone();
        });
        let violations = refused(files);
        assert!(
            violations
                .iter()
                .any(|v| v.rule == "declaration" && v.detail.contains("errors")),
            "{refused_errors} : {violations:?}"
        );
    }
    for accepted in [json!(0), json!("OK"), json!(true)] {
        let mut files = echo_files();
        edit_service(&mut files, |s| {
            s["operations"][2]["errors"] = json!({ "style": "success_code", "code": "/codeRetour", "success": accepted.clone() });
        });
        ConnectorPackage::check(files, Some("test_echo")).expect("code de réussite accepté");
    }
    let mut files = echo_files();
    edit_service(&mut files, |s| {
        s["operations"][2]["errors"] =
            json!({ "style": "success_code", "code": "", "success": true });
    });
    ConnectorPackage::check(files, Some("test_echo")).expect("réponse booléenne acceptée");
    check(
        &|s| s["operations"][2]["max_pages"] = json!(500),
        "max_pages",
    );
    check(
        &|s| s["operations"][2]["functions"] = json!({ "request": true }),
        "exclusifs",
    );
    check(
        &|s| s["operations"][2]["http"]["body"] = json!({ "json": {}, "form": {} }),
        "http.body",
    );
    check(
        &|s| s["operations"][2]["http"]["body"] = json!({ "encoder": "inconnu", "value": {} }),
        "encoder",
    );
    check(
        &|s| s["operations"][2]["http"]["path"] = json!(["..", "admin"]),
        "http.path",
    );
    // Segment composé : une seule partie, ou une partie qui contient « / »
    check(
        &|s| s["operations"][2]["http"]["path"] = json!([{ "join": ["input.id"] }]),
        "http.path",
    );
    check(
        &|s| s["operations"][2]["http"]["path"] = json!([{ "join": ["input.id", ":a/b"] }]),
        "http.path",
    );
    // Étiquette de la description laissée dans un texte : envoyée telle quelle au service
    for segment in [
        json!("{kind}-ids"),
        json!({ "join": ["input.id", "-{kind}"] }),
        json!({ "$value": "{kind}" }),
    ] {
        check(
            &|s| s["operations"][2]["http"]["path"] = json!(["items", segment.clone()]),
            "accolade",
        );
    }
    // Entrée que la requête n'emploie pas, obligatoire ou non ; un littéral échappé ne l'emploie pas
    for required in [true, false] {
        check(
            &|s| {
                s["operations"][2]["input"]["fields"]["oubli"] =
                    json!({ "pipeline": [{ "rule": "string" }], "required": required });
                s["operations"][2]["http"]["query"]["texte"] = json!({ "$value": "input.oubli" });
            },
            "entrée oubli jamais employée",
        );
    }
    // Barre oblique finale : chemin non vide, booléen seulement ; segment vide toujours refusé
    check(
        &|s| {
            s["operations"][2]["http"]["path"] = json!([]);
            s["operations"][2]["http"]["trailing_slash"] = json!(true);
        },
        "http.trailing_slash",
    );
    let mut files = echo_files();
    edit_service(&mut files, |s| {
        s["operations"][2]["http"]["trailing_slash"] = json!("oui");
    });
    let violations = refused(files);
    assert!(
        has(&violations, "json", "expected a boolean"),
        "{violations:?}"
    );
    check(
        &|s| s["operations"][2]["http"]["path"] = json!(["items", ""]),
        "http.path",
    );
    // message_send : fonctions propres absentes ou non déclarées
    check(
        &|s| s["operations"][1]["functions"] = json!({ "request": true }),
        "fonction propre non déclarée",
    );
    check(
        &|s| s["operations"][1]["id"] = json!("message_renomme"),
        "absente",
    );
    // folder_list : suite inconnue
    check(
        &|s| s["operations"][7]["pagination"]["operation"] = json!("absente"),
        "pagination.operation",
    );
    // Identifiant répété
    check(
        &|s| {
            let first = s["operations"][0].clone();
            s["operations"].as_array_mut().expect("liste").push(first)
        },
        "répété",
    );
}

#[test]
fn response_format_list_bounds_double_encoding_and_wait_are_checked() {
    type Edit = fn(&mut Value);
    let service: [(Edit, Option<&str>); 19] = [
        // Forme du corps : liste fermée ; ni secret retiré, ni pointeur d'un texte ou d'un fichier
        (|o| o["output"] = json!({ "format": "text" }), None),
        (|o| o["output"]["format"] = json!("any"), None),
        (
            |o| o["output"] = json!({ "format": "html" }),
            Some("output.format hors liste"),
        ),
        (
            |o| o["output"] = json!({ "format": "any", "redact": ["cle"] }),
            Some("output.format"),
        ),
        (
            |o| o["output"] = json!({ "format": "binary", "pointer": "/items" }),
            Some("output.format"),
        ),
        (
            |o| {
                o["output"] =
                    json!({ "format": "multipart", "pointer": "/infos", "redact": ["cle"] })
            },
            None,
        ),
        (
            |o| o["output"] = json!({ "format": "multipart/mixed" }),
            Some("output.format hors liste"),
        ),
        (
            |o| o["output"] = json!({ "format": "raw" }),
            Some("adresse choisie seulement"),
        ),
        // Taille facultative ; rang : nombre positif d'une liste par rang à taille déclarée
        (
            |o| o["pagination"] = json!({ "style": "offset_limit", "param": "offset" }),
            None,
        ),
        (
            |o| {
                o["pagination"] = json!({ "style": "page_number", "param": "page", "size": 20, "max_rank": 10_000 })
            },
            None,
        ),
        (
            |o| o["pagination"] = json!({ "style": "page_number", "param": "page", "size": 0 }),
            Some("pagination.size"),
        ),
        (
            |o| o["pagination"]["size"] = json!(20),
            Some("pagination.size"),
        ),
        (
            |o| {
                o["pagination"] =
                    json!({ "style": "offset_limit", "param": "offset", "max_rank": 10_000 })
            },
            Some("pagination.max_rank"),
        ),
        (
            |o| {
                o["pagination"] =
                    json!({ "style": "offset_limit", "param": "offset", "size": 20, "max_rank": 0 })
            },
            Some("pagination.max_rank"),
        ),
        (
            |o| o["pagination"]["max_rank"] = json!(10_000),
            Some("pagination.max_rank"),
        ),
        // Double encodage : une liaison, et elle seule
        (
            |o| o["http"]["path"] = json!(["items", { "double_encode": "input.limit" }]),
            None,
        ),
        (
            |o| o["http"]["path"] = json!([{ "double_encode": "items" }]),
            Some("http.path"),
        ),
        (
            |o| o["http"]["path"] = json!([{ "double_encode": "input.limit", "join": ["a", "b"] }]),
            Some("http.path"),
        ),
        (
            |o| o["http"]["path"] = json!([{ "double_encode": ["input.limit"] }]),
            Some("http.path"),
        ),
    ];
    for (index, (edit, detail)) in service.iter().enumerate() {
        let mut files = echo_files();
        edit_service(&mut files, |s| edit(&mut s["operations"][2]));
        let outcome = ConnectorPackage::check(files, Some("test_echo"));
        match (outcome, detail) {
            (Ok(_), None) => {}
            (Err(violations), Some(detail)) => assert!(
                has(&violations, "declaration", detail),
                "{index} : {violations:?}"
            ),
            (outcome, _) => panic!("{index} : {:?}", outcome.err()),
        }
    }
    for (wait, accepted) in [
        (json!({ "header": "x-reset", "unit": "unix_seconds" }), true),
        (json!({ "header": "X-Reset", "unit": "seconds" }), false),
        (json!({ "header": "x-reset", "unit": "minutes" }), false),
        (json!({ "header": "x-reset" }), false),
    ] {
        let mut files = echo_files();
        let mut header: Value = serde_json::from_str(&files["connector.json"]).expect("en-tête");
        header["rate_limit"]["wait"] = wait.clone();
        files.insert("connector.json".into(), header.to_string());
        let outcome = ConnectorPackage::check(files, Some("test_echo"));
        assert_eq!(outcome.is_ok(), accepted, "{wait}");
    }
}

#[test]
fn header_references_and_limits() {
    let mut files = echo_files();
    let header = files["connector.json"].replacen(
        "\"operation\": \"ping\"",
        "\"operation\": \"absente\"",
        1,
    );
    files.insert("connector.json".into(), header);
    assert!(has(&refused(files), "declaration", "opération inconnue"));
    let mut big = echo_files();
    big.insert(
        "functions/gros.surql".into(),
        "-- ".to_string() + &"x".repeat(MAX_PACKAGE_BYTES),
    );
    assert!(refused(big)
        .iter()
        .any(|v| v.rule == "size" && v.file.is_empty()));
    let mut surql = echo_files();
    surql.insert(
        "functions/ecrit.surql".into(),
        "DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_ecrit() { DELETE connect_audit; } COMMENT \"x\";".into(),
    );
    let violations = refused(surql);
    assert!(
        violations
            .iter()
            .any(|v| v.rule == "keyword" && v.file == "functions/ecrit.surql"),
        "{violations:?}"
    );
    assert_eq!(
        crate::error::forbidden_code(&violations[0]),
        crate::error::FORBIDDEN_STATEMENT
    );
}

#[test]
fn calls_between_two_files_are_checked_on_the_whole_package() {
    // Chaque fichier seul est accepté ; ensemble, ils forment une boucle (décision L32)
    let pair = "DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_pair($n: int) -> bool {\n    RETURN IF $n = 0 { true } ELSE { fn::connect_op_test_echo_v0_impair($n - 1) };\n} COMMENT \"pair\" PERMISSIONS FULL;\n";
    let odd = "DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_impair($n: int) -> bool {\n    RETURN IF $n = 0 { false } ELSE { fn::connect_op_test_echo_v0_pair($n - 1) };\n} COMMENT \"impair\" PERMISSIONS FULL;\n";
    let checker = ConnectorChecker::new();
    assert!(checker.check_functions(pair, "test_echo", 0).is_ok());
    assert!(checker.check_functions(odd, "test_echo", 0).is_ok());
    let mut files = echo_files();
    files.insert("functions/pair.surql".into(), pair.into());
    files.insert("functions/impair.surql".into(), odd.into());
    let violations = refused(files);
    assert!(violations
        .iter()
        .any(|v| v.rule == "loop" && v.file == "functions/pair.surql"));
    assert!(violations
        .iter()
        .any(|v| v.rule == "loop" && v.file == "functions/impair.surql"));
}

fn shop_files() -> BTreeMap<String, String> {
    files_from_bundle(TEST_SHOP.bundle).expect("liasse de test_shop")
}

fn edit_json(files: &mut BTreeMap<String, String>, path: &str, edit: impl FnOnce(&mut Value)) {
    let mut value: Value = serde_json::from_str(&files[path]).expect(path);
    edit(&mut value);
    files.insert(path.into(), serde_json::to_string(&value).expect("JSON"));
}

fn shop_refused(edit: impl FnOnce(&mut BTreeMap<String, String>)) -> Vec<Violation> {
    let mut files = shop_files();
    edit(&mut files);
    ConnectorPackage::check(files, Some("test_shop")).expect_err("paquet refusé")
}

#[test]
fn a_closed_choice_of_hosts_is_complete_declared_and_whole() {
    let files = || files_from_bundle(TEST_REGION.bundle).expect("liasse de test_region");
    ConnectorPackage::check(files(), Some("test_region")).expect("test_region");
    let refused = |path: &str, edit: Box<dyn FnOnce(&mut Value)>| {
        let mut files = files();
        edit_json(&mut files, path, edit);
        ConnectorPackage::check(files, Some("test_region")).expect_err("paquet refusé")
    };
    type Edit = Box<dyn FnOnce(&mut Value)>;
    let cases: Vec<(Edit, &str)> = vec![
        // Hôte d'une région absent de l'en-tête, ou qui n'est pas un nom d'hôte complet
        (
            Box::new(|h| {
                h["address_labels"]["region"]["hosts"]["au"]["api"] = json!("pirate.test")
            }),
            "hosts.au.api : hôte non déclaré",
        ),
        (
            Box::new(|h| {
                h["address_labels"]["region"]["hosts"]["au"]["api"] = json!("https://a.test")
            }),
            "hosts.au.api : nom d'hôte complet attendu",
        ),
        // Mêmes textes pour chaque valeur, tous utilisés ; valeurs courtes ; défaut connu
        (
            Box::new(|h| {
                h["address_labels"]["region"]["hosts"]["au"] =
                    json!({ "api": "api.region.lyxal.com.test" });
            }),
            "les mêmes textes d'hôte",
        ),
        (
            Box::new(|h| h["auth"] = json!([{ "kind": "bearer", "apply": "bearer" }])),
            "texte d'hôte inutilisé comptes",
        ),
        (
            Box::new(|h| h["address_labels"]["region"]["hosts"] = json!({})),
            "hosts : 1 à",
        ),
        (
            Box::new(|h| h["address_labels"]["region"]["default"] = json!("cn")),
            "default : valeur absente de hosts",
        ),
        // Ni règle, ni pointeur, ni autre source ; pas de défaut hors d'un choix
        (
            Box::new(|h| h["address_labels"]["region"]["pipeline"] = json!([{ "rule": "slug" }])),
            "source config, sans pointer ni pipeline",
        ),
        (
            Box::new(|h| h["address_labels"]["region"]["source"] = json!("app")),
            "source config, sans pointer ni pipeline",
        ),
        // Le choix occupe tout l'hôte, par un texte connu
        (
            Box::new(|h| h["base_url"] = json!("https://{region}.region.lyxal.test")),
            "choix fermé d'hôtes region",
        ),
        (
            Box::new(|h| h["base_url"] = json!("https://{region.web}/v1")),
            "texte d'hôte non déclaré region.web",
        ),
        (
            Box::new(|h| h["base_url"] = json!("https://{region.api}.lyxal.test/v1")),
            "base_url",
        ),
    ];
    for (edit, expected) in cases {
        let violations = refused("connector.json", edit);
        assert!(
            has(&violations, "declaration", expected),
            "{expected} : {violations:?}"
        );
    }
    // Hôte propre à une opération : écrit, la région choisie serait ignorée ; texte inconnu ou
    // autre étiquette refusés, texte du même choix accepté (et compté comme utilisé)
    for url in [
        "https://api.region.lyxal.test",
        "https://{region.web}",
        "https://{autre.comptes}",
        "https://{region.comptes}.lyxal.test",
    ] {
        let edit = move |s: &mut Value| s["operations"][1]["http"]["base_url"] = json!(url);
        assert!(
            has(
                &refused("services/items.json", Box::new(edit)),
                "declaration",
                "http.base_url"
            ),
            "{url}"
        );
    }
    let mut own = files();
    edit_json(&mut own, "connector.json", |h| {
        h["auth"] = json!([{ "kind": "bearer", "apply": "bearer" }]);
    });
    edit_json(&mut own, "services/items.json", |s| {
        s["operations"][1]["http"]["base_url"] = json!("https://{region.comptes}/v2");
    });
    ConnectorPackage::check(own, Some("test_region")).expect("adresse propre du même choix");
    // En-tête exigé des demandes de jeton : moyen oauth2_code seulement
    let headers = |edit: Edit| refused("connector.json", edit);
    let violations = headers(Box::new(|h| {
        let mut auth = h["auth"][1].clone();
        auth["kind"] = json!("oauth2_client_credentials");
        for key in ["authorize_url", "revoke_url", "pkce"] {
            auth.as_object_mut().expect("moyen").remove(key);
        }
        h["auth"][1] = auth;
    }));
    assert!(
        violations
            .iter()
            .any(|v| v.detail.contains("token_request")),
        "{violations:?}"
    );
    // Étiquette ordinaire : ni valeur par défaut, ni forme {nom.texte}
    for (edit, expected) in [
        (
            Box::new(|h: &mut Value| h["address_labels"]["shop"]["default"] = json!("a")) as Edit,
            "address_labels.shop.default",
        ),
        (
            Box::new(|h: &mut Value| h["base_url"] = json!("https://{shop.api}/v1")) as Edit,
            "shop n'est pas un choix fermé d'hôtes",
        ),
    ] {
        let violations = shop_refused(|files| edit_json(files, "connector.json", edit));
        assert!(
            has(&violations, "declaration", expected),
            "{expected} : {violations:?}"
        );
    }
}

#[test]
fn address_labels_are_declared_used_and_placed() {
    let shop = ConnectorPackage::check(shop_files(), Some("test_shop")).expect("test_shop");
    assert_eq!(shop.operations.len(), 5);
    let header = |edit: Box<dyn FnOnce(&mut Value)>| {
        shop_refused(|files| edit_json(files, "connector.json", edit))
    };
    // Étiquette non déclarée, inutilisée, source inconnue, pointeur hors source token
    assert!(has(
        &header(Box::new(
            |h| h["base_url"] = json!("https://{boutique}.shop.lyxal.test")
        )),
        "declaration",
        "étiquette non déclarée boutique"
    ));
    assert!(has(
        &header(Box::new(|h| h["address_labels"]["region"] =
            json!({ "source": "config", "pipeline": [{ "rule": "slug" }] }))),
        "declaration",
        "address_labels.region : étiquette inutilisée"
    ));
    assert!(has(
        &header(Box::new(
            |h| h["address_labels"]["shop"]["source"] = json!("query")
        )),
        "declaration",
        "address_labels.shop.source"
    ));
    assert!(has(
        &header(Box::new(
            |h| h["address_labels"]["shop"]["pointer"] = json!("/shop")
        )),
        "declaration",
        "address_labels.shop.pointer"
    ));
    assert!(has(
        &header(Box::new(
            |h| h["address_labels"]["shop"]["pipeline"] = json!([])
        )),
        "declaration",
        "address_labels.shop.pipeline"
    ));
    // Début d'hôte {nom.*} : lu dans la réponse du point de jeton, jamais saisi
    assert!(has(
        &header(Box::new(
            |h| h["base_url"] = json!("https://{shop.*}.shop.lyxal.test")
        )),
        "declaration",
        "réservé à la source token"
    ));
    // Étiquette mal placée : collée à un nom, en fin d'hôte, dans les paramètres
    for url in [
        "https://shop-{shop}.shop.lyxal.test",
        "https://shop.lyxal.{shop}",
        "https://x.shop.lyxal.test/a?shop={shop}",
    ] {
        let url = url.to_string();
        assert!(
            has(
                &header(Box::new(move |h| h["base_url"] = json!(url))),
                "declaration",
                "base_url"
            ),
            "gabarit refusé"
        );
    }
    // Étiquette token dans l'adresse de jeton : inconnue avant l'échange du code
    assert!(has(
        &header(Box::new(
            |h| h["auth"][1]["token_url"] = json!("https://{shop}.shop.lyxal.test/{grant}/token")
        )),
        "declaration",
        "inconnue avant l'échange"
    ));
    // Essai propre à un moyen : opération existante ; en-tête choisi : api_key_header seulement
    assert!(has(
        &header(Box::new(
            |h| h["auth"][0]["test"] = json!({ "operation": "absente" })
        )),
        "declaration",
        "opération inconnue : absente"
    ));
    assert!(has(
        &header(Box::new(
            |h| h["auth"][1]["header_config"] = json!("key_header")
        )),
        "declaration",
        "header_config"
    ));
}

#[test]
fn graphql_bodies_hold_one_literal_operation_matching_the_effect() {
    let service = |edit: Box<dyn FnOnce(&mut Value)>| {
        shop_refused(|files| edit_json(files, "services/admin.json", edit))
    };
    let query = |text: &'static str| -> Box<dyn FnOnce(&mut Value)> {
        Box::new(move |s| s["operations"][0]["http"]["body"]["graphql"]["query"] = json!(text))
    };
    // Lecture : requête (ou forme abrégée) ; une mutation est refusée, deux opérations aussi
    assert!(has(
        &service(query("mutation M { a }")),
        "declaration",
        "une seule opération"
    ));
    assert!(has(
        &service(query("query A { a } query B { b }")),
        "declaration",
        "une seule opération"
    ));
    assert!(has(
        &service(query("subscription S { a }")),
        "declaration",
        "une seule opération"
    ));
    assert!(has(
        &service(query("query A { a ")),
        "declaration",
        "une seule opération"
    ));
    assert!(has(&service(query("   ")), "declaration", "graphql.query"));
    // Écriture : mutation exigée
    assert!(has(
        &service(Box::new(|s| s["operations"][2]["http"]["body"]
            ["graphql"]["query"] =
            json!("query Q { a }"))),
        "declaration",
        "mutation pour l'effet write"
    ));
    // Méthode POST, variables en objet, nom d'opération GraphQL, un seul genre de corps
    assert!(has(
        &service(Box::new(
            |s| s["operations"][0]["http"]["method"] = json!("PUT")
        )),
        "declaration",
        "méthode POST"
    ));
    assert!(has(
        &service(Box::new(|s| s["operations"][1]["http"]["body"]
            ["graphql"]["variables"] =
            json!(["input.first"]))),
        "declaration",
        "graphql.variables"
    ));
    assert!(has(
        &service(Box::new(|s| s["operations"][0]["http"]["body"]
            ["graphql"]["operation_name"] =
            json!("1 nom"))),
        "declaration",
        "operation_name"
    ));
    assert!(has(
        &service(Box::new(
            |s| s["operations"][0]["http"]["body"]["json"] = json!({})
        )),
        "declaration",
        "http.body"
    ));
    // Pagination graphql_cursor : variable exigée, corps GraphQL exigé ; userErrors du style GraphQL
    assert!(has(
        &service(Box::new(|s| {
            s["operations"][1]["pagination"]
                .as_object_mut()
                .expect("pagination")
                .remove("field");
        })),
        "declaration",
        "pagination.field"
    ));
    assert!(has(
        &service(Box::new(|s| s["operations"][2]["errors"] =
            json!({ "style": "http_status", "user_errors": "/data/x" }))),
        "declaration",
        "errors.user_errors"
    ));
    // Membre rendu d'une union : style graphql_errors d'une mutation, `__typename` sélectionné,
    // pointeur du résultat sous /data/, noms de types de succès distincts
    let rejection = |edit: Box<dyn FnOnce(&mut Value)>| {
        has(
            &service(Box::new(|s| edit(&mut s["operations"][3]))),
            "declaration",
            "errors.rejection",
        )
    };
    assert!(rejection(Box::new(
        |op| op["errors"]["style"] = json!("http_status")
    )));
    assert!(rejection(Box::new(|op| op["errors"]["rejection"]
        ["pointer"] =
        json!("/productArchive"))));
    assert!(rejection(Box::new(
        |op| op["errors"]["rejection"]["success"] = json!([])
    )));
    assert!(rejection(Box::new(|op| op["errors"]["rejection"]
        ["success"] =
        json!(["Succès archivé"]))));
    assert!(rejection(Box::new(|op| op["errors"]["rejection"]
        ["success"] =
        json!(["ProductArchiveSuccess", "ProductArchiveSuccess"]))));
    assert!(rejection(Box::new(|op| op["errors"]["rejection"]
        ["success"] = json!((0..17)
        .map(|n| format!("Success{n}"))
        .collect::<Vec<_>>()))));
    assert!(rejection(Box::new(|op| {
        op["http"]["body"]["graphql"]["query"] =
        json!("mutation ProductArchive($id: ID!) { productArchive(id: $id) { ... on ProductArchiveSuccess { product { id } } } }")
    })));
    // Requête (lecture) : aucun résultat en union de succès et de rejets
    assert!(has(
        &service(Box::new(|s| s["operations"][0]["errors"] = json!({
            "style": "graphql_errors",
            "rejection": { "pointer": "/data/shop", "success": ["Shop"] }
        }))),
        "declaration",
        "errors.rejection"
    ));
    // Clé inconnue de la lecture : paquet illisible
    assert!(!service(Box::new(
        |s| s["operations"][3]["errors"]["rejection"]["message"] = json!("/message")
    ))
    .is_empty());
    // Fragments permis, chaînes et commentaires sans effet sur le compte des opérations
    let mut files = shop_files();
    edit_json(&mut files, "services/admin.json", |s| {
        s["operations"][0]["http"]["body"]["graphql"]["query"] = json!(
            "# query cachée { }\nquery Shop { shop { ...Champs name(arg: \"mutation { }\") } }\nfragment Champs on Shop { id }"
        )
    });
    assert!(ConnectorPackage::check(files, Some("test_shop")).is_ok());
    let mut echo = echo_files();
    edit_service(&mut echo, |s| {
        s["operations"][2]["pagination"] =
            json!({ "style": "graphql_cursor", "field": "after", "next": "/x" })
    });
    assert!(has(&refused(echo), "declaration", "corps graphql attendu"));
}

#[test]
fn identifiers_follow_the_core_snake_case_rule() {
    assert!(snake_case("customer_list"));
    assert!(snake_case("v2_items"));
    assert!(snake_case("item2"));
    assert!(!snake_case("list_2"));
    assert!(!snake_case("_list"));
    assert!(!snake_case("list_"));
    assert!(!snake_case("customer__list"));
    assert!(!snake_case("Customer"));
    assert!(!snake_case(""));
}

#[test]
fn bindings_and_versions() {
    assert!(is_binding("input.limit"));
    assert!(is_binding("page.starting_after"));
    assert!(is_binding("config.region"));
    assert!(!is_binding("input"));
    assert!(!is_binding("secret.token"));
    assert!(!is_binding("input..x"));
    assert!(!is_binding("application/json"));
    assert_eq!(version_major("2.10.3"), Some(2));
    assert_eq!(version_major("2.10"), None);
    assert_eq!(version_major("v2.1.0"), None);
}

#[test]
fn graphql_default_objects_are_not_operations() {
    let kinds = |text: &str| graphql_definitions(text).expect("document équilibré");
    assert_eq!(
        kinds(
            "query Products($filter: Filter = {active: true}) { products(filter: $filter) { id } }"
        ),
        vec!["query".to_string()]
    );
    assert_eq!(
        kinds("query Q($f: F = {a: {b: 1}}) @cached(opts: {ttl: 5}) { x } fragment F on T { id }"),
        vec!["query".to_string(), "fragment".to_string()]
    );
    assert_eq!(graphql_definitions("query Q($f: F = {a: 1} { x }"), None);
}

fn auth_refused(edit: impl FnOnce(&mut Value)) -> Vec<Violation> {
    let mut files = files_from_bundle(TEST_AUTH.bundle).expect("liasse de test_auth");
    edit_json(&mut files, "connector.json", edit);
    ConnectorPackage::check(files, Some("test_auth")).expect_err("paquet refusé")
}

#[test]
fn catalog_auth_modes_declare_their_parts_headers_service_and_region() {
    let files = files_from_bundle(TEST_AUTH.bundle).expect("liasse de test_auth");
    let package = ConnectorPackage::check(files, Some("test_auth")).expect("test_auth");
    assert_eq!(package.operations.len(), 3);
    let refused = |detail: &str, edit: Box<dyn FnOnce(&mut Value)>| {
        let violations = auth_refused(edit);
        assert!(
            has(&violations, "declaration", detail),
            "{detail} : {violations:?}"
        );
    };
    // Application GitHub appliquée autrement qu'en bearer
    refused(
        "apply : bearer attendu",
        Box::new(|h| h["auth"][0]["apply"] = json!("api_key_header")),
    );
    // Clé composée : partie inutilisée, partie non déclarée, en-tête réservé ou AWS, une partie
    refused(
        "partie inutilisée token",
        Box::new(|h| {
            h["auth"][1]["headers"] = json!([{ "name": "x-auth-key", "template": "{key}" }])
        }),
    );
    refused(
        "partie non déclarée autre",
        Box::new(|h| h["auth"][1]["headers"][1]["template"] = json!("{key}{token}{autre}")),
    );
    refused(
        "nom refusé ou répété cookie",
        Box::new(|h| h["auth"][1]["headers"][1]["name"] = json!("cookie")),
    );
    refused(
        "nom refusé ou répété x-amz-date",
        Box::new(|h| h["auth"][1]["headers"][1]["name"] = json!("x-amz-date")),
    );
    refused(
        "parts : 2 à 4",
        Box::new(|h| h["auth"][1]["parts"] = json!(["key"])),
    );
    // AWS : service, région absente ; champs d'un autre moyen
    refused(
        "service : nom de service AWS attendu",
        Box::new(|h| h["auth"][2]["service"] = json!("Execute API")),
    );
    refused(
        "region : exigée",
        Box::new(|h| {
            if let Some(mode) = h["auth"][2].as_object_mut() {
                mode.remove("region");
            }
        }),
    );
    refused(
        "service et region : moyen aws_sigv4 seulement",
        Box::new(|h| h["auth"][1]["region"] = json!("eu-west-3")),
    );
    refused(
        "parts : moyens composite_key, body_key, session et OAuth 2.0 seulement",
        Box::new(|h| h["auth"][2]["parts"] = json!(["key", "token"])),
    );
    refused(
        "headers : moyens composite_key, session et OAuth 2.0 seulement",
        Box::new(|h| {
            h["auth"][2]["headers"] = json!([{ "name": "x-auth-key", "template": "{key}" }])
        }),
    );
}

#[test]
fn joined_secret_headers_are_checked_on_their_token_modes() {
    // Moyens du lot M2 dans test_auth : jeton de session à en-tête joint (4), jeton
    // client_credentials à en-tête joint encodé en Base64 (5)
    let refused = |detail: &str, edit: Box<dyn FnOnce(&mut Value)>| {
        let violations = auth_refused(edit);
        assert!(
            has(&violations, "declaration", detail),
            "{detail} : {violations:?}"
        );
    };
    refused(
        "headers : nom refusé ou répété authorization",
        Box::new(|h| h["auth"][5]["headers"][0]["name"] = json!("authorization")),
    );
    refused(
        "headers : nom refusé ou répété authorization",
        Box::new(|h| h["auth"][4]["headers"][0]["name"] = json!("authorization")),
    );
    refused(
        "parts : partie inutilisée password",
        Box::new(|h| h["auth"][5]["headers"][0]["template"] = json!("{login}")),
    );
    refused(
        "headers.x-account : encodage inconnu base32",
        Box::new(|h| h["auth"][5]["headers"][0]["encoding"] = json!("base32")),
    );
    refused(
        "parts et headers : déclarés ensemble",
        Box::new(|h| {
            if let Some(mode) = h["auth"][5].as_object_mut() {
                mode.remove("headers");
            }
        }),
    );
    refused(
        "headers : partie non déclarée client",
        Box::new(|h| h["auth"][4]["headers"][0]["template"] = json!("{client}")),
    );
    // Clé inconnue d'un en-tête composé : JSON fermé
    let violations = auth_refused(|h| h["auth"][5]["headers"][0]["prefix"] = json!("x"));
    assert!(!violations.is_empty());
    // Clé composée : encodage accepté
    let mut files = files_from_bundle(TEST_AUTH.bundle).expect("liasse de test_auth");
    edit_json(&mut files, "connector.json", |h| {
        h["auth"][1]["headers"][1]["encoding"] = json!("base64");
    });
    ConnectorPackage::check(files, Some("test_auth")).expect("encodage d'une clé composée");
}

#[test]
fn session_and_token_template_declarations_are_checked_with_their_addresses() {
    // Moyens du lot M1 dans test_auth : jeton fixe à gabarit (3), jeton de session (4)
    let refused = |detail: &str, edit: Box<dyn FnOnce(&mut Value)>| {
        let violations = auth_refused(edit);
        assert!(
            has(&violations, "declaration", detail),
            "{detail} : {violations:?}"
        );
    };
    refused(
        "token_template : exactement une étiquette {token} attendue",
        Box::new(|h| h["auth"][3]["token_template"] = json!("Lyxal-Auth {token} {token}")),
    );
    refused(
        "token_template : moyen appliqué en bearer seulement",
        Box::new(|h| h["auth"][1]["token_template"] = json!("Lyxal-Auth {token}")),
    );
    refused(
        "login et logout : moyen session seulement",
        Box::new(|h| {
            let login = h["auth"][4]["login"].clone();
            h["auth"][3]["login"] = login;
        }),
    );
    refused(
        "login : exigé",
        Box::new(|h| {
            if let Some(mode) = h["auth"][4].as_object_mut() {
                mode.remove("login");
            }
        }),
    );
    refused(
        "parts : partie inutilisée secret_key",
        Box::new(|h| h["auth"][4]["login"]["body"]["json"]["secret_key"] = json!("fixe")),
    );
    refused(
        "login.ttl_seconds : 60 à 86400",
        Box::new(|h| h["auth"][4]["login"]["ttl_seconds"] = json!(30)),
    );
    // Adresses de connexion et de déconnexion : étiquettes déclarées, jamais de source token
    refused(
        "login.url : étiquette non déclarée env",
        Box::new(|h| h["auth"][4]["login"]["url"] = json!("https://{env}.auth.lyxal.test/login")),
    );
    refused(
        "logout.url : étiquette token zone refusée à un moyen session",
        Box::new(|h| {
            h["address_labels"]["zone"] = json!({
                "source": "token", "pointer": "/zone",
                "pipeline": [{ "rule": "regex", "options": { "pattern": "^[a-z]{2}$" } }]
            });
            h["auth"][4]["logout"]["url"] = json!("https://{zone}.auth.lyxal.test/v1/token");
        }),
    );
    // Clé inconnue de l'appel de connexion : JSON fermé
    let violations = auth_refused(|h| h["auth"][4]["login"]["method"] = json!("GET"));
    assert!(!violations.is_empty());
    // Étiquette d'adresse config dans l'adresse de connexion : acceptée
    let mut files = files_from_bundle(TEST_AUTH.bundle).expect("liasse de test_auth");
    edit_json(&mut files, "connector.json", |h| {
        h["auth"][4]["login"]["url"] = json!("https://api.auth.lyxal.test/{installation_id}/login");
    });
    ConnectorPackage::check(files, Some("test_auth")).expect("étiquette config permise");
}

#[test]
fn removed_secrets_are_well_formed_and_never_read_by_the_operation() {
    let check = |edit: &dyn Fn(&mut Value)| {
        let mut files = echo_files();
        edit_service(&mut files, |s| edit(s));
        ConnectorPackage::check(files, Some("test_echo"))
    };
    // items_list (2) : sortie /items, suite /next_cursor ; changes_list (3) : fonctions propres
    let listing =
        |redact: Value| check(&|s| s["operations"][2]["output"]["redact"] = redact.clone());
    for accepted in [
        json!(["token"]),
        json!(["/items/*/token", "/meta/secret", "a/b"]),
        json!(["/items/*/next_cursor"]),
    ] {
        listing(accepted).expect("retrait accepté");
    }
    let too_many: Vec<String> = (0..65).map(|n| format!("champ_{n}")).collect();
    for refused in [
        json!([]),
        json!(too_many),
        json!(["token", "token"]),
        json!([""]),
        json!(["*"]),
        json!(["/items/0/token"]),
        json!(["/items/*"]),
        // Lus par l'opération : sortie, suite
        json!(["items"]),
        json!(["/items"]),
        json!(["next_cursor"]),
        json!(["/next_cursor"]),
    ] {
        let violations = listing(refused.clone()).expect_err("retrait refusé");
        assert!(
            has(&violations, "declaration", "output.redact"),
            "{refused}"
        );
    }
    // Champs lus par le style d'erreur et par ses pointeurs
    for (errors, redact) in [
        (
            json!({ "style": "json_pointer", "code": "/error/code" }),
            json!(["error"]),
        ),
        (
            json!({ "style": "json_pointer", "code": "/error/code" }),
            json!(["/error/code"]),
        ),
        (json!({ "style": "slack_ok" }), json!(["ok"])),
        (json!({ "style": "github" }), json!(["/errors/*/field"])),
        (
            json!({ "style": "graphql_errors", "user_errors": "/data/x/userErrors" }),
            json!(["code"]),
        ),
        (json!({ "style": "hubspot" }), json!(["category"])),
    ] {
        let violations = check(&|s| {
            s["operations"][2]["errors"] = errors.clone();
            s["operations"][2]["output"]["redact"] = redact.clone();
        })
        .expect_err("champ d'erreur retiré");
        assert!(has(&violations, "declaration", "lu par errors"), "{errors}");
    }
    // Fonction de réponse propre : le retrait seul, ni pointeur ni clé
    let violations = check(&|s| s["operations"][3]["output"]["key"] = json!("items"))
        .expect_err("clé avec une fonction propre");
    assert!(has(&violations, "declaration", "hors output.redact"));
    let violations = check(&|s| s["operations"][3]["output"] = json!({}))
        .expect_err("sortie vide avec une fonction propre");
    assert!(has(&violations, "declaration", "hors output.redact"));
}

#[test]
fn formats_of_lot_f6_are_checked() {
    // test_echo : fichier par redirection (9), lot refusé en partie (10), changements (11)
    let refused = |detail: &str, edit: &dyn Fn(&mut Value)| {
        let mut files = echo_files();
        edit_service(&mut files, |s| edit(&mut s["operations"]));
        let violations = refused(files);
        assert!(
            has(&violations, "declaration", detail),
            "{detail} : {violations:?}"
        );
    };
    // Portées en alternatives : jamais sans portées exigées, ni vides, ni répétées
    for wrong in [json!([]), json!([[]]), json!([["a"], ["a"]])] {
        refused("scopes_any", &|o| o[10]["scopes_any"] = wrong.clone());
    }
    refused("scopes_any", &|o| o[10]["scopes"] = json!([]));
    // Redirection : fichier lu par GET, suffixes d'hôtes
    refused("http.redirect", &|o| o[9]["http"]["method"] = json!("POST"));
    refused("http.redirect", &|o| {
        o[9]["http"]["redirect"]["suffixes"] = json!(["test"]);
    });
    refused("http.redirect", &|o| {
        o[9]["output"] = json!({ "pointer": "/x" });
    });
    // Refus partiel : pointeur d'une écriture
    refused("errors.partial", &|o| {
        o[10]["errors"]["partial"] = json!("insertErrors");
    });
    refused("errors.partial", &|o| {
        o[11]["errors"]["partial"] = json!("/insertErrors");
    });
    // Liste vide, champs gardés, en-têtes rendus
    refused("output.empty", &|o| o[11]["output"]["empty"] = json!({}));
    refused("output.keep.items", &|o| {
        o[11]["output"]["keep"] = json!({ "items": "/delta" });
    });
    refused("output.keep et output.headers", &|o| {
        o[11]["output"] = json!({ "pointer": "/items", "keep": { "cursor": "/delta" } });
    });
    refused("en-tête refusé set-cookie", &|o| {
        o[10]["output"]["headers"] = json!({ "temoin": "set-cookie" });
    });
    // Reprise : entrée facultative d'une suite par adresse
    refused("pagination.resume", &|o| {
        o[11]["input"]["fields"]["cursor"]["required"] = json!(true);
    });
    refused("pagination.resume", &|o| {
        o[11]["pagination"]["resume"] = json!("input.inconnue");
    });
    // Adresse gardée : motif entier exigé (absent, sans fin, échappé, alternative libre, http)
    refused("règle regex ancrée", &|o| {
        o[11]["input"]["fields"]["cursor"]["pipeline"] = json!([{ "rule": "required_string" }]);
    });
    for pattern in [
        "^https://echo\\.lyxal\\.test/",
        "https://echo\\.lyxal\\.test/$",
        "^https://echo\\.lyxal\\.test/\\$",
        "^https://echo\\.lyxal\\.test/$|^https://.*$",
        "^http://echo\\.lyxal\\.test/$",
    ] {
        refused("règle regex ancrée", &|o| {
            o[11]["input"]["fields"]["cursor"]["pipeline"][1]["options"]["pattern"] =
                json!(pattern);
        });
    }
    // Règles entre champs : champs déclarés seulement
    refused("input.requires", &|o| {
        o[11]["input"]["requires"] = json!({ "since": ["inconnu"] });
    });
    refused("input.requires", &|o| {
        o[11]["input"]["requires"] = json!({ "since": [] });
    });
    refused("input.zoned", &|o| {
        o[11]["input"]["zoned"] = json!({ "fields": ["since"], "zone": "inconnu" });
    });
}

/// Un moyen `oauth2_code` à hôtes déclarés sans source de compte extérieur ne conclurait aucune
/// autorisation : paquet refusé ; chacune des trois sources suffit, et l'adresse choisie (HTTP
/// générique) n'en demande pas.
#[test]
fn an_authorization_code_mode_needs_an_external_account_source() {
    let with = |edit: &dyn Fn(&mut Value)| {
        let mut files = files_from_bundle(TEST_DISCOVERY.bundle).expect("liasse");
        let mut header: Value =
            serde_json::from_str(&files["connector.json"]).expect("connector.json");
        let mode = header["auth"]
            .as_array_mut()
            .and_then(|auth| auth.iter_mut().find(|a| a["kind"] == "oauth2_code"))
            .expect("moyen oauth2_code");
        assert!(mode["token_fields"]["account_id"].is_string());
        mode.as_object_mut().expect("objet").remove("token_fields");
        edit(&mut header);
        files.insert("connector.json".into(), header.to_string());
        ConnectorPackage::check(files, Some("test_discovery"))
    };
    let missing = "oauth2_code sans compte extérieur";
    assert!(has(
        &with(&|_| ()).expect_err("refusé"),
        "declaration",
        missing
    ));
    // Un libellé seul n'identifie rien
    let label = with(&|h| h["auth"][1]["token_fields"] = json!({ "account_label": "/name" }));
    assert!(has(&label.expect_err("refusé"), "declaration", missing));
    let whoami = json!({ "operation": "calendar_list" });
    with(&|h| h["whoami"] = whoami.clone()).expect("« qui suis-je » du connecteur");
    with(&|h| h["auth"][1]["whoami"] = whoami.clone()).expect("« qui suis-je » du moyen");
    with(&|h| h["auth"][1]["token_fields"] = json!({ "account_id": "/id" })).expect("jeton");
    // Celui d'un autre moyen ne suffit pas
    let other = with(&|h| h["auth"][0]["whoami"] = whoami.clone());
    assert!(has(&other.expect_err("refusé"), "declaration", missing));
    // Adresse choisie : le compte est l'application propre à la connexion
    let generic = RELEASE_CONNECTORS
        .iter()
        .find(|package| package.id == "http")
        .expect("http");
    ConnectorPackage::from_bundle(generic.bundle, Some("http")).expect("http");
}

#[test]
fn body_keys_are_reserved_and_need_their_body() {
    let edited = |file: &str, edit: &dyn Fn(&mut Value)| {
        let mut files = files_from_bundle(TEST_AUTH.bundle).expect("liasse de test_auth");
        edit_json(&mut files, file, edit);
        ConnectorPackage::check(files, Some("test_auth"))
    };
    let mode = 7;
    let operation = 2;
    let service = "services/account.json";
    // Corps qui n'est pas un formulaire
    for body in [
        json!({ "json": { "text": "input.text" } }),
        json!({ "encoder": "multipart_form_data", "value": { "fields": { "text": "input.text" } } }),
    ] {
        let violations = edited(service, &|s| {
            s["operations"][operation]["http"]["body"] = body.clone();
        })
        .expect_err("corps refusé");
        assert!(
            has(
                &violations,
                "declaration",
                "formulaire (form ou form_brackets)"
            ),
            "{violations:?}"
        );
    }
    // Champ de la clé repris par l'opération : paramètre, corps, entrée
    let taken: [&dyn Fn(&mut Value); 3] = [
        &|s| s["operations"][operation]["http"]["query"] = json!({ "wstoken": "x" }),
        &|s| s["operations"][operation]["http"]["body"] = json!({ "form": { "wstoken": "x" } }),
        &|s| {
            let field = s["operations"][operation]["input"]["fields"]["text"].clone();
            s["operations"][operation]["input"]["fields"]["wstoken"] = field;
        },
    ];
    for edit in taken {
        let violations = edited(service, edit).expect_err("champ refusé");
        assert!(
            has(&violations, "declaration", "wstoken : champ réservé"),
            "{violations:?}"
        );
    }
    // Objet JSON déclaré : même opération, corps JSON
    let json_key = |h: &mut Value| h["auth"][mode]["body_key"]["format"] = json!("json");
    let mut files = files_from_bundle(TEST_AUTH.bundle).expect("liasse de test_auth");
    edit_json(&mut files, "connector.json", json_key);
    let violations =
        ConnectorPackage::check(files.clone(), Some("test_auth")).expect_err("formulaire refusé");
    assert!(
        has(&violations, "declaration", "objet JSON (json)"),
        "{violations:?}"
    );
    edit_json(&mut files, service, |s: &mut Value| {
        s["operations"][operation]["http"]["body"] = json!({ "json": { "text": "input.text" } });
    });
    ConnectorPackage::check(files, Some("test_auth")).expect("objet JSON");
    // Moyen : champs absents ou incomplets, partie inutilisée, autre façon de s'appliquer
    for (field, value) in [
        ("body_key", Value::Null),
        (
            "body_key",
            json!({ "format": "xml", "fields": { "wstoken": "token" } }),
        ),
        ("body_key", json!({ "format": "form", "fields": {} })),
        (
            "body_key",
            json!({ "format": "form", "fields": { "ws token": "token" } }),
        ),
        (
            "body_key",
            json!({ "format": "form", "fields": { "a": "token", "b": "token" } }),
        ),
        ("parts", json!(["token", "autre"])),
        ("param", json!("wstoken")),
        ("apply", json!("bearer")),
    ] {
        assert!(
            edited("connector.json", &|h| h["auth"][mode][field] =
                value.clone())
            .is_err(),
            "{field} : {value}"
        );
    }
    // Seul moyen du connecteur : toutes les opérations sont des formulaires
    let violations = edited("connector.json", &|h| {
        let own = h["auth"][mode].clone();
        h["auth"] = json!([own]);
    })
    .expect_err("opérations sans formulaire");
    assert!(
        has(&violations, "declaration", "me_get : http.body"),
        "{violations:?}"
    );
}

#[test]
fn a_get_login_has_no_body_and_no_secret_in_its_address() {
    let index = |h: &Value| {
        h["auth"]
            .as_array()
            .expect("moyens")
            .iter()
            .position(|auth| auth["kind"] == json!("session"))
            .expect("moyen session")
    };
    let edited = |edit: &dyn Fn(&mut Value)| {
        let mut files = files_from_bundle(TEST_AUTH.bundle).expect("liasse de test_auth");
        edit_json(&mut files, "connector.json", |h: &mut Value| {
            let at = index(h);
            let login = &mut h["auth"][at]["login"];
            login["method"] = json!("GET");
            login.as_object_mut().expect("login").remove("body");
            edit(&mut h["auth"][at]);
        });
        ConnectorPackage::check(files, Some("test_auth"))
    };
    let headers = |auth: &mut Value| {
        let parts = auth["parts"].as_array().expect("parties").clone();
        auth["login"]["headers"] = parts
            .iter()
            .enumerate()
            .map(|(at, part)| {
                json!({ "name": format!("x-part-{at}"),
                        "template": format!("{{{}}}", part.as_str().expect("partie")) })
            })
            .collect();
    };
    edited(&headers).expect("GET à en-têtes");
    type Edit<'a> = &'a dyn Fn(&mut Value);
    let refused: [(&str, Edit); 4] = [
        ("login.body : refusé en GET", &|auth| {
            headers(auth);
            auth["login"]["body"] = json!({ "form": { "a": "b" } });
        }),
        ("ni paramètre ni partie saisie en GET", &|auth| {
            headers(auth);
            let url = auth["login"]["url"].as_str().expect("adresse").to_string();
            auth["login"]["url"] = json!(format!("{url}?a=b"));
        }),
        ("login.method : POST ou GET", &|auth| {
            headers(auth);
            auth["login"]["method"] = json!("PUT");
        }),
        ("login.body : un seul genre", &|auth| {
            headers(auth);
            auth["login"]["method"] = json!("POST");
        }),
    ];
    for (detail, edit) in refused {
        let violations = edited(edit).expect_err(detail);
        assert!(has(&violations, "declaration", detail), "{violations:?}");
    }
}
