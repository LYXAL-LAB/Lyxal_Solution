//! Mode strict de la base (décision L31) : l'installation du socle passe la base en mode
//! strict avant toute écriture, puis installe `lyxal_core` et `lyxal_error` phase par phase
//! (`error_definition` définie avant que `lyxal_core` y écrive) ; une table non déclarée est
//! ensuite refusée, en écriture comme en lecture. Rejouable sur une base déjà stricte.

use crate::common;
use lyxal_runtime::resource::ResourceProvider;
use lyxal_runtime::schema::{enable_strict_mode, install_foundation, strict_mode_enabled};
use lyxal_runtime::NodeId;

#[tokio::test]
async fn foundation_turns_the_database_strict_and_installs_in_order() {
    let client = common::blank_db("strict", "strict").await;
    assert!(!strict_mode_enabled(&client).await.expect("sonde"));
    let modules = common::foundation_modules();
    let batch: Vec<(
        &lyxal_runtime::manifest::ModuleManifest,
        &dyn ResourceProvider,
    )> = modules
        .iter()
        .map(|(m, p)| (m, p as &dyn ResourceProvider))
        .collect();
    let first = install_foundation(
        &client,
        &common::host(common::TEST_HOST),
        &NodeId::new("n1"),
        &batch,
    )
    .await
    .expect("socle installé sur une base stricte");
    assert!(first.installed);
    assert!(strict_mode_enabled(&client).await.expect("sonde"));

    // Définitions d'erreurs de lyxal_core écrites dans error_definition
    let mut response = client
        .query("RETURN count(SELECT id FROM error_definition WHERE string::starts_with(code, 'CORE_'));")
        .await
        .expect("lecture");
    let core_codes: Option<i64> = response.take(0).expect("compte");
    assert!(core_codes.unwrap_or(0) > 0);

    // Table non déclarée : refusée en écriture et en lecture
    let written = client
        .query("CREATE table_non_declaree:1 SET x = 1;")
        .await
        .expect("requête")
        .check();
    assert!(
        written.is_err(),
        "écriture d'une table non déclarée acceptée"
    );
    let read = client
        .query("SELECT * FROM table_non_declaree;")
        .await
        .expect("requête")
        .check();
    assert!(read.is_err(), "lecture d'une table non déclarée acceptée");

    // Rejouable : base déjà stricte, socle déjà en place
    enable_strict_mode(&client)
        .await
        .expect("mode strict rejoué");
    let second = install_foundation(
        &client,
        &common::host(common::TEST_HOST),
        &NodeId::new("n2"),
        &batch,
    )
    .await
    .expect("socle rejoué");
    assert!(!second.installed);
    assert_eq!(first.checksum, second.checksum);
}

#[tokio::test]
async fn strict_mode_keeps_existing_data() {
    let client = common::blank_db("strict", "donnees").await;
    client
        .query("DEFINE TABLE gardee SCHEMALESS; CREATE gardee:1 SET x = 1;")
        .await
        .expect("requête")
        .check()
        .expect("préparation");
    enable_strict_mode(&client).await.expect("mode strict");
    let mut response = client
        .query("RETURN (SELECT VALUE x FROM ONLY gardee:1);")
        .await
        .expect("lecture");
    let kept: Option<i64> = response.take(0).expect("valeur");
    assert_eq!(kept, Some(1));
}
