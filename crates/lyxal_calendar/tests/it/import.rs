// SPDX-License-Identifier: AGPL-3.0-only

//! Import d'un fichier : rien de perdu, rien en double, rien d'envoyé.

use crate::support::{bench, event, Bench, Person};
use lyxal_calendar::{
    models::{
        Elsewhere, Import, ImportCounts, ImportGetParams, ImportOpenParams, ImportOptions,
        ImportState, OnDuplicate, PersonRef,
    },
    CalendarImports, CalendarStore, ImportJob, ImportReport,
};
use lyxal_surreal::ToSql;
use surrealdb::types::RecordId;
use tokio_util::sync::CancellationToken;

const SKIP: ImportOptions = ImportOptions {
    on_duplicate: OnDuplicate::Skip,
    elsewhere: Elsewhere::Skip,
};
const REPLACE: ImportOptions = ImportOptions {
    on_duplicate: OnDuplicate::Replace,
    elsewhere: Elsewhere::Skip,
};

async fn job(bench: &Bench, name: &str, options: ImportOptions, file: &[u8]) -> ImportJob {
    let store = CalendarStore::new(bench.client.clone());
    let identity = RecordId::new("auth_identity", name);
    let tenant = RecordId::new("auth_organization", "alpha");
    let params = ImportOpenParams {
        calendar: "agenda".to_string(),
        size: i64::try_from(file.len()).unwrap(),
        options,
        person: PersonRef {
            identity: identity.to_sql(),
            tenant: tenant.to_sql(),
        },
    };
    ImportJob {
        import: store.import_open(params).await.unwrap().import,
        calendar: "agenda".to_string(),
        options,
        identity,
        tenant,
        file: file.to_vec(),
    }
}

fn imports(bench: &Bench) -> CalendarImports {
    CalendarImports::new(
        CalendarStore::new(bench.client.clone()),
        bench.bodies.clone(),
    )
}

/// Importe dans l'agenda de jean, sans rien remplacer.
pub async fn import_now(bench: &Bench, jean: &Person, file: &[u8]) -> ImportCounts {
    import(bench, jean, SKIP, file).await.counts
}

/// Importe pour jean ; le suivi qu'il lit dit la même chose que l'hôte.
async fn import(bench: &Bench, jean: &Person, options: ImportOptions, file: &[u8]) -> Import {
    let job = job(bench, "jean", options, file).await;
    let import = job.import.to_sql();
    let report = imports(bench).run(job, &CancellationToken::new()).await;
    let seen = jean.calendars.import_get(ImportGetParams { import }).await;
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

const FILE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//T//T//FR\r\nMETHOD:PUBLISH\r\n\
BEGIN:VTIMEZONE\r\nTZID:Paris\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\n\
TZOFFSETFROM:+0100\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n\
BEGIN:VEVENT\r\nUID:serie\r\nDTSTAMP:20270101T000000Z\r\nDTSTART;TZID=Paris:20270110T090000\r\n\
RRULE:FREQ=DAILY;COUNT=3\r\nSUMMARY:Point du matin\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:casse\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270110T090000Z\r\n\
BEGIN:VEVENT\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270111T090000Z\r\nSUMMARY:Anonyme\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270111T090000Z\r\nSUMMARY:Anonyme\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:serie\r\nDTSTAMP:20270101T000000Z\r\nRECURRENCE-ID;TZID=Paris:20270111T090000\r\n\
DTSTART;TZID=Paris:20270111T100000\r\nSUMMARY:Point\r\n décalé\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:reunion\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270112T090000Z\r\n\
ORGANIZER:mailto:jean@lyxal.test\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:jean@lyxal.test\r\n\
ATTENDEE;SCHEDULE-FORCE-SEND=REQUEST:mailto:marie@lyxal.test\r\nSUMMARY:Bilan\r\nEND:VEVENT\r\n\
BEGIN:VFREEBUSY\r\nUID:occupe\r\nDTSTAMP:20270101T000000Z\r\nEND:VFREEBUSY\r\n\
END:VCALENDAR\r\n";

#[tokio::test]
async fn a_file_is_imported_once_and_invites_nobody() {
    let bench = bench().await;
    let (jean, marie) = (
        bench.colleague("jean").await,
        bench.colleague("marie").await,
    );
    for person in [&jean, &marie] {
        person.send("PROPFIND", "", &[("depth", "1")], "").await;
    }
    let first = import(&bench, &jean, SKIP, FILE.as_bytes()).await;
    assert_eq!((first.state, first.total), (ImportState::Done, 6));
    let counts = ImportCounts {
        created: 3,
        // Le même texte sans `UID`, deux fois : le même événement
        unchanged: 1,
        refused: 2,
        ..ImportCounts::default()
    };
    assert_eq!(first.counts, counts);
    let refused = [
        (2, "CALENDAR_IMPORT_ITEM_INVALID"),
        (6, "CALENDAR_COMPONENT_NOT_SUPPORTED"),
    ];
    assert_eq!(issues(&first), refused);
    let texts = jean.send("GET", "agenda/", &[], "").await.body;
    let texts = texts.replace("\r\n ", "");
    assert!(texts.contains("SUMMARY:Pointdécalé"), "{texts}");
    assert!(texts.contains("SCHEDULE-AGENT=NONE") && !texts.contains("FORCE-SEND"));

    // Remis : rien de plus, avec l'un ou l'autre choix
    for options in [SKIP, REPLACE] {
        let again = import(&bench, &jean, options, FILE.as_bytes()).await;
        let counts = ImportCounts {
            unchanged: 4,
            refused: 2,
            ..ImportCounts::default()
        };
        assert_eq!(again.counts, counts);
    }
    // Un texte changé : gardé, ou remplacé
    let changed = FILE.replace("Point du matin", "Point du soir");
    let kept = import(&bench, &jean, SKIP, changed.as_bytes()).await;
    assert_eq!((kept.counts.skipped, kept.counts.unchanged), (1, 3));
    let replaced = import(&bench, &jean, REPLACE, changed.as_bytes()).await;
    assert_eq!(
        (replaced.counts.replaced, replaced.counts.unchanged),
        (1, 3)
    );

    // La réunion importée se modifie et se supprime sans prévenir personne
    let names: Vec<String> = bench
        .values("SELECT VALUE name FROM calendar_object WHERE uid = 'reunion'")
        .await;
    let address = format!("agenda/{}", names[0]);
    let meeting = jean.send("GET", &address, &[], "").await.body;
    let moved = meeting.replace("20270112T090000Z", "20270113T090000Z");
    assert_eq!(jean.put(&address, &moved).await.status, 204);
    assert_eq!(jean.send("DELETE", &address, &[], "").await.status, 204);
    let messages: Vec<RecordId> = bench.values("SELECT VALUE id FROM calendar_message").await;
    assert!(messages.is_empty(), "{messages:?}");
    let events: Vec<surrealdb::types::Value> = bench
        .values(
            "SELECT VALUE payload FROM event_outbox WHERE event_type = 'calendar.import.finished'",
        )
        .await;
    assert_eq!(events.len(), 5);
    let written = format!("{events:?}");
    assert!(!written.contains("Point") && !written.contains("lyxal.test"));
}

#[tokio::test]
async fn a_file_that_is_not_a_calendar_is_refused_whole() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let reply = event("a", "Réponse").replace("BEGIN:VEVENT", "METHOD:REPLY\r\nBEGIN:VEVENT");
    let many = |count: usize| {
        let one = "BEGIN:VEVENT\r\n".repeat(count);
        format!("BEGIN:VCALENDAR\r\n{one}END:VCALENDAR\r\n")
    };
    for (file, code) in [
        ("bonjour", "CALENDAR_IMPORT_UNREADABLE"),
        (reply.as_str(), "CALENDAR_IMPORT_METHOD"),
        (many(10_001).as_str(), "CALENDAR_IMPORT_TOO_LARGE"),
    ] {
        let seen = import(&bench, &jean, SKIP, file.as_bytes()).await;
        assert_eq!(seen.state, ImportState::Failed);
        assert_eq!(seen.error.as_deref(), Some(code));
        assert_eq!(seen.counts, ImportCounts::default());
    }
    let empty = import(&bench, &jean, SKIP, many(0).as_bytes()).await;
    assert_eq!((empty.state, empty.total), (ImportState::Done, 0));
    // Au-delà de 100 éléments signalés, seul le compte continue
    let refused = import(&bench, &jean, SKIP, many(150).as_bytes()).await;
    assert_eq!((refused.counts.refused, refused.issues.len()), (150, 100));
}

