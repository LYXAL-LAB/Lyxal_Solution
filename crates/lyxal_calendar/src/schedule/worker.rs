// SPDX-License-Identifier: AGPL-3.0-only

//! Worker `lyxal_calendar:calendar.scheduling` : applique les messages à l'agenda de chaque
//! personne, venus d'un collègue ou du courrier, confie les autres au courrier, et note dans la réunion ceux qui ont échoué. Un par
//! nœud ; le bail d'un message laissé par un nœud arrêté expire, un autre le reprend. L'objet
//! et la remise sont écrits ensemble : un message rejoué ne change rien ; un courrier rejoué
//! retrouve l'envoi déjà en file.

use super::{
    addresses, guest_mark,
    mail::{InvitationMail, MailFailure},
    parsed, ScheduleSignal,
};
use crate::{
    models::*,
    object::{datetime, CalendarText},
    CalendarError, CalendarStore, MODULE_ID,
};
use async_trait::async_trait;
use jiff::Timestamp;
use lyxal_dav::{
    ical::{Calendar, ComponentKind, Property},
    itip::{with_statuses, Applied, ItipError, Method, Scheduling},
    text::{Edit, Param},
    tz::Zone,
    Address, Limits,
};
use lyxal_runtime::{
    worker::{
        LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
        WorkerRestartBackoff,
    },
    ModuleId, RuntimeError,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use std::time::Duration;
use uuid::Uuid;

/// Relecture sans réveil : messages d'un autre nœud, reprises.
const IDLE: Duration = Duration::from_secs(15);
/// Messages réservés ensemble.
const BATCH: i64 = 20;
/// Bail : bien plus que la remise de tout un lot.
const LEASE_SECONDS: i64 = 300;
/// Relectures d'un objet qu'une autre écriture change pendant ce temps.
const ROUNDS: usize = 5;
/// `SCHEDULE-STATUS` d'un courrier non parvenu.
const FAILED: [&str; 4] = ["3.7", "3.8", "5.1", "5.2"];
/// Échecs notés ensemble.
const FAILURES: i64 = 50;

/// Remise des invitations.
pub struct CalendarScheduleWorker {
    descriptor: WorkerDescriptor,
    store: CalendarStore,
    texts: SealedTexts,
    signal: ScheduleSignal,
    mail: InvitationMail,
}

/// Organisation, agenda, objet et numéro lu.
type Place<'a> = (
    &'a CalendarRecordId,
    &'a CalendarRecordId,
    &'a CalendarRecordId,
    Option<i64>,
);

/// Ce que donne un message chez son destinataire.
enum Received {
    /// Texte à ranger ; vrai si ce ne sont que des réponses.
    Store(String, bool),
    /// Contre-proposition, pour cette occurrence.
    Proposed(Option<i64>),
    Nothing,
}

