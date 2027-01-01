// SPDX-License-Identifier: AGPL-3.0-only

//! Écritures par JMAP : carnets, fiches et copies, mêlées à celles de CardDAV.

use crate::{
    jmap::{grant, grant_level, jean, kind, revoke, Jmap, MIB},
    support::{bench, card, Person},
};
use lyxal_contacts::models::AccessLevel;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::task::JoinSet;

const PNG: &str = "iVBORw0KGgo=";

/// Une méthode dans le compte de Jean.
async fn on_jean(jmap: &Jmap, person: &Person, method: &str, mut arguments: Value) -> Value {
    arguments["accountId"] = json!("jean");
    jmap.call(person, method, arguments).await
}

async fn all(jmap: &Jmap, person: &Person, account: &str, kind: &str) -> Value {
    let arguments = json!({ "accountId": account, "ids": null });
    jmap.call(person, &format!("{kind}/get"), arguments).await
}

async fn default_id(jmap: &Jmap, person: &Person, account: &str) -> String {
    let read = all(jmap, person, account, "AddressBook").await;
    let mut books = read["list"].as_array().unwrap().iter();
    let found = books.find(|book| book["isDefault"] == true);
    found.unwrap()["id"].as_str().unwrap().to_string()
}

async fn one(jmap: &Jmap, person: &Person, id: &Value) -> Value {
    let read = on_jean(jmap, person, "ContactCard/get", json!({ "ids": [id] })).await;
    read["list"][0].clone()
}

/// Texte rendu par CardDAV de la fiche qui a cet `UID`.
async fn text_of(person: &Person, uid: &str) -> String {
    let filter = format!("<C:addressbook-query xmlns:C=\"urn:ietf:params:xml:ns:carddav\" xmlns=\"DAV:\"><prop><C:address-data/></prop><C:filter><C:prop-filter name=\"UID\"><C:text-match match-type=\"equals\">{uid}</C:text-match></C:prop-filter></C:filter></C:addressbook-query>");
    let headers = [("depth", "1"), ("content-type", "application/xml")];
    let found = person.send("REPORT", "contacts/", &headers, &filter).await;
    let start = found
        .body
        .find("BEGIN:VCARD")
        .unwrap_or_else(|| panic!("{}", found.body));
    let end = found.body.find("END:VCARD").unwrap();
    found.body[start..end].replace("&#13;", "\r")
}

#[tokio::test]
async fn a_first_write_opens_the_contacts() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = bench.person("jean").await;
    let before = on_jean(&jmap, &jean, "AddressBook/get", json!({ "ids": null })).await;
    let answers = jmap
        .calls(
            &jean,
            json!([
                ["AddressBook/set", { "accountId": "jean", "ifInState": before["state"],
                    "create": { "b": { "name": "Chantier" } }, "onSuccessSetIsDefault": "#b" }, "0"],
                ["ContactCard/set", { "accountId": "jean",
                    "create": { "c": { "addressBookIds": { "#b": true }, "name": { "full": "Zoé" } } } }, "1"],
                ["AddressBook/get", { "accountId": "jean", "ids": null }, "2"],
            ]),
        )
        .await;
    let (books, cards) = (&answers[0].1, &answers[1].1);
    let book = &books["created"]["b"];
    assert_eq!(books["oldState"], before["state"], "{books}");
    assert_eq!(book["isDefault"], true, "{books}");
    assert_eq!(book["description"], Value::Null);
    assert_eq!(book["isSubscribed"], true);
    assert!(book.get("name").is_none(), "{books}");
    assert_eq!(answers[2].1["state"], books["newState"]);
    let mut defaults = answers[2].1["list"].as_array().unwrap().iter();
    assert_eq!(
        defaults
            .clone()
            .filter(|one| one["isDefault"] == true)
            .count(),
        1
    );
    assert!(defaults.any(|one| one["id"] == book["id"] && one["isDefault"] == true));
    let made = &cards["created"]["c"];
    assert!(
        made["uid"].as_str().unwrap().starts_with("urn:uuid:"),
        "{cards}"
    );
    assert!(made["created"].is_string() && made["updated"].is_string());
    let read = on_jean(
        &jmap,
        &jean,
        "ContactCard/get",
        json!({ "ids": [made["id"]] }),
    )
    .await;
    let zoe = &read["list"][0];
    assert_eq!(zoe["id"], made["id"]);
    assert_eq!(zoe["name"]["full"], "Zoé");
    assert_eq!(read["state"], cards["newState"]);
}

