//! Sonde de santé de `lyxal_connect` ([`ConnectHealthCheck`]) : une lecture
//! (`fn::connect_health`, des nombres seulement) et le contrôle du mode strict de la base, sans
//! jamais lire `INFO FOR DB` (décision L41 : coût linéaire en nombre de définitions, 2,4 s avec
//! 40 000 fonctions).
//!
//! * base injoignable ou résumé illisible → « malade » ;
//! * base hors mode strict (décision L31 : une écriture refusée par les droits pourrait définir
//!   une table ; lu par `INFO FOR NS`) → « dégradé », avec le nombre des tables du module absentes
//!   (`INFO FOR TABLE` de chacune, [`CONNECT_TABLES`]) ;
//! * connexions abandonnées (`refresh_exhausted`), ou dont le renouvellement échoue plus d'une
//!   heure après l'échéance du jeton, messages reçus non pris en compte depuis plus d'une heure,
//!   abonnements de webhooks en retard de renouvellement, refus de webhooks répétés sur le nœud
//!   (20 au moins en 5 minutes, plus que de messages acceptés : falsification probable ou secret
//!   changé chez l'expéditeur) → « dégradé » ;
//! * abonnements d'interrogation en retard (dus depuis plus de 15 minutes sans réservation en
//!   cours : la tâche `connect.poll`, planifiée chaque minute, ne tourne plus) ou en échec
//!   répété (5 passes de suite au moins, connexion active) → « dégradé » ; une connexion à
//!   réautoriser suspend ses abonnements sans les compter (elle est comptée à part) ;
//! * abonnements chez le fournisseur dont la suppression a échoué sur ce nœud (retrait d'un
//!   point d'arrivée, suppression d'une connexion) et suppressions à reprendre : information ;
//!   reprises dues depuis plus de 2 heures (la tâche `connect.purge` ne tourne plus) → « dégradé » ;
//! * paquet de la release refusé, ou enregistrement du catalogue en cours depuis plus de 30 minutes
//!   (tâche `connect.catalog_install`) → « dégradé » ; enregistrement en cours et catalogue réduit
//!   par le réglage `connect.packages` : information ;
//! * versions en service publiées à chaud (absentes du binaire) : information.

use async_trait::async_trait;
use lyxal_runtime::health::{HealthCheckResult, ModuleHealthCheck};
use lyxal_runtime::types::ModuleId;
use lyxal_runtime::{ModuleContext, RuntimeError};
use std::sync::Arc;
use std::time::Instant;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::models::{CatalogState, HealthParams};
use crate::store::ConnectStore;
use crate::webhook::WebhookStats;
use crate::MODULE_ID;

/// Tables de `lyxal_connect` (`schema/*.surql`), contrôlées une à une par `INFO FOR TABLE`.
pub const CONNECT_TABLES: &[&str] = &[
    "connect_settings",
    "connect_definition",
    "connect_publication",
    "connect_app",
    "connect_connection",
    "connect_oauth_session",
    "connect_webhook",
    "connect_poll_seen",
    "connect_poll_state",
    "connect_inbox",
    "connect_audit",
    "connect_audit_head",
    "connect_package",
    "connect_operation",
    "connect_remote_cleanup",
    "connect_usage",
    "connect_usage_batch",
    "connect_catalog",
    "connect_catalog_entry",
];

/// Tables de [`CONNECT_TABLES`] absentes de la base (aucun champ défini : toutes sont
/// `SCHEMAFULL`), lues par `INFO FOR TABLE` (coût constant, jamais `INFO FOR DB`).
pub async fn missing_tables(client: &Surreal<Any>) -> Result<Vec<String>, RuntimeError> {
    let failure = |message: String| RuntimeError::StoreFailed {
        operation: "connect_health_tables",
        message,
    };
    // Noms fixes de ce crate : aucune donnée extérieure dans la requête
    let probes: Vec<String> = CONNECT_TABLES
        .iter()
        .map(|table| format!("object::len((INFO FOR TABLE {table}).fields ?? {{}})"))
        .collect();
    let mut response = client
        .query(format!("RETURN [{}];", probes.join(", ")))
        .await
        .map_err(|e| failure(e.to_string()))?;
    let fields: Vec<i64> = response.take(0).map_err(|e| failure(e.to_string()))?;
    Ok(CONNECT_TABLES
        .iter()
        .zip(fields)
        .filter(|(_, count)| *count == 0)
        .map(|(table, _)| (*table).to_string())
        .collect())
}

/// Sonde de santé de `lyxal_connect`.
pub struct ConnectHealthCheck {
    module_id: ModuleId,
    store: ConnectStore,
    client: Surreal<Any>,
    webhooks: Option<Arc<WebhookStats>>,
}

/// Refus de webhooks en 5 minutes à partir desquels la sonde passe en « dégradé ».
const REJECTED_ALERT: u64 = 20;

impl ConnectHealthCheck {
    /// Sonde sur le store de la session système et sa connexion fixe (`INFO FOR NS`,
    /// `INFO FOR TABLE`).
    pub fn new(store: ConnectStore, client: Surreal<Any>) -> Self {
        Self {
            module_id: ModuleId::new(MODULE_ID),
            store,
            client,
            webhooks: None,
        }
    }

