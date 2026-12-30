// SPDX-License-Identifier: AGPL-3.0-only

//! Envoi des rapports émis (lot 7, sous-lot 7c ; plan §7.4).
//!
//! Chaque passage de la tâche `mail.report_send` ([`ReportSender::run`]) lit les travaux dus
//! (`fn::mail_report_due` : jour UTC clos depuis une heure, domaine, sorte), relit leurs comptes
//! par pages (`fn::mail_report_rows_read`, [`MAX_ROWS`] au plus), écrit le document hors de la
//! boucle asynchrone par `lyxal_mail_proto::report::write` (XML DMARC ou JSON TLS, gzip), puis le
//! remet à deux destinations au plus :
//!
//! * DMARC : adresses `mailto:` de `rua=` de la politique notée (suffixe `!<taille>` respecté) ;
//!   une adresse d'un autre domaine d'organisation que la politique n'est servie que si le TXT
//!   `<domaine>._report._dmarc.<domaine de l'adresse>` l'autorise (RFC 7489 §7.1) ;
//! * TLS : adresses `rua=` du TXT `_smtp._tls.<domaine>` relu à l'envoi (RFC 8460 §3) : `mailto:`
//!   par la file, `https:` par `lyxal_outbound` ([`OutboundReportPoster`] : destination choisie,
//!   contrôle SSRF complet, aucune redirection, un seul essai).
//!
//! Un message passe par la file d'envoi sous l'origine `report` (expéditeur `[reports] from`,
//! signature DKIM du domaine, compteur `report_messages` de l'installation), sous une clé
//! d'idempotence tirée de la sorte, du domaine, du jour et du rang de la destination : un passage
//! repris après une panne ne dépose jamais deux fois. L'issue est notée par
//! `fn::mail_report_sent` : `sent` dès qu'une destination est servie, `skipped` sans destination
//! utilisable, `failed` sinon (repris une heure plus tard, abandonné au troisième essai).
//!
//! Rien n'est journalisé du contenu d'un rapport ni de ses destinations : une ligne par rapport
//! (sorte, empreinte courte du domaine, lignes, issue) ; le résultat de la tâche ne porte que des
//! nombres.

use async_trait::async_trait;
use bytes::Bytes;
use lyxal_mail_proto::report::dmarc::{
    AggregateReport, Alignment as ReportAlignment, AuthResults, DateRange, Disposition,
    DkimAuthResult, DmarcStatus, Identifiers, Policy, PolicyEvaluated, PolicyOverride,
    PolicyOverrideReason, PolicyPublished, Record, ReportMetadata, Row, SpfAuthResult, SpfScope,
    SpfStatus,
};
use lyxal_mail_proto::report::tlsrpt::{
    DateRange as TlsDateRange, FailureDetails, FailureType, PolicyDetails, PolicyResult,
    PolicyType, Summary, TlsReport,
};
use lyxal_mail_proto::report::write::{gzip, ReportMessage};
use lyxal_mail_proto::report::ReportKind as ProtoKind;
use lyxal_mail_proto::tls_policy::discover_tlsrpt;
use lyxal_outbound::{
    header::HeaderValue, Body, Destination, Effect, HostRule, HttpSettings, HttpVersion, Method,
    OutboundClient, OutboundError, OutboundRequest, RetryPolicy,
};
use lyxal_surreal::ToSql;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio_util::sync::CancellationToken;

use crate::auth::OrganizationalDomain;
use crate::dns::MailResolver;
use crate::error::{MailError, MailResult};
use crate::ingest::MailIngest;
use crate::models::{
    DmarcPublished, EmittedRow, ReportDueParams, ReportJob, ReportKind, ReportRowsReadParams,
    ReportSentParams, SubmissionBeginParams, SubmissionOrigin, SubmissionRecipient,
};
use crate::store::MailStore;

/// Travaux lus par appel de `fn::mail_report_due`.
const DUE_LIMIT: i64 = 100;
/// Appels de `fn::mail_report_due` au plus par passage.
const DUE_ROUNDS: usize = 10;
/// Comptes lus par page.
const PAGE: i64 = 1_000;
/// Comptes au plus dans un rapport (au-delà, rapport envoyé avec les premiers, compté).
pub const MAX_ROWS: usize = 10_000;
/// Destinations servies au plus par rapport (plan §7.4).
pub const MAX_DESTINATIONS: usize = 2;
/// Délai d'un envoi HTTPS d'un rapport TLS.
const POST_TIMEOUT: Duration = Duration::from_secs(30);
/// `User-Agent` des envois HTTPS.
const USER_AGENT: &str = "lyxal-mail";
/// Secondes d'un jour.
const DAY: i64 = 86_400;

/// Organisation qui rapporte (`[reports]` de l'hôte).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportIdentity {
    /// Nom de l'organisation (`org_name`, `organization-name`).
    pub organization: String,
    /// Adresse de contact (`email`, `contact-info`).
    pub contact: String,
    /// Expéditeur des messages de rapport : un expéditeur des modules d'un domaine actif.
    pub from: String,
}

impl ReportIdentity {
    /// Domaine qui rapporte (`Submitter`) : domaine de l'expéditeur.
    pub fn submitter(&self) -> &str {
        self.from
            .rsplit_once('@')
            .map_or(self.from.as_str(), |(_, domain)| domain)
    }
}

