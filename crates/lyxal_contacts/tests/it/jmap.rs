// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts en JMAP : lecture, recherche, photos, droits et bornes, par le registre des services.

use crate::support::{bench, card, Bench, Person};
use futures::StreamExt;
use lyxal_contacts::{
    jmap::{ContactsJmap, CONTACTS},
    models::{AccessGrantParams, AccessLevel, AccessRevokeParams},
    ContactsStore,
};
use lyxal_jmap::{
    memory::{MemoryBudget, MemoryClass},
    request::CoreLimits,
    service::{JmapServer, JmapSession, JmapUrls, Login, Meter},
};
use serde_json::{json, Value};
use std::sync::Arc;
use surrealdb::types::RecordId;

pub const MIB: u64 = 1 << 20;

/// Ce nœud, pour plusieurs personnes.
pub struct Jmap {
    pub contacts: ContactsJmap,
    server: JmapServer,
    budget: MemoryBudget,
    /// Mémoire d'une requête.
    pub memory: u64,
}

impl Jmap {
    pub fn new(bench: &Bench) -> Self {
        let limits = CoreLimits::default();
        let store = ContactsStore::new(bench.client.clone());
        let contacts = ContactsJmap::new(store, bench.bodies.clone(), limits);
        let url = || "https://jmap.example.test/".to_string();
        let urls = JmapUrls {
            api: url(),
            download: url(),
            upload: url(),
            event_source: url(),
            web_socket: url(),
        };
        Self {
            server: JmapServer::new(vec![Arc::new(contacts.clone())], limits, urls),
            contacts,
            budget: MemoryBudget::new(256 * MIB),
            memory: 32 * MIB,
        }
    }

    fn meter(&self) -> Meter {
        Meter::new(self.budget.reservation(MemoryClass::Read, self.memory))
    }

    pub async fn open(&self, person: &Person) -> JmapSession {
        let login = Login {
            client: person.pool.clone(),
            credential: RecordId::new("auth_app_password", "essai"),
        };
        self.server.open(login).await.unwrap()
    }

    /// Réponses `[méthode, contenu]` d'une requête.
    pub async fn calls(&self, person: &Person, calls: Value) -> Vec<(String, Value)> {
        let answers = self.calls_among_others(person, calls).await;
        assert_eq!(self.budget.used(), 0);
        answers
    }

    /// Pendant d'autres requêtes : le budget du nœud reste pris par elles.
    pub async fn calls_among_others(&self, person: &Person, calls: Value) -> Vec<(String, Value)> {
        let session = self.open(person).await;
        let request =
            json!({ "using": ["urn:ietf:params:jmap:core", CONTACTS], "methodCalls": calls });
        let request = self.server.parse(request.to_string().as_bytes()).unwrap();
        let mut meter = self.meter();
        let text = self.server.run(&session, request, &mut meter).await;
        let mut answer: Value = serde_json::from_slice(&text.unwrap()).unwrap();
        let answers = answer["methodResponses"].as_array_mut().unwrap().drain(..);
        answers
            .map(|mut one| (one[0].as_str().unwrap().to_string(), one[1].take()))
            .collect()
    }

    pub async fn call(&self, person: &Person, method: &str, arguments: Value) -> Value {
        let mut answers = self.calls(person, json!([[method, arguments, "0"]])).await;
        answers.remove(0).1
    }

    pub async fn download(&self, person: &Person, account: &str, blob: &str) -> Option<Vec<u8>> {
        let session = self.open(person).await;
        let found = self.server.download(&session, account, blob, self.meter());
        let found = found.await.unwrap()?;
        let chunks: Vec<_> = found.content.collect().await;
        let bytes: Vec<u8> = chunks.into_iter().flat_map(Result::unwrap).collect();
        assert_eq!(bytes.len() as u64, found.size);
        Some(bytes)
    }
}

pub fn kind(answer: &Value) -> &str {
    answer["type"].as_str().unwrap_or("")
}

/// Jean et son premier carnet.
pub async fn jean(bench: &Bench) -> Person {
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean
}

pub async fn grant(owner: &Person, book: &str) {
    grant_level(owner, book, AccessLevel::Read).await;
}

pub async fn grant_level(owner: &Person, book: &str, level: AccessLevel) {
    let params = AccessGrantParams {
        book: book.into(),
        grantee: "auth_identity:marie".into(),
        level,
        name: None,
    };
    owner.books.access_grant(params).await.unwrap();
}

