// SPDX-License-Identifier: AGPL-3.0-only

//! Worker d'envoi de bout en bout (sous-lot 6d) contre un **faux MX** : serveur SMTP d'essai
//! scripté sur une vraie socket locale (réponses programmables par destinataire, `PIPELINING`,
//! `STARTTLS` par un TLS d'essai sans chiffrement : le vrai TLS est essayé par l'hôte, seul
//! détenteur de `tokio-rustls`). Signature DKIM vérifiée par notre propre vérificateur (lot 5),
//! refus temporaire puis nouvel essai, refus définitif et avis dans la boîte de l'expéditeur,
//! MX nul, arrêt brutal puis reprise sans perte, route locale entre deux organisations. Aucun
//! service réel : résolveur `StaticResolver`, base embarquée.

use async_trait::async_trait;
use bytes::Bytes;
use lyxal_crypto::{
    EncryptionKey, KeyId, ResolvedKey, SecretString, TlsPeerInfo, TlsServerVerification,
};
use lyxal_mail::auth::{DkimResult, DkimVerifier, EmbeddedSuffixList};
use lyxal_mail::dkim::{DkimKeyCache, DkimProvisioner};
use lyxal_mail::dns::{MailResolver, StaticResolver};
use lyxal_mail::models::{
    DkimPendingParams, DomainUpdateParams, DsnNotify, RecipientState, SubmissionBeginParams,
    SubmissionCommitParams, SubmissionOrigin, SubmissionRecipient, SubmissionRefParams,
};
use lyxal_mail::net::{BoxedStream, NetError};
use lyxal_mail::outbound::{
    OutboundConfig, OutboundDispatcher, OutboundServices, TlsConnectorProvider,
};
use lyxal_mail::tls_policy::PolicyFetcher;
use lyxal_mail::{DeliveryPipeline, MailStore, ReportLedger, MAIL_BUCKET};
use lyxal_runtime::worker::{CancellationToken, LyxalWorker, WorkerContext};
use lyxal_runtime::ModuleContext;
use lyxal_secrets::{MasterKeys, SecretsClient, SecretsStore};
use lyxal_storage::models::BucketCreateParams;
use lyxal_storage::PutRequest;
use lyxal_surreal::{RootCredentials, SurrealConnectOptions, SurrealPool, ToSql};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::IpAddr;
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{watch, Notify};
use tokio::task::JoinSet;

use crate::support::{bench, bench_with, install, token, Bench};

// ------------------------------------------------------------------------------------------
// Faux MX
// ------------------------------------------------------------------------------------------

/// Réponse programmée du faux MX à un `RCPT TO` (par partie locale du destinataire).
#[derive(Clone)]
pub(crate) enum RcptRule {
    Accept,
    /// Refus temporaire `n` fois, puis accepté.
    TempFail(u32),
    Reject,
}

/// Comportement du faux MX.
#[derive(Clone)]
pub(crate) struct MxScript {
    pub(crate) pipelining: bool,
    pub(crate) starttls: bool,
    pub(crate) dsn: bool,
    pub(crate) rules: HashMap<String, RcptRule>,
    /// Ne répond jamais à la fin des données (arrêt brutal pendant l'envoi).
    pub(crate) hang_on_data: bool,
    /// Message reçu, réponse retenue jusqu'à ce signal.
    pub(crate) hold_reply: Option<Arc<Notify>>,
    /// Annonce `REQUIRETLS` après `STARTTLS` (sous-lot 7f).
    pub(crate) requiretls: bool,
}

impl Default for MxScript {
    fn default() -> Self {
        Self {
            pipelining: true,
            starttls: false,
            dsn: false,
            rules: HashMap::new(),
            hang_on_data: false,
            hold_reply: None,
            requiretls: false,
        }
    }
}

/// Ce que le faux MX a reçu.
#[derive(Default)]
pub(crate) struct MxLog {
    /// Messages reçus : (expéditeur, destinataires, octets après bourrage retiré).
    pub(crate) messages: Vec<(String, Vec<String>, Vec<u8>)>,
    /// Lots de commandes reçus en une lecture contenant `MAIL`, `RCPT` et `DATA`.
    pipelined_batches: usize,
    pub(crate) starttls: usize,
    pub(crate) connections: usize,
    /// Commandes `MAIL FROM` reçues, entières.
    pub(crate) mail_commands: Vec<String>,
    temp_counts: HashMap<String, u32>,
}

pub(crate) struct FakeMx {
    pub(crate) port: u16,
    pub(crate) log: Arc<Mutex<MxLog>>,
    pub(crate) script: Arc<Mutex<MxScript>>,
    _tasks: JoinSet<()>,
}

impl FakeMx {
    pub(crate) async fn start(script: MxScript) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let log = Arc::new(Mutex::new(MxLog::default()));
        let script = Arc::new(Mutex::new(script));
        let mut tasks = JoinSet::new();
        let (l, s) = (log.clone(), script.clone());
        tasks.spawn(async move {
            let mut sessions = JoinSet::new();
            while let Ok((stream, _)) = listener.accept().await {
                let (l, s) = (l.clone(), s.clone());
                sessions.spawn(async move { session(stream, l, s).await });
            }
        });
        Self {
            port,
            log,
            script,
            _tasks: tasks,
        }
    }

    pub(crate) fn messages(&self) -> Vec<(String, Vec<String>, Vec<u8>)> {
        self.log.lock().unwrap().messages.clone()
    }
}

