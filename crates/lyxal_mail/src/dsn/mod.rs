// SPDX-License-Identifier: AGPL-3.0-only

//! Avis de non-remise produits par le worker d'envoi (plan du lot 6, §10.1, §10.2 ; décision
//! E22).
//!
//! `fn::mail_queue_complete`, `_fail` et `_prepare` rendent les avis dus (`dsn`), une fois par
//! destinataire (`fn::mail_queue_dsn_wanted` : `NOTIFY`, origine, avis déjà produit). Le
//! [`DsnComposer`] écrit l'avis (`lyxal_mail_proto::dsn::DsnBuilder` : texte lisible, partie
//! `delivery-status`, en-têtes du message ou message entier pour `RET=FULL`) et :
//!
//! * envoi d'un dépôt authentifié (`submission`) : le **dépose dans la boîte de réception du
//!   compte expéditeur** par la chaîne de remise du lot 5 (expéditeur
//!   `MAILER-DAEMON@<smtp.hostname>`), jamais sur Internet ; compte sans boîte (désactivé,
//!   supprimé) : aucun avis, compté ;
//! * envoi d'un module : aucun avis (les événements `mail.submission.*` suffisent) ;
//! * transfert d'un alias (`forward`, §13) : avis **mis en file** vers l'adresse d'enveloppe
//!   d'origine (envoi d'origine `dsn`, `MAIL FROM:<>`, envoyé par le worker comme tout envoi),
//!   seulement quand cette adresse est authentifiée (SPF `pass` sur `MAIL FROM`, ou DKIM de son
//!   domaine : décidé par `fn::mail_queue_dsn_wanted`) ; sinon il n'est jamais dû.
//!
//! L'avis est déterministe (identifiant, date, frontière) : une remise reprise après un arrêt
//! est reconnue par l'empreinte d'idempotence du lot 5 et ne fait pas de doublon. Puis
//! `fn::mail_queue_dsn_done` le note : jamais produit deux fois. Avis d'un transfert : sa clé
//! d'idempotence (empreinte de son destinataire et de ses octets) fait retrouver, à la reprise
//! après un arrêt entre sa mise en file et `fn::mail_queue_dsn_done`, l'envoi déjà en file : il
//! n'est jamais mis en file deux fois.
//!
//! Les avis **reçus** sur une adresse de retour sont lus par [`BounceProcessor`] (§10.3).

mod bounce;

pub(crate) use bounce::is_delivery_report;
pub use bounce::{BounceProcessor, ReturnOutcome, ReturnTarget};

use bytes::Bytes;
use lyxal_mail_proto::dsn::{
    DsnAction as ProtoAction, DsnAddress, DsnBuilder, DsnDiagnostic, DsnRecipient,
};
use lyxal_mail_proto::smtp::{DsnRet, EnhancedStatus, Mailbox};
use lyxal_storage::StorageService;
use lyxal_surreal::ToSql;
use time::OffsetDateTime;

use crate::auth::MessageHeaders;
use crate::delivery::{
    DeliveryPipeline, PipelineResult, ReceivedMessage, RecipientTarget, TargetAccount,
};
use crate::error::{MailError, MailResult};
use crate::models::{
    DsnAction, DsnDoneParams, DsnDue, DsnReturn, MailDatetime, QueuedRecipient,
    SubmissionBeginParams, SubmissionOrigin, SubmissionRecipient, SubmissionRefParams,
};
use crate::outbound::content;
use crate::store::MailStore;

/// En-têtes ou message joints au plus (`lyxal_mail_proto::dsn::MAX_RETURNED_BYTES`).
const MAX_ATTACHED: usize = lyxal_mail_proto::dsn::MAX_RETURNED_BYTES;

/// Issue d'un avis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DsnOutcome {
    /// Avis déposé dans la boîte de l'expéditeur.
    Delivered,
    /// Avis d'un transfert mis en file vers l'expéditeur d'origine.
    Queued,
    /// Aucun avis (module, compte sans boîte, expéditeur vide, adresse d'origine refusée par la
    /// file) ; noté comme produit.
    Suppressed,
}

