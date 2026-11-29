//! Module `lyxal_infra` pour `lyxal_runtime` et sonde de santé.

use async_trait::async_trait;
use lyxal_runtime::descriptor::{ModuleDescriptor, ModuleDescriptorBuilder};
use lyxal_runtime::health::{HealthCheckResult, ModuleHealthCheck};
use lyxal_runtime::types::ModuleId;
use lyxal_runtime::{LyxalModule, ModuleContext, RuntimeError};
use lyxal_scheduler::models::{Overlap, ScheduleCreateParams, ScheduleSpec};
use lyxal_scheduler::{SchedulerClient, SchedulerResult, SchedulerStore};
use std::time::{Duration, Instant};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::models::{HealthParams, HealthResult, HealthStatus};
use crate::store::InfraStore;
use crate::tasks::{INVENTORY_TASK, PURGE_TASK, TICK_TASK};
use crate::MODULE_ID;

/// Planification du passage périodique (`infra.tick`, chaque minute).
pub const TICK_SCHEDULE: &str = "infra-tick";
/// Planification de la purge (`infra.purge`, chaque jour).
pub const PURGE_SCHEDULE: &str = "infra-purge";
/// Planification de l'inventaire (`infra.inventory`, toutes les 15 minutes).
pub const INVENTORY_SCHEDULE: &str = "infra-inventory";

async fn ensure(client: &SchedulerClient, params: ScheduleCreateParams) -> SchedulerResult<bool> {
    match client.schedule(params).await {
        Ok(_) => Ok(true),
        Err(error) if error.is_code("SCHEDULER_SCHEDULE_EXISTS") => Ok(false),
        Err(error) => Err(error),
    }
}

/// Crée, s'ils sont absents, la planification de `infra.tick` (chaque minute, sans
/// chevauchement), celle de `infra.inventory` (toutes les 15 minutes, sans chevauchement) et
/// celle de `infra.purge` (chaque jour à 3 h 17 UTC, décalage aléatoire de 10 min au plus). Rend
/// le nombre de planifications créées. Appel au nom de la session du client (la session système
/// de l'hôte à l'installation) ; rejouable.
pub async fn ensure_schedules(client: &SchedulerClient) -> SchedulerResult<u32> {
    let mut tick = ScheduleSpec::new("UTC");
    tick.every = vec![Duration::from_secs(60).into()];
    let mut tick = ScheduleCreateParams::new(TICK_SCHEDULE, TICK_TASK, tick);
    tick.overlap = Some(Overlap::Skip);
    let mut purge = ScheduleSpec::new("UTC");
    purge.cron = vec!["17 3 * * *".to_string()];
    purge.jitter = Some(Duration::from_secs(600).into());
    let mut purge = ScheduleCreateParams::new(PURGE_SCHEDULE, PURGE_TASK, purge);
    purge.overlap = Some(Overlap::Skip);
    let mut inventory = ScheduleSpec::new("UTC");
    inventory.every = vec![Duration::from_secs(15 * 60).into()];
    let mut inventory = ScheduleCreateParams::new(INVENTORY_SCHEDULE, INVENTORY_TASK, inventory);
    inventory.overlap = Some(Overlap::Skip);
    let mut created = 0;
    for params in [tick, inventory, purge] {
        if ensure(client, params).await? {
            created += 1;
        }
    }
    Ok(created)
}

/// Module `lyxal_infra` : ses ressources SurrealQL sont installées par le runtime depuis le
/// manifeste ; son installation crée les planifications de `infra.tick`, `infra.inventory` et
/// `infra.purge` ; les
/// handlers des tâches et la sonde sont inscrits par l'hôte.
pub struct InfraModule {
    descriptor: ModuleDescriptor,
    client: Surreal<Any>,
}

impl InfraModule {
    /// Descripteur conforme au manifeste ; `client` : session système de l'hôte (création des
    /// planifications à l'installation).
    pub fn new(client: Surreal<Any>) -> Self {
        let descriptor = ModuleDescriptorBuilder::new(ModuleId::new(MODULE_ID), "0.1.0")
            .name("Lyxal Infra")
            .description(
                "Pilotage de l'hébergeur par API : comptes, zones DNS, état désiré et réconciliation, vérification de la publication, DNS inverse et inventaire",
            )
            .capability("database")
            .capability("events")
            .capability("workers")
            .dependency(ModuleId::new("lyxal_core"))
            .dependency(ModuleId::new("lyxal_error"))
            .dependency(ModuleId::new("lyxal_event"))
            .dependency(ModuleId::new("lyxal_auth"))
            .dependency(ModuleId::new("lyxal_secrets"))
            .dependency(ModuleId::new("lyxal_scheduler"))
            .build();
        Self { descriptor, client }
    }
}