#[tokio::test]
async fn books_are_created_changed_and_destroyed() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let home = default_id(&jmap, &jean, "jean").await;
    let set = async |arguments: Value| on_jean(&jmap, &jean, "AddressBook/set", arguments).await;
    for (object, error) in [
        (
            json!({}),
            json!({ "type": "invalidProperties", "properties": ["name"] }),
        ),
        (
            json!({ "name": "" }),
            json!({ "type": "invalidProperties", "properties": ["name"] }),
        ),
        (
            json!({ "name": "é".repeat(128) }),
            json!({ "type": "invalidProperties", "properties": ["name"] }),
        ),
        (
            json!({ "name": "x", "sortOrder": -1 }),
            json!({ "type": "invalidProperties", "properties": ["sortOrder"] }),
        ),
        (
            json!({ "name": "x", "isDefault": true }),
            json!({ "type": "invalidProperties", "properties": ["isDefault"] }),
        ),
        (
            json!({ "name": "x", "shareWith": { "marie": {} } }),
            json!({ "type": "invalidProperties", "properties": ["shareWith"] }),
        ),
        (
            json!({ "name": "x", "isSubscribed": false }),
            json!({ "type": "forbidden" }),
        ),
    ] {
        let answer = set(json!({ "create": { "b": object } })).await;
        let mut refused = answer["notCreated"]["b"].clone();
        refused.as_object_mut().unwrap().remove("description");
        assert_eq!(refused, error, "{object}");
        assert_eq!(answer["oldState"], answer["newState"]);
    }
    let given = json!({ "name": "Chantier", "description": "Nord", "sortOrder": 3, "isSubscribed": true, "shareWith": null });
    let made = set(json!({ "create": { "b": given } })).await;
    let book = made["created"]["b"]["id"].as_str().unwrap().to_string();
    let mut told: Vec<&String> = made["created"]["b"].as_object().unwrap().keys().collect();
    told.sort();
    assert_eq!(told, ["id", "isDefault", "myRights"]);

    for (patch, error) in [
        (json!({ "name": null }), "invalidProperties"),
        (json!({ "shareWith": { "marie": {} } }), "invalidProperties"),
        (json!({ "shareWith/marie": {} }), "invalidProperties"),
        (json!({ "isDefault": true }), "invalidProperties"),
        (json!({ "isSubscribed": false }), "forbidden"),
    ] {
        let answer = set(json!({ "update": { (&book): patch } })).await;
        assert_eq!(
            kind(&answer["notUpdated"][&book]),
            error,
            "{patch} {answer}"
        );
        assert_eq!(answer["oldState"], answer["newState"]);
    }
    let same = set(json!({ "update": { (&book): { "name": "Chantier" } } })).await;
    assert_eq!(same["updated"], json!({ (&book): null }));
    assert_eq!(same["oldState"], same["newState"]);
    let patch = json!({ "name": "Chantier sud", "description": null, "sortOrder": null });
    let changed = set(json!({ "update": { (&book): patch }, "ifInState": made["newState"] })).await;
    assert_eq!(
        changed["updated"],
        json!({ (&book): { "sortOrder": 0 } }),
        "{changed}"
    );
    let read = on_jean(&jmap, &jean, "AddressBook/get", json!({ "ids": [book] })).await;
    assert_eq!(read["list"][0]["name"], "Chantier sud");
    assert_eq!(read["list"][0]["description"], Value::Null);
    assert_eq!(read["state"], changed["newState"]);
    let stale =
        set(json!({ "update": { (&book): { "name": "x" } }, "ifInState": made["newState"] })).await;
    assert_eq!(kind(&stale), "stateMismatch");

    // Défaut choisi, puis perdu avec son carnet ; chaque changement est dit
    let chosen = set(json!({ "onSuccessSetIsDefault": book })).await;
    assert_eq!(
        chosen["updated"],
        json!({ (&book): { "isDefault": true }, (&home): { "isDefault": false } })
    );
    for ignored in [json!("absent"), json!("#absent"), Value::Null] {
        let answer = set(json!({ "onSuccessSetIsDefault": ignored })).await;
        assert_eq!(answer["oldState"], answer["newState"], "{answer}");
    }
    // Un seul refus : le défaut ne change pas
    let refused = set(json!({ "destroy": ["absent"], "onSuccessSetIsDefault": home })).await;
    assert_eq!(kind(&refused["notDestroyed"]["absent"]), "notFound");
    assert_eq!(default_id(&jmap, &jean, "jean").await, book);

    let card = json!({ "addressBookIds": { (&book): true }, "name": { "full": "Zoé" } });
    on_jean(
        &jmap,
        &jean,
        "ContactCard/set",
        json!({ "create": { "c": card } }),
    )
    .await;
    let full = set(json!({ "destroy": [book] })).await;
    assert_eq!(kind(&full["notDestroyed"][&book]), "addressBookHasContents");
    let gone = set(json!({ "destroy": [book], "onDestroyRemoveContents": true })).await;
    assert_eq!(gone["destroyed"], json!([book]), "{gone}");
    assert_eq!(gone["updated"], json!({ (&home): { "isDefault": true } }));
    let cards = all(&jmap, &jean, "jean", "ContactCard").await;
    assert_eq!(cards["list"], json!([]));
    let told = on_jean(
        &jmap,
        &jean,
        "AddressBook/changes",
        json!({ "sinceState": gone["oldState"] }),
    )
    .await;
    assert_eq!(told["newState"], gone["newState"]);
    assert_eq!(told["destroyed"], json!([book]));

    bench
        .run("fn::contacts_settings_set({ tenant: 'auth_organization:alpha', max_books: 1 });")
        .await;
    let over = set(json!({ "create": { "b": { "name": "x" } } })).await;
    assert_eq!(kind(&over["notCreated"]["b"]), "overQuota", "{over}");
}

