// SPDX-License-Identifier: AGPL-3.0-only

//! Notifications JMAP application fermée dans l'hôte (lot 12, sous-lot 12i) : abonnements par
//! `PushSubscription`, faux service push local qui déchiffre ce qu'il reçoit, adresses interdites,
//! révocation, refus et pannes, deux nœuds, arrêt après une réservation.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_auth::AppProtocol;
use lyxal_crypto::{hkdf_sha256, EcdsaP256SigningKey, SecretBytes};
use lyxal_groupware::net::bind::bind_listeners;
use lyxal_groupware::runtime::{self, Started};
use lyxal_host::database::Database;
use lyxal_mail::{PushService, PushSettings, PushTransport};
use lyxal_outbound::{HostResolver, OutboundClient};
use lyxal_runtime::health::HealthStatus;
use lyxal_secrets::models::Stage;
use lyxal_secrets::{ClientWrite, SecretsClient, SecretsStore};
use serde_json::{json, Value};

use crate::dav::basic;
use crate::imip::dns;
use crate::imip_received::post;
use crate::jmap::{key, short, Client, Host};
use crate::mail_service::{lenient_spam, mail_health};
use crate::submission::{issue_password, run, value, values, JEAN_LOGIN};
use crate::support::{capture_logs_at, database, eventually, eventually_seen, smtp_listener};

const VAPID: &str = "urn:ietf:params:jmap:webpush-vapid";
pub(crate) const PUSH: &str =
    "push = true\npush_contact = \"mailto:exploitant@example.test\"\npush_hosts = [\"push.example.test\"]\n";
/// Jamais pendant un essai.
const NEVER: Duration = Duration::from_secs(3_600);
/// Le service reçoit, et ne répond pas.
const SILENT: u16 = 0;
const OFTEN: Duration = Duration::from_millis(200);
/// Clé privée 1 de l'appareil : sa clé publique est le générateur de P-256, et le secret partagé
/// l'abscisse de la clé éphémère du serveur. Le déchiffrement ne demande donc que HKDF et AES.
const DEVICE_X: &str = "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296";
const DEVICE_Y: &str = "4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5";
const DEVICE_AUTH: [u8; 16] = *b"secret-appareil!";

fn unhex(text: &str) -> Vec<u8> {
    let pairs = text.as_bytes().chunks(2);
    pairs
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn device_public() -> Vec<u8> {
    [vec![4], unhex(DEVICE_X), unhex(DEVICE_Y)].concat()
}

/// Contenu d'un corps `aes128gcm` (RFC 8188, RFC 8291).
fn decrypt(body: &[u8]) -> Value {
    let (salt, rest) = body.split_at(16);
    assert_eq!(
        rest[..5],
        [0, 0, 16, 0, 65],
        "taille d'un segment et d'une clé"
    );
    let (server, sealed) = rest[5..].split_at(65);
    let derive = |ikm: &[u8], salt: &[u8], info: &[u8], length| {
        let ikm = SecretBytes::new(ikm.to_vec()).unwrap();
        let derived = hkdf_sha256(&ikm, Some(salt), info, length).unwrap();
        derived.expose_secret().to_vec()
    };
    let info = [b"WebPush: info\0", &device_public()[..], server].concat();
    let ikm = derive(&server[1..33], &DEVICE_AUTH, &info, 32);
    let content = derive(&ikm, salt, b"Content-Encoding: aes128gcm\0", 16);
    let nonce = derive(&ikm, salt, b"Content-Encoding: nonce\0", 12);
    // GCM chiffre en mode compteur, à partir de 2
    let mut process = std::process::Command::new("openssl")
        .args(["enc", "-d", "-aes-128-ctr", "-nopad", "-K", &hex(&content)])
        .args(["-iv", &format!("{}00000002", hex(&nonce))])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("openssl introuvable");
    let mut input = process.stdin.take().unwrap();
    std::io::Write::write_all(&mut input, &sealed[..sealed.len() - 16]).unwrap();
    drop(input);
    let text = process.wait_with_output().unwrap().stdout;
    let text = text.strip_suffix(&[2]).expect("fin du segment");
    serde_json::from_slice(text).unwrap()
}

/// Requête reçue par le faux service push.
#[derive(Clone)]
pub(crate) struct Received {
    pub(crate) path: String,
    headers: HeaderMap,
    body: Bytes,
    pub(crate) at: Instant,
}

impl Received {
    fn header(&self, name: &str) -> &str {
        self.headers[name].to_str().unwrap()
    }
}

#[derive(Default)]
struct Fake {
    received: Vec<Received>,
    /// Réponse de chaque chemin ; 201 sinon.
    answers: HashMap<String, (u16, Option<&'static str>)>,
    names: HashMap<String, SocketAddr>,
}

/// Service push local, et noms qui y mènent.
#[derive(Clone, Default)]
pub(crate) struct PushHost(Arc<Mutex<Fake>>);

#[async_trait]
impl HostResolver for PushHost {
    async fn lookup(&self, host: &str, _port: u16) -> std::io::Result<Vec<SocketAddr>> {
        let found = self.fake().names.get(host).copied();
        found
            .map(|address| vec![address])
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "nom inconnu"))
    }
}

