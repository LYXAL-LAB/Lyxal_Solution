// SPDX-License-Identifier: AGPL-3.0-only

//! Magasin du site : les adresses fixes (racine, personnes) et, sous leur segment, les magasins
//! des services. Le moteur de `lyxal_dav` ne voit qu'un magasin.
//!
//! Les adresses fixes ne contiennent aucune donnée et ne se modifient pas.

use super::{DavOwner, DavService};
use crate::login::UserSession;
use async_trait::async_trait;
use jiff::Timestamp;
use lyxal_dav::webdav::{
    BusyPage, BusyPerson, CalendarScope, Collection, ContentRead, DavFailure, DavKind, DavProperty,
    DavResource, DavStore, ExpectedState, MemberPage, NewCollection, PrincipalSearch, Privilege,
    PropertyChange, PropertyQuery, PropertyValue, Proposed, Relocation, ResourcePath, Rights,
    Stored, SyncPage, WriteRefusal,
};
use lyxal_dav::xml::{XmlName, XmlNamespace};
use lyxal_dav::Address;
use lyxal_mail::login::LoginRefusal;
use std::sync::{Arc, OnceLock};
use surrealdb::types::{RecordId, RecordIdKey};
use tokio::sync::Mutex;

/// Premier segment de toutes les adresses.
pub(super) const ROOT: &str = "dav";
/// Segment des personnes.
const PRINCIPALS: &str = "principals";

/// Site vu par la personne connectée.
pub(super) struct Site {
    root: ResourcePath,
    pub(super) principals: ResourcePath,
    pub(super) principal: ResourcePath,
    /// Services que ses droits lui ouvrent, et l'adresse de son dossier personnel dans chacun.
    services: Vec<(Arc<DavService>, DavOwner)>,
    organization: String,
    session: Mutex<UserSession>,
    /// Pourquoi la session de la personne n'a pas été ouverte.
    pub(super) refusal: Arc<OnceLock<LoginRefusal>>,
}

/// Ce que désigne une adresse.
enum Place<'s> {
    /// Adresse fixe.
    Fixed(&'s ResourcePath),
    /// Sous le segment de ce service, dossiers personnels compris.
    Service(&'s DavService, &'s DavOwner),
    /// Inconnue, autre organisation, autre personne ou service sans droit : rien ne les distingue.
    Nothing,
}

impl Site {
    /// Site d'une session, avec `services` ; `None` sans personne ni organisation.
    pub(super) fn new(session: UserSession, services: Vec<Arc<DavService>>) -> Option<Self> {
        let issued = session.session();
        let (member_of, person) = (issued.organization.clone()?, issued.identity.clone()?);
        let organization = key(&member_of)?;
        let identity = key(&person)?;
        let own = |segment| ResourcePath::collection([ROOT, &organization, segment, &identity]);
        let principal = own(PRINCIPALS)?;
        let mut opened = Vec::new();
        for service in services {
            let owner = DavOwner {
                identity: person.clone(),
                organization: member_of.clone(),
                home: own(service.segment)?,
                principal: principal.clone(),
            };
            opened.push((service, owner));
        }
        Some(Self {
            root: ResourcePath::collection([ROOT])?,
            principals: ResourcePath::collection([ROOT, &organization, PRINCIPALS])?,
            principal,
            services: opened,
            organization,
            session: Mutex::new(session),
            refusal: Arc::default(),
        })
    }

