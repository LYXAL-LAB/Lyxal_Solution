// SPDX-License-Identifier: AGPL-3.0-only

//! Réponse `207` écrite au fur et à mesure : une page du magasin à la fois, une ressource à la fois.

use super::{
    hold,
    properties::{self, written_bound, Expansion},
    store::{DavFailure, DavResource, DavStore, MemberPage, SyncPage},
    DavContext, DavMemory, PAGE_BYTES,
};
use crate::{
    webdav::{
        DavCondition, DavStatus, Multistatus, PropertyQuery, RequestedProperty, ResourcePath,
    },
    xml::{XmlName, XmlNamespace},
};
use std::{collections::VecDeque, sync::Arc};

/// Texte écrit avant de le rendre.
const CHUNK: usize = 64 * 1024;
/// Ce qu'une page demande au plus, avec le morceau en cours.
const PAGE_MEMORY: usize = PAGE_BYTES + DavResource::MAX_WEIGHT + 2 * CHUNK;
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

/// Réponse d'une adresse.
struct Item {
    /// Adresse, si la ressource est absente.
    address: String,
    resource: Option<DavResource>,
    expansions: Vec<Expansion>,
}

/// Réponse `207` en cours. L'hôte appelle [`DavListing::next`] quand le client a pris la suite.
pub struct DavListing {
    store: Arc<dyn DavStore>,
    context: Arc<DavContext>,
    query: PropertyQuery,
    /// `None` : finie.
    out: Option<Multistatus>,
    /// Ressources lues et pas encore écrites, et leur poids.
    items: VecDeque<Item>,
    weight: usize,
    source: Source,
}

impl DavListing {
    pub(super) fn new(
        store: Arc<dyn DavStore>,
        context: Arc<DavContext>,
        query: PropertyQuery,
        minimal: bool,
        first: Vec<DavResource>,
        source: Source,
    ) -> Result<Self, DavFailure> {
        let namespaces = [
            XmlNamespace::Dav,
            XmlNamespace::CalDav,
            XmlNamespace::CardDav,
        ];
        let mut listing = Self {
            store,
            context,
            query,
            out: Some(Multistatus::new(&namespaces, minimal)?),
            items: VecDeque::new(),
            weight: 0,
            source,
        };
        for resource in first {
            listing.push(resource);
        }
        Ok(listing)
    }

    fn push(&mut self, resource: DavResource) {
        self.weight += resource.weight();
        self.items.push_back(Item {
            address: String::new(),
            resource: Some(resource),
            expansions: Vec::new(),
        });
    }

    fn push_absent(&mut self, address: String) {
        self.items.push_back(Item {
            address,
            resource: None,
            expansions: Vec::new(),
        });
    }

    /// Ajoute une ressource dont des `href` sont développés, leur poids compté par l'appelant.
    pub(super) fn push_expanded(&mut self, resource: DavResource, expansions: Vec<Expansion>) {
        self.items.push_back(Item {
            address: String::new(),
            resource: Some(resource),
            expansions,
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
            if let Some(item) = self.items.pop_front() {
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
            if let Source::Finished(token) = &self.source {
                let last = self.out.take().map(|out| out.finish(token.as_deref()));
                return Ok(last.transpose()?);
            }
            hold(memory, PAGE_MEMORY)?;
            self.load().await?;
        }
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
        if let Some(out) = self.out.as_mut().filter(|_| truncated) {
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
