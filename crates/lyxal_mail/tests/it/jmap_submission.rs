// SPDX-License-Identifier: AGPL-3.0-only

//! Envoi JMAP (sous-lot 12f), sans HTTP : `Identity/*` et `EmailSubmission/*` jusqu'au serveur du
//! destinataire, sur une vraie base, un vrai stockage chiffré et le vrai worker d'envoi.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use lyxal_mail::dns::MailResolver;
use lyxal_mail::MailStore;
use serde_json::{json, Value};

use crate::jmap_write::Jmap;
use crate::outbound::{outbound, outbound_on, resolver, run, FakeMx, MxScript, Outbound};
use crate::support::{measure_bench, token_in, Person};

const RIGHTS: [&str; 2] = ["mail.mailbox.access", "mail.send"];

/// Personne d'alpha qui peut envoyer.
async fn person(out: &Outbound, name: &str) -> Person {
    let mut person = out.bench.person(name, "alpha", &out.domain).await;
    allow(&person, name, &RIGHTS).await;
    person.store = MailStore::new(person.client.clone());
    person
}

async fn allow(person: &Person, name: &str, rights: &[&str]) {
    let mut database = person.client.query("RETURN session::db()").await.unwrap();
    let database: Option<String> = database.take(0).unwrap();
    let session = format!("auth_session:{name}");
    let token = token_in(&database.unwrap(), &session, rights);
    person.client.authenticate(token).await.expect("jeton");
}

async fn role(jmap: &Jmap, role: &str) -> String {
    let boxes = jmap.call("Mailbox/get", json!({ "ids": null })).await;
    let boxes = boxes["list"].as_array().unwrap();
    let found = boxes.iter().find(|mailbox| mailbox["role"] == role);
    found.unwrap()["id"].as_str().unwrap().to_owned()
}

/// Identité automatique de l'adresse principale.
async fn identity(jmap: &Jmap) -> String {
    let read = jmap.call("Identity/get", json!({ "ids": null })).await;
    read["list"][0]["id"].as_str().unwrap().to_owned()
}

fn draft(drafts: &str, to: &[&str]) -> Value {
    let to: Vec<Value> = to.iter().map(|email| json!({ "email": email })).collect();
    json!({
        "mailboxIds": { drafts: true }, "keywords": { "$draft": true, "$seen": true },
        "from": [{ "name": "Jean", "email": "jean@alpha.test" }], "to": to,
        "subject": "Devis",
        "bodyValues": { "t": { "value": "Bonjour" } },
        "textBody": [{ "partId": "t", "type": "text/plain" }]
    })
}

async fn write(jmap: &Jmap, email: Value) -> String {
    let made = jmap
        .call("Email/set", json!({ "create": { "k": email } }))
        .await;
    let id = made["created"]["k"]["id"].as_str();
    id.unwrap_or_else(|| panic!("{made}")).to_owned()
}

/// Fait partir `email`, ou rend le refus.
async fn submit(jmap: &Jmap, submission: Value) -> Result<Value, Value> {
    let mut made = jmap
        .call(
            "EmailSubmission/set",
            json!({ "create": { "s": submission } }),
        )
        .await;
    match made["created"]["s"].take() {
        Value::Null if made["notCreated"]["s"].is_object() => Err(made["notCreated"]["s"].take()),
        Value::Null => panic!("{made}"),
        created => Ok(created),
    }
}

async fn read(jmap: &Jmap, submission: &Value) -> Value {
    jmap.call("EmailSubmission/get", json!({ "ids": [submission] }))
        .await["list"][0]
        .take()
}