/// Envoi HTTPS d'un rapport TLS (`application/tlsrpt+gzip`, RFC 8460 §5.4).
#[async_trait]
pub trait ReportPoster: Send + Sync {
    /// Envoie `body` à `url` ; vrai si le service l'a accepté (`2xx`).
    async fn post(&self, url: &str, body: Vec<u8>) -> bool;
}

/// Envoi par le client sortant commun `lyxal_outbound` (§11.6 des standards) : destination
/// choisie par un tiers (`UserChosen`, tout hôte public, résolution vérifiée et épinglée,
/// réseaux internes refusés), TLS `WebPki` de `lyxal_crypto`, aucune redirection, un seul essai
/// (la reprise est celle du travail, une heure plus tard).
pub struct OutboundReportPoster {
    client: OutboundClient,
}

impl OutboundReportPoster {
    /// Réglages du client.
    pub fn settings() -> HttpSettings {
        HttpSettings {
            connect_timeout: Duration::from_secs(10),
            request_timeout: POST_TIMEOUT,
            max_response_bytes: 4_096,
            retry: RetryPolicy::NONE,
            version: HttpVersion::Http1,
            system_proxy: false,
        }
    }

    /// Envoi de production.
    pub fn new() -> Result<Self, OutboundError> {
        Ok(Self {
            client: OutboundClient::new(USER_AGENT, Self::settings())?,
        })
    }

    /// Envoi sur un client déjà construit (essais : `OutboundClient::for_local_tests`).
    pub fn with_client(client: OutboundClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl ReportPoster for OutboundReportPoster {
    async fn post(&self, url: &str, body: Vec<u8>) -> bool {
        let request = OutboundRequest::new(
            "mail.report_post",
            Method::POST,
            Destination::UserChosen {
                url,
                hosts: HostRule::AnyPublic,
                allowed_hosts: &[],
            },
        )
        .effect(Effect::Write)
        .body(Body::bytes(
            HeaderValue::from_static("application/tlsrpt+gzip"),
            body,
        ))
        .max_attempts(1);
        match self.client.send(request).await {
            Ok(response) => (200..300).contains(&response.status),
            Err(error) => {
                tracing::debug!(failure = ?error.failure, "rapport TLS non remis en HTTPS");
                false
            }
        }
    }
}

/// Résultat d'un passage de [`ReportSender::run`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReportSendReport {
    /// Travaux traités.
    pub jobs: u64,
    /// Rapports remis à au moins une destination.
    pub sent: u64,
    /// Rapports sans destination utilisable.
    pub skipped: u64,
    /// Rapports en échec (repris une heure plus tard, ou abandonnés au troisième essai).
    pub failed: u64,
    /// Messages déposés dans la file.
    pub messages: u64,
    /// Envois HTTPS acceptés.
    pub posts: u64,
    /// Rapports limités à leurs [`MAX_ROWS`] premiers comptes.
    pub truncated: u64,
}

/// Destination d'un rapport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// Adresse de courrier, avec la taille maximale demandée (`!<taille>`).
    Mail {
        address: String,
        max_size: Option<u64>,
    },
    /// Adresse HTTPS (TLS-RPT).
    Https(String),
}

/// Issue d'une destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Served {
    /// Remise faite.
    Yes,
    /// Destination définitivement inutilisable (adresse illisible, autorisation absente, taille).
    Never,
    /// Échec à reprendre (DNS, file, HTTPS).
    Later,
}

/// Cumuls des passages du nœud, pour `/metrics` de l'hôte (nombres seulement).
#[derive(Debug, Default)]
struct SendCounters {
    passes: AtomicU64,
    pass_errors: AtomicU64,
    jobs: AtomicU64,
    sent: AtomicU64,
    skipped: AtomicU64,
    failed: AtomicU64,
    messages: AtomicU64,
    posts: AtomicU64,
    truncated: AtomicU64,
}

/// Envoi des rapports émis (tâche `mail.report_send` de l'hôte).
#[derive(Clone)]
pub struct ReportSender {
    store: MailStore,
    ingest: MailIngest,
    resolver: Arc<dyn MailResolver>,
    organizational: Arc<dyn OrganizationalDomain>,
    identity: Arc<ReportIdentity>,
    poster: Option<Arc<dyn ReportPoster>>,
    counters: Arc<SendCounters>,
}

impl ReportSender {
    /// Envoi sous la session système `store` (compte de service : origine `report`), dépôt par
    /// `ingest`, DNS par `resolver`, domaines d'organisation par `organizational`. Sans
    /// `poster`, une adresse `https:` n'est pas servie.
    pub fn new(
        store: MailStore,
        ingest: MailIngest,
        resolver: Arc<dyn MailResolver>,
        organizational: Arc<dyn OrganizationalDomain>,
        identity: ReportIdentity,
        poster: Option<Arc<dyn ReportPoster>>,
    ) -> Self {
        Self {
            store,
            ingest,
            resolver,
            organizational,
            identity: Arc::new(identity),
            poster,
            counters: Arc::new(SendCounters::default()),
        }
    }

