//! Lot A2 contre le faux fournisseur : adresses paramétrées (décision L42) et GraphQL (décision
//! L44). Boutique `{shop}.shop.lyxal.test` du connecteur d'essai `test_shop` : appel à l'hôte de
//! la boutique, pages GraphQL suivies par `pageInfo`, autorisation OAuth dont les adresses
//! d'autorisation et de jeton portent la boutique et dont l'adresse de révocation porte une
//! étiquette rendue par le point de jeton ; connexion d'application Microsoft
//! (`client_credentials`) au point de jeton de son locataire, essayée et activée par
//! l'organisation ; nom de l'en-tête de la clé choisi par une connexion HTTP générique ; OAuth 2.0
//! du connecteur HTTP générique (application propre à une connexion, points de jeton, de
//! révocation et d'autorisation saisis, appelés en destination choisie : hôte épinglé, adresse
//! résolue interne refusée sans envoi ; adresse de base saisie au début de l'autorisation et
//! appelée avec le jeton reçu ; une seule connexion par application même quand deux parcours
//! ouverts avec elle reviennent ; application supprimée avec sa connexion).

use std::collections::HashMap;

use lyxal_connect::models::{AppCreateParams, ConnectionCreateParams, ConnectionState};
use lyxal_connect::{
    CallbackRequest, ConnectStore, Endpoints, ExecuteRequest, OAuthFlow, StartRequest,
    StaticCredentials, HTTP, MICROSOFT, TEST_REGION, TEST_SHOP,
};
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_secrets::models::{SecretCreateParams, SecretGetParams};
use lyxal_secrets::ClientWrite;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{marie, world, World, TENANT};
use crate::provider::Reply;
use crate::support::{person, run, value};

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
pub async fn app(world: &World, connector: &str, client_id: &str, settings: Value) -> String {
    let secret = json!({ "client_secret": "secret-client" });
    app_with_secret(world, connector, client_id, settings, &secret).await
}

