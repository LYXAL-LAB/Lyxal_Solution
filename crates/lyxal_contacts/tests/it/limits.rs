// SPDX-License-Identifier: AGPL-3.0-only

//! Plafonds tenus sous des créations simultanées.

use crate::support::bench;
use lyxal_contacts::models::{AccessGrantParams, AccessLevel, BookCreateParams, CardWritten};
use lyxal_surreal::{ConflictReplay, LyxalSurrealCall, LyxalSurrealError, SurrealValue};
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
async fn simultaneous_books_stop_at_the_limit() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    bench
        .run(&format!(
            "fn::contacts_settings_set({{ tenant: '{TENANT}', max_books: 2 }});"
        ))
        .await;
    for _ in 0..20 {
        one_passes(8, "CONTACTS_BOOK_LIMIT", |n| {
            let store = jean.books.clone();
            let params = BookCreateParams {
                book: format!("n{n}"),
                ..Default::default()
            };
            async move { store.book_create(params).await }
        })
        .await;
        bench
            .run("DELETE contacts_book WHERE id IN (SELECT VALUE book FROM contacts_view WHERE key != 'contacts');")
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
             LET $home = (SELECT VALUE id FROM ONLY contacts_book LIMIT 1);
             FOR $n IN 8..207 {{
                 LET $role = type::record('auth_role', string::concat('r', <string> $n));
                 RELATE $role->contacts_access->$home CONTENT {{ tenant: {TENANT}, level: 'read', name: 'x', granted_by: auth_identity:jean }};
             }};"
        ))
        .await;
    one_passes(4, "CONTACTS_ACCESS_LIMIT", |n| {
        let store = jean.books.clone();
        let params = AccessGrantParams {
            book: "contacts".into(),
            grantee: format!("auth_role:r{n}"),
            level: AccessLevel::Read,
            name: None,
        };
        async move { store.access_grant(params).await }
    })
    .await;
}

/// Fiche écrite en exigeant un `UID` seul chez le propriétaire.
#[derive(Clone, SurrealValue)]
struct AloneParams {
    book: String,
    name: String,
    card: String,
    uid: String,
    kind: String,
    display_name: String,
    size: i64,
    content: surrealdb::types::Bytes,
    sealed_key: String,
    unique_uid: bool,
}

/// La même fiche ajoutée au même instant dans deux carnets : une seule reste.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_cards_of_one_uid_leave_one() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for n in 0..4 {
        let params = BookCreateParams {
            book: format!("b{n}"),
            ..Default::default()
        };
        jean.books.book_create(params).await.unwrap();
    }
    for turn in 0..20 {
        one_passes(4, "CONTACTS_UID_EXISTS", |n| {
            let store = jean.books.clone();
            let params = AloneParams {
                book: format!("b{n}"),
                name: format!("{turn}.vcf"),
                card: format!("contacts_card:c{turn}x{n}"),
                uid: format!("u{turn}"),
                kind: "individual".into(),
                display_name: "Zoé".into(),
                size: 1,
                content: vec![0].into(),
                sealed_key: "enc:v2:essai:QUJD".into(),
                unique_uid: true,
            };
            async move {
                let replay = ConflictReplay::new(8);
                let written = store.call_fn_replayed(replay, "contacts_card_put", params);
                written.await.map(|done: CardWritten| done)
            }
        })
        .await;
    }
}