/// Pourquoi un message n'est pas remis.
enum Failure {
    /// Il ne le sera jamais ; `SCHEDULE-STATUS` d'un courrier.
    Refused(String, Option<&'static str>),
    /// Courrier à reprendre, code de `lyxal_mail`.
    Retried(String),
    Failed(CalendarError),
}

impl<E: Into<CalendarError>> From<E> for Failure {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

impl From<MailFailure> for Failure {
    fn from(failure: MailFailure) -> Self {
        match failure {
            MailFailure::Refused(status, reason) => Self::Refused(reason, Some(status)),
            MailFailure::Failed(code) => Self::Retried(code),
        }
    }
}

/// Ce qu'un message change à l'objet rangé ; `None` : rien. Texte à ranger, et s'il
/// n'apporte que des réponses d'invités.
type Outcome = Result<Received, ItipError>;

impl CalendarScheduleWorker {
    /// `store` : session système ; `signal` : celui des magasins DAV du nœud.
    pub fn new(
        store: CalendarStore,
        texts: SealedTexts,
        signal: ScheduleSignal,
        mail: InvitationMail,
    ) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "calendar.scheduling";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Remise des invitations")
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            });
        Ok(Self {
            descriptor,
            store,
            texts,
            signal,
            mail,
        })
    }

    /// Remet un lot de messages dus ; rend le nombre réservé.
    pub async fn deliver_pending(&self) -> Result<usize, CalendarError> {
        let params = MessageClaimParams {
            limit: BATCH,
            lease_seconds: LEASE_SECONDS,
        };
        let claimed = self.store.message_claim(params).await?;
        for message in &claimed {
            let (reason, retry, status) = match self.deliver(message).await {
                Ok(()) => continue,
                Err(Failure::Refused(reason, status)) => (reason, false, status),
                Err(Failure::Retried(code)) => (code, true, None),
                // Bail perdu ou destinataire supprimé : ce message n'est plus à nous
                Err(Failure::Failed(error))
                    if error.refusal() == Some("CALENDAR_MESSAGE_NOT_FOUND") =>
                {
                    continue
                }
                Err(Failure::Failed(error)) => (error.code(), true, None),
            };
            tracing::warn!(message = %message.message.to_sql(), %reason, retry, "invitation non remise");
            let params = MessageFailParams {
                message: message.message.to_sql(),
                lease: message.lease.clone(),
                reason,
                retry,
                status: status.map(str::to_string),
            };
            match self.store.message_fail(params).await {
                Ok(noted) if retry && !noted.retry => {
                    tracing::error!(message = %message.message.to_sql(), "invitation abandonnée");
                }
                Ok(_) => {}
                // Le bail expirera : le message sera repris
                Err(error) => {
                    let error = CalendarError::from(error);
                    tracing::warn!(code = %error.code(), "échec d'une invitation non noté");
                }
            }
        }
        Ok(claimed.len())
    }

    /// Remet, puis note les échecs ; rend ce qui a été fait.
    async fn pass(&self) -> Result<usize, CalendarError> {
        let delivered = self.deliver_pending().await?;
        Ok(delivered + self.note_failures().await?)
    }

    async fn deliver(&self, message: &ClaimedMessage) -> Result<(), Failure> {
        let (id, key) = (&message.message, &message.sealed_key);
        let text = self.texts.open(&message.tenant, id, &message.content, key);
        let text = text.await?;
        if message.author.is_some() {
            self.mail.send(message, text).await?;
            let params = MessageSentParams {
                message: id.to_sql(),
                lease: message.lease.clone(),
            };
            self.store.message_sent(params).await?;
            return Ok(());
        }
        let refused = |reason: &str| Failure::Refused(reason.to_string(), None);
        let Some((uid, component)) = parsed(&text).as_ref().and_then(described) else {
            return Err(refused("unreadable"));
        };
        let Some(sender) = Address::new(&message.sender) else {
            return Err(refused("sender_invalid"));
        };
        let mut rounds = 0;
        loop {
            let params = ScheduleOpenParams {
                message: id.to_sql(),
                uid: uid.clone(),
                component: component.to_string(),
            };
            let target = self.store.schedule_open(params).await?;
            let (write, proposal) = self.applied(message, &text, &sender, target).await?;
            let params = ScheduleApplyParams {
                message: id.to_sql(),
                lease: message.lease.clone(),
                write,
                proposal,
            };
            let Err(error) = self.store.schedule_apply(params).await else {
                return Ok(());
            };
            let error = CalendarError::from(error);
            rounds += 1;
            if error.refusal() != Some("CALENDAR_CHANGED") || rounds == ROUNDS {
                return Err(error.into());
            }
        }
    }

    /// Objet que le message fait écrire, chiffré, ou réunion que vise une contre-proposition ; ni
    /// l'un ni l'autre s'il ne change rien.
    async fn applied(
        &self,
        message: &ClaimedMessage,
        text: &[u8],
        sender: &Address,
        target: ScheduleTarget,
    ) -> Result<(Option<ScheduleWrite>, Option<ProposalTarget>), Failure> {
        let stored = match &target.found {
            None => None,
            Some(found) => {
                let (object, key) = (&found.object, &found.sealed_key);
                let open = self
                    .texts
                    .open(&message.tenant, object, &found.content, key);
                Some(open.await?)
            }
        };
        let owner = addresses(&target.addresses);
        let zone = target.timezone.as_deref().and_then(Zone::iana);
        let (text, sender) = (text.to_vec(), sender.clone());
        // Un organisateur d'ailleurs ne répond pas à la place de la personne : sans sa réponse
        // dans le message, `receive` garde celle qu'elle a donnée
        let asked = message.by_mail && message.method == Method::Request.as_str();
        let work = move || {
            let zone = zone.unwrap_or(Zone::Utc);
            let text = match asked {
                true => unanswered(&text, &owner)?.into_bytes(),
                false => text,
            };
            receive(&owner, &zone, stored.as_deref(), &text, &sender)
        };
        let done = tokio::task::spawn_blocking(work).await;
        let done = done.map_err(|_| CalendarError::Interrupted)?;
        let refused = |reason: &str| Failure::Refused(reason.to_string(), None);
        let (text, answers) = match done.map_err(|error| refused(reason(error)))? {
            Received::Store(text, answers) => (text, answers),
            // Les dates ont changé depuis : il n'y a plus rien à décider
            Received::Nothing if message.method == Method::Counter.as_str() => {
                return Err(refused("outdated"));
            }
            Received::Nothing => return Ok((None, None)),
            Received::Proposed(instance) => {
                let found = target.found.ok_or_else(|| refused("unknown"))?;
                let at = instance.and_then(|at| Timestamp::from_second(at).ok());
                let proposal = ProposalTarget {
                    object: found.object.to_sql(),
                    seq: found.seq,
                    instance: at.and_then(datetime),
                };
                return Ok((None, Some(proposal)));
            }
        };
        let Some(collection) = target.collection else {
            return Err(refused("unknown"));
        };
        let object = match &target.found {
            Some(found) => found.object.clone(),
            None => new_object(),
        };
        let seq = target.found.map(|found| found.seq);
        let place = (&message.tenant, &collection, &object, seq);
        let write = self.written(place, text, answers).await?;
        Ok((Some(write.ok_or_else(|| refused("unreadable"))?), None))
    }

    /// Note dans les réunions les courriers non parvenus ; rend le nombre de réunions traitées.
    /// Une réunion changée pendant ce temps est relue au prochain passage.
    pub async fn note_failures(&self) -> Result<usize, CalendarError> {
        let params = StatusOpenParams { limit: FAILURES };
        let mut noted = 0;
        for meeting in self.store.status_open(params).await? {
            match self.note(&meeting).await {
                Ok(()) => noted += 1,
                Err(error) => {
                    let object = meeting.object.to_sql();
                    tracing::warn!(%object, code = %error.code(), "échec d'un courrier non noté");
                }
            }
        }
        Ok(noted)
    }

    async fn note(&self, meeting: &FailedMeeting) -> Result<(), CalendarError> {
        let write = match self.marked(meeting).await {
            // Texte illisible pour toujours : l'événement `calendar.schedule.failed` reste
            Err(CalendarError::Secrets(error)) if !error.is_retryable() => {
                let object = meeting.object.to_sql();
                tracing::error!(%object, code = %error.code(), "réunion illisible");
                None
            }
            other => other?,
        };
        let messages = meeting.messages.iter();
        let params = StatusApplyParams {
            messages: messages.map(|one| one.message.to_sql()).collect(),
            write,
        };
        self.store.status_apply(params).await?;
        Ok(())
    }

    /// Réunion où `SCHEDULE-STATUS` dit les échecs ; `None` si aucun de ces invités n'y est plus.
    async fn marked(
        &self,
        meeting: &FailedMeeting,
    ) -> Result<Option<ScheduleWrite>, CalendarError> {
        let (tenant, object) = (&meeting.tenant, &meeting.object);
        let (content, key) = (&meeting.content, &meeting.sealed_key);
        let text = self.texts.open(tenant, object, content, key).await?;
        let (messages, id) = (meeting.messages.clone(), object.clone());
        let work = move || with_failures(&text, &id, &messages);
        let marked = tokio::task::spawn_blocking(work).await;
        let Some(text) = marked.map_err(|_| CalendarError::Interrupted)? else {
            return Ok(None);
        };
        let place = (tenant, &meeting.collection, object, Some(meeting.seq));
        // Rien que l'état d'envoi : le `Schedule-Tag` reste
        self.written(place, text, true).await
    }

    /// Objet chiffré, prêt à écrire ; `None` si le texte n'est pas celui d'un objet.
    async fn written(
        &self,
        (tenant, collection, object, seq): Place<'_>,
        text: String,
        answers: bool,
    ) -> Result<Option<ScheduleWrite>, CalendarError> {
        let read = CalendarText::read(text.into_bytes()).await;
        let Ok(read) = read.ok_or(CalendarError::Interrupted)? else {
            return Ok(None);
        };
        let sealed = self.texts.seal(tenant, object, &read.text).await?;
        Ok(Some(ScheduleWrite {
            collection: collection.to_sql(),
            seq,
            answers,
            object: object.to_sql(),
            uid: read.uid,
            component: read.component.to_string(),
            size: i64::try_from(read.text.len()).unwrap_or(i64::MAX),
            starts_at: read.starts_at,
            ends_at: read.ends_at,
            recurring: read.recurring,
            alarm: read.alarm,
            facts: read.facts,
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
        }))
    }
}

