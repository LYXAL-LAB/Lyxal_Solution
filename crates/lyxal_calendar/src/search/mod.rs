// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans les événements qu'une personne lit, séries développées ou non (§5.11 de
//! `draft-ietf-jmap-calendars`). Les textes sont chiffrés : un événement est jugé sur ce qui est en
//! clair, et son texte n'est ouvert que si lui seul peut trancher. Au-delà des bornes, la recherche
//! est refusée : jamais une liste incomplète.

mod event;
mod filter;

use crate::{
    models::*,
    object::{datetime, timestamp},
    view::Reader,
    CalendarError, CalendarStore,
};
use event::{judge, Opened, Unjudged};
use filter::exact;
use jiff::Timestamp;
use lyxal_dav::{jscalendar::RecurrenceKey, tz::Zone, Address, Budget};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use std::{
    cmp::Ordering,
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc,
    },
};

pub use filter::{EventCondition, EventField, EventFilter};
pub use lyxal_dav::query::Words;

/// Fenêtre développée la plus longue, en jours.
pub const MAX_EXPANDED_DAYS: i64 = 366;
/// Changements d'heure compris.
const MAX_EXPANDED_SECONDS: i64 = MAX_EXPANDED_DAYS * 86_400 + 3 * 3_600;
/// `UID` le plus long que range la base.
const MAX_UID: usize = 1_024;

/// Événements et octets de texte d'un appel à la base.
const PAGE: i64 = 5_000;
const TEXTS: usize = 500;
const TEXT_BYTES: i64 = 4 * 1024 * 1024;

/// Bornes d'une recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchLimits {
    /// Événements parcourus.
    pub scanned: usize,
    /// Textes ouverts.
    pub opened: usize,
    /// Octets de ces textes.
    pub bytes: i64,
    /// Réponses d'une recherche développée ; 3 000 au plus pour une série.
    pub occurrences: u32,
    /// Unités de travail du calcul des dates ([`Budget`]).
    pub work: u64,
}

impl Default for SearchLimits {
    fn default() -> Self {
        Self {
            scanned: 50_000,
            opened: 5_000,
            bytes: 32 * 1024 * 1024,
            occurrences: 20_000,
            work: 20_000_000,
        }
    }
}

/// Recherche demandée.
#[derive(Debug, Clone)]
pub struct EventSearch {
    /// Personne qui cherche ; l'appelant a contrôlé qui elle est.
    pub identity: CalendarRecordId,
    /// Son organisation.
    pub tenant: CalendarRecordId,
    /// Agendas qu'elle lit, 1 000 au plus.
    pub calendars: Vec<CalendarRecordId>,
    /// Filtre.
    pub filter: EventFilter,
    /// Tris, du premier au dernier ; à égalité, par identifiant.
    pub sort: Vec<EventSort>,
    /// Une réponse par occurrence. Le filtre exige alors [`EventCondition::After`] et
    /// [`EventCondition::Before`].
    pub expand: bool,
    /// Fuseau des événements qui n'en ont pas.
    pub zone: Zone,
}

impl EventSearch {
    fn person(&self) -> PersonRef {
        PersonRef {
            identity: self.identity.to_sql(),
            tenant: self.tenant.to_sql(),
        }
    }

    fn sorts_by_start(&self) -> bool {
        self.sort.iter().any(|one| one.by == EventOrder::Start)
    }

    fn reads_words(&self) -> bool {
        let is_word = |one: &EventCondition| matches!(one, EventCondition::Matches(..));
        self.filter.contains(&is_word)
    }

    fn after(&self) -> Option<Timestamp> {
        self.filter.required(&|condition| match condition {
            EventCondition::After(at) => Some(*at),
            _ => None,
        })
    }

    fn before(&self) -> Option<Timestamp> {
        self.filter.required(&|condition| match condition {
            EventCondition::Before(at) => Some(*at),
            _ => None,
        })
    }

