// SPDX-License-Identifier: AGPL-3.0-only

//! Synchronisation rapide et veille d'IMAP (sous-lot 8d), par dialogues scriptés sur une vraie
//! socket (base embarquée) : `CONDSTORE` (`MODSEQ`, `CHANGEDSINCE`, `UNCHANGEDSINCE` et
//! `MODIFIED`, activation par `FETCH`), `QRESYNC` (`SELECT … (QRESYNC …)`, `VANISHED (EARLIER)`,
//! `seq-match-data`, repli après purge des pierres tombales, `VANISHED` des effacements),
//! `ENABLE` ; `IDLE` (remise pendant la veille → `EXISTS` dans la seconde, effacement par une
//! autre session, drapeaux, rafale regroupée, `DONE`, autre ligne, limite de connexions, signe
//! de vie, fin de la veille et session révoquée en temps simulé) ; hub des notifications
//! (requête `LIVE` du worker, repli par relecture sans requête, reprise après l'arrêt du worker,
//! sonde « dégradé ») ; deux nœuds sur la même base ; conflits avec les remises (§10.5).

use bytes::Bytes;
use lyxal_mail::changes::{ChangeHub, ChangeHubSettings, ChangesWorker, Feed};
use lyxal_mail::imap::ImapConfig;
use lyxal_mail::models::{ExpungeParams, FlagsSetParams, MessageTarget};
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::{Delivery, DeliveryFlags, MailHealthCheck};
use lyxal_runtime::health::{HealthStatus, ModuleHealthCheck};
use lyxal_runtime::worker::{CancellationToken, LyxalWorker, WorkerContext};
use lyxal_runtime::ModuleContext;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::AsyncBufReadExt;
use tokio::task::JoinSet;

use crate::imap::{
    deliver, last, serve, setup, Client, FakeAuthenticator, Known, Server, Tls, MESSAGE,
};
use crate::support::{bench, Bench, Person};

/// Worker des notifications en cours d'exécution (comme sous le superviseur du runtime).
pub(crate) struct Running {
    cancel: CancellationToken,
    tasks: JoinSet<Result<(), lyxal_runtime::RuntimeError>>,
}

pub(crate) fn run_worker(hub: &ChangeHub, bench: &Bench) -> Running {
    let worker = ChangesWorker::new(hub.clone(), bench.client.clone()).expect("worker");
    let cancel = CancellationToken::new();
    let descriptor = worker.descriptor().clone();
    let ctx = WorkerContext::new(
        descriptor.module_id.clone(),
        descriptor.id.clone(),
        ModuleContext::new(lyxal_mail::MODULE_ID),
        cancel.child_token(),
    );
    let mut tasks = JoinSet::new();
    tasks.spawn(async move { worker.run(ctx).await });
    Running { cancel, tasks }
}

impl Running {
    pub(crate) async fn stop(mut self) {
        self.cancel.cancel();
        while let Some(result) = self.tasks.join_next().await {
            result.expect("tâche").expect("worker");
        }
    }
}

