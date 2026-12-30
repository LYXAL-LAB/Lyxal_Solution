// SPDX-License-Identifier: AGPL-3.0-only

//! Worker `lyxal_calendar:calendar.reminders` : relit les objets dont une alarme sonne et publie
//! `calendar.alarm.due`. Un par nœud ; le bail d'un objet laissé par un nœud arrêté expire, un autre
//! le reprend à la première personne qui n'est pas servie. La publication et l'avance de la ligne
//! sont écrites ensemble : un rappel part une fois.

mod choice;

use crate::{models::*, object, schedule, CalendarError, CalendarStore, MODULE_ID};
use async_trait::async_trait;
use choice::{Examination, Examined, Reminder};
use jiff::Timestamp;
use lyxal_crypto::{CryptoEngine, KeyResolver, SecretBytes, SecretContext};
use lyxal_dav::{ical::parse_calendar, tz::Zone, Limits};
use lyxal_runtime::{
    worker::{
        LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
        WorkerRestartBackoff,
    },
    ModuleId, RuntimeError,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use std::{sync::Arc, time::Duration};
use surrealdb::types::RecordIdKey;
use tokio::task::JoinSet;
use uuid::Uuid;

/// Relecture sans échéance proche : alarmes écrites entre-temps.
const IDLE: Duration = Duration::from_secs(5);
/// Objets réservés ensemble.
const BATCH: i64 = 40;
/// Objets examinés à la fois.
const PARALLEL: usize = 4;
/// Bail, prolongé à chaque conclusion partielle.
const LEASE_SECONDS: i64 = 120;
/// Rappels d'une conclusion.
const FIRED: usize = 100;

/// Rappels des agendas. `R` : clés de l'application, communes à l'hôte qui envoie les
/// notifications ; il ouvre le titre et le lieu.
pub struct CalendarReminderWorker<R: KeyResolver> {
    descriptor: WorkerDescriptor,
    examiner: Examiner<R>,
}

struct Examiner<R: KeyResolver> {
    store: CalendarStore,
    texts: SealedTexts,
    crypto: Arc<CryptoEngine<R>>,
}

impl<R: KeyResolver> Clone for Examiner<R> {
    fn clone(&self) -> Self {
        Self {
            store: self.store.clone(),
            texts: self.texts.clone(),
            crypto: self.crypto.clone(),
        }
    }
}

impl<R: KeyResolver + 'static> CalendarReminderWorker<R> {
    /// `store` : session système ; `crypto` : clé applicative.
    pub fn new(
        store: CalendarStore,
        texts: SealedTexts,
        crypto: Arc<CryptoEngine<R>>,
    ) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "calendar.reminders";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Rappels des agendas")
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            });
        let examiner = Examiner {
            store,
            texts,
            crypto,
        };
        Ok(Self {
            descriptor,
            examiner,
        })
    }

    /// Examine un lot d'objets dus. Rend l'attente jusqu'au suivant : nulle s'il en reste.
    pub async fn pass(&self) -> Result<Duration, CalendarError> {
        let params = AlarmClaimParams {
            limit: BATCH,
            lease_seconds: LEASE_SECONDS,
        };
        let claimed = self.examiner.store.alarm_claim(params).await?;
        let mut running = JoinSet::new();
        for item in claimed.items {
            if running.len() == PARALLEL {
                running.join_next().await;
            }
            let examiner = self.examiner.clone();
            running.spawn(async move { examiner.settle(item).await });
        }
        while running.join_next().await.is_some() {}
        if claimed.waiting == BATCH {
            return Ok(Duration::ZERO);
        }
        let next = claimed.next_at.as_ref().and_then(object::timestamp);
        let wait = next.map(|at| at.duration_since(Timestamp::now()));
        // Une échéance déjà passée est relue après un court répit
        let wait = wait.map(|wait| Duration::try_from(wait).unwrap_or(Duration::from_millis(100)));
        Ok(wait.unwrap_or(IDLE).min(IDLE))
    }
}

