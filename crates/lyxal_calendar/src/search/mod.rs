// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans les événements qu'une personne lit, séries développées ou non (§5.11 de
//! `draft-ietf-jmap-calendars`). Les textes sont chiffrés : un événement est jugé sur ce qui est en
//! clair, et son texte n'est ouvert que si lui seul peut trancher. Au-delà des bornes, la recherche
//! est refusée : jamais une liste incomplète.

mod event;
mod filter;
mod memory;

use crate::{
    models::*, object::datetime, schedule::addresses, view::Reader, CalendarError, CalendarStore,
};
use event::{judge, Opened, Unjudged};
use filter::exact;
use jiff::Timestamp;
use lyxal_dav::{jscalendar::RecurrenceKey, tz::Zone, Address, Budget};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use memory::{name, sort_key, Hit, Kept};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc,
    },
};

pub use filter::{EventCondition, EventField, EventFilter};
pub use lyxal_dav::query::Words;
pub use memory::{Room, FIXED_BYTES};

/// Fenêtre développée la plus longue, en jours.
pub const MAX_EXPANDED_DAYS: i64 = 366;
/// Changements d'heure compris.
const MAX_EXPANDED_SECONDS: i64 = MAX_EXPANDED_DAYS * 86_400 + 3 * 3_600;
/// `UID` le plus long que range la base.
const MAX_UID: usize = 1_024;

/// Événements et octets de texte d'un appel à la base.
const PAGE: i64 = 5_000;
/// Octets en clair d'un appel, borne de la base.
const PAGE_BYTES: i64 = 2 * 1024 * 1024;
/// Événements jugés ensemble : ce qui en est gardé est réservé avant les suivants.
const JUDGED: usize = 500;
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
    /// Tris, du premier au dernier ; à égalité, par identifiant. Ce qui est déjà trié ne l'est plus :
    /// seul le premier de chaque sorte compte.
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
    /// [`Room`] ne donne pas tant de place à une recherche.
    #[error("plus de place en mémoire pour ce qui est trouvé")]
    NoRoom,
    /// Le nœud n'a plus de place pour l'instant.
    #[error("plus de place en mémoire sur le nœud")]
    Busy,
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
    /// Refus faute de place en mémoire.
    pub refused_memory: u64,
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
    memory: AtomicU64,
}

