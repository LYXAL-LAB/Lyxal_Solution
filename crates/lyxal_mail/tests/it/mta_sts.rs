// SPDX-License-Identifier: AGPL-3.0-only

//! MTA-STS à l'envoi (sous-lot 7b, plan §15.2) : faux serveur de politique en HTTP local lu par
//! `OutboundPolicyFetcher` sur `OutboundClient::for_local_tests` (redirection, type, taille et
//! panne refusés), faux MX du banc d'envoi et TLS d'essai dont la vérification `WebPki` réussit
//! ou échoue à la demande : `enforce` sans repli en clair, MX hors motif écarté, `testing` qui se
//! replie, politique en cache gardée quand le serveur de politique tombe, comptes des rapports
//! TLS écrits en base, lot renvoyé sans double compte. Le TLS réel vérifié par `webpki-roots`
//! n'est essayé qu'en refus, par l'hôte (autorité d'essai à venir, Q5).

use async_trait::async_trait;
use lyxal_crypto::{TlsPeerInfo, TlsServerVerification};
use lyxal_mail::dns::{MailResolver, StaticResolver};
use lyxal_mail::models::{
    RecipientState, SubmissionRefParams, TallyFlushParams, TallyItem, TlsTallyKey,
};
use lyxal_mail::net::{BoxedStream, CertificateFailure, NetError};
use lyxal_mail::outbound::{OutboundDispatcher, TlsConnectorProvider};
use lyxal_mail::tls_policy::{OutboundPolicyFetcher, PolicyFetcher, StsRefresher, TlsFailure};
use lyxal_mail::ReportLedger;
use lyxal_mail_proto::tls_policy::StsMode;
use lyxal_outbound::OutboundClient;
use lyxal_surreal::SurrealValue;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinSet;

use crate::outbound::{outbound, resolver, run, FakeMx, MxScript, Outbound, MESSAGE};

// ------------------------------------------------------------------------------------------
// Faux serveur de politique
// ------------------------------------------------------------------------------------------

/// Réponse programmée du faux serveur de politique.
#[derive(Clone)]
pub(crate) struct Reply {
    status: u16,
    content_type: &'static str,
    body: String,
    location: Option<String>,
}

impl Reply {
    pub(crate) fn policy(mode: &str, mx: &str) -> Self {
        Self {
            status: 200,
            content_type: "text/plain; charset=utf-8",
            body: format!("version: STSv1\r\nmode: {mode}\r\nmx: {mx}\r\nmax_age: 86400\r\n"),
            location: None,
        }
    }

    /// Réponse de statut `status` et de corps `body` en `text/plain` (conformité Mox).
    pub(crate) fn text(status: u16, body: &str) -> Self {
        Self {
            status,
            content_type: "text/plain",
            body: body.to_string(),
            location: None,
        }
    }
}

pub(crate) struct PolicyServer {
    pub(crate) port: u16,
    reply: Arc<Mutex<Reply>>,
    requests: Arc<Mutex<Vec<String>>>,
    _task: JoinSet<()>,
}

impl PolicyServer {
    pub(crate) async fn start(reply: Reply) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let reply = Arc::new(Mutex::new(reply));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (r, q) = (reply.clone(), requests.clone());
        let mut task = JoinSet::new();
        task.spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let (r, q) = (r.clone(), q.clone());
                tokio::spawn(async move {
                    let mut head = Vec::new();
                    let mut chunk = [0u8; 4096];
                    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                        match stream.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => head.extend_from_slice(&chunk[..read]),
                        }
                    }
                    let text = String::from_utf8_lossy(&head).to_string();
                    q.lock().unwrap().push(text);
                    let reply = r.lock().unwrap().clone();
                    let mut out = format!(
                        "HTTP/1.1 {} X\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n",
                        reply.status,
                        reply.content_type,
                        reply.body.len()
                    );
                    if let Some(location) = &reply.location {
                        out.push_str(&format!("location: {location}\r\n"));
                    }
                    out.push_str("\r\n");
                    out.push_str(&reply.body);
                    let _ = stream.write_all(out.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        Self {
            port,
            reply,
            requests,
            _task: task,
        }
    }

