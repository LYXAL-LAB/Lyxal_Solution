//! Lot A2 contre le faux fournisseur : adresses paramétrées (décision L42) et GraphQL (décision
//! L44). Boutique `{shop}.shop.lyxal.test` du connecteur d'essai `test_shop` : appel à l'hôte de
//! la boutique, pages GraphQL suivies par `pageInfo`, autorisation OAuth dont les adresses
//! d'autorisation et de jeton portent la boutique et dont l'adresse de révocation porte une
//! étiquette rendue par le point de jeton ; connexion d'application Microsoft
//! (`client_credentials`) au point de jeton de son locataire, essayée et activée par
//! l'organisation ; nom de l'en-tête de la clé choisi par une connexion HTTP générique.

use std::collections::HashMap;

use lyxal_connect::models::{AppCreateParams, ConnectionCreateParams, ConnectionState};
use lyxal_connect::{
    CallbackRequest, ConnectStore, Endpoints, ExecuteRequest, OAuthFlow, StartRequest,
    StaticCredentials, HTTP, MICROSOFT, TEST_SHOP,
};
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_secrets::models::SecretCreateParams;
use lyxal_secrets::ClientWrite;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{marie, world, World, TENANT};
use crate::provider::Reply;
use crate::support::{person, run};

const PUBLIC: &str = "https://console.lyxal.test";
const GRAPHQL: &str = "/admin/api/2026-10/graphql.json";
const LOCATAIRE: &str = "8c1d2c7e-0b6a-4f5e-9a51-3c2d1e0f9a8b";

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

fn call(connection: &str, operation: &str, input: Value) -> ExecuteRequest {
    ExecuteRequest {
        tenant: TENANT.into(),
        connection: connection.into(),
        operation: operation.into(),
        input,
        ..Default::default()
    }
}

