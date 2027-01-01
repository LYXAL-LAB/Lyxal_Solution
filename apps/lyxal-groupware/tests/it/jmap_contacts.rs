// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts en JMAP dans l'hôte (sous-lot 20g-2), en HTTPS réel : réglage éteint par défaut, courrier
//! et contacts dans une même session, personne sans courrier, carnet partagé puis retiré, autre
//! organisation, photo.

use lyxal_auth::AppProtocol;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};
use surrealdb::types::RecordId;

use crate::dav::{basic, DAV};
use crate::jmap::{key, short, Client, Host, CORE, JSON, MAIL};
use crate::submission::{issue_password, run, value};
use crate::support::eventually;

const CONTACTS: &str = "urn:ietf:params:jmap:contacts";
/// Une image qui n'en a que la signature.
const GIF: &str = "GIF89aab";

fn card(uid: &str, name: &str) -> String {
    format!(
        "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:{uid}\r\nFN:{name}\r\nEMAIL:{uid}@ailleurs.test\r\n\
         PHOTO:data:image/gif;base64,R0lGODlhYWI=\r\nEND:VCARD\r\n"
    )
}

/// Personne sans courrier, dans une organisation qui existe ; clé de son identité.
async fn person(host: &Host, name: &str, organization: &str) -> String {
    run(
        &host.client,
        &format!(
            "fn::auth_identity_create({{ traits: {{ email: '{name}@exemple.fr' }}, organization: 'auth_organization:{organization}' }});
             LET $id = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = '{name}@exemple.fr' LIMIT 1);
             CREATE auth_session:{name} CONTENT {{ identity: $id, organization: auth_organization:{organization}, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d }};"
        ),
    )
    .await;
    identity(host, name).await
}

async fn identity(host: &Host, name: &str) -> String {
    let query = format!("SELECT VALUE identity FROM ONLY auth_session:{name}");
    let identity: RecordId = value(&host.client, &query).await;
    key(&identity.to_sql())
}

/// Logiciel de la personne, avec ces droits, pour JMAP et CardDAV.
async fn client<'h>(host: &'h Host, who: (&str, &str), permissions: &[&str]) -> Client<'h> {
    let protocols = [AppProtocol::Jmap, AppProtocol::Dav];
    let password = issue_password(
        &host.client,
        &host.config,
        who,
        "Contacts",
        permissions,
        &protocols,
    );
    Client {
        host,
        headers: basic(&format!("{}@exemple.fr", who.0), &password.await),
    }
}

fn request(using: &[&str], calls: Value) -> String {
    json!({ "using": using, "methodCalls": calls }).to_string()
}

async fn calls(client: &Client<'_>, calls: Value) -> Vec<Value> {
    let body = request(&[CORE, MAIL, CONTACTS], calls);
    let reply = client.send("POST", "/jmap/api", JSON, &body).await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    let mut reply: Value = serde_json::from_str(&reply.body).unwrap();
    let answers = reply["methodResponses"].as_array_mut().unwrap().drain(..);
    answers.map(|mut answer| answer[1].take()).collect()
}

async fn call(client: &Client<'_>, method: &str, arguments: Value) -> Value {
    calls(client, json!([[method, arguments, "0"]]))
        .await
        .remove(0)
}

/// Ouvre le premier carnet par CardDAV et y pose `cards` ; adresse du dossier des carnets.
async fn fill(client: &Client<'_>, identity: &str, organization: &str, cards: &[(&str, &str)]) {
    let home = format!("/dav/{organization}/contacts/{identity}/");
    let listed = client.send("PROPFIND", &home, "Depth: 1\r\n", "").await;
    assert_eq!(listed.status, 207, "{}", listed.body);
    for (uid, name) in cards {
        let address = format!("{home}contacts/{uid}.vcf");
        let kind = "Content-Type: text/vcard\r\n";
        let made = client.send("PUT", &address, kind, &card(uid, name)).await;
        assert_eq!(made.status, 201, "{}", made.body);
    }
}

#[tokio::test]
async fn contacts_are_off_until_the_section_opens_them() {
    let host = Host::start("jmap_contacts_off", "").await;
    let jean = client(
        &host,
        ("jean", "alpha"),
        &["mail.mailbox.access", "contacts.access"],
    )
    .await;
    let session = jean.session().await;
    assert!(!session.to_string().contains(CONTACTS), "{session}");
    let body = request(&[CORE, CONTACTS], json!([["ContactCard/get", {}, "0"]]));
    let reply = jean.send("POST", "/jmap/api", JSON, &body).await;
    assert_eq!(reply.status, 400);
    assert!(reply.body.contains("unknownCapability"), "{}", reply.body);
    // Le droit des contacts seul n'ouvre rien
    person(&host, "lea", "alpha").await;
    let lea = client(&host, ("lea", "alpha"), &["contacts.access"]).await;
    let refused = lea.send("GET", "/.well-known/jmap", "", "").await;
    assert_eq!(refused.status, 401);
    host.stop().await;
}