/// Écriture et dépôt des avis de non-remise.
#[derive(Clone)]
pub struct DsnComposer {
    store: MailStore,
    storage: StorageService,
    pipeline: DeliveryPipeline,
    hostname: String,
}

fn offset(datetime: &MailDatetime) -> Option<OffsetDateTime> {
    OffsetDateTime::from_unix_timestamp(datetime.timestamp()).ok()
}

impl DsnComposer {
    /// Avis sur la session système (`store`, `storage`), déposés par la chaîne de remise
    /// `pipeline`, au nom de `hostname` (`smtp.hostname`).
    pub fn new(
        store: MailStore,
        storage: StorageService,
        pipeline: DeliveryPipeline,
        hostname: impl Into<String>,
    ) -> Self {
        Self {
            store,
            storage,
            pipeline,
            hostname: hostname.into(),
        }
    }

    /// Produit l'avis `due` d'un envoi dont le fichier est `object`, puis le note.
    pub async fn produce(&self, due: &DsnDue, object: Option<&str>) -> MailResult<DsnOutcome> {
        let submission = self
            .store
            .submission_get(SubmissionRefParams {
                submission: due.submission.to_sql(),
            })
            .await?;
        let recipients: Vec<&QueuedRecipient> = submission
            .recipients
            .iter()
            .filter(|recipient| due.recipients.contains(&recipient.recipient))
            .collect();
        let outcome = match (submission.origin, &submission.account, &submission.sender) {
            (SubmissionOrigin::Submission, Some(account), Some(sender)) => {
                let bytes = self
                    .compose(due, &submission, &recipients, sender, object)
                    .await?;
                let target = RecipientTarget {
                    address: sender.clone(),
                    rcpt: sender.clone(),
                    tenant: submission.tenant.clone(),
                    accounts: vec![TargetAccount::plain(account.clone())],
                };
                match self.deposit(bytes, target).await? {
                    true => DsnOutcome::Delivered,
                    false => DsnOutcome::Suppressed,
                }
            }
            // Transfert ou redirection : avis à l'expéditeur d'origine authentifié
            (SubmissionOrigin::Forward | SubmissionOrigin::Redirect, _, Some(_)) => {
                match submission
                    .forward
                    .as_ref()
                    .and_then(|forward| forward.envelope_from.clone())
                {
                    Some(origin) => {
                        let bytes = self
                            .compose(due, &submission, &recipients, &origin, object)
                            .await?;
                        self.queue(bytes, &submission, origin).await?
                    }
                    None => DsnOutcome::Suppressed,
                }
            }
            _ => DsnOutcome::Suppressed,
        };
        let marked: Vec<String> = due.recipients.iter().map(|r| r.to_sql()).collect();
        for batch in marked.chunks(1_000) {
            self.store
                .queue_dsn_done(DsnDoneParams {
                    submission: due.submission.to_sql(),
                    action: due.action,
                    recipients: batch.to_vec(),
                })
                .await?;
        }
        Ok(outcome)
    }

