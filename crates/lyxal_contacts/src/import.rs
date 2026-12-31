// SPDX-License-Identifier: AGPL-3.0-only

//! Import d'un fichier `.vcf`. Le fichier est découpé sans être interprété, puis
//! lu, chiffré et rangé par lots : un élément refusé ne touche que lui, et remettre le même
//! fichier n'ajoute rien.
//!
//! Le journal n'a ni nom, ni adresse, ni `UID` : le suivi donne à la personne le rang et le code de
//! chaque élément signalé.

use crate::{models::*, text::CardText, ContactsError, ContactsStore};
use lyxal_dav::{vcard::CardFile, webdav::CardCondition, DavFormatError, Limits};
use lyxal_secrets::{SealedText, SealedTexts};
use lyxal_surreal::ToSql;
use std::{collections::HashSet, sync::Arc};
use tokio::task::{spawn_blocking, JoinSet};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// Octets d'un fichier au plus.
pub const MAX_IMPORT_BYTES: usize = 20 * 1024 * 1024;
/// Éléments d'un fichier au plus.
const MAX_ITEMS: usize = 10_000;
/// Éléments d'une transaction au plus, et octets lus pour elle.
const BATCH_ITEMS: usize = 100;
const BATCH_BYTES: usize = 4 * 1024 * 1024;
/// Textes chiffrés en même temps : la clé de chacun passe par la base.
const SEALING: usize = 8;
/// Éléments signalés au plus : le compte dit le reste.
const MAX_ISSUES: usize = 100;

/// Fichier accepté (`fn::contacts_import_open`), à ranger dans un carnet.
pub struct ImportJob {
    /// Suivi ouvert pour lui.
    pub import: ContactsRecordId,
    /// Carnet, tel que la personne le nomme.
    pub book: String,
    /// Choix de la personne.
    pub options: ImportOptions,
    /// Personne.
    pub identity: ContactsRecordId,
    /// Son organisation.
    pub tenant: ContactsRecordId,
    /// Le fichier.
    pub file: Vec<u8>,
}

/// Fin d'un import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    /// État noté au suivi.
    pub state: ImportState,
    /// Code de l'arrêt.
    pub code: Option<String>,
    /// Éléments du fichier.
    pub total: i64,
    /// Comptes.
    pub counts: ImportCounts,
}

/// Imports, sur la session système : le droit de la personne est relu à chaque lot.
#[derive(Clone)]
pub struct ContactsImports {
    store: ContactsStore,
    bodies: SealedTexts,
}

/// Ce qui arrête un import.
enum Stop {
    /// Refus définitif, dit à la personne.
    Refused(String),
    /// Panne : remettre le fichier suffit.
    Broken(ContactsError),
    /// Hôte en cours d'arrêt.
    Cancelled,
    /// Suivi déjà fini ou effacé.
    Lost,
}

impl From<ContactsError> for Stop {
    fn from(error: ContactsError) -> Self {
        match error.refusal() {
            Some("CONTACTS_IMPORT_NOT_FOUND") => Self::Lost,
            Some(code) if code.starts_with("CONTACTS_") => Self::Refused(code.to_string()),
            _ => Self::Broken(error),
        }
    }
}

/// Avancement noté après chaque lot.
#[derive(Default)]
struct Progress {
    total: usize,
    counts: ImportCounts,
    issues: Vec<ImportIssue>,
}

impl Progress {
    fn issue(&mut self, rank: usize, code: &str) {
        if self.issues.len() < MAX_ISSUES {
            let (rank, code) = (number(rank), code.to_string());
            self.issues.push(ImportIssue { rank, code });
        }
    }

    fn similar(&mut self, rank: usize) {
        self.counts.similar += 1;
        self.issue(rank, "CONTACTS_IMPORT_SIMILAR");
    }

    fn refuse(&mut self, rank: usize, code: &str) {
        self.counts.refused += 1;
        self.issue(rank, code);
    }
}

/// Élément lu, prêt à chiffrer.
struct Item {
    rank: usize,
    text: CardText,
}

/// Éléments d'une transaction, et le premier du suivant.
struct Batch {
    items: Vec<Item>,
    refused: Vec<(usize, &'static str)>,
    next: usize,
}

impl ContactsImports {
    /// `store` : session système de l'hôte.
    pub fn new(store: ContactsStore, bodies: SealedTexts) -> Self {
        Self { store, bodies }
    }

