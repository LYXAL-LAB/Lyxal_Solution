// SPDX-License-Identifier: AGPL-3.0-only

//! `REQUIRETLS` (RFC 8689) et `TLS-Required: No` (sous-lot 7f, plan §10 et §15.2) : réception
//! (annonce et paramètre seulement sous TLS, drapeau recopié sur un transfert d'alias), envoi
//! vers un MX au nom validé (lecture des MX signée, ou politique MTA-STS) en TLS vérifié et qui
//! annonce `REQUIRETLS`, sinon destinataires retenus (`4.7.10`, `4.7.30`) sans repli ; avis d'un
//! tel envoi réduit aux en-têtes ; `TLS-Required: No` ramené au TLS opportuniste. Faux MX du
//! banc d'envoi et TLS d'essai sans chiffrement qui accepte ou refuse la vérification demandée.

use async_trait::async_trait;
use lyxal_crypto::{TlsPeerInfo, TlsServerVerification};
use lyxal_mail::dns::{DnssecState, MailResolver, StaticResolver};
use lyxal_mail::models::{DsnRequest, DsnReturn, RecipientState, SubmissionOrigin};
use lyxal_mail::net::{BoxedStream, CertificateFailure, NetError};
use lyxal_mail::outbound::{OutboundDispatcher, TlsConnectorProvider};
use lyxal_mail::MailStore;
use lyxal_mail::ReportLedger;
use lyxal_surreal::{ToSql, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::mta_sts::{fetcher, sts_resolver, PolicyServer, Reply};
use crate::outbound::{outbound, resolver, run, FakeMx, MxScript, Outbound, RcptRule, MESSAGE};
use crate::returns::{forward_submissions, forwarding_alias};
use crate::smtp::{serve, Client, Options};
use crate::support::token;

const MX: &str = "mx.ailleurs.test";

/// Vérifications demandées au TLS d'essai.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seen {
    Opportunistic,
    WebPki,
    Dane,
}

/// TLS d'essai sans chiffrement : `WebPki` réussit ou échoue (certificat non reconnu) selon
/// `refuse_webpki` ; opportuniste et DANE toujours acceptés.
struct RequireTls {
    refuse_webpki: bool,
    seen: Arc<Mutex<Vec<Seen>>>,
}

#[async_trait]
impl TlsConnectorProvider for RequireTls {
    async fn connect(
        &self,
        stream: BoxedStream,
        _server_name: &str,
        verification: TlsServerVerification,
        _timeout: Duration,
    ) -> Result<(BoxedStream, TlsPeerInfo), NetError> {
        let seen = match &verification {
            TlsServerVerification::Opportunistic => Seen::Opportunistic,
            TlsServerVerification::WebPki => Seen::WebPki,
            TlsServerVerification::Dane(_) => Seen::Dane,
        };
        self.seen.lock().unwrap().push(seen);
        if seen == Seen::WebPki && self.refuse_webpki {
            return Err(NetError::TlsCertificate(CertificateFailure::NotTrusted));
        }
        Ok((
            stream,
            TlsPeerInfo {
                version: "TLSv1.3",
                cipher_suite: "TLS13_AES_128_GCM_SHA256",
                verified: seen != Seen::Opportunistic,
                dane: None,
            },
        ))
    }
}

/// Résolveur qui valide, avec la lecture des MX de `ailleurs.test` signée (sans TLSA).
fn validated() -> StaticResolver {
    let mut resolver = resolver(MX, &["ailleurs.test"]);
    resolver
        .set_secure(&["ailleurs.test", MX])
        .set_dnssec(DnssecState::Validating, None);
    resolver
}

/// Résolveur qui valide, zone non signée.
fn unsigned() -> StaticResolver {
    let mut resolver = resolver(MX, &["ailleurs.test"]);
    resolver.set_dnssec(DnssecState::Validating, None);
    resolver
}

fn mx_script(requiretls: bool) -> MxScript {
    MxScript {
        starttls: true,
        requiretls,
        ..MxScript::default()
    }
}

