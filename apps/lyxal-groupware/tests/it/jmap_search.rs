// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche JMAP dans l'hôte (lot 12, sous-lot 12d), en HTTPS réel : filtres, tris, pages, fils,
//! dossiers en arbre, extraits, contenus pas encore indexés, et listes tenues par
//! `Email/queryChanges`. L'isolation entre personnes est essayée avec les autres méthodes
//! (`jmap::nothing_crosses_an_account`).

use lyxal_mail::models::{
    ExpungeParams, FlagsSetParams, MailboxCreateParams, MessageTarget, TransferParams,
};
use lyxal_mail::MailStore;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::jmap::{key, report, short, Client, Delivered, Host};
use crate::submission::run;
use crate::support::{capture_logs_at, eventually};

fn devis() -> String {
    "From: =?utf-8?Q?Zo=C3=A9_Martin?= <zoe@chantier.test>\r\nTo: Jean <jean@alpha.test>\r\nCc: paul@alpha.test\r\nSubject: Devis toiture\r\nDate: Wed, 01 Jan 2020 10:00:00 +0100\r\nMessage-ID: <c@chantier.test>\r\n\r\nBonjour,\r\n\r\nLe prix de la toiture nord est de 1200 euros <b>.\r\n".to_string()
}

fn meeting() -> String {
    format!(
        "From: bernard@ailleurs.test\r\nSubject: =?utf-8?Q?R=C3=A9union?=\r\nMessage-ID: <e@ailleurs.test>\r\nMIME-Version: 1.0\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Rendez-vous &agrave; la <i>mairie</i> &amp; au parc</p>\r\n{}",
        "<!-- rien -->\r\n".repeat(400)
    )
}

async fn flags(store: &MailStore, mail: &Delivered, names: &[&str]) {
    store
        .message_flags_set(FlagsSetParams {
            selection: MessageTarget::Messages {
                messages: vec![mail.record.clone()],
            },
            add: Some(names.iter().map(|name| (*name).to_string()).collect()),
            remove: None,
            replace: None,
            unchanged_since: None,
        })
        .await
        .unwrap();
}

/// Compte de jean : cinq messages, `a` le plus ancien.
struct Scene<'a> {
    jean: Client<'a>,
    account: String,
    /// Identifiants JMAP de `a` à `e`.
    ids: Vec<String>,
}

impl Scene<'_> {
    async fn call(&self, method: &str, mut arguments: Value) -> Value {
        arguments["accountId"] = json!(self.account);
        self.jean.call(method, arguments).await
    }

    /// Messages rendus, une lettre chacun.
    fn letters(&self, reply: &Value) -> String {
        let ids = reply["ids"].as_array().unwrap_or_else(|| panic!("{reply}"));
        ids.iter()
            .map(|id| {
                let rank = self.ids.iter().position(|known| known == id).unwrap();
                char::from(b'a' + u8::try_from(rank).unwrap())
            })
            .collect()
    }

    async fn found(&self, filter: Value) -> String {
        let reply = self.call("Email/query", json!({ "filter": filter })).await;
        self.letters(&reply)
    }
}

