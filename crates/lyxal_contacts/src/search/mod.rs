// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans les fiches qu'une personne lit. Les textes sont chiffrés : une fiche est jugée sur
//! ce qui est en clair, et son texte n'est ouvert que si lui seul peut trancher. Au-delà des bornes,
//! la recherche est refusée : jamais une liste incomplète.

mod filter;

use crate::{models::*, ContactsError, ContactsStore};
use filter::Object;
use lyxal_dav::{jscontact::CardView, json::ReadOptions, query::fold, vcard::parse_vcards, Limits};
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

pub use filter::{CardCondition, CardField, CardFilter};
pub use lyxal_dav::query::Words;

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
    /// Tris, du premier au dernier ; à égalité, par identifiant.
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
}

#[derive(Default)]
struct Counters {
    done: AtomicU64,
    opened: AtomicU64,
    unreadable: AtomicU64,
    scanned: AtomicU64,
    texts: AtomicU64,
    bytes: AtomicU64,
}

/// Recherche, sur la session système : la base juge le droit de la personne sur chaque carnet.
#[derive(Clone)]
pub struct ContactsSearch {
    store: ContactsStore,
    bodies: SealedTexts,
    limits: SearchLimits,
    counters: Arc<Counters>,
}

/// Par identifiant, fiches que ce qui est en clair n'écarte pas.
type Kept = HashMap<String, Judged>;

enum Judged {
    /// Trouvée : seules ses clés de tri sont gardées.
    Found(Found),
    /// Au texte de trancher.
    Unsure(Box<LightCard>),
}

/// Fiche trouvée et ce que les tris en comparent.
struct Found {
    id: ContactsRecordId,
    keys: Vec<Key>,
}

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
        }
    }

    /// Fiches trouvées, triées. `CONTACTS_NOT_FOUND` : la personne ne lit pas l'un des carnets.
    pub async fn run(&self, search: CardSearch) -> Result<Vec<ContactsRecordId>, SearchError> {
        let found = self.find(search).await;
        let counter = match &found {
            Ok(_) => &self.counters.done,
            Err(SearchError::TooWide(SearchLimit::Scanned)) => &self.counters.scanned,
            Err(SearchError::TooWide(SearchLimit::Opened)) => &self.counters.texts,
            Err(SearchError::TooWide(SearchLimit::Bytes)) => &self.counters.bytes,
            Err(SearchError::Failed(_)) => return found,
        };
        counter.fetch_add(1, Relaxed);
        found
    }

    async fn find(&self, search: CardSearch) -> Result<Vec<ContactsRecordId>, SearchError> {
        let search = Arc::new(search);
        let kept = self.scan(&search).await?;
        let (mut found, mut unsure) = (Vec::new(), Vec::new());
        for card in kept.into_values() {
            match card {
                Judged::Found(card) => found.push(card),
                Judged::Unsure(card) => unsure.push(*card),
            }
        }
        let bytes = unsure.iter().map(|card| card.size);
        if bytes.fold(0, i64::saturating_add) > self.limits.bytes {
            return Err(SearchLimit::Bytes.into());
        }
        found.extend(self.open(&search, unsure).await?);
        let sort = search.sort.clone();
        Ok(blocking(move || sorted(found, &sort)).await?)
    }

    /// Fiches des carnets que ce qui est en clair n'écarte pas.
    async fn scan(&self, search: &Arc<CardSearch>) -> Result<Kept, SearchError> {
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
            person: Some(search.person()),
        };
        let mut scanned = 0;
        loop {
            let page = self.store.card_scan(params.clone()).await;
            let page = page.map_err(ContactsError::from)?;
            scanned += page.items.len();
            if scanned > self.limits.scanned {
                return Err(SearchLimit::Scanned.into());
            }
            let search = search.clone();
            kept = blocking(move || {
                for card in page.items {
                    // Modifiée entre deux pages, une fiche revient : la dernière lue vaut
                    let id = card.id.to_sql();
                    match search.filter.judge(&mut |one| one.judge(&card, None)) {
                        Some(false) => kept.remove(&id),
                        Some(true) => {
                            kept.insert(id, Judged::Found(Found::new(card, &search.sort)))
                        }
                        None => kept.insert(id, Judged::Unsure(Box::new(card))),
                    };
                }
                kept
            })
            .await?;
            let unsure = kept.values().filter(|one| matches!(one, Judged::Unsure(_)));
            if unsure.count() > self.limits.opened {
                return Err(SearchLimit::Opened.into());
            }
            params.after = page.next;
            if params.after.is_none() {
                return Ok(kept);
            }
        }
    }

    /// Celles dont le texte remplit le filtre.
    async fn open(
        &self,
        search: &Arc<CardSearch>,
        mut rest: Vec<LightCard>,
    ) -> Result<Vec<Found>, ContactsError> {
        let mut found = Vec::new();
        while !rest.is_empty() {
            let asked = rest.iter().take(TEXTS).map(|card| card.id.clone());
            let params = CardFindParams {
                cards: asked.collect(),
                content: Some(true),
                max_bytes: Some(TEXT_BYTES),
                person: Some(search.person()),
            };
            let page = self.store.card_find(params).await?;
            let read = page.items.into_iter().filter(|one| one.too_long.is_none());
            let read: Vec<_> = read.collect();
            // Une fiche tient dans un appel : ne rien lire est une panne, pas une fin
            if read.is_empty() {
                return Err(ContactsError::Interrupted);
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
                    .await?;
                opened.push(Opened { card, text });
            }
            self.counters
                .opened
                .fetch_add(u64::try_from(opened.len()).unwrap_or(u64::MAX), Relaxed);
            let search = search.clone();
            let judged = blocking(move || judge(opened, &search));
            let (cards, unreadable) = judged.await?;
            self.counters.unreadable.fetch_add(unreadable, Relaxed);
            found.extend(cards);
        }
        Ok(found)
    }
}

