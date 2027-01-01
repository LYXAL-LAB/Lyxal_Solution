// SPDX-License-Identifier: AGPL-3.0-only

//! Worker d'envoi `lyxal_mail:mail.outbound`, un par nœud (plan du lot 6, §5.3, §5.4, §6, §7,
//! §10 ; décisions E4, E7, E11).
//!
//! Boucle : réservation (`fn::mail_queue_claim`, lots de `claim_batch`, domaines saturés du
//! nœud écartés), préparation des envois qui ne le sont pas, regroupement par (envoi,
//! destination), un envoi par groupe dans le `JoinSet` du worker (aucune tâche hors de lui),
//! limites par nœud et par destination ; résultat écrit **après chaque transaction**
//! (`fn::mail_queue_complete`, `_fail`), avis dus produits ; bail renouvelé toutes les 2 minutes
//! pendant les envois longs. Réveil immédiat par [`OutboundDispatcher::waker`] (dépôt sur le
//! nœud), sinon lecture de la file toutes les secondes, toutes les 5 s après une lecture vide.
//!
//! Arrêt propre : plus aucune réservation ; les envois en cours ont `drain_timeout` pour finir,
//! puis sont abandonnés ; leurs destinataires non écrits sont rendus sans essai compté
//! (`fn::mail_queue_release`) ; les connexions gardées sont closes par `QUIT`. Arrêt brutal :
//! les baux expirent et la réservation suivante reprend les destinataires, sans essai compté.
//!
//! MTA-STS (sous-lot 7b, plan §5.2) : vers les MX (jamais le relais ni la route locale), la
//! politique du domaine ([`StsResolver`]) décide des MX retenus et du TLS. `enforce` : seuls les
//! MX qui correspondent à un motif, aucun → échec temporaire `4.7.5` ; `STARTTLS` exigé et
//! certificat vérifié avec le nom du MX (`TargetTls::Verified`), MX suivant en cas d'échec,
//! **jamais de repli en clair**. `testing` : TLS vérifié tenté, puis repli opportuniste (et en
//! clair, décision E9), l'échec étant compté. Chaque connexion neuve vers un MX est comptée
//! (mesures, registre des rapports TLS à émettre [`ReportLedger`]) ; une connexion gardée ne
//! l'est pas.
//!
//! DANE (sous-lot 7e, plan §9.3 ; RFC 7672) : vers les MX, quand le résolveur du nœud valide
//! DNSSEC ([`DaneResolver::ready`], sinon DANE suspendu et compté), MX lus en réponse validée ;
//! domaine signé : adresses et TLSA de chaque MX ([`DaneHost`]). TLSA utilisables → `STARTTLS`
//! exigé et certificat vérifié par `lyxal_crypto` (`TargetTls::Dane`), MX suivant en cas
//! d'échec, **jamais de repli** ; TLSA tous inutilisables → `STARTTLS` exigé sans
//! authentification (`TargetTls::Encrypted`, `tlsa-invalid`) ; lecture validée en échec → MX
//! écarté (`dnssec-invalid`), domaine en échec → échec temporaire. **DANE prime sur MTA-STS**
//! (RFC 8461 §2) : un MX protégé par DANE est retenu même hors des motifs d'une politique
//! `enforce`, et vérifié par ses TLSA seuls. Comptes TLS-RPT de type `tlsa`.

use async_trait::async_trait;
use bytes::Bytes;
use futures::StreamExt;
use lyxal_mail_proto::smtp::{
    Domain, DsnNotify as ProtoNotify, DsnOrcpt, DsnRet, ForwardPath, Mailbox, ReversePath,
};
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_storage::StorageService;
use lyxal_surreal::{LyxalSurrealError, ToSql};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::future::Future;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::Notify;
use tokio::task::JoinSet;

use crate::auth::OrganizationalDomain;
use crate::delivery::DeliveryPipeline;
use crate::dkim::DkimKeyCache;
use crate::dns::{DnssecState, MailResolver};
use crate::dsn::{DsnComposer, DsnOutcome};
use crate::error::{MailError, MailResult};
use crate::models::{
    AttemptStage, ClaimedRecipient, DeliveredItem, DestinationFailure, DsnDue, DsnNotify,
    DsnPendingParams, DsnReturn, FailedItem, MailDatetime, QueueClaimParams, QueueCompleteParams,
    QueueFailParams, QueueOutcome, QueueReleaseParams, QueueRenewParams, RecipientState,
    SubmissionOrigin, TlsInfo,
};
use crate::outbound::client::{
    ConnectTarget, Envelope, OpenFailure, RcptPlan, RecipientOutcome, RelayCredentials,
    SmtpConnection, TargetTls, TlsConnectorProvider,
};
use crate::outbound::config::{IpFamily, OutboundConfig, OutboundTls, RelayTls};
use crate::outbound::local::{LocalMessage, LocalOutcome, LocalRoute};
use crate::outbound::metrics::ConnectionPolicy;
use crate::outbound::metrics::{stage_name, OutboundMetrics};
use crate::outbound::mx::{MxHost, MxPlan, ResolveFailure};
use crate::outbound::pool::{ConnectionPool, DestinationLimiter, PoolKey};
use crate::outbound::prepare::{arc_sealer_domain, ArcSealing, Preparer};
use crate::outbound::{content, WRITE_REPLAY};
use crate::report::{Endpoints, ReportLedger, TallyPolicy};
use crate::spam::SentTo;
use crate::store::MailStore;
use crate::tls_policy::{
    AppliedPolicy, DaneDomain, DaneHost, DaneResolver, PolicyFetcher, StsLookup, StsResolver,
    TlsFailure,
};
use crate::MODULE_ID;

/// Renouvellement des baux pendant les envois, au plus ; un bail plus court est renouvelé au
/// tiers de sa durée.
const RENEW_EVERY: Duration = Duration::from_secs(120);
/// Reprise des avis finaux dus et non produits (panne du dépôt de l'avis, arrêt du nœud).
const DSN_RECOVER_EVERY: Duration = Duration::from_secs(300);
/// Écritures de résultats par appel (`fn::mail_queue_complete`, `fn::mail_queue_fail`).
const WRITE_BATCH: usize = 100;
/// Marge du superviseur au-delà du drainage : retour des destinataires et fermeture des
/// connexions.
const SHUTDOWN_MARGIN: Duration = Duration::from_secs(15);
/// Lecture de la file sans réveil.
const POLL_EVERY: Duration = Duration::from_secs(1);
/// Lecture de la file après une lecture vide.
const IDLE_POLL_EVERY: Duration = Duration::from_secs(5);
/// Délai avant de reprendre un envoi dont la préparation ou le contenu a échoué.
const RETRY_LATER: Duration = Duration::from_secs(300);
/// Attente avant de réécrire un résultat que la base n'a pas pris : doublée à chaque échec.
const RESULT_RETRY_FIRST: Duration = Duration::from_millis(250);
const RESULT_RETRY_MAX: Duration = Duration::from_secs(10);
/// Refus de suite d'un lot avant de chercher le résultat fautif.
const REFUSAL_TRIES: u32 = 3;
/// Résultats mis de côté encore refusés avant d'arrêter une passe, et nombre au-delà duquel le
/// nœud ne réserve plus rien (mémoire bornée).
const ASIDE_TRIES: usize = 10;
const ASIDE_MAX: u64 = 10_000;
/// Réponse de la base attendue au plus, rejeux compris.
const STORE_TIMEOUT: Duration = Duration::from_secs(30);
/// Arrêt propre : réservation en cours laissée finir, puis destinataires non envoyés rendus.
const CLAIM_GRACE: Duration = Duration::from_secs(3);
const RELEASE_GRACE: Duration = Duration::from_secs(8);
/// Texte d'une réponse distante gardé au plus.
const MAX_REMOTE_TEXT: usize = 512;
/// Envois suivis au plus pour les contenus illisibles.
const MAX_CONTENT_FAILURES: usize = 10_000;

/// Services de l'hôte remis au worker d'envoi.
#[derive(Clone)]
pub struct OutboundServices {
    /// Session système de l'hôte.
    pub store: MailStore,
    /// Stockage de l'hôte (lecture des contenus, chiffrés).
    pub storage: StorageService,
    /// Résolveur DNS du nœud.
    pub resolver: Arc<dyn MailResolver>,
    /// TLS côté client de l'hôte (`tokio-rustls`) ; absent : aucun TLS possible.
    pub tls: Option<Arc<dyn TlsConnectorProvider>>,
    /// Coffre-fort (consommateur `lyxal_mail`) : clés DKIM, identifiants du relais.
    pub secrets: Option<SecretsClient>,
    /// Chaîne de remise du lot 5 (route locale, avis).
    pub pipeline: DeliveryPipeline,
    /// Domaines d'organisation (DMARC de la route locale).
    pub organizational: Arc<dyn OrganizationalDomain>,
    /// Clés DKIM ouvertes du nœud.
    pub keys: Arc<DkimKeyCache>,
    /// Lecture HTTPS des politiques MTA-STS (sous-lot 7b) ; absente : MTA-STS coupé.
    pub sts_fetcher: Option<Arc<dyn PolicyFetcher>>,
    /// Registre des rapports TLS à émettre (`[reports] enabled` de l'hôte) ; absent : rien
    /// n'est compté.
    pub ledger: Option<ReportLedger>,
}

/// TLS décidé pour l'envoi d'un groupe vers les MX d'un domaine.
#[derive(Clone)]
struct TlsPlan {
    /// Domaine destinataire.
    domain: String,
    /// Politique comptée dans les mesures.
    policy: ConnectionPolicy,
    /// Politique MTA-STS appliquée.
    sts: Option<Arc<AppliedPolicy>>,
    /// Politique annoncée mais illisible, sans politique en cache.
    fetch_failure: Option<TlsFailure>,
    /// Faux pour un envoi `TLS-Required: No` : connexions hors des rapports TLS (RFC 8689
    /// §4.2.2, décision W13), comptées aux seules mesures.
    reported: bool,
}

