// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche : ce qui est jugé en clair, ce qui ouvre un texte, bornes et droits.

use crate::support::{bench, card, Bench, Person};
use lyxal_contacts::{
    models::{AccessGrantParams, AccessLevel, ContactsRecordId},
    search::{
        CardCondition::{self, *},
        CardField, CardFilter, CardOrder, CardSearch, CardSort, ContactsSearch, Room, SearchCounts,
        SearchError, SearchLimit, SearchLimits, Words, FIXED_BYTES,
    },
    ContactsStore,
};
use lyxal_jmap::{
    memory::{MemoryBudget, MemoryClass},
    service::Meter,
};
use serde_json::json;
use std::time::Duration;
use tokio::{
    runtime::{Builder, Runtime},
    sync::mpsc::{self, UnboundedSender},
};

/// Fiches du carnet de Jean : `uid` et lignes.
const CARDS: [(&str, &str); 5] = [
    (
        "zoe",
        "FN:Zoé Martin\r\nN:Martin;Zoé;;;\r\nORG:Atelier Nord;Achats\r\nORG:Voile Club\r\n\
         EMAIL:zoe@exemple.test\r\nTEL:+33 1 02 03 04 05\r\nNICKNAME:Zouzou\r\n\
         CREATED:20200102T030405Z\r\nREV:20210102T030405Z",
    ),
    (
        "paul",
        "FN:Paul Petit\r\nN:Petit;Paul;;;\r\nitem1.EMAIL:paul@exemple.test\r\n\
         item1.X-ABLABEL:Chantier\r\nNOTE:Clé du portail\\, code perdu\r\n\
         CREATED:20220102T030405Z",
    ),
    (
        "org",
        "FN:Alpha Béton\r\nORG:Alpha Béton\r\nKIND:org\r\nADR:;;12 rue du Port;Brest;;29200;France\r\n\
         IMPP:xmpp:alpha@exemple.test",
    ),
    (
        "equipe",
        "FN:Équipe\r\nKIND:group\r\nMEMBER:urn:uuid:zoe\r\nMEMBER:mailto:externe@exemple.test",
    ),
    ("robot", "FN:Robot\r\nKIND:x-robot"),
];

fn text(uid: &str, lines: &str) -> String {
    format!("BEGIN:VCARD\r\nVERSION:4.0\r\nUID:{uid}\r\n{lines}\r\nEND:VCARD\r\n")
}

fn id(table: &str, key: &str) -> ContactsRecordId {
    ContactsRecordId::new(table, key)
}

fn words(field: CardField, text: &str) -> CardCondition {
    Matches(field, Words::parse(text))
}

fn search(bench: &Bench) -> ContactsSearch {
    ContactsSearch::new(
        ContactsStore::new(bench.client.clone()),
        bench.bodies.clone(),
    )
}

/// Compte ce qui est pris, dans une borne.
struct Counted {
    taken: u64,
    most: u64,
}

impl Counted {
    fn free() -> Self {
        Self {
            taken: 0,
            most: u64::MAX,
        }
    }
}

impl Room for Counted {
    fn take(&mut self, bytes: u64) -> Result<(), SearchError> {
        self.taken += bytes;
        let is_held = self.taken <= self.most;
        is_held.then_some(()).ok_or(SearchError::NoRoom)
    }

    fn hand_over(&mut self) -> Self {
        let taken = std::mem::take(&mut self.taken);
        Self { taken, ..*self }
    }

    fn take_back(&mut self, held: Self) {
        self.taken += held.taken;
    }
}

fn asked(name: &str, books: &[ContactsRecordId], filter: CardFilter) -> CardSearch {
    CardSearch {
        identity: id("auth_identity", name),
        tenant: id("auth_organization", "alpha"),
        books: books.to_vec(),
        filter,
        sort: Vec::new(),
    }
}

/// Base, Jean et son carnet rempli.
async fn filled() -> (Bench, Person, ContactsRecordId) {
    let bench = bench().await;
    let jean = crate::import::jean(&bench).await;
    for (uid, lines) in CARDS {
        let name = format!("contacts/{uid}.vcf");
        let reply = jean.put(&name, &text(uid, lines)).await;
        assert_eq!(reply.status, 201, "{uid} {}", reply.body);
    }
    let books = "SELECT VALUE id FROM contacts_book";
    let book = bench.values(books).await.remove(0);
    (bench, jean, book)
}

