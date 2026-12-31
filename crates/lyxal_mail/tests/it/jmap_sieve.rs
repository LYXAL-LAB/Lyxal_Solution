// SPDX-License-Identifier: AGPL-3.0-only

//! `VacationResponse` et `SieveScript` par JMAP (sous-lot 12g), sans HTTP, sur une vraie base :
//! RFC 8621 §8, RFC 9661 et leurs exemples, isolement, script et absence indépendants.

use std::collections::BTreeMap;

use lyxal_mail::models::{SieveRenameParams, SieveScriptListParams};
use serde_json::{json, Value};

use crate::jmap_write::Jmap;
use crate::sieve::{activate, install, put};
use crate::support::{bench, Bench, Person};

async fn persons(bench: &Bench) -> (Person, Person) {
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    (jean, marie)
}

impl Jmap {
    async fn vacation(&self) -> Value {
        let mut read = self.call("VacationResponse/get", json!({})).await;
        read["list"][0].take()
    }

    async fn script(&self, text: &str) -> Value {
        let blob = self.upload("application/sieve", text.as_bytes()).await;
        blob.expect("script")["blobId"].take()
    }

    /// Scripts `[nom, actif]`, triés par nom.
    async fn scripts(&self) -> Value {
        let mut read = self.call("SieveScript/get", json!({ "ids": null })).await;
        let list = read["list"].as_array_mut().unwrap();
        list.sort_by_key(|script| script["name"].to_string());
        let shown = list
            .iter()
            .map(|script| json!([script["name"], script["isActive"]]));
        shown.collect()
    }
}