struct Bench {
    out: Outbound,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Bench {
    async fn new() -> Self {
        Self {
            out: outbound().await,
            seen: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn worker(
        &self,
        mx: &FakeMx,
        resolver: StaticResolver,
        refuse_webpki: bool,
        sts: Option<u16>,
    ) -> OutboundDispatcher {
        let resolver: Arc<dyn MailResolver> = Arc::new(resolver);
        self.out.worker_with(
            mx,
            resolver,
            Some(Arc::new(RequireTls {
                refuse_webpki,
                seen: self.seen.clone(),
            })),
            sts.map(|port| fetcher(port, &["ailleurs.test"])),
            None,
        )
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    /// Envoi d'un module avec `REQUIRETLS`.
    async fn module_requiretls(&self) -> String {
        let mut params = Outbound::params(
            SubmissionOrigin::Module,
            "noreply@alpha.test",
            &["paul@ailleurs.test"],
            MESSAGE,
        );
        params.require_tls = Some(true);
        self.out
            .send_params(&self.out.bench.system, params, MESSAGE)
            .await
    }

    /// Session de jean (dépôt authentifié).
    async fn jean(&self) -> (crate::support::Person, MailStore) {
        let jean = self
            .out
            .bench
            .person("jean", "alpha", &self.out.domain)
            .await;
        let user = self.out.bench.client.clone();
        user.authenticate(token(
            "auth_session:jean",
            &["mail.mailbox.access", "mail.send"],
        ))
        .await
        .unwrap();
        (jean, MailStore::new(user))
    }

    async fn flag(&self, submission: &str, field: &str) -> bool {
        self.out
            .bench
            .value(&format!(
                "RETURN (SELECT VALUE {field} FROM ONLY {submission});"
            ))
            .await
    }
}

#[tokio::test]
async fn a_validated_mx_announcing_requiretls_receives_the_parameter_over_verified_tls() {
    let bench = Bench::new().await;
    let mx = FakeMx::start(mx_script(true)).await;
    let worker = bench.worker(&mx, validated(), false, None);
    let metrics = worker.metrics();
    let submission = bench.module_requiretls().await;
    assert!(bench.flag(&submission, "require_tls").await);
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(bench.seen(), vec![Seen::WebPki], "certificat vérifié");
    let commands = mx.log.lock().unwrap().mail_commands.clone();
    assert_eq!(commands.len(), 1);
    assert!(commands[0].ends_with(" REQUIRETLS"), "{}", commands[0]);
    assert_eq!(metrics.snapshot()["requiretls_sent"], 1);
}

#[tokio::test]
async fn a_server_without_requiretls_holds_the_recipients_with_4_7_30() {
    let bench = Bench::new().await;
    let mx = FakeMx::start(mx_script(false)).await;
    let worker = bench.worker(&mx, validated(), false, None);
    let metrics = worker.metrics();
    let submission = bench.module_requiretls().await;
    let running = run(worker);
    let state = bench.out.wait_enhanced(&submission, "4.7.30").await;
    running.stop().await;
    assert!(
        matches!(state, RecipientState::Scheduled | RecipientState::Running),
        "échec temporaire : {state:?}"
    );
    let (text, _) = bench.out.last_text(&submission).await;
    assert_eq!(
        text.as_deref(),
        Some("REQUIRETLS: not supported by the receiving server")
    );
    assert!(mx.messages().is_empty(), "jamais envoyé sans REQUIRETLS");
    assert!(mx.log.lock().unwrap().mail_commands.is_empty());
    let snapshot = metrics.snapshot();
    assert!(snapshot["requiretls_recipients_held.unsupported"] >= 1);
    assert_eq!(snapshot["requiretls_sent"], 0);
}

#[tokio::test]
async fn an_unvalidated_mx_name_holds_the_recipients_with_4_7_10_without_connecting() {
    let bench = Bench::new().await;
    let mx = FakeMx::start(mx_script(true)).await;
    let worker = bench.worker(&mx, unsigned(), false, None);
    let metrics = worker.metrics();
    let submission = bench.module_requiretls().await;
    let running = run(worker);
    bench.out.wait_enhanced(&submission, "4.7.10").await;
    running.stop().await;
    let (text, _) = bench.out.last_text(&submission).await;
    assert_eq!(
        text.as_deref(),
        Some("REQUIRETLS: no MX with a validated name")
    );
    assert_eq!(mx.log.lock().unwrap().connections, 0);
    assert!(metrics.snapshot()["requiretls_recipients_held.tls"] >= 1);
}

#[tokio::test]
async fn an_mta_sts_testing_policy_validates_the_name_but_never_falls_back() {
    let bench = Bench::new().await;
    let server = PolicyServer::start(Reply::policy("testing", MX)).await;
    let mx = FakeMx::start(mx_script(true)).await;
    // Certificat refusé : aucune connexion opportuniste ni en clair, même en `testing`
    let worker = bench.worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "id1")]),
        true,
        Some(server.port),
    );
    let submission = bench.module_requiretls().await;
    let running = run(worker);
    bench.out.wait_enhanced(&submission, "4.7.10").await;
    running.stop().await;
    let (text, _) = bench.out.last_text(&submission).await;
    assert_eq!(
        text.as_deref(),
        Some("REQUIRETLS: no server with verified TLS")
    );
    assert!(mx.messages().is_empty());
    assert!(bench.seen().iter().all(|seen| *seen == Seen::WebPki));

