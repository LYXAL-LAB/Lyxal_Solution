//! Formats du lot F6 contre le faux fournisseur : redirection déclarée d'un fichier (une seule,
//! sans le jeton, vers un hôte déclaré), refus partiel d'un lot, portées en alternatives, reprise
//! d'une lecture de changements, règles entre champs, en-tête secret joint au jeton d'une
//! personne pour un seul hôte (`developer-token` de Google Ads).

use lyxal_connect::{StaticCredentials, TEST_ECHO};
use serde_json::{json, Value};

use crate::addresses::app_with_secret;
use crate::execute::{marie, package, request, secret, world, World};
use crate::provider::Reply;
use crate::support::run;

const CONTENT: &str = "/v1/files/f1/content";

async fn echo() -> (World, lyxal_connect::ConnectStore, String) {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;
    (world, user, id)
}

#[tokio::test]
async fn a_declared_redirect_is_followed_once_without_the_token() {
    let (world, user, id) = echo().await;
    let moved = |to: &str| Reply::json(302, Value::Null).header("location", to);
    let call = || request(&id, "test_echo@0/file_content_get", json!({ "id": "f1" }));

    world.provider.reply(
        CONTENT,
        moved("https://a.contenu.lyxal.test/tele/f1?cle=signee"),
    );
    world.provider.reply(
        "/tele/f1",
        Reply::json(200, json!("bonjour")).header("content-type", "text/plain"),
    );
    let got = world.client.execute(&user, call()).await.expect("fichier");
    assert_eq!(got.output["content_type"], json!("text/plain"));
    assert_eq!(
        world.provider.received(CONTENT)[0].header("authorization"),
        Some("Bearer j")
    );
    let followed = world.provider.received("/tele/f1");
    assert_eq!(followed.len(), 1);
    assert_eq!(followed[0].header("authorization"), None);
    assert_eq!(
        followed[0].query,
        vec![("cle".to_string(), "signee".to_string())]
    );

    // Une seconde redirection n'est jamais suivie
    world
        .provider
        .reply(CONTENT, moved("https://a.contenu.lyxal.test/tele/f2"));
    world
        .provider
        .reply("/tele/f2", moved("https://a.contenu.lyxal.test/tele/f3"));
    world
        .client
        .execute(&user, call())
        .await
        .expect_err("seconde redirection");
    assert!(world.provider.received("/tele/f3").is_empty());

    // Hôte hors des suffixes, adresse en clair, adresse absente : rien d'autre n'est demandé
    for wrong in [
        moved("https://ailleurs.test/vol"),
        moved("https://contenu.lyxal.test.ailleurs.test/vol"),
        moved("http://a.contenu.lyxal.test/vol"),
        Reply::json(302, Value::Null),
    ] {
        world.provider.reply(CONTENT, wrong);
        let error = world
            .client
            .execute(&user, call())
            .await
            .expect_err("redirection refusée");
        assert!(!format!("{error:?} {error}").contains("/vol"), "{error}");
    }
    assert!(world.provider.received("/vol").is_empty());
}

#[tokio::test]
async fn a_batch_refused_in_part_is_never_a_success_and_headers_are_returned() {
    let (world, user, id) = echo().await;
    let call = || request(&id, "test_echo@0/batch_send", json!({ "rows": [1, 2] }));
    world.provider.reply(
        "/v1/batches",
        Reply::json(200, json!({ "insertErrors": [{ "index": 1 }] })),
    );
    let refused = world
        .client
        .execute(&user, call())
        .await
        .expect_err("lot refusé en partie");
    assert_eq!(refused.code(), "CONNECT_REMOTE_REJECTED");
    assert_eq!(
        world.provider.received("/v1/batches").len(),
        1,
        "jamais rejoué"
    );

    world.provider.reply(
        "/v1/batches",
        Reply::json(202, json!({ "insertErrors": [], "status": "ok" }))
            .header("location", "https://echo.lyxal.test/v1/operations/7"),
    );
    let sent = world.client.execute(&user, call()).await.expect("lot");
    assert_eq!(
        sent.output["operation_url"],
        json!("https://echo.lyxal.test/v1/operations/7")
    );
}

#[tokio::test]
async fn one_of_the_alternative_scopes_is_enough() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let call = |id: &str| request(id, "test_echo@0/batch_send", json!({ "rows": [1] }));
    let wide = world
        .oauth_connection("large", "test_echo", &["echo:admin"], "j1")
        .await;
    world
        .provider
        .reply("/v1/batches", Reply::json(200, json!({})));
    world
        .client
        .execute(&user, call(&wide))
        .await
        .expect("portée plus large acceptée");
    let short = world
        .oauth_connection("courte", "test_echo", &["echo:read"], "j2")
        .await;
    let refused = world
        .client
        .execute(&user, call(&short))
        .await
        .expect_err("aucune des portées");
    assert_eq!(refused.code(), "CONNECT_SCOPE_MISSING");
    assert_eq!(world.provider.received("/v1/batches").len(), 1);
}

