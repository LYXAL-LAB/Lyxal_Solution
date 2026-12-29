// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse `207`, ou export d'un agenda ou d'un carnet, écrit au fur et à mesure : une page du magasin à la fois,
//! une ressource à la fois.

use super::{
    hold,
    properties::{self, written_bound, Expansion},
    store::{
        Content, ContentRead, DavFailure, DavKind, DavProperty, DavResource, DavStore, MemberPage,
        PropertyValue, SyncPage,
    },
    DavContext, DavMemory, PAGE_BYTES,
};
use crate::{
    ical::CalendarMerge,
    tz::Zone,
    webdav::{
        calendar::Rendered, CalendarData, CalendarFilter, CalendarScope, CardData, CardFilter,
        DavCondition, DavStatus, Multistatus, PropertyQuery, RequestedProperty, ResourcePath,
    },
    xml::{XmlName, XmlNamespace},
    Budget, Limits,
};
use std::{
    collections::VecDeque,
    sync::{mpsc, Arc},
};

/// Texte écrit avant de le rendre.
const CHUNK: usize = 64 * 1024;
/// Ce qu'une page demande au plus, avec le morceau en cours.
pub(super) const PAGE_MEMORY: usize = PAGE_BYTES + DavResource::MAX_WEIGHT + 2 * CHUNK;
/// Mémoire de la lecture d'un objet, en fois son texte (mesuré : 6 à 9).
pub(super) const READING: usize = 10;
/// Adresses demandées au magasin en une fois, et changements d'une page.
pub(super) const PAGE_ITEMS: usize = 500;

/// D'où viennent les ressources suivantes.
pub(super) enum Source {
    /// Plus rien ; nouveau jeton d'une synchronisation, avec son préfixe.
    Finished(Option<String>),
    /// Membres d'une collection.
    Members {
        collection: ResourcePath,
        after: Option<String>,
        /// Seulement ceux dont cette propriété nomme la personne connectée (`principal-match`).
        naming: Option<XmlName>,
    },
    /// Objets d'un agenda qui peuvent répondre à une recherche.
    Candidates {
        collection: ResourcePath,
        scope: CalendarScope,
        filter: Arc<CalendarFilter>,
        after: Option<String>,
    },
    /// Adresses d'une lecture groupée, telles qu'écrites.
    Addresses(VecDeque<String>),
    /// Suite d'une synchronisation.
    Changes {
        collection: ResourcePath,
        token: String,
        more: bool,
        /// Changements que le client accepte encore.
        left: Option<usize>,
    },
}

impl Source {
    pub(super) fn members(collection: ResourcePath) -> Self {
        Self::Members {
            collection,
            after: None,
            naming: None,
        }
    }
}

/// Ce qui s'écrit.
enum Out {
    Answers(Multistatus),
    File(CalendarMerge),
    /// Fiches l'une après l'autre.
    Cards(String),
}

impl Out {
    fn pending(&mut self) -> usize {
        match self {
            Self::Answers(out) => out.pending(),
            Self::File(out) => out.pending(),
            Self::Cards(out) => out.len(),
        }
    }

    fn take(&mut self) -> String {
        match self {
            Self::Answers(out) => out.take(),
            Self::File(out) => out.take(),
            Self::Cards(out) => std::mem::take(out),
        }
    }

    fn finish(self, token: Option<&str>) -> Result<String, DavFailure> {
        Ok(match self {
            Self::Answers(out) => out.finish(token)?,
            Self::File(out) => out.finish(),
            Self::Cards(out) => out,
        })
    }
}

/// Réponse d'une adresse.
struct Item {
    /// Adresse, si la ressource est absente.
    address: String,
    resource: Option<DavResource>,
    expansions: Vec<Expansion>,
    /// Texte à juger ou à rendre.
    text: Option<String>,
}

/// Réponse `207` ou export en cours. L'hôte appelle [`DavListing::next`] quand le client a pris la suite.
pub struct DavListing {
    store: Arc<dyn DavStore>,
    context: Arc<DavContext>,
    query: PropertyQuery,
    /// `None` : finie.
    out: Option<Out>,
    /// Ressources lues et pas encore écrites, et leur poids.
    items: VecDeque<Item>,
    weight: usize,
    /// Objets dont le texte est à lire, et sa longueur.
    waiting: VecDeque<(ResourcePath, usize)>,
    source: Source,
    texts: Option<Texts>,
    /// Résultats d'une recherche que le client accepte encore, et l'adresse du carnet.
    left: Option<(usize, ResourcePath)>,
}

