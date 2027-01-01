//! Tâches `lyxal_scheduler` du module, déclarées par `seeds/connect_tasks.surql` :
//!
//! * `connect.refresh` (handler, toutes les 15 minutes) : connexions dont le jeton de
//!   renouvellement risque d'expirer faute d'usage (`fn::connect_refresh_due`), renouvelées une à
//!   une par [`TokenSource::refresh`] (réservation à génération ; une connexion réservée par un
//!   autre nœud est laissée à ce nœud) ; inscrite par l'hôte qui a ce code (`lyxal-server`) ;
//! * `connect.webhook_renew` (handler, toutes les heures) : abonnements des webhooks renouvelés
//!   avant leur échéance, et rotations basculées à issue inconnue confirmées ([`WebhookRenewHandler`]) ;
//! * `connect.poll` (handler, chaque minute, et tout de suite pour un abonnement neuf) :
//!   passes des abonnements d'interrogation ([`crate::polling::PollHandler`]) ;
//! * `connect.catalog_install` (handler, lancée par l'annonce d'une release, par un nœud qui
//!   démarre pendant l'enregistrement, et chaque nuit à 03:17 UTC) : paquets annoncés par la
//!   release enregistrés un à un, puis connecteurs installés dont un paquet plus récent est
//!   enregistré, réinstallés un à un ([`CatalogInstallHandler`], décision L36, plan §17.52) ;
//! * `connect.purge` (handler, toutes les heures) : anciens abonnements recréés par une rotation
//!   supprimés au mieux chez le fournisseur à la fin du chevauchement (décision du CTO du
//!   2026-12-02, [`Webhooks::remove_previous_subscriptions`]), reprises des suppressions chez le
//!   fournisseur restées en échec ([`Webhooks::retry_remote_cleanups`], plan §5.5) et fin des
//!   connexions supprimées au jeton gardé ([`Connections::finish_held`] : révocation puis
//!   destruction), puis `fn::connect_purge_due` (sessions, jetons, boîte d'arrivée, secrets
//!   restés à détruire, anciens secrets des rotations) ([`PurgeHandler`]).
//!
//! Les planifications sont créées par le hook d'installation de [`crate::ConnectModule`]
//! ([`ensure_schedules`], rejouable). Aucun `tokio::spawn` : le travail de fond passe par le
//! planificateur.

use async_trait::async_trait;
use lyxal_scheduler::models::{
    Overlap, RunEnqueueParams, ScheduleCreateParams, ScheduleSpec, SchedulerValue,
};
use lyxal_scheduler::{
    RunContext, SchedulerClient, SchedulerResult, TaskFailure, TaskHandler, TaskOutput,
};
use lyxal_surreal::ToSql;
use std::time::Duration;
use surrealdb::types::{Object, SurrealValue};

use crate::connections::Connections;
use crate::error::CATALOG_REGISTERING;
use crate::installer::DefinitionInstaller;
use crate::models::{PurgeParams, RefreshDueParams, RenewDueParams};
use crate::store::ConnectStore;
use crate::tokens::{TokenSource, REFRESH_IN_PROGRESS};
use crate::webhooks::Webhooks;

/// Tâche du renouvellement de fond.
pub const REFRESH_TASK: &str = "connect.refresh";
/// Tâche de la purge ([`PurgeHandler`]).
pub const PURGE_TASK: &str = "connect.purge";
/// Planification du renouvellement de fond (toutes les 15 minutes).
pub const REFRESH_SCHEDULE: &str = "connect-refresh";
/// Planification de la purge (toutes les heures).
pub const PURGE_SCHEDULE: &str = "connect-purge";
/// Tâche du renouvellement des abonnements des webhooks.
pub const WEBHOOK_RENEW_TASK: &str = "connect.webhook_renew";
/// Planification du renouvellement des abonnements des webhooks (toutes les heures).
pub const WEBHOOK_RENEW_SCHEDULE: &str = "connect-webhook-renew";
/// Tâche de l'enregistrement du catalogue et de la réinstallation des paquets changés.
pub const CATALOG_INSTALL_TASK: &str = "connect.catalog_install";
/// Planification de cette tâche (chaque nuit, heures creuses).
pub const CATALOG_INSTALL_SCHEDULE: &str = "connect-catalog-install";

/// Abonnements renouvelés par exécution.
const SUBSCRIPTIONS_PER_RUN: i64 = 100;
/// Fenêtre de renouvellement : abonnements échéant dans les 24 heures.
const RENEW_WITHIN: Duration = Duration::from_secs(24 * 3600);

/// Connexions renouvelées par exécution.
const CONNECTIONS_PER_RUN: i64 = 200;