pub async fn revoke(owner: &Person, book: &str) {
    let params = AccessRevokeParams {
        book: book.into(),
        grantee: "auth_identity:marie".into(),
    };
    owner.books.access_revoke(params).await.unwrap();
}

#[tokio::test]
async fn an_account_shows_its_books_and_cards() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let marie = bench.person("marie").await;
    // Rien n'a été créé : un compte vide, et la lecture n'en crée pas
    let empty = jmap.open(&marie).await;
    let accounts = &empty.session().accounts;
    assert_eq!(accounts.len(), 1);
    assert!(accounts
        .values()
        .all(|one| one.is_personal && !one.is_read_only));
    let read = jmap
        .call(
            &marie,
            "AddressBook/get",
            json!({ "accountId": "marie", "ids": null }),
        )
        .await;
    assert_eq!(read["list"], json!([]), "{read}");

    let jean = jean(&bench).await;
    let text = card("zoe", "Zoé").replace("END:", "X-INTERNE;X-P=1:secret\r\nEND:");
    jean.put("contacts/zoe.vcf", &text).await;
    jean.put("contacts/paul.vcf", &card("paul", "Paul")).await;
    let answers = jmap
        .calls(
            &jean,
            json!([
                ["AddressBook/get", { "accountId": "jean", "ids": null }, "0"],
                ["ContactCard/query", { "accountId": "jean", "filter": { "name": "zoé" } }, "1"],
                ["ContactCard/get", { "accountId": "jean", "#ids": { "resultOf": "1", "name": "ContactCard/query", "path": "/ids" } }, "2"],
                ["ContactCard/get", { "accountId": "jean", "ids": null, "properties": ["addressBookIds"] }, "3"],
                ["ContactCard/get", { "accountId": "jean", "ids": ["absent", "absent"] }, "4"],
                ["ContactCard/get", { "accountId": "jean", "ids": [], "properties": ["inconnue"] }, "5"],
                ["ContactCard/inconnue", { "accountId": "jean" }, "6"],
                ["AddressBook/get", { "accountId": "jean", "ids": ["absent"], "properties": ["name", "shareWith"] }, "7"],
            ]),
        )
        .await;
    let book = &answers[0].1["list"][0];
    let id = book["id"].as_str().unwrap();
    assert_eq!(book["isDefault"], true, "{book}");
    assert_eq!(
        book["myRights"],
        json!({ "mayRead": true, "mayWrite": true, "mayShare": false, "mayDelete": true })
    );
    assert_eq!(book.get("shareWith"), Some(&Value::Null));
    let read = &answers[2].1;
    let zoe = &read["list"][0];
    assert_eq!(zoe["uid"], "zoe", "{read}");
    assert_eq!(zoe["name"]["full"], "Zoé");
    assert_eq!(zoe["addressBookIds"], json!({ id: true }));
    assert!(!read.to_string().contains("secret"), "{read}");
    assert_eq!(read["state"], answers[1].1["queryState"]);
    let all = answers[3].1["list"].as_array().unwrap();
    assert_eq!(all.len(), 2);
    assert!(all.iter().all(|one| one.as_object().unwrap().len() == 2));
    assert_eq!(answers[4].1["notFound"], json!(["absent"]));
    assert_eq!(kind(&answers[5].1), "invalidArguments");
    assert_eq!(kind(&answers[6].1), "unknownMethod");
    assert_eq!(answers[7].1["notFound"], json!(["absent"]));
}

