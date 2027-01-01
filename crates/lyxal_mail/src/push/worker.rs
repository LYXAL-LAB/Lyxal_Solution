// SPDX-License-Identifier: AGPL-3.0-only

//! Worker `lyxal_mail:mail.jmap_push` : réserve les envois des comptes qui ont changé, les fait,
//! puis en note l'issue. Aucune requête ne part pendant une transaction.
//!
//! Trois sources de travail : le hub des changements, des reprises gardées en mémoire (10 s entre
//! deux envois au même appareil), et un balayage par minute qui compare tous les abonnements à leur
//! compte. Le balayage suffit seul : les deux autres ne font que gagner du temps.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use lyxal_jmap::push::StateChange;
use lyxal_runtime::worker::{
    CancellationToken, LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality,
    WorkerDescriptor, WorkerId, WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use lyxal_surreal::ToSql;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::{sleep_until, timeout, Instant};

use super::sender::{Answer, Letter};
use super::vapid::VapidKey;
use super::{count, PushService};
use crate::error::{MailError, MailResult};
use crate::ingest::CONFLICT_REPLAY;
use crate::jmap::{key as account_id, push::served, push::since};
use crate::models::{
    ClaimedPush, MailRecordId, PushClaimParams, PushRecordParams, PushSweepParams,
};
use crate::MODULE_ID;

/// Envois à la fois sur le nœud.
const PER_NODE: usize = 16;
/// Envois réservés au plus : le bail de deux minutes couvre leur attente, même au rythme d'un seul
/// service qui ne répond pas.
const IN_FLIGHT: usize = 32;
/// Places libres qui valent une réservation : elle coûte presque autant pour un envoi que pour
/// seize.
const WORTH_CLAIMING: usize = 16;
/// Abonnements d'une page de balayage, borne de `fn::mail_push_sweep`.
const PAGE: i64 = 1_000;
/// Au-delà, une réservation est trop vieille pour commencer l'envoi.
const LEASE_MARGIN: Duration = Duration::from_secs(100);
/// Reprise d'un compte qui a changé pendant un envoi : le suivant est permis 10 s après.
const AFTER_SEND: Duration = Duration::from_millis(10_100);
/// Reprises plus lointaines : laissées au balayage.
const LONGEST_TIMER: Duration = Duration::from_secs(60);
/// Reprise après une panne de la base, ou tant que la clé VAPID n'est pas lue.
const RETRY: Duration = Duration::from_secs(5);
/// Réponse de la base ; au-delà, elle est injoignable.
const DATABASE_TIMEOUT: Duration = Duration::from_secs(30);
/// Fin des envois en cours à l'arrêt.
const DRAIN: Duration = Duration::from_secs(12);

/// Envoie les notifications application fermée du nœud.
pub struct PushWorker {
    descriptor: WorkerDescriptor,
    push: PushService,
    places: Arc<Semaphore>,
}

/// Comptes à reprendre plus tard, une fois chacun, au plus tôt.
#[derive(Default)]
struct Timers {
    due: HashMap<String, (Instant, MailRecordId)>,
    order: BTreeSet<(Instant, String)>,
}

impl Timers {
    fn add(&mut self, account: MailRecordId, wait: Duration) {
        if wait > LONGEST_TIMER {
            return;
        }
        let (name, at) = (account.to_sql(), Instant::now() + wait);
        if let Some((known, _)) = self.due.get(&name) {
            if *known <= at {
                return;
            }
            self.order.remove(&(*known, name.clone()));
        }
        self.order.insert((at, name.clone()));
        self.due.insert(name, (at, account));
    }

    fn next(&self) -> Option<Instant> {
        self.order.first().map(|(at, _)| *at)
    }

    fn take_due(&mut self) -> Vec<MailRecordId> {
        let now = Instant::now();
        let mut taken = Vec::new();
        while self.next().is_some_and(|at| at <= now) {
            if let Some((_, name)) = self.order.pop_first() {
                taken.extend(self.due.remove(&name).map(|(_, account)| account));
            }
        }
        taken
    }
}

/// Travail en attente d'un passage du worker.
#[derive(Default)]
struct Pending {
    /// Comptes à réserver maintenant, dans l'ordre d'arrivée, une fois chacun.
    queue: VecDeque<MailRecordId>,
    queued: HashSet<String>,
    timers: Timers,
    /// Envois réservés ; chacun rend son compte.
    sends: JoinSet<MailRecordId>,
    /// Comptes de ces envois : leur nombre, et s'ils ont changé depuis.
    sending: HashMap<String, (usize, bool)>,
    /// Codes en cours d'envoi.
    codes: JoinSet<()>,
    /// Dernier abonnement lu par le balayage en cours ; `None` : balayage à commencer.
    sweep_after: Option<String>,
}

impl Pending {
    fn queue(&mut self, accounts: impl IntoIterator<Item = MailRecordId>) {
        for account in accounts {
            let name = account.to_sql();
            // Rien à réserver pendant l'envoi : repris quand le suivant sera permis
            if let Some((_, changed)) = self.sending.get_mut(&name) {
                *changed = true;
            } else if self.queued.insert(name) {
                self.queue.push_back(account);
            }
        }
    }

    fn take(&mut self, count: usize) -> Vec<MailRecordId> {
        let count = count.min(self.queue.len());
        let taken: Vec<MailRecordId> = self.queue.drain(..count).collect();
        for account in &taken {
            self.queued.remove(&account.to_sql());
        }
        taken
    }

    fn started(&mut self, account: &MailRecordId) {
        self.sending.entry(account.to_sql()).or_default().0 += 1;
    }

    fn ended(&mut self, account: MailRecordId) {
        let name = account.to_sql();
        let Some((count, changed)) = self.sending.get_mut(&name) else {
            return;
        };
        *count -= 1;
        if *count == 0 {
            let changed = *changed;
            self.sending.remove(&name);
            if changed {
                self.timers.add(account, AFTER_SEND);
            }
        }
    }
}

/// Appel à la base, borné.
async fn bounded<T>(call: impl std::future::Future<Output = MailResult<T>>) -> MailResult<T> {
    bounded_by(DATABASE_TIMEOUT, call).await
}

async fn bounded_by<T>(
    limit: Duration,
    call: impl std::future::Future<Output = MailResult<T>>,
) -> MailResult<T> {
    match timeout(limit, call).await {
        Ok(done) => done,
        Err(_) => Err(MailError::Unavailable("base trop lente".into())),
    }
}

impl PushWorker {
    /// Worker d'un service.
    pub fn new(push: PushService) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.jmap_push";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description(
                "Notifications JMAP, application fermée (services push des appareils)",
            )
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(DRAIN + Duration::from_secs(3));
        Ok(Self {
            descriptor,
            push,
            places: Arc::new(Semaphore::new(PER_NODE)),
        })
    }

    /// Lit une page du balayage ; avant la première, relit la clé VAPID si elle a changé. Rend
    /// l'attente jusqu'au passage suivant : aucune tant qu'il reste des pages. Une page en échec est
    /// relue plus tard, sans reprendre les précédentes.
    async fn sweep(&self, pending: &mut Pending) -> Duration {
        let push = &self.push.0;
        if pending.sweep_after.is_none() {
            if let Err(error) = bounded(push.vapid.refresh()).await {
                tracing::warn!(code = %error.code(), "clé VAPID des notifications JMAP illisible");
                if push.vapid.held().is_none() {
                    return RETRY;
                }
            }
            push.hub.push_sweep_begin();
        }
        let page = push.store.push_sweep(PushSweepParams {
            after: pending.sweep_after.clone(),
            served: served(push.filters),
            limit: PAGE,
        });
        let page = async { Ok(page.await?) };
        match bounded_by(push.settings.page_timeout, page).await {
            Ok(page) => {
                push.hub.push_seen(&page.accounts);
                pending.queue(page.ready);
                pending.sweep_after = page.next;
                if pending.sweep_after.is_some() {
                    return Duration::ZERO;
                }
                push.hub.push_sweep_end();
                push.settings.sweep_interval
            }
            Err(error) => {
                tracing::warn!(code = %error.code(), "balayage des abonnements aux notifications en échec");
                RETRY
            }
        }
    }

    /// Réserve des envois pour les comptes en attente, tant qu'il y a de la place, et les commence.
    /// Un compte par place libre : les autres restent en mémoire, sans rien demander à la base.
    async fn claim(&self, pending: &mut Pending) {
        let push = &self.push.0;
        while !pending.queue.is_empty() && IN_FLIGHT - pending.sends.len() >= WORTH_CLAIMING {
            let Some(key) = push.vapid.held() else {
                // Le balayage reprendra ces comptes
                pending.take(usize::MAX);
                return;
            };
            let free = IN_FLIGHT - pending.sends.len();
            let accounts = pending.take(free);
            let params = PushClaimParams {
                accounts: accounts.clone(),
                served: served(push.filters),
                vapid_key: key.public.clone(),
                vapid_version: key.version,
                limit: i64::try_from(free).unwrap_or(1),
            };
            let claimed_at = Instant::now();
            let claimed = CONFLICT_REPLAY.run(|| push.store.push_claim(params.clone()));
            let claimed = bounded(async { Ok(claimed.await?) }).await;
            let claimed = match claimed {
                Ok(claimed) => claimed,
                Err(error) => {
                    tracing::warn!(code = %error.code(), "envois de notifications non réservés");
                    count(&push.metrics.failures);
                    for account in accounts {
                        pending.timers.add(account, RETRY);
                    }
                    return;
                }
            };
            let removed = u64::try_from(claimed.removed).unwrap_or(0);
            let counted = &push.metrics.removed;
            counted.fetch_add(removed, std::sync::atomic::Ordering::Relaxed);
            for later in claimed.later {
                let wait = Duration::from_millis(u64::try_from(later.wait).unwrap_or(0));
                pending.timers.add(later.account, wait);
            }
            for one in claimed.claimed {
                let send = Send {
                    push: self.push.clone(),
                    key: key.clone(),
                    places: self.places.clone(),
                    claimed_at,
                };
                pending.started(&one.account);
                pending.sends.spawn(send.run(one));
            }
            if claimed.stale_key {
                // Clé remplacée : relue, puis tout est réservé de nouveau. Une version plus ancienne
                // remise en service ne change rien : ces abonnements expirent
                match bounded(push.vapid.refresh()).await {
                    Ok(now) if now.version != key.version => pending.queue(accounts),
                    Ok(_) => {}
                    Err(error) => {
                        tracing::warn!(code = %error.code(), "clé VAPID des notifications JMAP illisible");
                        return;
                    }
                }
            }
        }
    }

    /// Envoie un code, une seule fois.
    fn send_code(&self, letter: Letter, codes: &mut JoinSet<()>) {
        let (push, places) = (self.push.clone(), self.places.clone());
        codes.spawn(async move {
            let (Some(service), Some(key)) = (push.service_of(&letter), push.0.vapid.held()) else {
                return;
            };
            let places = (
                push.0.services.places(service).acquire().await,
                places.acquire().await,
            );
            if let (Ok(_service), Ok(_node)) = places {
                if push.post(letter, &key).await == Answer::Accepted {
                    push.0.services.accepted(service, key.version);
                }
                count(&push.0.metrics.codes);
            }
        });
    }

    async fn work(&self, cancelled: &CancellationToken, pending: &mut Pending) {
        let mut letters = self.push.0.waiting.lock().await;
        let mut sweep_at = Instant::now();
        // Changements groupés un instant, sans retenir le reste
        let mut group_at = None;
        loop {
            // Une base bloquée ne retarde jamais l'arrêt : les baux pris expirent
            tokio::select! {
                () = cancelled.cancelled() => return,
                () = self.claim(pending) => {}
            }
            let timer = pending.timers.next();
            tokio::select! {
                () = cancelled.cancelled() => return,
                Some(letter) = letters.recv(), if pending.codes.len() < IN_FLIGHT => {
                    self.send_code(letter, &mut pending.codes);
                }
                Some(_) = pending.codes.join_next() => {}
                Some(done) = pending.sends.join_next() => {
                    // Tous ceux qui sont finis : une réservation attend plusieurs places
                    let mut next = Some(done);
                    while let Some(done) = next {
                        if let Ok(account) = done {
                            pending.ended(account);
                        }
                        next = pending.sends.try_join_next();
                    }
                    // Une tâche perdue ne retient pas son compte
                    if pending.sends.is_empty() {
                        pending.sending.clear();
                    }
                }
                () = self.push.0.hub.push_due(), if group_at.is_none() => {
                    group_at = Some(Instant::now() + self.push.0.settings.grouping);
                }
                () = sleep_until(group_at.unwrap_or(sweep_at)), if group_at.is_some() => {
                    group_at = None;
                    pending.queue(self.push.0.hub.take_pushes());
                }
                () = sleep_until(timer.unwrap_or(sweep_at)), if timer.is_some() => {
                    let due = pending.timers.take_due();
                    pending.queue(due);
                }
                () = sleep_until(sweep_at) => {
                    let wait = tokio::select! {
                        () = cancelled.cancelled() => return,
                        wait = self.sweep(pending) => wait,
                    };
                    sweep_at = Instant::now() + wait;
                }
            }
        }
    }
}

