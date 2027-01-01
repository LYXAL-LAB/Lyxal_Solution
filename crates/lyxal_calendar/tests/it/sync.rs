// SPDX-License-Identifier: AGPL-3.0-only

//! Changements d'un compte : clients qui n'appliquent que les réponses, comparés à une lecture entière.

use crate::support::{bench, event, Bench, Person};
use lyxal_calendar::{
    models::{
        Account, AccountChanges, AccountChangesParams, AccountDetailsParams, AccountListParams,
        CalendarDetails, CalendarMark, EventRef, PersonRef,
    },
    CalendarStore,
};
use lyxal_surreal::LyxalSurrealCall;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{SystemTime, UNIX_EPOCH},
};
use surrealdb::types::{RecordId, SurrealValue, Value};

const BOOKS: [&str; 4] = ["agenda", "b", "c", "d"];
const NAMES: u64 = 5;
const STEPS: usize = 220;

/// Suite tirée d'une graine (xorshift).
struct Dice(u64);

impl Dice {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }

    fn place(&mut self, books: usize) -> (&'static str, String) {
        let book = BOOKS[self.below(books as u64) as usize];
        (book, format!("n{}.ics", self.below(NAMES)))
    }
}

/// Ce qu'une lecture entière donne d'un événement à marie : agenda, numéro et celui de ses valeurs.
#[derive(Clone, PartialEq, Eq, Debug, SurrealValue)]
struct Seen {
    id: RecordId,
    instance: Option<String>,
    personal: Option<i64>,
    collection: RecordId,
    seq: i64,
}

async fn everything(bench: &Bench) -> BTreeMap<String, Seen> {
    let rows: Vec<Seen> = bench
        .values(
            "RETURN array::flatten((SELECT id, collection, seq, instances, (SELECT VALUE seq FROM ONLY calendar_personal WHERE object = $parent.id LIMIT 1) AS personal
                 FROM calendar_object WHERE component = 'VEVENT' AND privacy != 'secret')
                 .map(|$row| ($row.instances ?? [{ key: NONE }]).map(|$one| {
                     id: $row.id, collection: $row.collection, seq: $row.seq, personal: $row.personal, instance: $one.key
                 })))",
        )
        .await;
    let keyed = rows.into_iter().map(|row| {
        let id = EventRef {
            id: row.id.clone(),
            instance: row.instance.clone(),
        };
        (format!("{id:?}"), row)
    });
    keyed.collect()
}

struct Client {
    limit: i64,
    /// Numéro reçu et numéro de départ, par agenda.
    marks: BTreeMap<String, CalendarMark>,
    personal: i64,
    held: BTreeMap<String, Seen>,
    /// Au milieu d'une suite de pages.
    paging: bool,
    reloads: usize,
}

impl Client {
    fn new(limit: i64) -> Self {
        Self {
            limit,
            marks: BTreeMap::new(),
            personal: 0,
            held: BTreeMap::new(),
            paging: false,
            reloads: 0,
        }
    }

