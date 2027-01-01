// SPDX-License-Identifier: AGPL-3.0-only

//! `EmailSubmission/*` (RFC 8621 §7) : message rangé relu, contrôlé comme celui des ports 587 et
//! 465, puis mis en file au nom de la personne.
//!
//! Un envoi mis en file est annoncé même si la suite échoue ; si personne ne sait s'il est parti,
//! la méthode répond `serverPartialFail`. Le serveur ne refait jamais un envoi de lui-même.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::SystemTime;

use bytes::Bytes;
use lyxal_jmap::error::{MethodError, MethodErrorKind, SetError};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::filter::Filter;
use lyxal_jmap::method::{
    project, read_sort, select_properties, GetArguments, GetResponse, QueryArguments,
    QueryChangesArguments, QueryResponse, SetArguments, SetResponse, Sort,
};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::types::{Id, IdRef, UtcDate};
use lyxal_mail_proto::jmap::mail::blob::PartPath;
use lyxal_mail_proto::jmap::mail::build::BUILD_OVERHEAD;
use lyxal_mail_proto::jmap::mail::identity::{Identity, FORBIDDEN_FROM};
use lyxal_mail_proto::jmap::mail::submission::{
    read_cancel, Delivered, DeliveryStatus, Displayed, EmailSubmission, Envelope, EnvelopeAddress,
    OnSuccess, Release, SubmissionCondition, SubmissionCreate, SubmissionSort, UndoStatus,
    FORBIDDEN_MAIL_FROM, FORBIDDEN_TO_SEND, INVALID_EMAIL, INVALID_RECIPIENTS, NO_RECIPIENTS,
    TOO_MANY_RECIPIENTS,
};
use lyxal_mail_proto::smtp::{DsnOrcpt, Mailbox, ReversePath};
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::{Map, Value};
use surrealdb::types::RecordId;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use super::blob::Stored;
use super::objects::count;
use super::set::{self, Failure, Writer, Written};
use super::{compute, id, json_of, key, method_error, state, unreadable, MailScope};
use lyxal_jmap::service::{Call, Meter};

use crate::delivery::ScanOutcome;
use crate::error::MailError;
use crate::mime::datetime;
use crate::models::{
    DsnNotify, EmailPart, JmapDeposit, JmapRecipient, JmapRecipientsParams, JmapSubmission,
    JmapSubmissionDeleteParams, JmapSubmissionKeys, JmapSubmissionListParams, MailDatetime,
    MailRecordId, MailValue, RecipientState, SubmissionBeginParams, SubmissionCancelParams,
    SubmissionHold, SubmissionUndo, SyncPoint,
};
use crate::smtp::rfc5322_date;
use crate::store::MailStore;
use crate::submission::{
    copy_bytes, dsn_request, normalize_address, outbound_recipient, recipient_address, Checked,
    MessageRefusal, Outgoing, SenderRefusal,
};

/// Destinataires d'un envoi au plus : borne de `fn::mail_submission_begin`.
const MAX_SUBMISSION_RECIPIENTS: usize = 1_000;
/// Destinataires lus ensemble : borne de `fn::mail_jmap_submission_recipients`.
const RECIPIENTS_BATCH: i64 = 5_000;
/// Mémoire comptée par envoi, puis par destinataire : la réponse de la base et l'objet JSON.
const SUBMISSION_BYTES: u64 = 4 * 1024;
const RECIPIENT_BYTES: u64 = 4 * 1024;
/// Mémoire d'une requête : 10 000 envois au plus, critères et identifiants.
const QUERY_BYTES: u64 = 5 * 1024 * 1024;
/// Réponse SMTP rendue au plus, en octets.
const MAX_REPLY_BYTES: usize = 1_000;

/// Propriétés posées par le serveur, rendues à la création.
const SET_BY_SERVER: [&str; 8] = [
    "id",
    "threadId",
    "envelope",
    "sendAt",
    "undoStatus",
    "deliveryStatus",
    "dsnBlobIds",
    "mdnBlobIds",
];

/// Référence d'un envoi désigné par le client.
fn record(id: &Id) -> String {
    RecordId::new("mail_submission", id.as_str()).to_sql()
}

fn submission_key(record: &MailRecordId) -> Result<Id, MethodError> {
    key(record).ok_or_else(|| unreadable("clé d'un envoi"))
}

fn utc(date: &MailDatetime) -> Result<UtcDate, MethodError> {
    OffsetDateTime::from_unix_timestamp(date.timestamp())
        .ok()
        .and_then(UtcDate::new)
        .ok_or_else(|| unreadable("date d'un envoi"))
}