/// Un envoi réservé.
struct Send {
    push: PushService,
    key: Arc<VapidKey>,
    places: Arc<Semaphore>,
    claimed_at: Instant,
}

/// Issue notée en base.
struct Outcome {
    name: &'static str,
    wait: Option<Duration>,
}

impl Send {
    /// Envoie, note l'issue, et rend le compte.
    async fn run(self, one: ClaimedPush) -> MailRecordId {
        let account = one.account.clone();
        let Some(outcome) = self.send(&one).await else {
            // Trop tard : le bail expire, un nœud reprendra
            return account;
        };
        let accepted = outcome.name == "sent";
        let params = PushRecordParams {
            id: one.id,
            generation: one.generation,
            outcome: outcome.name.to_owned(),
            sent: accepted.then_some(one.now),
            retry_after: outcome
                .wait
                .map(|wait| i64::try_from(wait.as_secs()).unwrap_or(i64::MAX)),
        };
        let store = &self.push.0.store;
        let written = CONFLICT_REPLAY.run(|| store.push_record(params.clone()));
        match bounded(async { Ok(written.await?) }).await {
            Ok(done) if done.removed => count(&self.push.0.metrics.removed),
            Ok(_) => {}
            // Détruit entre-temps, ou repris par un autre nœud
            Err(error)
                if matches!(
                    error.code().as_str(),
                    "MAIL_PUSH_NOT_FOUND" | "MAIL_PUSH_STALE_CLAIM"
                ) => {}
            Err(error) => {
                count(&self.push.0.metrics.failures);
                tracing::warn!(code = %error.code(), "issue d'une notification non notée : envoi refait plus tard");
            }
        }
        account
    }

