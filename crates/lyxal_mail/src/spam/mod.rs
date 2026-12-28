// SPDX-License-Identifier: AGPL-3.0-only

//! Étape « anti-spam » de la chaîne de remise (plan du lot 11, sous-lot 11c ; §4.2, §4.3, §4.9 à
//! §4.11).
//!
//! [`SpamEngine`] est le moteur d'un nœud : jeu de règles embarqué de
//! `lyxal_mail_proto::spam`, résolveur du nœud, réglages de l'hôte ([`SpamSettings`], section
//! `[spam]`), mesures ([`SpamMetrics`]). Pour un message reçu (port 25, route locale, adresses
//! de retour) :
//!
//! 1. **une analyse par message**, sur les octets reçus, dans une tâche bloquante (jamais dans
//!    la boucle asynchrone), mémoire réservée sur le budget du nœud : temps 1 (lecture, sans
//!    réseau), temps 2 (questions DNS posées par le résolveur du nœud, dans les bornes de
//!    [`dns`]), temps 3 (règles) ;
//! 2. **un verdict par compte destinataire** : réglages de son organisation rendus par
//!    `fn::mail_spam_prepare` (seuils, scores surchargés), probabilité du classifieur de
//!    l'organisation pour ce compte (sous-lot 11d, module `model`), score des étiquettes, verdict ;
//!    et un verdict de l'organisation, sans les habitudes d'aucun compte, pour les transferts de
//!    ses alias. S'y ajoutent pour chaque compte la réputation de l'expéditeur (module
//!    `reputation`), les listes d'expéditeurs du compte et de l'organisation, et la réponse à un
//!    message qu'il a envoyé (sous-lot 11e) ;
//! 3. le verdict décide du dossier par défaut, des en-têtes `X-Spam-*` de la copie de chaque
//!    compte ([`headers`]), de ce que voit `spamtest` de Sieve, du refus SMTP et des transferts
//!    d'alias ([`crate::delivery::Reception`]).
//!
//! **Aucune panne ne perd ni ne refuse un message** : mémoire insuffisante, message illisible,
//! tâche arrêtée, préparation en échec ou anti-spam coupé par l'organisation rendent le verdict
//! `not_scanned`, la remise suit son cours et le cas est compté par motif. Une question DNS
//! sans réponse ne pose aucune étiquette. Sans classifieur (pas assez d'échantillons, modèle pas
//! encore en mémoire, panne), les règles jugent seules.
//!
//! L'apprentissage ([`SpamTrainer`], worker [`SpamTrainWorker`], tâche `mail.spam_retrain`) est
//! décrit dans le module `train`.

mod dns;
pub(crate) mod headers;
mod metrics;
mod model;
pub(crate) use model::key_context;
mod reputation;
mod train;
mod worker;

pub use metrics::{NotScannedReason, SpamMetrics};
pub use model::SpamLearning;
pub use train::{RetrainReport, SpamTrainer, TrainReport, MAX_REPLAY};
pub use worker::SpamTrainWorker;

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lyxal_mail_proto::spam::classifier::MessageTokens;
use lyxal_mail_proto::spam::{
    probability_tag, Analysis, DkimResult, DkimSignature, DmarcPolicy, DmarcResult, IprevResult,
    MessageTexts, Question, RuleSet, SpamInput, SpfResult, TagScore, Tags, TextLimits, Thresholds,
    Verdict,
};
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_surreal::ToSql;

use crate::auth;
use crate::delivery::ReceivedMessage;
use crate::dns::MailResolver;
use crate::error::MailError;
use crate::ingest::CONFLICT_REPLAY;
use crate::models::{
    MailBytes, MailRecordId, QuarantineReason, SettingsGetParams, SpamPrepareAccount,
    SpamPrepareParams, SpamPrepared, SpamPreparedModel, SpamReputation, SpamResult, SpamSentItem,
    SpamSentRecordParams, SpamTrapRecordParams, SpamTrapResult, SpamVerdictKind,
};
use crate::net::{MemoryBudget, MemoryClass};
use crate::store::MailStore;
use dns::{DnsBounds, DqsKey};
use model::{KeyCache, ModelCache};
use reputation::{Checks, Lookup, Origin};

/// Durée de vie des réglages de l'installation lus par le nœud (zones, clé).
const INSTALLATION_TTL: Duration = Duration::from_secs(300);
/// Comptes nommés au plus dans une préparation (`fn::mail_spam_prepare`).
const PREPARE_ACCOUNTS: usize = 64;
/// Destinataires écrits comptés au plus par appel.
const SENT_CHUNK: usize = 500;
/// Taille au plus d'une clé « Data Query Service ».
const MAX_DQS_KEY: usize = 64;

/// Réglages de l'anti-spam d'un nœud (section `[spam]` de l'hôte ; plan §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpamSettings {
    /// Texte lu au plus dans tout le message (octets).
    pub max_message_text_bytes: usize,
    /// Texte lu au plus dans une partie du corps (octets).
    pub max_body_text_bytes: usize,
    /// Texte lu au plus dans une pièce jointe (octets).
    pub max_attachment_text_bytes: usize,
    /// Échéance des temps 1 et 3 de l'analyse (millisecondes, hors DNS).
    pub analysis_deadline_ms: u64,
    /// Délai global des questions DNS d'un message (millisecondes).
    pub dns_deadline_ms: u64,
    /// Questions DNS en vol par message.
    pub dns_in_flight: usize,
    /// Questions aux listes de domaines par message.
    pub dnsbl_domains: usize,
    /// Questions aux listes de liens par message.
    pub dnsbl_urls: usize,
    /// Mémoire des modèles gardés par le nœud, en octets (0 : classifieur coupé sur ce nœud).
    pub model_cache_bytes: usize,
    /// Échantillons appris par lot du worker.
    pub train_batch: u32,
    /// Attente du worker d'apprentissage quand rien n'est à apprendre (secondes).
    pub train_interval_seconds: u64,
}

impl Default for SpamSettings {
    fn default() -> Self {
        Self {
            max_message_text_bytes: 1 << 20,
            max_body_text_bytes: 256 << 10,
            max_attachment_text_bytes: 64 << 10,
            analysis_deadline_ms: 200,
            dns_deadline_ms: 1_500,
            dns_in_flight: 16,
            dnsbl_domains: 10,
            dnsbl_urls: 20,
            model_cache_bytes: 256 << 20,
            train_batch: 200,
            train_interval_seconds: 60,
        }
    }
}

/// `Message-ID` cités gardés au plus, et longueur de chacun (bornes de `fn::mail_spam_prepare`).
const MAX_REPLIES: usize = 16;
const MAX_MESSAGE_ID: usize = 2_048;

/// Empreinte du compte « aucun » : verdict d'une organisation pour les transferts de ses alias.
const NO_ACCOUNT: u64 = 0;

impl SpamSettings {
    /// Bornes du texte lu d'un message.
    fn text_limits(&self) -> TextLimits {
        TextLimits {
            max_body: self.max_body_text_bytes,
            max_attachment: self.max_attachment_text_bytes,
            max_message: self.max_message_text_bytes,
        }
    }