#[tokio::test]
async fn a_mailbox_is_searched_as_the_standard_says() {
    let host = Host::start("jmap_search", "").await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let store = host.store().await;
    let (inbox, trash) = (host.mailbox("inbox").await, host.mailbox("trash").await);
    let mails = [
        host.deliver(&store, &inbox, report(b"<p>")).await,
        host.deliver(&store, &inbox, short(2, 1)).await,
        host.deliver(&store, &inbox, devis()).await,
        host.deliver(&store, &trash, short(9, 8)).await,
        host.deliver(&store, &inbox, meeting()).await,
    ];
    flags(&store, &mails[0], &["$seen"]).await;
    flags(&store, &mails[1], &["Projet"]).await;
    flags(&store, &mails[2], &["$seen", "$flagged"]).await;
    let scene = Scene {
        jean: host.jean(),
        account: key(&host.account),
        ids: mails.iter().map(|mail| mail.email.clone()).collect(),
    };
    let (inbox_id, trash_id) = (key(&inbox), key(&trash));
    let session = scene.jean.session().await;
    let capability = &session["accounts"][&scene.account]["accountCapabilities"];
    let sorts = &capability["urn:ietf:params:jmap:mail"]["emailQuerySortOptions"];
    assert!(sorts.as_array().unwrap().contains(&json!("sentAt")));

    let in_index = [
        (json!({ "text": "releve" }), "dba"),
        (json!({ "text": "toiture nord" }), "c"),
        (json!({ "body": "TOITURES" }), "c"),
        (json!({ "body": "devis" }), ""),
        (json!({ "from": "mart" }), "c"),
        (json!({ "from": "zo" }), "c"),
        (json!({ "to": "jean" }), "ca"),
        (json!({ "cc": "paul" }), "c"),
        (json!({ "bcc": "paul" }), ""),
        (json!({ "subject": "reun" }), "e"),
        (json!({ "header": ["X-Essai"] }), "a"),
        (json!({ "header": ["X-Essai", "un"] }), "a"),
        (json!({ "header": ["X-Essai", "deux"] }), ""),
        (
            json!({ "header": ["From", "Zoé <zoe@chantier.test>"] }),
            "c",
        ),
        (json!({ "inMailbox": inbox_id, "text": "releve" }), "ba"),
        (
            json!({ "operator": "OR", "conditions": [{ "body": "toiture" }, { "hasKeyword": "projet" }] }),
            "cb",
        ),
        // Le texte ne décide de rien : tous les messages conviennent
        (
            json!({ "operator": "OR", "conditions": [{}, { "text": "toiture" }] }),
            "edcba",
        ),
        (
            json!({ "operator": "NOT", "conditions": [{ "text": "toiture" }] }),
            "edba",
        ),
        (
            json!({ "operator": "NOT", "conditions": [{ "text": "toiture" }, { "inMailbox": trash_id }] }),
            "eba",
        ),
    ];
    for (filter, expected) in [
        (json!({}), "edcba"),
        (json!({ "inMailbox": inbox_id }), "ecba"),
        (json!({ "inMailbox": trash_id }), "d"),
        (json!({ "inMailbox": "inconnu" }), ""),
        (json!({ "inMailboxOtherThan": [trash_id] }), "ecba"),
        (json!({ "inMailboxOtherThan": [trash_id, inbox_id] }), ""),
        (json!({ "hasAttachment": true }), "a"),
        (json!({ "hasAttachment": false }), "edcb"),
        (json!({ "hasKeyword": "$seen" }), "ca"),
        (json!({ "hasKeyword": "PROJET" }), "b"),
        (json!({ "notKeyword": "$seen" }), "edb"),
        (json!({ "allInThreadHaveKeyword": "$seen" }), "c"),
        (json!({ "someInThreadHaveKeyword": "$seen" }), "cba"),
        (json!({ "noneInThreadHaveKeyword": "$seen" }), "ed"),
        (
            json!({ "someInThreadHaveKeyword": "projet", "hasAttachment": true }),
            "a",
        ),
        (json!({ "minSize": 3000 }), "e"),
        (json!({ "maxSize": 3000 }), "dcba"),
        (json!({ "after": "2020-01-01T00:00:00Z" }), "edcba"),
        (json!({ "before": "2020-01-01T00:00:00Z" }), ""),
        (json!({ "header": ["From"] }), "edcba"),
        (json!({ "header": ["Message-ID", "<1@essai.test>"] }), "a"),
        (json!({ "operator": "OR", "conditions": [] }), ""),
    ]
    .iter()
    .chain(&in_index)
    {
        assert_eq!(scene.found(filter.clone()).await, *expected, "{filter}");
    }

    // Tris
    let ascending = |property: &str| json!([{ "property": property }]);
    for (sort, expected) in [
        (ascending("receivedAt"), "abcde"),
        (ascending("from"), "dbaec"),
        (ascending("subject"), "cdbae"),
        (
            json!([{ "property": "size", "isAscending": false }]),
            "eacdb",
        ),
        (
            json!([
                { "property": "hasKeyword", "keyword": "$seen", "isAscending": false },
                { "property": "receivedAt" }
            ]),
            "acbde",
        ),
    ] {
        let reply = scene
            .call(
                "Email/query",
                json!({ "sort": sort, "calculateTotal": true }),
            )
            .await;
        assert_eq!(scene.letters(&reply), expected, "{sort}");
        assert_eq!(reply["total"], 5);
    }
    let sent = json!({ "filter": { "hasKeyword": "$seen" }, "sort": ascending("sentAt") });
    assert_eq!(scene.letters(&scene.call("Email/query", sent).await), "ca");

    // Pages, fils et total
    let anchor = &scene.ids[2];
    for (arguments, expected, position, total) in [
        (json!({ "position": 1, "limit": 2 }), "dc", 1, Some(5)),
        (json!({ "position": -2 }), "ba", 3, Some(5)),
        (json!({ "position": 99 }), "", 99, Some(5)),
        (json!({ "limit": 0 }), "", 0, Some(5)),
        (
            json!({ "anchor": anchor, "anchorOffset": -1, "limit": 2 }),
            "dc",
            1,
            None,
        ),
        (json!({ "anchor": anchor, "position": 4 }), "cba", 2, None),
        (json!({ "collapseThreads": true }), "edcb", 0, Some(4)),
        (
            json!({ "collapseThreads": true, "sort": ascending("receivedAt") }),
            "acde",
            0,
            Some(4),
        ),
        (
            json!({ "collapseThreads": true, "filter": { "inMailbox": inbox_id } }),
            "ecb",
            0,
            Some(3),
        ),
        (
            json!({ "filter": { "text": "releve" }, "position": 1, "limit": 1 }),
            "b",
            1,
            Some(3),
        ),
    ] {
        let mut arguments = arguments;
        if total.is_some() {
            arguments["calculateTotal"] = json!(true);
        }
        let reply = scene.call("Email/query", arguments.clone()).await;
        assert_eq!(scene.letters(&reply), expected, "{arguments}");
        if !expected.is_empty() {
            assert_eq!(reply["position"], position, "{arguments}");
        }
        assert_eq!(reply["total"].as_u64(), total, "{arguments}");
    }

    // Refus
    for (method, arguments, error) in [
        (
            "Email/query",
            json!({ "anchor": "Einconnu" }),
            "anchorNotFound",
        ),
        (
            "Email/query",
            json!({ "sort": ascending("priorite") }),
            "unsupportedSort",
        ),
        (
            "Email/query",
            json!({ "filter": { "inconnu": 1 } }),
            "invalidArguments",
        ),
        (
            "Email/query",
            json!({ "filter": { "text": "x".repeat(2_000) } }),
            "unsupportedFilter",
        ),
        (
            "Email/query",
            json!({ "filter": { "minSize": "x" } }),
            "invalidArguments",
        ),
        (
            "Mailbox/query",
            json!({ "sort": ascending("role") }),
            "unsupportedSort",
        ),
        (
            "Mailbox/query",
            json!({ "filter": { "inconnu": 1 } }),
            "invalidArguments",
        ),
        (
            "Mailbox/queryChanges",
            json!({ "sinceQueryState": "1" }),
            "cannotCalculateChanges",
        ),
        (
            "Email/queryChanges",
            json!({ "sinceQueryState": "x" }),
            "cannotCalculateChanges",
        ),
        (
            "Email/queryChanges",
            json!({ "sinceQueryState": "1", "collapseThreads": true }),
            "cannotCalculateChanges",
        ),
        (
            "Email/queryChanges",
            json!({ "sinceQueryState": "1", "filter": { "someInThreadHaveKeyword": "$seen" } }),
            "cannotCalculateChanges",
        ),
        ("Email/queryChanges", json!({}), "invalidArguments"),
        (
            "SearchSnippet/get",
            json!({ "emailIds": [anchor], "filter": { "text": "x".repeat(2_000) } }),
            "unsupportedFilter",
        ),
    ] {
        let reply = scene.call(method, arguments.clone()).await;
        assert_eq!(reply["type"], error, "{method} {arguments} : {reply}");
    }

    // Extraits : seules les marques sont du HTML
    let snippets = |filter: Value| {
        let ids = json!([scene.ids[2], scene.ids[4], "inconnu", scene.ids[0]]);
        scene.call(
            "SearchSnippet/get",
            json!({ "filter": filter, "emailIds": ids }),
        )
    };
    let reply = snippets(json!({ "text": "toiture" })).await;
    assert_eq!(reply["notFound"], json!(["inconnu"]));
    assert_eq!(
        reply["list"],
        json!([
            {
                "emailId": scene.ids[2],
                "subject": "Devis <mark>toiture</mark>",
                "preview": "Bonjour, Le prix de la <mark>toiture</mark> nord est de 1200 euros &lt;b&gt;."
            },
            { "emailId": scene.ids[4], "subject": null, "preview": null },
            { "emailId": scene.ids[0], "subject": null, "preview": null }
        ])
    );
    let reply = snippets(json!({ "operator": "OR", "conditions": [
        { "body": "mairie" }, { "subject": "rel" }, { "body": "releve" }
    ] }))
    .await;
    let shown: Vec<_> = reply["list"].as_array().unwrap().iter().collect();
    assert_eq!(shown[0]["preview"], Value::Null);
    let html = "Rendez-vous à la <mark>mairie</mark> &amp; au parc";
    assert_eq!(shown[1]["preview"], html);
    assert_eq!(shown[2]["subject"], "<mark>Relevé</mark>");
    assert_eq!(shown[2]["preview"], "Le <mark>relevé</mark> est joint.");

    // Contenus indexés à une autre version, que l'index ne sait plus lire : lus, mêmes réponses
    run(&host.client, "UPDATE mail_search_doc SET version = 999;").await;
    for (filter, expected) in &in_index {
        assert_eq!(scene.found(filter.clone()).await, *expected, "{filter}");
    }

    eventually("mémoire rendue : recherches", || host.memory() == 0).await;
    let account = scene.account.clone();
    host.stop().await;
    let logs = logs.text();
    let ours: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("JMAP") || line.contains("lyxal_groupware"))
        .collect();
    for secret in [
        account.as_str(),
        "toiture",
        "zoe",
        "Zoé",
        "mairie",
        "releve",
    ] {
        assert!(!ours.iter().any(|line| line.contains(secret)), "{secret}");
    }
}