    async fn send(&self, one: &ClaimedPush) -> Option<Outcome> {
        let outcome = |name| Some(Outcome { name, wait: None });
        let (push, metrics) = (&self.push.0, &self.push.0.metrics);
        let changed = since(&one.sent, &one.now, one.types.as_deref(), push.filters);
        let Some(account) = account_id(&one.account).filter(|_| !changed.is_empty()) else {
            return outcome("sent");
        };
        let prompt = changed.contains_key("EmailDelivery");
        let change = StateChange {
            changed: BTreeMap::from([(account, changed)]),
            push_state: None,
        };
        let letter = match self.push.open(&one.tenant, &one.id, &one.target) {
            Ok(target) => serde_json::to_vec(&change)
                .ok()
                .and_then(|text| Letter::seal(&target, &text, prompt).ok()),
            Err(error) => {
                tracing::warn!(code = %error.code(), subscription = %one.id, "abonnement aux notifications illisible (clé applicative)");
                None
            }
        };
        let Some(letter) = letter else {
            count(&metrics.failures);
            return outcome("retry");
        };
        let Some(service) = self.push.service_of(&letter) else {
            // Hôte retiré de la configuration
            count(&metrics.held_back);
            return outcome("unknown");
        };
        let _service = push.services.places(service).acquire().await.ok()?;
        let _node = self.places.acquire().await.ok()?;
        if self.claimed_at.elapsed() > LEASE_MARGIN {
            return None;
        }
        if !push.services.may_send(service) {
            count(&metrics.held_back);
            return outcome("unknown");
        }
        let answer = self.push.post(letter, &self.key).await;
        let against =
            |push: &super::Inner| push.services.failed(service, self.key.version, &one.id);
        match answer {
            Answer::Accepted => {
                push.services.accepted(service, self.key.version);
                count(&metrics.accepted);
                outcome("sent")
            }
            Answer::Gone => outcome("gone"),
            Answer::Refused => {
                count(&metrics.refused);
                outcome(if against(push) { "refused" } else { "unknown" })
            }
            Answer::Slow(wait) => {
                count(&metrics.busy);
                Some(Outcome {
                    name: "retry",
                    wait,
                })
            }
            Answer::Down(wait) => {
                count(&metrics.busy);
                against(push);
                Some(Outcome {
                    name: "retry",
                    wait,
                })
            }
        }
    }
}