async fn session(
    mut stream: tokio::net::TcpStream,
    log: Arc<Mutex<MxLog>>,
    script: Arc<Mutex<MxScript>>,
) {
    log.lock().unwrap().connections += 1;
    let _ = stream
        .write_all(b"220 mx.ailleurs.test ESMTP faux\r\n")
        .await;
    let mut buffer: Vec<u8> = Vec::new();
    let mut from = String::new();
    let mut recipients: Vec<String> = Vec::new();
    let mut data = false;
    let mut secured = false;
    let mut message: Vec<u8> = Vec::new();
    loop {
        let mut chunk = [0u8; 16 * 1024];
        let read = match stream.read(&mut chunk).await {
            Ok(0) | Err(_) => return,
            Ok(read) => read,
        };
        buffer.extend_from_slice(&chunk[..read]);
        if !data {
            let text = String::from_utf8_lossy(&buffer).to_string();
            if text.contains("MAIL FROM") && text.contains("RCPT TO") && text.contains("DATA\r\n") {
                log.lock().unwrap().pipelined_batches += 1;
            }
        }
        let mut replies = String::new();
        loop {
            if data {
                if let Some(end) = find(&buffer, b"\r\n.\r\n") {
                    message.extend_from_slice(&buffer[..end + 2]);
                    buffer.drain(..end + 5);
                    data = false;
                    let hang = script.lock().unwrap().hang_on_data;
                    if hang {
                        tokio::time::sleep(Duration::from_secs(3600)).await;
                        return;
                    }
                    let unstuffed = unstuff(&message);
                    log.lock().unwrap().messages.push((
                        from.clone(),
                        recipients.clone(),
                        unstuffed,
                    ));
                    message.clear();
                    let held = script.lock().unwrap().hold_reply.clone();
                    if let Some(held) = held {
                        held.notified().await;
                    }
                    replies.push_str("250 2.0.0 queued\r\n");
                    continue;
                }
                break;
            }
            let Some(end) = find(&buffer, b"\r\n") else {
                break;
            };
            let line = String::from_utf8_lossy(&buffer[..end]).to_string();
            buffer.drain(..end + 2);
            let upper = line.to_ascii_uppercase();
            let s = script.lock().unwrap().clone();
            if upper.starts_with("EHLO") {
                replies.push_str("250-mx.ailleurs.test\r\n");
                if s.pipelining {
                    replies.push_str("250-PIPELINING\r\n");
                }
                if s.starttls {
                    replies.push_str("250-STARTTLS\r\n");
                }
                if s.dsn {
                    replies.push_str("250-DSN\r\n");
                }
                if s.requiretls && secured {
                    replies.push_str("250-REQUIRETLS\r\n");
                }
                replies
                    .push_str("250-8BITMIME\r\n250-SIZE 10000000\r\n250 ENHANCEDSTATUSCODES\r\n");
            } else if upper.starts_with("STARTTLS") {
                log.lock().unwrap().starttls += 1;
                secured = true;
                replies.push_str("220 2.0.0 go ahead\r\n");
            } else if upper.starts_with("MAIL FROM:") {
                log.lock().unwrap().mail_commands.push(line.clone());
                from = line[10..].split(' ').next().unwrap_or_default().to_string();
                recipients.clear();
                replies.push_str("250 2.1.0 ok\r\n");
            } else if upper.starts_with("RCPT TO:") {
                let address = line[8..]
                    .split(' ')
                    .next()
                    .unwrap_or_default()
                    .trim_matches(['<', '>'])
                    .to_string();
                let local = address.split('@').next().unwrap_or_default().to_string();
                match s.rules.get(&local).cloned().unwrap_or(RcptRule::Accept) {
                    RcptRule::Accept => {
                        recipients.push(address);
                        replies.push_str("250 2.1.5 ok\r\n");
                    }
                    RcptRule::Reject => replies.push_str("550 5.1.1 no such user\r\n"),
                    RcptRule::TempFail(times) => {
                        let mut guard = log.lock().unwrap();
                        let count = guard.temp_counts.entry(local).or_insert(0);
                        if *count < times {
                            *count += 1;
                            replies.push_str("450 4.2.0 try again later\r\n");
                        } else {
                            recipients.push(address);
                            replies.push_str("250 2.1.5 ok\r\n");
                        }
                    }
                }
            } else if upper.starts_with("DATA") {
                if recipients.is_empty() {
                    replies.push_str("554 5.5.1 no valid recipients\r\n");
                } else {
                    data = true;
                    replies.push_str("354 go\r\n");
                }
            } else if upper.starts_with("RSET") {
                recipients.clear();
                replies.push_str("250 2.0.0 ok\r\n");
            } else if upper.starts_with("QUIT") {
                let _ = stream.write_all(b"221 2.0.0 bye\r\n").await;
                return;
            } else {
                replies.push_str("500 5.5.1 unknown\r\n");
            }
        }
        if !replies.is_empty() && stream.write_all(replies.as_bytes()).await.is_err() {
            return;
        }
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Retire le bourrage du point (`..` en début de ligne).
fn unstuff(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut start = true;
    let mut index = 0;
    while index < data.len() {
        if start && data[index] == b'.' {
            index += 1;
        }
        let byte = data[index];
        out.push(byte);
        start = byte == b'\n';
        index += 1;
    }
    out
}

/// TLS d'essai : aucune poignée de main, flux rendu tel quel (le vrai TLS est essayé par
/// l'hôte) ; `fail` simule une poignée de main ratée.
struct TestTls {
    fail: bool,
}

#[async_trait]
impl TlsConnectorProvider for TestTls {
    async fn connect(
        &self,
        stream: BoxedStream,
        _server_name: &str,
        verification: TlsServerVerification,
        _timeout: Duration,
    ) -> Result<(BoxedStream, TlsPeerInfo), NetError> {
        if self.fail {
            return Err(NetError::TlsHandshake("essai".into()));
        }
        Ok((
            stream,
            TlsPeerInfo {
                version: "TLSv1.3",
                cipher_suite: "TLS13_AES_128_GCM_SHA256",
                verified: verification == TlsServerVerification::WebPki,
                dane: None,
            },
        ))
    }
}

// ------------------------------------------------------------------------------------------
// Banc de l'envoi
// ------------------------------------------------------------------------------------------

pub(crate) const MESSAGE: &str = "From: Alpha <noreply@alpha.test>\r\n\
To: <paul@ailleurs.test>\r\n\
Subject: =?utf-8?q?Devis_n=C2=B0_42?=\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Bonjour,\r\n\
.ligne qui commence par un point\r\n\
\r\n\
Cordialement.\r\n";

fn master() -> MasterKeys {
    MasterKeys::from_keys(
        ResolvedKey::new(
            KeyId::parse("vault-dkim").unwrap(),
            Arc::new(EncryptionKey::generate().unwrap()),
        ),
        None,
    )
    .unwrap()
}

pub(crate) struct Outbound {
    pub(crate) bench: Bench,
    pub(crate) domain: String,
    pub(crate) bucket: String,
    secrets: SecretsClient,
    keys: Arc<DkimKeyCache>,
    /// Anti-spam de la chaîne de remise du worker, s'il est actif.
    pub(crate) spam: Option<lyxal_mail::SpamEngine>,
    /// Filtres et réponses d'absence de la route locale du worker.
    pub(crate) sieve: Option<lyxal_mail::SieveEngine>,
}

pub(crate) async fn outbound() -> Outbound {
    outbound_on(bench().await).await
}

pub(crate) async fn outbound_on(bench: Bench) -> Outbound {
    let domain = bench.domain("alpha").await;
    bench
        .system
        .domain_update(DomainUpdateParams {
            domain: domain.clone(),
            state: None,
            subaddress_separator: None,
            catch_all: None,
            postmaster: None,
            module_senders: Some(vec!["noreply".into()]),
            backscatter_protection: None,
            dmarc_report_local: None,
            tls_report_local: None,
            mta_sts: None,
            clear: Vec::new(),
        })
        .await
        .unwrap();
    let bucket = mail_bucket(&bench, "alpha").await;
    let secrets = SecretsClient::new(
        SecretsStore::new(bench.client.clone()),
        Some(master()),
        lyxal_mail::MODULE_ID,
    );
    Outbound {
        bench,
        domain,
        bucket,
        secrets,
        keys: Arc::new(DkimKeyCache::new()),
        spam: None,
        sieve: None,
    }
}

async fn mail_bucket(bench: &Bench, organization: &str) -> String {
    let mut params = BucketCreateParams::named(
        Some(format!("auth_organization:{organization}")),
        MAIL_BUCKET,
    );
    params.encrypted = true;
    params.emit_events = false;
    bench
        .storage_store
        .bucket_create(params)
        .await
        .unwrap()
        .id
        .to_sql()
}

pub(crate) fn resolver(port_host: &str, domains: &[&str]) -> StaticResolver {
    let mut resolver = StaticResolver::new();
    for domain in domains {
        resolver
            .set_mx(domain, &[(10, port_host)])
            .set_ips(port_host, &["127.0.0.1".parse::<IpAddr>().unwrap()]);
    }
    resolver.set_mx("nul.test", &[(0, ".")]);
    resolver
}

impl Outbound {
    pub(crate) fn worker(
        &self,
        mx: &FakeMx,
        resolver: Arc<dyn MailResolver>,
        tls: Option<Arc<dyn TlsConnectorProvider>>,
    ) -> OutboundDispatcher {
        self.worker_with(mx, resolver, tls, None, None)
    }

    /// Worker avec MTA-STS (lecteur de politique) et registre des rapports TLS.
    pub(crate) fn worker_with(
        &self,
        mx: &FakeMx,
        resolver: Arc<dyn MailResolver>,
        tls: Option<Arc<dyn TlsConnectorProvider>>,
        sts_fetcher: Option<Arc<dyn PolicyFetcher>>,
        ledger: Option<ReportLedger>,
    ) -> OutboundDispatcher {
        let mut config = OutboundConfig::new("mx.lyxal.test", "lyxal.test", "n1");
        config.smtp_port = mx.port;
        config.allow_private_networks = true;
        config.timeouts.data_end = Duration::from_secs(5);
        config.drain_timeout = Duration::from_secs(1);
        config.lease = Duration::from_secs(60);
        let mut pipeline = DeliveryPipeline::new(self.bench.ingest.clone());
        if let Some(engine) = &self.spam {
            pipeline = pipeline.with_spam(engine.clone());
        }
        if let Some(engine) = &self.sieve {
            pipeline = pipeline.with_sieve(engine.clone());
        }
        OutboundDispatcher::new(
            config,
            OutboundServices {
                store: self.bench.system.clone(),
                storage: self.bench.storage.clone(),
                resolver,
                tls,
                secrets: Some(self.secrets.clone()),
                pipeline,
                organizational: Arc::new(EmbeddedSuffixList),
                keys: self.keys.clone(),
                sts_fetcher,
                ledger,
            },
        )
        .unwrap()
    }

    /// Envoi d'un module (contrat public), clos : identifiant.
    pub(crate) async fn module_send(&self, recipients: &[&str], raw: &str) -> String {
        self.send(
            &self.bench.system,
            SubmissionOrigin::Module,
            "noreply@alpha.test",
            recipients,
            raw,
        )
        .await
    }

    pub(crate) async fn send(
        &self,
        caller: &MailStore,
        origin: SubmissionOrigin,
        from: &str,
        recipients: &[&str],
        raw: &str,
    ) -> String {
        self.send_params(caller, Self::params(origin, from, recipients, raw), raw)
            .await
    }

    /// Paramètres d'un envoi ordinaire de `from` (sans avis ni exigence TLS).
    pub(crate) fn params(
        origin: SubmissionOrigin,
        from: &str,
        recipients: &[&str],
        raw: &str,
    ) -> SubmissionBeginParams {
        SubmissionBeginParams {
            origin: Some(origin),
            from: from.to_string(),
            header_from: vec![from.to_string()],
            recipients: recipients
                .iter()
                .map(|address| SubmissionRecipient {
                    address: address.to_string(),
                    notify: None,
                    orcpt: None,
                })
                .collect(),
            size: raw.len() as i64,
            smtputf8: None,
            eight_bit: None,
            dsn: None,
            client_reference: (origin == SubmissionOrigin::Module).then(|| "job_42".to_string()),
            return_token: None,
            prefix: None,
            forward: None,
            tenant: None,
            identity: None,
            account: None,
            idempotency_key: None,
            require_tls: None,
            tls_required_no: None,
            jmap: None,
        }
    }

    /// Envoi ouvert par `caller` avec `params`, fichier écrit, clos : identifiant.
    pub(crate) async fn send_params(
        &self,
        caller: &MailStore,
        params: SubmissionBeginParams,
        raw: &str,
    ) -> String {
        let reserved = caller.submission_begin(params).await.expect("dépôt ouvert");
        let content = futures::stream::iter([Ok::<Bytes, Infallible>(Bytes::copy_from_slice(
            raw.as_bytes(),
        ))]);
        let object = self
            .bench
            .storage
            .put(
                PutRequest {
                    bucket: self.bucket.clone(),
                    key: reserved.key.clone(),
                    filename: "message.eml".into(),
                    content_type: Some("message/rfc822".into()),
                    size: Some(raw.len() as u64),
                },
                content,
            )
            .await
            .expect("fichier écrit")
            .id
            .to_sql();
        self.bench
            .system
            .submission_commit(SubmissionCommitParams {
                submission: reserved.submission.to_sql(),
                object,
                if_state: None,
            })
            .await
            .expect("mise en file");
        reserved.submission.to_sql()
    }

    pub(crate) async fn states(
        &self,
        submission: &str,
    ) -> Vec<(String, RecipientState, Option<String>)> {
        self.bench
            .system
            .submission_get(SubmissionRefParams {
                submission: submission.to_string(),
            })
            .await
            .unwrap()
            .recipients
            .into_iter()
            .map(|r| (r.address, r.state, r.last_result.and_then(|l| l.enhanced)))
            .collect()
    }

    /// Attend que tous les destinataires de l'envoi soient dans un état final.
    pub(crate) async fn wait_final(
        &self,
        submission: &str,
    ) -> Vec<(String, RecipientState, Option<String>)> {
        self.wait_final_for(submission, 300).await
    }

    async fn wait_final_for(
        &self,
        submission: &str,
        rounds: u32,
    ) -> Vec<(String, RecipientState, Option<String>)> {
        for _ in 0..rounds {
            let states = self.states(submission).await;
            if states.iter().all(|(_, state, _)| {
                !matches!(state, RecipientState::Scheduled | RecipientState::Running)
            }) {
                return states;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("envoi non fini : {:?}", self.states(submission).await);
    }

    /// Clés DKIM créées puis activées (enregistrements publiés dans le résolveur rendu).
    pub(crate) async fn provision(&self, mut resolver: StaticResolver) -> StaticResolver {
        let empty: Arc<dyn MailResolver> = Arc::new(StaticResolver::new());
        let provisioner = DkimProvisioner::new(
            self.bench.system.clone(),
            SecretsStore::new(self.bench.client.clone()),
            self.secrets.clone(),
            empty,
            100,
        );
        let created = provisioner.run().await.expect("clés créées");
        assert_eq!(created.created % 2, 0, "RSA et Ed25519 par domaine");
        assert!(created.created >= 2);
        let pending = self
            .bench
            .system
            .dkim_pending(DkimPendingParams { limit: None })
            .await
            .unwrap();
        assert!(pending.missing.is_empty());
        for key in &pending.pending {
            let k = if key.selector.ends_with('r') {
                "rsa"
            } else {
                "ed25519"
            };
            resolver.set_txt(
                &format!("{}._domainkey.{}", key.selector, key.name),
                &[&format!("v=DKIM1; k={k}; p={}", key.public_key)],
            );
        }
        let published: Arc<dyn MailResolver> = Arc::new(clone_resolver(&pending.pending));
        let activated = DkimProvisioner::new(
            self.bench.system.clone(),
            SecretsStore::new(self.bench.client.clone()),
            self.secrets.clone(),
            published,
            100,
        )
        .run()
        .await
        .unwrap();
        assert_eq!(activated.activated, created.created);
        resolver
    }
}

fn clone_resolver(keys: &[lyxal_mail::models::DkimPendingKey]) -> StaticResolver {
    let mut resolver = StaticResolver::new();
    for key in keys {
        let k = if key.selector.ends_with('r') {
            "rsa"
        } else {
            "ed25519"
        };
        resolver.set_txt(
            &format!("{}._domainkey.{}", key.selector, key.name),
            &[&format!("v=DKIM1; k={k}; p={}", key.public_key)],
        );
    }
    resolver
}

pub(crate) struct Running {
    cancel: CancellationToken,
    tasks: JoinSet<Result<(), lyxal_runtime::RuntimeError>>,
}

pub(crate) fn run(worker: OutboundDispatcher) -> Running {
    let cancel = CancellationToken::new();
    let descriptor = worker.descriptor().clone();
    let ctx = WorkerContext::new(
        descriptor.module_id.clone(),
        descriptor.id.clone(),
        ModuleContext::new(lyxal_mail::MODULE_ID),
        cancel.child_token(),
    );
    let mut tasks = JoinSet::new();
    tasks.spawn(async move { worker.run(ctx).await });
    Running { cancel, tasks }
}

impl Running {
    pub(crate) async fn stop(mut self) {
        self.cancel.cancel();
        while let Some(result) = self.tasks.join_next().await {
            result.unwrap().unwrap();
        }
    }

    /// Arrêt brutal : la tâche est abandonnée sans rien écrire ni rendre.
    async fn kill(mut self) {
        self.tasks.abort_all();
        while self.tasks.join_next().await.is_some() {}
    }
}

// ------------------------------------------------------------------------------------------
// Essais
// ------------------------------------------------------------------------------------------

#[tokio::test]
async fn a_signed_message_is_delivered_to_the_fake_mx_with_pipelining() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver = out
        .provision(resolver("mx.ailleurs.test", &["ailleurs.test"]))
        .await;
    let resolver: Arc<dyn MailResolver> = Arc::new(resolver);
    let submission = out
        .module_send(&["paul@ailleurs.test", "anne@ailleurs.test"], MESSAGE)
        .await;
    let running = run(out.worker(&mx, resolver.clone(), None));
    let states = out.wait_final(&submission).await;
    running.stop().await;
    assert!(
        states
            .iter()
            .all(|(_, state, _)| *state == RecipientState::Delivered),
        "{states:?}"
    );

    let messages = mx.messages();
    assert_eq!(
        messages.len(),
        1,
        "une transaction pour les deux destinataires du domaine"
    );
    let (from, recipients, bytes) = &messages[0];
    assert!(
        from.starts_with("<rp=") && from.ends_with("@alpha.test>"),
        "adresse de retour à jeton"
    );
    assert_eq!(recipients.len(), 2);
    assert!(
        mx.log.lock().unwrap().pipelined_batches >= 1,
        "MAIL, RCPT et DATA en une écriture"
    );
    let text = String::from_utf8_lossy(bytes);
    assert_eq!(text.matches("DKIM-Signature:").count(), 2, "RSA et Ed25519");
    assert!(
        text.ends_with(MESSAGE),
        "fichier transmis à l'identique, point du corps rendu"
    );
    assert!(text.contains("Message-ID: <"), "Message-ID ajouté");
    assert!(text.contains("Date: "), "Date ajoutée");

    // Notre propre vérificateur (lot 5) : les deux signatures passent
    let outputs = DkimVerifier::new(resolver.as_ref()).verify(bytes).await;
    assert_eq!(outputs.len(), 2);
    assert!(
        outputs.iter().all(|o| o.result == DkimResult::Pass),
        "{outputs:?}"
    );
    // Un en-tête sur-signé ajouté en chemin casse la signature
    let mut tampered = b"Subject: autre\r\n".to_vec();
    tampered.extend_from_slice(bytes);
    let outputs = DkimVerifier::new(resolver.as_ref()).verify(&tampered).await;
    assert!(
        outputs.iter().all(|o| o.result == DkimResult::Fail),
        "{outputs:?}"
    );
}

#[tokio::test]
async fn starttls_is_used_when_offered_and_a_failed_handshake_falls_back_to_plain() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript {
        starttls: true,
        pipelining: false,
        ..MxScript::default()
    })
    .await;
    let resolver: Arc<dyn MailResolver> =
        Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let first = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(out.worker(
        &mx,
        resolver.clone(),
        Some(Arc::new(TestTls { fail: false })),
    ));
    out.wait_final(&first).await;
    running.stop().await;
    assert_eq!(mx.log.lock().unwrap().starttls, 1);
    assert_eq!(
        mx.log.lock().unwrap().pipelined_batches,
        0,
        "sans PIPELINING : une commande à la fois"
    );
    let tls = out
        .bench
        .system
        .submission_get(SubmissionRefParams {
            submission: first.clone(),
        })
        .await
        .unwrap()
        .recipients[0]
        .last_result
        .clone()
        .and_then(|r| r.tls)
        .expect("TLS noté");
    assert_eq!(
        (tls.version.as_deref(), tls.verified),
        (Some("TLSv1.3"), false)
    );

    // Poignée de main ratée : une reconnexion en clair au même hôte
    let second = out.module_send(&["anne@ailleurs.test"], MESSAGE).await;
    let worker = out.worker(&mx, resolver, Some(Arc::new(TestTls { fail: true })));
    let metrics = worker.metrics();
    let running = run(worker);
    let states = out.wait_final(&second).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(metrics.snapshot()["tls_fallbacks"], 1);
    assert_eq!(mx.messages().len(), 2);
}

#[tokio::test]
async fn temporary_refusal_is_retried_and_permanent_refusal_deposits_a_dsn_in_the_sender_inbox() {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let out = outbound().await;
    let jean = out.bench.person("jean", "alpha", &out.domain).await;
    let user = out.bench.client.clone();
    user.authenticate(token(
        "auth_session:jean",
        &["mail.mailbox.access", "mail.send"],
    ))
    .await
    .unwrap();
    let jean_sends = MailStore::new(user);
    let mut rules = HashMap::new();
    rules.insert("lent".to_string(), RcptRule::TempFail(1));
    rules.insert("absent".to_string(), RcptRule::Reject);
    let mx = FakeMx::start(MxScript {
        rules,
        ..MxScript::default()
    })
    .await;
    let resolver: Arc<dyn MailResolver> =
        Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let raw = MESSAGE.replace("noreply@alpha.test", "jean@alpha.test");
    let submission = out
        .send(
            &jean_sends,
            SubmissionOrigin::Submission,
            "jean@alpha.test",
            &["lent@ailleurs.test", "absent@ailleurs.test"],
            &raw,
        )
        .await;
    let worker = out.worker(&mx, resolver, None);
    let waker = worker.waker();
    let running = run(worker);
    // Premier passage : refus temporaire de lent, refus définitif d'absent
    for _ in 0..100 {
        let states = out.states(&submission).await;
        if states.iter().any(|(_, s, _)| *s == RecipientState::Failed)
            && states
                .iter()
                .any(|(_, s, _)| *s == RecipientState::Scheduled)
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let states = out.states(&submission).await;
    assert_eq!(states[1].1, RecipientState::Failed);
    assert_eq!(states[1].2.as_deref(), Some("5.1.1"));
    // Échéance du nouvel essai avancée (5 min en vrai), puis réveil
    out.bench
        .run(&format!(
            "UPDATE mail_queue_recipient SET next_attempt_at = time::now() WHERE submission = {submission} AND state = 'scheduled';"
        ))
        .await;
    waker.notify_one();
    let states = out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);

    // Avis de non-remise dans la boîte de réception de jean, jamais sur Internet
    assert!(mx.messages().iter().all(|(from, _, _)| from != "<>"));
    let rows: Vec<lyxal_surreal::Value> = out
        .bench
        .values(&format!(
            "SELECT VALUE id FROM mail_message WHERE mailbox = {};",
            jean.inbox
        ))
        .await;
    assert_eq!(rows.len(), 1, "un avis pour l'échec définitif");
    let opened = out
        .bench
        .content
        .read(&out.bench.system, &rows[0].to_sql(), None)
        .await
        .unwrap();
    let parsed =
        lyxal_mail_proto::mime::parse(&opened, &lyxal_mail_proto::mime::MimeLimits::default())
            .unwrap();
    let report = lyxal_mail_proto::dsn::parse_dsn(&opened, &parsed).expect("avis lisible");
    assert_eq!(report.recipients.len(), 1);
    assert_eq!(
        report.recipients[0].final_recipient.address,
        "absent@ailleurs.test"
    );
    assert_eq!(report.recipients[0].status.to_string(), "5.1.1");
}

#[tokio::test]
async fn a_null_mx_fails_permanently_and_a_module_gets_no_dsn() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver: Arc<dyn MailResolver> = Arc::new(resolver("mx.ailleurs.test", &[]));
    let submission = out.module_send(&["x@nul.test"], MESSAGE).await;
    let running = run(out.worker(&mx, resolver, None));
    let states = out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Failed);
    assert_eq!(states[0].2.as_deref(), Some("5.1.10"));
    assert_eq!(mx.log.lock().unwrap().connections, 0);
}