/// Un logiciel tient ses listes par les seules réponses d'`Email/queryChanges`.
#[tokio::test]
async fn lists_are_kept_by_their_changes() {
    let host = Host::start("jmap_query_changes", "").await;
    let store = host.store().await;
    let (inbox, trash) = (host.mailbox("inbox").await, host.mailbox("trash").await);
    let mut mails = Vec::new();
    for number in 1..=6 {
        let mailbox = if number == 3 { &trash } else { &inbox };
        mails.push(host.deliver(&store, mailbox, short(number, 0)).await);
    }
    let jean = host.jean();
    let account = key(&host.account);
    let lists: Vec<Value> = [None, Some(key(&inbox)), Some(key(&trash))]
        .into_iter()
        .flat_map(|mailbox| {
            [None, Some(true), Some(false)].map(|ascending| {
                let mut arguments = json!({ "accountId": account, "calculateTotal": true });
                if let Some(mailbox) = &mailbox {
                    arguments["filter"] = json!({ "inMailbox": mailbox });
                }
                if let Some(ascending) = ascending {
                    let sort = json!([{ "property": "receivedAt", "isAscending": ascending }]);
                    arguments["sort"] = sort;
                }
                arguments
            })
        })
        .collect();
    let mut known = Vec::new();
    for arguments in &lists {
        let reply = jean.call("Email/query", arguments.clone()).await;
        assert_eq!(reply["canCalculateChanges"], true, "{reply}");
        known.push(reply);
    }
    // Arrivée, déplacements dans les deux sens, effacement, drapeau
    host.deliver(&store, &inbox, short(7, 0)).await;
    let transfer = |mail: &Delivered, target: &str| TransferParams {
        selection: MessageTarget::Messages {
            messages: vec![mail.record.clone()],
        },
        target: target.to_string(),
    };
    store
        .message_move(transfer(&mails[1], &trash))
        .await
        .unwrap();
    store
        .message_move(transfer(&mails[2], &inbox))
        .await
        .unwrap();
    store
        .message_expunge(ExpungeParams {
            mailbox: inbox.clone(),
            messages: Some(vec![mails[4].record.clone()]),
            ..ExpungeParams::default()
        })
        .await
        .unwrap();
    flags(&store, &mails[0], &["$seen"]).await;
    flags(&store, &mails[5], &["$deleted"]).await;
    for (arguments, old) in lists.iter().zip(known) {
        let mut asked = arguments.clone();
        asked["sinceQueryState"] = old["queryState"].clone();
        // Seulement le début de la liste : il peut être ignoré (RFC 8620 §5.6)
        asked["upToId"] = old["ids"][0].clone();
        let changes = jean.call("Email/queryChanges", asked.clone()).await;
        let now = jean.call("Email/query", arguments.clone()).await;
        let list = |value: &Value| -> Vec<Value> { value.as_array().unwrap().clone() };
        let removed = list(&changes["removed"]);
        let mut ids = list(&old["ids"]);
        ids.retain(|id| !removed.contains(id));
        for added in list(&changes["added"]) {
            let index = usize::try_from(added["index"].as_u64().unwrap()).unwrap();
            ids.insert(index, added["id"].clone());
        }
        assert_eq!(ids, list(&now["ids"]), "{arguments} : {changes}");
        assert_eq!(changes["total"], now["total"]);
        assert_eq!(changes["oldQueryState"], old["queryState"]);
        assert_eq!(changes["newQueryState"], now["queryState"]);
        asked["maxChanges"] = json!(1);
        let many = jean.call("Email/queryChanges", asked).await;
        assert_eq!(many["type"], "tooManyChanges", "{arguments}");
    }
    host.stop().await;
}

