// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de bout en bout de `SORT`, `THREAD` et POP3 (plan du lot 9, §9.4 ; sous-lot 9f), hors
//! CI : essai `#[ignore]`, à lancer à la main sur un binaire optimisé,
//!
//! ```text
//! cargo test -p lyxal_mail --release --test it -- --ignored --nocapture --test-threads 1 keys_load
//! ```
//!
//! Base embarquée, ou serveur SurrealDB réel avec `LYXAL_SURREAL_WS_URL` (voir `measures.rs`) ;
//! clients scriptés et serveurs dans le même processus, sur de vraies sockets locales, sessions
//! au nom de l'utilisateur. Boîte de réception de jean de `LYXAL_SORT_LOAD_MESSAGES` messages
//! (100 000 par défaut) chargée par écriture directe sous la session système, avec des clés de tri
//! et des fils variés (comme `bench_mail_module.py --sort-thread`), un message sur trois lu ;
//! boîte de réception de paul de `LYXAL_POP3_LOAD_MESSAGES` messages (50 000 par défaut), puis
//! 20 messages réels de 10 Kio déposés par le service (contenu chiffré). Objectifs du §9.4 :
//! `SORT (DATE) UTF-8 ALL` ≤ 3 s et `THREAD=REFERENCES UTF-8 ALL` ≤ 5 s sur 100 000 messages,
//! `STAT` d'une boîte de 50 000 messages ≤ 2 s (authentification et photographie comprises),
//! `RETR` de 10 Kio p95 ≤ 60 ms.

use lyxal_mail::changes::ChangeHub;
use lyxal_mail::imap::ImapConfig;
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::pop3::Pop3Config;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::imap::{serve, Client, Tls, PASSWORD};
use crate::imap_load::{
    deposit, env_count, once, report, sized_message, timed, OpeningAuthenticator,
};
use crate::pop3::{Client as Pop3Client, FakeAuthenticator, Known};
use crate::support::{measure_bench, Bench};

/// Boîte de `total` messages écrits directement (session système), clés de tri et fils variés :
/// sujets de base, adresses, dates d'envoi et décalages, une réponse sur deux rattachée à un
/// message précédent par `References` ; un message sur trois lu.
async fn keyed_load(bench: &Bench, owner: &str, account: &str, inbox: &str, total: usize) {
    bench
        .run(&format!(
            "DEFINE FUNCTION OVERWRITE fn::charge_cles($count: int) -> array {{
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
                "FOR $c IN fn::charge_cles({batch}) {{
                    LET $box = (SELECT uid_next FROM ONLY {inbox});
                    LET $n = $box.uid_next;
                    LET $m = (SELECT VALUE modseq FROM ONLY {account}) + 1;
                    LET $reply = $n > 1 AND $n % 2 = 0;
                    LET $parent = string::concat('m', <string> ($n - 1 - ($n % 7)), '@charge.test');
                    CREATE fn::mail_message_key({inbox}, $n) CONTENT {{ tenant: auth_organization:alpha, account: {account}, owner: {owner}, mailbox: {inbox},
                        content: $c, origin: 'import', uid: $n, modseq: $m, create_modseq: $m, email_id: <string> rand::uuid::v7(), thread: <string> rand::uuid::v7(),
                        received_at: time::now(), sent_at: d'2026-01-01T00:00:00Z' + <duration> string::concat(<string> (($n * 7919) % 31536000), 's'),
                        sent_offset: (($n % 5) - 2) * 60, size: 4096, keywords: [], seen: $n % 3 = 0,
                        message_id: string::concat('m', <string> $n, '@charge.test'), base_subject: string::concat('Sujet ', <string> ($n % 997)), subject_reply: $reply,
                        sort_from: string::concat('exp', <string> ($n % 13)), sort_to: 'jean', sort_display_from: string::concat('expéditeur ', <string> ($n % 101)),
                        envelope: {{ subject: 'Sujet', from: [{{ name: 'Expéditeur', address: 'exp@ailleurs.test' }}], to: [{{ address: 'jean@alpha.test' }}],
                            in_reply_to: IF $reply {{ [$parent] }} ELSE {{ [] }}, references: IF $reply {{ [$parent] }} ELSE {{ [] }} }},
                        structure: {{ type: 'text/plain', size: 4096, lines: 80 }} }};
                }};"
            ))
            .await;
        done += batch;
    }
}