    pub(crate) fn set(&self, reply: Reply) {
        *self.reply.lock().unwrap() = reply;
    }

    fn requests(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

/// Lecteur de politique vers le faux serveur pour `mta-sts.<domaine>` de chaque domaine.
pub(crate) fn fetcher(port: u16, domains: &[&str]) -> Arc<dyn PolicyFetcher> {
    let mut hosts = lyxal_outbound::StaticResolver::new();
    for domain in domains {
        hosts = hosts.with(
            &format!("mta-sts.{domain}"),
            SocketAddr::from(([127, 0, 0, 1], port)),
        );
    }
    let client = OutboundClient::for_local_tests(
        OutboundPolicyFetcher::user_agent(),
        OutboundPolicyFetcher::settings(Duration::from_secs(5)),
        hosts,
    )
    .unwrap();
    Arc::new(OutboundPolicyFetcher::with_client(client))
}

/// Port local sans service (connexion refusée).
async fn dead_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    listener.local_addr().unwrap().port()
}

/// Résolveur du banc avec l'enregistrement `_mta-sts` de chaque domaine.
pub(crate) fn sts_resolver(domains: &[(&str, &str)]) -> StaticResolver {
    let names: Vec<&str> = domains.iter().map(|(domain, _)| *domain).collect();
    let mut resolver = resolver("mx.ailleurs.test", &names);
    for (domain, id) in domains {
        resolver.set_txt(
            &format!("_mta-sts.{domain}"),
            &[&format!("v=STSv1; id={id};")],
        );
    }
    resolver
}

// ------------------------------------------------------------------------------------------
// TLS d'essai
// ------------------------------------------------------------------------------------------

/// TLS d'essai sans chiffrement : la vérification `WebPki` réussit ou échoue (certificat non
/// reconnu) selon `refuse_webpki` ; opportuniste toujours accepté.
struct StsTls {
    refuse_webpki: bool,
}

#[async_trait]
impl TlsConnectorProvider for StsTls {
    async fn connect(
        &self,
        stream: BoxedStream,
        _server_name: &str,
        verification: TlsServerVerification,
        _timeout: Duration,
    ) -> Result<(BoxedStream, TlsPeerInfo), NetError> {
        let webpki = verification == TlsServerVerification::WebPki;
        if webpki && self.refuse_webpki {
            return Err(NetError::TlsCertificate(CertificateFailure::NotTrusted));
        }
        Ok((
            stream,
            TlsPeerInfo {
                version: "TLSv1.3",
                cipher_suite: "TLS13_AES_128_GCM_SHA256",
                verified: webpki,
                dane: None,
            },
        ))
    }
}

fn starttls_mx() -> MxScript {
    MxScript {
        starttls: true,
        ..MxScript::default()
    }
}

// ------------------------------------------------------------------------------------------
// Aides
// ------------------------------------------------------------------------------------------

impl Outbound {
    fn sts_worker(
        &self,
        mx: &FakeMx,
        resolver: StaticResolver,
        refuse_webpki: bool,
        fetcher: Arc<dyn PolicyFetcher>,
        ledger: &ReportLedger,
    ) -> OutboundDispatcher {
        let resolver: Arc<dyn MailResolver> = Arc::new(resolver);
        self.worker_with(
            mx,
            resolver,
            Some(Arc::new(StsTls { refuse_webpki })),
            Some(fetcher),
            Some(ledger.clone()),
        )
    }

