// SPDX-License-Identifier: AGPL-3.0-only

//! DANE pour SMTP à l'envoi (sous-lot 7e, plan §9.3 et §15.2) : faux résolveur qui pose `AD`
//! (zones signées choisies par l'essai), faux MX du banc d'envoi et TLS d'essai qui accepte ou
//! refuse la vérification `Dane` à la demande. TLSA DANE-EE et DANE-TA utilisables : `STARTTLS`
//! exigé et vérification par les TLSA, refus sans repli ; zone non signée : opportuniste ;
//! lecture validée en échec (réponse `Bogus`) : MX écarté (`dnssec-invalid`) ; TLSA tous
//! inutilisables : TLS exigé non authentifié (`tlsa-invalid`) ; DANE prioritaire sur MTA-STS ;
//! résolveur qui ne valide pas : DANE suspendu. La vérification réelle d'un certificat par ses
//! TLSA est essayée par `lyxal_crypto` et par l'hôte.

use async_trait::async_trait;
use lyxal_crypto::{TlsPeerInfo, TlsServerVerification};
use lyxal_mail::dns::{
    DnsResult, DnssecState, MailResolver, MxRecord, StaticRecordType, StaticResolver, TlsaData,
};
use lyxal_mail::models::{RecipientState, SubmissionRefParams};
use lyxal_mail::net::{BoxedStream, CertificateFailure, NetError};
use lyxal_mail::outbound::{OutboundDispatcher, TlsConnectorProvider};
use lyxal_mail::ReportLedger;
use lyxal_surreal::SurrealValue;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::mta_sts::{fetcher, PolicyServer, Reply};
use crate::outbound::{outbound, resolver, run, FakeMx, MxScript, Outbound, MESSAGE};

const MX: &str = "mx.ailleurs.test";
const TLSA_NAME: &str = "_25._tcp.mx.ailleurs.test";

/// Vérifications demandées au TLS d'essai.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seen {
    Opportunistic,
    WebPki,
    Dane,
}

/// TLS d'essai sans chiffrement : la vérification `Dane` réussit ou échoue (certificat non
/// reconnu) selon `refuse_dane` ; `WebPki` toujours refusée, opportuniste toujours acceptée.
struct DaneTls {
    refuse_dane: bool,
    seen: Arc<Mutex<Vec<Seen>>>,
}

#[async_trait]
impl TlsConnectorProvider for DaneTls {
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
        if seen == Seen::WebPki || (seen == Seen::Dane && self.refuse_dane) {
            return Err(NetError::TlsCertificate(CertificateFailure::NotTrusted));
        }
        Ok((
            stream,
            TlsPeerInfo {
                version: "TLSv1.3",
                cipher_suite: "TLS13_AES_128_GCM_SHA256",
                verified: seen == Seen::Dane,
                dane: None,
            },
        ))
    }
}

/// DANE-EE, clé publique, SHA-256.
fn ee() -> TlsaData {
    TlsaData {
        usage: 3,
        selector: 1,
        matching: 1,
        data: vec![0xab; 32],
    }
}

/// Résolveur du banc qui valide, avec le domaine, le MX et ses TLSA signés.
fn signed(records: &[TlsaData]) -> StaticResolver {
    let mut resolver = resolver(MX, &["ailleurs.test"]);
    resolver
        .set_tlsa(TLSA_NAME, records)
        .set_secure(&["ailleurs.test", MX, TLSA_NAME])
        .set_dnssec(DnssecState::Validating, None);
    resolver
}

/// Résolveur qui délègue au banc mais dont la lecture validée des MX est en panne.
struct BogusMx(StaticResolver);