/// Comme [`app`], au secret `secret` : secret client et parties des en-têtes joints au jeton
/// (`{ "client_secret": …, "developer_token": … }`).
pub async fn app_with_secret(
    world: &World,
    connector: &str,
    client_id: &str,
    settings: Value,
    secret: &Value,
) -> String {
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
            value: SecretBytes::new(secret.to_string().into_bytes()).expect("valeur"),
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

/// Connexion à la région choisie : appel à l'hôte écrit dans le paquet, filtres d'une lecture en
/// POST renvoyés avec chaque page, adresse suivante d'une autre région refusée sans envoi.
#[tokio::test]
async fn a_region_is_called_at_its_own_host_and_never_leaves_it() {
    let world = world(&[TEST_REGION]).await;
    let user = marie(&world).await;
    let mut connections = Vec::new();
    for region in ["eu", "au"] {
        connections.push(
            world
                .static_connection(
                    &user,
                    "test_region",
                    "bearer",
                    StaticCredentials::Bearer(secret("jeton-essai")),
                    json!({ "region": region }),
                )
                .await,
        );
    }
    let search = "/v1/items/search";
    for (connection, host) in connections
        .iter()
        .zip(["api.eu.region.lyxal.test", "api.region.lyxal.com.test"])
    {
        let before = world.provider.received(search).len();
        world.provider.reply(
            search,
            Reply::json(
                200,
                json!({ "items": [{ "id": "e-1" }], "next": format!("https://{host}{search}?page=2") }),
            ),
        );
        world.provider.reply(
            search,
            Reply::json(200, json!({ "items": [{ "id": "e-2" }] })),
        );
        let mut request = call(
            connection,
            "test_region@0/item_search",
            json!({ "status": ["draft"] }),
        );
        request.max_pages = Some(5);
        let found = world.client.execute(&user, request).await.expect("pages");
        assert_eq!(
            found.output,
            json!([{ "items": [{ "id": "e-1" }] }, { "items": [{ "id": "e-2" }] }])
        );
        let seen = &world.provider.received(search)[before..];
        assert_eq!(seen.len(), 2);
        for page in seen {
            assert_eq!(page.header("host"), Some(host));
            assert_eq!(page.json(), json!({ "status": ["draft"] }));
            assert_eq!(page.header("content-type"), Some("application/json"));
        }
        assert_eq!(seen[1].query, vec![("page".to_string(), "2".to_string())]);
    }
    // Adresse suivante d'une autre région, pourtant déclarée par le connecteur : refusée
    world.provider.reply(
        "/v1/items",
        Reply::json(
            200,
            json!({ "items": [], "next": "https://api.region.lyxal.test/v1/items?page=2" }),
        ),
    );
    let mut request = call(&connections[0], "test_region@0/item_list", json!({}));
    request.max_pages = Some(5);
    let refused = world
        .client
        .execute(&user, request)
        .await
        .expect_err("autre région");
    assert_eq!(refused.code(), "CONNECT_DESTINATION_FORBIDDEN");
    assert_eq!(world.provider.received("/v1/items").len(), 1);
}

/// Parcours OAuth d'une région : adresse d'autorisation, point de jeton et « qui suis-je » de
/// cette région ; région inconnue refusée sans rien ouvrir.
#[tokio::test]
async fn oauth_follows_the_accounts_host_of_the_chosen_region() {
    let world = world(&[TEST_REGION]).await;
    // Partie de l'en-tête que la région `au` exige de chaque requête, demande de jeton comprise
    let credentials = json!({ "client_secret": "secret-client", "acces_essai": "acces-exemple" });
    app_with_secret(
        &world,
        "test_region",
        "lyxal-region",
        json!({}),
        &credentials,
    )
    .await;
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
    let flow = |endpoints: Endpoints| {
        OAuthFlow::new(
            world.bench.store.clone(),
            world.secrets.clone(),
            world.http.clone(),
            endpoints,
            PUBLIC,
        )
    };
    let start = |region: Option<&str>| StartRequest {
        tenant: TENANT.into(),
        connector: "test_region".into(),
        config: region.map(|region| json!({ "region": region })),
        ..Default::default()
    };
    let production = flow(Endpoints::production());
    let refused = production
        .start(&user, start(Some("cn")))
        .await
        .expect_err("région inconnue");
    assert_eq!(refused.code(), "CONNECT_ADDRESS_LABEL_INVALID");
    let default = production.start(&user, start(None)).await.expect("début");
    assert!(default
        .authorize_url
        .starts_with("https://comptes.eu.region.lyxal.test/oauth/authorize?"));
    let started = production
        .start(&user, start(Some("au")))
        .await
        .expect("début");
    assert!(started
        .authorize_url
        .starts_with("https://comptes.region.lyxal.com.test/oauth/authorize?"));
    let query: HashMap<String, String> = lyxal_outbound::Url::parse(&started.authorize_url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect();
    world.provider.reply(
        "/oauth/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-region", "refresh_token": "suite", "expires_in": 3600, "scope": "items.read" }),
        ),
    );
    world.provider.reply(
        "/v1/me",
        Reply::json(
            200,
            json!({ "account_id": "c-1", "account_label": "Atelier" }),
        ),
    );
    let outcome = flow(Endpoints::local(world.provider.base.clone()))
        .with_client(world.client.clone())
        .callback(CallbackRequest {
            state: Some(secret(query.get("state").expect("state"))),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    let connection = outcome.result.expect("connexion");
    assert_eq!(connection.account_id.as_deref(), Some("c-1"));
    assert_eq!(
        connection
            .address
            .clone()
            .map(lyxal_surreal::Value::into_json_value),
        Some(json!({ "region": "au" }))
    );
    // Point de jeton : faux service local à la place de l'hôte (celui de la région est contrôlé
    // par tests/it/environments.rs)
    assert_eq!(world.provider.received("/oauth/token").len(), 1);
    assert_eq!(
        world.provider.received("/v1/me")[0].header("host"),
        Some("api.region.lyxal.com.test")
    );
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

/// Session d'une administratrice du CRM : applications et connexions de l'organisation alpha.
async fn crm_admin(world: &World) -> ConnectStore {
    ConnectStore::new(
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
    )
}

/// Application propre à une connexion HTTP générique (adresses saisies `settings`), créée au nom
/// de `user` avec son secret client.
async fn crm_app(world: &World, user: &ConnectStore, client_id: &str, settings: Value) -> String {
    world
        .connections()
        .create_dedicated_app(
            user,
            AppCreateParams {
                tenant: Some(TENANT.into()),
                connector: "http".into(),
                label: format!("CRM {client_id}"),
                client_id: client_id.into(),
                settings: Some(lyxal_surreal::SurrealValue::into_value(settings)),
                ..Default::default()
            },
            &secret(&format!("secret-{client_id}")),
        )
        .await
        .expect("application propre")
        .id
        .to_sql()
}

#[tokio::test]
async fn a_generic_application_connection_gets_its_token_at_the_typed_address() {
    let world = world(&[HTTP]).await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test', 'sso.crm.exemple.test', 'interne.exemple.test'], suffixes: [] } };",
    )
    .await;
    let user = crm_admin(&world).await;
    let app = crm_app(
        &world,
        &user,
        "crm-robot",
        json!({ "token_url": "https://sso.crm.exemple.test/oauth/token", "scopes": ["clients.read"], "client_auth": "client_secret_post" }),
    )
    .await;
    // Application partagée par erreur : refusée par Rust, rien n'est rangé
    let shared = world
        .connections()
        .create_dedicated_app(
            &user,
            AppCreateParams {
                tenant: Some(TENANT.into()),
                connector: "http".into(),
                label: "CRM".into(),
                client_id: "crm".into(),
                settings: Some(lyxal_surreal::SurrealValue::into_value(
                    json!({ "token_url": "https://pirate.exemple.test/oauth/token" }),
                )),
                ..Default::default()
            },
            &secret("secret"),
        )
        .await
        .expect_err("hôte non permis");
    assert_eq!(shared.code(), "CONNECT_DESTINATION_FORBIDDEN");
    let created = user
        .connection_create(ConnectionCreateParams {
            tenant: TENANT.into(),
            connector: "http".into(),
            auth_mode: "oauth2_client_credentials".into(),
            label: "CRM robot".into(),
            config: Some(lyxal_surreal::SurrealValue::into_value(
                json!({ "base_url": "https://api.crm.exemple.test/v2" }),
            )),
            app: Some(app.clone()),
            ..Default::default()
        })
        .await
        .expect("connexion d'application");
    world.provider.reply(
        "/oauth/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-robot", "token_type": "Bearer", "expires_in": 3600 }),
        ),
    );
    world
        .provider
        .reply("/v2", Reply::json(200, json!({ "ok": true })));
    let tested = world
        .client
        .test(&user, &created.id.to_sql(), None)
        .await
        .expect("essai");
    assert!(tested.ok, "{:?}", tested.code);
    assert_eq!(tested.connection.state, ConnectionState::Active);
    let token = world.provider.received("/oauth/token");
    assert_eq!(token.len(), 1, "point de jeton saisi appelé une fois");
    assert_eq!(token[0].header("host"), Some("sso.crm.exemple.test"));
    let form = token[0].form();
    assert_eq!(
        form.get("grant_type").map(String::as_str),
        Some("client_credentials")
    );
    assert_eq!(form.get("scope").map(String::as_str), Some("clients.read"));
    assert_eq!(
        form.get("client_secret").map(String::as_str),
        Some("secret-crm-robot")
    );
    let called = world.provider.received("/v2");
    assert_eq!(
        called[0].header("authorization"),
        Some("Bearer jeton-robot")
    );

    // Point de jeton dont le nom résout vers un réseau interne : refusé par lyxal_outbound, rien
    // n'est envoyé, l'adresse n'apparaît pas dans l'erreur
    let internal = crm_app(
        &world,
        &user,
        "crm-interne",
        json!({ "token_url": "https://interne.exemple.test/oauth/token" }),
    )
    .await;
    let refused = user
        .connection_create(ConnectionCreateParams {
            tenant: TENANT.into(),
            connector: "http".into(),
            auth_mode: "oauth2_client_credentials".into(),
            label: "CRM interne".into(),
            config: Some(lyxal_surreal::SurrealValue::into_value(
                json!({ "base_url": "https://api.crm.exemple.test/v2" }),
            )),
            app: Some(internal),
            ..Default::default()
        })
        .await
        .expect("connexion");
    let failed = world
        .client
        .test(&user, &refused.id.to_sql(), None)
        .await
        .expect("essai rendu");
    assert!(!failed.ok);
    assert_eq!(
        failed.code.as_deref(),
        Some("CONNECT_DESTINATION_FORBIDDEN")
    );
    assert_eq!(world.provider.received("/oauth/token").len(), 1);

    // Suppression : l'application propre part avec la connexion, secret client détruit
    world
        .connections()
        .delete(&user, &created.id.to_sql())
        .await
        .expect("suppression");
    let gone = world
        .bench
        .store
        .app_get(lyxal_connect::models::AppRefParams {
            app: app.clone(),
            language: None,
        })
        .await
        .expect_err("application supprimée");
    assert_eq!(
        lyxal_connect::ConnectError::from(gone).code(),
        "CONNECT_APP_NOT_FOUND"
    );
    let purged = world
        .vault
        .secret_get(SecretGetParams::by_path(
            Some(TENANT.into()),
            format!(
                "connect/apps/{}/client_secret",
                app.trim_start_matches("connect_app:")
            ),
        ))
        .await
        .expect_err("secret client détruit");
    assert!(purged.is_business_code("SECRETS_SECRET_NOT_FOUND"));
}

