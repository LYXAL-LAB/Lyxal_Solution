// SPDX-License-Identifier: AGPL-3.0-only

//! Absence et scripts Sieve par JMAP dans l'hôte (lot 12, sous-lot 12g), en HTTPS réel : la
//! personne règle son absence et active un script, un message arrive au port 25, le script le
//! range et la réponse part vers un serveur extérieur. Le détail des méthodes est essayé dans
//! `crates/lyxal_mail/tests/it/jmap_sieve.rs`, celui des silences dans `absence.rs`.

use serde_json::{json, Value};

use crate::imip::{dns, server};
use crate::imip_received::post;
use crate::jmap::{key, Host, SIEVE, VACATION};
use crate::jmap_write::upload;
use crate::mail_service::lenient_spam;
use crate::support::{capture_logs_at, eventually, smtp_listener};

#[tokio::test]
async fn an_absence_set_over_https_answers_outside() {
    let (port, received) = server().await;
    let extra = format!(
        "[outbound]\nenabled = true\nsmtp_port = {port}\nallow_private_networks = true\nmta_sts = false\n{}{}",
        dns().await,
        smtp_listener("smtp", "")
    );
    let host = Host::start("jmap_absence", &extra).await;
    lenient_spam(&host.client).await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let jean = host.jean();
    let account = key(&host.account);
    let session = jean.session().await;
    let capabilities = &session["accounts"][&account]["accountCapabilities"];
    assert_eq!(capabilities[VACATION], json!({}));
    assert_eq!(capabilities[SIEVE]["maxSizeScriptName"], 512);

    // Script téléversé, créé et activé ; absence réglée dans la même requête
    let script = "require \"imap4flags\";\r\naddflag \"$Chantier\";\r\n";
    let blob = upload(&jean, &account, "application/sieve", script).await;
    let away = json!({ "isEnabled": true, "subject": "Absent jusqu'à lundi", "textBody": "Secret de voyage",
        "htmlBody": "<p>Secret de voyage</p>" });
    let replies = jean
        .calls(json!([
            ["SieveScript/set", { "accountId": account,
                "create": { "s": { "name": "Tri secret", "blobId": blob["blobId"] } }, "onSuccessActivateScript": "#s" }, "0"],
            ["VacationResponse/set", { "accountId": account, "update": { "singleton": away } }, "1"],
            ["SieveScript/get", { "accountId": account }, "2"]
        ]))
        .await;
    let made = &replies[0]["created"]["s"];
    assert_eq!(made["isActive"], true, "{replies:?}");
    assert_eq!(replies[1]["updated"], json!({ "singleton": null }));
    assert_eq!(replies[2]["list"][0]["isActive"], true);
    // Texte du script relu par le téléchargement
    let path = format!(
        "/jmap/download/{account}/{}/tri.siv?type=application%2Fsieve",
        made["blobId"].as_str().unwrap()
    );
    let read = jean.send("GET", &path, "", "").await;
    assert_eq!((read.status, read.body.as_str()), (200, script));

    for (id, subject) in [("un", "Premier"), ("deux", "Second")] {
        let message = format!(
            "From: Anaïs <anais@ailleurs.test>\r\nTo: <jean@alpha.test>\r\nSubject: {subject}\r\nMessage-ID: <{id}@ailleurs.test>\r\nDate: Tue, 29 Dec 2026 10:00:00 +0100\r\n\r\nBonjour.\r\n"
        );
        post(host.smtp(), "anais@ailleurs.test", &message).await;
    }
    eventually("réponse reçue dehors", || {
        !received.lock().unwrap().is_empty()
    })
    .await;
    let (from, to, text) = received.lock().unwrap()[0].clone();
    assert_eq!((from.as_str(), to.as_str()), ("", "anais@ailleurs.test"));
    assert!(text.is_ascii(), "{text}");
    for line in [
        "\r\nFrom: jean@alpha.test\r\n",
        "\r\nAuto-Submitted: auto-replied\r\n",
        "\r\nIn-Reply-To: <un@ailleurs.test>\r\n",
        "<p>Secret de voyage</p>",
    ] {
        assert!(format!("\r\n{text}").contains(line), "{line} : {text}");
    }

    // Le script a filtré les deux messages ; une seule réponse
    let list = jean
        .calls(json!([
            ["Email/query", { "accountId": account, "filter": { "hasKeyword": "$chantier" } }, "0"]
        ]))
        .await;
    assert_eq!(list[0]["ids"].as_array().map(Vec::len), Some(2), "{list:?}");
    assert_eq!(received.lock().unwrap().len(), 1);

    // Ni texte, ni nom, ni adresse au journal
    let logs = logs.text();
    for secret in ["Secret de voyage", "Tri secret", "anais@", "Absent jusqu"] {
        assert!(!logs.contains(secret), "{secret} au journal");
    }
    assert_ne!(replies[1]["newState"], Value::Null);
    host.stop().await;
}
