// SPDX-License-Identifier: AGPL-3.0-only

//! Rapports communs aux agendas et aux contacts.

use super::{
    hold,
    listing::{Source, PAGE_ITEMS},
    properties::{addresses, written_bound, Expanded, Expansion},
    store::{DavFailure, DavResource, MemberPage},
    DavBody, DavEngine, DavMemory, DavReply, PAGE_BYTES,
};
use crate::{
    webdav::{
        grammar::dav, response::text_element, DavCondition, DavHeaders, Depth, ExpandedProperty,
        Multiget, PrincipalMatch, PrincipalSearch, PropertyQuery, Report, RequestedProperty,
        ResourcePath, SyncCollection, SyncLevel,
    },
    xml::{XmlNamespace, XmlWriter},
};
use std::{fmt, future::Future, pin::Pin, sync::Arc};

/// Personnes trouvées au plus ; au-delà, la recherche est refusée.
const MAX_MATCHES: usize = 100;
/// Ressources qu'un `expand-property` lit au plus.
const MAX_EXPANDED: usize = 1_000;

impl DavEngine {
    /// Répond à un `REPORT` sur `target`.
    pub(super) async fn report(
        &self,
        target: DavResource,
        headers: &DavHeaders,
        report: Report,
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        let searches = target.supports(&XmlNamespace::Dav, "principal-property-search");
        let alone = matches!(headers.depth, None | Some(Depth::Zero));
        let supported = match &report {
            Report::SyncCollection(_) => target.supports(&XmlNamespace::Dav, "sync-collection"),
            Report::CalendarQuery(_) => target.supports(&XmlNamespace::CalDav, "calendar-query"),
            Report::FreeBusy(..) => target.supports(&XmlNamespace::CalDav, "free-busy-query"),
            Report::CalendarMultiget(_) => {
                target.supports(&XmlNamespace::CalDav, "calendar-multiget")
            }
            Report::AddressbookQuery(_) => {
                target.supports(&XmlNamespace::CardDav, "addressbook-query")
            }
            Report::AddressbookMultiget(_) => {
                target.supports(&XmlNamespace::CardDav, "addressbook-multiget")
            }
            Report::ExpandProperty(_) | Report::AclPrincipals(_) => true,
            Report::PrincipalMatch(_) => target.supports(&XmlNamespace::Dav, "principal-match"),
            // Depuis n'importe quelle adresse, s'il porte sur toutes les personnes.
            Report::PrincipalSearch(search) => searches || search.everywhere,
            Report::PrincipalSearchProperties => searches,
            Report::Unknown => false,
        };
        if !supported {
            return DavReply::forbidden(&DavCondition::SupportedReport);
        }
        match report {
            Report::SyncCollection(sync) => self.sync(target, headers, sync, memory).await,
            Report::CalendarMultiget(multiget) | Report::AddressbookMultiget(multiget) => {
                let Multiget {
                    properties,
                    addresses,
                } = multiget;
                let source = Source::Addresses(addresses.into());
                self.zoned_listing(headers, properties, None, source, target.zone())
            }
            // `Depth` ne compte pas : `0` ne chercherait que dans l'agenda lui-même, et des
            // logiciels l'envoient (sabre/dav, `Plugin::calendarQueryReport`).
            Report::CalendarQuery(search) => {
                let zone = search.zone.or_else(|| target.zone());
                let source = Source::Candidates {
                    collection: target.path,
                    scope: search.filter.scope(),
                    filter: Arc::new(search.filter),
                    after: None,
                };
                self.zoned_listing(headers, search.properties, None, source, zone)
            }
            // Même remarque sur `Depth`.
            Report::FreeBusy(start, end) => self.free_busy(target, (start, end), memory).await,
            Report::AddressbookQuery(search) => {
                let source = Source::members(target.path);
                let mut reply = self.listing(headers, search.properties, None, source)?;
                if let DavBody::Listing(listing) = &mut reply.body {
                    let left = search.limit;
                    let left = left.map(|left| usize::try_from(left).unwrap_or(usize::MAX));
                    listing.search_cards(search.filter, left);
                }
                Ok(reply)
            }
            // La norme les définit pour `Depth: 0` (RFC 3744 §9.3 à §9.5) ; `expand-property` n'est
            // offert que là.
            _ if !alone => Ok(DavReply::status(400)),
            Report::ExpandProperty(wanted) => self.expand(target, headers, &wanted, memory).await,
            // La liste des droits ne se lit pas : ce rapport en donnerait les personnes.
            Report::AclPrincipals(_) => {
                let missing = vec![(target.path, dav("read-acl"))];
                DavReply::forbidden(&DavCondition::NeedPrivileges(missing))
            }
            Report::PrincipalMatch(wanted) => self.principal_match(target, headers, wanted).await,
            Report::PrincipalSearch(search) => self.search(headers, search, memory).await,
            _ => Ok(DavReply::document(200, self.searchable()?)),
        }
    }

