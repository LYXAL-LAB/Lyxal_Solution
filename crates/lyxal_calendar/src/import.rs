// SPDX-License-Identifier: AGPL-3.0-only

//! Import d'un fichier `.ics`. Le fichier est découpé sans être interprété, puis
//! lu, chiffré et rangé par lots : un élément refusé ne touche que lui, et remettre le même
//! fichier n'ajoute rien. Aucune invitation n'est préparée.
//!
//! Le journal n'a ni titre, ni nom, ni `UID` : le suivi donne à la personne le rang et le code de
//! chaque élément signalé.

use crate::{models::*, object::CalendarText, schedule::new_object, CalendarError, CalendarStore};
use lyxal_crypto::Blake3Hasher;
use lyxal_dav::{
    ical::{parse_calendar, Calendar, CalendarFile, ComponentKind, Entry, Property, Value},
    text::{Edit, Param},
    webdav::DavCondition,
    DavFormatError, Limits,
};
use lyxal_secrets::{SealedText, SealedTexts};
use lyxal_surreal::ToSql;
use std::{collections::HashSet, sync::Arc};
use tokio::task::{spawn_blocking, JoinSet};
use tokio_util::sync::CancellationToken;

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
/// Caractères d'un `UID` au plus.
const MAX_UID: usize = 1_024;
/// Méthodes de messages, qui ne décrivent pas un agenda.
const MESSAGES: [&str; 6] = [
    "ADD",
    "CANCEL",
    "COUNTER",
    "DECLINECOUNTER",
    "REFRESH",
    "REPLY",
];

