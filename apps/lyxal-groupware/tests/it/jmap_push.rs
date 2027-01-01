// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications JMAP dans l'hôte (lot 12, sous-lot 12h), en TLS réel : EventSource et WebSocket
//! (client `tokio-tungstenite`), message reçu au port 25, isolement, bornes, droits retirés, requêtes
//! `LIVE` coupées sans effet sur la veille IMAP, arrêt du nœud. Le suivi des neuf types est essayé
//! dans `crates/lyxal_mail/tests/it/jmap_push.rs`, les trames dans `jmap::web_socket::frame`.

use std::time::{Duration, Instant};

use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::WebSocketStream;

use crate::dav::{tls, Connection, Reply, HOST};
use crate::imip::dns;
use crate::imip_received::post;
use crate::jmap::{key, short, Client, Host, CORE, MAIL};
use crate::mail_service::lenient_spam;
use crate::submission::{run, value, Stream, JEAN_LOGIN};
use crate::support::{capture_logs_at, eventually, smtp_listener};

const EVENTS: &str = "/jmap/eventsource/?types=*&closeafter=no&ping=0";
const WEB_SOCKET: &str = "urn:ietf:params:jmap:websocket";
/// Un contrôle des droits a lieu toutes les 30 s.
const NEXT_CHECK: Duration = Duration::from_secs(45);

/// Flux EventSource ouvert.
pub(crate) struct Events {
    connection: Connection,
}

impl Events {
    /// Ouvre un flux ; rend aussi son début.
    pub(crate) async fn open(host: &Host, headers: &str, path: &str) -> (Self, String) {
        let mut connection = Connection::open(host.https, HOST).await;
        connection.send("GET", path, headers, "").await;
        let head = connection.head().await;
        assert_eq!(head.status, 200, "{}", head.head);
        assert_eq!(head.header("content-type"), Some("text/event-stream"));
        assert_eq!(head.header("cache-control"), Some("no-store"));
        let mut events = Self { connection };
        let first = events.next().await.expect("début");
        // `meli` se reconnecte dès qu'il lit `retry`
        assert!(!first.contains("retry"), "{first}");
        (events, first)
    }

    /// Morceau suivant ; `None` à la fin.
    pub(crate) async fn next(&mut self) -> Option<String> {
        let chunk = self.connection.chunk().await?;
        Some(String::from_utf8(chunk).unwrap())
    }

    /// États du changement suivant, et son identifiant.
    pub(crate) async fn change(&mut self) -> (Value, String) {
        let next = tokio::time::timeout(NEXT_CHECK * 2, self.next()).await;
        let text = next.expect("changement attendu").expect("flux ouvert");
        let field = |name: &str| {
            let found = text.lines().find_map(|line| line.strip_prefix(name));
            found.unwrap_or_else(|| panic!("{text}")).to_owned()
        };
        assert_eq!(field("event: "), "state");
        (
            serde_json::from_str(&field("data: ")).unwrap(),
            field("id: "),
        )
    }
}

pub(crate) type Socket = WebSocketStream<Box<dyn Stream>>;