/// Sans pointeur du compte, ou pointeur absent de la réponse : le compte extérieur est
/// l'application propre à la connexion, jamais un refus.
#[tokio::test]
async fn a_generic_oauth_authorization_without_an_account_is_named_by_its_own_application() {
    let world = world(&[HTTP]).await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test', 'sso.crm.exemple.test'], suffixes: [] } };",
    )
    .await;
    let user = crm_admin(&world).await;
    for (client, pointer) in [("crm-sans", None), ("crm-absent", Some("/user_id"))] {
        let mut settings = json!({
            "authorize_url": "https://sso.crm.exemple.test/oauth/authorize",
            "token_url": "https://sso.crm.exemple.test/oauth/token",
            "scopes": ["clients.read"]
        });
        if let Some(pointer) = pointer {
            settings["account_id_pointer"] = json!(pointer);
        }
        let app = crm_app(&world, &user, client, settings).await;
        let flow = OAuthFlow::new(
            world.bench.store.clone(),
            world.secrets.clone(),
            world.http.clone(),
            Endpoints::local(world.provider.base.clone()),
            PUBLIC,
        )
        .with_client(world.client.clone());
        let started = flow
            .start(
                &user,
                StartRequest {
                    tenant: TENANT.into(),
                    connector: "http".into(),
                    app: Some(app.clone()),
                    label: Some(client.into()),
                    config: Some(json!({ "base_url": "https://api.crm.exemple.test/v2" })),
                    ..Default::default()
                },
            )
            .await
            .expect("début");
        let query: HashMap<String, String> = lyxal_outbound::Url::parse(&started.authorize_url)
            .expect("adresse")
            .query_pairs()
            .into_owned()
            .collect();
        world.provider.reply(
            "/oauth/token",
            Reply::json(
                200,
                json!({ "access_token": "jeton-crm", "expires_in": 3600 }),
            ),
        );
        let outcome = flow
            .callback(CallbackRequest {
                state: Some(secret(query.get("state").expect("state"))),
                code: Some(secret("code-crm")),
                browser_token: Some(secret(started.browser_token.expose_secret())),
                ..Default::default()
            })
            .await;
        let connection = outcome.result.expect("connexion");
        let expected = format!("app:{}", app.trim_start_matches("connect_app:"));
        assert_eq!(connection.account_id.as_deref(), Some(expected.as_str()));
    }
}