/// Les descriptions ne sont lues que demandées, dans la place réservée ; l'état les suit sans elles.
#[tokio::test]
async fn long_descriptions_are_read_on_demand() {
    let bench = bench().await;
    let mut jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let long = |number: usize| format!("{number} {}", "é".repeat(4_000));
    let books = (0..40).map(|number| {
        let book = json!({ "name": format!("C{number}"), "description": long(number) });
        (format!("c{number}"), book)
    });
    let books = json!({ "create": serde_json::Map::from_iter(books) });
    let made = on_jean(&jmap, &jean, "AddressBook/set", books).await;
    assert_eq!(made["created"].as_object().unwrap().len(), 40, "{made}");
    // Rien à redire de ce qui est rangé comme demandé
    assert!(made["created"]["c1"].get("description").is_none());
    let read = all(&jmap, &jean, "jean", "AddressBook").await;
    assert_eq!(read["state"], made["newState"]);
    let list = read["list"].as_array().unwrap();
    for number in 0..40 {
        let name = format!("C{number}");
        let book = list.iter().find(|book| book["name"] == name.as_str());
        assert_eq!(book.unwrap()["description"], long(number));
    }

    jmap.memory = MIB;
    let refused = all(&jmap, &jean, "jean", "AddressBook").await;
    assert_eq!(kind(&refused), "requestTooLarge", "{refused}");
    for asked in [
        json!({ "ids": [] }),
        json!({ "ids": null, "properties": ["name"] }),
    ] {
        let light = on_jean(&jmap, &jean, "AddressBook/get", asked).await;
        assert_eq!(light["state"], read["state"], "{light}");
    }
    let since = json!({ "sinceState": read["state"] });
    let same = on_jean(&jmap, &jean, "AddressBook/changes", since.clone()).await;
    assert_eq!(same["newState"], read["state"], "{same}");

    jmap.memory = 8 * MIB;
    assert_eq!(all(&jmap, &jean, "jean", "AddressBook").await, read);
    let id = made["created"]["c3"]["id"].as_str().unwrap();
    for description in [json!("court"), Value::Null] {
        let patch = json!({ "update": { (id): { "description": description, "sortOrder": 9 } } });
        let set = on_jean(&jmap, &jean, "AddressBook/set", patch.clone()).await;
        assert_eq!(set["updated"], json!({ (id): null }), "{set}");
        let told = on_jean(&jmap, &jean, "AddressBook/changes", since.clone()).await;
        assert_eq!(told["updated"], json!([id]));
        assert_eq!(told["newState"], set["newState"]);
        // Déjà ainsi : rien n'est écrit
        let again = on_jean(&jmap, &jean, "AddressBook/set", patch).await;
        assert_eq!(again["newState"], set["newState"]);
        let one = on_jean(&jmap, &jean, "AddressBook/get", json!({ "ids": [id] })).await;
        assert_eq!(one["list"][0]["description"], description, "{one}");
    }
}