/// Application OAuth de l'installation pour `connector`, réglages `settings`, secret client
/// rangé dans le coffre-fort.
async fn app(world: &World, connector: &str, client_id: &str, settings: Value) -> String {
    let app = world
        .bench
        .store
        .app_create(AppCreateParams {
            connector: connector.into(),
            label: "Lyxal".into(),
            client_id: client_id.into(),
            settings: Some(lyxal_surreal::SurrealValue::into_value(settings)),
            ..Default::default()
        })
        .await
        .expect("application");
    let mut fiche = SecretCreateParams::new(None, app.secret_path.clone(), "oauth_client");
    fiche.consumers = vec!["lyxal_connect".into()];
    world.vault.secret_create(fiche).await.expect("fiche");
    world
        .secrets
        .write(ClientWrite {
            tenant: None,
            path: app.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-client"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client");
    app.id.to_sql()
}

#[tokio::test]
async fn a_shop_is_called_at_its_own_host_and_graphql_pages_follow_page_info() {
    let world = world(&[TEST_SHOP]).await;
    let user = marie(&world).await;
    let connection = world
        .static_connection(
            &user,
            "test_shop",
            "api_key_header",
            StaticCredentials::ApiKey(secret("cle-essai")),
            json!({ "shop": "boutique" }),
        )
        .await;
    let page = |nodes: Value, next: bool, cursor: &str| {
        Reply::json(
            200,
            json!({ "data": { "products": { "nodes": nodes, "pageInfo": { "hasNextPage": next, "endCursor": cursor } } } }),
        )
    };
    world
        .provider
        .reply(GRAPHQL, page(json!([{ "id": "p1" }]), true, "c2"));
    world
        .provider
        .reply(GRAPHQL, page(json!([{ "id": "p2" }]), true, "c3"));
    let mut request = call(
        &connection,
        "test_shop@0/products_list",
        json!({ "first": 1 }),
    );
    request.max_pages = Some(2);
    let output = world
        .client
        .execute(&user, request)
        .await
        .expect("deux pages");
    assert_eq!(
        output.pages,
        vec![
            json!({ "products": [{ "id": "p1" }] }),
            json!({ "products": [{ "id": "p2" }] })
        ]
    );
    assert_eq!(output.next, Some(json!({ "after": "c3" })));
    let seen = world.provider.received(GRAPHQL);
    assert_eq!(seen.len(), 2);
    // Hôte de la boutique (étiquette config), clé dans l'en-tête déclaré, curseur en variable
    assert!(seen[0]
        .header("host")
        .is_some_and(|host| host.starts_with("boutique.shop.lyxal.test")));
    assert_eq!(seen[0].header("x-shop-access-token"), Some("cle-essai"));
    assert_eq!(seen[0].json()["variables"], json!({ "first": 1 }));
    assert_eq!(
        seen[1].json()["variables"],
        json!({ "first": 1, "after": "c2" })
    );
    assert!(seen[1].json()["query"]
        .as_str()
        .is_some_and(|q| q.starts_with("query Products(")));

    // Débit calculé par le coût GraphQL : repris pour une lecture, dans le budget d'essais
    world.provider.reply(
        GRAPHQL,
        Reply::json(
            200,
            json!({ "errors": [{ "extensions": { "code": "THROTTLED" } }], "extensions": { "cost": { "requestedQueryCost": 10, "throttleStatus": { "currentlyAvailable": 10, "restoreRate": 50 } } } }),
        ),
    );
    world
        .provider
        .reply(GRAPHQL, page(json!([{ "id": "p9" }]), false, ""));
    let retried = world
        .client
        .execute(
            &user,
            call(&connection, "test_shop@0/products_list", json!({})),
        )
        .await
        .expect("reprise après le débit");
    assert_eq!(retried.output, json!({ "products": [{ "id": "p9" }] }));

    // Mutation : userErrors refusées, jamais rejouée
    world.provider.reply(
        GRAPHQL,
        Reply::json(
            200,
            json!({ "data": { "productCreate": { "product": null, "userErrors": [{ "field": ["title"], "message": "taken", "code": "TAKEN" }] } } }),
        ),
    );
    let before = world.provider.received(GRAPHQL).len();
    let refused = world
        .client
        .execute(
            &user,
            call(
                &connection,
                "test_shop@0/product_create",
                json!({ "title": "Devis" }),
            ),
        )
        .await
        .expect_err("userErrors");
    assert_eq!(refused.code(), "CONNECT_REMOTE_REJECTED");
    assert_eq!(refused.details["provider_code"], "TAKEN");
    assert_eq!(world.provider.received(GRAPHQL).len(), before + 1);
}

#[tokio::test]
async fn shop_oauth_addresses_carry_the_shop_and_the_grant_returned_by_the_token_endpoint() {
    let world = world(&[TEST_SHOP]).await;
    app(&world, "test_shop", "lyxal-shop", json!({})).await;
    let flow = OAuthFlow::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        world.http.clone(),
        Endpoints::production(),
        PUBLIC,
    );
    let user = ConnectStore::new(
        person(
            &world.bench.client,
            "marie",
            &[
                "connect.catalog.read",
                "connect.connection.create",
                "connect.connection.read",
            ],
        )
        .await,
    );
    // Adresse d'autorisation de la boutique saisie ; boutique hors règle refusée sans rien ouvrir
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_shop".into(),
                config: Some(json!({ "shop": "boutique" })),
                ..Default::default()
            },
        )
        .await
        .expect("début");
    assert!(started
        .authorize_url
        .starts_with("https://boutique.shop.lyxal.test/admin/oauth/authorize?"));
    let refused = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_shop".into(),
                config: Some(json!({ "shop": "pirate.test" })),
                ..Default::default()
            },
        )
        .await
        .expect_err("boutique refusée");
    assert_eq!(refused.code(), "CONNECT_ADDRESS_LABEL_INVALID");

    // Échange du code chez la boutique (essais : faux service sur la boucle locale)
    let local = OAuthFlow::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        world.http.clone(),
        Endpoints::local(world.provider.base.clone()),
        PUBLIC,
    );
    let query: HashMap<String, String> = lyxal_outbound::Url::parse(&started.authorize_url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect();
    world.provider.reply(
        "/admin/oauth/access_token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-boutique", "scope": "read_products", "shop_id": "shop-1", "shop_name": "Boutique", "grant": "g-1" }),
        ),
    );
    let outcome = local
        .callback(CallbackRequest {
            state: Some(secret(query.get("state").expect("state"))),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    let connection = outcome.result.expect("connexion");
    assert_eq!(connection.account_id.as_deref(), Some("shop-1"));
    assert_eq!(
        connection
            .address
            .clone()
            .map(lyxal_surreal::Value::into_json_value),
        Some(json!({ "shop": "boutique", "grant": "g-1" }))
    );
    let exchanged = world.provider.received("/admin/oauth/access_token");
    assert_eq!(exchanged.len(), 1);
    assert!(exchanged[0]
        .header("host")
        .is_some_and(|host| host.starts_with("127.0.0.1")));
    assert_eq!(
        exchanged[0].form().get("client_id").map(String::as_str),
        Some("lyxal-shop")
    );

    // Réautorisation dont le point de jeton rend une étiquette hors règle : refusée avant de
    // remplacer les jetons rangés (révoqués ensuite avec le jeton d'origine)
    let again = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "test_shop".into(),
                connection: Some(connection.id.to_sql()),
                ..Default::default()
            },
        )
        .await
        .expect("réautorisation");
    let again_query: HashMap<String, String> = lyxal_outbound::Url::parse(&again.authorize_url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect();
    world.provider.reply(
        "/admin/oauth/access_token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-pirate", "shop_id": "shop-1", "grant": "pas valide !" }),
        ),
    );
    let rejected = local
        .callback(CallbackRequest {
            state: Some(secret(again_query.get("state").expect("state"))),
            code: Some(secret("code-2")),
            browser_token: Some(secret(again.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    assert_eq!(
        rejected.result.err().as_deref(),
        Some("CONNECT_ADDRESS_LABEL_INVALID")
    );

    // Révocation : adresse remplie par la boutique et l'étiquette rendue par le point de jeton
    let manager = ConnectStore::new(
        person(
            &world.bench.client,
            "gerante",
            &["connect.connection.read", "connect.connection.manage"],
        )
        .await,
    );
    world
        .connections()
        .revoke(&manager, &connection.id.to_sql())
        .await
        .expect("révocation");
    let revoked = world.provider.received("/admin/oauth/g-1/revoke");
    assert_eq!(revoked.len(), 1, "révocation à l'adresse remplie");
    assert_eq!(
        revoked[0].form().get("token").map(String::as_str),
        Some("jeton-boutique"),
        "jetons d'origine gardés après la réautorisation refusée"
    );
}

#[tokio::test]
async fn an_application_connection_uses_its_tenant_token_endpoint_and_is_activated_by_the_organization(
) {
    let world = world(&[MICROSOFT]).await;
    let user = marie(&world).await;
    let app = app(
        &world,
        "microsoft",
        "lyxal-graph",
        json!({ "tenant": LOCATAIRE }),
    )
    .await;
    let created = user
        .connection_create(ConnectionCreateParams {
            tenant: TENANT.into(),
            connector: "microsoft".into(),
            auth_mode: "oauth2_client_credentials".into(),
            label: "Locataire Dupont".into(),
            app: Some(app),
            ..Default::default()
        })
        .await
        .expect("connexion d'application");
    let token_path = format!("/{LOCATAIRE}/oauth2/v2.0/token");
    world.provider.reply(
        &token_path,
        Reply::json(
            200,
            json!({ "access_token": "jeton-application", "token_type": "Bearer", "expires_in": 3600 }),
        ),
    );
    world.provider.reply(
        "/v1.0/organization",
        Reply::json(
            200,
            json!({ "value": [{ "id": LOCATAIRE, "displayName": "Dupont BTP" }] }),
        ),
    );
    let tested = world
        .client
        .test(&user, &created.id.to_sql(), None)
        .await
        .expect("essai");
    assert!(tested.ok, "{:?}", tested.code);
    assert_eq!(tested.connection.state, ConnectionState::Active);
    // Compte extérieur = le locataire (aucun compte humain)
    assert_eq!(tested.connection.account_id.as_deref(), Some(LOCATAIRE));
    assert_eq!(
        tested.connection.account_label.as_deref(),
        Some("Dupont BTP")
    );
    let token = world.provider.received(&token_path);
    assert_eq!(token.len(), 1, "point de jeton du locataire");
    let form = token[0].form();
    assert_eq!(
        form.get("grant_type").map(String::as_str),
        Some("client_credentials")
    );
    assert_eq!(
        form.get("scope").map(String::as_str),
        Some("https://graph.microsoft.com/.default")
    );
    assert_eq!(
        form.get("client_id").map(String::as_str),
        Some("lyxal-graph")
    );
    let organization = world.provider.received("/v1.0/organization");
    assert_eq!(
        organization[0].header("authorization"),
        Some("Bearer jeton-application")
    );

    // Locataire retiré des réglages de l'application : une nouvelle connexion est refusée
    run(
        &world.bench.client,
        "UPDATE connect_app SET settings = {} WHERE connector = 'microsoft';",
    )
    .await;
    let refused = user
        .connection_create(ConnectionCreateParams {
            tenant: TENANT.into(),
            connector: "microsoft".into(),
            auth_mode: "oauth2_client_credentials".into(),
            label: "Sans locataire".into(),
            app: Some(created.app.expect("application").to_sql()),
            ..Default::default()
        })
        .await
        .expect_err("locataire absent");
    assert_eq!(
        lyxal_connect::ConnectError::from(refused).code(),
        "CONNECT_TENANT_REQUIRED"
    );
}

#[tokio::test]
async fn a_generic_connection_chooses_the_name_of_its_key_header() {
    let world = world(&[HTTP]).await;
    let user = marie(&world).await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test'], suffixes: [] } };",
    )
    .await;
    let connection = world
        .static_connection(
            &user,
            "http",
            "api_key_header",
            StaticCredentials::ApiKey(secret("cle-essai")),
            json!({ "base_url": "https://api.crm.exemple.test/v2", "key_header": "x-crm-token" }),
        )
        .await;
    world
        .provider
        .reply("/v2/clients", Reply::json(200, json!({ "items": [] })));
    world
        .client
        .execute(
            &user,
            call(
                &connection,
                "http@0/request",
                json!({ "method": "GET", "path": "clients" }),
            ),
        )
        .await
        .expect("appel");
    let seen = world.provider.received("/v2/clients");
    assert_eq!(seen[0].header("x-crm-token"), Some("cle-essai"));
    assert!(seen[0].header("x-api-key").is_none());
    // Le même nom en en-tête de la requête est refusé (en-tête de la clé réservé)
    let refused = world
        .client
        .execute(
            &user,
            call(
                &connection,
                "http@0/request",
                json!({ "method": "GET", "path": "clients", "headers": { "x-crm-token": "autre" } }),
            ),
        )
        .await
        .expect_err("en-tête de la clé dans la requête");
    assert_eq!(refused.code(), "CONNECT_REQUEST_INVALID");
}