pub(crate) async fn until_live(hub: &ChangeHub, generation: u64) {
    let started = Instant::now();
    while !(hub.inactive_for().is_none() && hub.generation() >= generation) {
        assert!(started.elapsed() < Duration::from_secs(10), "requête LIVE");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Serveur d'essai sur le banc, compte de jean, hub donné.
async fn serve_jean(bench: &Bench, jean: &Person, config: ImapConfig, hub: ChangeHub) -> Server {
    let off = || Arc::new(AtomicBool::new(false));
    serve_with_flags(bench, jean, config, hub, off(), off()).await
}

/// Serveur d'essai dont la session de jean peut être révoquée (`revoked`) ou la base rendue
/// indisponible (`unavailable`) en cours de route.
async fn serve_with_flags(
    bench: &Bench,
    jean: &Person,
    config: ImapConfig,
    hub: ChangeHub,
    revoked: Arc<AtomicBool>,
    unavailable: Arc<AtomicBool>,
) -> Server {
    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "jean@alpha.test".into(),
        Known {
            store: jean.store.clone(),
            permitted: true,
            revoked,
            unavailable,
        },
    );
    serve(
        bench,
        authenticator,
        config,
        Tls::Implicit,
        MemoryBudget::new(256 << 20),
        hub,
    )
    .await
}

async fn jean_bench() -> (Bench, Person) {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    (bench, jean)
}

/// Valeur numérique qui suit `key` dans une réponse (`HIGHESTMODSEQ 12`, `MODSEQ (12)`).
fn number_after(text: &str, key: &str) -> u64 {
    let start = text
        .find(key)
        .unwrap_or_else(|| panic!("{key} absent : {text}"))
        + key.len();
    text[start..]
        .trim_start_matches([' ', '('])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .unwrap_or_else(|_| panic!("{key} illisible : {text}"))
}

async fn flag(person: &Person, uids: Vec<i64>, flag: &str) {
    person
        .store
        .message_flags_set(FlagsSetParams {
            selection: MessageTarget::Uids {
                mailbox: person.inbox.clone(),
                uids,
            },
            add: Some(vec![flag.to_string()]),
            ..FlagsSetParams::default()
        })
        .await
        .expect("drapeau");
}

async fn expunge(person: &Person, uid: i64) {
    flag(person, vec![uid], "$deleted").await;
    person
        .store
        .message_expunge(ExpungeParams {
            mailbox: person.inbox.clone(),
            uids: Some(vec![uid]),
            messages: None,
            all: None,
        })
        .await
        .expect("effacement");
}

/// Ligne suivante sans délai de lecture (temps simulé : seule l'horloge de tokio avance).
async fn untimed_line(client: &mut Client) -> String {
    let mut raw = Vec::new();
    client
        .reader
        .read_until(b'\n', &mut raw)
        .await
        .expect("lecture");
    String::from_utf8_lossy(&raw).trim_end().to_string()
}

/// Lit jusqu'à une ligne qui contient `needle` ; rend le texte lu.
async fn read_until_contains(client: &mut Client, needle: &str) -> String {
    let mut lines = Vec::new();
    loop {
        let line = client.line().await.expect("ligne");
        let done = line.contains(needle);
        lines.push(line);
        if done {
            return lines.join("\n");
        }
    }
}

#[tokio::test]
async fn condstore_modseq_changedsince_unchangedsince_and_modified() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    for _ in 0..3 {
        deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    }
    // CONDSTORE activé par un FETCH MODSEQ : HIGHESTMODSEQ annoncé avant la réponse
    let (mut client, greeting) = Client::connect(&server).await;
    assert!(!greeting.contains("CONDSTORE"), "{greeting}");
    let login = client.login("jean@alpha.test").await;
    assert!(
        login.contains("CONDSTORE") && login.contains("QRESYNC") && login.contains("IDLE"),
        "{login}"
    );
    let selected = client.command("a", "SELECT INBOX").await;
    assert!(!selected.contains("HIGHESTMODSEQ"), "{selected}");
    let fetched = client.command("b", "FETCH 1:3 (FLAGS MODSEQ)").await;
    assert!(fetched.starts_with("* OK [HIGHESTMODSEQ "), "{fetched}");
    assert_eq!(fetched.matches("MODSEQ (").count(), 3, "{fetched}");
    client.command("c", "LOGOUT").await;

    // ENABLE CONDSTORE, puis SELECT : HIGHESTMODSEQ
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    let enabled = client.command("a", "ENABLE CONDSTORE").await;
    assert!(enabled.contains("* ENABLED CONDSTORE"), "{enabled}");
    let selected = client.command("b", "SELECT INBOX").await;
    let highest = number_after(&selected, "HIGHESTMODSEQ");
    // Drapeau posé : FETCH avec MODSEQ plus grand ; .SILENT : UID et MODSEQ seulement
    let stored = client.command("c", "UID STORE 1 +FLAGS (\\Flagged)").await;
    assert!(
        stored.contains("FLAGS (\\Flagged) UID 1 MODSEQ ("),
        "{stored}"
    );
    let flagged = number_after(&stored, "MODSEQ");
    assert!(flagged > highest, "{stored}");
    let silent = client
        .command("d", "UID STORE 3 +FLAGS.SILENT (\\Answered)")
        .await;
    assert!(silent.contains("* 3 FETCH (UID 3 MODSEQ ("), "{silent}");
    assert!(!silent.contains("FLAGS ("), "{silent}");

    // CHANGEDSINCE : seuls les messages modifiés depuis, avec MODSEQ
    let changed = client
        .command(
            "e",
            &format!("UID FETCH 1:* (FLAGS) (CHANGEDSINCE {highest})"),
        )
        .await;
    assert!(
        changed.contains("UID 1 ") && changed.contains("UID 3 "),
        "{changed}"
    );
    assert!(!changed.contains("UID 2 "), "{changed}");
    assert!(changed.contains("MODSEQ ("), "{changed}");
    // VANISHED sans ENABLE QRESYNC : BAD
    let refused = client
        .command(
            "f",
            &format!("UID FETCH 1:* (FLAGS) (CHANGEDSINCE {highest} VANISHED)"),
        )
        .await;
    assert!(last(&refused).starts_with("f BAD"), "{refused}");

    // UNCHANGEDSINCE : le message 2 changé ailleurs depuis est laissé tel quel (MODIFIED)
    // Référence : MODSEQ du message 1, le plus récent des deux
    let before = client.command("g", "UID FETCH 1 (MODSEQ)").await;
    let version = number_after(&before, "MODSEQ");
    flag(&jean, vec![2], "$flagged").await;
    let conflict = client
        .command(
            "h",
            &format!("UID STORE 1:2 (UNCHANGEDSINCE {version}) +FLAGS (\\Seen)"),
        )
        .await;
    assert!(
        last(&conflict).starts_with("h OK [MODIFIED 2]"),
        "{conflict}"
    );
    assert!(conflict.contains("UID 1 MODSEQ"), "{conflict}");
    // Forme non UID : numéros de séquence ; UNCHANGEDSINCE 0 échoue toujours
    let conflict = client
        .command("i", "STORE 1:3 (UNCHANGEDSINCE 0) -FLAGS (\\Seen)")
        .await;
    assert!(
        last(&conflict).starts_with("i OK [MODIFIED 1:3]"),
        "{conflict}"
    );
    let flags = client.command("j", "UID FETCH 1 (FLAGS)").await;
    assert!(flags.contains("\\Seen"), "{flags}");
    // Changement fait ailleurs annoncé avec son MODSEQ à la fin d'une commande
    flag(&jean, vec![3], "$draft").await;
    let noop = client.command("k", "NOOP").await;
    assert!(noop.contains("UID 3 MODSEQ ("), "{noop}");
    // STATUS HIGHESTMODSEQ
    let status = client.command("l", "STATUS INBOX (HIGHESTMODSEQ)").await;
    assert!(status.contains("HIGHESTMODSEQ"), "{status}");
}

