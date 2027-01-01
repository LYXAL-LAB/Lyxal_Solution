// SPDX-License-Identifier: AGPL-3.0-only

//! Maintenance du courrier, une opération rendue à l'appelant avec son bilan (l'hôte
//! `lyxal-groupware` la fait exécuter par `lyxal_scheduler`, tâche `mail.maintenance`) :
//!
//! 1. contenus abandonnés (dépôt interrompu) et libérés (plus aucun message) retirés avec leur
//!    fichier (`fn::mail_content_expire`) ;
//! 2. pierres tombales plus anciennes que la conservation de leur organisation
//!    (`fn::mail_tombstone_purge`) ;
//! 3. fiches d'idempotence des remises, identifiants déjà vus des scripts Sieve, échantillons et
//!    réputations de l'anti-spam, messages retenus en quarantaine échus
//!    (`fn::mail_delivery_purge`) ;
//! 4. comptes en suppression purgés par étapes (`fn::mail_account_purge_step`) ;
//! 5. file d'envoi (`fn::mail_queue_purge`) : fichiers des envois finis, envois finis depuis
//!    14 jours, dépôts abandonnés, jetons de retour et compteurs d'envoi échus ;
//! 6. rapports reçus (sous-lot 7a, `fn::mail_report_purge`) : clos au-delà de la conservation de
//!    l'installation, ou restés ouverts plus d'une heure (lecture interrompue), avec leurs lignes ;
//!    comptes des rapports à émettre sept jours après leur jour et lots de comptes après deux
//!    jours (sous-lot 7b) ;
//! 7. fichiers téléversés par un logiciel JMAP et jamais utilisés, avec leur fichier
//!    (`fn::mail_upload_purge` : 24 h, ou écriture jamais finie après une heure) ;
//! 8. abonnements aux notifications expirés, ou que le logiciel n'a pas prouvés en 24 h
//!    (`fn::mail_push_purge`).
//!
//! Chaque appel est une transaction ; l'arrêt du serveur interrompt la maintenance entre deux
//! appels (le reste est fait au passage suivant). Un passage s'arrête aussi après un nombre
//! borné d'appels par étape, pour rendre la main au planificateur.

use lyxal_runtime::worker::CancellationToken;
use lyxal_secrets::models::RetiredKey;
use lyxal_secrets::{FileKeys, SealedFileKey};
use lyxal_surreal::ToSql;

use crate::error::MailResult;
use crate::ingest::CONFLICT_REPLAY;
use crate::models::{
    KeyResealListParams, KeyResealParams, MailRecordId, MaintenanceParams, QueuePurgeParams,
    ReportPurgeParams,
};
use crate::search::SearchKeys;
use crate::spam::key_context;
use crate::store::MailStore;
use crate::MODULE_ID;

/// Appels au plus par étape et par passage.
const MAX_ROUNDS: u32 = 50;

/// Bilan d'un passage de la maintenance.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MaintenanceReport {
    /// Contenus abandonnés retirés avec leur fichier.
    pub expired: u64,
    /// Contenus libérés retirés avec leur fichier.
    pub released: u64,
    /// Pierres tombales retirées.
    pub tombstones: u64,
    /// Fiches d'idempotence des remises échues retirées.
    pub deliveries: u64,
    /// Identifiants déjà vus des scripts Sieve échus retirés.
    pub sieve_seen: u64,
    /// Échantillons d'apprentissage anti-spam et fiches de réputation échus retirés.
    pub spam_records: u64,
    /// Messages retenus en quarantaine jusqu'à leur échéance, retirés sans être remis.
    pub quarantine: u64,
    /// Comptes purgés.
    pub accounts: u64,
    /// Messages retirés des comptes purgés.
    pub messages: u64,
    /// Envois retirés de la file (finis depuis 14 jours, dépôts abandonnés).
    pub submissions: u64,
    /// Fichiers d'envois supprimés.
    pub queue_contents: u64,
    /// Jetons de retour effacés, compteurs d'envoi retirés.
    pub queue_records: u64,
    /// Rapports reçus retirés (échus ou abandonnés).
    pub reports: u64,
    /// Lignes de rapports reçus retirées.
    pub report_rows: u64,
    /// Comptes des rapports à émettre, lots de comptes et travaux d'envoi retirés (sous-lots 7b
    /// et 7c).
    pub report_tallies: u64,
    /// Fichiers téléversés échus retirés.
    pub uploads: u64,
    /// Abonnements aux notifications finis retirés.
    pub push_subscriptions: u64,
    /// Clés de recherche et clés de hachage rescellées après une rotation de la clé « fichiers ».
    pub keys_resealed: u64,
    /// Clés « fichiers » retirées que le courrier n'utilise plus, libérées.
    pub keys_released: u64,
    /// Enveloppes ou clés retirées en échec, reprises au passage suivant.
    pub keys_failed: u64,
}

