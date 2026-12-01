//! Sonde de santé de `lyxal_connect` ([`ConnectHealthCheck`]) : une lecture
//! (`fn::connect_health`, des nombres seulement) et le contrôle du mode strict de la base.
//!
//! * base injoignable ou résumé illisible → « malade » ;
//! * base hors mode strict (décision L31 : une écriture refusée par les droits pourrait définir
//!   une table) → « dégradé », avec les tables de la base absentes des tables déclarées par les
//!   manifestes de l'hôte quand il les fournit (contrôle de plus, repli de la PR 1) ;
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
//!   point d'arrivée, suppression d'une connexion) : information ;
//! * versions en service publiées à chaud (absentes du binaire) : information.

use async_trait::async_trait;
use lyxal_runtime::health::{HealthCheckResult, ModuleHealthCheck};
use lyxal_runtime::types::ModuleId;
use lyxal_runtime::{ModuleContext, RuntimeError};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::models::HealthParams;
use crate::store::ConnectStore;
use crate::webhook::WebhookStats;
use crate::MODULE_ID;

/// Tables d'une base absentes des tables déclarées (`DEFINE TABLE` des manifestes de l'hôte).
pub async fn undeclared_tables(
    client: &Surreal<Any>,
    declared: &BTreeSet<String>,
) -> Result<Vec<String>, RuntimeError> {
    let failure = |message: String| RuntimeError::StoreFailed {
        operation: "connect_health_tables",
        message,
    };
    let mut response = client
        .query("RETURN object::keys((INFO FOR DB).tables);")
        .await
        .map_err(|e| failure(e.to_string()))?;
    let tables: Vec<String> = response.take(0).map_err(|e| failure(e.to_string()))?;
    Ok(tables
        .into_iter()
        .filter(|table| !declared.contains(table))
        .collect())
}

/// Noms des tables définies (`DEFINE TABLE [OVERWRITE | IF NOT EXISTS] <nom>`) dans des fichiers
/// SurrealQL : la liste déclarée par les manifestes d'un hôte.
pub fn declared_tables<'a>(sources: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    let mut tables = BTreeSet::new();
    for source in sources {
        for line in source.lines() {
            let mut words = line.split_whitespace();
            if !matches!(
                (words.next(), words.next()),
                (Some(define), Some(table))
                    if define.eq_ignore_ascii_case("DEFINE") && table.eq_ignore_ascii_case("TABLE")
            ) {
                continue;
            }
            let mut name = words.next();
            while let Some(word) = name {
                if word.eq_ignore_ascii_case("OVERWRITE")
                    || word.eq_ignore_ascii_case("IF")
                    || word.eq_ignore_ascii_case("NOT")
                    || word.eq_ignore_ascii_case("EXISTS")
                {
                    name = words.next();
                } else {
                    break;
                }
            }
            if let Some(word) = name {
                let word = word.trim_end_matches(';');
                if !word.is_empty() {
                    tables.insert(word.to_string());
                }
            }
        }
    }
    tables
}

/// Sonde de santé de `lyxal_connect`.
pub struct ConnectHealthCheck {
    module_id: ModuleId,
    store: ConnectStore,
    client: Surreal<Any>,
    declared: Option<Arc<BTreeSet<String>>>,
    webhooks: Option<Arc<WebhookStats>>,
}

/// Refus de webhooks en 5 minutes à partir desquels la sonde passe en « dégradé ».
const REJECTED_ALERT: u64 = 20;

impl ConnectHealthCheck {
    /// Sonde sur le store de la session système et sa connexion fixe (`INFO`) ; `declared` :
    /// tables déclarées par les manifestes de l'hôte (comparées seulement hors mode strict).
    pub fn new(
        store: ConnectStore,
        client: Surreal<Any>,
        declared: Option<Arc<BTreeSet<String>>>,
    ) -> Self {
        Self {
            module_id: ModuleId::new(MODULE_ID),
            store,
            client,
            declared,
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
            let undeclared = match &self.declared {
                Some(declared) => undeclared_tables(&self.client, declared).await?.len(),
                None => 0,
            };
            problems.push(format!(
                "base hors mode strict ({undeclared} table(s) non déclarée(s))"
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
        if remote_delete_failed > 0 {
            information.push_str(&format!(
                ", {remote_delete_failed} abonnement(s) non supprimé(s) chez le fournisseur"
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_tables_are_read_from_sources() {
        let tables = declared_tables([
            "DEFINE TABLE OVERWRITE connect_app TYPE NORMAL SCHEMAFULL\n-- DEFINE TABLE commentaire\n",
            "  define table if not exists essai SCHEMALESS;\nDEFINE FIELD x ON TABLE y;",
        ]);
        assert_eq!(
            tables.into_iter().collect::<Vec<_>>(),
            vec!["connect_app".to_string(), "essai".to_string()]
        );
    }
}
