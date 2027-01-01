// SPDX-License-Identifier: AGPL-3.0-only

//! Chemin de réception commun du port 25 et de la route locale (plan du lot 6, §7, §10.3, §13 ;
//! décisions E23, E24, E25).
//!
//! [`Reception::receive`] fait, dans cet ordre et pour toute la transaction :
//!
//! 1. **une seule analyse** par la chaîne de remise ([`DeliveryPipeline::screen`]) : infecté →
//!    refus définitif ; antivirus configuré mais injoignable → refus temporaire (comme la
//!    réception du lot 5) ; dans les deux cas **rien n'est inscrit ni remis**, ni aux comptes, ni
//!    sur les adresses de retour, ni vers l'extérieur ; puis le verdict de l'anti-spam par
//!    organisation destinataire (lot 11, sous-lot 11c). Au port 25, sans adresse de retour ni
//!    de rapport : refus définitif `550 5.7.1`, rien d'inscrit, quand tous les comptes jugent
//!    le message à refuser et qu'aucun alias ne le transfère, ou quand ses seuls destinataires
//!    sont des alias qui transfèrent et qui le jugent tous indésirable (décision J8). Dans tout
//!    autre cas un verdict « à refuser » vaut « indésirable » (dossier « Junk », ou quarantaine si
//!    l'organisation en a le seuil) ; la route locale ne refuse jamais pour ce motif ;
//! 2. la remise aux comptes des destinataires ordinaires (idempotence du lot 5), filtres Sieve
//!    compris ; refus d'un filtre (`reject`, question Q3, décision V8) : au port 25, refus
//!    immédiat `550 5.7.1` si **tous** les comptes refusent et qu'il n'y a ni adresse de retour
//!    ni transfert ; sinon avis de refus mis en file vers l'expéditeur seulement s'il est
//!    authentifié, rien sinon (compté) ; sur la route locale, échec définitif du destinataire
//!    dont tous les comptes refusent (l'avis suit la règle des envois de l'installation) ;
//! 3. les avis reçus sur les adresses de retour `rp=` ([`BounceProcessor`]), puis les rapports
//!    DMARC et TLS reçus sur les adresses de rapport des domaines ([`crate::report`], sous-lot
//!    7a : jamais déposés en boîte) ;
//! 4. les transferts des alias à cibles extérieures (`forward_to`) : un envoi d'origine `forward`
//!    par alias, mis en file (contenu tel que rangé, sans `Return-Path`, adresse de retour à jeton
//!    tiré par `OsRng`, réception d'origine gardée pour l'avis, §10.2) ; limite des transferts de
//!    l'organisation atteinte : transfert non fait, compté et signalé par la sonde ; message
//!    jugé indésirable par l'organisation de l'alias : transfert non fait, compté (J8).
//!
//! **Identité d'un transfert** : la clé d'idempotence de l'envoi est l'empreinte de remise du
//! lot 5 ([`delivery_key`] : alias, expéditeur de l'enveloppe, octets reçus). Un nouvel essai de
//! l'expéditeur après un refus temporaire, ou une remise reprise par la route locale, retrouve
//! l'envoi déjà mis en file (`fn::mail_submission_begin`) : aucun second envoi, aucune limite
//! prise une seconde fois ; un dépôt resté `pending` (essai interrompu) est abandonné et refait.
//!
//! Toute panne d'une étape rend un refus temporaire : le port 25 répond `451`, la route locale
//! réessaie, et chaque étape est rejouable sans doublon.

use bytes::Bytes;
use lyxal_mail_proto::mime::{AddressEntry, ParsedMessage};

use crate::delivery::filters::without_return_path;
use crate::delivery::{
    delivery_key, AccountOutcome, DeliveryOutcome, DeliveryPipeline, PipelineResult,
    ReceivedMessage, RejectReason, Screening,
};
use crate::dkim::ReturnToken;
use crate::dsn::{BounceProcessor, ReturnOutcome, ReturnTarget};
use crate::models::{SubmissionBeginParams, SubmissionOrigin, SubmissionRecipient};
use crate::report::{ReportOutcome, ReportTarget};
use crate::sieve::{notify, RejectNotice, RejectOutcome};
use crate::spam::SpamVerdicts;
use crate::store::MailStore;

/// Destinataire ordinaire qui transfère aussi le message vers l'extérieur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardTarget {
    /// Alias (adresse inscrite qui a servi).
    pub alias: String,
    /// Adresses extérieures (1 à 10).
    pub to: Vec<String>,
}