fn undo_status(undo: SubmissionUndo) -> UndoStatus {
    match undo {
        SubmissionUndo::Pending => UndoStatus::Pending,
        SubmissionUndo::Final => UndoStatus::Final,
        SubmissionUndo::Canceled => UndoStatus::Canceled,
    }
}

/// Dernière réponse sur une ligne ; composée au format du §7 sans essai.
fn smtp_reply(row: &JmapRecipient) -> String {
    let Some(code) = row.code else {
        return match row.state {
            RecipientState::Scheduled | RecipientState::Running => "250 2.0.0 Queued",
            RecipientState::Delivered => "250 2.0.0 Delivered",
            RecipientState::Relayed => "250 2.0.0 Relayed",
            RecipientState::Canceled => "554 5.0.0 Canceled by the sender",
            RecipientState::Expired => "554 5.4.7 Delivery time expired",
            RecipientState::Failed | RecipientState::Bounced => "554 5.0.0 Delivery failed",
        }
        .to_owned();
    };
    let mut reply = code.to_string();
    for word in [&row.enhanced, &row.text].into_iter().flatten() {
        reply.push(' ');
        reply.extend(word.chars().map(|c| if c.is_control() { ' ' } else { c }));
    }
    reply.truncate(reply.floor_char_boundary(MAX_REPLY_BYTES));
    reply
}

fn delivery(row: &JmapRecipient) -> DeliveryStatus {
    DeliveryStatus {
        smtp_reply: smtp_reply(row),
        delivered: match row.state {
            RecipientState::Scheduled | RecipientState::Running => Delivered::Queued,
            RecipientState::Delivered => Delivered::Yes,
            RecipientState::Relayed => Delivered::Unknown,
            RecipientState::Failed
            | RecipientState::Expired
            | RecipientState::Canceled
            | RecipientState::Bounced => Delivered::No,
        },
        displayed: Displayed::Unknown,
    }
}

/// Destinataire de l'enveloppe, paramètres décodés.
fn envelope_recipient(row: &JmapRecipient) -> EnvelopeAddress {
    let mut parameters = BTreeMap::new();
    if let Some(notify) = &row.notify {
        let words: Vec<&str> = notify
            .iter()
            .map(|word| match word {
                DsnNotify::Never => "NEVER",
                DsnNotify::Success => "SUCCESS",
                DsnNotify::Failure => "FAILURE",
                DsnNotify::Delay => "DELAY",
            })
            .collect();
        parameters.insert("NOTIFY".to_owned(), Some(words.join(",")));
    }
    if let Some((address_type, address)) = row.orcpt.as_deref().and_then(|o| o.split_once(';')) {
        let orcpt = DsnOrcpt {
            address_type: address_type.to_owned(),
            address: address.to_owned(),
        };
        let decoded = orcpt
            .decode()
            .map(|orcpt| format!("{};{}", orcpt.address_type, orcpt.address));
        parameters.insert("ORCPT".to_owned(), decoded);
    }
    EnvelopeAddress {
        email: row.address.clone(),
        parameters: (!parameters.is_empty()).then_some(parameters),
    }
}

/// Paramètres de l'adresse de retour, tels que rangés.
fn stored_parameters(
    value: Option<MailValue>,
) -> Result<Option<BTreeMap<String, Option<String>>>, MethodError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let read = serde_json::from_value(value.into_json_value());
    read.map(Some)
        .map_err(|_| unreadable("paramètres d'un envoi"))
}

fn submission(
    row: JmapSubmission,
    recipients: Option<&Vec<JmapRecipient>>,
) -> Result<EmailSubmission, MethodError> {
    let mail_from = EnvelopeAddress {
        email: row.sender,
        parameters: stored_parameters(row.parameters)?,
    };
    Ok(EmailSubmission {
        id: submission_key(&row.id)?,
        identity_id: id(row.sender_identity)?,
        email_id: id(row.email_id)?,
        thread_id: id(row.thread)?,
        envelope: recipients.map(|recipients| Envelope {
            mail_from,
            rcpt_to: recipients.iter().map(envelope_recipient).collect(),
        }),
        send_at: utc(&row.send_at)?,
        undo_status: undo_status(row.undo),
        delivery_status: recipients.map(|recipients| {
            recipients
                .iter()
                .map(|row| (row.address.clone(), delivery(row)))
                .collect()
        }),
        // Le lien avec les avis reçus n'est pas encore tenu
        dsn_blob_ids: Vec::new(),
        mdn_blob_ids: Vec::new(),
    })
}