#[tokio::test]
async fn cards_are_created_changed_moved_and_destroyed() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let home = default_id(&jmap, &jean, "jean").await;
    let set = async |arguments: Value| on_jean(&jmap, &jean, "ContactCard/set", arguments).await;
    let second = on_jean(
        &jmap,
        &jean,
        "AddressBook/set",
        json!({ "create": { "b": { "name": "B" } } }),
    )
    .await;
    let second = second["created"]["b"]["id"].as_str().unwrap();
    let full = json!({ "full": "Zoé Martin" });
    for (object, error, property) in [
        (
            json!({ "name": full }),
            "invalidProperties",
            "addressBookIds",
        ),
        (
            json!({ "name": full, "addressBookIds": {} }),
            "invalidProperties",
            "addressBookIds",
        ),
        (
            json!({ "name": full, "addressBookIds": { (&home): true, (second): true } }),
            "invalidProperties",
            "addressBookIds",
        ),
        (
            json!({ "name": full, "addressBookIds": { (&home): false } }),
            "invalidProperties",
            "addressBookIds",
        ),
        (
            json!({ "name": full, "addressBookIds": { "absent": true } }),
            "invalidProperties",
            "addressBookIds",
        ),
        (
            json!({ "name": full, "addressBookIds": { (&home): true }, "id": "x" }),
            "invalidProperties",
            "id",
        ),
        (
            json!({ "name": 3, "addressBookIds": { (&home): true } }),
            "invalidProperties",
            "name",
        ),
        (
            json!({ "name": full, "addressBookIds": { (&home): true }, "vCardProps": [] }),
            "invalidProperties",
            "vCardProps",
        ),
        (
            json!({ "name": full, "addressBookIds": { (&home): true }, "media": { "p": { "@type": "Media", "kind": "photo", "blobId": "absent" } } }),
            "invalidProperties",
            "media",
        ),
    ] {
        let answer = set(json!({ "create": { "c": object } })).await;
        let refused = &answer["notCreated"]["c"];
        assert_eq!(kind(refused), error, "{object} {answer}");
        assert_eq!(refused["properties"][0], property, "{object}");
        assert_eq!(answer["oldState"], answer["newState"]);
    }
    let zoe = json!({
        "addressBookIds": { (&home): true }, "uid": "zoe", "name": full,
        "emails": { "e": { "address": "zoe@exemple.test" } },
        "exemple.test:couleur": "bleu"
    });
    let made = set(json!({ "create": { "c": zoe } })).await;
    let id = made["created"]["c"]["id"].clone();
    let key = id.as_str().unwrap();
    assert!(made["created"]["c"].get("uid").is_none(), "{made}");
    let read = one(&jmap, &jean, &id).await;
    assert_eq!(read["exemple.test:couleur"], "bleu", "{read}");
    assert_eq!(read["emails"]["e"]["address"], "zoe@exemple.test");
    let twice = set(json!({ "create": { "c": zoe } })).await;
    assert_eq!(kind(&twice["notCreated"]["c"]), "alreadyExists");
    assert_eq!(twice["notCreated"]["c"]["existingId"], id);

    let changed = set(json!({ "ifInState": made["newState"], "update": { (key): {
        "emails/e/address": "z@exemple.test", "notes": { "n": { "note": "Portail" } }
    } } }))
    .await;
    let told = &changed["updated"][key];
    // Modifiée dans la seconde de sa création, elle garde la même date
    let date = told.get("updated").unwrap_or(&read["updated"]);
    assert_eq!(changed["oldState"], made["newState"]);
    let now = one(&jmap, &jean, &id).await;
    assert_eq!(now["emails"]["e"]["address"], "z@exemple.test");
    assert_eq!(now["exemple.test:couleur"], "bleu");
    assert_eq!(&now["updated"], date);
    let changes = on_jean(
        &jmap,
        &jean,
        "ContactCard/changes",
        json!({ "sinceState": changed["oldState"] }),
    )
    .await;
    assert_eq!(changes["updated"], json!([id]));
    assert_eq!(changes["newState"], changed["newState"]);

    for (patch, property) in [
        (json!({ "uid": "autre" }), "uid"),
        (json!({ "id": "autre" }), "id"),
        (json!({ "vCardProps": [] }), "vCardProps"),
        (json!({ "emails/e/vCardParams": {} }), "emails"),
        (
            json!({ "addressBookIds": { "absent": true } }),
            "addressBookIds",
        ),
        (json!({ "addressBookIds": null }), "addressBookIds"),
        (
            json!({ (format!("addressBookIds/{second}")): true }),
            "addressBookIds",
        ),
    ] {
        let answer = set(json!({ "update": { (key): patch } })).await;
        let refused = &answer["notUpdated"][key];
        assert_eq!(kind(refused), "invalidProperties", "{patch} {answer}");
        assert!(
            refused["properties"][0]
                .as_str()
                .unwrap()
                .starts_with(property),
            "{refused}"
        );
    }
    let broken = set(json!({ "update": { (key): { "absent/x": 1 } } })).await;
    assert_eq!(kind(&broken["notUpdated"][key]), "invalidPatch");
    let nothing =
        set(json!({ "update": { (key): { "uid": "zoe", "name/full": "Zoé Martin" } } })).await;
    assert_eq!(nothing["updated"], json!({ (key): null }));
    assert_eq!(nothing["oldState"], nothing["newState"]);

    // Déplacée seule : même fiche, même date
    let patch = json!({ (format!("addressBookIds/{home}")): null, (format!("addressBookIds/{second}")): true });
    let moved = set(json!({ "update": { (key): patch } })).await;
    assert_eq!(moved["updated"], json!({ (key): null }), "{moved}");
    let after = one(&jmap, &jean, &id).await;
    assert_eq!(after["addressBookIds"], json!({ (second): true }));
    assert_eq!(after["updated"], now["updated"]);
    let changes = on_jean(
        &jmap,
        &jean,
        "ContactCard/changes",
        json!({ "sinceState": moved["oldState"] }),
    )
    .await;
    assert_eq!(
        (
            &changes["created"],
            &changes["updated"],
            &changes["destroyed"]
        ),
        (&json!([]), &json!([id]), &json!([])),
        "{changes}"
    );
    // Déplacée et changée ensemble
    let both = set(
        json!({ "update": { (key): { "addressBookIds": { (&home): true }, "name/full": "Zoé" } } }),
    )
    .await;
    assert!(both["notUpdated"].is_null(), "{both}");
    assert_eq!(one(&jmap, &jean, &id).await["name"]["full"], "Zoé");

    let stale = set(json!({ "ifInState": made["newState"], "destroy": [id] })).await;
    assert_eq!(kind(&stale), "stateMismatch");
    let gone = set(json!({ "ifInState": both["newState"], "destroy": [id, "absent"], "update": { (key): {} } })).await;
    assert_eq!(gone["destroyed"], json!([id]));
    assert_eq!(kind(&gone["notDestroyed"]["absent"]), "notFound");
    assert_eq!(kind(&gone["notUpdated"][key]), "willDestroy");
    assert_eq!(
        all(&jmap, &jean, "jean", "ContactCard").await["state"],
        gone["newState"]
    );

    bench
        .run("fn::contacts_settings_set({ tenant: 'auth_organization:alpha', max_cards: 100 });")
        .await;
    // Dix à la fois : une méthode ne commence plus d'écriture après son délai
    for (count, room) in [(10, 10); 9].into_iter().chain([(11, 10)]) {
        let card = json!({ "addressBookIds": { (&home): true }, "name": full });
        let many = (0..count).map(|n| (format!("c{n}"), card.clone()));
        let many: serde_json::Map<String, Value> = many.collect();
        let many = set(json!({ "create": many })).await;
        assert_eq!(many["created"].as_object().unwrap().len(), room);
        let refused = many["notCreated"].as_object().into_iter().flatten();
        let refused: Vec<&str> = refused.map(|(_, one)| kind(one)).collect();
        assert_eq!(refused, vec!["overQuota"; count - room]);
    }
}

