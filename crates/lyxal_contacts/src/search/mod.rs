// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans les fiches qu'une personne lit. Les textes sont chiffrés : une fiche est jugée sur
//! ce qui est en clair, et son texte n'est ouvert que si lui seul peut trancher. Au-delà des bornes,
//! la recherche est refusée : jamais une liste incomplète.

mod filter;
mod memory;

use crate::{models::*, ContactsError, ContactsStore};
use filter::Object;
use lyxal_dav::{jscontact::CardView, json::ReadOptions, vcard::parse_vcards, Limits};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc,
    },
};
use surrealdb::types::RecordIdKey;

pub use filter::{CardCondition, CardField, CardFilter};
pub use lyxal_dav::query::Words;
use memory::{sort_key, weight, FOUND_BYTES};
pub use memory::{Room, FIXED_BYTES};

/// Bornes d'une recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchLimits {
    /// Fiches parcourues.
    pub scanned: usize,
    /// Textes ouverts.
    pub opened: usize,
    /// Octets de ces textes.
    pub bytes: i64,
}

impl Default for SearchLimits {
    fn default() -> Self {
        Self {
            scanned: 50_000,
            opened: 5_000,
            bytes: 32 * 1024 * 1024,
        }
    }
}

/// Fiches et octets de texte d'un appel à la base.
const PAGE: i64 = 5_000;
/// Octets en clair d'un appel, borne de la base.
const PAGE_BYTES: i64 = 2 * 1024 * 1024;
/// Fiches jugées ensemble : ce qui en est gardé est réservé avant les suivantes.
const JUDGED: usize = 500;
const TEXTS: usize = 500;
const TEXT_BYTES: i64 = 4 * 1024 * 1024;

/// Recherche demandée.
#[derive(Debug, Clone)]
pub struct CardSearch {
    /// Personne qui cherche ; l'appelant a contrôlé qui elle est.
    pub identity: ContactsRecordId,
    /// Son organisation.
    pub tenant: ContactsRecordId,
    /// Carnets qu'elle lit, 1 000 au plus.
    pub books: Vec<ContactsRecordId>,
    /// Filtre.
    pub filter: CardFilter,
    /// Tris, du premier au dernier ; à égalité, par identifiant. Ce qui est déjà trié ne l'est plus :
    /// seul le premier de chaque sorte compte.
    pub sort: Vec<CardSort>,
}

impl CardSearch {
    fn person(&self) -> PersonRef {
        PersonRef {
            identity: self.identity.to_sql(),
            tenant: self.tenant.to_sql(),
        }
    }
}

/// Tri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardSort {
    /// Ce qui est comparé.
    pub by: CardOrder,
    /// Du plus grand au plus petit.
    pub descending: bool,
}

/// Ce qu'un tri compare (RFC 9610 §3.3.2). Une fiche sans cette valeur vient avant les autres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardOrder {
    /// `created`.
    Created,
    /// `updated`.
    Updated,
    /// Prénom, sans casse ni accents.
    Given,
    /// Nom, de même.
    Surname,
}

/// Borne qui arrête une recherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SearchLimit {
    /// Plus de [`SearchLimits::scanned`] fiches.
    #[error("trop de fiches à parcourir")]
    Scanned,
    /// Plus de [`SearchLimits::opened`] textes à ouvrir.
    #[error("trop de textes à ouvrir")]
    Opened,
    /// Plus de [`SearchLimits::bytes`] octets à ouvrir.
    #[error("trop d'octets à ouvrir")]
    Bytes,
}

/// Recherche sans réponse.
#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    /// Trop large : à dire au client.
    #[error(transparent)]
    TooWide(#[from] SearchLimit),
    /// [`Room`] ne donne pas tant de place à une recherche.
    #[error("plus de place en mémoire pour ce qui est trouvé")]
    NoRoom,
    /// Le nœud n'a plus de place pour l'instant.
    #[error("plus de place en mémoire sur le nœud")]
    Busy,
    /// Refus de la base ou panne.
    #[error(transparent)]
    Failed(#[from] ContactsError),
}

/// Comptes d'un nœud, sans rien de ce qui est cherché.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchCounts {
    /// Recherches abouties.
    pub done: u64,
    /// Textes ouverts.
    pub opened: u64,
    /// Textes qui ne se lisent pas en JSContact, comptés comme non trouvés.
    pub unreadable: u64,
    /// Refus par [`SearchLimit::Scanned`].
    pub refused_scanned: u64,
    /// Refus par [`SearchLimit::Opened`].
    pub refused_opened: u64,
    /// Refus par [`SearchLimit::Bytes`].
    pub refused_bytes: u64,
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
    memory: AtomicU64,
}

/// Recherche, sur la session système : la base juge le droit de la personne sur chaque carnet.
#[derive(Clone)]
pub struct ContactsSearch {
    store: ContactsStore,
    bodies: SealedTexts,
    limits: SearchLimits,
    counters: Arc<Counters>,
}

/// Par identifiant, sans sa table, fiches que ce qui est en clair n'écarte pas.
type Kept = BTreeMap<String, Judged>;

