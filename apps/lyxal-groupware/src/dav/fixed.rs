// SPDX-License-Identifier: AGPL-3.0-only

//! Adresses fixes de DAV : la racine, la personne et ses dossiers personnels. Elles ne
//! contiennent aucune donnée ; ce que les services y rangent vient de leur magasin.

use super::error::DavError;
use super::metrics::Route;
use super::DavService;
use lyxal_dav::webdav::{DavStatus, Multistatus, PropertyQuery, RequestedProperty, ResourcePath};
use lyxal_dav::xml::{XmlName, XmlNamespace, XmlWriter};
use std::fmt;
use surrealdb::types::{RecordId, RecordIdKey};

/// Premier segment de toutes les adresses.
pub(super) const ROOT: &str = "dav";
/// Segment des personnes.
pub(super) const PRINCIPALS: &str = "principals";

/// Personne connectée, et les services que ses droits lui ouvrent.
pub(super) struct Person<'s> {
    organization: String,
    identity: String,
    services: Vec<&'s DavService>,
}

impl<'s> Person<'s> {
    /// Personne d'une session ; `None` pour une session sans personne ni organisation.
    pub(super) fn new(
        organization: Option<&RecordId>,
        identity: Option<&RecordId>,
        services: Vec<&'s DavService>,
    ) -> Option<Self> {
        Some(Self {
            organization: key(organization?)?,
            identity: key(identity?)?,
            services,
        })
    }