    fn window(&self) -> Option<(Timestamp, Timestamp)> {
        Some((self.after()?, self.before()?))
    }
}

/// Tri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventSort {
    /// Ce qui est comparé.
    pub by: EventOrder,
    /// Du plus grand au plus petit.
    pub descending: bool,
}

/// Ce qu'un tri compare (§5.11.2). Un événement sans cette valeur vient avant les autres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventOrder {
    /// Identifiant.
    Id,
    /// `uid`.
    Uid,
    /// Instant du début.
    Start,
    /// `created`.
    Created,
    /// `updated`.
    Updated,
}

/// Événement trouvé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventHit {
    /// Fiche.
    pub object: CalendarRecordId,
    /// Date d'origine d'une occurrence, ou d'une date reçue sans sa série.
    pub instance: Option<RecurrenceKey>,
}

/// Borne qui arrête une recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SearchLimit {
    /// Plus de [`SearchLimits::scanned`] événements.
    #[error("trop d'événements à parcourir")]
    Scanned,
    /// Plus de [`SearchLimits::opened`] textes à ouvrir.
    #[error("trop de textes à ouvrir")]
    Opened,
    /// Plus de [`SearchLimits::bytes`] octets à ouvrir.
    #[error("trop d'octets à ouvrir")]
    Bytes,
    /// Plus de [`SearchLimits::occurrences`] occurrences, ou trop de calcul.
    #[error("trop d'occurrences à calculer")]
    Occurrences,
}

/// Recherche sans réponse.
#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    /// Trop large : à dire au client.
    #[error(transparent)]
    TooWide(#[from] SearchLimit),
    /// Développer sans début ou sans fin.
    #[error("fenêtre à développer sans début ou sans fin")]
    Unbounded,
    /// Fenêtre à développer de plus de [`MAX_EXPANDED_DAYS`] jours.
    #[error("fenêtre à développer trop longue")]
    TooLong,
    /// Refus de la base ou panne.
    #[error(transparent)]
    Failed(#[from] CalendarError),
}

/// Comptes d'un nœud, sans rien de ce qui est cherché.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchCounts {
    /// Recherches abouties.
    pub done: u64,
    /// Textes ouverts.
    pub opened: u64,
    /// Textes qui ne se lisent pas en JSCalendar, comptés comme non trouvés.
    pub unreadable: u64,
    /// Refus par [`SearchLimit::Scanned`].
    pub refused_scanned: u64,
    /// Refus par [`SearchLimit::Opened`].
    pub refused_opened: u64,
    /// Refus par [`SearchLimit::Bytes`].
    pub refused_bytes: u64,
    /// Refus par [`SearchLimit::Occurrences`].
    pub refused_occurrences: u64,
}

#[derive(Default)]
struct Counters {
    done: AtomicU64,
    opened: AtomicU64,
    unreadable: AtomicU64,
    scanned: AtomicU64,
    texts: AtomicU64,
    bytes: AtomicU64,
    occurrences: AtomicU64,
}

/// Recherche, sur la session système : la base juge le droit de la personne sur chaque agenda.
#[derive(Clone)]
pub struct CalendarSearch {
    store: CalendarStore,
    bodies: SealedTexts,
    limits: SearchLimits,
    counters: Arc<Counters>,
}

/// Par identifiant, événements que ce qui est en clair n'écarte pas ; faux : au texte de trancher.
type Kept = HashMap<String, (EventRow, bool)>;

/// Réponse, et ce qui sert à la trier.
struct Hit {
    id: String,
    uid: String,
    created: Option<CalendarDatetime>,
    updated: Option<CalendarDatetime>,
    start: Option<Timestamp>,
    found: EventHit,
}

impl Hit {
    fn new(row: &EventRow, instance: Option<RecurrenceKey>, start: Option<Timestamp>) -> Self {
        Self {
            id: row.id.to_sql(),
            uid: row.uid.clone(),
            created: row.event_created,
            updated: row.event_updated,
            start,
            found: EventHit {
                object: row.id.clone(),
                instance,
            },
        }
    }

