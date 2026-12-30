// SPDX-License-Identifier: AGPL-3.0-only

//! Moteur WebDAV : exécute une requête lue sur un [`DavStore`].
//!
//! Le moteur connaît la norme, le magasin connaît les données et les droits. Chaque refus vaut pour
//! une ressource absente comme pour une ressource invisible.
//!
//! Aucune tâche ; l'horloge ne sert qu'à dater une réponse `VFREEBUSY`. L'hôte appelle [`DavEngine::answer`], puis
//! [`DavListing::next`] au rythme du client.

mod busy;
mod call;
mod conditions;
mod listing;
mod outbox;
mod properties;
mod report;
mod store;
mod write;

pub use call::{DavCall, DavMethod, METHODS};
pub use listing::DavListing;
pub use store::*;

use super::{
    calendar::Rendered, grammar::dav, CardData, DavCondition, DavHeaders, Depth, PropertyQuery,
    RequestedProperty, ResourcePath, ReturnPreference,
};
use crate::{percent::Encoded, tz::Zone, Budget};
use conditions::Check;
use listing::Source;
use std::sync::{mpsc, Arc};

/// Poids d'une page demandée au magasin.
const PAGE_BYTES: usize = 256 * 1024;

/// Mémoire du nœud, comptée par l'hôte.
pub trait DavMemory: Send {
    /// Porte à `bytes` octets au moins ce que la requête réserve pour les données du magasin et la
    /// réponse en cours. Faux si le nœud n'en a plus.
    fn hold(&mut self, bytes: usize) -> bool;
}

/// Ce que le moteur sait de la requête sans demander au magasin.
#[derive(Clone)]
pub struct DavContext {
    /// Personne connectée.
    pub principal: ResourcePath,
    /// Collection des personnes de son organisation.
    pub principals: ResourcePath,
    /// Nom de ce serveur vu par le client ([`ResourcePath::resolve`]).
    pub authority: String,
    /// Début des jetons de synchronisation : une adresse, que des logiciels exigent (elle contient
    /// `:`).
    pub sync_prefix: String,
}

impl DavContext {
    fn sync_token(&self, token: &str) -> String {
        format!("{}{token}", self.sync_prefix)
    }
}

/// Réponse HTTP. Une réponse sans document ni en-tête ne dit que son statut.
pub struct DavReply {
    /// Statut.
    pub status: u16,
    /// En-têtes propres à la réponse, sauf `Content-Length`.
    pub headers: Vec<(&'static str, String)>,
    /// Corps.
    pub body: DavBody,
}

/// Corps d'une réponse.
pub enum DavBody {
    /// Aucun.
    Empty,
    /// Réponse à `HEAD` : cette longueur, sans le corps.
    Length(u64),
    /// Document XML court.
    Document(String),
    /// Texte d'un objet.
    Content(Vec<u8>),
    /// Réponse `207`, ou export d'un agenda, écrit au fur et à mesure.
    Listing(Box<DavListing>),
}

impl DavReply {
    fn status(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: DavBody::Empty,
        }
    }

    fn document(status: u16, document: String) -> Self {
        Self {
            body: DavBody::Document(document),
            ..Self::status(status)
        }
    }

    fn forbidden(condition: &DavCondition) -> Result<Self, DavFailure> {
        Self::refused(403, condition)
    }

    fn refused(status: u16, condition: &DavCondition) -> Result<Self, DavFailure> {
        Ok(Self::document(status, condition.document()?))
    }

    fn with(mut self, name: &'static str, value: impl ToString) -> Self {
        self.headers.push((name, value.to_string()));
        self
    }

