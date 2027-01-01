// SPDX-License-Identifier: AGPL-3.0-only

//! Changements d'un compte : clients qui n'appliquent que les réponses, comparés à une lecture entière.

use crate::support::{bench, card, Bench, Person};
use lyxal_contacts::{
    models::{
        Account, AccountChanges, AccountChangesParams, AccountDetailsParams, AccountListParams,
        BookDetails, BookMark, PersonRef,
    },
    ContactsStore,
};
use lyxal_surreal::LyxalSurrealCall;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{SystemTime, UNIX_EPOCH},
};
use surrealdb::types::{RecordId, SurrealValue, Value};

pub const BOOKS: [&str; 4] = ["contacts", "b", "c", "d"];
const NAMES: u64 = 5;
const STEPS: usize = 220;

/// Suite tirée d'une graine (xorshift).
pub struct Dice(pub u64);

impl Dice {
    pub fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }

    fn place(&mut self, books: usize) -> (&'static str, String) {
        let book = BOOKS[self.below(books as u64) as usize];
        (book, format!("n{}.vcf", self.below(NAMES)))
    }
}

/// Ce qu'une lecture entière donne d'un contact : carnet et numéro.
#[derive(Clone, PartialEq, Eq, Debug, SurrealValue)]
struct Seen {
    id: RecordId,
    book: RecordId,
    seq: i64,
}

async fn everything(bench: &Bench) -> BTreeMap<String, Seen> {
    let rows: Vec<Seen> = bench
        .values("SELECT id, book, seq FROM contacts_card")
        .await;
    let keyed = rows.into_iter().map(|row| (format!("{:?}", row.id), row));
    keyed.collect()
}