    // Certificat reconnu : nom validé par la politique, envoyé avec REQUIRETLS
    let bench = Bench::new().await;
    let mx = FakeMx::start(mx_script(true)).await;
    let worker = bench.worker(
        &mx,
        sts_resolver(&[("ailleurs.test", "id1")]),
        false,
        Some(server.port),
    );
    let submission = bench.module_requiretls().await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert!(mx.log.lock().unwrap().mail_commands[0].ends_with(" REQUIRETLS"));
}

#[tokio::test]
async fn tls_required_no_ignores_an_enforced_policy_and_uses_opportunistic_tls() {
    let bench = Bench::new().await;
    let (_, jean_sends) = bench.jean().await;
    let server = PolicyServer::start(Reply::policy("enforce", MX)).await;
    let mx = FakeMx::start(mx_script(false)).await;
    // Registre des rapports TLS branché : la connexion n'y est pas comptée
    let ledger = ReportLedger::new();
    let resolver: Arc<dyn MailResolver> = Arc::new(sts_resolver(&[("ailleurs.test", "id1")]));
    let worker = bench.out.worker_with(
        &mx,
        resolver,
        Some(Arc::new(RequireTls {
            refuse_webpki: true,
            seen: bench.seen.clone(),
        })),
        Some(fetcher(server.port, &["ailleurs.test"])),
        Some(ledger.clone()),
    );
    let metrics = worker.metrics();
    let raw = format!(
        "TLS-Required: No\r\n{}",
        MESSAGE.replace("noreply@alpha.test", "jean@alpha.test")
    );
    let mut params = Outbound::params(
        SubmissionOrigin::Submission,
        "jean@alpha.test",
        &["paul@ailleurs.test"],
        &raw,
    );
    params.tls_required_no = Some(true);
    let submission = bench.out.send_params(&jean_sends, params, &raw).await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(bench.seen(), vec![Seen::Opportunistic]);
    let snapshot = metrics.snapshot();
    assert_eq!(snapshot["tls_required_no_recipients"], 1);
    assert_eq!(snapshot["policy_connections.sts_enforce.failure"], 0);
    assert_eq!(
        ledger.pending(),
        0,
        "TLS-Required: No hors des rapports TLS"
    );
}

#[tokio::test]
async fn the_notice_of_a_requiretls_submission_is_never_filtered_by_sieve() {
    let bench = Bench::new().await;
    let (jean, jean_sends) = bench.jean().await;
    // Le script de jean redirige tout ; l'avis déposé par le serveur n'est pas filtré (Q12) :
    // aucune redirection ne peut le faire repartir hors de REQUIRETLS
    crate::sieve::install(&jean, "suivi", "redirect \"marie@alpha.test\";\r\n").await;
    let mut rules = HashMap::new();
    rules.insert("absent".to_string(), RcptRule::Reject);
    let mx = FakeMx::start(MxScript {
        rules,
        ..mx_script(true)
    })
    .await;
    let worker = bench.worker(&mx, validated(), false, None);
    let raw = MESSAGE.replace("noreply@alpha.test", "jean@alpha.test");
    let mut params = Outbound::params(
        SubmissionOrigin::Submission,
        "jean@alpha.test",
        &["absent@ailleurs.test"],
        &raw,
    );
    params.require_tls = Some(true);
    let submission = bench.out.send_params(&jean_sends, params, &raw).await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Failed);
    let redirected: Vec<bool> = bench
        .out
        .bench
        .values("SELECT VALUE require_tls FROM mail_submission WHERE origin = 'redirect';")
        .await;
    assert!(
        redirected.is_empty(),
        "avis jamais redirigé : {redirected:?}"
    );
    let notices: Vec<Value> = bench
        .out
        .bench
        .values(&format!(
            "SELECT VALUE id FROM mail_message WHERE mailbox = {};",
            jean.inbox
        ))
        .await;
    assert_eq!(notices.len(), 1, "avis gardé dans la boîte de jean");
}