/// Seules les lignes en cause changent, dans la version de la fiche ; le reste est gardé à l'octet près,
/// ce que JMAP ne montre pas compris.
#[tokio::test]
async fn an_update_keeps_what_the_client_did_not_see() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let old = "BEGIN:VCARD\r\nVERSION:2.1\r\nUID:vieux\r\nN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Mar=C3=A9chal;Zo=C3=A9\r\nFN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Zo=C3=A9 Mar=C3=A9chal\r\nTEL;HOME;VOICE:0102\r\nX-INTERNE;X-P=1:secret\r\nEND:VCARD\r\n";
    let recent = "BEGIN:VCARD\r\nVERSION:3.0\r\nPRODID:-//Essai//FR\r\nUID:recent\r\nFN:Paul\r\nN:Petit;Paul;;;\r\nitem1.TEL;type=HOME;type=pref:0102\r\nitem1.X-ABLabel:Maison de \r\n campagne\r\nX-INTERNE;X-P=1:secret\r\nEND:VCARD\r\n";
    for (uid, text) in [("vieux", old), ("recent", recent)] {
        assert_eq!(
            jean.put(&format!("contacts/{uid}.vcf"), text).await.status,
            201
        );
        // Une 2.1 est rendue convertie : seul le texte rangé dit ce qui a changé
        let found = on_jean(
            &jmap,
            &jean,
            "ContactCard/query",
            json!({ "filter": { "uid": uid } }),
        )
        .await;
        let id = found["ids"][0].clone();
        let key = id.as_str().unwrap();
        let before = text_of(&jean, uid).await;
        let patch =
            json!({ "notes": { "n": { "note": "Portail" } }, "updated": "2026-01-02T03:04:05Z" });
        let changed = on_jean(
            &jmap,
            &jean,
            "ContactCard/set",
            json!({ "update": { (key): patch } }),
        )
        .await;
        assert!(changed["updated"].get(key).is_some(), "{changed}");
        let after = text_of(&jean, uid).await;
        let kept: Vec<&str> = after
            .lines()
            .filter(|line| !["NOTE", "REV"].iter().any(|name| line.starts_with(name)))
            .collect();
        assert_eq!(kept, before.lines().collect::<Vec<_>>(), "{after}");
        assert!(
            after.contains("Portail") && after.contains("secret"),
            "{after}"
        );
        // Rien à changer : rien n'est écrit
        let same = json!({ "update": { (key): { "notes/n/note": "Portail" } } });
        let same = on_jean(&jmap, &jean, "ContactCard/set", same).await;
        assert_eq!(same["oldState"], same["newState"], "{same}");
    }
}