/// Issue d'un transfert vers l'extérieur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForwardResult {
    /// Mis en file (ou déjà mis en file par un essai précédent).
    Queued,
    /// Limite des transferts de l'organisation atteinte : non fait.
    Limited,
    /// Refusé par la file (alias désactivé entre-temps, adresses illisibles) : non fait.
    Refused,
    /// Message jugé indésirable par l'anti-spam de l'organisation de l'alias : non fait
    /// (décision J8 du lot 11).
    Junk,
}

/// Message reçu, avec tout ce que la transaction doit en faire.
pub struct InboundMessage<'a> {
    /// Message ; `recipients` : destinataires ordinaires (peut être vide).
    pub message: &'a ReceivedMessage,
    /// Lecture MIME du message reçu.
    pub parsed: &'a ParsedMessage,
    /// Adresses de retour de nos envois.
    pub returns: &'a [ReturnTarget],
    /// Alias qui transfèrent aussi le message vers l'extérieur.
    pub forwards: &'a [ForwardTarget],
    /// Adresses de rapport des domaines (sous-lot 7a).
    pub reports: &'a [ReportTarget],
    /// Réponse au refus d'un filtre Sieve.
    pub reject: RejectPolicy,
}

/// Réponse au refus d'un filtre Sieve (`reject`, `ereject` ; question Q3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectPolicy {
    /// Port 25 : refus immédiat si tous les comptes refusent, sinon avis à l'expéditeur
    /// authentifié.
    Smtp,
    /// Route locale : l'appelant rend un échec définitif aux destinataires refusés.
    Local,
}

/// Issue de la réception d'une transaction.
#[derive(Debug)]
pub enum ReceptionResult {
    /// Tout est fait : comptes servis, avis inscrits, transferts traités.
    Accepted {
        /// Issue par compte.
        outcomes: Vec<AccountOutcome>,
        /// Issue par adresse de retour.
        returns: Vec<ReturnOutcome>,
        /// Issue par alias transféré.
        forwards: Vec<ForwardResult>,
        /// Issue par adresse de rapport.
        reports: Vec<ReportOutcome>,
    },
    /// Refus définitif avant tout dépôt ni inscription (antivirus ; anti-spam de tous les
    /// destinataires, port 25 seulement).
    Rejected {
        /// Motif.
        reason: RejectReason,
    },
    /// Refus par les filtres Sieve de tous les comptes (port 25, sans adresse de retour ni
    /// transfert) : rien n'est inscrit, réponse `550 5.7.1`.
    Refused {
        /// Raison du premier script, assainie (ASCII imprimable, 200 caractères).
        reason: String,
    },
    /// Refus temporaire : l'expéditeur (ou la route locale) réessaie.
    TempFail {
        /// Code de la première erreur (`MAIL_*`, `STORAGE_*`), pour le journal.
        code: String,
        /// Comptes servis avant l'échec.
        served: usize,
    },
}

/// Chemin de réception commun (session SMTP du port 25, route locale du worker d'envoi).
#[derive(Clone)]
pub struct Reception {
    store: MailStore,
    pipeline: DeliveryPipeline,
    bounces: BounceProcessor,
}

/// Vrai si l'organisation de l'alias de `forward` juge le message indésirable (l'alias figure
/// parmi les destinataires de la transaction, avec ou sans compte).
fn forward_junk(
    message: &ReceivedMessage,
    forward: &ForwardTarget,
    verdicts: &SpamVerdicts,
) -> bool {
    message
        .recipients
        .iter()
        .find(|recipient| recipient.address == forward.alias)
        .and_then(|recipient| verdicts.tenant(&recipient.tenant))
        .is_some_and(|judgement| judgement.junk())
}

/// Adresses d'auteur du message (`From`), 10 au plus, pour la fiche du transfert.
fn author_addresses(parsed: &ParsedMessage) -> Vec<String> {
    parsed
        .envelope
        .from
        .iter()
        .flat_map(|entry| match entry {
            AddressEntry::Mailbox(address) => std::slice::from_ref(address).iter(),
            AddressEntry::Group { members, .. } => members.iter(),
        })
        .filter_map(|address| address.address.clone())
        .filter(|address| address.is_ascii() && address.contains('@') && address.len() <= 254)
        .take(10)
        .collect()
}

impl Reception {
    /// Chemin sur la session système de l'hôte (`store`) et la chaîne de remise du nœud.
    pub fn new(store: MailStore, pipeline: DeliveryPipeline) -> Self {
        Self {
            bounces: BounceProcessor::new(store.clone(), pipeline.clone()),
            store,
            pipeline,
        }
    }