    /// Range `job`, arrêté entre deux lots par `cancellation` : les lots déjà rangés le restent.
    pub async fn run(&self, mut job: ImportJob, cancellation: &CancellationToken) -> ImportReport {
        let mut progress = Progress::default();
        let file = std::mem::take(&mut job.file);
        let done = self.import(&job, file, &mut progress, cancellation).await;
        let (state, code) = match done {
            Ok(()) => (ImportState::Done, None),
            Err(Stop::Refused(code)) => (ImportState::Failed, Some(code)),
            Err(Stop::Cancelled | Stop::Lost) => (ImportState::Interrupted, None),
            Err(Stop::Broken(error)) => {
                tracing::warn!(import = %job.import.to_sql(), code = %error.code(), error = %error, "import interrompu");
                (ImportState::Interrupted, None)
            }
        };
        // Sans cet appel, le suivi se dit interrompu au bout de deux minutes de silence
        let noted = self.note(&job, &progress, state, code.clone()).await;
        if let Err(Stop::Broken(error)) = noted {
            tracing::warn!(import = %job.import.to_sql(), code = %error.code(), error = %error, "fin d'un import non notée");
        }
        ImportReport {
            state,
            code,
            total: number(progress.total),
            counts: progress.counts,
        }
    }

    async fn import(
        &self,
        job: &ImportJob,
        file: Vec<u8>,
        progress: &mut Progress,
        cancellation: &CancellationToken,
    ) -> Result<(), Stop> {
        let limits = Limits {
            max_input_bytes: MAX_IMPORT_BYTES,
            ..Limits::import()
        };
        let scanned = blocking(move || CardFile::scan(file, &limits, MAX_ITEMS)).await?;
        let file = Arc::new(scanned.map_err(|error| {
            let code = match error {
                DavFormatError::TooLarge { .. } => "CONTACTS_IMPORT_TOO_LARGE",
                _ => "CONTACTS_IMPORT_UNREADABLE",
            };
            Stop::Refused(code.to_string())
        })?);
        progress.total = file.len();
        let mut next = 0;
        while next < file.len() {
            if cancellation.is_cancelled() {
                return Err(Stop::Cancelled);
            }
            let batch = blocking({
                let file = file.clone();
                move || Batch::read(&file, next)
            })
            .await?;
            next = batch.next;
            for (rank, code) in batch.refused {
                progress.refuse(rank, code);
            }
            let stopped = self.store_batch(job, batch.items, progress).await?;
            self.note(job, progress, ImportState::Running, None).await?;
            if let Some(code) = stopped {
                return Err(Stop::Refused(code));
            }
        }
        Ok(())
    }

    /// Range les éléments d'un lot ; rend le code d'une limite atteinte.
    async fn store_batch(
        &self,
        job: &ImportJob,
        items: Vec<Item>,
        progress: &mut Progress,
    ) -> Result<Option<String>, Stop> {
        if items.is_empty() {
            return Ok(None);
        }
        let announced = items.iter().map(|item| ImportPlanItem {
            uid: item.text.uid.clone(),
            size: number(item.text.text.len()),
            display_name: item.text.display_name.clone(),
            emails: item.text.emails.clone(),
        });
        let params = ImportPlanParams {
            book: job.book.clone(),
            options: job.options,
            items: announced.collect(),
            person: job.person(),
        };
        let plan = self.store.import_plan(params).await;
        let plan = plan.map_err(ContactsError::from)?;
        let mut writes = Vec::new();
        for (item, planned) in items.into_iter().zip(plan.items) {
            // Semblable à un autre et laissé de côté : signalé, comme s'il était importé
            if planned.similar && planned.action == ImportAction::Skip {
                progress.similar(item.rank);
            }
            if self.same(job, &item, &planned).await {
                progress.counts.unchanged += 1;
                continue;
            }
            match planned.action {
                ImportAction::Create => writes.push((item, new_card())),
                ImportAction::Replace => match planned.card {
                    Some(card) => writes.push((item, card)),
                    None => progress.refuse(item.rank, "CONTACTS_CHANGED"),
                },
                ImportAction::Skip => progress.counts.skipped += 1,
            }
        }
        if writes.is_empty() {
            return Ok(None);
        }
        let ranks: Vec<usize> = writes.iter().map(|(item, _)| item.rank).collect();
        let params = ImportPutParams {
            book: job.book.clone(),
            options: job.options,
            items: self.seal(job, writes).await?,
            person: job.person(),
        };
        let written = self.store.card_put_many(params).await;
        let written = written.map_err(ContactsError::from)?;
        let mut stopped = None;
        for (rank, ImportOutcome { outcome, similar }) in ranks.into_iter().zip(written.outcomes) {
            if similar {
                progress.similar(rank);
            }
            match outcome.as_str() {
                "create" => progress.counts.created += 1,
                "replace" => progress.counts.replaced += 1,
                "skip" => progress.counts.skipped += 1,
                code => {
                    progress.refuse(rank, code);
                    if ["CONTACTS_CARD_LIMIT", "CONTACTS_QUOTA_EXCEEDED"].contains(&code) {
                        stopped = Some(outcome);
                    }
                }
            }
        }
        Ok(stopped)
    }