/// Fiche, carnet et compte d'un autre : toujours la réponse de ce qui n'existe pas.
#[tokio::test]
async fn nothing_crosses_an_account() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let (jean, marie) = (jean(&bench).await, bench.person("marie").await);
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let photo = "PHOTO:data:image/png\\;base64\\,iVBORw0KGgo=\r\nEND:";
    let text = card("zoe", "Zoé").replace("VERSION:3.0", "VERSION:4.0");
    let text = text
        .replace("END:", photo)
        .replace("\\;", ";")
        .replace("\\,", ",");
    jean.put("contacts/zoe.vcf", &text).await;
    let read = jmap
        .call(
            &jean,
            "ContactCard/get",
            json!({ "accountId": "jean", "ids": null }),
        )
        .await;
    let zoe = read["list"][0].clone();
    let id = zoe["id"].as_str().unwrap();
    let media = zoe["media"].as_object().unwrap().values().next().unwrap();
    let blob = media["blobId"].as_str().unwrap();
    let content = b"\x89PNG\r\n\x1a\n";
    let found = jmap.download(&jean, "jean", blob).await;
    assert_eq!(found.as_deref(), Some(&content[..]));

    let shared = ["marie", "jean"];
    for account in shared {
        for (method, arguments) in [
            ("AddressBook/get", json!({ "ids": null })),
            ("AddressBook/changes", json!({ "sinceState": "1" })),
            ("ContactCard/get", json!({ "ids": [id] })),
            (
                "ContactCard/changes",
                json!({ "sinceState": read["state"] }),
            ),
            ("ContactCard/query", json!({ "filter": { "uid": "zoe" } })),
            (
                "ContactCard/queryChanges",
                json!({ "sinceQueryState": read["state"] }),
            ),
        ] {
            let mut arguments = arguments;
            arguments["accountId"] = json!(account);
            let answer = jmap.call(&marie, method, arguments).await;
            if account == "jean" {
                assert_eq!(answer, json!({ "type": "accountNotFound" }), "{method}");
            }
            assert!(!answer.to_string().contains("Zoé"), "{method} {answer}");
            match (account, method) {
                ("marie", "ContactCard/get") => assert_eq!(answer["notFound"], json!([id])),
                ("marie", "ContactCard/changes" | "ContactCard/queryChanges") => {
                    assert_eq!(kind(&answer), "cannotCalculateChanges");
                }
                ("marie", "ContactCard/query") => assert_eq!(answer["ids"], json!([])),
                _ => {}
            }
        }
        assert!(jmap.download(&marie, account, blob).await.is_none());
    }

    // Partagé : lu dans le compte de Jean seulement, puis plus du tout
    grant(&jean, "contacts").await;
    let session = jmap.open(&marie).await;
    let account = session
        .session()
        .accounts
        .iter()
        .find(|(id, _)| id.as_str() == "jean");
    assert!(!account.unwrap().1.is_personal);
    let own = jmap
        .call(
            &marie,
            "ContactCard/get",
            json!({ "accountId": "marie", "ids": [id] }),
        )
        .await;
    assert_eq!(own["notFound"], json!([id]));
    let seen = jmap
        .call(
            &marie,
            "ContactCard/get",
            json!({ "accountId": "jean", "ids": [id] }),
        )
        .await;
    assert_eq!(seen["list"], json!([zoe]));
    let books = jmap
        .call(
            &marie,
            "AddressBook/get",
            json!({ "accountId": "jean", "ids": null }),
        )
        .await;
    assert_eq!(books["list"][0]["myRights"]["mayWrite"], false, "{books}");
    assert!(jmap.download(&marie, "marie", blob).await.is_none());
    assert!(jmap.download(&marie, "jean", blob).await.is_some());
    revoke(&jean, "contacts").await;
    let seen = jmap
        .call(
            &marie,
            "ContactCard/get",
            json!({ "accountId": "jean", "ids": [id] }),
        )
        .await;
    assert_eq!(kind(&seen), "accountNotFound");
    assert!(jmap.download(&marie, "jean", blob).await.is_none());

    // Photo remplacée : l'ancienne n'existe plus
    let other = text.replace("iVBORw0KGgo=", "iVBORw0KGgoA");
    assert_eq!(jean.put("contacts/zoe.vcf", &other).await.status, 204);
    assert!(jmap.download(&jean, "jean", blob).await.is_none());
}

