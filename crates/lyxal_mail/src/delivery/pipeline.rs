// SPDX-License-Identifier: AGPL-3.0-only

//! Chaîne de remise d'un message reçu (plan du lot 5, §12, décisions S9, S10, P15).
//!
//! L'ordre est **fixé par le type** : [`DeliveryPipeline::deliver`] appelle ses étapes, champs
//! nommés, toujours dans cet ordre (jamais une liste reconfigurable) :
//!
//! 1. **antivirus** : une analyse par message (pas par destinataire), sur le message en clair,
//!    avant tout dépôt ; infecté → refus définitif, aucun dépôt, aucune quarantaine ; antivirus
//!    configuré mais injoignable → refus temporaire ; sans antivirus : `not_scanned` ;
//! 2. **anti-spam** (lot 11, sous-lot 11c ; [`crate::spam`]) : une analyse par message reçu
//!    (port 25, route locale), hors de la boucle asynchrone, puis un verdict par organisation
//!    destinataire ; jamais un refus temporaire : analyse impossible → `not_scanned`, remise
//!    normale ; sans moteur, ou pour un avis déposé par le serveur : `not_scanned` ;
//! 3. **filtres** : dossier par défaut `junk` si la quarantaine DMARC est appliquée ou si le
//!    message est jugé indésirable (un verdict « à refuser » qui n'a pas fait refuser la
//!    transaction vaut « indésirable », ou retenu en quarantaine si l'organisation en a le
//!    seuil), sinon `inbox` ; copie de chaque compte marquée des
//!    en-têtes `X-Spam-*` ; pour un compte qui a un script Sieve actif et un message reçu (port 25, route
//!    locale entre organisations ; jamais un avis déposé par le serveur, question Q12), script
//!    exécuté par le moteur du nœud ([`crate::sieve`], sous-lot 10c) : dossiers, abandon,
//!    refus, redirections ; puis réponse d'absence du compte (module `filters`) ;
//! 4. **index** : termes de l'index plein texte calculés une fois par message (lot 9, sous-lot
//!    9b), remis au dépôt de chaque compte ; les jetons de chaque compte sont écrits après son
//!    inscription, hors de sa transaction (un échec laisse le contenu au worker d'indexation) ;
//! 5. **chiffrement** : niveau A, chaque copie écrite chiffrée par `lyxal_storage`
//!    ([`MailIngest::receive`]) ; niveau B (OpenPGP) au lot 12 bis.
//!
//! Puis le dépôt, un contenu par compte (décision M14) : un compte atteint par plusieurs
//! destinataires de la transaction (adresse et alias) ne reçoit qu'une copie. La réponse au
//! client est unique (décision S8) : tout inscrit (ou déjà inscrit) → accepté ; au moins un
//! échec → refus temporaire, l'expéditeur réessaie et l'empreinte d'idempotence reconnaît les
//! comptes déjà servis.

use bytes::Bytes;
use lyxal_storage::{ContentScanner, ScanVerdict};
use lyxal_surreal::ToSql;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::delivery::filters::{self, FilterInput};
use crate::delivery::{delivery_key, DeliveryOutcome};
use crate::error::MailError;
use crate::ingest::{MailIngest, ReceivedDelivery};
use crate::models::{
    ActiveSieve, DeliveryLearn, DeliveryLearnSource, DeliveryTarget, ForwardReception,
    MailDatetime, MailRecordId, QuarantineReason, Reception, SpamLabel,
};
use crate::report::ReportIngest;
use crate::search::SearchTerms;
use crate::sieve::{default_target, SieveEngine};
use crate::spam::{
    headers, stored_result, Judgement, SpamEngine, SpamEvidence, SpamScreen, SpamVerdicts,
};
use lyxal_mail_proto::sieve::SpamVerdict;

/// Taille des morceaux transmis à l'antivirus.
const SCAN_CHUNK: usize = 64 * 1024;