#[tokio::test]
async fn an_absence_is_read_changed_and_never_touches_a_script() {
    let bench = bench().await;
    let (jean, _) = persons(&bench).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let session = jmap.session();
    let account = &session["accounts"][&jmap.account]["accountCapabilities"];
    assert_eq!(account["urn:ietf:params:jmap:vacationresponse"], json!({}));
    let sieve = &account["urn:ietf:params:jmap:sieve"];
    assert_eq!(sieve["maxSizeScriptName"], 512);
    assert_eq!(sieve["maxSizeScript"], 65_536);
    assert!(sieve["maxNumberScripts"].as_u64().unwrap() > 0, "{sieve}");
    let extensions = sieve["sieveExtensions"].as_array().unwrap();
    assert!(extensions.contains(&json!("vacation")), "{extensions:?}");
    assert_eq!(
        session["capabilities"]["urn:ietf:params:jmap:sieve"],
        json!({ "implementation": "Lyxal" })
    );

    install(&jean, "tri", "require \"fileinto\";\r\nkeep;\r\n").await;
    let scripts = jmap.call("SieveScript/get", json!({})).await;

    // Sans rien de réglé : un objet vide, hors service
    let empty = json!({
        "id": "singleton", "isEnabled": false, "fromDate": null, "toDate": null, "subject": null,
        "textBody": null, "htmlBody": null
    });
    assert_eq!(jmap.vacation().await, empty);
    let read = jmap
        .call(
            "VacationResponse/get",
            json!({ "ids": ["singleton", "x"], "properties": ["isEnabled"] }),
        )
        .await;
    assert_eq!(
        (&read["list"], &read["notFound"]),
        (
            &json!([{ "id": "singleton", "isEnabled": false }]),
            &json!(["x"])
        )
    );

    let start = read["state"].clone();
    let away = json!({
        "isEnabled": true, "fromDate": "2026-08-01T00:00:00.25Z", "toDate": "2026-08-15T00:00:00Z",
        "subject": "Absent", "textBody": "De retour le 15.", "htmlBody": "<p>De retour le 15.</p>"
    });
    let set = json!({ "ifInState": start, "update": { "singleton": away } });
    let set = jmap.call("VacationResponse/set", set).await;
    assert_eq!(set["updated"], json!({ "singleton": null }), "{set}");
    assert_eq!(set["oldState"], start);
    assert_ne!(set["newState"], start);
    let mut expected = away.clone();
    expected["id"] = json!("singleton");
    assert_eq!(jmap.vacation().await, expected);

    // Une seule propriété change ; un ancien état est refusé ; rien à changer n'écrit rien
    let update = |patch: Value| json!({ "update": { "singleton": patch } });
    let stale = jmap
        .call(
            "VacationResponse/set",
            json!({ "ifInState": start, "update": { "singleton": { "subject": "x" } } }),
        )
        .await;
    assert_eq!(stale["type"], "stateMismatch");
    let same = jmap
        .call("VacationResponse/set", update(away.clone()))
        .await;
    assert_eq!(same["oldState"], same["newState"], "{same}");
    let changed = jmap
        .call(
            "VacationResponse/set",
            update(json!({ "isEnabled": false, "subject": null })),
        )
        .await;
    assert_eq!(
        changed["updated"],
        json!({ "singleton": null }),
        "{changed}"
    );
    expected["isEnabled"] = json!(false);
    expected["subject"] = Value::Null;
    assert_eq!(jmap.vacation().await, expected);

    // Refus : jamais créée ni détruite, dates renversées, texte trop grand, autre identifiant
    let refused = jmap
        .call(
            "VacationResponse/set",
            json!({ "create": { "k": { "isEnabled": true } }, "destroy": ["singleton", "autre"],
                "update": { "x": { "isEnabled": true } } }),
        )
        .await;
    assert_eq!(refused["notCreated"]["k"]["type"], "singleton");
    assert_eq!(refused["notDestroyed"]["singleton"]["type"], "singleton");
    assert_eq!(refused["notDestroyed"]["autre"]["type"], "notFound");
    assert_eq!(refused["notUpdated"]["x"]["type"], "notFound");
    for (patch, kind) in [
        (
            json!({ "toDate": "2026-07-01T00:00:00Z" }),
            "invalidProperties",
        ),
        (
            json!({ "subject": "a\r\nBcc: x@y.test" }),
            "invalidProperties",
        ),
        (json!({ "subject": "a".repeat(256) }), "invalidProperties"),
        (json!({ "textBody": "a".repeat(32_769) }), "tooLarge"),
        (json!({ "id": "autre" }), "invalidProperties"),
        (json!({ "isEnabled": "oui" }), "invalidProperties"),
    ] {
        let set = jmap
            .call("VacationResponse/set", update(patch.clone()))
            .await;
        assert_eq!(set["notUpdated"]["singleton"]["type"], kind, "{patch}");
    }
    assert_eq!(jmap.vacation().await, expected);

    // Les scripts n'ont pas bougé, état compris, et `/changes` n'existe pas pour ces types
    assert_eq!(jmap.call("SieveScript/get", json!({})).await, scripts);
    for method in ["VacationResponse/changes", "SieveScript/changes"] {
        let reply = jmap.call(method, json!({ "sinceState": start })).await;
        assert_eq!(reply["type"], "unknownMethod", "{method}");
    }
    jmap.assert_no_memory();
}