    /// Vérifie les bornes (plan §5) ; `Err` : message pour l'exploitant.
    pub fn validate(&self) -> Result<(), String> {
        let text = (64 << 10)..=(16 << 20);
        for (name, value) in [
            ("max_message_text_bytes", self.max_message_text_bytes),
            ("max_body_text_bytes", self.max_body_text_bytes),
            ("max_attachment_text_bytes", self.max_attachment_text_bytes),
        ] {
            if !text.contains(&value) {
                return Err(format!("spam.{name} : de 64 Kio à 16 Mio"));
            }
        }
        if !(20..=2_000).contains(&self.analysis_deadline_ms) {
            return Err("spam.analysis_deadline_ms : de 20 à 2000".into());
        }
        if !(200..=5_000).contains(&self.dns_deadline_ms) {
            return Err("spam.dns_deadline_ms : de 200 à 5000".into());
        }
        if !(1..=64).contains(&self.dns_in_flight) {
            return Err("spam.dns_in_flight : de 1 à 64".into());
        }
        if self.dnsbl_domains > 50 {
            return Err("spam.dnsbl_domains : de 0 à 50".into());
        }
        if self.dnsbl_urls > 50 {
            return Err("spam.dnsbl_urls : de 0 à 50".into());
        }
        if self.model_cache_bytes > 8 << 30 {
            return Err("spam.model_cache_bytes : de 0 à 8 Gio".into());
        }
        if !(1..=2_000).contains(&self.train_batch) {
            return Err("spam.train_batch : de 1 à 2000".into());
        }
        if !(10..=3_600).contains(&self.train_interval_seconds) {
            return Err("spam.train_interval_seconds : de 10 à 3600".into());
        }
        Ok(())
    }
}

/// Ce que la réception sait du message et que l'analyse ne lit pas dans ses octets : client,
/// résultats des contrôles d'authenticité. Présent sur un message reçu (port 25, route
/// locale) ; absent : message jamais analysé (avis déposé par le serveur).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpamEvidence {
    /// Adresse du client SMTP (route locale : adresse de boucle, jamais lue).
    pub remote_ip: IpAddr,
    /// Nom annoncé par `EHLO`.
    pub ehlo: Option<String>,
    /// SPF de `MAIL FROM`.
    pub spf_mail_from: Option<SpfResult>,
    /// SPF du nom `EHLO`.
    pub spf_ehlo: Option<SpfResult>,
    /// Signatures DKIM vérifiées : domaine signataire et résultat.
    pub dkim: Vec<(String, DkimResult)>,
    /// Chaîne ARC.
    pub arc: Option<DkimResult>,
    /// DMARC.
    pub dmarc: Option<DmarcResult>,
    /// Domaines d'auteur en DMARC `pass`.
    pub dmarc_pass: Vec<String>,
    /// Politique DMARC du domaine de l'auteur.
    pub dmarc_policy: Option<DmarcPolicy>,
    /// Contrôle du nom inverse.
    pub iprev: Option<IprevResult>,
    /// Nom inverse confirmé du client.
    pub iprev_ptr: Option<String>,
    /// Le message contient des octets hors ASCII.
    pub eight_bit: bool,
    /// Route locale entre organisations (décision J12) : ni adresse IP, ni `EHLO`, ni question
    /// DNS.
    pub local_route: bool,
}

fn spf_word(result: auth::SpfResult) -> SpfResult {
    match result {
        auth::SpfResult::None => SpfResult::None,
        auth::SpfResult::Neutral => SpfResult::Neutral,
        auth::SpfResult::Pass => SpfResult::Pass,
        auth::SpfResult::Fail => SpfResult::Fail,
        auth::SpfResult::SoftFail => SpfResult::SoftFail,
        auth::SpfResult::TempError => SpfResult::TempError,
        auth::SpfResult::PermError => SpfResult::PermError,
    }
}

fn dkim_word(result: auth::DkimResult) -> DkimResult {
    match result {
        auth::DkimResult::None => DkimResult::None,
        auth::DkimResult::Pass => DkimResult::Pass,
        auth::DkimResult::Fail => DkimResult::Fail,
        // `policy` (signature écartée par la politique locale) n'a pas d'équivalent : neutre
        auth::DkimResult::Neutral | auth::DkimResult::Policy => DkimResult::Neutral,
        auth::DkimResult::TempError => DkimResult::TempError,
        auth::DkimResult::PermError => DkimResult::PermError,
    }
}

impl SpamEvidence {
    /// Contrôles d'un message reçu : signatures DKIM, chaîne ARC, DMARC (le plus défavorable
    /// des domaines d'auteur, comme le mot gardé avec le message). Le client, SPF et le nom
    /// inverse sont ajoutés par la session du port 25 ; la route locale n'en a pas.
    pub(crate) fn of_checks(
        dkim: &[auth::DkimOutput],
        arc: &auth::ArcOutput,
        dmarc: &[auth::DmarcOutput],
        received: &[u8],
        local_route: bool,
    ) -> Self {
        let worst = [
            auth::DmarcResult::Fail,
            auth::DmarcResult::TempError,
            auth::DmarcResult::PermError,
            auth::DmarcResult::Pass,
        ]
        .into_iter()
        .find_map(|result| dmarc.iter().find(|output| output.result == result));
        Self {
            remote_ip: IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            ehlo: None,
            spf_mail_from: None,
            spf_ehlo: None,
            dkim: dkim
                .iter()
                .filter_map(|output| Some((output.domain.clone()?, dkim_word(output.result))))
                .collect(),
            arc: Some(match arc.result {
                auth::ArcResult::None => DkimResult::None,
                auth::ArcResult::Pass => DkimResult::Pass,
                auth::ArcResult::Fail => DkimResult::Fail,
            }),
            dmarc: Some(match worst.map(|output| output.result) {
                Some(auth::DmarcResult::Fail) => DmarcResult::Fail,
                Some(auth::DmarcResult::TempError) => DmarcResult::TempError,
                Some(auth::DmarcResult::PermError) => DmarcResult::PermError,
                Some(auth::DmarcResult::Pass) => DmarcResult::Pass,
                Some(auth::DmarcResult::None) | None => DmarcResult::None,
            }),
            dmarc_pass: dmarc
                .iter()
                .filter(|output| output.result == auth::DmarcResult::Pass)
                .map(|output| output.from_domain.clone())
                .collect(),
            dmarc_policy: Some(match worst.and_then(|output| output.policy) {
                Some(auth::DmarcPolicy::None) => DmarcPolicy::None,
                Some(auth::DmarcPolicy::Quarantine) => DmarcPolicy::Quarantine,
                Some(auth::DmarcPolicy::Reject) => DmarcPolicy::Reject,
                None => DmarcPolicy::Unspecified,
            }),
            iprev: None,
            iprev_ptr: None,
            eight_bit: received.iter().any(|byte| *byte >= 0x80),
            local_route,
        }
    }