/// Demande d'ouverture d'un WebSocket ; `extra` remplace ou ajoute des en-têtes.
pub(crate) async fn connect(
    host: &Host,
    headers: &str,
    extra: &[(&'static str, &str)],
) -> Result<Socket, Error> {
    let mut request = format!("wss://{HOST}/jmap/ws/")
        .into_client_request()
        .unwrap();
    let (_, password) = headers.trim().split_once(": ").unwrap();
    let known = [
        ("authorization", password),
        ("sec-websocket-protocol", "jmap"),
    ];
    for (name, value) in known.iter().chain(extra) {
        request.headers_mut().insert(*name, value.parse().unwrap());
    }
    let stream: Box<dyn Stream> = Box::new(tls(host.https, HOST, &[]).await);
    let (socket, answer) = tokio_tungstenite::client_async(request, stream).await?;
    assert_eq!(answer.headers()["sec-websocket-protocol"], "jmap");
    Ok(socket)
}

pub(crate) async fn say(socket: &mut Socket, message: &Value) {
    let sent = socket.send(Message::text(message.to_string())).await;
    sent.expect("envoi");
}

/// Texte suivant ; les signes de vie sont passés.
pub(crate) async fn hear(socket: &mut Socket) -> Value {
    loop {
        let next = tokio::time::timeout(NEXT_CHECK * 2, socket.next()).await;
        match next.expect("message attendu").expect("ouvert").unwrap() {
            Message::Text(text) => return serde_json::from_str(&text).unwrap(),
            Message::Ping(_) | Message::Pong(_) => {}
            other => panic!("{other:?}"),
        }
    }
}

/// Code de fermeture donné par le nœud.
async fn closing(socket: &mut Socket) -> CloseCode {
    loop {
        let next = tokio::time::timeout(NEXT_CHECK, socket.next()).await;
        match next.expect("fermeture attendue").expect("ouvert").unwrap() {
            Message::Close(close) => return close.unwrap().code,
            Message::Ping(_) | Message::Pong(_) => {}
            other => panic!("{other:?}"),
        }
    }
}

/// Ouverture refusée.
async fn refused(host: &Host, headers: &str, extra: &[(&'static str, &str)]) -> (u16, bool) {
    match connect(host, headers, extra).await {
        Err(Error::Http(answer)) => (
            answer.status().as_u16(),
            answer.headers().contains_key("retry-after"),
        ),
        Err(error) => panic!("{error}"),
        Ok(_) => panic!("ouverture acceptée"),
    }
}

fn call(id: &str, calls: Value) -> Value {
    json!({ "@type": "Request", "id": id, "using": [CORE, MAIL], "methodCalls": calls })
}

fn enable(push_state: Option<&str>) -> Value {
    json!({ "@type": "WebSocketPushEnable", "dataTypes": null, "pushState": push_state })
}

async fn get(client: &Client<'_>, path: &str, headers: &str) -> Reply {
    client.send("GET", path, headers, "").await
}

#[tokio::test]
async fn a_received_message_is_told_on_both_protocols() {
    let extra = format!("{}{}", dns().await, smtp_listener("smtp", ""));
    let host = Host::start("jmap_push", &extra).await;
    lenient_spam(&host.client).await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let (jean, paul) = (host.jean(), host.paul().await);
    let account = key(&host.account);
    let session = jean.session().await;
    assert_eq!(
        session["capabilities"][WEB_SOCKET],
        json!({ "url": format!("wss://{HOST}/jmap/ws/"), "supportsPush": true })
    );
    // Application fermée : rien sans `push = true`
    let vapid = &session["capabilities"]["urn:ietf:params:jmap:webpush-vapid"];
    assert!(vapid.is_null());
    let unknown = jean.call("PushSubscription/get", json!({})).await;
    assert_eq!(unknown["type"], "unknownMethod");
    assert!(session["eventSourceUrl"]
        .as_str()
        .unwrap()
        .ends_with("/jmap/eventsource/?types={types}&closeafter={closeafter}&ping={ping}"));
    eventually("LIVE ouvertes", || host.metric("changes.live") == 1).await;
    eventually("LIVE ouvertes", || host.metric("changes.objects_live") == 1).await;

    let (mut events, first) = Events::open(&host, &jean.headers, EVENTS).await;
    let start = first.lines().find_map(|line| line.strip_prefix("id: "));
    let start = start.expect("identifiant de départ").to_owned();
    let (mut other, _) = Events::open(&host, &paul.headers, EVENTS).await;
    let mut socket = connect(&host, &jean.headers, &[]).await.expect("WebSocket");
    let mut stranger = connect(&host, &paul.headers, &[]).await.expect("WebSocket");
    say(&mut socket, &enable(None)).await;
    say(&mut stranger, &enable(None)).await;

    // Requêtes par la même connexion, même exécuteur que `POST`
    let echo = json!([["Core/echo", { "a": 1 }, "e"]]);
    say(&mut socket, &call("un", echo.clone())).await;
    let reply = hear(&mut socket).await;
    assert_eq!(
        [
            &reply["@type"],
            &reply["requestId"],
            &reply["methodResponses"]
        ],
        [&json!("Response"), &json!("un"), &echo]
    );
    assert_eq!(reply["sessionState"], session["state"]);

    let message = "From: Anaïs <anais@ailleurs.test>\r\nTo: <jean@alpha.test>\r\nSubject: Secret du chantier\r\nMessage-ID: <1@ailleurs.test>\r\n\r\nBonjour.\r\n";
    post(host.smtp(), "anais@ailleurs.test", message).await;
    let (told, id) = events.change().await;
    let pushed = hear(&mut socket).await;
    assert_eq!(told["@type"], "StateChange");
    assert_eq!(told["changed"], pushed["changed"]);
    assert_eq!(pushed["pushState"], json!(id));
    assert_eq!(told["changed"].as_object().unwrap().len(), 1);
    let states = told["changed"][&account].as_object().unwrap();
    for name in ["Email", "EmailDelivery", "Mailbox", "Quota", "Thread"] {
        assert!(states.contains_key(name), "{name} : {told}");
    }
    let read = jean
        .calls(json!([
            ["Email/get", { "accountId": account, "ids": [] }, "0"],
            ["Mailbox/get", { "accountId": account, "ids": [] }, "1"],
            ["Thread/get", { "accountId": account, "ids": [] }, "2"],
            ["Quota/get", { "accountId": account, "ids": [] }, "3"]
        ]))
        .await;
    for (name, reply) in ["Email", "Mailbox", "Thread", "Quota"].iter().zip(&read) {
        assert_eq!(states[*name], reply["state"], "{name}");
    }

    // Repris où il en était : rien à dire. En retard, inventé ou d'un autre : tout de suite
    let resumed = format!("{}Last-Event-ID: {id}\r\n", jean.headers);
    let (_, first) = Events::open(&host, &resumed, EVENTS).await;
    assert!(first.contains(&format!("id: {id}\n")), "{first}");
    for late in [start.as_str(), "inventé", "1.2"] {
        let late = format!("{}Last-Event-ID: {late}\r\n", jean.headers);
        // `closeafter=state` finit après ce premier changement
        let path = "/jmap/eventsource/?types=Email&closeafter=state&ping=0";
        let (mut events, first) = Events::open(&host, &late, path).await;
        assert!(!first.contains("id:"), "{first}");
        let (told, _) = events.change().await;
        let changed = &told["changed"][&account];
        assert_eq!(*changed, json!({ "Email": read[0]["state"] }));
        assert_eq!(events.next().await, None);
    }
    say(&mut socket, &enable(Some(&start))).await;
    assert_eq!(
        hear(&mut socket).await["changed"][&account]["Email"],
        read[0]["state"]
    );

    // Coupé : plus rien, les requêtes restent servies
    say(&mut socket, &json!({ "@type": "WebSocketPushDisable" })).await;
    say(&mut socket, &call("deux", echo.clone())).await;
    assert_eq!(hear(&mut socket).await["requestId"], "deux");
    post(
        host.smtp(),
        "anais@ailleurs.test",
        &message.replace("<1@", "<2@"),
    )
    .await;
    events.change().await;
    assert!(tokio::time::timeout(Duration::from_secs(2), socket.next())
        .await
        .is_err());

    // Rien pour un autre compte
    let silent = tokio::time::timeout(Duration::from_millis(500), other.next()).await;
    assert!(silent.is_err(), "{silent:?}");
    let silent = tokio::time::timeout(Duration::from_millis(500), stranger.next()).await;
    assert!(silent.is_err(), "{silent:?}");

    let logs = logs.text();
    for secret in [
        "Secret du chantier",
        "anais@",
        JEAN_LOGIN,
        &host.passwords.jmap,
    ] {
        assert!(!logs.contains(secret), "{secret} au journal");
    }
    drop((events, other, socket, stranger));
    eventually("places rendues", || host.metric("push.open") == 0).await;
    eventually("mémoire rendue", || host.memory() == 0).await;
    host.stop().await;
}

#[tokio::test]
async fn faults_are_named_and_close_only_when_they_must() {
    let extra = "requests_per_minute_per_account = 30\n";
    let host = Host::start("jmap_push_faults", extra).await;
    let jean = host.jean();
    let account = key(&host.account);

    // Ouvertures refusées
    for path in [
        "/jmap/eventsource/",
        "/jmap/eventsource/?types=*",
        "/jmap/eventsource/?types=*&closeafter=jamais&ping=0",
        "/jmap/eventsource/?types=*&closeafter=no&ping=vite",
    ] {
        assert_eq!(get(&jean, path, "").await.status, 400, "{path}");
    }
    let reply = get(&jean, "/jmap/ws/", "").await;
    assert_eq!(
        (reply.status, reply.header("upgrade")),
        (426, Some("websocket"))
    );
    let wrong = crate::dav::basic(JEAN_LOGIN, "faux");
    assert_eq!(refused(&host, &wrong, &[]).await.0, 401);
    for (extra, status) in [
        (("origin", "https://ailleurs.test"), 403),
        (("sec-websocket-protocol", "autre"), 400),
        (("sec-websocket-version", "12"), 426),
        (("sec-websocket-key", "court"), 400),
    ] {
        assert_eq!(
            refused(&host, &jean.headers, &[extra]).await.0,
            status,
            "{extra:?}"
        );
    }

    // Un message refusé ne ferme rien
    let mut socket = connect(&host, &jean.headers, &[]).await.unwrap();
    for (message, kind, id) in [
        (json!("texte"), "notRequest", Value::Null),
        (
            json!({ "@type": "Request", "id": "a" }),
            "notRequest",
            json!("a"),
        ),
        (
            json!({ "@type": "Request", "id": "b", "using": ["urn:x"], "methodCalls": [] }),
            "unknownCapability",
            json!("b"),
        ),
    ] {
        say(&mut socket, &message).await;
        let refusal = hear(&mut socket).await;
        assert_eq!(refusal["@type"], "RequestError", "{refusal}");
        assert_eq!(
            refusal["type"],
            format!("urn:ietf:params:jmap:error:{kind}")
        );
        assert_eq!(
            (&refusal["requestId"], &refusal["status"]),
            (&id, &json!(400))
        );
    }
    socket.send(Message::text("{")).await.unwrap();
    assert_eq!(
        hear(&mut socket).await["type"],
        "urn:ietf:params:jmap:error:notJSON"
    );
    // La cadence est celle des requêtes de la personne, partagée avec `POST`
    let read = json!([["Email/get", { "accountId": account, "ids": [] }, "0"]]);
    let limit = loop {
        say(&mut socket, &call("c", read.clone())).await;
        let reply = hear(&mut socket).await;
        if reply["@type"] == "RequestError" {
            break reply;
        }
    };
    assert_eq!(
        [&limit["type"], &limit["status"], &limit["requestId"]],
        [&json!("about:blank"), &json!(429), &Value::Null]
    );
    assert_eq!(get(&jean, "/.well-known/jmap", "").await.status, 429);

    // Des réponses prêtes ensemble partent toutes, sans qu'un autre événement les pousse
    for id in ["d", "e", "f"] {
        say(&mut socket, &call(id, read.clone())).await;
    }
    let started = Instant::now();
    for _ in 0..3 {
        assert_eq!(hear(&mut socket).await["type"], "about:blank");
    }
    assert!(started.elapsed() < Duration::from_secs(10));

    // Une trame binaire ferme
    socket.send(Message::binary(vec![1])).await.unwrap();
    assert_eq!(closing(&mut socket).await, CloseCode::Unsupported);
    // Un client peut fermer lui-même : le nœud répond
    drop(socket);
    eventually("faute comptée", || host.metric("push.ended.fault") == 1).await;
    eventually("places rendues", || host.metric("push.open") == 0).await;
    eventually("mémoire rendue", || host.memory() == 0).await;
    host.stop().await;
}

/// Des messages illisibles épuisent la cadence comme les autres ; au-delà, plus rien n'est lu, et
/// chaque refus rend sa place parmi les requêtes simultanées.
#[tokio::test]
async fn unreadable_messages_count() {
    let extra = "requests_per_minute_per_account = 20\nconcurrent_requests_per_account = 2\n";
    let host = Host::start("jmap_push_unreadable", extra).await;
    let jean = host.jean();
    let mut socket = connect(&host, &jean.headers, &[]).await.unwrap();
    let mut kinds = Vec::new();
    for number in 0..30 {
        if number % 2 == 0 {
            socket.send(Message::text("{")).await.unwrap();
        } else {
            let unknown =
                json!({ "@type": "Request", "id": "a", "using": ["urn:x"], "methodCalls": [] });
            say(&mut socket, &unknown).await;
        }
        let refusal = hear(&mut socket).await;
        assert_eq!(refusal["@type"], "RequestError", "{refusal}");
        kinds.push(refusal["status"].as_u64().unwrap());
    }
    // L'ouverture a compté pour une
    assert_eq!(kinds, [vec![400; 19], vec![429; 11]].concat());
    say(&mut socket, &call("b", json!([["Core/echo", {}, "0"]]))).await;
    let refusal = hear(&mut socket).await;
    assert_eq!(
        [&refusal["type"], &refusal["status"], &refusal["requestId"]],
        [&json!("about:blank"), &json!(429), &Value::Null]
    );
    assert_eq!(host.metric("limited.requests"), 12);
    assert_eq!(host.metric("limited.concurrent"), 0);
    drop(socket);
    eventually("mémoire rendue", || host.memory() == 0).await;
    host.stop().await;
}

/// Bornes, puis mot de passe révoqué : les deux sortes de connexion se ferment au contrôle suivant.
#[tokio::test]
async fn places_are_counted_and_lost_rights_close() {
    let extra = "streams_per_account = 3\nstreams_per_person = 4\nstreams_per_node = 4\n";
    let host = Host::start("jmap_push_rights", extra).await;
    let jean = host.jean();
    let ping = EVENTS.replace("ping=0", "ping=30");
    let (mut events, _) = Events::open(&host, &jean.headers, &ping).await;
    let mut socket = connect(&host, &jean.headers, &[]).await.unwrap();
    let (third, _) = Events::open(&host, &jean.headers, EVENTS).await;
    assert_eq!(refused(&host, &jean.headers, &[]).await, (429, true));
    let reply = get(&jean, EVENTS, "").await;
    assert_eq!(reply.status, 429);
    assert!(reply.header("retry-after").is_some(), "{}", reply.head);
    let paul = host.paul().await;
    let (fourth, _) = Events::open(&host, &paul.headers, EVENTS).await;
    assert_eq!(refused(&host, &paul.headers, &[]).await, (503, true));
    assert_eq!(host.metric("push.open"), 4);
    drop((third, fourth));
    eventually("places rendues", || host.metric("push.open") == 2).await;
    let mut again = connect(&host, &jean.headers, &[]).await.unwrap();
    again.close(None).await.unwrap();
    eventually("place rendue", || host.metric("push.open") == 2).await;

    // Signe de vie demandé, un contrôle passé, connexions gardées
    let beat = tokio::time::timeout(NEXT_CHECK, events.next()).await;
    let beat = beat.expect("signe de vie").expect("flux ouvert");
    assert_eq!(beat, "event: ping\ndata: {\"interval\":30}\n\n");

    run(
        &host.client,
        "LET $app = (SELECT VALUE id FROM ONLY auth_app_password WHERE name = 'Courrier JMAP' LIMIT 1);
         LET $revoked = fn::auth_app_password_revoke({ session: 'auth_session:jean', app_password: <string> $app });
         IF !$revoked.ok { THROW $revoked.error.code; };",
    )
    .await;
    let revoked = Instant::now();
    let ended = async {
        while let Some(text) = events.next().await {
            assert!(text.starts_with("event: ping"), "{text}");
        }
    };
    let (_, code) = tokio::join!(
        tokio::time::timeout(NEXT_CHECK, ended),
        closing(&mut socket)
    );
    assert_eq!(code, CloseCode::Policy);
    assert!(revoked.elapsed() < Duration::from_secs(35));
    drop((events, socket, again));
    eventually("fins comptées", || host.metric("push.ended.denied") == 2).await;
    assert_eq!(refused(&host, &jean.headers, &[]).await.0, 401);
    eventually("places rendues", || host.metric("push.open") == 0).await;
    eventually("mémoire rendue", || host.memory() == 0).await;
    host.stop().await;
}

/// Les deux requêtes `LIVE` coupées par la base : la veille IMAP et les notifications continuent.
#[tokio::test]
async fn cut_live_queries_do_not_change_imap_idle() {
    let extra = "\n[[listeners]]\nid = \"imaps\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n";
    let host = Host::start("jmap_push_live", extra).await;
    let jean = host.jean();
    let (store, inbox) = (host.store().await, host.mailbox("inbox").await);
    eventually("LIVE ouvertes", || host.metric("changes.live") == 1).await;
    eventually("LIVE ouvertes", || host.metric("changes.objects_live") == 1).await;

    let imaps = host.started.mail.local_addrs("imaps")[0];
    let (mut idle, _) = crate::imap::Client::implicit(imaps).await;
    let login = format!("LOGIN {JEAN_LOGIN} {}", host.passwords.read_only);
    idle.command("a", &login).await;
    idle.command("b", "SELECT INBOX").await;
    idle.send("c IDLE\r\n").await;
    assert_eq!(idle.line().await, "+ idling");
    let (mut events, _) = Events::open(&host, &jean.headers, EVENTS).await;
    let mut socket = connect(&host, &jean.headers, &[]).await.unwrap();
    say(&mut socket, &enable(None)).await;

    for number in 1..=2 {
        if number == 2 {
            for table in ["mail_account", "mail_object_state"] {
                let query =
                    format!("array::join(object::keys((INFO FOR TABLE {table}).lives), ',')");
                let live: String = value(&host.client, &query).await;
                assert_eq!(live.len(), 36, "{table}");
                run(&host.client, &format!("KILL u'{live}'")).await;
            }
        }
        let started = Instant::now();
        host.deliver(&store, &inbox, short(number, 0)).await;
        let told = async {
            let line = idle.line().await;
            assert_eq!(line, format!("* {number} EXISTS"));
            started.elapsed()
        };
        let (idle, (told_events, _), told_socket) = tokio::join!(
            tokio::time::timeout(NEXT_CHECK * 2, told),
            events.change(),
            hear(&mut socket)
        );
        println!(
            "dépôt {number} : IDLE prévenu en {:?}",
            idle.expect("veille IMAP")
        );
        assert_eq!(told_events["changed"], told_socket["changed"]);
    }
    let live = || host.metric("changes.live") + host.metric("changes.objects_live") == 2;
    let reopened = async {
        while !live() {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    };
    tokio::time::timeout(NEXT_CHECK * 2, reopened)
        .await
        .expect("LIVE rouvertes");
    idle.send("DONE\r\n").await;
    assert!(idle.line().await.starts_with("c OK"));
    drop((events, socket));
    host.stop().await;
}

/// Un nœud qui s'arrête le dit, finit vite et rend tout.
#[tokio::test]
async fn a_stopping_node_says_goodbye() {
    let host = Host::start("jmap_push_stop", "").await;
    let jean = host.jean();
    let (mut events, _) = Events::open(&host, &jean.headers, EVENTS).await;
    let mut socket = connect(&host, &jean.headers, &[]).await.unwrap();
    say(&mut socket, &enable(None)).await;
    let calls: Vec<Value> = (0..16)
        .map(|number| json!(["Mailbox/get", { "accountId": key(&host.account) }, number.to_string()]))
        .collect();
    say(&mut socket, &call("dernière", json!(calls))).await;
    eventually("requête reçue", || host.metric("push.open") == 2).await;
    let started = Instant::now();
    let client = async {
        // La requête commencée peut encore recevoir sa réponse, puis la fermeture est dite
        let code = loop {
            match socket.next().await.expect("ouvert").unwrap() {
                Message::Close(close) => break close.unwrap().code,
                Message::Text(text) => assert!(text.contains("dernière")),
                _ => {}
            }
        };
        // Le client répond à la fermeture
        let _ = socket.flush().await;
        let last = events.next().await.expect("attente avant le retour");
        assert!(last.starts_with("retry: "), "{last}");
        (code, events.next().await, started.elapsed())
    };
    let (stopped, (code, end, told)) = tokio::join!(host.started.runtime.stop_all(), client);
    stopped.expect("arrêt");
    assert_eq!((code, end), (CloseCode::Away, None));
    println!(
        "fermetures en {told:?}, nœud arrêté en {:?}",
        started.elapsed()
    );
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(host.metric("push.ended.stopped"), 2);
    assert_eq!((host.metric("push.open"), host.memory()), (0, 0));
    host.started.mail.close();
}

/// Deux sessions d'un même mot de passe : la fin de l'une ferme ses connexions, même quand celles de
/// l'autre viennent d'être confirmées, et ne ferme qu'elles.
#[tokio::test]
async fn an_ended_session_does_not_live_on_another() {
    let host = Host::start("jmap_push_sessions", "").await;
    let jean = host.jean();
    let mut old = connect(&host, &jean.headers, &[]).await.unwrap();
    // Session finie : les ouvertures suivantes en ont une neuve
    let ended = "UPDATE auth_session SET expires_at = time::now() - 1s
         WHERE kind = 'app_password' AND state = 'active'";
    run(&host.client, ended).await;
    let mut kept = Vec::new();
    for _ in 0..3 {
        kept.push(connect(&host, &jean.headers, &[]).await.unwrap());
    }
    let sessions = "RETURN count(SELECT id FROM auth_session WHERE kind = 'app_password')";
    assert_eq!(value::<i64>(&host.client, sessions).await, 2);
    assert_eq!(closing(&mut old).await, CloseCode::Policy);
    let echo = json!([["Core/echo", {}, "e"]]);
    for socket in &mut kept {
        say(socket, &call("un", echo.clone())).await;
        assert_eq!(hear(socket).await["requestId"], "un");
    }
    drop((old, kept));
    host.stop().await;
}

/// Un long message de réglage est lu à part, plus lentement que le suivant : le dernier reçu
/// l'emporte quand même.
#[tokio::test]
async fn the_last_push_setting_wins() {
    let host = Host::start("jmap_push_order", "").await;
    let jean = host.jean();
    let account = key(&host.account);
    let mut socket = connect(&host, &jean.headers, &[]).await.unwrap();
    let mut long = enable(None);
    long["x"] = json!("a".repeat(2 << 20));
    say(&mut socket, &long).await;
    say(&mut socket, &json!({ "@type": "WebSocketPushDisable" })).await;
    let echo = json!([["Core/echo", {}, "e"]]);
    say(&mut socket, &call("lus", echo)).await;
    assert_eq!(hear(&mut socket).await["requestId"], "lus");
    let create = json!([["Mailbox/set", {
        "accountId": account, "create": { "a": { "name": "Chantiers" } }
    }, "0"]]);
    jean.calls(create).await;
    let silent = tokio::time::timeout(Duration::from_secs(3), socket.next()).await;
    assert!(silent.is_err(), "{silent:?}");
    say(&mut socket, &enable(Some("1.2"))).await;
    let told = hear(&mut socket).await;
    assert!(told["changed"][&account].is_object(), "{told}");
    drop(socket);
    host.stop().await;
}