async fn receive(
    State(host): State<PushHost>,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let path = uri.path().to_owned();
    let (status, extra) = {
        let mut fake = host.fake();
        let answer = fake.answers.get(&path).copied().unwrap_or((201, None));
        fake.received.push(Received {
            path,
            headers,
            body,
            at: Instant::now(),
        });
        answer
    };
    if status == SILENT {
        tokio::time::sleep(NEVER).await;
    }
    let status = StatusCode::from_u16(status).unwrap();
    match extra.and_then(|extra| extra.split_once(": ")) {
        Some(header) => (status, [header]).into_response(),
        None => status.into_response(),
    }
}

impl PushHost {
    pub(crate) async fn start() -> Self {
        let host = Self::default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        for name in ["push.example.test", "fcm.googleapis.com"] {
            host.fake().names.insert(name.to_owned(), address);
        }
        let router = axum::Router::new()
            .fallback(receive)
            .with_state(host.clone());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        host
    }

    fn fake(&self) -> MutexGuard<'_, Fake> {
        self.0.lock().unwrap()
    }

    fn answer(&self, path: &str, status: u16, header: Option<&'static str>) {
        self.fake()
            .answers
            .insert(path.to_owned(), (status, header));
    }

    pub(crate) fn count(&self) -> usize {
        self.fake().received.len()
    }

    /// Requêtes reçues à ce chemin.
    fn at(&self, path: &str) -> Vec<Received> {
        let fake = self.fake();
        let received = fake.received.iter().filter(|one| one.path == path);
        received.cloned().collect()
    }

    pub(crate) fn taken(&self) -> Vec<Received> {
        std::mem::take(&mut self.fake().received)
    }

    fn paths(&self) -> Vec<String> {
        let fake = self.fake();
        fake.received.iter().map(|one| one.path.clone()).collect()
    }

    /// Chacun de ces chemins a reçu une requête.
    async fn reached(&self, paths: &[&str]) {
        let deadline = Instant::now() + Duration::from_secs(60);
        while !paths.iter().all(|path| !self.at(path).is_empty()) {
            let seen = self.paths();
            assert!(
                Instant::now() < deadline,
                "{paths:?} attendus, reçus : {seen:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// `count` requêtes en tout à ce chemin, et la dernière déchiffrée.
    async fn message(&self, path: &str, count: usize) -> (Received, Value) {
        eventually(&format!("envoi {count} à {path}"), || {
            self.at(path).len() >= count
        })
        .await;
        let received = self.at(path);
        assert_eq!(received.len(), count, "{path}");
        let last = received.last().unwrap().clone();
        let text = decrypt(&last.body);
        (last, text)
    }

    pub(crate) fn transport(&self, sweep: Duration) -> PushTransport {
        let client = OutboundClient::for_local_tests(
            "lyxal-mail",
            PushService::http_settings(),
            self.clone(),
        );
        PushTransport {
            client: client.unwrap(),
            settings: PushSettings {
                sweep_interval: sweep,
                service_retry: Duration::from_millis(500),
                ..PushSettings::default()
            },
        }
    }
}

/// Hôte dont les notifications sont actives ; sa clé VAPID est lue.
pub(crate) async fn hosted(name: &str, extra: &str, push: &PushHost, sweep: Duration) -> Host {
    let database = database(name).await.into();
    let extra = format!("{PUSH}{extra}");
    let transport = Some(push.transport(sweep));
    let host = Host::start_sending(database, name, &extra, transport).await;
    eventually_seen("clé VAPID annoncée", || async {
        host.jean().session().await["capabilities"][VAPID].is_object()
    })
    .await;
    host
}

fn keys() -> Value {
    json!({
        "p256dh": URL_SAFE_NO_PAD.encode(device_public()),
        "auth": URL_SAFE_NO_PAD.encode(DEVICE_AUTH)
    })
}

pub(crate) fn wanted(url: &str) -> Value {
    json!({ "deviceClientId": "essai", "url": url, "keys": keys(), "types": null })
}

async fn create(client: &Client<'_>, subscription: Value) -> Value {
    let set = json!({ "create": { "a": subscription } });
    client.call("PushSubscription/set", set).await
}

async fn update(client: &Client<'_>, id: &str, patch: Value) -> Value {
    let set = json!({ "update": { id: patch } });
    client.call("PushSubscription/set", set).await
}

/// Abonnement prouvé de ce logiciel, à un chemin du service push de l'installation.
pub(crate) async fn subscribe(client: &Client<'_>, push: &PushHost, path: &str) -> String {
    let created = create(client, wanted(&format!("https://push.example.test{path}"))).await;
    let id = created["created"]["a"]["id"].as_str();
    let id = id.unwrap_or_else(|| panic!("{created}")).to_owned();
    let (_, verification) = push.message(path, 1).await;
    assert_eq!(verification["pushSubscriptionId"], json!(id));
    let code = json!({ "verificationCode": verification["verificationCode"] });
    let updated = update(client, &id, code).await;
    assert!(updated["updated"].get(&id).is_some(), "{updated}");
    id
}

/// Les envois en cours sont notés, et le délai avant les suivants est passé.
async fn later(host: &Host) {
    let sending =
        "RETURN count(SELECT id FROM mail_push_subscription WHERE claimed_until > time::now())";
    eventually_seen("envois notés", || async {
        value::<usize>(&host.client, sending).await == 0
    })
    .await;
    run(
        &host.client,
        "UPDATE mail_push_subscription SET due_at = NONE;",
    )
    .await;
}

/// Il reste `count` abonnements.
async fn left(host: &Host, count: usize) {
    eventually_seen(&format!("{count} abonnements"), || async {
        kept(host).await == count
    })
    .await;
}

async fn kept(host: &Host) -> usize {
    value(
        &host.client,
        "RETURN count(SELECT id FROM mail_push_subscription)",
    )
    .await
}

fn metric(host: &Host, name: &str) -> u64 {
    host.started.mail.snapshot().jmap_push.expect("mesures")[name]
}

/// Ce dont la sonde du courrier se plaint, et si ce sont les notifications.
async fn complaint(host: &Host) -> (bool, Option<String>) {
    // Un nœud de l'autre hôte : après cinq minutes, son absence serait signalée d'abord
    let other = "UPSERT runtime_node:essai SET node_id = 'essai', host = 'lyxal_server', modules = [], started_at = time::now(), seen_at = time::now();";
    run(&host.client, other).await;
    let (status, message) = mail_health(&host.started).await;
    let told = message
        .as_ref()
        .is_some_and(|message| message.contains("notifications JMAP"));
    (status == HealthStatus::Degraded && told, message)
}

async fn receive_mail(host: &Host, number: usize) {
    let (store, inbox) = (&host.started.services.system, host.mailbox("inbox").await);
    host.deliver(store, &inbox, short(number, 0)).await;
}

/// Un balayage plus long que le délai de la base va jusqu'au bout, chaque page ayant le sien. Une
/// page en échec est relue seule, et les comptes des précédentes restent suivis.
#[tokio::test]
async fn a_long_sweep_reaches_its_last_page() {
    let push = PushHost::start().await;
    let host = hosted("jmap_sub_pages", "", &push, NEVER).await;
    // Cinq pages de 2 s, un compte chacune ; la troisième échoue une fois
    run(
        &host.client,
        "DEFINE TABLE essai_page SCHEMALESS;
        DEFINE FUNCTION OVERWRITE fn::mail_push_sweep($params: object) {
            LET $page = <int> ($params.after ?? '0');
            LET $failed = $page = 2 AND (SELECT VALUE page FROM essai_page WHERE page = 2) = [];
            CREATE essai_page CONTENT { page: $page, at: time::now() };
            sleep(2s);
            IF $failed { RETURN fn::error_result('MAIL_WRITE_FORBIDDEN', 'fr', {}); };
            RETURN fn::result_ok({ accounts: [type::record('mail_account', string::concat('page', <string> $page))], ready: [],
                next: IF $page < 4 { <string> ($page + 1) } ELSE { NONE } });
        };",
    )
    .await;
    let mut transport = push.transport(NEVER);
    transport.settings.page_timeout = Duration::from_secs(8);
    let node = second_with(&host, transport).await;
    let read = "RETURN (SELECT page, at FROM essai_page ORDER BY at).page";
    eventually_seen("dernière page lue", || async {
        values::<i64>(&host.client, read).await.contains(&4)
    })
    .await;
    let pages: Vec<i64> = values(&host.client, read).await;
    assert_eq!(pages, [0, 1, 2, 2, 3, 4]);
    eventually("comptes des cinq pages suivis", || {
        node.mail.snapshot().jmap_push.expect("mesures")["accounts"] == 5
    })
    .await;
    node.runtime.stop_all().await.expect("arrêt");
    node.mail.close();
    host.stop().await;
}

/// Un autre logiciel de jean.
async fn tablet(host: &Host) -> Client<'_> {
    let password = issue_password(
        &host.client,
        &host.config,
        ("jean", "alpha"),
        "Tablette",
        &["mail.mailbox.access", "mail.send"],
        &[AppProtocol::Jmap],
    );
    host.client_of(&basic(JEAN_LOGIN, &password.await))
}

/// Le dernier envoi à ce chemin annonce cet état des messages.
async fn announced(push: &PushHost, path: &str, account: &str, email: &Value) {
    eventually("dernier état annoncé", || {
        let received = push.at(path);
        let told = received.last().map(|last| decrypt(&last.body));
        told.is_some_and(|told| told["changed"][account]["Email"] == *email)
    })
    .await;
}

#[tokio::test]
async fn a_device_proves_its_address_then_hears_changes() {
    let push = PushHost::start().await;
    let extra = format!("{}{}", dns().await, smtp_listener("smtp", ""));
    let host = hosted("jmap_sub", &extra, &push, NEVER).await;
    lenient_spam(&host.client).await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let (jean, paul, tablet) = (host.jean(), host.paul().await, tablet(&host).await);
    let session = jean.session().await;
    let public = session["capabilities"][VAPID]["applicationServerKey"].as_str();
    let public = public.unwrap().to_owned();
    assert_eq!(URL_SAFE_NO_PAD.decode(&public).unwrap().len(), 65);

    // Adresses qui ne sont pas celles d'un service push, et abonnements incomplets
    let known = "https://push.example.test/refus";
    let with = |name: &str, value: Value| {
        let mut asked = wanted(known);
        asked[name] = value;
        asked
    };
    let short_key = json!({ "p256dh": "AAAA", "auth": "AAAA" });
    let not_a_point = json!({ "p256dh": URL_SAFE_NO_PAD.encode([4; 65]), "auth": URL_SAFE_NO_PAD.encode(DEVICE_AUTH) });
    let mut refused = vec![
        ("keys", with("keys", Value::Null)),
        ("keys", with("keys", short_key)),
        ("keys", with("keys", not_a_point)),
        ("expires", with("expires", json!("2020-01-01T00:00:00Z"))),
        (
            "deviceClientId",
            with("deviceClientId", json!("x".repeat(3_000))),
        ),
    ];
    for url in [
        "http://push.example.test/a",
        "https://ailleurs.test/a",
        "https://jean:secret@push.example.test/a",
        "https://127.0.0.1/a",
        "https://[::ffff:10.0.0.1]/a",
        "https://localhost/a",
        "https://fcm.googleapis.com:8443/a",
        "file:///etc/passwd",
    ] {
        refused.push(("url", with("url", json!(url))));
    }
    for (property, asked) in refused {
        let answered = create(&jean, asked.clone()).await;
        let error = &answered["notCreated"]["a"];
        assert_eq!(error["type"], "invalidProperties", "{asked} : {answered}");
        assert_eq!(error["properties"], json!([property]), "{asked}");
    }
    assert_eq!((push.count(), kept(&host).await), (0, 0));

    // Un abonnement ne reçoit que son code avant la preuve
    let path = "/appareil-secret";
    let created = create(&jean, wanted(&format!("https://push.example.test{path}"))).await;
    let created = &created["created"]["a"];
    let id = created["id"].as_str().unwrap().to_owned();
    assert!(created["expires"].is_string(), "{created}");
    let (request, verification) = push.message(path, 1).await;
    assert_eq!(verification["@type"], "PushVerification");
    assert_eq!(request.header("content-type"), "application/json");
    assert_eq!(request.header("content-encoding"), "aes128gcm");
    assert_eq!(request.header("ttl"), "86400");
    assert_eq!(request.header("urgency"), "normal");
    let authorization = request.header("authorization").strip_prefix("vapid t=");
    let (token, k) = authorization.unwrap().split_once(", k=").unwrap();
    assert_eq!(k, public);
    let claims = URL_SAFE_NO_PAD
        .decode(token.split('.').nth(1).unwrap())
        .unwrap();
    let claims: Value = serde_json::from_slice(&claims).unwrap();
    assert_eq!(claims["aud"], "https://push.example.test");
    assert_eq!(claims["sub"], "mailto:exploitant@example.test");

    receive_mail(&host, 1).await;
    let wrong = update(&jean, &id, json!({ "verificationCode": "faux" })).await;
    let error = &wrong["notUpdated"][&id];
    assert_eq!(error["properties"], json!(["verificationCode"]), "{wrong}");
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(push.count(), 1);

    // Il n'est qu'au logiciel qui l'a créé
    for stranger in [&tablet, &paul] {
        let seen = stranger.call("PushSubscription/get", json!({})).await;
        assert_eq!(seen["list"], json!([]));
        let code = json!({ "verificationCode": verification["verificationCode"] });
        let refused = update(stranger, &id, code).await;
        assert_eq!(refused["notUpdated"][&id]["type"], "notFound", "{refused}");
        let set = json!({ "destroy": [id] });
        let refused = stranger.call("PushSubscription/set", set).await;
        assert_eq!(refused["notDestroyed"][&id]["type"], "notFound");
    }

    // Prouvé : ce qui a changé depuis la création est dit aussitôt
    let code = json!({ "verificationCode": verification["verificationCode"] });
    let updated = update(&jean, &id, code).await;
    assert!(updated["updated"].get(&id).is_some(), "{updated}");
    let (request, told) = push.message(path, 2).await;
    // Rangé par un logiciel, et non reçu : rien ne presse
    assert_eq!(request.header("urgency"), "low");
    assert_eq!(told["@type"], "StateChange");
    let account = key(&host.account);
    let empty = json!({ "accountId": account, "ids": [] });
    let email = jean.call("Email/get", empty.clone()).await;
    assert_eq!(told["changed"][&account]["Email"], email["state"], "{told}");
    assert!(told["changed"][&account]["EmailDelivery"].is_null());
    assert_eq!(told["changed"].as_object().unwrap().len(), 1);

    let seen = jean.call("PushSubscription/get", json!({})).await;
    assert_eq!(seen["list"][0]["id"], json!(id));
    assert_eq!(seen["list"][0]["deviceClientId"], "essai");
    assert!(seen["list"][0].get("url").is_none(), "{seen}");
    let asked = json!({ "properties": ["id", "url"] });
    let refused = jean.call("PushSubscription/get", asked).await;
    assert_eq!(refused["type"], "forbidden");

    // Dix secondes entre deux envois
    receive_mail(&host, 2).await;
    eventually("envoi suivant", || push.at(path).len() >= 3).await;
    assert!(push.at(path)[2].at - request.at >= Duration::from_secs(9));

    // Un seul envoi pour ce qui a changé pendant l'attente, tenue ici aussi longtemps qu'il faut
    let email = jean.call("Email/get", empty.clone()).await["state"].clone();
    announced(&push, path, &account, &email).await;
    later(&host).await;
    let waits = "UPDATE mail_push_subscription SET due_at = time::now() + 1h;";
    run(&host.client, waits).await;
    let sent = push.count();
    receive_mail(&host, 3).await;
    let message = "From: <anais@ailleurs.test>\r\nTo: <jean@alpha.test>\r\nSubject: Chantier\r\n\r\nBonjour.\r\n";
    post(host.smtp(), "anais@ailleurs.test", message).await;
    let both = jean.call("Email/get", empty.clone()).await["state"].clone();
    assert_eq!(push.count(), sent);
    later(&host).await;
    receive_mail(&host, 4).await;
    let last = jean.call("Email/get", empty).await["state"].clone();
    eventually("envoi groupé", || push.count() > sent).await;
    let grouped = push.at(path)[sent].clone();
    let told = decrypt(&grouped.body);
    assert_eq!(grouped.header("urgency"), "normal");
    assert!(told["changed"][&account]["EmailDelivery"].is_string());
    // Le dernier message, qui réveille le worker, est annoncé avec les deux autres ou après eux
    let told = &told["changed"][&account]["Email"];
    assert!([&both, &last].contains(&told), "{told}");
    announced(&push, path, &account, &last).await;
    later(&host).await;
    let sent = push.count();

    let set = json!({ "destroy": [id] });
    let destroyed = jean.call("PushSubscription/set", set).await;
    assert_eq!(destroyed["destroyed"], json!([id]));
    receive_mail(&host, 5).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!((push.count(), kept(&host).await), (sent, 0));

    // Le premier envoi est le code
    assert_eq!(
        (metric(&host, "codes_sent"), metric(&host, "accepted")),
        (1, sent as u64 - 1)
    );
    let (ours, _) = complaint(&host).await;
    assert!(!ours);
    let (logs, auth) = (logs.text(), URL_SAFE_NO_PAD.encode(DEVICE_AUTH));
    for secret in ["appareil-secret", "push.example.test", auth.as_str(), token] {
        // Au niveau `debug`, la bibliothèque HTTP nomme le service joint, jamais l'adresse
        let library =
            |line: &str| secret == "push.example.test" && line.contains(" DEBUG hyper_util::");
        let told = logs
            .lines()
            .find(|line| line.contains(secret) && !library(line));
        assert_eq!(told, None, "{secret} au journal");
    }
    host.stop().await;
}

/// Sans l'événement, le contrôle fait avant chaque envoi suffit à ne plus rien envoyer.
#[tokio::test]
async fn a_revoked_password_ends_its_subscriptions() {
    let push = PushHost::start().await;
    let host = hosted("jmap_sub_revoked", "", &push, OFTEN).await;
    let (jean, tablet) = (host.jean(), tablet(&host).await);
    subscribe(&jean, &push, "/a").await;
    subscribe(&tablet, &push, "/b").await;
    let revoke = |name: &str| {
        format!(
            "LET $app = (SELECT VALUE id FROM ONLY auth_app_password WHERE name = '{name}' LIMIT 1);
             LET $revoked = fn::auth_app_password_revoke({{ session: 'auth_session:jean', app_password: <string> $app }});
             IF !$revoked.ok {{ THROW $revoked.error.code; }};"
        )
    };
    run(&host.client, &revoke("Courrier JMAP")).await;
    left(&host, 1).await;

    // Abonnement à l'événement coupé
    let off =
        "UPDATE event_subscription SET is_active = false WHERE name = 'mail_app_password_revoked';";
    run(&host.client, off).await;
    run(&host.client, &revoke("Tablette")).await;
    push.taken();
    later(&host).await;
    receive_mail(&host, 1).await;
    left(&host, 0).await;
    assert_eq!(push.count(), 0);
    host.stop().await;
}

/// Ce qu'une réponse fait à l'abonnement : occupé, en panne, clos, redirigé, et nom qui mène
/// soudain au réseau interne.
#[tokio::test]
async fn an_answer_decides_what_becomes_of_a_subscription() {
    let push = PushHost::start().await;
    let host = hosted("jmap_sub_answers", "", &push, OFTEN).await;
    let jean = host.jean();
    for path in ["/lent", "/panne", "/clos", "/ailleurs", "/sain"] {
        subscribe(&jean, &push, path).await;
    }
    // Un envoi accepté prouve que le service prend la clé
    push.taken();
    later(&host).await;
    receive_mail(&host, 1).await;
    push.reached(&["/lent", "/panne", "/clos", "/ailleurs", "/sain"])
        .await;
    eventually("premiers envois notés", || metric(&host, "accepted") >= 5).await;
    later(&host).await;
    push.taken();
    push.answer("/lent", 429, Some("retry-after: 7200"));
    push.answer("/clos", 410, None);
    later(&host).await;
    receive_mail(&host, 2).await;
    push.reached(&["/lent", "/panne", "/clos", "/ailleurs", "/sain"])
        .await;
    // Le seul qui attend aussi longtemps que demandé
    let waits =
        "RETURN array::len(SELECT id FROM mail_push_subscription WHERE due_at > time::now() + 90m AND attempts = 1 AND refusals = 0)";
    eventually_seen("attente demandée", || async {
        value::<usize>(&host.client, waits).await == 1
    })
    .await;
    left(&host, 4).await;

    // Redirection jamais suivie, refus compté contre cet abonnement seulement
    later(&host).await;
    push.taken();
    push.answer("/lent", 201, None);
    push.answer("/panne", 503, None);
    push.answer(
        "/ailleurs",
        302,
        Some("location: https://fcm.googleapis.com/vole"),
    );
    later(&host).await;
    receive_mail(&host, 3).await;
    push.reached(&["/lent", "/panne", "/ailleurs", "/sain"])
        .await;
    let counted = "RETURN <string> (SELECT VALUE [attempts, refusals] FROM mail_push_subscription WHERE attempts > 0).sort()";
    // L'ordre des réponses décide si une preuve a précédé le refus : il est compté ou non
    eventually_seen("deux échecs notés", || async {
        let found: String = value(&host.client, counted).await;
        ["[[1, 0], [1, 0]]", "[[1, 0], [1, 1]]"].contains(&found.as_str())
    })
    .await;
    assert!(push.at("/vole").is_empty());

    // Le nom mène au réseau interne : aucune requête, rien de perdu
    let inside = "10.0.0.1:443".parse().unwrap();
    let outside = push.fake().names.insert("push.example.test".into(), inside);
    later(&host).await;
    push.taken();
    receive_mail(&host, 4).await;
    eventually("service suspendu", || {
        metric(&host, "services_suspended") == 1
    })
    .await;
    assert_eq!((push.count(), kept(&host).await), (0, 4));
    let (ours, message) = complaint(&host).await;
    assert!(ours, "{message:?}");
    push.fake()
        .names
        .insert("push.example.test".into(), outside.unwrap());
    push.fake().answers.clear();
    eventually_seen("service repris", || async {
        later(&host).await;
        tokio::time::sleep(Duration::from_millis(250)).await;
        metric(&host, "services_suspended") == 0 && push.count() >= 4
    })
    .await;
    let (ours, _) = complaint(&host).await;
    assert!(!ours);
    host.stop().await;
}

/// Un refus de tous vient du service ou de la clé du nœud : rien n'est effacé, et presque plus
/// rien n'est envoyé.
#[tokio::test]
async fn a_service_that_refuses_everyone_costs_no_subscription() {
    let push = PushHost::start().await;
    let host = hosted("jmap_sub_refused", "", &push, OFTEN).await;
    let jean = host.jean();
    let paths = ["/1", "/2", "/3", "/4", "/5", "/6"];
    for path in paths {
        subscribe(&jean, &push, path).await;
        push.answer(path, 403, None);
    }
    push.taken();
    receive_mail(&host, 1).await;
    for _ in 0..15 {
        later(&host).await;
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert_eq!(kept(&host).await, 6);
    let refusals = "RETURN math::max(SELECT VALUE refusals FROM mail_push_subscription)";
    assert!(value::<i64>(&host.client, refusals).await <= 2);
    // Sans suspension, quinze tours de six envois
    assert!(push.count() < 30, "{}", push.count());
    let (ours, message) = complaint(&host).await;
    assert!(ours, "{message:?}");
    host.stop().await;
}

/// Un service muet ne retient pas les autres envois. Une clé VAPID remplacée ferme les abonnements
/// faits avec l'ancienne, et la session le dit.
#[tokio::test]
async fn a_silent_service_and_a_replaced_key() {
    let push = PushHost::start().await;
    let host = hosted("jmap_sub_key", "", &push, OFTEN).await;
    let jean = host.jean();
    subscribe(&jean, &push, "/muet").await;
    subscribe(&jean, &push, "/sain").await;
    push.taken();
    push.answer("/muet", SILENT, None);
    receive_mail(&host, 1).await;
    eventually("les deux requêtes", || push.count() == 2).await;
    eventually("l'autre envoi", || metric(&host, "accepted") == 1).await;
    eventually("délai de la requête", || metric(&host, "busy") == 1).await;
    let (silent, other) = (push.at("/muet")[0].at, push.at("/sain")[0].at);
    assert!(silent.elapsed() >= Duration::from_secs(8));
    assert!(other < silent + Duration::from_secs(8), "envoi retenu");
    let counted =
        "RETURN <string> (SELECT VALUE [attempts, refusals] FROM mail_push_subscription).sort()";
    eventually_seen("attente notée", || async {
        value::<String>(&host.client, counted).await == "[[0, 0], [1, 0]]"
    })
    .await;

    let before = jean.session().await;
    let master = lyxal_host::services::master_keys(&host.config.secrets, "LYXAL_GROUPWARE");
    let store = SecretsStore::new(Database::from(host.client.clone()));
    let vault = SecretsClient::new(store, master.expect("clé maîtresse"), lyxal_mail::MODULE_ID);
    let write = ClientWrite {
        tenant: None,
        path: "mail/jmap/vapid".to_owned(),
        value: EcdsaP256SigningKey::generate().unwrap().export_pkcs8(),
        stage: Stage::Current,
    };
    vault.write(write).await.expect("clé remplacée");
    eventually_seen("nouvelle clé annoncée", || async {
        jean.session().await["capabilities"][VAPID] != before["capabilities"][VAPID]
    })
    .await;
    let after = jean.session().await;
    assert_ne!(after["state"], before["state"]);
    push.taken();
    later(&host).await;
    receive_mail(&host, 2).await;
    left(&host, 0).await;
    assert_eq!(push.count(), 0);
    push.fake().answers.clear();
    subscribe(&jean, &push, "/neuf").await;
    host.stop().await;
}

/// Deux nœuds, une base : chaque changement part une fois. Un nœud arrêté après sa réservation
/// laisse un bail, que l'autre reprend sans qu'aucun événement ne l'annonce.
#[tokio::test]
async fn two_nodes_send_each_change_once() {
    let push = PushHost::start().await;
    let host = hosted("jmap_sub_nodes", "", &push, OFTEN).await;
    let other = second(&host, &push).await;
    let jean = host.jean();
    subscribe(&jean, &push, "/a").await;
    subscribe(&jean, &push, "/b").await;
    push.taken();
    for number in 1..=8 {
        later(&host).await;
        receive_mail(&host, number).await;
        eventually("les deux envois", || push.count() >= 2 * number).await;
        tokio::time::sleep(Duration::from_millis(450)).await;
        assert_eq!(push.count(), 2 * number);
    }
    eventually("seize envois acceptés", || {
        metric(&host, "accepted") + other.mail.snapshot().jmap_push.unwrap()["accepted"] == 16
    })
    .await;

    // Réservé par un nœud qui n'a rien envoyé
    push.taken();
    later(&host).await;
    let claim =
        "UPDATE mail_push_subscription SET claimed_until = time::now() + 2m, generation += 1;";
    run(&host.client, claim).await;
    receive_mail(&host, 9).await;
    tokio::time::sleep(Duration::from_millis(1_000)).await;
    assert_eq!(push.count(), 0);
    let expired = "UPDATE mail_push_subscription SET claimed_until = time::now() - 1s;";
    run(&host.client, expired).await;
    eventually("bail expiré repris", || push.count() == 2).await;
    other.runtime.stop_all().await.expect("arrêt");
    other.mail.close();
    host.stop().await;
}

/// Second nœud du même hôte sur la même base.
async fn second(host: &Host, push: &PushHost) -> Started {
    second_with(host, push.transport(OFTEN)).await
}

async fn second_with(host: &Host, transport: PushTransport) -> Started {
    let database: Database = host.client.clone().into();
    let mut config = host.config.clone();
    config.jmap.bind = vec!["127.0.0.1:0".parse().unwrap()];
    let sockets = lyxal_groupware::net::https::HttpsSockets::bind(&config).expect("liaison");
    runtime::start_with_push(
        &config,
        &database,
        bind_listeners(&config).expect("écoutes"),
        sockets,
        lyxal_groupware::net::certificates::Certificates::load(&config.tls).expect("certificats"),
        transport,
    )
    .await
    .expect("second nœud")
}
