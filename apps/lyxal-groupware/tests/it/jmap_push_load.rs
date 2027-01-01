// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures des notifications JMAP (lot 12, sous-lot 12h), hors CI, à lancer à la main sur un binaire
//! optimisé et une base `surreal` réelle (`LYXAL_SURREAL_WS_URL`, comme l'essai à deux hôtes) :
//!
//! ```text
//! cargo test -p lyxal-groupware --test it jmap_push_load -- --ignored --nocapture
//! ```
//!
//! `LYXAL_PUSH_ACCOUNTS` comptes (1 000) de `LYXAL_PUSH_STREAMS` connexions chacun (1), par
//! EventSource puis WebSocket (`LYXAL_PUSH_KIND` : un seul des deux). Les clients sont dans un autre processus (même binaire, essai
//! `load_clients`) : mémoire et processeur mesurés sont ceux du nœud. `LYXAL_SURREAL_PID` : processus
//! de la base, dont le processeur est relevé à part.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lyxal_auth::AppProtocol;
use lyxal_mail::models::{AccountCreateParams, MailboxCreateParams};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdout, Command};
use tokio::task::JoinSet;

use crate::dav::{basic, tls, Connection, HOST};
use crate::jmap::{Host, JSON};
use crate::submission::{issue_password, run, value, JEAN_LOGIN};
use crate::two_hosts::remote;

const PATH: &str = "/jmap/eventsource/?types=*&closeafter=no&ping=0";

fn setting(name: &str, default: usize) -> usize {
    std::env::var(name).map_or(default, |value| value.parse().expect("nombre"))
}

fn micros() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    u64::try_from(now.as_micros()).unwrap()
}

/// Mémoire résidente (Kio) et processeur consommé d'un processus.
fn usage(process: &str) -> (u64, Duration) {
    let read = |file: &str| std::fs::read_to_string(format!("/proc/{process}/{file}")).unwrap();
    let status = read("status");
    let resident = status.lines().find_map(|line| line.strip_prefix("VmRSS:"));
    let resident = resident.unwrap().split_whitespace().next().unwrap().parse();
    let stat = read("stat");
    let fields: Vec<&str> = stat
        .rsplit(')')
        .next()
        .unwrap()
        .split_whitespace()
        .collect();
    let ticks: u64 = fields[11].parse::<u64>().unwrap() + fields[12].parse::<u64>().unwrap();
    (resident.unwrap(), Duration::from_millis(ticks * 10))
}

/// Part d'un cœur, en pour cent, du nœud et de la base pendant `for_`.
async fn processor(for_: Duration) -> (f64, f64) {
    let base = std::env::var("LYXAL_SURREAL_PID").ok();
    let used = |base: &Option<String>| {
        (
            usage("self").1,
            base.as_ref().map(|pid| usage(pid).1).unwrap_or_default(),
        )
    };
    let start = used(&base);
    tokio::time::sleep(for_).await;
    let end = used(&base);
    let share = |a: Duration, b: Duration| (b - a).as_secs_f64() / for_.as_secs_f64() * 100.0;
    (share(start.0, end.0), share(start.1, end.1))
}

/// Attend que la machine, partagée avec d'autres travaux, ait la moitié de son processeur libre.
async fn calm() {
    let idle = || {
        let stat = std::fs::read_to_string("/proc/stat").unwrap();
        let fields = stat.lines().next().unwrap().split_whitespace().skip(1);
        let fields: Vec<u64> = fields.map(|field| field.parse().unwrap()).collect();
        (fields[3], fields.iter().sum::<u64>())
    };
    for _ in 0..setting("LYXAL_CALM", 180) {
        let before = idle();
        tokio::time::sleep(Duration::from_secs(10)).await;
        let after = idle();
        if (after.0 - before.0) * 2 > after.1 - before.1 {
            return;
        }
    }
    println!("machine jamais calme : mesures suivantes faussées");
}