/// Compte destinataire d'un message, avec l'adresse inscrite qui l'a désigné.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipientTarget {
    /// Adresse inscrite (rendue par `fn::mail_recipient_resolve`) : entre dans l'empreinte
    /// d'idempotence.
    pub address: String,
    /// Adresse de `RCPT TO` telle que reçue (sous-adresse comprise ; enveloppe du script).
    pub rcpt: String,
    /// Organisation du domaine.
    pub tenant: MailRecordId,
    /// Comptes actifs de l'adresse (alias développé).
    pub accounts: Vec<TargetAccount>,
}

/// Compte d'un destinataire, avec son script Sieve actif et son absence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetAccount {
    /// Compte.
    pub account: MailRecordId,
    /// Script actif qui compile (rendu par la résolution) ; absent : aucun filtre.
    pub sieve: Option<ActiveSieve>,
    /// Réponse d'absence en cours (rendue par la résolution).
    pub vacation: bool,
}

impl TargetAccount {
    /// Compte sans filtre (avis déposés par le serveur, question Q12).
    pub fn plain(account: MailRecordId) -> Self {
        Self {
            account,
            sieve: None,
            vacation: false,
        }
    }
}

/// Adresse piège touchée par un message reçu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrapTarget {
    /// Adresse inscrite.
    pub address: String,
    /// Organisation de l'adresse.
    pub tenant: MailRecordId,
}

/// Message reçu à remettre : octets, enveloppe SMTP, résultats des contrôles, état TLS.
#[derive(Debug, Clone)]
pub struct ReceivedMessage {
    /// Octets reçus, avant l'ajout de nos en-têtes (empreinte d'idempotence, antivirus).
    pub received: Bytes,
    /// Message à ranger : nos en-têtes de réception puis les octets reçus (en-têtes
    /// `Authentication-Results` falsifiés retirés).
    pub stored: Bytes,
    /// Expéditeur de l'enveloppe (vide pour `MAIL FROM:<>`).
    pub sender: String,
    /// Destinataires acceptés.
    pub recipients: Vec<RecipientTarget>,
    /// Adresses pièges touchées : rien n'y est remis, l'anti-spam de leur organisation en
    /// apprend (décision J18).
    pub traps: Vec<TrapTarget>,
    /// Résultats d'authenticité : `spf`, `dkim`, `dmarc`, `iprev` (mots de la RFC 8601).
    pub authentication: [String; 4],
    /// Quarantaine DMARC appliquée : dossier « Junk ».
    pub quarantine: bool,
    /// Reçu sous TLS.
    pub tls: bool,
    /// Date interne.
    pub received_at: MailDatetime,
    /// Réception d'origine d'un message reçu (port 25, route locale) : filtres Sieve appliqués,
    /// avis d'une redirection ou d'un refus à son expéditeur authentifié ; absente pour un avis
    /// déposé par le serveur (aucun filtre, question Q12).
    pub origin: Option<ForwardReception>,
    /// Le message exige `SMTPUTF8`.
    pub smtputf8: bool,
    /// Reçu avec `REQUIRETLS` (RFC 8689, sous-lot 7f) : recopié sur ce qu'il fait repartir
    /// (transferts, redirections et réponses d'absence Sieve, avis de refus) ; rien n'en est
    /// gardé avec un message remis en boîte.
    pub require_tls: bool,
    /// Ce que la réception sait du client et des contrôles d'authenticité, pour l'anti-spam
    /// (lot 11) ; absent : message jamais analysé (avis déposé par le serveur, message reçu
    /// sur des adresses de rapport seulement).
    pub analysis: Option<SpamEvidence>,
}

/// Décision de la chaîne avant le dépôt ([`DeliveryPipeline::screen`]).
#[derive(Debug, Clone)]
pub enum Screening {
    /// Message admis : à remettre par [`DeliveryPipeline::deposit`].
    Passed(Screened),
    /// Refus définitif (antivirus : message infecté).
    Rejected {
        /// Motif.
        reason: RejectReason,
    },
    /// Refus temporaire (antivirus configuré mais injoignable) : l'expéditeur réessaie.
    Unavailable {
        /// Code de l'erreur de l'antivirus.
        code: String,
    },
}