    fn address(&self, segment: &str) -> Result<String, DavError> {
        ResourcePath::collection([ROOT, &self.organization, segment, &self.identity])
            .map(|path| path.to_string())
            .ok_or(DavError::Unavailable)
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

/// Ressource fixe.
#[derive(Clone, Copy)]
pub(super) enum Fixed<'s> {
    /// `/dav/`.
    Root,
    /// `/dav/<organisation>/principals/<identité>/`.
    Principal,
    /// `/dav/<organisation>/<service>/<identité>/`.
    Home(&'s DavService),
}

impl<'s> Fixed<'s> {
    /// Ressource à l'adresse `path` pour `person`. `None` : adresse inconnue, autre organisation,
    /// autre personne ou service sans droit ; rien ne les distingue.
    pub(super) fn find(path: &ResourcePath, person: &Person<'s>) -> Option<Self> {
        let segments: Vec<&str> = path.segments().collect();
        match segments.as_slice() {
            [ROOT] => Some(Self::Root),
            [ROOT, organization, segment, identity]
                if *organization == person.organization && *identity == person.identity =>
            {
                if *segment == PRINCIPALS {
                    return Some(Self::Principal);
                }
                let service = person.services.iter().find(|s| s.segment == *segment)?;
                Some(Self::Home(service))
            }
            _ => None,
        }
    }

    pub(super) fn route(self) -> Route {
        match self {
            Self::Root => Route::Root,
            Self::Principal => Route::Principal,
            Self::Home(_) => Route::Home,
        }
    }

    /// Propriétés que cette ressource porte.
    fn properties(self, person: &Person<'s>) -> Vec<Property<'s>> {
        let mut properties = vec![
            Property::ResourceType,
            Property::CurrentUserPrincipal,
            Property::PrivilegeSet,
            Property::ReportSet,
        ];
        match self {
            Self::Root => {}
            Self::Principal => {
                properties.extend([Property::PrincipalUrl, Property::Owner]);
                properties.extend(person.services.iter().map(|s| Property::HomeSet(s)));
            }
            Self::Home(_) => properties.push(Property::Owner),
        }
        properties
    }

    fn address(self, person: &Person<'s>) -> Result<String, DavError> {
        match self {
            Self::Root => Ok(format!("/{ROOT}/")),
            Self::Principal => person.address(PRINCIPALS),
            Self::Home(service) => person.address(service.segment),
        }
    }

    /// Réponse `207` à un `PROPFIND`. Ces ressources n'ont pas de membre que le socle connaisse :
    /// `Depth: 1` rend la même chose que `Depth: 0`.
    pub(super) fn propfind(
        self,
        person: &Person<'s>,
        query: &PropertyQuery,
        minimal: bool,
    ) -> Result<String, DavError> {
        let principal = person.address(PRINCIPALS)?;
        let own = self.properties(person);
        let mut found: Vec<(XmlName, Option<String>)> = Vec::new();
        for property in &own {
            let target = match property {
                Property::HomeSet(service) => Some(person.address(service.segment)?),
                Property::CurrentUserPrincipal | Property::PrincipalUrl | Property::Owner => {
                    Some(principal.clone())
                }
                _ => None,
            };
            found.push((property.name(), target));
        }
        let address = self.address(person)?;
        let write = || -> Result<String, fmt::Error> {
            let mut document = Multistatus::new(
                &[
                    XmlNamespace::Dav,
                    XmlNamespace::CalDav,
                    XmlNamespace::CardDav,
                ],
                minimal,
            )?;
            let mut response = document.response(&address)?;
            let statuses = response.properties();
            let named: &[RequestedProperty] = match query {
                PropertyQuery::Names => {
                    for (name, _) in &found {
                        statuses.found(name, |_| Ok(()))?;
                    }
                    &[]
                }
                // RFC 4918 §9.1 : celles de cette norme seulement, plus `include`
                PropertyQuery::All(include) => {
                    let name = dav("resourcetype");
                    if !include.iter().any(|requested| requested.name == name) {
                        statuses.found(&name, |xml| self.resource_type(xml))?;
                    }
                    include
                }
                PropertyQuery::Named(named) => named,
            };
            for requested in named {
                match found.iter().position(|(name, _)| *name == requested.name) {
                    Some(index) => {
                        let (name, target) = &found[index];
                        let property = own[index];
                        statuses.found(name, |xml| property.value(self, target.as_deref(), xml))?;
                    }
                    None => {
                        statuses.refused(requested.name.clone(), DavStatus::NotFound, None);
                    }
                }
            }
            response.finish()?;
            document.finish(None)
        };
        write().map_err(|error| {
            tracing::error!(%error, "DAV : réponse non écrite");
            DavError::Unavailable
        })
    }

    fn resource_type(self, xml: &mut XmlWriter<String>) -> fmt::Result {
        empty(
            xml,
            match self {
                // RFC 3744 §4 : une personne n'est pas une collection
                Self::Principal => "principal",
                Self::Root | Self::Home(_) => "collection",
            },
        )
    }
}

/// Propriétés des ressources fixes.
#[derive(Clone, Copy)]
enum Property<'s> {
    ResourceType,
    CurrentUserPrincipal,
    PrincipalUrl,
    Owner,
    PrivilegeSet,
    ReportSet,
    HomeSet(&'s DavService),
}

impl Property<'_> {
    fn name(self) -> XmlName {
        dav(match self {
            Self::ResourceType => "resourcetype",
            Self::CurrentUserPrincipal => "current-user-principal",
            Self::PrincipalUrl => "principal-URL",
            Self::Owner => "owner",
            Self::PrivilegeSet => "current-user-privilege-set",
            Self::ReportSet => "supported-report-set",
            Self::HomeSet(service) => return service.home.clone(),
        })
    }

    fn value(
        self,
        resource: Fixed<'_>,
        target: Option<&str>,
        xml: &mut XmlWriter<String>,
    ) -> fmt::Result {
        if let Some(target) = target {
            xml.start(&dav("href"), &[])?;
            xml.text(target)?;
            return xml.end();
        }
        match self {
            Self::ResourceType => resource.resource_type(xml),
            Self::PrivilegeSet => {
                for privilege in ["read", "read-current-user-privilege-set"] {
                    xml.start(&dav("privilege"), &[])?;
                    empty(xml, privilege)?;
                    xml.end()?;
                }
                Ok(())
            }
            // Aucun rapport sur ces ressources : ensemble vide
            _ => Ok(()),
        }
    }
}

fn dav(local: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::Dav, local)
}

fn empty(xml: &mut XmlWriter<String>, local: &'static str) -> fmt::Result {
    xml.start(&dav(local), &[])?;
    xml.end()
}
