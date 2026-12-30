// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés que le moteur calcule, et écriture de celles d'une ressource.

use super::{
    store::{DavKind, DavResource, Privilege, PropertyValue, Rights},
    DavContext,
};
use crate::{
    webdav::{
        date, grammar::dav, response::text_element, DavStatus, Multistatus, PropertyQuery,
        PropertyStatuses, RequestedProperty, ResponseWriter,
    },
    xml::{XmlName, XmlNamespace, XmlWriter},
};
use std::fmt;

/// Propriété calculée par le moteur.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Computed {
    ResourceType,
    ETag,
    Modified,
    Created,
    Length,
    ContentType,
    CurrentUser,
    PrincipalUrl,
    Principals,
    Owner,
    Privileges,
    Reports,
    SyncToken,
    /// `getctag` de Calendar Server : le même jeton.
    CTag,
    /// `Schedule-Tag` d'une réunion.
    ScheduleTag,
}

/// Toutes, et leur nom. Les premières sont celles de la RFC 4918, rendues par `allprop`.
const COMPUTED: [(Computed, &str); 15] = [
    (Computed::ResourceType, "resourcetype"),
    (Computed::ETag, "getetag"),
    (Computed::Modified, "getlastmodified"),
    (Computed::Created, "creationdate"),
    (Computed::Length, "getcontentlength"),
    (Computed::ContentType, "getcontenttype"),
    (Computed::CurrentUser, "current-user-principal"),
    (Computed::PrincipalUrl, "principal-URL"),
    (Computed::Principals, "principal-collection-set"),
    (Computed::Owner, "owner"),
    (Computed::Privileges, "current-user-privilege-set"),
    (Computed::Reports, "supported-report-set"),
    (Computed::SyncToken, "sync-token"),
    (Computed::CTag, "getctag"),
    (Computed::ScheduleTag, "schedule-tag"),
];
const IN_ALLPROP: usize = 6;

impl Computed {
    fn find(name: &XmlName) -> Option<Self> {
        let all = COMPUTED.iter();
        let mut found = all.filter(|(property, local)| {
            name.local() == *local && *name.namespace() == property.namespace()
        });
        found.next().map(|(property, _)| *property)
    }

    fn namespace(self) -> XmlNamespace {
        match self {
            Self::CTag => XmlNamespace::CalendarServer,
            Self::ScheduleTag => XmlNamespace::CalDav,
            _ => XmlNamespace::Dav,
        }
    }
}

/// Propriété qu'un logiciel ne peut pas modifier : celles que le moteur calcule, et toutes celles de
/// `DAV:` sauf le nom affiché.
pub(super) fn is_protected(name: &XmlName) -> bool {
    Computed::find(name).is_some()
        || *name.namespace() == XmlNamespace::Dav && name.local() != "displayname"
}

/// Ressources nommées par une propriété, pour `expand-property` : `None` si elle n'en nomme pas.
pub(super) fn addresses(
    resource: &DavResource,
    name: &XmlName,
    context: &DavContext,
) -> Option<Vec<String>> {
    match Computed::find(name) {
        Some(property) => property.addresses(resource, context),
        None => match &resource.property(name)?.value {
            PropertyValue::Addresses(all) => Some(all.clone()),
            _ => None,
        },
    }
}

/// Ressources qu'`expand-property` met à la place des `href` d'une propriété.
pub(super) struct Expansion {
    pub(super) name: XmlName,
    /// `None` : absente ou invisible.
    pub(super) resources: Vec<(String, Option<Expanded>)>,
}

/// Ressource lue pour `expand-property`.
pub(super) struct Expanded {
    pub(super) resource: DavResource,
    pub(super) query: PropertyQuery,
    pub(super) expansions: Vec<Expansion>,
}

/// Octets qu'une ressource peut occuper une fois écrite : ses textes, où cinq caractères en
/// remplacent parfois un, et les noms de la requête, bornés à la lecture.
pub(super) fn written_bound(resource: &DavResource, expansions: &[Expansion]) -> usize {
    const NAMES: usize = 96 * 1024;
    let texts = resource.properties.iter().map(|property| {
        if let PropertyValue::Text(text) = &property.value {
            let replaced = |byte: &u8| matches!(byte, b'&' | b'<' | b'>' | b'\r');
            return text.len() + 4 * text.bytes().filter(replaced).count();
        }
        5 * property.weight()
    });
    let nested = expansions.iter().flat_map(|one| &one.resources);
    let nested = nested.map(|(address, expanded)| match expanded {
        Some(one) => written_bound(&one.resource, &one.expansions),
        None => 5 * address.len() + 256,
    });
    texts.chain(nested).fold(NAMES, usize::saturating_add)
}

/// Écrit la réponse d'une ressource.
pub(super) fn write_resource(
    out: &mut Multistatus,
    resource: &DavResource,
    query: &PropertyQuery,
    expansions: &[Expansion],
    context: &DavContext,
) -> fmt::Result {
    let mut response = out.response(&resource.path.to_string())?;
    write_properties(response.properties(), resource, query, expansions, context)?;
    response.finish()
}