async fn ensure(client: &SchedulerClient, params: ScheduleCreateParams) -> SchedulerResult<bool> {
    match client.schedule(params).await {
        Ok(_) => Ok(true),
        Err(error) if error.is_code("SCHEDULER_SCHEDULE_EXISTS") => Ok(false),
        Err(error) => Err(error),
    }
}

/// Crée, s'ils sont absents, la planification de `connect.poll` (chaque minute), celle de
/// `connect.refresh` (toutes les 15 minutes), celles de `connect.purge` et
/// `connect.webhook_renew` (toutes les heures) et celle de `connect.catalog_install` (chaque nuit
/// à 03:17 UTC), sans chevauchement.
/// Rend le nombre créé.
/// Rejouable.
pub async fn ensure_schedules(client: &SchedulerClient) -> SchedulerResult<u32> {
    let mut refresh = ScheduleSpec::new("UTC");
    refresh.every = vec![Duration::from_secs(15 * 60).into()];
    let mut refresh = ScheduleCreateParams::new(REFRESH_SCHEDULE, REFRESH_TASK, refresh);
    refresh.overlap = Some(Overlap::Skip);
    let mut purge = ScheduleSpec::new("UTC");
    purge.every = vec![Duration::from_secs(60 * 60).into()];
    let mut purge = ScheduleCreateParams::new(PURGE_SCHEDULE, PURGE_TASK, purge);
    purge.overlap = Some(Overlap::Skip);
    let mut renew = ScheduleSpec::new("UTC");
    renew.every = vec![Duration::from_secs(60 * 60).into()];
    let mut renew = ScheduleCreateParams::new(WEBHOOK_RENEW_SCHEDULE, WEBHOOK_RENEW_TASK, renew);
    renew.overlap = Some(Overlap::Skip);
    let mut poll = ScheduleSpec::new("UTC");
    poll.every = vec![Duration::from_secs(60).into()];
    let mut poll = ScheduleCreateParams::new(
        crate::polling::POLL_SCHEDULE,
        crate::polling::POLL_TASK,
        poll,
    );
    poll.overlap = Some(Overlap::Skip);
    let mut nightly = ScheduleSpec::new("UTC");
    nightly.cron = vec!["17 3 * * *".to_string()];
    let mut catalog =
        ScheduleCreateParams::new(CATALOG_INSTALL_SCHEDULE, CATALOG_INSTALL_TASK, nightly);
    catalog.overlap = Some(Overlap::Skip);
    let mut created = 0;
    for params in [refresh, purge, renew, poll, catalog] {
        if ensure(client, params).await? {
            created += 1;
        }
    }
    Ok(created)
}

/// Handler de `connect.refresh`.
pub struct RefreshHandler {
    tokens: TokenSource,
}

impl RefreshHandler {
    /// Handler sur la source des jetons du nœud.
    pub fn new(tokens: TokenSource) -> Self {
        Self { tokens }
    }
}

fn number(value: u64) -> SchedulerValue {
    i64::try_from(value).unwrap_or(i64::MAX).into_value()
}

#[async_trait]
impl TaskHandler for RefreshHandler {
    fn task(&self) -> &str {
        REFRESH_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let due = self
            .tokens
            .store()
            .refresh_due(RefreshDueParams {
                limit: Some(CONNECTIONS_PER_RUN),
                language: None,
            })
            .await
            .map_err(|error| {
                let error = crate::error::ConnectError::from(error);
                TaskFailure {
                    code: error.code(),
                    message: error.to_string(),
                    retryable: error.is_retryable(),
                }
            })?;
        let (mut refreshed, mut busy, mut failed) = (0u64, 0u64, 0u64);
        for item in &due.items {
            if ctx.cancellation.is_cancelled() {
                break;
            }
            match self.tokens.refresh_once(&item.connection.to_sql()).await {
                Ok(()) => refreshed += 1,
                Err(error) if error.is_code(REFRESH_IN_PROGRESS) => busy += 1,
                // Échec enregistré sur la connexion (compté, abandon après les jours réglés)
                Err(_) => failed += 1,
            }
        }
        let mut object = Object::new();
        object.insert("due", number(due.items.len() as u64));
        object.insert("refreshed", number(refreshed));
        object.insert("busy", number(busy));
        object.insert("failed", number(failed));
        Ok(TaskOutput::with_result(SchedulerValue::Object(object)))
    }
}

/// Handler de `connect.webhook_renew` : abonnements à renouveler
/// (`fn::connect_webhook_renew_due` : échéance dans les 24 heures, ou demande du fournisseur ;
/// les abonnements déjà échus passent en `expired`), renouvelés un à un par
/// [`Webhooks::renew`] ; les bascules de rotation à issue inconnue chez le fournisseur sont
/// confirmées par [`Webhooks::settle`] (nouveau secret réécrit en place). Un échec est compté et
/// journalisé ; l'abonnement est repris au passage suivant jusqu'à son échéance.
pub struct WebhookRenewHandler {
    webhooks: Webhooks,
    system: ConnectStore,
}

