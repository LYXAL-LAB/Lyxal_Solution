//! Client sortant contre un faux serveur HTTP de la boucle locale : régimes de destination,
//! authentification, reprises (lecture, écriture, écriture idempotente), `Retry-After`,
//! `outcome_unknown`, délais, réponses trop grandes, annulation, mesures par essai, OAuth 2.0
//! (`client_credentials`, assertion JWT RS256, code avec PKCE, renouvellement refusé,
//! révocation ; points de jeton et de révocation saisis par une personne : réseaux internes
//! refusés, adresse épinglée, aucune redirection), jeton de session (connexion en JSON ou en
//! formulaire, refus, réponse trop grande, déconnexion), signature HTTP `rsa-sha256` de chaque
//! essai vérifiée par la clé publique, réponses gzip décodées et bornées, encodage inconnu refusé,
//! en-tête d'attente propre à un service, refus d'un point de jeton rendu en 200.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use lyxal_crypto::{RsaSigningKey, SecretBytes, SecretString};
use lyxal_outbound::auth::oauth2::{
    client_credentials, exchange_code, jwt_bearer, jwt_bearer_assertion, refresh_token, revoke,
    token_param_name, token_param_url, ClientAuth, JwtClaims, OAuthClient, Pkce, TokenError,
    JWT_BEARER_GRANT,
};
use lyxal_outbound::auth::session::{login, logout, SessionBody, SessionLogin};
use lyxal_outbound::header::{HeaderName, HeaderValue};
use lyxal_outbound::{
    AttemptObserver, Auth, Body, BodyRead, CancellationToken, Destination, Effect, ErrorClass,
    Failure, FixedUrl, HostRule, HttpSettings, HttpSignature, HttpVersion, Method, OutboundClient,
    OutboundError, OutboundRequest, OutboundResponse, RateLimiter, RetryPolicy, StaticResolver,
    WaitHeader, WaitUnit,
};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpSocket, TcpStream};

const USER_AGENT: &str = "lyxal-essai";

/// Réponse préparée du faux serveur.
#[derive(Clone)]
struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
    delay: Duration,
}

impl Reply {
    fn status(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
            delay: Duration::ZERO,
        }
    }

    fn json(status: u16, body: &str) -> Self {
        Self {
            body: body.as_bytes().to_vec(),
            headers: vec![("content-type", "application/json".into())],
            ..Self::status(status)
        }
    }

    fn header(mut self, name: &'static str, value: &str) -> Self {
        self.headers.push((name, value.to_string()));
        self
    }

    fn delayed(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

/// Requête reçue.
#[derive(Debug, Clone)]
struct Seen {
    method: String,
    target: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Seen {
    fn form(&self) -> HashMap<String, String> {
        form_urlencoded::parse(&self.body).into_owned().collect()
    }
}

/// Faux serveur : réponses servies dans l'ordre, puis `200` vide.
#[derive(Clone)]
struct Fake {
    base: String,
    replies: Arc<Mutex<VecDeque<Reply>>>,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Fake {
    async fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
        let base = format!("http://{}", listener.local_addr().expect("adresse"));
        let fake = Self {
            base,
            replies: Arc::new(Mutex::new(replies.into())),
            seen: Arc::new(Mutex::new(Vec::new())),
        };
        let server = fake.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let server = server.clone();
                tokio::spawn(async move { server.serve(stream).await });
            }
        });
        fake
    }

    async fn serve(&self, mut stream: TcpStream) {
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 4096];
        let head_end = loop {
            if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                break at + 4;
            }
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            }
        };
        let head = String::from_utf8_lossy(&buffer[..head_end]).to_string();
        let mut lines = head.split("\r\n");
        let mut first = lines.next().unwrap_or_default().split(' ');
        let method = first.next().unwrap_or_default().to_string();
        let target = first.next().unwrap_or_default().to_string();
        let headers: HashMap<String, String> = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
            .collect();
        let length: usize = headers
            .get("content-length")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        while buffer.len() < head_end + length {
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            }
        }
        self.seen.lock().expect("verrou").push(Seen {
            method,
            target,
            headers,
            body: buffer[head_end..head_end + length].to_vec(),
        });
        let reply = self
            .replies
            .lock()
            .expect("verrou")
            .pop_front()
            .unwrap_or_else(|| Reply::status(200));
        tokio::time::sleep(reply.delay).await;
        let mut out = format!(
            "HTTP/1.1 {} X\r\ncontent-length: {}\r\nconnection: close\r\n",
            reply.status,
            reply.body.len()
        );
        for (name, value) in &reply.headers {
            out.push_str(&format!("{name}: {value}\r\n"));
        }
        out.push_str("\r\n");
        let _ = stream.write_all(out.as_bytes()).await;
        let _ = stream.write_all(&reply.body).await;
        let _ = stream.shutdown().await;
    }

    fn url(&self, path: &str) -> FixedUrl {
        FixedUrl::local(&format!("{}{path}", self.base)).expect("adresse locale")
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().expect("verrou").clone()
    }
}

fn fast(attempts: u32) -> HttpSettings {
    HttpSettings {
        connect_timeout: Duration::from_secs(2),
        request_timeout: Duration::from_secs(2),
        max_response_bytes: 1024,
        retry: RetryPolicy {
            attempts,
            base_delay: Duration::from_millis(5),
            max_delay: Duration::from_millis(20),
            max_retry_after: Duration::from_millis(50),
        },
        ..HttpSettings::default()
    }
}

fn client(settings: HttpSettings) -> OutboundClient {
    OutboundClient::new(USER_AGENT, settings).expect("client")
}

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

/// Mesures par essai.
#[derive(Default)]
struct Counter {
    ok: AtomicU32,
    refused: AtomicU32,
    failed: AtomicU32,
}