fn write_properties(
    statuses: &mut PropertyStatuses<'_>,
    resource: &DavResource,
    query: &PropertyQuery,
    expansions: &[Expansion],
    context: &DavContext,
) -> fmt::Result {
    let requested: &[RequestedProperty] = match query {
        PropertyQuery::Named(named) => {
            for RequestedProperty { name, .. } in named {
                write_property(statuses, resource, name, expansions, context)?;
            }
            return Ok(());
        }
        PropertyQuery::Names => &[],
        PropertyQuery::All(include) => include,
    };
    let named = *query == PropertyQuery::Names;
    let count = if named { COMPUTED.len() } else { IN_ALLPROP };
    let computed: Vec<XmlName> = COMPUTED
        .into_iter()
        .take(count)
        .filter(|(property, _)| property.exists(resource, context))
        .map(|(property, local)| XmlName::new(property.namespace(), local))
        .collect();
    let mut names: Vec<&XmlName> = computed.iter().collect();
    let own = resource.properties.iter().map(|property| &property.name);
    for name in own.chain(requested.iter().map(|property| &property.name)) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    for name in names {
        if named {
            statuses.found(name, |_| Ok(()))?;
        } else {
            write_property(statuses, resource, name, expansions, context)?;
        }
    }
    Ok(())
}

/// Écrit une propriété demandée par son nom, ou la dit absente.
fn write_property(
    statuses: &mut PropertyStatuses<'_>,
    resource: &DavResource,
    name: &XmlName,
    expansions: &[Expansion],
    context: &DavContext,
) -> fmt::Result {
    if let Some(expansion) = expansions.iter().find(|one| one.name == *name) {
        return statuses.found(name, |xml| {
            for (address, expanded) in &expansion.resources {
                write_expanded(xml, address, expanded.as_ref(), context)?;
            }
            Ok(())
        });
    }
    let computed = Computed::find(name);
    if let Some(property) = computed.filter(|property| property.exists(resource, context)) {
        return statuses.found(name, |xml| property.write(resource, context, xml));
    }
    match resource.property(name).filter(|_| computed.is_none()) {
        Some(property) => match &property.value {
            PropertyValue::Text(text) => statuses.found(name, |xml| xml.text(text)),
            PropertyValue::Addresses(all) => statuses.found(name, |xml| write_addresses(xml, all)),
            PropertyValue::Element(value) => statuses.stored(value),
            PropertyValue::Refused(status, condition) => {
                statuses.refused(name.clone(), *status, Some(condition.clone()));
                Ok(())
            }
        },
        None => {
            statuses.refused(name.clone(), DavStatus::NotFound, None);
            Ok(())
        }
    }
}

fn write_expanded(
    xml: &mut XmlWriter<String>,
    address: &str,
    expanded: Option<&Expanded>,
    context: &DavContext,
) -> fmt::Result {
    let Some(expanded) = expanded else {
        xml.start(&dav("response"), &[])?;
        text_element(xml, "href", address)?;
        text_element(xml, "status", DavStatus::NotFound.line())?;
        return xml.end();
    };
    let address = expanded.resource.path.to_string();
    let mut response = ResponseWriter::open(xml, &address, false)?;
    write_properties(
        response.properties(),
        &expanded.resource,
        &expanded.query,
        &expanded.expansions,
        context,
    )?;
    response.finish()
}

fn write_addresses(xml: &mut XmlWriter<String>, addresses: &[String]) -> fmt::Result {
    for address in addresses {
        text_element(xml, "href", address)?;
    }
    Ok(())
}

impl DavResource {
    fn property(&self, name: &XmlName) -> Option<&super::store::DavProperty> {
        self.properties
            .iter()
            .find(|property| property.name == *name)
    }

    /// Rapports que cette ressource accepte.
    fn reports(&self) -> Vec<XmlName> {
        let mut reports = vec![dav("expand-property")];
        if let DavKind::Collection(collection) = &self.kind {
            if collection.sync_token.is_some() {
                reports.push(dav("sync-collection"));
            }
            reports.extend(collection.reports.iter().cloned());
        }
        reports
    }

    /// Cette ressource accepte ce rapport.
    pub(super) fn supports(&self, namespace: &XmlNamespace, local: &str) -> bool {
        self.reports()
            .iter()
            .any(|report| report.is(namespace, local))
    }

    fn privileges(&self) -> Vec<Privilege> {
        use Privilege::*;
        let collection = matches!(self.kind, DavKind::Collection(_));
        let mut privileges = match self.rights {
            Rights::FreeBusy => return vec![ReadFreeBusy, ReadPrivileges],
            Rights::Read | Rights::Write => vec![Read, ReadPrivileges],
        };
        if let DavKind::Collection(collection) = &self.kind {
            // La RFC 4791 §6.1.1 le compte dans `read`, sur un agenda.
            let calendar = |name: &XmlName| name.is(&XmlNamespace::CalDav, "calendar");
            if collection.types.iter().any(calendar) {
                privileges.push(ReadFreeBusy);
            }
            let boxed = |name| {
                let mut types = collection.types.iter();
                types.any(|one: &XmlName| one.is(&XmlNamespace::CalDav, name))
            };
            if boxed("schedule-inbox") {
                // Ses heures de travail et l'agenda qui reçoit les invitations
                privileges.extend([WriteProperties, Unbind]);
                privileges.extend(DELIVER.map(Schedule));
            }
            if boxed("schedule-outbox") {
                privileges.extend(SEND.map(Schedule));
            }
        }
        if self.rights == Rights::Write {
            privileges.extend([Write, WriteContent, WriteProperties]);
            if collection {
                privileges.extend([Bind, Unbind]);
            }
        }
        privileges
    }
}