#[async_trait]
impl LyxalWorker for PushWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let mut pending = Pending::default();
        self.work(&ctx.cancellation, &mut pending).await;
        // Arrêt : les envois partis finissent et sont notés ; sinon, leur bail expire
        let drained = timeout(DRAIN, async {
            while pending.sends.join_next().await.is_some() {}
            while pending.codes.join_next().await.is_some() {}
        });
        if drained.await.is_err() {
            tracing::warn!(
                "notifications JMAP interrompues par l'arrêt : reprises après leur bail"
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_changed_during_its_send_is_taken_again_afterwards() {
        let id = |key: &str| MailRecordId::new("mail_account", key);
        let mut pending = Pending::default();
        pending.queue([id("b"), id("a"), id("b"), id("c")]);
        assert_eq!(pending.take(2), [id("b"), id("a")]);
        for account in ["a", "b", "b"] {
            pending.started(&id(account));
        }
        pending.queue([id("b"), id("d")]);
        assert_eq!(pending.take(9), [id("c"), id("d")]);
        // Deux appareils de `b` : repris quand les deux envois sont finis
        pending.ended(id("a"));
        pending.ended(id("b"));
        assert_eq!(pending.timers.next(), None);
        pending.ended(id("b"));
        assert!(pending.timers.next().is_some());
        pending.queue([id("b")]);
        assert_eq!(pending.take(9), [id("b")]);
    }

    #[tokio::test(start_paused = true)]
    async fn an_account_waits_once_until_its_earliest_time() {
        let id = |key: &str| MailRecordId::new("mail_account", key);
        let seconds = Duration::from_secs;
        let mut timers = Timers::default();
        assert_eq!(timers.next(), None);
        timers.add(id("a"), seconds(10));
        timers.add(id("a"), seconds(20));
        timers.add(id("b"), seconds(15));
        timers.add(id("b"), seconds(5));
        timers.add(id("c"), seconds(61));
        assert_eq!(timers.order.len(), 2);
        assert!(timers.take_due().is_empty());
        tokio::time::sleep(seconds(6)).await;
        assert_eq!(timers.take_due(), [id("b")]);
        tokio::time::sleep(seconds(5)).await;
        assert_eq!(timers.take_due(), [id("a")]);
        assert_eq!((timers.next(), timers.due.len()), (None, 0));
    }
}
