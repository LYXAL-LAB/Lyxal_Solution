// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de l'index plein texte sur de **vrais messages** (plan du lot 9, §9.4 ; sous-lot 9f),
//! hors CI : essai `#[ignore]`, à lancer à la main sur un binaire optimisé,
//!
//! ```text
//! LYXAL_REAL_MBOX=.sources/imaptest/dovecot-crlf \
//!     cargo test -p lyxal_mail --release --test it -- --ignored --nocapture --test-threads 1 index_load
//! ```
//!
//! Corpus : une boîte mbox désignée par `LYXAL_REAL_MBOX` (par exemple `dovecot-crlf`, messages
//! de la liste de diffusion de Dovecot que `scripts/conformance/imaptest.sh` télécharge et
//! vérifie ; jamais versée dans le dépôt), lue `LYXAL_REAL_COPIES` fois (1 par défaut). Base
//! embarquée, ou serveur SurrealDB réel avec `LYXAL_SURREAL_WS_URL` (voir `measures.rs`) ; avec
//! `LYXAL_SURREAL_DATA_DIR` (dossier RocksDB du serveur), place occupée relevée avant et après
//! (avant tout compactage). Mesures : dépôt des messages sans index ; rattrapage par le worker
//! (un nœud, lots de 32) ; volume des jetons ; dépôt avec indexation à la remise comparé au
//! dépôt sans index ; `SEARCH BODY` d'un mot fréquent et d'un mot rare au nom de l'utilisateur.
//! Rien du corpus n'est écrit : seuls des nombres sont affichés.

use bytes::Bytes;
use lyxal_mail::changes::ChangeHub;
use lyxal_mail::imap::ImapConfig;
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::{Delivery, DeliveryFlags, MailIngest, SearchIndex, SearchSettings};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::imap::{deliver_retrying, serve_with_search, Client, FakeAuthenticator, Known, Tls};
use crate::imap_load::{env_count, once, report, timed};
use crate::support::{measure_bench, Bench, Person};

/// Messages d'une boîte mbox (séparateur `From ` en début de ligne, après une ligne vide ou au
/// début du fichier), fins de ligne gardées ; la ligne vide qui précède un séparateur est
/// retirée.
fn mbox_messages(raw: &[u8]) -> Vec<Vec<u8>> {
    let mut messages = Vec::new();
    let mut current: Option<Vec<u8>> = None;
    for line in raw.split_inclusive(|byte| *byte == b'\n') {
        if line.starts_with(b"From ") {
            if let Some(mut message) = current.take() {
                for end in [&b"\r\n"[..], &b"\n"[..]] {
                    if message.ends_with(end) && message.len() > end.len() {
                        message.truncate(message.len() - end.len());
                        break;
                    }
                }
                messages.push(message);
            }
            current = Some(Vec::new());
        } else if let Some(message) = current.as_mut() {
            message.extend_from_slice(line);
        }
    }
    messages.extend(current);
    messages.retain(|message| !message.is_empty());
    messages
}

fn index(bench: &Bench) -> SearchIndex {
    SearchIndex::new(
        bench.system.clone(),
        bench.storage.clone(),
        bench.file_keys.clone(),
        SearchSettings::default(),
    )
}

/// Dépose `raw` dans la boîte de réception ; `None` si le message est refusé (illisible).
async fn deposit(ingest: &MailIngest, person: &Person, raw: &[u8]) -> Option<Duration> {
    let started = Instant::now();
    deliver_retrying(
        ingest,
        &person.store,
        Delivery {
            account: person.account.clone(),
            mailbox: person.inbox.clone(),
            raw: Bytes::from(raw.to_vec()),
            received_at: None,
            flags: DeliveryFlags::default(),
        },
    )
    .await
    .ok()
    .map(|_| started.elapsed())
}

/// Taille d'un dossier, en Mio.
fn directory_mib(path: &Path) -> f64 {
    fn walk(path: &Path) -> u64 {
        std::fs::read_dir(path)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| match entry.metadata() {
                        Ok(meta) if meta.is_dir() => walk(&entry.path()),
                        Ok(meta) => meta.len(),
                        Err(_) => 0,
                    })
                    .sum()
            })
            .unwrap_or(0)
    }
    walk(path) as f64 / f64::from(1 << 20)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesures sur un corpus extérieur, binaire optimisé, à la main"]