/// Message à mettre en file, préparé hors de la boucle asynchrone.
struct Order {
    raw: Bytes,
    email: Id,
    identity: Identity,
    envelope: Option<Envelope>,
    date: String,
    hostname: String,
}

/// Envoi prêt, et s'il est différé.
struct Ready {
    params: SubmissionBeginParams,
    copy: Bytes,
    delayed: bool,
}

fn invalid_envelope() -> SetError {
    SetError::invalid_properties(["envelope"])
}

fn invalid_email(properties: &[&str]) -> SetError {
    let properties: Vec<Value> = properties.iter().map(|name| Value::from(*name)).collect();
    SetError::new(INVALID_EMAIL).with("properties", properties)
}

impl Order {
    fn prepare(self) -> Result<Ready, SetError> {
        let message = Checked::read(&self.raw).map_err(|refusal| match refusal {
            MessageRefusal::Message | MessageRefusal::Header => {
                invalid_email(&[]).describe("The message cannot be read.")
            }
            MessageRefusal::Sender(SenderRefusal::Forbidden) => SetError::new(FORBIDDEN_FROM),
            MessageRefusal::Sender(SenderRefusal::Malformed | SenderRefusal::TooMany) => {
                invalid_email(&["from"])
            }
        })?;
        let envelope = match self.envelope {
            Some(envelope) => envelope,
            None => {
                let mut envelope = Envelope::from_email(&message.envelope)?;
                let sender = normalize_address(&envelope.mail_from.email);
                if sender.as_ref() != Ok(&self.identity.email) {
                    envelope.mail_from.email.clone_from(&self.identity.email);
                }
                envelope
            }
        };
        let mail = envelope
            .mail_from
            .mail_from()
            .ok_or_else(invalid_envelope)?;
        let from = match &mail.reverse_path {
            ReversePath::Null => String::new(),
            ReversePath::Mailbox(mailbox) => normalize_address(&mailbox.to_string())
                .map_err(|_| SetError::new(FORBIDDEN_MAIL_FROM))?,
        };
        let (mut recipients, mut invalid) =
            (Vec::with_capacity(envelope.rcpt_to.len()), Vec::new());
        let mut seen = HashSet::with_capacity(envelope.rcpt_to.len());
        for to in &envelope.rcpt_to {
            let address = Mailbox::parse(&to.email)
                .as_ref()
                .and_then(recipient_address);
            let Some(address) = address else {
                invalid.push(Value::from(to.email.as_str()));
                continue;
            };
            let rcpt = to.rcpt_to().ok_or_else(invalid_envelope)?;
            if seen.insert(address.clone()) {
                recipients.push(outbound_recipient(address, rcpt));
            }
        }
        if !invalid.is_empty() {
            return Err(SetError::new(INVALID_RECIPIENTS).with("invalidRecipients", invalid));
        }
        if recipients.is_empty() {
            return Err(SetError::new(NO_RECIPIENTS));
        }
        if recipients.len() > MAX_SUBMISSION_RECIPIENTS {
            return Err(
                SetError::new(TOO_MANY_RECIPIENTS).with("maxRecipients", MAX_SUBMISSION_RECIPIENTS)
            );
        }
        let hold = envelope.release()?.map(hold).transpose()?;
        let parameters = envelope.mail_from.parameters;
        let ascii = from.is_ascii() && recipients.iter().all(|to| to.address.is_ascii());
        let delayed = hold.is_some();
        let outgoing = Outgoing {
            from,
            smtputf8: mail.smtputf8 || !ascii || message.has_utf8_header(),
            dsn: dsn_request(&mail),
            require_tls: mail.requiretls,
            recipients,
            received: "",
            date: &self.date,
            hostname: &self.hostname,
            jmap: Some(JmapDeposit {
                email_id: self.email.into_string(),
                sender_identity: self.identity.id.into_string(),
                from: message.from.clone(),
                parameters: parameters.map(|parameters| {
                    let members = parameters.into_iter();
                    let members: Map<String, Value> =
                        members.map(|(name, value)| (name, value.into())).collect();
                    Value::Object(members).into_value()
                }),
                hold,
            }),
        };
        let (params, copy) = message.prepare(outgoing);
        Ok(Ready {
            params,
            copy,
            delayed,
        })
    }
}