#[tokio::test]
async fn a_crash_during_delivery_is_resumed_without_loss() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript {
        hang_on_data: true,
        ..MxScript::default()
    })
    .await;
    let resolver: Arc<dyn MailResolver> =
        Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let submission = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let running = run(out.worker(&mx, resolver.clone(), None));
    // L'envoi est en cours (fin des données sans réponse) : arrêt brutal du nœud
    for _ in 0..100 {
        if out.states(&submission).await[0].1 == RecipientState::Running
            && mx.log.lock().unwrap().connections > 0
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    running.kill().await;
    assert_eq!(
        out.states(&submission).await[0].1,
        RecipientState::Running,
        "rien n'a été écrit"
    );
    // Le bail expire ; un autre nœud reprend le destinataire, sans essai compté
    out.bench
        .run(&format!("UPDATE mail_queue_recipient SET locked_until = time::now() - 1s WHERE submission = {submission};"))
        .await;
    mx.script.lock().unwrap().hang_on_data = false;
    let running = run(out.worker(&mx, resolver, None));
    let states = out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered, "aucune perte");
    assert_eq!(mx.messages().len(), 1);
}

/// Base en panne pour toute écriture de la file (erreur réessayable) : fonctions remplacées.
const DOWN: &str = "
    DEFINE FUNCTION OVERWRITE fn::mail_queue_complete($params: object) { RETURN fn::error_result('MAIL_CONTENT_UNAVAILABLE', 'fr', {}); };
    DEFINE FUNCTION OVERWRITE fn::mail_queue_release($params: object) { RETURN fn::error_result('MAIL_CONTENT_UNAVAILABLE', 'fr', {}); };";