#[async_trait]
impl MailResolver for BogusMx {
    async fn txt(&self, name: &str) -> DnsResult<String> {
        self.0.txt(name).await
    }
    async fn mx(&self, name: &str) -> DnsResult<MxRecord> {
        self.0.mx(name).await
    }
    async fn ipv4(&self, name: &str) -> DnsResult<Ipv4Addr> {
        self.0.ipv4(name).await
    }
    async fn ipv6(&self, name: &str) -> DnsResult<Ipv6Addr> {
        self.0.ipv6(name).await
    }
    async fn ptr(&self, ip: IpAddr) -> DnsResult<String> {
        self.0.ptr(ip).await
    }
    fn dnssec_state(&self) -> DnssecState {
        DnssecState::Validating
    }
}

struct Bench {
    out: Outbound,
    mx: FakeMx,
    ledger: ReportLedger,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Bench {
    async fn new() -> Self {
        Self {
            out: outbound().await,
            mx: FakeMx::start(MxScript {
                starttls: true,
                ..MxScript::default()
            })
            .await,
            ledger: ReportLedger::new(),
            seen: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn worker(
        &self,
        resolver: Arc<dyn MailResolver>,
        refuse_dane: bool,
        sts: Option<u16>,
    ) -> OutboundDispatcher {
        self.out.worker_with(
            &self.mx,
            resolver,
            Some(Arc::new(DaneTls {
                refuse_dane,
                seen: self.seen.clone(),
            })),
            sts.map(|port| fetcher(port, &["ailleurs.test"])),
            Some(self.ledger.clone()),
        )
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    /// Politique et vérification notées pour le premier destinataire.
    async fn tls_noted(&self, submission: &str) -> (Option<String>, Option<bool>) {
        let tls = self
            .out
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
            .and_then(|result| result.tls);
        (
            tls.as_ref().and_then(|tls| tls.policy.clone()),
            tls.map(|tls| tls.verified),
        )
    }

    /// Comptes des rapports TLS en base : (type de politique, résultat, identifiant, nombre).
    async fn tallies(&self) -> Vec<(String, String, Option<String>, i64)> {
        #[derive(SurrealValue)]
        struct Row {
            policy_type: String,
            result: String,
            policy_id: Option<String>,
            count: i64,
        }
        self.ledger.flush(&self.out.bench.system).await.unwrap();
        self.out
            .bench
            .values::<Row>(
                "SELECT key.policy_type AS policy_type, key.result AS result, key.policy_id AS policy_id, count FROM mail_report_tally ORDER BY result",
            )
            .await
            .into_iter()
            .map(|row| (row.policy_type, row.result, row.policy_id, row.count))
            .collect()
    }
}

#[tokio::test]
async fn usable_tlsa_require_starttls_and_verify_the_certificate_by_dane() {
    let bench = Bench::new().await;
    let worker = bench.worker(Arc::new(signed(&[ee()])), false, None);
    let metrics = worker.metrics();
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(bench.seen(), vec![Seen::Dane]);
    assert_eq!(
        bench.tls_noted(&submission).await,
        (Some("tlsa".to_string()), Some(true))
    );
    let snapshot = metrics.snapshot();
    assert_eq!(snapshot["policy_connections.dane.success"], 1);
    assert_eq!(
        snapshot["dnssec_lookups.secure"], 2,
        "MX, puis MX et ses TLSA"
    );
    let tallies = bench.tallies().await;
    assert_eq!(tallies.len(), 1, "{tallies:?}");
    let (policy_type, result, id, count) = &tallies[0];
    assert_eq!(
        (policy_type.as_str(), result.as_str(), *count),
        ("tlsa", "success", 1)
    );
    assert_eq!(id.as_ref().map(String::len), Some(32));
}

#[tokio::test]
async fn a_dane_failure_holds_the_recipients_without_plain_fallback() {
    let bench = Bench::new().await;
    let worker = bench.worker(Arc::new(signed(&[ee()])), true, None);
    let metrics = worker.metrics();
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    let state = bench.out.wait_enhanced(&submission, "4.7.5").await;
    running.stop().await;
    assert!(
        matches!(state, RecipientState::Scheduled | RecipientState::Running),
        "échec temporaire : {state:?}"
    );
    let (text, _) = bench.out.last_text(&submission).await;
    assert_eq!(text.as_deref(), Some("DANE: no MX with valid TLS"));
    assert!(bench.mx.messages().is_empty(), "jamais de repli en clair");
    assert!(bench.seen().iter().all(|seen| *seen == Seen::Dane));
    let (connections, starttls) = {
        let log = bench.mx.log.lock().unwrap();
        (log.connections, log.starttls)
    };
    assert!(connections >= 1);
    assert_eq!(
        connections, starttls,
        "chaque connexion s'arrête à STARTTLS"
    );
    let snapshot = metrics.snapshot();
    assert!(snapshot["policy_connections.dane.failure"] >= 1);
    assert!(snapshot["dane_recipients_held"] >= 1);
    let tallies = bench.tallies().await;
    assert!(
        tallies
            .iter()
            .all(|(policy_type, result, id, _)| policy_type == "tlsa"
                && result == "certificate-not-trusted"
                && id.is_some()),
        "{tallies:?}"
    );
}

#[tokio::test]
async fn an_unsigned_zone_uses_opportunistic_tls() {
    let bench = Bench::new().await;
    let mut resolver = resolver(MX, &["ailleurs.test"]);
    // TLSA publiés dans une zone non signée : sans effet
    resolver
        .set_tlsa(TLSA_NAME, &[ee()])
        .set_dnssec(DnssecState::Validating, None);
    let worker = bench.worker(Arc::new(resolver), true, None);
    let metrics = worker.metrics();
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(bench.seen(), vec![Seen::Opportunistic]);
    assert_eq!(
        bench.tls_noted(&submission).await,
        (Some("none".to_string()), Some(false))
    );
    let snapshot = metrics.snapshot();
    assert_eq!(snapshot["dnssec_lookups.insecure"], 1);
    assert_eq!(snapshot["policy_connections.dane.success"], 0);
    let tallies = bench.tallies().await;
    assert_eq!(
        tallies,
        vec![(
            "no-policy-found".to_string(),
            "success".to_string(),
            None,
            1
        )]
    );
}

#[tokio::test]
async fn a_bogus_tlsa_answer_sets_the_mx_aside_as_dnssec_invalid() {
    let bench = Bench::new().await;
    let mut resolver = signed(&[ee()]);
    resolver.fail(StaticRecordType::Tlsa, TLSA_NAME);
    let worker = bench.worker(Arc::new(resolver), false, None);
    let metrics = worker.metrics();
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    bench.out.wait_enhanced(&submission, "4.7.5").await;
    running.stop().await;
    assert_eq!(bench.mx.log.lock().unwrap().connections, 0, "MX écarté");
    let snapshot = metrics.snapshot();
    assert!(snapshot["dnssec_lookups.failed"] >= 1);
    assert!(snapshot["tls_failures.dnssec-invalid"] >= 1);
    let tallies = bench.tallies().await;
    assert!(
        tallies
            .iter()
            .all(|(policy_type, result, id, _)| policy_type == "tlsa"
                && result == "dnssec-invalid"
                && id.is_none()),
        "{tallies:?}"
    );
}

#[tokio::test]
async fn a_failed_validated_mx_lookup_postpones_the_delivery() {
    let bench = Bench::new().await;
    let worker = bench.worker(
        Arc::new(BogusMx(resolver(MX, &["ailleurs.test"]))),
        false,
        None,
    );
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    let state = bench.out.wait_enhanced(&submission, "4.4.3").await;
    running.stop().await;
    assert!(matches!(
        state,
        RecipientState::Scheduled | RecipientState::Running
    ));
    let (text, _) = bench.out.last_text(&submission).await;
    assert_eq!(text.as_deref(), Some("DANE: DNSSEC lookup failed"));
    assert_eq!(bench.mx.log.lock().unwrap().connections, 0);
    let tallies = bench.tallies().await;
    assert!(
        tallies
            .iter()
            .all(|(policy_type, result, _, _)| policy_type == "tlsa" && result == "dnssec-invalid"),
        "{tallies:?}"
    );
}

#[tokio::test]
async fn unusable_tlsa_require_encrypted_but_unauthenticated_tls() {
    let bench = Bench::new().await;
    // PKIX-EE (usage 1) : inutilisable pour SMTP (RFC 7672 §3.1.3)
    let pkix = TlsaData { usage: 1, ..ee() };
    let worker = bench.worker(Arc::new(signed(&[pkix])), true, None);
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(bench.seen(), vec![Seen::Opportunistic]);
    assert_eq!(
        bench.tls_noted(&submission).await,
        (Some("tlsa".to_string()), Some(false))
    );
    let tallies = bench.tallies().await;
    assert_eq!(tallies.len(), 1, "{tallies:?}");
    assert_eq!(
        (tallies[0].0.as_str(), tallies[0].1.as_str()),
        ("tlsa", "tlsa-invalid")
    );
}

#[tokio::test]
async fn unusable_tlsa_never_fall_back_to_plain_text() {
    let bench = Bench::new().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let pkix = TlsaData { usage: 0, ..ee() };
    let worker = bench.out.worker_with(
        &mx,
        Arc::new(signed(&[pkix])),
        Some(Arc::new(DaneTls {
            refuse_dane: false,
            seen: bench.seen.clone(),
        })),
        None,
        Some(bench.ledger.clone()),
    );
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    bench.out.wait_enhanced(&submission, "4.7.5").await;
    running.stop().await;
    assert!(mx.messages().is_empty(), "jamais en clair");
    let tallies = bench.tallies().await;
    assert!(
        tallies
            .iter()
            .all(|(policy_type, result, _, _)| policy_type == "tlsa"
                && result == "starttls-not-supported"),
        "{tallies:?}"
    );
}

#[tokio::test]
async fn dane_takes_precedence_over_an_enforced_mta_sts_policy() {
    let bench = Bench::new().await;
    // Politique enforce dont le motif exclut le MX : DANE le retient (RFC 8461 §2)
    let server = PolicyServer::start(Reply::policy("enforce", "mx.autre.test")).await;
    let mut resolver = signed(&[ee()]);
    resolver.set_txt("_mta-sts.ailleurs.test", &["v=STSv1; id=p1;"]);
    let worker = bench.worker(Arc::new(resolver), false, Some(server.port));
    let metrics = worker.metrics();
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(bench.seen(), vec![Seen::Dane], "jamais WebPki sous DANE");
    assert_eq!(
        bench.tls_noted(&submission).await,
        (Some("tlsa".to_string()), Some(true))
    );
    let snapshot = metrics.snapshot();
    assert_eq!(snapshot["policy_connections.dane.success"], 1);
    assert_eq!(snapshot["policy_connections.sts_enforce.success"], 0);
    let tallies = bench.tallies().await;
    assert_eq!(tallies.len(), 1, "{tallies:?}");
    assert_eq!(tallies[0].0, "tlsa");
}

#[tokio::test]
async fn a_resolver_that_does_not_validate_suspends_dane() {
    let bench = Bench::new().await;
    let mut resolver = signed(&[ee()]);
    resolver.set_dnssec(DnssecState::NotValidating, None);
    let worker = bench.worker(Arc::new(resolver), true, None);
    let metrics = worker.metrics();
    let submission = bench
        .out
        .module_send(&["paul@ailleurs.test"], MESSAGE)
        .await;
    let running = run(worker);
    let states = bench.out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(bench.seen(), vec![Seen::Opportunistic]);
    let snapshot = metrics.snapshot();
    assert_eq!(snapshot["dane_suspended"], 1);
    assert_eq!(snapshot["dnssec_lookups.secure"], 0);
}