/// Maintenance du courrier.
#[derive(Clone)]
pub struct MailMaintenance {
    store: MailStore,
    batch: i64,
    file_keys: Option<FileKeys>,
}

fn count(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

impl MailMaintenance {
    /// Maintenance par paquets de `batch` éléments (1 à 1 000) sur la session du store (session
    /// système de l'hôte, ou compte de service qui a `mail.worker` et `storage.worker`).
    pub fn new(store: MailStore, batch: u32) -> Self {
        Self {
            store,
            batch: i64::from(batch.clamp(1, 1_000)),
            file_keys: None,
        }
    }

    /// Avec les clés « fichiers » du coffre-fort : après une rotation, les clés HMAC du courrier
    /// sont rescellées par la nouvelle clé et l'ancienne est libérée.
    pub fn with_file_keys(mut self, keys: FileKeys) -> Self {
        self.file_keys = Some(keys.for_module(MODULE_ID));
        self
    }

    /// Un passage complet, interrompu entre deux appels si `cancellation` est déclenché.
    pub async fn run(&self, cancellation: &CancellationToken) -> MailResult<MaintenanceReport> {
        let mut report = MaintenanceReport::default();
        let params = MaintenanceParams {
            limit: Some(self.batch),
        };
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let done = CONFLICT_REPLAY
                .run(|| self.store.content_expire(params))
                .await?;
            report.expired += count(done.expired);
            report.released += count(done.released);
            if done.expired + done.released < self.batch {
                break;
            }
        }
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let done = CONFLICT_REPLAY
                .run(|| self.store.tombstone_purge(params))
                .await?;
            report.tombstones += count(done.purged);
            if done.purged < self.batch {
                break;
            }
        }
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let done = CONFLICT_REPLAY
                .run(|| self.store.delivery_purge(params))
                .await?;
            report.deliveries += count(done.removed);
            report.sieve_seen += count(done.seen_removed);
            report.spam_records +=
                count(done.spam_samples_removed) + count(done.spam_reputation_removed);
            report.quarantine += count(done.quarantine_removed);
            if done
                .removed
                .max(done.seen_removed)
                .max(done.spam_samples_removed)
                .max(done.spam_reputation_removed)
                .max(done.quarantine_removed)
                < self.batch
            {
                break;
            }
        }
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let step = CONFLICT_REPLAY
                .run(|| self.store.account_purge_step(params))
                .await?;
            report.accounts += count(step.accounts);
            report.messages += count(step.messages);
            if step.done {
                break;
            }
        }
        let queue = QueuePurgeParams {
            limit: Some(self.batch),
        };
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let done = CONFLICT_REPLAY
                .run(|| self.store.queue_purge(queue))
                .await?;
            report.submissions += count(done.submissions);
            report.queue_contents += count(done.contents);
            report.queue_records += count(done.tokens + done.counters);
            if done
                .submissions
                .max(done.contents)
                .max(done.tokens)
                .max(done.counters)
                < self.batch
            {
                break;
            }
        }
        let reports = ReportPurgeParams {
            limit: Some(self.batch),
        };
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let done = CONFLICT_REPLAY
                .run(|| self.store.report_purge(reports))
                .await?;
            report.reports += count(done.reports);
            report.report_rows += count(done.rows);
            report.report_tallies += count(done.tallies + done.batches + done.jobs);
            if done.reports == 0
                && done.rows < self.batch
                && done.tallies < self.batch
                && done.batches < self.batch
                && done.jobs < self.batch
            {
                break;
            }
        }
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let done = CONFLICT_REPLAY
                .run(|| self.store.upload_purge(params))
                .await?;
            report.uploads += count(done.purged);
            if done.purged < self.batch {
                break;
            }
        }
        for _ in 0..MAX_ROUNDS {
            if cancellation.is_cancelled() {
                return Ok(report);
            }
            let done = CONFLICT_REPLAY
                .run(|| self.store.push_purge(params))
                .await?;
            report.push_subscriptions += count(done.purged);
            if done.purged < self.batch {
                break;
            }
        }
        // Clés du courrier après une rotation : un échec est journalisé et compté, le reste du
        // passage a déjà eu lieu
        if let Some(keys) = self.file_keys.as_ref().filter(|keys| keys.is_available()) {
            if let Err(error) = self.rekey(keys, cancellation, &mut report).await {
                report.keys_failed += 1;
                tracing::warn!(code = %error.code(), error = %error, "clés du courrier non rescellées");
            }
        }
        Ok(report)
    }

    /// Clés « fichiers » retirées, une à une : les enveloppes du courrier qu'elle scelle sont
    /// rescellées, puis elle est libérée. Une clé qui sert encore ou en échec est passée.
    async fn rekey(
        &self,
        keys: &FileKeys,
        cancellation: &CancellationToken,
        report: &mut MaintenanceReport,
    ) -> MailResult<()> {
        let limit = u32::try_from(self.batch).unwrap_or(1);
        let mut start = 0;
        while !cancellation.is_cancelled() {
            let retired = keys.retired(limit, start).await?;
            for key in &retired {
                if cancellation.is_cancelled() {
                    return Ok(());
                }
                match self.release(keys, key, cancellation, report).await {
                    Ok(true) => report.keys_released += 1,
                    Ok(false) => start += 1,
                    Err(error) => {
                        start += 1;
                        report.keys_failed += 1;
                        tracing::warn!(key_id = %key.key_id, code = %error.code(), error = %error, "clé « fichiers » retirée non traitée par le courrier");
                    }
                }
            }
            if retired.len() < limit as usize {
                break;
            }
        }
        Ok(())
    }

    /// Enveloppes d'une clé retirée rescellées par paquets ; vrai si le courrier ne s'en sert plus
    /// et l'a libérée.
    async fn release(
        &self,
        keys: &FileKeys,
        key: &RetiredKey,
        cancellation: &CancellationToken,
        report: &mut MaintenanceReport,
    ) -> MailResult<bool> {
        // Le courrier ne scelle rien par la clé de l'installation
        if let Some(tenant) = &key.tenant {
            let page = |after: Option<String>, limit: i64| KeyResealListParams {
                tenant: tenant.to_sql(),
                key_id: key.key_id.clone(),
                retired_at: key.retired_at,
                after,
                limit,
            };
            let mut after = None;
            loop {
                let found = self
                    .store
                    .key_reseal_list(page(after.clone(), self.batch))
                    .await?;
                if let (None, Some(sealed)) = (&after, &found.model) {
                    self.reseal(keys, tenant, None, sealed, report).await;
                }
                for account in &found.accounts {
                    if cancellation.is_cancelled() {
                        return Ok(false);
                    }
                    self.reseal(keys, tenant, Some(&account.id), &account.sealed, report)
                        .await;
                }
                match found.accounts.last() {
                    Some(last) if found.accounts.len() as i64 >= self.batch => {
                        after = Some(last.id.to_sql());
                    }
                    _ => break,
                }
            }
            let left = self.store.key_reseal_list(page(None, 1)).await?;
            if left.waiting || left.model.is_some() || !left.accounts.is_empty() {
                return Ok(false);
            }
        }
        keys.release(&key.key_id).await?;
        Ok(true)
    }

    /// Une enveloppe rescellée et rangée ; un échec est journalisé et compté, la clé reste
    /// retenue jusqu'au passage suivant.
    async fn reseal(
        &self,
        keys: &FileKeys,
        tenant: &MailRecordId,
        account: Option<&MailRecordId>,
        sealed: &str,
        report: &mut MaintenanceReport,
    ) {
        match self.try_reseal(keys, tenant, account, sealed).await {
            Ok(resealed) => report.keys_resealed += u64::from(resealed),
            Err(error) => {
                report.keys_failed += 1;
                tracing::warn!(tenant = %tenant.to_sql(), account = ?account.map(ToSql::to_sql), code = %error.code(), error = %error, "clé du courrier non rescellée");
            }
        }
    }

    async fn try_reseal(
        &self,
        keys: &FileKeys,
        tenant: &MailRecordId,
        account: Option<&MailRecordId>,
        sealed: &str,
    ) -> MailResult<bool> {
        let context = match account {
            Some(account) => SearchKeys::context(tenant, account)?,
            None => key_context(tenant)?,
        };
        let sealed = SealedFileKey::parse(sealed)?;
        let Some(resealed) = keys.reseal(Some(tenant), &sealed, &context).await? else {
            return Ok(false);
        };
        let params = KeyResealParams {
            tenant: tenant.to_sql(),
            account: account.map(ToSql::to_sql),
            expected_key_id: sealed.key_id().to_string(),
            sealed: resealed.as_str().to_string(),
            key_id: resealed.key_id().to_string(),
        };
        Ok(CONFLICT_REPLAY
            .run(|| self.store.key_reseal(params.clone()))
            .await?
            .resealed)
    }
}