/// Base revenue : fonctions du module.
const QUEUE: &str = include_str!("../../functions/mail_queue.surql");

async fn until(what: &str, ready: impl AsyncFn() -> bool) {
    for _ in 0..300 {
        if ready().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("{what} : attendu en vain");
}

/// Résultat refusé par la base : gardé en mémoire et réécrit, à son retour ou à l'arrêt propre ;
/// jamais rendu à la file.
#[tokio::test]
async fn a_known_result_is_kept_until_the_database_takes_it() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver: Arc<dyn MailResolver> =
        Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let to = ["paul@ailleurs.test", "anne@ailleurs.test"];
    let waiting = |metrics: Arc<lyxal_mail::outbound::OutboundMetrics>| async move {
        until("résultat en attente", async || metrics.waiting() == 1).await;
    };

    // Retour de la base, worker en marche
    out.bench.run(DOWN).await;
    let first = out.module_send(&to, MESSAGE).await;
    let worker = out.worker(&mx, resolver.clone(), None);
    let metrics = worker.metrics();
    let running = run(worker);
    waiting(metrics.clone()).await;
    out.bench.run(QUEUE).await;
    for (_, state, _) in out.wait_final(&first).await {
        assert_eq!(state, RecipientState::Delivered);
    }
    until("résultat écrit", async || metrics.waiting() == 0).await;

    // Retour de la base juste avant l'arrêt : écrit avant de finir, sans attendre la reprise
    out.bench.run(DOWN).await;
    let second = out.module_send(&to, MESSAGE).await;
    waiting(metrics.clone()).await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    out.bench.run(QUEUE).await;
    running.stop().await;
    assert_eq!(out.states(&second).await[0].1, RecipientState::Delivered);

    // Base toujours absente à l'arrêt : destinataires tenus jusqu'à la fin du bail, jamais rendus
    out.bench.run(DOWN).await;
    let third = out.module_send(&to, MESSAGE).await;
    let worker = out.worker(&mx, resolver, None);
    let metrics = worker.metrics();
    let running = run(worker);
    waiting(metrics).await;
    let release = DOWN.lines().last().unwrap();
    out.bench.run(&DOWN.replace(release, "")).await;
    running.stop().await;
    assert_eq!(out.states(&third).await[0].1, RecipientState::Running);
    assert_eq!(mx.messages().len(), 3, "une émission par message");
}