/// Partie d'un texte à rendre (`None` : il ne sert qu'à juger), et ce qui le juge.
#[derive(Clone)]
enum Wanted {
    Calendar {
        data: Option<CalendarData>,
        filter: Option<Arc<CalendarFilter>>,
        zone: Zone,
    },
    Card {
        data: Option<CardData>,
        filter: Option<Arc<CardFilter>>,
    },
}

impl Wanted {
    fn of(self, text: String, budget: &mut Budget) -> Rendered {
        match self {
            Self::Calendar { data, filter, zone } => {
                let data = data.unwrap_or_default();
                Rendered::of(text, filter.as_deref(), &data, &zone, budget)
            }
            Self::Card { data, filter } => {
                CardData::render(text, filter.as_deref(), data.as_ref(), budget)
            }
        }
    }

    /// Le texte est rendu tel quel.
    fn is_plain(&self) -> bool {
        match self {
            Self::Calendar { data, filter, .. } => {
                filter.is_none() && data.as_ref().is_none_or(CalendarData::is_whole)
            }
            Self::Card { data, filter } => filter.is_none() && data.is_none(),
        }
    }

    /// Propriété qui porte le texte, s'il est demandé.
    fn name(&self) -> Option<XmlName> {
        match self {
            Self::Calendar { data, .. } => data
                .is_some()
                .then(|| XmlName::new(XmlNamespace::CalDav, "calendar-data")),
            Self::Card { data, .. } => data
                .is_some()
                .then(|| XmlName::new(XmlNamespace::CardDav, "address-data")),
        }
    }
}

/// Ce qu'il faut pour rendre des textes, ou les juger.
struct Texts {
    wanted: Wanted,
    /// Un pour toute la réponse.
    budget: Budget,
}

impl DavListing {
    pub(super) fn new(
        store: Arc<dyn DavStore>,
        context: Arc<DavContext>,
        query: PropertyQuery,
        minimal: bool,
        first: Vec<DavResource>,
        source: Source,
        zone: Option<Zone>,
    ) -> Result<Self, DavFailure> {
        let namespaces = [
            XmlNamespace::Dav,
            XmlNamespace::CalDav,
            XmlNamespace::CardDav,
        ];
        let filter = match &source {
            Source::Candidates { filter, .. } if filter.needs_text() => Some(filter.clone()),
            _ => None,
        };
        let data = query.calendar_data().cloned();
        let wanted = if data.is_some() || filter.is_some() {
            Some(Wanted::Calendar {
                data,
                filter,
                zone: zone.unwrap_or(Zone::Utc),
            })
        } else {
            let data = query.card_data().cloned();
            data.map(|data| Wanted::Card {
                data: Some(data),
                filter: None,
            })
        };
        let texts = wanted.map(|wanted| Texts {
            wanted,
            budget: Budget::default(),
        });
        let mut listing = Self {
            store,
            context,
            query,
            out: Some(Out::Answers(Multistatus::new(&namespaces, minimal)?)),
            items: VecDeque::new(),
            weight: 0,
            waiting: VecDeque::new(),
            source,
            texts,
            left: None,
        };
        for resource in first {
            listing.push(resource);
        }
        Ok(listing)
    }

    /// Tous les objets d'un agenda, en un fichier.
    pub(super) fn export(
        store: Arc<dyn DavStore>,
        context: Arc<DavContext>,
        calendar: ResourcePath,
        name: Option<&str>,
    ) -> Result<Self, DavFailure> {
        let file = CalendarMerge::new(name, Limits::default()).map_err(|_| DavFailure::Store)?;
        let wanted = Wanted::Calendar {
            data: None,
            filter: None,
            zone: Zone::Utc,
        };
        Ok(Self::file(
            store,
            context,
            calendar,
            Out::File(file),
            wanted,
        ))
    }