    fn compared(&self, other: &Self, by: EventOrder) -> Ordering {
        match by {
            EventOrder::Id => self.id.cmp(&other.id),
            EventOrder::Uid => self.uid.cmp(&other.uid),
            EventOrder::Start => self.start.cmp(&other.start),
            EventOrder::Created => self.created.cmp(&other.created),
            EventOrder::Updated => self.updated.cmp(&other.updated),
        }
    }
}

impl CalendarSearch {
    /// `store` : session système de l'hôte.
    pub fn new(store: CalendarStore, bodies: SealedTexts) -> Self {
        Self {
            store,
            bodies,
            limits: SearchLimits::default(),
            counters: Arc::default(),
        }
    }

    /// Avec d'autres bornes.
    pub fn with_limits(self, limits: SearchLimits) -> Self {
        Self { limits, ..self }
    }

    /// Comptes depuis le démarrage.
    pub fn counts(&self) -> SearchCounts {
        let counters = &self.counters;
        SearchCounts {
            done: counters.done.load(Relaxed),
            opened: counters.opened.load(Relaxed),
            unreadable: counters.unreadable.load(Relaxed),
            refused_scanned: counters.scanned.load(Relaxed),
            refused_opened: counters.texts.load(Relaxed),
            refused_bytes: counters.bytes.load(Relaxed),
            refused_occurrences: counters.occurrences.load(Relaxed),
        }
    }

    /// Événements trouvés, triés. `CALENDAR_NOT_FOUND` : la personne ne lit pas l'un des agendas.
    pub async fn run(&self, search: EventSearch) -> Result<Vec<EventHit>, SearchError> {
        let found = self.find(search).await;
        let counter = match &found {
            Ok(_) => &self.counters.done,
            Err(SearchError::TooWide(limit)) => match limit {
                SearchLimit::Scanned => &self.counters.scanned,
                SearchLimit::Opened => &self.counters.texts,
                SearchLimit::Bytes => &self.counters.bytes,
                SearchLimit::Occurrences => &self.counters.occurrences,
            },
            Err(_) => return found,
        };
        counter.fetch_add(1, Relaxed);
        found
    }

    async fn find(&self, search: EventSearch) -> Result<Vec<EventHit>, SearchError> {
        if search.expand {
            let (after, before) = search.window().ok_or(SearchError::Unbounded)?;
            if before.as_second().saturating_sub(after.as_second()) > MAX_EXPANDED_SECONDS {
                return Err(SearchError::TooLong);
            }
        }
        let search = Arc::new(search);
        let kept = self.scan(&search).await?;
        let (mut hits, mut unsure) = (Vec::new(), Vec::new());
        for (row, is_found) in kept.into_values() {
            if is_found {
                hits.extend(clear(&row));
            } else {
                unsure.push(row);
            }
        }
        let bytes = unsure.iter().map(|row| row.size);
        if bytes.fold(0, i64::saturating_add) > self.limits.bytes {
            return Err(SearchLimit::Bytes.into());
        }
        hits.extend(self.open(&search, unsure).await?);
        let most = usize::try_from(self.limits.occurrences).unwrap_or(usize::MAX);
        if search.expand && hits.len() > most {
            return Err(SearchLimit::Occurrences.into());
        }
        Ok(blocking(move || sorted(hits, &search.sort)).await?)
    }

