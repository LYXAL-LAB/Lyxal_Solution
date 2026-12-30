//! Environnement de test ou production, choisi par la connexion (étiquette `environment`, choix
//! fermé d'hôtes), contre le faux fournisseur : chaque point garde son hôte
//! (`Endpoints::named`), reçu et contrôlé. Parcours OAuth complet de chaque connecteur à
//! autorisation d'une personne : adresse d'autorisation, échange du code, « qui suis-je », appel,
//! renouvellement et révocation restent sur les hôtes de l'environnement choisi ; sans choix,
//! la production. Jeton du bac à sable de Qonto : joint à chaque requête du bac à sable, demande
//! de jeton comprise, jamais à une requête de production. Les connexions d'application, par clé
//! et par session sont prouvées par les cas enregistrés `<opération>.sandbox.json` et
//! `<opération>.production.json`.

use std::collections::{BTreeMap, HashMap};

use lyxal_connect::{
    models::ConnectionView, CallbackRequest, ConnectStore, ExecuteRequest, OAuthFlow, StartRequest,
    StaticCredentials, TEST_AUTH, TEST_DISCOVERY, TEST_REGION,
};
use lyxal_crypto::SecretString;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::addresses::app_with_secret;
use crate::execute::{marie, package, world_named, World, TENANT};
use crate::provider::{Received, Reply};

const STAGING: &str = "x-qonto-staging-token";

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