#[tokio::test]
async fn scripts_are_managed_as_the_standard_says() {
    let bench = bench().await;
    let (jean, _) = persons(&bench).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let first = jmap
        .script("require \"fileinto\";\r\nfileinto \"Archives\";")
        .await;
    let second = jmap.script("keep; # é").await;

    // RFC 9661 §2.4.1 : créer et activer dans le même appel
    let set = json!({ "create": { "A": { "name": null, "blobId": first } }, "onSuccessActivateScript": "#A" });
    let made = jmap.call("SieveScript/set", set).await;
    let a = &made["created"]["A"];
    assert_eq!(a["isActive"], true, "{made}");
    assert!(a["name"].as_str().is_some_and(|name| !name.is_empty()));
    let a_id = a["id"].as_str().unwrap().to_owned();
    assert_eq!(
        jmap.text(&a["blobId"]).await.as_deref(),
        Some("require \"fileinto\";\r\nfileinto \"Archives\";")
    );

    // Activer un autre script : l'ancien et le nouveau sont dans la réponse
    let set = json!({
        "ifInState": made["newState"], "create": { "B": { "name": "E\u{301}te\u{301}", "blobId": second } },
        "update": { &a_id: { "name": "tri" } }, "onSuccessActivateScript": "#B"
    });
    let made = jmap.call("SieveScript/set", set).await;
    let b = made["created"]["B"].clone();
    assert_eq!(b["isActive"], true, "{made}");
    assert_eq!(b["name"], "Été");
    assert_eq!(made["updated"], json!({ &a_id: { "isActive": false } }));
    assert_eq!(jmap.scripts().await, json!([["tri", false], ["Été", true]]));
    let b_id = b["id"].as_str().unwrap().to_owned();

    // Texte remplacé : toujours actif, nouveau `blobId`, l'ancien est introuvable
    let third = jmap.script("discard;").await;
    let set = json!({ "update": { &b_id: { "blobId": third, "name": null } } });
    let changed = jmap.call("SieveScript/set", set).await;
    let now = &changed["updated"][&b_id];
    assert_eq!(now["name"], "Été", "{changed}");
    assert_eq!(jmap.text(&now["blobId"]).await.as_deref(), Some("discard;"));
    assert_eq!(jmap.text(&b["blobId"]).await, None);
    assert_eq!(jmap.scripts().await, json!([["tri", false], ["Été", true]]));

    // Un objet refusé : rien n'est activé ni arrêté
    let broken = jmap.script("keep;\r\nfileinto \"x\";").await;
    let set = json!({
        "create": { "C": { "name": "c", "blobId": broken }, "D": { "name": "TRI", "blobId": third },
            "E": { "name": "e", "blobId": "Uinconnu" } },
        "destroy": [&b_id, "inconnu"], "onSuccessActivateScript": &a_id, "onSuccessDeactivateScript": true
    });
    let refused = jmap.call("SieveScript/set", set).await;
    let c = &refused["notCreated"]["C"];
    assert_eq!(c["type"], "invalidSieve", "{refused}");
    assert!(c["description"].as_str().unwrap().contains("line 2"), "{c}");
    assert_eq!(
        refused["notCreated"]["D"],
        json!({ "type": "alreadyExists", "existingId": &a_id })
    );
    assert_eq!(refused["notCreated"]["E"]["type"], "invalidProperties");
    assert_eq!(refused["notDestroyed"][&b_id]["type"], "sieveIsActive");
    assert_eq!(refused["notDestroyed"]["inconnu"]["type"], "notFound");
    assert_eq!(refused["oldState"], refused["newState"]);
    assert_eq!(jmap.scripts().await, json!([["tri", false], ["Été", true]]));

    // Script inconnu à activer : ignoré, le script actif reste ; avec l'arrêt demandé : arrêté
    let ignored = jmap
        .call(
            "SieveScript/set",
            json!({ "onSuccessActivateScript": "inconnu" }),
        )
        .await;
    assert_eq!(ignored["updated"], Value::Null, "{ignored}");
    assert_eq!(jmap.scripts().await, json!([["tri", false], ["Été", true]]));
    // §2.4 : arrêt d'abord, puis mise en service
    let both = json!({ "onSuccessDeactivateScript": true, "onSuccessActivateScript": &a_id });
    let both = jmap.call("SieveScript/set", both).await;
    assert_eq!(
        both["updated"],
        json!({ &a_id: { "isActive": true }, &b_id: { "isActive": false } })
    );
    let stopped = jmap
        .call(
            "SieveScript/set",
            json!({ "onSuccessDeactivateScript": true }),
        )
        .await;
    assert_eq!(stopped["updated"], json!({ &a_id: { "isActive": false } }));

    // Script noté cassé par la remise : jamais activé en silence
    bench
        .run("UPDATE mail_sieve_script SET broken = { version: version, at: time::now() } WHERE name = 'tri';")
        .await;
    let invalid = jmap
        .call(
            "SieveScript/set",
            json!({ "onSuccessActivateScript": &a_id }),
        )
        .await;
    assert_eq!(
        invalid["notUpdated"][&a_id]["type"], "invalidSieve",
        "{invalid}"
    );

    // Recherche, validation, destruction
    let query = json!({ "filter": { "name": "R" }, "calculateTotal": true });
    let found = jmap.call("SieveScript/query", query).await;
    assert_eq!(
        (&found["ids"], &found["total"]),
        (&json!([&a_id]), &json!(1))
    );
    let sorted = json!({ "sort": [{ "property": "name", "isAscending": false }] });
    let sorted = jmap.call("SieveScript/query", sorted).await;
    assert_eq!(sorted["ids"], json!([&b_id, &a_id]));
    for (blob, error) in [(&second, Value::Null), (&broken, json!("invalidSieve"))] {
        let reply = jmap
            .call("SieveScript/validate", json!({ "blobId": blob }))
            .await;
        assert_eq!(
            reply["error"].get("type").unwrap_or(&Value::Null),
            &error,
            "{reply}"
        );
    }
    let unknown = jmap
        .call("SieveScript/validate", json!({ "blobId": "Ux" }))
        .await;
    assert_eq!(unknown["type"], "invalidArguments");
    let big = jmap
        .script(&format!("#{}\r\nkeep;", "a".repeat(65_536)))
        .await;
    let big = jmap
        .call(
            "SieveScript/set",
            json!({ "create": { "G": { "blobId": big } } }),
        )
        .await;
    assert_eq!(big["notCreated"]["G"]["type"], "tooLarge");
    let gone = jmap
        .call("SieveScript/set", json!({ "destroy": [&a_id] }))
        .await;
    assert_eq!(gone["destroyed"], json!([&a_id]), "{gone}");
    jmap.assert_no_memory();
}