impl<R: KeyResolver + 'static> Examiner<R> {
    /// Examine un objet ; un échec est noté, l'objet repris plus tard.
    async fn settle(self, item: ClaimedAlarm) {
        let (object, generation) = (item.object.to_sql(), item.generation);
        let error = match self.examine(item).await {
            Ok(done) => {
                if done.limited > 0 {
                    tracing::warn!(%object, limited = done.limited, "rappels au-delà des bornes d'une personne");
                }
                return;
            }
            Err(error) => error,
        };
        // Objet changé ou supprimé entre-temps, ou bail repris : ce n'est plus à nous
        if error.refusal() == Some("CALENDAR_ALARM_STALE") {
            return;
        }

        tracing::warn!(%object, code = %error.code(), "rappels d'un objet non examinés");
        let params = AlarmFailParams { object, generation };
        match self.store.alarm_fail(params).await {
            Ok(failed) => tracing::debug!(attempts = failed.attempts, "examen repris plus tard"),
            // Le bail expirera
            Err(error) => {
                let error = CalendarError::from(error);
                tracing::warn!(code = %error.code(), "échec d'un rappel non noté");
            }
        }
    }

    async fn examine(&self, item: ClaimedAlarm) -> Result<AlarmCommitted, CalendarError> {
        let (tenant, id, key) = (&item.tenant, &item.object, &item.sealed_key);
        let text = self.texts.open(tenant, id, &item.content, key).await?;
        let object = item.object.to_sql();
        let zone = item.timezone.as_deref().and_then(Zone::iana);
        let owner = schedule::addresses(&item.addresses);
        let since = object::timestamp(&item.since);
        // Un examen commencé par un nœud arrêté est refait au même instant : mêmes rappels, même suite
        let begun = item.pass_at.as_ref().and_then(object::timestamp);
        let now = begun.unwrap_or_else(Timestamp::now);
        let work = move || {
            let calendar = parse_calendar(&text, &Limits::default()).ok()?.value;
            let examination = Examination {
                object: &object,
                calendar: &calendar,
                zone: zone.unwrap_or(Zone::Utc),
                owner: &owner,
                since: since.unwrap_or(now),
                now,
            };
            Some(examination.run())
        };
        let examined = tokio::task::spawn_blocking(work).await;
        let examined = examined.map_err(|_| CalendarError::Interrupted)?;
        let examined = examined.ok_or(CalendarError::Unreadable)?;
        self.commit(item, examined, now).await
    }

    /// Publie les rappels, par personnes entières et dans leur ordre : après un arrêt, un autre nœud
    /// reprend à la suivante. La ligne n'avance qu'avec la dernière.
    async fn commit(
        &self,
        item: ClaimedAlarm,
        examined: Examined,
        now: Timestamp,
    ) -> Result<AlarmCommitted, CalendarError> {
        let told = |person: &RemindedPerson| !examined.private || person.level.writes();
        let conclude = |fired, served: Option<&CalendarRecordId>| {
            let ends = |at: Option<Timestamp>| match served {
                Some(_) => None,
                None => at.and_then(object::datetime),
            };
            self.store.alarm_commit(AlarmCommitParams {
                object: item.object.to_sql(),
                generation: item.generation,
                until: ends(Some(examined.until)),
                next_at: ends(examined.next),
                served: served.map(ToSql::to_sql),
                pass_at: served.and_then(|_| object::datetime(now)),
                fired,
            })
        };
        let mut total = AlarmCommitted::default();
        let mut add = |done: AlarmCommitted| {
            total.published += done.published;
            total.limited += done.limited;
            total.dropped += done.dropped;
        };
        if examined.reminders.is_empty() {
            return Ok(conclude(Vec::new(), None).await?);
        }
        let together = (FIRED / examined.reminders.len()).max(1);
        let mut page = AlarmPage {
            people: item.people.clone(),
            more: item.more.clone(),
        };
        loop {
            page.people.retain(told);
            let mut people = page.people.chunks(together).peekable();
            loop {
                let some = people.next().unwrap_or_default();
                let mut fired = Vec::new();
                for person in some {
                    for reminder in &examined.reminders {
                        fired.push(self.fired(&item, person, reminder, examined.private)?);
                    }
                }
                let last = people.peek().is_none();
                // Fin de page : les vues sans droit sont passées aussi
                let served = if last {
                    page.more.as_ref()
                } else {
                    some.last().map(|person| &person.identity)
                };
                add(conclude(fired, served).await?);
                if last {
                    break;
                }
            }
            let Some(served) = page.more else {
                return Ok(total);
            };
            let params = AlarmPageParams {
                object: item.object.to_sql(),
                generation: item.generation,
                served: served.to_sql(),
            };
            page = self.store.alarm_page(params).await?;
        }
    }

    fn fired(
        &self,
        item: &ClaimedAlarm,
        person: &RemindedPerson,
        reminder: &Reminder,
        private: bool,
    ) -> Result<FiredAlarm, CalendarError> {
        let event_id = Uuid::now_v7();
        let secret = self.sealed(&item.tenant, &event_id.to_string(), reminder)?;
        Ok(FiredAlarm {
            event_id: event_id.into(),
            identity: person.identity.to_sql(),
            private,
            alarm_id: reminder.alarm_id.clone(),
            occurrence: reminder.occurrence,
            trigger_at: reminder.trigger_at,
            starts_at: reminder.starts_at,
            all_day: reminder.all_day,
            timezone: reminder.timezone.clone(),
            expires_at: reminder.expires_at,
            secret,
        })
    }

    /// Titre et lieu, scellés pour cet événement seul.
    fn sealed(
        &self,
        tenant: &CalendarRecordId,
        event_id: &str,
        reminder: &Reminder,
    ) -> Result<String, CalendarError> {
        let RecordIdKey::String(tenant) = &tenant.key else {
            return Err(CalendarError::Interrupted);
        };
        let context = SecretContext::with_tenant(
            tenant,
            MODULE_ID,
            "calendar_alarm_due",
            event_id,
            "secret",
        )?;
        let text = serde_json::json!({ "title": reminder.title, "place": reminder.place });
        let secret = SecretBytes::new(text.to_string().into_bytes())?;
        Ok(self.crypto.seal(&secret, &context)?.encode())
    }
}

#[async_trait]
impl<R: KeyResolver + 'static> LyxalWorker for CalendarReminderWorker<R> {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        while !ctx.is_cancelled() {
            let done = tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                done = self.pass() => done,
            };
            let wait = done.unwrap_or_else(|error| {
                tracing::warn!(code = %error.code(), "rappels non relus");
                IDLE
            });
            tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                () = tokio::time::sleep(wait) => {}
            }
        }
        Ok(())
    }
}