/// `uid` des fiches trouvées, dans l'ordre, et textes ouverts pour cela.
async fn found(bench: &Bench, asked: CardSearch) -> (Vec<String>, u64) {
    let search = search(bench);
    let room = &mut Counted::free();
    let ids = search.run(asked, room).await.unwrap();
    let mut uids = Vec::new();
    for id in ids {
        let mut answer = bench.client.query("SELECT VALUE uid FROM $id");
        answer = answer.bind(("id", id));
        let uid: Vec<String> = answer.await.unwrap().take(0).unwrap();
        uids.extend(uid);
    }
    let counts = search.counts();
    assert_eq!((counts.done, counts.unreadable), (1, 0));
    (uids, counts.opened)
}

#[tokio::test]
async fn a_text_is_opened_only_when_it_decides() {
    let (bench, _, book) = filled().await;
    let other = id("contacts_book", "autre");
    let at = |date: &str| date.parse().unwrap();
    let all = ["equipe", "org", "paul", "robot", "zoe"];
    use CardField::*;
    for (condition, expected, opened) in [
        (Book(book.clone()), &all[..], 0),
        (Book(other), &[], 0),
        (Uid("zoe".into()), &["zoe"], 0),
        (Uid("urn:uuid:zoe".into()), &["zoe"], 0),
        (Uid("absent".into()), &[], 0),
        (Uid(String::new()), &[], 0),
        (Uid("x".repeat(2_000)), &[], 0),
        (Member("urn:uuid:zoe".into()), &["equipe"], 0),
        (Member("paul".into()), &[], 0),
        (Member("mailto:externe@exemple.test".into()), &["equipe"], 1),
        (Kind("group".into()), &["equipe"], 0),
        (Kind("org".into()), &["org"], 0),
        // Une sorte inconnue est rangée comme une personne
        (Kind("x-robot".into()), &["robot"], 3),
        (CreatedBefore(at("2022-01-02T03:04:05Z")), &["zoe"], 0),
        (CreatedAfter(at("2022-01-02T03:04:05Z")), &["paul"], 0),
        (UpdatedBefore(at("2021-01-02T03:04:06Z")), &["zoe"], 0),
        (UpdatedAfter(at("2021-01-02T03:04:06Z")), &[], 0),
        (words(Name, "ZOE mart"), &["zoe"], 0),
        (words(Name, "equipe"), &["equipe"], 0),
        (words(Given, "paul"), &["paul"], 0),
        (words(Given, "petit"), &[], 0),
        (words(Surname, "petit"), &["paul"], 0),
        // Seules les fiches qui ont une organisation peuvent en avoir une autre
        (words(Organization, "atelier"), &["zoe"], 1),
        (words(Organization, "voile"), &["zoe"], 2),
        (words(Email, "paul@exemple.test"), &["paul"], 0),
        (words(Email, "zoe"), &["zoe"], 1),
        (words(Email, "chantier"), &["paul"], 2),
        (words(Email, "paul@ chantier"), &["paul"], 1),
        (words(Phone, "0203"), &["zoe"], 5),
        (words(Phone, "\"02 03\""), &["zoe"], 5),
        (words(Nickname, "zouz"), &["zoe"], 5),
        (words(Address, "brest 29200"), &["org"], 5),
        (words(OnlineService, "alpha@"), &["org"], 5),
        (words(Note, "\"cle du portail\""), &["paul"], 5),
        (words(Note, "\"portail cle\""), &[], 5),
        (words(Surname2, "martin"), &[], 5),
        // Toute la fiche : ni `uid`, ni membre, ni sorte
        (words(Any, "portail paul"), &["paul"], 5),
        (words(Any, "externe"), &[], 5),
        (words(Any, "x-robot"), &[], 5),
        (words(Any, ""), &all, 0),
    ] {
        let name = format!("{condition:?}");
        let asked = asked(
            "jean",
            std::slice::from_ref(&book),
            CardFilter::Is(condition),
        );
        let (mut uids, count) = found(&bench, asked).await;
        uids.sort();
        assert_eq!(
            (uids.as_slice(), count),
            (
                &expected.iter().map(ToString::to_string).collect::<Vec<_>>()[..],
                opened
            ),
            "{name}"
        );
    }
}