/// Recherche, sur la session système : la base juge le droit de la personne sur chaque agenda.
#[derive(Clone)]
pub struct CalendarSearch {
    store: CalendarStore,
    bodies: SealedTexts,
    limits: SearchLimits,
    counters: Arc<Counters>,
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
            refused_memory: counters.memory.load(Relaxed),
        }
    }

    /// Événements trouvés, triés. `CALENDAR_NOT_FOUND` : la personne ne lit pas l'un des agendas.
    ///
    /// Toute la mémoire employée est demandée à `room` avant d'être prise : [`FIXED_BYTES`], ce qui
    /// est gardé de chaque page, et la lecture du plus gros texte ouvert. L'appelant la rend quand il
    /// a fini du résultat.
    ///
    /// Abandonnée, la recherche s'arrête après le calcul en cours, qui garde toute sa place jusque-là :
    /// 4 Mio de textes, ou le reste de [`SearchLimits::work`].
    pub async fn run<R: Room>(
        &self,
        mut search: EventSearch,
        room: &mut R,
    ) -> Result<Vec<EventHit>, SearchError> {
        let mut seen = Vec::new();
        search.sort.retain(|sort| {
            let is_new = !seen.contains(&sort.by);
            seen.push(sort.by);
            is_new
        });
        let found = self.find(search, room).await;
        let counter = match &found {
            Ok(_) => &self.counters.done,
            Err(SearchError::TooWide(limit)) => match limit {
                SearchLimit::Scanned => &self.counters.scanned,
                SearchLimit::Opened => &self.counters.texts,
                SearchLimit::Bytes => &self.counters.bytes,
                SearchLimit::Occurrences => &self.counters.occurrences,
            },
            Err(SearchError::NoRoom | SearchError::Busy) => &self.counters.memory,
            Err(_) => return found,
        };
        counter.fetch_add(1, Relaxed);
        found
    }

    async fn find<R: Room>(
        &self,
        search: EventSearch,
        room: &mut R,
    ) -> Result<Vec<EventHit>, SearchError> {
        if search.expand {
            let (after, before) = search.window().ok_or(SearchError::Unbounded)?;
            if before.as_second().saturating_sub(after.as_second()) > MAX_EXPANDED_SECONDS {
                return Err(SearchError::TooLong);
            }
        }
        room.take(FIXED_BYTES)?;
        let search = Arc::new(search);
        let kept = self.scan(&search, room).await?;
        let (mut hits, mut unsure) = (Vec::with_capacity(kept.len()), Vec::new());
        for one in kept.into_values() {
            match one {
                Kept::Found(found) => hits.extend(found),
                Kept::Unsure(row) => unsure.push(*row),
            }
        }
        let bytes = unsure.iter().map(|row| row.size);
        if bytes.fold(0, i64::saturating_add) > self.limits.bytes {
            return Err(SearchLimit::Bytes.into());
        }
        hits.extend(self.open(&search, unsure, room).await?);
        let most = usize::try_from(self.limits.occurrences).unwrap_or(usize::MAX);
        if search.expand && hits.len() > most {
            return Err(SearchLimit::Occurrences.into());
        }
        Ok(blocking(room, move || {
            hits.sort_unstable();
            let hits = hits.into_iter().map(|hit| EventHit {
                object: CalendarRecordId::new("calendar_object", hit.id),
                instance: hit.instance,
            });
            hits.collect()
        })
        .await?)
    }

    /// Événements des agendas que ce qui est en clair n'écarte pas.
    async fn scan<R: Room>(
        &self,
        search: &Arc<EventSearch>,
        room: &mut R,
    ) -> Result<BTreeMap<String, Kept>, SearchError> {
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
        let mut kept = BTreeMap::new();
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
            max_bytes: Some(PAGE_BYTES),
            person: Some(search.person()),
        };
        let (mut scanned, mut unsure) = (0, 0);
        loop {
            let page = self.store.object_scan(params.clone()).await;
            let page = page.map_err(CalendarError::from)?;
            scanned += page.items.len();
            if scanned > self.limits.scanned {
                return Err(SearchLimit::Scanned.into());
            }
            let mut rest = page.items;
            while !rest.is_empty() {
                let next = rest.split_off(rest.len().min(JUDGED));
                let rows = std::mem::replace(&mut rest, next);
                let search = search.clone();
                let judged = blocking(room, move || {
                    let judged = rows.into_iter().map(|row| clear(row, &search));
                    judged.collect::<Result<Vec<_>, CalendarError>>()
                });
                let judged = judged.await??;
                let held = judged.iter().filter_map(|(_, one)| one.as_ref());
                room.take(held.map(Kept::bytes).sum())?;
                for (id, one) in judged {
                    // Modifié entre deux pages, un événement revient : le dernier lu vaut
                    unsure += usize::from(matches!(one, Some(Kept::Unsure(_))));
                    let before = match one {
                        Some(one) => kept.insert(id, one),
                        None => kept.remove(&id),
                    };
                    unsure -= usize::from(matches!(before, Some(Kept::Unsure(_))));
                }
                if unsure > self.limits.opened {
                    return Err(SearchLimit::Opened.into());
                }
            }
            params.after = page.next;
            if params.after.is_none() {
                return Ok(kept);
            }
        }
    }

    /// Ceux dont le texte remplit le filtre.
    async fn open<R: Room>(
        &self,
        search: &Arc<EventSearch>,
        mut rest: Vec<EventRow>,
        room: &mut R,
    ) -> Result<Vec<Hit>, SearchError> {
        let mut hits = Vec::new();
        // Sans développer, une série ne rend qu'une date par question
        let occurrences = match search.expand {
            true => self.limits.occurrences,
            false => u32::MAX,
        };
        let mut budget = Budget::new(self.limits.work, occurrences);
        let (mut own, mut bytes, mut reading) = (None, 0_usize, 0);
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
            let mine = own.clone().unwrap_or_default();
            let readers = readers(page.calendars, &mine);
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
            // Les textes sont lus l'un après l'autre : la place du plus gros suffit
            let heaviest = opened.iter().map(Opened::weight).max().unwrap_or_default();
            room.take(heaviest.saturating_sub(reading))?;
            reading = reading.max(heaviest);
            let count = u64::try_from(opened.len()).unwrap_or(u64::MAX);
            self.counters.opened.fetch_add(count, Relaxed);
            let search = search.clone();
            let judged = blocking(room, move || judge_all(&opened, &search, budget)).await?;
            let (found, unreadable, left) = judged.ok_or(SearchLimit::Occurrences)?;
            self.counters.unreadable.fetch_add(unreadable, Relaxed);
            room.take(found.iter().map(Hit::bytes).sum())?;
            hits.extend(found);
            budget = left;
        }
        Ok(hits)
    }

    /// Adresses de la personne qui cherche.
    async fn addresses(&self, search: &EventSearch) -> Result<Arc<[Address]>, CalendarError> {
        let params = ScheduleContextParams {
            person: search.person(),
            calendar: None,
        };
        let found = self.store.schedule_context(params).await?;
        Ok(addresses(&found.addresses).into())
    }
}

/// Qui lit chaque agenda.
fn readers(calendars: Vec<FoundCalendar>, own: &Arc<[Address]>) -> HashMap<String, Arc<Reader>> {
    let readers = calendars.into_iter().map(|one| {
        let reader = Reader {
            level: one.level,
            own: own.clone(),
            owner: addresses(&one.addresses).into(),
        };
        (one.id.to_sql(), Arc::new(reader))
    });
    readers.collect()
}

/// Travail hors de la boucle asynchrone. Il emporte toute la place de la recherche, et la rend avec son
/// résultat ; si personne ne l'attend plus, une fois ce résultat libéré.
async fn blocking<R: Room, T: Send + 'static>(
    room: &mut R,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, CalendarError> {
    let held = room.hand_over();
    let done = tokio::task::spawn_blocking(move || (work(), held)).await;
    let (done, held) = done.map_err(|_| CalendarError::Interrupted)?;
    room.take_back(held);
    Ok(done)
}

/// Événement jugé sur ce qui est en clair, et son identifiant ; `None` : écarté.
fn clear(row: EventRow, search: &EventSearch) -> Result<(String, Option<Kept>), CalendarError> {
    let id = name(&row)?;
    let answer = search.filter.judge(&mut |one| one.judge(&row));
    if answer == Some(false) {
        return Ok((id, None));
    }
    let start = exact(&row).map(|(start, _)| start);
    // Le texte seul dit aussi le début, s'il faut trier dessus
    if answer.is_none() || (start.is_none() && search.sorts_by_start()) {
        return Ok((id, Some(Kept::Unsure(Box::new(row)))));
    }
    let hit = |instance| Hit {
        key: sort_key(&row, start, &search.sort),
        id: id.clone(),
        instance,
    };
    let hits = match &row.instances {
        None => vec![hit(None)],
        Some(instances) => {
            let keys = instances.iter().filter_map(|one| one.parse().ok());
            keys.map(|key| hit(Some(key))).collect()
        }
    };
    Ok((id, Some(Kept::Found(hits))))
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