#[tokio::test]
async fn fetch_that_sets_seen_announces_modseq_and_uid_after_enable() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    for _ in 0..5 {
        deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    }
    // QRESYNC : \Seen posé par la lecture → MODSEQ et UID, que FLAGS soit demandé ou non
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "ENABLE QRESYNC").await;
    client.command("b", "SELECT INBOX").await;
    let both = client.command("c", "FETCH 1 (FLAGS BODY[])").await;
    assert!(both.contains("\\Seen"), "{both}");
    assert!(both.contains("MODSEQ ("), "{both}");
    assert!(both.contains("UID 1 "), "{both}");
    let body = client.command("d", "FETCH 2 (BODY[])").await;
    assert!(body.contains("FLAGS (\\Seen)"), "{body}");
    assert!(body.contains("MODSEQ ("), "{body}");
    assert!(body.contains("UID 2 "), "{body}");
    // BODY.PEEK : aucun changement, aucun élément de plus
    let peek = client.command("e", "FETCH 3 (BODY.PEEK[])").await;
    assert!(!peek.contains("MODSEQ"), "{peek}");
    assert!(!peek.contains("UID "), "{peek}");
    assert!(!peek.contains("FLAGS"), "{peek}");
    client.command("f", "LOGOUT").await;

    // CONDSTORE sans QRESYNC : MODSEQ, sans UID non demandé
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "ENABLE CONDSTORE").await;
    client.command("b", "SELECT INBOX").await;
    let both = client.command("c", "FETCH 4 (FLAGS BODY[])").await;
    assert!(both.contains("MODSEQ ("), "{both}");
    assert!(!both.contains("UID "), "{both}");
    let body = client.command("d", "FETCH 5 (BODY[])").await;
    assert!(body.contains("FLAGS (\\Seen)"), "{body}");
    assert!(body.contains("MODSEQ ("), "{body}");
    assert!(!body.contains("UID "), "{body}");
}

