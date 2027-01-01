// SPDX-License-Identifier: AGPL-3.0-only

//! Message à envoyer, tronc commun des ports 587 et 465 et de JMAP (`EmailSubmission/set`) :
//! lecture et adresses d'expéditeur, puis copie mise en file et paramètres de l'envoi. Aucun code
//! SMTP ni JMAP ici : chaque protocole traduit les refus dans les siens.
//!
//! L'antivirus (`AntivirusStage`) et la mise en file (`MailIngest::queue`) sont communs aussi ;
//! l'appelant réserve la mémoire de la copie avant [`Checked::prepare`].

use bytes::Bytes;
use lyxal_mail_proto::mime::{parse as parse_mime, Envelope, MimeLimits};
use lyxal_mail_proto::smtp::{Domain, DsnRet, MailFrom, Mailbox, RcptTo};

use super::message::{from_addresses, prepare_message, sender_addresses, SenderRefusal};
use crate::auth::{to_ascii_domain, MessageHeaders};
use crate::models::{
    DsnNotify, DsnRequest, DsnReturn, JmapDeposit, SubmissionBeginParams, SubmissionOrigin,
    SubmissionRecipient,
};

/// Place des en-têtes ajoutés à la copie (`Date`, `Message-ID`), en octets.
const ADDED_HEADERS: u64 = 256;

/// Message refusé avant toute lecture de la base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MessageRefusal {
    /// Message illisible.
    Message,
    /// En-tête illisible.
    Header,
    /// Adresses d'expéditeur refusées.
    Sender(SenderRefusal),
}

/// Message lisible, et ses adresses d'expéditeur : à contrôler par la base
/// (`fn::mail_sender_check`, `fn::mail_submission_begin`).
pub(crate) struct Checked<'m> {
    headers: MessageHeaders<'m>,
    /// Adresses des champs `From`, `Sender`, `Resent-*`, normalisées.
    pub(crate) senders: Vec<String>,
    /// Adresses du champ `From`, normalisées.
    pub(crate) from: Vec<String>,
    /// Enveloppe MIME.
    pub(crate) envelope: Envelope,
}

/// Ce que le protocole ajoute au message.
pub(crate) struct Outgoing<'a> {
    /// Adresse de retour ; vide : expéditeur vide.
    pub(crate) from: String,
    pub(crate) recipients: Vec<SubmissionRecipient>,
    /// Exigé par le client. Sinon, déduit par JMAP.
    pub(crate) smtputf8: bool,
    pub(crate) dsn: Option<DsnRequest>,
    pub(crate) require_tls: bool,
    /// En-tête `Received`, ou rien.
    pub(crate) received: &'a str,
    /// Date des en-têtes ajoutés.
    pub(crate) date: &'a str,
    pub(crate) hostname: &'a str,
    pub(crate) jmap: Option<JmapDeposit>,
}

impl<'m> Checked<'m> {
    /// Lit un message.
    pub(crate) fn read(raw: &'m [u8]) -> Result<Self, MessageRefusal> {
        let parsed =
            parse_mime(raw, &MimeLimits::default()).map_err(|_| MessageRefusal::Message)?;
        let headers = MessageHeaders::parse(raw).map_err(|_| MessageRefusal::Header)?;
        let senders = sender_addresses(&headers).map_err(MessageRefusal::Sender)?;
        let from = from_addresses(&headers).map_err(MessageRefusal::Sender)?;
        Ok(Self {
            headers,
            senders,
            from,
            envelope: parsed.envelope,
        })
    }

    /// Vrai si l'en-tête a des octets 8 bits : l'envoi exige `SMTPUTF8`.
    pub(crate) fn has_utf8_header(&self) -> bool {
        self.headers
            .fields
            .iter()
            .any(|field| !field.raw.is_ascii())
    }