/// Droits d'une boîte d'arrivée, puis de départ ; le premier réunit les autres.
const DELIVER: [&str; 4] = [
    "schedule-deliver",
    "schedule-deliver-invite",
    "schedule-deliver-reply",
    "schedule-query-freebusy",
];
const SEND: [&str; 4] = [
    "schedule-send",
    "schedule-send-invite",
    "schedule-send-reply",
    "schedule-send-freebusy",
];

impl Privilege {
    /// Nom de l'élément.
    pub(super) fn name(self) -> XmlName {
        dav(match self {
            Self::ReadFreeBusy => return XmlName::new(XmlNamespace::CalDav, "read-free-busy"),
            Self::Schedule(name) => return XmlName::new(XmlNamespace::CalDav, name),
            Self::Read => "read",
            Self::ReadPrivileges => "read-current-user-privilege-set",
            Self::Write => "write",
            Self::WriteContent => "write-content",
            Self::WriteProperties => "write-properties",
            Self::Bind => "bind",
            Self::Unbind => "unbind",
        })
    }
}

impl Computed {
    fn addresses(self, resource: &DavResource, context: &DavContext) -> Option<Vec<String>> {
        Some(vec![match self {
            Self::CurrentUser => context.principal.to_string(),
            Self::PrincipalUrl if matches!(resource.kind, DavKind::Principal) => {
                resource.path.to_string()
            }
            Self::Principals => context.principals.to_string(),
            Self::Owner => resource.owner.as_ref()?.to_string(),
            _ => return None,
        }])
    }

    fn exists(self, resource: &DavResource, context: &DavContext) -> bool {
        match self {
            Self::ResourceType | Self::Privileges | Self::Reports => true,
            Self::ETag => resource.etag.is_some(),
            Self::Modified => resource.modified.and_then(date::format).is_some(),
            Self::Created => resource.created.is_some(),
            Self::Length | Self::ContentType => matches!(resource.kind, DavKind::Object(_)),
            Self::SyncToken | Self::CTag => resource.sync_token().is_some(),
            Self::ScheduleTag => resource.schedule_tag().is_some(),
            Self::CurrentUser | Self::PrincipalUrl | Self::Principals | Self::Owner => {
                self.addresses(resource, context).is_some()
            }
        }
    }

    fn write(
        self,
        resource: &DavResource,
        context: &DavContext,
        xml: &mut XmlWriter<String>,
    ) -> fmt::Result {
        if let Some(addresses) = self.addresses(resource, context) {
            return write_addresses(xml, &addresses);
        }
        let object = match &resource.kind {
            DavKind::Object(object) => Some(object),
            _ => None,
        };
        let text = match self {
            Self::ResourceType => {
                match &resource.kind {
                    DavKind::Principal => empty(xml, &dav("principal"))?,
                    DavKind::Collection(collection) => {
                        empty(xml, &dav("collection"))?;
                        for name in &collection.types {
                            empty(xml, name)?;
                        }
                    }
                    DavKind::Object(_) => {}
                }
                None
            }
            Self::Privileges => {
                for privilege in resource.privileges() {
                    xml.start(&dav("privilege"), &[])?;
                    empty(xml, &privilege.name())?;
                    xml.end()?;
                }
                None
            }
            Self::Reports => {
                for report in resource.reports() {
                    xml.start(&dav("supported-report"), &[])?;
                    xml.start(&dav("report"), &[])?;
                    empty(xml, &report)?;
                    xml.end()?;
                    xml.end()?;
                }
                None
            }
            Self::ETag => resource.etag.as_ref().map(ToString::to_string),
            Self::ScheduleTag => resource.schedule_tag().map(ToString::to_string),
            Self::Modified => resource.modified.and_then(date::format),
            // RFC 3339, sans fraction de seconde.
            Self::Created => resource
                .created
                .map(|date| date.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()),
            Self::Length => object.map(|object| object.length.to_string()),
            Self::ContentType => object.map(|object| object.content_type.clone()),
            Self::SyncToken | Self::CTag => {
                resource.sync_token().map(|token| context.sync_token(token))
            }
            Self::CurrentUser | Self::PrincipalUrl | Self::Principals | Self::Owner => None,
        };
        text.map_or(Ok(()), |text| xml.text(&text))
    }
}

fn empty(xml: &mut XmlWriter<String>, name: &XmlName) -> fmt::Result {
    xml.start(name, &[])?;
    xml.end()
}
