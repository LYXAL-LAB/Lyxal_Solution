// SPDX-License-Identifier: AGPL-3.0-only

//! Import d'un fichier : rien de perdu, rien en double.

use crate::support::{bench, card, Bench, Person};
use lyxal_contacts::{
    models::{
        Import, ImportCounts, ImportGetParams, ImportOpenParams, ImportOptions, ImportState,
        OnDuplicate, OnSimilar, PersonRef,
    },
    ContactsImports, ContactsStore, ImportJob, ImportReport,
};
use lyxal_surreal::ToSql;
use surrealdb::types::RecordId;
use tokio_util::sync::CancellationToken;

pub const SKIP: ImportOptions = ImportOptions {
    on_duplicate: OnDuplicate::Skip,
    similar: OnSimilar::Import,
};
const REPLACE: ImportOptions = ImportOptions {
    on_duplicate: OnDuplicate::Replace,
    similar: OnSimilar::Skip,
};

/// Jean, qui a le droit d'avoir des carnets et un premier carnet.
pub async fn jean(bench: &Bench) -> Person {
    let jean = bench.person("jean").await;
    bench
        .run(
            "CREATE auth_role:contacts CONTENT { tenant: auth_organization:alpha, scope: 'organization', key: 'contacts', name: 'Contacts' };
             RELATE auth_role:contacts->auth_role_grants->auth_permission:⟨contacts.access⟩;
             FOR $member IN (SELECT VALUE id FROM auth_member_of) { RELATE $member->auth_has_role->auth_role:contacts; };",
        )
        .await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean
}

async fn job(bench: &Bench, options: ImportOptions, file: &[u8]) -> ImportJob {
    let store = ContactsStore::new(bench.client.clone());
    let identity = RecordId::new("auth_identity", "jean");
    let tenant = RecordId::new("auth_organization", "alpha");
    let params = ImportOpenParams {
        book: "contacts".to_string(),
        size: i64::try_from(file.len()).unwrap(),
        options,
        person: PersonRef {
            identity: identity.to_sql(),
            tenant: tenant.to_sql(),
        },
    };
    ImportJob {
        import: store.import_open(params).await.unwrap().import,
        book: "contacts".to_string(),
        options,
        identity,
        tenant,
        file: file.to_vec(),
    }
}

fn imports(bench: &Bench) -> ContactsImports {
    ContactsImports::new(
        ContactsStore::new(bench.client.clone()),
        bench.bodies.clone(),
    )
}

/// Importe pour jean ; le suivi qu'il lit dit la même chose que l'hôte.
pub async fn import(bench: &Bench, jean: &Person, options: ImportOptions, file: &[u8]) -> Import {
    let job = job(bench, options, file).await;
    let import = job.import.to_sql();
    let report = imports(bench).run(job, &CancellationToken::new()).await;
    let seen = jean.books.import_get(ImportGetParams { import }).await;
    let seen = seen.unwrap();
    let ImportReport {
        state,
        code,
        total,
        counts,
    } = report;
    assert_eq!(
        (seen.state, &seen.error, seen.total, seen.counts),
        (state, &code, total, counts)
    );
    seen
}

fn issues(import: &Import) -> Vec<(i64, &str)> {
    let issues = import.issues.iter();
    issues.map(|one| (one.rank, one.code.as_str())).collect()
}

/// Élodie en 2.1 et en Windows-1252, sans `UID` ; une carte sans fin ; Jean deux fois.
fn file() -> Vec<u8> {
    let old = b"BEGIN:VCARD\r\nVERSION:2.1\r\nN;CHARSET=WINDOWS-1252:Martin;\xc9lodie\r\n\
FN;CHARSET=WINDOWS-1252:\xc9lodie Martin\r\nEMAIL;INTERNET:elodie@exemple.test\r\nEND:VCARD\r\n\
BEGIN:VCARD\r\nVERSION:3.0\r\nUID:casse\r\n";
    let mut file = old.to_vec();
    file.extend(card("jean", "Jean Petit").bytes());
    file.extend(card("jean", "Jean Grand").bytes());
    file.extend(
        card("semblable", "Élodie Martin")
            .replace("semblable@", "ELODIE@")
            .bytes(),
    );
    file
}