    async fn sync(
        &self,
        target: DavResource,
        headers: &DavHeaders,
        sync: SyncCollection,
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        match sync.level(headers.depth) {
            Ok(SyncLevel::One) => {}
            Ok(SyncLevel::Infinite) => return DavReply::forbidden(&DavCondition::SyncTraversal),
            Err(_) => return Ok(DavReply::status(400)),
        }
        let refused = || DavReply::forbidden(&DavCondition::ValidSyncToken);
        let since = match &sync.token {
            None => None,
            Some(token) => match token.strip_prefix(&self.context.sync_prefix) {
                Some(token) => Some(token),
                None => return refused(),
            },
        };
        let left = sync
            .limit
            .map(|limit| usize::try_from(limit).unwrap_or(usize::MAX));
        // Première page lue avant de choisir le statut : c'est elle qui juge le jeton.
        hold(memory, PAGE_BYTES + DavResource::MAX_WEIGHT)?;
        let query = PropertyQuery::Named(sync.properties);
        let limit = left.map_or(PAGE_ITEMS, |left| left.min(PAGE_ITEMS));
        let page = self
            .store
            .changes(&target.path, since, limit, &query, PAGE_BYTES);
        let Some(page) = page.await? else {
            return refused();
        };
        if page.changes.is_empty() && page.more {
            return Err(DavFailure::Store);
        }
        let nothing = Source::Finished(None);
        let mut reply = self.zoned_listing(headers, query, None, nothing, target.zone())?;
        if let DavBody::Listing(listing) = &mut reply.body {
            listing.push_changes(target.path, page, left)?;
        }
        Ok(reply)
    }

    async fn principal_match(
        &self,
        target: DavResource,
        headers: &DavHeaders,
        wanted: PrincipalMatch,
    ) -> Result<DavReply, DavFailure> {
        let query = PropertyQuery::Named(wanted.properties);
        let Some(naming) = wanted.property else {
            let principal = &self.context.principal;
            let found = if principal.is_within(&target.path) {
                self.read(principal, &query).await?
            } else {
                None
            };
            return self.listing(headers, query, found, Source::Finished(None));
        };
        let source = Source::Members {
            collection: target.path,
            after: None,
            naming: Some(naming),
        };
        self.listing(headers, query, None, source)
    }

    async fn search(
        &self,
        headers: &DavHeaders,
        search: PrincipalSearch,
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        let query = PropertyQuery::Named(search.properties.clone());
        hold(memory, PAGE_BYTES + DavResource::MAX_WEIGHT)?;
        let found = self.store.search(&search, &query, MAX_MATCHES, PAGE_BYTES);
        let MemberPage { members, more } = found.await?;
        if more {
            return DavReply::forbidden(&DavCondition::MatchesWithinLimits);
        }
        self.listing(headers, query, members, Source::Finished(None))
    }

    /// Corps de `principal-search-property-set` (RFC 3744 §9.5).
    fn searchable(&self) -> Result<String, fmt::Error> {
        let mut xml = XmlWriter::document(String::new(), &[XmlNamespace::Dav])?;
        xml.start(&dav("principal-search-property-set"), &[])?;
        for (name, description) in self.store.searchable() {
            xml.start(&dav("principal-search-property"), &[])?;
            xml.start(&dav("prop"), &[])?;
            xml.start(&name, &[])?;
            xml.end()?;
            xml.end()?;
            text_element(&mut xml, "description", description)?;
            xml.end()?;
        }
        xml.end()?;
        xml.finish()
    }

    async fn expand(
        &self,
        target: DavResource,
        headers: &DavHeaders,
        wanted: &[ExpandedProperty],
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        let mut spent = Spent {
            memory,
            resources: 0,
            bytes: 0,
        };
        let expanded = self.expanded(&target.path, wanted, &mut spent).await?;
        if spent.resources > MAX_EXPANDED {
            return DavReply::forbidden(&DavCondition::MatchesWithinLimits);
        }
        let Some(expanded) = expanded else {
            return Ok(DavReply::status(404));
        };
        let query = expanded.query;
        let mut reply = self.listing(headers, query, None, Source::Finished(None))?;
        if let DavBody::Listing(listing) = &mut reply.body {
            listing.push_expanded(expanded.resource, expanded.expansions);
        }
        Ok(reply)
    }

    /// Lit une ressource, puis celles que nomment ses propriétés, jusqu'à l'imbrication demandée
    /// (4 au plus). Au-delà de [`MAX_EXPANDED`], la lecture s'arrête et l'appelant refuse.
    fn expanded<'e>(
        &'e self,
        path: &'e ResourcePath,
        wanted: &'e [ExpandedProperty],
        spent: &'e mut Spent<'_>,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Expanded>, DavFailure>> + Send + 'e>> {
        Box::pin(async move {
            spent.resources += 1;
            hold(spent.memory, spent.bytes + DavResource::MAX_WEIGHT)?;
            let names = wanted.iter().map(|property| RequestedProperty {
                name: property.name.clone(),
                detail: None,
            });
            let query = PropertyQuery::Named(names.collect());
            let Some(resource) = self.read(path, &query).await? else {
                return Ok(None);
            };
            spent.bytes += resource.weight() + written_bound(&resource, &[]);
            let mut expansions: Vec<Expansion> = Vec::new();
            for ExpandedProperty { name, nested } in wanted {
                let known = expansions.iter().any(|one| one.name == *name);
                if nested.is_empty() || known {
                    continue;
                }
                let Some(all) = addresses(&resource, name, &self.context) else {
                    continue;
                };
                let mut resources = Vec::new();
                for address in all {
                    if spent.resources > MAX_EXPANDED {
                        return Ok(None);
                    }
                    let path = ResourcePath::resolve(&address, &self.context.authority).ok();
                    let found = match &path {
                        Some(path) => self.expanded(path, nested, spent).await?,
                        None => None,
                    };
                    resources.push((address, found));
                }
                expansions.push(Expansion {
                    name: name.clone(),
                    resources,
                });
            }
            Ok(Some(Expanded {
                resource,
                query,
                expansions,
            }))
        })
    }
}

/// Ce qu'un `expand-property` a déjà lu.
struct Spent<'m> {
    memory: &'m mut dyn DavMemory,
    resources: usize,
    bytes: usize,
}
