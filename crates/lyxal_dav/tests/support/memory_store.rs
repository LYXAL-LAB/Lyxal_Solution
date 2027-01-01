// SPDX-License-Identifier: AGPL-3.0-only

//! Magasin d'essai en mémoire. Partagé par les essais du moteur (`lyxal_dav`), sa cible de fuzzing
//! et les essais de l'hôte (`lyxal-groupware`), qui l'incluent par son chemin.

use async_trait::async_trait;
use jiff::Timestamp;
use lyxal_dav::{
    webdav::{
        BusyCalendar, BusyPage, BusyPerson, CalendarScope, Collection, Content, ContentRead,
        DavCondition, DavFailure, DavKind, DavProperty, DavResource, DavStatus, DavStore, ETag,
        ExpectedState, MemberPage, NewCollection, Object, PrincipalSearch, Privilege,
        PropertyChange, PropertyQuery, PropertyRefusal, PropertyValue, Proposed, Relocation,
        RelocationMode, ResourcePath, Rights, Stored, SyncChange, SyncPage, WriteRefusal,
    },
    xml::{XmlName, XmlNamespace, XmlNode, XmlStart, XmlValue},
    Address,
};
use std::{
    collections::BTreeMap,
    ops::Bound,
    sync::{Mutex, MutexGuard, PoisonError},
};

type Key = Vec<String>;

/// Ressource rangée.
#[derive(Clone)]
pub struct Node {
    pub kind: NodeKind,
    /// Propriétés, telles que reçues.
    pub properties: Vec<XmlValue>,
    /// Propriétés faites d'adresses.
    pub addresses: Vec<(XmlName, Vec<String>)>,
    /// Personne ne la voit, ni ce qu'elle contient.
    pub hidden: bool,
    pub read_only: bool,
    /// Dernier changement ; sert d'`ETag`, de date et de position dans la synchronisation.
    pub changed: u64,
    /// `Schedule-Tag` d'un objet qui a un organisateur.
    pub tagged: Option<u64>,
}

/// Personne dont on peut demander le temps.
#[derive(Clone)]
struct Person {
    addresses: Vec<Address>,
    calendars: Vec<String>,
    /// Texte de ses heures de travail.
    hours: Option<String>,
}

#[derive(Clone)]
pub enum NodeKind {
    Principal,
    Folder,
    /// Boîte de départ des invitations.
    Outbox,
    Calendar {
        id: u64,
    },
    AddressBook,
    Object {
        content: Vec<u8>,
    },
}

#[derive(Default)]
struct State {
    nodes: BTreeMap<Key, Node>,
    /// Membres supprimés, et quand.
    deleted: BTreeMap<Key, u64>,
    clock: u64,
    /// Écrit par « un autre » juste avant la prochaine écriture.
    rival: Vec<(ResourcePath, Node)>,
}

/// Magasin.
#[derive(Default)]
pub struct MemoryStore {
    state: Mutex<State>,
    /// Ressources au plus par page ; `0` : sans autre borne que leur poids.
    page: usize,
    /// Écrits par un autre juste avant la prochaine lecture de textes.
    late: Mutex<Vec<(String, String)>>,
    people: Mutex<Vec<Person>>,
}

pub fn dav(local: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::Dav, local)
}

pub fn path(text: &str) -> ResourcePath {
    ResourcePath::parse(text).unwrap()
}

/// Élément qui ne contient que ce texte.
pub fn text_value(name: XmlName, text: &str) -> XmlValue {
    XmlValue {
        start: XmlStart {
            name,
            attributes: Vec::new(),
        },
        children: vec![XmlNode::Text(text.to_string())],
    }
}

fn key(path: &ResourcePath) -> Key {
    path.segments().map(str::to_string).collect()
}

impl Node {
    pub fn new(kind: NodeKind) -> Self {
        Self {
            kind,
            properties: Vec::new(),
            addresses: Vec::new(),
            hidden: false,
            read_only: false,
            changed: 0,
            tagged: None,
        }
    }

    pub fn named(mut self, name: &str) -> Self {
        self.properties.push(text_value(dav("displayname"), name));
        self
    }

    fn is_collection(&self) -> bool {
        matches!(
            self.kind,
            NodeKind::Folder | NodeKind::Outbox | NodeKind::Calendar { .. } | NodeKind::AddressBook
        )
    }