/// Attend la fin de l'envoi.
async fn settled(jmap: &Jmap, submission: &Value) -> Value {
    for _ in 0..300 {
        let read = read(jmap, submission).await;
        let status = read["deliveryStatus"].as_object().unwrap();
        if status
            .values()
            .all(|status| status["delivered"] != "queued")
        {
            return read;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("envoi non fini : {}", read(jmap, submission).await);
}

async fn mx() -> (FakeMx, Arc<dyn MailResolver>) {
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver = resolver("mx.ailleurs.test", &["ailleurs.test"]);
    (mx, Arc::new(resolver))
}

/// Tout en une requête, comme un logiciel : brouillon, envoi, rangement dans « Envoyés ».
#[tokio::test]
async fn a_draft_is_sent_and_filed() {
    let out = outbound().await;
    let (jean, marie) = (person(&out, "jean").await, person(&out, "marie").await);
    let (jmap, hers) = (
        Jmap::open(&out.bench, &jean).await,
        Jmap::open(&out.bench, &marie).await,
    );
    let (drafts, sent) = (role(&jmap, "drafts").await, role(&jmap, "sent").await);
    let identity = identity(&jmap).await;
    let mut email = draft(&drafts, &["paul@ailleurs.test"]);
    email["bcc"] = json!([{ "email": "marie@alpha.test" }]);
    let account = &jmap.account;
    let replies = jmap
        .calls(json!([
            ["Email/set", { "accountId": account, "create": { "k": email } }, "0"],
            ["EmailSubmission/set", {
                "accountId": account,
                "create": { "s": { "identityId": identity, "emailId": "#k" } },
                "onSuccessUpdateEmail": { "#s": {
                    format!("mailboxIds/{drafts}"): null, format!("mailboxIds/{sent}"): true,
                    "keywords/$draft": null
                } }
            }, "1"]
        ]))
        .await;
    let names: Vec<&Value> = replies.iter().map(|reply| &reply[0]).collect();
    assert_eq!(names, ["Email/set", "EmailSubmission/set", "Email/set"]);
    let email = replies[0][1]["created"]["k"]["id"].clone();
    let made = &replies[1][1]["created"]["s"];
    assert_ne!(replies[1][1]["oldState"], replies[1][1]["newState"]);
    assert_eq!(made["undoStatus"], "pending", "{replies:?}");
    assert!(made["threadId"].is_string() && made["sendAt"].is_string());
    assert_eq!(
        made["envelope"],
        json!({
            "mailFrom": { "email": "jean@alpha.test", "parameters": null },
            "rcptTo": [
                { "email": "paul@ailleurs.test", "parameters": null },
                { "email": "marie@alpha.test", "parameters": null }
            ]
        })
    );
    assert_eq!(
        made["deliveryStatus"]["paul@ailleurs.test"],
        json!({ "smtpReply": "250 2.0.0 Queued", "delivered": "queued", "displayed": "unknown" })
    );
    assert_eq!(
        replies[2][1]["updated"],
        json!({ email.as_str().unwrap(): null })
    );

    let (mx, resolver) = mx().await;
    let running = run(out.worker(&mx, resolver, None));
    let done = settled(&jmap, &made["id"]).await;
    running.stop().await;
    assert_eq!(done["undoStatus"], "final");
    let status = &done["deliveryStatus"];
    assert_eq!(status["marie@alpha.test"]["delivered"], "yes", "{status}");
    assert_ne!(status["paul@ailleurs.test"]["delivered"], "no", "{status}");
    for (key, value) in [("identityId", json!(identity)), ("emailId", email.clone())] {
        assert_eq!(done[key], value);
    }

    // Copie cachée : absente de ce qui est remis, gardée dans « Envoyés »
    let received = mx.messages();
    assert_eq!(received.len(), 1);
    let raw = String::from_utf8_lossy(&received[0].2).to_lowercase();
    assert!(!raw.contains("\nbcc:") && !raw.contains("marie"), "{raw}");
    assert!(raw.contains("subject: devis"));
    let inbox = json!({ "properties": ["bcc", "subject", "to"], "#ids": {
        "resultOf": "0", "name": "Email/query", "path": "/ids" }, "accountId": hers.account });
    let found = hers
        .calls(json!([
            ["Email/query", { "accountId": hers.account, "filter": { "from": "jean@alpha.test" } }, "0"],
            ["Email/get", inbox, "1"]
        ]))
        .await;
    let found = &found[1][1]["list"];
    assert_eq!(found.as_array().unwrap().len(), 1, "{found}");
    assert_eq!(
        (&found[0]["subject"], &found[0]["bcc"]),
        (&json!("Devis"), &Value::Null)
    );
    let kept = json!({ "ids": [email], "properties": ["mailboxIds", "keywords", "bcc"] });
    let kept = jmap.call("Email/get", kept).await["list"][0].take();
    assert_eq!(kept["mailboxIds"], json!({ sent: true }));
    assert_eq!(kept["keywords"], json!({ "$seen": true }));
    assert_eq!(kept["bcc"][0]["email"], "marie@alpha.test");
    jmap.assert_no_memory();
}

/// `undoStatus: "final"` demandé : la réponse dit `pending`, même quand l'envoi fait ne peut être
/// relu ; il s'annule encore.
#[tokio::test]
async fn a_new_submission_is_never_announced_final() {
    let out = outbound().await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let drafts = role(&jmap, "drafts").await;
    let identity = identity(&jmap).await;
    for broken in [false, true] {
        let email = write(&jmap, draft(&drafts, &["paul@ailleurs.test"])).await;
        if broken {
            out.bench
                .run("DEFINE FUNCTION OVERWRITE fn::mail_jmap_submission_recipients($params: object) { THROW 'panne' };")
                .await;
        }
        let made = submit(
            &jmap,
            json!({ "identityId": identity, "emailId": email, "undoStatus": "final" }),
        )
        .await
        .unwrap();
        assert_eq!(made["undoStatus"], "pending", "{made}");
        assert_eq!(made.get("sendAt").is_none(), broken, "{made}");
        if !broken {
            let id = made["id"].as_str().unwrap();
            let cancel = json!({ "update": { id: { "undoStatus": "canceled" } } });
            let canceled = jmap.call("EmailSubmission/set", cancel).await;
            assert!(canceled["updated"].get(id).is_some(), "{canceled}");
        }
    }
}

/// `undoStatus: "pending"` et l'annulation disent la même chose ; un différé attend sa date.
#[tokio::test]
async fn a_delayed_message_is_canceled() {
    let out = outbound().await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let drafts = role(&jmap, "drafts").await;
    let identity = identity(&jmap).await;
    let email = write(&jmap, draft(&drafts, &["paul@ailleurs.test"])).await;
    let order = |parameters: Value| {
        json!({ "identityId": identity, "emailId": email, "envelope": {
            "mailFrom": { "email": "jean@alpha.test", "parameters": parameters },
            "rcptTo": [{ "email": "paul@ailleurs.test",
                "parameters": { "NOTIFY": "DELAY,FAILURE", "ORCPT": "rfc822;paul+a@ailleurs.test" } }]
        } })
    };
    let (mx, resolver) = mx().await;
    let running = run(out.worker(&mx, resolver, None));
    let parameters = json!({ "HOLDFOR": "3600", "ENVID": "a+b", "REQUIRETLS": null });
    let later = submit(&jmap, order(parameters.clone())).await.unwrap();
    // Rendu tel que demandé
    let mail_from = &later["envelope"]["mailFrom"];
    assert_eq!(mail_from["parameters"], parameters);
    assert_eq!(
        later["envelope"]["rcptTo"][0]["parameters"]["ORCPT"],
        "rfc822;paul+a@ailleurs.test"
    );
    let now = submit(&jmap, order(json!({}))).await.unwrap();
    let done = settled(&jmap, &now["id"]).await;
    assert_eq!(
        (&done["undoStatus"], mx.messages().len()),
        (&json!("final"), 1)
    );
    // Un envoi parti ne se rappelle pas
    let cancel =
        |id: &Value| json!({ "update": { id.as_str().unwrap(): { "undoStatus": "canceled" } } });
    let refused = jmap.call("EmailSubmission/set", cancel(&now["id"])).await;
    let refused = &refused["notUpdated"][now["id"].as_str().unwrap()];
    assert_eq!(refused["type"], "cannotUnsend");

    let id = later["id"].as_str().unwrap();
    assert_eq!(read(&jmap, &later["id"]).await["undoStatus"], "pending");
    let since = jmap.call("EmailSubmission/get", json!({ "ids": [] })).await["state"].take();
    let canceled = jmap.call("EmailSubmission/set", cancel(&later["id"])).await;
    let status = &canceled["updated"][id]["deliveryStatus"]["paul@ailleurs.test"];
    assert_eq!(status["delivered"], "no", "{canceled}");
    // Une seconde demande ne change rien, et n'échoue pas
    let again = jmap.call("EmailSubmission/set", cancel(&later["id"])).await;
    assert!(again["updated"].get(id).is_some(), "{again}");
    assert_eq!(again["oldState"], again["newState"]);
    let changes = json!({ "sinceState": since });
    let changes = jmap.call("EmailSubmission/changes", changes).await;
    assert_eq!(changes["updated"], json!([id]));
    // Rien d'autre ne se modifie
    let other = json!({ "update": { id: { "sendAt": "2027-01-01T00:00:00Z" } } });
    let other = jmap.call("EmailSubmission/set", other).await;
    assert_eq!(other["notUpdated"][id]["type"], "invalidProperties");

    let query = |filter: Value| json!({ "filter": filter, "sort": [{ "property": "sendAt" }] });
    let all = jmap
        .call(
            "EmailSubmission/query",
            query(json!({ "emailIds": [email] })),
        )
        .await;
    assert_eq!(all["ids"], json!([now["id"], later["id"]]));
    assert_eq!(all["canCalculateChanges"], false);
    let kept = jmap
        .call(
            "EmailSubmission/query",
            query(json!({ "undoStatus": "canceled" })),
        )
        .await;
    assert_eq!(kept["ids"], json!([id]));
    // Retiré de l'historique
    let gone = jmap
        .call("EmailSubmission/set", json!({ "destroy": [id, "inconnu"] }))
        .await;
    assert_eq!(gone["destroyed"], json!([id]));
    assert_eq!(gone["notDestroyed"]["inconnu"]["type"], "notFound");
    let missing = jmap
        .call("EmailSubmission/get", json!({ "ids": [id, "jamais-vu"] }))
        .await;
    assert_eq!(missing["notFound"], json!([id, "jamais-vu"]));
    tokio::time::sleep(Duration::from_millis(300)).await;
    running.stop().await;
    assert_eq!(mx.messages().len(), 1, "envoi annulé parti");
    jmap.assert_no_memory();
}

/// Droit retiré pendant le différé : rien ne part, la personne reçoit un avis.
#[tokio::test]
async fn a_right_is_checked_again_when_the_message_leaves() {
    let out = outbound().await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let drafts = role(&jmap, "drafts").await;
    let email = write(&jmap, draft(&drafts, &["paul@ailleurs.test"])).await;
    let envelope = json!({
        "mailFrom": { "email": "jean@alpha.test", "parameters": { "HOLDFOR": "2" } },
        "rcptTo": [{ "email": "paul@ailleurs.test" }]
    });
    let order =
        json!({ "identityId": identity(&jmap).await, "emailId": email, "envelope": envelope });
    let made = submit(&jmap, order).await.unwrap();
    out.bench
        .run("UPDATE auth_identity:jean SET state = 'inactive'")
        .await;
    let (mx, resolver) = mx().await;
    let running = run(out.worker(&mx, resolver, None));
    let done = settled(&jmap, &made["id"]).await;
    assert_eq!(
        done["deliveryStatus"]["paul@ailleurs.test"]["delivered"],
        "no"
    );
    let mut notices = Value::Null;
    for _ in 0..200 {
        let filter = json!({ "filter": { "inMailbox": role(&jmap, "inbox").await } });
        notices = jmap.call("Email/query", filter).await["ids"].take();
        if notices != json!([]) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    running.stop().await;
    assert_eq!(notices.as_array().unwrap().len(), 1, "avis attendu");
    assert!(mx.messages().is_empty());
}

/// Chaque refus porte le nom de la norme, et rien ne reste en file.
#[tokio::test]
async fn refusals_are_those_of_the_standard() {
    let out = outbound().await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let drafts = role(&jmap, "drafts").await;
    let identity = identity(&jmap).await;
    let good = write(&jmap, draft(&drafts, &["paul@ailleurs.test"])).await;
    let mut other = draft(&drafts, &["paul@ailleurs.test"]);
    other["from"] = json!([{ "email": "chef@alpha.test" }]);
    let forged = write(&jmap, other).await;
    let nobody = write(&jmap, draft(&drafts, &[])).await;
    let mut other = draft(&drafts, &["paul@ailleurs.test"]);
    other.as_object_mut().unwrap().remove("from");
    let unsigned = write(&jmap, other).await;

    let order = |email: &str| json!({ "identityId": identity, "emailId": email });
    let sent = |from: Value, to: Value| {
        let mut order = order(&good);
        order["envelope"] = json!({ "mailFrom": from, "rcptTo": to });
        order
    };
    let me = json!({ "email": "jean@alpha.test" });
    let paul = json!([{ "email": "paul@ailleurs.test" }]);
    let with = |parameters: Value| json!({ "email": "jean@alpha.test", "parameters": parameters });
    let crowd: Vec<Value> = (0..1_001)
        .map(|n| json!({ "email": format!("p{n}@ailleurs.test") }))
        .collect();
    let unknown = json!({ "identityId": "inconnue", "emailId": good });
    let cases = [
        ("invalidProperties", order("inconnu")),
        ("invalidProperties", unknown),
        ("forbiddenFrom", order(&forged)),
        ("noRecipients", order(&nobody)),
        ("invalidEmail", order(&unsigned)),
        ("noRecipients", sent(me.clone(), json!([]))),
        (
            "forbiddenMailFrom",
            sent(json!({ "email": "chef@alpha.test" }), paul.clone()),
        ),
        ("tooManyRecipients", sent(me.clone(), json!(crowd))),
        (
            "invalidRecipients",
            sent(
                me.clone(),
                json!([{ "email": "paul" }, { "email": "a@[192.0.2.1]" }]),
            ),
        ),
        (
            "invalidProperties",
            sent(with(json!({ "BY": "120;R" })), paul.clone()),
        ),
        (
            "invalidProperties",
            sent(with(json!({ "HOLDFOR": "99999999" })), paul.clone()),
        ),
    ];
    for (kind, order) in cases {
        let shown = order.to_string();
        let refused = submit(&jmap, order).await.expect_err(kind);
        assert_eq!(
            refused["type"],
            kind,
            "{refused} : {}",
            &shown[..shown.len().min(300)]
        );
        if kind == "invalidRecipients" {
            assert_eq!(
                refused["invalidRecipients"],
                json!(["paul", "a@[192.0.2.1]"])
            );
        }
        if kind == "tooManyRecipients" {
            assert_eq!(refused["maxRecipients"], 1_000);
        }
    }
    // Droit retiré, session toujours ouverte ; l'historique reste lisible
    allow(&jean, "jean", &["mail.mailbox.access"]).await;
    let reader = Jmap::open(&out.bench, &jean).await;
    let refused = submit(&reader, order(&good)).await.expect_err("sans droit");
    assert_eq!(refused["type"], "forbiddenToSend");
    let list = reader
        .call("EmailSubmission/get", json!({ "ids": null }))
        .await;
    assert_eq!(list["list"], json!([]));
    let waiting = "RETURN count(SELECT id FROM mail_submission)";
    assert_eq!(out.bench.value::<i64>(waiting).await, 0);
    jmap.assert_no_memory();
}

/// Un logiciel coupé à n'importe quel moment peut savoir ce qui est parti : jamais deux envois,
/// jamais un brouillon perdu.
#[tokio::test]
async fn a_cut_never_sends_twice_nor_loses_a_draft() {
    let out = outbound().await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let (drafts, sent) = (role(&jmap, "drafts").await, role(&jmap, "sent").await);
    let identity = identity(&jmap).await;
    let file = json!({
        format!("mailboxIds/{drafts}"): null, format!("mailboxIds/{sent}"): true, "keywords/$draft": null
    });
    let mut emails = Vec::new();
    let (mut cut_after, mut cut_before) = (0, 0);
    let mut whole = Duration::ZERO;
    for round in 0..25_u32 {
        let email = write(&jmap, draft(&drafts, &["paul@ailleurs.test"])).await;
        let history = || {
            jmap.call(
                "EmailSubmission/query",
                json!({ "filter": { "emailIds": [email] } }),
            )
        };
        let mut state = history().await["queryState"].take();
        let send = |state: Value| {
            jmap.call(
                "EmailSubmission/set",
                json!({
                    "ifInState": state,
                    "create": { "s": { "identityId": identity, "emailId": email } },
                    "onSuccessUpdateEmail": { "#s": file }
                }),
            )
        };
        // Coupure à un moment qui avance d'un tour à l'autre, puis dès la mise en file
        let queued = async {
            let count = "RETURN count(SELECT id FROM mail_submission WHERE state = 'queued')";
            while out.bench.value::<usize>(count).await <= emails.len() {
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
        };
        let started = Instant::now();
        let cut = tokio::select! {
            _ = send(state) => false,
            () = tokio::time::sleep(whole * round / 16), if (1..16).contains(&round) => true,
            () = queued, if round >= 16 => true,
        };
        if round == 0 {
            whole = started.elapsed();
        }
        if cut {
            // Relève : l'historique dit si le message est parti ; `ifInState` tranche une course
            loop {
                let known = history().await;
                state = known["queryState"].clone();
                if known["ids"].as_array().unwrap().is_empty() {
                    cut_before += 1;
                    if send(state)
                        .await
                        .get("created")
                        .is_some_and(|made| !made.is_null())
                    {
                        break;
                    }
                    continue;
                }
                cut_after += 1;
                let filed = json!({ "update": { &email: file } });
                let filed = jmap.call("Email/set", filed).await;
                assert!(filed["updated"].get(&email).is_some(), "{filed}");
                break;
            }
        }
        emails.push(email);
    }
    let (mx, resolver) = mx().await;
    let running = run(out.worker(&mx, resolver, None));
    let all = jmap.call("EmailSubmission/query", json!({})).await["ids"].take();
    let all = all.as_array().unwrap();
    assert_eq!(all.len(), emails.len(), "un envoi par brouillon");
    for id in all {
        settled(&jmap, id).await;
    }
    running.stop().await;
    assert_eq!(mx.messages().len(), emails.len());
    let kept = json!({ "ids": emails, "properties": ["mailboxIds"] });
    let kept = jmap.call("Email/get", kept).await;
    for email in kept["list"].as_array().unwrap() {
        assert_eq!(email["mailboxIds"], json!({ &sent: true }));
    }
    assert_eq!(kept["notFound"], json!([]));
    eprintln!("coupures avant la mise en file : {cut_before}, après : {cut_after}");
    assert!(cut_before > 0 && cut_after > 0);
}

/// Identités : une par adresse, nom et signature modifiables, les autres créées et détruites.
#[tokio::test]
async fn identities_are_kept_by_their_owner() {
    let out = outbound().await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let read = jmap.call("Identity/get", json!({ "ids": null })).await;
    let automatic = &read["list"][0];
    assert_eq!(
        (&automatic["email"], &automatic["mayDelete"]),
        (&json!("jean@alpha.test"), &json!(false))
    );
    let id = automatic["id"].as_str().unwrap();
    let set = json!({
        "ifInState": read["state"],
        "create": {
            "a": { "email": "Jean@alpha.test", "name": "Chantier", "bcc": [{ "email": "jean@alpha.test" }] },
            "b": { "email": "chef@alpha.test" }
        },
        "update": {
            id: { "textSignature": "Jean", "replyTo": [{ "name": "Bureau", "email": "jean@alpha.test" }] },
            "inconnue": { "name": "x" }
        }
    });
    let done = jmap.call("Identity/set", set).await;
    let made = &done["created"]["a"];
    assert_eq!(
        (&made["mayDelete"], &made["email"]),
        (&json!(true), &json!("jean@alpha.test")),
        "{done}"
    );
    assert_eq!(done["notCreated"]["b"]["type"], "forbiddenFrom");
    assert_eq!(done["notUpdated"]["inconnue"]["type"], "notFound");
    let changes = json!({ "sinceState": read["state"] });
    let changes = jmap.call("Identity/changes", changes).await;
    assert_eq!(
        (&changes["created"], &changes["updated"]),
        (&json!([made["id"]]), &json!([id]))
    );
    assert_eq!(changes["newState"], done["newState"]);
    // Effacé et fixe, puis protégé et détruit
    let other = made["id"].as_str().unwrap();
    let set = json!({ "update": {
        id: { "replyTo": null, "textSignature": null }, other: { "email": "x@alpha.test" }
    } });
    let done = jmap.call("Identity/set", set).await;
    assert_eq!(
        done["notUpdated"][other]["type"], "invalidProperties",
        "{done}"
    );
    let done = jmap
        .call("Identity/set", json!({ "destroy": [id, other] }))
        .await;
    assert_eq!(done["notDestroyed"][id]["type"], "forbidden", "{done}");
    assert_eq!(done["destroyed"], json!([other]));
    let last = jmap.call("Identity/get", json!({ "ids": null })).await;
    let mut expected = automatic.clone();
    expected["replyTo"] = Value::Null;
    assert_eq!(last["list"], json!([expected]));
    jmap.assert_no_memory();
}

/// Objets d'un type tels qu'un logiciel les tient, et leur état.
struct Held {
    kind: &'static str,
    objects: BTreeMap<String, Value>,
    state: Value,
}

impl Held {
    async fn read(jmap: &Jmap, kind: &'static str) -> Self {
        let mut read = jmap
            .call(&format!("{kind}/get"), json!({ "ids": null }))
            .await;
        let mut held = Self {
            kind,
            objects: BTreeMap::new(),
            state: read["state"].take(),
        };
        held.keep(&mut read);
        held
    }

    fn keep(&mut self, read: &mut Value) {
        for object in read["list"].as_array_mut().unwrap().drain(..) {
            self.objects
                .insert(object["id"].as_str().unwrap().to_owned(), object);
        }
    }

    /// N'applique que ce que `/changes` rend, `page` identifiants à la fois.
    async fn sync(&mut self, jmap: &Jmap, page: usize) {
        loop {
            let since = json!({ "sinceState": self.state, "maxChanges": page });
            let changes = jmap.call(&format!("{}/changes", self.kind), since).await;
            let ids = |name: &str| {
                changes[name]
                    .as_array()
                    .unwrap_or_else(|| panic!("{changes}"))
            };
            let count = ["created", "updated", "destroyed"].map(|name| ids(name).len());
            assert!(count.iter().sum::<usize>() <= page, "{changes}");
            for id in ids("destroyed") {
                self.objects.remove(id.as_str().unwrap());
            }
            for id in ids("created") {
                assert!(
                    !self.objects.contains_key(id.as_str().unwrap()),
                    "{changes}"
                );
            }
            for id in ids("updated") {
                assert!(self.objects.contains_key(id.as_str().unwrap()), "{changes}");
            }
            let changed: Vec<&Value> = ids("created").iter().chain(ids("updated")).collect();
            let mut read = jmap
                .call(&format!("{}/get", self.kind), json!({ "ids": changed }))
                .await;
            self.keep(&mut read);
            self.state = changes["newState"].clone();
            if changes["hasMoreChanges"] == false {
                return;
            }
        }
    }
}

/// Suite tirée au hasard (`LYXAL_JMAP_SEED` la rejoue) : des logiciels qui n'appliquent que
/// `/changes` ont toujours les mêmes envois et identités qu'une lecture entière.
#[tokio::test]
async fn submissions_and_identities_are_kept_by_their_changes() {
    let seed = std::env::var("LYXAL_JMAP_SEED")
        .ok()
        .and_then(|seed| seed.parse().ok())
        .unwrap_or_else(|| fastrand::u64(..));
    eprintln!("LYXAL_JMAP_SEED={seed}");
    let mut rng = fastrand::Rng::with_seed(seed);
    let out = outbound().await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let drafts = role(&jmap, "drafts").await;
    let main = identity(&jmap).await;
    let email = write(&jmap, draft(&drafts, &["paul@ailleurs.test"])).await;
    let (mx, resolver) = mx().await;
    let mut clients = Vec::new();
    for page in [1, 3, 50] {
        for kind in ["EmailSubmission", "Identity"] {
            clients.push((page, Held::read(&jmap, kind).await));
        }
    }
    let mut alias = false;
    for _ in 0..60 {
        let truth = |kind| Held::read(&jmap, kind);
        let known: Vec<String> = truth("EmailSubmission").await.objects.into_keys().collect();
        let one = rng.choice(&known).cloned();
        match (rng.u32(0..100), one) {
            (0..30, _) | (30..65, None) => {
                let hold = if rng.bool() { "3600" } else { "0" };
                let envelope = json!({
                    "mailFrom": { "email": "jean@alpha.test", "parameters": { "HOLDFOR": hold } },
                    "rcptTo": [{ "email": "paul@ailleurs.test" }, { "email": "jean@alpha.test" }]
                });
                let order = json!({ "identityId": main, "emailId": email, "envelope": envelope });
                submit(&jmap, order).await.expect("envoi");
            }
            (30..50, Some(id)) => {
                // Le statut lu juste avant dit si l'annulation réussit : personne d'autre n'écrit
                let undo = read(&jmap, &json!(id)).await["undoStatus"].take();
                let cancel = json!({ "update": { &id: { "undoStatus": "canceled" } } });
                let done = jmap.call("EmailSubmission/set", cancel).await;
                let canceled = done["updated"].get(&id).is_some();
                assert_eq!(canceled, undo != "final", "{undo} : {done}");
            }
            (50..65, Some(id)) => {
                let gone = json!({ "destroy": [id] });
                let gone = jmap.call("EmailSubmission/set", gone).await;
                assert_eq!(gone["destroyed"], json!([id]));
            }
            (65..80, _) => {
                let identities: Vec<String> = truth("Identity").await.objects.into_keys().collect();
                let changed = rng.choice(&identities).unwrap();
                let destroyed = rng.choice(&identities).unwrap();
                let set = json!({
                    "create": { "n": { "email": "jean@alpha.test", "name": "Chantier" } },
                    "update": { changed: { "name": format!("Nom {}", rng.u32(..)) } }
                });
                jmap.call("Identity/set", set).await;
                jmap.call("Identity/set", json!({ "destroy": [destroyed] }))
                    .await;
            }
            (80..88, _) => {
                alias = !alias;
                let change = if alias {
                    format!("fn::mail_address_create({{ domain: '{0}', local_part: 'equipe', kind: 'alias', targets: ['{1}'], senders: ['{1}'] }})", out.domain, jean.account)
                } else {
                    "fn::mail_address_delete({ address: (SELECT VALUE <string> id FROM ONLY mail_address WHERE address = 'equipe@alpha.test' LIMIT 1) })".to_owned()
                };
                let change = format!("LET $r = {change}; IF !$r.ok {{ THROW $r.error.code; }};");
                out.bench.run(&change).await;
            }
            _ => {
                // Le worker passe : tout ce qui est dû part
                let running = run(out.worker(&mx, resolver.clone(), None));
                let due = "RETURN count(SELECT id FROM mail_queue_recipient WHERE state IN ['scheduled', 'running'] AND next_attempt_at < time::now() + 1m)";
                while out.bench.value::<i64>(due).await > 0 {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                running.stop().await;
            }
        }
        for (page, client) in &mut clients {
            if rng.f32() < 0.4 {
                client.sync(&jmap, *page).await;
                let truth = Held::read(&jmap, client.kind).await;
                assert_eq!(client.objects, truth.objects, "pages de {page}");
                assert_eq!(client.state, truth.state);
            }
        }
    }
    jmap.assert_no_memory();
}

/// Mesures du plan (F8), sur `LYXAL_SURREAL_WS_URL` s'il est posé.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesures, à la main"]
async fn jmap_submission_measures() {
    let (bench, engine) = measure_bench().await;
    println!("Envoi JMAP : {engine}");
    let out = outbound_on(bench).await;
    let jean = person(&out, "jean").await;
    let jmap = Jmap::open(&out.bench, &jean).await;
    let drafts = role(&jmap, "drafts").await;
    let identity = identity(&jmap).await;
    let order = |email: &str, hold: Option<&str>| {
        json!({ "identityId": identity, "emailId": email, "envelope": {
            "mailFrom": { "email": "jean@alpha.test", "parameters": hold.map(|hold| json!({ "HOLDFOR": hold })) },
            "rcptTo": [{ "email": "paul@ailleurs.test" }]
        } })
    };
    let show = |what: &str, mut times: Vec<Duration>| {
        times.sort();
        let (median, last) = (times[times.len() / 2], times[times.len() - 1]);
        println!(
            "{what} : médiane {median:?}, la plus longue {last:?} ({})",
            times.len()
        );
    };
    let mut small = draft(&drafts, &["paul@ailleurs.test"]);
    small["bodyValues"]["t"]["value"] = json!("Ligne de mesure.\n".repeat(600));
    let small = write(&jmap, small).await;
    let large = {
        let mut raw = b"From: jean@alpha.test\r\nTo: paul@ailleurs.test\r\nSubject: Grand\r\nMessage-ID: <grand@alpha.test>\r\n\r\n".to_vec();
        while raw.len() < 25 << 20 {
            raw.extend_from_slice(
                b"Ligne de texte d'un message de mesure, soixante-dix octets environ.\r\n",
            );
        }
        let delivery = lyxal_mail::Delivery {
            account: jean.account.clone(),
            mailbox: format!("mail_mailbox:{drafts}"),
            raw: raw.into(),
            received_at: None,
            flags: Default::default(),
        };
        let ingest = &out.bench.ingest;
        ingest.deliver(&jean.store, delivery).await.expect("dépôt");
        let ids = jmap.call("Email/query", json!({ "limit": 1 })).await;
        ids["ids"][0].as_str().unwrap().to_owned()
    };
    for (what, email, count) in [("envoi, 10 Kio", &small, 20), ("envoi, 25 Mio", &large, 3)] {
        let (mut sends, mut cancels) = (Vec::new(), Vec::new());
        for _ in 0..count {
            let started = Instant::now();
            let made = submit(&jmap, order(email, Some("3600")))
                .await
                .expect("envoi");
            sends.push(started.elapsed());
            let id = made["id"].as_str().unwrap();
            let started = Instant::now();
            let cancel = json!({ "update": { id: { "undoStatus": "canceled" } } });
            let done = jmap.call("EmailSubmission/set", cancel).await;
            cancels.push(started.elapsed());
            assert!(done["updated"].get(id).is_some(), "{done}");
        }
        show(what, sends);
        show("  annulation", cancels);
    }

    // 50 départs dus ensemble : résultats d'un même compte écrits par des tâches simultanées ;
    // les envois d'un module, sans numéro d'état, servent de comparaison
    for jmap_sends in [true, false] {
        let (mx, resolver) = mx().await;
        for rank in 0..50 {
            if jmap_sends {
                submit(&jmap, order(&small, None)).await.expect("envoi");
            } else {
                let raw = format!(
                    "From: noreply@alpha.test\r\nTo: paul@ailleurs.test\r\nSubject: M{rank}\r\nMessage-ID: <m{rank}@alpha.test>\r\n\r\n{}",
                    "Ligne de mesure.\r\n".repeat(600)
                );
                out.module_send(&["paul@ailleurs.test"], &raw).await;
            }
        }
        let started = Instant::now();
        let running = run(out.worker(&mx, resolver, None));
        let open = "RETURN count(SELECT id FROM mail_queue_recipient WHERE state IN ['scheduled', 'running'])";
        while out.bench.value::<i64>(open).await > 0 {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        println!(
            "50 envois simultanés (JMAP : {jmap_sends}), du premier départ au dernier résultat écrit : {:?}",
            started.elapsed()
        );
        running.stop().await;
        assert_eq!(mx.messages().len(), 50, "un envoi par message");
    }

    let made = jmap.call("EmailSubmission/query", json!({})).await;
    let held = made["ids"].as_array().unwrap().len();
    for _ in held..500 {
        submit(&jmap, order(&small, None)).await.expect("envoi");
    }
    for (what, method, arguments) in [
        (
            "EmailSubmission/get, 500 envois",
            "EmailSubmission/get",
            json!({ "ids": null }),
        ),
        (
            "EmailSubmission/query, 500 envois",
            "EmailSubmission/query",
            json!({}),
        ),
    ] {
        let mut times = Vec::new();
        for _ in 0..10 {
            let started = Instant::now();
            let read = jmap.call(method, arguments.clone()).await;
            times.push(started.elapsed());
            let list = read["list"].as_array().or(read["ids"].as_array());
            assert_eq!(list.map(Vec::len), Some(500));
        }
        show(what, times);
    }
    jmap.assert_no_memory();
}