/// Départ différé, et sa demande telle que l'avis la cite (RFC 4865 §5.1.2).
fn hold(release: Release) -> Result<SubmissionHold, SetError> {
    Ok(match release {
        Release::After(seconds) => SubmissionHold {
            request: format!("for;{seconds}"),
            seconds: Some(seconds.into()),
            until: None,
        },
        Release::At(date) => {
            let at = date.get();
            let text = at.format(&Rfc3339).map_err(|_| invalid_envelope())?;
            let until = datetime(at.unix_timestamp(), at.nanosecond());
            SubmissionHold {
                request: format!("until;{text}"),
                seconds: None,
                until: Some(until.ok_or_else(invalid_envelope)?),
            }
        }
    })
}

/// Refus de la base propres à un envoi ; les autres suivent la table commune.
fn refusal(error: MailError) -> Failure {
    let number = |name: &str| error.detail(name).cloned().unwrap_or(Value::Null);
    match error.code().as_str() {
        "MAIL_MESSAGE_NOT_FOUND" => SetError::invalid_properties(["emailId"]),
        "MAIL_IDENTITY_NOT_FOUND" => SetError::invalid_properties(["identityId"]),
        // Rang 0 : l'adresse de retour ; les suivants : l'en-tête
        "MAIL_SENDER_FORBIDDEN" => {
            let refused = error.detail("refused").and_then(Value::as_array);
            let first = refused.and_then(|ranks| ranks.first()?.as_i64());
            SetError::new(if first == Some(0) {
                FORBIDDEN_MAIL_FROM
            } else {
                FORBIDDEN_FROM
            })
        }
        "MAIL_PERMISSION_DENIED" => forbidden_to_send(),
        "MAIL_SEND_AT_INVALID" => {
            invalid_envelope().describe("The requested release time is too far away.")
        }
        "MAIL_SEND_DELAYED_LIMIT_EXCEEDED" => SetError::new(SetError::OVER_QUOTA)
            .describe("Too many messages are waiting for their release time."),
        "MAIL_SEND_LIMIT_EXCEEDED" => {
            SetError::new(SetError::RATE_LIMIT).describe("The daily sending limit is reached.")
        }
        "MAIL_SUBMISSION_TOO_MANY_RECIPIENTS" => {
            SetError::new(TOO_MANY_RECIPIENTS).with("maxRecipients", number("max_recipients"))
        }
        "MAIL_MESSAGE_TOO_LARGE" => {
            SetError::new(SetError::TOO_LARGE).with("maxSize", number("max_message_bytes"))
        }
        "MAIL_INVALID_PARAMETERS" => {
            let fields = error.invalid_fields();
            let names: Vec<&str> = fields.iter().map(|(field, _)| field.as_str()).collect();
            if names.is_empty()
                || names.iter().any(|name| {
                    !matches!(
                        *name,
                        "from" | "recipients" | "dsn" | "jmap" | "header_from"
                    )
                })
            {
                return set::refusal(error);
            }
            if names.contains(&"header_from") {
                invalid_email(&["from"])
            } else {
                invalid_envelope()
            }
        }
        _ => return set::refusal(error),
    }
    .into()
}

fn forbidden_to_send() -> SetError {
    SetError::new(FORBIDDEN_TO_SEND).describe("You are not allowed to send messages.")
}

/// Envois d'un appel dont le message peut changer ensuite.
#[derive(Default)]
struct Done {
    /// Message de chaque envoi réussi, créé, modifié ou détruit.
    emails: HashMap<Id, Id>,
    /// Envois annulés.
    canceled: Vec<Id>,
}