/// Travail hors de la boucle asynchrone.
pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ContactsError> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|_| ContactsError::Interrupted)
}

/// Fiches trouvées, et combien ne se lisent pas.
fn judge(opened: Vec<Opened>, search: &CardSearch) -> (Vec<Found>, u64) {
    let (mut found, mut unreadable) = (Vec::new(), 0);
    for Opened { card, text } in opened {
        match object(&text) {
            Some(object) => {
                let judge = &mut |one: &CardCondition| one.judge(&card, Some(&object));
                if search.filter.judge(judge) == Some(true) {
                    found.push(Found::new(card, &search.sort));
                }
            }
            None => unreadable += 1,
        }
    }
    (found, unreadable)
}

fn object(text: &[u8]) -> Option<Object> {
    let cards = parse_vcards(text, &Limits::default()).ok()?.value;
    let view = CardView::read(cards.first()?, &ReadOptions::default()).ok()?;
    Some(view.value.public_object())
}

/// Valeur comparée par un tri.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Date(Option<ContactsDatetime>),
    Name(Option<String>),
}

impl Found {
    fn new(card: LightCard, sort: &[CardSort]) -> Self {
        let name = |name: Option<String>| Key::Name(name.as_deref().map(fold));
        let keys = sort.iter().map(|sort| match sort.by {
            CardOrder::Created => Key::Date(card.created),
            CardOrder::Updated => Key::Date(card.updated),
            CardOrder::Given => name(card.given.clone()),
            CardOrder::Surname => name(card.surname.clone()),
        });
        Self {
            keys: keys.collect(),
            id: card.id,
        }
    }
}

fn sorted(found: Vec<Found>, sort: &[CardSort]) -> Vec<ContactsRecordId> {
    let mut rows: Vec<(String, Found)> = found
        .into_iter()
        .map(|found| (found.id.to_sql(), found))
        .collect();
    rows.sort_unstable_by(|(one_id, one), (other_id, other)| {
        let keys = one.keys.iter().zip(&other.keys).zip(sort);
        let mut orders = keys.map(|((one, other), sort)| match sort.descending {
            true => other.cmp(one),
            false => one.cmp(other),
        });
        let first = orders.find(|order| *order != Ordering::Equal);
        first.unwrap_or_else(|| one_id.cmp(other_id))
    });
    rows.into_iter().map(|(_, found)| found.id).collect()
}
