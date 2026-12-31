// SPDX-License-Identifier: AGPL-3.0-only

//! Worker supervisé qui tient les deux requêtes `LIVE` du nœud et relit les comptes suivis quand
//! une a manqué. Les requêtes sont des chaînes constantes, sans paramètre venu d'un client.

use async_trait::async_trait;
use futures::StreamExt;
use lyxal_runtime::worker::{
    CancellationToken, LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality,
    WorkerDescriptor, WorkerId, WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use lyxal_surreal::{SurrealValue, ToSql};
use std::time::{Duration, Instant};
use surrealdb::engine::any::Any;
use surrealdb::types::Action;
use surrealdb::Surreal;
use tokio::time::MissedTickBehavior;

use super::hub::{ChangeHub, Feed};
use crate::error::MailResult;
use crate::models::{AccountChangeRow, ChangeStatesParams, ObjectChangeRow};
use crate::store::MailStore;
use crate::MODULE_ID;

/// Comptes d'une relecture au plus, borne de `fn::mail_change_states`.
const REREAD_BATCH: usize = 500;

impl Feed {
    /// Requête tenue : l'identifiant, des numéros et des compteurs seulement.
    fn query(self) -> &'static str {
        match self {
            Self::Accounts => {
                "LIVE SELECT id, modseq, states, used_bytes, quota_bytes FROM mail_account"
            }
            Self::Objects => {
                "LIVE SELECT id, identity, submission, vacation, sieve FROM mail_object_state"
            }
        }
    }

    /// Contrôle de la requête par la base (`lives` de la table).
    fn info(self) -> &'static str {
        match self {
            Self::Accounts => "INFO FOR TABLE mail_account",
            Self::Objects => "INFO FOR TABLE mail_object_state",
        }
    }

    fn table(self) -> &'static str {
        match self {
            Self::Accounts => "mail_account",
            Self::Objects => "mail_object_state",
        }
    }
}

/// Tient les requêtes `LIVE` des changements (session système, connexion fixe), alimente le hub,
/// et les rouvre après une coupure.
pub struct ChangesWorker {
    descriptor: WorkerDescriptor,
    hub: ChangeHub,
    client: Surreal<Any>,
    store: MailStore,
}