#[tokio::test]
async fn mail_and_contacts_share_a_session() {
    let extra = format!("contacts = true\n{DAV}");
    let host = Host::start("jmap_contacts", &extra).await;
    let account = key(&host.account);
    let both = ["mail.mailbox.access", "contacts.access"];
    let jean = client(&host, ("jean", "alpha"), &both).await;
    let owner = identity(&host, "jean").await;
    fill(
        &jean,
        &owner,
        "alpha",
        &[("zoe", "Zoé Martin"), ("paul", "Paul Petit")],
    )
    .await;
    let store = host.store().await;
    let inbox = host.mailbox("inbox").await;
    host.deliver(&store, &inbox, short(1, 0)).await;

    // Un seul compte personnel, sous l'identifiant du courrier
    let session = jean.session().await;
    let accounts = session["accounts"].as_object().unwrap();
    assert_eq!(accounts.keys().collect::<Vec<_>>(), [&account]);
    let capabilities = accounts[&account]["accountCapabilities"]
        .as_object()
        .unwrap();
    assert!(capabilities.contains_key(MAIL));
    let expected = json!({ "maxAddressBooksPerCard": 1, "mayCreateAddressBook": false });
    assert_eq!(capabilities[CONTACTS], expected);
    for capability in [MAIL, CONTACTS] {
        assert_eq!(session["primaryAccounts"][capability], json!(account));
    }

    // Références entre méthodes, et deux services dans une même requête
    let cards =
        |rank: &str| json!({ "resultOf": rank, "name": "ContactCard/query", "path": "/ids" });
    let answers = calls(
        &jean,
        json!([
            ["ContactCard/query", { "accountId": account, "filter": { "text": "zoe" } }, "a"],
            ["ContactCard/get", { "accountId": account, "#ids": cards("a") }, "b"],
            ["Email/query", { "accountId": account }, "c"],
            ["AddressBook/get", { "accountId": account, "ids": null }, "d"],
        ]),
    )
    .await;
    let zoe = &answers[1]["list"][0];
    assert_eq!(
        (&answers[1]["accountId"], &zoe["uid"]),
        (&json!(account), &json!("zoe"))
    );
    assert_eq!(answers[2]["ids"].as_array().unwrap().len(), 1);
    assert_eq!(answers[3]["list"].as_array().unwrap().len(), 1);

    // Un changement fait par CardDAV
    let state = answers[1]["state"].clone();
    fill(&jean, &owner, "alpha", &[("neuf", "Neuf")]).await;
    let since = json!({ "accountId": account, "sinceState": state });
    let changes = call(&jean, "ContactCard/changes", since.clone()).await;
    assert_eq!(changes["created"].as_array().unwrap().len(), 1, "{changes}");
    assert_eq!(
        (&changes["updated"], &changes["destroyed"]),
        (&json!([]), &json!([]))
    );

    // Photo, en pièce jointe
    let media = zoe["media"].as_object().unwrap().values().next().unwrap();
    let blob = media["blobId"].as_str().unwrap().to_string();
    let path = |account: &str| format!("/jmap/download/{account}/{blob}/a.gif?type=image/gif");
    let photo = jean.send("GET", &path(&account), "", "").await;
    assert_eq!(photo.status, 200);
    assert_eq!(photo.header("content-length"), Some("8"));
    assert_eq!(photo.body, GIF);
    let disposition = photo.header("content-disposition").unwrap();
    assert!(disposition.starts_with("attachment"), "{disposition}");

    // Sans le droit des contacts : ni capacité, ni méthode, ni photo ; le courrier reste
    let mail = client(&host, ("jean", "alpha"), &["mail.mailbox.access"]).await;
    let session = mail.session().await;
    let shown = &session["accounts"][&account]["accountCapabilities"];
    assert!(
        shown[MAIL].is_object() && shown[CONTACTS].is_null(),
        "{session}"
    );
    let refused = call(
        &mail,
        "ContactCard/get",
        json!({ "accountId": account, "ids": null }),
    )
    .await;
    assert!(
        refused["type"].is_string() && refused["list"].is_null(),
        "{refused}"
    );
    assert_eq!(mail.send("GET", &path(&account), "", "").await.status, 404);

    // Léa n'a pas de courrier ; Claire est d'une autre organisation
    run(
        &host.client,
        "CREATE auth_organization:beta CONTENT { slug: 'beta', name: 'Beta' };",
    )
    .await;
    let own = person(&host, "lea", "alpha").await;
    let lea = client(&host, ("lea", "alpha"), &["contacts.access"]).await;
    person(&host, "claire", "beta").await;
    let claire = client(&host, ("claire", "beta"), &["contacts.access"]).await;
    let seen = lea.session().await;
    assert_eq!(
        seen["accounts"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        [&own]
    );
    assert!(seen["accounts"][&own]["accountCapabilities"][MAIL].is_null());
    assert_eq!(seen["primaryAccounts"], json!({ CONTACTS: own }));
    let empty = call(
        &lea,
        "AddressBook/get",
        json!({ "accountId": own, "ids": null }),
    )
    .await;
    assert_eq!(empty["list"], json!([]));
    let followed = lea
        .send(
            "GET",
            "/jmap/eventsource/?types=*&closeafter=no&ping=0",
            "",
            "",
        )
        .await;
    assert_eq!(followed.status, 404);

    // Invisible ou inconnu : la même réponse, octet pour octet
    let methods = json!([
        ["AddressBook/get", { "accountId": "COMPTE", "ids": null }, "0"],
        ["AddressBook/changes", { "accountId": "COMPTE", "sinceState": "1" }, "1"],
        ["ContactCard/get", { "accountId": "COMPTE", "ids": [zoe["id"]] }, "2"],
        ["ContactCard/changes", { "accountId": "COMPTE", "sinceState": state }, "3"],
        ["ContactCard/query", { "accountId": "COMPTE" }, "4"],
        ["ContactCard/queryChanges", { "accountId": "COMPTE", "sinceQueryState": state }, "5"],
    ]);
    let closed = async |client: &Client<'_>| {
        let ask = async |account: &str| {
            let calls = methods.to_string().replace("COMPTE", account);
            let body = request(&[CORE, CONTACTS], serde_json::from_str(&calls).unwrap());
            let reply = client.send("POST", "/jmap/api", JSON, &body).await;
            (reply.status, reply.body)
        };
        let unknown = ask("inconnu").await;
        assert_eq!(
            unknown.1.matches("accountNotFound").count(),
            6,
            "{}",
            unknown.1
        );
        for account in [&owner, &account] {
            assert_eq!(ask(account).await, unknown);
            let photo = client.send("GET", &path(account), "", "").await;
            let absent = client.send("GET", &path("inconnu"), "", "").await;
            assert_eq!((photo.status, photo.body), (404, absent.body));
        }
    };
    closed(&lea).await;
    closed(&claire).await;

    // Carnet partagé avec Léa : un second compte, celui de Jean dans les contacts
    run(
        &host.client,
        &format!(
            "RELATE auth_identity:⟨{own}⟩->contacts_access->(SELECT VALUE id FROM contacts_book WHERE owner = auth_identity:⟨{owner}⟩) CONTENT {{ tenant: auth_organization:alpha, level: 'read', name: 'Clients' }};"
        ),
    )
    .await;
    closed(&claire).await;
    let seen = lea.session().await;
    let shared = &seen["accounts"][&owner];
    assert_eq!(
        (&shared["isPersonal"], &shared["isReadOnly"]),
        (&json!(false), &json!(true))
    );
    assert_eq!(seen["primaryAccounts"], json!({ CONTACTS: own }));
    let all = json!({ "accountId": owner, "ids": null });
    let read = call(&lea, "ContactCard/get", all.clone()).await;
    assert_eq!(read["list"].as_array().unwrap().len(), 3, "{read}");
    assert_eq!(lea.send("GET", &path(&owner), "", "").await.status, 200);
    assert_eq!(lea.send("GET", &path(&own), "", "").await.status, 404);
    // … dont une fiche demandée par son propre compte reste inconnue
    let other = json!({ "accountId": own, "ids": [zoe["id"]] });
    let other = call(&lea, "ContactCard/get", other).await;
    assert_eq!(
        (&other["list"], &other["notFound"]),
        (&json!([]), &json!([zoe["id"]]))
    );

    // Partage retiré entre deux requêtes
    run(&host.client, "DELETE contacts_access WHERE level = 'read';").await;
    closed(&lea).await;

    assert!(host.metric("contacts.search.done") > 0);
    assert_eq!(host.metric("contacts.unreadable"), 0);
    eventually("mémoire rendue", || host.memory() == 0).await;
    host.stop().await;
}