    fn etag(&self) -> ETag {
        ETag::strong(format!("e{}", self.changed)).unwrap()
    }

    fn schedule_tag(&self) -> Option<ETag> {
        ETag::strong(format!("s{}", self.tagged?))
    }
}

impl State {
    fn tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }

    fn insert(&mut self, key: Key, mut node: Node) {
        node.changed = self.tick();
        if let NodeKind::Object { content } = &node.kind {
            let meeting = content.windows(9).any(|word| word == b"ORGANIZER");
            node.tagged = meeting.then_some(node.changed);
        }
        self.deleted.remove(&key);
        self.nodes.insert(key, node);
    }

    fn visible(&self, key: &[String]) -> Option<&Node> {
        let hidden = |length| {
            let parent = key.get(..length).and_then(|parent| self.nodes.get(parent));
            parent.is_some_and(|node| node.hidden)
        };
        if (1..=key.len()).any(hidden) {
            return None;
        }
        self.nodes.get(key)
    }

    fn under(&self, key: &[String]) -> Vec<Key> {
        let from = (Bound::Included(key.to_vec()), Bound::Unbounded);
        let all = self.nodes.range::<Key, _>(from).map(|(key, _)| key.clone());
        all.take_while(|other| other.starts_with(key)).collect()
    }

    fn remove(&mut self, key: &[String]) {
        for key in self.under(key).into_iter().rev() {
            self.nodes.remove(&key);
            let when = self.tick();
            self.deleted.insert(key, when);
        }
    }

    /// Dernier changement parmi les membres directs.
    fn sync_token(&self, key: &[String], id: u64) -> String {
        let member = |other: &&Key| other.len() == key.len() + 1 && other.starts_with(key);
        let live = self.under(key).into_iter();
        let live = live
            .filter(|key| member(&key))
            .map(|key| self.nodes[&key].changed);
        let gone = self.deleted.iter().filter(|(key, _)| member(key));
        let last = live.chain(gone.map(|(_, when)| *when)).max().unwrap_or(0);
        format!("{id}-{last}")
    }

    fn describe(&self, key: &[String], query: &PropertyQuery) -> Option<DavResource> {
        let node = self.visible(key)?;
        let address = ResourcePath::collection(key.iter().map(String::as_str)).unwrap();
        let address = match node.kind {
            NodeKind::Object { .. } => path(address.to_string().trim_end_matches('/')),
            _ => address,
        };
        let kind = match &node.kind {
            NodeKind::Principal => DavKind::Principal,
            NodeKind::Folder => DavKind::Collection(Collection {
                reports: [
                    "principal-property-search",
                    "principal-search-property-set",
                    "principal-match",
                ]
                .map(dav)
                .to_vec(),
                ..Collection::default()
            }),
            NodeKind::Outbox => DavKind::Collection(Collection {
                types: vec![XmlName::new(XmlNamespace::CalDav, "schedule-outbox")],
                ..Collection::default()
            }),
            NodeKind::Calendar { id } => DavKind::Collection(Collection {
                types: vec![XmlName::new(XmlNamespace::CalDav, "calendar")],
                reports: ["calendar-multiget", "calendar-query", "free-busy-query"]
                    .map(|name| XmlName::new(XmlNamespace::CalDav, name))
                    .to_vec(),
                zone: None,
                sync_token: Some(self.sync_token(key, *id)),
                leaf: true,
            }),
            NodeKind::AddressBook => DavKind::Collection(Collection {
                types: vec![XmlName::new(XmlNamespace::CardDav, "addressbook")],
                reports: ["addressbook-multiget", "addressbook-query"]
                    .map(|name| XmlName::new(XmlNamespace::CardDav, name))
                    .to_vec(),
                leaf: true,
                ..Collection::default()
            }),
            NodeKind::Object { content } => DavKind::Object(Object {
                content_type: match content.starts_with(b"BEGIN:VCARD") {
                    true => "text/vcard; charset=utf-8",
                    false => "text/calendar; charset=utf-8",
                }
                .to_string(),
                length: content.len() as u64,
                schedule_tag: node.schedule_tag(),
            }),
        };
        let mut properties: Vec<DavProperty> = Vec::new();
        for value in &node.properties {
            properties.push(DavProperty {
                name: value.start.name.clone(),
                value: PropertyValue::Element(value.clone()),
            });
        }
        for (name, all) in &node.addresses {
            properties.push(DavProperty {
                name: name.clone(),
                value: PropertyValue::Addresses(all.clone()),
            });
        }
        properties.retain(|property| query.wants(&property.name, true));
        let second = i64::try_from(1_700_000_000 + node.changed).unwrap();
        let date = Timestamp::from_second(second).unwrap();
        Some(DavResource {
            path: address,
            rights: if node.read_only {
                Rights::Read
            } else {
                Rights::Write
            },
            owner: None,
            etag: matches!(node.kind, NodeKind::Object { .. }).then(|| node.etag()),
            modified: Some(date),
            created: None,
            kind,
            properties,
        })
    }

    /// Avant chaque écriture : le rival passe, puis les états attendus sont recontrôlés.
    fn begin(&mut self, expected: &[ExpectedState]) -> Result<(), WriteRefusal> {
        if let Some((path, node)) = self.rival.pop() {
            self.insert(key(&path), node);
        }
        for ExpectedState { path, state } in expected {
            let nothing = PropertyQuery::Named(Vec::new());
            let same = match (state, self.describe(&key(path), &nothing)) {
                (None, None) => true,
                (Some(state), Some(now)) => {
                    let (token, tag) = match now.kind {
                        DavKind::Collection(collection) => (collection.sync_token, None),
                        DavKind::Object(object) => (None, object.schedule_tag),
                        _ => (None, None),
                    };
                    (state.etag.is_none() || state.etag == now.etag)
                        && (state.modified.is_none() || state.modified == now.modified)
                        && (state.sync_token.is_none() || state.sync_token == token)
                        && (state.schedule_tag.is_none() || state.schedule_tag == tag)
                }
                _ => false,
            };
            if !same {
                return Err(WriteRefusal::Changed);
            }
        }
        Ok(())
    }

    /// La collection qui reçoit `key`, visible et modifiable.
    fn receive(&self, key: &[String], collection: bool) -> Result<(), WriteRefusal> {
        let parent = &key[..key.len().saturating_sub(1)];
        match self.visible(parent).filter(|node| node.is_collection()) {
            None => Err(WriteRefusal::NoParent),
            // Rien que des objets dans un agenda ou un carnet
            Some(node)
                if collection
                    && matches!(node.kind, NodeKind::Calendar { .. } | NodeKind::AddressBook) =>
            {
                Err(WriteRefusal::Condition(DavCondition::CalendarLocation))
            }
            Some(node) if node.read_only => Err(denied(parent, Privilege::Bind)),
            // Nom pris par une ressource qu'elle ne voit pas
            Some(_) if self.nodes.get(key).is_some_and(|node| node.hidden) => {
                Err(denied(parent, Privilege::Bind))
            }
            Some(_) => self.removable(key),
        }
    }

    /// Rien d'invisible ne disparaît avec `key`.
    fn removable(&self, key: &[String]) -> Result<(), WriteRefusal> {
        let mut under = self.under(key).into_iter();
        match under.find(|key| self.nodes[key].hidden) {
            Some(_) => Err(denied(key, Privilege::Unbind)),
            None => Ok(()),
        }
    }
}