/// Un résultat refusé pour de bon n'arrête pas les autres : lot de 10 repris un par un, le
/// fautif écrit sous forme réduite ; refusé encore, il est mis de côté, son bail est tenu, la
/// file continue, et il est écrit dès que la base l'accepte.
#[tokio::test]
async fn a_refused_result_never_blocks_the_queue() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver: Arc<dyn MailResolver> =
        Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let to: Vec<String> = (0..10).map(|n| format!("p{n}@ailleurs.test")).collect();
    let to: Vec<&str> = to.iter().map(String::as_str).collect();
    let fields = "SELECT VALUE last_result.host FROM mail_queue_recipient WHERE submission =";
    let refuse = |when: &str| {
        format!("DEFINE FIELD OVERWRITE final_at ON TABLE mail_queue_recipient TYPE option<datetime> ASSERT $value IS NONE OR !({when});")
    };
    let states = |all: Vec<(String, RecipientState, Option<String>)>, wanted: RecipientState| {
        all.iter().filter(|(_, state, _)| *state == wanted).count()
    };

    // Refusé avec le nom du serveur, accepté sans lui
    out.bench
        .run(&refuse("rank = 4 AND last_result.host IS NOT NONE"))
        .await;
    let first = out.module_send(&to, MESSAGE).await;
    let worker = out.worker(&mx, resolver, None);
    let metrics = worker.metrics();
    let running = run(worker);
    let written = out.wait_final(&first).await;
    assert_eq!(states(written, RecipientState::Delivered), 10);
    let hosts: Vec<lyxal_surreal::Value> = out.bench.values(&format!("{fields} {first};")).await;
    assert_eq!(hosts.iter().filter(|host| host.is_none()).count(), 1);
    assert_eq!((metrics.waiting(), metrics.aside()), (0, 0));

    // Refus du serveur distant dont la base n'accepte pas le texte : échec écrit sans lui
    out.bench.run(&refuse("last_result.text IS NOT NONE")).await;
    let rules = HashMap::from([("nul".to_string(), RcptRule::Reject)]);
    mx.script.lock().unwrap().rules = rules;
    let failed = out.module_send(&["nul@ailleurs.test"], MESSAGE).await;
    assert_eq!(out.wait_final(&failed).await[0].1, RecipientState::Failed);
    assert_eq!((metrics.waiting(), metrics.aside()), (0, 0));

    // Refusé sous toutes ses formes
    out.bench.run(&refuse("rank = 4")).await;
    let second = out.module_send(&to, MESSAGE).await;
    until("résultat mis de côté", async || metrics.aside() == 1).await;
    until("neuf écrits", async || {
        states(out.states(&second).await, RecipientState::Delivered) == 9
    })
    .await;
    assert_eq!(
        states(out.states(&second).await, RecipientState::Running),
        1
    );
    let third = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    assert_eq!(out.wait_final(&third).await[0].1, RecipientState::Delivered);
    assert_eq!(metrics.snapshot()["results_refused"], 1);

    // Bail renouvelé (60 s, au tiers) puis résultat accepté : écrit, aucune nouvelle émission
    let until_lease =
        "SELECT VALUE locked_until FROM mail_queue_recipient WHERE state = 'running';";
    let lease: Vec<lyxal_surreal::Value> = out.bench.values(until_lease).await;
    until("bail renouvelé", async || {
        out.bench.values::<lyxal_surreal::Value>(until_lease).await != lease
    })
    .await;
    assert_eq!(metrics.aside(), 1, "encore refusé");
    out.bench.run(&refuse("false")).await;
    let written = out.wait_final(&second).await;
    assert_eq!(states(written, RecipientState::Delivered), 10);
    until("plus rien de côté", async || metrics.aside() == 0).await;
    running.stop().await;
    assert_eq!(mx.messages().len(), 3, "une émission par message");
}