/// Fichier accepté (`fn::calendar_import_open`), à ranger dans un agenda.
pub struct ImportJob {
    /// Suivi ouvert pour lui.
    pub import: CalendarRecordId,
    /// Agenda, tel que la personne le nomme.
    pub calendar: String,
    /// Choix de la personne.
    pub options: ImportOptions,
    /// Personne.
    pub identity: CalendarRecordId,
    /// Son organisation.
    pub tenant: CalendarRecordId,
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
pub struct CalendarImports {
    store: CalendarStore,
    bodies: SealedTexts,
}

/// Ce qui arrête un import.
enum Stop {
    /// Refus définitif, dit à la personne.
    Refused(String),
    /// Panne : remettre le fichier suffit.
    Broken(CalendarError),
    /// Hôte en cours d'arrêt.
    Cancelled,
    /// Suivi déjà fini ou effacé.
    Lost,
}

impl From<CalendarError> for Stop {
    fn from(error: CalendarError) -> Self {
        match error.refusal() {
            Some("CALENDAR_IMPORT_NOT_FOUND") => Self::Lost,
            Some(code) if code.starts_with("CALENDAR_") => Self::Refused(code.to_string()),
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

    fn refuse(&mut self, rank: usize, code: &str) {
        self.counts.refused += 1;
        self.issue(rank, code);
    }
}

/// Élément lu, prêt à chiffrer. L'arbre de la lecture n'est pas gardé : il pèse bien plus.
struct Item {
    rank: usize,
    meeting: bool,
    text: Vec<u8>,
    uid: String,
    component: &'static str,
    starts_at: CalendarDatetime,
    ends_at: CalendarDatetime,
    recurring: bool,
    alarm: bool,
    facts: ObjectFacts,
}

/// Éléments d'une transaction, et le premier du suivant.
struct Batch {
    items: Vec<Item>,
    refused: Vec<(usize, &'static str)>,
    next: usize,
}

impl CalendarImports {
    /// `store` : session système de l'hôte.
    pub fn new(store: CalendarStore, bodies: SealedTexts) -> Self {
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
        let scanned = blocking(move || CalendarFile::scan(file, &limits, MAX_ITEMS)).await?;
        let file = Arc::new(scanned.map_err(|error| {
            let code = match error {
                DavFormatError::TooLarge { .. } => "CALENDAR_IMPORT_TOO_LARGE",
                _ => "CALENDAR_IMPORT_UNREADABLE",
            };
            Stop::Refused(code.to_string())
        })?);
        progress.total = file.len();
        if file.methods().any(|method| MESSAGES.contains(&method)) {
            return Err(Stop::Refused("CALENDAR_IMPORT_METHOD".to_string()));
        }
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
            uid: item.uid.clone(),
            size: number(item.text.len()),
            meeting: item.meeting,
        });
        let params = ImportPlanParams {
            calendar: job.calendar.clone(),
            options: job.options,
            items: announced.collect(),
            person: job.person(),
        };
        let plan = self.store.import_plan(params).await;
        let plan = plan.map_err(CalendarError::from)?;
        let mut writes = Vec::new();
        for (item, planned) in items.into_iter().zip(plan.items) {
            if self.same(job, &item, &planned).await {
                progress.counts.unchanged += 1;
                continue;
            }
            match planned.action {
                ImportAction::Create => writes.push((item, new_object())),
                ImportAction::Replace => match planned.object {
                    Some(object) => writes.push((item, object)),
                    None => progress.refuse(item.rank, "CALENDAR_CHANGED"),
                },
                ImportAction::Skip => progress.counts.skipped += 1,
                ImportAction::Elsewhere => progress.counts.elsewhere += 1,
                ImportAction::Meeting => progress.refuse(item.rank, "CALENDAR_IMPORT_MEETING"),
            }
        }
        if writes.is_empty() {
            return Ok(None);
        }
        let ranks: Vec<usize> = writes.iter().map(|(item, _)| item.rank).collect();
        let params = ImportPutParams {
            calendar: job.calendar.clone(),
            options: job.options,
            items: self.seal(job, writes).await?,
            person: job.person(),
        };
        let written = self.store.object_put_many(params).await;
        let written = written.map_err(CalendarError::from)?;
        let mut stopped = None;
        for (rank, outcome) in ranks.into_iter().zip(written.outcomes) {
            match outcome.as_str() {
                "create" => progress.counts.created += 1,
                "replace" => progress.counts.replaced += 1,
                "skip" => progress.counts.skipped += 1,
                "elsewhere" => progress.counts.elsewhere += 1,
                code => {
                    progress.refuse(rank, code);
                    if ["CALENDAR_OBJECT_LIMIT", "CALENDAR_QUOTA_EXCEEDED"].contains(&code) {
                        stopped = Some(outcome);
                    }
                }
            }
        }
        Ok(stopped)
    }

    /// Vrai si l'agenda a déjà ce texte, à l'octet près.
    async fn same(&self, job: &ImportJob, item: &Item, planned: &ImportPlanned) -> bool {
        let (Some(object), Some(content), Some(key)) =
            (&planned.object, &planned.content, &planned.sealed_key)
        else {
            return false;
        };
        match self.bodies.open(&job.tenant, object, content, key).await {
            Ok(text) => text == item.text,
            // Illisible : traité comme un texte différent
            Err(error) => {
                tracing::warn!(object = %object.to_sql(), code = %error.code(), error = %error, "texte non comparé à celui d'un import");
                false
            }
        }
    }

    /// Chiffre les textes, plusieurs à la fois ; l'ordre est gardé.
    async fn seal(
        &self,
        job: &ImportJob,
        writes: Vec<(Item, CalendarRecordId)>,
    ) -> Result<Vec<ImportItem>, Stop> {
        let count = writes.len();
        let mut writes = writes.into_iter().enumerate();
        let mut sealing = JoinSet::new();
        let mut sealed: Vec<Option<ImportItem>> = (0..count).map(|_| None).collect();
        loop {
            while sealing.len() < SEALING {
                let Some((index, (item, object))) = writes.next() else {
                    break;
                };
                let (bodies, tenant) = (self.bodies.clone(), job.tenant.clone());
                sealing.spawn(async move {
                    let done = bodies.seal(&tenant, &object, &item.text).await;
                    done.map(|sealed| (index, item.sealed(&object, sealed)))
                });
            }
            let Some(done) = sealing.join_next().await else {
                break;
            };
            let done = done.map_err(|_| Stop::Broken(CalendarError::Interrupted))?;
            let (index, item) = done.map_err(CalendarError::from)?;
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
        noted.map_err(CalendarError::from)?;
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
    fn sealed(self, object: &CalendarRecordId, sealed: SealedText) -> ImportItem {
        ImportItem {
            object: object.to_sql(),
            size: number(self.text.len()),
            uid: self.uid,
            component: self.component.to_string(),
            starts_at: self.starts_at,
            ends_at: self.ends_at,
            recurring: self.recurring,
            alarm: self.alarm,
            facts: self.facts,
            meeting: self.meeting,
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
        }
    }
}

impl Batch {
    fn read(file: &CalendarFile, start: usize) -> Self {
        let mut batch = Self {
            items: Vec::new(),
            refused: Vec::new(),
            next: start,
        };
        let mut uids = HashSet::new();
        let mut bytes = 0;
        while batch.next < file.len() && batch.next - start < BATCH_ITEMS && bytes < BATCH_BYTES {
            let rank = batch.next + 1;
            match read(file, batch.next) {
                // Le même `UID` deux fois : le second attend de savoir ce qu'est devenu le premier
                Ok((_, text)) if !uids.insert(text.uid.clone()) => break,
                Ok((meeting, text)) => {
                    // Taille du texte rendu : l'en-tête et les fuseaux y sont recopiés
                    bytes += text.text.len();
                    batch.items.push(Item {
                        rank,
                        meeting,
                        text: text.text,
                        uid: text.uid,
                        component: text.component,
                        starts_at: text.starts_at,
                        ends_at: text.ends_at,
                        recurring: text.recurring,
                        alarm: text.alarm,
                        facts: text.facts,
                    });
                }
                Err(refused) => {
                    bytes += file.members(batch.next).map(<[u8]>::len).sum::<usize>();
                    batch.refused.push((rank, code(refused)));
                }
            }
            batch.next = rank;
        }
        batch
    }
}

fn code(refused: DavCondition) -> &'static str {
    match refused {
        DavCondition::MaxResourceSize => "CALENDAR_OBJECT_TOO_LARGE",
        DavCondition::SupportedCalendarComponent => "CALENDAR_COMPONENT_NOT_SUPPORTED",
        DavCondition::MaxAttendees => "CALENDAR_IMPORT_ATTENDEES",
        _ => "CALENDAR_IMPORT_ITEM_INVALID",
    }
}

/// Un élément prêt à ranger, et s'il a un organisateur.
fn read(file: &CalendarFile, index: usize) -> Result<(bool, CalendarText), DavCondition> {
    let limits = Limits::default();
    let refuse = |error| match error {
        DavFormatError::TooLarge { .. } => DavCondition::MaxResourceSize,
        _ => DavCondition::ValidCalendarData,
    };
    let text = file.object(index, &limits).map_err(refuse)?;
    let calendar = parse_calendar(text.as_bytes(), &limits).map_err(refuse)?;
    let calendar = calendar.value;
    let (meeting, mut edits) = quiet(&calendar);
    edits.extend(identified(file, index, &calendar).map_err(refuse)?);
    let text = match edits.is_empty() {
        true => text.into_bytes(),
        false => {
            let edited = calendar.apply(edits, &limits).map_err(refuse)?.value;
            edited.source().as_str().as_bytes().to_vec()
        }
    };
    drop(calendar);
    let text = CalendarText::parse(text)?;
    if text.uid.chars().count() > MAX_UID {
        return Err(DavCondition::ValidCalendarData);
    }
    Ok((meeting, text))
}

/// Retire Lyxal de l'envoi des invitations (`SCHEDULE-AGENT=NONE`, RFC 6638 §7.1) : une réunion
/// importée reste gérée ailleurs, et la modifier plus tard ne prévient personne.
fn quiet(calendar: &Calendar) -> (bool, Vec<Edit>) {
    let mut meeting = false;
    let mut edits = Vec::new();
    for (_, component) in calendar.top_level() {
        for name in [Property::Organizer, Property::Attendee] {
            for entry in component.entries_named(&name) {
                meeting |= name == Property::Organizer;
                let Some(line) = entry.line() else { continue };
                edits.push(Edit::set_param(line, Param::new("SCHEDULE-AGENT", "NONE")));
                if entry.param("SCHEDULE-FORCE-SEND").is_some() {
                    edits.push(Edit::remove_param(line, "SCHEDULE-FORCE-SEND"));
                }
            }
        }
    }
    (meeting, edits)
}

/// Donne un `UID` à un élément qui n'en a pas : tiré de son texte, le même à chaque remise.
fn identified(
    file: &CalendarFile,
    index: usize,
    calendar: &Calendar,
) -> Result<Vec<Edit>, DavFormatError> {
    let mut edits = Vec::new();
    for (_, component) in calendar.top_level() {
        if *component.kind() == ComponentKind::VTimeZone {
            continue;
        }
        let known = component.text(&Property::Uid);
        if known.is_some_and(|uid| !uid.trim().is_empty()) {
            continue;
        }
        let mut hasher = Blake3Hasher::new();
        for member in file.members(index) {
            hasher.update(member);
        }
        let empty = component.entries_named(&Property::Uid);
        edits.extend(empty.filter_map(|entry| entry.line()).map(Edit::remove));
        let uid = content_uid(hasher.finalize()).to_string();
        let line = Entry::new(Property::Uid, Value::Text(uid)).to_line()?;
        edits.push(Edit::insert_after(component.begin(), line));
    }
    Ok(edits)
}

/// UUID (version 8) d'une empreinte.
fn content_uid(hash: [u8; 32]) -> uuid::Uuid {
    let mut bytes = [0; 16];
    for (to, from) in bytes.iter_mut().zip(hash) {
        *to = from;
    }
    uuid::Builder::from_custom_bytes(bytes).into_uuid()
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, Stop> {
    let done = spawn_blocking(work).await;
    done.map_err(|_| Stop::Broken(CalendarError::Interrupted))
}

fn number(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// L'en-tête du fichier est recopié dans chaque élément : il compte dans la taille d'un lot.
    #[test]
    fn a_batch_is_bounded_by_the_texts_it_keeps() {
        let header = format!("X-NOTE:{}\r\n", "a".repeat(5_000)).repeat(100);
        let event = |rank| {
            format!("BEGIN:VEVENT\r\nUID:{rank}\r\nDTSTART:20260101T090000Z\r\nDTSTAMP:20260101T090000Z\r\nEND:VEVENT\r\n")
        };
        let events: String = (0..100).map(event).collect();
        let file = format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//T//T//FR\r\n{header}{events}END:VCALENDAR\r\n"
        );
        let file = CalendarFile::scan(file.into_bytes(), &Limits::import(), MAX_ITEMS).unwrap();
        let (mut next, mut read) = (0, 0);
        while next < file.len() {
            let batch = Batch::read(&file, next);
            let kept: usize = batch.items.iter().map(|item| item.text.len()).sum();
            assert!(
                kept < BATCH_BYTES + Limits::default().max_input_bytes,
                "{kept}"
            );
            assert!(batch.refused.is_empty());
            read += batch.items.len();
            next = batch.next;
        }
        assert_eq!(read, 100);
    }
}