    /// Toutes les fiches d'un carnet, en un fichier.
    pub(super) fn export_cards(
        store: Arc<dyn DavStore>,
        context: Arc<DavContext>,
        book: ResourcePath,
        data: CardData,
    ) -> Self {
        let wanted = Wanted::Card {
            data: Some(data),
            filter: None,
        };
        Self::file(store, context, book, Out::Cards(String::new()), wanted)
    }

    fn file(
        store: Arc<dyn DavStore>,
        context: Arc<DavContext>,
        collection: ResourcePath,
        out: Out,
        wanted: Wanted,
    ) -> Self {
        Self {
            store,
            context,
            query: PropertyQuery::Named(Vec::new()),
            out: Some(out),
            items: VecDeque::new(),
            weight: 0,
            waiting: VecDeque::new(),
            source: Source::members(collection),
            texts: Some(Texts {
                wanted,
                budget: Budget::default(),
            }),
            left: None,
        }
    }

    /// Garde les fiches qui répondent à `filter`, `left` au plus.
    pub(super) fn search_cards(&mut self, filter: CardFilter, left: Option<usize>) {
        if let (Some(left), Source::Members { collection, .. }) = (left, &self.source) {
            self.left = Some((left, collection.clone()));
        }
        if !filter.needs_text() {
            return;
        }
        self.texts = Some(Texts {
            wanted: Wanted::Card {
                data: self.query.card_data().cloned(),
                filter: Some(Arc::new(filter)),
            },
            budget: Budget::default(),
        });
    }

    /// Compte un résultat de recherche ; faux s'il est de trop, et la réponse s'arrête là.
    fn within_limit(&mut self) -> Result<bool, DavFailure> {
        match &mut self.left {
            None => Ok(true),
            Some((0, book)) => {
                if let Some(Out::Answers(out)) = &mut self.out {
                    // RFC 6352 §8.6.2 : sur l'adresse de la requête
                    out.status(
                        &book.to_string(),
                        DavStatus::InsufficientStorage,
                        Some(&DavCondition::MatchesWithinLimits),
                    )?;
                }
                self.items.clear();
                self.waiting.clear();
                self.weight = 0;
                self.source = Source::Finished(None);
                Ok(false)
            }
            Some((left, _)) => {
                *left -= 1;
                Ok(true)
            }
        }
    }

    fn push(&mut self, resource: DavResource) {
        if let (Some(_), DavKind::Object(object)) = (&self.texts, &resource.kind) {
            let length = usize::try_from(object.length).unwrap_or(usize::MAX);
            return self.waiting.push_back((resource.path, length));
        }
        self.push_item(resource, None);
    }

    fn push_item(&mut self, resource: DavResource, text: Option<String>) {
        self.weight += resource.weight() + text.as_ref().map_or(0, String::len);
        self.items.push_back(Item {
            address: String::new(),
            resource: Some(resource),
            expansions: Vec::new(),
            text,
        });
    }

    fn push_absent(&mut self, address: String) {
        self.items.push_back(Item {
            address,
            resource: None,
            expansions: Vec::new(),
            text: None,
        });
    }

    /// Ajoute une ressource dont des `href` sont développés, leur poids compté par l'appelant.
    pub(super) fn push_expanded(&mut self, resource: DavResource, expansions: Vec<Expansion>) {
        self.items.push_back(Item {
            address: String::new(),
            resource: Some(resource),
            expansions,
            text: None,
        });
    }

    /// Tout est rendu.
    pub fn is_finished(&self) -> bool {
        self.out.is_none()
    }