#[tokio::test]
async fn a_generic_oauth_authorization_uses_the_typed_addresses_of_its_own_application() {
    let world = world(&[HTTP]).await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test', 'sso.crm.exemple.test'], suffixes: [] } };",
    )
    .await;
    let user = crm_admin(&world).await;
    let app = crm_app(
        &world,
        &user,
        "crm-code",
        json!({
            "authorize_url": "https://sso.crm.exemple.test/oauth/authorize",
            "token_url": "https://sso.crm.exemple.test/oauth/token",
            "revoke_url": "https://sso.crm.exemple.test/oauth/revoke",
            "scopes": ["clients.read"],
            "account_id_pointer": "/user_id"
        }),
    )
    .await;
    // Faux service des essais pour les adresses déclarées : jamais utilisé pour une adresse saisie
    let flow = OAuthFlow::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        world.http.clone(),
        Endpoints::local(world.provider.base.clone()),
        PUBLIC,
    );
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "http".into(),
                app: Some(app.clone()),
                label: Some("CRM".into()),
                config: Some(json!({ "base_url": "https://api.crm.exemple.test/v2" })),
                ..Default::default()
            },
        )
        .await
        .expect("début");
    assert!(started
        .authorize_url
        .starts_with("https://sso.crm.exemple.test/oauth/authorize?"));
    let query: HashMap<String, String> = lyxal_outbound::Url::parse(&started.authorize_url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect();
    assert_eq!(query.get("client_id").map(String::as_str), Some("crm-code"));
    assert_eq!(query.get("scope").map(String::as_str), Some("clients.read"));
    assert_eq!(
        query.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    world.provider.reply(
        "/oauth/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-crm", "refresh_token": "renouv-crm", "expires_in": 3600, "user_id": "u-42" }),
        ),
    );
    let outcome = flow
        .callback(CallbackRequest {
            state: Some(secret(query.get("state").expect("state"))),
            code: Some(secret("code-crm")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    let connection = outcome.result.expect("connexion");
    assert_eq!(connection.account_id.as_deref(), Some("u-42"));
    assert_eq!(
        connection.app.as_ref().map(ToSql::to_sql).as_deref(),
        Some(app.as_str())
    );
    let exchanged = world.provider.received("/oauth/token");
    assert_eq!(exchanged.len(), 1);
    assert_eq!(exchanged[0].header("host"), Some("sso.crm.exemple.test"));
    let form = exchanged[0].form();
    assert_eq!(
        form.get("grant_type").map(String::as_str),
        Some("authorization_code")
    );
    assert!(form.contains_key("code_verifier"));

    // Adresse de base saisie au début de l'autorisation : gardée par la connexion, appelée avec
    // le jeton reçu
    assert_eq!(
        connection.config.clone().into_json_value(),
        json!({ "base_url": "https://api.crm.exemple.test/v2" })
    );
    world
        .provider
        .reply("/v2/clients", Reply::json(200, json!({ "items": [] })));
    world
        .client
        .execute(
            &user,
            call(
                &connection.id.to_sql(),
                "http@0/request",
                json!({ "method": "GET", "path": "clients" }),
            ),
        )
        .await
        .expect("appel avec la connexion OAuth");
    let called = world.provider.received("/v2/clients");
    assert_eq!(called.len(), 1);
    assert_eq!(called[0].header("host"), Some("api.crm.exemple.test"));
    assert_eq!(called[0].header("authorization"), Some("Bearer jeton-crm"));

    // Une seconde autorisation avec la même application est refusée (une seule connexion)
    let again = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "http".into(),
                app: Some(app.clone()),
                ..Default::default()
            },
        )
        .await
        .expect_err("application déjà servie");
    assert_eq!(again.code(), "CONNECT_APP_IN_USE");

    // Suppression : révocation à l'adresse saisie, puis application et secrets détruits
    world
        .connections()
        .delete(&user, &connection.id.to_sql())
        .await
        .expect("suppression");
    let revoked = world.provider.received("/oauth/revoke");
    assert_eq!(revoked.len(), 1, "révocation à l'adresse saisie");
    assert_eq!(revoked[0].header("host"), Some("sso.crm.exemple.test"));
    assert_eq!(
        revoked[0].form().get("token").map(String::as_str),
        Some("renouv-crm")
    );
    let gone = world
        .bench
        .store
        .app_get(lyxal_connect::models::AppRefParams {
            app,
            language: None,
        })
        .await
        .expect_err("application supprimée");
    assert_eq!(
        lyxal_connect::ConnectError::from(gone).code(),
        "CONNECT_APP_NOT_FOUND"
    );
}