    /// Ajoute ce que la session du port 25 sait du client : adresse, `EHLO`, SPF, nom inverse.
    pub(crate) fn with_client(
        mut self,
        ip: IpAddr,
        ehlo: Option<&str>,
        spf: &auth::SpfOutput,
        ehlo_spf: Option<&auth::SpfOutput>,
        iprev: Option<&auth::IprevOutput>,
    ) -> Self {
        self.remote_ip = ip;
        self.ehlo = ehlo.map(str::to_string);
        self.spf_mail_from = Some(spf_word(spf.result));
        self.spf_ehlo = ehlo_spf.map(|output| spf_word(output.result));
        self.iprev = Some(match iprev.map(|output| output.result) {
            Some(auth::IprevResult::Pass) => IprevResult::Pass,
            Some(auth::IprevResult::Fail) => IprevResult::Fail,
            Some(auth::IprevResult::PermError) => IprevResult::PermError,
            Some(auth::IprevResult::TempError) | None => IprevResult::TempError,
        });
        self.iprev_ptr = iprev.and_then(|output| output.name.clone());
        self
    }

    /// Contrôles réussis dont une réputation est tenue.
    fn checks(&self) -> Checks {
        Checks {
            dmarc: self.dmarc_pass.clone(),
            dkim: self
                .dkim
                .iter()
                .filter(|(_, result)| *result == DkimResult::Pass)
                .map(|(domain, _)| domain.clone())
                .collect(),
            spf: self.spf_mail_from == Some(SpfResult::Pass),
            ip: (!self.local_route).then_some(self.remote_ip),
        }
    }
}

/// Ce que le moteur reçoit de l'hôte.
#[derive(Clone)]
pub struct SpamServices {
    /// Session système de l'hôte.
    pub store: MailStore,
    /// Résolveur du nœud.
    pub resolver: Arc<dyn MailResolver>,
    /// Coffre-fort (clé « Data Query Service » de Spamhaus) ; absent : une clé réglée est
    /// illisible.
    pub secrets: Option<SecretsClient>,
    /// Budget mémoire du nœud.
    pub budget: MemoryBudget,
    /// Classifieur et apprentissage (sous-lot 11d) ; absent : règles seules.
    pub learning: Option<SpamLearning>,
}

/// Réglages de l'installation lus par le nœud : listes DNS activées, clé, jeu de règles.
struct Installation {
    zones: Vec<String>,
    ip_lists: usize,
    key: DqsKey,
    rules: Arc<RuleSet>,
}

/// Seuils et scores d'une organisation.
#[derive(Clone, Debug)]
struct TenantRules {
    enabled: bool,
    thresholds: Thresholds,
    scores: BTreeMap<String, f64>,
}

/// Ce qu'un compte, ou son organisation, sait de l'expéditeur d'un message.
#[derive(Clone, Copy, Debug, Default)]
struct Known {
    /// Étiquette de réputation.
    reputation: Option<&'static str>,
    /// Approuvé par une liste (expéditeur authentifié).
    allow: bool,
    /// Bloqué par une liste.
    block: bool,
    /// Le message répond à un message envoyé par le compte.
    replied: bool,
}

/// Données du verdict d'une organisation.
struct PreparedVerdict {
    rules: TenantRules,
    model: Option<SpamPreparedModel>,
    /// L'organisation apprend des réponses reçues par ses comptes.
    learn_replies: bool,
    /// Un piège touché pèse au verdict.
    traps: bool,
    /// Liste de l'organisation (transferts de ses alias).
    organization: Known,
    /// Comptes, dans l'ordre demandé.
    accounts: Vec<Known>,
}

impl PreparedVerdict {
    fn new(prepared: SpamPrepared) -> Self {
        let settings = prepared.settings;
        Self {
            rules: TenantRules {
                enabled: settings.enabled,
                thresholds: Thresholds {
                    junk: settings.junk_score as f32,
                    quarantine: settings.quarantine_score.map(|score| score as f32),
                    reject: settings.reject_score.map(|score| score as f32),
                },
                scores: settings.scores,
            },
            model: prepared.model,
            learn_replies: settings.learning && settings.learn_replies,
            traps: settings.traps,
            organization: Known {
                allow: prepared.organization.allow,
                block: prepared.organization.block,
                ..Known::default()
            },
            accounts: Vec::new(),
        }
    }
}

/// Nom d'une classe de verdict (mesures, journal).
fn class(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Ham => "ham",
        Verdict::Junk => "junk",
        Verdict::Quarantine => "quarantine",
        Verdict::Reject => "reject",
    }
}

/// `Message-ID` cités par `In-Reply-To` puis `References` (les derniers, plus proches), sans
/// chevrons, comme ils sont rangés avec les messages.
fn replies(message: &lyxal_mail_proto::sieve::Message<'_>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let answered: Vec<String> = message
        .in_reply_to()
        .map(|ids| ids.iter().map(str::to_string).collect())
        .unwrap_or_default();
    let cited: Vec<String> = message
        .references()
        .map(|ids| ids.iter().map(str::to_string).collect())
        .unwrap_or_default();
    for id in answered.iter().chain(cited.iter().rev()) {
        let id = id.trim();
        if found.len() == MAX_REPLIES {
            break;
        }
        if !id.is_empty() && id.len() <= MAX_MESSAGE_ID && !found.iter().any(|known| known == id) {
            found.push(id.to_string());
        }
    }
    found
}

struct Inner {
    services: SpamServices,
    settings: SpamSettings,
    installation: Mutex<(Option<Instant>, Arc<Installation>)>,
    metrics: Arc<SpamMetrics>,
    models: Arc<ModelCache>,
    keys: KeyCache,
    trainer: Option<SpamTrainer>,
}

/// Moteur anti-spam d'un nœud. Clonable : les clones partagent caches et mesures.
#[derive(Clone)]
pub struct SpamEngine {
    inner: Arc<Inner>,
}

/// Message analysé : étiquettes, communes à tous ses destinataires.
pub(crate) struct Analysed {
    tags: Tags,
    /// Jetons du message ; absents : analyse arrêtée à son échéance (pas de classifieur).
    tokens: Option<Arc<MessageTokens>>,
    /// `Message-ID` cités par `In-Reply-To` et `References`.
    replies: Vec<String>,
    /// Auteur, signatures, client : ce dont une réputation est tenue.
    origin: Origin,
    rules: Arc<RuleSet>,
    /// Empreinte courte des octets reçus (identifiant de la remise au journal).
    digest: String,
    elapsed: Duration,
}

/// Issue de l'analyse d'un message.
#[derive(Clone)]
pub(crate) enum SpamScreen {
    /// Message hors du champ de l'analyse (aucun moteur, avis déposé par le serveur).
    Exempt,
    /// Analyse impossible (comptée) : remise normale, verdict `not_scanned`.
    NotScanned,
    /// Message analysé.
    Analysed(Arc<Analysed>),
}

impl std::fmt::Debug for SpamScreen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Exempt => "Exempt",
            Self::NotScanned => "NotScanned",
            Self::Analysed(_) => "Analysed",
        })
    }
}

/// Verdict d'un compte, ou d'une organisation, pour un message analysé.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Judgement {
    /// Verdict contre les seuils de l'organisation.
    pub verdict: Verdict,
    /// Score.
    pub score: f32,
    /// Pourcentage d'indésirable (0 à 100), lu par `spamtest`.
    pub percent: u8,
    /// Seuil « indésirable » de l'organisation.
    pub required: f32,
    /// Réponse reçue à un message envoyé par le compte, jugée saine : à apprendre (J6).
    pub learn: bool,
    /// Score au-delà du seuil de quarantaine de l'organisation, quand elle en a un.
    pub holds: bool,
    /// Pièce jointe dangereuse (raison donnée au titulaire d'un message retenu).
    pub attachment: bool,
}

