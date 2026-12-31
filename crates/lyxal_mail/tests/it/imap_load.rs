// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de bout en bout d'IMAP (plan du lot 8, §20 ; sous-lot 8e), hors CI : essai `#[ignore]`,
//! à lancer à la main sur un binaire optimisé,
//!
//! ```text
//! cargo test -p lyxal_mail --release --test it -- --ignored --nocapture --test-threads 1 imap_load
//! ```
//!
//! Base embarquée, ou serveur SurrealDB réel avec `LYXAL_SURREAL_WS_URL` (voir `measures.rs`) ;
//! clients scriptés et serveur dans le même processus, sur de vraies sockets locales. Boîte de
//! réception de `LYXAL_IMAP_LOAD_MESSAGES` messages (100 000 par défaut) chargée par écriture
//! directe sous la session système (gardes et compteurs exécutés ; contenus simulés, comme le banc
//! `bench_mail_module.py --fast-load`), un message sur trois lu, puis 20 messages réels de 10 Kio
//! et un de 25 Mio déposés par le service (contenu chiffré). Chaque connexion ouvre son client
//! SurrealDB au nom de l'utilisateur (clone de la connexion fixe authentifié par un jeton),
//! comme l'authentificateur de l'hôte. Veilles : `LYXAL_IMAP_LOAD_IDLE` sessions (1 000 par
//! défaut).

use async_trait::async_trait;
use bytes::Bytes;
use lyxal_mail::changes::ChangeHub;
use lyxal_mail::imap::ImapConfig;
use lyxal_mail::login::{LoginAttempt, LoginRefusal, MailAuthenticator, MailUser};
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::{Delivery, DeliveryFlags, MailStore};
use std::sync::Arc;
use std::time::{Duration, Instant};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;
use tokio::task::JoinSet;

use crate::imap::{deliver_retrying, last, serve, Client, Tls, PASSWORD};
use crate::imap_sync::run_worker;
use crate::measures::percentile;
use crate::support::{measure_bench, token, Bench};

/// Authentificateur de la mesure : un client SurrealDB au nom de l'utilisateur ouvert à chaque
/// connexion (clone de la connexion fixe, jeton), comme celui de l'hôte.
pub(crate) struct OpeningAuthenticator {
    pub(crate) client: Surreal<Any>,
}

struct OpenedUser {
    store: MailStore,
}

#[async_trait]
impl MailAuthenticator for OpeningAuthenticator {
    async fn authenticate(&self, attempt: LoginAttempt) -> Result<Box<dyn MailUser>, LoginRefusal> {
        if attempt.credentials.password() != PASSWORD.as_bytes() {
            return Err(LoginRefusal::Invalid);
        }
        let user = self.client.clone();
        user.authenticate(token("auth_session:jean", &["mail.mailbox.access"]))
            .await
            .map_err(|_| LoginRefusal::Unavailable)?;
        Ok(Box::new(OpenedUser {
            store: MailStore::new(user),
        }))
    }
}

#[async_trait]
impl MailUser for OpenedUser {
    async fn store(&mut self) -> Result<MailStore, LoginRefusal> {
        Ok(self.store.clone())
    }
}

pub(crate) fn env_count(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// Durée d'une commande, réponse étiquetée `OK` exigée.
pub(crate) async fn timed(client: &mut Client, tag: &str, command: &str) -> (Duration, String) {
    let started = Instant::now();
    let response = client.command(tag, command).await;
    let elapsed = started.elapsed();
    assert!(
        last(&response).starts_with(&format!("{tag} OK")),
        "{command} : {}",
        &response[response.len().saturating_sub(300)..]
    );
    (elapsed, response)
}

pub(crate) fn report(name: &str, durations: &mut [Duration], objective: &str) {
    durations.sort();
    println!(
        "{name} : {} mesures, p50 {:.1} ms, p95 {:.1} ms, max {:.1} ms (objectif {objective})",
        durations.len(),
        percentile(durations, 50),
        percentile(durations, 95),
        percentile(durations, 100),
    );
}

pub(crate) fn once(name: &str, duration: Duration, objective: &str) {
    println!(
        "{name} : {:.1} ms (objectif {objective})",
        duration.as_secs_f64() * 1_000.0
    );
}

/// Mémoire résidente et temps processeur du processus (Linux, `/proc/self`).
fn process_usage() -> Option<(u64, Duration)> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let rss_kib: u64 = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let fields: Vec<&str> = stat.rsplit(')').next()?.split_whitespace().collect();
    let ticks: u64 = fields.get(11)?.parse::<u64>().ok()? + fields.get(12)?.parse::<u64>().ok()?;
    // 100 tops par seconde (USER_HZ de Linux)
    Some((rss_kib * 1024, Duration::from_millis(ticks * 10)))
}