#[tokio::test]
async fn conditions_combine_and_results_are_sorted() {
    let (bench, _, book) = filled().await;
    let books = [book];
    let is = CardFilter::Is;
    let note = || is(words(CardField::Note, "portail"));
    let kind = |kind: &str| is(Kind(kind.into()));
    let all = ["equipe", "org", "paul", "robot", "zoe"];
    for (filter, expected, opened) in [
        (CardFilter::All(vec![]), &all[..], 0),
        (CardFilter::Any(vec![]), &[], 0),
        (CardFilter::None(vec![]), &all, 0),
        // Ce qui est en clair écarte d'abord
        (CardFilter::All(vec![note(), kind("org")]), &[], 1),
        (
            CardFilter::Any(vec![note(), kind("org")]),
            &["org", "paul"],
            4,
        ),
        (
            CardFilter::None(vec![note(), kind("org")]),
            &["equipe", "robot", "zoe"],
            4,
        ),
        (
            CardFilter::All(vec![is(Uid("paul".into())), CardFilter::None(vec![note()])]),
            &[],
            1,
        ),
        (
            CardFilter::Any(vec![is(Uid("paul".into())), kind("org")]),
            &["org", "paul"],
            0,
        ),
    ] {
        let name = format!("{filter:?}");
        let (mut uids, count) = found(&bench, asked("jean", &books, filter)).await;
        uids.sort();
        assert_eq!(
            (uids.join(" "), count),
            (expected.join(" "), opened),
            "{name}"
        );
    }

    let sort = |by, descending| CardSort { by, descending };
    let ends = |uids: Vec<String>| uids[3..].join(" ");
    for (sorts, expected) in [
        (vec![sort(CardOrder::Created, false)], "zoe paul"),
        (vec![sort(CardOrder::Given, false)], "paul zoe"),
        (vec![sort(CardOrder::Surname, false)], "zoe paul"),
        (
            vec![
                sort(CardOrder::Updated, true),
                sort(CardOrder::Surname, true),
            ],
            "",
        ),
    ] {
        let mut asked = asked("jean", &books, CardFilter::All(vec![]));
        asked.sort = sorts;
        let (uids, _) = found(&bench, asked).await;
        match expected {
            "" => assert_eq!(uids[..2].join(" "), "zoe paul"),
            expected => assert_eq!(ends(uids), expected),
        }
    }
}

#[tokio::test]
async fn only_books_the_person_reads_are_searched() {
    let (bench, jean, book) = filled().await;
    bench.person("marie").await;
    bench
        .run("CREATE auth_organization:beta CONTENT { slug: 'beta', name: 'Beta' }; RELATE auth_identity:jean->auth_member_of->auth_organization:beta;")
        .await;
    let books = [book];
    let everything = || CardFilter::Is(words(CardField::Any, "exemple"));
    let refused = |error: SearchError| {
        assert!(error.to_string().contains("CONTACTS_NOT_FOUND"), "{error}");
    };
    let search = search(&bench);
    refused(
        search
            .run(asked("marie", &books, everything()), &mut Counted::free())
            .await
            .unwrap_err(),
    );
    // Le propriétaire lui-même, dans une autre organisation
    let mut elsewhere = asked("jean", &books, everything());
    elsewhere.tenant = id("auth_organization", "beta");
    refused(
        search
            .run(elsewhere, &mut Counted::free())
            .await
            .unwrap_err(),
    );
    assert_eq!(search.counts(), SearchCounts::default());

    let params = AccessGrantParams {
        book: "contacts".into(),
        grantee: "auth_identity:marie".into(),
        level: AccessLevel::Read,
        name: None,
    };
    jean.books.access_grant(params).await.unwrap();
    let (uids, _) = found(&bench, asked("marie", &books, everything())).await;
    assert_eq!(uids.len(), 3);
    assert_eq!(
        found(&bench, asked("marie", &[], everything()))
            .await
            .0
            .len(),
        0
    );
}