impl Judgement {
    /// Indésirable ou pire : dossier « Junk », ni transfert, ni redirection, ni réponse
    /// d'absence.
    pub(crate) fn junk(&self) -> bool {
        self.verdict != Verdict::Ham
    }

    /// À retenir hors des boîtes : raison donnée au titulaire. `dmarc` : le domaine de l'auteur
    /// demande la quarantaine de ce message. Un message à refuser que la transaction accepte
    /// quand même est retenu aussi : jamais plus visible qu'un message moins grave.
    pub(crate) fn quarantine(&self, dmarc: bool) -> Option<QuarantineReason> {
        let severe = matches!(self.verdict, Verdict::Quarantine | Verdict::Reject);
        (severe && self.holds).then_some(match (dmarc, self.attachment) {
            (true, _) => QuarantineReason::Dmarc,
            (false, true) => QuarantineReason::Attachment,
            (false, false) => QuarantineReason::Score,
        })
    }

    /// À refuser pour cette organisation.
    pub(crate) fn reject(&self) -> bool {
        self.verdict == Verdict::Reject
    }
}

/// Verdicts d'un message, par compte et par organisation destinataires.
#[derive(Clone, Debug, Default)]
pub(crate) struct SpamVerdicts {
    by_account: BTreeMap<String, Judgement>,
    by_tenant: BTreeMap<String, Option<Judgement>>,
    /// Message dans le champ de l'analyse : `X-Spam-*` reçus retirés des copies.
    pub in_scope: bool,
}

impl SpamVerdicts {
    /// Verdict d'un compte ; `None` : non analysé pour lui.
    pub(crate) fn account(&self, account: &MailRecordId) -> Option<Judgement> {
        self.by_account.get(&account.to_sql()).copied()
    }

    /// Verdict de l'organisation (transferts de ses alias) ; `None` : non analysé.
    pub(crate) fn tenant(&self, tenant: &MailRecordId) -> Option<Judgement> {
        self.by_tenant.get(&tenant.to_sql()).copied().flatten()
    }
}

/// Étiquettes d'une pièce jointe dangereuse (extension exécutable, nom trompeur).
const DANGEROUS_ATTACHMENT: &[&str] = &[
    "MIME_BAD_EXTENSION",
    "MIME_DOUBLE_BAD_EXTENSION",
    "MIME_BAD_EXT_WITH_BAD_UNICODE",
    "MIME_BAD_UNICODE",
];

/// Résultat gardé avec le message (`reception.spam`) ; `held` : message retenu en quarantaine
/// (un même score peut l'être par une organisation et rangé en « Junk » par une autre).
pub(crate) fn stored_result(judgement: Option<&Judgement>, held: bool) -> SpamResult {
    match judgement {
        None => SpamResult::not_scanned(),
        Some(judgement) => SpamResult {
            verdict: if held {
                SpamVerdictKind::Quarantine
            } else if judgement.junk() {
                SpamVerdictKind::Junk
            } else {
                SpamVerdictKind::Ham
            },
            score: Some(round2(judgement.score)),
            percent: Some(i64::from(judgement.percent)),
        },
    }
}

fn round2(score: f32) -> f64 {
    (f64::from(score) * 100.0).round() / 100.0
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}

/// Jeu de règles embarqué, listes des `zones` du catalogue activées.
fn build_rules(zones: &[String], settings: &SpamSettings) -> Result<Installation, MailError> {
    let mut rules = RuleSet::embedded()
        .map_err(|error| MailError::Unavailable(format!("jeu de règles anti-spam : {error}")))?;
    rules.set_dnsbl_max_checks(settings.dnsbl_domains.max(settings.dnsbl_urls).max(1));
    let mut ip_lists = 0;
    let mut known = Vec::new();
    for zone in zones {
        let Some(ids) = dns::lists_of(zone) else {
            continue;
        };
        known.push(zone.clone());
        for id in ids {
            if rules.set_dnsbl_enabled(id, true)
                && rules.dnsbl_scope(id) == Some(lyxal_mail_proto::spam::Element::Ip)
            {
                ip_lists += 1;
            }
        }
    }
    Ok(Installation {
        zones: known,
        ip_lists,
        key: DqsKey::Absent,
        rules: Arc::new(rules),
    })
}

impl SpamEngine {
    /// Moteur du nœud ; `Err` : réglages hors bornes, ou jeu de règles embarqué qui ne compile
    /// pas (arrêt au démarrage, plan §7.4).
    pub fn new(services: SpamServices, settings: SpamSettings) -> Result<Self, MailError> {
        settings.validate().map_err(MailError::Unavailable)?;
        let installation = build_rules(&[], &settings)?;
        let metrics = Arc::new(SpamMetrics::default());
        let models = Arc::new(ModelCache::new(settings.model_cache_bytes));
        let trainer = services.learning.clone().map(|learning| {
            SpamTrainer::new(
                learning,
                settings,
                installation.rules.clone(),
                services.budget.clone(),
                metrics.clone(),
                models.clone(),
            )
        });
        Ok(Self {
            inner: Arc::new(Inner {
                services,
                settings,
                installation: Mutex::new((None, Arc::new(installation))),
                metrics,
                models,
                keys: KeyCache::default(),
                trainer,
            }),
        })
    }

    /// Réservation (vide) des copies d'un message marquées de nos en-têtes, `limit` octets au
    /// plus, sur le budget du nœud.
    pub(crate) fn copies_reservation(&self, limit: u64) -> crate::net::MemoryReservation {
        self.inner
            .services
            .budget
            .reservation(MemoryClass::Inbound, limit)
    }

    /// Mesures du nœud.
    pub fn metrics(&self) -> &SpamMetrics {
        &self.inner.metrics
    }

    /// Entraîneur du nœud (worker `mail.spam_train`, tâche `mail.spam_retrain`) ; `None` : sans
    /// classifieur.
    pub fn trainer(&self) -> Option<&SpamTrainer> {
        self.inner.trainer.as_ref()
    }