#[tokio::test]
async fn nothing_crosses_an_account_nor_a_node_without_filters() {
    let bench = bench().await;
    let (jean, marie) = persons(&bench).await;
    let (hers, his) = (
        Jmap::open(&bench, &marie).await,
        Jmap::open(&bench, &jean).await,
    );
    let blob = hers.script("keep;").await;
    let set = json!({ "create": { "A": { "name": "secret", "blobId": blob } }, "onSuccessActivateScript": "#A" });
    let made = hers.call("SieveScript/set", set).await;
    let script = made["created"]["A"].clone();
    let id = script["id"].as_str().unwrap().to_owned();
    let away = json!({ "update": { "singleton": { "isEnabled": true, "textBody": "Secret" } } });
    hers.call("VacationResponse/set", away).await;

    // Chez Jean : comme un identifiant inconnu, partout
    let read = his
        .call("SieveScript/get", json!({ "ids": [&id, "inconnu"] }))
        .await;
    assert_eq!(read["list"], json!([]));
    assert_eq!(his.text(&script["blobId"]).await, None);
    let mine = his.script("discard;").await;
    let set = json!({
        "create": { "V": { "blobId": script["blobId"] }, "U": { "blobId": blob } },
        "update": { &id: { "blobId": mine } }, "destroy": ["inconnu"]
    });
    let set = his.call("SieveScript/set", set).await;
    for refused in ["V", "U"] {
        assert_eq!(
            set["notCreated"][refused]["type"], "invalidProperties",
            "{set}"
        );
    }
    assert_eq!(set["notUpdated"][&id], set["notDestroyed"]["inconnu"]);
    let set = his
        .call("SieveScript/set", json!({ "destroy": [&id] }))
        .await;
    assert_eq!(set["notDestroyed"][&id]["type"], "notFound");
    let set = json!({ "onSuccessActivateScript": &id });
    assert_eq!(
        his.call("SieveScript/set", set).await["updated"],
        Value::Null
    );
    let reply = his
        .call(
            "SieveScript/validate",
            json!({ "blobId": script["blobId"] }),
        )
        .await;
    assert_eq!(reply["type"], "invalidArguments");
    assert_eq!(his.vacation().await["textBody"], Value::Null);
    assert_eq!(hers.scripts().await, json!([["secret", true]]));
    let list = marie
        .store
        .sieve_script_list(SieveScriptListParams::default());
    assert_eq!(list.await.unwrap().items.len(), 1);

    // Nœud sans filtres : rien d'annoncé, rien de servi
    let bare = Jmap::open_with(&bench, &jean, false).await;
    let session = bare.session().to_string();
    assert!(!session.contains("jmap:sieve") && !session.contains("vacationresponse"));
}