/// Boîte de réception de `total` messages écrits directement (session système).
async fn fast_load(bench: &Bench, account: &str, inbox: &str, total: usize) {
    bench
        .run(&format!(
            "DEFINE FUNCTION OVERWRITE fn::charge_contenus($count: int) -> array {{
                RETURN (<array> (0..$count)).map(|$i| {{
                    LET $content = (CREATE ONLY mail_content CONTENT {{ tenant: auth_organization:alpha, account: {account},
                        key: string::concat(<string> record::id({account}), '/', <string> rand::uuid::v7(), '.eml'), size: 4096, expires_at: time::now() + 1d }});
                    UPDATE $content.id SET state = 'stored', object = storage_object:charge;
                    RETURN $content.id;
                }});
            }};"
        ))
        .await;
    let mut done = 0;
    while done < total {
        let batch = 500.min(total - done);
        bench
            .run(&format!(
                "FOR $c IN fn::charge_contenus({batch}) {{
                    LET $box = (SELECT uid_next FROM ONLY {inbox});
                    LET $m = (SELECT VALUE modseq FROM ONLY {account}) + 1;
                    CREATE fn::mail_message_key({inbox}, $box.uid_next) CONTENT {{ tenant: auth_organization:alpha, account: {account}, owner: auth_identity:jean, mailbox: {inbox},
                        content: $c, origin: 'import', uid: $box.uid_next, modseq: $m, create_modseq: $m, email_id: <string> rand::uuid::v7(), thread: <string> rand::uuid::v7(),
                        received_at: time::now(), size: 4096, keywords: [], message_id: string::concat(<string> record::id($c), '@charge.test'), base_subject: 'Sujet',
                        envelope: {{ subject: 'Sujet', from: [{{ name: 'Expéditeur', address: string::concat('exp', <string> ($box.uid_next % 13), '@ailleurs.test') }}], to: [{{ address: 'jean@alpha.test' }}] }},
                        structure: {{ type: 'text/plain', size: 4096, lines: 80 }} }};
                }};"
            ))
            .await;
        done += batch;
    }
    // Un message sur trois lu
    bench
        .run(&format!(
            "FOR $chunk IN (<array> (0..(<int> math::ceil(<float> {total} / 500.0)))) {{
                LET $uids = (<array> (($chunk * 500 + 1)..math::min([$chunk * 500 + 501, {total} + 1])));
                fn::mail_message_flags_set({{ mailbox: '{inbox}', uids: $uids.filter(|$u| $u % 3 = 0), add: ['$seen'] }});
            }};"
        ))
        .await;
}

pub(crate) async fn deposit(
    bench: &Bench,
    store: &MailStore,
    account: &str,
    inbox: &str,
    raw: Vec<u8>,
) -> i64 {
    deliver_retrying(
        &bench.ingest,
        store,
        Delivery {
            account: account.to_string(),
            mailbox: inbox.to_string(),
            raw: Bytes::from(raw),
            received_at: None,
            flags: DeliveryFlags::default(),
        },
    )
    .await
    .expect("dépôt")
    .uid
}