    /// Vrai si le carnet a déjà ce texte, à l'octet près.
    async fn same(&self, job: &ImportJob, item: &Item, planned: &ImportPlanned) -> bool {
        let (Some(card), Some(content), Some(key)) =
            (&planned.card, &planned.content, &planned.sealed_key)
        else {
            return false;
        };
        match self.bodies.open(&job.tenant, card, content, key).await {
            Ok(text) => text == item.text.text,
            // Illisible : traité comme un texte différent
            Err(error) => {
                tracing::warn!(card = %card.to_sql(), code = %error.code(), error = %error, "texte non comparé à celui d'un import");
                false
            }
        }
    }

    /// Chiffre les textes, plusieurs à la fois ; l'ordre est gardé.
    async fn seal(
        &self,
        job: &ImportJob,
        writes: Vec<(Item, ContactsRecordId)>,
    ) -> Result<Vec<ImportItem>, Stop> {
        let count = writes.len();
        let mut writes = writes.into_iter().enumerate();
        let mut sealing = JoinSet::new();
        let mut sealed: Vec<Option<ImportItem>> = (0..count).map(|_| None).collect();
        loop {
            while sealing.len() < SEALING {
                let Some((index, (item, card))) = writes.next() else {
                    break;
                };
                let (bodies, tenant) = (self.bodies.clone(), job.tenant.clone());
                sealing.spawn(async move {
                    let done = bodies.seal(&tenant, &card, &item.text.text).await;
                    done.map(|sealed| (index, item.sealed(&card, sealed)))
                });
            }
            let Some(done) = sealing.join_next().await else {
                break;
            };
            let done = done.map_err(|_| Stop::Broken(ContactsError::Interrupted))?;
            let (index, item) = done.map_err(ContactsError::from)?;
            if let Some(slot) = sealed.get_mut(index) {
                *slot = Some(item);
            }
        }
        Ok(sealed.into_iter().flatten().collect())
    }

    async fn note(
        &self,
        job: &ImportJob,
        progress: &Progress,
        state: ImportState,
        error: Option<String>,
    ) -> Result<(), Stop> {
        let params = ImportProgressParams {
            import: job.import.to_sql(),
            total: number(progress.total),
            counts: progress.counts,
            issues: progress.issues.clone(),
            state,
            error,
        };
        let noted = self.store.import_progress(params).await;
        noted.map_err(ContactsError::from)?;
        Ok(())
    }
}

impl ImportJob {
    fn person(&self) -> PersonRef {
        PersonRef {
            identity: self.identity.to_sql(),
            tenant: self.tenant.to_sql(),
        }
    }
}

impl Item {
    fn sealed(self, card: &ContactsRecordId, sealed: SealedText) -> ImportItem {
        ImportItem {
            card: card.to_sql(),
            size: number(self.text.text.len()),
            uid: self.text.uid,
            kind: self.text.kind.to_string(),
            display_name: self.text.display_name,
            given: self.text.given,
            surname: self.text.surname,
            card_created: self.text.created,
            card_updated: self.text.updated,
            organization: self.text.organization,
            emails: self.text.emails,
            members: self.text.members,
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
        }
    }
}

impl Batch {
    fn read(file: &CardFile, start: usize) -> Self {
        let mut batch = Self {
            items: Vec::new(),
            refused: Vec::new(),
            next: start,
        };
        let mut uids = HashSet::new();
        let mut bytes = 0;
        while batch.next < file.len() && batch.next - start < BATCH_ITEMS && bytes < BATCH_BYTES {
            let card = file.card(batch.next).unwrap_or_default();
            bytes += card.len();
            let rank = batch.next + 1;
            match CardText::import(card) {
                // Le même `UID` deux fois : le second attend de savoir ce qu'est devenu le premier
                Ok(text) if !uids.insert(text.uid.clone()) => break,
                Ok(text) => batch.items.push(Item { rank, text }),
                Err(refused) => batch.refused.push((rank, code(refused))),
            }
            batch.next = rank;
        }
        batch
    }
}

fn code(refused: CardCondition) -> &'static str {
    match refused {
        CardCondition::MaxResourceSize => "CONTACTS_CARD_TOO_LARGE",
        _ => "CONTACTS_IMPORT_ITEM_INVALID",
    }
}

/// Identifiant d'une fiche nouvelle. Une lettre d'abord : il s'écrit sans guillemets.
pub(crate) fn new_card() -> ContactsRecordId {
    ContactsRecordId::new("contacts_card", format!("o{}", Uuid::now_v7().simple()))
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, Stop> {
    let done = spawn_blocking(work).await;
    done.map_err(|_| Stop::Broken(ContactsError::Interrupted))
}

fn number(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}