    /// Analyse, remet, inscrit les avis et met en file les transferts de `inbound`.
    pub async fn receive(&self, inbound: InboundMessage<'_>) -> ReceptionResult {
        let message = inbound.message;
        let screened = match self.pipeline.screen(message).await {
            Screening::Passed(screened) => screened,
            Screening::Rejected { reason } => return ReceptionResult::Rejected { reason },
            Screening::Unavailable { code } => {
                return ReceptionResult::TempFail { code, served: 0 }
            }
        };
        // Adresses pièges : appris avant tout verdict, un refus n'empêche pas d'apprendre
        if let Some(engine) = self.pipeline.spam() {
            engine.record_traps(&screened.spam, message).await;
        }
        let verdicts = self.pipeline.spam_verdicts(message, &screened).await;
        if self.spam_refusal(&inbound, &verdicts) {
            if let Some(engine) = self.pipeline.spam() {
                engine.metrics().refused();
            }
            return ReceptionResult::Rejected {
                reason: RejectReason::Spam,
            };
        }
        let outcomes = if message.recipients.is_empty() {
            Vec::new()
        } else {
            match self
                .pipeline
                .deposit_judged(message, &screened, &verdicts, true)
                .await
            {
                PipelineResult::Delivered { outcomes } => outcomes,
                PipelineResult::Rejected { reason } => return ReceptionResult::Rejected { reason },
                PipelineResult::TempFail { code, served } => {
                    return ReceptionResult::TempFail { code, served }
                }
            }
        };
        if let Some(refused) = self.rejections(&inbound, &outcomes).await {
            return refused;
        }
        let served = outcomes.len();
        let mut returns = Vec::with_capacity(inbound.returns.len());
        for target in inbound.returns {
            match self
                .bounces
                .process(target, message, inbound.parsed, &screened)
                .await
            {
                Ok(outcome) => returns.push(outcome),
                Err(error) => {
                    tracing::warn!(code = %error.code(), "avis reçu non inscrit : refus temporaire");
                    return ReceptionResult::TempFail {
                        code: error.code(),
                        served,
                    };
                }
            }
        }
        // Rapports reçus (sous-lot 7a) : lus et inscrits, jamais déposés en boîte ; authentifiés
        // si le message passe DMARC
        let mut reports = Vec::with_capacity(inbound.reports.len());
        let authenticated = message.authentication[2] == "pass";
        for target in inbound.reports {
            match self
                .pipeline
                .reports()
                .ingest(&self.store, target, message.received.clone(), authenticated)
                .await
            {
                Ok(outcome) => reports.push(outcome),
                Err(error) => {
                    return ReceptionResult::TempFail {
                        code: error.code(),
                        served,
                    }
                }
            }
        }
        let mut forwards = Vec::with_capacity(inbound.forwards.len());
        if !inbound.forwards.is_empty() {
            let content = without_return_path(&message.stored);
            let authors = author_addresses(inbound.parsed);
            let eight_bit = content.iter().any(|byte| *byte >= 0x80);
            for forward in inbound.forwards {
                // Message indésirable pour l'organisation de l'alias : jamais transféré (J8)
                if forward_junk(message, forward, &verdicts) {
                    if let Some(engine) = self.pipeline.spam() {
                        engine.metrics().forward_skipped();
                    }
                    forwards.push(ForwardResult::Junk);
                    continue;
                }
                match self
                    .forward(&inbound, forward, &content, &authors, eight_bit)
                    .await
                {
                    Ok(result) => forwards.push(result),
                    Err(code) => return ReceptionResult::TempFail { code, served },
                }
            }
        }
        ReceptionResult::Accepted {
            outcomes,
            returns,
            forwards,
            reports,
        }
    }

    /// Refus de la transaction par l'anti-spam (port 25 seulement, sans adresse de retour ni
    /// de rapport) : tous les comptes jugent le message à refuser et aucun alias ne le
    /// transfère, ou ses seuls destinataires sont des alias qui transfèrent et qui le jugent
    /// tous indésirable.
    fn spam_refusal(&self, inbound: &InboundMessage<'_>, verdicts: &SpamVerdicts) -> bool {
        let message = inbound.message;
        if inbound.reject != RejectPolicy::Smtp
            || !inbound.returns.is_empty()
            || !inbound.reports.is_empty()
        {
            return false;
        }
        let mut served = message
            .recipients
            .iter()
            .filter(|recipient| !recipient.accounts.is_empty())
            .peekable();
        if served.peek().is_some() {
            return inbound.forwards.is_empty()
                && served.all(|recipient| {
                    recipient.accounts.iter().all(|account| {
                        verdicts
                            .account(&account.account)
                            .is_some_and(|judgement| judgement.reject())
                    })
                });
        }
        !inbound.forwards.is_empty()
            && inbound
                .forwards
                .iter()
                .all(|forward| forward_junk(message, forward, verdicts))
    }