/// Message admis par la chaîne : quarantaine, résultat de l'antivirus, analyse anti-spam.
#[derive(Debug, Clone)]
pub struct Screened {
    /// Quarantaine demandée par la politique DMARC de l'expéditeur : dossier « Junk » (absent
    /// du compte : boîte de réception).
    pub junk: bool,
    /// Analysé par l'antivirus (sain) ; faux : aucun antivirus configuré.
    pub scanned: bool,
    /// Analyse anti-spam du message, commune à tous ses destinataires.
    pub(crate) spam: SpamScreen,
}

/// Motif d'un refus définitif de la chaîne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectReason {
    /// Message infecté (`MAIL_MESSAGE_INFECTED`).
    Infected,
    /// Message jugé à refuser par l'anti-spam de tous ses destinataires
    /// (`MAIL_MESSAGE_SPAM`) ; rendu par la réception du port 25 seulement.
    Spam,
}

/// Issue de la remise à un compte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountOutcome {
    /// Compte destinataire.
    pub account: MailRecordId,
    /// Message inscrit, ou déjà inscrit.
    pub outcome: DeliveryOutcome,
}

/// Issue de la remise d'un message à tous ses comptes.
#[derive(Debug)]
pub enum PipelineResult {
    /// Tous les comptes servis (inscrits, ou déjà inscrits).
    Delivered {
        /// Issue par compte.
        outcomes: Vec<AccountOutcome>,
    },
    /// Refus avant tout dépôt (antivirus).
    Rejected {
        /// Motif.
        reason: RejectReason,
    },
    /// Refus temporaire : antivirus injoignable, ou au moins un compte non servi.
    TempFail {
        /// Code de la première erreur (`MAIL_*`, `STORAGE_*`), pour le journal.
        code: String,
        /// Comptes servis avant l'échec (reconnus au nouvel essai par l'idempotence).
        served: usize,
    },
}

/// Étape 1 : antivirus de `lyxal_storage`, s'il est configuré.
#[derive(Clone, Default)]
pub struct AntivirusStage {
    scanner: Option<Arc<dyn ContentScanner>>,
}

/// Résultat de l'antivirus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ScanOutcome {
    Clean,
    NotScanned,
    Infected,
    Unavailable(String),
}

impl AntivirusStage {
    /// Étape sur l'antivirus de `lyxal_storage`, s'il est configuré (aussi pour le dépôt
    /// authentifié, plan du lot 6, §8.5).
    pub(crate) fn new(scanner: Option<Arc<dyn ContentScanner>>) -> Self {
        Self { scanner }
    }

    /// Une analyse du message entier, en morceaux de 64 Kio.
    pub(crate) async fn scan(&self, message: &Bytes) -> ScanOutcome {
        let Some(scanner) = &self.scanner else {
            return ScanOutcome::NotScanned;
        };
        let mut session = match scanner.begin().await {
            Ok(session) => session,
            Err(error) => return ScanOutcome::Unavailable(error.code()),
        };
        let mut start = 0;
        while start < message.len() {
            let end = (start + SCAN_CHUNK).min(message.len());
            if let Err(error) = session.feed(&message.slice(start..end)).await {
                return ScanOutcome::Unavailable(error.code());
            }
            start = end;
        }
        match session.finish().await {
            Ok(ScanVerdict::Clean) => ScanOutcome::Clean,
            Ok(ScanVerdict::Infected(_)) => ScanOutcome::Infected,
            Err(error) => ScanOutcome::Unavailable(error.code()),
        }
    }
}

/// Étape 2 : anti-spam, par le moteur du nœud s'il est actif (sans moteur : `not_scanned`).
#[derive(Clone, Default)]
pub struct SpamStage {
    engine: Option<SpamEngine>,
}

/// Copie d'un message pour les comptes de même verdict : en-têtes `X-Spam-*`, verdict.
struct Variant {
    stored: Bytes,
    judgement: Option<Judgement>,
}

/// Verdict remis au test `spamtest` de Sieve (RFC 5235).
fn spamtest(judgement: Option<&Judgement>) -> SpamVerdict {
    match judgement {
        None => SpamVerdict::Unknown,
        Some(judgement) => match judgement.percent {
            0 => SpamVerdict::Ham,
            100.. => SpamVerdict::Spam,
            percent => SpamVerdict::Probability(f64::from(percent) / 100.0),
        },
    }
}