#[tokio::test]
async fn qresync_select_vanished_earlier_and_fallback_after_purge() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    for _ in 0..5 {
        deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    // Paramètre QRESYNC sans ENABLE QRESYNC : BAD (RFC 7162 §3.2.5)
    let refused = client.command("a", "SELECT INBOX (QRESYNC (1 1))").await;
    assert!(last(&refused).starts_with("a BAD"), "{refused}");
    let enabled = client.command("b", "ENABLE QRESYNC").await;
    assert!(enabled.contains("* ENABLED QRESYNC"), "{enabled}");
    let selected = client.command("c", "SELECT INBOX").await;
    let validity = number_after(&selected, "UIDVALIDITY");
    let known = number_after(&selected, "HIGHESTMODSEQ");
    client.command("d", "LOGOUT").await;

    // Pendant l'absence : 2 effacé, 4 marqué
    expunge(&jean, 2).await;
    flag(&jean, vec![4], "$flagged").await;

    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "ENABLE QRESYNC").await;
    let resync = client
        .command(
            "b",
            &format!("SELECT INBOX (QRESYNC ({validity} {known} 1:5))"),
        )
        .await;
    assert!(resync.contains("* VANISHED (EARLIER) 2"), "{resync}");
    assert!(
        resync.contains("FETCH (UID 4 FLAGS (\\Flagged) MODSEQ ("),
        "{resync}"
    );
    assert!(!resync.contains("UID 1 "), "{resync}");
    assert!(resync.contains("* 4 EXISTS"), "{resync}");
    assert!(last(&resync).starts_with("b OK [READ-WRITE]"), "{resync}");
    // UID connus restreints : 2 n'en fait pas partie
    let restricted = client
        .command(
            "c",
            &format!("SELECT INBOX (QRESYNC ({validity} {known} 3:5))"),
        )
        .await;
    assert!(restricted.contains("* OK [CLOSED]"), "{restricted}");
    assert!(!restricted.contains("VANISHED"), "{restricted}");
    assert!(restricted.contains("UID 4 "), "{restricted}");
    // Mauvaise UIDVALIDITY : rien de plus que la sélection
    let other = client
        .command(
            "d",
            &format!("SELECT INBOX (QRESYNC ({} {known}))", validity + 1),
        )
        .await;
    assert!(
        !other.contains("VANISHED") && !other.contains("FETCH"),
        "{other}"
    );
    // seq-match-data de longueurs différentes : BAD
    let unequal = client
        .command(
            "e",
            &format!("SELECT INBOX (QRESYNC ({validity} {known} 1:5 (1:3 1:4)))"),
        )
        .await;
    assert!(last(&unequal).starts_with("e BAD"), "{unequal}");
    let matched = client
        .command(
            "f",
            &format!("SELECT INBOX (QRESYNC ({validity} {known} 1:5 (1:3 1,3,4)))"),
        )
        .await;
    assert!(matched.contains("* VANISHED (EARLIER) 2"), "{matched}");

    // UID FETCH … (CHANGEDSINCE m VANISHED)
    let fetched = client
        .command(
            "g",
            &format!("UID FETCH 1:* (FLAGS) (CHANGEDSINCE {known} VANISHED)"),
        )
        .await;
    assert!(fetched.contains("* VANISHED (EARLIER) 2"), "{fetched}");
    assert!(fetched.contains("UID 4 "), "{fetched}");
    assert!(!fetched.contains("UID 1 "), "{fetched}");

    // Effacements de la session et d'ailleurs : VANISHED, jamais EXPUNGE
    client
        .command("h", "UID STORE 5 +FLAGS.SILENT (\\Deleted)")
        .await;
    let expunged = client.command("i", "EXPUNGE").await;
    assert!(expunged.contains("* VANISHED 5"), "{expunged}");
    assert!(!expunged.contains("EXPUNGE\n"), "{expunged}");
    expunge(&jean, 3).await;
    let noop = client.command("j", "NOOP").await;
    assert!(noop.contains("* VANISHED 3"), "{noop}");

    // Pierres tombales purgées (plancher du compte) : VANISHED = UID connus moins présents
    bench
        .run(&format!(
            "UPDATE {} SET changes_floor = modseq;",
            jean.account
        ))
        .await;
    let fallback = client
        .command(
            "k",
            &format!("SELECT INBOX (QRESYNC ({validity} {known} 1:9))"),
        )
        .await;
    assert!(
        fallback.contains("* VANISHED (EARLIER) 2:3,5"),
        "{fallback}"
    );
    assert!(
        fallback.contains("UID 1 ") && fallback.contains("UID 4 "),
        "{fallback}"
    );
    assert!(last(&fallback).starts_with("k OK"), "{fallback}");
    let fetched = client
        .command("l", "UID FETCH 1:* (FLAGS) (CHANGEDSINCE 1 VANISHED)")
        .await;
    assert!(fetched.contains("* VANISHED (EARLIER) 2:3,5"), "{fetched}");
    assert!(last(&fetched).starts_with("l OK"), "{fetched}");
}