    /// Cumuls des passages de ce nœud depuis son démarrage (`/metrics` de l'hôte) : passages,
    /// passages arrêtés par une erreur, travaux, rapports remis, sans destination, en échec,
    /// tronqués, messages déposés, envois HTTPS ; aucun domaine ni adresse.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let counters = &self.counters;
        [
            ("passes", &counters.passes),
            ("pass_errors", &counters.pass_errors),
            ("jobs", &counters.jobs),
            ("sent", &counters.sent),
            ("skipped", &counters.skipped),
            ("failed", &counters.failed),
            ("messages", &counters.messages),
            ("posts", &counters.posts),
            ("truncated", &counters.truncated),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.load(Ordering::Relaxed)))
        .collect()
    }

    /// Un passage : travaux dus traités jusqu'à épuisement ou annulation. Une panne de la base
    /// arrête le passage (la tâche est reprise par le planificateur) ; les rapports traités
    /// avant elle restent comptés dans [`ReportSender::snapshot`].
    pub async fn run(&self, cancellation: &CancellationToken) -> MailResult<ReportSendReport> {
        let mut report = ReportSendReport::default();
        let outcome = self.run_into(cancellation, &mut report).await;
        let counters = &self.counters;
        counters.passes.fetch_add(1, Ordering::Relaxed);
        if outcome.is_err() {
            counters.pass_errors.fetch_add(1, Ordering::Relaxed);
        }
        for (counter, value) in [
            (&counters.jobs, report.jobs),
            (&counters.sent, report.sent),
            (&counters.skipped, report.skipped),
            (&counters.failed, report.failed),
            (&counters.messages, report.messages),
            (&counters.posts, report.posts),
            (&counters.truncated, report.truncated),
        ] {
            counter.fetch_add(value, Ordering::Relaxed);
        }
        outcome.map(|()| report)
    }

    async fn run_into(
        &self,
        cancellation: &CancellationToken,
        report: &mut ReportSendReport,
    ) -> MailResult<()> {
        for _ in 0..DUE_ROUNDS {
            if cancellation.is_cancelled() {
                break;
            }
            let due = self
                .store
                .report_due(ReportDueParams {
                    limit: Some(DUE_LIMIT),
                })
                .await?;
            let count = due.jobs.len();
            for job in due.jobs {
                if cancellation.is_cancelled() {
                    return Ok(());
                }
                self.process(&job, report).await?;
            }
            if count < usize::try_from(DUE_LIMIT).unwrap_or(usize::MAX) {
                break;
            }
        }
        Ok(())
    }

    async fn process(&self, job: &ReportJob, report: &mut ReportSendReport) -> MailResult<()> {
        report.jobs += 1;
        let (rows, truncated) = self.rows(&job.job).await?;
        let rows_count = rows.len();
        if truncated {
            report.truncated += 1;
        }
        let begin = job.day.timestamp();
        let report_id = report_id(&job.job);
        let (targets, mut later) = match job.kind {
            ReportKind::Dmarc => self.dmarc_targets(job).await,
            ReportKind::Tls => self.tls_targets(&job.domain).await,
        };
        let mut served = 0usize;
        let mut submissions = Vec::new();
        if !targets.is_empty() && !rows.is_empty() {
            let composed = compose(
                job.clone(),
                rows,
                self.identity.clone(),
                report_id,
                begin,
                targets.clone(),
            )
            .await?;
            for (target, message) in targets.iter().zip(composed.messages) {
                let outcome = match (target, message) {
                    (Target::Mail { address, max_size }, Some(message)) => {
                        if max_size.is_some_and(|max| message.len() as u64 > max) {
                            Served::Never
                        } else {
                            match self.queue(job, address, message).await {
                                Ok(submission) => {
                                    submissions.push(submission);
                                    report.messages += 1;
                                    Served::Yes
                                }
                                Err(error) if !error.is_business() && !is_queue_refusal(&error) => {
                                    return Err(error);
                                }
                                Err(error) => {
                                    tracing::info!(code = %error.code(), "rapport émis refusé par la file");
                                    Served::Later
                                }
                            }
                        }
                    }
                    (Target::Https(url), _) => match &self.poster {
                        Some(poster) if poster.post(url, composed.attachment.clone()).await => {
                            report.posts += 1;
                            Served::Yes
                        }
                        Some(_) => Served::Later,
                        None => Served::Never,
                    },
                    (Target::Mail { .. }, None) => Served::Never,
                };
                match outcome {
                    Served::Yes => served += 1,
                    Served::Later => later = true,
                    Served::Never => {}
                }
            }
        }
        let outcome = if served > 0 {
            report.sent += 1;
            "sent"
        } else if later {
            report.failed += 1;
            "failed"
        } else {
            report.skipped += 1;
            "skipped"
        };
        self.store
            .report_sent(ReportSentParams {
                job: job.job.clone(),
                outcome: outcome.to_string(),
                destinations: i64::try_from(served).unwrap_or(0),
                submissions,
            })
            .await?;
        // Une ligne par rapport émis (plan du lot 7, §14.5) : domaine par son empreinte courte,
        // aucune destination
        tracing::info!(
            kind = ?job.kind,
            domain = %&lyxal_crypto::blake3_hex(job.domain.as_bytes())[..12],
            rows = rows_count,
            truncated,
            served,
            outcome,
            "rapport émis"
        );
        Ok(())
    }

    /// Comptes du travail, [`MAX_ROWS`] au plus ; vrai si la limite a coupé la lecture.
    async fn rows(&self, job: &str) -> MailResult<(Vec<EmittedRow>, bool)> {
        let mut rows = Vec::new();
        let mut after = None;
        loop {
            let page = self
                .store
                .report_rows_read(ReportRowsReadParams {
                    job: job.to_string(),
                    after: after.clone(),
                    limit: Some(PAGE),
                })
                .await?;
            rows.extend(page.rows);
            match page.next {
                Some(next) if rows.len() < MAX_ROWS => after = Some(next),
                Some(next) => {
                    // Page pleine : `next` est rendu même quand rien ne suit ; une ligne de plus
                    // est lue pour ne déclarer tronqué qu'un rapport qui l'est vraiment
                    let truncated = rows.len() > MAX_ROWS
                        || !self
                            .store
                            .report_rows_read(ReportRowsReadParams {
                                job: job.to_string(),
                                after: Some(next),
                                limit: Some(1),
                            })
                            .await?
                            .rows
                            .is_empty();
                    rows.truncate(MAX_ROWS);
                    return Ok((rows, truncated));
                }
                None => return Ok((rows, false)),
            }
        }
    }

    /// Destinations DMARC (`rua=` notées) ; vrai si une autorisation n'a pu être lue (panne).
    async fn dmarc_targets(&self, job: &ReportJob) -> (Vec<Target>, bool) {
        let Some(policy) = &job.policy else {
            return (Vec::new(), false);
        };
        let policy_org = self.organizational.organizational_domain(&job.domain);
        let mut targets = Vec::new();
        let mut later = false;
        for uri in &policy.rua {
            if targets.len() >= MAX_DESTINATIONS {
                break;
            }
            let Some(target) = mailto_target(uri, true) else {
                continue;
            };
            let Target::Mail { address, .. } = &target else {
                continue;
            };
            let Some((_, domain)) = address.rsplit_once('@') else {
                continue;
            };
            let domain = domain.to_ascii_lowercase();
            let same = domain == job.domain
                || (policy_org.is_some()
                    && self.organizational.organizational_domain(&domain) == policy_org);
            if !same {
                let name = format!("{}._report._dmarc.{domain}", job.domain);
                match self.resolver.txt(&name).await {
                    Ok(answer) if answer.records.iter().any(|text| authorizes(text)) => {}
                    Ok(_) => continue,
                    Err(error) if error.is_absent() || !error.is_temporary() => continue,
                    Err(_) => {
                        later = true;
                        continue;
                    }
                }
            }
            targets.push(target);
        }
        (targets, later)
    }

    /// Destinations TLS (TXT `_smtp._tls`) ; vrai si le TXT n'a pu être lu (panne).
    async fn tls_targets(&self, domain: &str) -> (Vec<Target>, bool) {
        match self.resolver.txt(&format!("_smtp._tls.{domain}")).await {
            Ok(answer) => {
                let uris =
                    discover_tlsrpt(answer.records.iter().map(String::as_str)).unwrap_or_default();
                let targets = uris
                    .iter()
                    .filter_map(|uri| tls_target(uri))
                    .take(MAX_DESTINATIONS)
                    .collect();
                (targets, false)
            }
            Err(error) => (Vec::new(), error.is_temporary()),
        }
    }

    async fn queue(&self, job: &ReportJob, address: &str, message: Vec<u8>) -> MailResult<String> {
        let params = SubmissionBeginParams {
            origin: Some(SubmissionOrigin::Report),
            from: self.identity.from.clone(),
            header_from: vec![self.identity.from.clone()],
            recipients: vec![SubmissionRecipient {
                address: address.to_string(),
                notify: None,
                orcpt: None,
            }],
            size: i64::try_from(message.len()).unwrap_or(i64::MAX),
            smtputf8: Some(false),
            eight_bit: Some(false),
            dsn: None,
            client_reference: None,
            return_token: None,
            prefix: None,
            forward: None,
            tenant: None,
            identity: None,
            account: None,
            idempotency_key: Some(idempotency_key(&job.job, address)),
            require_tls: None,
            tls_required_no: None,
            jmap: None,
        };
        let queued = self
            .ingest
            .queue_submission(&self.store, params, Bytes::from(message))
            .await?;
        Ok(queued.submission.to_sql())
    }
}