/// Étape 3 : filtres : dossier par défaut, puis script Sieve des comptes qui en ont un (moteur
/// du nœud, s'il est actif).
#[derive(Clone, Default)]
pub struct FilterStage {
    sieve: Option<SieveEngine>,
}

impl FilterStage {
    fn junk(&self, message: &ReceivedMessage) -> bool {
        message.quarantine
    }
}

/// Étape 4 : index plein texte (lot 9) : termes du message calculés une fois, pour tous les
/// comptes servis, si l'index du dépôt est actif.
#[derive(Clone, Copy, Default)]
pub struct IndexStage;

impl IndexStage {
    async fn terms(&self, ingest: &MailIngest, message: &ReceivedMessage) -> Option<SearchTerms> {
        let search = ingest.search()?;
        match search.terms(message.stored.clone()).await {
            Ok(terms) => Some(terms),
            Err(reason) => {
                tracing::debug!(reason, "termes non calculés : indexation laissée au worker");
                None
            }
        }
    }
}

/// Étape 5 : chiffrement de niveau A et dépôt par compte ([`MailIngest::receive`]).
#[derive(Clone)]
pub struct EncryptionStage {
    ingest: MailIngest,
}

/// Chaîne de remise : étapes nommées, appelées dans l'ordre du type ; rapports reçus lus et
/// inscrits après l'analyse antivirus (sous-lot 7a).
#[derive(Clone)]
pub struct DeliveryPipeline {
    antivirus: AntivirusStage,
    spam: SpamStage,
    filters: FilterStage,
    index: IndexStage,
    encryption: EncryptionStage,
    reports: ReportIngest,
}

impl DeliveryPipeline {
    /// Chaîne sans antivirus, qui dépose par `ingest` (session système de l'hôte ; son stockage
    /// n'analyse plus les copies, décision S9).
    pub fn new(ingest: MailIngest) -> Self {
        Self {
            antivirus: AntivirusStage::default(),
            spam: SpamStage::default(),
            filters: FilterStage::default(),
            index: IndexStage,
            encryption: EncryptionStage { ingest },
            reports: ReportIngest::default(),
        }
    }

    /// Lecture des rapports reçus dans d'autres bornes que celles par défaut (`[reports]` de
    /// l'hôte).
    pub fn with_reports(mut self, reports: ReportIngest) -> Self {
        self.reports = reports;
        self
    }

    /// Lecture et inscription des rapports reçus (compteurs).
    pub fn reports(&self) -> &ReportIngest {
        &self.reports
    }

    /// Antivirus de la première étape.
    pub fn with_scanner(mut self, scanner: Arc<dyn ContentScanner>) -> Self {
        self.antivirus.scanner = Some(scanner);
        self
    }

    /// Filtres Sieve à la réception (sous-lot 10c), exécutés par `engine`.
    pub fn with_sieve(mut self, engine: SieveEngine) -> Self {
        self.filters.sieve = Some(engine);
        self
    }

    /// Anti-spam de la deuxième étape (sous-lot 11c), par `engine`.
    pub fn with_spam(mut self, engine: SpamEngine) -> Self {
        self.spam.engine = Some(engine);
        self
    }

    /// Moteur anti-spam, s'il est actif (mesures, sonde).
    pub fn spam(&self) -> Option<&SpamEngine> {
        self.spam.engine.as_ref()
    }

    /// Moteur Sieve, s'il est actif (mesures, avis de refus).
    pub fn sieve(&self) -> Option<&SieveEngine> {
        self.filters.sieve.as_ref()
    }

    /// Service de dépôt (relevés de l'ordre des inscriptions).
    pub fn ingest(&self) -> &MailIngest {
        &self.encryption.ingest
    }

    /// Antivirus configuré, s'il y en a un (sonde de santé).
    pub fn scanner(&self) -> Option<&Arc<dyn ContentScanner>> {
        self.antivirus.scanner.as_ref()
    }