#[tokio::test]
async fn a_search_translates_every_condition() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    for (uid, lines) in [
        ("zoe", "FN:Zoé Martin\r\nN:Martin;Zoé;;;\r\nORG:Atelier\r\nTEL:0102\r\nNICKNAME:Zouzou\r\nCREATED:20200102T030405Z\r\nREV:20210102T030405Z"),
        ("paul", "FN:Paul Petit\r\nN:Petit;Paul;;;\r\nEMAIL:paul@exemple.test\r\nNOTE:Clé du portail\r\nCREATED:20220102T030405Z\r\nREV:20220102T030405Z"),
        ("equipe", "FN:Équipe\r\nKIND:group\r\nMEMBER:urn:uuid:zoe\r\nCREATED:20230102T030405Z\r\nREV:20230102T030405Z"),
    ] {
        let text = format!("BEGIN:VCARD\r\nVERSION:4.0\r\nUID:{uid}\r\n{lines}\r\nEND:VCARD\r\n");
        assert_eq!(jean.put(&format!("contacts/{uid}.vcf"), &text).await.status, 201);
    }
    let read = jmap
        .call(
            &jean,
            "ContactCard/get",
            json!({ "accountId": "jean", "ids": null, "properties": ["uid", "addressBookIds"] }),
        )
        .await;
    let cards = read["list"].as_array().unwrap();
    let uid = |id: &Value| {
        let card = cards.iter().find(|card| card["id"] == *id).unwrap();
        card["uid"].as_str().unwrap().to_string()
    };
    let book = cards[0]["addressBookIds"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap();
    let sort = json!([{ "property": "created" }]);
    let find = async |filter: Value| {
        let arguments =
            json!({ "accountId": "jean", "filter": filter, "sort": sort, "calculateTotal": true });
        let answer = jmap.call(&jean, "ContactCard/query", arguments).await;
        let Some(ids) = answer["ids"].as_array() else {
            return vec![kind(&answer).to_string()];
        };
        assert_eq!(answer["total"], ids.len());
        assert_eq!(answer["canCalculateChanges"], false);
        ids.iter().map(uid).collect::<Vec<_>>()
    };
    let all = ["zoe", "paul", "equipe"];
    for (filter, expected) in [
        (json!(null), &all[..]),
        (json!({}), &all),
        (json!({ "inAddressBook": book }), &all),
        (json!({ "inAddressBook": "absent" }), &[]),
        (json!({ "uid": "zoe" }), &["zoe"]),
        (json!({ "hasMember": "urn:uuid:zoe" }), &["equipe"]),
        (json!({ "kind": "group" }), &["equipe"]),
        (json!({ "createdBefore": "2022-01-02T03:04:05Z" }), &["zoe"]),
        (
            json!({ "createdAfter": "2022-01-02T03:04:05Z" }),
            &["paul", "equipe"],
        ),
        (json!({ "updatedBefore": "2022-01-02T03:04:05Z" }), &["zoe"]),
        (
            json!({ "updatedAfter": "2022-01-02T03:04:05Z" }),
            &["paul", "equipe"],
        ),
        (json!({ "text": "portail" }), &["paul"]),
        (json!({ "name": "martin", "kind": "individual" }), &["zoe"]),
        (json!({ "name/given": "paul" }), &["paul"]),
        (json!({ "name/surname": "petit" }), &["paul"]),
        (json!({ "name/surname2": "petit" }), &[]),
        (json!({ "nickname": "zouzou" }), &["zoe"]),
        (json!({ "organization": "atelier" }), &["zoe"]),
        (json!({ "email": "paul@exemple.test" }), &["paul"]),
        (json!({ "phone": "0102" }), &["zoe"]),
        (json!({ "onlineService": "x" }), &[]),
        (json!({ "address": "x" }), &[]),
        (json!({ "note": "clé" }), &["paul"]),
        (
            json!({ "operator": "NOT", "conditions": [{ "uid": "zoe" }, { "uid": "paul" }] }),
            &["equipe"],
        ),
        (
            json!({ "operator": "OR", "conditions": [{ "uid": "zoe" }, { "operator": "AND", "conditions": [{ "kind": "group" }, { "name": "équipe" }] }] }),
            &["zoe", "equipe"],
        ),
        (json!({ "kind": 3 }), &["invalidArguments"]),
        (json!({ "inconnu": "x" }), &["invalidArguments"]),
        (json!({ "text": "x".repeat(1_025) }), &["unsupportedFilter"]),
        (
            json!({ "operator": "AND", "conditions": vec![json!({ "text": "a" }); 33] }),
            &["unsupportedFilter"],
        ),
    ] {
        let found = find(filter.clone()).await;
        assert_eq!(found, expected, "{filter}");
    }

    let sorted = async |property: &str, ascending: bool| {
        let sort = json!([{ "property": property, "isAscending": ascending }]);
        let arguments = json!({ "accountId": "jean", "sort": sort, "position": 1, "limit": 1 });
        let answer = jmap.call(&jean, "ContactCard/query", arguments).await;
        match answer["ids"].get(0) {
            Some(id) => uid(id),
            None => kind(&answer).to_string(),
        }
    };
    for (property, ascending, expected) in [
        ("created", false, "paul"),
        ("updated", true, "paul"),
        ("name/given", true, "paul"),
        ("name/surname", false, "zoe"),
        ("name/surname2", true, "unsupportedSort"),
        ("inconnu", true, "unsupportedSort"),
    ] {
        assert_eq!(sorted(property, ascending).await, expected, "{property}");
    }

    // Compte inchangé : aucune différence ; sinon tout est à refaire
    let state = &read["state"];
    let same = json!({ "accountId": "jean", "sinceQueryState": state, "filter": { "kind": "group" }, "calculateTotal": true });
    let answer = jmap
        .call(&jean, "ContactCard/queryChanges", same.clone())
        .await;
    assert_eq!(answer["newQueryState"], *state);
    assert_eq!(
        (&answer["total"], &answer["added"]),
        (&json!(1), &json!([]))
    );
    jean.put("contacts/neuf.vcf", &card("neuf", "Neuf")).await;
    let answer = jmap.call(&jean, "ContactCard/queryChanges", same).await;
    assert_eq!(kind(&answer), "cannotCalculateChanges");
    assert!(jmap.contacts.snapshot()["contacts.search.done"] > 20);
}

