//! Sessions des personnes sur un vrai serveur SurrealDB (`LYXAL_SURREAL_BIN` ou `surreal` du
//! PATH) et sur `mem://` : un jeton refusé ou expiré, une coupure, une base rouverte aux invités
//! ne donnent jamais les droits de la session système.

use super::*;
use crate::config::SecretPassword;
use crate::database::{connect_database, Database};
use std::num::NonZeroUsize;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU16, AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;
use surrealdb::opt::auth::Record;
use surrealdb::types::SurrealValue;
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

struct Server(Child, u16);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn server(guests: bool) -> Server {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("port libre")
        .port();
    let bind = format!("127.0.0.1:{port}");
    let mut args = vec![
        "start", "--bind", &bind, "--user", "root", "--pass", "racine",
    ];
    if guests {
        args.push("--allow-guests");
    }
    args.push("memory");
    let child =
        Command::new(std::env::var("LYXAL_SURREAL_BIN").unwrap_or_else(|_| "surreal".into()))
            .args(&args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("lancer `surreal`");
    let server = Server(child, port);
    let started = Instant::now();
    while TcpStream::connect(&bind).await.is_err() {
        assert!(started.elapsed() < Duration::from_secs(30), "injoignable");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    server
}

/// Attend que `order` vaille `mine`.
async fn told(order: &mut watch::Receiver<usize>, mine: usize) {
    if order.wait_for(|number| *number == mine).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Relais TCP entre l'hôte et la base, coupé à la demande.
struct Relay {
    port: u16,
    target: Arc<AtomicU16>,
    cut: watch::Sender<()>,
    /// Numéro de la connexion (à partir de 1) qui ne transmet plus rien.
    mute: watch::Sender<usize>,
    /// Retard, en millisecondes, avant de relier une connexion neuve à la base.
    slow: Arc<AtomicU64>,
    accepted: Arc<AtomicUsize>,
    open: Arc<AtomicUsize>,
}

impl Relay {
    async fn to(server: &Server) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("relais");
        let port = listener.local_addr().expect("adresse").port();
        let target = Arc::new(AtomicU16::new(server.1));
        let open = Arc::new(AtomicUsize::new(0));
        let (cut, watched) = watch::channel(());
        let (mute, muted) = watch::channel(0);
        let accepted = Arc::new(AtomicUsize::new(0));
        let (aim, count, number) = (target.clone(), open.clone(), accepted.clone());
        let slow = Arc::new(AtomicU64::new(0));
        let delay = slow.clone();
        tokio::spawn(async move {
            while let Ok((mut client, _)) = listener.accept().await {
                let (mut cut, count) = (watched.clone(), count.clone());
                cut.mark_unchanged();
                let mine = number.fetch_add(1, Ordering::SeqCst) + 1;
                let mut muted = muted.clone();
                let port = aim.load(Ordering::SeqCst);
                let delay = Duration::from_millis(delay.load(Ordering::SeqCst));
                tokio::spawn(async move {
                    tokio::time::sleep(delay).await;
                    let Ok(mut base) = TcpStream::connect(("127.0.0.1", port)).await else {
                        return;
                    };
                    count.fetch_add(1, Ordering::SeqCst);
                    tokio::select! {
                        _ = copy_bidirectional(&mut client, &mut base) => {}
                        _ = cut.changed() => {}
                        // Muette sans être fermée
                        () = told(&mut muted, mine) => {
                            let _ = cut.changed().await;
                        }
                    }
                    count.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        Self {
            port,
            target,
            cut,
            mute,
            slow,
            accepted,
            open,
        }
    }

    fn config(&self) -> DatabaseConfig {
        DatabaseConfig {
            endpoint: format!("ws://127.0.0.1:{}/", self.port),
            namespace: "essai".into(),
            database: "essai".into(),
            username: Some("root".into()),
            password: Some(SecretPassword::new("racine".into()).expect("secret")),
            connect_timeout_seconds: 5,
            connections: NonZeroUsize::MIN,
            person_connections: NonZeroUsize::MIN,
            person_sessions: crate::config::default_person_sessions(),
        }
    }
}

#[derive(SurrealValue)]
struct Name {
    name: String,
}

/// Table réservée à la session système, et deux accès : jetons d'une heure ou de deux secondes.
async fn prepare(database: &Database) {
    let mut schema = String::from(
        "DEFINE TABLE secret SCHEMALESS PERMISSIONS NONE; CREATE secret:un SET v = 1;
         DEFINE TABLE person SCHEMALESS PERMISSIONS FOR select WHERE id = $auth.id;
         CREATE person:ana, person:bob;",
    );
    for (access, duration) in [("long", "1h"), ("court", "2s")] {
        schema.push_str(&format!(
            "DEFINE ACCESS {access} ON DATABASE TYPE RECORD
             SIGNIN (SELECT * FROM type::record('person', $name))
             DURATION FOR TOKEN {duration}, FOR SESSION {duration};"
        ));
    }
    database
        .fixed()
        .query(schema)
        .await
        .and_then(|r| r.check())
        .expect("schéma");
}

async fn token(database: &Database, access: &str, name: &str) -> String {
    let issuer = database.fixed().clone();
    let token = issuer
        .signin(Record {
            namespace: "essai".into(),
            database: "essai".into(),
            access: access.into(),
            params: Name { name: name.into() },
        })
        .await
        .expect("jeton");
    token.access.into_insecure_token()
}

/// Ce que voit une session : personnes lisibles et fiches de la table réservée.
async fn seen(session: &Surreal<Any>) -> Result<(Vec<String>, usize), surrealdb::Error> {
    let mut reply = session
        .query("SELECT VALUE <string> id FROM person; SELECT VALUE <string> id FROM secret;")
        .await?;
    Ok((reply.take(0)?, reply.take::<Vec<String>>(1)?.len()))
}

fn only(person: &str) -> (Vec<String>, usize) {
    (vec![format!("person:{person}")], 0)
}

/// Une session de la connexion sans compte n'a aucun droit, quoi qu'on lui demande.
async fn assert_powerless(session: &Surreal<Any>) {
    let error = seen(session).await.expect_err("aucun droit");
    assert!(error.is_not_allowed(), "{error}");
}

#[tokio::test]
async fn a_person_session_never_has_the_system_rights() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let database = connect_database(&relay.config()).await.expect("base");
    prepare(&database).await;
    assert_eq!(seen(database.fixed()).await.expect("système").1, 1);

    let ana = token(&database, "long", "ana").await;
    let bob = token(&database, "long", "bob").await;
    let (first, second) =
        tokio::join!(database.persons().open(&ana), database.persons().open(&bob));
    let (first, second) = (first.expect("ana"), second.expect("bob"));
    assert_eq!(seen(first.client()).await.expect("ana"), only("ana"));
    assert_eq!(seen(second.client()).await.expect("bob"), only("bob"));

    // Jetons refusés : rien ne sort, et la session écartée elle-même n'aurait aucun droit
    let mut forged = ana.clone();
    forged.replace_range(ana.len() - 6.., "AAAAAA");
    for refused in ["", "x.y.z", &forged] {
        let error = database.persons().open(refused).await.expect_err("refus");
        assert!(matches!(error, PersonSessionError::Refused(_)), "{error}");
        assert!(refused.is_empty() || !error.to_string().contains(refused));
        let discarded = Surreal::clone(&database.persons().first().origin);
        assert!(discarded.authenticate(refused.to_string()).await.is_err());
        assert_powerless(&discarded).await;
    }
    // Un changement de jeton refusé ne rend pas plus de droits à une session ouverte
    assert!(second.client().authenticate(forged).await.is_err());
    if let Ok(after) = seen(second.client()).await {
        assert_eq!(after, only("bob"));
    }
    assert_eq!(
        seen(first.client()).await.expect("ana intacte"),
        only("ana")
    );
}

#[tokio::test]
async fn an_expired_session_has_no_rights() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let database = connect_database(&relay.config()).await.expect("base");
    prepare(&database).await;
    let short = token(&database, "court", "ana").await;
    let session = database.persons().open(&short).await.expect("session");
    assert_eq!(seen(session.client()).await.expect("à temps"), only("ana"));
    tokio::time::sleep(Duration::from_millis(3_200)).await;
    let expired = seen(session.client()).await;
    assert!(expired.is_err(), "{expired:?}");
    database.persons().open(&short).await.expect_err("périmé");

    // Coupure : le rejeu du jeton périmé échoue, la session reste sans droits
    relay.cut.send(()).expect("coupure");
    let deadline = Instant::now() + Duration::from_secs(15);
    while database
        .persons()
        .probe(Duration::from_secs(2))
        .await
        .is_err()
    {
        assert!(Instant::now() < deadline, "reconnexion");
    }
    for _ in 0..3 {
        let after = seen(session.client()).await;
        assert!(after.is_err(), "{after:?}");
    }
}

#[tokio::test]
async fn a_cut_connection_comes_back_with_the_same_rights() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let database = connect_database(&relay.config()).await.expect("base");
    prepare(&database).await;
    let ana = token(&database, "long", "ana").await;
    let session = database.persons().open(&ana).await.expect("session");
    for _ in 0..3 {
        relay.cut.send(()).expect("coupure");
        let deadline = Instant::now() + Duration::from_secs(15);
        // Pendant la reprise : une erreur, ou les droits d'ana ; jamais autre chose
        loop {
            match tokio::time::timeout(Duration::from_secs(3), seen(session.client())).await {
                Ok(Ok(rights)) => {
                    assert_eq!(rights, only("ana"));
                    break;
                }
                _ => assert!(Instant::now() < deadline, "reprise"),
            }
        }
        let again = database.persons().open(&ana).await.expect("nouvelle");
        assert_eq!(seen(again.client()).await.expect("ana"), only("ana"));
        database
            .persons()
            .probe(Duration::from_secs(5))
            .await
            .expect("sonde");
    }

    // Base remplacée par une base ouverte aux invités : la sonde le dit, la session d'ana,
    // inconnue de cette base, est refusée
    let guests = self::server(true).await;
    relay.target.store(guests.1, Ordering::SeqCst);
    relay.cut.send(()).expect("coupure");
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let error = database.persons().probe(Duration::from_secs(2)).await;
        let error = error.expect_err("invités servis");
        if error.contains("anonymes") {
            break;
        }
        assert!(Instant::now() < deadline, "{error}");
    }
    assert!(seen(session.client()).await.is_err());
    database.persons().open(&ana).await.expect_err("inconnue");
}

#[tokio::test]
async fn the_connections_close_with_the_host() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let database = connect_database(&relay.config()).await.expect("base");
    // Session système, connexion des personnes
    assert_eq!(relay.open.load(Ordering::SeqCst), 2);
    drop(database);
    let deadline = Instant::now() + Duration::from_secs(5);
    while relay.open.load(Ordering::SeqCst) > 0 {
        assert!(Instant::now() < deadline, "connexions encore ouvertes");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn an_unreachable_database_does_not_hang_an_opening() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let mut config = relay.config();
    config.connect_timeout_seconds = 1;
    let database = connect_database(&config).await.expect("base");
    prepare(&database).await;
    let ana = token(&database, "long", "ana").await;
    drop(server);
    let started = Instant::now();
    for _ in 0..2 {
        database
            .persons()
            .open(&ana)
            .await
            .expect_err("base arrêtée");
    }
    database
        .persons()
        .probe(Duration::from_secs(1))
        .await
        .expect_err("muette");
    assert!(started.elapsed() < Duration::from_secs(6));
}

impl PersonSessions {
    fn first(&self) -> Arc<Link> {
        locked(&self.shared.links)
            .first()
            .expect("connexion")
            .clone()
    }
}

/// Base et relais, `per_link` sessions par connexion et `links` connexions au plus.
async fn pooled(server: &Server, per_link: usize, links: usize) -> (Relay, Database) {
    let relay = Relay::to(server).await;
    let mut config = relay.config();
    config.person_sessions = NonZeroUsize::new(per_link).expect("places");
    config.person_connections = NonZeroUsize::new(links).expect("connexions");
    let database = connect_database(&config).await.expect("base");
    prepare(&database).await;
    (relay, database)
}

async fn open(database: &Database, token: &str, count: usize) -> Vec<PersonSession> {
    let opening = (0..count).map(|_| database.persons().open(token));
    let opened = futures::future::join_all(opening).await;
    opened
        .into_iter()
        .map(|one| one.expect("session"))
        .collect()
}

fn counts(database: &Database) -> (usize, usize) {
    let now = database.persons().snapshot();
    (now.connections, now.sessions)
}

/// Des connexions s'ouvrent au besoin, chacune prend au plus ses places, puis l'ouverture est
/// refusée tout de suite ; toute fin rend la place.
#[tokio::test]
async fn sessions_spread_over_bounded_connections() {
    let server = server(false).await;
    let (relay, database) = pooled(&server, 3, 2).await;
    let ana = token(&database, "long", "ana").await;
    assert_eq!(counts(&database), (1, 0));
    let mut sessions = open(&database, &ana, 6).await;
    assert_eq!(counts(&database), (2, 6));
    assert_eq!(relay.open.load(Ordering::SeqCst), 3);
    for link in locked(&database.persons().shared.links).iter() {
        assert_eq!(link.used(), 3);
    }

    let started = Instant::now();
    let refused = database.persons().open(&ana).await.expect_err("plein");
    assert!(matches!(refused, PersonSessionError::Full), "{refused}");
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(database.persons().snapshot().refused, 1);

    // Un store garde la place de la session dont il vient
    let last = sessions.pop().expect("session");
    let store = SurrealPool::from(last.clone());
    drop(last);
    assert_eq!(counts(&database).1, 6);
    assert_eq!(seen(store.fixed()).await.expect("ana"), only("ana"));
    drop(store);
    assert_eq!(counts(&database).1, 5);

    // Abandon avant la fin, `panic`, jeton refusé
    let abandoned = tokio::time::timeout(Duration::ZERO, database.persons().open(&ana)).await;
    drop(abandoned);
    let (persons, held) = (database.persons().clone(), ana.clone());
    let failed = tokio::spawn(async move {
        let _session = persons.open(&held).await.expect("session");
        panic!("essai");
    });
    assert!(failed.await.is_err());
    database.persons().open("x.y.z").await.expect_err("jeton");
    assert_eq!(counts(&database).1, 5);

    // La connexion vide de trop se ferme, la première reste
    drop(sessions);
    for _ in 0..2 {
        database.persons().upkeep(Duration::from_secs(5)).await;
    }
    assert_eq!(counts(&database), (1, 0));
}

/// Une connexion de plus, lente à s'ouvrir, a tout le délai de l'ouverture : 2,5 s sur 4.
#[tokio::test]
async fn a_slow_new_connection_is_kept() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let mut config = relay.config();
    config.connect_timeout_seconds = 4;
    config.person_sessions = NonZeroUsize::MIN;
    config.person_connections = NonZeroUsize::new(2).expect("connexions");
    let database = connect_database(&config).await.expect("base");
    prepare(&database).await;
    let ana = token(&database, "long", "ana").await;
    let _first = open(&database, &ana, 1).await;
    relay.slow.store(2_500, Ordering::SeqCst);
    let started = Instant::now();
    let second = database.persons().open(&ana).await.expect("session");
    assert!(started.elapsed() > Duration::from_secs(2));
    assert_eq!(counts(&database), (2, 2));
    assert_eq!(seen(second.client()).await.expect("ana"), only("ana"));
}

/// Mille ouvertures et fermetures sur une connexion pleine à sa limite : aucune place perdue, et
/// la base n'en refuse aucune.
#[tokio::test]
async fn a_thousand_openings_leak_nothing() {
    let server = server(false).await;
    let (_relay, database) = pooled(&server, 200, 1).await;
    let ana = token(&database, "long", "ana").await;
    let kept = open(&database, &ana, 150).await;
    for _ in 0..20 {
        let sessions = open(&database, &ana, 50).await;
        assert_eq!(counts(&database), (1, 200));
        drop(sessions);
    }
    assert_eq!(counts(&database), (1, 150));
    let last = open(&database, &ana, 50).await;
    for session in kept.iter().chain(&last) {
        assert_eq!(seen(session.client()).await.expect("ana"), only("ana"));
    }
    drop((kept, last));
    assert_eq!(counts(&database), (1, 0));
    assert_eq!(database.persons().snapshot().opened, 1_200);
}

/// Une connexion muette sur trois : les deux autres servent, elle est remplacée, et seules ses
/// sessions sont à rouvrir.
#[tokio::test]
async fn a_mute_connection_is_replaced_alone() {
    let server = server(false).await;
    let (relay, database) = pooled(&server, 2, 3).await;
    let persons = database.persons();
    let ana = token(&database, "long", "ana").await;
    let mut sessions = open(&database, &ana, 6).await;
    assert_eq!(counts(&database), (3, 6));

    // Le relais ne transmet plus rien de la connexion ouverte la dernière
    let muted = locked(&persons.shared.links)[2].clone();
    relay
        .mute
        .send(relay.accepted.load(Ordering::SeqCst))
        .expect("muette");
    for _ in 0..MUTE_PROBES {
        assert!(!muted.lost.load(Ordering::Relaxed));
        persons.upkeep(Duration::from_millis(500)).await;
        // Une connexion muette parmi trois ne retire pas le nœud
        assert_eq!(persons.probe(Duration::from_millis(500)).await, Ok(()));
    }
    let (lost, others): (Vec<_>, Vec<_>) =
        sessions.drain(..).partition(|session| session.is_lost());
    assert_eq!((lost.len(), others.len()), (2, 4));
    for session in &others {
        assert_eq!(seen(session.client()).await.expect("ana"), only("ana"));
    }
    assert_eq!(persons.snapshot().connections_replaced, 1);
    assert_eq!(counts(&database), (3, 4));
    let again = open(&database, &ana, 2).await;
    assert!(again.iter().all(|session| !session.is_lost()));
    assert_eq!(counts(&database), (3, 6));
    // Les places perdues ne reviennent pas sur la remplaçante
    drop(lost);
    assert_eq!(counts(&database), (3, 6));
}

/// Base entière muette : rien n'est remplacé, et tout reprend avec elle.
#[tokio::test]
async fn a_whole_outage_replaces_nothing() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let mut config = relay.config();
    config.connect_timeout_seconds = 1;
    let database = connect_database(&config).await.expect("base");
    prepare(&database).await;
    let persons = database.persons();
    let ana = token(&database, "long", "ana").await;
    let session = persons.open(&ana).await.expect("session");
    relay.target.store(9, Ordering::SeqCst);
    relay.cut.send(()).expect("coupure");
    for _ in 0..MUTE_PROBES + 1 {
        persons.upkeep(Duration::from_millis(300)).await;
    }
    assert!(!session.is_lost());
    assert_eq!(persons.snapshot().connections_replaced, 0);
    let refused = persons.open(&ana).await.expect_err("panne");
    assert!(!matches!(
        refused,
        PersonSessionError::Full | PersonSessionError::Refused(_)
    ));
    relay.target.store(server.1, Ordering::SeqCst);
    let deadline = Instant::now() + Duration::from_secs(15);
    while seen(session.client()).await.ok() != Some(only("ana")) {
        assert!(Instant::now() < deadline, "reprise");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::test]
async fn a_crowded_node_is_degraded() {
    let server = server(false).await;
    let (_relay, database) = pooled(&server, 5, 2).await;
    let persons = database.persons();
    let ana = token(&database, "long", "ana").await;
    let mut sessions = open(&database, &ana, 7).await;
    assert_eq!(persons.crowded(), None);
    sessions.extend(open(&database, &ana, 1).await);
    assert!(persons.crowded().is_some());
    sessions.pop();
    assert_eq!(persons.crowded(), None);
    // Un refus se voit encore après le départ des autres
    sessions.extend(open(&database, &ana, 3).await);
    persons.open(&ana).await.expect_err("plein");
    drop(sessions);
    assert!(persons.crowded().is_some());
}

/// `/ready` suit aussi la connexion des personnes, même quand la session système répond.
#[tokio::test]
async fn ready_needs_the_connection_of_the_persons() {
    use crate::health::{HealthRegistry, HealthState};
    use crate::http::{health_routes, HostHealth};
    use axum::http::StatusCode;
    use lyxal_runtime::{HostId, LyxalRuntime, RuntimeConfig, RuntimeError};
    use tower::ServiceExt;

    struct Failed;
    impl From<RuntimeError> for Failed {
        fn from(_: RuntimeError) -> Self {
            Self
        }
    }
    impl axum::response::IntoResponse for Failed {
        fn into_response(self) -> axum::response::Response {
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }

    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let remote = connect_database(&relay.config()).await.expect("base");
    let client = surrealdb::engine::any::connect("mem://")
        .await
        .expect("mem");
    let database = Database::of(client.into(), remote.persons().clone());
    let health = HealthRegistry::default();
    health.set("host", HealthState::Healthy, None).await;
    let host = HostId::new("lyxal_essai").expect("hôte");
    let runtime = Arc::new(LyxalRuntime::new(RuntimeConfig::new(host)));
    let state = HostHealth::new(
        health,
        runtime,
        "lyxal_essai",
        database,
        Duration::from_secs(1),
    );
    let router = health_routes::<(), Failed>(state);
    let ready = || async {
        let request = axum::http::Request::get("/ready")
            .body(axum::body::Body::empty())
            .expect("requête");
        router.clone().oneshot(request).await.expect("réponse")
    };
    assert_eq!(ready().await.status(), StatusCode::NO_CONTENT);
    drop(server);
    assert_eq!(ready().await.status(), StatusCode::SERVICE_UNAVAILABLE);
}

/// Base embarquée : pas de connexion à part, donc aucune session rendue sans jeton accepté.
#[tokio::test]
async fn an_embedded_database_gives_a_session_only_with_a_valid_token() {
    let client = surrealdb::engine::any::connect("mem://")
        .await
        .expect("mem");
    client.use_ns("essai").use_db("essai").await.expect("base");
    let database = Database::from(client);
    prepare(&database).await;
    let ana = token(&database, "long", "ana").await;
    let session = database.persons().open(&ana).await.expect("ana");
    assert_eq!(seen(session.client()).await.expect("ana"), only("ana"));
    database.persons().open("x.y.z").await.expect_err("refus");
    database
        .persons()
        .probe(Duration::from_secs(1))
        .await
        .expect("sonde");

    let short = token(&database, "court", "bob").await;
    let session = database.persons().open(&short).await.expect("bob");
    assert_eq!(seen(session.client()).await.expect("à temps"), only("bob"));
    tokio::time::sleep(Duration::from_millis(3_200)).await;
    let expired = seen(session.client()).await;
    assert!(expired.is_err(), "{expired:?}");
    database.persons().open(&short).await.expect_err("périmé");
    // La session système n'a pas bougé
    assert_eq!(seen(database.fixed()).await.expect("système").1, 1);
}

/// Une ouverture que son client n'avance plus, arrêtée pendant qu'une connexion s'ouvre, ne retient
/// personne.
#[tokio::test]
async fn a_stalled_opening_holds_nobody() {
    let server = server(false).await;
    let (relay, database) = pooled(&server, 1, 4).await;
    let ana = token(&database, "long", "ana").await;
    let _first = open(&database, &ana, 1).await;
    let before = relay.accepted.load(Ordering::SeqCst);
    let mut stalled = Box::pin(database.persons().open(&ana));
    while relay.accepted.load(Ordering::SeqCst) == before {
        assert!(futures::poll!(stalled.as_mut()).is_pending());
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let started = Instant::now();
    let _second = open(&database, &ana, 1).await;
    assert!(started.elapsed() < Duration::from_secs(2));
    drop(stalled);
    let deadline = Instant::now() + Duration::from_secs(2);
    while counts(&database).1 != 2 {
        assert!(Instant::now() < deadline, "{:?}", counts(&database));
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// Mesure, à lancer à la main : une seule connexion clonée sans compte (`LYXAL_ONE=1`), ou les
/// connexions de [`PersonSessions`], avec 1, 250 et 1 000 sessions ouvertes.
///
/// `cargo test -p lyxal_host --lib person_sessions_measures -- --ignored --nocapture`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure, lancée à la main"]
async fn person_sessions_measures() {
    let resident = |process: String| {
        let status = std::fs::read_to_string(format!("/proc/{process}/status")).expect("status");
        let line = status.lines().find_map(|line| line.strip_prefix("VmRSS:"));
        let size = line.and_then(|line| line.split_whitespace().next());
        size.and_then(|size| size.parse::<f64>().ok()).expect("Kio")
    };
    let shown = |mut times: Vec<f64>| {
        times.sort_by(f64::total_cmp);
        let at = |share: usize| times[(times.len() - 1) * share / 100];
        format!("p50 {:.1} ms, p95 {:.1} ms", at(50), at(95))
    };
    let one = std::env::var("LYXAL_ONE").is_ok();
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let mut config = relay.config();
    config.person_connections = NonZeroUsize::new(32).expect("connexions");
    let database = connect_database(&config).await.expect("base");
    prepare(&database).await;
    let ana = token(&database, "long", "ana").await;
    let single = database.persons().first();
    let base = server.0.id().to_string();
    let start = (resident("self".into()), resident(base.clone()));
    let mut held: Vec<SurrealPool> = Vec::new();
    for count in [1, 250, 1_000] {
        if one && count > 250 {
            break;
        }
        let mut times = Vec::new();
        while held.len() < count {
            let opening = (held.len()..count).take(25).map(|_| async {
                let started = Instant::now();
                let session = if one {
                    let client = Surreal::clone(&single.origin);
                    client.authenticate(ana.clone()).await.expect("session");
                    client.into()
                } else {
                    let opened = database.persons().open(&ana).await;
                    opened.expect("session").into()
                };
                (session, started.elapsed().as_secs_f64() * 1_000.0)
            });
            for (session, time) in futures::future::join_all(opening).await {
                held.push(session);
                times.push(time);
            }
        }
        println!(
            "{count} sessions, ouverture 25 à la fois : {}",
            shown(times)
        );
        let mut times = Vec::new();
        for _ in 0..200 {
            let asked = held
                .iter()
                .step_by(held.len().div_ceil(50))
                .map(|session| async {
                    let started = Instant::now();
                    seen(session.fixed()).await.expect("ana");
                    started.elapsed().as_secs_f64() * 1_000.0
                });
            times.extend(futures::future::join_all(asked).await);
        }
        println!("  requête, 50 à la fois au plus : {}", shown(times));
        let now = (resident("self".into()), resident(base.clone()));
        println!(
            "  mémoire par session : nœud {:.1} Kio, base {:.1} Kio",
            (now.0 - start.0) / count as f64,
            (now.1 - start.1) / count as f64
        );
    }
    println!("{:?}", database.persons().snapshot());
}