    async fn compose(
        &self,
        due: &DsnDue,
        submission: &crate::models::Submission,
        recipients: &[&QueuedRecipient],
        to: &str,
        object: Option<&str>,
    ) -> MailResult<Vec<u8>> {
        let invalid = || MailError::Unavailable("avis de non-remise impossible à écrire".into());
        let action = match due.action {
            DsnAction::Failed => ProtoAction::Failed,
            DsnAction::Delayed => ProtoAction::Delayed,
            DsnAction::Delivered => ProtoAction::Delivered,
            DsnAction::Relayed => ProtoAction::Relayed,
        };
        let fields: Vec<DsnRecipient> = recipients
            .iter()
            .filter_map(|recipient| {
                let result = recipient.last_result.as_ref();
                let status = result
                    .and_then(|r| r.enhanced.as_deref())
                    .and_then(EnhancedStatus::parse)
                    .or(match action {
                        ProtoAction::Failed => EnhancedStatus::new(5, 0, 0),
                        ProtoAction::Delayed => EnhancedStatus::new(4, 0, 0),
                        _ => EnhancedStatus::new(2, 0, 0),
                    })?;
                let diagnostic = result.and_then(|r| {
                    r.code.map(|code| {
                        let mut text = code.to_string();
                        if let Some(enhanced) = &r.enhanced {
                            text.push(' ');
                            text.push_str(enhanced);
                        }
                        if let Some(remote) = &r.text {
                            text.push(' ');
                            text.push_str(remote);
                        }
                        DsnDiagnostic::smtp(text)
                    })
                });
                Some(DsnRecipient {
                    original_recipient: None,
                    final_recipient: DsnAddress {
                        address_type: if recipient.address.is_ascii() {
                            "rfc822"
                        } else {
                            "utf-8"
                        }
                        .to_string(),
                        address: recipient.address.clone(),
                    },
                    action,
                    status,
                    remote_mta: result.and_then(|r| r.host.clone()),
                    diagnostic,
                    last_attempt_date: result.and_then(|r| r.at.as_ref()).and_then(offset),
                    will_retry_until: (action == ProtoAction::Delayed)
                        .then(|| offset(&submission.expires_at))
                        .flatten(),
                })
            })
            .collect();
        // Message joint : en-têtes (RET=HDRS), ou message entier jusqu'à 256 Kio (RET=FULL) ;
        // envoi REQUIRETLS : en-têtes seulement (RFC 8689 §5)
        let ret = match submission.dsn.ret {
            DsnReturn::Full if !submission.require_tls => DsnRet::Full,
            _ => DsnRet::Headers,
        };
        let original = match object {
            Some(object) => {
                let mut stream = content::open(&self.storage, object).await?;
                let head = content::read_head(&mut stream, MAX_ATTACHED).await?;
                let mut bytes = head.header;
                if ret == DsnRet::Full && head.complete {
                    bytes.extend_from_slice(&head.body_start);
                    while bytes.len() <= MAX_ATTACHED {
                        match futures::StreamExt::next(&mut stream).await {
                            Some(chunk) => bytes.extend_from_slice(&chunk?),
                            None => break,
                        }
                    }
                }
                bytes
            }
            None => Vec::new(),
        };
        let original_id = MessageHeaders::parse(&original).ok().and_then(|headers| {
            headers
                .fields
                .iter()
                .find(|field| field.is("Message-ID"))
                .map(|field| {
                    String::from_utf8_lossy(field.value)
                        .trim()
                        .trim_start_matches('<')
                        .trim_end_matches('>')
                        .to_string()
                })
        });
        // Avis déterministe : même identifiant, même date, mêmes octets à chaque reprise
        let mut seed = format!("{}|{}", due.submission.to_sql(), action.name());
        for recipient in &due.recipients {
            seed.push('|');
            seed.push_str(&recipient.to_sql());
        }
        let message_id = format!(
            "dsn.{}@{}",
            &lyxal_crypto::blake3_hex(seed.as_bytes())[..32],
            self.hostname
        );
        let date = recipients
            .iter()
            .filter_map(|r| {
                r.final_at
                    .as_ref()
                    .or(r.delayed_at.as_ref())
                    .or(r.last_result.as_ref().and_then(|l| l.at.as_ref()))
            })
            .filter_map(offset)
            .max()
            .or_else(|| offset(&submission.created_at))
            .ok_or_else(invalid)?;
        let from =
            Mailbox::parse(&format!("MAILER-DAEMON@{}", self.hostname)).ok_or_else(invalid)?;
        let to = Mailbox::parse(to).ok_or_else(invalid)?;
        let builder = DsnBuilder {
            reporting_mta: &self.hostname,
            from: &from,
            to: &to,
            message_id: &message_id,
            date,
            original_message_id: original_id.as_deref().filter(|id| !id.is_empty()),
            international: submission.smtputf8,
            original_envelope_id: submission.dsn.envid.as_deref(),
            arrival_date: offset(&submission.created_at).ok_or_else(invalid)?,
            future_release_request: submission.hold.as_deref(),
            recipients: &fields,
            ret,
            original: &original,
        };
        builder.build().map_err(|error| {
            tracing::warn!(%error, "avis de non-remise impossible à écrire");
            invalid()
        })
    }