    /// Événements des agendas que ce qui est en clair n'écarte pas.
    async fn scan(&self, search: &Arc<EventSearch>) -> Result<Kept, SearchError> {
        let filter = &search.filter;
        let mut calendars = search.calendars.clone();
        let one = filter.required(&|condition| match condition {
            EventCondition::Calendar(calendar) => Some(calendar),
            _ => None,
        });
        if let Some(one) = one {
            calendars.retain(|calendar| calendar == one);
        }
        let uid = filter.required(&|condition| match condition {
            EventCondition::Uid(uid) => Some(uid.clone()),
            _ => None,
        });
        let mut kept = Kept::new();
        // Aucun agenda, ou un `uid` que rien ne porte : la base n'en range ni de vide, ni d'aussi long
        let is_possible = |uid: &String| (1..=MAX_UID).contains(&uid.chars().count());
        if calendars.is_empty() || !uid.as_ref().is_none_or(is_possible) {
            return Ok(kept);
        }
        let mut params = ObjectScanParams {
            calendars,
            from: search.after().and_then(datetime),
            until: search.before().and_then(datetime),
            uid,
            after: None,
            limit: Some(PAGE),
            person: Some(search.person()),
        };
        let mut scanned = 0;
        loop {
            let page = self.store.object_scan(params.clone()).await;
            let page = page.map_err(CalendarError::from)?;
            scanned += page.items.len();
            if scanned > self.limits.scanned {
                return Err(SearchLimit::Scanned.into());
            }
            let search = search.clone();
            kept = blocking(move || {
                let by_start = search.sorts_by_start();
                for row in page.items {
                    // Modifié entre deux pages, un événement revient : le dernier lu vaut
                    let id = row.id.to_sql();
                    match search.filter.judge(&mut |one| one.judge(&row)) {
                        Some(false) => kept.remove(&id),
                        answer => {
                            // Le texte seul dit aussi le début, s'il faut trier dessus
                            let ready = !by_start || exact(&row).is_some();
                            kept.insert(id, (row, answer.is_some() && ready))
                        }
                    };
                }
                kept
            })
            .await?;
            if kept.values().filter(|(_, found)| !found).count() > self.limits.opened {
                return Err(SearchLimit::Opened.into());
            }
            params.after = page.next;
            if params.after.is_none() {
                return Ok(kept);
            }
        }
    }

    /// Ceux dont le texte remplit le filtre.
    async fn open(
        &self,
        search: &Arc<EventSearch>,
        mut rest: Vec<EventRow>,
    ) -> Result<Vec<Hit>, SearchError> {
        let mut hits = Vec::new();
        // Sans développer, une série ne rend qu'une date par question
        let occurrences = match search.expand {
            true => self.limits.occurrences,
            false => u32::MAX,
        };
        let mut budget = Budget::new(self.limits.work, occurrences);
        let (mut own, mut bytes) = (None, 0_usize);
        let most = usize::try_from(self.limits.bytes).unwrap_or(usize::MAX);
        while !rest.is_empty() {
            let asked = rest.iter().take(TEXTS).map(|row| row.id.clone());
            let params = EventFindParams {
                objects: asked.collect(),
                content: true,
                max_bytes: Some(TEXT_BYTES),
                person: Some(search.person()),
            };
            let page = self.store.object_find(params).await;
            let page = page.map_err(CalendarError::from)?;
            let read = page.items.into_iter().filter(|one| one.too_long.is_none());
            let read: Vec<_> = read.collect();
            // Un événement tient dans un appel : ne rien lire est une panne, pas une fin
            if read.is_empty() {
                return Err(CalendarError::Interrupted.into());
            }
            let is_shared = |one: &FoundCalendar| one.level != AccessLevel::Owner;
            if own.is_none() && page.calendars.iter().any(is_shared) {
                own = Some(self.addresses(search).await?);
            }
            let readers = readers(page.calendars, own.as_deref().unwrap_or_default());
            let next = rest.split_off(read.len().min(rest.len()));
            let mut opened = Vec::with_capacity(read.len());
            for (row, one) in std::mem::replace(&mut rest, next).into_iter().zip(read) {
                // Supprimé, fermé ou devenu secret depuis : il n'est plus à trouver
                let (Some(content), Some(key)) = (one.content, one.sealed_key) else {
                    continue;
                };
                let calendar = one.collection.map(|calendar| calendar.to_sql());
                let Some(reader) = calendar.and_then(|calendar| readers.get(&calendar)) else {
                    continue;
                };
                let text = self.bodies.open(&search.tenant, &row.id, &content, &key);
                let text = text.await.map_err(CalendarError::from)?;
                let personal = match one.personal {
                    Some(own) => {
                        let (content, key) = (&own.content, &own.sealed_key);
                        let opened = self.bodies.open(&search.tenant, &own.id, content, key);
                        Some(opened.await.map_err(CalendarError::from)?)
                    }
                    None => None,
                };
                bytes += text.len() + personal.as_ref().map_or(0, Vec::len);
                if bytes > most {
                    return Err(SearchLimit::Bytes.into());
                }
                opened.push(Opened {
                    row,
                    text,
                    personal,
                    reader: reader.clone(),
                });
            }
            let count = u64::try_from(opened.len()).unwrap_or(u64::MAX);
            self.counters.opened.fetch_add(count, Relaxed);
            let search = search.clone();
            let judged = blocking(move || judge_all(&opened, &search, budget)).await?;
            let (found, unreadable, left) = judged.ok_or(SearchLimit::Occurrences)?;
            self.counters.unreadable.fetch_add(unreadable, Relaxed);
            hits.extend(found);
            budget = left;
        }
        Ok(hits)
    }