/// Serveur SurrealDB réel joint par un relais que l'essai coupe et rouvre.
struct Severed {
    server: std::process::Child,
    direct: String,
    relayed: String,
    open: Arc<watch::Sender<bool>>,
    _relay: JoinSet<()>,
}

impl Drop for Severed {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

impl Severed {
    async fn start() -> Self {
        let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let direct = free.local_addr().unwrap().to_string();
        drop(free);
        let binary = std::env::var("LYXAL_SURREAL_BIN").unwrap_or_else(|_| "surreal".into());
        let server = std::process::Command::new(binary)
            .args(["start", "--log", "error", "--bind", &direct])
            .args(["--user", "root", "--pass", "essai", "memory"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("lancer `surreal` (LYXAL_SURREAL_BIN ou PATH)");
        until("serveur SurrealDB", async || {
            TcpStream::connect(&direct).await.is_ok()
        })
        .await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let relayed = listener.local_addr().unwrap().to_string();
        let open = Arc::new(watch::Sender::new(true));
        let (gate, target) = (open.clone(), direct.clone());
        let mut relay = JoinSet::new();
        relay.spawn(async move {
            let mut links = JoinSet::new();
            while let Ok((mut client, _)) = listener.accept().await {
                let (mut gate, target) = (gate.subscribe(), target.clone());
                links.spawn(async move {
                    if !*gate.borrow() {
                        return;
                    }
                    let mut server = TcpStream::connect(target).await.unwrap();
                    tokio::select! {
                        _ = tokio::io::copy_bidirectional(&mut client, &mut server) => {}
                        _ = gate.wait_for(|open| !open) => {}
                    }
                });
            }
        });
        Self {
            server,
            direct,
            relayed,
            open,
            _relay: relay,
        }
    }

    async fn connect(&self, address: &str) -> SurrealPool {
        SurrealPool::connect(
            &SurrealConnectOptions {
                endpoint: format!("ws://{address}"),
                credentials: Some(RootCredentials::new(
                    "root",
                    SecretString::new("essai".to_string()).unwrap(),
                )),
                namespace: "essais".into(),
                database: "coupure".into(),
                connect_timeout: Duration::from_secs(15),
            },
            NonZeroUsize::MIN,
        )
        .await
        .unwrap()
    }
}

/// Base coupée quand le serveur distant accepte le message, plus longtemps que le bail : rien
/// n'est réservé pendant la panne, le résultat est écrit au retour, une seule émission.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_database_cut_during_a_send_never_sends_it_twice() {
    let base = Severed::start().await;
    let direct = base.connect(&base.direct).await;
    install(direct.fixed().clone()).await;
    let mut out = outbound_on(bench_with(direct).await).await;
    let mx = FakeMx::start(MxScript::default()).await;
    let reply = Arc::new(Notify::new());
    mx.script.lock().unwrap().hold_reply = Some(reply.clone());
    let resolver: Arc<dyn MailResolver> =
        Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let relayed = MailStore::new(base.connect(&base.relayed).await);
    let system = std::mem::replace(&mut out.bench.system, relayed);
    let worker = out.worker(&mx, resolver, None);
    out.bench.system = system;

    let submission = out.module_send(&["paul@ailleurs.test"], MESSAGE).await;
    let metrics = worker.metrics();
    let running = run(worker);
    until("message reçu", async || mx.messages().len() == 1).await;
    base.open.send_replace(false);
    mx.script.lock().unwrap().hold_reply = None;
    reply.notify_one();
    until("résultat en attente", async || metrics.waiting() == 1).await;
    // Bail échu pendant la panne ; au-delà du tiers du bail (60 s), ce nœud ne réserve plus
    tokio::time::sleep(Duration::from_secs(22)).await;
    out.bench
        .run("UPDATE mail_queue_recipient SET locked_until = time::now() - 1s WHERE state = 'running';")
        .await;
    assert_eq!(out.states(&submission).await[0].1, RecipientState::Running);
    base.open.send_replace(true);
    let states = out.wait_final(&submission).await;
    assert_eq!(states[0].1, RecipientState::Delivered);

    // Le worker a repris : l'envoi suivant part
    let next = out.module_send(&["anne@ailleurs.test"], MESSAGE).await;
    assert_eq!(out.wait_final(&next).await[0].1, RecipientState::Delivered);
    running.stop().await;
    assert_eq!(mx.messages().len(), 2, "une émission par message");
    assert_eq!(metrics.waiting(), 0);
}

#[tokio::test]
async fn the_local_route_delivers_into_another_organisation_with_dkim_verified() {
    let out = outbound().await;
    let beta = out.bench.domain("beta").await;
    let marie = out.bench.person("marie", "beta", &beta).await;
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver = out.provision(StaticResolver::new()).await;
    let resolver: Arc<dyn MailResolver> = Arc::new(resolver);
    let submission = out.module_send(&["marie@beta.test"], MESSAGE).await;
    let running = run(out.worker(&mx, resolver, None));
    let states = out.wait_final(&submission).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(
        mx.log.lock().unwrap().connections,
        0,
        "aucune connexion réseau"
    );
    let reception: Vec<lyxal_surreal::Value> = out
        .bench
        .values(&format!(
            "SELECT VALUE reception.dkim FROM mail_message WHERE mailbox = {};",
            marie.inbox
        ))
        .await;
    assert_eq!(reception.len(), 1);
    assert_eq!(
        reception[0].to_sql(),
        "'pass'",
        "DKIM vérifié contre la clé enregistrée"
    );
}

#[tokio::test]
async fn notify_success_to_a_server_without_dsn_is_relayed() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let resolver: Arc<dyn MailResolver> =
        Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let reserved = out
        .bench
        .system
        .submission_begin(SubmissionBeginParams {
            origin: Some(SubmissionOrigin::Module),
            from: "noreply@alpha.test".into(),
            header_from: vec!["noreply@alpha.test".into()],
            recipients: vec![SubmissionRecipient {
                address: "paul@ailleurs.test".into(),
                notify: Some(vec![DsnNotify::Success]),
                orcpt: None,
            }],
            size: MESSAGE.len() as i64,
            smtputf8: None,
            eight_bit: None,
            dsn: None,
            client_reference: None,
            return_token: None,
            prefix: None,
            forward: None,
            tenant: None,
            identity: None,
            account: None,
            idempotency_key: None,
            require_tls: None,
            tls_required_no: None,
            jmap: None,
        })
        .await
        .unwrap();
    let content = futures::stream::iter([Ok::<Bytes, Infallible>(Bytes::from_static(
        MESSAGE.as_bytes(),
    ))]);
    let object = out
        .bench
        .storage
        .put(
            PutRequest {
                bucket: out.bucket.clone(),
                key: reserved.key.clone(),
                filename: "message.eml".into(),
                content_type: None,
                size: Some(MESSAGE.len() as u64),
            },
            content,
        )
        .await
        .unwrap()
        .id
        .to_sql();
    out.bench
        .system
        .submission_commit(SubmissionCommitParams {
            submission: reserved.submission.to_sql(),
            object,
            if_state: None,
        })
        .await
        .unwrap();
    let running = run(out.worker(&mx, resolver, None));
    let states = out.wait_final(&reserved.submission.to_sql()).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Relayed);
}