/// Points d'un environnement d'un connecteur.
struct Points {
    authorize: &'static str,
    token: (&'static str, &'static str),
    api: &'static str,
    /// « Qui suis-je » : hôte, chemin, réponse.
    whoami: Option<(&'static str, &'static str, &'static str)>,
    /// Révocation : hôte, chemin.
    revoke: Option<(&'static str, &'static str)>,
}

/// Connecteur, configuration propre, opération d'essai (cas enregistré), production, test.
type Row = (&'static str, &'static str, &'static str, Points, Points);

const QONTO_ME: &str = r#"{ "organization": { "id": "org-1", "legal_name": "Atelier" } }"#;
const PERSON: &str = r#"{ "sub": "personne-1", "email": "camille@exemple.test" }"#;
const FACTORIAL_ME: &str = r#"{ "data": [{ "company_id": "1042", "name": "Atelier" }] }"#;
const SPENDESK_ME: &str = r#"{ "id": "portefeuille-1", "name": "Atelier" }"#;
const PROCORE_ME: &str = r#"{ "id": 160586, "name": "Camille Exemple" }"#;

fn rows() -> Vec<Row> {
    let points = |authorize, token, api| Points {
        authorize,
        token,
        api,
        whoami: None,
        revoke: None,
    };
    vec![
        (
            "qonto",
            "{}",
            "organization_whoami",
            Points {
                whoami: Some(("thirdparty.qonto.com", "/v2/organization", QONTO_ME)),
                ..points(
                    "https://oauth.qonto.com/oauth2/auth?",
                    ("oauth.qonto.com", "/oauth2/token"),
                    "thirdparty.qonto.com",
                )
            },
            Points {
                whoami: Some((
                    "thirdparty-sandbox.staging.qonto.co",
                    "/v2/organization",
                    QONTO_ME,
                )),
                ..points(
                    "https://oauth-sandbox.staging.qonto.co/oauth2/auth?",
                    ("oauth-sandbox.staging.qonto.co", "/oauth2/token"),
                    "thirdparty-sandbox.staging.qonto.co",
                )
            },
        ),
        (
            "factorial",
            "{}",
            "api_public_credential_list",
            Points {
                whoami: Some((
                    "api.factorialhr.com",
                    "/api/2026-10-01/resources/api_public/credentials",
                    FACTORIAL_ME,
                )),
                ..points(
                    "https://id.factorialhr.com/oauth/authorize?",
                    ("id.factorialhr.com", "/api/oauth/token"),
                    "api.factorialhr.com",
                )
            },
            Points {
                whoami: Some((
                    "api.eu2.demo.factorial.dev",
                    "/api/2026-10-01/resources/api_public/credentials",
                    FACTORIAL_ME,
                )),
                ..points(
                    "https://id.eu2.demo.factorial.dev/oauth/authorize?",
                    ("id.eu2.demo.factorial.dev", "/api/oauth/token"),
                    "api.eu2.demo.factorial.dev",
                )
            },
        ),
        (
            "spendesk",
            "{}",
            "wallet_summary_get",
            Points {
                whoami: Some(("public-api.spendesk.com", "/v1/wallet-summary", SPENDESK_ME)),
                ..points(
                    "https://public-api.spendesk.com/v1/oauth2/authorize?",
                    ("public-api.spendesk.com", "/v1/oauth2/token/create"),
                    "public-api.spendesk.com",
                )
            },
            Points {
                whoami: Some((
                    "public-api.demo.spendesk.com",
                    "/v1/wallet-summary",
                    SPENDESK_ME,
                )),
                ..points(
                    "https://public-api.demo.spendesk.com/v1/oauth2/authorize?",
                    ("public-api.demo.spendesk.com", "/v1/oauth2/token/create"),
                    "public-api.demo.spendesk.com",
                )
            },
        ),
        (
            "helloasso",
            "{}",
            "organization_category_list",
            points(
                "https://auth.helloasso.com/authorize?",
                ("api.helloasso.com", "/oauth2/token"),
                "api.helloasso.com",
            ),
            points(
                "https://auth.helloasso-sandbox.com/authorize?",
                ("api.helloasso-sandbox.com", "/oauth2/token"),
                "api.helloasso-sandbox.com",
            ),
        ),
        (
            "quickbooks",
            r#"{ "realm_id": "9130355377388000" }"#,
            "company_info_get",
            Points {
                whoami: Some((
                    "accounts.platform.intuit.com",
                    "/v1/openid_connect/userinfo",
                    PERSON,
                )),
                revoke: Some(("developer.api.intuit.com", "/v2/oauth2/tokens/revoke")),
                ..points(
                    "https://appcenter.intuit.com/connect/oauth2?",
                    ("oauth.platform.intuit.com", "/oauth2/v1/tokens/bearer"),
                    "quickbooks.api.intuit.com",
                )
            },
            Points {
                whoami: Some((
                    "sandbox-accounts.platform.intuit.com",
                    "/v1/openid_connect/userinfo",
                    PERSON,
                )),
                revoke: Some(("developer.api.intuit.com", "/v2/oauth2/tokens/revoke")),
                ..points(
                    "https://appcenter.intuit.com/connect/oauth2?",
                    ("oauth.platform.intuit.com", "/oauth2/v1/tokens/bearer"),
                    "sandbox-quickbooks.api.intuit.com",
                )
            },
        ),
        (
            "procore",
            "{}",
            "me_get",
            Points {
                whoami: Some(("api.procore.com", "/rest/v1.0/me", PROCORE_ME)),
                revoke: Some(("login.procore.com", "/oauth/revoke")),
                ..points(
                    "https://login.procore.com/oauth/authorize?",
                    ("login.procore.com", "/oauth/token"),
                    "api.procore.com",
                )
            },
            Points {
                whoami: Some(("sandbox.procore.com", "/rest/v1.0/me", PROCORE_ME)),
                revoke: Some(("login-sandbox.procore.com", "/oauth/revoke")),
                ..points(
                    "https://login-sandbox.procore.com/oauth/authorize?",
                    ("login-sandbox.procore.com", "/oauth/token"),
                    "sandbox.procore.com",
                )
            },
        ),
        (
            "inqom",
            "{}",
            "user_internal_access_list",
            Points {
                whoami: Some(("auth.inqom.com", "/identity/connect/userinfo", PERSON)),
                ..points(
                    "https://auth.inqom.com/identity/connect/authorize?",
                    ("auth.inqom.com", "/identity/connect/token"),
                    "api.inqom.com",
                )
            },
            Points {
                whoami: Some((
                    "auth-staging.inqom.com",
                    "/identity/connect/userinfo",
                    PERSON,
                )),
                ..points(
                    "https://auth-staging.inqom.com/identity/connect/authorize?",
                    ("auth-staging.inqom.com", "/identity/connect/token"),
                    "api-staging.inqom.com",
                )
            },
        ),
        // Adresse de l'organisation rendue par le point de jeton (`instance_url`)
        (
            "salesforce",
            "{}",
            "resource_list",
            Points {
                revoke: Some(("exemple.my.salesforce.com", "/services/oauth2/revoke")),
                ..points(
                    "https://login.salesforce.com/services/oauth2/authorize?",
                    ("login.salesforce.com", "/services/oauth2/token"),
                    "exemple.my.salesforce.com",
                )
            },
            Points {
                revoke: Some((
                    "exemple--essai.sandbox.my.salesforce.com",
                    "/services/oauth2/revoke",
                )),
                ..points(
                    "https://test.salesforce.com/services/oauth2/authorize?",
                    ("test.salesforce.com", "/services/oauth2/token"),
                    "exemple--essai.sandbox.my.salesforce.com",
                )
            },
        ),
    ]
}

/// Cas enregistré `<opération>.json` d'un connecteur : chemin, entrée et réponse de son appel.
fn recorded(connector: &str, operation: &str) -> Value {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/recorded")
        .join(connector)
        .join(format!("{operation}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("cas")).expect("JSON")
}

fn flow(world: &World) -> OAuthFlow {
    OAuthFlow::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        world.http.clone(),
        world.endpoints.clone(),
        "https://console.lyxal.test",
    )
    .with_client(world.client.clone())
}

/// [`authorize_asking`] sans les portées demandées.
async fn authorize(
    world: &World,
    user: &ConnectStore,
    connector: &str,
    config: Value,
    authorize: &str,
) -> Result<ConnectionView, String> {
    authorize_asking(world, user, connector, config, authorize)
        .await
        .map(|(connection, _)| connection)
}

/// Autorise au nom de `user` une connexion de `connector` avec la configuration `config`, adresse
/// d'autorisation attendue `authorize` : la connexion et les portées
/// demandées, ou le code du refus.
async fn authorize_asking(
    world: &World,
    user: &ConnectStore,
    connector: &str,
    config: Value,
    authorize: &str,
) -> Result<(ConnectionView, String), String> {
    let started = flow(world)
        .start(
            user,
            StartRequest {
                tenant: TENANT.into(),
                connector: connector.into(),
                config: Some(config),
                ..Default::default()
            },
        )
        .await
        .expect("début");
    assert!(
        started.authorize_url.starts_with(authorize),
        "{connector} : {}",
        started.authorize_url
    );
    let query: HashMap<String, String> = lyxal_outbound::Url::parse(&started.authorize_url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect();
    let outcome = flow(world)
        .callback(CallbackRequest {
            state: Some(secret(query.get("state").expect("state"))),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await;
    let asked = query.get("scope").cloned().unwrap_or_default();
    outcome.result.map(|connection| (connection, asked))
}

fn token(expires_in: u64, api: &str) -> Reply {
    Reply::json(
        200,
        json!({ "access_token": "jeton-exemple", "refresh_token": "suite-exemple", "token_type": "Bearer", "expires_in": expires_in, "organization_slug": "asso-exemple", "id": "https://login.salesforce.com/id/00Dexemple/005exemple", "instance_url": format!("https://{api}") }),
    )
}

/// Requêtes reçues sur `path` depuis `before`, toutes à l'hôte `host`.
fn at(world: &World, path: &str, before: usize, host: &str) -> Vec<Received> {
    let seen = world.provider.received(path)[before..].to_vec();
    for request in &seen {
        assert_eq!(request.header("host"), Some(host), "{path}");
    }
    seen
}

#[tokio::test]
async fn an_authorization_stays_on_the_hosts_of_the_chosen_environment() {
    let rows = rows();
    let packages: Vec<_> = rows.iter().map(|row| package(row.0)).collect();
    let world = world_named(&packages).await;
    let user = marie(&world).await;
    for (connector, own, operation, production, sandbox) in &rows {
        // Jeton du bac à sable rangé avec le secret client : joint au seul bac à sable
        let staged = *connector == "qonto";
        let credentials = if staged {
            json!({ "client_secret": "secret-client", "staging_token": "bac-exemple" })
        } else {
            json!({ "client_secret": "secret-client" })
        };
        app_with_secret(&world, connector, "client-essai", json!({}), &credentials).await;
        let own: Value = serde_json::from_str(own).expect("configuration");
        let case = recorded(connector, operation);
        // Sans choix : production ; puis bac à sable, pour le même compte extérieur
        for (environment, points) in [(None, production), (Some("sandbox"), sandbox)] {
            let mut config = own.clone();
            if let Some(environment) = environment {
                config["environment"] = json!(environment);
            }
            let expected_staging =
                (staged && environment == Some("sandbox")).then_some("bac-exemple");
            let (token_host, token_path) = points.token;
            let tokens = world.provider.received(token_path).len();
            // Jeton déjà proche de son échéance : le premier appel le renouvelle
            world.provider.reply(token_path, token(1, points.api));
            world.provider.reply(token_path, token(3600, points.api));
            let known = points
                .whoami
                .map_or(0, |(_, path, _)| world.provider.received(path).len());
            if let Some((_, path, body)) = points.whoami {
                let body = serde_json::from_str(body).expect("JSON");
                world.provider.reply(path, Reply::json(200, body));
            }
            let authorized = authorize(&world, &user, connector, config, points.authorize).await;
            let connection = authorized.unwrap_or_else(|error| panic!("{connector} : {error}"));
            let connection = connection.id.to_sql();
            if let Some((host, path, _)) = points.whoami {
                let seen = at(&world, path, known, host);
                assert_eq!(seen.len(), 1, "{connector} : qui suis-je");
                assert_eq!(seen[0].header(STAGING), expected_staging, "{connector}");
            }

            let path = case["request"]["path"].as_str().expect("chemin");
            let calls = world.provider.received(path).len();
            world
                .provider
                .reply(path, Reply::json(200, case["response"]["body"].clone()));
            world
                .client
                .execute(
                    &user,
                    ExecuteRequest {
                        tenant: TENANT.into(),
                        connection: connection.clone(),
                        operation: format!("{connector}@0/{operation}"),
                        input: case["input"].clone(),
                        max_pages: Some(1),
                        ..Default::default()
                    },
                )
                .await
                .unwrap_or_else(|error| panic!("{connector} : {error} {:?}", error.details));
            let seen = at(&world, path, calls, points.api);
            assert_eq!(seen.len(), 1, "{connector} : appel");
            assert_eq!(seen[0].header(STAGING), expected_staging, "{connector}");
            // Échange du code puis renouvellement, au point de jeton de l'environnement
            let seen = at(&world, token_path, tokens, token_host);
            assert_eq!(seen.len(), 2, "{connector} : échange et renouvellement");
            assert_eq!(seen[0].form()["grant_type"], "authorization_code");
            assert_eq!(seen[1].form()["grant_type"], "refresh_token");
            for request in &seen {
                assert_eq!(request.header(STAGING), expected_staging, "{connector}");
            }

            if let Some((host, path)) = points.revoke {
                let before = world.provider.received(path).len();
                world.provider.reply(path, Reply::json(200, json!({})));
                world
                    .connections()
                    .revoke(&user, &connection)
                    .await
                    .expect("révocation");
                assert_eq!(at(&world, path, before, host).len(), 1, "{connector}");
            }
        }
    }
}

/// Compte extérieur de chaque autorisation d'une personne : entreprise ou compte du service quand
/// la connexion porte sur lui, sinon la personne ; lu par le « qui suis-je » du moyen ou du
/// connecteur, ou dans la réponse du point de jeton (connecteurs d'essai). Portée du
/// « qui suis-je » demandée d'office.
#[tokio::test]
async fn an_authorization_names_its_external_account() {
    let swan = json!({ "data": { "user": { "id": "personne-1", "fullName": "Camille Exemple" } } });
    let access = |code: &str, name: &str, since: &str| json!({ "created_at": since, "resource": { "id": code, "name": name } });
    let factorial = "/api/2026-10-01/resources/api_public/credentials";
    let json_of = |text: &str| serde_json::from_str::<Value>(text).expect("JSON");
    // Connecteur, configuration, adresse d'autorisation, point de jeton, portée demandée,
    // « qui suis-je » (chemin, réponse), compte attendu
    let cases = [
        (
            "sumup",
            json!({}),
            "https://api.sumup.com/authorize?",
            "/token",
            "user.profile_readonly",
            Some((
                "/v0.1/memberships",
                json!({ "items": [
                    access("MESSAI", "Compte d'essai", "2026-12-01T09:00:00Z"),
                    access("MK10CL2A", "Atelier", "2023-01-20T15:16:17Z"),
                ], "total_count": 2 }),
            )),
            ("MK10CL2A", "Atelier (+1)"),
        ),
        (
            "swan",
            json!({ "environment": "sandbox-partner" }),
            "https://oauth.swan.io/oauth2/auth?",
            "/oauth2/token",
            "openid",
            Some(("/sandbox-partner/graphql", swan.clone())),
            ("personne-1", "Camille Exemple"),
        ),
        (
            "swan",
            json!({ "environment": "live-partner" }),
            "https://oauth.swan.io/oauth2/auth?",
            "/oauth2/token",
            "openid",
            Some(("/live-partner/graphql", swan)),
            ("personne-1", "Camille Exemple"),
        ),
        (
            "factorial",
            json!({}),
            "https://id.factorialhr.com/oauth/authorize?",
            "/api/oauth/token",
            "",
            Some((factorial, json_of(FACTORIAL_ME))),
            ("1042", "Atelier"),
        ),
        (
            "spendesk",
            json!({}),
            "https://public-api.spendesk.com/v1/oauth2/authorize?",
            "/v1/oauth2/token/create",
            "wallet-summary:read",
            Some(("/v1/wallet-summary", json_of(SPENDESK_ME))),
            ("portefeuille-1", "Atelier"),
        ),
        (
            "procore",
            json!({}),
            "https://login.procore.com/oauth/authorize?",
            "/oauth/token",
            "",
            Some(("/rest/v1.0/me", json_of(PROCORE_ME))),
            ("160586", "Camille Exemple"),
        ),
        (
            "inqom",
            json!({}),
            "https://auth.inqom.com/identity/connect/authorize?",
            "/identity/connect/token",
            "openid",
            Some(("/identity/connect/userinfo", json_of(PERSON))),
            ("personne-1", "camille@exemple.test"),
        ),
        (
            "gocardless",
            json!({ "environment": "sandbox" }),
            "https://connect-sandbox.gocardless.com/oauth/authorize?",
            "/oauth/access_token",
            "read_write",
            Some((
                "/creditors",
                json!({ "creditors": [
                    { "id": "CR456", "name": "Boutique", "created_at": "2026-01-15T10:00:00.000Z" },
                    { "id": "CR123", "name": "Atelier", "created_at": "2014-01-01T12:00:00.000Z" },
                ], "meta": { "limit": 500, "cursors": { "before": null, "after": null } } }),
            )),
            ("CR123", "Atelier (+1)"),
        ),
        (
            "square",
            json!({ "environment": "sandbox" }),
            "https://connect.squareupsandbox.com/oauth2/authorize?",
            "/oauth2/token",
            "MERCHANT_PROFILE_READ",
            Some((
                "/v2/merchants",
                json!({ "merchant": [{ "id": "DM7VKY8Q63GNP", "business_name": "Boutique Exemple" }] }),
            )),
            ("DM7VKY8Q63GNP", "Boutique Exemple"),
        ),
        (
            "mollie",
            json!({}),
            "https://my.mollie.com/oauth2/authorize?",
            "/oauth2/tokens",
            "organizations.read",
            Some((
                "/v2/organizations/me",
                json!({ "resource": "organization", "id": "org_12345678", "name": "Atelier Exemple" }),
            )),
            ("org_12345678", "Atelier Exemple"),
        ),
        (
            "xero",
            json!({}),
            "https://login.xero.com/identity/connect/authorize?",
            "/connect/token",
            "accounting.settings.read",
            Some((
                "/connections",
                json!([{ "id": "e1eede29-f875-4a5d-8470-17f6a29a88b1", "tenantId": "aef86862-2015-4b6b-88bc-d89032cecc50", "tenantType": "ORGANISATION", "tenantName": "Atelier Exemple", "createdDateUtc": "2026-11-02T10:00:00.0000000" }]),
            )),
            ("aef86862-2015-4b6b-88bc-d89032cecc50", "Atelier Exemple"),
        ),
        (
            "sage_accounting",
            json!({}),
            "https://www.sageone.com/oauth2/auth/central?",
            "/token",
            "full_access",
            Some((
                "/v3.1/user",
                json!({ "id": "2b486e58632aa6cd6ea8eb5183931ad3", "displayed_as": "Camille Exemple", "email": "client@exemple.test" }),
            )),
            ("2b486e58632aa6cd6ea8eb5183931ad3", "Camille Exemple"),
        ),
        (
            "sage_active",
            json!({ "region": "es" }),
            "https://sbcauth.sage.fr/connect/authorize?",
            "/connect/token",
            "RDSA",
            Some((
                "/graphql",
                json!({ "data": { "userProfile": { "id": "c1f1a6a4-5d0e-4c0b-9b57-0f7d7a4f3b21", "fullName": "Camille Exemple" } } }),
            )),
            ("c1f1a6a4-5d0e-4c0b-9b57-0f7d7a4f3b21", "Camille Exemple"),
        ),
        (
            "jira",
            json!({"cloud_id": "0b2a4c1e-0000-4000-8000-000000000001"}),
            "https://auth.atlassian.com/authorize?",
            "/oauth/token",
            "offline_access",
            Some((
                "/ex/jira/0b2a4c1e-0000-4000-8000-000000000001/rest/api/3/myself",
                json!({"accountId": "5b10a2844c20165700ede21g", "displayName": "Camille Exemple"}),
            )),
            ("5b10a2844c20165700ede21g", "Camille Exemple"),
        ),
        (
            "confluence",
            json!({"cloud_id": "0b2a4c1e-0000-4000-8000-000000000001"}),
            "https://auth.atlassian.com/authorize?",
            "/oauth/token",
            "read:page:confluence",
            Some((
                "/ex/confluence/0b2a4c1e-0000-4000-8000-000000000001/wiki/rest/api/user/current",
                json!({"type": "known", "accountId": "5b10a2844c20165700ede21g", "displayName": "Camille Exemple"}),
            )),
            ("5b10a2844c20165700ede21g", "Camille Exemple"),
        ),
        (
            "bitbucket",
            json!({}),
            "https://bitbucket.org/site/oauth2/authorize?",
            "/site/oauth2/access_token",
            "pullrequest",
            Some((
                "/2.0/user",
                json!({"type": "user", "uuid": "{0b2a4c1e-0000-4000-8000-000000000001}", "display_name": "Camille Exemple"}),
            )),
            ("{0b2a4c1e-0000-4000-8000-000000000001}", "Camille Exemple"),
        ),
        (
            "miro",
            json!({}),
            "https://miro.com/oauth/authorize?",
            "/v1/oauth/token",
            "boards:read",
            Some((
                "/v1/oauth-token",
                json!({"team": {"name": "Chantiers", "id": "3074457345618265001"}, "user": {"name": "Camille Exemple", "id": "3074457345618265002"}}),
            )),
            (
                "3074457345618265001:3074457345618265002",
                "Chantiers – Camille Exemple",
            ),
        ),
        (
            "smartsheet",
            json!({"region": "eu"}),
            "https://app.smartsheet.eu/b/authorize?",
            "/2.0/token",
            "READ_SHEETS",
            Some((
                "/2.0/users/me",
                json!({"id": 4856934849340120_i64, "email": "client@exemple.test", "firstName": "Camille", "lastName": "Exemple"}),
            )),
            ("4856934849340120", "Camille Exemple"),
        ),
        (
            "samsara",
            json!({"region": "eu"}),
            "https://api.eu.samsara.com/oauth2/authorize?",
            "/oauth2/token",
            "admin:read",
            Some((
                "/me",
                json!({"data": {"id": "123", "name": "Transports Exemple"}}),
            )),
            ("123", "Transports Exemple"),
        ),
        (
            "test_auth",
            json!({}),
            "https://api.auth.lyxal.test/oauth/authorize?",
            "/oauth/token",
            "",
            None,
            ("compte-1", "Atelier"),
        ),
        (
            "test_discovery",
            json!({}),
            "https://auth.agenda.lyxal.test/o/authorize?",
            "/o/token",
            "",
            None,
            ("compte-1", "Atelier"),
        ),
    ];
    let mut packages: Vec<_> = [
        "sumup",
        "swan",
        "factorial",
        "spendesk",
        "procore",
        "inqom",
        "gocardless",
        "mollie",
        "square",
        "xero",
        "sage_accounting",
        "sage_active",
        "jira",
        "confluence",
        "bitbucket",
        "miro",
        "smartsheet",
        "samsara",
    ]
    .map(package)
    .to_vec();
    packages.extend([TEST_AUTH, TEST_DISCOVERY]);
    let world = world_named(&packages).await;
    let user = marie(&world).await;
    for connector in packages.iter().map(|package| package.id) {
        let mut secret = json!({ "client_secret": "secret-client" });
        if connector == "sage_active" {
            secret["subscription_key"] = json!("cle-abonnement-essai");
        }
        app_with_secret(&world, connector, "client-essai", json!({}), &secret).await;
    }
    for (connector, config, authorize_url, token_path, scope, whoami, account) in cases {
        let mut reply = json!({ "access_token": "jeton-exemple", "refresh_token": "suite-exemple", "token_type": "Bearer", "expires_in": 3600 });
        match &whoami {
            Some((path, body)) => world.provider.reply(path, Reply::json(200, body.clone())),
            None => reply["account"] = json!({ "id": "compte-1", "name": "Atelier" }),
        }
        world.provider.reply(token_path, Reply::json(200, reply));
        let (connection, asked) = authorize_asking(&world, &user, connector, config, authorize_url)
            .await
            .unwrap_or_else(|error| panic!("{connector} : {error}"));
        assert_eq!(connection.account_id.as_deref(), Some(account.0));
        assert_eq!(connection.account_label.as_deref(), Some(account.1));
        assert!(
            scope.is_empty() || asked.split(' ').any(|name| name == scope),
            "{connector} : portées demandées « {asked} »"
        );
        if let Some((path, _)) = whoami {
            let seen = world.provider.received(path);
            let last = seen.last().expect("qui suis-je");
            assert_eq!(last.header("authorization"), Some("Bearer jeton-exemple"));
            assert_eq!(last.header("procore-company-id"), None);
            let subscription = (connector == "sage_active").then_some("cle-abonnement-essai");
            assert_eq!(last.header("x-api-key"), subscription);
        }
    }
}

/// Adresse rendue par le point de jeton hors du domaine déclaré : autorisation refusée, aucun
/// appel à cette adresse ; l'identité rendue par le point de jeton est le compte extérieur.
#[tokio::test]
async fn an_instance_outside_the_declared_domain_is_refused() {
    let world = world_named(&[package("salesforce")]).await;
    let secret = json!({ "client_secret": "secret-client" });
    app_with_secret(&world, "salesforce", "client-essai", json!({}), &secret).await;
    let user = marie(&world).await;
    let start = "https://login.salesforce.com/services/oauth2/authorize?";
    for api in [
        "pirate.test",
        "my.salesforce.com.pirate.test",
        "exemple.my.salesforce.com:8443",
        "exemple.my.salesforce.com/chemin",
    ] {
        world
            .provider
            .reply("/services/oauth2/token", token(3600, api));
        let refused = authorize(&world, &user, "salesforce", json!({}), start).await;
        assert_eq!(
            refused.err().as_deref(),
            Some("CONNECT_ADDRESS_LABEL_INVALID"),
            "{api}"
        );
    }
    let api = "exemple.my.salesforce.com";
    world
        .provider
        .reply("/services/oauth2/token", token(3600, api));
    let made = authorize(&world, &user, "salesforce", json!({}), start)
        .await
        .expect("connexion");
    assert_eq!(
        made.account_id.as_deref(),
        Some("https://login.salesforce.com/id/00Dexemple/005exemple")
    );
    assert_eq!(
        made.address.map(lyxal_surreal::Value::into_json_value),
        Some(json!({ "environment": "production", "instance": "exemple" }))
    );
}

/// Bac à sable de Qonto sans son jeton : refusé avant tout envoi, à l'échange du code comme à
/// l'appel d'une connexion par clé ; la production ne le demande pas.
#[tokio::test]
async fn a_sandbox_without_its_staging_token_sends_nothing() {
    let world = world_named(&[package("qonto")]).await;
    app_with_secret(
        &world,
        "qonto",
        "client-essai",
        json!({}),
        &json!({ "client_secret": "secret-client" }),
    )
    .await;
    let user = marie(&world).await;
    let started = flow(&world)
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "qonto".into(),
                config: Some(json!({ "environment": "sandbox" })),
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
    let refused = flow(&world)
        .callback(CallbackRequest {
            state: Some(secret(query.get("state").expect("state"))),
            code: Some(secret("code-1")),
            browser_token: Some(secret(started.browser_token.expose_secret())),
            ..Default::default()
        })
        .await
        .result
        .expect_err("jeton du bac à sable absent");
    assert_eq!(refused, "CONNECT_SECRET_UNAVAILABLE");
    assert!(world.provider.received("/oauth2/token").is_empty());

    let parts = StaticCredentials::Composite(BTreeMap::from([
        ("login".to_string(), secret("login-exemple")),
        ("secret_key".to_string(), secret("cle-exemple")),
    ]));
    let connection = world
        .static_connection(
            &user,
            "qonto",
            "composite_key",
            parts,
            json!({ "environment": "sandbox" }),
        )
        .await;
    world
        .client
        .execute(
            &user,
            ExecuteRequest {
                tenant: TENANT.into(),
                connection,
                operation: "qonto@0/organization_whoami".into(),
                input: json!({}),
                ..Default::default()
            },
        )
        .await
        .expect_err("jeton du bac à sable absent");
    assert!(world.provider.received("/v2/organization").is_empty());
}

/// En-tête secret réservé aux hôtes d'une valeur du choix et exigé aussi des demandes de jeton
/// (`token_request`, connecteur d'essai) : révocation comprise ; absent des autres valeurs.
#[tokio::test]
async fn a_token_request_header_follows_the_chosen_hosts_up_to_the_revocation() {
    let world = world_named(&[TEST_REGION]).await;
    app_with_secret(
        &world,
        "test_region",
        "client-essai",
        json!({}),
        &json!({ "client_secret": "secret-client", "acces_essai": "acces-exemple" }),
    )
    .await;
    let user = marie(&world).await;
    for (region, authorize_url, accounts, expected) in [
        (
            "eu",
            "https://comptes.eu.region.lyxal.test/oauth/authorize?",
            "comptes.eu.region.lyxal.test",
            None,
        ),
        (
            "au",
            "https://comptes.region.lyxal.com.test/oauth/authorize?",
            "comptes.region.lyxal.com.test",
            Some("acces-exemple"),
        ),
    ] {
        let tokens = world.provider.received("/oauth/token").len();
        let revoked = world.provider.received("/oauth/revoke").len();
        world
            .provider
            .reply("/oauth/token", token(3600, "api.auth.lyxal.test"));
        world.provider.reply(
            "/v1/me",
            Reply::json(
                200,
                json!({ "account_id": "c-1", "account_label": "Atelier" }),
            ),
        );
        world
            .provider
            .reply("/oauth/revoke", Reply::json(200, json!({})));
        let connection = authorize(
            &world,
            &user,
            "test_region",
            json!({ "region": region }),
            authorize_url,
        )
        .await
        .expect("autorisation")
        .id
        .to_sql();
        world
            .connections()
            .revoke(&user, &connection)
            .await
            .expect("révocation");
        for (path, before) in [("/oauth/token", tokens), ("/oauth/revoke", revoked)] {
            let seen = at(&world, path, before, accounts);
            assert_eq!(seen.len(), 1, "{region} {path}");
            assert_eq!(seen[0].header("x-acces-essai"), expected, "{region} {path}");
        }
    }
}

/// Page suivante de l'autre environnement, hôte pourtant déclaré par le connecteur : refusée
/// sans envoi, dans les deux sens.
#[tokio::test]
async fn a_next_page_never_leaves_the_environment() {
    let world = world_named(&[package("ankorstore")]).await;
    let user = marie(&world).await;
    let operation = "product_list";
    let case = recorded("ankorstore", operation);
    let path = case["request"]["path"].as_str().expect("chemin");
    for (key, environment, other) in [
        ("page1", "sandbox", "www.ankorstore.com"),
        ("page2", "production", "www.public.ankorstore-sandbox.com"),
    ] {
        let connection = world
            .oauth_connection_at(
                key,
                "ankorstore",
                &["*"],
                "jeton-exemple",
                &json!({ "environment": environment }),
            )
            .await;
        let mut body = case["response"]["body"].clone();
        body["links"]["next"] = json!(format!("https://{other}{path}?page=2"));
        let before = world.provider.received(path).len();
        world.provider.reply(path, Reply::json(200, body));
        let refused = world
            .client
            .execute(
                &user,
                ExecuteRequest {
                    tenant: TENANT.into(),
                    connection,
                    operation: format!("ankorstore@0/{operation}"),
                    input: case["input"].clone(),
                    max_pages: Some(2),
                    ..Default::default()
                },
            )
            .await
            .expect_err("autre environnement");
        assert_eq!(refused.code(), "CONNECT_DESTINATION_FORBIDDEN");
        assert_eq!(world.provider.received(path).len(), before + 1);
    }
}