    /// Avis d'un transfert mis en file vers l'adresse d'enveloppe d'origine `origin` (envoi
    /// d'origine `dsn`, expéditeur vide, sous la session système) ; une adresse que la file
    /// refuse (illisible) : aucun avis, compté.
    async fn queue(
        &self,
        bytes: Vec<u8>,
        submission: &crate::models::Submission,
        origin: String,
    ) -> MailResult<DsnOutcome> {
        let ingest = self.pipeline.ingest();
        // Avis déterministe : son empreinte (destinataire, expéditeur vide, octets) est sa clé
        // d'idempotence ; mis en file deux fois (reprise avant `fn::mail_queue_dsn_done`), il est
        // retrouvé au lieu d'être envoyé une seconde fois
        let idempotency_key = crate::delivery::delivery_key(&origin, "", &bytes);
        let params = SubmissionBeginParams {
            origin: Some(SubmissionOrigin::Dsn),
            from: String::new(),
            header_from: vec![format!("mailer-daemon@{}", self.hostname)],
            recipients: vec![SubmissionRecipient {
                address: origin,
                notify: None,
                orcpt: None,
            }],
            size: i64::try_from(bytes.len()).unwrap_or(i64::MAX),
            smtputf8: Some(submission.smtputf8),
            eight_bit: Some(bytes.iter().any(|byte| *byte >= 0x80)),
            dsn: None,
            client_reference: None,
            return_token: None,
            prefix: None,
            forward: None,
            tenant: Some(submission.tenant.to_sql()),
            identity: None,
            account: None,
            idempotency_key: Some(idempotency_key),
            // Avis d'un envoi REQUIRETLS : envoyé sous REQUIRETLS (RFC 8689 §5)
            require_tls: Some(submission.require_tls),
            tls_required_no: None,
            jmap: None,
        };
        match ingest
            .queue_submission(&self.store, params, Bytes::from(bytes))
            .await
        {
            Ok(_) => Ok(DsnOutcome::Queued),
            Err(error) if error.is_business() => {
                tracing::info!(code = %error.code(), "avis d'un transfert refusé par la file : aucun avis");
                Ok(DsnOutcome::Suppressed)
            }
            Err(error) => Err(error),
        }
    }

    /// Dépôt dans la boîte du compte expéditeur ; faux si le compte n'a plus de boîte (aucun
    /// avis, compté).
    async fn deposit(&self, bytes: Vec<u8>, target: RecipientTarget) -> MailResult<bool> {
        let bytes = Bytes::from(bytes);
        let message = ReceivedMessage {
            received: bytes.clone(),
            stored: bytes,
            sender: String::new(),
            recipients: vec![target],
            traps: Vec::new(),
            authentication: ["none".into(), "none".into(), "none".into(), "none".into()],
            quarantine: false,
            tls: true,
            received_at: MailDatetime::now(),
            origin: None,
            smtputf8: false,
            require_tls: false,
            analysis: None,
        };
        match self.pipeline.deliver(&message).await {
            PipelineResult::Delivered { .. } => Ok(true),
            PipelineResult::Rejected { .. } => Ok(false),
            PipelineResult::TempFail { code, .. }
                if code.starts_with("MAIL_ACCOUNT") || code == "MAIL_RECIPIENT_DISABLED" =>
            {
                Ok(false)
            }
            PipelineResult::TempFail { code, .. } => Err(MailError::Refused {
                code,
                retryable: true,
            }),
        }
    }
}
