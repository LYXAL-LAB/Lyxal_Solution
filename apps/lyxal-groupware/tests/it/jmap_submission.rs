// SPDX-License-Identifier: AGPL-3.0-only

//! Envoi JMAP dans l'hôte (lot 12, sous-lot 12f), en HTTPS réel : message écrit, envoyé et rangé
//! par une personne, reçu par une autre et par un serveur extérieur ; droit retiré en cours de
//! session. Le détail des méthodes est essayé dans `crates/lyxal_mail/tests/it/jmap_submission.rs`.

use std::time::Duration;

use serde_json::{json, Value};

use crate::imip::{dns, server};
use crate::jmap::{key, Client, Host};
use crate::submission::run;
use crate::support::{capture_logs_at, eventually};

const SUBMISSION: &str = "urn:ietf:params:jmap:submission";

async fn arrived(client: &Client<'_>, account: &str) -> Vec<Value> {
    for _ in 0..300 {
        let list = json!([
            ["Email/query", { "accountId": account }, "0"],
            ["Email/get", { "accountId": account, "#ids": { "resultOf": "0", "name": "Email/query", "path": "/ids" },
                "properties": ["subject", "bcc", "preview", "from"] }, "1"]
        ]);
        let mut list = client.calls(list).await;
        if let Value::Array(list) = list[1]["list"].take() {
            if !list.is_empty() {
                return list;
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("rien n'est arrivé");
}

#[tokio::test]
async fn a_message_travels_from_one_person_to_another() {
    let (port, received) = server().await;
    let extra = format!(
        "[outbound]\nenabled = true\nsmtp_port = {port}\nallow_private_networks = true\nmta_sts = false\n{}",
        dns().await
    );
    let host = Host::start("jmap_send", &extra).await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let (jean, paul) = (host.jean(), host.paul().await);
    let account = key(&host.account);
    let session = jean.session().await;
    assert_eq!(session["primaryAccounts"][SUBMISSION], account);
    let capability = &session["accounts"][&account]["accountCapabilities"][SUBMISSION];
    assert_eq!(capability["maxDelayedSend"], 2_592_000);
    assert!(capability["submissionExtensions"]["FUTURERELEASE"].is_array());

    let (drafts, sent) = (
        key(&host.mailbox("drafts").await),
        key(&host.mailbox("sent").await),
    );
    let get = json!({ "accountId": account, "ids": null });
    let identity = jean.call("Identity/get", get).await["list"][0]["id"].take();
    let replies = jean
        .calls(json!([
            ["Email/set", { "accountId": account, "create": { "k": {
                "mailboxIds": { &drafts: true }, "keywords": { "$draft": true },
                "from": [{ "email": "jean@alpha.test" }], "to": [{ "email": "anais@ailleurs.test" }],
                "bcc": [{ "email": "paul@alpha.test" }], "subject": "Secret de chantier",
                "messageId": ["0bcc0@alpha.test"],
                "bodyValues": { "t": { "value": "Rendez-vous lundi" } },
                "textBody": [{ "partId": "t", "type": "text/plain" }]
            } } }, "0"],
            ["EmailSubmission/set", { "accountId": account,
                "create": { "s": { "identityId": identity, "emailId": "#k" } },
                "onSuccessUpdateEmail": { "#s": {
                    format!("mailboxIds/{drafts}"): null, format!("mailboxIds/{sent}"): true, "keywords/$draft": null
                } }
            }, "1"]
        ]))
        .await;
    let email = replies[0]["created"]["k"]["id"].clone();
    let submission = replies[1]["created"]["s"]["id"].clone();
    assert!(submission.is_string(), "{replies:?}");
    assert!(replies[2]["updated"].get(email.as_str().unwrap()).is_some());

    // Reçu par paul et par le serveur extérieur, sans la copie cachée
    let his = paul.session().await["primaryAccounts"][SUBMISSION].clone();
    let mail = arrived(&paul, his.as_str().unwrap()).await;
    assert_eq!(mail.len(), 1);
    assert_eq!(mail[0]["subject"], "Secret de chantier");
    assert_eq!(
        (&mail[0]["preview"], &mail[0]["bcc"]),
        (&json!("Rendez-vous lundi"), &Value::Null)
    );
    eventually("message reçu dehors", || {
        !received.lock().unwrap().is_empty()
    })
    .await;
    let (from, to, text) = received.lock().unwrap()[0].clone();
    assert_eq!(to, "anais@ailleurs.test");
    assert!(from.ends_with("alpha.test"), "{from}");
    // Un identifiant tiré au hasard peut contenir « bcc » : seul le champ compte
    let hidden = text.to_lowercase().contains("\nbcc:");
    assert!(!hidden && !text.contains("paul@"), "{text}");
    // Paul ne voit pas l'envoi, ni par son compte ni par celui de jean
    let ask = |account: &Value| json!({ "accountId": account, "ids": [submission] });
    let none = paul.call("EmailSubmission/get", ask(&his)).await;
    assert_eq!(none["notFound"], json!([submission]));
    for method in ["EmailSubmission/get", "Identity/get"] {
        let refused = paul.call(method, ask(&json!(account))).await;
        assert_eq!(refused["type"], "accountNotFound", "{method}");
    }

    // Ni l'Email ni l'identité de jean ne servent dans le compte de paul
    let mine = json!({ "accountId": his, "ids": null });
    let mine = paul.call("Identity/get", mine).await["list"][0]["id"].take();
    let received_id = &mail[0]["id"];
    for (identity, email, wrong) in [
        (&mine, &email, "emailId"),
        (&identity, received_id, "identityId"),
    ] {
        let stolen = json!({ "accountId": his, "create": { "s": { "identityId": identity, "emailId": email } } });
        let refused = paul.call("EmailSubmission/set", stolen).await;
        let refused = &refused["notCreated"]["s"];
        assert_eq!(refused["type"], "invalidProperties", "{refused}");
        assert_eq!(refused["properties"], json!([wrong]));
    }

    // Droit d'envoyer retiré, logiciel toujours connecté : il lit encore, il n'envoie plus
    run(
        &host.client,
        "DELETE auth_role_grants WHERE out = auth_permission:⟨mail.send⟩",
    )
    .await;
    let again = json!({ "accountId": account, "create": { "s": { "identityId": identity, "emailId": email } } });
    let refused = jean.call("EmailSubmission/set", again).await;
    assert_eq!(
        refused["notCreated"]["s"]["type"], "forbiddenToSend",
        "{refused}"
    );
    let read = jean.call("EmailSubmission/get", ask(&json!(account))).await;
    assert_eq!(read["list"][0]["undoStatus"], "final");
    let session = jean.session().await;
    let capabilities = &session["accounts"][&account]["accountCapabilities"];
    assert!(capabilities.get(SUBMISSION).is_none(), "{capabilities}");

    assert_eq!(host.metric("submissions.sent"), 1);
    assert_eq!(host.metric("submissions.refused.forbiddenToSend"), 1);
    eventually("mémoire rendue", || host.memory() == 0).await;
    let logs = logs.text();
    for private in [
        "Secret de chantier",
        "Rendez-vous",
        "jean@",
        "paul@",
        "anais@",
    ] {
        assert!(!logs.contains(private), "{private} au journal");
    }
    host.stop().await;
}