fn percentiles(mut times: Vec<f64>) -> String {
    times.sort_by(f64::total_cmp);
    let at = |share: usize| times[(times.len() - 1) * share / 100];
    format!(
        "p50 {:.0} ms, p95 {:.0} ms, max {:.0} ms ({} mesures)",
        at(50),
        at(95),
        at(100),
        times.len()
    )
}

/// Processus des clients, piloté par ses entrées et sorties.
struct Clients {
    child: Child,
    lines: Lines<BufReader<ChildStdout>>,
}

impl Clients {
    async fn start(address: SocketAddr, kind: &str, streams: usize, people: &[String]) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["load_clients", "--ignored", "--nocapture"])
            .env("LYXAL_PUSH_CLIENTS", kind)
            .env("LYXAL_PUSH_ADDRESS", address.to_string())
            .env("LYXAL_PUSH_STREAMS", streams.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        for person in people {
            input.write_all(person.as_bytes()).await.unwrap();
        }
        drop(input);
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        Self { child, lines }
    }

    /// Ligne suivante qui commence par `name`.
    async fn wait(&mut self, name: &str) -> Value {
        loop {
            let line = self
                .lines
                .next_line()
                .await
                .unwrap()
                .expect("clients arrêtés");
            if let Some((_, text)) = line.split_once(&format!("@{name} ")) {
                return serde_json::from_str(text).unwrap();
            }
        }
    }
}

/// Côté clients : ouvre tout d'un coup, revient quand le nœud le demande, puis écrit une ligne par
/// changement reçu.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "lancé par jmap_push_load"]
async fn load_clients() {
    let Ok(kind) = std::env::var("LYXAL_PUSH_CLIENTS") else {
        return;
    };
    let address: SocketAddr = std::env::var("LYXAL_PUSH_ADDRESS")
        .unwrap()
        .parse()
        .unwrap();
    let streams = setting("LYXAL_PUSH_STREAMS", 1);
    let mut people = Vec::new();
    let mut input = BufReader::new(tokio::io::stdin()).lines();
    while let Some(line) = input.next_line().await.unwrap() {
        people.push(format!("{line}\r\n"));
    }
    let count = people.len() * streams;
    let (opened, mut openings) = tokio::sync::mpsc::channel(count);
    let mut tasks = JoinSet::new();
    let started = Instant::now();
    for headers in people {
        for _ in 0..streams {
            let (kind, headers, opened) = (kind.clone(), headers.clone(), opened.clone());
            tasks.spawn(async move { client(address, &kind, &headers, started, opened).await });
        }
    }
    let (mut times, mut refusals, mut waits) = (Vec::new(), 0, Vec::new());
    for _ in 0..count {
        let (time, refused, wait): (f64, usize, Vec<u64>) = openings.recv().await.unwrap();
        times.push(time);
        refusals += refused;
        waits.extend(wait);
    }
    waits.sort_unstable();
    println!(
        "@opened {}",
        json!({ "times": times, "refusals": refusals, "waits": [waits.first(), waits.last()] })
    );
    let ended = Instant::now();
    while let Some(joined) = tasks.join_next().await {
        joined.unwrap();
    }
    println!("@ended {}", ended.elapsed().as_millis());
}