    /// `405`, avec les méthodes de cette sorte de ressource.
    fn not_allowed(resource: &DavResource) -> Self {
        Self::status(405).with(
            "allow",
            match resource.kind {
                DavKind::Principal => "OPTIONS, PROPFIND, PROPPATCH, REPORT",
                DavKind::Collection(_) if resource.is_calendar() || resource.is_addressbook() => {
                    "OPTIONS, GET, HEAD, DELETE, PROPFIND, PROPPATCH, REPORT, COPY, MOVE"
                }
                DavKind::Collection(_) if resource.is_outbox() => {
                    "OPTIONS, HEAD, POST, PROPFIND, REPORT"
                }
                DavKind::Collection(_) => {
                    "OPTIONS, HEAD, DELETE, PROPFIND, PROPPATCH, REPORT, COPY, MOVE"
                }
                DavKind::Object(_) => {
                    "OPTIONS, GET, HEAD, PUT, DELETE, PROPFIND, PROPPATCH, REPORT, COPY, MOVE"
                }
            },
        )
    }
}

/// Moteur d'une requête, sur le magasin de la personne connectée.
pub struct DavEngine {
    store: Arc<dyn DavStore>,
    context: Arc<DavContext>,
}

impl DavEngine {
    /// Moteur sur `store`.
    pub fn new(store: Arc<dyn DavStore>, context: DavContext) -> Self {
        Self {
            store,
            context: Arc::new(context),
        }
    }

    /// Répond à une requête.
    pub async fn answer(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        call: DavCall,
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        // Une ressource et ses propriétés tiennent toujours dans cette réserve.
        hold(memory, DavResource::MAX_WEIGHT)?;
        match call {
            DavCall::Put(content) => self.put(path, headers, &content).await,
            DavCall::Post(content) => {
                let kind = headers.content_type.as_deref();
                self.ask_busy(path, kind, content, memory).await
            }
            DavCall::Mkcol(properties) => self.create(path, headers, properties).await,
            DavCall::Mkcalendar(properties) => {
                self.create_calendar(path, headers, properties).await
            }
            DavCall::Delete => self.delete(path, headers).await,
            DavCall::Copy => self.relocate(path, headers, true).await,
            DavCall::Move => self.relocate(path, headers, false).await,
            DavCall::Proppatch(changes) => self.update(path, headers, &changes).await,
            DavCall::Get => self.get(path, headers).await,
            read => {
                let query = match &read {
                    DavCall::Propfind(query) => query.clone(),
                    DavCall::Head => named(),
                    _ => PropertyQuery::Named(Vec::new()),
                };
                let Some(target) = self.read(path, &query).await? else {
                    return Ok(DavReply::status(404));
                };
                match read {
                    DavCall::Acl => return Ok(DavReply::status(403)),
                    DavCall::Other => return Ok(DavReply::not_allowed(&target)),
                    _ => {}
                }
                let head = read == DavCall::Head;
                match self.check(path, Some(&target), headers, head).await? {
                    Check::Proceed(_) => {}
                    Check::NotModified => return Ok(not_modified(&target)),
                    Check::Failed => return Ok(DavReply::status(412)),
                }
                match read {
                    DavCall::Propfind(query) => self.propfind(target, headers, query),
                    DavCall::Report(report) => self.report(target, headers, report, memory).await,
                    _ => Ok(match &target.kind {
                        DavKind::Object(object) if object.is_card() => {
                            let mut reply = self.get(path, headers).await?;
                            if let DavBody::Content(text) = &reply.body {
                                reply.body = DavBody::Length(text.len() as u64);
                            }
                            reply
                        }
                        DavKind::Object(object) => {
                            let length = DavBody::Length(object.length);
                            described(&target, object, length)
                        }
                        DavKind::Collection(_)
                            if target.is_calendar() || target.is_addressbook() =>
                        {
                            exported(&target, DavBody::Empty)
                        }
                        // Sans `GET` à cette adresse ; des logiciels vérifient ainsi qu'elle existe
                        // (sabre/dav, `CorePlugin::httpHead`).
                        DavKind::Collection(_) => DavReply::status(200),
                        DavKind::Principal => DavReply::not_allowed(&target),
                    }),
                }
            }
        }
    }