#[tokio::test]
async fn a_search_too_wide_is_refused_and_counted() {
    let (bench, jean, book) = filled().await;
    let books = [book];
    let limits = SearchLimits {
        scanned: 5,
        opened: 4,
        bytes: 32 * 1024,
    };
    let search = search(&bench).with_limits(limits);
    let run = |field, text: &str| {
        let filter = CardFilter::Is(words(field, text));
        let asked = asked("jean", &books, filter);
        async { search.run(asked, &mut Counted::free()).await }
    };
    let limit = |found: Result<Vec<_>, SearchError>| match found {
        Err(SearchError::TooWide(limit)) => Some(limit),
        found => found.map(|_| None).unwrap(),
    };
    assert_eq!(
        limit(run(CardField::Note, "portail").await),
        Some(SearchLimit::Opened)
    );
    assert_eq!(limit(run(CardField::Email, "chantier").await), None);
    let long =
        card("long", "Long").replace("END:", &format!("NOTE:{}\r\nEND:", "x".repeat(33_000)));
    jean.put("contacts/paul.vcf", &long.replace("UID:long", "UID:paul"))
        .await;
    assert_eq!(
        limit(run(CardField::Email, "chantier").await),
        Some(SearchLimit::Bytes)
    );
    jean.put("contacts/six.vcf", &card("six", "Six")).await;
    assert_eq!(
        limit(run(CardField::Name, "six").await),
        Some(SearchLimit::Scanned)
    );
    let counts = search.counts();
    assert_eq!((counts.done, counts.opened), (1, 2));
    let refused = [
        counts.refused_scanned,
        counts.refused_opened,
        counts.refused_bytes,
    ];
    assert_eq!(refused, [1; 3]);
    assert!(!format!(
        "{:?}",
        asked(
            "jean",
            &[],
            CardFilter::Is(words(CardField::Note, "portail"))
        )
    )
    .contains("portail"));
}

/// Plus d'une page de fiches, dans deux carnets, et plus d'un appel de textes.
#[tokio::test]
async fn every_page_is_read() {
    let (bench, jean, book) = filled().await;
    let book = &std::slice::from_ref(&book);
    let count = |field, text: &str| {
        let filter = CardFilter::Is(words(field, text));
        let (asked, search) = (asked("jean", book, filter), search(&bench));
        async move {
            (
                search.run(asked, &mut Counted::free()).await.unwrap().len(),
                search.counts().opened,
            )
        }
    };
    let file = |n| text(&format!("t{n}"), &format!("FN:Texte\r\nNOTE:suite {n}"));
    let file: String = (0..501).map(file).collect();
    crate::import::import(&bench, &jean, crate::import::SKIP, file.as_bytes()).await;
    assert_eq!(count(CardField::Note, "suite").await, (501, 506));

    // Rangées sans les gardes, qui comptent une fiche à la fois ; par lots, l'écriture reste linéaire
    let (batch, batches) = (460, 10);
    bench
        .run(
            "REMOVE EVENT contacts_card_guard ON TABLE contacts_card;
             REMOVE EVENT contacts_card_changed_event ON TABLE contacts_card;",
        )
        .await;
    for first in (1_000..).step_by(batch).take(batches) {
        bench
            .run(&format!(
                "LET $one = (SELECT * FROM ONLY contacts_card WHERE uid = 'zoe' LIMIT 1);
                 LET $book = $one.book;
                 INSERT INTO contacts_card (<array> {first}..{last}).map(|$n| object::extend($one, {{
                     id: type::record('contacts_card', 'n' + <string> $n), uid: 'n' + <string> $n,
                     name: 'n' + <string> $n + '.vcf', seq: $n, surname: 'Suite' }})) RETURN NONE;
                 UPDATE $book SET seq = {last}, card_count += {batch};",
                last = first + batch
            ))
            .await;
    }
    let expected = (batch * batches, 0);
    assert_eq!(count(CardField::Surname, "suite").await, expected);
}