    /// Décision de la chaîne (étapes 1 à 4), avant tout dépôt : une seule analyse antivirus et
    /// une seule analyse anti-spam du message, quel que soit le nombre de comptes, d'adresses de retour et de transferts qui
    /// suivent (chemin de réception commun, [`crate::delivery::Reception`]).
    pub async fn screen(&self, message: &ReceivedMessage) -> Screening {
        let scanned = match self.antivirus.scan(&message.received).await {
            ScanOutcome::Infected => {
                return Screening::Rejected {
                    reason: RejectReason::Infected,
                }
            }
            ScanOutcome::Unavailable(code) => return Screening::Unavailable { code },
            ScanOutcome::Clean => true,
            ScanOutcome::NotScanned => false,
        };
        let junk = self.filters.junk(message);
        let spam = match &self.spam.engine {
            Some(engine) => engine.analyse(message).await,
            None => SpamScreen::Exempt,
        };
        Screening::Passed(Screened {
            junk,
            scanned,
            spam,
        })
    }

    /// Verdicts anti-spam de `message` pour les organisations de ses destinataires (comptes
    /// et alias), d'après l'analyse de [`Self::screen`].
    pub(crate) async fn spam_verdicts(
        &self,
        message: &ReceivedMessage,
        screened: &Screened,
    ) -> SpamVerdicts {
        match &self.spam.engine {
            Some(engine) => engine.verdicts(&screened.spam, message).await,
            None => SpamVerdicts::default(),
        }
    }

    /// Passe le message dans la chaîne puis le remet à chaque compte (en parallèle).
    pub async fn deliver(&self, message: &ReceivedMessage) -> PipelineResult {
        match self.screen(message).await {
            Screening::Passed(screened) => {
                let verdicts = self.spam_verdicts(message, &screened).await;
                self.deposit_judged(message, &screened, &verdicts, true)
                    .await
            }
            Screening::Rejected { reason } => PipelineResult::Rejected { reason },
            Screening::Unavailable { code } => PipelineResult::TempFail { code, served: 0 },
        }
    }

    /// Remet au compte d'une adresse de retour un message déjà passé par [`Self::screen`] :
    /// aucune seconde analyse. L'anti-spam ne refuse ni ne retient jamais un avis : au pire,
    /// « Junk » (un avis légitime ne doit pas être perdu, plan §4.9).
    pub async fn deposit(&self, message: &ReceivedMessage, screened: &Screened) -> PipelineResult {
        let verdicts = self.spam_verdicts(message, screened).await;
        self.deposit_judged(message, screened, &verdicts, false)
            .await
    }

