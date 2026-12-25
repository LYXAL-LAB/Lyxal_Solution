//! Forme et fin des réponses du lot F5 contre le faux fournisseur : page HTML rendue en 200
//! jamais lue comme un succès (appel, écriture, essai de connexion), listes que le service
//! plafonne à moins que demandé, plafond de rang signalé comme une liste incomplète, attente
//! dictée par l'en-tête propre d'un service, segment de chemin encodé deux fois (Zoom).

use std::time::{Duration, Instant};

use lyxal_connect::models::{ConnectionCreateParams, ConnectionState};
use lyxal_connect::{StaticCredentials, TEST_ECHO};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::execute::{marie, package, request, secret, world, TENANT};
use crate::provider::Reply;

const MAINTENANCE: &str =
    "<!DOCTYPE html><html><head><title>Maintenance</title></head><body>De retour bient\u{f4}t</body></html>";

fn page_html(content_type: &str) -> Reply {
    Reply {
        body: MAINTENANCE.into(),
        ..Reply::json(200, Value::Null).header("content-type", content_type)
    }
}

#[tokio::test]
async fn an_html_page_in_a_200_is_never_a_success() {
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
    // Lecture à fonctions propres et lecture déclarée, quel que soit le type annoncé
    for (path, operation, content_type) in [
        ("/v1/ping", "test_echo@0/ping", "text/html; charset=utf-8"),
        ("/v1/ping", "test_echo@0/ping", "application/json"),
        ("/v1/items", "test_echo@0/items_list", "text/html"),
        ("/v1/items", "test_echo@0/items_list", "text/plain"),
    ] {
        world.provider.reply(path, page_html(content_type));
        let refused = world
            .client
            .execute(&user, request(&id, operation, json!({})))
            .await
            .expect_err("page HTML");
        assert_eq!(refused.code(), "CONNECT_RESPONSE_INVALID", "{content_type}");
        assert!(refused.remote && !refused.outcome_unknown);
        assert_eq!(refused.details, json!({ "status": 200 }));
        assert!(!format!("{refused:?}").contains("Maintenance"));
    }
    // Écriture : envoyée une seule fois, issue inconnue signalée
    world.provider.reply("/v1/files", page_html("text/html"));
    let refused = world
        .client
        .execute(
            &user,
            request(
                &id,
                "test_echo@0/file_upload",
                json!({ "purpose": "devis", "filename": "devis.pdf", "content_type": "application/pdf", "content_base64": "JVBERg==" }),
            ),
        )
        .await
        .expect_err("page HTML");
    assert_eq!(refused.code(), "CONNECT_RESPONSE_INVALID");
    assert!(refused.outcome_unknown);
    assert_eq!(world.provider.received("/v1/files").len(), 1);
}

#[tokio::test]
async fn a_connection_is_not_activated_by_an_html_page() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let created = world
        .connections()
        .create_with_credentials(
            &user,
            ConnectionCreateParams {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                auth_mode: "bearer".into(),
                label: "Écho".into(),
                ..Default::default()
            },
            StaticCredentials::Bearer(secret("j")),
        )
        .await
        .expect("connexion");
    world.provider.reply("/v1/ping", page_html("text/html"));
    let failed = world
        .client
        .test(&user, &created.id.to_sql(), None)
        .await
        .expect("essai");
    assert!(!failed.ok);
    assert_eq!(failed.code.as_deref(), Some("CONNECT_RESPONSE_INVALID"));
    assert_eq!(failed.connection.state, ConnectionState::Pending);
}

#[tokio::test]
async fn a_list_capped_by_the_service_ends_on_an_empty_page() {
    let world = world(&[package("bdnb")]).await;
    let user = marie(&world).await;
    let id = world.open_connection(&user, "bdnb", json!({})).await;
    let path = "/v1/bdnb/donnees/batiment_groupe";
    let rows = |count: usize| Reply::json(200, json!(vec![json!({ "id": 1 }); count]));
    // Pages de 10, puis une page plus courte qui n'est pas la dernière, puis la page vide
    for count in [10, 4, 10, 0] {
        world.provider.reply(path, rows(count));
    }
    let mut call = request(&id, "bdnb@0/batiment_groupe_list", json!({ "limit": 10 }));
    call.max_pages = Some(10);
    let listed = world.client.execute(&user, call).await.expect("pages");
    assert_eq!(listed.next, None);
    assert!(!listed.truncated);
    let offsets: Vec<Option<String>> = world
        .provider
        .received(path)
        .iter()
        .map(|seen| {
            seen.query
                .iter()
                .find(|(name, _)| name == "offset")
                .map(|(_, value)| value.clone())
        })
        .collect();
    assert_eq!(
        offsets,
        vec![
            None,
            Some("10".to_string()),
            Some("14".to_string()),
            Some("24".to_string())
        ]
    );
    // Plus que le maximum du service : refusé avant l'envoi
    let refused = world
        .client
        .execute(
            &user,
            request(&id, "bdnb@0/batiment_groupe_list", json!({ "limit": 11 })),
        )
        .await
        .expect_err("taille refusée");
    assert_eq!(refused.code(), "CONNECT_INPUT_INVALID");
    assert_eq!(world.provider.received(path).len(), 4);
}