/// Aucune réponse incomplète : ce qui ne tient pas est refusé, et toute la mémoire est rendue.
#[tokio::test]
async fn a_request_is_bounded_by_its_memory() {
    let bench = bench().await;
    let mut jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let note = format!(
        "{}END:",
        format!("NOTE:{}\r\n", "é".repeat(20_000)).repeat(5)
    );
    for number in 0..30 {
        let text = card(&format!("n{number}"), "Long").replace("END:", &note);
        let made = jean.put(&format!("contacts/n{number}.vcf"), &text).await;
        assert_eq!(made.status, 201, "{}", made.body);
    }
    // Plus que les 4 Mio d'un appel à la base
    let all = json!({ "accountId": "jean", "ids": null });
    let read = jmap.call(&jean, "ContactCard/get", all.clone()).await;
    assert_eq!(
        read["list"].as_array().map(Vec::len),
        Some(30),
        "{}",
        kind(&read)
    );
    jmap.memory = 11 * MIB;
    let read = jmap.call(&jean, "ContactCard/get", all).await;
    assert_eq!(kind(&read), "requestTooLarge");
    let light = json!({ "accountId": "jean", "ids": null, "properties": ["id"] });
    let read = jmap.call(&jean, "ContactCard/get", light).await;
    assert_eq!(read["list"].as_array().unwrap().len(), 30);
    let many: Vec<String> = (0..501).map(|number| format!("n{number}")).collect();
    let many = json!({ "accountId": "jean", "ids": many });
    let read = jmap.call(&jean, "ContactCard/get", many).await;
    assert_eq!(kind(&read), "requestTooLarge");
}

/// Une recherche réserve ce qu'elle garde de chaque fiche, à sa taille réelle, avant de le garder.
#[tokio::test]
async fn a_search_reserves_what_it_keeps() {
    let bench = bench().await;
    let mut jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    jean.put("contacts/n1.vcf", &card("n1", "Long")).await;
    // Sans les gardes, qui comptent une fiche à la fois
    bench
        .run(
            "REMOVE EVENT contacts_card_guard ON TABLE contacts_card;
             REMOVE EVENT contacts_card_changed_event ON TABLE contacts_card;
             LET $one = (SELECT * FROM ONLY contacts_card WHERE uid = 'n1' LIMIT 1);
             LET $book = $one.book;
             INSERT INTO contacts_card (<array> 10..1010).map(|$n| object::extend($one, {
                 id: type::record('contacts_card', 'n' + <string> $n), uid: 'n' + <string> $n, seq: $n,
                 name: 'n' + <string> $n + '.vcf', given: string::repeat('é', 255), surname: string::repeat('é', 255) })) RETURN NONE;
             UPDATE $book SET seq = 1010, card_count += 1000;",
        )
        .await;
    let search = |filter: Value, sort: Value| json!({ "accountId": "jean", "filter": filter, "sort": sort, "calculateTotal": true });
    let note = search(json!({ "note": "absent" }), json!([]));
    let found = jmap.call(&jean, "ContactCard/query", note.clone()).await;
    assert_eq!(found["total"], 0, "{found}");
    // Au texte de trancher : 1 000 fiches gardées avec leurs noms, de 1 020 octets
    jmap.memory = 13 * MIB;
    let refused = jmap.call(&jean, "ContactCard/query", note).await;
    assert_eq!(kind(&refused), "requestTooLarge");
    // Deux noms repliés par fiche, de 510 octets : même répétés, ils tiennent
    let by = |rank: usize| json!({ "property": (["name/given", "name/surname"][rank % 2]) });
    let sorted = search(Value::Null, (0..16).map(by).collect());
    let found = jmap.call(&jean, "ContactCard/query", sorted.clone()).await;
    assert_eq!(found["total"], 1_001, "{found}");
    // Mais pas quand ils ne tiennent plus
    jmap.memory = 25 * MIB / 2;
    let refused = jmap.call(&jean, "ContactCard/query", sorted).await;
    assert_eq!(kind(&refused), "requestTooLarge");
    assert_eq!(
        jmap.contacts.snapshot()["contacts.search.refused.memory"],
        2
    );
}