/// Attente entre une remise et son annonce, à lancer seule : la durée dépend de la machine.
#[tokio::test]
#[ignore = "mesures, binaire optimisé, à la main"]
async fn idle_announces_within_a_second() {
    let (bench, jean) = jean_bench().await;
    let hub = ChangeHub::default();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let server = serve_jean(&bench, &jean, ImapConfig::default(), hub.clone()).await;
    let (mut idle, _) = Client::connect(&server).await;
    idle.login("jean@alpha.test").await;
    idle.command("a", "SELECT INBOX").await;
    idle.send("b IDLE\r\n").await;
    assert_eq!(idle.line().await.as_deref(), Some("+ idling"));
    let (mut deposits, mut lives, mut reads, mut totals) = (vec![], vec![], vec![], vec![]);
    for _ in 0..20 {
        let mut live = hub.subscribe(&jean.account);
        let started = Instant::now();
        // Requête LIVE reçue par le nœud, puis relecture du dossier par la session
        let ((deposit, live), total) = tokio::join!(
            async {
                tokio::join!(
                    async {
                        deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
                        started.elapsed()
                    },
                    async {
                        live.changed().await;
                        started.elapsed()
                    }
                )
            },
            async {
                read_until_contains(&mut idle, " EXISTS").await;
                started.elapsed()
            }
        );
        deposits.push(deposit);
        lives.push(live.saturating_sub(deposit));
        reads.push(total.saturating_sub(live));
        totals.push(total);
    }
    let line = |name: &str, times: &mut Vec<Duration>| {
        times.sort();
        println!(
            "{name} : p50 {:?}, p95 {:?}, max {:?}",
            times[10], times[18], times[19]
        );
        times[18]
    };
    line("dépôt", &mut deposits);
    line("LIVE après le dépôt", &mut lives);
    line("relecture et annonce", &mut reads);
    let p95 = line("remise → EXISTS", &mut totals);
    assert!(p95 < Duration::from_secs(1), "p95 {p95:?}");
    worker.stop().await;
}

#[tokio::test]
async fn idle_announces_deliveries_expunges_and_flags() {
    let (bench, jean) = jean_bench().await;
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    // Relecture de secours repoussée d'une heure : ce qui arrive vient de la requête LIVE
    let hub = ChangeHub::new(ChangeHubSettings {
        fallback_interval: Duration::from_secs(3_600),
        ..ChangeHubSettings::default()
    });
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let config = ImapConfig {
        max_connections_per_account: 2,
        ..ImapConfig::default()
    };
    let server = serve_jean(&bench, &jean, config, hub.clone()).await;

    let (mut idle, _) = Client::connect(&server).await;
    idle.login("jean@alpha.test").await;
    idle.command("a", "SELECT INBOX").await;
    idle.send("b IDLE\r\n").await;
    assert_eq!(idle.line().await.as_deref(), Some("+ idling"));

    // Remises pendant la veille : chacune annoncée, dans l'ordre
    for round in 0..20 {
        deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
        let exists = read_until_contains(&mut idle, " EXISTS").await;
        assert!(
            exists.contains(&format!("* {} EXISTS", round + 2)),
            "{exists}"
        );
    }

    // Une seconde session (même compte) efface et marque : EXPUNGE et FETCH (FLAGS)
    let (mut other, _) = Client::connect(&server).await;
    other.login("jean@alpha.test").await;
    other.command("a", "SELECT INBOX").await;
    other
        .command("b", "UID STORE 1 +FLAGS.SILENT (\\Deleted)")
        .await;
    other.command("c", "UID EXPUNGE 1").await;
    let expunged = read_until_contains(&mut idle, "EXPUNGE").await;
    assert!(expunged.contains("* 1 EXPUNGE"), "{expunged}");
    other
        .command("d", "UID STORE 2 +FLAGS.SILENT (\\Flagged)")
        .await;
    let flags = read_until_contains(&mut idle, "FETCH").await;
    assert!(
        flags.contains("* 1 FETCH (FLAGS (\\Flagged) UID 2)"),
        "{flags}"
    );

    // Rafale de 100 changements : relectures regroupées, une par intervalle de 100 ms au plus
    let before = server.handler.snapshot()["idle.notified_reads"];
    let burst = Instant::now();
    for round in 0..100 {
        let operation = if round % 2 == 0 { "+" } else { "-" };
        other
            .command(
                "e",
                &format!("UID STORE 3 {operation}FLAGS.SILENT (\\Seen)"),
            )
            .await;
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let windows = u64::try_from(burst.elapsed().as_millis() / 100).expect("durée");
    let reads = server.handler.snapshot()["idle.notified_reads"] - before;
    println!(
        "IDLE, rafale : 100 changements en {:?}, {reads} relectures",
        burst.elapsed()
    );
    assert!(
        reads <= windows + 2,
        "{reads} relectures pour 100 changements en {windows} intervalles"
    );

    // Limite de connexions du compte, veille comprise
    let (mut third, _) = Client::connect(&server).await;
    let refused = third.login("jean@alpha.test").await;
    assert!(refused.contains("NO [LIMIT]"), "{refused}");

    // DONE termine la veille ; une autre ligne la termine par BAD
    idle.send("DONE\r\n").await;
    let done = idle.until("b").await;
    assert!(last(&done).starts_with("b OK IDLE"), "{done}");
    idle.command("c", "ENABLE QRESYNC").await;
    idle.send("d IDLE\r\n").await;
    read_until_contains(&mut idle, "+ idling").await;
    other
        .command("f", "UID STORE 4 +FLAGS.SILENT (\\Deleted)")
        .await;
    other.command("g", "UID EXPUNGE 4").await;
    let vanished = read_until_contains(&mut idle, "VANISHED").await;
    assert!(vanished.contains("* VANISHED 4"), "{vanished}");
    idle.send("NOPE\r\n").await;
    let bad = idle.until("d").await;
    assert!(last(&bad).starts_with("d BAD"), "{bad}");
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["sessions_idle"], 0, "{snapshot:?}");
    assert!(snapshot["changes.wakeups"] > 0, "{snapshot:?}");
    worker.stop().await;
    assert!(!hub.is_live());
}