    /// Relevé des mesures (`/metrics` de l'hôte).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let mut snapshot = self.inner.metrics.snapshot();
        let (models, bytes) = self.inner.models.size();
        snapshot.insert("model_cache.models".into(), models as u64);
        snapshot.insert("model_cache.bytes".into(), bytes as u64);
        snapshot
    }

    /// Réglages de l'installation, relus au plus toutes les cinq minutes ; lecture en échec :
    /// réglages précédents gardés (aucune liste au départ).
    async fn installation(&self) -> Arc<Installation> {
        let previous = {
            let cached = self
                .inner
                .installation
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            match cached.0 {
                Some(read_at) if read_at.elapsed() < INSTALLATION_TTL => return cached.1.clone(),
                _ => cached.1.clone(),
            }
        };
        let next = match self.read_installation(&previous).await {
            Ok(next) => next,
            Err(error) => {
                tracing::warn!(code = %error.code(), "réglages anti-spam de l'installation illisibles : réglages précédents gardés");
                previous
            }
        };
        *self
            .inner
            .installation
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = (Some(Instant::now()), next.clone());
        next
    }

    async fn read_installation(
        &self,
        previous: &Arc<Installation>,
    ) -> Result<Arc<Installation>, MailError> {
        let view = self
            .inner
            .services
            .store
            .settings_get(SettingsGetParams::default())
            .await?;
        let mut zones: Vec<String> = Vec::new();
        for zone in &view.effective.spam_dnsbl {
            let zone = zone.trim_end_matches('.').to_ascii_lowercase();
            if dns::lists_of(&zone).is_none() {
                // Nom de zone : réglage de l'exploitant, pas une donnée d'un message
                tracing::warn!(zone = %zone, "liste DNS hors du catalogue (conditions d'usage non lues) : jamais interrogée");
                self.inner.metrics.zone_ignored();
            } else if !zones.contains(&zone) {
                zones.push(zone);
            }
        }
        let mut next = if zones == previous.zones {
            Installation {
                zones,
                ip_lists: previous.ip_lists,
                key: DqsKey::Absent,
                rules: previous.rules.clone(),
            }
        } else {
            let settings = self.inner.settings;
            tokio::task::spawn_blocking(move || build_rules(&zones, &settings))
                .await
                .map_err(|_| MailError::Unavailable("jeu de règles anti-spam".into()))??
        };
        next.key = match &view.effective.spam_dnsbl_key {
            None => DqsKey::Absent,
            Some(path) => self.read_key(path).await,
        };
        Ok(Arc::new(next))
    }

    /// Clé « Data Query Service » rangée dans le coffre-fort ; illisible : les zones de
    /// Spamhaus ne sont pas interrogées (comptées en erreur), jamais les miroirs publics à la
    /// place d'une clé voulue par l'exploitant.
    async fn read_key(&self, path: &str) -> DqsKey {
        let Some(secrets) = &self.inner.services.secrets else {
            tracing::warn!("clé des listes DNS réglée, coffre-fort sans clé maîtresse : zones à clé non interrogées");
            return DqsKey::Unreadable;
        };
        let read = secrets
            .read(ClientRead {
                tenant: None,
                path: path.to_string(),
                label: None,
            })
            .await;
        let revealed = match read {
            Ok(revealed) => revealed,
            Err(error) => {
                tracing::warn!(code = %error.code(), "clé des listes DNS illisible : zones à clé non interrogées");
                return DqsKey::Unreadable;
            }
        };
        let text = std::str::from_utf8(revealed.value.expose_secret())
            .map(str::trim)
            .unwrap_or_default();
        let valid = !text.is_empty()
            && text.len() <= MAX_DQS_KEY
            && text.bytes().all(|byte| byte.is_ascii_alphanumeric());
        match lyxal_crypto::SecretString::new(text.to_string()) {
            Ok(key) if valid => DqsKey::Present(Arc::new(key)),
            _ => {
                tracing::warn!("clé des listes DNS mal formée : zones à clé non interrogées");
                DqsKey::Unreadable
            }
        }
    }

    /// Analyse `message` une fois pour tous ses destinataires.
    pub(crate) async fn analyse(&self, message: &ReceivedMessage) -> SpamScreen {
        let Some(evidence) = message.analysis.clone() else {
            return SpamScreen::Exempt;
        };
        let inner = &self.inner;
        let metrics = &inner.metrics;
        let settings = inner.settings;
        let started = Instant::now();
        let installation = self.installation().await;
        // Mémoire : arbre du message et textes décodés, le temps de l'analyse
        let needed = (message.received.len() as u64)
            .saturating_mul(2)
            .saturating_add(settings.max_message_text_bytes as u64);
        let mut memory = inner
            .services
            .budget
            .reservation(MemoryClass::Inbound, needed);
        if memory.try_reserve_within_limit(needed).is_err() {
            metrics.not_scanned(NotScannedReason::Memory);
            return SpamScreen::NotScanned;
        }
        let raw = message.received.clone();
        let sender = message.sender.clone();
        let recipients: Vec<String> = message
            .recipients
            .iter()
            .map(|recipient| recipient.rcpt.clone())
            .chain(message.traps.iter().map(|trap| trap.address.clone()))
            .collect();
        let mut domains: Vec<String> = message
            .recipients
            .iter()
            .map(|recipient| &recipient.address)
            .chain(message.traps.iter().map(|trap| &trap.address))
            .filter_map(|address| address.rsplit_once('@'))
            .map(|(_, domain)| domain.to_ascii_lowercase())
            .collect();
        domains.sort();
        domains.dedup();
        let (tls, smtputf8) = (message.tls, message.smtputf8);
        let rules = installation.rules.clone();
        let limits = settings.text_limits();
        let classify = inner.trainer.is_some();
        let deadline = Duration::from_millis(settings.analysis_deadline_ms);
        let (ask, asked) = tokio::sync::oneshot::channel::<Vec<Question>>();
        let (reply, replied) = tokio::sync::oneshot::channel();
        let task = tokio::task::spawn_blocking(move || {
            let _memory = memory;
            let parsed = lyxal_mail_proto::sieve::parse_message(&raw)?;
            let origin = Origin::read(&parsed, &sender, &evidence.checks());
            let texts = MessageTexts::new(&parsed, limits);
            let input = SpamInput {
                remote_ip: evidence.remote_ip,
                ehlo_domain: evidence.ehlo.as_deref(),
                authenticated_as: None,
                is_tls: tls,
                env_from: &sender,
                env_from_smtputf8: smtputf8,
                env_from_8bit: evidence.eight_bit,
                env_rcpt_to: recipients.iter().map(String::as_str).collect(),
                spf_mail_from: evidence.spf_mail_from,
                spf_ehlo: evidence.spf_ehlo,
                dkim: evidence
                    .dkim
                    .iter()
                    .map(|(domain, result)| DkimSignature {
                        domain,
                        result: *result,
                    })
                    .collect(),
                arc: evidence.arc,
                dmarc: evidence.dmarc,
                dmarc_policy: evidence.dmarc_policy,
                iprev: evidence.iprev,
                iprev_ptr: evidence.iprev_ptr.as_deref(),
                received_at: unix_now(),
                local_domains: domains.iter().map(String::as_str).collect(),
                // Un piège ne pèse que pour son organisation : étiquette ajoutée au verdict
                spam_trap: false,
                local_route: evidence.local_route,
                deadline: Some(Instant::now() + deadline),
            };
            let first = Instant::now();
            let analysis = Analysis::new(&rules, &parsed, &texts, input);
            let tokens = if classify { analysis.tokens() } else { None };
            let phase1 = first.elapsed();
            // Temps 2 : les questions sortent de la tâche, qui attend leurs réponses (bornées
            // par le délai des questions DNS) ; appelant parti : aucune réponse, aucune
            // étiquette du DNS
            let answers = if analysis.questions().is_empty() {
                drop(ask);
                Vec::new()
            } else if ask.send(analysis.questions().to_vec()).is_ok() {
                replied.blocking_recv().unwrap_or_default()
            } else {
                Vec::new()
            };
            let third = Instant::now();
            let tags = analysis.finish(&answers);
            let replies = replies(&parsed);
            Some((tags, tokens, replies, origin, phase1, third.elapsed()))
        });
        if let Ok(questions) = asked.await {
            let asked_at = Instant::now();
            let bounds = DnsBounds {
                in_flight: settings.dns_in_flight,
                ips: installation.ip_lists,
                domains: settings.dnsbl_domains,
                urls: settings.dnsbl_urls,
                deadline: asked_at + Duration::from_millis(settings.dns_deadline_ms),
            };
            let answers = dns::answer(
                inner.services.resolver.as_ref(),
                &installation.rules,
                &installation.key,
                &questions,
                bounds,
                metrics,
            )
            .await;
            metrics.duration("dns", asked_at.elapsed());
            // Tâche arrêtée entre-temps : relevé par son issue ci-dessous
            let _ = reply.send(answers);
        }
        let (tags, tokens, replies, origin, phase1, phase3) = match task.await {
            Ok(Some(done)) => done,
            Ok(None) => {
                metrics.not_scanned(NotScannedReason::Unreadable);
                return SpamScreen::NotScanned;
            }
            Err(_) => {
                tracing::warn!(
                    "analyse anti-spam arrêtée par une panne : message remis sans verdict"
                );
                metrics.not_scanned(NotScannedReason::Failed);
                return SpamScreen::NotScanned;
            }
        };
        metrics.analysed();
        metrics.duration("phase1", phase1);
        metrics.duration("phase3", phase3);
        if tags.timed_out() {
            metrics.timed_out();
        }
        let table = installation.rules.scores();
        for tag in tags.iter() {
            if table.get(tag).is_some() {
                metrics.tag(tag);
            }
        }
        let digest: String = lyxal_crypto::blake3_hex(&message.received)
            .chars()
            .take(16)
            .collect();
        SpamScreen::Analysed(Arc::new(Analysed {
            tags,
            tokens: tokens.map(Arc::new),
            replies,
            origin,
            rules: installation.rules.clone(),
            digest,
            elapsed: started.elapsed(),
        }))
    }

    /// Verdicts de `message` pour ses comptes destinataires et leurs organisations.
    pub(crate) async fn verdicts(
        &self,
        screen: &SpamScreen,
        message: &ReceivedMessage,
    ) -> SpamVerdicts {
        let analysed = match screen {
            SpamScreen::Exempt => return SpamVerdicts::default(),
            SpamScreen::NotScanned => None,
            SpamScreen::Analysed(analysed) => Some(analysed),
        };
        let mut groups: BTreeMap<String, (MailRecordId, Vec<String>)> = BTreeMap::new();
        for recipient in &message.recipients {
            let (_, accounts) = groups
                .entry(recipient.tenant.to_sql())
                .or_insert_with(|| (recipient.tenant.clone(), Vec::new()));
            for account in &recipient.accounts {
                let account = account.account.to_sql();
                if !accounts.contains(&account) {
                    accounts.push(account);
                }
            }
        }
        let judged = futures::future::join_all(groups.into_iter().map(
            |(name, (tenant, accounts))| async move {
                let trapped = message.traps.iter().any(|trap| trap.tenant == tenant);
                let judged = match analysed {
                    Some(analysed) => self.judge(analysed, &tenant, accounts, trapped).await,
                    None => None,
                };
                (name, judged)
            },
        ))
        .await;
        let mut verdicts = SpamVerdicts {
            in_scope: true,
            ..SpamVerdicts::default()
        };
        for (tenant, judged) in judged {
            let (judgement, accounts) = judged.unzip();
            verdicts.by_tenant.insert(tenant, judgement);
            verdicts.by_account.extend(accounts.unwrap_or_default());
        }
        verdicts
    }

    /// Verdict d'une organisation et de ses comptes ; `None` : non analysé pour elle (préparation
    /// en échec, anti-spam coupé), compté. `trapped` : le message touche aussi une de ses adresses
    /// pièges.
    async fn judge(
        &self,
        analysed: &Analysed,
        tenant: &MailRecordId,
        accounts: Vec<String>,
        trapped: bool,
    ) -> Option<(Judgement, Vec<(String, Judgement)>)> {
        let metrics = &self.inner.metrics;
        let started = Instant::now();
        let prepared = match self.prepare(analysed, tenant, &accounts).await {
            Ok(prepared) => prepared,
            Err(error) => {
                tracing::warn!(code = %error.code(), "préparation du verdict anti-spam en échec : message remis sans verdict");
                metrics.not_scanned(NotScannedReason::Prepare);
                return None;
            }
        };
        metrics.duration("prepare", started.elapsed());
        let rules = prepared.rules;
        if !rules.enabled {
            metrics.not_scanned(NotScannedReason::Disabled);
            return None;
        }
        let mut table = analysed.rules.scores().clone();
        for (tag, points) in &rules.scores {
            table.set(tag, TagScore::Score(*points as f32));
        }
        let classified = match prepared.model {
            Some(model) => self.classify(analysed, tenant, &model, &accounts).await,
            None => None,
        };
        let authenticated = analysed.origin.authenticated();
        let attachment = analysed
            .tags
            .iter()
            .any(|tag| DANGEROUS_ATTACHMENT.contains(&tag));
        let decide = |probability: Option<f32>, known: Known| {
            // Étiquettes ajoutées après les règles : aucune du jeu embarqué ne les lit
            let mut tags = analysed.tags.clone();
            if let Some(probability) = probability {
                tags.insert(probability_tag(probability));
            }
            if trapped && prepared.traps {
                tags.insert("SPAM_TRAP");
            }
            if let Some(tag) = known.reputation {
                tags.insert(tag);
            }
            // Bloqué l'emporte sur approuvé
            if known.allow && !known.block {
                tags.insert("USER_ALLOW");
            }
            let earned = tags.score(&table).verdict(&rules.thresholds);
            let (score, verdict) = if known.block {
                // « Junk » au moins, jamais un refus ni une quarantaine de ce seul fait
                tags.insert("USER_BLOCK");
                let mut score = tags.score(&table);
                score.total = score.total.max(rules.thresholds.junk);
                let verdict = match earned {
                    Verdict::Ham => Verdict::Junk,
                    verdict => verdict,
                };
                (score, verdict)
            } else {
                // Un faussaire peut citer un message connu : la réponse ne pèse que d'un auteur
                // authentifié
                if known.replied && authenticated {
                    tags.insert("TRUSTED_REPLY");
                }
                let score = tags.score(&table);
                let verdict = score.verdict(&rules.thresholds);
                (score, verdict)
            };
            let judgement = Judgement {
                verdict,
                score: score.total,
                percent: score.percent(&rules.thresholds),
                required: rules.thresholds.junk,
                // Jugée saine sans l'aide de ce signal : le filtre ne s'apprend pas lui-même
                learn: known.replied
                    && prepared.learn_replies
                    && !known.block
                    && earned == Verdict::Ham,
                holds: rules
                    .thresholds
                    .quarantine
                    .is_some_and(|threshold| score.total >= threshold),
                attachment,
            };
            (judgement, score)
        };
        let of = |index: usize| {
            classified
                .as_ref()
                .and_then(|found| found.get(index).copied().flatten())
        };
        // Rang 0 : l'organisation ; ensuite ses comptes, dans l'ordre demandé
        let (judgement, score) = decide(of(0), prepared.organization);
        let mut judged = Vec::with_capacity(accounts.len());
        for (index, account) in accounts.into_iter().enumerate() {
            let known = prepared.accounts.get(index).copied().unwrap_or_default();
            let (verdict, _) = decide(of(index + 1), known);
            for (present, tag) in [
                (known.allow, "USER_ALLOW"),
                (known.block, "USER_BLOCK"),
                (known.replied, "TRUSTED_REPLY"),
            ] {
                if present {
                    metrics.tag(tag);
                }
            }
            if let Some(tag) = known.reputation {
                metrics.tag(tag);
            }
            if let Some(probability) = of(index + 1) {
                metrics.probability(probability_tag(probability));
            }
            metrics.verdict(class(verdict.verdict), verdict.score);
            judged.push((account, verdict));
        }
        if judged.is_empty() {
            metrics.verdict(class(judgement.verdict), judgement.score);
        }
        // Journal de remise (plan §7.4) : noms de règles du jeu embarqué seulement
        let embedded = analysed.rules.scores();
        let top: Vec<&str> = score
            .entries
            .iter()
            .map(|(tag, _)| tag.as_str())
            .filter(|tag| embedded.get(tag).is_some())
            .take(5)
            .collect();
        tracing::info!(
            delivery = %analysed.digest,
            score = round2(score.total),
            verdict = class(judgement.verdict),
            tags = %top.join(","),
            accounts = judged.len(),
            junk = judged.iter().filter(|(_, verdict)| verdict.junk()).count(),
            classifier = classified.is_some(),
            micros = u64::try_from(analysed.elapsed.as_micros()).unwrap_or(u64::MAX),
            "message analysé par l'anti-spam"
        );
        Some((judgement, judged))
    }

    /// Probabilités du classifieur : organisation (sans compte), puis chaque compte ; `None` :
    /// non consulté, compté par motif. Les traits sont hachés hors de la boucle asynchrone, une
    /// fois pour l'organisation.
    async fn classify(
        &self,
        analysed: &Analysed,
        tenant: &MailRecordId,
        current: &SpamPreparedModel,
        accounts: &[String],
    ) -> Option<Vec<Option<f32>>> {
        let inner = &self.inner;
        let metrics = &inner.metrics;
        if !current.active
            || inner.trainer.is_none()
            || !model::model_bits(current.bits).is_ok_and(|bits| inner.models.fits(bits))
        {
            metrics.classifier("inactive");
            return None;
        }
        let Some(tokens) = analysed.tokens.clone() else {
            metrics.classifier("no_tokens");
            return None;
        };
        let Some(model) = inner.models.get(tenant, current) else {
            metrics.classifier("not_cached");
            return None;
        };
        let started = Instant::now();
        let accounts = accounts.to_vec();
        let found = model::blocking(move || {
            let features = model.key.features(&tokens)?;
            let base = model.classifier.base(&features);
            let mut found = Vec::with_capacity(accounts.len() + 1);
            found.push(model.classifier.probability(base, &features, NO_ACCOUNT));
            for account in &accounts {
                let account = model.key.account(account)?;
                found.push(model.classifier.probability(base, &features, account));
            }
            Ok::<_, MailError>(found)
        })
        .await
        .and_then(|found| found);
        match found {
            Ok(found) => {
                metrics.classifier("consulted");
                metrics.duration("classify", started.elapsed());
                Some(found)
            }
            Err(error) => {
                tracing::warn!(code = %error.code(), "classifieur anti-spam en échec : règles seules");
                metrics.classifier("failed");
                None
            }
        }
    }

    /// Données du verdict, rendues par `fn::mail_spam_prepare` pour les comptes destinataires
    /// (par lots de 64) ; sans compte (alias qui ne fait que transférer) : réglages et liste de
    /// l'organisation.
    async fn prepare(
        &self,
        analysed: &Analysed,
        tenant: &MailRecordId,
        accounts: &[String],
    ) -> Result<PreparedVerdict, MailError> {
        let lookups = self.lookups(analysed, tenant, accounts).await;
        let freemail = analysed.tags.iter().any(|tag| tag == "FREEMAIL_FROM");
        let sender = analysed.origin.sender();
        let mut verdict: Option<PreparedVerdict> = None;
        let mut rest = accounts;
        let mut done = 0;
        while verdict.is_none() || !rest.is_empty() {
            let (chunk, next) = rest.split_at(rest.len().min(PREPARE_ACCOUNTS));
            let mut prepared = self
                .inner
                .services
                .store
                .spam_prepare(SpamPrepareParams {
                    tenant: tenant.to_sql(),
                    accounts: chunk
                        .iter()
                        .enumerate()
                        .map(|(index, account)| SpamPrepareAccount {
                            account: account.clone(),
                            reputation: lookups
                                .get(done + index)
                                .map(Lookup::hashes)
                                .unwrap_or_default(),
                        })
                        .collect(),
                    replies: analysed.replies.clone(),
                    sender: sender.clone(),
                })
                .await?;
            // Fiches rendues en une liste pour tout le lot : rangées par compte
            let rows = std::mem::take(&mut prepared.reputation);
            let mut of: BTreeMap<String, Vec<&SpamReputation>> = BTreeMap::new();
            for row in &rows {
                of.entry(row.account.to_sql()).or_default().push(row);
            }
            let known: Vec<Known> = std::mem::take(&mut prepared.accounts)
                .into_iter()
                .enumerate()
                .map(|(index, account)| Known {
                    reputation: lookups.get(done + index).and_then(|lookup| {
                        let rows = of.get(&account.account.to_sql());
                        lookup.tag(rows.map_or(&[], Vec::as_slice), freemail)
                    }),
                    allow: account.allow,
                    block: account.block,
                    replied: account.replied,
                })
                .collect();
            let verdict = verdict.get_or_insert_with(|| PreparedVerdict::new(prepared));
            verdict.accounts.extend(known);
            done += chunk.len();
            rest = next;
        }
        let verdict =
            verdict.ok_or_else(|| MailError::Unavailable("préparation anti-spam".into()))?;
        if let Some(model) = &verdict.model {
            self.inner.keys.check(tenant, model.reset_at);
        }
        Ok(verdict)
    }

    /// Empreintes à lire pour chaque compte ; vide : aucune clé (rien d'appris), pas
    /// d'apprentissage sur ce nœud, ou panne (comptée) — le message est jugé sans réputation.
    async fn lookups(
        &self,
        analysed: &Analysed,
        tenant: &MailRecordId,
        accounts: &[String],
    ) -> Vec<Lookup> {
        let inner = &self.inner;
        let Some(learning) = &inner.services.learning else {
            return Vec::new();
        };
        if accounts.is_empty() {
            return Vec::new();
        }
        let found = match inner.keys.get(learning, tenant).await {
            Ok(opened) => match opened.key {
                Some(key) => accounts
                    .iter()
                    .map(|account| analysed.origin.lookup(&key, account))
                    .collect(),
                None => Ok(Vec::new()),
            },
            Err(error) => Err(error),
        };
        found.unwrap_or_else(|error: MailError| {
            tracing::warn!(code = %error.code(), "réputation anti-spam illisible : message jugé sans elle");
            inner.metrics.reputation("unavailable", 1);
            Vec::new()
        })
    }

    /// Apprend « indésirable » un message reçu sur des adresses pièges, une fois par organisation
    /// (décision J18) : seuls ses traits hachés sont gardés. Une panne est comptée, jamais rendue :
    /// le message est accepté et écarté.
    pub(crate) async fn record_traps(&self, screen: &SpamScreen, message: &ReceivedMessage) {
        let metrics = &self.inner.metrics;
        let mut tenants: Vec<&MailRecordId> = Vec::new();
        for trap in &message.traps {
            if !tenants.contains(&&trap.tenant) {
                tenants.push(&trap.tenant);
            }
        }
        for tenant in tenants {
            match self.record_trap(screen, message, tenant).await {
                Ok(name) => metrics.trap(name),
                Err(error) => {
                    tracing::warn!(code = %error.code(), "message d'une adresse piège non appris");
                    metrics.trap("failed");
                }
            }
        }
    }

    /// Issue de l'apprentissage d'un message de piège pour `tenant` (nom de mesure).
    async fn record_trap(
        &self,
        screen: &SpamScreen,
        message: &ReceivedMessage,
        tenant: &MailRecordId,
    ) -> Result<&'static str, MailError> {
        let inner = &self.inner;
        let (SpamScreen::Analysed(analysed), Some(learning)) = (screen, &inner.services.learning)
        else {
            return Ok("not_learned");
        };
        let Some(tokens) = analysed.tokens.clone() else {
            return Ok("not_learned");
        };
        let opened = inner.keys.get_or_create(learning, tenant).await?;
        let Some(key) = opened.key else {
            return Ok("disabled");
        };
        let features = model::blocking(move || key.features(&tokens)).await??;
        let params = SpamTrapRecordParams {
            tenant: tenant.to_sql(),
            digest: lyxal_crypto::blake3_hex(&message.received),
            features: MailBytes::from(features.to_bytes()),
            reset_at: opened.reset_at,
        };
        let recorded = CONFLICT_REPLAY
            .run(|| inner.services.store.spam_trap_record(params.clone()))
            .await?;
        Ok(match recorded.result {
            SpamTrapResult::Recorded => "recorded",
            SpamTrapResult::Known => "known",
            SpamTrapResult::Limit => "limit",
            SpamTrapResult::Disabled => "disabled",
            SpamTrapResult::Stale => "stale",
        })
    }

    /// Compte les adresses à qui un compte vient d'écrire (worker d'envoi, après la remise au
    /// serveur du destinataire) : elles pourront répondre. Une panne est comptée, jamais rendue :
    /// l'envoi est déjà fait.
    pub(crate) async fn record_sent(&self, sent: &[SentTo]) {
        let inner = &self.inner;
        let Some(learning) = &inner.services.learning else {
            return;
        };
        let mut items = Vec::new();
        for sent in sent {
            let hash = match inner.keys.get_or_create(learning, &sent.tenant).await {
                Ok(opened) => match opened.key {
                    Some(key) => reputation::sent_to(&key, &sent.account, &sent.address),
                    None => continue,
                },
                Err(error) => Err(error),
            };
            match hash {
                Ok(Some(hash)) => {
                    let item = SpamSentItem {
                        account: sent.account.clone(),
                        hash,
                    };
                    if !items.contains(&item) {
                        items.push(item);
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(code = %error.code(), "destinataire écrit non compté dans la réputation");
                    inner.metrics.reputation("sent_failed", 1);
                }
            }
        }
        for chunk in items.chunks(SENT_CHUNK) {
            let params = SpamSentRecordParams {
                items: chunk.to_vec(),
            };
            let recorded = CONFLICT_REPLAY
                .run(|| inner.services.store.spam_sent_record(params.clone()))
                .await;
            match recorded {
                Ok(done) => inner
                    .metrics
                    .reputation("sent", u64::try_from(done.recorded).unwrap_or(0)),
                Err(error) => {
                    let error = MailError::from(error);
                    tracing::warn!(code = %error.code(), "destinataires écrits non comptés dans la réputation");
                    inner.metrics.reputation("sent_failed", 1);
                }
            }
        }
    }
}