#[tokio::test]
async fn the_dsn_of_a_requiretls_submission_returns_the_headers_only() {
    let bench = Bench::new().await;
    let (jean, jean_sends) = bench.jean().await;
    let mut rules = HashMap::new();
    rules.insert("absent".to_string(), RcptRule::Reject);
    let mx = FakeMx::start(MxScript {
        rules,
        ..mx_script(true)
    })
    .await;
    let worker = bench.worker(&mx, validated(), false, None);
    let raw = MESSAGE.replace("noreply@alpha.test", "jean@alpha.test");
    let mut params = Outbound::params(
        SubmissionOrigin::Submission,
        "jean@alpha.test",
        &["absent@ailleurs.test"],
        &raw,
    );
    params.require_tls = Some(true);
    params.dsn = Some(DsnRequest {
        ret: Some(DsnReturn::Full),
        envid: None,
    });
    let submission = bench.out.send_params(&jean_sends, params, &raw).await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Failed);
    let rows: Vec<Value> = bench
        .out
        .bench
        .values(&format!(
            "SELECT VALUE id FROM mail_message WHERE mailbox = {};",
            jean.inbox
        ))
        .await;
    assert_eq!(rows.len(), 1, "un avis");
    let opened = bench
        .out
        .bench
        .content
        .read(&bench.out.bench.system, &rows[0].to_sql(), None)
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&opened);
    assert!(
        text.contains("Subject: =?utf-8?q?Devis_n=C2=B0_42?="),
        "{text}"
    );
    assert!(
        !text.contains("Cordialement."),
        "RET=FULL ignoré sous REQUIRETLS : {text}"
    );
}

#[tokio::test]
async fn requiretls_is_accepted_only_under_tls_and_follows_an_alias_forward() {
    let out = outbound().await;
    forwarding_alias(&out).await;
    let mut options = Options::new();
    options.starttls = true;
    let server = serve(&out.bench, options).await;
    let (mut client, _) = Client::connect(&server).await;
    let ehlo = client.cmd("EHLO client.ailleurs.test").await;
    assert!(!ehlo.contains("REQUIRETLS"), "{ehlo}");
    assert_eq!(
        client.cmd("MAIL FROM:<x@ailleurs.test> REQUIRETLS").await,
        "530 5.7.10 REQUIRETLS requires a TLS session"
    );
    assert!(client.cmd("STARTTLS").await.starts_with("220 2.0.0"));
    let ehlo = client.cmd("EHLO client.ailleurs.test").await;
    assert!(ehlo.contains("REQUIRETLS"), "{ehlo}");
    assert!(client
        .cmd("MAIL FROM:<x@ailleurs.test> REQUIRETLS")
        .await
        .starts_with("250 "));
    assert!(client
        .cmd("RCPT TO:<equipe@alpha.test>")
        .await
        .starts_with("250 "));
    let message = "From: <x@ailleurs.test>\r\nTo: <equipe@alpha.test>\r\nSubject: Devis\r\nDate: Tue, 3 Nov 2026 10:00:00 +0100\r\nMessage-ID: <devis@ailleurs.test>\r\n\r\nBonjour.\r\n";
    let reply = client.data(message).await;
    assert!(reply.starts_with("250 "), "{reply}");
    let forwards = forward_submissions(&out, "forward").await;
    assert_eq!(forwards.len(), 1);
    let flagged: bool = out
        .bench
        .value(&format!(
            "RETURN (SELECT VALUE require_tls FROM ONLY {});",
            forwards[0]
        ))
        .await;
    assert!(flagged, "le transfert garde REQUIRETLS (RFC 8689 §4.1)");
    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["requiretls_accepted"], 1);
    assert_eq!(snapshot["requiretls_refused"], 1);
}