impl TlsPlan {
    fn none(domain: &str) -> Self {
        Self {
            domain: domain.to_string(),
            policy: ConnectionPolicy::None,
            sts: None,
            fetch_failure: None,
            reported: true,
        }
    }

    /// Envoi `TLS-Required: No` : aucune politique, rien aux rapports TLS.
    fn unreported(domain: &str) -> Self {
        Self {
            reported: false,
            ..Self::none(domain)
        }
    }

    fn enforced(&self) -> bool {
        self.policy == ConnectionPolicy::StsEnforce
    }

    fn label(&self) -> &'static str {
        match (self.policy, self.fetch_failure) {
            (ConnectionPolicy::None, Some(failure)) => failure.as_str(),
            (policy, _) => policy.as_str(),
        }
    }
}

/// Exigence TLS d'un envoi (RFC 8689, sous-lot 7f) ; commune aux destinataires d'un groupe
/// (même envoi).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TlsDemand {
    /// Politiques du destinataire (MTA-STS, DANE) appliquées.
    Default,
    /// `TLS-Required: No` (décision W13) : TLS opportuniste, aucune politique lue.
    Optional,
    /// `REQUIRETLS` : MX au nom validé (DNSSEC ou MTA-STS), TLS vérifié (DANE, ou autorités de
    /// `webpki-roots` avec le nom du MX), jamais de repli. `announced` : le serveur doit annoncer
    /// `REQUIRETLS` (faux pour un expéditeur vide, RFC 8689 §5 : paramètre envoyé seulement s'il
    /// l'annonce, message jamais écarté pour cela).
    Required { announced: bool },
}

impl TlsDemand {
    fn of(item: &ClaimedRecipient) -> Self {
        if item.require_tls {
            Self::Required {
                announced: item.envelope_from.is_some(),
            }
        } else if item.tls_required_no {
            Self::Optional
        } else {
            Self::Default
        }
    }

    fn required(self) -> bool {
        matches!(self, Self::Required { .. })
    }
}

/// MX permis à un envoi `REQUIRETLS` (RFC 8689 §2, §4.2.1) : TLSA utilisables (nom et
/// certificat validés par DNSSEC), ou nom validé — lecture des MX signée (`mx_secure`) ou MX
/// conforme à une politique MTA-STS, `enforce` ou `testing` — sans TLSA (certificat vérifié par
/// `webpki-roots`). TLSA tous inutilisables, ou lecture validée en échec : refusé.
fn requiretls_host(
    mx_secure: bool,
    sts: Option<&AppliedPolicy>,
    host: &MxHost,
    dane: &DaneHost,
) -> bool {
    match dane {
        DaneHost::Usable { .. } => true,
        DaneHost::Insecure | DaneHost::NoRecords => {
            mx_secure || sts.is_some_and(|policy| policy.policy.allows(&host.name))
        }
        DaneHost::Unusable { .. } | DaneHost::Failed => false,
    }
}

/// Destinataires réservés d'un groupe : même envoi, même destination.
struct Job {
    claim: String,
    domain: String,
    local: bool,
    items: Vec<ClaimedRecipient>,
}

struct Inner {
    config: OutboundConfig,
    services: OutboundServices,
    pool: ConnectionPool,
    limiter: DestinationLimiter,
    metrics: Arc<OutboundMetrics>,
    preparer: Preparer,
    local: LocalRoute,
    dsn: DsnComposer,
    /// Réservations en cours : jeton → destinataires non encore écrits, et si leur résultat est
    /// connu (jamais rendus à la file : ils repartiraient).
    inflight: Mutex<HashMap<String, HashMap<String, bool>>>,
    /// Résultats que la base refuse même réduits (jeton, forme réduite) : bail renouvelé,
    /// réessayés à chaque renouvellement par la seule boucle du worker.
    aside: Mutex<VecDeque<(String, Outcome)>>,
    /// Arrêt demandé : les résultats en attente sont réécrits tout de suite.
    closing: Notify,
    /// Contenus illisibles par envoi (nœud) : deux fois de suite → échec définitif `5.3.0`.
    content_failures: Mutex<HashMap<String, u32>>,
    wake: Arc<Notify>,
    /// Politiques MTA-STS (sous-lot 7b) : sans relais, avec `mta_sts`, un lecteur et le TLS de
    /// l'hôte.
    sts: Option<Arc<StsResolver>>,
    /// DANE (sous-lot 7e) : sans relais, avec `dane`, TLS opportuniste et le TLS de l'hôte.
    dane: Option<DaneResolver>,
}

/// Worker d'envoi du nœud.
pub struct OutboundDispatcher {
    descriptor: WorkerDescriptor,
    inner: Arc<Inner>,
}

impl OutboundDispatcher {
    /// Worker sur les réglages `config` (validés) et les services de l'hôte.
    pub fn new(config: OutboundConfig, services: OutboundServices) -> Result<Self, RuntimeError> {
        config
            .validate()
            .map_err(|error| RuntimeError::ConfigInvalid {
                message: error.to_string(),
            })?;
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.outbound";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Envoi du courrier vers les MX, le relais et la route locale")
            .with_criticality(WorkerCriticality::Required)
            .with_shutdown_timeout(config.drain_timeout + SHUTDOWN_MARGIN)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 10,
                backoff: WorkerRestartBackoff::default(),
            });
        let preparer = Preparer::new(
            services.store.clone(),
            services.storage.clone(),
            services.secrets.clone(),
            services.keys.clone(),
            config.hostname.clone(),
            config.authserv_id.clone(),
        );
        let metrics = Arc::new(OutboundMetrics::default());
        if let Some(ledger) = &services.ledger {
            metrics.attach_ledger(ledger.clone());
        }
        let sts = match &services.sts_fetcher {
            Some(fetcher) if config.mta_sts && config.relay.is_none() && services.tls.is_some() => {
                Some(Arc::new(StsResolver::new(
                    services.resolver.clone(),
                    services.store.clone(),
                    fetcher.clone(),
                    metrics.clone(),
                )))
            }
            _ => None,
        };
        let dane = (config.dane
            && config.relay.is_none()
            && config.tls == OutboundTls::Opportunistic
            && services.tls.is_some())
        .then(|| DaneResolver::new(services.resolver.clone(), &config.ip_families));
        let local = LocalRoute::new(
            services.store.clone(),
            services.pipeline.clone(),
            services.resolver.clone(),
            services.organizational.clone(),
            config.hostname.clone(),
            config.authserv_id.clone(),
            metrics.clone(),
        );
        let dsn = DsnComposer::new(
            services.store.clone(),
            services.storage.clone(),
            services.pipeline.clone(),
            config.hostname.clone(),
        );
        Ok(Self {
            descriptor,
            inner: Arc::new(Inner {
                pool: ConnectionPool::new(&config),
                limiter: DestinationLimiter::new(&config),
                metrics,
                preparer,
                local,
                dsn,
                inflight: Mutex::new(HashMap::new()),
                content_failures: Mutex::new(HashMap::new()),
                aside: Mutex::new(VecDeque::new()),
                closing: Notify::new(),
                wake: Arc::new(Notify::new()),
                sts,
                dane,
                config,
                services,
            }),
        })
    }

    /// Mesures de l'envoi du nœud.
    pub fn metrics(&self) -> Arc<OutboundMetrics> {
        self.inner.metrics.clone()
    }

    /// Réveil du worker (dépôt fait sur ce nœud).
    pub fn waker(&self) -> Arc<Notify> {
        self.inner.wake.clone()
    }

    /// Politiques MTA-STS du nœud (relues par la tâche `mail.sts_refresh`), si MTA-STS est
    /// appliqué.
    pub fn sts(&self) -> Option<Arc<StsResolver>> {
        self.inner.sts.clone()
    }

    /// DANE à l'envoi (sous-lot 7e) : présent sans relais, avec `dane`, TLS opportuniste et le
    /// TLS de l'hôte ; appliqué seulement quand le résolveur du nœud valide DNSSEC.
    pub fn dane(&self) -> Option<DaneResolver> {
        self.inner.dane.clone()
    }
}

#[async_trait]
impl LyxalWorker for OutboundDispatcher {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let inner = &self.inner;
        let mut jobs: JoinSet<()> = JoinSet::new();
        let mut renewed = Instant::now();
        let renew_every = RENEW_EVERY.min(inner.config.lease / 3);
        let mut recovered = Instant::now();
        let max_jobs = usize::try_from(inner.config.max_connections).unwrap_or(100);
        while !ctx.is_cancelled() {
            while jobs.try_join_next().is_some() {}
            if renewed.elapsed() >= renew_every {
                tokio::select! {
                    _ = ctx.cancellation.cancelled() => break,
                    done = async { inner.renew().await && inner.retry_aside(ASIDE_TRIES).await } => {
                        if done { renewed = Instant::now() }
                    }
                }
            }
            // Baux non renouvelés (base injoignable) : rien n'est réservé, ce nœud pourrait
            // reprendre et renvoyer ce qu'il a déjà envoyé
            let mut found = false;
            if jobs.len() < max_jobs
                && renewed.elapsed() < renew_every
                && inner.metrics.aside() < ASIDE_MAX
            {
                let claimed = tokio::select! {
                    claimed = inner.claim() => claimed,
                    _ = async {
                        ctx.cancellation.cancelled().await;
                        tokio::time::sleep(CLAIM_GRACE).await;
                    } => break,
                };
                match claimed {
                    Ok(batch) => {
                        found = !batch.is_empty();
                        for job in batch {
                            let inner = inner.clone();
                            jobs.spawn(async move { inner.run_job(job).await });
                        }
                    }
                    Err(error) => {
                        tracing::warn!(code = %error.code(), "réservation de la file d'envoi en échec");
                    }
                }
            }
            if recovered.elapsed() >= DSN_RECOVER_EVERY {
                tokio::select! {
                    _ = ctx.cancellation.cancelled() => break,
                    _ = inner.recover_dsn() => {}
                }
                recovered = Instant::now();
            }
            for connection in inner.pool.expired() {
                connection.quit().await;
            }
            let wait = if found {
                Duration::ZERO
            } else if jobs.is_empty() {
                IDLE_POLL_EVERY
            } else {
                POLL_EVERY
            };
            tokio::select! {
                _ = ctx.cancellation.cancelled() => break,
                _ = inner.wake.notified() => {}
                Some(_) = jobs.join_next(), if !jobs.is_empty() => {}
                _ = tokio::time::sleep(wait) => {}
            }
        }
        // Arrêt propre : envois en cours drainés dans le délai, puis abandonnés et rendus
        inner.closing.notify_waiters();
        let drained = tokio::time::timeout(inner.config.drain_timeout, async {
            while jobs.join_next().await.is_some() {}
        })
        .await;
        if drained.is_err() {
            jobs.abort_all();
            while jobs.join_next().await.is_some() {}
        }
        inner.release_all().await;
        for connection in inner.pool.drain() {
            connection.quit().await;
        }
        Ok(())
    }
}