async fn index_load() {
    let path = std::env::var("LYXAL_REAL_MBOX").expect("LYXAL_REAL_MBOX : boîte mbox du corpus");
    let copies = env_count("LYXAL_REAL_COPIES", 1);
    let data_dir = std::env::var("LYXAL_SURREAL_DATA_DIR").ok();
    let corpus = mbox_messages(&std::fs::read(&path).expect("corpus lisible"));
    let corpus_bytes: usize = corpus.iter().map(Vec::len).sum();
    let (bench, engine) = measure_bench().await;
    println!(
        "Index sur de vrais messages (§9.4) : {engine}, {} messages × {copies} ({:.1} Mio par copie, {:.1} Kio en moyenne)",
        corpus.len(),
        corpus_bytes as f64 / f64::from(1 << 20),
        corpus_bytes as f64 / corpus.len().max(1) as f64 / 1024.0
    );
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let before = data_dir.as_deref().map(|dir| directory_mib(Path::new(dir)));

    // Dépôt sans index (le worker rattrapera)
    let started = Instant::now();
    let mut deposited = 0_usize;
    let mut refused = 0_usize;
    for _ in 0..copies {
        for raw in &corpus {
            match deposit(&bench.ingest, &jean, raw).await {
                Some(_) => deposited += 1,
                None => refused += 1,
            }
        }
    }
    let elapsed = started.elapsed();
    println!(
        "dépôt sans index : {deposited} messages en {:.1} s ({:.0} par seconde), {refused} refusés (illisibles)",
        elapsed.as_secs_f64(),
        deposited as f64 / elapsed.as_secs_f64()
    );
    let after_deposit = data_dir.as_deref().map(|dir| directory_mib(Path::new(dir)));

    // Rattrapage par le worker d'un nœud
    let index = index(&bench);
    let started = Instant::now();
    let mut indexed = 0_usize;
    loop {
        let done = index.index_pending().await.expect("lot du worker");
        if done == 0 {
            break;
        }
        indexed += done;
    }
    let elapsed = started.elapsed();
    let metrics = index.snapshot();
    println!(
        "rattrapage par le worker (un nœud) : {indexed} contenus en {:.1} s, {:.0} par seconde (objectif ≥ 100 messages de 10 Kio par seconde) ; indexés {}, en échec {}, pièces jointes lues {}, non lues {}, illisibles {}, PDF chiffrés {}",
        elapsed.as_secs_f64(),
        indexed as f64 / elapsed.as_secs_f64(),
        metrics["search_indexed"],
        metrics["search_failed"],
        metrics["search_attachments_read"],
        metrics["search_attachments_unread"],
        metrics["search_attachments_unreadable"],
        metrics["search_pdf_encrypted"],
    );
    let documents = format!(
        "FROM mail_search_doc WHERE account = {} AND state = 'indexed'",
        jean.account
    );
    let count =
        |expression: &str| format!("RETURN math::sum(SELECT VALUE {expression} {documents});");
    let indexed_docs = bench.values::<i64>(&count("1")).await;
    let bytes = bench.values::<i64>(&count("string::len(terms)")).await;
    let tokens = bench
        .values::<i64>(&count("array::len(string::split(terms, ' '))"))
        .await;
    let truncated = bench
        .values::<i64>(&count("IF truncated { 1 } ELSE { 0 }"))
        .await;
    let (docs, bytes, tokens, truncated) = (
        indexed_docs.first().copied().unwrap_or(0),
        bytes.first().copied().unwrap_or(0),
        tokens.first().copied().unwrap_or(0),
        truncated.first().copied().unwrap_or(0),
    );
    println!(
        "jetons rangés : {docs} documents, {tokens} jetons ({:.0} par message), {:.1} Mio de jetons ({:.1} Kio par message, {:.2} fois le texte brut du corpus), {truncated} tronqués",
        tokens as f64 / docs.max(1) as f64,
        bytes as f64 / f64::from(1 << 20),
        bytes as f64 / docs.max(1) as f64 / 1024.0,
        bytes as f64 / (corpus_bytes * copies).max(1) as f64,
    );
    let after_index = data_dir.as_deref().map(|dir| directory_mib(Path::new(dir)));
    if let (Some(before), Some(deposit), Some(index)) = (before, after_deposit, after_index) {
        println!(
            "place du dossier RocksDB (avant compactage) : {before:.0} Mio au départ, {deposit:.0} Mio après le dépôt, {index:.0} Mio après l'index"
        );
    }

    // Dépôt avec indexation à la remise, comparé au dépôt sans index (200 messages chacun)
    let indexing = bench.ingest.clone().with_search(index.clone());
    let sample: Vec<&Vec<u8>> = corpus.iter().take(200).collect();
    let mut plain = Vec::new();
    let mut with_index = Vec::new();
    for raw in &sample {
        plain.extend(deposit(&bench.ingest, &jean, raw).await);
        with_index.extend(deposit(&indexing, &jean, raw).await);
    }
    report("dépôt sans index", &mut plain, "—");
    report(
        "dépôt avec indexation à la remise",
        &mut with_index,
        "écart p95 ≤ 15 ms",
    );
    // Contenus déposés sans index pendant la comparaison : rattrapés avant les recherches
    while index.index_pending().await.expect("lot du worker") > 0 {}

    // SEARCH BODY au nom de l'utilisateur, par l'index
    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "jean@alpha.test".into(),
        Known {
            store: jean.store.clone(),
            permitted: true,
            revoked: Arc::new(AtomicBool::new(false)),
            unavailable: Arc::new(AtomicBool::new(false)),
        },
    );
    let server = serve_with_search(
        &bench,
        authenticator,
        ImapConfig::default(),
        Tls::Implicit,
        MemoryBudget::new(512 << 20),
        ChangeHub::default(),
        Some(index.clone()),
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    timed(
        &mut client,
        "l",
        &format!("LOGIN jean@alpha.test {}", crate::imap::PASSWORD),
    )
    .await;
    timed(&mut client, "s", "SELECT INBOX").await;
    let words = std::env::var("LYXAL_REAL_WORDS")
        .unwrap_or_else(|_| "dovecot,mailbox,segfault,quota".into());
    for word in words.split(',') {
        let mut durations = Vec::new();
        let mut found = 0;
        for repeat in 0..5 {
            let (elapsed, response) = timed(
                &mut client,
                &format!("b{repeat}"),
                &format!("SEARCH BODY {word}"),
            )
            .await;
            found = response
                .lines()
                .find(|line| line.starts_with("* SEARCH"))
                .map_or(0, |line| line.split(' ').count().saturating_sub(2));
            durations.push(elapsed);
        }
        report(
            &format!("SEARCH BODY {word} ({found} trouvés)"),
            &mut durations,
            "fréquent p95 ≤ 2 s, rare p95 ≤ 200 ms",
        );
    }
    once("durée de l'essai", started.elapsed(), "—");
}