impl MailScope {
    /// Lit des envois du compte ; tous s'il n'en est pas demandé, un de plus que ce qu'un `/get`
    /// peut rendre. Destinataires lus si `whole`. Rend l'état lu avec eux.
    async fn submissions(
        &self,
        ids: Option<&[Id]>,
        whole: bool,
        meter: &mut Meter,
    ) -> Result<(Vec<EmailSubmission>, i64), MethodError> {
        let store = &self.mail.store;
        let account = self.grant.scope().account;
        let all = self.mail.limits.max_objects_in_get + 1;
        let asked = ids.map_or(all, <[Id]>::len);
        meter.take(asked as u64 * SUBMISSION_BYTES)?;
        let read = store
            .jmap_submissions(JmapSubmissionListParams {
                account: account.clone(),
                submissions: ids.map(|ids| ids.iter().map(record).collect()),
                limit: ids
                    .is_none()
                    .then_some(i64::try_from(all).unwrap_or(i64::MAX)),
            })
            .await
            .map_err(method_error)?;
        let mut recipients: HashMap<String, Vec<JmapRecipient>> = HashMap::new();
        if whole {
            let total = read
                .submissions
                .iter()
                .map(|row| count(row.recipient_count));
            meter.take(total.sum::<u64>().saturating_mul(RECIPIENT_BYTES))?;
            let mut left = read.submissions.iter().peekable();
            while left.peek().is_some() {
                let (mut batch, mut size) = (Vec::new(), 0);
                while let Some(row) = left.next_if(|row| {
                    batch.is_empty() || size + row.recipient_count <= RECIPIENTS_BATCH
                }) {
                    size += row.recipient_count;
                    batch.push(row.id.to_sql());
                }
                let page = store
                    .jmap_submission_recipients(JmapRecipientsParams {
                        account: account.clone(),
                        submissions: batch,
                    })
                    .await
                    .map_err(method_error)?;
                let page = page.submissions.into_iter();
                recipients.extend(page.map(|one| (one.id.to_sql(), one.recipients)));
            }
        }
        let rows = read.submissions;
        let work = move |_: &mut Meter| {
            rows.into_iter()
                .map(|row| {
                    let recipients = recipients.get(&row.id.to_sql());
                    submission(row, recipients)
                })
                .collect::<Result<_, _>>()
        };
        let start = meter.used();
        Ok((compute(meter, start, work).await?, read.state))
    }

    pub(super) async fn submission_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties =
            select_properties(get.properties.as_deref(), &EmailSubmission::PROPERTIES)?;
        let whole = properties
            .iter()
            .any(|name| matches!(*name, "envelope" | "deliveryStatus"));
        let ids = get.ids.as_deref();
        let (found, at) = if ids.is_some_and(<[Id]>::is_empty) {
            let states = self.mail.store.jmap_states(self.grant.scope()).await;
            let at = states.map_err(method_error)?.submission;
            (Vec::new(), at)
        } else {
            self.submissions(ids, whole, meter).await?
        };
        if found.len() > self.mail.limits.max_objects_in_get {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let known: HashSet<&Id> = found.iter().map(|one| &one.id).collect();
        let mut not_found = get.ids.clone().unwrap_or_default();
        not_found.retain(|id| !known.contains(id));
        let work = move |_: &mut Meter| {
            let found = found.iter();
            found
                .map(|submission| project(submission, &properties))
                .collect::<Result<_, _>>()
        };
        GetResponse {
            account_id: Some(self.id.clone()),
            state: Some(state::write(SyncPoint::at(at))),
            list: compute(meter, 0, work).await?,
            not_found,
        }
        .into_value()
    }

    pub(super) async fn submission_query(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let query = QueryArguments::read(&mut fields);
        let mut query = fields.arguments(Some(query))?;
        let filter = submission_filter(query.filter.take())?;
        let sort = read_sort(std::mem::take(&mut query.sort), SubmissionSort::read)?;
        meter.take(QUERY_BYTES)?;
        let read = self.mail.store.jmap_submission_query(self.grant.scope());
        let read = read.await.map_err(method_error)?;
        let rows = read.submissions;
        let work = move |_: &mut Meter| select_submissions(rows, filter.as_ref(), &sort);
        let ids = compute(meter, 0, work).await?;
        let max = self.mail.limits.max_objects_in_get as u64;
        let page = query.page(&ids, max)?;
        json_of(&QueryResponse {
            account_id: self.id.clone(),
            query_state: state::write(SyncPoint::at(read.state)),
            can_calculate_changes: false,
            position: page.position,
            ids: page.ids,
            total: query.calculate_total.then_some(ids.len() as u64),
            limit: page.limit,
        })
    }

    /// `EmailSubmission/query` annonce `canCalculateChanges: false` : le client relance sa requête.
    pub(super) fn submission_query_changes(
        &self,
        mut fields: Fields,
    ) -> Result<Value, MethodError> {
        let query = QueryChangesArguments::read(&mut fields)?;
        let query = fields.arguments(Some(query))?;
        submission_filter(query.filter)?;
        read_sort(query.sort, SubmissionSort::read)?;
        Err(MethodErrorKind::CannotCalculateChanges.into())
    }