    /// Lit une ressource.
    async fn read(
        &self,
        path: &ResourcePath,
        query: &PropertyQuery,
    ) -> Result<Option<DavResource>, DavFailure> {
        let paths = std::slice::from_ref(path);
        let found = self.store.read(paths, query, PAGE_BYTES).await?;
        found.into_iter().next().ok_or(DavFailure::Store)
    }

    async fn get(&self, path: &ResourcePath, headers: &DavHeaders) -> Result<DavReply, DavFailure> {
        let paths = std::slice::from_ref(path);
        let found = self.store.contents(paths, DavResource::MAX_WEIGHT).await?;
        let (resource, bytes) = match found.into_iter().next() {
            Some(ContentRead::Found(found)) => {
                let Content { resource, bytes } = *found;
                (resource, bytes)
            }
            Some(ContentRead::Absent) => {
                return match self.read(path, &named()).await? {
                    Some(one) if one.is_calendar() || one.is_addressbook() => {
                        self.export(path, headers, one).await
                    }
                    Some(resource) => Ok(DavReply::not_allowed(&resource)),
                    None => Ok(DavReply::status(404)),
                };
            }
            Some(ContentRead::TooLong(_)) | None => return Err(DavFailure::Store),
        };
        let DavKind::Object(object) = &resource.kind else {
            return Err(DavFailure::Store);
        };
        let (object, bytes) = self.versioned(object, bytes, headers).await?;
        Ok(
            match self.check(path, Some(&resource), headers, true).await? {
                Check::Proceed(_) => described(&resource, &object, DavBody::Content(bytes)),
                Check::NotModified => not_modified(&resource),
                Check::Failed => DavReply::status(412),
            },
        )
    }

    /// Une fiche, dans la version que le client préfère ; un autre objet, tel quel.
    async fn versioned(
        &self,
        object: &Object,
        bytes: Vec<u8>,
        headers: &DavHeaders,
    ) -> Result<(Object, Vec<u8>), DavFailure> {
        let mut object = object.clone();
        if !object.is_card() {
            return Ok((object, bytes));
        }
        let version = headers.vcard();
        let text = String::from_utf8(bytes).map_err(|_| DavFailure::Store)?;
        let (sender, receiver) = mpsc::sync_channel(1);
        let work = move || {
            let data = CardData::whole(version);
            let written = CardData::render(text, None, Some(&data), &mut Budget::default());
            // Personne n'attend plus : la requête est abandonnée
            let _ = sender.send(written);
        };
        self.store.compute(Box::new(work)).await?;
        let written = receiver.try_recv().map_err(|_| DavFailure::Store)?;
        let Rendered::Text(text) = written else {
            return Err(DavFailure::Store);
        };
        object.length = text.len() as u64;
        object.content_type = format!("text/vcard; charset=utf-8; version={}", version.as_str());
        Ok((object, text.into_bytes()))
    }

    /// Agenda ou carnet entier, en un fichier.
    async fn export(
        &self,
        path: &ResourcePath,
        headers: &DavHeaders,
        calendar: DavResource,
    ) -> Result<DavReply, DavFailure> {
        match self.check(path, Some(&calendar), headers, true).await? {
            Check::Proceed(_) => {}
            Check::NotModified => return Ok(not_modified(&calendar)),
            Check::Failed => return Ok(DavReply::status(412)),
        }
        let (store, context) = (self.store.clone(), self.context.clone());
        let path = calendar.path.clone();
        let file = if calendar.is_addressbook() {
            DavListing::export_cards(store, context, path, CardData::whole(headers.vcard()))
        } else {
            let name = calendar.display_name();
            DavListing::export(store, context, path, name.as_deref())?
        };
        Ok(exported(&calendar, DavBody::Listing(Box::new(file))))
    }

