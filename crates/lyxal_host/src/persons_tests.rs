//! Sessions des personnes sur un vrai serveur SurrealDB (`LYXAL_SURREAL_BIN` ou `surreal` du
//! PATH) et sur `mem://` : un jeton refusé ou expiré, une coupure, une base rouverte aux invités
//! ne donnent jamais les droits de la session système.

use super::*;
use crate::config::SecretPassword;
use crate::database::{connect_database, Database};
use std::num::NonZeroUsize;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering};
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

/// Relais TCP entre l'hôte et la base, coupé à la demande.
struct Relay {
    port: u16,
    target: Arc<AtomicU16>,
    cut: watch::Sender<()>,
    open: Arc<AtomicUsize>,
}

impl Relay {
    async fn to(server: &Server) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("relais");
        let port = listener.local_addr().expect("adresse").port();
        let target = Arc::new(AtomicU16::new(server.1));
        let open = Arc::new(AtomicUsize::new(0));
        let (cut, watched) = watch::channel(());
        let (aim, count) = (target.clone(), open.clone());
        tokio::spawn(async move {
            while let Ok((mut client, _)) = listener.accept().await {
                let (mut cut, count) = (watched.clone(), count.clone());
                cut.mark_unchanged();
                let port = aim.load(Ordering::SeqCst);
                tokio::spawn(async move {
                    let Ok(mut base) = TcpStream::connect(("127.0.0.1", port)).await else {
                        return;
                    };
                    count.fetch_add(1, Ordering::SeqCst);
                    tokio::select! {
                        _ = copy_bidirectional(&mut client, &mut base) => {}
                        _ = cut.changed() => {}
                    }
                    count.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        Self {
            port,
            target,
            cut,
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
    assert_eq!(seen(&first).await.expect("ana"), only("ana"));
    assert_eq!(seen(&second).await.expect("bob"), only("bob"));

    // Jetons refusés : rien ne sort, et la session écartée elle-même n'aurait aucun droit
    let mut forged = ana.clone();
    forged.replace_range(ana.len() - 6.., "AAAAAA");
    for refused in ["", "x.y.z", &forged] {
        let error = database.persons().open(refused).await.expect_err("refus");
        assert!(matches!(error, PersonSessionError::Refused(_)), "{error}");
        assert!(refused.is_empty() || !error.to_string().contains(refused));
        let discarded = Surreal::clone(&database.persons().origin);
        assert!(discarded.authenticate(refused.to_string()).await.is_err());
        assert_powerless(&discarded).await;
    }
    // Un changement de jeton refusé ne rend pas plus de droits à une session ouverte
    assert!(second.authenticate(forged).await.is_err());
    if let Ok(after) = seen(&second).await {
        assert_eq!(after, only("bob"));
    }
    assert_eq!(seen(&first).await.expect("ana intacte"), only("ana"));
}

#[tokio::test]
async fn an_expired_session_has_no_rights() {
    let server = server(false).await;
    let relay = Relay::to(&server).await;
    let database = connect_database(&relay.config()).await.expect("base");
    prepare(&database).await;
    let short = token(&database, "court", "ana").await;
    let session = database.persons().open(&short).await.expect("session");
    assert_eq!(seen(&session).await.expect("à temps"), only("ana"));
    tokio::time::sleep(Duration::from_millis(3_200)).await;
    let expired = seen(&session).await;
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
        let after = seen(&session).await;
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
            match tokio::time::timeout(Duration::from_secs(3), seen(&session)).await {
                Ok(Ok(rights)) => {
                    assert_eq!(rights, only("ana"));
                    break;
                }
                _ => assert!(Instant::now() < deadline, "reprise"),
            }
        }
        let again = database.persons().open(&ana).await.expect("nouvelle");
        assert_eq!(seen(&again).await.expect("ana"), only("ana"));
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
    assert!(seen(&session).await.is_err());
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
    assert_eq!(seen(&session).await.expect("ana"), only("ana"));
    database.persons().open("x.y.z").await.expect_err("refus");
    database
        .persons()
        .probe(Duration::from_secs(1))
        .await
        .expect("sonde");

    let short = token(&database, "court", "bob").await;
    let session = database.persons().open(&short).await.expect("bob");
    assert_eq!(seen(&session).await.expect("à temps"), only("bob"));
    tokio::time::sleep(Duration::from_millis(3_200)).await;
    let expired = seen(&session).await;
    assert!(expired.is_err(), "{expired:?}");
    database.persons().open(&short).await.expect_err("périmé");
    // La session système n'a pas bougé
    assert_eq!(seen(database.fixed()).await.expect("système").1, 1);
}