fn denied(key: &[String], privilege: Privilege) -> WriteRefusal {
    let path = ResourcePath::collection(key.iter().map(String::as_str)).unwrap();
    WriteRefusal::Denied(vec![(path, privilege)])
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pages de `page` ressources au plus.
    pub fn paged(page: usize) -> Self {
        Self {
            page,
            ..Self::default()
        }
    }

    /// Range une ressource, ses parents absents créés en dossiers.
    pub fn add(&self, address: &str, node: Node) {
        let mut state = self.lock();
        let key = key(&path(address));
        for length in 1..key.len() {
            if !state.nodes.contains_key(&key[..length]) {
                state.insert(key[..length].to_vec(), Node::new(NodeKind::Folder));
            }
        }
        state.insert(key, node);
    }

    pub fn add_object(&self, address: &str, content: &str) {
        let content = content.as_bytes().to_vec();
        self.add(address, Node::new(NodeKind::Object { content }));
    }

    /// Fait écrire `content` par un autre juste avant la prochaine lecture de textes.
    pub fn before_contents(&self, address: &str, content: &str) {
        let mut late = self.late.lock().unwrap_or_else(PoisonError::into_inner);
        late.push((address.to_string(), content.to_string()));
    }

    /// Personne qui se laisse interroger ; la première est celle qui demande.
    pub fn add_person(&self, addresses: &[&str], calendars: &[&str]) {
        let addresses = addresses.iter().map(|one| Address::new(one).unwrap());
        let calendars = calendars.iter().map(|one| one.to_string());
        let mut people = self.people.lock().unwrap_or_else(PoisonError::into_inner);
        people.push(Person {
            addresses: addresses.collect(),
            calendars: calendars.collect(),
            hours: None,
        });
    }

    /// Heures de travail de la dernière personne ajoutée.
    pub fn set_hours(&self, text: &str) {
        let mut people = self.people.lock().unwrap_or_else(PoisonError::into_inner);
        people.last_mut().unwrap().hours = Some(text.to_string());
    }

    /// Range `content` comme le fait la réponse d'un invité : l'`ETag` change, pas le
    /// `Schedule-Tag`.
    pub fn answer(&self, address: &str, content: &str) {
        let mut state = self.lock();
        let changed = state.tick();
        let node = state.nodes.get_mut(&key(&path(address))).unwrap();
        node.kind = NodeKind::Object {
            content: content.as_bytes().to_vec(),
        };
        node.changed = changed;
    }

    pub fn remove(&self, address: &str) {
        self.lock().remove(&key(&path(address)));
    }

    pub fn edit(&self, address: &str, edit: impl FnOnce(&mut Node)) {
        edit(self.lock().nodes.get_mut(&key(&path(address))).unwrap());
    }

    /// Fait écrire `content` par un autre juste avant la prochaine écriture.
    pub fn rival(&self, address: &str, content: &str) {
        let content = content.as_bytes().to_vec();
        self.rival_node(address, Node::new(NodeKind::Object { content }));
    }

    /// Le même, avec une ressource quelconque.
    pub fn rival_node(&self, address: &str, node: Node) {
        self.lock().rival.push((path(address), node));
    }

    /// Texte rangé.
    pub fn text(&self, address: &str) -> Option<String> {
        match &self.lock().nodes.get(&key(&path(address)))?.kind {
            NodeKind::Object { content } => Some(String::from_utf8(content.clone()).unwrap()),
            _ => None,
        }
    }

    /// Adresses rangées sous celle-ci, avec leur `ETag`.
    pub fn members_of(&self, address: &str) -> BTreeMap<String, String> {
        let state = self.lock();
        let parent = key(&path(address));
        let nothing = PropertyQuery::Named(Vec::new());
        let keys = state.under(&parent).into_iter();
        keys.filter(|key| key.len() == parent.len() + 1)
            .filter_map(|key| state.describe(&key, &nothing))
            .map(|one| (one.path.to_string(), one.etag.unwrap().to_string()))
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Garde le début de `all` qui tient dans une page ; vrai s'il en reste.
    fn cut<T>(&self, all: &mut Vec<T>, max: usize, weight: impl Fn(&T) -> usize) -> bool {
        let count = all.len();
        let mut total = 0;
        let mut kept = 0;
        while let Some(one) = all.get(kept) {
            total += weight(one);
            if kept > 0 && (total > max || kept == self.page) {
                break;
            }
            kept += 1;
        }
        all.truncate(kept);
        kept < count
    }
}

#[async_trait]
impl DavStore for MemoryStore {
    async fn read(
        &self,
        paths: &[ResourcePath],
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Vec<Option<DavResource>>, DavFailure> {
        let state = self.lock();
        let mut found = Vec::new();
        let mut total = 0;
        for path in paths {
            let one = state.describe(&key(path), query);
            total += one.as_ref().map_or(0, DavResource::weight);
            if !found.is_empty() && (total > max_bytes || found.len() == self.page) {
                break;
            }
            found.push(one);
        }
        Ok(found)
    }

    async fn calendar_owner(&self, _calendar: &ResourcePath) -> Result<Vec<Address>, DavFailure> {
        let people = self.people.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(people
            .first()
            .map(|one| one.addresses.clone())
            .unwrap_or_default())
    }

    async fn busy_people(
        &self,
        _outbox: &ResourcePath,
        organizer: &Address,
        guests: &[Address],
    ) -> Result<Option<Vec<Option<BusyPerson>>>, DavFailure> {
        let people = self.people.lock().unwrap_or_else(PoisonError::into_inner);
        if !people
            .first()
            .is_some_and(|one| one.addresses.contains(organizer))
        {
            return Ok(None);
        }
        let person = |guest| {
            let person = people
                .iter()
                .position(|one| one.addresses.contains(guest))?;
            let Person {
                addresses,
                calendars,
                hours,
            } = people.get(person)?;
            let calendar = |key: &String| BusyCalendar {
                key: key.clone(),
                zone: None,
                attending: key.contains("/reunions/"),
            };
            Some(BusyPerson {
                addresses: addresses.clone(),
                calendars: calendars.iter().map(calendar).collect(),
                availability: hours.as_ref().map(|_| person.to_string()),
            })
        };
        Ok(Some(guests.iter().map(person).collect()))
    }

    /// Répond d'après le titre de la demande : la planification a ses propres essais.
    async fn propose(&self, _outbox: &ResourcePath, asked: &str) -> Result<Proposed, DavFailure> {
        Ok(match asked {
            _ if asked.contains("SUMMARY:inconnue") => Proposed::Unknown,
            _ if asked.contains("SUMMARY:trop") => Proposed::Full,
            _ if asked.contains("SUMMARY:interdite") => {
                Proposed::Refused(DavCondition::ValidSchedulingMessage)
            }
            _ if asked.contains("SUMMARY:autre") => Proposed::Refused(DavCondition::ValidOrganizer),
            _ => Proposed::Sent {
                recipient: Address::new("anne@lyxal.test").unwrap(),
                status: "1.2;Delivered",
            },
        })
    }

    async fn busy_availability(
        &self,
        _outbox: &ResourcePath,
        availability: &str,
    ) -> Result<Option<String>, DavFailure> {
        let people = self.people.lock().unwrap_or_else(PoisonError::into_inner);
        let person = people.get(availability.parse::<usize>().unwrap());
        Ok(person.and_then(|one| one.hours.clone()))
    }

    /// Tous les textes : le magasin peut ignorer la période.
    async fn busy_texts(
        &self,
        _outbox: &ResourcePath,
        calendar: &str,
        _: (Timestamp, Timestamp),
        after: Option<&str>,
        max_bytes: usize,
    ) -> Result<BusyPage, DavFailure> {
        let state = self.lock();
        let parent = key(&path(calendar));
        let mut texts = Vec::new();
        for key in state.under(&parent) {
            let name = key.last().cloned().unwrap_or_default();
            if key.len() == parent.len() + 1 && after.is_none_or(|after| *name > *after) {
                if let NodeKind::Object { content } = &state.nodes[&key].kind {
                    texts.push((name, String::from_utf8_lossy(content).into_owned()));
                }
            }
        }
        let more = self.cut(&mut texts, max_bytes, |one| one.1.len());
        let next = texts.last().filter(|_| more).map(|one| one.0.clone());
        let texts = texts.into_iter().map(|one| one.1).collect();
        Ok(BusyPage { texts, next })
    }

    async fn contents(
        &self,
        paths: &[ResourcePath],
        max_bytes: usize,
    ) -> Result<Vec<ContentRead>, DavFailure> {
        let late = std::mem::take(&mut *self.late.lock().unwrap_or_else(PoisonError::into_inner));
        for (address, content) in late {
            self.add_object(&address, &content);
        }
        let state = self.lock();
        let content = |path: &ResourcePath| {
            let resource = state.describe(&key(path), &PropertyQuery::Named(Vec::new()))?;
            match &state.visible(&key(path))?.kind {
                NodeKind::Object { content } => Some((resource, content)),
                _ => None,
            }
        };
        let (mut read, mut left) = (Vec::new(), max_bytes);
        for path in paths {
            let Some((resource, bytes)) = content(path) else {
                read.push(ContentRead::Absent);
                continue;
            };
            let Some(rest) = left.checked_sub(bytes.len()) else {
                read.push(ContentRead::TooLong(bytes.len()));
                break;
            };
            left = rest;
            let bytes = bytes.clone();
            read.push(ContentRead::Found(Box::new(Content { resource, bytes })));
        }
        Ok(read)
    }

    /// La sorte seulement : le magasin peut ignorer la période.
    async fn candidates(
        &self,
        collection: &ResourcePath,
        scope: &CalendarScope,
        after: Option<&str>,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        let mut after = after.map(str::to_string);
        loop {
            let page = self.members(collection, after.as_deref(), query, max_bytes);
            let mut page = page.await?;
            let last = page
                .members
                .last()
                .and_then(|one| one.path.segments().last());
            after = last.map(str::to_string);
            let state = self.lock();
            page.members.retain(|member| {
                let kind = state.visible(&key(&member.path)).map(|node| &node.kind);
                let Some(NodeKind::Object { content }) = kind else {
                    return false;
                };
                let text = String::from_utf8_lossy(content);
                let wanted = scope.component.as_ref();
                wanted.is_none_or(|kind| text.contains(&format!("BEGIN:{kind}")))
            });
            if !page.members.is_empty() || !page.more {
                return Ok(page);
            }
        }
    }

    async fn compute(&self, work: Box<dyn FnOnce() + Send>) -> Result<(), DavFailure> {
        work();
        Ok(())
    }

    async fn members(
        &self,
        collection: &ResourcePath,
        after: Option<&str>,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        let state = self.lock();
        let parent = key(collection);
        let mut from = parent.clone();
        from.extend(after.map(str::to_string));
        let range = (Bound::Excluded(from), Bound::Unbounded);
        let nodes = state.nodes.range::<Key, _>(range);
        let mut members = Vec::new();
        let mut total = 0;
        let mut more = false;
        for (key, _) in nodes.take_while(|(key, _)| key.starts_with(&parent)) {
            if key.len() != parent.len() + 1 {
                continue;
            }
            let Some(member) = state.describe(key, query) else {
                continue;
            };
            total += member.weight();
            if !members.is_empty() && (total > max_bytes || members.len() == self.page) {
                more = true;
                break;
            }
            members.push(member);
        }
        Ok(MemberPage { members, more })
    }

    async fn changes(
        &self,
        collection: &ResourcePath,
        since: Option<&str>,
        limit: usize,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Option<SyncPage>, DavFailure> {
        let mut state = self.lock();
        // Un autre écrit entre deux pages d'une même réponse.
        if since.is_some_and(|token| token.split('-').count() == 3) {
            if let Some((path, node)) = state.rival.pop() {
                state.insert(key(&path), node);
            }
        }
        let parent = key(collection);
        let Some(NodeKind::Calendar { id }) = state.visible(&parent).map(|node| &node.kind) else {
            return Ok(None);
        };
        let current = state.sync_token(&parent, *id);
        let read = |token: &str| -> Option<Vec<u64>> {
            token.split('-').map(|part| part.parse().ok()).collect()
        };
        let Some(&[_, last]) = read(&current).as_deref() else {
            return Err(DavFailure::Store);
        };
        let (from, until) = match since.map(read) {
            None => (0, last),
            Some(Some(token)) if token.first() == Some(id) => match token.as_slice() {
                [_, from] if *from <= last => (*from, last),
                [_, from, until] if from <= until && *until <= last => (*from, *until),
                _ => return Ok(None),
            },
            Some(_) => return Ok(None),
        };
        let member = |key: &Key| key.len() == parent.len() + 1 && key.starts_with(&parent);
        let inside = |when: u64| when > from && when <= until;
        let live = state
            .nodes
            .iter()
            .filter(|(key, node)| member(key) && inside(node.changed));
        let mut changes: Vec<(u64, SyncChange)> = live
            .filter_map(|(key, node)| {
                let resource = state.describe(key, query)?;
                let path = resource.path.clone();
                let resource = Some(resource);
                Some((node.changed, SyncChange { path, resource }))
            })
            .collect();
        let gone = state
            .deleted
            .iter()
            .filter(|(key, when)| member(key) && inside(**when));
        changes.extend(gone.filter(|_| since.is_some()).map(|(key, when)| {
            let all = ResourcePath::collection(key.iter().map(String::as_str)).unwrap();
            let path = path(all.to_string().trim_end_matches('/'));
            let resource = None;
            (*when, SyncChange { path, resource })
        }));
        changes.sort_by_key(|(when, _)| *when);
        let weight = |(_, change): &(u64, SyncChange)| {
            change.resource.as_ref().map_or(0, DavResource::weight)
        };
        let mut more = self.cut(&mut changes, max_bytes, weight);
        if changes.len() > limit {
            changes.truncate(limit);
            more = true;
        }
        let token = match changes.last() {
            Some((reached, _)) if more => format!("{id}-{reached}-{until}"),
            _ => format!("{id}-{until}"),
        };
        Ok(Some(SyncPage {
            changes: changes.into_iter().map(|(_, change)| change).collect(),
            token,
            more,
        }))
    }

    fn searchable(&self) -> Vec<(XmlName, &'static str)> {
        vec![(dav("displayname"), "Nom")]
    }

    async fn search(
        &self,
        search: &PrincipalSearch,
        query: &PropertyQuery,
        limit: usize,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        let state = self.lock();
        let matches = |node: &Node| {
            let mut criteria = search.criteria.iter().map(|criterion| {
                let text = criterion.text.to_lowercase();
                criterion.properties.iter().all(|name| {
                    let mut named = node.properties.iter().filter(|one| one.start.name == *name);
                    named.any(|one| one.text().to_lowercase().contains(&text))
                })
            });
            if search.any {
                criteria.any(|found| found)
            } else {
                criteria.all(|found| found)
            }
        };
        let people = state.nodes.iter().filter(|(key, node)| {
            // L'organisation de la personne connectée : `alpha`.
            matches!(node.kind, NodeKind::Principal)
                && key
                    .get(1)
                    .is_some_and(|organization| organization == "alpha")
                && matches(node)
        });
        let found = people.filter_map(|(key, _)| state.describe(key, query));
        let mut members: Vec<_> = found.take(limit + 1).collect();
        let cut = self.cut(&mut members, max_bytes, DavResource::weight);
        let more = cut || members.len() > limit;
        members.truncate(limit);
        Ok(MemberPage { members, more })
    }

    async fn put(
        &self,
        path: &ResourcePath,
        content: &[u8],
        content_type: Option<&str>,
        expected: &[ExpectedState],
    ) -> Result<Result<Stored, WriteRefusal>, DavFailure> {
        let mut state = self.lock();
        let mut write = || {
            state.begin(expected)?;
            let key = key(path);
            let existing = state.visible(&key).cloned();
            match &existing {
                Some(node) if !matches!(node.kind, NodeKind::Object { .. }) => {
                    return Err(WriteRefusal::NotAllowed)
                }
                Some(node) if node.read_only => {
                    return Err(WriteRefusal::Denied(vec![(
                        path.clone(),
                        Privilege::WriteContent,
                    )]))
                }
                Some(_) => {}
                None => state.receive(&key, false)?,
            }
            if content_type.is_some_and(|kind| kind.starts_with("image/")) {
                return Err(WriteRefusal::Condition(DavCondition::NeedPrivileges(
                    Vec::new(),
                )));
            }
            if content.len() > 1024 * 1024 {
                return Err(WriteRefusal::Full);
            }
            // Un texte sans fin de ligne est complété : rangé autrement que reçu.
            let mut stored = content.to_vec();
            let same = stored.ends_with(b"\n");
            if !same {
                stored.push(b'\n');
            }
            let mut node = Node::new(NodeKind::Object { content: stored });
            node.properties = existing
                .iter()
                .flat_map(|node| node.properties.clone())
                .collect();
            state.insert(key.clone(), node);
            Ok(Stored {
                created: existing.is_none(),
                etag: same.then(|| state.nodes[&key].etag()),
                schedule_tag: state.nodes[&key].schedule_tag(),
            })
        };
        Ok(write())
    }

    async fn delete(
        &self,
        path: &ResourcePath,
        expected: &[ExpectedState],
        _reply: bool,
    ) -> Result<Result<(), WriteRefusal>, DavFailure> {
        let mut state = self.lock();
        let mut write = || {
            state.begin(expected)?;
            let key = key(path);
            let node = state.visible(&key).ok_or(WriteRefusal::NotFound)?;
            if matches!(node.kind, NodeKind::Principal) {
                return Err(WriteRefusal::NotAllowed);
            }
            let parent = &key[..key.len().saturating_sub(1)];
            if node.read_only || state.visible(parent).is_none_or(|node| node.read_only) {
                return Err(denied(parent, Privilege::Unbind));
            }
            state.removable(&key)?;
            state.remove(&key);
            Ok(())
        };
        Ok(write())
    }

    async fn relocate(
        &self,
        relocation: &Relocation,
        expected: &[ExpectedState],
    ) -> Result<Result<Stored, WriteRefusal>, DavFailure> {
        let mut state = self.lock();
        let mut write = || {
            state.begin(expected)?;
            let (from, to) = (key(&relocation.from), key(&relocation.to));
            let moved = state.visible(&from).ok_or(WriteRefusal::NotFound)?;
            if matches!(moved.kind, NodeKind::Principal) {
                return Err(WriteRefusal::NotAllowed);
            }
            if moved.read_only && relocation.mode == RelocationMode::Move {
                return Err(denied(&from[..from.len() - 1], Privilege::Unbind));
            }
            state.receive(&to, moved.is_collection())?;
            if relocation.mode == RelocationMode::Move {
                state.removable(&from)?;
            }
            let created = !state.nodes.contains_key(&to);
            if !created && !relocation.overwrite {
                return Err(WriteRefusal::Exists);
            }
            state.remove(&to);
            let mut keys = state.under(&from);
            if relocation.mode == RelocationMode::CopyAlone {
                keys.truncate(1);
            }
            for old in keys {
                let mut node = state.nodes[&old].clone();
                if let NodeKind::Calendar { id } = &mut node.kind {
                    *id = state.tick();
                }
                let new = to.iter().chain(&old[from.len()..]).cloned().collect();
                state.insert(new, node);
            }
            if relocation.mode == RelocationMode::Move {
                state.remove(&from);
            }
            Ok(Stored {
                created,
                etag: None,
                schedule_tag: state.nodes[&to].schedule_tag(),
            })
        };
        Ok(write())
    }

    async fn create_collection(
        &self,
        collection: &NewCollection,
        expected: &[ExpectedState],
    ) -> Result<Result<(), WriteRefusal>, DavFailure> {
        let mut state = self.lock();
        let mut write = || {
            state.begin(expected)?;
            let key = key(&collection.path);
            if state.visible(&key).is_some() {
                return Err(WriteRefusal::Exists);
            }
            state.receive(&key, true)?;
            let kind = match collection.types.as_slice() {
                [] => NodeKind::Folder,
                [name] if name.is(&XmlNamespace::CalDav, "calendar") => {
                    NodeKind::Calendar { id: state.tick() }
                }
                _ => {
                    return Err(WriteRefusal::Properties(vec![PropertyRefusal {
                        name: dav("resourcetype"),
                        status: DavStatus::Forbidden,
                        condition: Some(DavCondition::ValidResourceType),
                    }]))
                }
            };
            let mut node = Node::new(kind);
            node.properties = collection.properties.clone();
            refuse_impossible(node.properties.iter().map(|one| &one.start.name))?;
            state.insert(key, node);
            Ok(())
        };
        Ok(write())
    }

    async fn update_properties(
        &self,
        path: &ResourcePath,
        changes: &[PropertyChange],
        expected: &[ExpectedState],
    ) -> Result<Result<(), WriteRefusal>, DavFailure> {
        let mut state = self.lock();
        let mut write = || {
            state.begin(expected)?;
            let key = key(path);
            let node = state.visible(&key).ok_or(WriteRefusal::NotFound)?;
            if node.read_only {
                let missing = vec![(path.clone(), Privilege::WriteProperties)];
                return Err(WriteRefusal::Denied(missing));
            }
            let mut properties = node.properties.clone();
            for change in changes {
                let (name, value) = match change {
                    PropertyChange::Set(value) => (&value.start.name, Some(value)),
                    PropertyChange::Remove(name) => (name, None),
                };
                refuse_impossible([name].into_iter())?;
                properties.retain(|one| one.start.name != *name);
                properties.extend(value.cloned());
            }
            if let Some(node) = state.nodes.get_mut(&key) {
                node.properties = properties;
            }
            Ok(())
        };
        Ok(write())
    }
}

/// Une propriété nommée `impossible` ne se range pas.
fn refuse_impossible<'n>(names: impl Iterator<Item = &'n XmlName>) -> Result<(), WriteRefusal> {
    let refused: Vec<_> = names
        .filter(|name| name.local() == "impossible")
        .map(|name| PropertyRefusal {
            name: name.clone(),
            status: DavStatus::Conflict,
            condition: None,
        })
        .collect();
    if refused.is_empty() {
        Ok(())
    } else {
        Err(WriteRefusal::Properties(refused))
    }
}
