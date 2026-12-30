// SPDX-License-Identifier: AGPL-3.0-only

//! Adresses `.ics` secrètes à travers l'hôte : création par une session de `lyxal-server`, lecture
//! sans connexion, droits relus, une seule réponse pour toute adresse sans valeur, débits, secret.

use std::sync::Arc;
use std::time::Duration;

use lyxal_auth::models::{ClientInfo, SessionCreateParams, SessionRevokeParams};
use lyxal_auth::services::tokens::access_token;
use lyxal_auth::{
    AppPasswordAttempt, AppPasswordService, AppProtocol, AuthStore, SigningKeyService,
};
use lyxal_crypto::{blake3_hex, SecretString};
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;

use crate::dav::{configured, Connection, Reply, EVENT, HOST};
use crate::imip::{Person, Site};
use crate::imports::{metric, refusal, shared};
use crate::submission::{run, value};
use crate::support::capture_logs_at;

const JSON: &str = "Content-Type: application/json\r\n";
const FEEDS: &str = "/api/v1/calendars/agenda/feeds";

/// Clés et base de l'hôte `name`.
fn keys(
    site: &Site,
    name: &str,
) -> (
    AuthStore,
    Arc<SigningKeyService<lyxal_crypto::StaticKeyResolver>>,
) {
    let config = configured(name, "");
    let crypto = lyxal_host::services::application_crypto(&config.crypto, "LYXAL_GROUPWARE");
    let store = AuthStore::new(site.client.clone());
    let keys = SigningKeyService::new(store.clone(), crypto.unwrap().unwrap());
    (store, Arc::new(keys))
}

/// Jeton d'accès d'une session ouverte par `who`, comme le rend `lyxal-server` après une connexion.
async fn signed_in(site: &Site, name: &str, who: &str) -> (String, String) {
    let (store, keys) = keys(site, name);
    let key = keys.signing_key().await.unwrap();
    let of = |field: &str| {
        format!("RETURN <string> (SELECT VALUE {field} FROM ONLY auth_session:{who})")
    };
    let issued = store.session_create(SessionCreateParams {
        identity: value(&site.client, &of("identity")).await,
        organization: Some(value(&site.client, &of("organization")).await),
        amr: vec!["password".into()],
        client: ClientInfo::default(),
        access_slot: key.slot.clone(),
        refresh_token_hash: blake3_hex(format!("{name}{who}").as_bytes()),
    });
    let issued = issued.await.unwrap();
    let database = configured(name, "").database;
    let token = access_token(&key, &database.namespace, &database.database, &issued).unwrap();
    let session = lyxal_surreal::ToSql::to_sql(&issued.session);
    (
        format!("Authorization: Bearer {}\r\n", token.expose_secret()),
        session,
    )
}

async fn send(site: &Site, method: &str, path: &str, headers: &str, body: &str) -> Reply {
    let mut connection = Connection::open(site.https, HOST).await;
    connection.send(method, path, headers, body).await;
    connection.reply().await
}

async fn create(site: &Site, bearer: &str, path: &str, asked: Value) -> Reply {
    send(
        site,
        "POST",
        path,
        &format!("{bearer}{JSON}"),
        &asked.to_string(),
    )
    .await
}

/// Chemin de l'adresse créée, et son identifiant.
fn created(reply: &Reply) -> (String, String) {
    assert_eq!(reply.status, 201, "{}", reply.body);
    let answer: Value = serde_json::from_str(&reply.body).unwrap();
    let url = answer["data"]["url"].as_str().unwrap();
    let path = url.strip_prefix(&format!("https://{HOST}")).unwrap();
    let feed = answer["data"]["feed"].as_str().unwrap();
    (path.to_string(), feed.to_string())
}

fn busy() -> Value {
    json!({ "label": "Famille", "level": "busy" })
}

/// Lit une adresse comme un logiciel d'agendas : sans mot de passe.
async fn read(site: &Site, path: &str, headers: &str) -> Reply {
    send(site, "GET", path, headers, "").await
}

