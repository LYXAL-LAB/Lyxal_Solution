// SPDX-License-Identifier: AGPL-3.0-only

//! Synchronisation par JMAP : logiciels qui n'appliquent que les réponses, à plusieurs tailles de
//! page, pendant que d'autres écrivent par CardDAV et que des partages s'ouvrent et se ferment ; l'un
//! écrit aussi, et passe à l'état que son écriture lui rend.

use crate::{
    jmap::{grant, kind, revoke, Jmap},
    support::{bench, Person},
    sync::{write, Dice, BOOK, BOOKS},
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{SystemTime, UNIX_EPOCH},
};

const STEPS: usize = 160;

/// Objets d'un type gardés par un logiciel de Marie pour le compte de Jean.
struct Kept {
    kind: &'static str,
    max: u64,
    state: Option<String>,
    held: BTreeMap<String, Value>,
    reloads: usize,
}

impl Kept {
    fn new(kind: &'static str, max: u64) -> Self {
        Self {
            kind,
            max,
            state: None,
            held: BTreeMap::new(),
            reloads: 0,
        }
    }

    /// Une page de changements et ses objets ; faux quand le logiciel est à jour.
    async fn step(&mut self, jmap: &Jmap, marie: &Person, seed: u64) -> bool {
        let Some(state) = self.state.clone() else {
            self.reload(jmap, marie).await;
            return false;
        };
        let ids = |path: &str| json!({ "resultOf": "0", "name": format!("{}/changes", self.kind), "path": path });
        let get = format!("{}/get", self.kind);
        let calls = json!([
            [format!("{}/changes", self.kind), { "accountId": "jean", "sinceState": state, "maxChanges": self.max }, "0"],
            [get, { "accountId": "jean", "#ids": ids("/created") }, "1"],
            [get, { "accountId": "jean", "#ids": ids("/updated") }, "2"],
        ]);
        let answers = jmap.calls(marie, calls).await;
        let changes = &answers[0].1;
        match kind(changes) {
            "" => {}
            "cannotCalculateChanges" => {
                self.reload(jmap, marie).await;
                self.reloads += 1;
                return false;
            }
            // Plus rien de partagé : le compte n'existe plus
            "accountNotFound" => {
                self.held.clear();
                self.state = None;
                return false;
            }
            other => panic!("graine {seed} : {other}"),
        }
        let list =
            |name: &str| -> Vec<String> { serde_json::from_value(changes[name].clone()).unwrap() };
        let all = [list("created"), list("updated"), list("destroyed")].concat();
        assert!(all.len() as u64 <= self.max, "graine {seed}");
        let once: BTreeSet<&String> = all.iter().collect();
        assert_eq!(once.len(), all.len(), "graine {seed} : dit deux fois");
        for answer in &answers[1..] {
            assert_eq!(answer.1["notFound"], json!([]), "graine {seed}");
            self.hold(&answer.1);
        }
        for id in list("destroyed") {
            self.held.remove(&id);
        }
        let more = changes["hasMoreChanges"] == true;
        let new = changes["newState"].as_str().unwrap();
        assert!(!more || new != state, "graine {seed} : sur place");
        self.state = Some(new.to_string());
        more
    }

    fn hold(&mut self, read: &Value) {
        for object in read["list"].as_array().unwrap() {
            let id = object["id"].as_str().unwrap().to_string();
            self.held.insert(id, object.clone());
        }
    }

    async fn reload(&mut self, jmap: &Jmap, marie: &Person) {
        self.held.clear();
        let all = json!({ "accountId": "jean", "ids": null });
        let read = jmap.call(marie, &format!("{}/get", self.kind), all).await;
        self.state = read["state"].as_str().map(str::to_string);
        if self.state.is_some() {
            self.hold(&read);
        }
    }
}

/// Jean écrit en JMAP, puis ne relit que ce qu'il a touché quand l'état d'avant est le sien.
async fn write_by_jmap(
    own: &mut Kept,
    jmap: &Jmap,
    jean: &Person,
    dice: &mut Dice,
    rank: usize,
) -> bool {
    let read = jmap.call(
        jean,
        "AddressBook/get",
        json!({ "accountId": "jean", "ids": null }),
    );
    let books: Vec<String> = read.await["list"]
        .as_array()
        .unwrap()
        .iter()
        .map(|book| book["id"].as_str().unwrap().to_string())
        .collect();
    let mut draw = || json!({ (&books[dice.below(books.len() as u64) as usize]): true });
    let (made, to) = (draw(), draw());
    let ids: Vec<&String> = own.held.keys().collect();
    let pick = (!ids.is_empty()).then(|| ids[dice.below(ids.len() as u64) as usize].clone());
    let mut arguments = json!({ "accountId": "jean" });
    let name = json!({ "full": format!("Écrite {rank}") });
    match (dice.below(5), pick) {
        (0, _) | (_, None) => {
            let uid = format!("jmap-{}", dice.below(4));
            arguments["create"] = json!({
                "a": { "addressBookIds": made, "uid": uid, "name": name },
                "b": { "addressBookIds": to, "name": name },
            });
        }
        (1, Some(id)) => arguments["update"] = json!({ (id): { "addressBookIds": to } }),
        (2, Some(id)) => arguments["destroy"] = json!([id]),
        (_, Some(id)) => {
            arguments["update"] = json!({ (id): { "addressBookIds": to, "name": name } });
        }
    }
    let exact = dice.below(2) == 0 && own.state.is_some();
    if exact {
        arguments["ifInState"] = json!(own.state);
    }
    let done = jmap.call(jean, "ContactCard/set", arguments).await;
    if kind(&done) == "stateMismatch" && exact {
        return false;
    }
    assert!(done["newState"].is_string(), "{done}");
    let follows = done["oldState"] == json!(own.state);
    assert!(follows || !exact, "{done}");
    if done["oldState"] == done["newState"] || !follows {
        return done["oldState"] != done["newState"];
    }
    let keys = |name: &str| -> Vec<String> {
        let all = done[name].as_object().into_iter().flatten();
        all.map(|(key, one)| one["id"].as_str().unwrap_or(key).to_string())
            .collect()
    };
    let touched = [keys("created"), keys("updated")].concat();
    let ids = json!({ "accountId": "jean", "ids": touched });
    own.hold(&jmap.call(jean, "ContactCard/get", ids).await);
    for id in done["destroyed"].as_array().into_iter().flatten() {
        own.held.remove(id.as_str().unwrap());
    }
    own.state = done["newState"].as_str().map(str::to_string);
    true
}

