// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/dav-proto/src/responses/{multistatus,propstat,
// error}.rs. Réécrit pour Lyxal : écriture au fur et à mesure, sans arbre.

//! Réponses `207`, statuts et préconditions (RFC 4918 §13, §14 et §16).

use super::{error::DavRequestError, grammar::dav, path::ResourcePath};
use crate::xml::{XmlName, XmlNamespace, XmlValue, XmlWriter};
use std::fmt;

/// Statut écrit dans une réponse `207`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DavStatus {
    /// `200` : propriété rendue ou modifiée.
    Ok,
    /// `403` : refusé.
    Forbidden,
    /// `404` : ressource ou propriété absente.
    NotFound,
    /// `409` : valeur impossible.
    Conflict,
    /// `424` : non fait, parce qu'une autre modification a échoué.
    FailedDependency,
    /// `507` : réponse tronquée.
    InsufficientStorage,
}

impl DavStatus {
    /// Ligne de statut, toujours en `HTTP/1.1` : des logiciels comparent ce texte exact.
    pub fn line(self) -> &'static str {
        match self {
            Self::Ok => "HTTP/1.1 200 OK",
            Self::Forbidden => "HTTP/1.1 403 Forbidden",
            Self::NotFound => "HTTP/1.1 404 Not Found",
            Self::Conflict => "HTTP/1.1 409 Conflict",
            Self::FailedDependency => "HTTP/1.1 424 Failed Dependency",
            Self::InsufficientStorage => "HTTP/1.1 507 Insufficient Storage",
        }
    }
}

/// Précondition non tenue, écrite dans `DAV:error`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DavCondition {
    /// `cannot-modify-protected-property` (RFC 4918 §16).
    ProtectedProperty,
    /// `propfind-finite-depth` (RFC 4918 §16).
    FiniteDepth,
    /// `valid-sync-token` (RFC 6578 §3.2).
    ValidSyncToken,
    /// `sync-traversal-supported` (RFC 6578 §3.2).
    SyncTraversal,
    /// `number-of-matches-within-limits` (RFC 3744 §9.4, RFC 6578 §3.2).
    MatchesWithinLimits,
    /// `supported-report` (RFC 3253 §3.6).
    SupportedReport,
    /// `valid-resourcetype` (RFC 5689 §3.3).
    ValidResourceType,
    /// `need-privileges` (RFC 3744 §7.1.1) : droits manquants, chacun sur sa ressource.
    NeedPrivileges(Vec<(ResourcePath, XmlName)>),
    /// `CALDAV:supported-calendar-data` (RFC 4791 §5.3.2.1) : autre chose que de l'iCalendar 2.0.
    SupportedCalendarData,
    /// `CALDAV:valid-calendar-data` : iCalendar illisible.
    ValidCalendarData,
    /// `CALDAV:valid-calendar-object-resource` : lisible, mais pas un objet d'agenda.
    ValidCalendarObject,
    /// `CALDAV:supported-calendar-component` : l'agenda n'accepte pas cette sorte d'objet.
    SupportedCalendarComponent,
    /// `CALDAV:no-uid-conflict` : l'objet qui porte déjà cet `UID`.
    NoUidConflict(ResourcePath),
    /// `CALDAV:max-resource-size`.
    MaxResourceSize,
    /// `DAV:resource-must-be-null` (RFC 4791 §5.3.1.1) : l'adresse est prise.
    ResourceMustBeNull,
    /// `CALDAV:max-attendees-per-instance`.
    MaxAttendees,
    /// `CALDAV:unique-scheduling-object-resource` (RFC 6638 §3.2.4.1) : la réunion est déjà là.
    UniqueScheduling(ResourcePath),
    /// `CALDAV:same-organizer-in-all-components` (RFC 6638 §3.2.4.2), changement d'organisateur
    /// compris.
    SameOrganizer,
    /// `CALDAV:valid-scheduling-message` (RFC 6638 §5.2.1), un `400`.
    ValidSchedulingMessage,
    /// `CALDAV:valid-organizer` (RFC 6638 §5.2.2) : on ne demande qu'en son nom.
    ValidOrganizer,
    /// `CALDAV:valid-schedule-default-calendar-URL` (RFC 6638 §4.3.1.2) : pas un agenda où ranger
    /// une invitation.
    ValidScheduleDefaultCalendar,
    /// `CALDAV:valid-filter` (RFC 4791 §7.8) : filtre mal formé.
    ValidFilter,
    /// `CALDAV:supported-filter` : critère que ce serveur ne connaît pas.
    SupportedFilter,
    /// `CALDAV:supported-collation` : comparaison de textes que ce serveur ne connaît pas.
    SupportedCollation,
    /// `CALDAV:calendar-collection-location-ok` (RFC 4791 §5.3.1.1) : pas d'agenda à cette adresse.
    CalendarLocation,
    /// Refus propre aux carnets.
    Card(CardCondition),
}