    /// Attend que le premier destinataire ait le code étendu `enhanced`.
    pub(crate) async fn wait_enhanced(&self, submission: &str, enhanced: &str) -> RecipientState {
        for _ in 0..300 {
            let states = self.states(submission).await;
            if states[0].2.as_deref() == Some(enhanced) {
                return states[0].1;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("{enhanced} attendu : {:?}", self.states(submission).await);
    }

    pub(crate) async fn last_text(&self, submission: &str) -> (Option<String>, Option<bool>) {
        let result = self
            .bench
            .system
            .submission_get(SubmissionRefParams {
                submission: submission.to_string(),
            })
            .await
            .unwrap()
            .recipients[0]
            .last_result
            .clone()
            .expect("résultat noté");
        (result.text, result.tls.map(|tls| tls.verified))
    }

    /// Comptes des rapports TLS en base : (résultat, identifiant de politique, nombre).
    async fn tallies(&self) -> Vec<(String, Option<String>, i64)> {
        #[derive(SurrealValue)]
        struct Row {
            result: String,
            policy_id: Option<String>,
            count: i64,
        }
        self.bench
            .values::<Row>(
                "SELECT key.result AS result, key.policy_id AS policy_id, count FROM mail_report_tally ORDER BY result",
            )
            .await
            .into_iter()
            .map(|row| (row.result, row.policy_id, row.count))
            .collect()
    }
}

// ------------------------------------------------------------------------------------------
// Essais
// ------------------------------------------------------------------------------------------

#[tokio::test]
async fn the_policy_reader_refuses_redirects_wrong_types_oversized_bodies_and_outages() {
    let server = PolicyServer::start(Reply::policy("enforce", "*.ailleurs.test")).await;
    let reader = fetcher(server.port, &["ailleurs.test"]);
    let policy = reader.fetch("ailleurs.test").await.expect("politique lue");
    assert_eq!(policy.mode, StsMode::Enforce);
    assert_eq!(policy.max_age, 86400);
    let request = server.requests.lock().unwrap()[0].clone();
    assert!(request.starts_with("GET /.well-known/mta-sts.txt HTTP/1.1\r\n"));
    assert!(request
        .to_ascii_lowercase()
        .contains("host: mta-sts.ailleurs.test"));

    // Redirection jamais suivie (RFC 8461 §3.3)
    server.set(Reply {
        status: 301,
        location: Some(format!(
            "http://mta-sts.ailleurs.test:{}/.well-known/mta-sts.txt",
            server.port
        )),
        ..Reply::policy("enforce", "*.ailleurs.test")
    });
    let before = server.requests();
    assert_eq!(
        reader.fetch("ailleurs.test").await.unwrap_err(),
        TlsFailure::StsPolicyFetchError
    );
    assert_eq!(server.requests(), before + 1, "aucune redirection suivie");

    // Type autre que text/plain, texte illisible
    server.set(Reply {
        content_type: "text/html",
        ..Reply::policy("enforce", "*.ailleurs.test")
    });
    assert_eq!(
        reader.fetch("ailleurs.test").await.unwrap_err(),
        TlsFailure::StsPolicyInvalid
    );
    server.set(Reply {
        body: "version: STSv2\r\nmode: enforce\r\n".into(),
        ..Reply::policy("enforce", "*.ailleurs.test")
    });
    assert_eq!(
        reader.fetch("ailleurs.test").await.unwrap_err(),
        TlsFailure::StsPolicyInvalid
    );

    // Au-delà de 64 Kio : refusée
    let mut big = Reply::policy("enforce", "*.ailleurs.test");
    big.body.push_str(&"x".repeat(70 * 1024));
    server.set(big);
    assert_eq!(
        reader.fetch("ailleurs.test").await.unwrap_err(),
        TlsFailure::StsPolicyFetchError
    );

    // Serveur absent
    let down = fetcher(dead_port().await, &["ailleurs.test"]);
    assert_eq!(
        down.fetch("ailleurs.test").await.unwrap_err(),
        TlsFailure::StsPolicyFetchError
    );
}

#[tokio::test]
async fn enforce_refuses_an_unverified_certificate_without_plain_fallback_and_counts_it() {
    let out = outbound().await;
    let mx = FakeMx::start(starttls_mx()).await;
    let server = PolicyServer::start(Reply::policy("enforce", "mx.ailleurs.test")).await;
    let ledger = ReportLedger::new();
    let worker = out.sts_worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "20261201a")]),
        true,
        fetcher(server.port, &["ailleurs.test"]),
        &ledger,
    );
    let metrics = worker.metrics();
    let submission = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(worker);
    let state = out.wait_enhanced(&submission, "4.7.5").await;
    running.stop().await;
    assert!(
        matches!(state, RecipientState::Scheduled | RecipientState::Running),
        "échec temporaire : {state:?}"
    );
    let (text, _) = out.last_text(&submission).await;
    assert_eq!(text.as_deref(), Some("MTA-STS: no MX with valid TLS"));
    assert!(mx.messages().is_empty(), "jamais de repli en clair");
    let (connections, starttls) = {
        let log = mx.log.lock().unwrap();
        (log.connections, log.starttls)
    };
    assert!(connections >= 1);
    assert_eq!(
        connections, starttls,
        "chaque connexion s'arrête à STARTTLS"
    );
    let snapshot = metrics.snapshot();
    assert_eq!(snapshot["sts_policies_fetched"], 1);
    assert!(snapshot["policy_connections.sts_enforce.failure"] >= 1);
    assert!(snapshot["tls_failures.certificate-not-trusted"] >= 1);
    assert_eq!(snapshot["policy_connections.sts_enforce.success"], 0);

    // Comptes écrits en base, avec l'identifiant de la politique
    assert!(ledger.pending() >= 1);
    let flushed = ledger
        .flush(&out.bench.system)
        .await
        .expect("registre écrit");
    assert!(flushed.written >= 1);
    assert_eq!(ledger.pending(), 0);
    let tallies = out.tallies().await;
    assert!(
        tallies
            .iter()
            .all(|(result, id, count)| result == "certificate-not-trusted"
                && id.as_deref() == Some("20261201a")
                && *count >= 1),
        "{tallies:?}"
    );

    // Politique gardée en base pour les autres nœuds
    let stored = out
        .bench
        .system
        .sts_policy_get(lyxal_mail::models::StsPolicyGetParams {
            domains: vec!["ailleurs.test".into()],
        })
        .await
        .unwrap();
    assert_eq!(stored.policies.len(), 1);
}