#[tokio::test]
async fn a_list_stops_before_the_rank_the_service_refuses_and_says_so() {
    let world = world(&[package("recherche_entreprises"), package("bodacc")]).await;
    let user = marie(&world).await;
    let id = world
        .open_connection(&user, "recherche_entreprises", json!({}))
        .await;
    let found = |count: usize| {
        Reply::json(
            200,
            json!({ "results": vec![json!({ "siren": "x" }); count], "total_results": 10000 }),
        )
    };
    // 400 pages de 25 : la page 401 n'est jamais demandée, la liste est dite incomplète
    world.provider.reply("/search", found(25));
    world.provider.reply("/search", found(25));
    let mut call = request(
        &id,
        "recherche_entreprises@0/company_search",
        json!({ "q": "chantier", "per_page": 25 }),
    );
    call.page = Some(json!({ "page": 399 }));
    call.max_pages = Some(10);
    let cut = world.client.execute(&user, call).await.expect("pages");
    assert_eq!(world.provider.received("/search").len(), 2);
    assert_eq!(cut.pages.len(), 2);
    assert_eq!(cut.next, None);
    assert!(cut.truncated);
    // Fin réelle : dernière page plus courte que le maximum documenté
    world.provider.reply("/search", found(3));
    let complete = world
        .client
        .execute(
            &user,
            request(
                &id,
                "recherche_entreprises@0/company_search",
                json!({ "q": "chantier", "per_page": 25 }),
            ),
        )
        .await
        .expect("page");
    assert_eq!(complete.next, None);
    assert!(!complete.truncated);

    // Décalage (Opendatasoft) : décalage et taille au-delà de 10 000 jamais demandés
    let id = world.open_connection(&user, "bodacc", json!({})).await;
    let path = "/api/explore/v2.1/catalog/datasets/annonces-commerciales/records";
    let records = Reply::json(
        200,
        json!({ "total_count": 50000, "results": vec![json!({ "id": "x" }); 100] }),
    );
    world.provider.reply(path, records);
    let mut call = request(
        &id,
        "bodacc@0/record_list",
        json!({ "dataset_id": "annonces-commerciales", "limit": 100 }),
    );
    call.page = Some(json!({ "offset": 9900 }));
    call.max_pages = Some(10);
    let cut = world.client.execute(&user, call).await.expect("page");
    assert_eq!(world.provider.received(path).len(), 1);
    assert!(cut.truncated && cut.next.is_none());
}

#[tokio::test]
async fn the_wait_header_of_a_service_is_followed_within_the_limit() {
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
    // En-tête déclaré par le connecteur (x-echo-reset, secondes) : attendu avant la reprise
    world.provider.reply(
        "/v1/items",
        Reply::json(429, json!({})).header("x-echo-reset", "1"),
    );
    world.provider.reply(
        "/v1/items",
        Reply::json(200, json!({ "items": [1], "next_cursor": null })),
    );
    let started = Instant::now();
    world
        .client
        .execute(&user, request(&id, "test_echo@0/items_list", json!({})))
        .await
        .expect("reprise");
    assert!(started.elapsed() >= Duration::from_millis(900));
    assert_eq!(world.provider.received("/v1/items").len(), 2);
    // Attente demandée au-delà de la limite du client (1 s ici) : bornée à chaque reprise, puis
    // l'échec rend l'attente demandée par le service
    for _ in 0..3 {
        world.provider.reply(
            "/v1/items",
            Reply::json(429, json!({})).header("x-echo-reset", "3600"),
        );
    }
    let started = Instant::now();
    let limited = world
        .client
        .execute(&user, request(&id, "test_echo@0/items_list", json!({})))
        .await
        .expect_err("débit");
    assert_eq!(limited.code(), "CONNECT_REMOTE_RATE_LIMITED");
    assert_eq!(limited.details["retry_after"], "3600");
    assert_eq!(world.provider.received("/v1/items").len(), 5);
    assert!(started.elapsed() < Duration::from_secs(20));
}

#[tokio::test]
async fn a_zoom_uuid_is_encoded_twice_only_when_it_needs_it() {
    let world = world(&[package("zoom")]).await;
    let user = marie(&world).await;
    let id = world
        .oauth_connection("zoom", "zoom", &[], "jeton-essai")
        .await;
    // (UUID, segment reçu par le fournisseur)
    for (uuid, sent) in [
        (
            "/ajXp112QmuoKj4854875==",
            "%252FajXp112QmuoKj4854875%253D%253D",
        ),
        ("aB//cD+e==", "aB%252F%252FcD%252Be%253D%253D"),
        ("aB/cD==", "aB%2FcD%3D%3D"),
        ("93398114182", "93398114182"),
    ] {
        world
            .client
            .execute(
                &user,
                request(
                    &id,
                    "zoom@0/past_meeting_get",
                    json!({ "meeting_id": uuid }),
                ),
            )
            .await
            .expect("appel");
        let seen = world.provider.all();
        let target = &seen.last().expect("requête").target;
        assert_eq!(target, &format!("/v2/past_meetings/{sent}"), "{uuid}");
    }
}