/// Tout ce qui est gardé est demandé avant de l'être : un nom replié par fiche et par sorte de tri,
/// une seule fois, et le contenu des fiches à ouvrir.
#[tokio::test]
async fn what_is_kept_is_asked_for_first() {
    let (bench, _, book) = filled().await;
    // 1 000 fiches au nom le plus long, sans les gardes, qui comptent une fiche à la fois
    bench
        .run(
            "REMOVE EVENT contacts_card_guard ON TABLE contacts_card;
             REMOVE EVENT contacts_card_changed_event ON TABLE contacts_card;
             LET $one = (SELECT * FROM ONLY contacts_card WHERE uid = 'zoe' LIMIT 1);
             LET $book = $one.book;
             INSERT INTO contacts_card (<array> 100..1100).map(|$n| object::extend($one, {
                 id: type::record('contacts_card', 'n' + <string> $n), uid: 'n' + <string> $n,
                 name: 'n' + <string> $n + '.vcf', seq: $n, surname: string::repeat('é', 255) })) RETURN NONE;
             UPDATE $book SET seq = 1100, card_count += 1000;",
        )
        .await;
    let books = [book];
    let by = |descending| CardSort {
        by: CardOrder::Surname,
        descending,
    };
    let run = |sort: Vec<CardSort>, filter, most: u64| {
        let asked = CardSearch {
            sort,
            ..asked("jean", &books, filter)
        };
        let search = search(&bench);
        async move {
            let mut room = Counted { taken: 0, most };
            let found = search.run(asked, &mut room).await;
            let taken = room.taken;
            (found.map(|ids| ids.len()), taken, search.counts())
        }
    };
    let all = || CardFilter::All(Vec::new());
    let (none, unsorted, _) = run(Vec::new(), all(), u64::MAX).await;
    let (one, sorted, _) = run(vec![by(false)], all(), u64::MAX).await;
    assert_eq!((none.unwrap(), one.unwrap()), (1_005, 1_005));
    // Repliés, ces noms font 255 octets
    assert!(
        (255_000..300_000).contains(&(sorted - unsorted)),
        "{sorted}"
    );
    let repeated = [by(false), by(true)].repeat(8);
    let (found, taken, _) = run(repeated, all(), u64::MAX).await;
    assert_eq!((found.unwrap(), taken), (1_005, sorted));
    let (found, taken, counts) = run(vec![by(false)], all(), sorted - 1).await;
    assert!(matches!(found, Err(SearchError::NoRoom)), "{taken}");
    assert_eq!((counts.done, counts.refused_memory), (0, 1));
    // Au texte de trancher : chaque fiche est gardée entière, son nom de 510 octets compris
    let note = CardFilter::Is(words(CardField::Note, "absent"));
    let (found, _, counts) = run(Vec::new(), note, FIXED_BYTES + 700_000).await;
    assert!(matches!(found, Err(SearchError::NoRoom)));
    assert_eq!(counts.opened, 0);
}

/// Au plus de fiches parcourues, un carnet ordinaire se trie par nom et prénom dans une requête JMAP.
#[tokio::test]
#[ignore = "mesure"]
async fn the_widest_ordinary_search_fits_a_request() {
    let (bench, jean, book) = filled().await;
    bench
        .run(
            "REMOVE EVENT contacts_card_guard ON TABLE contacts_card;
             REMOVE EVENT contacts_card_changed_event ON TABLE contacts_card;",
        )
        .await;
    for first in (100..50_095).step_by(499) {
        let last = (first + 499).min(50_095);
        bench
            .run(&format!(
                "LET $one = (SELECT * FROM ONLY contacts_card WHERE uid = 'zoe' LIMIT 1);
                 LET $book = $one.book;
                 INSERT INTO contacts_card (<array> {first}..{last}).map(|$n| object::extend($one, {{
                     id: type::record('contacts_card', rand::id(20)),
                     uid: <string> rand::uuid::v4(), name: 'n' + <string> $n + '.vcf', seq: $n,
                     given: 'Prénom' + <string> $n, surname: 'Nom de famille ' + <string> ($n % 997) }})) RETURN NONE;
                 UPDATE $book SET seq = {last}, card_count += {count};",
                count = last - first
            ))
            .await;
    }
    let by = |by| CardSort {
        by,
        descending: false,
    };
    let widest = CardSearch {
        sort: vec![by(CardOrder::Surname), by(CardOrder::Given)],
        ..asked("jean", &[book], CardFilter::All(Vec::new()))
    };
    let mut room = Counted::free();
    let found = search(&bench).run(widest, &mut room).await.unwrap();
    let taken = room.taken;
    println!("{} fiches triées : {taken} octets réservés", found.len());
    let jmap = crate::jmap::Jmap::new(&bench);
    let sort = json!([{ "property": "name/surname" }, { "property": "name/given" }]);
    let asked = json!({ "accountId": "jean", "sort": sort, "calculateTotal": true });
    let answer = jmap.call(&jean, "ContactCard/query", asked).await;
    assert_eq!(answer["total"], 50_000, "{answer}");
}

