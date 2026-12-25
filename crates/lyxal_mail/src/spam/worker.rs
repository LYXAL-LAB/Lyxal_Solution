// SPDX-License-Identifier: AGPL-3.0-only

//! Worker `lyxal_mail:mail.spam_train` (plan du lot 11, §4.4) : un par nœud, criticité `Optional`
//! (sans lui, les messages sont jugés par les règles seules). Deux boucles : l'apprentissage en
//! ligne (lots enchaînés tant qu'il en trouve, puis attente de `[spam] train_interval_seconds`)
//! et le chargement en arrière-plan des modèles que la remise n'a pas trouvés en mémoire. Au
//! signal d'arrêt, un lot en cours est abandonné : ses réservations expirent, un autre nœud les
//! reprend.

use async_trait::async_trait;
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};

use super::SpamTrainer;
use crate::MODULE_ID;

/// Worker d'apprentissage anti-spam du nœud.
pub struct SpamTrainWorker {
    descriptor: WorkerDescriptor,
    trainer: SpamTrainer,
}

impl SpamTrainWorker {
    /// Worker sur l'entraîneur du nœud.
    pub fn new(trainer: SpamTrainer) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.spam_train";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Apprentissage anti-spam par organisation et chargement des modèles")
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            });
        Ok(Self {
            descriptor,
            trainer,
        })
    }

    async fn learn(&self) {
        loop {
            let busy = match self.trainer.train_pending().await {
                Ok(report) => report.trained > 0,
                Err(error) => {
                    tracing::warn!(code = %error.code(), "réservation des échantillons anti-spam en échec");
                    false
                }
            };
            if !busy {
                tokio::time::sleep(self.trainer.idle()).await;
            }
        }
    }

    async fn load(&self) {
        while self.trainer.serve_load().await {}
    }
}

#[async_trait]
impl LyxalWorker for SpamTrainWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        tokio::select! {
            () = ctx.cancellation.cancelled() => {}
            _ = async { tokio::join!(self.learn(), self.load()) } => {}
        }
        Ok(())
    }
}