async fn client(
    address: SocketAddr,
    kind: &str,
    headers: &str,
    started: Instant,
    opened: tokio::sync::mpsc::Sender<(f64, usize, Vec<u64>)>,
) {
    let mut waits = Vec::new();
    let tell = |waits: &Vec<u64>| {
        let time = started.elapsed().as_secs_f64() * 1_000.0;
        let _ = opened.try_send((time, waits.len(), waits.clone()));
    };
    let told = |text: &str| {
        let text = text.lines().find_map(|line| {
            line.strip_prefix("data: ")
                .or_else(|| line.starts_with('{').then_some(line))
        });
        let text = text.unwrap();
        let change: Value = serde_json::from_str(text).unwrap();
        let account = change["changed"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap();
        println!("@change {}", json!([account, micros()]));
    };
    if kind == "eventsource" {
        let mut connection = loop {
            let mut connection = Connection::open(address, HOST).await;
            connection.send("GET", PATH, headers, "").await;
            let head = connection.head().await;
            if head.status == 200 {
                break connection;
            }
            assert!([429, 503].contains(&head.status), "{}", head.head);
            let wait = head.header("retry-after").unwrap().parse().unwrap();
            waits.push(wait);
            tokio::time::sleep(Duration::from_secs(wait)).await;
        };
        connection.chunk().await.unwrap();
        tell(&waits);
        while let Some(chunk) = connection.chunk().await {
            let text = String::from_utf8(chunk).unwrap();
            if text.starts_with("event: state") {
                told(&text);
            }
        }
        return;
    }
    use futures::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tokio_tungstenite::tungstenite::{Error, Message};
    let mut socket = loop {
        let mut request = format!("wss://{HOST}/jmap/ws/")
            .into_client_request()
            .unwrap();
        let (_, password) = headers.trim().split_once(": ").unwrap();
        for (name, value) in [
            ("authorization", password),
            ("sec-websocket-protocol", "jmap"),
        ] {
            request.headers_mut().insert(name, value.parse().unwrap());
        }
        let stream = Box::pin(tls(address, HOST, &[]).await);
        match tokio_tungstenite::client_async(request, stream).await {
            Ok((socket, _)) => break socket,
            Err(Error::Http(answer)) => {
                assert!([429, 503].contains(&answer.status().as_u16()));
                let wait = answer.headers()["retry-after"]
                    .to_str()
                    .unwrap()
                    .parse()
                    .unwrap();
                waits.push(wait);
                tokio::time::sleep(Duration::from_secs(wait)).await;
            }
            Err(error) => panic!("{error}"),
        }
    };
    let enable = r#"{"@type":"WebSocketPushEnable","dataTypes":null}"#;
    socket.send(Message::text(enable)).await.unwrap();
    tell(&waits);
    while let Some(Ok(message)) = socket.next().await {
        if let Message::Text(text) = message {
            told(&text);
        }
    }
}

struct Person {
    account: String,
    headers: String,
}

async fn person(host: &Host, domain: &str, number: usize) -> Person {
    let name = format!("p{number}");
    run(
        &host.client,
        &format!(
            "fn::auth_identity_create({{ traits: {{ email: '{name}@exemple.fr' }}, organization: 'auth_organization:alpha' }});
             LET $person = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = '{name}@exemple.fr' LIMIT 1);
             CREATE auth_session:{name} CONTENT {{ identity: $person, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d }};"
        ),
    )
    .await;
    let identity: String = value(
        &host.client,
        &format!("SELECT VALUE <string> identity FROM ONLY auth_session:{name}"),
    )
    .await;
    let params = AccountCreateParams {
        identity,
        domain: domain.to_owned(),
        local_part: name.clone(),
        quota_bytes: None,
    };
    let account = host.started.services.system.account_create(params).await;
    let password = issue_password(
        &host.client,
        &host.config,
        (&name, "alpha"),
        "Courrier",
        &["mail.mailbox.access"],
        &[AppProtocol::Jmap],
    );
    Person {
        account: account.unwrap().account.id.to_sql(),
        headers: basic(&format!("{name}@exemple.fr"), &password.await),
    }
}