    /// Adresses de la personne qui cherche.
    async fn addresses(&self, search: &EventSearch) -> Result<Vec<Address>, CalendarError> {
        let params = ScheduleContextParams {
            person: search.person(),
            calendar: None,
        };
        let found = self.store.schedule_context(params).await?;
        Ok(addresses(&found.addresses))
    }
}

/// Qui lit chaque agenda.
fn readers(calendars: Vec<FoundCalendar>, own: &[Address]) -> HashMap<String, Arc<Reader>> {
    let readers = calendars.into_iter().map(|one| {
        let reader = Reader {
            level: one.level,
            own: own.to_vec(),
            owner: addresses(&one.addresses),
        };
        (one.id.to_sql(), Arc::new(reader))
    });
    readers.collect()
}

fn addresses(texts: &[String]) -> Vec<Address> {
    texts.iter().filter_map(|text| Address::new(text)).collect()
}

/// Travail hors de la boucle asynchrone.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, CalendarError> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|_| CalendarError::Interrupted)
}

/// Réponses d'un événement trouvé sans son texte.
fn clear(row: &EventRow) -> Vec<Hit> {
    let start = row.exact.as_deref().and_then(<[_]>::first);
    let start = start.and_then(timestamp);
    match &row.instances {
        None => vec![Hit::new(row, None, start)],
        Some(instances) => {
            let keys = instances.iter().filter_map(|one| one.parse().ok());
            keys.map(|key| Hit::new(row, Some(key), start)).collect()
        }
    }
}

/// Réponses, textes illisibles et budget restant ; `None` : trop de dates.
fn judge_all(
    opened: &[Opened],
    search: &EventSearch,
    mut budget: Budget,
) -> Option<(Vec<Hit>, u64, Budget)> {
    let (mut hits, mut unreadable) = (Vec::new(), 0);
    for one in opened {
        match judge(one, search, &mut budget) {
            Ok(found) => hits.extend(found),
            Err(Unjudged::Unreadable) => unreadable += 1,
            Err(Unjudged::TooMany) => return None,
        }
    }
    Some((hits, unreadable, budget))
}

fn sorted(mut hits: Vec<Hit>, sort: &[EventSort]) -> Vec<EventHit> {
    hits.sort_unstable_by(|one, other| {
        let mut orders = sort.iter().map(|sort| {
            let order = one.compared(other, sort.by);
            if sort.descending {
                order.reverse()
            } else {
                order
            }
        });
        let first = orders.find(|order| *order != Ordering::Equal);
        first.unwrap_or_else(|| {
            let ids = (&one.id, one.found.instance);
            ids.cmp(&(&other.id, other.found.instance))
        })
    });
    hits.into_iter().map(|hit| hit.found).collect()
}