#[tokio::test]
async fn enforce_delivers_over_verified_tls_with_the_test_connector() {
    let out = outbound().await;
    let mx = FakeMx::start(starttls_mx()).await;
    let server = PolicyServer::start(Reply::policy("enforce", "*.ailleurs.test")).await;
    let ledger = ReportLedger::new();
    let worker = out.sts_worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "p1")]),
        false,
        fetcher(server.port, &["ailleurs.test"]),
        &ledger,
    );
    let metrics = worker.metrics();
    let sts = worker.sts().expect("MTA-STS actif");
    let submission = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(worker);
    let states = out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(out.last_text(&submission).await.1, Some(true));
    assert_eq!(
        metrics.snapshot()["policy_connections.sts_enforce.success"],
        1
    );
    ledger.flush(&out.bench.system).await.unwrap();
    assert_eq!(
        out.tallies().await,
        vec![("success".to_string(), Some("p1".to_string()), 1)]
    );

    // Relecture planifiée : rien d'échu (politique d'un jour)
    let report = StsRefresher::new(sts, out.bench.system.clone())
        .run()
        .await
        .expect("relecture");
    assert_eq!(report.failed, 0);
}

#[tokio::test]
async fn enforce_sets_aside_mx_outside_the_policy() {
    let out = outbound().await;
    let mx = FakeMx::start(starttls_mx()).await;
    let server = PolicyServer::start(Reply::policy("enforce", "mx.autre.test")).await;
    let ledger = ReportLedger::new();
    let worker = out.sts_worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "p1")]),
        false,
        fetcher(server.port, &["ailleurs.test"]),
        &ledger,
    );
    let metrics = worker.metrics();
    let submission = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(worker);
    out.wait_enhanced(&submission, "4.7.5").await;
    running.stop().await;
    let (text, _) = out.last_text(&submission).await;
    assert_eq!(text.as_deref(), Some("MTA-STS: no MX matches policy"));
    assert_eq!(mx.log.lock().unwrap().connections, 0, "aucun MX contacté");
    assert!(metrics.snapshot()["sts_recipients_held"] >= 1);
    ledger.flush(&out.bench.system).await.unwrap();
    let tallies = out.tallies().await;
    assert!(
        tallies
            .iter()
            .all(|(result, _, _)| result == "validation-failure"),
        "{tallies:?}"
    );
}