#[tokio::test]
async fn idle_retries_a_failed_refresh_until_the_delivery_is_announced() {
    let (bench, jean) = jean_bench().await;
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let hub = ChangeHub::default();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let unavailable = Arc::new(AtomicBool::new(false));
    let server = serve_with_flags(
        &bench,
        &jean,
        ImapConfig::default(),
        hub.clone(),
        Arc::new(AtomicBool::new(false)),
        unavailable.clone(),
    )
    .await;
    let (mut idle, _) = Client::connect(&server).await;
    idle.login("jean@alpha.test").await;
    idle.command("a", "SELECT INBOX").await;
    idle.send("b IDLE\r\n").await;
    assert_eq!(idle.line().await.as_deref(), Some("+ idling"));

    // Base indisponible pendant la remise : la relecture échoue, la notification reste due
    unavailable.store(true, Ordering::SeqCst);
    let before = server.handler.snapshot()["idle.refresh_failures"];
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let started = Instant::now();
    while server.handler.snapshot()["idle.refresh_failures"] == before {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "relecture tentée"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    // Base revenue (requête LIVE toujours active) : EXISTS sans autre changement
    unavailable.store(false, Ordering::SeqCst);
    let exists = tokio::time::timeout(
        Duration::from_secs(10),
        read_until_contains(&mut idle, " EXISTS"),
    )
    .await
    .expect("EXISTS annoncé après la reprise");
    assert!(exists.contains("* 2 EXISTS"), "{exists}");
    assert!(hub.is_live());
    idle.send("DONE\r\n").await;
    let done = idle.until("b").await;
    assert!(last(&done).starts_with("b OK IDLE"), "{done}");
    worker.stop().await;
}

#[tokio::test]
async fn end_of_command_announcement_stays_due_while_the_base_is_unavailable() {
    let (bench, jean) = jean_bench().await;
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let hub = ChangeHub::default();
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    let unavailable = Arc::new(AtomicBool::new(false));
    let server = serve_with_flags(
        &bench,
        &jean,
        ImapConfig::default(),
        hub.clone(),
        Arc::new(AtomicBool::new(false)),
        unavailable.clone(),
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "SELECT INBOX").await;

    // Remise signalée pendant que la base est indisponible : la commande suivante (sans
    // lecture propre) ne peut pas relire la vue, l'annonce reste due
    unavailable.store(true, Ordering::SeqCst);
    let wakeups = server.handler.snapshot()["changes.wakeups"];
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let started = Instant::now();
    while server.handler.snapshot()["changes.wakeups"] == wakeups {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "notification reçue"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let failures = server.handler.snapshot()["idle.refresh_failures"];
    let missed = client.command("b", "CAPABILITY").await;
    assert!(!missed.contains("EXISTS"), "{missed}");
    assert!(
        server.handler.snapshot()["idle.refresh_failures"] > failures,
        "échec compté"
    );
    // Base revenue : la commande suivante annonce la remise, sans nouveau changement
    unavailable.store(false, Ordering::SeqCst);
    let announced = client.command("c", "CAPABILITY").await;
    assert!(announced.contains("* 2 EXISTS"), "{announced}");
    assert!(last(&announced).starts_with("c OK"), "{announced}");
    worker.stop().await;
}

#[tokio::test]
async fn idle_falls_back_to_rereading_without_a_live_query_and_the_probe_says_so() {
    let (bench, jean) = jean_bench().await;
    let settings = ChangeHubSettings {
        fallback_interval: Duration::from_millis(300),
        probe_interval: Duration::from_secs(60),
        reconnect_delay: Duration::from_millis(50),
        degraded_after: Duration::from_millis(100),
        ..ChangeHubSettings::default()
    };
    let hub = ChangeHub::new(settings);
    let server = serve_jean(&bench, &jean, ImapConfig::default(), hub.clone()).await;
    let probe =
        MailHealthCheck::new(bench.system.clone(), bench.storage.clone()).with_changes(hub.clone());
    let ctx = ModuleContext::new(lyxal_mail::MODULE_ID);
    tokio::time::sleep(Duration::from_millis(150)).await;
    let degraded = probe.check(&ctx).await.expect("sonde");
    assert_eq!(degraded.status, HealthStatus::Degraded, "{degraded:?}");
    assert!(
        degraded
            .message
            .as_deref()
            .unwrap_or_default()
            .contains("LIVE"),
        "{degraded:?}"
    );

    // Aucune requête LIVE : la veille relit son dossier toutes les 300 ms
    let (mut idle, _) = Client::connect(&server).await;
    idle.login("jean@alpha.test").await;
    idle.command("a", "SELECT INBOX").await;
    idle.send("b IDLE\r\n").await;
    read_until_contains(&mut idle, "+ idling").await;
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let exists = read_until_contains(&mut idle, "EXISTS").await;
    assert!(exists.contains("* 1 EXISTS"), "{exists}");
    assert!(server.handler.snapshot()["idle.fallback_reads"] > 0);

    // Worker démarré : requête ouverte, sessions réveillées, sonde saine
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 1).await;
    assert!(hub.live_query(Feed::Accounts).is_some());
    let healthy = probe.check(&ctx).await.expect("sonde");
    assert_eq!(healthy.status, HealthStatus::Healthy, "{healthy:?}");
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let exists = read_until_contains(&mut idle, "EXISTS").await;
    assert!(exists.contains("* 2 EXISTS"), "{exists}");

    // Requête coupée (worker arrêté) puis rouverte : nouvelle génération, veille tenue
    worker.stop().await;
    assert!(!hub.is_live());
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let exists = read_until_contains(&mut idle, "EXISTS").await;
    assert!(exists.contains("* 3 EXISTS"), "{exists}");
    let worker = run_worker(&hub, &bench);
    until_live(&hub, 2).await;
    // Contrôle de la requête à la demande : toujours enregistrée par la base
    hub.probe_live();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(hub.is_live() && hub.generation() == 2);
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let exists = read_until_contains(&mut idle, "EXISTS").await;
    assert!(exists.contains("* 4 EXISTS"), "{exists}");
    idle.send("DONE\r\n").await;
    assert!(last(&idle.until("b").await).starts_with("b OK"));
    worker.stop().await;
}

#[tokio::test]
async fn idle_keepalive_timeout_and_revocation_in_simulated_time() {
    let (bench, jean) = jean_bench().await;
    let revoked = Arc::new(AtomicBool::new(false));
    let config = ImapConfig {
        idle_timeout: Duration::from_secs(300),
        idle_keepalive: Duration::from_secs(120),
        ..ImapConfig::default()
    };
    let server = serve_with_flags(
        &bench,
        &jean,
        config,
        ChangeHub::default(),
        revoked.clone(),
        Arc::new(AtomicBool::new(false)),
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.send("a IDLE\r\n").await;
    assert_eq!(client.line().await.as_deref(), Some("+ idling"));
    let (mut second, _) = Client::connect(&server).await;
    second.login("jean@alpha.test").await;

    // Temps simulé : signes de vie à 120 et 240 s, fin de la veille à 300 s
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    assert_eq!(untimed_line(&mut client).await, "* OK Still here");
    assert!(started.elapsed() >= Duration::from_secs(119));
    assert_eq!(untimed_line(&mut client).await, "* OK Still here");
    let bye = untimed_line(&mut client).await;
    assert!(bye.starts_with("* BYE"), "{bye}");
    assert!(started.elapsed() >= Duration::from_secs(299));

    // Une seconde veille, dont la session est révoquée, se ferme au contrôle suivant (30 s)
    let revoked_at = tokio::time::Instant::now();
    revoked.store(true, Ordering::SeqCst);
    second.send("b IDLE\r\n").await;
    assert_eq!(untimed_line(&mut second).await, "+ idling");
    let line = untimed_line(&mut second).await;
    assert_eq!(line, "* BYE Authentication no longer valid.");
    // Premier contrôle (30 s après le début de la veille), avant le second (60 s) ; l'horloge
    // simulée peut sauter jusqu'au prochain minuteur pendant un échange sur la socket
    assert!(
        revoked_at.elapsed() < Duration::from_secs(60),
        "{:?}",
        revoked_at.elapsed()
    );
    tokio::time::resume();
    assert_eq!(server.handler.snapshot()["idle.timeouts"], 1);
}

#[tokio::test]
async fn two_nodes_on_one_base_see_each_others_changes() {
    let (bench, jean) = jean_bench().await;
    let (hub_a, hub_b) = (ChangeHub::default(), ChangeHub::default());
    let (worker_a, worker_b) = (run_worker(&hub_a, &bench), run_worker(&hub_b, &bench));
    until_live(&hub_a, 1).await;
    until_live(&hub_b, 1).await;
    let node_a = serve_jean(&bench, &jean, ImapConfig::default(), hub_a).await;
    let node_b = serve_jean(&bench, &jean, ImapConfig::default(), hub_b).await;

    let (mut idle, _) = Client::connect(&node_b).await;
    idle.login("jean@alpha.test").await;
    idle.command("a", "SELECT INBOX").await;
    idle.send("b IDLE\r\n").await;
    read_until_contains(&mut idle, "+ idling").await;

    // Dépôt par une session du nœud A : EXISTS sur le nœud B
    let (mut writer, _) = Client::connect(&node_a).await;
    writer.login("jean@alpha.test").await;
    let started = Instant::now();
    writer
        .send(&format!("c APPEND INBOX {{{}}}\r\n", MESSAGE.len()))
        .await;
    read_until_contains(&mut writer, "+").await;
    writer.send(&format!("{MESSAGE}\r\n")).await;
    let appended = writer.until("c").await;
    assert!(last(&appended).starts_with("c OK [APPENDUID"), "{appended}");
    let exists = read_until_contains(&mut idle, "EXISTS").await;
    let elapsed = started.elapsed();
    println!("IDLE, autre nœud : dépôt → EXISTS {elapsed:?}");
    assert!(exists.contains("* 1 EXISTS"), "{exists}");
    assert!(elapsed < Duration::from_secs(2), "{elapsed:?}");
    idle.send("DONE\r\n").await;
    idle.until("b").await;
    worker_a.stop().await;
    worker_b.stop().await;
}

#[tokio::test]
async fn session_writes_are_replayed_while_deliveries_flow() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "SELECT INBOX").await;

    // Remises au rythme visé de 50 par seconde pendant 3 s ; drapeaux toutes les 100 ms
    let duration = Duration::from_secs(3);
    let deliveries = {
        let ingest = bench.ingest.clone();
        let store = jean.store.clone();
        let account = jean.account.clone();
        let inbox = jean.inbox.clone();
        tokio::spawn(async move {
            let started = Instant::now();
            let mut delivered = 0u32;
            let mut tick = tokio::time::interval(Duration::from_millis(20));
            while started.elapsed() < duration {
                tick.tick().await;
                ingest
                    .deliver(
                        &store,
                        Delivery {
                            account: account.clone(),
                            mailbox: inbox.clone(),
                            raw: Bytes::from_static(b"From: a@b.test\r\nSubject: r\r\n\r\nx\r\n"),
                            received_at: None,
                            flags: DeliveryFlags::default(),
                        },
                    )
                    .await
                    .expect("remise concurrente");
                delivered += 1;
            }
            (delivered, started.elapsed())
        })
    };
    let started = Instant::now();
    let mut stores = 0;
    while started.elapsed() < duration {
        let operation = if stores % 2 == 0 { "+" } else { "-" };
        let stored = client
            .command("b", &format!("UID STORE 1 {operation}FLAGS (\\Seen)"))
            .await;
        assert!(last(&stored).starts_with("b OK"), "{stored}");
        stores += 1;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let (delivered, elapsed) = deliveries.await.expect("remises");
    let snapshot = server.handler.snapshot();
    println!(
        "conflits : {delivered} remises en {elapsed:?} ({:.0} par s), {stores} STORE, rejoués {}, refusés {}",
        f64::from(delivered) / elapsed.as_secs_f64(),
        snapshot["conflicts_replayed"],
        snapshot["conflicts_refused"]
    );
    assert_eq!(snapshot["conflicts_refused"], 0, "{snapshot:?}");
}