/// Empreinte courte d'un domaine pour le journal (décision E28).
fn domain_label(config: &OutboundConfig, domain: &str) -> String {
    if config.log_domains {
        domain.to_string()
    } else {
        lyxal_crypto::blake3_hex(domain.as_bytes())[..12].to_string()
    }
}

/// Texte d'une réponse distante, assaini et coupé.
fn remote_text(reply: &lyxal_mail_proto::smtp::Response) -> String {
    let mut text = reply.lines().join(" ");
    if text.len() > MAX_REMOTE_TEXT {
        let mut end = MAX_REMOTE_TEXT;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text
}

fn notify(item: &ClaimedRecipient) -> Option<ProtoNotify> {
    let list = item.notify.as_ref()?;
    let mut notify = ProtoNotify::default();
    for value in list {
        match value {
            DsnNotify::Never => notify.never = true,
            DsnNotify::Success => notify.success = true,
            DsnNotify::Failure => notify.failure = true,
            DsnNotify::Delay => notify.delay = true,
        }
    }
    Some(notify)
}

fn wants_success(item: &ClaimedRecipient) -> bool {
    item.notify
        .as_ref()
        .is_some_and(|list| list.contains(&DsnNotify::Success))
}

fn orcpt(item: &ClaimedRecipient) -> Option<DsnOrcpt> {
    let (address_type, address) = item.orcpt.as_deref()?.split_once(';')?;
    let orcpt = DsnOrcpt {
        address_type: address_type.trim().to_string(),
        address: address.trim().to_string(),
    };
    orcpt.is_valid().then_some(orcpt)
}

/// Réponse de la base, ou une erreur après [`STORE_TIMEOUT`].
async fn in_time<T>(call: impl Future<Output = Result<T, LyxalSurrealError>>) -> MailResult<T> {
    match tokio::time::timeout(STORE_TIMEOUT, call).await {
        Ok(result) => result.map_err(MailError::from),
        Err(_) => Err(MailError::Unavailable("base sans réponse".into())),
    }
}

/// Résultat à écrire pour un destinataire.
enum Written {
    Delivered(DeliveredItem),
    Failed(FailedItem),
    Released,
}

/// Résultats d'un même lot, écrits par un seul appel.
#[derive(Clone)]
enum Outcome {
    Delivered(Vec<DeliveredItem>),
    Failed(Vec<FailedItem>, Option<DestinationFailure>),
}

/// Ce que la base a écrit d'un lot.
#[derive(Default)]
struct Recorded {
    done: Vec<String>,
    lost: usize,
    expired: usize,
    dsn: Vec<DsnDue>,
}

impl Outcome {
    fn recipients(&self) -> Vec<String> {
        match self {
            Self::Delivered(items) => items.iter().map(|item| item.recipient.clone()).collect(),
            Self::Failed(items, _) => items.iter().map(|item| item.recipient.clone()).collect(),
        }
    }

    /// Un lot par destinataire ; l'état de la destination reste avec le premier.
    fn split(self) -> Vec<Self> {
        match self {
            Self::Delivered(items) => items
                .into_iter()
                .map(|item| Self::Delivered(vec![item]))
                .collect(),
            Self::Failed(items, mut destination) => items
                .into_iter()
                .map(|item| Self::Failed(vec![item], destination.take()))
                .collect(),
        }
    }

    /// Forme réduite : état et code, sans rien de ce que le serveur distant a écrit.
    fn reduced(self) -> Self {
        match self {
            Self::Delivered(items) => Self::Delivered(
                items
                    .into_iter()
                    .map(|item| DeliveredItem {
                        host: None,
                        enhanced: None,
                        tls: None,
                        ..item
                    })
                    .collect(),
            ),
            Self::Failed(items, _) => Self::Failed(
                items
                    .into_iter()
                    .map(|item| FailedItem {
                        enhanced: None,
                        text: None,
                        host: None,
                        ..item
                    })
                    .collect(),
                None,
            ),
        }
    }
}

impl Inner {
    fn track(&self, claim: &str, recipients: impl IntoIterator<Item = String>) {
        let mut inflight = self.inflight.lock().unwrap_or_else(PoisonError::into_inner);
        inflight
            .entry(claim.to_string())
            .or_default()
            .extend(recipients.into_iter().map(|recipient| (recipient, false)));
    }

    /// Résultat connu : ces destinataires ne sont plus jamais rendus à la file.
    fn settle(&self, claim: &str, recipients: &[String]) {
        let mut inflight = self.inflight.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(set) = inflight.get_mut(claim) {
            for recipient in recipients {
                if let Some(settled) = set.get_mut(recipient) {
                    *settled = true;
                }
            }
        }
    }

    fn untrack(&self, claim: &str, recipients: &[String]) {
        let mut inflight = self.inflight.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(set) = inflight.get_mut(claim) {
            for recipient in recipients {
                set.remove(recipient);
            }
            if set.is_empty() {
                inflight.remove(claim);
            }
        }
    }

    /// Une réservation, ses préparations et ses groupes.
    async fn claim(&self) -> MailResult<Vec<Job>> {
        let claimed = in_time(self.services.store.queue_claim(QueueClaimParams {
            node: self.config.node.clone(),
            limit: Some(i64::from(self.config.claim_batch)),
            lease_seconds: Some(i64::try_from(self.config.lease.as_secs()).unwrap_or(600)),
            exclude_domains: self.limiter.saturated(),
        }))
        .await?;
        let Some(claim) = claimed.claim else {
            return Ok(Vec::new());
        };
        self.metrics.claim(claimed.items.len());
        self.track(
            &claim,
            claimed.items.iter().map(|item| item.recipient.to_sql()),
        );
        let mut items = claimed.items;
        // Préparation, une fois par envoi (premier destinataire réservé)
        let mut unprepared: BTreeMap<String, ClaimedRecipient> = BTreeMap::new();
        for item in &items {
            if !item.prepared {
                unprepared
                    .entry(item.submission.to_sql())
                    .or_insert_with(|| item.clone());
            }
        }
        let prepared = futures::future::join_all(unprepared.values().map(|item| async {
            (
                item.submission.to_sql(),
                self.preparer.prepare(&claim, item).await,
            )
        }))
        .await;
        for (submission, result) in prepared {
            let selected: Vec<String> = items
                .iter()
                .filter(|item| item.submission.to_sql() == submission)
                .map(|item| item.recipient.to_sql())
                .collect();
            match result {
                Ok(preparation) => {
                    if preparation.arc == ArcSealing::NotForwarded {
                        self.metrics
                            .prepared(preparation.signatures, preparation.malformed);
                    } else {
                        self.metrics.arc_sealing(preparation.arc);
                    }
                    self.produce_dsn(&preparation.dsn, &items).await;
                    if preparation.stopped {
                        // Destinataires mis en échec par fn::mail_queue_prepare
                        self.untrack(&claim, &selected);
                        items.retain(|item| item.submission.to_sql() != submission);
                        continue;
                    }
                    for item in items
                        .iter_mut()
                        .filter(|item| item.submission.to_sql() == submission)
                    {
                        item.prepared = true;
                        item.envelope_from = preparation.envelope_from.clone();
                        item.prefix =
                            (!preparation.prefix.is_empty()).then(|| preparation.prefix.clone());
                    }
                }
                // Préparé entre-temps par un autre nœud : rendu aussitôt, il part au tour suivant ;
                // annulé ou arrêté : plus aucun destinataire à rendre
                Err(error) if error.code() == "MAIL_SUBMISSION_STATE_INVALID" => {
                    self.release(&claim, &selected, None).await;
                    items.retain(|item| item.submission.to_sql() != submission);
                }
                Err(error) => {
                    tracing::warn!(code = %error.code(), "préparation d'un envoi en échec : reprise plus tard");
                    let later = SystemTime::now() + RETRY_LATER;
                    self.release(&claim, &selected, Some(later)).await;
                    items.retain(|item| item.submission.to_sql() != submission);
                }
            }
        }
        // Groupes (envoi, destination), `recipients_per_transaction` au plus
        let mut groups: BTreeMap<(String, String, bool), Vec<ClaimedRecipient>> = BTreeMap::new();
        for item in items {
            groups
                .entry((item.submission.to_sql(), item.domain.clone(), item.local))
                .or_default()
                .push(item);
        }
        let size = usize::try_from(self.config.recipients_per_transaction).unwrap_or(100);
        let mut jobs = Vec::new();
        for ((_, domain, local), group) in groups {
            for chunk in group.chunks(size) {
                jobs.push(Job {
                    claim: claim.clone(),
                    domain: domain.clone(),
                    local,
                    items: chunk.to_vec(),
                });
            }
        }
        Ok(jobs)
    }

    async fn run_job(self: Arc<Self>, job: Job) {
        let started = Instant::now();
        let mut unreachable = None;
        let written = if job.local {
            self.local_job(&job).await
        } else {
            self.remote_job(&job, &mut unreachable).await
        };
        self.write(&job, written, unreachable, started).await;
    }

    /// Octets du message : préfixe puis fichier.
    async fn message_stream(&self, item: &ClaimedRecipient) -> MailResult<content::ContentStream> {
        let object = item
            .content
            .object
            .as_ref()
            .map(ToSql::to_sql)
            .ok_or_else(|| MailError::Unavailable("contenu d'un envoi non clos".into()))?;
        content::open(&self.services.storage, &object).await
    }

    fn content_failure(&self, submission: &str) -> bool {
        let mut failures = self
            .content_failures
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if failures.len() >= MAX_CONTENT_FAILURES {
            failures.clear();
        }
        let count = failures.entry(submission.to_string()).or_insert(0);
        *count += 1;
        *count >= 2
    }

    fn failed_all(
        job: &Job,
        stage: AttemptStage,
        permanent: bool,
        code: Option<i64>,
        enhanced: Option<&str>,
        text: Option<String>,
        host: Option<String>,
    ) -> Vec<Written> {
        job.items
            .iter()
            .map(|item| {
                Written::Failed(FailedItem {
                    recipient: item.recipient.to_sql(),
                    permanent,
                    stage,
                    code,
                    enhanced: enhanced.map(str::to_string),
                    text: text.clone(),
                    host: host.clone(),
                })
            })
            .collect()
    }

    /// Route locale.
    async fn local_job(&self, job: &Job) -> Vec<Written> {
        let Some(first) = job.items.first() else {
            return Vec::new();
        };
        let submission = first.submission.to_sql();
        let mut bytes: Vec<u8> = first.prefix.clone().unwrap_or_default().into_bytes();
        let read = async {
            let mut stream = self.message_stream(first).await?;
            while let Some(chunk) = stream.next().await {
                bytes.extend_from_slice(&chunk?);
            }
            MailResult::Ok(())
        }
        .await;
        if let Err(error) = read {
            return self.content_failed(job, &submission, &error);
        }
        let mut records = HashMap::new();
        let domains: Vec<String> = first
            .header_from
            .iter()
            .filter_map(|address| {
                address
                    .rsplit_once('@')
                    .map(|(_, d)| d.to_ascii_lowercase())
            })
            .collect();
        // Clés des domaines d'auteur (DKIM), puis du domaine qui scelle un transfert (ARC,
        // sous-lot 7d) quand il n'en est pas un
        let mut lists = vec![domains.clone()];
        if let Some(sealer) = arc_sealer_domain(first).filter(|domain| !domains.contains(domain)) {
            lists.push(vec![sealer]);
        }
        for list in lists {
            match self
                .preparer
                .identities(&first.tenant.to_sql(), &list)
                .await
            {
                Ok(identities) => {
                    for identity in identities {
                        let k = match identity.key.algorithm() {
                            lyxal_crypto::DkimAlgorithm::RsaSha256 => "rsa",
                            lyxal_crypto::DkimAlgorithm::Ed25519Sha256 => "ed25519",
                        };
                        use base64::Engine as _;
                        let p = base64::engine::general_purpose::STANDARD
                            .encode(identity.key.public_key_record_bytes());
                        records.insert(
                            format!("{}._domainkey.{}", identity.selector, identity.domain),
                            format!("v=DKIM1; k={k}; p={p}"),
                        );
                    }
                }
                Err(error) => {
                    tracing::warn!(code = %error.code(), "route locale : clés DKIM illisibles, vérification par le DNS");
                }
            }
        }
        let addresses: Vec<String> = job.items.iter().map(|item| item.address.clone()).collect();
        let outcomes = self
            .local
            .deliver(
                LocalMessage {
                    submission: &submission,
                    envelope_from: first.envelope_from.as_deref().unwrap_or_default(),
                    bytes: Bytes::from(bytes),
                    smtputf8: first.smtputf8,
                    require_tls: first.require_tls,
                    dkim_records: records,
                },
                &addresses,
            )
            .await;
        job.items
            .iter()
            .zip(outcomes)
            .map(|(item, outcome)| match outcome {
                LocalOutcome::Delivered => Written::Delivered(DeliveredItem {
                    recipient: item.recipient.to_sql(),
                    outcome: QueueOutcome::Delivered,
                    host: None,
                    code: Some(250),
                    enhanced: Some("2.0.0".into()),
                    tls: None,
                    at: Some(MailDatetime::now()),
                }),
                LocalOutcome::Failed {
                    permanent,
                    code,
                    enhanced,
                } => Written::Failed(FailedItem {
                    recipient: item.recipient.to_sql(),
                    permanent,
                    stage: AttemptStage::Local,
                    code: Some(i64::from(code)),
                    enhanced: Some(enhanced.to_string()),
                    text: None,
                    host: None,
                }),
            })
            .collect()
    }

    fn content_failed(&self, job: &Job, submission: &str, error: &MailError) -> Vec<Written> {
        self.metrics.content_unreadable();
        let permanent = self.content_failure(submission);
        tracing::warn!(code = %error.code(), permanent, "contenu d'un envoi illisible");
        Self::failed_all(
            job,
            AttemptStage::Content,
            permanent,
            permanent.then_some(554),
            Some(if permanent { "5.3.0" } else { "4.3.0" }),
            None,
            None,
        )
    }

    /// Serveurs de la destination : relais, ou MX.
    async fn hosts(&self, domain: &str) -> Result<Vec<MxHost>, ResolveFailure> {
        let Some(relay) = &self.config.relay else {
            return MxPlan::new(self.services.resolver.as_ref(), &self.config)
                .resolve(domain)
                .await;
        };
        let mut addresses = Vec::new();
        if let Ok(ip) = relay.host.parse::<IpAddr>() {
            addresses.push(ip);
        }
        for family in &self.config.ip_families {
            let found: Vec<IpAddr> = match family {
                IpFamily::Ipv4 => self
                    .services
                    .resolver
                    .ipv4(&relay.host)
                    .await
                    .map(|a| a.records.into_iter().map(IpAddr::V4).collect())
                    .unwrap_or_default(),
                IpFamily::Ipv6 => self
                    .services
                    .resolver
                    .ipv6(&relay.host)
                    .await
                    .map(|a| a.records.into_iter().map(IpAddr::V6).collect())
                    .unwrap_or_default(),
            };
            addresses.extend(found);
        }
        if addresses.is_empty() {
            return Err(ResolveFailure {
                permanent: false,
                enhanced: "4.4.3",
                reason: crate::outbound::mx::ResolveReason::DnsFailure,
            });
        }
        Ok(vec![MxHost {
            name: relay.host.clone(),
            addresses,
        }])
    }

    async fn relay_credentials(&self) -> MailResult<Option<RelayCredentials>> {
        let Some(path) = self
            .config
            .relay
            .as_ref()
            .and_then(|r| r.credentials_path.clone())
        else {
            return Ok(None);
        };
        let secrets = self.services.secrets.as_ref().ok_or_else(|| {
            MailError::Unavailable("coffre-fort sans clé maîtresse : identifiants du relais".into())
        })?;
        let revealed = secrets
            .read(ClientRead {
                tenant: None,
                path,
                label: None,
            })
            .await?;
        #[derive(serde::Deserialize)]
        struct Stored {
            username: String,
            password: String,
        }
        let parsed: Stored = serde_json::from_slice(revealed.value.expose_secret())
            .map_err(|_| MailError::Unavailable("identifiants du relais illisibles".into()))?;
        Ok(Some(RelayCredentials {
            username: parsed.username,
            password: zeroize::Zeroizing::new(parsed.password.into_bytes()),
        }))
    }

    fn target_tls(&self) -> TargetTls {
        match (&self.config.relay, self.config.tls) {
            (Some(relay), _) => match relay.tls {
                RelayTls::StartTls => TargetTls::RequiredStartTls,
                RelayTls::Implicit => TargetTls::Implicit,
            },
            (None, OutboundTls::Opportunistic) if self.services.tls.is_some() => {
                TargetTls::Opportunistic
            }
            (None, _) => TargetTls::Plain,
        }
    }

    fn source(&self, ip: IpAddr) -> Option<IpAddr> {
        match ip {
            IpAddr::V4(_) => self.config.source_ipv4.map(IpAddr::V4),
            IpAddr::V6(_) => self.config.source_ipv6.map(IpAddr::V6),
        }
    }

    /// TLS de l'envoi vers les MX de `domain` : politique MTA-STS si elle s'applique.
    async fn tls_plan(&self, domain: &str) -> TlsPlan {
        let Some(sts) = self.sts.as_ref() else {
            return TlsPlan::none(domain);
        };
        let mut plan = TlsPlan::none(domain);
        match sts.lookup(domain).await {
            StsLookup::NoPolicy => {}
            StsLookup::FetchFailed(failure) => plan.fetch_failure = Some(failure),
            StsLookup::Policy(policy) => {
                plan.policy = if policy.enforced() {
                    ConnectionPolicy::StsEnforce
                } else {
                    ConnectionPolicy::StsTesting
                };
                plan.sts = Some(policy);
            }
        }
        plan
    }

    /// DANE des MX `hosts` de `domain` (un par MX, dans l'ordre), et vrai si la lecture des MX
    /// est signée (nom des MX validé par DNSSEC, RFC 8689 §2) ; `Err` : lecture validée des
    /// MX en échec (domaine peut-être signé : envoi repoussé). Aucun DANE (résolveur sans
    /// validation, domaine non signé) : `Insecure` partout, lecture non signée.
    async fn dane_hosts(
        &self,
        domain: &str,
        hosts: &[MxHost],
    ) -> Result<(Vec<DaneHost>, bool), ()> {
        let insecure = || (vec![DaneHost::Insecure; hosts.len()], false);
        let Some(dane) = self.dane.as_ref() else {
            return Ok(insecure());
        };
        match self.services.resolver.dnssec_state() {
            DnssecState::Off => return Ok(insecure()),
            state if !state.ready() => {
                // DANE demandé, résolveur qui ne valide pas (sonde) : suspendu
                self.metrics.dane_suspended();
                return Ok(insecure());
            }
            _ => {}
        }
        match dane.domain(domain).await {
            DaneDomain::Insecure => {
                self.metrics.dnssec_lookup(Some(false));
                Ok(insecure())
            }
            DaneDomain::Failed => {
                self.metrics.dnssec_lookup(None);
                Err(())
            }
            DaneDomain::Secure(next_hop) => {
                self.metrics.dnssec_lookup(Some(true));
                let mut found = Vec::with_capacity(hosts.len());
                for host in hosts {
                    let state = dane.host(&next_hop, &host.name).await;
                    self.metrics.dnssec_lookup(match state {
                        DaneHost::Insecure => Some(false),
                        DaneHost::Failed => None,
                        _ => Some(true),
                    });
                    found.push(state);
                }
                Ok((found, true))
            }
        }
    }

    /// Compte une connexion neuve vers un MX : mesures, et registre des rapports TLS à émettre
    /// (une politique annoncée mais illisible est comptée comme telle, quelle que soit l'issue
    /// de la connexion). Un MX protégé par DANE, ou dont la lecture validée a échoué, est compté
    /// sous sa politique `tlsa`.
    fn tally(
        &self,
        plan: &TlsPlan,
        dane: &DaneHost,
        endpoints: Endpoints<'_>,
        failure: Option<TlsFailure>,
    ) {
        if dane.protected() || matches!(dane, DaneHost::Failed) {
            self.metrics
                .policy_connection(ConnectionPolicy::Dane, failure);
            if let Some(ledger) = &self.services.ledger {
                let policy = dane.policy();
                ledger.record_tls(
                    &plan.domain,
                    TallyPolicy::Tlsa {
                        id: policy.map(|p| p.id.as_str()),
                        lines: policy.map(|p| p.lines.as_slice()),
                    },
                    failure,
                    endpoints,
                );
            }
            return;
        }
        self.metrics.policy_connection(plan.policy, failure);
        let Some(ledger) = self.services.ledger.as_ref().filter(|_| plan.reported) else {
            return;
        };
        let (policy, failure) = match (&plan.sts, plan.fetch_failure) {
            (_, Some(fetch)) => (
                TallyPolicy::Sts {
                    id: None,
                    lines: None,
                },
                Some(fetch),
            ),
            (Some(sts), None) => (
                TallyPolicy::Sts {
                    id: Some(&sts.id),
                    lines: Some(&sts.lines),
                },
                failure,
            ),
            (None, None) => (TallyPolicy::NoPolicyFound, failure),
        };
        ledger.record_tls(&plan.domain, policy, failure, endpoints);
    }

    /// Ouvre une connexion vers `target`, avec une reconnexion en clair au même hôte si la
    /// poignée de main opportuniste échoue (décision E9) ; rend aussi l'échec TLS de la
    /// première tentative et le repli.
    async fn open_with_fallback(
        &self,
        target: &mut ConnectTarget,
        ehlo: &Domain,
        credentials: Option<&RelayCredentials>,
    ) -> (
        Result<SmtpConnection, OpenFailure>,
        Option<TlsFailure>,
        bool,
    ) {
        let provider = self.services.tls.as_deref();
        let opened =
            SmtpConnection::open(target, ehlo, provider, credentials, &self.config.timeouts).await;
        match opened {
            Err(failure) if failure.tls_failed && target.tls == TargetTls::Opportunistic => {
                target.tls = TargetTls::Plain;
                let retried =
                    SmtpConnection::open(target, ehlo, provider, None, &self.config.timeouts).await;
                (retried, failure.tls_failure, true)
            }
            other => (other, None, false),
        }
    }

    /// Connexion vers un serveur : gardée, sinon ouverte. Sous DANE, `STARTTLS` exigé et
    /// certificat vérifié par les TLSA (ou non authentifié si aucun n'est utilisable), jamais
    /// de repli ; sinon, sous une politique MTA-STS, TLS vérifié avec le nom du MX ; en
    /// `testing`, repli opportuniste (puis en clair) après un échec ; en `enforce`, jamais.
    /// `Err(répondu)` si aucune connexion (un MX écarté par DANE compte comme répondu : ses
    /// destinataires sont retenus). `required` (REQUIRETLS, sous-lot 7f) : TLS vérifié vers
    /// un MX (DANE, sinon `webpki-roots` avec son nom), jamais de repli ni de TLS non
    /// authentifié ; le relais garde son TLS vérifié.
    async fn connect(
        &self,
        host: &MxHost,
        ehlo: &Domain,
        plan: &TlsPlan,
        dane: &DaneHost,
        required: bool,
    ) -> Result<(SmtpConnection, PoolKey), bool> {
        let base = self.target_tls();
        let mx_route = self.config.relay.is_none();
        if matches!(dane, DaneHost::Failed) {
            // Lecture validée des adresses ou des TLSA en échec : MX inutilisable
            if let Some(ip) = host.addresses.first() {
                self.tally(
                    plan,
                    dane,
                    Endpoints {
                        mx: &host.name,
                        mx_ip: *ip,
                        local_ip: None,
                    },
                    Some(TlsFailure::DnssecInvalid),
                );
            }
            return Err(true);
        }
        let dane_tls = match dane {
            DaneHost::Usable { .. } => Some(TargetTls::Dane),
            DaneHost::Unusable { .. } => Some(TargetTls::Encrypted),
            _ => None,
        };
        if required && dane_tls == Some(TargetTls::Encrypted) {
            // Certificat non authentifiable : jamais pour un envoi REQUIRETLS
            return Err(true);
        }
        let sts = dane_tls.is_none() && plan.sts.is_some() && base == TargetTls::Opportunistic;
        let first = match dane_tls {
            Some(tls) => tls,
            None if sts || (required && mx_route) => TargetTls::Verified,
            None => base,
        };
        let pooled: &[TargetTls] = match (sts, plan.enforced() || required) {
            (true, true) => &[TargetTls::Verified],
            (true, false) => &[TargetTls::Verified, TargetTls::Opportunistic],
            (false, _) => std::slice::from_ref(&first),
        };
        let tlsa = match dane {
            DaneHost::Usable { tlsa, .. } => Some(tlsa.clone()),
            _ => None,
        };
        let port = self
            .config
            .relay
            .as_ref()
            .map_or(self.config.smtp_port, |r| r.port);
        let mut answered = false;
        for ip in &host.addresses {
            for tls in pooled {
                let key = PoolKey {
                    host: host.name.clone(),
                    ip: *ip,
                    tls: *tls,
                };
                if let Some(connection) = self.pool.take(&key) {
                    self.metrics.connection(true);
                    return Ok((connection, key));
                }
            }
            let credentials = match self.relay_credentials().await {
                Ok(credentials) => credentials,
                Err(error) => {
                    tracing::warn!(code = %error.code(), "identifiants du relais illisibles");
                    return Err(false);
                }
            };
            let mut target = ConnectTarget {
                host: host.name.clone(),
                ip: *ip,
                port,
                tls: first,
                source: self.source(*ip),
                dane: tlsa.clone(),
            };
            let endpoints = |local_ip| Endpoints {
                mx: &host.name,
                mx_ip: *ip,
                local_ip,
            };
            let (mut opened, mut first_failure, mut fallback) = self
                .open_with_fallback(&mut target, ehlo, credentials.as_ref())
                .await;
            let mut verified_failed = false;
            if sts {
                if let Err(failure) = &opened {
                    if let Some(tls_failure) = failure.tls_failure {
                        // Échec du TLS vérifié exigé par la politique : compté
                        verified_failed = true;
                        self.tally(plan, dane, endpoints(failure.local_ip), Some(tls_failure));
                        if !plan.enforced() && !required {
                            // testing : opportuniste, puis en clair (décision E9)
                            target.tls = TargetTls::Opportunistic;
                            let (retried, _, _) =
                                self.open_with_fallback(&mut target, ehlo, None).await;
                            opened = retried;
                            fallback = true;
                            first_failure = None;
                        }
                    }
                }
            }
            match opened {
                Ok(connection) => {
                    self.metrics.connection(false);
                    self.metrics.tls(connection.tls.is_some(), fallback);
                    if mx_route && !verified_failed {
                        let failure = match (connection.tls.is_some(), first_failure) {
                            (_, Some(failure)) => Some(failure),
                            // TLSA signés mais aucun utilisable (RFC 8460 §4.3.2)
                            (true, None) if first == TargetTls::Encrypted => {
                                Some(TlsFailure::TlsaInvalid)
                            }
                            (true, None) => None,
                            (false, None) => Some(TlsFailure::StarttlsNotSupported),
                        };
                        self.tally(plan, dane, endpoints(connection.local_ip), failure);
                    }
                    let key = PoolKey {
                        host: host.name.clone(),
                        ip: *ip,
                        tls: if verified_failed {
                            TargetTls::Opportunistic
                        } else {
                            first
                        },
                    };
                    return Ok((connection, key));
                }
                Err(failure) => {
                    answered |= failure.answered()
                        || verified_failed
                        || (required && failure.tls_failure.is_some());
                    // Échec du TLS opportuniste suivi d'un échec du repli en clair : l'échec
                    // TLS est compté (celui du TLS vérifié l'a déjà été plus haut) ; sous DANE,
                    // l'échec du TLS exigé est compté, jamais suivi d'un repli
                    if mx_route && !verified_failed {
                        let dane_failure =
                            dane_tls.is_some().then_some(failure.tls_failure).flatten();
                        if let Some(tls_failure) = first_failure.or(dane_failure) {
                            answered |= dane_failure.is_some();
                            self.tally(plan, dane, endpoints(failure.local_ip), Some(tls_failure));
                        }
                    }
                    tracing::debug!(
                        stage = stage_name(failure.stage),
                        tls = failure.tls_failure.map(TlsFailure::as_str).unwrap_or("-"),
                        "connexion à un serveur en échec"
                    );
                }
            }
        }
        Err(answered)
    }

    /// Envoi vers les MX ou le relais.
    async fn remote_job(&self, job: &Job, unreachable: &mut Option<bool>) -> Vec<Written> {
        let Some(first) = job.items.first() else {
            return Vec::new();
        };
        let destination = if self.config.relay.is_some() {
            "relay".to_string()
        } else {
            job.domain.clone()
        };
        if let Err(wait) = self.limiter.take_message(&destination) {
            let later = SystemTime::now() + wait;
            let recipients: Vec<String> = job
                .items
                .iter()
                .map(|item| item.recipient.to_sql())
                .collect();
            self.release(&job.claim, &recipients, Some(later)).await;
            return Vec::new();
        }
        let Some(_slot) = self.limiter.acquire(&destination).await else {
            return Vec::new();
        };
        let hosts = match self.hosts(&job.domain).await {
            Ok(hosts) => hosts,
            Err(failure) => {
                return Self::failed_all(
                    job,
                    AttemptStage::Dns,
                    failure.permanent,
                    failure.permanent.then_some(550),
                    Some(failure.enhanced),
                    None,
                    None,
                )
            }
        };
        // `TLS-Required: No` (RFC 8689 §4.2.2, décision W13) : ni MTA-STS ni DANE, TLS
        // opportuniste ; rien n'est compté aux rapports TLS
        let demand = TlsDemand::of(first);
        if demand == TlsDemand::Optional {
            self.metrics.tls_required_no(job.items.len());
        }
        // MTA-STS (MX seulement) : MX retenus et TLS décidés par la politique du domaine
        let plan = if demand == TlsDemand::Optional {
            TlsPlan::unreported(&job.domain)
        } else if self.config.relay.is_none() {
            self.tls_plan(&job.domain).await
        } else {
            TlsPlan::none(&job.domain)
        };
        // DANE (MX seulement) : politique de chaque MX d'un domaine signé
        let dane = if demand == TlsDemand::Optional {
            Ok((vec![DaneHost::Insecure; hosts.len()], false))
        } else {
            self.dane_hosts(&job.domain, &hosts).await
        };
        let (dane, mx_secure) = match dane {
            Ok(dane) => dane,
            Err(()) => {
                if let Some((host, ip)) = hosts
                    .first()
                    .and_then(|host| host.addresses.first().map(|ip| (host, *ip)))
                {
                    self.tally(
                        &plan,
                        &DaneHost::Failed,
                        Endpoints {
                            mx: &host.name,
                            mx_ip: ip,
                            local_ip: None,
                        },
                        Some(TlsFailure::DnssecInvalid),
                    );
                }
                self.metrics.dane_held(job.items.len());
                tracing::info!(
                    destination = %domain_label(&self.config, &job.domain),
                    outcome = "dnssec_failed",
                    "politique TLS de l'envoi : lecture validée des MX en échec, destinataires retenus"
                );
                return Self::failed_all(
                    job,
                    AttemptStage::Dns,
                    false,
                    None,
                    Some("4.4.3"),
                    Some("DANE: DNSSEC lookup failed".to_string()),
                    None,
                );
            }
        };
        let dane_involved = dane
            .iter()
            .any(|host| host.protected() || matches!(host, DaneHost::Failed));
        let hosts: Vec<(MxHost, DaneHost)> = hosts.into_iter().zip(dane).collect();
        let hosts = match plan.sts.as_ref().filter(|_| plan.enforced()) {
            Some(policy) => {
                // DANE prime sur MTA-STS : un MX protégé par ses TLSA est retenu
                let (allowed, refused): (Vec<_>, Vec<_>) = hosts
                    .into_iter()
                    .partition(|(host, dane)| dane.protected() || policy.policy.allows(&host.name));
                if allowed.is_empty() {
                    if let Some((host, ip)) = refused
                        .first()
                        .and_then(|(host, _)| host.addresses.first().map(|ip| (host, *ip)))
                    {
                        self.tally(
                            &plan,
                            &DaneHost::Insecure,
                            Endpoints {
                                mx: &host.name,
                                mx_ip: ip,
                                local_ip: None,
                            },
                            Some(TlsFailure::ValidationFailure),
                        );
                    }
                    self.metrics.sts_held(job.items.len());
                    tracing::info!(
                        destination = %domain_label(&self.config, &job.domain),
                        policy = plan.label(),
                        outcome = "no_mx_match",
                        "politique TLS de l'envoi : aucun MX conforme, destinataires retenus"
                    );
                    return Self::failed_all(
                        job,
                        AttemptStage::Tls,
                        false,
                        Some(451),
                        Some("4.7.5"),
                        Some("MTA-STS: no MX matches policy".to_string()),
                        None,
                    );
                }
                allowed
            }
            None => hosts,
        };
        // REQUIRETLS (MX seulement ; le relais est vérifié par son TLS) : MX au nom validé
        let hosts = if demand.required() && self.config.relay.is_none() {
            let allowed: Vec<(MxHost, DaneHost)> = hosts
                .into_iter()
                .filter(|(host, dane)| requiretls_host(mx_secure, plan.sts.as_deref(), host, dane))
                .collect();
            if allowed.is_empty() {
                self.metrics.requiretls_held(false, job.items.len());
                tracing::info!(
                    destination = %domain_label(&self.config, &job.domain),
                    outcome = "no_validated_mx",
                    "REQUIRETLS : aucun MX au nom validé, destinataires retenus"
                );
                return Self::failed_all(
                    job,
                    AttemptStage::Tls,
                    false,
                    Some(451),
                    Some("4.7.10"),
                    Some("REQUIRETLS: no MX with a validated name".to_string()),
                    None,
                );
            }
            allowed
        } else {
            hosts
        };
        if plan.policy != ConnectionPolicy::None || plan.fetch_failure.is_some() || dane_involved {
            tracing::info!(
                destination = %domain_label(&self.config, &job.domain),
                policy = plan.label(),
                mx = hosts.len(),
                dane = hosts.iter().filter(|(_, dane)| dane.protected()).count(),
                "politique TLS de l'envoi"
            );
        }
        let Some(ehlo) = Domain::parse(&self.config.hostname) else {
            return Self::failed_all(job, AttemptStage::Connect, false, None, None, None, None);
        };
        let from = match first.envelope_from.as_deref() {
            Some(address) => match Mailbox::parse(address) {
                Some(mailbox) => ReversePath::Mailbox(mailbox),
                None => {
                    return Self::failed_all(
                        job,
                        AttemptStage::Mail,
                        true,
                        Some(553),
                        Some("5.1.7"),
                        None,
                        None,
                    )
                }
            },
            None => ReversePath::Null,
        };
        // Destinataires de l'enveloppe ; une adresse illisible échoue seule (5.1.3)
        let mut written: Vec<Option<Written>> = job.items.iter().map(|_| None).collect();
        let mut plans = Vec::new();
        let mut planned = Vec::new();
        for (index, item) in job.items.iter().enumerate() {
            match Mailbox::parse(&item.address) {
                Some(mailbox) => {
                    plans.push(RcptPlan {
                        path: ForwardPath::Mailbox(mailbox),
                        notify: notify(item),
                        orcpt: orcpt(item),
                    });
                    planned.push(index);
                }
                None => {
                    written[index] = Some(Written::Failed(FailedItem {
                        recipient: item.recipient.to_sql(),
                        permanent: true,
                        stage: AttemptStage::Rcpt,
                        code: Some(553),
                        enhanced: Some("5.1.3".into()),
                        text: None,
                        host: None,
                    }));
                }
            }
        }
        let prefix = first.prefix.clone().unwrap_or_default();
        let envelope = Envelope {
            from,
            recipients: plans,
            size: u64::try_from(first.size).unwrap_or(0) + prefix.len() as u64,
            eight_bit: first.eight_bit,
            smtputf8: first.smtputf8,
            ret: Some(match first.dsn.ret {
                DsnReturn::Full => DsnRet::Full,
                DsnReturn::Hdrs => DsnRet::Headers,
            }),
            envid: first.dsn.envid.clone(),
            requiretls: demand.required(),
        };
        let mut connected = None;
        let mut answered = false;
        // Serveur joint en TLS vérifié qui n'annonce pas REQUIRETLS (RFC 8689 §4.2.1)
        let mut unsupported = false;
        for (host, dane) in &hosts {
            match self
                .connect(host, &ehlo, &plan, dane, demand.required())
                .await
            {
                Ok((connection, key)) => {
                    if demand == (TlsDemand::Required { announced: true })
                        && !connection.extensions.requiretls
                    {
                        // MX suivant ; la connexion reste utilisable pour les autres envois
                        unsupported = true;
                        answered = true;
                        if let Some(extra) = self.pool.put(key, connection) {
                            extra.quit().await;
                        }
                        continue;
                    }
                    connected = Some((connection, key));
                    break;
                }
                Err(replied) => answered |= replied,
            }
        }
        let Some((mut connection, key)) = connected else {
            if !answered {
                self.metrics.unreachable();
            }
            let mut failed = if demand.required() {
                // Aucun serveur conforme : retenus, jamais envoyés sans REQUIRETLS ; à
                // l'expiration, 5.7.30 ou 5.7.10 (fn::mail_queue_expired_status)
                self.metrics.requiretls_held(unsupported, job.items.len());
                tracing::info!(
                    destination = %domain_label(&self.config, &job.domain),
                    outcome = if unsupported { "unsupported" } else { "no_verified_tls" },
                    "REQUIRETLS : aucun serveur conforme, destinataires retenus"
                );
                let (enhanced, text) = if unsupported {
                    (
                        "4.7.30",
                        "REQUIRETLS: not supported by the receiving server",
                    )
                } else {
                    ("4.7.10", "REQUIRETLS: no server with verified TLS")
                };
                Self::failed_all(
                    job,
                    AttemptStage::Tls,
                    false,
                    Some(451),
                    Some(enhanced),
                    Some(text.to_string()),
                    None,
                )
            } else if dane_involved && answered {
                // Aucun MX joint en TLS conforme à ses TLSA : retenus, jamais envoyés en clair
                self.metrics.dane_held(job.items.len());
                Self::failed_all(
                    job,
                    AttemptStage::Tls,
                    false,
                    Some(451),
                    Some("4.7.5"),
                    Some("DANE: no MX with valid TLS".to_string()),
                    None,
                )
            } else if plan.enforced() && answered {
                // Aucun MX joint en TLS vérifié : retenus, jamais envoyés en clair
                self.metrics.sts_held(job.items.len());
                Self::failed_all(
                    job,
                    AttemptStage::Tls,
                    false,
                    Some(451),
                    Some("4.7.5"),
                    Some("MTA-STS: no MX with valid TLS".to_string()),
                    None,
                )
            } else {
                Self::failed_all(job, AttemptStage::Connect, false, None, None, None, None)
            };
            for (index, slot) in written.into_iter().enumerate() {
                if let Some(item) = slot {
                    failed[index] = item;
                }
            }
            // Destination injoignable : suspension (décision E7) ; attachée au lot écrit
            *unreachable = Some(!answered);
            return failed;
        };
        let stream = match self.message_stream(first).await {
            Ok(stream) => stream,
            Err(error) => {
                if connection.reset().await {
                    let _ = self.pool.put(key, connection);
                }
                return self.content_failed(job, &first.submission.to_sql(), &error);
            }
        };
        let policy = match key.tls {
            TargetTls::Dane | TargetTls::Encrypted => "tlsa",
            _ if plan.sts.is_some() => "sts",
            _ => "none",
        };
        let tls = connection.tls.map(|info| TlsInfo {
            version: Some(info.version.to_string()),
            verified: info.verified,
            policy: self.config.relay.is_none().then(|| policy.to_string()),
        });
        let dsn_offered = connection.extensions.dsn;
        if envelope.requiretls && connection.extensions.requiretls {
            self.metrics.requiretls_sent();
        }
        let host = connection.host.clone();
        let result = connection.send(&envelope, prefix.as_bytes(), stream).await;
        if result.content_failed {
            return self.content_failed(
                job,
                &first.submission.to_sql(),
                &MailError::Unavailable("flux du contenu interrompu".into()),
            );
        }
        if result.reusable {
            if let Some(extra) = self.pool.put(key, connection) {
                extra.quit().await;
            }
        }
        for (position, outcome) in planned.into_iter().zip(result.recipients) {
            let item = &job.items[position];
            written[position] = Some(match outcome {
                RecipientOutcome::Accepted { reply } => Written::Delivered(DeliveredItem {
                    recipient: item.recipient.to_sql(),
                    outcome: if !dsn_offered && wants_success(item) {
                        QueueOutcome::Relayed
                    } else {
                        QueueOutcome::Delivered
                    },
                    host: Some(host.clone()),
                    code: Some(i64::from(reply.code())),
                    enhanced: reply.status().map(|s| s.to_string()),
                    tls: tls.clone(),
                    at: Some(MailDatetime::now()),
                }),
                RecipientOutcome::Refused {
                    stage,
                    reply,
                    permanent,
                    enhanced,
                } => Written::Failed(FailedItem {
                    recipient: item.recipient.to_sql(),
                    permanent,
                    stage,
                    code: reply.as_ref().map(|r| i64::from(r.code())),
                    enhanced,
                    text: reply.as_ref().map(remote_text).filter(|t| !t.is_empty()),
                    host: Some(host.clone()),
                }),
            });
        }
        written
            .into_iter()
            .map(|slot| slot.unwrap_or(Written::Released))
            .collect()
    }

    /// Réputation anti-spam (lot 11) : un destinataire à qui le titulaire d'un compte vient
    /// d'écrire pourra lui répondre. Seuls les dépôts authentifiés comptent, jamais un transfert,
    /// une réponse d'absence, un avis ni l'envoi d'un module.
    async fn count_sent(&self, job: &Job, done: &[String]) {
        let Some(engine) = self.services.pipeline.spam() else {
            return;
        };
        let sent: Vec<SentTo> = job
            .items
            .iter()
            .filter(|item| item.origin == SubmissionOrigin::Submission)
            .filter(|item| done.contains(&item.recipient.to_sql()))
            .filter_map(|item| {
                Some(SentTo {
                    tenant: item.tenant.clone(),
                    account: item.account.as_ref()?.to_sql(),
                    address: item.address.clone(),
                })
            })
            .collect();
        if !sent.is_empty() {
            engine.record_sent(&sent).await;
        }
    }

    /// Écrit les résultats d'une transaction, produit les avis dus, journalise.
    async fn write(
        &self,
        job: &Job,
        written: Vec<Written>,
        unreachable: Option<bool>,
        started: Instant,
    ) {
        let mut delivered = Vec::new();
        let mut failed = Vec::new();
        let mut released = Vec::new();
        for (item, result) in job.items.iter().zip(written) {
            match result {
                Written::Delivered(value) => delivered.push(value),
                Written::Failed(value) => failed.push(value),
                Written::Released => released.push(item.recipient.to_sql()),
            }
        }
        let mut dues: Vec<DsnDue> = Vec::new();
        let mut done: Vec<String> = Vec::new();
        let stage = failed.first().map(|f| f.stage);
        // Tous connus dès maintenant : une panne pendant un lot ne rend pas les suivants
        let delivered_to = delivered.iter().map(|d| d.recipient.clone());
        let settled: Vec<String> = delivered_to
            .chain(failed.iter().map(|f| f.recipient.clone()))
            .collect();
        self.settle(&job.claim, &settled);
        if !delivered.is_empty() {
            for item in &delivered {
                match item.outcome {
                    QueueOutcome::Delivered => self.metrics.delivered(job.local),
                    QueueOutcome::Relayed => self.metrics.relayed(),
                }
            }
            for items in delivered.chunks(WRITE_BATCH) {
                let recorded = self.persist(job, Outcome::Delivered(items.to_vec())).await;
                dues.extend(recorded.dsn);
                done.extend(recorded.done);
            }
            self.count_sent(job, &done).await;
        }
        if !failed.is_empty() {
            for item in &failed {
                if item.permanent {
                    self.metrics.failed(item.stage);
                } else {
                    self.metrics.retried(item.stage);
                }
            }
            let destination = match (job.local, self.config.relay.is_some(), unreachable) {
                (false, false, Some(unreachable)) => Some(DestinationFailure {
                    domain: job.domain.clone(),
                    unreachable,
                    stage: Some(AttemptStage::Connect),
                }),
                (false, false, None)
                    if stage != Some(AttemptStage::Dns) && stage != Some(AttemptStage::Content) =>
                {
                    // Le serveur a répondu : compteur de la destination remis à zéro
                    Some(DestinationFailure {
                        domain: job.domain.clone(),
                        unreachable: false,
                        stage: None,
                    })
                }
                _ => None,
            };
            // Compteur de la destination tenu une seule fois par transaction (premier lot)
            let mut destination = destination;
            for items in failed.chunks(WRITE_BATCH) {
                let outcome = Outcome::Failed(items.to_vec(), destination.take());
                dues.extend(self.persist(job, outcome).await.dsn);
            }
        }
        if !released.is_empty() {
            self.release(&job.claim, &released, None).await;
        }
        let millis = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        if !job.local {
            self.metrics.transaction(millis);
        }
        let destination = domain_label(&self.config, &job.domain);
        tracing::info!(
            submission = %job.items.first().map(|i| i.submission.to_sql()).unwrap_or_default(),
            recipients = job.items.len(),
            destination = %destination,
            route = if job.local { "local" } else if self.config.relay.is_some() { "relay" } else { "mx" },
            stage = stage.map(stage_name).unwrap_or("data"),
            duration_ms = millis,
            "transaction d'envoi"
        );
        self.produce_dsn(&dues, &job.items).await;
    }

    /// Un appel d'écriture, conflits rejoués.
    async fn record(&self, claim: &str, outcome: &Outcome) -> MailResult<Recorded> {
        let store = &self.services.store;
        let sent = outcome.recipients();
        let (dsn, lost, expired) = match outcome {
            Outcome::Delivered(items) => {
                let params = QueueCompleteParams {
                    claim: claim.to_string(),
                    items: items.clone(),
                };
                let result =
                    in_time(WRITE_REPLAY.run(|| store.queue_complete(params.clone()))).await?;
                (result.dsn, result.lost, 0)
            }
            Outcome::Failed(items, destination) => {
                let params = QueueFailParams {
                    claim: claim.to_string(),
                    items: items.clone(),
                    destination: destination.clone(),
                };
                let result = in_time(WRITE_REPLAY.run(|| store.queue_fail(params.clone()))).await?;
                let expired = result
                    .items
                    .iter()
                    .filter(|item| item.state == RecipientState::Expired)
                    .count();
                (result.dsn, result.lost, expired)
            }
        };
        let lost: Vec<String> = lost.iter().map(ToSql::to_sql).collect();
        Ok(Recorded {
            lost: lost.len(),
            done: sent.into_iter().filter(|r| !lost.contains(r)).collect(),
            expired,
            dsn,
        })
    }

    /// Écrit des résultats connus : le message est parti, il ne doit pas repartir.
    ///
    /// * Panne : gardés en mémoire et réécrits tant que la base ne les prend pas, dans le travail
    ///   qui les a envoyés (`max_connections` travaux au plus, qui bloquent alors toute
    ///   réservation).
    /// * Refus : lot repris un destinataire à la fois, puis celui qui est refusé sous sa forme
    ///   réduite ; refusé encore, il est mis de côté et le travail finit.
    async fn persist(&self, job: &Job, outcome: Outcome) -> Recorded {
        let mut written = Recorded::default();
        let mut queue = VecDeque::from([(outcome, false)]);
        let mut tries = REFUSAL_TRIES;
        while let Some((outcome, reduced)) = queue.pop_front() {
            let recipients = outcome.recipients();
            let result = self.insist(job, &outcome, tries).await;
            tries = if result.is_ok() { tries } else { 1 };
            match result {
                Ok(recorded) => {
                    self.metrics.recorded(recorded.lost, recorded.expired);
                    self.untrack(&job.claim, &recipients);
                    written.done.extend(recorded.done);
                    written.dsn.extend(recorded.dsn);
                }
                Err(_) if recipients.len() > 1 => {
                    for one in outcome.split().into_iter().rev() {
                        queue.push_front((one, false));
                    }
                }
                Err(_) if !reduced => queue.push_front((outcome.reduced(), true)),
                Err(error) => {
                    tracing::error!(code = %error.code(), "résultat d'envoi refusé par la base même réduit : mis de côté, le message ne repart pas tant que ce nœud vit");
                    let mut aside = self.aside.lock().unwrap_or_else(PoisonError::into_inner);
                    aside.push_back((job.claim.clone(), outcome));
                    self.metrics.set_aside(aside.len());
                    self.metrics.result_refused();
                }
            }
        }
        written
    }

    /// Écriture reprise tant que la base est en panne ; `Err` : refus rendu `tries` fois de suite.
    async fn insist(&self, job: &Job, outcome: &Outcome, tries: u32) -> MailResult<Recorded> {
        let account = job.items.first().and_then(|item| item.account.as_ref());
        let mut pause = RESULT_RETRY_FIRST;
        let mut waiting = None;
        let mut refusals = 0;
        loop {
            let error = {
                let _turn = self.preparer.turns.take(account).await;
                match self.record(&job.claim, outcome).await {
                    Ok(recorded) => return Ok(recorded),
                    Err(error) => error,
                }
            };
            self.metrics.result_write_failure();
            if error.code() == "MAIL_QUEUE_CLAIM_LOST" {
                let lost = outcome.recipients().len();
                if waiting.is_some() {
                    tracing::warn!(recipients = lost, "résultat d'envoi déjà écrit, ou réservation reprise par un autre nœud pendant la panne : message peut-être envoyé deux fois");
                } else {
                    tracing::warn!(recipients = lost, "réservation perdue avant l'écriture du résultat : message peut-être envoyé deux fois");
                }
                return Ok(Recorded {
                    lost,
                    ..Recorded::default()
                });
            }
            if error.is_refusal() {
                refusals += 1;
                if refusals >= tries {
                    return Err(error);
                }
            } else {
                refusals = 0;
            }
            if waiting.is_none() {
                tracing::warn!(code = %error.code(), "résultat d'envoi gardé en mémoire, réécrit au retour de la base");
                waiting = Some(self.metrics.result_waiting());
            }
            tokio::select! {
                _ = tokio::time::sleep(pause) => pause = (pause * 2).min(RESULT_RETRY_MAX),
                _ = self.closing.notified() => pause = RESULT_RETRY_FIRST,
            }
        }
    }

    /// Réessaie des résultats mis de côté, chacun une fois au plus, jusqu'à `refusals` refus ;
    /// faux si la base est en panne. Un avis dû est repris par [`Self::recover_dsn`].
    async fn retry_aside(&self, refusals: usize) -> bool {
        let aside = || self.aside.lock().unwrap_or_else(PoisonError::into_inner);
        let mut refused = 0;
        let count = aside().len();
        for _ in 0..count {
            // Retiré après l'essai seulement : un arrêt pendant l'essai ne le perd pas
            let Some((claim, outcome)) = aside().front().cloned() else {
                break;
            };
            let again = match self.record(&claim, &outcome).await {
                Ok(recorded) => {
                    self.metrics.recorded(recorded.lost, recorded.expired);
                    None
                }
                Err(error) if error.code() == "MAIL_QUEUE_CLAIM_LOST" => {
                    self.metrics.recorded(outcome.recipients().len(), 0);
                    None
                }
                Err(error) if error.is_refusal() => Some(outcome.clone()),
                Err(_) => return false,
            };
            let mut aside = aside();
            aside.pop_front();
            if let Some(outcome) = again {
                aside.push_back((claim, outcome));
                refused += 1;
            } else {
                self.untrack(&claim, &outcome.recipients());
            }
            self.metrics.set_aside(aside.len());
            if refused == refusals {
                break;
            }
        }
        true
    }

    async fn produce_dsn(&self, dues: &[DsnDue], items: &[ClaimedRecipient]) {
        for due in dues {
            let object = items
                .iter()
                .find(|item| item.submission == due.submission)
                .and_then(|item| item.content.object.as_ref())
                .map(ToSql::to_sql);
            self.produce_one(due, object.as_deref()).await;
        }
    }

    /// Avis finaux restés dus (dépôt de l'avis en panne, nœud arrêté avant de le produire) : repris
    /// ici ; un avis non produit reste dû pour la reprise suivante.
    async fn recover_dsn(&self) {
        let pending = match in_time(
            self.services
                .store
                .queue_dsn_pending(DsnPendingParams::default()),
        )
        .await
        {
            Ok(pending) => pending,
            Err(error) => {
                tracing::warn!(code = %error.code(), "lecture des avis dus en échec");
                return;
            }
        };
        for item in pending.dsn {
            let object = item.object.as_ref().map(ToSql::to_sql);
            let due = DsnDue {
                submission: item.submission,
                action: item.action,
                recipients: item.recipients,
            };
            self.produce_one(&due, object.as_deref()).await;
        }
    }

    async fn produce_one(&self, due: &DsnDue, object: Option<&str>) {
        let mut attempt = 0;
        loop {
            attempt += 1;
            match self.dsn.produce(due, object).await {
                Ok(DsnOutcome::Delivered | DsnOutcome::Queued) => {
                    self.metrics.dsn(true);
                    break;
                }
                Ok(DsnOutcome::Suppressed) => {
                    self.metrics.dsn(false);
                    break;
                }
                Err(error) if error.is_retryable() && attempt < 3 => {
                    tokio::time::sleep(Duration::from_millis(200 * attempt)).await;
                }
                Err(error) => {
                    self.metrics.dsn(false);
                    tracing::warn!(code = %error.code(), "avis de non-remise non produit : repris plus tard");
                    break;
                }
            }
        }
    }

    async fn release(&self, claim: &str, recipients: &[String], not_before: Option<SystemTime>) {
        if recipients.is_empty() {
            return;
        }
        for batch in recipients.chunks(500) {
            let params = QueueReleaseParams {
                claim: claim.to_string(),
                recipients: batch.to_vec(),
                not_before: not_before.and_then(|at| {
                    let seconds = at.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs();
                    MailDatetime::from_timestamp(i64::try_from(seconds).ok()?, 0)
                }),
            };
            let store = &self.services.store;
            match in_time(WRITE_REPLAY.run(|| store.queue_release(params.clone()))).await {
                Ok(result) => self
                    .metrics
                    .released(usize::try_from(result.released).unwrap_or(0)),
                // Plus tenus (annulés, arrêtés ou repris) : rien à rendre
                Err(error) if error.code() == "MAIL_QUEUE_CLAIM_LOST" => {
                    tracing::debug!("destinataires déjà soldés ou repris : rien à rendre");
                }
                // Non envoyés : repris à l'expiration du bail
                Err(error) => {
                    tracing::warn!(code = %error.code(), "destinataires non rendus à la file");
                }
            }
        }
        self.untrack(claim, recipients);
    }

    /// Baux renouvelés pour les destinataires en cours ; faux si la base ne l'a pas fait.
    async fn renew(&self) -> bool {
        let snapshot: Vec<(String, Vec<String>)> = {
            let inflight = self.inflight.lock().unwrap_or_else(PoisonError::into_inner);
            inflight
                .iter()
                .map(|(claim, set)| (claim.clone(), set.keys().cloned().collect()))
                .collect()
        };
        for (claim, recipients) in snapshot {
            for batch in recipients.chunks(500) {
                let renewed = in_time(self.services.store.queue_renew(QueueRenewParams {
                    claim: claim.clone(),
                    recipients: batch.to_vec(),
                    lease_seconds: Some(i64::try_from(self.config.lease.as_secs()).unwrap_or(600)),
                }))
                .await;
                match renewed {
                    Ok(renewed) => {
                        let lost: Vec<String> = renewed.lost.iter().map(ToSql::to_sql).collect();
                        self.untrack(&claim, &lost);
                    }
                    Err(error) if error.code() == "MAIL_QUEUE_CLAIM_LOST" => {
                        self.untrack(&claim, batch);
                    }
                    Err(error) => {
                        tracing::warn!(code = %error.code(), "baux d'envoi non renouvelés : aucune réservation d'ici là");
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Arrêt propre : destinataires non envoyés rendus sans essai compté. Un résultat connu mais
    /// toujours pas écrit n'est pas rendu : son bail expirera, et le message repartira peut-être.
    async fn release_all(&self) {
        let last = self.retry_aside(usize::MAX);
        let _ = tokio::time::timeout(RELEASE_GRACE, last).await;
        let snapshot: Vec<(String, HashMap<String, bool>)> = {
            let inflight = self.inflight.lock().unwrap_or_else(PoisonError::into_inner);
            inflight
                .iter()
                .map(|(claim, set)| (claim.clone(), set.clone()))
                .collect()
        };
        let mut unwritten = 0;
        let mut open = Vec::new();
        for (claim, recipients) in snapshot {
            let (settled, unsent): (Vec<_>, Vec<_>) =
                recipients.into_iter().partition(|(_, settled)| *settled);
            unwritten += settled.len();
            let unsent: Vec<String> = unsent.into_iter().map(|(id, _)| id).collect();
            open.push((claim, unsent));
        }
        if unwritten > 0 {
            tracing::error!(recipients = unwritten, "arrêt sans avoir pu écrire des résultats d'envoi : messages peut-être envoyés deux fois");
        }
        let release = async {
            for (claim, recipients) in &open {
                self.release(claim, recipients, None).await;
            }
        };
        if tokio::time::timeout(RELEASE_GRACE, release).await.is_err() {
            tracing::warn!("destinataires non rendus à la file : base sans réponse");
        }
    }
}