    /// Une page ; faux quand le client est à jour.
    async fn step(&mut self, bench: &Bench, store: &CalendarStore, seed: u64) -> bool {
        let person = PersonRef {
            identity: "auth_identity:marie".into(),
            tenant: "auth_organization:alpha".into(),
        };
        let params = AccountListParams {
            person: Some(person.clone()),
        };
        let accounts = store.account_list(params).await.unwrap();
        let personal = accounts[0].personal_seq;
        let books = accounts.into_iter().flat_map(|account| account.calendars);
        let (mut known, mut initial, mut seqs) = (Vec::new(), Vec::new(), BTreeMap::new());
        for book in books {
            let key = format!("{:?}", book.id);
            match self.marks.get(&key) {
                Some(mark) => known.push(mark.clone()),
                None => initial.push(book.id.clone()),
            }
            seqs.insert(key, (book.id, book.seq));
        }
        let params = AccountChangesParams {
            calendars: known,
            initial,
            personal: Some(self.personal),
            limit: Some(self.limit),
            person: Some(person),
        };
        let answer = match store.account_changes(params).await {
            Ok(answer) => answer,
            Err(error) => {
                assert!(
                    error.is_business_code("CALENDAR_SYNC_TOKEN_EXPIRED"),
                    "graine {seed} : {error}"
                );
                // Tout relire : l'état est celui de la liste, prise juste avant
                self.held = everything(bench).await;
                self.personal = personal;
                self.marks = seqs
                    .into_iter()
                    .map(|(key, (id, seq))| {
                        let mark = CalendarMark {
                            id,
                            since: seq,
                            base: seq,
                        };
                        (key, mark)
                    })
                    .collect();
                self.paging = false;
                self.reloads += 1;
                return false;
            }
        };
        for (key, (id, _)) in seqs {
            self.marks.entry(key).or_insert(CalendarMark {
                id,
                since: 0,
                base: 0,
            });
        }
        let lists = [&answer.created, &answer.updated, &answer.destroyed];
        let all: BTreeSet<String> = lists
            .iter()
            .flat_map(|list| list.iter())
            .map(|id| format!("{id:?}"))
            .collect();
        let count: usize = lists.iter().map(|list| list.len()).sum();
        assert_eq!(all.len(), count, "graine {seed} : dit deux fois");
        let now = everything(bench).await;
        for (list, new) in [(&answer.created, true), (&answer.updated, false)] {
            for id in list {
                let key = format!("{id:?}");
                let held = self.held.contains_key(&key);
                // Dans une suite de pages, un événement déjà reçu peut être dit créé de nouveau
                assert!(
                    held != new || self.paging,
                    "graine {seed} : {key}, créé : {new}"
                );
                self.held.insert(key.clone(), now[&key].clone());
            }
        }
        for id in &answer.destroyed {
            let gone = self.held.remove(&format!("{id:?}"));
            // Arrivé puis parti pendant une suite de pages : permis par la RFC 8620 §5.2
            assert!(
                gone.is_some() || self.paging,
                "graine {seed} : {id:?} jamais reçu"
            );
        }
        for reached in answer.reached {
            let mark = self.marks.get_mut(&format!("{:?}", reached.id)).unwrap();
            assert!(reached.seq > mark.since, "graine {seed} : sur place");
            mark.since = reached.seq;
        }
        assert!(answer.personal >= self.personal, "graine {seed}");
        self.personal = answer.personal;
        if !answer.more {
            for mark in self.marks.values_mut() {
                mark.base = mark.since;
            }
        }
        self.paging = answer.more;
        answer.more
    }
}

/// Écriture au hasard ; vrai si elle a eu lieu.
async fn write(bench: &Bench, jean: &Person, dice: &mut Dice, books: usize, rank: usize) -> bool {
    let (book, name) = dice.place(books);
    let address = format!("{book}/{name}");
    if dice.below(5) == 0 {
        return note(bench, dice).await;
    }
    let reply = match dice.below(10) {
        0..=4 => {
            // Même objet modifié, ou un nouveau à une adresse libre
            let query = format!(
                "SELECT VALUE uid FROM calendar_object WHERE name = '{name}' AND collection = (SELECT VALUE collection FROM ONLY calendar_view WHERE key = '{book}' AND identity = auth_identity:jean LIMIT 1)"
            );
            let uids: Vec<String> = bench.values(&query).await;
            let uid = uids.into_iter().next();
            let uid = uid.unwrap_or_else(|| format!("u{rank}"));
            let mut text = event(&uid, &format!("N{rank}"));
            // Dates sans leur série, une à trois
            if dice.below(4) == 0 {
                let (start, end) = (text.find("BEGIN:VEVENT"), text.find("END:VCALENDAR"));
                let one = text[start.unwrap()..end.unwrap()].to_string();
                let first = dice.below(4);
                let dates = first..=first + dice.below(3);
                let dates = dates.map(|day| {
                    let date = format!("RECURRENCE-ID:2027011{day}T090000Z\r\nSUMMARY");
                    one.replace("SUMMARY", &date)
                });
                text = text.replace(&one, &dates.collect::<String>());
            }
            // Secret : marie n'en apprend rien
            if dice.below(4) == 0 {
                text = text.replace("SUMMARY", "CLASS:CONFIDENTIAL\r\nSUMMARY");
            }
            // Tâche : le client n'en sait rien, même si c'était un événement
            if dice.below(4) == 0 {
                text = text.replace("VEVENT", "VTODO").replace("DTEND", "DUE");
            }
            jean.put(&address, &text).await
        }
        5 | 6 => jean.send("DELETE", &address, &[], "").await,
        7 => {
            // Supprimé, et le nom repris aussitôt par un autre
            jean.send("DELETE", &address, &[], "").await;
            jean.put(&address, &event(&format!("u{rank}"), "Repris"))
                .await
        }
        _ => {
            let (other, target) = dice.place(books);
            let to = jean.destination(&format!("{other}/{target}"));
            let headers = [("destination", to.as_str()), ("overwrite", "T")];
            jean.send("MOVE", &address, &headers, "").await
        }
    };
    (200..300).contains(&reply.status)
}

