// SPDX-License-Identifier: AGPL-3.0-only

//! Plafonds tenus sous des créations simultanées.

use crate::support::bench;
use lyxal_calendar::models::{AccessGrantParams, AccessLevel, CalendarCreateParams};
use lyxal_surreal::LyxalSurrealError;
use std::future::Future;
use tokio::task::JoinSet;

const TENANT: &str = "auth_organization:alpha";

/// `count` créations lancées ensemble : une seule passe, les autres sont refusées par `code`.
async fn one_passes<T, F>(count: usize, code: &str, create: impl Fn(usize) -> F)
where
    T: Send + 'static,
    F: Future<Output = Result<T, LyxalSurrealError>> + Send + 'static,
{
    let mut racing = JoinSet::new();
    for n in 0..count {
        racing.spawn(create(n));
    }
    let ended = racing.join_all().await;
    let refused: Vec<String> = ended
        .into_iter()
        .filter_map(Result::err)
        .map(|one| one.to_string())
        .collect();
    assert_eq!(refused.len(), count - 1, "{refused:?}");
    assert!(refused.iter().all(|one| one.contains(code)), "{refused:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_collections_stop_at_the_limit() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    bench
        .run(&format!(
            "fn::calendar_settings_set({{ tenant: '{TENANT}', max_calendars: 2 }});"
        ))
        .await;
    for _ in 0..20 {
        one_passes(8, "CALENDAR_COLLECTION_LIMIT", |n| {
            let store = jean.calendars.clone();
            let params = CalendarCreateParams {
                calendar: format!("n{n}"),
                ..Default::default()
            };
            async move { store.collection_create(params).await }
        })
        .await;
        bench
            .run("DELETE calendar_collection WHERE id IN (SELECT VALUE collection FROM calendar_view WHERE key != 'agenda');")
            .await;
    }
}

/// Une seule course : chaque essai relit 200 partages.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_shares_stop_at_the_limit() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    bench
        .run(&format!(
            "FOR $n IN 0..207 {{ CREATE type::record('auth_role', string::concat('r', <string> $n)) CONTENT {{ tenant: {TENANT}, scope: 'organization', key: string::concat('r', <string> $n), name: 'Rôle' }} }};
             LET $home = (SELECT VALUE id FROM ONLY calendar_collection LIMIT 1);
             FOR $n IN 8..207 {{
                 LET $role = type::record('auth_role', string::concat('r', <string> $n));
                 RELATE $role->calendar_access->$home CONTENT {{ tenant: {TENANT}, level: 'read', name: 'x', granted_by: auth_identity:jean }};
             }};"
        ))
        .await;
    one_passes(4, "CALENDAR_ACCESS_LIMIT", |n| {
        let store = jean.calendars.clone();
        let params = AccessGrantParams {
            calendar: "agenda".into(),
            grantee: format!("auth_role:r{n}"),
            level: AccessLevel::Read,
            name: None,
        };
        async move { store.access_grant(params).await }
    })
    .await;
}
