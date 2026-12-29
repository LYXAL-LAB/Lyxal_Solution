// SPDX-License-Identifier: AGPL-3.0-only

//! Durées de bout en bout, base et chiffrement compris :
//! `cargo test -p lyxal_contacts --release --test it measures -- --ignored --nocapture`.

use crate::support::{bench, card};
use lyxal_contacts::{
    models::{AccessGrantParams, AccessLevel, CompleteParams, PersonRef, SharedListParams},
    ContactsStore,
};
use std::time::{Duration, Instant};

const COUNT: usize = 2_000;

fn show(name: &str, mut times: Vec<Duration>) {
    times.sort();
    let at = |part: usize| times[(times.len() - 1) * part / 100];
    println!("{name} : médiane {:.1?}, 95e {:.1?}", at(50), at(95));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, en version optimisée"]
async fn a_book_of_two_thousand_cards() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let first = [
        "Élodie", "Jean", "Marie", "Paul", "Zoé", "Louis", "Emma", "Hugo",
    ];
    let last = ["Durand", "Martin", "Bernard", "Petit", "Robert"];
    let mut writes = Vec::new();
    for number in 0..COUNT {
        let name = format!("{} {}", first[number % 8], last[number / 8 % 5]);
        let filler = format!("NOTE:{}\r\nEND:VCARD", "x".repeat(700));
        let text = card(&format!("n{number}"), &name).replace("END:VCARD", &filler);
        let start = Instant::now();
        let made = jean.put(&format!("contacts/n{number}.vcf"), &text).await;
        writes.push(start.elapsed());
        assert_eq!(made.status, 201);
    }
    show("PUT, 200 premiers", writes[..200].to_vec());
    show("PUT, 200 derniers", writes[COUNT - 200..].to_vec());

    let search = "<C:addressbook-query xmlns=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:carddav\"><prop><getetag/></prop><C:filter><C:prop-filter name=\"FN\"><C:text-match>élodie martin</C:text-match></C:prop-filter></C:filter></C:addressbook-query>";
    let sync = "<sync-collection xmlns=\"DAV:\"><sync-token/><sync-level>1</sync-level><prop><getetag/></prop></sync-collection>";
    for (name, method, body, times, count) in [
        ("GET d'une fiche", "GET", "", 50, 0),
        ("première synchronisation", "REPORT", sync, 3, COUNT),
        ("recherche CardDAV", "REPORT", search, 3, COUNT / 40),
        ("export", "GET", "", 3, 0),
    ] {
        let headers = [("content-type", "application/xml"), ("depth", "1")];
        let headers = if method == "GET" { &[] } else { &headers[..] };
        let address = if times == 50 {
            "contacts/n7.vcf"
        } else {
            "contacts/"
        };
        let mut spent = Vec::new();
        for _ in 0..times {
            let start = Instant::now();
            let reply = jean.send(method, address, headers, body).await;
            spent.push(start.elapsed());
            assert!([200, 207].contains(&reply.status), "{name}");
            assert_eq!(reply.body.matches(".vcf<").count(), count, "{name}");
        }
        show(name, spent);
    }

    // Marie lit et complète dans le carnet que Jean partage avec l'organisation
    let marie = bench.person("marie").await;
    let params = AccessGrantParams {
        book: "contacts".into(),
        grantee: "auth_organization:alpha".into(),
        level: AccessLevel::Read,
        name: None,
    };
    jean.books.access_grant(params).await.unwrap();
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let shared = marie.books.shared_list(SharedListParams::default()).await;
    let shared = shared.unwrap().remove(0).book.unwrap();
    let mut spent = Vec::new();
    for _ in 0..50 {
        let start = Instant::now();
        let read = marie
            .send("GET", &format!("{shared}/n7.vcf"), &[], "")
            .await;
        spent.push(start.elapsed());
        assert_eq!(read.status, 200);
    }
    show("GET d'une fiche partagée", spent);

    let host = ContactsStore::new(bench.client.clone());
    for (person, text) in [
        ("jean", "el"),
        ("jean", "elodie mar"),
        ("jean", "zzz"),
        ("marie", "elodie mar"),
    ] {
        let mut spent = Vec::new();
        for _ in 0..50 {
            let params = CompleteParams {
                search: text.to_string(),
                limit: None,
                person: Some(PersonRef {
                    identity: format!("auth_identity:{person}"),
                    tenant: "auth_organization:alpha".to_string(),
                }),
            };
            let start = Instant::now();
            host.complete(params).await.unwrap();
            spent.push(start.elapsed());
        }
        show(&format!("complétion « {text} » ({person})"), spent);
    }
}