/// Valeurs de marie sur un événement tiré au sort.
async fn note(bench: &Bench, dice: &mut Dice) -> bool {
    let ids: Vec<RecordId> = bench
        .values("SELECT VALUE id FROM calendar_object WHERE component = 'VEVENT' AND privacy = 'public'")
        .await;
    if ids.is_empty() {
        return false;
    }
    let id = &ids[dice.below(ids.len() as u64) as usize];
    let query = "LET $kept = (SELECT id, seq FROM ONLY calendar_personal WHERE object = $id LIMIT 1);
        LET $done = fn::calendar_personal_set({ object: <string> $id, values: { personal: <string> ($kept.id ?? type::record('calendar_personal', rand::string(20))), expected: $kept.seq, size: 10,
            content: <bytes> 'x', sealed_key: 'enc:v2:cle-a:QUJD' }, person: { identity: 'auth_identity:marie', tenant: 'auth_organization:alpha' } });
        RETURN $done.error.code ?? 'ok';";
    let answer = bench.client.query(query).bind(("id", id.clone()));
    let said: Option<String> = answer.await.unwrap().take(2).unwrap();
    assert_eq!(said.as_deref(), Some("ok"));
    true
}

async fn run(seed: u64) {
    println!("graine {seed}");
    let bench = bench().await;
    let jean = bench.person("jean").await;
    bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let grant = "RELATE auth_identity:marie->calendar_access->(SELECT VALUE id FROM calendar_collection WHERE owner = auth_identity:jean AND id NOT IN (SELECT VALUE out FROM calendar_access)) CONTENT { tenant: auth_organization:alpha, level: 'read', name: 'x' };";
    let store = CalendarStore::new(bench.client.clone());
    let mut dice = Dice(seed | 1);
    let mut clients = [1, 3, 500].map(Client::new);
    let (mut books, mut written) = (1, 0);
    bench.run(grant).await;
    for rank in 0..STEPS {
        // Un agenda de plus, au milieu de tout
        if rank % 40 == 20 && books < BOOKS.len() {
            let made = jean
                .send(
                    "MKCALENDAR",
                    &format!("{}/", BOOKS[books]),
                    &[("content-type", "application/xml")],
                    BOOK,
                )
                .await;
            assert_eq!(made.status, 201, "{}", made.body);
            bench.run(grant).await;
            books += 1;
        }
        // Suppressions oubliées
        if rank % 100 == 90 {
            bench
                .run(
                    "LET $old = (SELECT * OMIT id FROM calendar_tombstone);
                     DELETE calendar_tombstone;
                     FOR $row IN $old { CREATE calendar_tombstone CONTENT object::extend($row, { created_at: time::now() - 100d }); };
                     fn::calendar_purge({ step: 'tombstones' });",
                )
                .await;
        }
        written += usize::from(write(&bench, &jean, &mut dice, books, rank).await);
        for client in &mut clients {
            if dice.below(3) == 0 {
                client.step(&bench, &store, seed).await;
            }
        }
        if rank % 20 == 19 {
            let truth = everything(&bench).await;
            for client in &mut clients {
                while client.step(&bench, &store, seed).await {}
                assert_eq!(client.held, truth, "graine {seed}, page {}", client.limit);
            }
        }
    }
    assert!(
        written > STEPS / 3,
        "graine {seed} : {written} écritures seulement"
    );
    let reloads: Vec<usize> = clients.iter().map(|client| client.reloads).collect();
    println!("graine {seed} : {written} écritures, relectures {reloads:?}");
}