#[tokio::test]
async fn two_authorizations_opened_with_the_same_dedicated_application_give_one_connection() {
    let world = world(&[HTTP]).await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test', 'sso.crm.exemple.test'], suffixes: [] } };",
    )
    .await;
    let user = crm_admin(&world).await;
    let app = crm_app(
        &world,
        &user,
        "crm-double",
        json!({
            "authorize_url": "https://sso.crm.exemple.test/oauth/authorize",
            "token_url": "https://sso.crm.exemple.test/oauth/token",
            "account_id_pointer": "/user_id"
        }),
    )
    .await;
    let flow = OAuthFlow::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        world.http.clone(),
        Endpoints::local(world.provider.base.clone()),
        PUBLIC,
    );
    // Deux parcours ouverts avant tout retour : l'application est encore libre pour les deux
    let mut started = Vec::new();
    for _ in 0..2 {
        started.push(
            flow.start(
                &user,
                StartRequest {
                    tenant: TENANT.into(),
                    connector: "http".into(),
                    app: Some(app.clone()),
                    config: Some(json!({ "base_url": "https://api.crm.exemple.test/v2" })),
                    ..Default::default()
                },
            )
            .await
            .expect("début"),
        );
    }
    let mut outcomes = Vec::new();
    for (index, begun) in started.iter().enumerate() {
        let state = lyxal_outbound::Url::parse(&begun.authorize_url)
            .expect("adresse")
            .query_pairs()
            .find(|(name, _)| name == "state")
            .map(|(_, value)| value.into_owned())
            .expect("state");
        // Comptes extérieurs différents : seule l'application départage les deux retours
        world.provider.reply(
            "/oauth/token",
            Reply::json(
                200,
                json!({ "access_token": format!("jeton-{index}"), "expires_in": 3600, "user_id": format!("u-{index}") }),
            ),
        );
        outcomes.push(
            flow.callback(CallbackRequest {
                state: Some(secret(&state)),
                code: Some(secret("code-crm")),
                browser_token: Some(secret(begun.browser_token.expose_secret())),
                ..Default::default()
            })
            .await,
        );
    }
    let first = outcomes[0].result.as_ref().expect("première connexion");
    assert_eq!(first.account_id.as_deref(), Some("u-0"));
    assert_eq!(
        outcomes[1]
            .result
            .as_ref()
            .expect_err("application déjà servie"),
        "CONNECT_APP_IN_USE"
    );
    let served: i64 = value(
        &world.bench.client,
        &format!("RETURN count(SELECT id FROM connect_connection WHERE app = {app});"),
    )
    .await;
    assert_eq!(served, 1, "une seule connexion pour l'application propre");
    // Parcours refusé : issue notée, jetons rangés pour la connexion refusée détruits
    let refused: String = value(
        &world.bench.client,
        "SELECT VALUE connection_key FROM ONLY connect_oauth_session WHERE outcome = 'CONNECT_APP_IN_USE' LIMIT 1;",
    )
    .await;
    let gone = world
        .vault
        .secret_get(SecretGetParams::by_path(
            Some(TENANT.into()),
            format!("connect/connections/{refused}/credentials"),
        ))
        .await
        .expect_err("jetons de la connexion refusée détruits");
    assert!(gone.is_business_code("SECRETS_SECRET_NOT_FOUND"));
    world
        .vault
        .secret_get(SecretGetParams::by_path(
            Some(TENANT.into()),
            first.secret_path.clone(),
        ))
        .await
        .expect("jetons de la connexion créée gardés");
    // Écriture directe d'une seconde connexion vivante : refusée par l'index unique, même hors
    // des fonctions (deux conclusions simultanées ne passent pas toutes les deux)
    let direct = world
        .bench
        .client
        .query(format!(
            "CREATE connect_connection:intruse CONTENT {{ tenant: {TENANT}, connector: 'http', major: 0, auth_mode: 'oauth2_code', app: {app}, app_dedicated: true, label: 'Intruse', secret_path: 'connect/connections/intruse/credentials', state: 'active', created_by: 'system' }};"
        ))
        .await
        .expect("requête")
        .check()
        .expect_err("seconde connexion sur l'application propre");
    assert!(
        direct
            .to_string()
            .contains("connect_connection_dedicated_app"),
        "{direct}"
    );
}
