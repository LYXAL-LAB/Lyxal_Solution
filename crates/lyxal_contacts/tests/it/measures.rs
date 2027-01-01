// SPDX-License-Identifier: AGPL-3.0-only

//! Durées de bout en bout, base et chiffrement compris :
//! `cargo test -p lyxal_contacts --release --test it measures -- --ignored --nocapture`.

use crate::{
    import::{import, jean, SKIP},
    jmap::Jmap,
    support::{bench, bench_on, card},
    sync::BOOK,
};
use lyxal_contacts::{
    models::{AccessGrantParams, AccessLevel, CompleteParams, PersonRef, SharedListParams},
    ContactsStore,
};
use serde_json::{json, Value};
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

/// Une requête JMAP, connexion à la base comprise : ouverture des comptes, méthode, réponse écrite.
/// `LYXAL_BASE=ws://127.0.0.1:8000` mesure un serveur, sur son propre moteur.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, en version optimisée"]
async fn jmap_reads_of_ten_thousand_cards() {
    let base = std::env::var("LYXAL_BASE").unwrap_or_else(|_| "mem://".to_string());
    let bench = bench_on(&base).await;
    let jean = jean(&bench).await;
    let file: String = (0..10_000)
        .map(|number| {
            let note = format!("NOTE:{}\r\nEND:VCARD", "x".repeat(700));
            let name = format!("Nom{} Prénom{number}", number % 97);
            card(&format!("n{number}"), &name).replace("END:VCARD", &note)
        })
        .collect();
    assert_eq!(
        import(&bench, &jean, SKIP, file.as_bytes()).await.total,
        10_000
    );
    for number in 1..50 {
        let headers = [("content-type", "application/xml")];
        let made = jean
            .send("MKCOL", &format!("b{number}/"), &headers, BOOK)
            .await;
        assert_eq!(made.status, 201, "{}", made.body);
    }
    let jmap = Jmap::new(&bench);
    let account = |mut arguments: Value| {
        arguments["accountId"] = json!("jean");
        arguments
    };
    let all = account(json!({ "limit": 500 }));
    let first = jmap.call(&jean, "ContactCard/query", all).await;
    let ids = &first["ids"];
    // Écritures des deux protocoles tour à tour, sur le même carnet : même charge, même moment
    let (mut put, mut patched, mut added, mut made, mut opened) =
        <(Vec<_>, Vec<_>, Vec<_>, Vec<_>, Vec<_>)>::default();
    let home = jmap.call(&jean, "AddressBook/get", account(json!({ "ids": null })));
    let home = home.await["list"].as_array().unwrap().clone();
    let home = home.iter().find(|book| book["isDefault"] == true).unwrap()["id"].clone();
    for (number, id) in ids.as_array().unwrap().iter().take(100).enumerate() {
        let note = format!("NOTE:{}\r\nEND:VCARD", "y".repeat(700));
        let text = |uid: &str| card(uid, "Changée").replace("END:VCARD", &note);
        let start = Instant::now();
        jmap.open(&jean).await;
        opened.push(start.elapsed());
        let uid = format!("n{}", 9_000 + number);
        let name = bench
            .values::<String>(&format!(
                "SELECT VALUE name FROM contacts_card WHERE uid = '{uid}'"
            ))
            .await;
        let start = Instant::now();
        let wrote = jean
            .put(&format!("contacts/{}", name[0]), &text(&uid))
            .await;
        put.push(start.elapsed());
        assert_eq!(wrote.status, 204, "{}", wrote.body);
        let uid = format!("dav{number}");
        let start = Instant::now();
        let wrote = jean.put(&format!("contacts/{uid}.vcf"), &text(&uid)).await;
        added.push(start.elapsed());
        assert_eq!(wrote.status, 201, "{}", wrote.body);
        let update = account(
            json!({ "update": { (id.as_str().unwrap()): { "name": { "full": "Changée" } } } }),
        );
        let start = Instant::now();
        let wrote = jmap.call(&jean, "ContactCard/set", update).await;
        patched.push(start.elapsed());
        assert!(wrote["updated"].is_object(), "{wrote}");
        let create = account(
            json!({ "create": { "c": { "addressBookIds": { (home.as_str().unwrap()): true },
            "name": { "full": "Neuve" }, "notes": { "n": { "note": "y".repeat(700) } } } } }),
        );
        let start = Instant::now();
        let wrote = jmap.call(&jean, "ContactCard/set", create).await;
        made.push(start.elapsed());
        assert!(wrote["created"].is_object(), "{wrote}");
    }
    show("JMAP, ouverture des comptes", opened);
    show("CardDAV, fiche changée", put);
    show("ContactCard/set, fiche changée", patched);
    show("CardDAV, fiche neuve", added);
    show("ContactCard/set, fiche neuve", made);
    let first = jmap
        .call(&jean, "ContactCard/query", account(json!({ "limit": 500 })))
        .await;
    let (ids, state) = (&first["ids"], &first["queryState"]);
    let sort = json!([{ "property": "name/surname" }, { "property": "updated" }]);
    let text = "zzz";
    for (name, method, arguments, times) in [
        ("500 fiches", "ContactCard/get", json!({ "ids": ids }), 30),
        (
            "500 fiches, sans texte",
            "ContactCard/get",
            json!({ "ids": ids, "properties": ["id"] }),
            30,
        ),
        (
            "rien de neuf",
            "ContactCard/changes",
            json!({ "sinceState": state }),
            100,
        ),
        (
            "page neuve de 500",
            "ContactCard/changes",
            json!({ "sinceState": "1" }),
            20,
        ),
        ("50 carnets", "AddressBook/get", json!({ "ids": null }), 50),
        (
            "toutes, triées",
            "ContactCard/query",
            json!({ "sort": sort }),
            30,
        ),
        (
            "par nom",
            "ContactCard/query",
            json!({ "filter": { "name": "nom12" } }),
            30,
        ),
        (
            "note, refusée",
            "ContactCard/query",
            json!({ "filter": { "note": text } }),
            5,
        ),
        (
            "note, 1 030 textes",
            "ContactCard/query",
            json!({ "filter": { "note": text, "name": "nom1" } }),
            5,
        ),
    ] {
        let mut spent = Vec::new();
        for _ in 0..times {
            let start = Instant::now();
            let answer = jmap.call(&jean, method, account(arguments.clone())).await;
            spent.push(start.elapsed());
            let refused = name.ends_with("refusée");
            assert_eq!(
                answer["type"].is_string(),
                refused,
                "{name} {}",
                answer["type"]
            );
        }
        show(&format!("{method}, {name}"), spent);
    }
}