/// `count` créations de dossier, 50 par seconde, réparties entre les comptes ; rend le début de
/// chacune par compte, et leurs durées.
async fn write(
    host: &Host,
    people: &[Person],
    round: &str,
    count: usize,
) -> (BTreeMap<String, Vec<u64>>, Vec<f64>) {
    let mut starts: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut tasks = JoinSet::new();
    let mut tick = tokio::time::interval(Duration::from_millis(20));
    for number in 0..count {
        tick.tick().await;
        let account = people[number % people.len()].account.clone();
        let key = account.split_once(':').unwrap().1.to_owned();
        starts.entry(key).or_default().push(micros());
        let store = host.started.services.system.clone();
        let params = MailboxCreateParams {
            account: Some(account),
            name: Some(format!("{round} {number}")),
            ..Default::default()
        };
        tasks.spawn(async move {
            let started = Instant::now();
            // Conflit de transactions : écriture reprise, comme par un logiciel
            let mut tries = 0;
            while let Err(error) = store.mailbox_create(params.clone()).await {
                tries += 1;
                assert!(tries < 100, "{error}");
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            started.elapsed().as_secs_f64() * 1_000.0
        });
    }
    let mut times = Vec::new();
    while let Some(time) = tasks.join_next().await {
        times.push(time.unwrap());
    }
    (starts, times)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure, lancée à la main"]
async fn jmap_push_load() {
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .try_init();
    let accounts = setting("LYXAL_PUSH_ACCOUNTS", 1_000);
    let streams = setting("LYXAL_PUSH_STREAMS", 1);
    let count = accounts * streams;
    let extra = "[limits]\nexempt_networks = [\"127.0.0.0/8\"]\nmax_connections = 5000\n\
                 \n[[listeners]]\nid = \"imaps\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n";
    let name = format!("push{}", std::process::id());
    let database = remote("lyxal_test", &name).await;
    let host = Host::start_on(database, &name, extra).await;
    let domain: String = value(
        &host.client,
        "SELECT VALUE <string> id FROM ONLY mail_domain LIMIT 1",
    )
    .await;
    let mut people = Vec::new();
    for number in 0..accounts {
        people.push(person(&host, &domain, number).await);
    }
    let headers: Vec<String> = people.iter().map(|person| person.headers.clone()).collect();
    println!("{accounts} comptes × {streams} connexions");
    calm().await;
    let quiet = processor(Duration::from_secs(30)).await;
    println!(
        "sans connexion : nœud {:.1} %, base {:.1} % d'un cœur",
        quiet.0, quiet.1
    );
    let (_, times) = write(&host, &people, "avant", 1_000).await;
    println!("écriture sans connexion : {}", percentiles(times));

    let imaps = host.started.mail.local_addrs("imaps")[0];
    let only = std::env::var("LYXAL_PUSH_KIND").ok();
    for kind in ["eventsource", "websocket"] {
        if only.as_deref().is_some_and(|only| only != kind) {
            continue;
        }
        println!("-- {kind}");
        calm().await;
        let (before, _) = usage("self");
        let mut clients = Clients::start(host.https, kind, streams, &headers).await;
        // Vague : toutes les ouvertures d'un coup
        let cpu = usage("self").1;
        let seen = std::sync::Arc::new(std::sync::Mutex::new((Vec::new(), Vec::new())));
        let opened = {
            let others = async {
                let (https, headers) = (host.https, format!("{}{JSON}", host.jean().headers));
                let login = format!("LOGIN {JEAN_LOGIN} {}", host.passwords.read_only);
                loop {
                    let started = Instant::now();
                    let (mut client, _) = crate::imap::Client::implicit(imaps).await;
                    let done = client.command("a", &login).await;
                    assert!(done.contains("a OK"), "{done}");
                    client.command("b", "SELECT INBOX").await;
                    let imap = started.elapsed().as_secs_f64() * 1_000.0;
                    let started = Instant::now();
                    let mut connection = Connection::open(https, HOST).await;
                    let echo = r#"{"using":["urn:ietf:params:jmap:core"],"methodCalls":[["Core/echo",{},"0"]]}"#;
                    connection.send("POST", "/jmap/api", &headers, echo).await;
                    let reply = connection.reply().await;
                    if reply.status != 200 {
                        println!("requête JMAP refusée : {} {}", reply.status, reply.body);
                        continue;
                    }
                    let jmap = started.elapsed().as_secs_f64() * 1_000.0;
                    {
                        let mut seen = seen.lock().unwrap();
                        seen.0.push(imap);
                        seen.1.push(jmap);
                    }
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            };
            tokio::select! {
                opened = clients.wait("opened") => opened,
                () = others => unreachable!(),
            }
        };
        let times: Vec<f64> = serde_json::from_value(opened["times"].clone()).unwrap();
        println!(
            "ouverture de {count} connexions d'un coup : {} ; {} refus à reprendre, attentes de {} s ; processeur du nœud {:?}",
            percentiles(times),
            opened["refusals"],
            opened["waits"],
            usage("self").1 - cpu
        );
        let (imap, jmap) = std::mem::take(&mut *seen.lock().unwrap());
        println!(
            "pendant la vague, connexion IMAP neuve : {}",
            percentiles(imap)
        );
        println!(
            "pendant la vague, requête JMAP neuve : {}",
            percentiles(jmap)
        );
        assert_eq!(host.metric("push.open"), count as u64);

        tokio::time::sleep(Duration::from_secs(5)).await;
        calm().await;
        let reserved = host.memory() / 1024;
        let idle = processor(Duration::from_secs(90)).await;
        let (after, _) = usage("self");
        println!(
            "au repos : nœud {:.1} %, base {:.1} % d'un cœur ; {:.0} Kio résidents et {} Kio réservés par connexion",
            idle.0,
            idle.1,
            (after.saturating_sub(before)) as f64 / count as f64,
            reserved / count as u64
        );

        calm().await;
        let expected = 1_500 * streams;
        // Lus au fil de l'eau : un tube plein arrêterait les clients
        let received = async {
            let mut received = Vec::new();
            while received.len() < expected {
                let next = clients.wait("change");
                // Deux écritures d'un compte dans la même seconde : un seul message
                let Ok(change) = tokio::time::timeout(Duration::from_secs(20), next).await else {
                    break;
                };
                received.push((
                    change[0].as_str().unwrap().to_owned(),
                    change[1].as_u64().unwrap(),
                ));
            }
            received
        };
        let ((starts, times), received) =
            tokio::join!(write(&host, &people, kind, 1_500), received);
        println!("écriture : {}", percentiles(times));
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        let mut delays = Vec::new();
        for (account, at) in received {
            let index = seen.entry(account.clone()).or_default();
            let started = starts[&account][*index / streams];
            *index += 1;
            delays.push(at.saturating_sub(started) as f64 / 1_000.0);
        }
        println!(
            "écriture → StateChange reçu : {} sur {expected} attendues",
            percentiles(delays)
        );
        if kind == "eventsource" {
            clients.child.kill().await.unwrap();
            let gone = async {
                while host.metric("push.open") > 0 {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            };
            let started = Instant::now();
            tokio::time::timeout(Duration::from_secs(60), gone)
                .await
                .expect("places rendues");
            println!(
                "places rendues en {:?} après la mort des clients",
                started.elapsed()
            );
        } else {
            let started = Instant::now();
            host.started.runtime.stop_all().await.expect("arrêt");
            println!(
                "nœud arrêté en {:?} avec {count} connexions",
                started.elapsed()
            );
            clients.wait("ended").await;
        }
        println!("mémoire réservée après : {} octets", host.memory());
    }
    run(&host.client, &format!("REMOVE DATABASE {name}")).await;
    host.started.mail.close();
}

/// Lecture à grande échelle (sous-lot 12j) : `LYXAL_PUSH_ACCOUNTS` personnes connectées, chacune
/// sur sa connexion, relisent leur boîte toutes les dix secondes, pendant que dix messages arrivent
/// par seconde. Les clients sont dans ce processus : leur travail pèse sur les durées.
/// `LYXAL_READ_PERIOD` (secondes) et `LYXAL_DELIVERIES` (remises par seconde, 0 : aucune) séparent
/// ce que coûtent les lectures et les remises.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, lancée à la main"]
async fn jmap_readers_load() {
    const ROUNDS: u32 = 12;
    let accounts = setting("LYXAL_PUSH_ACCOUNTS", 1_000);
    let period = Duration::from_secs(setting("LYXAL_READ_PERIOD", 10) as u64);
    let deliveries = setting("LYXAL_DELIVERIES", 10);
    let extra = "[limits]\nexempt_networks = [\"127.0.0.0/8\"]\nmax_connections = 5000\n";
    let name = format!("readers{}", std::process::id());
    let database = remote("lyxal_test", &name).await;
    let host = Host::start_on(database, &name, extra).await;
    let domain: String = value(
        &host.client,
        "SELECT VALUE <string> id FROM ONLY mail_domain LIMIT 1",
    )
    .await;
    let services = &host.started.services;
    let conflicts = Arc::new(AtomicUsize::new(0));
    let deliver = |account: String, mailbox: String, number: usize| {
        let (ingest, store) = (services.ingest.clone(), services.system.clone());
        let conflicts = conflicts.clone();
        async move {
            let delivery = lyxal_mail::Delivery {
                account,
                mailbox,
                raw: crate::jmap::short(number, number).into(),
                received_at: None,
                flags: lyxal_mail::DeliveryFlags::default(),
            };
            let started = Instant::now();
            // Conflit de transactions : reprise, comme par un serveur qui remet
            while let Err(error) = ingest.deliver(&store, delivery.clone()).await {
                assert!(error.to_string().contains("conflict"), "{error}");
                conflicts.fetch_add(1, Ordering::Relaxed);
            }
            started.elapsed().as_secs_f64() * 1_000.0
        }
    };
    let mut people = Vec::new();
    for number in 0..accounts {
        let person = person(&host, &domain, number).await;
        let inbox: String = value(
            &host.client,
            &format!(
                "SELECT VALUE <string> id FROM ONLY mail_mailbox WHERE account = {} AND role = 'inbox' LIMIT 1",
                person.account
            ),
        )
        .await;
        people.push((person, inbox));
    }
    let (first, model) = &people[0];
    for number in 0..20 {
        deliver(first.account.clone(), model.clone(), number).await;
    }
    for (_, inbox) in &people[1..] {
        crate::jmap::fill(&host.client, model, inbox, 20).await;
    }
    println!("{accounts} comptes de 20 messages");
    calm().await;
    let pace = Duration::from_secs(1) / deliveries.max(1) as u32;
    let mut alone = JoinSet::new();
    let mut tick = tokio::time::interval(pace);
    for number in 0..deliveries * 30 {
        tick.tick().await;
        let (person, inbox) = &people[number * 37 % people.len()];
        alone.spawn(deliver(person.account.clone(), inbox.clone(), 100 + number));
    }
    let waiting = alone.len();
    let written = alone.join_all().await;
    if deliveries > 0 {
        println!(
            "remises seules : {} ; {waiting} en cours à la fin ; {} conflits rejoués",
            percentiles(written),
            conflicts.swap(0, Ordering::Relaxed)
        );
    }
    let cpu = usage("self").1;
    let started = Instant::now();
    let mut readers = JoinSet::new();
    for (number, (person, inbox)) in people.iter().enumerate() {
        let key = |record: &str| crate::jmap::key(record);
        let body = crate::jmap::request(json!([
            ["Email/query", { "accountId": key(&person.account), "filter": { "inMailbox": key(inbox) },
                "sort": [{ "property": "receivedAt", "isAscending": false }], "limit": 50 }, "0"],
            ["Email/get", { "accountId": key(&person.account),
                "#ids": { "resultOf": "0", "name": "Email/query", "path": "/ids" },
                "properties": ["id", "threadId", "mailboxIds", "keywords", "size", "receivedAt", "subject", "from", "to", "hasAttachment"] }, "1"]
        ]));
        let (address, headers) = (host.https, format!("{}{JSON}", person.headers));
        // Arrivées réparties sur la période
        let first = period * u32::try_from(number).unwrap() / u32::try_from(accounts).unwrap();
        readers.spawn(async move {
            tokio::time::sleep(first).await;
            let mut connection = Connection::open(address, HOST).await;
            let mut tick = tokio::time::interval(period);
            let (mut times, mut refused) = (Vec::new(), 0);
            for _ in 0..ROUNDS {
                tick.tick().await;
                let started = Instant::now();
                connection.send("POST", "/jmap/api", &headers, &body).await;
                let reply = connection.reply().await;
                if reply.status != 200 || reply.body.contains("[\"error\"") {
                    refused += 1;
                    continue;
                }
                times.push(started.elapsed().as_secs_f64() * 1_000.0);
            }
            (times, refused)
        });
    }
    let mut writers = JoinSet::new();
    let mut tick = tokio::time::interval(pace);
    let mut told = tokio::time::interval(Duration::from_secs(10));
    let (mut times, mut written) = (Vec::new(), Vec::new());
    let (mut refused, mut number) = (0, 0);
    while !readers.is_empty() {
        tokio::select! {
            Some(reader) = readers.join_next() => {
                let (mine, lost) = reader.unwrap();
                times.extend(mine);
                refused += lost;
            }
            Some(time) = writers.join_next() => written.push(time.unwrap()),
            _ = told.tick() => println!(
                "{:.0} s : {} remises en cours",
                started.elapsed().as_secs_f64(),
                writers.len()
            ),
            // Au plus cinquante à la fois, chacune à un autre compte : au-delà, la base surchargée
            // rejouerait surtout des conflits
            _ = tick.tick(), if deliveries > 0 && writers.len() < 50 => {
                let (person, inbox) = &people[number * 37 % people.len()];
                number += 1;
                writers.spawn(deliver(person.account.clone(), inbox.clone(), 1_000 + number));
            }
        }
    }
    let for_ = started.elapsed();
    println!(
        "lecture d'une boîte : {} ; {refused} refus",
        percentiles(times)
    );
    if deliveries > 0 {
        written.extend(writers.join_all().await);
        println!(
            "remise pendant ce temps : {} ; {} conflits rejoués",
            percentiles(written),
            conflicts.load(Ordering::Relaxed)
        );
    }
    println!(
        "processeur du nœud et des clients : {:.0} % d'un cœur",
        (usage("self").1 - cpu).as_secs_f64() / for_.as_secs_f64() * 100.0
    );
    host.stop().await;
}

/// Application fermée (sous-lot 12i) : `LYXAL_PUSH_ACCOUNTS` comptes d'un abonnement chacun, et un
/// faux service push dans ce processus (son processeur compte avec celui du nœud).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure, lancée à la main"]
async fn jmap_push_load_closed() {
    use crate::jmap_push_subscription::{wanted, PushHost, PUSH};
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .try_init();
    let accounts = setting("LYXAL_PUSH_ACCOUNTS", 1_000);
    let extra = format!("{PUSH}[limits]\nexempt_networks = [\"127.0.0.0/8\"]\n");
    let name = format!("push{}", std::process::id());
    let push = PushHost::start().await;
    let transport = push.transport(Duration::from_secs(60));
    let host = Host::start_sending(
        remote("lyxal_test", &name).await,
        &name,
        &extra,
        Some(transport),
    )
    .await;
    let domain: String = value(
        &host.client,
        "SELECT VALUE <string> id FROM ONLY mail_domain LIMIT 1",
    )
    .await;
    let mut people = Vec::new();
    for number in 0..accounts {
        people.push(person(&host, &domain, number).await);
    }
    calm().await;
    let quiet = processor(Duration::from_secs(60)).await;
    println!(
        "{accounts} comptes, sans abonnement : nœud {:.1} %, base {:.1} % d'un cœur",
        quiet.0, quiet.1
    );
    let (_, times) = write(&host, &people, "sans", 1_000).await;
    println!("écriture, sans abonnement : {}", percentiles(times));
    for person in &people {
        let path = person.account.split_once(':').unwrap().1;
        let set =
            json!({ "create": { "a": wanted(&format!("https://push.example.test/{path}")) } });
        let client = host.client_of(&person.headers);
        let created = client.call("PushSubscription/set", set).await;
        assert!(created["created"]["a"]["id"].is_string(), "{created}");
    }
    let proven = "UPDATE mail_push_subscription SET verified_at = time::now(), kept_until = expires_at RETURN NONE;";
    run(&host.client, proven).await;
    // Un balayage connaît tous les comptes, et leur dit ce qui a changé
    tokio::time::sleep(Duration::from_secs(90)).await;
    push.taken();
    calm().await;
    let idle = processor(Duration::from_secs(60)).await;
    println!(
        "un abonnement par compte, rien à dire : nœud {:.1} %, base {:.1} %",
        idle.0, idle.1
    );

    // Au fil de l'eau : chaque compte change une fois
    let started = micros();
    let (starts, times) = write(&host, &people, "fil", accounts).await;
    println!("écriture, avec abonnement : {}", percentiles(times));
    let written = Instant::now();
    while push.count() < accounts && written.elapsed() < Duration::from_secs(60) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let now = (Instant::now(), micros());
    let mut waits = Vec::new();
    for received in push.taken() {
        let at = now.1 - u64::try_from((now.0 - received.at).as_micros()).unwrap();
        let begun = starts[received.path.trim_start_matches('/')][0];
        #[allow(clippy::cast_precision_loss)]
        waits.push(at.saturating_sub(begun) as f64 / 1_000.0);
    }
    println!(
        "du début de l'écriture à la requête reçue : {} en {} s",
        percentiles(waits),
        (now.1 - started) / 1_000_000
    );

    // Tous d'un coup, trouvés par le balayage
    tokio::time::sleep(Duration::from_secs(20)).await;
    push.taken();
    let all = "UPDATE mail_push_subscription SET sent.Mailbox = 0, due_at = NONE RETURN NONE;";
    run(&host.client, all).await;
    let deadline = Instant::now() + Duration::from_secs(120);
    while push.count() < accounts && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let received = push.taken();
    let first = received.iter().map(|one| one.at).min().unwrap();
    let last = received.iter().map(|one| one.at).max().unwrap();
    println!(
        "{} envois d'un coup : {:?} du premier au dernier",
        received.len(),
        last - first
    );

    // Dix mille abonnements : ce que coûte un balayage
    let many = "FOR $one IN (SELECT * OMIT id FROM mail_push_subscription) { FOR $i IN 1..10 { CREATE mail_push_subscription CONTENT $one RETURN NONE; }; };";
    tokio::time::sleep(Duration::from_secs(5)).await;
    run(&host.client, many).await;
    let system = &host.started.services.system;
    for _ in 0..3 {
        let base = std::env::var("LYXAL_SURREAL_PID").ok();
        let used = || base.as_ref().map(|pid| usage(pid).1).unwrap_or_default();
        let (begun, before) = (Instant::now(), used());
        let (mut after, mut pages) = (None, 0);
        loop {
            let page = system.push_sweep(lyxal_mail::models::PushSweepParams {
                after,
                served: vec!["Email".into(), "Mailbox".into(), "EmailDelivery".into()],
                limit: 1_000,
            });
            pages += 1;
            after = page.await.unwrap().next;
            if after.is_none() {
                break;
            }
        }
        println!(
            "balayage de {} abonnements : {pages} pages, {:?}, processeur de la base {:?}",
            accounts * 10,
            begun.elapsed(),
            used() - before
        );
    }
    host.stop().await;
}