#[tokio::test]
async fn a_card_without_weight_is_an_error() {
    let bench = bench().await;
    for most in [1, 1_000_000] {
        let page = format!("fn::contacts_cards_page([], [{{ uid: 'a', clear_bytes: 9 }}, {{ uid: 'b' }}], NONE, {most})");
        let answer = bench.client.query(page).await.unwrap();
        assert!(answer.check().is_err(), "{most}");
    }
}

/// Place d'une requête JMAP, qui dit quand elle est confiée à un calcul.
struct Watched {
    meter: Meter,
    handed: UnboundedSender<()>,
}

impl Room for Watched {
    fn take(&mut self, bytes: u64) -> Result<(), SearchError> {
        Room::take(&mut self.meter, bytes)
    }

    fn hand_over(&mut self) -> Self {
        self.handed.send(()).unwrap();
        Self {
            meter: self.meter.hand_over(),
            handed: self.handed.clone(),
        }
    }

    fn take_back(&mut self, held: Self) {
        self.meter.take_back(held.meter);
    }
}

/// Ce qui est en clair, les textes puis le tri : abandonnée pendant chacun de ces calculs, une recherche
/// garde sa mémoire comptée jusqu'à la fin du calcul. Un seul calcul à la fois pour la recherche, que
/// l'essai retient.
#[test]
fn an_abandoned_search_keeps_its_memory_until_its_work_ends() {
    let base = Runtime::new().unwrap();
    let node = Builder::new_multi_thread()
        .enable_all()
        .worker_threads(1)
        .max_blocking_threads(1)
        .build()
        .unwrap();
    let tried = async {
        let (bench, _owner, book) = filled().await;
        // Du seul fil du nœud : après que la recherche a lancé son calcul
        let occupied = || {
            node.spawn(async {
                let (free, wait) = std::sync::mpsc::channel::<()>();
                tokio::task::spawn_blocking(move || wait.recv());
                free
            })
        };
        let filter = CardFilter::Is(words(CardField::Note, "a"));
        let asked = asked("jean", std::slice::from_ref(&book), filter);
        let search = search(&bench);
        // La clé des textes est alors en mémoire : la base trie pour la lire, hors de sa boucle aussi
        let mut room = Counted::free();
        let found = search.run(asked.clone(), &mut room).await;
        assert!(!found.unwrap().is_empty());
        for step in 1..=3 {
            let (search, asked) = (search.clone(), asked.clone());
            let budget = MemoryBudget::new(64 << 20);
            let (handed, mut given) = mpsc::unbounded_channel();
            let meter = Meter::new(budget.reservation(MemoryClass::Read, 64 << 20));
            let mut room = Watched { meter, handed };
            let mut free = occupied().await.unwrap();
            let task = node.spawn(async move {
                let found = search.run(asked, &mut room).await;
                found.map(|found| found.len())
            });
            for _ in 1..step {
                given.recv().await.unwrap();
                let next = occupied().await.unwrap();
                free.send(()).unwrap();
                free = next;
            }
            given.recv().await.unwrap();
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled(), "{step}");
            let used = budget.used();
            assert!(used >= FIXED_BYTES, "{step} {used}");
            free.send(()).unwrap();
            // Le calcul fini, tout est rendu
            while budget.used() > 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }
    };
    base.block_on(async { tokio::time::timeout(Duration::from_secs(120), tried).await })
        .unwrap();
}