async fn run(seed: u64) {
    println!("graine {seed}");
    let bench = bench().await;
    let jmap = Jmap::new(&bench);
    let (jean, marie) = (bench.person("jean").await, bench.person("marie").await);
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let mut dice = Dice(seed | 1);
    let mut clients: Vec<Kept> = [1, 3, 500]
        .into_iter()
        .flat_map(|max| ["ContactCard", "AddressBook"].map(|kind| Kept::new(kind, max)))
        .collect();
    let (mut books, mut written, mut shared) = (1, 0, BTreeSet::new());
    let (mut own, mut by_jmap) = (Kept::new("ContactCard", 7), 0);
    for rank in 0..STEPS {
        if rank % 30 == 15 && books < BOOKS.len() {
            let headers = [("content-type", "application/xml")];
            let address = format!("{}/", BOOKS[books]);
            assert_eq!(
                jean.send("MKCOL", &address, &headers, BOOK).await.status,
                201
            );
            books += 1;
        }
        if rank % 12 == 0 {
            let book = BOOKS[dice.below(books as u64) as usize];
            if shared.remove(book) {
                revoke(&jean, book).await;
            } else {
                grant(&jean, book).await;
                shared.insert(book);
            }
        }
        written += usize::from(write(&bench, &jean, &mut dice, books, rank).await);
        if dice.below(3) == 0 {
            by_jmap += usize::from(write_by_jmap(&mut own, &jmap, &jean, &mut dice, rank).await);
        }
        if dice.below(3) == 0 {
            while own.step(&jmap, &jean, seed).await {}
        }
        for client in &mut clients {
            if dice.below(4) == 0 {
                client.step(&jmap, &marie, seed).await;
            }
        }
        if rank % 20 == 19 {
            let rows: Vec<String> = bench
                .values("SELECT VALUE record::id(id) FROM contacts_card WHERE book IN (SELECT VALUE out FROM contacts_access WHERE in = auth_identity:marie)")
                .await;
            while own.step(&jmap, &jean, seed).await {}
            let mut fresh = Kept::new("ContactCard", 1);
            fresh.reload(&jmap, &jean).await;
            assert_eq!(own.held, fresh.held, "graine {seed}, celui qui écrit");
            let truth: BTreeSet<&str> = rows.iter().map(String::as_str).collect();
            for client in &mut clients {
                let mut steps = 0;
                while client.step(&jmap, &marie, seed).await {
                    steps += 1;
                    assert!(steps < 500, "graine {seed} : suite sans fin");
                }
                let mut fresh = Kept::new(client.kind, 1);
                fresh.reload(&jmap, &marie).await;
                assert_eq!(
                    client.held, fresh.held,
                    "graine {seed}, page {}",
                    client.max
                );
                if client.kind == "ContactCard" {
                    let held: BTreeSet<&str> = client.held.keys().map(String::as_str).collect();
                    assert_eq!(held, truth, "graine {seed}");
                }
            }
        }
    }
    assert!(bench.weights_hold().await > 0, "graine {seed}");
    assert!(written > STEPS / 3, "graine {seed} : {written} écritures");
    assert!(
        by_jmap > STEPS / 20,
        "graine {seed} : {by_jmap} écritures en JMAP"
    );
    let reloads: Vec<usize> = clients.iter().map(|client| client.reloads).collect();
    println!("graine {seed} : {written} écritures et {by_jmap} en JMAP, relectures {reloads:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clients_that_only_apply_the_answers_end_with_everything() {
    let drawn = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let given = std::env::var("LYXAL_SEED").ok();
    let seeds = match given.and_then(|seed| seed.parse().ok()) {
        Some(seed) => vec![seed],
        None => vec![7, drawn.as_nanos() as u64],
    };
    for seed in seeds {
        run(seed).await;
    }
}