const BOOK: &str = r#"<C:mkcalendar xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:caldav"><D:set><D:prop><D:displayname>Autre</D:displayname></D:prop></D:set></C:mkcalendar>"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clients_that_only_apply_the_answers_end_with_everything() {
    let drawn = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let drawn = drawn.as_nanos() as u64;
    let given = std::env::var("LYXAL_SEED").ok();
    let seeds = match given.and_then(|seed| seed.parse().ok()) {
        Some(seed) => vec![seed],
        // La première : un numéro à plusieurs dates coupé par la place d'une page de trois
        None => vec![1_798_744_153_555_236_869, drawn],
    };
    for seed in seeds {
        run(seed).await;
    }
}

/// Rang et description d'un agenda.
#[derive(SurrealValue)]
struct Ranked {
    calendar: String,
    sort_order: i64,
    description: String,
}

/// Une réponse, telle quelle et par sa structure Rust : les mêmes champs, donc aucun de perdu.
async fn same<P: SurrealValue + Clone + Send + 'static, T: SurrealValue + Send + 'static>(
    store: &CalendarStore,
    name: &'static str,
    params: P,
) -> T {
    let raw: Value = store.call_fn(name, params.clone()).await.unwrap();
    let typed: T = store.call_fn(name, params).await.unwrap();
    let typed = typed.into_value();
    assert_eq!(filled(raw), filled(typed.clone()), "{name}");
    T::from_value(typed).unwrap()
}

/// Sans les champs absents, que la structure rend `NONE`.
fn filled(value: Value) -> Value {
    match value {
        Value::Array(items) => {
            let items: Vec<Value> = items.into_iter().map(filled).collect();
            items.into_value()
        }
        Value::Object(fields) => {
            let fields = fields
                .into_iter()
                .filter(|(_, value)| *value != Value::None);
            let fields: BTreeMap<String, Value> =
                fields.map(|(name, value)| (name, filled(value))).collect();
            fields.into_value()
        }
        value => value,
    }
}

#[tokio::test]
async fn every_field_of_an_answer_is_read() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.put("agenda/a.ics", &event("a", "Point")).await;
    let params = Ranked {
        calendar: "agenda".into(),
        sort_order: 7,
        description: "Équipe".into(),
    };
    let _: Value = jean
        .calendars
        .call_fn("calendar_collection_update", params)
        .await
        .unwrap();

    let host = CalendarStore::new(bench.client.clone());
    let person = Some(PersonRef {
        identity: "auth_identity:jean".into(),
        tenant: "auth_organization:alpha".into(),
    });
    let params = AccountListParams {
        person: person.clone(),
    };
    let accounts: Vec<Account> = same(&host, "calendar_account_list", params).await;
    let first = &accounts[0].calendars[0];
    assert_eq!(first.sort_order, Some(7));

    let params = AccountDetailsParams {
        calendars: vec![first.id.clone()],
        person: person.clone(),
    };
    let details: Vec<CalendarDetails> = same(&host, "calendar_account_details", params).await;
    assert_eq!(details[0].description.as_deref(), Some("Équipe"));

    let params = AccountChangesParams {
        initial: vec![first.id.clone()],
        person,
        ..Default::default()
    };
    let changes: AccountChanges = same(&host, "calendar_account_changes", params).await;
    assert_eq!((changes.created.len(), changes.reached.len()), (1, 1));
}