    /// Copie à mettre en file (sans `Bcc`, en-têtes manquants ajoutés) et paramètres de l'envoi.
    /// `TLS-Required: No` (RFC 8689 §3, §4.1) est ignoré sous `REQUIRETLS` ; il est honoré à
    /// l'envoi (décision W13).
    pub(crate) fn prepare(self, outgoing: Outgoing<'_>) -> (SubmissionBeginParams, Bytes) {
        let tls_required_no = !outgoing.require_tls && tls_required_no(&self.headers);
        let copy = prepare_message(
            &self.headers,
            outgoing.received,
            outgoing.date,
            outgoing.hostname,
        );
        let params = SubmissionBeginParams {
            origin: Some(SubmissionOrigin::Submission),
            from: outgoing.from,
            header_from: self.senders,
            recipients: outgoing.recipients,
            size: i64::try_from(copy.len()).unwrap_or(i64::MAX),
            smtputf8: Some(outgoing.smtputf8),
            eight_bit: Some(!copy.is_ascii()),
            dsn: outgoing.dsn,
            client_reference: None,
            return_token: None,
            prefix: None,
            forward: None,
            tenant: None,
            identity: None,
            account: None,
            idempotency_key: None,
            require_tls: Some(outgoing.require_tls),
            tls_required_no: Some(tls_required_no),
            jmap: outgoing.jmap,
        };
        (params, Bytes::from(copy))
    }
}

/// Place de la copie d'un message de `size` octets, en-tête `received` compris.
pub(crate) fn copy_bytes(size: u64, received: &str) -> u64 {
    size.saturating_add(received.len() as u64)
        .saturating_add(ADDED_HEADERS)
}

/// Adresse d'un destinataire telle que la file la range : partie locale sous sa forme d'enveloppe,
/// domaine ASCII. `None` pour une adresse littérale : aucun envoi vers une adresse IP.
pub(crate) fn recipient_address(mailbox: &Mailbox) -> Option<String> {
    let Domain::Name(name) = mailbox.domain() else {
        return None;
    };
    let domain = to_ascii_domain(name)?;
    Some(format!("{}@{domain}", mailbox.smtp_local_part()))
}

/// Avis demandés par `MAIL FROM` ; l'appelant a contrôlé `ENVID`.
pub(crate) fn dsn_request(mail: &MailFrom) -> Option<DsnRequest> {
    let ret = mail.dsn_ret.map(|ret| match ret {
        DsnRet::Full => DsnReturn::Full,
        DsnRet::Headers => DsnReturn::Hdrs,
    });
    let envid = mail.decoded_envid();
    (ret.is_some() || envid.is_some()).then_some(DsnRequest { ret, envid })
}

/// Destinataire à mettre en file à l'adresse `address`, avec les avis demandés par `RCPT TO`.
pub(crate) fn outbound_recipient(address: String, rcpt: RcptTo) -> SubmissionRecipient {
    let notify = rcpt.dsn_notify.map(|notify| {
        [
            (notify.never, DsnNotify::Never),
            (notify.success, DsnNotify::Success),
            (notify.failure, DsnNotify::Failure),
            (notify.delay, DsnNotify::Delay),
        ]
        .into_iter()
        .filter_map(|(set, word)| set.then_some(word))
        .collect()
    });
    let orcpt = rcpt
        .dsn_orcpt
        .map(|orcpt| format!("{};{}", orcpt.address_type, orcpt.address));
    SubmissionRecipient {
        address,
        notify,
        orcpt,
    }
}

/// Vrai si l'en-tête porte un seul champ `TLS-Required`, de valeur `No` (RFC 8689 §3 : sans égard
/// à la casse, espaces repliées) ; un champ répété ou une autre valeur ne sont pas honorés.
fn tls_required_no(headers: &MessageHeaders<'_>) -> bool {
    let mut fields = headers
        .fields
        .iter()
        .filter(|field| field.is("TLS-Required"));
    match (fields.next(), fields.next()) {
        (Some(field), None) => String::from_utf8_lossy(field.value)
            .trim_matches([' ', '\t', '\r', '\n'])
            .eq_ignore_ascii_case("no"),
        _ => false,
    }
}