impl AttemptObserver for Counter {
    fn attempt(
        &self,
        _operation: &'static str,
        outcome: Result<&OutboundResponse, &OutboundError>,
        _elapsed: Duration,
    ) {
        let counter = match outcome {
            Ok(response) if response.is_success() => &self.ok,
            Ok(_) => &self.refused,
            Err(_) => &self.failed,
        };
        counter.fetch_add(1, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn fixed_calls_carry_the_user_agent_the_auth_and_the_body() {
    let fake = Fake::start(vec![Reply::json(201, r#"{"id":"m-1"}"#)]).await;
    let http = client(fast(1));
    let key = secret("cle-secrete");
    let url = fake
        .url("/v3/")
        .with_segments(&["exemple.fr", "messages"])
        .expect("chemin");
    let response = http
        .send(
            OutboundRequest::new("envoi", Method::POST, Destination::Fixed(&url))
                .auth(Auth::ApiKeyHeader {
                    name: HeaderName::from_static("api-key"),
                    key: &key,
                })
                .body(Body::form(&[("to", "a b"), ("text", "é&")])),
        )
        .await
        .expect("réponse");
    assert_eq!(response.status, 201);
    assert!(response.is_success() && response.class.is_none());
    assert_eq!(response.body_bytes(), br#"{"id":"m-1"}"#);
    let seen = &fake.seen()[0];
    assert_eq!(seen.method, "POST");
    assert_eq!(seen.target, "/v3/exemple.fr/messages");
    assert_eq!(seen.headers["user-agent"], USER_AGENT);
    assert_eq!(seen.headers["api-key"], "cle-secrete");
    assert_eq!(
        seen.headers["content-type"],
        "application/x-www-form-urlencoded"
    );
    assert_eq!(seen.form()["to"], "a b");
    assert_eq!(seen.form()["text"], "é&");
    // Clé en paramètre, Basic, Bearer
    for auth in [
        Auth::ApiKeyQuery {
            name: "key",
            key: &key,
        },
        Auth::Basic {
            username: "api",
            password: &key,
        },
        Auth::Bearer(&key),
    ] {
        http.send(
            OutboundRequest::new("lecture", Method::GET, Destination::Fixed(&url)).auth(auth),
        )
        .await
        .expect("réponse");
    }
    let seen = fake.seen();
    assert_eq!(seen[1].target, "/v3/exemple.fr/messages?key=cle-secrete");
    assert_eq!(
        seen[2].headers["authorization"],
        format!("Basic {}", STANDARD.encode("api:cle-secrete"))
    );
    assert_eq!(seen[3].headers["authorization"], "Bearer cle-secrete");
}

#[tokio::test]
async fn secret_body_fields_travel_in_the_body_only() {
    let fake = Fake::start(vec![
        Reply::status(503),
        Reply::json(200, "{}"),
        Reply::json(200, "{}"),
        Reply::json(200, "{}"),
        Reply::json(200, "{}"),
    ])
    .await;
    let http = client(fast(3));
    let url = fake.url("/webservice?fonction=lire");
    let client_key = secret("clé & \"secrète\"");
    let access_key = secret("accès/secret");
    let auth = || {
        Auth::BodyFields(vec![
            ("ClientToken", &client_key),
            ("AccessToken", &access_key),
        ])
    };
    let read = |body: Body| {
        OutboundRequest::new("lecture", Method::POST, Destination::Fixed(&url))
            .effect(Effect::Read)
            .auth(auth())
            .body(body)
    };
    // Formulaire (repris après un 503), formulaire vide, objet JSON, objet JSON vide
    let bodies = [
        Body::form(&[("cours", "a b")]),
        Body::form(&[]),
        Body::json(&serde_json::json!({ "Client": "essai", "Page": { "Count": 2 } }))
            .expect("corps"),
        Body::json_bytes(b" { }".to_vec()),
    ];
    for body in bodies {
        http.send(read(body)).await.expect("réponse");
    }
    let seen = fake.seen();
    assert_eq!(seen.len(), 5);
    for request in &seen {
        assert_eq!(request.target, "/webservice?fonction=lire");
    }
    for request in &seen[..3] {
        assert_eq!(request.form()["ClientToken"], "clé & \"secrète\"");
        assert_eq!(request.form()["AccessToken"], "accès/secret");
    }
    assert_eq!(seen[1].form()["cours"], "a b");
    assert_eq!(seen[1].form().len(), 3);
    assert_eq!(seen[2].form().len(), 2);
    let json = |index: usize| -> serde_json::Value {
        serde_json::from_slice(&seen[index].body).expect("JSON")
    };
    assert_eq!(
        json(3),
        serde_json::json!({
            "ClientToken": "clé & \"secrète\"", "AccessToken": "accès/secret",
            "Client": "essai", "Page": { "Count": 2 }
        })
    );
    assert_eq!(
        json(4),
        serde_json::json!({ "ClientToken": "clé & \"secrète\"", "AccessToken": "accès/secret" })
    );
    // Autre corps, aucun corps, ou nom déjà pris : refusé avant l'envoi, sans secret dans l'erreur
    let taken = fake.url("/webservice?AccessToken=autre");
    let refused = [
        read(Body::json_bytes(b"[1]".to_vec())),
        read(Body::bytes(
            "text/plain".parse().expect("type"),
            b"{}".to_vec(),
        )),
        read(Body::json(&serde_json::json!({ "ClientToken": "autre" })).expect("corps")),
        read(Body::form(&[("AccessToken", "autre")])),
        OutboundRequest::new("lecture", Method::GET, Destination::Fixed(&url)).auth(auth()),
        OutboundRequest::new("lecture", Method::POST, Destination::Fixed(&taken))
            .effect(Effect::Read)
            .auth(auth())
            .body(Body::form(&[])),
    ];
    for request in refused {
        let error = http.send(request).await.expect_err("refusée");
        let shown = format!("{error:?} {error}");
        assert!(!shown.contains("secrète") && !shown.contains("accès/"));
    }
    assert_eq!(fake.seen().len(), 5);
}

#[tokio::test]
async fn reads_are_retried_on_rate_limits_server_errors_and_custom_classes() {
    let fake = Fake::start(vec![
        Reply::status(429).header("retry-after", "0"),
        Reply::status(503),
        Reply::json(409, r#"{"type":"transient_state"}"#),
        Reply::json(200, "{}"),
    ])
    .await;
    let counter = Arc::new(Counter::default());
    let http = client(fast(4)).with_observer(counter.clone());
    let limiter = RateLimiter::new(100);
    let url = fake.url("/zones");
    let response = http
        .send(
            OutboundRequest::new("zones", Method::GET, Destination::Fixed(&url))
                .limiter(&limiter)
                .classifier(|status, body| {
                    if status == 409 && body.windows(9).any(|w| w == b"transient") {
                        ErrorClass::Transient
                    } else {
                        ErrorClass::of_status(status)
                    }
                }),
        )
        .await
        .expect("réponse");
    assert_eq!((response.status, response.attempts), (200, 4));
    assert_eq!(counter.refused.load(Ordering::SeqCst), 3);
    assert_eq!(counter.ok.load(Ordering::SeqCst), 1);
    // Essais épuisés : la dernière réponse est rendue, classée
    let fake = Fake::start(vec![Reply::status(503), Reply::status(502)]).await;
    let url = fake.url("/zones");
    let response = client(fast(2))
        .send(OutboundRequest::new(
            "zones",
            Method::GET,
            Destination::Fixed(&url),
        ))
        .await
        .expect("réponse");
    assert_eq!(response.status, 502);
    assert_eq!(response.class, Some(ErrorClass::Transient));
    assert!(!response.outcome_unknown);
    // Refus définitif : jamais repris
    let fake = Fake::start(vec![Reply::status(404)]).await;
    let url = fake.url("/zones");
    let response = client(fast(3))
        .send(OutboundRequest::new(
            "zones",
            Method::GET,
            Destination::Fixed(&url),
        ))
        .await
        .expect("réponse");
    assert_eq!(
        (response.attempts, response.class),
        (1, Some(ErrorClass::Permanent))
    );
}

#[tokio::test]
async fn writes_are_retried_on_429_only_and_unknown_outcomes_never_replayed() {
    let fake = Fake::start(vec![Reply::status(429), Reply::status(200)]).await;
    let url = fake.url("/records");
    let response = client(fast(3))
        .send(OutboundRequest::new(
            "records",
            Method::PATCH,
            Destination::Fixed(&url),
        ))
        .await
        .expect("réponse");
    assert_eq!((response.status, response.attempts), (200, 2));
    // 5xx sur une écriture : issue inconnue, une seule requête
    let fake = Fake::start(vec![Reply::status(500), Reply::status(200)]).await;
    let url = fake.url("/records");
    let response = client(fast(3))
        .send(OutboundRequest::new(
            "records",
            Method::PATCH,
            Destination::Fixed(&url),
        ))
        .await
        .expect("réponse");
    assert_eq!(response.status, 500);
    assert!(response.outcome_unknown);
    assert_eq!(fake.seen().len(), 1);
    // Délai dépassé après l'envoi : issue inconnue, jamais rejouée
    let fake = Fake::start(vec![Reply::status(200).delayed(Duration::from_millis(600))]).await;
    let url = fake.url("/records");
    let settings = HttpSettings {
        request_timeout: Duration::from_millis(200),
        ..fast(3)
    };
    let error = client(settings)
        .send(OutboundRequest::new(
            "records",
            Method::PATCH,
            Destination::Fixed(&url),
        ))
        .await
        .expect_err("délai");
    assert_eq!(error.failure, Failure::Timeout);
    assert!(error.outcome_unknown);
    assert_eq!(fake.seen().len(), 1);
    // Écriture idempotente : reprise sur 5xx, même clé à chaque essai
    let fake = Fake::start(vec![Reply::status(503), Reply::status(200)]).await;
    let url = fake.url("/charges");
    let response = client(fast(3))
        .send(
            OutboundRequest::new("charges", Method::POST, Destination::Fixed(&url)).effect(
                Effect::IdempotentWrite {
                    key_header: HeaderName::from_static("idempotency-key"),
                    key: HeaderValue::from_static("cle-1"),
                },
            ),
        )
        .await
        .expect("réponse");
    assert_eq!(response.attempts, 2);
    assert!(fake
        .seen()
        .iter()
        .all(|seen| seen.headers["idempotency-key"] == "cle-1"));
}

#[tokio::test]
async fn unreachable_services_fail_cleanly() {
    // Port fermé : connexion impossible, rien n'est parti. Il reste réservé, sans écoute, jusqu'à
    // la fin : libéré, le serveur d'un essai voisin pourrait le prendre
    let closed = TcpSocket::new_v4().expect("socket");
    closed
        .bind("127.0.0.1:0".parse().expect("adresse"))
        .expect("port");
    let address = closed.local_addr().expect("adresse");
    let url = FixedUrl::local(&format!("http://{address}/x")).expect("adresse");
    let counter = Arc::new(Counter::default());
    let http = client(fast(3)).with_observer(counter.clone());
    let error = http
        .send(OutboundRequest::new(
            "lecture",
            Method::GET,
            Destination::Fixed(&url),
        ))
        .await
        .expect_err("fermé");
    assert_eq!(error.failure, Failure::Connect);
    assert!(error.is_unsent());
    assert_eq!(counter.failed.load(Ordering::SeqCst), 3, "lecture reprise");
    let error = http
        .send(OutboundRequest::new(
            "écriture",
            Method::PATCH,
            Destination::Fixed(&url),
        ))
        .await
        .expect_err("fermé");
    assert_eq!(
        (error.failure, error.outcome_unknown),
        (Failure::Connect, false)
    );
    assert_eq!(
        counter.failed.load(Ordering::SeqCst),
        4,
        "écriture non reprise"
    );
}

#[tokio::test]
async fn responses_are_bounded() {
    let big = "x".repeat(2048);
    let fake = Fake::start(vec![Reply::json(200, &big), Reply::json(200, &big)]).await;
    let url = fake.url("/gros");
    let http = client(fast(1));
    let error = http
        .send(OutboundRequest::new(
            "gros",
            Method::GET,
            Destination::Fixed(&url),
        ))
        .await
        .expect_err("trop grand");
    assert_eq!(
        (error.failure, error.status),
        (Failure::TooLarge, Some(200))
    );
    let response = http
        .send(
            OutboundRequest::new("gros", Method::GET, Destination::Fixed(&url))
                .read(BodyRead::Lenient),
        )
        .await
        .expect("réponse");
    assert_eq!((response.status, response.body.is_none()), (200, true));
}

#[tokio::test]
async fn cancellation_stops_waits_and_reads() {
    let fake = Fake::start(vec![Reply::status(200).delayed(Duration::from_secs(1))]).await;
    let url = fake.url("/lent");
    let http = client(fast(1));
    let token = CancellationToken::new();
    token.cancel();
    let error = http
        .send(
            OutboundRequest::new("lent", Method::GET, Destination::Fixed(&url))
                .cancellation(&token),
        )
        .await
        .expect_err("annulé");
    assert_eq!(error.failure, Failure::Cancelled);
    assert!(fake.seen().is_empty(), "rien n'est parti");
    let token = CancellationToken::new();
    let stopper = token.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        stopper.cancel();
    });
    let started = Instant::now();
    let error = http
        .send(
            OutboundRequest::new("lent", Method::GET, Destination::Fixed(&url))
                .cancellation(&token),
        )
        .await
        .expect_err("annulé");
    assert_eq!(error.class(), ErrorClass::Cancelled);
    assert!(started.elapsed() < Duration::from_millis(800));
}

#[tokio::test]
async fn chosen_and_declared_destinations_are_vetted_and_pinned() {
    let fake = Fake::start(vec![Reply::status(204)]).await;
    let port = fake.base.rsplit(':').next().expect("port");
    let resolver = StaticResolver::new()
        .with(
            "hooks.exemple.fr",
            format!("127.0.0.1:{port}").parse().expect("a"),
        )
        .with("prive.exemple.fr", "10.0.0.7:443".parse().expect("a"))
        .with("melange.exemple.fr", "8.8.8.8:443".parse().expect("a"))
        .with("melange.exemple.fr", "[fd00::1]:443".parse().expect("a"));
    let http = OutboundClient::for_local_tests(USER_AGENT, fast(1), resolver).expect("client");
    let response = http
        .send(OutboundRequest::new(
            "adresse web",
            Method::POST,
            Destination::UserChosen {
                url: "https://hooks.exemple.fr/lyxal",
                hosts: HostRule::AnyPublic,
                allowed_hosts: &[],
            },
        ))
        .await
        .expect("réponse");
    assert_eq!(response.status, 204);
    assert_eq!(fake.seen()[0].headers["host"], "hooks.exemple.fr");
    let listed = HostRule::Listed {
        exact: &["hooks.exemple.fr"],
        suffixes: &[".exemple.fr"],
    };
    for (destination, detail) in [
        (
            Destination::UserChosen {
                url: "https://prive.exemple.fr/x",
                hosts: HostRule::AnyPublic,
                allowed_hosts: &[],
            },
            "adresse résolue privée, locale ou réservée",
        ),
        (
            Destination::UserChosen {
                url: "https://melange.exemple.fr/x",
                hosts: HostRule::AnyPublic,
                allowed_hosts: &[],
            },
            "adresse résolue privée, locale ou réservée",
        ),
        (
            Destination::UserChosen {
                url: "https://hooks.exemple.fr/x",
                hosts: HostRule::AnyPublic,
                allowed_hosts: &["autre.exemple.fr".to_string()],
            },
            "hôte non autorisé pour ce service",
        ),
        (
            Destination::Declared {
                url: "https://api.pirate.test/x",
                hosts: listed,
            },
            "hôte non autorisé pour ce service",
        ),
        (
            Destination::Declared {
                url: "https://hooks.exemple.fr/x",
                hosts: HostRule::AnyPublic,
            },
            "hôtes non déclarés",
        ),
        (
            Destination::Declared {
                url: "http://hooks.exemple.fr/x",
                hosts: listed,
            },
            "HTTPS seulement",
        ),
    ] {
        let error = http
            .send(OutboundRequest::new("essai", Method::GET, destination))
            .await
            .expect_err(detail);
        assert_eq!((error.failure, error.detail), (Failure::Forbidden, detail));
    }
    let error = http
        .send(OutboundRequest::new(
            "essai",
            Method::GET,
            Destination::Declared {
                url: "https://inconnu.exemple.fr/x",
                hosts: listed,
            },
        ))
        .await
        .expect_err("inconnu");
    assert_eq!(error.failure, Failure::Resolve);
    assert_eq!(fake.seen().len(), 1);
}

#[tokio::test]
async fn production_clients_build_with_lyxal_crypto_and_refuse_the_loopback() {
    for version in [
        HttpVersion::Http1,
        HttpVersion::Auto,
        HttpVersion::Http2Only,
    ] {
        let settings = HttpSettings {
            version,
            ..HttpSettings::default()
        };
        assert!(
            OutboundClient::new(USER_AGENT, settings).is_ok(),
            "{version:?}"
        );
    }
    let http = client(fast(1));
    let error = http
        .send(OutboundRequest::new(
            "essai",
            Method::GET,
            Destination::UserChosen {
                url: "https://localhost/x",
                hosts: HostRule::AnyPublic,
                allowed_hosts: &[],
            },
        ))
        .await
        .expect_err("boucle locale");
    assert_eq!(error.failure, Failure::Forbidden);
}

const RSA_PKCS8_B64: &str =
    include_str!("../../lyxal_crypto/tests/fixtures/rsa2048_test_only.pkcs8.b64");

#[tokio::test]
async fn oauth2_grants_send_the_expected_forms() {
    let fake = Fake::start(vec![
        Reply::json(
            200,
            r#"{"access_token":"a-1","expires_in":3600,"token_type":"Bearer"}"#,
        ),
        Reply::json(200, r#"{"access_token":"a-2","expires_in":3600}"#),
        Reply::json(200, r#"{"access_token":"a-3","refresh_token":"r-3"}"#),
        Reply::json(
            400,
            r#"{"error":"invalid_grant","error_description":"Bad Request"}"#,
        ),
        Reply::status(200),
    ])
    .await;
    let http = client(fast(1));
    let token_url = fake.url("/token");
    let client_secret = secret("secret-client");
    let basic = OAuthClient {
        client_id: "id client",
        client_secret: Some(&client_secret),
        auth: ClientAuth::Basic,
        headers: &[],
    };
    let post = OAuthClient {
        auth: ClientAuth::Post,
        ..basic
    };
    let tokens = client_credentials(
        &http,
        Destination::Fixed(&token_url),
        &basic,
        &["a", "b"],
        &[],
    )
    .await
    .expect("jeton");
    assert_eq!(tokens.access_token.expose_secret(), "a-1");
    // Assertion JWT RS256 signée par lyxal_crypto
    let key = RsaSigningKey::import_pkcs8(
        SecretBytes::new(STANDARD.decode(RSA_PKCS8_B64.trim()).expect("clé")).expect("clé"),
    )
    .expect("clé");
    let assertion = jwt_bearer_assertion(
        &key,
        &JwtClaims {
            key_id: Some("k1"),
            issuer: "robot@exemple.iam",
            subject: None,
            scope: "https://www.googleapis.com/auth/calendar",
            audience: "https://oauth2.exemple.fr/token",
            issued_at: 1_800_000_000,
            lifetime_seconds: 3600,
        },
    )
    .expect("assertion");
    let parts: Vec<&str> = assertion.expose_secret().split('.').collect();
    let claims: serde_json::Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).expect("b64")).expect("json");
    assert_eq!(claims["exp"], 1_800_003_600);
    assert_eq!(URL_SAFE_NO_PAD.decode(parts[2]).expect("b64").len(), 256);
    jwt_bearer(&http, Destination::Fixed(&token_url), &assertion)
        .await
        .expect("jeton");
    let pkce = Pkce::generate().expect("pkce");
    let tokens = exchange_code(
        &http,
        Destination::Fixed(&token_url),
        &post,
        &secret("code-1"),
        "https://console.exemple.fr/retour",
        Some(&pkce),
        &[("expiring", "1")],
    )
    .await
    .expect("jetons");
    let refresh = tokens.refresh_token.expect("renouvellement");
    let error = refresh_token(&http, Destination::Fixed(&token_url), &post, &refresh, &[])
        .await
        .expect_err("refusé");
    assert!(error.is_invalid_grant());
    assert!(!error.to_string().contains("Bad Request"));
    // En-tête secret exigé par le fournisseur en plus des identifiants du client
    let staging = [(
        HeaderName::from_static("x-essai-token"),
        secret("jeton-exemple"),
    )];
    let staged = OAuthClient {
        headers: &staging,
        ..post
    };
    assert!(!format!("{staged:?}").contains("jeton-exemple"));
    revoke(
        &http,
        Destination::Fixed(&token_url),
        &staged,
        &refresh,
        Some("refresh_token"),
    )
    .await
    .expect("révoqué");
    let reserved = [(
        HeaderName::from_static("authorization"),
        secret("jeton-exemple"),
    )];
    assert!(refresh_token(
        &http,
        Destination::Fixed(&token_url),
        &OAuthClient {
            headers: &reserved,
            ..post
        },
        &refresh,
        &[],
    )
    .await
    .is_err());
    let seen = fake.seen();
    let form = seen[0].form();
    assert_eq!(form["grant_type"], "client_credentials");
    assert_eq!(form["scope"], "a b");
    assert_eq!(form.len(), 2);
    assert!(!form.contains_key("client_secret"));
    assert_eq!(
        seen[0].headers["authorization"],
        format!("Basic {}", STANDARD.encode("id+client:secret-client"))
    );
    assert_eq!(seen[0].headers["accept"], "application/json");
    let form = seen[1].form();
    assert_eq!(form["grant_type"], JWT_BEARER_GRANT);
    assert_eq!(form["assertion"], assertion.expose_secret());
    let form = seen[2].form();
    assert_eq!(form["grant_type"], "authorization_code");
    assert_eq!(form["code_verifier"], pkce.verifier().expose_secret());
    assert_eq!(form["expiring"], "1");
    assert_eq!(form["client_secret"], "secret-client");
    assert!(!seen[2].headers.contains_key("authorization"));
    assert_eq!(seen[3].form()["grant_type"], "refresh_token");
    assert_eq!(seen[4].form()["token_type_hint"], "refresh_token");
    assert_eq!(seen[4].headers["x-essai-token"], "jeton-exemple");
    assert!(!seen[3].headers.contains_key("x-essai-token"));
    assert_eq!(seen.len(), 5);
}

#[tokio::test]
async fn client_credentials_carry_the_extra_form_fields_a_provider_requires() {
    let fake = Fake::start(vec![
        Reply::json(200, r#"{"access_token":"a-1","expires_in":3600}"#),
        Reply::json(200, r#"{"access_token":"a-2","expires_in":3600}"#),
    ])
    .await;
    let http = client(fast(1));
    let token_url = fake.url("/oauth/accesstoken");
    let client_secret = secret("secret-client");
    let basic = OAuthClient {
        client_id: "app-1",
        client_secret: Some(&client_secret),
        auth: ClientAuth::Basic,
        headers: &[],
    };
    // Champ exigé en plus (identifiant de l'application répété dans le formulaire) : Basic inchangé
    let tokens = client_credentials(
        &http,
        Destination::Fixed(&token_url),
        &basic,
        &["pis"],
        &[("app_id", "app-1")],
    )
    .await
    .expect("jeton");
    assert_eq!(tokens.access_token.expose_secret(), "a-1");
    // Identifiants dans le formulaire : le champ s'ajoute aux siens
    let post = OAuthClient {
        auth: ClientAuth::Post,
        ..basic
    };
    client_credentials(
        &http,
        Destination::Fixed(&token_url),
        &post,
        &[],
        &[("app_id", "app-1"), ("audience_hint", "x y")],
    )
    .await
    .expect("jeton");
    let seen = fake.seen();
    let form = seen[0].form();
    assert_eq!(form["grant_type"], "client_credentials");
    assert_eq!(form["scope"], "pis");
    assert_eq!(form["app_id"], "app-1");
    assert_eq!(form.len(), 3);
    assert_eq!(
        seen[0].headers["authorization"],
        format!("Basic {}", STANDARD.encode("app-1:secret-client"))
    );
    let form = seen[1].form();
    assert_eq!(form["client_id"], "app-1");
    assert_eq!(form["client_secret"], "secret-client");
    assert_eq!(form["app_id"], "app-1");
    assert_eq!(form["audience_hint"], "x y");
    assert!(!seen[1].headers.contains_key("authorization"));
    // Champ réservé, nom refusé, nom répété ou champs trop nombreux : rien n'est envoyé
    let five = [("a", "1"), ("b", "2"), ("c", "3"), ("d", "4"), ("e", "5")];
    for extra in [
        &[("grant_type", "password")][..],
        &[("scope", "tout")][..],
        &[("client_id", "autre")][..],
        &[("client_secret", "x")][..],
        &[("assertion", "x")][..],
        &[("App_Id", "x")][..],
        &[("app-id", "x")][..],
        &[("", "x")][..],
        &[("9a", "x")][..],
        &[("app_id", "1"), ("app_id", "2")][..],
        &[("audience", "http://api.exemple.test")][..],
        &[("audience", "https://192.0.2.1/v1")][..],
        &[("audience", "https://api.exemple.test:8443")][..],
        &[("audience", "https://moi@api.exemple.test")][..],
        &[("audience", "https://api.exemple.test/?a=1")][..],
        &[("audience", "a\nb")][..],
        &five[..],
    ] {
        let error = client_credentials(&http, Destination::Fixed(&token_url), &basic, &[], extra)
            .await
            .expect_err("champ refusé");
        assert!(
            matches!(error, TokenError::Transport(ref e) if e.failure == Failure::Invalid),
            "{extra:?} : {error:?}"
        );
    }
    assert_eq!(fake.seen().len(), 2);
    assert!(token_param_name("app_id") && !token_param_name("token"));
    // Adresse HTTPS fixe permise comme valeur (audience), jamais comme destination
    for url in ["https://api.exemple.test", "https://api.exemple.test/v1/"] {
        assert!(token_param_url(url), "{url}");
    }
    let long = format!("https://api.exemple.test/{}", "a".repeat(240));
    for url in [
        "https://API.exemple.test",
        "https://localhost",
        "https://{region}.exemple.test",
        "https://api.exemple.test/#a",
        "https://api.exemple.test//v1",
        "https://-a.exemple.test",
        "https://",
        long.as_str(),
    ] {
        assert!(!token_param_url(url), "{url}");
    }
}

#[tokio::test]
async fn oauth2_requests_to_chosen_addresses_are_vetted_pinned_and_never_redirected() {
    let fake = Fake::start(vec![
        Reply::json(200, r#"{"access_token":"a-1","expires_in":3600}"#),
        Reply::status(302).header("location", "https://ailleurs.exemple.fr/token"),
        Reply::status(200),
    ])
    .await;
    let port = fake.base.rsplit(':').next().expect("port");
    let resolver = StaticResolver::new()
        .with(
            "sso.exemple.fr",
            format!("127.0.0.1:{port}").parse().expect("a"),
        )
        .with("sso.interne.exemple.fr", "10.0.0.9:443".parse().expect("a"))
        .with(
            "metadonnees.exemple.fr",
            "169.254.169.254:443".parse().expect("a"),
        );
    let http = OutboundClient::for_local_tests(USER_AGENT, fast(1), resolver).expect("client");
    let client_secret = secret("secret-client");
    let client = OAuthClient {
        client_id: "id-client",
        client_secret: Some(&client_secret),
        auth: ClientAuth::Post,
        headers: &[],
    };
    let chosen = |url| Destination::UserChosen {
        url,
        hosts: HostRule::Listed {
            exact: &[
                "sso.exemple.fr",
                "sso.interne.exemple.fr",
                "metadonnees.exemple.fr",
            ],
            suffixes: &[],
        },
        allowed_hosts: &[],
    };
    // Adresse publique (résolue vers le faux service des essais) : connexion à l'adresse vérifiée
    let tokens = client_credentials(
        &http,
        chosen("https://sso.exemple.fr/token"),
        &client,
        &[],
        &[],
    )
    .await
    .expect("jeton");
    assert_eq!(tokens.access_token.expose_secret(), "a-1");
    assert_eq!(fake.seen()[0].headers["host"], "sso.exemple.fr");
    // Réseau interne, adresse de métadonnées, IP littérale, HTTP : refusés avant tout envoi,
    // adresse jamais rendue dans l'erreur
    for url in [
        "https://sso.interne.exemple.fr/token",
        "https://metadonnees.exemple.fr/latest/meta-data",
        "https://10.0.0.9/token",
        "http://sso.exemple.fr/token",
    ] {
        let error = client_credentials(&http, chosen(url), &client, &[], &[])
            .await
            .expect_err(url);
        match error {
            TokenError::Transport(error) => {
                assert_eq!(error.failure, Failure::Forbidden, "{url}");
                assert!(!error.to_string().contains("exemple.fr"), "{url}");
            }
            other => unreachable!("refus de transport attendu ({url}) : {other:?}"),
        }
    }
    // Hôte hors de la règle du service
    let error = revoke(
        &http,
        chosen("https://pirate.exemple.org/revoke"),
        &client,
        &client_secret,
        None,
    )
    .await
    .expect_err("hôte refusé");
    assert!(matches!(error, TokenError::Transport(ref e) if e.failure == Failure::Forbidden));
    // Redirection du point de jeton : jamais suivie, rendue comme un refus
    let error = refresh_token(
        &http,
        chosen("https://sso.exemple.fr/token"),
        &client,
        &secret("renouv-1"),
        &[],
    )
    .await
    .expect_err("redirection");
    assert!(matches!(error, TokenError::Refused { status: 302, .. }));
    revoke(
        &http,
        chosen("https://sso.exemple.fr/revoke"),
        &client,
        &secret("renouv-1"),
        Some("refresh_token"),
    )
    .await
    .expect("révoqué");
    let seen = fake.seen();
    assert_eq!(seen.len(), 3, "seules les adresses permises sont appelées");
    assert_eq!(seen[2].target, "/revoke");
}

#[tokio::test]
async fn a_final_rate_limit_still_pauses_the_shared_limiter() {
    // Un seul essai : le 429 est rendu tout de suite, mais le limiteur partagé respecte le
    // `Retry-After` (borné par `max_retry_after`, 50 ms ici) pour l'appel suivant.
    let fake = Fake::start(vec![
        Reply::status(429).header("retry-after", "1"),
        Reply::json(200, "{}"),
    ])
    .await;
    let http = client(fast(1));
    let limiter = RateLimiter::new(100);
    let url = fake.url("/zones");
    let first = http
        .send(
            OutboundRequest::new("zones", Method::GET, Destination::Fixed(&url)).limiter(&limiter),
        )
        .await
        .expect("réponse");
    assert_eq!((first.status, first.attempts), (429, 1));
    let started = Instant::now();
    let second = http
        .send(
            OutboundRequest::new("zones", Method::GET, Destination::Fixed(&url)).limiter(&limiter),
        )
        .await
        .expect("réponse");
    assert_eq!(second.status, 200);
    assert!(
        started.elapsed() >= Duration::from_millis(40),
        "le second appel n'a pas attendu le Retry-After : {:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn a_get_login_carries_its_secret_in_a_header_only() {
    let fake = Fake::start(vec![
        Reply::json(200, r#"{"token":"jeton-exemple","expiresIn":86400}"#),
        Reply::status(503),
    ])
    .await;
    let http = client(fast(3));
    let url = fake.url("/authentication/token");
    let headers = [(
        HeaderName::from_static("refreshtoken"),
        secret("renouvellement-exemple"),
    )];
    let read = SessionLogin {
        body: SessionBody::Get,
        headers: &headers,
        token: "/token",
        expires_in: Some("/expiresIn"),
        expires_at: None,
    };
    let token = login(&http, Destination::Fixed(&url), &read)
        .await
        .expect("jeton");
    assert_eq!(token.access_token.expose_secret(), "jeton-exemple");
    assert_eq!(token.expires_in, Some(86400));
    // Demande de jeton : jamais reprise sur une panne, même en GET
    assert!(login(&http, Destination::Fixed(&url), &read).await.is_err());
    let seen = fake.seen();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].method, "GET");
    assert_eq!(seen[0].target, "/authentication/token");
    assert!(seen[0].body.is_empty());
    assert_eq!(seen[0].headers["refreshtoken"], "renouvellement-exemple");
}

#[tokio::test]
async fn session_logins_send_the_composed_body_and_read_the_token() {
    let fake = Fake::start(vec![
        Reply::json(
            200,
            r#"{"data":{"access_token":"jeton-exemple","expires_in":1200}}"#,
        ),
        Reply::json(200, r#"{"token":"jeton-exemple-2"}"#),
        Reply::json(401, r#"{"message":"identifiants refusés"}"#),
        Reply::status(503),
        Reply::json(200, &format!(r#"{{"token":"{}"}}"#, "x".repeat(2048))),
        Reply::status(204),
        Reply::status(401),
    ])
    .await;
    let http = client(fast(3));
    let url = fake.url("/login");
    let body =
        SecretBytes::new(br#"{"public_key":"cle-exemple","secret_key":"secret-exemple"}"#.to_vec())
            .expect("corps");
    let headers = [(
        HeaderName::from_static("x-client"),
        secret("client-exemple"),
    )];
    let json = SessionLogin {
        body: SessionBody::Json(&body),
        headers: &headers,
        token: "/data/access_token",
        expires_in: Some("/data/expires_in"),
        expires_at: None,
    };
    let token = login(&http, Destination::Fixed(&url), &json)
        .await
        .expect("jeton");
    assert_eq!(token.access_token.expose_secret(), "jeton-exemple");
    assert_eq!(token.expires_in, Some(1200));
    let fields = [
        ("username".to_string(), secret("marie@exemple.fr")),
        ("password".to_string(), secret("mot de passe & exemple")),
    ];
    let form = SessionLogin {
        body: SessionBody::Form(&fields),
        headers: &[],
        token: "/token",
        expires_in: None,
        expires_at: None,
    };
    let token = login(&http, Destination::Fixed(&url), &form)
        .await
        .expect("jeton");
    assert_eq!(token.access_token.expose_secret(), "jeton-exemple-2");
    assert_eq!(token.expires_in, None);
    // Refus : statut et classe, jamais le message du fournisseur
    let refused = login(&http, Destination::Fixed(&url), &form)
        .await
        .expect_err("refusé");
    assert!(matches!(
        refused,
        TokenError::Refused {
            status: 401,
            class: ErrorClass::Auth,
            error: None
        }
    ));
    assert!(!refused.to_string().contains("identifiants"));
    // Écriture : jamais reprise sur une panne du fournisseur
    let unavailable = login(&http, Destination::Fixed(&url), &form)
        .await
        .expect_err("indisponible");
    assert!(matches!(
        unavailable,
        TokenError::Refused { status: 503, .. }
    ));
    // Réponse plus grande que la borne du client : jamais lue
    assert!(matches!(
        login(&http, Destination::Fixed(&url), &form).await,
        Err(TokenError::InvalidResponse(_))
    ));
    let current = secret("jeton-exemple");
    let out = fake.url("/logout");
    logout(
        &http,
        Destination::Fixed(&out),
        Method::DELETE,
        Auth::Bearer(&current),
    )
    .await
    .expect("déconnecté");
    assert!(matches!(
        logout(
            &http,
            Destination::Fixed(&out),
            Method::POST,
            Auth::Bearer(&current)
        )
        .await,
        Err(TokenError::Refused { status: 401, .. })
    ));
    let seen = fake.seen();
    assert_eq!(seen.len(), 7);
    assert_eq!(seen[0].method, "POST");
    assert_eq!(seen[0].target, "/login");
    assert_eq!(seen[0].headers["content-type"], "application/json");
    assert_eq!(seen[0].headers["x-client"], "client-exemple");
    assert_eq!(
        seen[0].body,
        br#"{"public_key":"cle-exemple","secret_key":"secret-exemple"}"#
    );
    assert_eq!(
        seen[1].headers["content-type"],
        "application/x-www-form-urlencoded"
    );
    assert_eq!(seen[1].form()["password"], "mot de passe & exemple");
    assert_eq!(seen[5].method, "DELETE");
    assert_eq!(seen[5].target, "/logout");
    assert_eq!(seen[5].headers["authorization"], "Bearer jeton-exemple");
}

/// Vérifie la signature HTTP d'une requête reçue par la clé publique : reconstruit la chaîne
/// signée depuis les en-têtes nommés par `headers` et la cible reçue.
fn verify_http_signature(key: &RsaSigningKey, seen: &Seen, expected_headers: &str) {
    let fields: HashMap<&str, &str> = seen.headers["signature"]
        .split(',')
        .map(|field| {
            let (name, value) = field.split_once('=').expect("champ");
            (name, value.trim_matches('"'))
        })
        .collect();
    assert_eq!(fields["keyId"], "app-essai");
    assert_eq!(fields["algorithm"], "rsa-sha256");
    assert_eq!(fields["headers"], expected_headers);
    let signed = fields["headers"]
        .split(' ')
        .map(|name| match name {
            "(request-target)" => format!(
                "(request-target): {} {}",
                seen.method.to_ascii_lowercase(),
                seen.target
            ),
            name => format!("{name}: {}", seen.headers[name]),
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(key
        .public_key()
        .verify_rs256(
            signed.as_bytes(),
            &STANDARD.decode(fields["signature"]).expect("Base64")
        )
        .expect("vérification"));
}

#[tokio::test]
async fn http_signatures_are_computed_at_each_attempt_and_verified_by_the_public_key() {
    let fake = Fake::start(vec![
        Reply::status(429).header("retry-after", "0"),
        Reply::json(201, r#"{"id":"n-1"}"#),
        Reply::status(200),
    ])
    .await;
    let http = client(fast(3));
    let key = RsaSigningKey::import_pkcs8(
        SecretBytes::new(STANDARD.decode(RSA_PKCS8_B64.trim()).expect("clé")).expect("clé"),
    )
    .expect("clé");
    let token = secret("jeton-essai");
    let url = fake.url("/v1/notes?lang=fr");
    let body = br#"{"text":"bonjour"}"#;
    let request_id = || Some(HeaderName::from_static("x-request-id"));
    // Écriture refusée en 429 puis acceptée : deux essais, chacun signé
    let response = http
        .send(
            OutboundRequest::new("ecriture", Method::POST, Destination::Fixed(&url))
                .auth(Auth::Bearer(&token))
                .signature(
                    HttpSignature::rsa_sha256(&key, "app-essai", request_id()).expect("signature"),
                )
                // Un en-tête du même nom posé par l'appelant ne survit pas à la signature
                .header(
                    HeaderName::from_static("digest"),
                    HeaderValue::from_static("SHA-256=faux"),
                )
                .body(Body::json_bytes(body.to_vec())),
        )
        .await
        .expect("réponse");
    assert_eq!((response.status, response.attempts), (201, 2));
    let seen = fake.seen();
    assert_eq!(seen.len(), 2);
    for attempt in &seen {
        assert_eq!(attempt.target, "/v1/notes?lang=fr");
        assert_eq!(attempt.headers["authorization"], "Bearer jeton-essai");
        assert_eq!(
            attempt.headers["digest"],
            format!("SHA-256={}", STANDARD.encode(lyxal_crypto::sha256(body)))
        );
        assert!(attempt.headers["date"].ends_with(" GMT"));
        verify_http_signature(&key, attempt, "(request-target) date digest x-request-id");
    }
    // Le même identifiant de requête aux deux essais d'un appel
    assert_eq!(
        seen[0].headers["x-request-id"],
        seen[1].headers["x-request-id"]
    );
    // Lecture sans corps, clé en paramètre : ni `Digest` ni identifiant, cible réellement envoyée
    http.send(
        OutboundRequest::new("lecture", Method::GET, Destination::Fixed(&url))
            .auth(Auth::ApiKeyQuery {
                name: "key",
                key: &token,
            })
            .signature(HttpSignature::rsa_sha256(&key, "app-essai", None).expect("signature")),
    )
    .await
    .expect("réponse");
    let read = &fake.seen()[2];
    assert_eq!(read.target, "/v1/notes?lang=fr&key=jeton-essai");
    assert!(!read.headers.contains_key("digest") && !read.headers.contains_key("x-request-id"));
    verify_http_signature(&key, read, "(request-target) date");
    // Un autre appel tire un autre identifiant de requête
    let other = HttpSignature::rsa_sha256(&key, "app-essai", request_id()).expect("signature");
    let headers = other.sign(&Method::GET, &url, None, 0).expect("signée");
    let drawn = headers
        .iter()
        .find(|(name, _)| name.as_str() == "x-request-id")
        .map(|(_, value)| value.to_str().expect("texte").to_string())
        .expect("identifiant");
    assert_ne!(drawn, seen[0].headers["x-request-id"]);
}

/// `{"id":1}`, deux cent mille espaces et une réponse de jeton, compressés en gzip.
const GZIP_JSON: &str = "H4sIAAAAAAAC/6tWykxRsjKsBQDF+F1ECAAAAA==";
const GZIP_BOMB: &str = "H4sIAAAAAAAC/+3BMQEAAADCoCrrn9IM/kABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAK8BMWFiEEANAwA=";
const GZIP_TOKEN: &str =
    "H4sIAAAAAAAC/6tWSkxOTi0uji/Jz07NU7JSStQ1VNJRSq0oyCxKLY7PBAoZmxkY1AIAyOiYHCgAAAA=";

fn encoded(status: u16, encoding: &str, body: &str) -> Reply {
    Reply {
        body: STANDARD.decode(body).expect("base64"),
        ..Reply::status(status).header("content-encoding", encoding)
    }
}

#[tokio::test]
async fn gzip_responses_are_decoded_within_the_limit() {
    let fake = Fake::start(vec![
        encoded(200, "gzip", GZIP_JSON),
        encoded(400, "gzip", GZIP_JSON),
        encoded(200, "gzip", GZIP_BOMB),
        encoded(200, "br", GZIP_JSON),
        encoded(500, "br", GZIP_JSON),
        encoded(200, "gzip", "e30="),
        encoded(200, "gzip", ""),
        encoded(200, "br", GZIP_JSON),
        encoded(200, "gzip", GZIP_TOKEN),
    ])
    .await;
    let http = client(fast(1));
    let url = fake.url("/compresse");
    let read = || OutboundRequest::new("compresse", Method::GET, Destination::Fixed(&url));
    // Succès et refus : corps en clair, en-têtes du corps compressé retirés
    for status in [200, 400] {
        let response = http.send(read()).await.expect("réponse");
        assert_eq!(response.status, status);
        assert_eq!(response.body_bytes(), br#"{"id":1}"#);
        assert!(!response.headers.contains_key("content-encoding"));
        assert!(!response.headers.contains_key("content-length"));
    }
    // Bombe : la limite porte sur la taille décompressée
    let error = http.send(read()).await.expect_err("bombe");
    assert_eq!(
        (error.failure, error.status),
        (Failure::TooLarge, Some(200))
    );
    // Encodage inconnu d'une écriture acceptée : issue inconnue, jamais rejouée
    let error = http
        .send(read().effect(Effect::Write))
        .await
        .expect_err("encodage");
    assert_eq!(
        (error.failure, error.class(), error.outcome_unknown),
        (Failure::Unreadable, ErrorClass::Permanent, true)
    );
    // Hors 2xx, le statut parle : corps absent
    let response = http.send(read()).await.expect("réponse");
    assert_eq!((response.status, response.body.is_none()), (500, true));
    let error = http.send(read()).await.expect_err("gzip abîmé");
    assert_eq!(error.failure, Failure::Unreadable);
    let response = http.send(read()).await.expect("réponse vide");
    assert!(response.body_bytes().is_empty());
    let response = http
        .send(read().read(BodyRead::Lenient))
        .await
        .expect("lecture tolérante");
    assert_eq!((response.status, response.body.is_none()), (200, true));
    // Point de jeton compressé (Mailchimp)
    let secret_client = secret("secret-client");
    let post = OAuthClient {
        client_id: "id",
        client_secret: Some(&secret_client),
        auth: ClientAuth::Post,
        headers: &[],
    };
    let tokens = client_credentials(&http, Destination::Fixed(&url), &post, &[], &[])
        .await
        .expect("jeton");
    assert_eq!(tokens.access_token.expose_secret(), "a-1");
}

#[tokio::test]
async fn a_service_wait_header_is_honoured_on_a_rate_limit() {
    let header = WaitHeader {
        name: HeaderName::from_static("x-attente"),
        unit: WaitUnit::Milliseconds,
    };
    let fake = Fake::start(vec![
        Reply::status(429).header("x-attente", "30"),
        Reply::json(200, "{}").header("x-attente", "9000"),
        Reply::status(429)
            .header("x-attente", "9000")
            .header("retry-after", "0"),
        Reply::json(200, "{}"),
        // Attente demandée au-delà du plafond (50 ms) : bornée
        Reply::status(429).header("x-attente", "9000000"),
        Reply::json(200, "{}"),
    ])
    .await;
    let http = client(fast(2));
    let url = fake.url("/debit");
    let mut waited = Vec::new();
    for _ in 0..3 {
        let started = Instant::now();
        let response = http
            .send(
                OutboundRequest::new("debit", Method::GET, Destination::Fixed(&url))
                    .wait_header(&header),
            )
            .await
            .expect("réponse");
        assert_eq!((response.status, response.attempts), (200, 2));
        assert_eq!(response.retry_after, None, "lu sur un 429 seulement");
        waited.push(started.elapsed());
    }
    assert!(waited[0] >= Duration::from_millis(30), "{waited:?}");
    assert!(waited[2] >= Duration::from_millis(50), "{waited:?}");
    assert!(waited[2] < Duration::from_secs(2), "{waited:?}");
}

#[tokio::test]
async fn a_refresh_refused_in_a_success_status_asks_for_a_new_authorization() {
    let fake = Fake::start(vec![
        Reply::json(200, r#"{"ok":false,"error":"invalid_refresh_token"}"#),
        Reply::json(200, r#"{"error":"invalid_client"}"#),
    ])
    .await;
    let http = client(fast(1));
    let token_url = fake.url("/token");
    let public = OAuthClient {
        client_id: "id",
        client_secret: None,
        auth: ClientAuth::Post,
        headers: &[],
    };
    let old = secret("ancien");
    for reauth in [true, false] {
        let error = refresh_token(&http, Destination::Fixed(&token_url), &public, &old, &[])
            .await
            .expect_err("refusé");
        assert!(matches!(error, TokenError::Refused { status: 200, .. }));
        assert_eq!(error.is_invalid_grant(), reauth);
    }
}