// ------------------------------------------------------------------------------------------
// Mesures (hors CI) :
// cargo test -p lyxal_mail --release --test it -- --ignored --nocapture --test-threads 1 outbound::measure
// ------------------------------------------------------------------------------------------

fn percentile(values: &mut [f64], p: f64) -> f64 {
    values.sort_by(|a, b| a.total_cmp(b));
    let index = ((values.len() as f64 - 1.0) * p).round() as usize;
    values[index.min(values.len() - 1)]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, hors CI"]
async fn measure_throughput_to_the_fake_mx() {
    let out = outbound().await;
    let mx = FakeMx::start(MxScript::default()).await;
    let domains: Vec<String> = (0..100).map(|i| format!("d{i}.test")).collect();
    let names: Vec<&str> = domains.iter().map(String::as_str).collect();
    let resolver: Arc<dyn MailResolver> = Arc::new(resolver("mx.ailleurs.test", &names));
    let body = format!("{MESSAGE}{}\r\n", "x".repeat(10 * 1024));
    let total = std::env::var("LYXAL_MEASURE_RECIPIENTS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(2_000);
    let mut submissions = Vec::new();
    for n in 0..total / 100 {
        let recipients: Vec<String> = (0..100).map(|i| format!("r{n}_{i}@d{i}.test")).collect();
        let refs: Vec<&str> = recipients.iter().map(String::as_str).collect();
        submissions.push(out.module_send(&refs, &body).await);
    }
    let started = std::time::Instant::now();
    let running = run(out.worker(&mx, resolver, None));
    for submission in &submissions {
        out.wait_final_for(submission, 36_000).await;
    }
    let seconds = started.elapsed().as_secs_f64();
    running.stop().await;
    let delivered = mx.messages().iter().map(|(_, r, _)| r.len()).sum::<usize>();
    println!(
        "envoi : {delivered} destinataires de 10 Kio vers 100 domaines en {seconds:.1} s, {:.0} par seconde (base embarquée, faux MX local)",
        delivered as f64 / seconds
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "mesure, hors CI"]
async fn measure_claim_in_a_large_queue() {
    let out = outbound().await;
    let pending = std::env::var("LYXAL_MEASURE_PENDING")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(10_000);
    for n in 0..pending / 100 {
        let recipients: Vec<String> = (0..100).map(|i| format!("p{n}_{i}@d{i}.test")).collect();
        let refs: Vec<&str> = recipients.iter().map(String::as_str).collect();
        out.module_send(&refs, MESSAGE).await;
        out.bench
            .run("UPDATE mail_queue_recipient SET next_attempt_at = time::now() + 1d WHERE state = 'scheduled' AND next_attempt_at < time::now() + 1h;")
            .await;
    }
    // Secondes vides laissées par le chargement retirées, comme par la maintenance
    for _ in 0..20 {
        out.bench
            .system
            .queue_purge(lyxal_mail::models::QueuePurgeParams { limit: Some(1_000) })
            .await
            .unwrap();
    }
    for n in 0..5 {
        let recipients: Vec<String> = (0..100).map(|i| format!("e{n}_{i}@e{i}.test")).collect();
        let refs: Vec<&str> = recipients.iter().map(String::as_str).collect();
        out.module_send(&refs, MESSAGE).await;
    }
    for limit in [50_i64, 500] {
        let mut times = Vec::new();
        for _ in 0..20 {
            let started = std::time::Instant::now();
            let claimed = out
                .bench
                .system
                .queue_claim(lyxal_mail::models::QueueClaimParams {
                    node: "mesure".into(),
                    limit: Some(limit),
                    lease_seconds: None,
                    exclude_domains: Vec::new(),
                })
                .await
                .unwrap();
            times.push(started.elapsed().as_secs_f64() * 1000.0);
            let recipients: Vec<String> =
                claimed.items.iter().map(|i| i.recipient.to_sql()).collect();
            if let Some(claim) = claimed.claim {
                out.bench
                    .system
                    .queue_release(lyxal_mail::models::QueueReleaseParams {
                        claim,
                        recipients,
                        not_before: None,
                    })
                    .await
                    .unwrap();
            }
        }
        println!(
            "réservation de {limit} parmi {pending} en attente : médiane {:.1} ms, p95 {:.1} ms (base embarquée)",
            percentile(&mut times.clone(), 0.5),
            percentile(&mut times, 0.95)
        );
    }
}