impl WebhookRenewHandler {
    /// Handler sur les points d'arrivée du nœud et la session système.
    pub fn new(webhooks: Webhooks, system: ConnectStore) -> Self {
        Self { webhooks, system }
    }
}

#[async_trait]
impl TaskHandler for WebhookRenewHandler {
    fn task(&self) -> &str {
        WEBHOOK_RENEW_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let due = self
            .system
            .webhook_renew_due(RenewDueParams {
                within: Some(RENEW_WITHIN.into()),
                limit: Some(SUBSCRIPTIONS_PER_RUN),
                language: None,
            })
            .await
            .map_err(|error| {
                let error = crate::error::ConnectError::from(error);
                TaskFailure {
                    code: error.code(),
                    message: error.to_string(),
                    retryable: error.is_retryable(),
                }
            })?;
        let (mut renewed, mut settled, mut failed) = (0u64, 0u64, 0u64);
        for item in &due.items {
            if ctx.cancellation.is_cancelled() {
                break;
            }
            // Bascule à issue inconnue : nouveau secret réécrit chez le fournisseur d'abord
            if item.unsettled {
                match self.webhooks.settle(item).await {
                    Ok(_) => settled += 1,
                    Err(error) => {
                        tracing::warn!(code = %error.code(), connector = %item.connector, "rotation à issue inconnue non confirmée");
                        failed += 1;
                    }
                }
                continue;
            }
            match self.webhooks.renew(item).await {
                Ok(_) => renewed += 1,
                Err(error) => {
                    tracing::warn!(code = %error.code(), connector = %item.connector, "abonnement d'un webhook non renouvelé");
                    failed += 1;
                }
            }
        }
        let mut object = Object::new();
        object.insert("due", number(due.items.len() as u64));
        object.insert("renewed", number(renewed));
        object.insert("settled", number(settled));
        object.insert("failed", number(failed));
        object.insert(
            "expired",
            number(u64::try_from(due.expired.max(0)).unwrap_or(0)),
        );
        Ok(TaskOutput::with_result(SchedulerValue::Object(object)))
    }
}

/// Handler de `connect.purge` : anciens abonnements recréés par une rotation dont le
/// chevauchement est passé supprimés un à un au mieux chez le fournisseur
/// ([`Webhooks::remove_previous_subscriptions`] : échec journalisé, compté, repris à la purge
/// suivante et abandonné au troisième ; point retiré : confié aux reprises), puis reprises des
/// suppressions chez le fournisseur restées en échec ([`Webhooks::retry_remote_cleanups`] :
/// réservation sous bail à génération, recul exponentiel, abandon à 7 jours) et fin des
/// connexions supprimées dont le jeton était gardé pour elles ([`Connections::finish_held`] :
/// révocation au mieux puis destruction), **puis** `fn::connect_purge_due`, qui détruit les anciens
/// secrets dont l'abonnement n'est plus gardé (décision du CTO du 2026-12-02). Argument
/// facultatif `limit` (lignes au plus par sorte).
pub struct PurgeHandler {
    webhooks: Webhooks,
    connections: Connections,
    system: ConnectStore,
    node: String,
}

impl PurgeHandler {
    /// Handler sur les points d'arrivée et les connexions du nœud, la session système et
    /// l'identifiant du nœud (réservations des reprises).
    pub fn new(
        webhooks: Webhooks,
        connections: Connections,
        system: ConnectStore,
        node: impl Into<String>,
    ) -> Self {
        Self {
            webhooks,
            connections,
            system,
            node: node.into(),
        }
    }
}

fn limit_argument(args: &SchedulerValue) -> Option<i64> {
    match args {
        SchedulerValue::Object(object) => match object.get("limit") {
            Some(SchedulerValue::Number(number)) => number.to_int(),
            _ => None,
        },
        _ => None,
    }
}

fn task_failure(error: crate::error::ConnectError) -> TaskFailure {
    TaskFailure {
        code: error.code(),
        message: error.to_string(),
        retryable: error.is_retryable(),
    }
}