/// Identifiant d'un objet nouveau. Une lettre d'abord : il s'écrit sans guillemets.
pub(crate) fn new_object() -> CalendarRecordId {
    CalendarRecordId::new("calendar_object", format!("o{}", Uuid::now_v7().simple()))
}

/// `UID` et composant dont parle un message.
pub(super) fn described(message: &Calendar) -> Option<(String, &'static str)> {
    message.top_level().find_map(|(_, component)| {
        let kind = match component.kind() {
            ComponentKind::VEvent => "VEVENT",
            ComponentKind::VTodo => "VTODO",
            _ => return None,
        };
        Some((component.text(&Property::Uid)?.to_string(), kind))
    })
}

fn receive(
    owner: &[Address],
    zone: &Zone,
    stored: Option<&[u8]>,
    message: &[u8],
    sender: &Address,
) -> Outcome {
    let scheduling = Scheduling {
        owner,
        zone,
        now: Timestamp::now(),
        limits: &Limits::default(),
    };
    let read = |text| parsed(text).ok_or(ItipError::Unsupported);
    let stored = stored.map(read).transpose()?;
    let applied = scheduling.receive(stored.as_ref(), &read(message)?, sender)?;
    Ok(match applied {
        Applied::Store { change, text } => Received::Store(text, change.keeps_schedule_tag()),
        Applied::Proposed { instance } => Received::Proposed(instance),
        Applied::Unchanged | Applied::Outdated => Received::Nothing,
    })
}

