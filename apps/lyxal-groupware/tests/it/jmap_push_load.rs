// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures des notifications JMAP (lot 12, sous-lot 12h), hors CI, à lancer à la main sur un binaire
//! optimisé et une base `surreal` réelle (`LYXAL_SURREAL_WS_URL`, comme l'essai à deux hôtes) :
//!
//! ```text
//! cargo test -p lyxal-groupware --test it jmap_push_load -- --ignored --nocapture
//! ```
//!
//! `LYXAL_PUSH_ACCOUNTS` comptes (1 000) de `LYXAL_PUSH_STREAMS` connexions chacun (1), par
//! EventSource puis WebSocket. Les clients sont dans un autre processus (même binaire, essai
//! `load_clients`) : mémoire et processeur mesurés sont ceux du nœud. `LYXAL_SURREAL_PID` : processus
//! de la base, dont le processeur est relevé à part.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::process::Stdio;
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
    tokio::spawn(async {
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            eprintln!("PROV étapes {STAGES:?}");
        }
    });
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

static STAGES: [std::sync::atomic::AtomicUsize; 5] =
    [const { std::sync::atomic::AtomicUsize::new(0) }; 5];
fn stage(at: usize) {
    STAGES[at].fetch_add(1, std::sync::atomic::Ordering::SeqCst);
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
            stage(0);
            connection.send("GET", PATH, headers, "").await;
            stage(1);
            let head = connection.head().await;
            stage(2);
            if head.status == 200 {
                break connection;
            }
            assert_eq!(head.status, 503, "{}", head.head);
            let wait = head.header("retry-after").unwrap().parse().unwrap();
            waits.push(wait);
            tokio::time::sleep(Duration::from_secs(wait)).await;
        };
        connection.chunk().await.unwrap();
        stage(3);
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
                assert_eq!(answer.status(), 503);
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
    if std::env::var("LYXAL_PUSH_PARTS").is_ok() {
        parts(&host).await;
        return;
    }
    let headers: Vec<String> = people.iter().map(|person| person.headers.clone()).collect();
    println!("{accounts} comptes × {streams} connexions");
    let quiet = processor(Duration::from_secs(30)).await;
    println!(
        "sans connexion : nœud {:.1} %, base {:.1} % d'un cœur",
        quiet.0, quiet.1
    );
    let (_, times) = write(&host, &people, "avant", 1_000).await;
    println!("écriture sans connexion : {}", percentiles(times));

    let imaps = host.started.mail.local_addrs("imaps")[0];
    for kind in ["eventsource", "websocket"] {
        println!("-- {kind}");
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
                        let https = host.started.mail.snapshot().https.expect("écoute HTTPS");
                        println!("{:?}", https.jmap);
                        continue;
                    }
                    let mut seen = seen.lock().unwrap();
                    seen.0.push(imap);
                    seen.1.push(started.elapsed().as_secs_f64() * 1_000.0);
                    drop(seen);
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            };
            tokio::select! {
                opened = clients.wait("opened") => opened,
                () = others => unreachable!(),
                () = async {
                    loop {
                        tokio::time::sleep(Duration::from_secs(60)).await;
                        let https = host.started.mail.snapshot().https.expect("écoute HTTPS");
                        println!("PROV {:?} {:?}", https.jmap, seen.lock().unwrap().0.len());
                    }
                } => unreachable!(),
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

        let (mut starts, times) = write(&host, &people, kind, 1_500).await;
        println!("écriture : {}", percentiles(times));
        let expected = 1_500 * streams;
        let mut delays = Vec::new();
        // Retards de plus de 500 ms : début de l'écriture dans la mesure, et retard
        let mut slow = Vec::new();
        let origin = starts.values().flatten().copied().min().unwrap();
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..expected {
            let next = tokio::time::timeout(Duration::from_secs(20), clients.wait("change")).await;
            // Deux écritures d'un compte dans la même seconde : un seul message
            let Ok(change) = next else { break };
            let key = change[0].as_str().unwrap().to_owned();
            let received = change[1].as_u64().unwrap();
            let index = seen.entry(key.clone()).or_default();
            let started = starts.get_mut(&key).unwrap()[*index / streams];
            *index += 1;
            let delay = received.saturating_sub(started);
            if delay > 500_000 {
                slow.push(((started - origin) / 1_000, delay / 1_000));
            }
            delays.push(delay as f64 / 1_000.0);
        }
        println!(
            "écriture → StateChange reçu : {} sur {expected} attendues",
            percentiles(delays)
        );
        println!("retards (ms) : {slow:?}");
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

/// PROVISOIRE
async fn parts(host: &Host) {
    let pid = std::env::var("LYXAL_SURREAL_PID").unwrap();
    let person = host.person().await;
    let client = person.fixed();
    let one = async |name: &str, text: &str| {
        let (cpu, started) = (usage(&pid).1, Instant::now());
        for _ in 0..300 {
            client.query(text).await.unwrap().check().unwrap();
        }
        println!(
            "{name} : {:.2} ms, {:.2} ms de processeur",
            started.elapsed().as_secs_f64() * 1000.0 / 300.0,
            (usage(&pid).1 - cpu).as_secs_f64() * 1000.0 / 300.0
        );
    };
    for _ in 0..2 {
        one("vide", "RETURN 1").await;
        one("session valide", "RETURN fn::auth_session_valid({})").await;
        one(
            "mail_can",
            "RETURN fn::mail_can({ action: 'send', tenant: auth_organization:alpha })",
        )
        .await;
        one(
            "mail_changes_account",
            "RETURN fn::mail_changes_account(NONE)",
        )
        .await;
        one(
            "settings",
            "RETURN fn::mail_settings_effective({ tenant: auth_organization:alpha })",
        )
        .await;
        one("scope", "RETURN fn::mail_account_scope({})").await;
        one("jmap_states", "RETURN fn::mail_jmap_states({})").await;
    }
    let (cpu, started) = (usage(&pid).1, Instant::now());
    for _ in 0..300 {
        client
            .clone()
            .query("RETURN 1")
            .await
            .unwrap()
            .check()
            .unwrap();
    }
    println!(
        "session clonée : {:.2} ms, {:.2} ms de processeur",
        started.elapsed().as_secs_f64() * 1000.0 / 300.0,
        (usage(&pid).1 - cpu).as_secs_f64() * 1000.0 / 300.0
    );
    let (cpu, started) = (usage(&pid).1, Instant::now());
    for _ in 0..100 {
        host.store().await;
    }
    println!(
        "connexion complète : {:.2} ms, {:.2} ms de processeur",
        started.elapsed().as_secs_f64() * 10.0,
        (usage(&pid).1 - cpu).as_secs_f64() * 10.0
    );
}
