// SPDX-License-Identifier: AGPL-3.0-only

//! Carnet partagé entre deux personnes.

use crate::support::{bench, card, Person};
use lyxal_contacts::models::{
    AccessGrantParams, AccessLevel, AccessListParams, AccessRevokeParams, SharedListParams,
    SharedSetParams,
};

async fn share(jean: &Person, level: AccessLevel) {
    let params = AccessGrantParams {
        book: "contacts".into(),
        grantee: "auth_identity:marie".into(),
        level,
        name: Some("Fournisseurs".into()),
    };
    jean.books.access_grant(params).await.unwrap();
}

/// Adresse du carnet de Jean chez Marie.
async fn shared(marie: &Person) -> Option<String> {
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let shared = marie.books.shared_list(SharedListParams::default());
    let shared = shared.await.unwrap().into_iter().next()?;
    (!shared.hidden).then(|| format!("{}/", shared.book.unwrap()))
}

async fn sync(person: &Person, address: &str, token: &str) -> (u16, String, String) {
    let body = format!("<sync-collection xmlns=\"DAV:\"><sync-token>{token}</sync-token><sync-level>1</sync-level><prop><getetag/></prop></sync-collection>");
    let xml = [("content-type", "application/xml")];
    let reply = person.send("REPORT", address, &xml, &body).await;
    let token = reply.between("<d:sync-token>", "</d:sync-token>");
    (reply.status, token.to_string(), reply.body)
}

#[tokio::test]
async fn a_shared_book_is_read_then_written() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let marie = bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let text = card("a", "Alice Durand");
    assert_eq!(jean.put("contacts/a.vcf", &text).await.status, 201);
    assert_eq!(shared(&marie).await, None);

    share(&jean, AccessLevel::Read).await;
    let book = shared(&marie).await.unwrap();
    let body = "<propfind xmlns=\"DAV:\"><prop><displayname/><current-user-privilege-set/><owner/></prop></propfind>";
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    let seen = marie.send("PROPFIND", &book, &xml, body).await;
    assert!(seen.body.contains("Fournisseurs"), "{}", seen.body);
    assert!(seen.body.contains("<d:read/>") && !seen.body.contains("<d:write/>"));
    assert!(!seen.body.contains("principals/marie"), "{}", seen.body);
    let first = format!("{book}a.vcf");
    let read = marie.send("GET", &first, &[], "").await;
    assert_eq!((read.status, read.body.as_str()), (200, text.as_str()));

    // Lecture seule : ni écriture, ni suppression, ni déplacement ; copier chez soi, oui
    let new = format!("{book}n.vcf");
    marie.put("contacts/m.vcf", &card("m", "Marie Petit")).await;
    assert_eq!(marie.put(&new, &card("n", "Nadia Roux")).await.status, 403);
    assert_eq!(marie.send("DELETE", &first, &[], "").await.status, 403);
    let into = marie.destination(&new);
    let into = [("destination", into.as_str())];
    let mine = marie.destination("contacts/pris.vcf");
    let mine = [("destination", mine.as_str())];
    for method in ["MOVE", "COPY"] {
        let refused = marie.send(method, "contacts/m.vcf", &into, "").await;
        assert_eq!(refused.status, 403, "{method} : {}", refused.body);
    }
    let taken = marie.send("MOVE", &first, &mine, "").await;
    assert!(taken.status == 403 && taken.body.contains("unbind"));
    assert_eq!(marie.send("COPY", &first, &mine, "").await.status, 201);
    let (_, token, _) = sync(&marie, &book, "").await;

    // Écrire : les deux voient la suite, et le jeton de Marie reste valable
    share(&jean, AccessLevel::Write).await;
    let made = marie.put(&new, &card("n", "Nadia Roux")).await;
    assert_eq!(made.status, 201, "{}", made.body);
    let (status, _, changes) = sync(&marie, &book, &token).await;
    assert!(status == 207 && changes.contains("n.vcf") && !changes.contains("a.vcf"));
    let there = jean.send("GET", "contacts/n.vcf", &[], "").await;
    assert_eq!(there.body, card("n", "Nadia Roux"));
}

#[tokio::test]
async fn a_shared_book_leaves_with_its_share() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let marie = bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.put("contacts/a.vcf", &card("a", "Alice Durand")).await;
    share(&jean, AccessLevel::Manage).await;
    let book = shared(&marie).await.unwrap();
    let list = AccessListParams {
        book: book.trim_end_matches('/').into(),
    };
    let list = marie.books.access_list(list).await.unwrap();
    assert!(list.len() == 1 && list[0].level == AccessLevel::Manage);

    // Effacer le carnet d'un autre l'ôte de chez soi, sans rien effacer chez lui
    assert_eq!(marie.send("DELETE", &book, &[], "").await.status, 204);
    assert_eq!(shared(&marie).await, None);
    assert_eq!(
        jean.send("GET", "contacts/a.vcf", &[], "").await.status,
        200
    );
    let known = marie.books.shared_list(SharedListParams::default());
    let known = known.await.unwrap().remove(0).id;
    let surrealdb::types::RecordIdKey::String(key) = &known.key else {
        panic!("clé inattendue")
    };
    let back = SharedSetParams {
        id: format!("contacts_book:{key}"),
        hidden: false,
    };
    assert!(!marie.books.shared_set(back).await.unwrap().hidden);
    assert_eq!(shared(&marie).await, Some(book.clone()));

    let end = AccessRevokeParams {
        book: "contacts".into(),
        grantee: "auth_identity:marie".into(),
    };
    assert!(jean.books.access_revoke(end).await.unwrap().removed);
    let gone = marie.send("GET", &format!("{book}a.vcf"), &[], "").await;
    assert_eq!(gone.status, 404);
}