    fn place(&self, path: &ResourcePath) -> Place<'_> {
        let fixed = [&self.root, &self.principals, &self.principal];
        if let Some(found) = fixed.into_iter().find(|fixed| fixed.is_same(path)) {
            return Place::Fixed(found);
        }
        let segments: Vec<&str> = path.segments().collect();
        if let [ROOT, organization, segment, _, ..] = segments.as_slice() {
            let mut services = self.services.iter();
            if let Some((service, owner)) = services.find(|(service, _)| {
                *organization == self.organization && *segment == service.segment
            }) {
                return Place::Service(service, owner);
            }
        }
        Place::Nothing
    }

    /// Modèle de l'adresse, pour les mesures.
    pub(super) fn route(&self, path: &ResourcePath) -> &'static str {
        match self.place(path) {
            Place::Fixed(fixed) if fixed.is_same(&self.root) => "root",
            Place::Fixed(_) => "principal",
            Place::Service(..) => match path.segments().len() {
                4 => "home",
                5 => "collection",
                _ => "object",
            },
            Place::Nothing => "other",
        }
    }

    /// Magasin de `service`, ouvert au premier besoin, au nom de la personne.
    async fn open(
        &self,
        service: &DavService,
        owner: &DavOwner,
    ) -> Result<Arc<dyn DavStore>, DavFailure> {
        // Le refus est déjà au journal
        let client = self.session.lock().await.client().await;
        let client = client.map_err(|refusal| {
            // Un seul refus suffit : la requête s'arrête au premier
            let _ = self.refusal.set(refusal);
            DavFailure::Store
        })?;
        Ok((service.store)(client, owner))
    }

    async fn service(&self, path: &ResourcePath) -> Result<Option<Arc<dyn DavStore>>, DavFailure> {
        match self.place(path) {
            Place::Service(service, owner) => self.open(service, owner).await.map(Some),
            _ => Ok(None),
        }
    }

    async fn describe(
        &self,
        path: &ResourcePath,
        query: &PropertyQuery,
    ) -> Result<DavResource, DavFailure> {
        let mut properties = Vec::new();
        let own = path.is_same(&self.principal);
        let kind = if own {
            for (service, owner) in &self.services {
                if query.wants(&service.home, false) {
                    properties.push(DavProperty {
                        name: service.home.clone(),
                        value: PropertyValue::Addresses(vec![owner.home.to_string()]),
                    });
                }
                let store = self.open(service, owner).await?;
                properties.extend(store.principal(query).await?);
            }
            DavKind::Principal
        } else {
            let mut collection = Collection::default();
            if path.is_same(&self.principals) {
                let report = XmlName::new(XmlNamespace::Dav, "principal-match");
                collection.reports.push(report);
            }
            DavKind::Collection(collection)
        };
        Ok(DavResource {
            path: path.clone(),
            kind,
            rights: Rights::Read,
            owner: own.then(|| self.principal.clone()),
            etag: None,
            modified: None,
            created: None,
            properties,
        })
    }

    /// Pourquoi rien ne s'écrit à cette adresse, qui n'est pas celle d'un service.
    fn refusal(&self, path: &ResourcePath, privilege: Privilege) -> WriteRefusal {
        let denied =
            |path: &ResourcePath, privilege| WriteRefusal::Denied(vec![(path.clone(), privilege)]);
        if let Place::Fixed(fixed) = self.place(path) {
            return denied(fixed, privilege);
        }
        let segments: Vec<&str> = path.segments().collect();
        let parent = segments.split_last().map(|(_, parent)| parent.to_vec());
        let parent = parent.and_then(ResourcePath::collection);
        match parent.as_ref().map(|parent| self.place(parent)) {
            // Une personne n'est pas une collection
            Some(Place::Fixed(parent)) if !parent.is_same(&self.principal) => {
                denied(parent, Privilege::Bind)
            }
            _ => WriteRefusal::NoParent,
        }
    }

    /// Refus d'une écriture sur une ressource qui doit exister.
    fn unchangeable(&self, path: &ResourcePath, privilege: Privilege) -> WriteRefusal {
        match self.place(path) {
            Place::Nothing => WriteRefusal::NotFound,
            _ => self.refusal(path, privilege),
        }
    }
}

/// Clé d'un enregistrement, telle qu'elle figure dans une adresse.
fn key(record: &RecordId) -> Option<String> {
    match &record.key {
        RecordIdKey::String(key) => Some(key.clone()),
        RecordIdKey::Number(key) => Some(key.to_string()),
        _ => None,
    }
}