#[async_trait]
impl LyxalModule for InfraModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    /// Planifications créées si elles sont absentes (rejouable).
    async fn install(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        let client = SchedulerClient::new(SchedulerStore::new(self.client.clone()));
        ensure_schedules(&client)
            .await
            .map(|_| ())
            .map_err(|error| RuntimeError::InstallFailure {
                module: ModuleId::new(MODULE_ID),
                message: format!("planifications : {}", error.code()),
            })
    }

    async fn start(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn stop(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }
}

/// Sonde de santé (une lecture : `fn::infra_health`) : réglages illisibles → « malade » ; aucun
/// compte → « sain » ; clé maîtresse absente, compte en échec, inventaire en échec ou en retard,
/// zone bloquée, non rattachée ou en échec, passe en retard, enregistrement en conflit, en échec
/// ou écrit depuis plus d'une heure, nom inverse en conflit, en échec ou en attente depuis plus
/// d'une heure, nœud du courrier derrière un groupe de sécurité qui bloque SMTP → « dégradé »,
/// avec le nombre de chaque cas (jamais de nom ni d'adresse).
pub struct InfraHealthCheck {
    module_id: ModuleId,
    store: InfraStore,
    credentials: bool,
}

impl InfraHealthCheck {
    /// Sonde sur le store de la session système ; `credentials` : clé maîtresse du coffre-fort
    /// présente sur ce nœud.
    pub fn new(store: InfraStore, credentials: bool) -> Self {
        Self {
            module_id: ModuleId::new(MODULE_ID),
            store,
            credentials,
        }
    }
}

/// Message de la sonde : les cas comptés, sans nom.
pub fn health_message(health: &HealthResult, credentials: bool) -> String {
    let mut parts = Vec::new();
    if !credentials {
        parts.push(
            "clé maîtresse du coffre-fort absente : aucune clé d'hébergeur lisible".to_string(),
        );
    }
    for (count, label) in [
        (health.accounts_failing, "compte(s) en échec"),
        (health.zones_blocked, "zone(s) bloquée(s)"),
        (health.zones_not_delegated, "zone(s) non rattachée(s)"),
        (health.zones_failing, "zone(s) en échec"),
        (health.zones_late, "zone(s) en retard"),
        (health.records_conflict, "enregistrement(s) en conflit"),
        (health.records_failed, "enregistrement(s) en échec"),
        (
            health.records_written_late,
            "enregistrement(s) non publiés depuis plus d'une heure",
        ),
        (
            health.accounts_inventory_failing,
            "inventaire(s) de compte en échec",
        ),
        (
            health.accounts_inventory_late,
            "inventaire(s) de compte en retard",
        ),
        (health.ips_conflict, "nom(s) inverse(s) en conflit"),
        (health.ips_failed, "nom(s) inverse(s) en échec"),
        (
            health.ips_late,
            "nom(s) inverse(s) en attente depuis plus d'une heure",
        ),
        (
            health.ips_smtp_blocked,
            "adresse(s) d'un nœud du courrier derrière un groupe de sécurité qui bloque SMTP (ouverture par la console de l'hébergeur)",
        ),
    ] {
        if count > 0 {
            parts.push(format!("{count} {label}"));
        }
    }
    if parts.is_empty() {
        if health.accounts == 0 {
            "aucun hébergeur configuré".to_string()
        } else {
            format!(
                "{} compte(s), {} zone(s), {} adresse(s) IP",
                health.accounts, health.zones, health.ips
            )
        }
    } else {
        parts.join(" ; ")
    }
}

#[async_trait]
impl ModuleHealthCheck for InfraHealthCheck {
    fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    async fn check(&self, _ctx: &ModuleContext) -> Result<HealthCheckResult, RuntimeError> {
        let started = Instant::now();
        let elapsed = || u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let health = match self.store.health(HealthParams::default()).await {
            Ok(health) => health,
            Err(error) => {
                return Ok(HealthCheckResult::unhealthy(
                    self.module_id.clone(),
                    Some(elapsed()),
                    Some(format!("sonde illisible : {error}")),
                ))
            }
        };
        let message = Some(health_message(&health, self.credentials));
        Ok(match health.status {
            HealthStatus::Unhealthy => {
                HealthCheckResult::unhealthy(self.module_id.clone(), Some(elapsed()), message)
            }
            HealthStatus::Degraded => {
                HealthCheckResult::degraded(self.module_id.clone(), elapsed(), message)
            }
            HealthStatus::Healthy if !self.credentials => {
                HealthCheckResult::degraded(self.module_id.clone(), elapsed(), message)
            }
            HealthStatus::Healthy => {
                HealthCheckResult::healthy(self.module_id.clone(), elapsed(), message)
            }
        })
    }
}