    pub(super) async fn submission_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let on_success = OnSuccess::read(&mut fields)?;
        let set = SetArguments::read(&mut fields, &self.mail.limits)?;
        let set = fields.arguments(Some(set))?;
        let expected = set.if_in_state.as_deref();
        let mut writer = Writer::open(self, Written::Submission, expected).await?;
        let mut response = SetResponse::default();
        let mut done = Done::default();
        let identities = if set.create.is_empty() {
            Vec::new()
        } else {
            self.identities(call.meter).await?.0
        };
        for (creation, fields) in set.create {
            let made = if writer.is_late() {
                Err(SetError::try_later().into())
            } else {
                self.submit(fields, &identities, &mut writer, call).await
            };
            match made {
                Ok((id, email)) => {
                    call.created.insert(creation.clone(), id.clone());
                    // `pending` même si la relecture échoue : un envoi neuf peut être annulé, quoi
                    // que le client ait demandé
                    let known = serde_json::json!({ "id": id.as_str(), "undoStatus": "pending" });
                    response.created.insert(creation, known);
                    done.emails.insert(id, email);
                }
                Err(failure) => {
                    let error = failure.object()?;
                    self.mail.sending.refused(error.kind());
                    response.not_created.insert(creation, error);
                }
            }
        }
        for reference in set.will_destroy {
            let refused = SetError::new(SetError::WILL_DESTROY);
            response.not_updated.insert(reference.to_string(), refused);
        }
        self.change_submissions(
            set.update,
            set.destroy,
            &mut response,
            &mut done,
            &mut writer,
            call,
        )
        .await?;
        self.show_submissions(&mut response, &done, call.meter)
            .await;
        writer.finish(&mut response).await?;
        self.on_success(on_success, &done, call).await;
        response.into_value()
    }

    /// Met un message en file : l'envoi et son message.
    async fn submit(
        &self,
        fields: Fields,
        identities: &[Identity],
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(Id, Id), Failure> {
        let asked = SubmissionCreate::read(fields)?;
        if !self.grant.may_send() {
            return Err(forbidden_to_send().into());
        }
        let identity = call.created.resolve(&asked.identity_id);
        let identity = identities
            .iter()
            .find(|found| identity.as_ref() == Some(&found.id))
            .ok_or_else(|| SetError::invalid_properties(["identityId"]))?;
        let unknown = || SetError::invalid_properties(["emailId"]);
        let email = call.created.resolve(&asked.email_id).ok_or_else(unknown)?;
        let parts = [EmailPart::Structure, EmailPart::Content];
        let mut meter = self.compose_meter();
        let read = self.email_rows(vec![email.as_str().to_owned()], &parts, &mut meter);
        let read = read.await.map_err(|error| self.not_ready(error))?;
        let row = read.into_iter().next().ok_or_else(unknown)?;
        let file = Stored::email(row)?;

        let raw = self
            .mail
            .blob_bytes(&file, &PartPath::default(), &mut meter)
            .await
            .map_err(|error| self.not_ready(error))?
            .ok_or_else(unknown)?;
        meter
            .take(copy_bytes(raw.len() as u64, "") + BUILD_OVERHEAD)
            .map_err(|error| self.not_ready(error))?;
        let raw = Bytes::from(raw);
        match self.mail.antivirus.scan(&raw).await {
            ScanOutcome::Clean | ScanOutcome::NotScanned => {}
            ScanOutcome::Infected => {
                let refused = invalid_email(&["attachments"]);
                return Err(refused.describe("The message contains a virus.").into());
            }
            ScanOutcome::Unavailable(code) => {
                tracing::warn!(code = %code, "JMAP : antivirus injoignable, envoi à refaire");
                return Err(SetError::try_later().into());
            }
        }
        let order = Order {
            raw,
            email: email.clone(),
            identity: identity.clone(),
            envelope: asked.envelope,
            date: rfc5322_date(SystemTime::now()),
            hostname: self.mail.hostname.clone(),
        };
        let work = |meter: &mut Meter| {
            let ready = order.prepare();
            // Compté jusqu'à la fin de sa mise en file
            let copy = ready.as_ref().map_or(0, |ready| ready.copy.len() as u64);
            meter.release_to(copy + BUILD_OVERHEAD);
            Ok(ready)
        };
        let ready = compute(&mut meter, 0, work).await??;

        // Droits, limites et compteurs de la personne : sa session, pas celle de l'hôte
        let person = MailStore::new(self.login.client.clone());
        let wrote = std::mem::replace(&mut call.wrote, true);
        let queue = self
            .mail
            .ingest
            .enqueue(&person, ready.params, ready.copy, writer.if_state());
        let queued = match queue.await {
            Ok(queued) => queued,
            // Personne ne sait s'il partira : la méthode finit en `serverPartialFail`
            Err(failure) if failure.unknown => return Err(method_error(failure.error).into()),
            Err(failure) => {
                call.wrote = wrote;
                return Err(refusal(failure.error));
            }
        };
        match (queued.old_state, queued.new_state) {
            (Some(old), Some(new)) => writer.note(old, new),
            _ => writer.note_unknown(),
        }
        self.mail.sending.sent(ready.delayed);
        Ok((submission_key(&queued.submission)?, email))
    }

    /// Annule, puis détruit.
    async fn change_submissions(
        &self,
        update: Vec<(IdRef, Result<PatchObject, SetError>)>,
        destroy: Vec<IdRef>,
        response: &mut SetResponse,
        done: &mut Done,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(), MethodError> {
        // Envois désignés : tels que le client les voit, et leur message
        let mut asked: Vec<Id> = Vec::new();
        for reference in update.iter().map(|(id, _)| id).chain(&destroy) {
            asked.extend(call.created.resolve(reference));
        }
        asked.sort_unstable();
        asked.dedup();
        if asked.is_empty() && update.is_empty() && destroy.is_empty() {
            return Ok(());
        }
        let known: HashMap<Id, EmailSubmission> = if asked.is_empty() {
            HashMap::new()
        } else {
            let whole = !update.is_empty();
            let (found, _) = self.submissions(Some(&asked), whole, call.meter).await?;
            found.into_iter().map(|one| (one.id.clone(), one)).collect()
        };
        let find = |reference: &IdRef, call: &Call<'_>| {
            let id = call.created.resolve(reference);
            id.and_then(|id| known.get(&id))
                .ok_or_else(|| SetError::new(SetError::NOT_FOUND))
        };
        for (reference, patch) in update {
            let name = reference.to_string();
            let changed = match find(&reference, call) {
                Ok(current) => self
                    .cancel(current, patch, writer, call)
                    .await
                    .map(|canceled| (current, canceled)),
                Err(error) => Err(error.into()),
            };
            match changed {
                Ok((current, canceled)) => {
                    if canceled {
                        self.mail.sending.canceled();
                        done.canceled.push(current.id.clone());
                    }
                    done.emails
                        .insert(current.id.clone(), current.email_id.clone());
                    response.updated.insert(current.id.clone(), Value::Null);
                }
                Err(failure) => {
                    response.not_updated.insert(name, failure.object()?);
                }
            }
        }
        for reference in destroy {
            let name = reference.to_string();
            let destroyed = match find(&reference, call) {
                Ok(_) if writer.is_late() => Err(SetError::try_later().into()),
                Ok(current) => {
                    let params = JmapSubmissionDeleteParams {
                        account: self.grant.account().to_sql(),
                        if_state: writer.if_state(),
                        submission: record(&current.id),
                    };
                    let store = &self.mail.store;
                    set::write(call, || store.jmap_submission_delete(params.clone()))
                        .await
                        .map(|gone| (current, gone))
                }
                Err(error) => Err(error.into()),
            };
            match destroyed {
                Ok((current, gone)) => {
                    writer.note(gone.old_state, gone.new_state);
                    done.emails
                        .insert(current.id.clone(), current.email_id.clone());
                    response.destroyed.push(current.id.clone());
                }
                Err(failure) => {
                    response.not_destroyed.insert(name, failure.object()?);
                }
            }
        }
        Ok(())
    }

    /// Modifie un envoi : seule son annulation existe. Vrai s'il est annulé par cet appel.
    async fn cancel(
        &self,
        current: &EmailSubmission,
        patch: Result<PatchObject, SetError>,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<bool, Failure> {
        let Value::Object(shown) = json_of(current)? else {
            return Err(unreadable("envoi").into());
        };
        let changed = patch?.changes(&shown, &EmailSubmission::FIXED)?;
        if !read_cancel(Fields::new(changed))? {
            return Ok(false);
        }
        if writer.is_late() {
            return Err(SetError::try_later().into());
        }
        let params = SubmissionCancelParams {
            submission: record(&current.id),
            account: Some(self.grant.account().to_sql()),
            if_state: writer.if_state(),
        };
        let store = &self.mail.store;
        let canceled = set::write(call, || store.submission_cancel(params.clone())).await?;
        if let (Some(old), Some(new)) = (canceled.old_state, canceled.new_state) {
            writer.note(old, new);
        }
        Ok(true)
    }

    /// Complète la réponse par ce que le serveur a posé. Un échec ici ne change rien à ce qui est
    /// fait : le client relira les envois.
    async fn show_submissions(&self, response: &mut SetResponse, done: &Done, meter: &mut Meter) {
        let created = response.created.values();
        let created = created.filter_map(|made| Id::new(made.get("id")?.as_str()?));
        let ids: Vec<Id> = created.chain(done.canceled.iter().cloned()).collect();
        if ids.is_empty() {
            return;
        }
        let found = match self.submissions(Some(&ids), true, meter).await {
            Ok((found, _)) => found,
            Err(error) => {
                tracing::warn!(
                    kind = error.kind.as_str(),
                    "JMAP : envois faits, relecture en échec"
                );
                return;
            }
        };
        for submission in found {
            let created = response.created.values_mut().find(|made| {
                made.get("id").and_then(Value::as_str) == Some(submission.id.as_str())
            });
            let (shown, properties) = match created {
                Some(made) => (made, &SET_BY_SERVER[..]),
                None => match response.updated.get_mut(&submission.id) {
                    Some(updated) => (updated, &["deliveryStatus"][..]),
                    None => continue,
                },
            };
            if let Ok(value) = project(&submission, properties) {
                *shown = value;
            }
        }
    }

    /// Un seul `Email/set` implicite pour les messages des envois réussis (§7.5).
    async fn on_success(&self, asked: OnSuccess, done: &Done, call: &mut Call<'_>) {
        if asked.is_empty() {
            return;
        }
        let created = &*call.created;
        let email = |reference: &IdRef| {
            let id = created.resolve(reference)?;
            done.emails.get(&id).cloned().map(IdRef::Id)
        };
        let update: Vec<_> = asked
            .update_email
            .into_iter()
            .filter_map(|(reference, patch)| Some((email(&reference)?, patch)))
            .collect();
        let mut destroy: Vec<IdRef> = asked.destroy_email.iter().filter_map(email).collect();
        let mut seen = HashSet::new();
        destroy.retain(|id| seen.insert(id.clone()));
        if update.is_empty() && destroy.is_empty() {
            return;
        }
        let result = self.implicit_email_set(update, destroy, None, call).await;
        call.also = Some(("Email/set", result));
    }
}

fn submission_filter(
    filter: Option<Value>,
) -> Result<Option<Filter<SubmissionCondition>>, MethodError> {
    filter
        .map(|filter| {
            Filter::parse(filter, |members| {
                SubmissionCondition::read(Fields::new(members))
            })
        })
        .transpose()
}

/// Critères d'un envoi.
struct Entry {
    id: Id,
    keys: JmapSubmissionKeys,
    send_at: UtcDate,
}

fn passes(entry: &Entry, condition: &SubmissionCondition) -> bool {
    let among = |ids: &Option<Vec<Id>>, value: &str| {
        ids.as_ref()
            .is_none_or(|ids| ids.iter().any(|id| id.as_str() == value))
    };
    among(&condition.identity_ids, &entry.keys.sender_identity)
        && among(&condition.email_ids, &entry.keys.email_id)
        && among(&condition.thread_ids, &entry.keys.thread)
        && condition
            .undo_status
            .is_none_or(|status| status == undo_status(entry.keys.undo))
        && condition
            .before
            .is_none_or(|before| entry.send_at.get() < before.get())
        && condition
            .after
            .is_none_or(|after| entry.send_at.get() >= after.get())
}

/// Envois qui passent le filtre, dans l'ordre demandé ; à égalité, du plus récent au plus ancien.
fn select_submissions(
    rows: Vec<JmapSubmissionKeys>,
    filter: Option<&Filter<SubmissionCondition>>,
    sort: &[Sort<SubmissionSort>],
) -> Result<Vec<Id>, MethodError> {
    let mut entries = rows
        .into_iter()
        .map(|keys| {
            Ok(Entry {
                id: id(keys.id.clone())?,
                send_at: utc(&keys.send_at)?,
                keys,
            })
        })
        .collect::<Result<Vec<_>, MethodError>>()?;
    entries.retain(|entry| {
        filter.is_none_or(|filter| filter.matches(|condition| passes(entry, condition)))
    });
    entries.sort_by(|one, other| {
        sort.iter()
            .map(|sort| {
                let order = match sort.key {
                    SubmissionSort::EmailId => one.keys.email_id.cmp(&other.keys.email_id),
                    SubmissionSort::ThreadId => one.keys.thread.cmp(&other.keys.thread),
                    SubmissionSort::SendAt => one.send_at.get().cmp(&other.send_at.get()),
                };
                if sort.is_ascending {
                    order
                } else {
                    order.reverse()
                }
            })
            .find(|order| order.is_ne())
            .unwrap_or_else(|| {
                other
                    .send_at
                    .get()
                    .cmp(&one.send_at.get())
                    .then_with(|| other.id.cmp(&one.id))
            })
    });
    Ok(entries.into_iter().map(|entry| entry.id).collect())
}