/// `text` où `owner` n'a pas répondu, quoi que dise l'organisateur.
fn unanswered(text: &[u8], owner: &[Address]) -> Result<String, ItipError> {
    let calendar = parsed(text).ok_or(ItipError::Unsupported)?;
    let entries = calendar
        .top_level()
        .flat_map(|(_, component)| component.entries_named(&Property::Attendee));
    let mine = entries.filter(|entry| entry.address().is_some_and(|one| owner.contains(&one)));
    let edits = mine
        .filter_map(|entry| entry.line())
        .map(|line| Edit::set_param(line, Param::new("PARTSTAT", "NEEDS-ACTION")))
        .collect();
    let calendar = calendar.apply(edits, &Limits::default())?.value;
    Ok(calendar.source().as_str().to_string())
}

/// Texte de la réunion `object` avec l'état des `messages` échoués, s'il change.
fn with_failures(
    text: &[u8],
    object: &CalendarRecordId,
    messages: &[FailedMessage],
) -> Option<String> {
    let mut calendar = parsed(text)?;
    let before = calendar.source().as_str().to_string();
    for method in [Method::Request, Method::Reply] {
        // Ce qu'a écrit un invité se note sur l'organisateur
        let own = |name: &str| matches!(Method::parse(name), Some(Method::Reply | Method::Counter));
        let reply = method == Method::Reply;
        let status = |address: &Address| {
            let mark = guest_mark(object, address);
            let found = messages
                .iter()
                .find(|one| one.guest == mark && own(&one.method) == reply)?;
            FAILED.into_iter().find(|code| *code == found.status)
        };
        let text = with_statuses(&calendar, method, status, &Limits::default()).ok()?;
        calendar = parsed(text.as_bytes())?;
    }
    let after = calendar.source().as_str();
    (after != before).then(|| after.to_string())
}

fn reason(error: ItipError) -> &'static str {
    match error {
        ItipError::OrganizerMismatch => "organizer_mismatch",
        ItipError::NotInvited => "not_invited",
        ItipError::Unknown => "unknown",
        ItipError::Forbidden => "counter_disallowed",
        ItipError::TooManyAttendees | ItipError::MessagesTooLarge => "too_large",
        _ => "unreadable",
    }
}

#[async_trait]
impl LyxalWorker for CalendarScheduleWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        while !ctx.is_cancelled() {
            let delivered = tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                delivered = self.pass() => delivered,
            };
            match delivered {
                Ok(count) if count > 0 => continue,
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(code = %error.code(), "invitations non relues");
                }
            }
            tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                () = self.signal.heard() => {}
                () = tokio::time::sleep(IDLE) => {}
            }
        }
        Ok(())
    }
}