/// Refus propre aux carnets (`CARDDAV:`, RFC 6352 §5.2, §6.3.2.1 et §8.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardCondition {
    /// `supported-address-data` : autre chose que du vCard 3.0 ou 4.0.
    SupportedAddressData,
    /// `valid-address-data` : fiche illisible.
    ValidAddressData,
    /// `no-uid-conflict` : une autre fiche du carnet, celle-ci, a cet `UID`.
    NoUidConflict(ResourcePath),
    /// `max-resource-size`.
    MaxResourceSize,
    /// `supported-filter` : filtre que le serveur ne comprend pas.
    SupportedFilter,
    /// `supported-collation`.
    SupportedCollation,
    /// `addressbook-collection-location-ok` : pas de carnet à cette adresse.
    Location,
}

impl From<CardCondition> for DavRequestError {
    fn from(condition: CardCondition) -> Self {
        Self::Condition(DavCondition::Card(condition))
    }
}

impl CardCondition {
    fn name(&self) -> &'static str {
        match self {
            Self::SupportedAddressData => "supported-address-data",
            Self::ValidAddressData => "valid-address-data",
            Self::NoUidConflict(_) => "no-uid-conflict",
            Self::MaxResourceSize => "max-resource-size",
            Self::SupportedFilter => "supported-filter",
            Self::SupportedCollation => "supported-collation",
            Self::Location => "addressbook-collection-location-ok",
        }
    }
}

impl DavCondition {
    /// Corps d'une réponse d'erreur, d'ordinaire un `403`.
    pub fn document(&self) -> Result<String, fmt::Error> {
        let mut xml = XmlWriter::document(String::new(), &[XmlNamespace::Dav])?;
        self.write(&mut xml)?;
        xml.finish()
    }

    fn namespace(&self) -> XmlNamespace {
        match self {
            Self::SupportedCalendarData
            | Self::ValidCalendarData
            | Self::ValidCalendarObject
            | Self::SupportedCalendarComponent
            | Self::NoUidConflict(_)
            | Self::MaxResourceSize
            | Self::MaxAttendees
            | Self::UniqueScheduling(_)
            | Self::SameOrganizer
            | Self::ValidSchedulingMessage
            | Self::ValidOrganizer
            | Self::ValidScheduleDefaultCalendar
            | Self::ValidFilter
            | Self::SupportedFilter
            | Self::SupportedCollation
            | Self::CalendarLocation => XmlNamespace::CalDav,
            Self::Card(_) => XmlNamespace::CardDav,
            _ => XmlNamespace::Dav,
        }
    }

    fn write(&self, xml: &mut XmlWriter<String>) -> fmt::Result {
        xml.start(&dav("error"), &[])?;
        let name = match self {
            Self::ProtectedProperty => "cannot-modify-protected-property",
            Self::FiniteDepth => "propfind-finite-depth",
            Self::ValidSyncToken => "valid-sync-token",
            Self::SyncTraversal => "sync-traversal-supported",
            Self::MatchesWithinLimits => "number-of-matches-within-limits",
            Self::SupportedReport => "supported-report",
            Self::ValidResourceType => "valid-resourcetype",
            Self::NeedPrivileges(_) => "need-privileges",
            Self::SupportedCalendarData => "supported-calendar-data",
            Self::ValidCalendarData => "valid-calendar-data",
            Self::ValidCalendarObject => "valid-calendar-object-resource",
            Self::SupportedCalendarComponent => "supported-calendar-component",
            Self::NoUidConflict(_) => "no-uid-conflict",
            Self::MaxResourceSize => "max-resource-size",
            Self::ResourceMustBeNull => "resource-must-be-null",
            Self::MaxAttendees => "max-attendees-per-instance",
            Self::UniqueScheduling(_) => "unique-scheduling-object-resource",
            Self::SameOrganizer => "same-organizer-in-all-components",
            Self::ValidSchedulingMessage => "valid-scheduling-message",
            Self::ValidOrganizer => "valid-organizer",
            Self::ValidScheduleDefaultCalendar => "valid-schedule-default-calendar-URL",
            Self::ValidFilter => "valid-filter",
            Self::SupportedFilter => "supported-filter",
            Self::SupportedCollation => "supported-collation",
            Self::CalendarLocation => "calendar-collection-location-ok",
            Self::Card(condition) => condition.name(),
        };
        xml.start(&XmlName::new(self.namespace(), name), &[])?;
        if let Self::NoUidConflict(holder)
        | Self::UniqueScheduling(holder)
        | Self::Card(CardCondition::NoUidConflict(holder)) = self
        {
            text_element(xml, "href", &holder.to_string())?;
        }
        if let Self::NeedPrivileges(missing) = self {
            for (path, privilege) in missing {
                xml.start(&dav("resource"), &[])?;
                text_element(xml, "href", &path.to_string())?;
                xml.start(&dav("privilege"), &[])?;
                xml.start(privilege, &[])?;
                xml.end()?;
                xml.end()?;
                xml.end()?;
            }
        }
        xml.end()?;
        xml.end()
    }
}