    fn propfind(
        &self,
        target: DavResource,
        headers: &DavHeaders,
        query: PropertyQuery,
    ) -> Result<DavReply, DavFailure> {
        let (collection, leaf) = match &target.kind {
            DavKind::Collection(collection) => (true, collection.leaf),
            _ => (false, true),
        };
        // Absent, `Depth` vaut `infinity` (RFC 4918 §9.1).
        let depth = headers.depth.unwrap_or(Depth::Infinity);
        if depth == Depth::Infinity && !leaf {
            return DavReply::forbidden(&DavCondition::FiniteDepth);
        }
        let listing = depth != Depth::Zero && collection;
        let source = if listing {
            Source::members(target.path.clone())
        } else {
            Source::Finished(None)
        };
        let without_root = listing && headers.prefer.depth_noroot;
        let zone = target.zone();
        let first = (!without_root).then_some(target);
        let reply = self.zoned_listing(headers, query, first, source, zone)?;
        Ok(if without_root {
            reply.with("preference-applied", "depth-noroot")
        } else {
            reply
        })
    }

    /// Réponse `207` : ces ressources d'abord, puis celles de `source`.
    fn listing(
        &self,
        headers: &DavHeaders,
        query: PropertyQuery,
        first: impl IntoIterator<Item = DavResource>,
        source: Source,
    ) -> Result<DavReply, DavFailure> {
        self.zoned_listing(headers, query, first, source, None)
    }

    /// La même ; `zone` : fuseau des heures flottantes, si la réponse contient des textes d'agenda.
    fn zoned_listing(
        &self,
        headers: &DavHeaders,
        query: PropertyQuery,
        first: impl IntoIterator<Item = DavResource>,
        source: Source,
        zone: Option<Zone>,
    ) -> Result<DavReply, DavFailure> {
        let minimal = headers.prefer.returns == Some(ReturnPreference::Minimal);
        let listing = DavListing::new(
            self.store.clone(),
            self.context.clone(),
            query,
            minimal,
            first.into_iter().collect(),
            source,
            zone,
        )?;
        let reply = DavReply {
            body: DavBody::Listing(Box::new(listing)),
            ..DavReply::status(207)
        };
        let reply = reply.with("vary", "Brief, Prefer");
        Ok(if minimal {
            reply.with("preference-applied", "return=minimal")
        } else {
            reply
        })
    }
}

fn hold(memory: &mut dyn DavMemory, bytes: usize) -> Result<(), DavFailure> {
    memory.hold(bytes).then_some(()).ok_or(DavFailure::Memory)
}

fn not_modified(resource: &DavResource) -> DavReply {
    let reply = DavReply::status(304);
    match &resource.etag {
        Some(tag) => reply.with("etag", tag),
        None => reply,
    }
}

/// Ce qu'il faut lire d'un agenda pour l'exporter.
fn named() -> PropertyQuery {
    PropertyQuery::Named(vec![RequestedProperty {
        name: dav("displayname"),
        detail: None,
    }])
}

/// `200` d'un agenda ou d'un carnet exporté, à enregistrer sous son nom.
fn exported(calendar: &DavResource, body: DavBody) -> DavReply {
    let (kind, file, end) = match calendar.is_addressbook() {
        true => ("text/vcard; charset=utf-8", "contacts", "vcf"),
        false => ("text/calendar; charset=utf-8", "calendar", "ics"),
    };
    let name = calendar.display_name().unwrap_or(file.into());
    DavReply {
        body,
        ..DavReply::status(200)
    }
    .with("content-type", kind)
    .with(
        "content-disposition",
        format_args!(
            "attachment; filename=\"{file}.{end}\"; filename*=UTF-8''{}.{end}",
            Encoded(&name)
        ),
    )
}

/// `200` d'un objet, avec ce qui le décrit.
fn described(resource: &DavResource, object: &Object, body: DavBody) -> DavReply {
    let mut reply = DavReply {
        body,
        ..DavReply::status(200)
    }
    .with("content-type", &object.content_type);
    if let Some(tag) = &resource.etag {
        reply = reply.with("etag", tag);
    }
    if let Some(tag) = &object.schedule_tag {
        reply = reply.with("schedule-tag", tag);
    }
    if let Some(date) = resource.modified.and_then(super::date::format) {
        reply = reply.with("last-modified", date);
    }
    reply
}