struct Client {
    limit: i64,
    /// Numéro reçu et numéro de départ, par carnet.
    marks: BTreeMap<String, BookMark>,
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
            held: BTreeMap::new(),
            paging: false,
            reloads: 0,
        }
    }

    /// Une page ; faux quand le client est à jour.
    async fn step(&mut self, bench: &Bench, store: &ContactsStore, seed: u64) -> bool {
        let person = PersonRef {
            identity: "auth_identity:marie".into(),
            tenant: "auth_organization:alpha".into(),
        };
        let params = AccountListParams {
            person: Some(person.clone()),
        };
        let accounts = store.account_list(params).await.unwrap();
        let books = accounts.into_iter().flat_map(|account| account.books);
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
            books: known,
            initial,
            limit: Some(self.limit),
            person: Some(person),
        };
        let answer = match store.account_changes(params).await {
            Ok(answer) => answer,
            Err(error) => {
                assert!(
                    error.is_business_code("CONTACTS_SYNC_TOKEN_EXPIRED"),
                    "graine {seed} : {error}"
                );
                // Tout relire : l'état est celui de la liste, prise juste avant
                self.held = everything(bench).await;
                self.marks = seqs
                    .into_iter()
                    .map(|(key, (id, seq))| {
                        let mark = BookMark {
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
            self.marks.entry(key).or_insert(BookMark {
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
                // Dans une suite de pages, un contact déjà reçu peut être dit créé de nouveau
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
pub async fn write(
    bench: &Bench,
    jean: &Person,
    dice: &mut Dice,
    books: usize,
    rank: usize,
) -> bool {
    let (book, name) = dice.place(books);
    let address = format!("{book}/{name}");
    let reply = match dice.below(10) {
        0..=4 => {
            // Même contact modifié, ou un nouveau à une adresse libre
            let query = format!(
                "SELECT VALUE uid FROM contacts_card WHERE name = '{name}' AND book = (SELECT VALUE book FROM ONLY contacts_view WHERE key = '{book}' AND identity = auth_identity:jean LIMIT 1)"
            );
            let uids: Vec<String> = bench.values(&query).await;
            let uid = uids.into_iter().next();
            let uid = uid.unwrap_or_else(|| format!("u{rank}"));
            jean.put(&address, &card(&uid, &format!("N{rank}"))).await
        }
        5 | 6 => jean.send("DELETE", &address, &[], "").await,
        7 => {
            // Supprimé, et le nom repris aussitôt par un autre
            jean.send("DELETE", &address, &[], "").await;
            jean.put(&address, &card(&format!("u{rank}"), "Repris"))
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

async fn run(seed: u64) {
    println!("graine {seed}");
    let bench = bench().await;
    let jean = bench.person("jean").await;
    bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let grant = "RELATE auth_identity:marie->contacts_access->(SELECT VALUE id FROM contacts_book WHERE owner = auth_identity:jean AND id NOT IN (SELECT VALUE out FROM contacts_access)) CONTENT { tenant: auth_organization:alpha, level: 'read', name: 'x' };";
    let store = ContactsStore::new(bench.client.clone());
    let mut dice = Dice(seed | 1);
    let mut clients = [1, 3, 500].map(Client::new);
    let (mut books, mut written) = (1, 0);
    bench.run(grant).await;
    for rank in 0..STEPS {
        // Un carnet de plus, au milieu de tout
        if rank % 40 == 20 && books < BOOKS.len() {
            let made = jean
                .send(
                    "MKCOL",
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
                    "LET $old = (SELECT * OMIT id FROM contacts_tombstone);
                     DELETE contacts_tombstone;
                     FOR $row IN $old { CREATE contacts_tombstone CONTENT object::extend($row, { created_at: time::now() - 100d }); };
                     fn::contacts_purge({ step: 'tombstones' });",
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

pub const BOOK: &str = r#"<D:mkcol xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:carddav"><D:set><D:prop><D:resourcetype><D:collection/><C:addressbook/></D:resourcetype><D:displayname>Autre</D:displayname></D:prop></D:set></D:mkcol>"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clients_that_only_apply_the_answers_end_with_everything() {
    let drawn = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let drawn = drawn.as_nanos() as u64;
    let given = std::env::var("LYXAL_SEED").ok();
    let seeds = match given.and_then(|seed| seed.parse().ok()) {
        Some(seed) => vec![seed],
        None => vec![7, drawn],
    };
    for seed in seeds {
        run(seed).await;
    }
}

/// Rang et description d'un carnet.
#[derive(SurrealValue)]
struct Ranked {
    book: String,
    sort_order: i64,
    description: String,
}

/// Une réponse, telle quelle et par sa structure Rust : les mêmes champs, donc aucun de perdu.
async fn same<P: SurrealValue + Clone + Send + 'static, T: SurrealValue + Send + 'static>(
    store: &ContactsStore,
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
    jean.put("contacts/a.vcf", &card("a", "Zoé")).await;
    let params = Ranked {
        book: "contacts".into(),
        sort_order: 7,
        description: "Équipe".into(),
    };
    let _: Value = jean
        .books
        .call_fn("contacts_book_update", params)
        .await
        .unwrap();

    let host = ContactsStore::new(bench.client.clone());
    let person = Some(PersonRef {
        identity: "auth_identity:jean".into(),
        tenant: "auth_organization:alpha".into(),
    });
    let params = AccountListParams {
        person: person.clone(),
    };
    let accounts: Vec<Account> = same(&host, "contacts_account_list", params).await;
    let first = &accounts[0].books[0];
    assert_eq!(first.sort_order, 7);

    let params = AccountDetailsParams {
        books: vec![first.id.clone()],
        person: person.clone(),
    };
    let details: Vec<BookDetails> = same(&host, "contacts_account_details", params).await;
    assert_eq!(details[0].description.as_deref(), Some("Équipe"));

    let params = AccountChangesParams {
        initial: vec![first.id.clone()],
        person,
        ..Default::default()
    };
    let changes: AccountChanges = same(&host, "contacts_account_changes", params).await;
    assert_eq!((changes.created.len(), changes.reached.len()), (1, 1));
}