#[async_trait]
impl DavStore for Site {
    async fn read(
        &self,
        paths: &[ResourcePath],
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Vec<Option<DavResource>>, DavFailure> {
        // Le début des adresses qui va au même endroit ; le moteur demande la suite
        let Some(Place::Service(first, owner)) = paths.first().map(|path| self.place(path)) else {
            let mut found = Vec::new();
            for path in paths {
                match self.place(path) {
                    Place::Fixed(fixed) => found.push(Some(self.describe(fixed, query).await?)),
                    Place::Nothing => found.push(None),
                    Place::Service(..) => break,
                }
            }
            return Ok(found);
        };
        let same = paths.iter().take_while(
            |path| matches!(self.place(path), Place::Service(other, _) if std::ptr::eq(first, other)),
        );
        let own = paths.get(..same.count()).unwrap_or_default();
        self.open(first, owner)
            .await?
            .read(own, query, max_bytes)
            .await
    }

    async fn contents(
        &self,
        paths: &[ResourcePath],
        max_bytes: usize,
    ) -> Result<Vec<ContentRead>, DavFailure> {
        let mut found = Vec::with_capacity(paths.len());
        let mut left = max_bytes;
        while let Some(path) = paths.get(found.len()) {
            let Place::Service(first, owner) = self.place(path) else {
                found.push(ContentRead::Absent);
                continue;
            };
            let rest = paths.get(found.len()..).unwrap_or_default();
            let same = rest.iter().take_while(
                |path| matches!(self.place(path), Place::Service(other, _) if std::ptr::eq(first, other)),
            );
            let own = rest.get(..same.count()).unwrap_or_default();
            let read = self.open(first, owner).await?.contents(own, left).await?;
            let cut = matches!(read.last(), Some(ContentRead::TooLong(_)));
            if read.len() > own.len() || (read.len() < own.len() && !cut) {
                return Err(DavFailure::Store);
            }
            left = read.iter().fold(left, |left, one| match one {
                ContentRead::Found(content) => left.saturating_sub(content.bytes.len()),
                _ => left,
            });
            found.extend(read);
            if cut {
                break;
            }
        }
        Ok(found)
    }

    async fn candidates(
        &self,
        collection: &ResourcePath,
        scope: &CalendarScope,
        after: Option<&str>,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        match self.service(collection).await? {
            Some(store) => {
                let page = store.candidates(collection, scope, after, query, max_bytes);
                page.await
            }
            None => Ok(MemberPage {
                members: Vec::new(),
                more: false,
            }),
        }
    }

    async fn calendar_owner(&self, calendar: &ResourcePath) -> Result<Vec<Address>, DavFailure> {
        let store = self.service(calendar).await?.ok_or(DavFailure::Store)?;
        store.calendar_owner(calendar).await
    }

    async fn busy_people(
        &self,
        outbox: &ResourcePath,
        organizer: &Address,
        guests: &[Address],
    ) -> Result<Option<Vec<Option<BusyPerson>>>, DavFailure> {
        let store = self.service(outbox).await?.ok_or(DavFailure::Store)?;
        store.busy_people(outbox, organizer, guests).await
    }

    async fn busy_texts(
        &self,
        outbox: &ResourcePath,
        calendar: &str,
        period: (Timestamp, Timestamp),
        after: Option<&str>,
        max_bytes: usize,
    ) -> Result<BusyPage, DavFailure> {
        let store = self.service(outbox).await?.ok_or(DavFailure::Store)?;
        let page = store.busy_texts(outbox, calendar, period, after, max_bytes);
        page.await
    }

    async fn propose(&self, outbox: &ResourcePath, asked: &str) -> Result<Proposed, DavFailure> {
        let store = self.service(outbox).await?.ok_or(DavFailure::Store)?;
        store.propose(outbox, asked).await
    }

    async fn busy_availability(
        &self,
        outbox: &ResourcePath,
        availability: &str,
    ) -> Result<Option<String>, DavFailure> {
        let store = self.service(outbox).await?.ok_or(DavFailure::Store)?;
        store.busy_availability(outbox, availability).await
    }

    async fn compute(&self, work: Box<dyn FnOnce() + Send>) -> Result<(), DavFailure> {
        let done = tokio::task::spawn_blocking(work).await;
        done.map_err(|_| DavFailure::Store)
    }

    async fn members(
        &self,
        collection: &ResourcePath,
        after: Option<&str>,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        if let Some(store) = self.service(collection).await? {
            return store.members(collection, after, query, max_bytes).await;
        }
        // La personne ne voit qu'elle-même
        let own = collection.is_same(&self.principals) && after.is_none();
        let own = match own {
            true => Some(self.describe(&self.principal, query).await?),
            false => None,
        };
        Ok(MemberPage {
            members: own.into_iter().collect(),
            more: false,
        })
    }

    async fn changes(
        &self,
        collection: &ResourcePath,
        since: Option<&str>,
        limit: usize,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Option<SyncPage>, DavFailure> {
        let Some(store) = self.service(collection).await? else {
            return Ok(None);
        };
        store
            .changes(collection, since, limit, query, max_bytes)
            .await
    }

    /// Aucune : l'annuaire de l'organisation n'est pas encore servi.
    fn searchable(&self) -> Vec<(XmlName, &'static str)> {
        Vec::new()
    }

    async fn search(
        &self,
        _search: &PrincipalSearch,
        _query: &PropertyQuery,
        _limit: usize,
        _max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        Ok(MemberPage {
            members: Vec::new(),
            more: false,
        })
    }

    async fn put(
        &self,
        path: &ResourcePath,
        content: &[u8],
        content_type: Option<&str>,
        expected: &[ExpectedState],
    ) -> Result<Result<Stored, WriteRefusal>, DavFailure> {
        match self.service(path).await? {
            Some(store) => store.put(path, content, content_type, expected).await,
            None => Ok(Err(self.refusal(path, Privilege::WriteContent))),
        }
    }

    async fn delete(
        &self,
        path: &ResourcePath,
        expected: &[ExpectedState],
        reply: bool,
    ) -> Result<Result<(), WriteRefusal>, DavFailure> {
        match self.service(path).await? {
            Some(store) => store.delete(path, expected, reply).await,
            None => Ok(Err(self.unchangeable(path, Privilege::Unbind))),
        }
    }

    async fn relocate(
        &self,
        relocation: &Relocation,
        expected: &[ExpectedState],
    ) -> Result<Result<Stored, WriteRefusal>, DavFailure> {
        let (from, to) = (&relocation.from, &relocation.to);
        let Place::Service(source, owner) = self.place(from) else {
            return Ok(Err(self.unchangeable(from, Privilege::Unbind)));
        };
        let store = self.open(source, owner).await?;
        if matches!(self.place(to), Place::Service(other, _) if std::ptr::eq(source, other)) {
            return store.relocate(relocation, expected).await;
        }
        let nothing = PropertyQuery::Named(Vec::new());
        let found = store.read(std::slice::from_ref(from), &nothing, 1).await?;
        Ok(Err(match found.first() {
            Some(Some(_)) => match self.place(to) {
                // D'un service à l'autre : un rendez-vous n'a pas sa place parmi les contacts
                Place::Service(..) => WriteRefusal::Denied(vec![(to.clone(), Privilege::Bind)]),
                _ => self.refusal(to, Privilege::Bind),
            },
            Some(None) => WriteRefusal::NotFound,
            None => return Err(DavFailure::Store),
        }))
    }

    async fn create_collection(
        &self,
        collection: &NewCollection,
        expected: &[ExpectedState],
    ) -> Result<Result<(), WriteRefusal>, DavFailure> {
        let path = &collection.path;
        match self.service(path).await? {
            Some(store) => store.create_collection(collection, expected).await,
            None => Ok(Err(match self.place(path) {
                Place::Fixed(_) => WriteRefusal::Exists,
                _ => self.refusal(path, Privilege::Bind),
            })),
        }
    }

    async fn update_properties(
        &self,
        path: &ResourcePath,
        changes: &[PropertyChange],
        expected: &[ExpectedState],
    ) -> Result<Result<(), WriteRefusal>, DavFailure> {
        match self.service(path).await? {
            Some(store) => store.update_properties(path, changes, expected).await,
            None => Ok(Err(self.unchangeable(path, Privilege::WriteProperties))),
        }
    }
}
