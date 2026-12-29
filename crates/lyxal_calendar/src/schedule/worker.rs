// SPDX-License-Identifier: AGPL-3.0-only

//! Worker `lyxal_calendar:calendar.scheduling` : applique les messages à l'agenda de leur
//! destinataire. Un par nœud ; le bail d'un message laissé par un nœud arrêté expire, un autre le
//! reprend. L'objet et la remise sont écrits ensemble : un message rejoué ne change rien.

use super::{addresses, parsed, ScheduleSignal};
use crate::{models::*, object::CalendarText, CalendarError, CalendarStore, MODULE_ID};
use async_trait::async_trait;
use jiff::Timestamp;
use lyxal_dav::{
    ical::{Calendar, ComponentKind, Property},
    itip::{Applied, ItipError, Scheduling},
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

/// Remise des invitations entre collègues.
pub struct CalendarScheduleWorker {
    descriptor: WorkerDescriptor,
    store: CalendarStore,
    texts: SealedTexts,
    signal: ScheduleSignal,
}

/// Pourquoi un message n'est pas appliqué.
enum Failure {
    /// Il ne le sera jamais.
    Refused(&'static str),
    Failed(CalendarError),
}

impl<E: Into<CalendarError>> From<E> for Failure {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

/// Ce qu'un message change à l'objet rangé ; `None` : rien.
/// Texte à ranger, et s'il n'apporte que des réponses d'invités.
type Outcome = Result<Option<(String, bool)>, ItipError>;

impl CalendarScheduleWorker {
    /// `store` : session système ; `signal` : celui des magasins DAV du nœud.
    pub fn new(
        store: CalendarStore,
        texts: SealedTexts,
        signal: ScheduleSignal,
    ) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "calendar.scheduling";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Remise des invitations entre collègues")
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
        })
    }

    /// Applique un lot de messages dus ; rend le nombre réservé.
    pub async fn deliver_pending(&self) -> Result<usize, CalendarError> {
        let params = MessageClaimParams {
            limit: BATCH,
            lease_seconds: LEASE_SECONDS,
        };
        let claimed = self.store.message_claim(params).await?;
        for message in &claimed {
            let (reason, retry) = match self.deliver(message).await {
                Ok(()) => continue,
                Err(Failure::Refused(reason)) => (reason.to_string(), false),
                // Bail perdu ou destinataire supprimé : ce message n'est plus à nous
                Err(Failure::Failed(error))
                    if error.refusal() == Some("CALENDAR_MESSAGE_NOT_FOUND") =>
                {
                    continue
                }
                Err(Failure::Failed(error)) => (error.code(), true),
            };
            tracing::warn!(message = %message.message.to_sql(), %reason, retry, "invitation non remise");
            let params = MessageFailParams {
                message: message.message.to_sql(),
                lease: message.lease.clone(),
                reason,
                retry,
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

    async fn deliver(&self, message: &ClaimedMessage) -> Result<(), Failure> {
        let (id, key) = (&message.message, &message.sealed_key);
        let text = self.texts.open(&message.tenant, id, &message.content, key);
        let text = text.await?;
        let Some((uid, component)) = parsed(&text).as_ref().and_then(described) else {
            return Err(Failure::Refused("unreadable"));
        };
        let Some(sender) = Address::new(&message.sender) else {
            return Err(Failure::Refused("sender_invalid"));
        };
        let mut rounds = 0;
        loop {
            let params = ScheduleOpenParams {
                message: id.to_sql(),
                uid: uid.clone(),
                component: component.to_string(),
            };
            let target = self.store.schedule_open(params).await?;
            let write = self.applied(message, &text, &sender, target).await?;
            let params = ScheduleApplyParams {
                message: id.to_sql(),
                lease: message.lease.clone(),
                write,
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

    /// Objet que le message fait écrire, chiffré ; `None` s'il ne change rien.
    async fn applied(
        &self,
        message: &ClaimedMessage,
        text: &[u8],
        sender: &Address,
        target: ScheduleTarget,
    ) -> Result<Option<ScheduleWrite>, Failure> {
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
        let work = move || {
            let zone = zone.unwrap_or(Zone::Utc);
            receive(&owner, &zone, stored.as_deref(), &text, &sender)
        };
        let done = tokio::task::spawn_blocking(work).await;
        let done = done.map_err(|_| CalendarError::Interrupted)?;
        let Some((text, answers)) = done.map_err(|error| Failure::Refused(reason(error)))? else {
            return Ok(None);
        };
        let Some(collection) = target.collection else {
            return Err(Failure::Refused("unknown"));
        };
        let read = CalendarText::read(text.into_bytes()).await;
        let read = read.ok_or(CalendarError::Interrupted)?;
        let read = read.map_err(|_| Failure::Refused("unreadable"))?;
        let object = match &target.found {
            Some(found) => found.object.clone(),
            None => new_object(),
        };
        let sealed = self
            .texts
            .seal(&message.tenant, &object, &read.text)
            .await?;
        Ok(Some(ScheduleWrite {
            collection: collection.to_sql(),
            seq: target.found.map(|found| found.seq),
            answers,
            object: object.to_sql(),
            uid: read.uid,
            component: read.component.to_string(),
            size: i64::try_from(read.text.len()).unwrap_or(i64::MAX),
            starts_at: read.starts_at,
            ends_at: read.ends_at,
            recurring: read.recurring,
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
fn described(message: &Calendar) -> Option<(String, &'static str)> {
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
        Applied::Store { change, text } => Some((text, change.keeps_schedule_tag())),
        Applied::Unchanged | Applied::Outdated => None,
    })
}

fn reason(error: ItipError) -> &'static str {
    match error {
        ItipError::OrganizerMismatch => "organizer_mismatch",
        ItipError::NotInvited => "not_invited",
        ItipError::Unknown => "unknown",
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
                delivered = self.deliver_pending() => delivered,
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