    /// Remet à chaque compte (en parallèle) avec des verdicts déjà rendus par
    /// [`Self::spam_verdicts`]. `quarantine` : un message au-delà du seuil de quarantaine de
    /// l'organisation est retenu hors des boîtes, avant tout filtre ; sinon rangé en « Junk ».
    /// Un verdict « à refuser » n'empêche jamais ce dépôt (le refus d'une transaction est décidé
    /// avant, par [`crate::delivery::Reception`]) : le message est retenu si l'organisation a un
    /// seuil de quarantaine, sinon rangé en « Junk ».
    pub(crate) async fn deposit_judged(
        &self,
        message: &ReceivedMessage,
        screened: &Screened,
        verdicts: &SpamVerdicts,
        quarantine: bool,
    ) -> PipelineResult {
        let scanned = screened.scanned;
        let [spf, dkim, dmarc, iprev] = &message.authentication;
        let reception = |judgement: Option<&Judgement>, held: bool| Reception {
            spf: spf.clone(),
            dkim: dkim.clone(),
            dmarc: dmarc.clone(),
            iprev: iprev.clone(),
            antivirus: if scanned { "clean" } else { "not_scanned" }.to_string(),
            spam: stored_result(judgement, held),
            tls: message.tls,
        };
        // Une copie par résultat distinct : en-têtes `X-Spam-*` reçus retirés, les nôtres ajoutés
        // (décision J9) ; les comptes de même résultat partagent leur copie, et chaque
        // copie est réservée sur le budget du nœud le temps de la remise. Budget atteint : le
        // message est remis sans nos en-têtes (verdict et rangement gardés), compté. Message
        // hors du champ de l'analyse : copie inchangée
        let mut variants: Vec<Variant> = Vec::new();
        // Rang de la copie d'un compte, et d'un verdict (affichage, pourcentage de `spamtest`)
        let mut variant_of: BTreeMap<String, usize> = BTreeMap::new();
        let mut same: BTreeMap<Option<(bool, u32, u32, u8)>, usize> = BTreeMap::new();
        let copy_bytes = (message.stored.len() as u64).saturating_add(96);
        let served: Vec<&TargetAccount> = message
            .recipients
            .iter()
            .flat_map(|recipient| &recipient.accounts)
            .collect();
        let mut copies_memory = self.spam.engine.as_ref().map(|engine| {
            engine.copies_reservation(copy_bytes.saturating_mul(served.len() as u64))
        });
        for account in served {
            let name = account.account.to_sql();
            if variant_of.contains_key(&name) {
                continue;
            }
            let judgement = verdicts.account(&account.account);
            if let (Some(judgement), Some(engine)) = (&judgement, &self.spam.engine) {
                if judgement.reject() {
                    engine.metrics().reject_downgraded();
                }
            }
            let key = judgement.as_ref().map(|judgement| {
                (
                    judgement.junk(),
                    judgement.score.to_bits(),
                    judgement.required.to_bits(),
                    judgement.percent,
                )
            });
            if let Some(index) = same.get(&key) {
                variant_of.insert(name, *index);
                continue;
            }
            let stored = if verdicts.in_scope {
                let reserved = match copies_memory.as_mut() {
                    Some(memory) => memory
                        .try_reserve_within_limit(copy_bytes.saturating_mul(same.len() as u64 + 1))
                        .is_ok(),
                    // Sans moteur, aucun verdict : une seule copie au plus
                    None => true,
                };
                if reserved {
                    headers::stamp(&message.stored, judgement.as_ref())
                } else {
                    if let Some(engine) = &self.spam.engine {
                        engine.metrics().headers_skipped();
                    }
                    message.stored.clone()
                }
            } else {
                message.stored.clone()
            };
            same.insert(key, variants.len());
            variant_of.insert(name, variants.len());
            variants.push(Variant { stored, judgement });
        }
        // Un contenu par compte : un compte désigné par plusieurs destinataires (adresse et
        // alias) n'est servi qu'une fois, sous la plus petite des adresses qui le désignent ;
        // l'empreinte d'idempotence ne dépend donc pas de l'ordre des `RCPT TO`
        let mut chosen: BTreeMap<String, (&RecipientTarget, &TargetAccount)> = BTreeMap::new();
        for recipient in &message.recipients {
            for account in &recipient.accounts {
                chosen
                    .entry(account.account.to_sql())
                    .and_modify(|current| {
                        if recipient.address < current.0.address {
                            *current = (recipient, account);
                        }
                    })
                    .or_insert((recipient, account));
            }
        }
        let deliveries: Vec<_> = chosen
            .into_iter()
            .filter_map(|(account_key, (recipient, account))| {
                let index = *variant_of.get(&account_key)?;
                let variant = variants.get(index)?;
                let junk = screened.junk || variant.judgement.is_some_and(|j| j.junk());
                // Copie partagée entre organisations de seuils différents : le verdict du
                // compte fait foi
                let judged = verdicts.account(&account.account);
                let held = judged
                    .filter(|_| quarantine)
                    .and_then(|judgement| judgement.quarantine(screened.junk));
                Some((
                    recipient,
                    account,
                    index,
                    held,
                    ReceivedDelivery {
                        account: account_key,
                        tenant: recipient.tenant.clone(),
                        targets: vec![
                            held.map_or_else(|| default_target(junk), DeliveryTarget::quarantine)
                        ],
                        raw: variant.stored.clone(),
                        received_at: Some(message.received_at),
                        delivery_key: delivery_key(
                            &recipient.address,
                            &message.sender,
                            &message.received,
                        ),
                        reception: reception(variant.judgement.as_ref(), held.is_some()),
                        terms: None,
                        // Réponse à un message du compte, jugée saine (J6) ; jamais un message
                        // que DMARC met en quarantaine
                        learn: (!junk && judged.is_some_and(|judgement| judgement.learn))
                            .then_some(DeliveryLearn {
                                label: SpamLabel::Ham,
                                source: DeliveryLearnSource::Reply,
                            }),
                        // Sans réception d'origine : avis déposé par le serveur
                        notice: message.origin.is_none(),
                    },
                ))
            })
            .collect();
        let ingest = &self.encryption.ingest;
        let terms = if deliveries.is_empty() {
            None
        } else {
            self.index.terms(ingest, message).await
        };
        // Filtres : message reçu, moteur actif, au moins un compte qui a un script ou une
        // réponse d'absence ; copie de
        // chaque résultat distinct lue une fois. Jamais pour un message retenu : un script
        // n'annule pas la quarantaine de l'organisation (plan §4.3)
        let filtered = |account: &TargetAccount, held: &Option<QuarantineReason>| {
            (account.sieve.is_some() || account.vacation) && held.is_none()
        };
        let engine = match (&self.filters.sieve, &message.origin) {
            (Some(engine), Some(origin))
                if deliveries
                    .iter()
                    .any(|(_, account, _, held, _)| filtered(account, held)) =>
            {
                Some((engine, origin))
            }
            _ => None,
        };
        let parsed: Vec<_> = variants
            .iter()
            .enumerate()
            .map(|(index, variant)| {
                let (engine, _) = engine?;
                deliveries
                    .iter()
                    .any(|(_, account, of, held, _)| *of == index && filtered(account, held))
                    .then_some(())?;
                let parsed = lyxal_mail_proto::sieve::parse_message(&variant.stored);
                if parsed.is_none() {
                    engine.counters().unreadable();
                }
                parsed
            })
            .collect();
        let authors: Vec<String> = parsed
            .iter()
            .flatten()
            .next()
            .and_then(|parsed| parsed.from())
            .map(|from| {
                from.mailboxes()
                    .filter_map(|mailbox| mailbox.address())
                    .filter(|address| {
                        address.is_ascii() && address.contains('@') && address.len() <= 254
                    })
                    .take(10)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let hops = engine.map_or(0, |(engine, _)| {
            filters::own_hops(&message.stored, engine.hostname())
        });
        let inputs: Vec<Option<FilterInput<'_>>> = variants
            .iter()
            .zip(&parsed)
            .map(|(variant, parsed)| {
                let ((engine, origin), parsed) = (engine?, parsed.as_ref()?);
                Some(FilterInput {
                    engine,
                    ingest,
                    parsed,
                    stored: &variant.stored,
                    sender: &message.sender,
                    origin,
                    authors: &authors,
                    smtputf8: message.smtputf8,
                    quarantine: screened.junk,
                    junk: screened.junk || variant.judgement.is_some_and(|j| j.junk()),
                    spam: spamtest(variant.judgement.as_ref()),
                    scanned,
                    hops,
                    require_tls: message.require_tls,
                })
            })
            .collect();
        let inputs = &inputs;
        let results = futures::future::join_all(deliveries.into_iter().map(
            |(recipient, account, index, held, mut delivery)| {
                delivery.terms = terms.clone();
                async move {
                    let input = inputs
                        .get(index)
                        .and_then(Option::as_ref)
                        .filter(|_| filtered(account, &held));
                    let result = match input {
                        Some(input) => filters::deliver(input, recipient, account, delivery).await,
                        None => ingest.receive(delivery).await,
                    };
                    (account.account.clone(), held, result)
                }
            },
        ))
        .await;
        let mut outcomes = Vec::with_capacity(results.len());
        let mut failure: Option<MailError> = None;
        for (account, held, result) in results {
            match result {
                Ok(outcome) => {
                    if let (Some(reason), DeliveryOutcome::Quarantined { .. }, Some(engine)) =
                        (held, &outcome, &self.spam.engine)
                    {
                        engine.metrics().quarantined(reason);
                    }
                    outcomes.push(AccountOutcome { account, outcome });
                }
                Err(error) => {
                    tracing::warn!(code = %error.code(), "remise à un compte en échec : refus temporaire de la transaction");
                    failure.get_or_insert(error);
                }
            }
        }
        match failure {
            None => PipelineResult::Delivered { outcomes },
            Some(error) => PipelineResult::TempFail {
                code: error.code(),
                served: outcomes.len(),
            },
        }
    }
}