#[tokio::test]
async fn photos_go_from_one_card_to_another() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let home = default_id(&jmap, &jean, "jean").await;
    let card = |media: Value| json!({ "addressBookIds": { (&home): true }, "name": { "full": "Zoé" }, "media": { "p": media } });
    let set = async |arguments: Value| on_jean(&jmap, &jean, "ContactCard/set", arguments).await;
    let data = card(json!({ "kind": "photo", "uri": format!("data:image/png;base64,{PNG}") }));
    let made = set(json!({ "create": { "a": data } })).await;
    let blob = made["created"]["a"]["media"]["p"]["blobId"].clone();
    assert!(blob.is_string(), "{made}");
    let taken = card(json!({ "kind": "photo", "blobId": blob, "mediaType": "image/png" }));
    let copied = set(json!({ "create": { "b": taken } })).await;
    let id = &copied["created"]["b"]["id"];
    let media = &one(&jmap, &jean, id).await["media"]["p"];
    assert_ne!(media["blobId"], blob, "{copied}");
    let found = jmap
        .download(&jean, "jean", media["blobId"].as_str().unwrap())
        .await;
    assert_eq!(found.as_deref(), Some(&b"\x89PNG\r\n\x1a\n"[..]));
    // Gardée telle quelle par une autre modification
    let key = id.as_str().unwrap();
    set(json!({ "update": { (key): { "name/full": "Paul", "media/p/label": "Portrait" } } })).await;
    let after = one(&jmap, &jean, id).await;
    assert_eq!(after["media"]["p"]["blobId"], media["blobId"], "{after}");
    assert_eq!(after["name"]["full"], "Paul");

    // Image d'un compte que la personne ne voit pas
    let marie = bench.person("marie").await;
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let own = default_id(&jmap, &marie, "marie").await;
    let stolen = json!({ "addressBookIds": { (own): true }, "media": { "p": { "kind": "photo", "blobId": blob } } });
    let answer = jmap
        .call(
            &marie,
            "ContactCard/set",
            json!({ "accountId": "marie", "create": { "c": stolen } }),
        )
        .await;
    assert_eq!(
        answer["notCreated"]["c"]["properties"],
        json!(["media"]),
        "{answer}"
    );
}

