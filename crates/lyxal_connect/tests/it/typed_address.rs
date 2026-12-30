//! Connecteurs à l'adresse saisie des lots P1 et P5 : portails et logiciels installés chez l'utilisateur
//! (Opendatasoft, Data Fair, Odoo, PrestaShop, Dolibarr, WordPress, Magento, GitLab). Un nom permis par
//! les réglages mais résolu vers un réseau interne est refusé sans rien envoyer ; la connexion
//! d'application de PrestaShop demande son jeton à la boutique saisie. Le mauvais certificat est
//! essayé dans `lyxal_outbound`, qui fait la poignée de main.

use lyxal_connect::models::{AppCreateParams, ConnectionCreateParams, ConnectionState};
use lyxal_connect::{
    ConnectStore, StaticCredentials, DATA_FAIR, DOLIBARR, GITLAB, MAGENTO, ODOO, OPENDATASOFT,
    PRESTASHOP, WORDPRESS,
};
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::json;

use crate::execute::{marie, request, secret, world, TENANT};
use crate::provider::Reply;
use crate::support::{person, run};

#[tokio::test]
async fn an_internal_address_receives_nothing() {
    let world = world(&[
        OPENDATASOFT,
        DATA_FAIR,
        ODOO,
        PRESTASHOP,
        DOLIBARR,
        WORDPRESS,
        MAGENTO,
        GITLAB,
    ])
    .await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['interne.exemple.test'], suffixes: [] } };",
    )
    .await;
    let user = marie(&world).await;
    let bearer = || StaticCredentials::Bearer(secret("jeton-exemple"));
    let key = || StaticCredentials::ApiKey(secret("jeton-exemple"));
    let basic = || StaticCredentials::Basic {
        username: "identifiant".into(),
        password: secret("jeton-exemple"),
    };
    for (connector, mode, credentials, operation, input) in [
        (
            "opendatasoft",
            "bearer",
            bearer(),
            "dataset_list",
            json!({}),
        ),
        (
            "data_fair",
            "api_key_header",
            key(),
            "dataset_list",
            json!({}),
        ),
        ("odoo", "bearer", bearer(), "user_whoami", json!({})),
        (
            "prestashop",
            "basic",
            basic(),
            "webservice_access_get",
            json!({}),
        ),
        (
            "dolibarr",
            "api_key_header",
            key(),
            "record_list",
            json!({ "resource": "invoices" }),
        ),
        ("wordpress", "basic", basic(), "current_user_get", json!({})),
        ("gitlab", "bearer", bearer(), "user_whoami", json!({})),
        (
            "magento",
            "bearer",
            bearer(),
            "record_list",
            json!({ "resource": "orders" }),
        ),
    ] {
        let connection = world
            .static_connection(
                &user,
                connector,
                mode,
                credentials,
                json!({ "base_url": "https://interne.exemple.test" }),
            )
            .await;
        let refused = world
            .client
            .execute(
                &user,
                request(&connection, &format!("{connector}@0/{operation}"), input),
            )
            .await
            .expect_err("réseau interne");
        assert_eq!(
            refused.code(),
            "CONNECT_DESTINATION_FORBIDDEN",
            "{connector}"
        );
        assert!(!refused.outcome_unknown, "{connector}");
    }
    assert!(world.provider.all().is_empty());
}

#[tokio::test]
async fn a_prestashop_application_gets_its_token_from_the_typed_shop() {
    let world = world(&[PRESTASHOP]).await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['boutique.example'], suffixes: [] } };",
    )
    .await;
    let user = ConnectStore::new(
        person(
            &world.bench.client,
            "claire",
            &[
                "connect.catalog.read",
                "connect.app.manage",
                "connect.connection.read",
                "connect.connection.create",
                "connect.connection.use",
                "connect.connection.manage",
            ],
        )
        .await,
    );
    let app = world
        .connections()
        .create_dedicated_app(
            &user,
            AppCreateParams {
                tenant: Some(TENANT.into()),
                connector: "prestashop".into(),
                label: "Boutique".into(),
                client_id: "lyxal".into(),
                settings: Some(json!({ "token_url": "https://boutique.example/admin-api/access_token", "scopes": ["product_read"], "client_auth": "client_secret_post" }).into_value()),
                ..Default::default()
            },
            &secret("jeton-exemple"),
        )
        .await
        .expect("application de la boutique");
    let created = user
        .connection_create(ConnectionCreateParams {
            tenant: TENANT.into(),
            connector: "prestashop".into(),
            auth_mode: "oauth2_client_credentials".into(),
            label: "Boutique".into(),
            config: Some(json!({ "base_url": "https://boutique.example" }).into_value()),
            app: Some(app.id.to_sql()),
            ..Default::default()
        })
        .await
        .expect("connexion d'application");
    world.provider.reply(
        "/admin-api/access_token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-boutique", "token_type": "Bearer", "expires_in": 3600 }),
        ),
    );
    world.provider.reply(
        "/admin-api/api-clients/infos",
        Reply::json(
            200,
            json!({ "apiClientId": 1, "clientId": "lyxal", "clientName": "Lyxal" }),
        ),
    );
    let tested = world
        .client
        .test(&user, &created.id.to_sql(), None)
        .await
        .expect("essai");
    assert!(tested.ok, "{:?}", tested.code);
    assert_eq!(tested.connection.state, ConnectionState::Active);
    let token = world.provider.received("/admin-api/access_token");
    assert_eq!(token.len(), 1);
    assert_eq!(token[0].header("host"), Some("boutique.example"));
    let form = token[0].form();
    assert_eq!(form.get("scope").map(String::as_str), Some("product_read"));
    assert_eq!(form.get("client_id").map(String::as_str), Some("lyxal"));
    let whoami = world.provider.received("/admin-api/api-clients/infos");
    assert_eq!(
        whoami[0].header("authorization"),
        Some("Bearer jeton-boutique")
    );
}