impl ChangesWorker {
    /// Worker sur la connexion fixe de la session système de l'hôte (`client`).
    pub fn new(hub: ChangeHub, client: Surreal<Any>) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.changes";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description(
                "Changements des comptes pour IMAP et JMAP : deux requêtes LIVE SELECT réparties en mémoire",
            )
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(Duration::from_secs(10));
        Ok(Self {
            descriptor,
            hub,
            store: MailStore::new(client.clone()),
            client,
        })
    }

    /// Vrai si la base tient toujours la requête `id`.
    async fn alive(&self, feed: Feed, id: &str) -> Result<bool, surrealdb::Error> {
        let mut response = self.client.query(feed.info()).await?;
        let info: Option<surrealdb::types::Value> = response.take(0)?;
        let info = info.map(surrealdb::types::Value::into_json_value);
        Ok(info
            .as_ref()
            .and_then(|info| info.get("lives"))
            .and_then(serde_json::Value::as_object)
            .is_some_and(|lives| lives.contains_key(id)))
    }

    /// Contrôle de la requête en cours ; faux s'il faut la rouvrir.
    async fn keep(&self, feed: Feed, id: &str) -> bool {
        match self.alive(feed, id).await {
            Ok(true) => true,
            Ok(false) => {
                tracing::warn!(
                    table = feed.table(),
                    "requête LIVE des changements supprimée par la base : reprise"
                );
                false
            }
            Err(error) => {
                tracing::warn!(table = feed.table(), %error, "requête LIVE des changements invérifiable : reprise");
                false
            }
        }
    }

    /// Tient la requête `feed` et remet chaque changement à `take`, jusqu'à l'arrêt.
    async fn hold<R: SurrealValue + Unpin + Send + 'static>(
        &self,
        feed: Feed,
        cancelled: &CancellationToken,
        take: impl Fn(Action, R) + Send,
    ) {
        while !cancelled.is_cancelled() {
            match race(cancelled, self.listen(feed, cancelled, &take)).await {
                None | Some(Ok(())) => {}
                Some(Err(error)) => {
                    tracing::warn!(table = feed.table(), %error, "requête LIVE des changements interrompue : reprise");
                }
            }
            self.hub.lost(feed);
            let pause = tokio::time::sleep(self.hub.settings().reconnect_delay);
            race(cancelled, pause).await;
        }
    }

    /// Une requête, de son ouverture à sa perte.
    async fn listen<R: SurrealValue + Unpin + Send + 'static>(
        &self,
        feed: Feed,
        cancelled: &CancellationToken,
        take: &(impl Fn(Action, R) + Send),
    ) -> Result<(), surrealdb::Error> {
        let mut response = self.client.query(feed.query()).await?;
        let mut stream = response.stream::<surrealdb::Notification<R>>(0)?;
        let id: Option<surrealdb::types::Uuid> = response.take(0)?;
        let id = id.map(|id| id.to_string()).unwrap_or_default();
        self.hub.opened(feed, id.clone());
        let period = self.hub.settings().probe_interval;
        let mut probe = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
        probe.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                () = cancelled.cancelled() => return Ok(()),
                _ = probe.tick() => {}
                () = self.hub.probe_due(feed) => {}
                next = stream.next() => match next {
                    Some(notification) => {
                        let notification = notification?;
                        take(notification.action, notification.data);
                        continue;
                    }
                    None => {
                        tracing::warn!(table = feed.table(), "requête LIVE des changements terminée : reprise");
                        return Ok(());
                    }
                },
            }
            if !self.keep(feed, &id).await {
                return Ok(());
            }
        }
    }

    /// Relit les comptes suivis après chaque ouverture d'une requête, une seconde fois quand les
    /// écritures alors en cours sont finies, et à intervalle régulier tant qu'il en manque une.
    /// `woken` : ouvertures de la requête des comptes avant celles de ce worker.
    async fn reread(&self, mut woken: u64) {
        let settings = self.hub.settings();
        let mut settle: Option<tokio::time::Instant> = None;
        loop {
            tokio::select! {
                () = self.hub.reread_due() => {
                    settle = Some(tokio::time::Instant::now() + settings.settle_delay);
                }
                () = tokio::time::sleep_until(settle.unwrap_or_else(tokio::time::Instant::now)),
                    if settle.is_some() =>
                {
                    settle = None;
                    // Les sessions IMAP n'attendent que la requête des comptes
                    let opened = self.hub.generation();
                    if opened != woken {
                        woken = opened;
                        self.hub.wake_all();
                    }
                }
                () = tokio::time::sleep(settings.fallback_interval) => {
                    if self.hub.all_live() {
                        continue;
                    }
                }
            }
            let (started, live) = (Instant::now(), self.hub.all_live());
            while let Err(error) = self.reread_once().await {
                tracing::warn!(code = %error.code(), "relecture des comptes suivis en échec : nouvel essai");
                tokio::time::sleep(settings.reconnect_delay).await;
            }
            self.hub.reread_done(started, live);
        }
    }

    async fn reread_once(&self) -> MailResult<()> {
        for accounts in self.hub.followed().chunks(REREAD_BATCH) {
            let mark = self.hub.mark();
            let params = ChangeStatesParams {
                accounts: accounts.to_vec(),
            };
            let read = self.store.change_states(params).await?.by_account();
            for account in accounts.iter().map(ToSql::to_sql) {
                let found = read.get(&account);
                let found = found.map(|(change, objects)| (change, objects.as_ref()));
                self.hub.observe(&account, found, mark);
            }
        }
        Ok(())
    }
}

/// `work` mis en course avec `cancelled` : `None` si l'annulation arrive d'abord (une base bloquée
/// ne retarde jamais l'arrêt).
async fn race<F: std::future::Future>(cancelled: &CancellationToken, work: F) -> Option<F::Output> {
    tokio::select! {
        () = cancelled.cancelled() => None,
        output = work => Some(output),
    }
}

/// Marque les requêtes inactives à la sortie du worker, même interrompu de force.
struct InactiveOnDrop<'a>(&'a ChangeHub);

impl Drop for InactiveOnDrop<'_> {
    fn drop(&mut self) {
        self.0.lost(Feed::Accounts);
        self.0.lost(Feed::Objects);
    }
}

#[async_trait]
impl LyxalWorker for ChangesWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let _inactive = InactiveOnDrop(&self.hub);
        let cancelled = &ctx.cancellation;
        let opened = self.hub.generation();
        let accounts = self.hold(
            Feed::Accounts,
            cancelled,
            |action, row: AccountChangeRow| {
                let account = row.id.to_sql();
                if action == Action::Delete {
                    self.hub.removed(&account);
                } else {
                    self.hub.notified(&account, &row.change);
                }
            },
        );
        let objects = self.hold(Feed::Objects, cancelled, |action, row: ObjectChangeRow| {
            // Fiche supprimée : avec son compte
            if action != Action::Delete {
                self.hub
                    .objects_notified(&row.account().to_sql(), &row.change);
            }
        });
        tokio::join!(accounts, objects, race(cancelled, self.reread(opened)));
        Ok(())
    }
}