/// Fichier de `count` événements.
fn events(count: usize) -> String {
    (0..count)
        .map(|number| event(&format!("n{number}"), "Point"))
        .collect()
}

#[tokio::test]
async fn an_import_stops_where_it_must_and_goes_on_later() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let file = events(250);
    let service = imports(&bench);

    // Hôte arrêté après le premier lot
    let stop = CancellationToken::new();
    let first = job(&bench, "jean", SKIP, file.as_bytes()).await;
    let running = service.run(first, &stop);
    let watch = async {
        loop {
            let written: Vec<i64> = bench
                .values("SELECT VALUE count FROM (SELECT count() FROM calendar_object GROUP ALL)")
                .await;
            if written.first().is_some_and(|count| *count > 0) {
                break stop.cancel();
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    };
    let (report, ()) = tokio::join!(running, watch);
    assert_eq!(report.state, ImportState::Interrupted);
    assert!((1..250).contains(&report.counts.created), "{report:?}");

    // Une limite atteinte en route : ce qui est rangé le reste, et le code est dit
    let limit = report.counts.created + 1;
    bench
        .run(&format!("CREATE calendar_settings:alpha CONTENT {{ tenant: auth_organization:alpha, max_objects: {limit} }};"))
        .await;
    let full = import(&bench, &jean, SKIP, file.as_bytes()).await;
    assert_eq!(full.state, ImportState::Failed);
    assert_eq!(full.error.as_deref(), Some("CALENDAR_OBJECT_LIMIT"));
    assert_eq!(
        (full.counts.unchanged, full.counts.created),
        (report.counts.created, 1)
    );
    bench.run("DELETE calendar_settings:alpha;").await;
    let rest = import(&bench, &jean, SKIP, file.as_bytes()).await;
    assert_eq!(rest.state, ImportState::Done);
    assert_eq!(rest.counts.unchanged + rest.counts.created, 250);

    // Droit retiré pendant l'import
    let next = job(&bench, "jean", SKIP, file.as_bytes()).await;
    bench.run("DELETE auth_has_role;").await;
    let report = service.run(next, &CancellationToken::new()).await;
    assert_eq!(report.state, ImportState::Failed);
    assert_eq!(report.code.as_deref(), Some("CALENDAR_PERMISSION_DENIED"));
}

/// Une autre écriture au journal de l'organisation arrive pendant que le premier import y crée la
/// clé des textes : ce conflit de transaction ne l'arrête pas.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_first_import_goes_on_beside_other_writes() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let file = events(20);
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

/// `cargo test -p lyxal_calendar --test it import::a_thousand -- --ignored --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure"]
async fn a_thousand_events() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let filler = format!("DESCRIPTION:{}\r\nEND:VEVENT", "x".repeat(800));
    let file = events(1_000).replace("END:VEVENT", &filler);
    for name in ["1 000 événements", "les mêmes, remis"] {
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