#[tokio::test]
async fn testing_falls_back_to_opportunistic_tls_and_counts_the_failure() {
    let out = outbound().await;
    let mx = FakeMx::start(starttls_mx()).await;
    let server = PolicyServer::start(Reply::policy("testing", "mx.ailleurs.test")).await;
    let ledger = ReportLedger::new();
    let worker = out.sts_worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "t1")]),
        true,
        fetcher(server.port, &["ailleurs.test"]),
        &ledger,
    );
    let metrics = worker.metrics();
    let submission = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(worker);
    let states = out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(out.last_text(&submission).await.1, Some(false));
    let snapshot = metrics.snapshot();
    assert_eq!(snapshot["policy_connections.sts_testing.failure"], 1);
    assert_eq!(snapshot["tls_failures.certificate-not-trusted"], 1);
    assert_eq!(mx.messages().len(), 1);
    ledger.flush(&out.bench.system).await.unwrap();
    assert_eq!(
        out.tallies().await,
        vec![(
            "certificate-not-trusted".to_string(),
            Some("t1".to_string()),
            1
        )]
    );
}

#[tokio::test]
async fn a_cached_policy_is_kept_when_the_policy_server_is_down() {
    let out = outbound().await;
    let mx = FakeMx::start(starttls_mx()).await;
    let server = PolicyServer::start(Reply::policy("enforce", "mx.ailleurs.test")).await;
    let ledger = ReportLedger::new();

    // Premier nœud : politique lue et rangée en base
    let worker = out.sts_worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "v1")]),
        false,
        fetcher(server.port, &["ailleurs.test"]),
        &ledger,
    );
    let first = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(worker);
    assert_eq!(out.wait_final(&first).await[0].1, RecipientState::Delivered);
    running.stop().await;

    // Autre nœud (cache mémoire vide), nouvel identifiant annoncé, serveur tombé : la
    // politique gardée s'applique encore (enforce), aucun repli en clair
    let down = dead_port().await;
    let worker = out.sts_worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "v2"), ("beta.test", "b1")]),
        true,
        fetcher(down, &["ailleurs.test", "beta.test"]),
        &ledger,
    );
    let metrics = worker.metrics();
    let second = out.module_send(&["anne@ailleurs.test"], MESSAGE).await;
    let running = run(worker);
    out.wait_enhanced(&second, "4.7.5").await;

    // Sans politique gardée, lecture en échec : envoi opportuniste, échec de lecture compté
    let third = out.module_send(&["luc@beta.test"], MESSAGE).await;
    assert_eq!(out.wait_final(&third).await[0].1, RecipientState::Delivered);
    running.stop().await;
    let snapshot = metrics.snapshot();
    assert!(snapshot["sts_fetch_errors"] >= 2);
    assert_eq!(mx.messages().len(), 2, "premier et troisième envois");
    ledger.flush(&out.bench.system).await.unwrap();
    let tallies = out.tallies().await;
    assert!(
        tallies
            .iter()
            .any(|(result, id, _)| result == "sts-policy-fetch-error" && id.is_none()),
        "{tallies:?}"
    );
}

#[tokio::test]
async fn a_replayed_tally_batch_is_not_counted_twice() {
    let out = outbound().await;
    let item = TallyItem {
        day: lyxal_mail::models::MailDatetime::from_timestamp(1_796_083_200, 0).unwrap(),
        domain: "ailleurs.test".into(),
        key: TlsTallyKey {
            policy_type: "no-policy-found".into(),
            policy_id: None,
            result: "starttls-not-supported".into(),
            receiving_mx: Some("mx.ailleurs.test".into()),
            receiving_ip: Some("192.0.2.1".into()),
            sending_ip: None,
        },
        count: 3,
        policy: None,
    };
    let params = || TallyFlushParams {
        batch: "0123456789abcdef0123456789abcdef".into(),
        kind: "tls".into(),
        items: vec![item.clone()],
    };
    let first = out.bench.system.report_tally_flush(params()).await.unwrap();
    assert_eq!((first.applied, first.duplicate), (1, false));
    let again = out.bench.system.report_tally_flush(params()).await.unwrap();
    assert_eq!((again.applied, again.duplicate), (0, true));
    assert_eq!(
        out.tallies().await,
        vec![("starttls-not-supported".to_string(), None, 3)]
    );
}