/// Réponse `207`, écrite au fur et à mesure.
///
/// L'appelant ajoute des ressources et retire de temps en temps ce qui est écrit
/// ([`Multistatus::take`]) : la mémoire ne dépasse pas une ressource et le morceau en attente.
/// Rien n'est annulé après l'envoi d'un morceau : sur une panne, il coupe la connexion.
pub struct Multistatus {
    xml: XmlWriter<String>,
    minimal: bool,
}

impl Multistatus {
    /// Ouvre la réponse. `namespaces` : espaces déclarés une fois pour toutes ; `minimal` : le
    /// client a demandé `return=minimal`, les propriétés absentes ne sont pas nommées.
    pub fn new(namespaces: &[XmlNamespace], minimal: bool) -> Result<Self, fmt::Error> {
        let mut xml = XmlWriter::document(String::new(), namespaces)?;
        xml.start(&dav("multistatus"), &[])?;
        Ok(Self { xml, minimal })
    }

    /// Ouvre la réponse d'une ressource, propriété par propriété.
    pub fn response(&mut self, href: &str) -> Result<ResponseWriter<'_>, fmt::Error> {
        ResponseWriter::open(&mut self.xml, href, self.minimal)
    }

    /// Ressource dont seul le statut compte : absente, supprimée, ou réponse tronquée.
    pub fn status(
        &mut self,
        href: &str,
        status: DavStatus,
        condition: Option<&DavCondition>,
    ) -> fmt::Result {
        self.xml.start(&dav("response"), &[])?;
        text_element(&mut self.xml, "href", href)?;
        write_status(&mut self.xml, status, condition)?;
        self.xml.end()
    }

    /// Octets écrits et pas encore retirés.
    pub fn pending(&mut self) -> usize {
        self.xml.output().len()
    }

    /// Retire ce qui est déjà écrit, à envoyer tel quel.
    pub fn take(&mut self) -> String {
        std::mem::take(self.xml.output())
    }

    /// Ferme la réponse et rend le dernier morceau. `sync_token` : nouveau jeton, pour
    /// `sync-collection` seulement.
    pub fn finish(mut self, sync_token: Option<&str>) -> Result<String, fmt::Error> {
        if let Some(token) = sync_token {
            text_element(&mut self.xml, "sync-token", token)?;
        }
        self.xml.end()?;
        self.xml.finish()
    }
}

/// `DAV:response` d'une ressource.
pub struct ResponseWriter<'w>(PropertyStatuses<'w>);

impl<'w> ResponseWriter<'w> {
    /// Ouvre une réponse à l'endroit atteint : dans un `207`, ou à la place d'un `href` développé
    /// par `expand-property`.
    pub fn open(
        xml: &'w mut XmlWriter<String>,
        href: &str,
        minimal: bool,
    ) -> Result<Self, fmt::Error> {
        xml.start(&dav("response"), &[])?;
        text_element(xml, "href", href)?;
        Ok(Self(PropertyStatuses::new(xml, minimal)))
    }

    /// Résultats de cette ressource.
    pub fn properties(&mut self) -> &mut PropertyStatuses<'w> {
        &mut self.0
    }

    /// Ferme la réponse ; sans cet appel, le `207` ne peut plus être fini.
    pub fn finish(self) -> fmt::Result {
        self.0.finish()?.end()
    }
}