    /// Morceau suivant, de 64 Kio environ ; `None` à la fin. Après une erreur, la réponse ne doit
    /// pas être terminée comme si elle était complète.
    pub async fn next(&mut self, memory: &mut dyn DavMemory) -> Result<Option<String>, DavFailure> {
        loop {
            let Some(out) = &mut self.out else {
                return Ok(None);
            };
            if out.pending() >= CHUNK {
                return Ok(Some(out.take()));
            }
            if let Some(mut item) = self.items.pop_front() {
                if let (Some(text), Some(resource)) = (item.text.take(), &mut item.resource) {
                    self.weight = self.weight.saturating_sub(text.len());
                    if matches!(self.out, Some(Out::File(_))) {
                        self.weight = self.weight.saturating_sub(resource.weight());
                        self.merge(text, memory).await?;
                        continue;
                    }
                    if matches!(self.out, Some(Out::Cards(_))) {
                        self.weight = self.weight.saturating_sub(resource.weight());
                        self.append(text, memory).await?;
                        continue;
                    }
                    if !self.render(resource, text, memory).await? {
                        self.weight = self.weight.saturating_sub(resource.weight());
                        continue;
                    }
                }
                if item.resource.is_some() && !self.within_limit()? {
                    continue;
                }
                let Some(Out::Answers(out)) = &mut self.out else {
                    return Err(DavFailure::Store);
                };
                let Some(resource) = &item.resource else {
                    out.status(&item.address, DavStatus::NotFound, None)?;
                    continue;
                };
                let bound = written_bound(resource, &item.expansions);
                hold(memory, self.weight + out.pending() + bound)?;
                let (query, context) = (&self.query, &self.context);
                properties::write_resource(out, resource, query, &item.expansions, context)?;
                self.weight = self.weight.saturating_sub(resource.weight());
                continue;
            }
            if !self.waiting.is_empty() {
                self.load_texts(memory).await?;
                continue;
            }
            if let Source::Finished(token) = &self.source {
                let last = self.out.take().map(|out| out.finish(token.as_deref()));
                return last.transpose();
            }
            hold(memory, PAGE_MEMORY + self.kept())?;
            self.load().await?;
        }
    }

    /// Lit le texte des objets suivants : une page, ou un seul s'il la dépasse.
    async fn load_texts(&mut self, memory: &mut dyn DavMemory) -> Result<(), DavFailure> {
        let mut total = 0_usize;
        let page = self.waiting.iter().take(PAGE_ITEMS);
        let count = page.take_while(|(_, length)| {
            total = total.saturating_add(*length);
            total <= PAGE_BYTES
        });
        let count = count.count().max(1);
        let page = self.waiting.iter().take(count);
        let paths: Vec<_> = page.map(|(path, _)| path.clone()).collect();
        let longest = self.waiting.front().map_or(0, |(_, length)| *length);
        let max = longest.clamp(PAGE_BYTES, DavResource::MAX_WEIGHT);
        // Textes chiffrés et clairs ensemble
        hold(memory, PAGE_MEMORY + 2 * max + self.kept())?;
        let found = self.store.contents(&paths, max).await?;
        if found.is_empty() || found.len() > paths.len() {
            return Err(DavFailure::Store);
        }
        for content in found {
            let Some((path, _)) = self.waiting.pop_front() else {
                return Err(DavFailure::Store);
            };
            match content {
                ContentRead::Found(found) => {
                    let Content { resource, bytes } = *found;
                    let text = String::from_utf8(bytes).map_err(|_| DavFailure::Store)?;
                    self.push_item(resource, Some(text));
                }
                // Supprimé depuis la lecture de son nom : un export l'ignore.
                ContentRead::Absent if !matches!(self.out, Some(Out::Answers(_))) => {}
                ContentRead::Absent => self.push_absent(path.to_string()),
                // Grandi depuis : relu avec sa vraie longueur.
                ContentRead::TooLong(length) => {
                    if (length <= max && self.items.is_empty()) || length > DavResource::MAX_WEIGHT
                    {
                        return Err(DavFailure::Store);
                    }
                    self.waiting.push_front((path, length));
                    break;
                }
            }
        }
        Ok(())
    }

    /// Mémoire gardée jusqu'à la fin de la réponse.
    fn kept(&self) -> usize {
        match &self.out {
            Some(Out::File(out)) => out.kept(),
            _ => 0,
        }
    }

    /// Ajoute un objet à l'export, hors de la boucle asynchrone.
    async fn merge(&mut self, text: String, memory: &mut dyn DavMemory) -> Result<(), DavFailure> {
        let Some(Out::File(mut file)) = self.out.take() else {
            return Err(DavFailure::Store);
        };
        let reading = READING * text.len() + DavResource::MAX_WEIGHT;
        hold(memory, self.weight + file.pending() + file.kept() + reading)?;
        let (sender, receiver) = mpsc::sync_channel(1);
        let work = move || {
            let merged = file.add(&text).map(|()| file);
            // Personne n'attend plus : la requête est abandonnée
            let _ = sender.send(merged);
        };
        self.store.compute(Box::new(work)).await?;
        let merged = receiver.try_recv().map_err(|_| DavFailure::Store)?;
        // Un objet illisible arrête l'export : jamais un fichier incomplet donné pour entier
        self.out = Some(Out::File(merged.map_err(|_| DavFailure::Store)?));
        Ok(())
    }