#[tokio::test]
async fn mailboxes_are_queried_as_a_tree() {
    let host = Host::start("jmap_mailbox_query", "").await;
    let store = host.store().await;
    let mut created: Vec<String> = Vec::new();
    for (name, parent) in [
        ("Chantiers", None),
        ("Zone", Some(0)),
        ("Archives nord", Some(1)),
    ] {
        let mailbox = store
            .mailbox_create(MailboxCreateParams {
                account: Some(host.account.clone()),
                name: Some(name.to_string()),
                parent: parent.map(|rank: usize| created[rank].clone()),
                ..MailboxCreateParams::default()
            })
            .await
            .unwrap();
        created.push(mailbox.id.to_sql());
    }
    let own: Vec<String> = created.iter().map(|id| key(id)).collect();
    let account = key(&host.account);
    let jean = host.jean();
    let query = |mut arguments: Value| {
        arguments["accountId"] = json!(account);
        arguments["calculateTotal"] = json!(true);
        jean.call("Mailbox/query", arguments)
    };
    let inbox = key(&host.mailbox("inbox").await);
    let reply = query(json!({ "filter": { "role": "inbox" } })).await;
    assert_eq!(reply["ids"], json!([inbox]));
    assert_eq!(
        [
            &reply["total"],
            &reply["position"],
            &reply["canCalculateChanges"]
        ],
        [&json!(1), &json!(0), &json!(false)]
    );
    let by_name = json!([{ "property": "name" }]);
    let no_role = json!({ "hasAnyRole": false });
    let flat = query(json!({ "filter": no_role, "sort": by_name })).await;
    assert_eq!(flat["ids"], json!([own[2], own[0], own[1]]));
    let tree = query(json!({ "filter": no_role, "sort": by_name, "sortAsTree": true })).await;
    assert_eq!(tree["ids"], json!(own));
    let named = json!({ "filter": { "name": "nord" }, "filterAsTree": true });
    assert_eq!(query(named).await["ids"], json!([]));
    let page = query(json!({ "filter": no_role, "sort": by_name, "anchor": own[0], "limit": 1 }));
    let page = page.await;
    assert_eq!(
        (&page["ids"], &page["position"]),
        (&json!([own[0]]), &json!(1))
    );
    host.stop().await;
}