#[tokio::test]
async fn writes_follow_the_rights() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let (jean, marie) = (jean(&bench).await, bench.person("marie").await);
    jean.put("contacts/zoe.vcf", &card("zoe", "Zoé")).await;
    let home = default_id(&jmap, &jean, "jean").await;
    let id = all(&jmap, &jean, "jean", "ContactCard").await["list"][0]["id"].clone();
    let key = id.as_str().unwrap();
    let new = json!({ "addressBookIds": { (&home): true }, "name": { "full": "Paul" } });
    let write = json!({ "create": { "c": new }, "update": { (key): { "name/full": "X" } } });
    let rename = json!({ "update": { (&home): { "name": "De Jean", "sortOrder": 4 } } });

    // Compte invisible, puis fiche et carnet d'un autre dans son propre compte
    for (method, arguments) in [("ContactCard/set", &write), ("AddressBook/set", &rename)] {
        let answer = on_jean(&jmap, &marie, method, arguments.clone()).await;
        assert_eq!(answer, json!({ "type": "accountNotFound" }), "{method}");
        let mut own = arguments.clone();
        own["accountId"] = json!("marie");
        own["destroy"] = json!(["autre"]);
        let answer = jmap.call(&marie, method, own).await;
        let refused = answer["notUpdated"]
            .as_object()
            .unwrap()
            .values()
            .next()
            .unwrap();
        assert_eq!(kind(refused), "notFound", "{answer}");
        assert!(answer["created"].is_null(), "{answer}");
    }

    grant(&jean, "contacts").await;
    assert_eq!(
        kind(&on_jean(&jmap, &marie, "ContactCard/set", write.clone()).await),
        "accountReadOnly"
    );
    // Son nom à elle, son rang et son abonnement restent les siens
    let renamed = on_jean(&jmap, &marie, "AddressBook/set", rename).await;
    assert_eq!(renamed["updated"], json!({ (&home): null }), "{renamed}");
    assert_ne!(
        all(&jmap, &jean, "jean", "AddressBook").await["list"][0]["name"],
        "De Jean"
    );
    for (arguments, place, error) in [
        (
            json!({ "create": { "b": { "name": "x" } } }),
            "notCreated",
            "forbidden",
        ),
        (
            json!({ "destroy": [home], "onDestroyRemoveContents": true }),
            "notDestroyed",
            "forbidden",
        ),
    ] {
        let answer = on_jean(&jmap, &marie, "AddressBook/set", arguments).await;
        let refused = answer[place].as_object().unwrap().values().next().unwrap();
        assert_eq!(kind(refused), error, "{answer}");
    }
    revoke(&jean, "contacts").await;

    // En écriture, sans jamais avoir ouvert le carnet, puis ôté de chez elle
    grant_level(&jean, "contacts", AccessLevel::Write).await;
    for subscribed in [true, false] {
        let hide = json!({ "update": { (&home): { "isSubscribed": subscribed } } });
        let hidden = on_jean(&jmap, &marie, "AddressBook/set", hide).await;
        assert!(hidden["notUpdated"].is_null(), "{hidden}");
        let written = on_jean(&jmap, &marie, "ContactCard/set", write.clone()).await;
        assert!(written["created"]["c"]["id"].is_string(), "{written}");
        assert!(written["notUpdated"].is_null(), "{written}");
        let same = json!({ "update": { (key): { "name/full": "Zoé" } } });
        on_jean(&jmap, &marie, "ContactCard/set", same).await;
    }
    let read = all(&jmap, &marie, "jean", "AddressBook").await;
    assert_eq!(read["list"][0]["isSubscribed"], false, "{read}");
    assert_eq!(
        all(&jmap, &jean, "jean", "ContactCard").await["list"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    // Partage retiré entre l'ouverture de la requête et l'appel
    let session = jmap.open(&marie).await;
    assert!(session
        .session()
        .accounts
        .keys()
        .any(|id| id.as_str() == "jean"));
    revoke(&jean, "contacts").await;
    let answer = on_jean(&jmap, &marie, "ContactCard/set", write).await;
    assert_eq!(kind(&answer), "accountNotFound");
}

#[tokio::test]
async fn cards_are_copied_between_accounts() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let (jean, marie) = (jean(&bench).await, bench.person("marie").await);
    marie.send("PROPFIND", "", &[("depth", "1")], "").await;
    let text = card("zoe", "Zoé").replace("END:", "X-INTERNE:secret\r\nEND:");
    jean.put("contacts/zoe.vcf", &text).await;
    jean.put("contacts/paul.vcf", &card("paul", "Paul")).await;
    let own = default_id(&jmap, &marie, "marie").await;
    let cards = all(&jmap, &jean, "jean", "ContactCard").await;
    let id = |uid: &str| {
        let mut list = cards["list"].as_array().unwrap().iter();
        list.find(|card| card["uid"] == uid).unwrap()["id"].clone()
    };
    let copy = |uid: &str| json!({ "id": id(uid), "addressBookIds": { (&own): true }, "name": { "full": "Copie" } });
    let copied = async |mut arguments: Value| {
        arguments["fromAccountId"] = json!("jean");
        arguments["accountId"] = json!("marie");
        jmap.calls(&marie, json!([["ContactCard/copy", arguments, "0"]]))
            .await
    };
    let hidden = copied(json!({ "create": { "c": copy("zoe") } })).await;
    assert_eq!(kind(&hidden[0].1), "fromAccountNotFound");
    grant(&jean, "contacts").await;
    let stale = copied(json!({ "create": { "c": copy("zoe") }, "ifFromInState": "x" })).await;
    assert_eq!(kind(&stale[0].1), "stateMismatch");
    let state = &cards["state"];
    let done = copied(json!({ "create": { "c": copy("zoe"), "d": { "id": "absent", "addressBookIds": { (&own): true } } }, "ifFromInState": state })).await;
    let made = &done[0].1;
    assert_eq!(kind(&made["notCreated"]["d"]), "notFound", "{made}");
    assert_ne!(made["created"]["c"]["id"], id("zoe"));
    assert_eq!(
        all(&jmap, &marie, "marie", "ContactCard").await["state"],
        made["newState"]
    );
    let stored = text_of(&marie, "zoe").await;
    assert!(
        stored.contains("secret") && stored.contains("FN:Copie"),
        "{stored}"
    );
    let twice = copied(json!({ "create": { "c": copy("zoe") } })).await;
    assert_eq!(kind(&twice[0].1["notCreated"]["c"]), "alreadyExists");

    // Originaux à détruire : seulement avec le droit
    let moving = json!({ "create": { "c": copy("paul") }, "onSuccessDestroyOriginal": true });
    let refused = copied(moving.clone()).await;
    assert_eq!(refused[1].0, "ContactCard/set");
    assert_eq!(
        kind(&refused[1].1["notDestroyed"][id("paul").as_str().unwrap()]),
        "forbidden",
        "{refused:?}"
    );
    revoke(&jean, "contacts").await;
    grant_level(&jean, "contacts", AccessLevel::Write).await;
    let paul = refused[0].1["created"]["c"]["id"].clone();
    jmap.call(
        &marie,
        "ContactCard/set",
        json!({ "accountId": "marie", "destroy": [paul] }),
    )
    .await;
    let moved = copied(moving).await;
    assert_eq!(moved[1].1["destroyed"], json!([id("paul")]), "{moved:?}");
    assert_eq!(moved[1].1["accountId"], "jean");
}

/// Panne au milieu d'une écriture : jamais dite réussie, ni refaite.
#[tokio::test]
async fn an_unknown_outcome_is_never_a_success() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let home = default_id(&jmap, &jean, "jean").await;
    bench
        .run("DEFINE TABLE essai; DEFINE EVENT essai ON contacts_card WHEN $event = 'CREATE' AND $after.display_name = 'Panne' THEN { THROW 'panne' };")
        .await;
    let card =
        |name: &str| json!({ "addressBookIds": { (&home): true }, "name": { "full": name } });
    let create = json!({ "create": { "a": card("Panne"), "b": card("Zoé") } });
    let answer = on_jean(&jmap, &jean, "ContactCard/set", create).await;
    assert_eq!(answer, json!({ "type": "serverPartialFail" }));
}