    /// Ajoute une fiche à l'export.
    async fn append(&mut self, text: String, memory: &mut dyn DavMemory) -> Result<(), DavFailure> {
        let Rendered::Text(text) = self.written(text, memory).await? else {
            return Err(DavFailure::Store);
        };
        if let Some(Out::Cards(out)) = &mut self.out {
            out.push_str(text.trim_end_matches(['\r', '\n']));
            out.push_str("\r\n");
        }
        Ok(())
    }

    /// Juge un texte et écrit ce qu'il faut en rendre, hors de la boucle asynchrone.
    async fn written(
        &mut self,
        text: String,
        memory: &mut dyn DavMemory,
    ) -> Result<Rendered, DavFailure> {
        let pending = self.out.as_mut().map_or(0, Out::pending);
        let Some(texts) = &mut self.texts else {
            return Ok(Rendered::Text(text));
        };
        let reading = READING * text.len() + DavResource::MAX_WEIGHT;
        hold(memory, self.weight + pending + reading)?;
        if texts.wanted.is_plain() {
            return Ok(Rendered::Text(text));
        }
        let (wanted, mut budget) = (texts.wanted.clone(), texts.budget.clone());
        let (sender, receiver) = mpsc::sync_channel(1);
        let work = move || {
            let rendered = wanted.of(text, &mut budget);
            // Personne n'attend plus : la requête est abandonnée
            let _ = sender.send((rendered, budget));
        };
        self.store.compute(Box::new(work)).await?;
        let (rendered, budget) = receiver.try_recv().map_err(|_| DavFailure::Store)?;
        texts.budget = budget;
        Ok(rendered)
    }

    /// Juge un objet et lui ajoute le texte demandé ; faux s'il ne répond pas à la recherche.
    async fn render(
        &mut self,
        resource: &mut DavResource,
        text: String,
        memory: &mut dyn DavMemory,
    ) -> Result<bool, DavFailure> {
        let rendered = self.written(text, memory).await?;
        let value = match rendered {
            Rendered::Unmatched => return Ok(false),
            Rendered::Text(text) => PropertyValue::Text(text),
            Rendered::TooMuch => {
                let condition = DavCondition::MatchesWithinLimits;
                PropertyValue::Refused(DavStatus::InsufficientStorage, condition)
            }
        };
        let name = self.texts.as_ref().and_then(|texts| texts.wanted.name());
        if let Some(name) = name {
            let property = DavProperty { name, value };
            self.weight += property.weight();
            resource.properties.push(property);
        }
        Ok(true)
    }