/// Une panne de stockage d'un dépôt est reprise avec le travail (une heure plus tard).
fn is_queue_refusal(error: &MailError) -> bool {
    matches!(error, MailError::Unavailable(_) | MailError::Storage(_))
}

/// Identifiant du rapport (lettres et chiffres) : empreinte de la clé du travail.
fn report_id(job: &str) -> String {
    lyxal_crypto::blake3_hex(format!("lyxal-report|{job}").as_bytes())[..32].to_string()
}

/// Clé d'idempotence du dépôt vers une destination : travail et adresse en minuscules (une
/// reprise dont la liste des destinations a changé ne prend jamais la clé d'une autre).
fn idempotency_key(job: &str, address: &str) -> String {
    let address = address.to_ascii_lowercase();
    lyxal_crypto::blake3_hex(format!("report:{job}:{address}").as_bytes())
}

/// TXT `<domaine>._report._dmarc.<destination>` qui autorise l'envoi (RFC 7489 §7.1).
fn authorizes(text: &str) -> bool {
    text.split(';')
        .next()
        .is_some_and(|version| version.trim().eq_ignore_ascii_case("v=DMARC1"))
}

/// Décode `%XX` (RFC 3986) ; `None` pour une séquence illisible ou un octet non ASCII.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = std::str::from_utf8(bytes.get(index + 1..index + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok().filter(|text| text.is_ascii())
}