#[tokio::test]
async fn a_file_is_imported_once() {
    let bench = bench().await;
    let jean = jean(&bench).await;
    let first = import(&bench, &jean, SKIP, &file()).await;
    assert_eq!((first.state, first.total), (ImportState::Done, 5));
    let counts = ImportCounts {
        created: 3,
        // Le second « jean » : le même contact, déjà là
        skipped: 1,
        similar: 1,
        refused: 1,
        ..ImportCounts::default()
    };
    assert_eq!(first.counts, counts);
    let signaled = [
        (2, "CONTACTS_IMPORT_ITEM_INVALID"),
        (5, "CONTACTS_IMPORT_SIMILAR"),
    ];
    assert_eq!(issues(&first), signaled);
    let names: Vec<String> = bench
        .values("SELECT VALUE display_name FROM contacts_card ORDER BY display_name")
        .await;
    assert_eq!(names, ["Jean Petit", "Élodie Martin", "Élodie Martin"]);

    // Remis : rien de plus
    let again = import(&bench, &jean, SKIP, &file()).await;
    assert_eq!((again.counts.unchanged, again.counts.skipped), (3, 1));
    assert_eq!((again.counts.created, again.counts.similar), (0, 0));
    // Remplacer : le dernier du fichier reste
    let replaced = import(&bench, &jean, REPLACE, &file()).await;
    assert_eq!(
        (replaced.counts.unchanged, replaced.counts.replaced),
        (3, 1)
    );
    assert_eq!(bench.weights_hold().await, 3);
    let shown = jean.send("GET", "contacts/", &[], "").await.body;
    assert!(shown.contains("Jean Grand") && !shown.contains("Jean Petit"));
    // Semblable laissé de côté, et signalé
    let other = card("autre", "Élodie Martin").replace("autre@", "elodie@");
    let left = import(&bench, &jean, REPLACE, other.as_bytes()).await;
    assert_eq!((left.counts.skipped, left.counts.similar), (1, 1));
    assert_eq!(issues(&left), [(1, "CONTACTS_IMPORT_SIMILAR")]);

    let events: Vec<surrealdb::types::Value> = bench
        .values(
            "SELECT VALUE payload FROM event_outbox WHERE event_type = 'contacts.import.finished'",
        )
        .await;
    assert_eq!(events.len(), 4);
    let written = format!("{events:?}");
    assert!(!written.contains("Martin") && !written.contains("exemple.test"));
}

#[tokio::test]
async fn a_file_is_refused_whole_or_interrupted() {
    let bench = bench().await;
    let jean = jean(&bench).await;
    let many = "BEGIN:VCARD\r\n".repeat(10_001);
    for (file, code) in [
        ("bonjour", "CONTACTS_IMPORT_UNREADABLE"),
        (many.as_str(), "CONTACTS_IMPORT_TOO_LARGE"),
    ] {
        let seen = import(&bench, &jean, SKIP, file.as_bytes()).await;
        assert_eq!(seen.state, ImportState::Failed);
        assert_eq!(seen.error.as_deref(), Some(code));
    }
    let cards: String = (0..150).map(|n| card(&format!("n{n}"), "Paul")).collect();
    let stop = CancellationToken::new();
    stop.cancel();
    let stopped = job(&bench, SKIP, cards.as_bytes()).await;
    let report = imports(&bench).run(stopped, &stop).await;
    assert_eq!(
        (report.state, report.total),
        (ImportState::Interrupted, 150)
    );
    // Limite atteinte
    bench
        .run("CREATE contacts_settings:alpha CONTENT { tenant: auth_organization:alpha, max_cards: 101 };")
        .await;
    let full = import(&bench, &jean, SKIP, cards.as_bytes()).await;
    assert_eq!(full.state, ImportState::Failed);
    assert_eq!(full.error.as_deref(), Some("CONTACTS_CARD_LIMIT"));
    assert_eq!((full.counts.created, full.counts.refused), (101, 49));
    // Droit retiré après l'ouverture
    let next = job(&bench, SKIP, cards.as_bytes()).await;
    bench.run("DELETE auth_has_role;").await;
    let report = imports(&bench).run(next, &CancellationToken::new()).await;
    assert_eq!(report.code.as_deref(), Some("CONTACTS_PERMISSION_DENIED"));
}

/// Une autre écriture au journal de l'organisation arrive pendant que le premier import y crée la
/// clé des textes : ce conflit de transaction ne l'arrête pas.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_first_import_goes_on_beside_other_writes() {
    let bench = bench().await;
    let jean = jean(&bench).await;
    let file: String = (0..20).map(|n| card(&format!("n{n}"), "Paul")).collect();
    // La création de la clé dure : l'autre écriture arrive toujours avant sa fin. Une séquence
    // avance hors des transactions : elle dit que la création a commencé
    bench
        .run(
            "DEFINE SEQUENCE essai START 0;
             DEFINE EVENT essai ON TABLE secrets_tenant_key WHEN $event = 'CREATE' THEN {
                 LET $seen = sequence::nextval('essai');
                 sleep(1s);
             };",
        )
        .await;
    let write = async {
        for seen in 0.. {
            let next: Vec<i64> = bench.values("RETURN [sequence::nextval('essai')]").await;
            if next != [seen] {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        bench
            .run("fn::secrets_audit_write({ tenant: auth_organization:alpha, action: 'essai' });")
            .await;
    };
    let (seen, ()) = tokio::join!(import(&bench, &jean, SKIP, file.as_bytes()), write);
    assert_eq!((seen.state, seen.counts.created), (ImportState::Done, 20));
}

/// Mémoire du processus, en Mio.
fn resident() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("VmHWM"));
    let number = line.and_then(|line| line.split_whitespace().nth(1));
    number.unwrap().parse::<u64>().unwrap() / 1024
}

/// `cargo test -p lyxal_contacts --test it import::ten_thousand -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure"]
async fn ten_thousand_cards() {
    let bench = bench().await;
    let jean = jean(&bench).await;
    let filler = format!("NOTE:{}\r\nEND:VCARD", "x".repeat(700));
    let file: String = (0..10_000)
        .map(|n| card(&format!("n{n}"), &format!("Paul {n}")).replace("END:VCARD", &filler))
        .collect();
    for name in ["10 000 fiches", "les mêmes, remises"] {
        let start = std::time::Instant::now();
        let seen = import(&bench, &jean, SKIP, file.as_bytes()).await;
        println!(
            "{name} : {:.1?}, {:?}, sommet {} Mio",
            start.elapsed(),
            seen.counts,
            resident()
        );
    }
}
