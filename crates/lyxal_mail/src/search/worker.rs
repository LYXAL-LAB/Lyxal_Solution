// SPDX-License-Identifier: AGPL-3.0-only

//! Worker d'indexation `lyxal_mail:mail.search_index` (plan du lot 9, §3.6.4, point 2) : un par
//! nœud, criticité `Optional` (un index en retard ne coupe aucun service : la recherche vérifie
//! elle-même les contenus pas encore indexés). Il enchaîne les lots tant qu'il en trouve, puis
//! attend ; il s'arrête au signal d'arrêt entre deux lots. Un lot interrompu par l'arrêt laisse
//! ses réservations expirer : un autre nœud les reprend après le bail.
//!
//! **Réindexation** (plan §3.6.6) : quand rien n'est à indexer, il remet à indexer un lot de
//! contenus rangés par une version plus basse du découpage (`fn::mail_search_reindex`, 1 000 au
//! plus), tant qu'il en trouve, puis vérifie de nouveau toutes les 10 minutes (un nœud d'une
//! version plus ancienne a pu en ranger pendant une mise à jour progressive). Chaque nœud le
//! fait : l'appel est rejouable et ne vise que des documents libres.

use async_trait::async_trait;
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use std::time::{Duration, Instant};

use super::SearchIndex;
use crate::MODULE_ID;

/// Intervalle des contrôles de réindexation une fois l'ancienne version épuisée.
const REINDEX_EVERY: Duration = Duration::from_secs(600);

/// Worker d'indexation du nœud.
pub struct SearchIndexWorker {
    descriptor: WorkerDescriptor,
    index: SearchIndex,
}

impl SearchIndexWorker {
    /// Worker sur l'index du nœud.
    pub fn new(index: SearchIndex) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.search_index";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Indexation plein texte des messages (jetons opaques par compte)")
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            });
        Ok(Self { descriptor, index })
    }
}

#[async_trait]
impl LyxalWorker for SearchIndexWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let idle = self.index.settings().idle;
        let mut reindex_at = Instant::now();
        while !ctx.is_cancelled() {
            let busy = tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                outcome = self.index.index_pending() => match outcome {
                    Ok(reserved) => reserved > 0,
                    Err(error) => {
                        tracing::warn!(code = %error.code(), "lot d'indexation en échec");
                        false
                    }
                },
            };
            if busy {
                continue;
            }
            if Instant::now() >= reindex_at {
                let marked = tokio::select! {
                    () = ctx.cancellation.cancelled() => break,
                    outcome = self.index.reindex_older() => match outcome {
                        Ok(result) => result.marked > 0,
                        Err(error) => {
                            tracing::warn!(code = %error.code(), "réindexation en échec");
                            false
                        }
                    },
                };
                if marked {
                    continue;
                }
                reindex_at = Instant::now() + REINDEX_EVERY;
            }
            tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                () = tokio::time::sleep(idle) => {}
            }
        }
        Ok(())
    }
}