/// Taille `!<nombre>[k|m|g|t]` d'une adresse `rua=` DMARC (RFC 7489 §6.2), en octets.
fn size_limit(text: &str) -> Option<u64> {
    let text = text.trim();
    let (digits, unit) = match text.char_indices().last()? {
        (index, letter) if letter.is_ascii_alphabetic() => (&text[..index], Some(letter)),
        _ => (text, None),
    };
    let value: u64 = digits.parse().ok()?;
    let shift = match unit.map(|letter| letter.to_ascii_lowercase()) {
        None => 0,
        Some('k') => 10,
        Some('m') => 20,
        Some('g') => 30,
        Some('t') => 40,
        Some(_) => return None,
    };
    value.checked_mul(1u64 << shift)
}

/// Adresse `mailto:` (sans paramètres) ; `size` : suffixe `!<taille>` lu (DMARC).
pub(crate) fn mailto_target(uri: &str, size: bool) -> Option<Target> {
    let rest = uri.trim();
    if !rest.get(..7)?.eq_ignore_ascii_case("mailto:") {
        return None;
    }
    let rest = &rest[7..];
    let (address, max_size) = match rest.split_once('!') {
        Some((address, limit)) if size => (address, Some(size_limit(limit)?)),
        Some(_) => return None,
        None => (rest, None),
    };
    let address = address.split('?').next()?;
    let address = percent_decode(address)?;
    let (local, domain) = address.rsplit_once('@')?;
    let valid = !local.is_empty()
        && address.len() <= 254
        && !domain.is_empty()
        && domain.contains('.')
        && !address.bytes().any(|byte| {
            byte.is_ascii_whitespace() || byte.is_ascii_control() || byte == b'<' || byte == b'>'
        });
    valid.then(|| Target::Mail {
        address: format!("{local}@{}", domain.to_ascii_lowercase()),
        max_size,
    })
}

/// Adresse `rua=` d'un TXT `_smtp._tls` : `mailto:` ou `https:`.
pub(crate) fn tls_target(uri: &str) -> Option<Target> {
    let uri = uri.trim();
    if uri
        .get(..8)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
    {
        let valid = uri.len() <= 2_048
            && !uri
                .bytes()
                .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control());
        return valid.then(|| Target::Https(uri.to_string()));
    }
    mailto_target(uri, false)
}

/// Rapport écrit : pièce compressée et message de chaque destination `mailto:`.
struct Composed {
    attachment: Vec<u8>,
    messages: Vec<Option<Vec<u8>>>,
}

/// Écrit le rapport hors de la boucle asynchrone (document, gzip, messages).
async fn compose(
    job: ReportJob,
    rows: Vec<EmittedRow>,
    identity: Arc<ReportIdentity>,
    report_id: String,
    begin: i64,
    targets: Vec<Target>,
) -> MailResult<Composed> {
    tokio::task::spawn_blocking(move || {
        let end = begin + DAY - 1;
        let (kind, document) = match job.kind {
            ReportKind::Dmarc => (
                ProtoKind::Dmarc,
                dmarc_document(&identity, &job, &rows, &report_id, begin, end)
                    .to_xml()
                    .into_bytes(),
            ),
            ReportKind::Tls => (
                ProtoKind::Tls,
                tls_document(&identity, &job.domain, &rows, &report_id, begin, end).to_json(),
            ),
        };
        let attachment = gzip(&document);
        let date = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(begin, |elapsed| {
                i64::try_from(elapsed.as_secs()).unwrap_or(begin)
            });
        let messages = targets
            .iter()
            .map(|target| match target {
                Target::Mail { address, .. } => Some(
                    ReportMessage {
                        kind,
                        from: &identity.from,
                        from_name: &identity.organization,
                        to: address,
                        policy_domain: &job.domain,
                        submitter: identity.submitter(),
                        report_id: &report_id,
                        begin,
                        end,
                        date,
                        attachment: &attachment,
                    }
                    .write(),
                ),
                Target::Https(_) => None,
            })
            .collect();
        Composed {
            attachment,
            messages,
        }
    })
    .await
    .map_err(|_| MailError::Unavailable("écriture d'un rapport interrompue".to_string()))
}

fn policy_word(word: &str) -> Policy {
    match word {
        "none" => Policy::None,
        "quarantine" => Policy::Quarantine,
        "reject" => Policy::Reject,
        _ => Policy::Unspecified,
    }
}

fn alignment(word: &str) -> Option<ReportAlignment> {
    match word {
        "r" => Some(ReportAlignment::Relaxed),
        "s" => Some(ReportAlignment::Strict),
        _ => None,
    }
}