#[tokio::test]
async fn changes_are_resumed_from_a_kept_address_and_empty_lists_stay_lists() {
    let (world, user, id) = echo().await;
    let call = |input: Value| request(&id, "test_echo@0/changes_delta", input);
    let kept = "https://echo.lyxal.test/v1/changes?suite=abc";
    // Liste absente de la réponse : liste vide, avec l'adresse à garder
    world
        .provider
        .reply("/v1/changes", Reply::json(200, json!({ "delta": kept })));
    let first = world
        .client
        .execute(&user, call(json!({})))
        .await
        .expect("lecture");
    assert_eq!(first.output, json!({ "items": [], "cursor": kept }));
    // Reprise : adresse gardée appelée telle quelle
    world.provider.reply(
        "/v1/changes",
        Reply::json(200, json!({ "items": [{ "id": "a" }], "delta": kept })),
    );
    let next = world
        .client
        .execute(&user, call(json!({ "cursor": kept })))
        .await
        .expect("reprise");
    assert_eq!(next.output["items"], json!([{ "id": "a" }]));
    let seen = world.provider.received("/v1/changes");
    assert_eq!(
        seen[1].query,
        vec![("suite".to_string(), "abc".to_string())]
    );
    // Adresse d'un autre hôte, d'une autre collection ou qui en sort : refusée, rien n'est envoyé
    for stray in [
        "https://ailleurs.test/vol",
        "https://echo.lyxal.test/v1/items?suite=abc",
        "https://echo.lyxal.test/v1/changes/../items",
        "https://echo.lyxal.test/v1/%2e%2e/items",
        "https://echo.lyxal.test/v1\\changes",
        "https://echo.lyxal.test/beta/changes",
        "https://echo.lyxal.test/v1/items?x=/v1/changes",
    ] {
        let refused = world
            .client
            .execute(&user, call(json!({ "cursor": stray })))
            .await
            .expect_err(stray);
        assert_eq!(refused.code(), "CONNECT_INPUT_INVALID", "{stray}");
    }
    // Champ qui en exige un autre
    let refused = world
        .client
        .execute(&user, call(json!({ "since": "2026-01-01" })))
        .await
        .expect_err("fin absente");
    assert_eq!(refused.code(), "CONNECT_INPUT_INVALID");
    assert_eq!(world.provider.received("/v1/changes").len(), 2);
}

#[tokio::test]
async fn the_ads_developer_token_goes_to_its_host_only_and_is_required_there() {
    const DATES: &str = "/v22/audienceInsights:listInsightsEligibleDates";
    let world = world(&[package("google")]).await;
    let user = marie(&world).await;
    let id = world
        .oauth_connection(
            "ads",
            "google",
            &[
                "https://www.googleapis.com/auth/adwords",
                "https://www.googleapis.com/auth/calendar.readonly",
            ],
            "jeton-essai",
        )
        .await;
    let ads = || {
        request(
            &id,
            "google@0/ads_audience_insight_list_insights_eligible_dates",
            json!({ "login_customer_id": "1234567890" }),
        )
    };
    let attach = |app: String| {
        let sql = format!("UPDATE {id} SET app = {app};");
        let client = world.bench.client.clone();
        async move { run(&client, &sql).await }
    };
    // Secret de l'application sans developer_token : refusé avant l'envoi
    let without = app_with_secret(
        &world,
        "google",
        "client-sans",
        json!({}),
        &json!({ "client_secret": "secret-client" }),
    )
    .await;
    attach(without).await;
    let refused = world
        .client
        .execute(&user, ads())
        .await
        .expect_err("developer-token absent");
    assert_eq!(refused.code(), "CONNECT_SECRET_UNAVAILABLE");
    assert!(world.provider.received(DATES).is_empty());

    let with = app_with_secret(
        &world,
        "google",
        "client-avec",
        json!({}),
        &json!({ "client_secret": "secret-client", "developer_token": "jeton-exemple" }),
    )
    .await;
    attach(with).await;
    world
        .provider
        .reply(DATES, Reply::json(200, json!({ "dataMonths": [] })));
    world.client.execute(&user, ads()).await.expect("dates");
    let seen = world.provider.received(DATES);
    assert_eq!(seen[0].header("developer-token"), Some("jeton-exemple"));
    assert_eq!(seen[0].header("login-customer-id"), Some("1234567890"));
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-essai"));

    // Autre hôte du même connecteur : jeton d'accès seul
    let before = world.provider.all().len();
    let _ = world
        .client
        .execute(
            &user,
            request(
                &id,
                "google@0/calendar_event_list",
                json!({ "calendar_id": "primary" }),
            ),
        )
        .await;
    let all = world.provider.all();
    assert!(all.len() > before, "agenda appelé");
    assert!(all[before..]
        .iter()
        .all(|one| one.header("developer-token").is_none()));
}