    /// Même sonde, qui lit aussi les compteurs des webhooks reçus par le nœud : « dégradé » si
    /// 20 refus de signature ou d'horodatage au moins, et plus de refus que de messages acceptés,
    /// en 5 minutes.
    pub fn with_webhook_stats(mut self, stats: Arc<WebhookStats>) -> Self {
        self.webhooks = Some(stats);
        self
    }
}

#[async_trait]
impl ModuleHealthCheck for ConnectHealthCheck {
    fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    async fn check(&self, _ctx: &ModuleContext) -> Result<HealthCheckResult, RuntimeError> {
        let started = Instant::now();
        let elapsed = || u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let summary = match self.store.health(HealthParams {}).await {
            Ok(summary) => summary,
            Err(error) => {
                return Ok(HealthCheckResult::unhealthy(
                    self.module_id.clone(),
                    Some(elapsed()),
                    Some(format!(
                        "résumé illisible : {}",
                        crate::error::ConnectError::from(error).code()
                    )),
                ));
            }
        };
        let mut problems = Vec::new();
        if !lyxal_runtime::schema::strict_mode_enabled(&self.client).await? {
            let missing = missing_tables(&self.client).await?.len();
            problems.push(format!(
                "base hors mode strict ({missing} table(s) de lyxal_connect absente(s))"
            ));
        }
        if summary.refresh_exhausted > 0 {
            problems.push(format!(
                "{} connexion(s) abandonnée(s) après des échecs de renouvellement",
                summary.refresh_exhausted
            ));
        }
        if summary.refresh_overdue > 0 {
            problems.push(format!(
                "{} connexion(s) au jeton échu non renouvelé",
                summary.refresh_overdue
            ));
        }
        if summary.webhooks_overdue > 0 {
            problems.push(format!(
                "{} abonnement(s) de webhook en retard de renouvellement",
                summary.webhooks_overdue
            ));
        }
        if summary.polls_overdue > 0 {
            problems.push(format!(
                "{} abonnement(s) d'interrogation en retard de plus de 15 minutes",
                summary.polls_overdue
            ));
        }
        if summary.polls_failing > 0 {
            problems.push(format!(
                "{} abonnement(s) d'interrogation en échec répété (5 passes de suite au moins)",
                summary.polls_failing
            ));
        }
        if summary.remote_cleanups_overdue > 0 {
            problems.push(format!(
                "{} suppression(s) chez le fournisseur en retard de reprise de plus de 2 heures",
                summary.remote_cleanups_overdue
            ));
        }
        if let Some(catalog) = &summary.catalog {
            if catalog.refused > 0 {
                problems.push(format!(
                    "{} paquet(s) de connecteurs de la release refusé(s) (journal package.refuse)",
                    catalog.refused
                ));
            }
            if catalog.overdue {
                problems.push(format!(
                    "catalogue en cours d'enregistrement depuis plus de 30 minutes ({} sur {})",
                    catalog.registered, catalog.total
                ));
            }
        }
        let mut remote_delete_failed = 0;
        if let Some(stats) = &self.webhooks {
            let counts = stats.counts();
            remote_delete_failed = counts.remote_delete_failed;
            if counts.recent_rejected >= REJECTED_ALERT
                && counts.recent_rejected > counts.recent_accepted
            {
                problems.push(format!(
                    "{} webhook(s) refusé(s) (signature ou horodatage) en 5 minutes",
                    counts.recent_rejected
                ));
            }
        }
        if summary.inbox_pending > 0 {
            problems.push(format!(
                "{} message(s) reçu(s) en attente depuis plus d'une heure",
                summary.inbox_pending
            ));
        }
        let mut information = format!(
            "{} connexion(s) active(s), {} à réautoriser, {} en erreur, {} version(s) publiée(s) à chaud, {} abonnement(s) d'interrogation",
            summary.connections_active,
            summary.reauth_required,
            summary.in_error,
            summary.published_versions,
            summary.polls_active
        );
        if let Some(catalog) = &summary.catalog {
            if catalog.state == CatalogState::Registering {
                information.push_str(&format!(
                    ", catalogue en cours d'enregistrement ({} sur {})",
                    catalog.registered, catalog.total
                ));
            }
            if catalog.reduced {
                information.push_str(&format!(
                    ", catalogue réduit à {} connecteur(s) (connect.packages, réservé aux essais)",
                    catalog.total
                ));
            }
        }
        if remote_delete_failed > 0 {
            information.push_str(&format!(
                ", {remote_delete_failed} abonnement(s) non supprimé(s) chez le fournisseur"
            ));
        }
        if summary.remote_cleanups_pending > 0 {
            information.push_str(&format!(
                ", {} suppression(s) chez le fournisseur à reprendre",
                summary.remote_cleanups_pending
            ));
        }
        Ok(if problems.is_empty() {
            HealthCheckResult::healthy(self.module_id.clone(), elapsed(), Some(information))
        } else {
            HealthCheckResult::degraded(
                self.module_id.clone(),
                elapsed(),
                Some(format!("{} ; {information}", problems.join(" ; "))),
            )
        })
    }
}