pub(crate) fn sized_message(id: &str, body_bytes: usize) -> Vec<u8> {
    let mut raw = format!(
        "From: Paul <paul@ailleurs.test>\r\nTo: jean@alpha.test\r\nSubject: Charge {id}\r\nMessage-ID: <{id}@ailleurs.test>\r\n\r\n"
    )
    .into_bytes();
    let line = b"Ligne de texte d'un message de mesure, soixante-dix octets environ.\r\n";
    while raw.len() < body_bytes {
        raw.extend_from_slice(line);
    }
    raw
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesures, binaire optimisé, à la main"]
async fn imap_load() {
    let total = env_count("LYXAL_IMAP_LOAD_MESSAGES", 100_000);
    let idle_sessions = env_count("LYXAL_IMAP_LOAD_IDLE", 1_000);
    let (bench, engine) = measure_bench().await;
    println!("Mesures d'IMAP (§20) : {engine}, boîte de {total} messages");
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let started = Instant::now();
    fast_load(&bench, &jean.account, &jean.inbox, total).await;
    println!("chargement : {:.1} s", started.elapsed().as_secs_f64());
    let mut real = Vec::new();
    for index in 0..20 {
        real.push(
            deposit(
                &bench,
                &jean.store,
                &jean.account,
                &jean.inbox,
                sized_message(&format!("dix-{index}"), 10 * 1024),
            )
            .await,
        );
    }
    let large = deposit(
        &bench,
        &jean.store,
        &jean.account,
        &jean.inbox,
        sized_message("grand", 25 << 20),
    )
    .await;
    for n in 0..200 {
        bench
            .system
            .mailbox_create(lyxal_mail::models::MailboxCreateParams {
                account: Some(jean.account.clone()),
                path: Some(format!("Charge/D{n}")),
                ..Default::default()
            })
            .await
            .expect("dossier");
    }

    let budget = MemoryBudget::new(512 << 20);
    let hub = ChangeHub::default();
    let worker = run_worker(&hub, &bench);
    let server = serve(
        &bench,
        OpeningAuthenticator {
            client: bench.client.clone(),
        },
        ImapConfig {
            max_connections_per_account: 1_000,
            commands_per_minute_per_account: 100_000,
            ..ImapConfig::default()
        },
        Tls::Implicit,
        budget.clone(),
        hub.clone(),
    )
    .await;
    let server = Arc::new(server);

    // Authentification : LOGIN → OK, client au nom de l'utilisateur ouvert
    let mut logins = Vec::new();
    for _ in 0..50 {
        let (mut client, _) = Client::connect(&server).await;
        let (elapsed, _) = timed(
            &mut client,
            "l",
            &format!("LOGIN jean@alpha.test {PASSWORD}"),
        )
        .await;
        logins.push(elapsed);
    }
    report("LOGIN → OK", &mut logins, "p95 ≤ 50 ms");

    let (mut client, _) = Client::connect(&server).await;
    timed(
        &mut client,
        "l",
        &format!("LOGIN jean@alpha.test {PASSWORD}"),
    )
    .await;
    let mut selects = Vec::new();
    for index in 0..5 {
        let (elapsed, response) = timed(&mut client, &format!("s{index}"), "SELECT INBOX").await;
        assert!(
            response.contains(&format!("* {} EXISTS", total + 21)),
            "{response}"
        );
        selects.push(elapsed);
    }
    report(
        &format!("SELECT de {} messages", total + 21),
        &mut selects,
        "p95 ≤ 1,5 s",
    );
    let (elapsed, _) = timed(&mut client, "f1", "UID FETCH 1:* (UID FLAGS MODSEQ)").await;
    once("UID FETCH 1:* (UID FLAGS MODSEQ)", elapsed, "≤ 10 s");
    let mut fifty = Vec::new();
    for index in 0..20 {
        let start = 1 + index * 1_000;
        let (elapsed, _) = timed(
            &mut client,
            &format!("f{index}"),
            &format!(
                "UID FETCH {start}:{} (ENVELOPE BODYSTRUCTURE INTERNALDATE RFC822.SIZE FLAGS)",
                start + 49
            ),
        )
        .await;
        fifty.push(elapsed);
    }
    report(
        "UID FETCH de 50 messages (métadonnées)",
        &mut fifty,
        "p95 ≤ 150 ms",
    );
    let mut bodies = Vec::new();
    for (index, uid) in real.iter().enumerate() {
        let (elapsed, _) = timed(
            &mut client,
            &format!("b{index}"),
            &format!("UID FETCH {uid} BODY.PEEK[]"),
        )
        .await;
        bodies.push(elapsed);
    }
    report(
        "UID FETCH n BODY.PEEK[] (10 Kio)",
        &mut bodies,
        "p95 ≤ 30 ms",
    );
    let mut stores = Vec::new();
    for (index, uid) in real.iter().enumerate() {
        let (elapsed, _) = timed(
            &mut client,
            &format!("w{index}"),
            &format!("UID STORE {uid} +FLAGS (\\Seen)"),
        )
        .await;
        stores.push(elapsed);
    }
    report("UID STORE n +FLAGS (\\Seen)", &mut stores, "p95 ≤ 30 ms");
    let mut lists = Vec::new();
    for index in 0..20 {
        let (elapsed, response) = timed(
            &mut client,
            &format!("li{index}"),
            "LIST \"\" \"*\" RETURN (STATUS (MESSAGES UNSEEN))",
        )
        .await;
        assert!(response.matches("* LIST").count() >= 200, "{response}");
        lists.push(elapsed);
    }
    report(
        "LIST \"\" \"*\" RETURN (STATUS …), 200 dossiers et plus",
        &mut lists,
        "p95 ≤ 100 ms",
    );
    let (elapsed, _) = timed(&mut client, "q1", "SEARCH UNSEEN").await;
    once("SEARCH UNSEEN", elapsed, "≤ 2 s");
    let (elapsed, _) = timed(&mut client, "q2", "SEARCH UNSEEN UNDELETED").await;
    once("SEARCH UNSEEN UNDELETED", elapsed, "—");
    let (elapsed, _) = timed(&mut client, "q3", "SEARCH FROM \"exp7@\"").await;
    once("SEARCH FROM \"x\"", elapsed, "≤ 10 s");
    let (elapsed, _) = timed(
        &mut client,
        "q4",
        &format!("UID SEARCH UID {}:* BODY ligne", real[0]),
    )
    .await;
    once(
        "UID SEARCH UID n:* BODY (texte de 21 messages, 25,2 Mio)",
        elapsed,
        "—",
    );

    // 25 Mio lus en flux par 50 sessions simultanées : mémoire sous le budget, rendue ensuite
    let before = budget.used();
    let peak = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let sampling = {
        let (budget, peak) = (budget.clone(), peak.clone());
        tokio::spawn(async move {
            loop {
                peak.fetch_max(budget.used(), std::sync::atomic::Ordering::Relaxed);
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
    };
    let started = Instant::now();
    let mut readers = JoinSet::new();
    for _ in 0..50 {
        let server = server.clone();
        readers.spawn(async move {
            let (mut client, _) = Client::connect(&server).await;
            timed(
                &mut client,
                "l",
                &format!("LOGIN jean@alpha.test {PASSWORD}"),
            )
            .await;
            timed(&mut client, "e", "EXAMINE INBOX").await;
            let (_, response) =
                timed(&mut client, "g", &format!("UID FETCH {large} BODY.PEEK[]")).await;
            assert!(response.len() > 25 << 20);
        });
    }
    while let Some(done) = readers.join_next().await {
        done.expect("lecteur");
    }
    sampling.abort();
    tokio::time::sleep(Duration::from_millis(200)).await;
    println!(
        "25 Mio × 50 sessions : {:.1} s, pic du budget {:.1} Mio sur {} Mio, avant {:.1} Mio, après {:.1} Mio",
        started.elapsed().as_secs_f64(),
        peak.load(std::sync::atomic::Ordering::Relaxed) as f64 / f64::from(1 << 20),
        budget.limit() >> 20,
        before as f64 / f64::from(1 << 20),
        budget.used() as f64 / f64::from(1 << 20),
    );

    // Veille : délai entre un dépôt et `* n EXISTS`
    let (mut idle, _) = Client::connect(&server).await;
    timed(&mut idle, "l", &format!("LOGIN jean@alpha.test {PASSWORD}")).await;
    timed(&mut idle, "s", "SELECT Archive").await;
    let mut delays = Vec::new();
    for index in 0..20 {
        idle.send(&format!("i{index} IDLE\r\n")).await;
        assert_eq!(idle.line().await.as_deref(), Some("+ idling"));
        let sent = Instant::now();
        deposit(
            &bench,
            &jean.store,
            &jean.account,
            &jean.archive,
            sized_message(&format!("veille-{index}"), 512),
        )
        .await;
        let line = idle.line().await.unwrap_or_default();
        assert!(line.ends_with("EXISTS"), "{line}");
        delays.push(sent.elapsed());
        idle.send("DONE\r\n").await;
        idle.until(&format!("i{index}")).await;
    }
    report(
        "dépôt → * n EXISTS en veille (même nœud, dépôt compris)",
        &mut delays,
        "p95 ≤ 1 s",
    );

    // EXPUNGE de 10 000 messages \Deleted dans le dossier chargé
    let marked = (total / 10).min(10_000);
    for chunk in 0..marked.div_ceil(500) {
        let uids: Vec<String> = (chunk * 500..((chunk + 1) * 500).min(marked))
            .map(|n| ((n + 1) * 10).to_string())
            .collect();
        timed(
            &mut client,
            &format!("d{chunk}"),
            &format!("UID STORE {} +FLAGS.SILENT (\\Deleted)", uids.join(",")),
        )
        .await;
    }
    let (elapsed, response) = timed(&mut client, "x", "EXPUNGE").await;
    let announced = response
        .lines()
        .filter(|line| line.starts_with("* ") && line.ends_with(" EXPUNGE"))
        .count();
    assert_eq!(announced, marked, "effacements annoncés");
    once(
        &format!("EXPUNGE de {marked} messages \\Deleted"),
        elapsed,
        "≤ 30 s",
    );

    // Sessions en veille, seules ouvertes sur le compte (plafond par compte : 1 000)
    drop(client);
    drop(idle);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let before_idle = process_usage();
    let budget_before = budget.used();
    let mut sleepers = Vec::with_capacity(idle_sessions);
    for index in 0..idle_sessions {
        let (mut client, _) = Client::connect(&server).await;
        timed(
            &mut client,
            "l",
            &format!("LOGIN jean@alpha.test {PASSWORD}"),
        )
        .await;
        timed(&mut client, "s", "SELECT Archive").await;
        client.send(&format!("i{index} IDLE\r\n")).await;
        assert_eq!(client.line().await.as_deref(), Some("+ idling"));
        sleepers.push(client);
    }
    let settled = process_usage();
    tokio::time::sleep(Duration::from_secs(10)).await;
    let after = process_usage();
    if let (Some((rss_before, _)), Some((rss, cpu_start)), Some((_, cpu_end))) =
        (before_idle, settled, after)
    {
        println!(
            "{idle_sessions} sessions en veille : budget {:.1} Mio de plus ({:.1} % de {} Mio), mémoire résidente {:.1} Mio de plus, processeur au repos {:.2} % d'un cœur sur 10 s",
            (budget.used().saturating_sub(budget_before)) as f64 / f64::from(1 << 20),
            (budget.used().saturating_sub(budget_before)) as f64 * 100.0 / budget.limit() as f64,
            budget.limit() >> 20,
            rss.saturating_sub(rss_before) as f64 / f64::from(1 << 20),
            (cpu_end.saturating_sub(cpu_start)).as_secs_f64() * 100.0 / 10.0,
        );
    }
    drop(sleepers);
    worker.stop().await;
}