/// Un carnet par défaut qui n'a pas pu être changé n'est jamais un succès (RFC 9610 §2.3 : seul un
/// carnet inconnu ou d'un autre est ignoré).
#[tokio::test]
async fn a_default_left_unchanged_is_told() {
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let jean = jean(&bench).await;
    let made = json!({ "create": { "b": { "name": "Chantier" } } });
    let made = on_jean(&jmap, &jean, "AddressBook/set", made).await;
    let book = &made["created"]["b"]["id"];
    for event in [
        "contacts_view WHEN $event = 'UPDATE' AND $before.default_at != $after.default_at THEN { THROW 'This transaction can be retried' }",
        "contacts_view WHEN $event = 'UPDATE' AND $before.default_at != $after.default_at THEN { THROW 'panne' }",
    ] {
        bench
            .run(&format!("DEFINE EVENT OVERWRITE essai ON {event};"))
            .await;
        let unknown = json!({ "onSuccessSetIsDefault": "inconnu" });
        let ignored = on_jean(&jmap, &jean, "AddressBook/set", unknown).await;
        assert_eq!(ignored["oldState"], ignored["newState"], "{ignored}");
        let is_conflict = event.contains("retried");
        let alone = json!({ "onSuccessSetIsDefault": book });
        let alone = on_jean(&jmap, &jean, "AddressBook/set", alone).await;
        let expected = if is_conflict { "serverUnavailable" } else { "serverPartialFail" };
        assert_eq!(kind(&alone), expected, "{alone}");
        let after = json!({ "create": { "c": { "name": "Autre" } }, "onSuccessSetIsDefault": "#c" });
        let after = on_jean(&jmap, &jean, "AddressBook/set", after).await;
        assert_eq!(kind(&after), "serverPartialFail", "{after}");
    }
    // Le temps de commencer un objet est passé après la création
    bench
        .run("DEFINE EVENT OVERWRITE essai ON contacts_view WHEN $event = 'CREATE' THEN { sleep(21s) };")
        .await;
    let slow = json!({ "create": { "d": { "name": "Lent" } }, "onSuccessSetIsDefault": "#d" });
    let late = on_jean(&jmap, &jean, "AddressBook/set", slow).await;
    assert_eq!(kind(&late), "serverPartialFail", "{late}");
}

/// Une fiche écrite au même instant par CardDAV et par JMAP : aucune écriture annoncée n'est perdue.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_writes_lose_nothing() {
    let bench = bench().await;
    let jmap = Arc::new(Jmap::new(&bench));
    let jean = Arc::new(jean(&bench).await);
    jean.put("contacts/zoe.vcf", &card("zoe", "Zoé")).await;
    let id = all(&jmap, &jean, "jean", "ContactCard").await["list"][0]["id"].clone();
    let (mut kept, mut by_dav) = (0, 0);
    for turn in 0..60 {
        if turn >= 12 && by_dav > 0 {
            break;
        }
        let mut racing = JoinSet::new();
        for n in 0..3 {
            let (jmap, jean, id) = (jmap.clone(), jean.clone(), id.clone());
            racing.spawn(async move {
                let name = format!("j{turn}x{n}");
                let key = id.as_str().unwrap();
                let patch = json!({ (format!("notes/{name}")): { "note": name } });
                let patch = match turn {
                    0 if n == 0 => json!({ "notes": { (&name): { "note": name } } }),
                    _ => patch,
                };
                let update = json!({ "accountId": "jean", "update": { (key): patch } });
                let calls = json!([["ContactCard/set", update, "0"]]);
                let answers = jmap.calls_among_others(&jean, calls).await;
                let answer = &answers[0].1;
                let refused = &answer["notUpdated"][key];
                assert!(
                    refused.is_null() || ["rateLimit", "invalidPatch"].contains(&kind(refused)),
                    "{answer}"
                );
                refused.is_null().then_some((false, name))
            });
        }
        for n in 0..2 {
            let jean = jean.clone();
            racing.spawn(async move {
                let name = format!("d{turn}x{n}");
                let read = jean.send("GET", "contacts/zoe.vcf", &[], "").await;
                let text = read
                    .body
                    .replace("END:VCARD", &format!("X-DAV:{name}\r\nEND:VCARD"));
                let etag = read.header("etag").to_string();
                let headers = [
                    ("content-type", "text/vcard; charset=utf-8"),
                    ("if-match", etag.as_str()),
                ];
                let wrote = jean.try_send("PUT", "contacts/zoe.vcf", &headers, &text);
                let wrote = wrote.await.ok()?;
                assert!(
                    [204, 412, 503].contains(&wrote.status),
                    "{} {}",
                    wrote.status,
                    wrote.body
                );
                (wrote.status == 204).then_some((true, name))
            });
        }
        let won: Vec<(bool, String)> = racing.join_all().await.into_iter().flatten().collect();
        let text = jean.send("GET", "contacts/zoe.vcf", &[], "").await.body;
        for (dav, name) in won {
            assert!(text.contains(&name), "{name} perdue : {text}");
            by_dav += usize::from(dav);
            kept += 1;
        }
    }
    println!("{kept} écritures gardées, dont {by_dav} par CardDAV");
    assert!(kept >= 12 && by_dav > 0 && by_dav < kept, "{kept} {by_dav}");
}