/// Pic du budget mémoire du nœud pendant `run`, relevé toutes les 2 ms.
async fn peak_during<F: std::future::Future<Output = T>, T>(
    budget: &MemoryBudget,
    run: F,
) -> (T, u64) {
    let peak = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let sampling = {
        let (budget, peak, stop) = (budget.clone(), peak.clone(), stop.clone());
        tokio::spawn(async move {
            while !stop.load(Ordering::Relaxed) {
                peak.fetch_max(budget.used(), Ordering::Relaxed);
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
        })
    };
    let result = run.await;
    stop.store(true, Ordering::Relaxed);
    sampling.await.expect("relevé");
    (result, peak.load(Ordering::Relaxed))
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1 << 20)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesures, binaire optimisé, à la main"]
async fn keys_load() {
    let total = env_count("LYXAL_SORT_LOAD_MESSAGES", 100_000);
    let pop3_total = env_count("LYXAL_POP3_LOAD_MESSAGES", 50_000);
    let repeat = env_count("LYXAL_KEYS_LOAD_REPEAT", 3);
    let (bench, engine) = measure_bench().await;
    println!(
        "Mesures de SORT, THREAD et POP3 (§9.4) : {engine}, boîte de {total} messages, boîte POP3 de {pop3_total} messages"
    );
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let paul = bench.person("paul", "alpha", &domain).await;
    let started = Instant::now();
    keyed_load(
        &bench,
        "auth_identity:jean",
        &jean.account,
        &jean.inbox,
        total,
    )
    .await;
    keyed_load(
        &bench,
        "auth_identity:paul",
        &paul.account,
        &paul.inbox,
        pop3_total,
    )
    .await;
    println!("chargement : {:.1} s", started.elapsed().as_secs_f64());
    let mut real = Vec::new();
    for index in 0..20 {
        real.push(
            deposit(
                &bench,
                &paul.store,
                &paul.account,
                &paul.inbox,
                sized_message(&format!("dix-{index}"), 10 * 1024),
            )
            .await,
        );
    }

    // IMAP : SORT et THREAD de toute la boîte, puis d'un message sur trois (recherche comprise)
    let budget = MemoryBudget::new(512 << 20);
    let server = serve(
        &bench,
        OpeningAuthenticator {
            client: bench.client.clone(),
        },
        ImapConfig::default(),
        Tls::Implicit,
        budget.clone(),
        ChangeHub::default(),
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    timed(
        &mut client,
        "l",
        &format!("LOGIN jean@alpha.test {PASSWORD}"),
    )
    .await;
    let (_, response) = timed(&mut client, "s", "SELECT INBOX").await;
    assert!(
        response.contains(&format!("* {total} EXISTS")),
        "{response}"
    );
    for (name, command, objective) in [
        ("SORT (DATE) UTF-8 ALL", "SORT (DATE) UTF-8 ALL", "≤ 3 s"),
        (
            "SORT (SUBJECT REVERSE SIZE) UTF-8 ALL",
            "SORT (SUBJECT REVERSE SIZE) UTF-8 ALL",
            "—",
        ),
        (
            "SORT (DISPLAYFROM DATE) UTF-8 ALL",
            "SORT (DISPLAYFROM DATE) UTF-8 ALL",
            "—",
        ),
        (
            "THREAD=REFERENCES UTF-8 ALL",
            "THREAD REFERENCES UTF-8 ALL",
            "≤ 5 s",
        ),
        (
            "THREAD=ORDEREDSUBJECT UTF-8 ALL",
            "THREAD ORDEREDSUBJECT UTF-8 ALL",
            "—",
        ),
        (
            "SORT (DATE) UTF-8 SEEN (un message sur trois, recherche comprise)",
            "SORT (DATE) UTF-8 SEEN",
            "—",
        ),
        (
            "THREAD=REFERENCES UTF-8 SEEN (un sur trois, recherche comprise)",
            "THREAD REFERENCES UTF-8 SEEN",
            "—",
        ),
    ] {
        let mut durations = Vec::new();
        let mut peak = 0;
        for index in 0..repeat {
            let ((elapsed, response), used) =
                peak_during(&budget, timed(&mut client, &format!("t{index}"), command)).await;
            assert!(
                response.starts_with("* SORT") || response.starts_with("* THREAD"),
                "{}",
                &response[..response.len().min(200)]
            );
            durations.push(elapsed);
            peak = peak.max(used);
        }
        report(name, &mut durations, objective);
        println!("  pic du budget mémoire : {:.1} Mio", mib(peak));
    }
    drop(client);

    // POP3 : authentification et photographie de la boîte de paul, STAT ; RETR de 10 Kio
    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "paul@alpha.test".into(),
        Known {
            store: paul.store.clone(),
            permitted: true,
            revoked: Arc::new(AtomicBool::new(false)),
        },
    );
    let pop3 = crate::pop3::serve(
        &bench,
        authenticator,
        Pop3Config::default(),
        false,
        MemoryBudget::new(512 << 20),
    )
    .await;
    let messages = pop3_total + real.len();
    let mut stats = Vec::new();
    let mut retrs = Vec::new();
    for _ in 0..repeat.max(5) {
        let (mut client, _) = Pop3Client::connect(&pop3).await;
        let ok = client.command("USER paul@alpha.test").await;
        assert!(ok.starts_with("+OK"), "{ok}");
        let started = Instant::now();
        let pass = client.command(&format!("PASS {PASSWORD}")).await;
        let stat = client.command("STAT").await;
        stats.push(started.elapsed());
        assert!(pass.starts_with("+OK"), "{pass}");
        assert!(stat.starts_with(&format!("+OK {messages} ")), "{stat}");
        for number in pop3_total + 1..=messages {
            let started = Instant::now();
            let (status, lines) = client.multi(&format!("RETR {number}")).await;
            retrs.push(started.elapsed());
            assert!(status.starts_with("+OK"), "{status}");
            assert!(lines.len() > 100);
        }
        assert_eq!(client.command("QUIT").await, "+OK Goodbye.");
    }
    report(
        &format!("POP3 PASS puis STAT, boîte de {messages} messages (photographie comprise)"),
        &mut stats,
        "≤ 2 s",
    );
    report(
        "POP3 RETR n (10 Kio, contenu chiffré)",
        &mut retrs,
        "p95 ≤ 60 ms",
    );
    once("durée totale de l'essai", started.elapsed(), "—");
}