/// Un événement de demain.
async fn tomorrow(site: &Site, uid: &str, summary: &str) -> String {
    let day: String = value(
        &site.client,
        "RETURN time::format(time::now() + 1d, '%Y%m%d')",
    )
    .await;
    EVENT
        .replace("20270110", &day)
        .replace("UID:rdv", &format!("UID:{uid}\r\nSUMMARY:{summary}"))
}

async fn details(site: &Site) {
    let query =
        "fn::calendar_settings_set({ tenant: 'auth_organization:alpha', feed_level: 'details' })";
    run(&site.client, query).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_calendar_is_followed_without_any_account() {
    let site = Site::start("feeds_read").await;
    let jean = site.jean();
    let (bearer, _) = signed_in(&site, "feeds_read", "jean").await;
    details(&site).await;
    site.put("un", &tomorrow(&site, "un", "Dalle").await).await;
    let secret = tomorrow(&site, "deux", "Hopital").await;
    let secret = secret.replace("END:VEVENT", "CLASS:PRIVATE\r\nEND:VEVENT");
    site.put("deux", &secret).await;

    let made = create(&site, &bearer, FEEDS, busy()).await;
    assert_eq!(made.header("cache-control"), Some("private, no-store"));
    let (masked, _) = created(&made);
    let asked =
        json!({ "label": "Bureau", "level": "details", "expires_at": "2999-01-01T00:00:00Z" });
    let (open, _) = created(&create(&site, &bearer, FEEDS, asked).await);
    assert_ne!(masked, open);

    let first = read(&site, &masked, "").await;
    assert_eq!(first.status, 200, "{}", first.body);
    for (name, expected) in [
        ("content-type", "text/calendar; charset=utf-8"),
        ("cache-control", "private, no-cache"),
        ("referrer-policy", "no-referrer"),
        ("x-robots-tag", "noindex"),
        ("x-content-type-options", "nosniff"),
    ] {
        assert_eq!(first.header(name), Some(expected), "{}", first.head);
    }
    assert_eq!(
        first.body.matches("SUMMARY:Occupé").count(),
        2,
        "{}",
        first.body
    );
    assert!(!first.body.contains("Dalle") && !first.body.contains("Hopital"));
    let whole = read(&site, &open, "").await;
    assert!(whole.body.contains("SUMMARY:Dalle") && !whole.body.contains("Hopital"));
    assert!(whole.body.ends_with("END:VCALENDAR\r\n"));

    // Rien n'a changé : 304, puis tout de nouveau après une écriture
    let etag = first.header("etag").unwrap().to_string();
    let known = format!("If-None-Match: \"autre\", W/{etag}\r\n");
    let same = read(&site, &masked, &known).await;
    assert_eq!((same.status, &*same.body), (304, ""), "{}", same.head);
    assert_eq!(same.header("etag"), Some(&*etag));
    // `HEAD` : lu jusqu'à la fermeture, des en-têtes sans longueur et aucun corps
    let mut connection = Connection::open(site.https, HOST).await;
    let close = "Connection: close\r\n";
    connection.send("HEAD", &masked, close, "").await;
    let mut head = String::new();
    connection.0.read_to_string(&mut head).await.unwrap();
    assert!(
        head.starts_with("HTTP/1.1 200 ") && head.contains(&etag),
        "{head}"
    );
    assert!(!head.contains("content-length"), "{head}");
    assert!(
        head.ends_with("\r\n\r\n") && !head.contains("VCALENDAR"),
        "{head}"
    );
    site.put("trois", &tomorrow(&site, "trois", "Murs").await)
        .await;
    let changed = read(&site, &masked, &known).await;
    assert_eq!(changed.status, 200);
    assert_eq!(changed.body.matches("BEGIN:VEVENT").count(), 3);

    let refused = send(&site, "PUT", &masked, "", "x").await;
    assert_eq!(
        (refused.status, refused.header("allow")),
        (405, Some("GET, HEAD"))
    );
    // Une adresse n'ouvre rien d'autre
    assert_eq!(read(&site, &jean.agenda, "").await.status, 401);
    assert_eq!(metric(&site, "requests.POST.feed_create.201"), 2);
    assert_eq!(metric(&site, "requests.GET.feed.304"), 1);
    assert_eq!(metric(&site, "requests.GET.feed.200"), 3);
    // Une fois les connexions fermées, plus rien n'est réservé
    let freed = async {
        while site.started.mail.snapshot().memory.used_bytes > 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), freed)
        .await
        .unwrap();
    site.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_a_session_of_who_shares_the_calendar_creates_an_address() {
    let name = "feeds_create";
    let site = Site::start(name).await;
    let paul = Person::new(&site, name, "paul", "alpha").await;
    let (bearer, session) = signed_in(&site, name, "jean").await;

    // Le jeton que `lyxal_auth` donne à un mot de passe d'application ne suffit pas non plus
    let (store, keys) = keys(&site, name);
    let database = configured(name, "").database;
    let service = AppPasswordService::new(store, keys, database.namespace, database.database);
    let jean = site.jean();
    let login = service.authenticate(AppPasswordAttempt {
        username: jean.login.clone(),
        password: SecretString::new(jean.password.clone()).unwrap(),
        protocol: AppProtocol::Dav,
        client: ClientInfo {
            ip: Some("192.0.2.1".into()),
            user_agent: None,
        },
        client_name: None,
        secure: true,
    });
    let login = login.await.unwrap();
    let app = format!(
        "Authorization: Bearer {}\r\n",
        login.access_token.expose_secret()
    );
    let altered = bearer.replace("Bearer ey", "Bearer eY");
    for headers in [
        "",
        &site.basic(),
        "Authorization: Bearer x\r\n",
        &app,
        &altered,
    ] {
        let refused = create(&site, headers, FEEDS, busy()).await;
        assert_eq!(
            refused.header("www-authenticate"),
            Some("Bearer realm=\"Lyxal\"")
        );
        assert_eq!(
            refusal(&refused),
            (401, "GROUPWARE_DAV_UNAUTHORIZED".to_string())
        );
    }
    // Ce jeton n'ouvre rien d'autre de l'hôte
    let refused = send(&site, "PROPFIND", &site.agenda, &bearer, "").await;
    assert_eq!(refused.status, 401);

    let with = |asked: Value| create(&site, &bearer, FEEDS, asked);
    let extra = json!({ "label": "a", "level": "busy", "person": "auth_identity:paul" });
    let past = json!({ "label": "a", "level": "busy", "expires_at": "2020-01-01T00:00:00Z" });
    for (reply, status, code) in [
        (with(extra).await, 400, "GROUPWARE_DAV_BAD_REQUEST"),
        (
            with(json!({ "label": "x".repeat(5_000), "level": "busy" })).await,
            413,
            "GROUPWARE_DAV_TOO_LARGE",
        ),
        (
            with(json!({ "label": "", "level": "busy" })).await,
            400,
            "CALENDAR_INVALID_PARAMETERS",
        ),
        (with(past).await, 400, "CALENDAR_INVALID_PARAMETERS"),
        (
            with(json!({ "label": "a", "level": "details" })).await,
            403,
            "CALENDAR_FEED_LEVEL_FORBIDDEN",
        ),
        (
            create(&site, &bearer, "/api/v1/calendars/inconnu/feeds", busy()).await,
            404,
            "CALENDAR_NOT_FOUND",
        ),
        (
            send(&site, "POST", FEEDS, &bearer, "{}").await,
            415,
            "GROUPWARE_API_MEDIA_TYPE",
        ),
    ] {
        assert_eq!(
            refusal(&reply),
            (status, code.to_string()),
            "{}",
            reply.body
        );
    }

    // Un collègue qui écrit ne partage pas ; au niveau `manage`, oui, tant qu'il l'a
    let (theirs, _) = signed_in(&site, name, "paul").await;
    let path = format!(
        "/api/v1/calendars/{}/feeds",
        shared(&site, &paul, "write").await
    );
    let refused = create(&site, &theirs, &path, busy()).await;
    assert_eq!(
        refusal(&refused),
        (403, "CALENDAR_ACCESS_DENIED".to_string())
    );
    shared(&site, &paul, "manage").await;
    let (address, _) = created(&create(&site, &theirs, &path, busy()).await);
    assert_eq!(read(&site, &address, "").await.status, 200);
    shared(&site, &paul, "read").await;
    assert_eq!(read(&site, &address, "").await.status, 404);

    // Dix par agenda, puis session révoquée
    for _ in 0..9 {
        created(&with(busy()).await);
    }
    assert_eq!(
        refusal(&with(busy()).await),
        (409, "CALENDAR_FEED_LIMIT".to_string())
    );
    let store = AuthStore::new(site.client.clone());
    let revoked = store.session_revoke(SessionRevokeParams {
        session,
        reason: "logout".into(),
    });
    assert!(revoked.await.unwrap().revoked);
    assert_eq!(with(busy()).await.status, 401);
    site.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_address_without_value_says_nothing_of_why() {
    let name = "feeds_rights";
    let site = Site::start(name).await;
    let (bearer, _) = signed_in(&site, name, "jean").await;
    let (cut, feed) = created(&create(&site, &bearer, FEEDS, busy()).await);
    let (address, _) = created(&create(&site, &bearer, FEEDS, busy()).await);
    let known = read(&site, &address, "").await;
    let known = format!("If-None-Match: {}\r\n", known.header("etag").unwrap());
    assert_eq!(read(&site, &address, &known).await.status, 304);

    let unknown = read(&site, &format!("/feeds/{}.ics", "a".repeat(43)), "").await;
    assert_eq!(unknown.status, 404);
    let same = |reply: &Reply| (reply.status, reply.head.clone(), reply.body.clone());
    let revoke = format!("fn::calendar_feed_revoke({{ feed: '{feed}' }})");
    run(&site.client, &revoke).await;
    let short = cut.replace(".ics", "");
    for path in [&*cut, &short, "/feeds/", "/feeds/abc.ics", "/feeds/a/b.ics"] {
        assert_eq!(same(&read(&site, path, "").await), same(&unknown), "{path}");
    }

    // Organisation désactivée, adhésion suspendue, niveau fermé : relus à chaque lecture, 304 compris
    let member =
        "(SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_session:jean.identity LIMIT 1)";
    let member: String = value(&site.client, &format!("RETURN <string> {member}")).await;
    for (off, on) in [
        (
            "UPDATE auth_organization:alpha SET state = 'suspended'".to_string(),
            "UPDATE auth_organization:alpha SET state = 'active'".to_string(),
        ),
        (
            format!("UPDATE {member} SET state = 'suspended'"),
            format!("UPDATE {member} SET state = 'active'"),
        ),
        (
            "fn::calendar_settings_set({ tenant: 'auth_organization:alpha', feed_level: 'none' })"
                .to_string(),
            "fn::calendar_settings_set({ tenant: 'auth_organization:alpha', feed_level: 'busy' })"
                .to_string(),
        ),
    ] {
        run(&site.client, &off).await;
        assert_eq!(
            same(&read(&site, &address, &known).await),
            same(&unknown),
            "{off}"
        );
        run(&site.client, &on).await;
        assert_eq!(read(&site, &address, &known).await.status, 304, "{on}");
    }
    run(&site.client, &format!("DELETE {member}")).await;
    assert_eq!(same(&read(&site, &address, "").await), same(&unknown));
    site.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_address_and_a_network_have_their_hour() {
    let name = "feeds_rates";
    let site = Site::start(name).await;
    let (bearer, _) = signed_in(&site, name, "jean").await;
    let (address, _) = created(&create(&site, &bearer, FEEDS, busy()).await);
    let mut connection = Connection::open(site.https, HOST).await;
    let mut ask = async |path: &str, headers: &str| {
        connection.send("GET", path, headers, "").await;
        connection.reply().await
    };
    let mut etag = String::new();
    for _ in 0..30 {
        let read = ask(&address, "").await;
        assert_eq!(read.status, 200);
        etag = read.header("etag").unwrap().to_string();
    }
    let limited = ask(&address, "").await;
    assert_eq!(limited.status, 429);
    let delay: u64 = limited.header("retry-after").unwrap().parse().unwrap();
    assert!((3_000..=3_600).contains(&delay), "{delay}");
    // Demander si elle a changé reste permis
    let known = format!("If-None-Match: {etag}\r\n");
    assert_eq!(ask(&address, &known).await.status, 304);
    // 300 adresses essayées d'un même réseau : plus rien, même une bonne
    for n in 0..300 {
        let tried = ask(&format!("/feeds/{n:043}.ics"), "").await;
        assert_eq!(tried.status, 404, "{n}");
    }
    assert_eq!(ask(&address, &known).await.status, 429);
    assert_eq!(metric(&site, "limited.feeds"), 2);
    site.stop().await;
}

/// Ni l'adresse, ni le jeton d'accès, ni un titre : journal au niveau `DEBUG`, mesures, événements, base.
#[tokio::test]
async fn an_address_is_written_nowhere() {
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let name = "feeds_secret";
    let site = Site::start(name).await;
    let (bearer, _) = signed_in(&site, name, "jean").await;
    site.put("un", &tomorrow(&site, "un", "Hopital").await)
        .await;
    let (address, feed) = created(&create(&site, &bearer, FEEDS, busy()).await);
    for path in [&*address, &address.replace(".ics", ".icz")] {
        read(&site, path, "").await;
    }
    // Une panne : un texte rangé devenu illisible
    run(
        &site.client,
        "UPDATE calendar_body SET content = <bytes> 'casse'",
    )
    .await;
    let failed = read(&site, &address, "").await;
    assert_eq!(failed.status, 503, "{}", failed.body);
    assert_eq!(failed.header("retry-after"), Some("5"));
    assert!(!failed.head.contains("etag"), "{}", failed.head);
    run(
        &site.client,
        &format!("fn::calendar_feed_revoke({{ feed: '{feed}' }})"),
    )
    .await;
    assert_eq!(read(&site, &address, "").await.status, 404);
    let token = address.replace("/feeds/", "").replace(".ics", "");
    let events: String = value(
        &site.client,
        "RETURN <string> (SELECT VALUE payload FROM event_outbox WHERE event_type IN ['calendar.feed.created', 'calendar.feed.revoked'])",
    )
    .await;
    assert_eq!(events.matches("feed_id").count(), 2, "{events}");
    let rows: String = value(
        &site.client,
        "RETURN <string> (SELECT * FROM calendar_feed)",
    )
    .await;
    let metrics = format!("{:?}", site.started.mail.snapshot().https.unwrap().dav);
    let logs = logs.text();
    assert!(logs.contains("route=\"feed\""), "le journal est bien lu");
    assert!(logs.contains("lecture en échec") && logs.contains("status=503"));
    let bearer = bearer.trim_end().replace("Authorization: Bearer ", "");
    for (place, text) in [
        ("journal", &logs),
        ("événements", &events),
        ("base", &rows),
        ("mesures", &metrics),
    ] {
        assert!(!text.contains(&token) && !text.contains(&bearer), "{place}");
    }
    let digest = blake3_hex(token.as_bytes());
    assert!(rows.contains(&digest));
    for (place, text) in [
        ("journal", &logs),
        ("événements", &events),
        ("mesures", &metrics),
    ] {
        assert!(
            !text.contains(&digest) && !text.contains("Famille"),
            "{place}"
        );
    }
    site.stop().await;
}

/// Un agenda de plus de 10 Mio : le fichier rendu est entier, et l'exploitant sait qu'il en manque.
#[tokio::test]
async fn an_operator_sees_that_events_are_missing() {
    let (logs, _guard) = capture_logs_at(tracing::Level::WARN);
    let name = "feeds_cut";
    let site = Site::start(name).await;
    details(&site).await;
    let (bearer, _) = signed_in(&site, name, "jean").await;
    // Quatorze séries, chacune de quinze dates longuement décrites : 12 Mio
    let days = "RETURN array::range(1..=15).map(|$n| time::format(time::now() + duration::from_days($n), '%Y%m%d')).join(' ')";
    let days: String = value(&site.client, days).await;
    let long = "x".repeat(58_000);
    let first = &days[..8];
    let mut series = format!("BEGIN:VEVENT\r\nUID:nUID\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:{first}T080000Z\r\nDURATION:PT1H\r\nRRULE:FREQ=DAILY;COUNT=15\r\nSUMMARY:Dalle\r\nEND:VEVENT\r\n");
    for day in days.split(' ') {
        series += &*format!("BEGIN:VEVENT\r\nUID:nUID\r\nDTSTAMP:20260101T000000Z\r\nRECURRENCE-ID:{day}T080000Z\r\nDTSTART:{day}T090000Z\r\nDURATION:PT1H\r\nSUMMARY:Dalle\r\nDESCRIPTION:{long}\r\nEND:VEVENT\r\n");
    }
    for n in 0..14 {
        let events = series.replace("nUID", &format!("n{n}"));
        let text =
            format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\n{events}END:VCALENDAR\r\n");
        site.put(&format!("n{n}"), &text).await;
    }
    let asked = json!({ "label": "Bureau", "level": "details" });
    let (address, _) = created(&create(&site, &bearer, FEEDS, asked).await);
    let feed = read(&site, &address, "").await;
    assert_eq!(feed.status, 200);
    assert!(feed.body.len() <= 10 * 1024 * 1024 && feed.body.ends_with("END:VCALENDAR\r\n"));
    let shown = feed.body.matches("RRULE:").count();
    assert!((9..14).contains(&shown), "{shown}");
    assert_eq!(metric(&site, "feeds.cut"), 1);
    let logs = logs.text();
    assert!(logs.contains("ses derniers événements manquent"), "{logs}");
    assert!(!logs.contains("Dalle") && !logs.contains(&address[7..]));
    site.stop().await;
}

/// Durées à travers l'hôte, base à part : `LYXAL_SURREAL_WS_URL`, `_USER`, `_PASS` ;
/// `cargo test --release -p lyxal-groupware --test it feeds::measures -- --ignored --nocapture`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, lancée à la main"]
async fn measures() {
    let name = format!("feeds{}", std::process::id());
    let database = crate::two_hosts::remote("lyxal_test", &name).await;
    let site = Site::start_on(database, &name, "").await;
    details(&site).await;
    let (bearer, _) = signed_in(&site, &name, "jean").await;
    let one = tomorrow(&site, "n", &"x".repeat(700)).await;
    let from = one.find("BEGIN:VEVENT").unwrap();
    let inside = &one[from..one.find("END:VCALENDAR").unwrap()];
    let items: String = (0..500)
        .map(|n| inside.replace("UID:n", &format!("UID:n{n}")))
        .collect();
    let file = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\n{items}END:VCALENDAR\r\n");
    let head = format!("{}Content-Type: text/calendar\r\n", site.basic());
    let sent = send(
        &site,
        "POST",
        "/api/v1/calendars/agenda/import",
        &head,
        &file,
    )
    .await;
    assert_eq!(sent.status, 202, "{}", sent.body);
    let kept = "RETURN array::len(SELECT VALUE id FROM calendar_object)";
    while value::<i64>(&site.client, kept).await < 500 {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let mut connection = Connection::open(site.https, HOST).await;
    let (mut full, mut unchanged) = (Vec::new(), Vec::new());
    let mut size = 0;
    for _ in 0..4 {
        let asked = json!({ "label": "Mesure", "level": "details" });
        let (address, _) = created(&create(&site, &bearer, FEEDS, asked).await);
        let mut etag = String::new();
        for _ in 0..25 {
            let start = std::time::Instant::now();
            connection.send("GET", &address, "", "").await;
            let read = connection.reply().await;
            full.push(start.elapsed());
            assert_eq!(
                (read.status, read.body.matches("BEGIN:VEVENT").count()),
                (200, 500)
            );
            size = read.body.len();
            etag = format!("If-None-Match: {}\r\n", read.header("etag").unwrap());
        }
        for _ in 0..100 {
            let start = std::time::Instant::now();
            connection.send("GET", &address, &etag, "").await;
            assert_eq!(connection.reply().await.status, 304);
            unchanged.push(start.elapsed());
        }
    }
    for (what, mut times) in [("entier", full), ("304", unchanged)] {
        times.sort();
        let at = |part: usize| times[times.len() * part / 100];
        println!(
            "{what} : p50 {:.1?} ; p95 {:.1?} ; {} lectures ; {} Kio",
            at(50),
            at(95),
            times.len(),
            size / 1024
        );
    }
    site.stop().await;
}