    /// Refus des filtres Sieve (question Q3) : `Some` arrête la transaction (refus immédiat de
    /// tous, ou panne de la file des avis).
    async fn rejections(
        &self,
        inbound: &InboundMessage<'_>,
        outcomes: &[AccountOutcome],
    ) -> Option<ReceptionResult> {
        let message = inbound.message;
        let rejected: Vec<(&AccountOutcome, &str)> = outcomes
            .iter()
            .filter_map(|served| match &served.outcome {
                DeliveryOutcome::Rejected { reason } => Some((served, reason.as_str())),
                _ => None,
            })
            .collect();
        let (Some(engine), Some(first)) = (self.pipeline.sieve(), rejected.first()) else {
            return None;
        };
        if inbound.reject == RejectPolicy::Local {
            for _ in &rejected {
                engine.counters().rejected(RejectOutcome::Local);
            }
            return None;
        }
        if rejected.len() == outcomes.len()
            && inbound.returns.is_empty()
            && inbound.forwards.is_empty()
            && inbound.reports.is_empty()
        {
            for _ in &rejected {
                engine.counters().rejected(RejectOutcome::Smtp);
            }
            return Some(ReceptionResult::Refused {
                reason: first.1.to_string(),
            });
        }
        let origin = message.origin.as_ref()?;
        for (served, reason) in rejected {
            // Adresse qui a servi pour ce compte : la plus petite qui le désigne
            let Some(recipient) = message
                .recipients
                .iter()
                .filter(|recipient| {
                    recipient
                        .accounts
                        .iter()
                        .any(|account| account.account == served.account)
                })
                .min_by(|a, b| a.address.cmp(&b.address))
            else {
                continue;
            };
            let notice = RejectNotice {
                recipient: &recipient.address,
                tenant: &recipient.tenant,
                reason,
                delivery_key: &delivery_key(&recipient.address, &message.sender, &message.received),
                received: &message.received,
                smtputf8: message.smtputf8,
                require_tls: message.require_tls,
            };
            if let Err(error) = notify(engine, self.pipeline.ingest(), origin, notice).await {
                tracing::warn!(code = %error.code(), "avis de refus d'un filtre non mis en file : refus temporaire");
                return Some(ReceptionResult::TempFail {
                    code: error.code(),
                    served: outcomes.len(),
                });
            }
        }
        None
    }

    /// Met en file le transfert de `forward` ; `Err(code)` : panne, refus temporaire.
    async fn forward(
        &self,
        inbound: &InboundMessage<'_>,
        forward: &ForwardTarget,
        content: &Bytes,
        authors: &[String],
        eight_bit: bool,
    ) -> Result<ForwardResult, String> {
        let token = ReturnToken::generate().map_err(|error| {
            tracing::warn!(code = %error.code(), "jeton de retour d'un transfert non tiré : refus temporaire");
            error.code()
        })?;
        let message = inbound.message;
        let params = SubmissionBeginParams {
            origin: Some(SubmissionOrigin::Forward),
            from: forward.alias.clone(),
            header_from: if authors.is_empty() {
                vec![forward.alias.clone()]
            } else {
                authors.to_vec()
            },
            recipients: forward
                .to
                .iter()
                .map(|address| SubmissionRecipient {
                    address: address.clone(),
                    notify: None,
                    orcpt: None,
                })
                .collect(),
            size: i64::try_from(content.len()).unwrap_or(i64::MAX),
            smtputf8: Some(message.smtputf8),
            eight_bit: Some(eight_bit),
            dsn: None,
            client_reference: None,
            return_token: Some(token.as_str().to_string()),
            prefix: None,
            forward: message.origin.clone(),
            tenant: None,
            identity: None,
            account: None,
            idempotency_key: Some(delivery_key(
                &forward.alias,
                &message.sender,
                &message.received,
            )),
            // Transfert d'un message REQUIRETLS : le drapeau suit (RFC 8689 §4.1)
            require_tls: Some(message.require_tls),
            tls_required_no: None,
            jmap: None,
        };
        match self
            .pipeline
            .ingest()
            .queue_submission(&self.store, params, content.clone())
            .await
        {
            Ok(_) => Ok(ForwardResult::Queued),
            Err(error) if error.is_business() && error.code() == "MAIL_SEND_LIMIT_EXCEEDED" => {
                tracing::warn!("limite des transferts de l'organisation atteinte : message remis aux comptes de l'alias seulement");
                Ok(ForwardResult::Limited)
            }
            Err(error) if error.is_business() => {
                tracing::warn!(code = %error.code(), "transfert refusé par la file : message remis aux comptes de l'alias seulement");
                Ok(ForwardResult::Refused)
            }
            Err(error) => {
                tracing::warn!(code = %error.code(), "transfert non mis en file : refus temporaire");
                Err(error.code())
            }
        }
    }
}