enum Judged {
    /// Trouvée : seule sa clé de tri est gardée.
    Found(Box<[u8]>),
    /// Au texte de trancher.
    Unsure(Box<LightCard>),
}

impl Judged {
    /// Octets à réserver pour la garder.
    fn bytes(&self) -> u64 {
        FOUND_BYTES
            + match self {
                Self::Found(key) => key.len() as u64,
                Self::Unsure(card) => weight(card),
            }
    }
}

/// Clé de tri d'une fiche trouvée et son identifiant.
type Found = (Box<[u8]>, String);

/// Texte à juger.
struct Opened {
    card: LightCard,
    text: Vec<u8>,
}

impl ContactsSearch {
    /// `store` : session système de l'hôte.
    pub fn new(store: ContactsStore, bodies: SealedTexts) -> Self {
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
            refused_memory: counters.memory.load(Relaxed),
        }
    }

    /// Fiches trouvées, triées. `CONTACTS_NOT_FOUND` : la personne ne lit pas l'un des carnets.
    ///
    /// Toute la mémoire employée est demandée à `room` avant d'être prise : [`FIXED_BYTES`], puis ce
    /// qui est gardé de chaque page. L'appelant la rend quand il a fini du résultat.
    ///
    /// Abandonnée, la recherche s'arrête après le calcul en cours, qui garde toute sa place jusque-là :
    /// 4 Mio de textes au plus.
    pub async fn run<R: Room>(
        &self,
        mut search: CardSearch,
        room: &mut R,
    ) -> Result<Vec<ContactsRecordId>, SearchError> {
        let mut seen = Vec::new();
        search.sort.retain(|sort| {
            let is_new = !seen.contains(&sort.by);
            seen.push(sort.by);
            is_new
        });
        let found = self.find(search, room).await;
        let counter = match &found {
            Ok(_) => &self.counters.done,
            Err(SearchError::TooWide(SearchLimit::Scanned)) => &self.counters.scanned,
            Err(SearchError::TooWide(SearchLimit::Opened)) => &self.counters.texts,
            Err(SearchError::TooWide(SearchLimit::Bytes)) => &self.counters.bytes,
            Err(SearchError::NoRoom | SearchError::Busy) => &self.counters.memory,
            Err(SearchError::Failed(_)) => return found,
        };
        counter.fetch_add(1, Relaxed);
        found
    }

    async fn find<R: Room>(
        &self,
        search: CardSearch,
        room: &mut R,
    ) -> Result<Vec<ContactsRecordId>, SearchError> {
        room.take(FIXED_BYTES)?;
        let search = Arc::new(search);
        let kept = self.scan(&search, room).await?;
        let (mut found, mut unsure) = (Vec::with_capacity(kept.len()), Vec::new());
        for (id, card) in kept {
            match card {
                Judged::Found(key) => found.push((key, id)),
                Judged::Unsure(card) => unsure.push(*card),
            }
        }
        let bytes = unsure.iter().map(|card| card.size);
        if bytes.fold(0, i64::saturating_add) > self.limits.bytes {
            return Err(SearchLimit::Bytes.into());
        }
        found.extend(self.open(&search, unsure, room).await?);
        Ok(blocking(room, move || {
            found.sort_unstable();
            let ids = found.into_iter().map(|(_, id)| id);
            ids.map(|id| ContactsRecordId::new("contacts_card", id))
                .collect()
        })
        .await?)
    }

    /// Fiches des carnets que ce qui est en clair n'écarte pas.
    async fn scan<R: Room>(
        &self,
        search: &Arc<CardSearch>,
        room: &mut R,
    ) -> Result<Kept, SearchError> {
        let filter = &search.filter;
        let mut books = search.books.clone();
        let one = filter.required(&|condition| match condition {
            CardCondition::Book(book) => Some(book),
            _ => None,
        });
        if let Some(one) = one {
            books.retain(|book| book == one);
        }
        let uid = filter.required(&|condition| match condition {
            CardCondition::Uid(uid) => Some(crate::text::bare(uid)),
            _ => None,
        });
        let mut kept = Kept::new();
        // Aucun carnet, ou un `uid` que rien ne porte : la base n'en range ni de vide, ni d'aussi long
        let is_possible = |uid: &String| (1..=crate::text::MAX_UID).contains(&uid.chars().count());
        if books.is_empty() || !uid.as_ref().is_none_or(is_possible) {
            return Ok(kept);
        }
        let mut params = CardScanParams {
            books,
            uid,
            after: None,
            limit: Some(PAGE),
            max_bytes: Some(PAGE_BYTES),
            person: Some(search.person()),
        };
        let (mut scanned, mut unsure) = (0, 0);
        loop {
            let page = self.store.card_scan(params.clone()).await;
            let page = page.map_err(ContactsError::from)?;
            scanned += page.items.len();
            if scanned > self.limits.scanned {
                return Err(SearchLimit::Scanned.into());
            }
            let mut rest = page.items;
            while !rest.is_empty() {
                let next = rest.split_off(rest.len().min(JUDGED));
                let cards = std::mem::replace(&mut rest, next);
                let search = search.clone();
                let judged = blocking(room, move || {
                    let judged = cards.into_iter().map(|card| {
                        let answer = search.filter.judge(&mut |one| one.judge(&card, None));
                        let id = name(&card)?;
                        let kept = match answer {
                            Some(false) => None,
                            Some(true) => Some(Judged::Found(sort_key(&card, &search.sort))),
                            None => Some(Judged::Unsure(Box::new(card))),
                        };
                        Ok((id, kept))
                    });
                    judged.collect::<Result<Vec<_>, ContactsError>>()
                });
                let judged = judged.await??;
                let held = judged.iter().filter_map(|(_, one)| one.as_ref());
                room.take(held.map(Judged::bytes).sum())?;
                for (id, one) in judged {
                    // Modifiée entre deux pages, une fiche revient : la dernière lue vaut
                    unsure += usize::from(matches!(one, Some(Judged::Unsure(_))));
                    let before = match one {
                        Some(one) => kept.insert(id, one),
                        None => kept.remove(&id),
                    };
                    unsure -= usize::from(matches!(before, Some(Judged::Unsure(_))));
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

    /// Celles dont le texte remplit le filtre.
    async fn open<R: Room>(
        &self,
        search: &Arc<CardSearch>,
        mut rest: Vec<LightCard>,
        room: &mut R,
    ) -> Result<Vec<Found>, SearchError> {
        let mut found = Vec::new();
        while !rest.is_empty() {
            let asked = rest.iter().take(TEXTS).map(|card| card.id.clone());
            let params = CardFindParams {
                cards: asked.collect(),
                content: Some(true),
                max_bytes: Some(TEXT_BYTES),
                person: Some(search.person()),
            };
            let page = self.store.card_find(params).await;
            let page = page.map_err(ContactsError::from)?;
            let read = page.items.into_iter().filter(|one| one.too_long.is_none());
            let read: Vec<_> = read.collect();
            // Une fiche tient dans un appel : ne rien lire est une panne, pas une fin
            if read.is_empty() {
                return Err(ContactsError::Interrupted.into());
            }
            let next = rest.split_off(read.len().min(rest.len()));
            let mut opened = Vec::with_capacity(read.len());
            for (card, one) in std::mem::replace(&mut rest, next).into_iter().zip(read) {
                // Supprimée ou fermée depuis : elle n'est plus à trouver
                let (Some(content), Some(key)) = (one.content, one.sealed_key) else {
                    continue;
                };
                let text = self
                    .bodies
                    .open(&search.tenant, &card.id, &content, &key)
                    .await
                    .map_err(ContactsError::from)?;
                opened.push(Opened { card, text });
            }
            self.counters
                .opened
                .fetch_add(u64::try_from(opened.len()).unwrap_or(u64::MAX), Relaxed);
            let search = search.clone();
            let judged = blocking(room, move || judge(opened, &search));
            let (cards, unreadable) = judged.await??;
            self.counters.unreadable.fetch_add(unreadable, Relaxed);
            let bytes = cards.iter().map(|(key, _)| FOUND_BYTES + key.len() as u64);
            room.take(bytes.sum())?;
            found.extend(cards);
        }
        Ok(found)
    }
}

/// Travail hors de la boucle asynchrone. Il emporte toute la place de la recherche, et la rend avec son
/// résultat ; si personne ne l'attend plus, une fois ce résultat libéré.
async fn blocking<R: Room, T: Send + 'static>(
    room: &mut R,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ContactsError> {
    let held = room.hand_over();
    let done = tokio::task::spawn_blocking(move || (work(), held)).await;
    let (done, held) = done.map_err(|_| ContactsError::Interrupted)?;
    room.take_back(held);
    Ok(done)
}

/// Fiches trouvées, et combien ne se lisent pas.
fn judge(opened: Vec<Opened>, search: &CardSearch) -> Result<(Vec<Found>, u64), ContactsError> {
    let (mut found, mut unreadable) = (Vec::new(), 0);
    for Opened { card, text } in opened {
        match object(&text) {
            Some(object) => {
                let judge = &mut |one: &CardCondition| one.judge(&card, Some(&object));
                if search.filter.judge(judge) == Some(true) {
                    found.push((sort_key(&card, &search.sort), name(&card)?));
                }
            }
            None => unreadable += 1,
        }
    }
    Ok((found, unreadable))
}

/// Identifiant d'une fiche, sans sa table : toujours un texte.
fn name(card: &LightCard) -> Result<String, ContactsError> {
    match &card.id.key {
        RecordIdKey::String(name) => Ok(name.clone()),
        _ => Err(ContactsError::Interrupted),
    }
}

fn object(text: &[u8]) -> Option<Object> {
    let cards = parse_vcards(text, &Limits::default()).ok()?.value;
    let view = CardView::read(cards.first()?, &ReadOptions::default()).ok()?;
    Some(view.value.public_object())
}