    /// Lit la page suivante.
    async fn load(&mut self) -> Result<(), DavFailure> {
        match std::mem::replace(&mut self.source, Source::Finished(None)) {
            Source::Finished(_) => Ok(()),
            Source::Members {
                collection,
                after,
                naming,
            } => {
                let mut query = self.query.clone();
                if let (Some(name), PropertyQuery::Named(wanted)) = (&naming, &mut query) {
                    // Lue pour comparer, rendue seulement si elle est aussi demandée.
                    wanted.push(RequestedProperty {
                        name: name.clone(),
                        detail: None,
                    });
                }
                let after = after.as_deref();
                let page = self.store.members(&collection, after, &query, PAGE_BYTES);
                let MemberPage { members, more } = page.await?;
                if more {
                    let last = members
                        .last()
                        .and_then(|member| member.path.segments().last());
                    self.source = Source::Members {
                        collection,
                        after: Some(last.ok_or(DavFailure::Store)?.to_string()),
                        naming: naming.clone(),
                    };
                }
                let person = self.context.principal.to_string();
                for member in members {
                    let named = naming.as_ref().is_none_or(|name| {
                        properties::addresses(&member, name, &self.context)
                            .is_some_and(|all| all.contains(&person))
                    });
                    if named {
                        self.push(member);
                    }
                }
                Ok(())
            }
            Source::Candidates {
                collection,
                scope,
                filter,
                after,
            } => {
                let (query, after) = (&self.query, after.as_deref());
                let page = self
                    .store
                    .candidates(&collection, &scope, after, query, PAGE_BYTES);
                let MemberPage { members, more } = page.await?;
                if more {
                    let last = members
                        .last()
                        .and_then(|member| member.path.segments().last());
                    self.source = Source::Candidates {
                        after: Some(last.ok_or(DavFailure::Store)?.to_string()),
                        collection,
                        scope,
                        filter,
                    };
                }
                for member in members {
                    self.push(member);
                }
                Ok(())
            }
            Source::Addresses(mut addresses) => {
                self.load_addresses(&mut addresses).await?;
                if !addresses.is_empty() {
                    self.source = Source::Addresses(addresses);
                }
                Ok(())
            }
            Source::Changes {
                collection,
                token,
                more: false,
                ..
            } => self.end_changes(&collection, &token, false),
            Source::Changes {
                collection,
                token,
                left: Some(0),
                ..
            } => self.end_changes(&collection, &token, true),
            Source::Changes {
                collection,
                token,
                left,
                ..
            } => {
                let limit = left.map_or(PAGE_ITEMS, |left| left.min(PAGE_ITEMS));
                let since = Some(token.as_str());
                let (query, bytes) = (&self.query, PAGE_BYTES);
                let page = self.store.changes(&collection, since, limit, query, bytes);
                let page = page.await?.ok_or(DavFailure::Store)?;
                if page.token == token && page.more {
                    return Err(DavFailure::Store);
                }
                self.push_changes(collection, page, left)
            }
        }
    }

    async fn load_addresses(&mut self, addresses: &mut VecDeque<String>) -> Result<(), DavFailure> {
        let resolve = |address: &String| ResourcePath::resolve(address, &self.context.authority);
        let paths: Vec<_> = addresses.iter().take(PAGE_ITEMS).map(resolve).collect();
        let known: Vec<_> = paths.iter().flatten().cloned().collect();
        let found = if known.is_empty() {
            Vec::new()
        } else {
            self.store.read(&known, &self.query, PAGE_BYTES).await?
        };
        if found.len() > known.len() || found.is_empty() != known.is_empty() {
            return Err(DavFailure::Store);
        }
        let mut found = found.into_iter();
        for path in paths {
            let resource = match &path {
                // Adresse illisible, ou d'un autre serveur : absente, comme écrite.
                Err(_) => None,
                Ok(_) => match found.next() {
                    Some(resource) => resource,
                    // Page pleine : la suite à la prochaine.
                    None => return Ok(()),
                },
            };
            let Some(address) = addresses.pop_front() else {
                return Ok(());
            };
            match resource {
                Some(resource) => self.push(resource),
                None => self.push_absent(path.map_or(address, |path| path.to_string())),
            }
        }
        Ok(())
    }

    /// Ajoute une page de changements ; `left` : ce que le client acceptait avant elle.
    pub(super) fn push_changes(
        &mut self,
        collection: ResourcePath,
        page: SyncPage,
        left: Option<usize>,
    ) -> Result<(), DavFailure> {
        let left = match left {
            Some(left) => Some(
                left.checked_sub(page.changes.len())
                    .ok_or(DavFailure::Store)?,
            ),
            None => None,
        };
        for change in page.changes {
            match change.resource {
                Some(resource) => self.push(resource),
                None => self.push_absent(change.path.to_string()),
            }
        }
        self.source = Source::Changes {
            collection,
            token: page.token,
            more: page.more,
            left,
        };
        Ok(())
    }

    fn end_changes(
        &mut self,
        collection: &ResourcePath,
        token: &str,
        truncated: bool,
    ) -> Result<(), DavFailure> {
        if let (true, Some(Out::Answers(out))) = (truncated, &mut self.out) {
            // RFC 6578 §3.6 : sur l'adresse de la requête.
            out.status(
                &collection.to_string(),
                DavStatus::InsufficientStorage,
                Some(&DavCondition::MatchesWithinLimits),
            )?;
        }
        self.source = Source::Finished(Some(self.context.sync_token(token)));
        Ok(())
    }
}