/// Suite tirée au hasard d'écritures par JMAP et ManageSieve : un script actif au plus, absence
/// jamais changée par un script ni l'inverse, état avancé seulement par ce qui change.
#[tokio::test]
async fn scripts_and_absence_never_change_each_other() {
    let bench = bench().await;
    let (jean, _) = persons(&bench).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let blobs = [jmap.script("keep;").await, jmap.script("discard;").await];
    // Clé du script → nom ; script actif ; absence en service
    let mut scripts = BTreeMap::<String, String>::new();
    let (mut active, mut away) = (None::<String>, false);
    let mut seed = 0x2026_1230_u64;
    let mut draw = |bound: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % bound
    };
    for step in 0..80 {
        let states = (
            jmap.state("SieveScript").await,
            jmap.state("VacationResponse").await,
        );
        let operation = draw(9);
        let rank = draw(scripts.len().max(1) as u64) as usize;
        let one = scripts.keys().nth(rank).cloned();
        let name = format!("s{step}");
        let record = |key: &String| format!("mail_sieve_script:{key}");
        // Le script visé change ; l'absence change
        let (mut script_moved, mut absence_moved) = (true, false);
        match (operation, one) {
            (0, _) if scripts.len() < 8 => {
                let set = json!({ "create": { "k": { "name": name, "blobId": blobs[0] } } });
                let made = jmap.call("SieveScript/set", set).await;
                let id = made["created"]["k"]["id"].as_str().expect("créé");
                scripts.insert(id.to_owned(), name);
            }
            (1, _) if scripts.len() < 8 => {
                let made = put(&jean, &name, "stop;").await;
                let key = made
                    .split_once(':')
                    .unwrap()
                    .1
                    .trim_matches(['`', '⟨', '⟩']);
                scripts.insert(key.to_owned(), name);
            }
            (2, Some(id)) => {
                let set = json!({ "onSuccessActivateScript": id });
                jmap.call("SieveScript/set", set).await;
                script_moved = active.as_ref() != Some(&id);
                active = Some(id);
            }
            (3, Some(id)) => {
                activate(&jean, Some(record(&id))).await;
                script_moved = active.as_ref() != Some(&id);
                active = Some(id);
            }
            (4, Some(id)) => {
                let set = json!({ "update": { &id: { "name": name } } });
                jmap.call("SieveScript/set", set).await;
                scripts.insert(id, name);
            }
            (5, Some(id)) => {
                let params = SieveRenameParams {
                    script: record(&id),
                    name: name.clone(),
                };
                jean.store
                    .sieve_script_rename(params)
                    .await
                    .expect("renommé");
                scripts.insert(id, name);
            }
            (6, Some(id)) => {
                let set = jmap
                    .call("SieveScript/set", json!({ "destroy": [id] }))
                    .await;
                script_moved = active.as_ref() != Some(&id);
                if script_moved {
                    scripts.remove(&id);
                } else {
                    assert_eq!(set["notDestroyed"][&id]["type"], "sieveIsActive");
                }
            }
            (7, _) => {
                script_moved = active.take().is_some();
                match draw(2) {
                    0 => activate(&jean, None).await,
                    _ => {
                        let set = json!({ "onSuccessDeactivateScript": true });
                        jmap.call("SieveScript/set", set).await;
                    }
                }
            }
            _ => {
                (script_moved, absence_moved, away) = (false, true, !away);
                let set = json!({ "update": { "singleton": { "isEnabled": away } } });
                jmap.call("VacationResponse/set", set).await;
            }
        }
        let read = jmap.call("SieveScript/get", json!({})).await;
        let read: BTreeMap<_, _> = read["list"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| {
                (
                    one["id"].as_str().unwrap().to_owned(),
                    (one["name"].clone(), one["isActive"].clone()),
                )
            })
            .collect();
        let expected: BTreeMap<_, _> = scripts
            .iter()
            .map(|(id, name)| {
                (
                    id.clone(),
                    (json!(name), json!(active.as_ref() == Some(id))),
                )
            })
            .collect();
        assert_eq!(read, expected, "étape {step}, écriture {operation}");
        assert_eq!(jmap.vacation().await["isEnabled"], away, "étape {step}");
        let now = (
            jmap.state("SieveScript").await,
            jmap.state("VacationResponse").await,
        );
        assert_eq!(
            now.0 != states.0,
            script_moved,
            "étape {step}, écriture {operation}"
        );
        assert_eq!(
            now.1 != states.1,
            absence_moved,
            "étape {step}, écriture {operation}"
        );
    }
}
