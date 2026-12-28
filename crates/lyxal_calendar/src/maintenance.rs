// SPDX-License-Identifier: AGPL-3.0-only

//! Maintenance : suppressions, agendas des personnes parties, clés après une rotation.

use crate::{
    body::CalendarBodies,
    models::{KeyResealItem, KeyResealListParams, KeyResealParams, PurgeParams},
    CalendarError, CalendarStore,
};
use lyxal_secrets::{models::RetiredKey, SealedFileKey};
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
    /// Agendas de personnes parties : datés, rendus ou supprimés.
    pub departed: u64,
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
    bodies: CalendarBodies,
    batch: u32,
}

impl CalendarMaintenance {
    /// Par paquets de `batch` lignes (1 à 1 000).
    pub fn new(store: CalendarStore, bodies: CalendarBodies, batch: u32) -> Self {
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
            ("deleting", &mut report.deleting),
            ("tombstones", &mut report.tombstones),
        ] {
            *count = self.purge(step, cancellation).await?;
        }
        // Un échec du coffre-fort n'empêche pas le reste
        if self.bodies.keys().is_available() {
            if let Err(error) = self.rekey(cancellation, &mut report).await {
                report.keys_failed += 1;
                tracing::warn!(code = %error.code(), error = %error, "textes des agendas non rescellés");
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

    async fn rekey(
        &self,
        cancellation: &CancellationToken,
        report: &mut MaintenanceReport,
    ) -> Result<(), CalendarError> {
        // Une clé libérée quitte la liste, les autres sont passées
        let mut start = 0;
        while !cancellation.is_cancelled() {
            let retired = self.bodies.keys().retired(self.batch, start).await?;
            for key in &retired {
                match self.release(key, cancellation, report).await {
                    Ok(true) => {
                        report.keys_released += 1;
                        continue;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        report.keys_failed += 1;
                        tracing::warn!(key_id = %key.key_id, code = %error.code(), error = %error, "clé « fichiers » retirée non traitée par les agendas");
                    }
                }
                start += 1;
            }
            if retired.len() < self.batch as usize {
                break;
            }
        }
        Ok(())
    }

    /// Rescelle les textes d'une clé retirée ; vrai une fois la clé libérée.
    async fn release(
        &self,
        key: &RetiredKey,
        cancellation: &CancellationToken,
        report: &mut MaintenanceReport,
    ) -> Result<bool, CalendarError> {
        // Aucun texte n'est scellé par la clé de l'installation
        if let Some(tenant) = &key.tenant {
            let page = |after, limit| KeyResealListParams {
                tenant: tenant.to_sql(),
                key_id: key.key_id.clone(),
                retired_at: key.retired_at,
                after,
                limit: i64::from(limit),
            };
            let mut after = None;
            loop {
                let found = self.store.key_reseal_list(page(after, self.batch)).await?;
                for item in &found.items {
                    if cancellation.is_cancelled() {
                        return Ok(false);
                    }
                    match self.reseal(tenant, item).await {
                        Ok(resealed) => report.keys_resealed += u64::from(resealed),
                        Err(error) => {
                            report.keys_failed += 1;
                            tracing::warn!(object = %item.object.to_sql(), code = %error.code(), error = %error, "texte d'agenda non rescellé");
                        }
                    }
                }
                if found.items.len() < self.batch as usize {
                    break;
                }
                after = found.items.last().map(|last| last.object.to_sql());
            }
            let left = self.store.key_reseal_list(page(None, 1)).await?;
            if left.waiting || !left.items.is_empty() {
                return Ok(false);
            }
        }
        self.bodies.keys().release(&key.key_id).await?;
        Ok(true)
    }

    async fn reseal(
        &self,
        tenant: &crate::models::CalendarRecordId,
        item: &KeyResealItem,
    ) -> Result<bool, CalendarError> {
        let context = CalendarBodies::context(tenant, &item.object)?;
        let sealed = SealedFileKey::parse(&item.sealed_key)?;
        let keys = self.bodies.keys();
        let Some(resealed) = keys.reseal(Some(tenant), &sealed, &context).await? else {
            return Ok(false);
        };
        let params = KeyResealParams {
            object: item.object.to_sql(),
            expected: item.sealed_key.clone(),
            sealed_key: resealed.as_str().to_string(),
        };
        Ok(self.store.key_reseal(params).await?.resealed)
    }
}