/// Résultats des propriétés d'une ressource, groupés par statut (`DAV:propstat`).
///
/// Les valeurs s'écrivent aussitôt ; les autres statuts sont gardés pour la fin.
pub struct PropertyStatuses<'w> {
    xml: &'w mut XmlWriter<String>,
    minimal: bool,
    /// Le `propstat` des valeurs est ouvert.
    found: bool,
    others: Vec<Refusal>,
}

/// Propriétés de même statut et de même raison.
struct Refusal {
    status: DavStatus,
    condition: Option<DavCondition>,
    names: Vec<XmlName>,
}

impl<'w> PropertyStatuses<'w> {
    fn new(xml: &'w mut XmlWriter<String>, minimal: bool) -> Self {
        Self {
            xml,
            minimal,
            found: false,
            others: Vec::new(),
        }
    }

    /// Propriété trouvée ou modifiée : `write` écrit sa valeur, rien pour un `propname` ou un
    /// `PROPPATCH`.
    pub fn found(
        &mut self,
        name: &XmlName,
        write: impl FnOnce(&mut XmlWriter<String>) -> fmt::Result,
    ) -> fmt::Result {
        self.open_found()?;
        self.xml.start(name, &[])?;
        let depth = self.xml.depth();
        write(self.xml)?;
        if self.xml.depth() != depth {
            return Err(fmt::Error);
        }
        self.xml.end()
    }

    /// Propriété rangée telle qu'elle a été reçue, langue comprise (RFC 4918 §4.3).
    pub fn stored(&mut self, value: &XmlValue) -> fmt::Result {
        self.open_found()?;
        self.xml.value(value)
    }

    /// Propriété sans valeur à rendre, et pourquoi. Avec `return=minimal`, une propriété absente
    /// n'est pas nommée (RFC 8144 §2.1).
    pub fn refused(&mut self, name: XmlName, status: DavStatus, condition: Option<DavCondition>) {
        if self.minimal && status == DavStatus::NotFound {
            return;
        }
        let same = |other: &&mut Refusal| other.status == status && other.condition == condition;
        match self.others.iter_mut().find(same) {
            Some(group) => group.names.push(name),
            None => self.others.push(Refusal {
                status,
                condition,
                names: vec![name],
            }),
        }
    }

    fn open_found(&mut self) -> fmt::Result {
        if !std::mem::replace(&mut self.found, true) {
            self.xml.start(&dav("propstat"), &[])?;
            self.xml.start(&dav("prop"), &[])?;
        }
        Ok(())
    }

    fn finish(mut self) -> Result<&'w mut XmlWriter<String>, fmt::Error> {
        if self.others.is_empty() {
            // Un `propstat` au moins, même vide.
            self.open_found()?;
        }
        if self.found {
            self.xml.end()?;
            write_status(self.xml, DavStatus::Ok, None)?;
            self.xml.end()?;
        }
        for group in &self.others {
            self.xml.start(&dav("propstat"), &[])?;
            self.xml.start(&dav("prop"), &[])?;
            for name in &group.names {
                self.xml.start(name, &[])?;
                self.xml.end()?;
            }
            self.xml.end()?;
            write_status(self.xml, group.status, group.condition.as_ref())?;
            self.xml.end()?;
        }
        Ok(self.xml)
    }
}

/// Document fait des seuls résultats de propriétés : `mkcol-response` (RFC 5689 §5.2).
pub fn property_statuses(
    root: &XmlName,
    write: impl FnOnce(&mut PropertyStatuses<'_>) -> fmt::Result,
) -> Result<String, fmt::Error> {
    let mut xml = XmlWriter::document(String::new(), &[XmlNamespace::Dav])?;
    xml.start(root, &[])?;
    let mut statuses = PropertyStatuses::new(&mut xml, false);
    write(&mut statuses)?;
    statuses.finish()?.end()?;
    xml.finish()
}

fn write_status(
    xml: &mut XmlWriter<String>,
    status: DavStatus,
    condition: Option<&DavCondition>,
) -> fmt::Result {
    text_element(xml, "status", status.line())?;
    condition.map_or(Ok(()), |condition| condition.write(xml))
}

pub(super) fn text_element(
    xml: &mut XmlWriter<String>,
    name: &'static str,
    text: &str,
) -> fmt::Result {
    xml.start(&dav(name), &[])?;
    xml.text(text)?;
    xml.end()
}