fn count(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

/// Document DMARC agrégé (RFC 7489 annexe C) d'un travail.
pub(crate) fn dmarc_document(
    identity: &ReportIdentity,
    job: &ReportJob,
    rows: &[EmittedRow],
    report_id: &str,
    begin: i64,
    end: i64,
) -> AggregateReport {
    let published = job.policy.clone().unwrap_or(DmarcPublished {
        p: "none".to_string(),
        sp: None,
        pct: 100,
        adkim: "r".to_string(),
        aspf: "r".to_string(),
        rua: Vec::new(),
    });
    let records = rows
        .iter()
        .map(|row| {
            let key = &row.key;
            let auth = key.auth.clone().unwrap_or_default();
            Record {
                row: Row {
                    source_ip: key.source_ip.as_deref().and_then(|ip| ip.parse().ok()),
                    count: count(row.count),
                    policy_evaluated: PolicyEvaluated {
                        disposition: key
                            .disposition
                            .as_deref()
                            .and_then(|word| word.parse().ok())
                            .unwrap_or(Disposition::None),
                        dkim: key
                            .dkim
                            .as_deref()
                            .and_then(|word| word.parse().ok())
                            .unwrap_or(DmarcStatus::Fail),
                        spf: key
                            .spf
                            .as_deref()
                            .and_then(|word| word.parse().ok())
                            .unwrap_or(DmarcStatus::Fail),
                        // Dérogation ARC (sous-lot 7d) : raison local_policy commentée
                        reason: key
                            .reason
                            .iter()
                            .map(|comment| PolicyOverrideReason {
                                kind: PolicyOverride::LocalPolicy,
                                comment: Some(comment.clone()),
                            })
                            .collect(),
                    },
                },
                identifiers: Identifiers {
                    envelope_to: None,
                    envelope_from: key.envelope_from.clone().unwrap_or_default(),
                    header_from: key.header_from.clone().unwrap_or_default(),
                },
                auth_results: AuthResults {
                    dkim: auth
                        .dkim
                        .iter()
                        .map(|signature| DkimAuthResult {
                            domain: signature.domain.clone(),
                            selector: signature.selector.clone().unwrap_or_default(),
                            result: signature.result.parse().unwrap_or_default(),
                            human_result: None,
                        })
                        .collect(),
                    spf: auth
                        .spf
                        .iter()
                        .map(|spf| SpfAuthResult {
                            domain: spf.domain.clone(),
                            scope: spf.scope.parse().unwrap_or(SpfScope::MailFrom),
                            result: spf.result.parse().unwrap_or(SpfStatus::None),
                            human_result: None,
                        })
                        .collect(),
                },
            }
        })
        .collect();
    AggregateReport {
        report_metadata: ReportMetadata {
            org_name: identity.organization.clone(),
            email: identity.contact.clone(),
            extra_contact_info: None,
            report_id: report_id.to_string(),
            date_range: DateRange {
                begin: u64::try_from(begin).unwrap_or(0),
                end: u64::try_from(end).unwrap_or(0),
            },
        },
        policy_published: PolicyPublished {
            domain: job.domain.clone(),
            adkim: alignment(&published.adkim),
            aspf: alignment(&published.aspf),
            p: policy_word(&published.p),
            sp: published
                .sp
                .as_deref()
                .map_or(Policy::Unspecified, policy_word),
            pct: u8::try_from(published.pct).ok().filter(|pct| *pct <= 100),
        },
        records,
    }
}

/// Document TLS (RFC 8460 §4) d'un travail : une entrée par politique appliquée.
pub(crate) fn tls_document(
    identity: &ReportIdentity,
    domain: &str,
    rows: &[EmittedRow],
    report_id: &str,
    begin: i64,
    end: i64,
) -> TlsReport {
    let mut policies: BTreeMap<(String, Option<String>), PolicyResult> = BTreeMap::new();
    for row in rows {
        let key = &row.key;
        let policy_type = key.policy_type.clone().unwrap_or_default();
        let entry = policies
            .entry((policy_type.clone(), key.policy_id.clone()))
            .or_insert_with(|| PolicyResult {
                policy: PolicyDetails {
                    policy_type: match policy_type.as_str() {
                        "tlsa" => PolicyType::Tlsa,
                        "sts" => PolicyType::Sts,
                        "no-policy-found" => PolicyType::NoPolicyFound,
                        _ => PolicyType::Other,
                    },
                    policy_string: Vec::new(),
                    policy_domain: domain.to_string(),
                    mx_host: Vec::new(),
                },
                summary: Summary::default(),
                failure_details: Vec::new(),
            });
        if let Some(lines) = row.policy.as_ref().filter(|lines| !lines.is_empty()) {
            entry.policy.mx_host = lines
                .iter()
                .filter_map(|line| line.strip_prefix("mx:"))
                .map(|pattern| pattern.trim().to_string())
                .collect();
            entry.policy.policy_string = lines.clone();
        }
        // DANE : MX dont les TLSA forment la politique (un par identifiant)
        if let (Some("tlsa"), Some(mx)) = (key.policy_type.as_deref(), &key.receiving_mx) {
            if !entry.policy.mx_host.contains(mx) {
                entry.policy.mx_host.push(mx.clone());
            }
        }
        let sessions = count(row.count);
        match key.result.as_deref() {
            Some("success") | None => {
                entry.summary.successful_sessions =
                    entry.summary.successful_sessions.saturating_add(sessions);
            }
            Some(result) => {
                entry.summary.failed_sessions =
                    entry.summary.failed_sessions.saturating_add(sessions);
                entry.failure_details.push(FailureDetails {
                    result_type: serde_json::from_value::<FailureType>(serde_json::Value::String(
                        result.to_string(),
                    ))
                    .unwrap_or_default(),
                    sending_mta_ip: key.sending_ip.as_deref().and_then(|ip| ip.parse().ok()),
                    receiving_mx_hostname: key.receiving_mx.clone(),
                    receiving_ip: key.receiving_ip.as_deref().and_then(|ip| ip.parse().ok()),
                    failed_session_count: sessions,
                });
            }
        }
    }
    TlsReport {
        organization_name: Some(identity.organization.clone()),
        date_range: TlsDateRange { start: begin, end },
        contact_info: Some(identity.contact.clone()),
        report_id: report_id.to_string(),
        policies: policies.into_values().collect(),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::models::{DmarcTallyAuth, DmarcTallyDkim, DmarcTallySpf, StoredTallyKey};
    use lyxal_mail_proto::report::{read_message, Report, ReportLimits};

    fn identity() -> ReportIdentity {
        ReportIdentity {
            organization: "Exemple Courrier".to_string(),
            contact: "postmaster@rapports.test".to_string(),
            from: "rapports@rapports.test".to_string(),
        }
    }

    fn job(kind: ReportKind) -> ReportJob {
        ReportJob {
            job: format!("{}_20261205_expediteur.test", kind.as_str()),
            kind,
            domain: "expediteur.test".to_string(),
            day: crate::models::MailDatetime::from_timestamp(1_796_428_800, 0).unwrap(),
            policy: (kind == ReportKind::Dmarc).then(|| DmarcPublished {
                p: "reject".to_string(),
                sp: Some("quarantine".to_string()),
                pct: 50,
                adkim: "s".to_string(),
                aspf: "r".to_string(),
                rua: vec!["mailto:dmarc@expediteur.test".to_string()],
            }),
            attempts: 0,
        }
    }

    #[test]
    fn adresses_mailto_lues() {
        assert_eq!(
            mailto_target("mailto:dmarc@Exemple.TEST!10m", true),
            Some(Target::Mail {
                address: "dmarc@exemple.test".to_string(),
                max_size: Some(10 << 20),
            })
        );
        assert_eq!(
            mailto_target("MAILTO:a%2Bb@exemple.test", true),
            Some(Target::Mail {
                address: "a+b@exemple.test".to_string(),
                max_size: None,
            })
        );
        assert_eq!(mailto_target("mailto:dmarc@exemple.test!10x", true), None);
        assert_eq!(mailto_target("mailto:dmarc@exemple.test!10", false), None);
        assert_eq!(mailto_target("https://exemple.test/", true), None);
        assert_eq!(mailto_target("mailto:sans-domaine", true), None);
        assert_eq!(
            tls_target("https://rapports.exemple.test/tlsrpt"),
            Some(Target::Https(
                "https://rapports.exemple.test/tlsrpt".to_string()
            ))
        );
        assert_eq!(tls_target("ftp://exemple.test/"), None);
        assert!(authorizes("v=DMARC1"));
        assert!(authorizes("v=DMARC1; rua=mailto:x@y.test"));
        assert!(!authorizes("v=spf1 -all"));
    }

    #[test]
    fn identifiants_deterministes() {
        let id = report_id("dmarc_20261205_expediteur.test");
        assert_eq!(id.len(), 32);
        assert!(id.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        assert_eq!(id, report_id("dmarc_20261205_expediteur.test"));
        let job = "dmarc_20261205_expediteur.test";
        assert_ne!(
            idempotency_key(job, "a@rapports.test"),
            idempotency_key(job, "b@rapports.test")
        );
        // Clé tirée de l'adresse, jamais du rang : la casse ne la change pas
        assert_eq!(
            idempotency_key(job, "A@Rapports.test"),
            idempotency_key(job, "a@rapports.test")
        );
        assert_eq!(identity().submitter(), "rapports.test");
    }

    #[test]
    fn rapport_dmarc_ecrit_et_relu() {
        let job = job(ReportKind::Dmarc);
        let rows = vec![EmittedRow {
            key: StoredTallyKey {
                source_ip: Some("192.0.2.7".to_string()),
                header_from: Some("expediteur.test".to_string()),
                envelope_from: Some("expediteur.test".to_string()),
                disposition: Some("none".to_string()),
                reason: Some("arc=pass as[1].d=liste.test as[1].s=arc".to_string()),
                dkim: Some("fail".to_string()),
                spf: Some("fail".to_string()),
                auth: Some(DmarcTallyAuth {
                    dkim: vec![DmarcTallyDkim {
                        domain: "autre.test".to_string(),
                        selector: Some("s1".to_string()),
                        result: "pass".to_string(),
                    }],
                    spf: Some(DmarcTallySpf {
                        domain: "expediteur.test".to_string(),
                        scope: "mfrom".to_string(),
                        result: "softfail".to_string(),
                    }),
                }),
                ..StoredTallyKey::default()
            },
            count: 3,
            policy: None,
        }];
        let begin = job.day.timestamp();
        let document = dmarc_document(&identity(), &job, &rows, "abc123", begin, begin + DAY - 1);
        let identity = identity();
        let attachment = gzip(document.to_xml().as_bytes());
        let message = ReportMessage {
            kind: ProtoKind::Dmarc,
            from: &identity.from,
            from_name: &identity.organization,
            to: "dmarc@expediteur.test",
            policy_domain: &job.domain,
            submitter: identity.submitter(),
            report_id: "abc123",
            begin,
            end: begin + DAY - 1,
            date: begin + DAY,
            attachment: &attachment,
        }
        .write();
        let read = read_message(&message, ProtoKind::Dmarc, &ReportLimits::default())
            .expect("rapport relu");
        let Report::Dmarc(read) = read else {
            panic!("rapport DMARC attendu");
        };
        assert_eq!(read.policy_published.domain, "expediteur.test");
        assert_eq!(read.policy_published.p, Policy::Reject);
        assert_eq!(read.policy_published.pct, Some(50));
        assert_eq!(read.records.len(), 1);
        assert_eq!(read.records[0].row.count, 3);
        assert_eq!(
            read.records[0].row.policy_evaluated.disposition,
            Disposition::None
        );
        assert_eq!(
            read.records[0].row.policy_evaluated.reason,
            vec![PolicyOverrideReason {
                kind: PolicyOverride::LocalPolicy,
                comment: Some("arc=pass as[1].d=liste.test as[1].s=arc".to_string()),
            }]
        );
        assert_eq!(read.records[0].auth_results.dkim[0].domain, "autre.test");
        assert_eq!(
            read.records[0].auth_results.spf[0].result,
            SpfStatus::SoftFail
        );
        assert_eq!(read.records[0].identifiers.envelope_to, None);
        assert_eq!(read.report_metadata.email, "postmaster@rapports.test");
    }

    #[test]
    fn rapport_tls_regroupe_par_politique() {
        let rows = vec![
            EmittedRow {
                key: StoredTallyKey {
                    policy_type: Some("sts".to_string()),
                    policy_id: Some("20261201".to_string()),
                    result: Some("success".to_string()),
                    ..StoredTallyKey::default()
                },
                count: 10,
                policy: Some(vec![
                    "version: STSv1".to_string(),
                    "mode: enforce".to_string(),
                    "mx: mx1.expediteur.test".to_string(),
                    "max_age: 86400".to_string(),
                ]),
            },
            EmittedRow {
                key: StoredTallyKey {
                    policy_type: Some("sts".to_string()),
                    policy_id: Some("20261201".to_string()),
                    result: Some("certificate-expired".to_string()),
                    receiving_mx: Some("mx1.expediteur.test".to_string()),
                    receiving_ip: Some("192.0.2.25".to_string()),
                    sending_ip: Some("198.51.100.4".to_string()),
                    ..StoredTallyKey::default()
                },
                count: 2,
                policy: None,
            },
            EmittedRow {
                key: StoredTallyKey {
                    policy_type: Some("no-policy-found".to_string()),
                    result: Some("success".to_string()),
                    ..StoredTallyKey::default()
                },
                count: 1,
                policy: None,
            },
        ];
        let document = tls_document(&identity(), "expediteur.test", &rows, "id1", 0, DAY - 1);
        assert_eq!(document.policies.len(), 2);
        let sts = document
            .policies
            .iter()
            .find(|policy| policy.policy.policy_type == PolicyType::Sts)
            .expect("politique sts");
        assert_eq!(sts.summary.successful_sessions, 10);
        assert_eq!(sts.summary.failed_sessions, 2);
        assert_eq!(sts.policy.mx_host, vec!["mx1.expediteur.test".to_string()]);
        assert_eq!(
            sts.failure_details[0].result_type,
            FailureType::CertificateExpired
        );
        let json = document.to_json();
        let text = String::from_utf8(json).expect("UTF-8");
        assert!(text.contains("\"report-id\":\"id1\""));
        assert!(text.contains("certificate-expired"));
    }

    #[test]
    fn rapport_tls_dane() {
        let line = format!("3 1 1 {}", "ab".repeat(32));
        let key = |result: &str| StoredTallyKey {
            policy_type: Some("tlsa".to_string()),
            policy_id: Some("0123456789abcdef0123456789abcdef".to_string()),
            result: Some(result.to_string()),
            receiving_mx: Some("mx.dane.test".to_string()),
            receiving_ip: Some("192.0.2.30".to_string()),
            ..StoredTallyKey::default()
        };
        let rows = vec![
            EmittedRow {
                key: key("success"),
                count: 4,
                policy: Some(vec![line.clone()]),
            },
            EmittedRow {
                key: key("tlsa-invalid"),
                count: 1,
                policy: None,
            },
            EmittedRow {
                key: StoredTallyKey {
                    policy_type: Some("tlsa".to_string()),
                    result: Some("dnssec-invalid".to_string()),
                    receiving_mx: Some("mx2.dane.test".to_string()),
                    ..StoredTallyKey::default()
                },
                count: 2,
                policy: None,
            },
        ];
        let document = tls_document(&identity(), "dane.test", &rows, "id2", 0, DAY - 1);
        assert_eq!(document.policies.len(), 2);
        let signed = document
            .policies
            .iter()
            .find(|policy| !policy.policy.policy_string.is_empty())
            .expect("politique tlsa");
        assert_eq!(signed.policy.policy_type, PolicyType::Tlsa);
        assert_eq!(signed.policy.policy_string, vec![line]);
        assert_eq!(signed.policy.mx_host, vec!["mx.dane.test".to_string()]);
        assert_eq!(signed.policy.policy_domain, "dane.test");
        assert_eq!(
            (
                signed.summary.successful_sessions,
                signed.summary.failed_sessions
            ),
            (4, 1)
        );
        assert_eq!(
            signed.failure_details[0].result_type,
            FailureType::TlsaInvalid
        );
        let failed = document
            .policies
            .iter()
            .find(|policy| policy.policy.policy_string.is_empty())
            .expect("lecture validée en échec");
        assert_eq!(
            failed.failure_details[0].result_type,
            FailureType::DnssecInvalid
        );
        let text = String::from_utf8(document.to_json()).expect("UTF-8");
        assert!(text.contains("\"policy-type\":\"tlsa\""));
    }

    #[test]
    fn tailles_lues() {
        assert_eq!(size_limit("100"), Some(100));
        assert_eq!(size_limit("2k"), Some(2048));
        assert_eq!(size_limit("1G"), Some(1 << 30));
        assert_eq!(size_limit("x"), None);
        assert_eq!(size_limit(""), None);
    }
}