#[async_trait]
impl TaskHandler for PurgeHandler {
    fn task(&self) -> &str {
        PURGE_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let limit = limit_argument(&ctx.args);
        let previous = self
            .webhooks
            .remove_previous_subscriptions(limit)
            .await
            .map_err(task_failure)?;
        let cleanups = self
            .webhooks
            .retry_remote_cleanups(&self.node, limit.map(|limit| limit.clamp(1, 100)))
            .await
            .map_err(task_failure)?;
        // Connexions au jeton gardé dont les reprises sont finies : révoquées puis détruites
        let (mut finished, mut unfinished) = (0u64, 0u64);
        for connection in &cleanups.released {
            if ctx.cancellation.is_cancelled() {
                break;
            }
            match self.connections.finish_held(connection).await {
                Ok(_) => finished += 1,
                // Refus du coffre-fort journalisé par la destruction ; repris à la purge suivante
                Err(_) => unfinished += 1,
            }
        }
        let purged = self
            .system
            .purge_due(PurgeParams {
                limit,
                language: None,
            })
            .await
            .map_err(|error| task_failure(error.into()))?;
        let mut object = Object::new();
        object.insert("previous_removed", number(u64::from(previous.removed)));
        object.insert("previous_expired", number(u64::from(previous.expired)));
        object.insert("previous_failed", number(u64::from(previous.failed)));
        object.insert("previous_abandoned", number(u64::from(previous.abandoned)));
        object.insert("previous_deferred", number(u64::from(previous.deferred)));
        object.insert("cleanups_removed", number(u64::from(cleanups.removed)));
        object.insert("cleanups_failed", number(u64::from(cleanups.failed)));
        object.insert("cleanups_abandoned", number(u64::from(cleanups.abandoned)));
        object.insert("cleanups_fenced", number(u64::from(cleanups.fenced)));
        object.insert("connections_finished", number(finished));
        object.insert("connections_unfinished", number(unfinished));
        for (name, value) in [
            ("oauth_sessions", purged.oauth_sessions),
            ("publications", purged.publications),
            ("inbox", purged.inbox),
            ("usage", purged.usage),
            ("usage_batches", purged.usage_batches),
            ("poll_seen", purged.poll_seen),
            ("secrets_destroyed", purged.secrets_destroyed),
            ("secrets_held", purged.secrets_held),
            ("secrets_failed", purged.secrets_failed),
            ("rotations_finished", purged.rotations_finished),
            ("rotations_failed", purged.rotations_failed),
        ] {
            object.insert(name, value.into_value());
        }
        Ok(TaskOutput::with_result(SchedulerValue::Object(object)))
    }
}

/// Lance une fois la tâche `connect.catalog_install` (nœud qui démarre et trouve des paquets en
/// attente ; l'annonce de la release la lance elle-même, `fn::connect_catalog_announce`) ; une exécution déjà en attente suffit (clé d'unicité).
pub async fn enqueue_catalog_install(client: &SchedulerClient) -> SchedulerResult<()> {
    let mut params = RunEnqueueParams::new(CATALOG_INSTALL_TASK);
    params.unique_key = Some(CATALOG_INSTALL_TASK.to_string());
    client.enqueue(params).await.map(|_| ())
}

/// Handler de `connect.catalog_install` : paquets annoncés par la release et en attente
/// enregistrés un à un ([`crate::PackageRegistry::register_pending`]), puis connecteurs installés dont un paquet plus récent
/// d'une autre empreinte est enregistré, réinstallés un à un par
/// [`DefinitionInstaller::reinstall_stale`] (session système de l'hôte). Un paquet refusé est
/// journalisé par l'installation et compté ; les suivants sont installés. S'il reste des paquets
/// en attente (arrêt du nœud, ou annonce d'une release que ce binaire ne porte pas), la tentative
/// échoue en `CONNECT_CATALOG_REGISTERING`, reprise par un nœud.
pub struct CatalogInstallHandler {
    installer: DefinitionInstaller,
}

impl CatalogInstallHandler {
    /// Handler sur l'installateur de l'hôte.
    pub fn new(installer: DefinitionInstaller) -> Self {
        Self { installer }
    }
}

/// Tentative à reprendre : des paquets annoncés attendent encore.
fn still_pending(message: String) -> TaskFailure {
    TaskFailure {
        code: CATALOG_REGISTERING.to_string(),
        message,
        retryable: true,
    }
}

#[async_trait]
impl TaskHandler for CatalogInstallHandler {
    fn task(&self) -> &str {
        CATALOG_INSTALL_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let catalog = self
            .installer
            .registry()
            .register_pending(&ctx.cancellation)
            .await
            .map_err(task_failure)?;
        if catalog.left > 0 {
            return Err(still_pending(format!(
                "arrêt demandé, {} paquet(s) à enregistrer",
                catalog.left
            )));
        }
        let counts = self
            .installer
            .reinstall_stale()
            .await
            .map_err(task_failure)?;
        if catalog.foreign > 0 {
            return Err(still_pending(format!(
                "{} paquet(s) d'une autre release, laissé(s) à un nœud qui les porte",
                catalog.foreign
            )));
        }
        let mut object = Object::new();
        object.insert("registered", number(u64::from(catalog.registered)));
        object.insert("refused", number(u64::from(catalog.refused)));
        object.insert("installed", number(u64::from(counts.installed)));
        object.insert("failed", number(u64::from(counts.failed)));
        Ok(TaskOutput::with_result(SchedulerValue::Object(object)))
    }
}