/// Adresse à qui un compte a écrit.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SentTo {
    /// Organisation du compte.
    pub tenant: MailRecordId,
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Destinataire.
    pub address: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_bounded() {
        assert_eq!(SpamSettings::default().validate(), Ok(()));
        for broken in [
            SpamSettings {
                max_body_text_bytes: 1_000,
                ..SpamSettings::default()
            },
            SpamSettings {
                analysis_deadline_ms: 10,
                ..SpamSettings::default()
            },
            SpamSettings {
                dns_deadline_ms: 6_000,
                ..SpamSettings::default()
            },
            SpamSettings {
                dns_in_flight: 0,
                ..SpamSettings::default()
            },
            SpamSettings {
                dnsbl_urls: 51,
                ..SpamSettings::default()
            },
            SpamSettings {
                model_cache_bytes: (8 << 30) + 1,
                ..SpamSettings::default()
            },
            SpamSettings {
                train_batch: 0,
                ..SpamSettings::default()
            },
            SpamSettings {
                train_interval_seconds: 5,
                ..SpamSettings::default()
            },
        ] {
            assert!(broken.validate().is_err(), "{broken:?}");
        }
    }

    #[test]
    fn the_stored_result_tells_a_held_message_from_junk() {
        assert_eq!(stored_result(None, false), SpamResult::not_scanned());
        let judgement = Judgement {
            verdict: Verdict::Reject,
            score: 12.345,
            percent: 100,
            required: 5.0,
            learn: false,
            holds: false,
            attachment: false,
        };
        let stored = stored_result(Some(&judgement), false);
        assert_eq!(stored.verdict, SpamVerdictKind::Junk);
        assert_eq!(stored.score, Some(12.35));
        assert_eq!(stored.percent, Some(100));
        let ham = Judgement {
            verdict: Verdict::Ham,
            score: 0.5,
            percent: 5,
            required: 5.0,
            learn: false,
            holds: false,
            attachment: false,
        };
        assert_eq!(
            stored_result(Some(&ham), false).verdict,
            SpamVerdictKind::Ham
        );
        assert!(!ham.junk() && judgement.junk() && judgement.reject());
        // Sans seuil de quarantaine, un message à refuser reste indésirable ; avec, il est retenu
        assert!(ham.quarantine(true).is_none() && judgement.quarantine(true).is_none());
        let mut held = Judgement {
            holds: true,
            ..judgement
        };
        assert_eq!(held.quarantine(false), Some(QuarantineReason::Score));
        held.verdict = Verdict::Junk;
        assert!(held.quarantine(false).is_none());
        // DMARC l'emporte sur la pièce jointe
        held.verdict = Verdict::Quarantine;
        assert_eq!(
            stored_result(Some(&held), true).verdict,
            SpamVerdictKind::Quarantine
        );
        assert_eq!(held.quarantine(false), Some(QuarantineReason::Score));
        held.attachment = true;
        assert_eq!(held.quarantine(false), Some(QuarantineReason::Attachment));
        assert_eq!(held.quarantine(true), Some(QuarantineReason::Dmarc));
    }
}
