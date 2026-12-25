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
//!    14 jours, dépôts abandonnés, jetons de retour et compteurs d'envoi échus, secondes vides de
//!    l'échéancier ;
//! 6. rapports reçus (sous-lot 7a, `fn::mail_report_purge`) : clos au-delà de la conservation de
//!    l'installation, ou restés ouverts plus d'une heure (lecture interrompue), avec leurs lignes ;
//!    comptes des rapports à émettre sept jours après leur jour et lots de comptes après deux
//!    jours (sous-lot 7b).
//!
//! Chaque appel est une transaction ; l'arrêt du serveur interrompt la maintenance entre deux
//! appels (le reste est fait au passage suivant). Un passage s'arrête aussi après un nombre
//! borné d'appels par étape, pour rendre la main au planificateur.

use lyxal_runtime::worker::CancellationToken;

use crate::error::MailResult;
use crate::ingest::CONFLICT_REPLAY;
use crate::models::{MaintenanceParams, QueuePurgeParams, ReportPurgeParams};
use crate::store::MailStore;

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
    /// Jetons de retour effacés, compteurs d'envoi et secondes de l'échéancier retirés.
    pub queue_records: u64,
    /// Rapports reçus retirés (échus ou abandonnés).
    pub reports: u64,
    /// Lignes de rapports reçus retirées.
    pub report_rows: u64,
    /// Comptes des rapports à émettre, lots de comptes et travaux d'envoi retirés (sous-lots 7b
    /// et 7c).
    pub report_tallies: u64,
}

/// Maintenance du courrier.
#[derive(Clone)]
pub struct MailMaintenance {
    store: MailStore,
    batch: i64,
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
        }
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
            report.queue_records += count(done.tokens + done.counters + done.seconds);
            if done
                .submissions
                .max(done.contents)
                .max(done.tokens)
                .max(done.counters)
                .max(done.seconds)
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
        Ok(report)
    }
}
