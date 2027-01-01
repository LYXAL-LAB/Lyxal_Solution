// SPDX-License-Identifier: AGPL-3.0-only

//! Maintenance : suppressions, agendas des personnes parties, clés après une rotation.

use crate::{models::PurgeParams, CalendarError, CalendarStore};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use tokio_util::sync::CancellationToken;

/// Étapes au plus par passage et par sorte : le reste attend le suivant.
const MAX_ROUNDS: usize = 1_000;

/// Bilan d'un passage.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MaintenanceReport {
    /// Objets et agendas supprimés effacés.
    pub deleting: u64,
    /// Suppressions oubliées.
    pub tombstones: u64,
    /// Invitations de plus de 30 jours effacées.
    pub messages: u64,
    /// Agendas de personnes parties : datés, rendus ou supprimés.
    pub departed: u64,
    /// Réglages d'invitation de personnes parties : datés, rendus ou effacés.
    pub settings: u64,
    /// Personnes dont les valeurs sur un agenda qu'elles ne lisent plus ont été effacées.
    pub personal: u64,
    /// Imports : interrompus, ou suivis de plus de 30 jours effacés.
    pub imports: u64,
    /// Comptes de rappels de plus de deux jours effacés.
    pub reminders: u64,
    /// Adresses `.ics` coupées ou échues depuis 90 jours effacées.
    pub feeds: u64,
    /// Textes rescellés.
    pub keys_resealed: u64,
    /// Clés « fichiers » retirées, libérées.
    pub keys_released: u64,
    /// Clés ou textes en échec, repris au passage suivant.
    pub keys_failed: u64,
}

/// Maintenance, sur la session système.
#[derive(Clone)]
pub struct CalendarMaintenance {
    store: CalendarStore,
    bodies: SealedTexts,
    batch: u32,
}

impl CalendarMaintenance {
    /// Par paquets de `batch` lignes (1 à 1 000).
    pub fn new(store: CalendarStore, bodies: SealedTexts, batch: u32) -> Self {
        Self {
            store,
            bodies,
            batch: batch.clamp(1, 1_000),
        }
    }

    /// Un passage, arrêté entre deux appels par `cancellation`.
    pub async fn run(
        &self,
        cancellation: &CancellationToken,
    ) -> Result<MaintenanceReport, CalendarError> {
        let mut report = MaintenanceReport::default();
        for (step, count) in [
            ("departed", &mut report.departed),
            ("settings", &mut report.settings),
            ("personal", &mut report.personal),
            ("deleting", &mut report.deleting),
            ("tombstones", &mut report.tombstones),
            ("messages", &mut report.messages),
            ("imports", &mut report.imports),
            ("reminders", &mut report.reminders),
            ("feeds", &mut report.feeds),
        ] {
            *count = self.purge(step, cancellation).await?;
        }
        // Un échec du coffre-fort n'empêche pas le reste
        if self.bodies.is_available() {
            let resealed =
                self.bodies
                    .reseal_retired(&self.store, "calendar", self.batch, cancellation);
            match resealed.await {
                Ok(done) => {
                    report.keys_resealed = done.resealed;
                    report.keys_released = done.released;
                    report.keys_failed = done.failed;
                }
                Err(error) => {
                    report.keys_failed = 1;
                    tracing::warn!(code = %error.code(), error = %error, "textes des agendas non rescellés");
                }
            }
        }
        Ok(report)
    }

    async fn purge(
        &self,
        step: &str,
        cancellation: &CancellationToken,
    ) -> Result<u64, CalendarError> {
        let mut done = 0;
        let mut after = None;
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                break;
            }
            let params = PurgeParams {
                step: step.to_string(),
                after,
                limit: i64::from(self.batch),
            };
            let result = self.store.purge(params).await?;
            done += u64::try_from(result.done).unwrap_or(0);
            if !result.more {
                break;
            }
            after = result.after.map(|id| id.to_sql());
        }
        Ok(done)
    }
}
