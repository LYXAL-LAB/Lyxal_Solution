// SPDX-License-Identifier: AGPL-3.0-only

//! Ce que le moteur demande à un magasin.

use crate::{
    tz::Zone,
    webdav::{
        CalendarScope, DavCondition, DavStatus, ETag, PrincipalSearch, PropertyChange,
        PropertyQuery, ResourcePath,
    },
    xml::{XmlName, XmlNamespace, XmlNode, XmlValue},
    Address,
};
use async_trait::async_trait;
use jiff::Timestamp;
use std::borrow::Cow;

/// Requête interrompue : ni la faute du client, ni une réponse à lui expliquer. `503` si rien n'est
/// parti, sinon la connexion est coupée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DavFailure {
    /// Le magasin n'a pas répondu, ou a répondu n'importe quoi. Il écrit la cause au journal, sans
    /// donnée personnelle.
    #[error("magasin indisponible")]
    Store,
    /// Plus assez de mémoire pour lire la suite.
    #[error("mémoire épuisée")]
    Memory,
    /// Une valeur du magasin ne peut pas s'écrire en XML.
    #[error("réponse impossible à écrire")]
    Unwritable,
}

impl From<std::fmt::Error> for DavFailure {
    fn from(_: std::fmt::Error) -> Self {
        Self::Unwritable
    }
}

/// Magasin d'un service, ouvert au nom d'**une** personne.
///
/// * **Droits** : lui seul en décide. Une ressource que la personne ne voit pas est absente
///   (`None`, [`WriteRefusal::NotFound`], [`WriteRefusal::NoParent`]) : rien ne doit distinguer les
///   deux.
/// * **Adresses** : complètes, depuis la racine du site. La barre finale ne compte pas à la lecture ;
///   le magasin l'écrit sur une collection.
/// * **Pages** : une page s'arrête avant de dépasser `max_bytes` ([`DavResource::weight`]), sauf si
///   sa première ressource le dépasse à elle seule. Une ressource pèse au plus
///   [`DavResource::MAX_WEIGHT`].
/// * **Propriétés** : le magasin rend les siennes parmi celles de `query` ; celles que le moteur
///   calcule sont sans effet. Pour [`PropertyQuery::Names`], toutes, valeur ignorée ; pour
///   [`PropertyQuery::All`], `displayname`, les propriétés inconnues rangées, et celles
///   d'`include`.
#[async_trait]
pub trait DavStore: Send + Sync {
    /// Ressources à ces adresses, dans l'ordre : toutes, ou les premières si la page est pleine
    /// (une au moins).
    async fn read(
        &self,
        paths: &[ResourcePath],
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Vec<Option<DavResource>>, DavFailure>;

    /// Objets et leur texte, chacun lu avec le sien, dans l'ordre. Un objet a pu grandir depuis que
    /// sa longueur a été rendue : le premier texte qui ferait dépasser `max_bytes` en tout n'est pas
    /// lu, sa place dit [`ContentRead::TooLong`], et la réponse s'arrête là.
    async fn contents(
        &self,
        paths: &[ResourcePath],
        max_bytes: usize,
    ) -> Result<Vec<ContentRead>, DavFailure>;

    /// Objets d'un agenda qui peuvent répondre à une recherche, rendus comme par
    /// [`DavStore::members`]. La sorte de `scope` est exacte ; sa période peut l'être moins : le
    /// moteur juge les occurrences sur le texte. Un magasin sans agenda n'y répond pas.
    async fn candidates(
        &self,
        collection: &ResourcePath,
        scope: &CalendarScope,
        after: Option<&str>,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        let _ = (collection, scope, after, query, max_bytes);
        Err(DavFailure::Store)
    }

    /// Adresses de la personne à qui est cet agenda : ce qu'elle a refusé ne l'occupe pas. Aucune
    /// pour l'agenda d'une organisation. Un magasin sans agenda n'y répond pas.
    async fn calendar_owner(&self, calendar: &ResourcePath) -> Result<Vec<Address>, DavFailure> {
        let _ = calendar;
        Err(DavFailure::Store)
    }

    /// Ce que la personne connectée peut savoir du temps de `guests` : une place pour chacun, `None`
    /// s'il est inconnu ou ne se laisse pas interroger. `None` en tout : `organizer` n'est pas une
    /// adresse de la personne connectée. `outbox` : la boîte de départ interrogée. Un magasin sans boîte de départ n'y répond pas.
    async fn busy_people(
        &self,
        outbox: &ResourcePath,
        organizer: &Address,
        guests: &[Address],
    ) -> Result<Option<Vec<Option<BusyPerson>>>, DavFailure> {
        let _ = (outbox, organizer, guests);
        Err(DavFailure::Store)
    }

    /// Compose et met en file la contre-proposition, ou le refus, que demande l'iCalendar `asked`,
    /// déjà lisible, au nom de la personne de cette boîte de départ. Un magasin sans boîte de
    /// départ n'y répond pas.
    async fn propose(&self, outbox: &ResourcePath, asked: &str) -> Result<Proposed, DavFailure> {
        let _ = (outbox, asked);
        Err(DavFailure::Store)
    }

    /// Textes d'un agenda de [`BusyPerson`] qui peuvent toucher `period`, après `after`, au plus
    /// `max_bytes` en tout.
    async fn busy_texts(
        &self,
        outbox: &ResourcePath,
        calendar: &str,
        period: (Timestamp, Timestamp),
        after: Option<&str>,
        max_bytes: usize,
    ) -> Result<BusyPage, DavFailure> {
        let _ = (outbox, calendar, period, after, max_bytes);
        Err(DavFailure::Store)
    }

    /// Texte des heures de travail d'une [`BusyPerson`], de [`MAX_AVAILABILITY`] octets au plus ;
    /// `None` : retirées depuis.
    ///
    /// [`MAX_AVAILABILITY`]: crate::webdav::MAX_AVAILABILITY
    async fn busy_availability(
        &self,
        outbox: &ResourcePath,
        availability: &str,
    ) -> Result<Option<String>, DavFailure> {
        let _ = (outbox, availability);
        Err(DavFailure::Store)
    }

    /// Exécute `work`, un calcul de quelques millisecondes ou plus, hors de la boucle asynchrone.
    async fn compute(&self, work: Box<dyn FnOnce() + Send>) -> Result<(), DavFailure>;

    /// Propriétés que ce service ajoute à la personne connectée, parmi celles que `query` demande.
    async fn principal(&self, query: &PropertyQuery) -> Result<Vec<DavProperty>, DavFailure> {
        let _ = query;
        Ok(Vec::new())
    }

    /// Membres directs que la personne voit, triés par leur dernier segment, après `after`.
    async fn members(
        &self,
        collection: &ResourcePath,
        after: Option<&str>,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure>;

    /// Membres changés depuis `since` (jeton sans son préfixe ; `None` : tous), au plus `limit`.
    /// `None` : jeton inconnu, trop vieux ou d'une autre collection.
    ///
    /// Une page incomplète rend un jeton valable, qui mène à la suite. La borne haute, fixée à la
    /// première page, y est gardée : une même adresse n'apparaît donc pas deux fois dans une
    /// réponse, et un changement fait entre deux pages attend la synchronisation suivante.
    async fn changes(
        &self,
        collection: &ResourcePath,
        since: Option<&str>,
        limit: usize,
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Option<SyncPage>, DavFailure>;

    /// Propriétés que [`DavStore::search`] sait chercher, et leur nom en français.
    fn searchable(&self) -> Vec<(XmlName, &'static str)>;

    /// Personnes de l'organisation, au plus `limit` et `max_bytes`, si la personne connectée a le droit de les
    /// chercher ; sinon elle seule, ou aucune.
    async fn search(
        &self,
        search: &PrincipalSearch,
        query: &PropertyQuery,
        limit: usize,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure>;

    /// Écrit un objet. `expected` est recontrôlé **dans la transaction** de l'écriture, ici et
    /// ci-dessous ([`WriteRefusal::Changed`]).
    async fn put(
        &self,
        path: &ResourcePath,
        content: &[u8],
        content_type: Option<&str>,
        expected: &[ExpectedState],
    ) -> Result<Result<Stored, WriteRefusal>, DavFailure>;

    /// Supprime une ressource et ce qu'elle contient. `reply` : faux si l'invité ne veut pas que
    /// l'organisateur soit prévenu (`Schedule-Reply: F`).
    async fn delete(
        &self,
        path: &ResourcePath,
        expected: &[ExpectedState],
        reply: bool,
    ) -> Result<Result<(), WriteRefusal>, DavFailure>;

    /// Copie ou déplace une ressource.
    async fn relocate(
        &self,
        relocation: &Relocation,
        expected: &[ExpectedState],
    ) -> Result<Result<Stored, WriteRefusal>, DavFailure>;

    /// Crée une collection, avec toutes ses propriétés ou pas du tout.
    async fn create_collection(
        &self,
        collection: &NewCollection,
        expected: &[ExpectedState],
    ) -> Result<Result<(), WriteRefusal>, DavFailure>;

    /// Modifie des propriétés, dans l'ordre, toutes ou aucune.
    async fn update_properties(
        &self,
        path: &ResourcePath,
        changes: &[PropertyChange],
        expected: &[ExpectedState],
    ) -> Result<Result<(), WriteRefusal>, DavFailure>;
}

/// Ressource que la personne voit.
#[derive(Clone)]
pub struct DavResource {
    /// Adresse, telle qu'elle est rendue aux logiciels.
    pub path: ResourcePath,
    /// Sorte.
    pub kind: DavKind,
    /// Droits de la personne sur elle.
    pub rights: Rights,
    /// Personne à qui elle appartient.
    pub owner: Option<ResourcePath>,
    /// `getetag`. Un objet en a toujours un.
    pub etag: Option<ETag>,
    /// `getlastmodified`.
    pub modified: Option<Timestamp>,
    /// `creationdate`.
    pub created: Option<Timestamp>,
    /// Propriétés du magasin, parmi celles demandées.
    pub properties: Vec<DavProperty>,
}

/// Sorte d'une ressource.
#[derive(Clone)]
pub enum DavKind {
    /// Collection.
    Collection(Collection),
    /// Personne (RFC 3744 §4) : pas une collection.
    Principal,
    /// Objet : un rendez-vous, un contact.
    Object(Object),
}

/// Ce que le moteur doit savoir d'une collection.
#[derive(Clone, Default)]
pub struct Collection {
    /// Types en plus de `collection` (`calendar`, `addressbook`).
    pub types: Vec<XmlName>,
    /// Rapports qu'elle accepte ; `expand-property` et `sync-collection` sont ajoutés par le
    /// moteur.
    pub reports: Vec<XmlName>,
    /// Jeton de son état, sans préfixe ; `None` si elle ne se synchronise pas. Il contient de quoi
    /// reconnaître sa collection.
    pub sync_token: Option<String>,
    /// Fuseau des heures flottantes d'un agenda ; `None` : UTC.
    pub zone: Option<Zone>,
    /// Ne contient aucune collection : `Depth: infinity` y vaut `1`.
    pub leaf: bool,
}

/// Ce que le moteur doit savoir d'un objet.
#[derive(Clone)]
pub struct Object {
    /// `getcontenttype`.
    pub content_type: String,
    /// `getcontentlength`.
    pub length: u64,
    /// `Schedule-Tag`, pour une réunion du titulaire (RFC 6638 §3.2.10).
    pub schedule_tag: Option<ETag>,
}

impl Object {
    /// Une fiche de contact.
    pub(super) fn is_card(&self) -> bool {
        let kind = self.content_type.split(';').next().unwrap_or_default();
        kind.trim().eq_ignore_ascii_case("text/vcard")
    }
}

/// Objet lu avec son texte.
pub struct Content {
    /// Objet, sans propriété du magasin.
    pub resource: DavResource,
    /// Texte, à l'octet près : [`DavResource::MAX_WEIGHT`] au plus.
    pub bytes: Vec<u8>,
}

/// Résultat de [`DavStore::contents`] pour une adresse.
pub enum ContentRead {
    /// Objet et son texte.
    Found(Box<Content>),
    /// Aucun objet à cette adresse.
    Absent,
    /// Texte non lu, de cette longueur.
    TooLong(usize),
}

/// Droits de la personne sur une ressource, déjà décidés : ils ne servent qu'à écrire
/// `current-user-privilege-set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rights {
    /// Occupé ou libre seulement.
    FreeBusy,
    /// Lire.
    Read,
    /// Lire et écrire.
    Write,
}

/// Privilège, dans `current-user-privilege-set` et dans un refus `need-privileges`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Privilege {
    /// `CALDAV:read-free-busy`.
    ReadFreeBusy,
    /// `read`.
    Read,
    /// `read-current-user-privilege-set`.
    ReadPrivileges,
    /// `write`, qui réunit les quatre suivants.
    Write,
    /// `write-content` : remplacer un objet.
    WriteContent,
    /// `write-properties`.
    WriteProperties,
    /// `bind` : ajouter un membre.
    Bind,
    /// `unbind` : retirer un membre.
    Unbind,
    /// Droit d'une boîte d'invitations (RFC 6638 §6), sous l'espace de CalDAV.
    Schedule(&'static str),
}

/// Propriété du magasin.
#[derive(Clone)]
pub struct DavProperty {
    /// Nom.
    pub name: XmlName,
    /// Valeur.
    pub value: PropertyValue,
}

/// Valeur d'une propriété.
#[derive(Clone)]
pub enum PropertyValue {
    /// Texte.
    Text(String),
    /// Adresses, chacune dans un `href` : ressources du site, ou `mailto:`. `expand-property` les
    /// développe.
    Addresses(Vec<String>),
    /// Élément entier, tel qu'il a été reçu ou construit ; son nom est celui de la propriété.
    Element(XmlValue),
    /// Elle existe, mais ne peut pas être rendue.
    Refused(DavStatus, DavCondition),
}

impl DavResource {
    /// Poids le plus grand d'une ressource : un objet de 1 Mio et ses propriétés.
    pub const MAX_WEIGHT: usize = 1024 * 1024 + 256 * 1024;

    /// Poids en mémoire, compté de la même façon par le magasin et par le moteur.
    pub fn weight(&self) -> usize {
        let path = |path: &ResourcePath| path.segments().map(|s| s.len() + 24).sum::<usize>();
        let properties = self.properties.iter().map(DavProperty::weight);
        let own = size_of::<Self>() + path(&self.path) + self.owner.as_ref().map_or(0, path);
        properties.fold(own, usize::saturating_add)
    }

    pub(super) fn zone(&self) -> Option<Zone> {
        match &self.kind {
            DavKind::Collection(collection) => collection.zone.clone(),
            _ => None,
        }
    }

    pub(super) fn is_outbox(&self) -> bool {
        matches!(&self.kind, DavKind::Collection(one)
            if one.types.iter().any(|name| name.is(&XmlNamespace::CalDav, "schedule-outbox")))
    }

    pub(super) fn is_calendar(&self) -> bool {
        let calendar = |name: &XmlName| name.is(&XmlNamespace::CalDav, "calendar");
        matches!(&self.kind, DavKind::Collection(collection) if collection.types.iter().any(calendar))
    }

    pub(super) fn is_addressbook(&self) -> bool {
        let book = |name: &XmlName| name.is(&XmlNamespace::CardDav, "addressbook");
        matches!(&self.kind, DavKind::Collection(collection) if collection.types.iter().any(book))
    }

    /// `displayname` lu, s'il n'est pas vide.
    pub(super) fn display_name(&self) -> Option<Cow<'_, str>> {
        let named = |property: &&DavProperty| property.name.is(&XmlNamespace::Dav, "displayname");
        let name = match &self.properties.iter().find(named)?.value {
            PropertyValue::Text(name) => Cow::Borrowed(name.as_str()),
            PropertyValue::Element(value) => value.text(),
            _ => return None,
        };
        (!name.is_empty()).then_some(name)
    }

    pub(super) fn schedule_tag(&self) -> Option<&ETag> {
        match &self.kind {
            DavKind::Object(object) => object.schedule_tag.as_ref(),
            _ => None,
        }
    }

    /// Jeton d'une collection synchronisée.
    pub(super) fn sync_token(&self) -> Option<&str> {
        match &self.kind {
            DavKind::Collection(collection) => collection.sync_token.as_deref(),
            _ => None,
        }
    }
}

impl DavProperty {
    pub(super) fn weight(&self) -> usize {
        let value = match &self.value {
            PropertyValue::Text(text) => text.len(),
            PropertyValue::Addresses(all) => all.iter().map(|one| one.len() + 24).sum(),
            PropertyValue::Element(value) => element_weight(value),
            PropertyValue::Refused(..) => 0,
        };
        size_of::<Self>() + value
    }
}

fn element_weight(value: &XmlValue) -> usize {
    let attributes = value.start.attributes.iter();
    let attributes = attributes.map(|a| size_of_val(a) + a.name.local().len() + a.value.len());
    let children = value.children.iter().map(|child| match child {
        XmlNode::Element(child) => size_of::<XmlNode>() + element_weight(child),
        XmlNode::Text(text) => size_of::<XmlNode>() + text.len(),
    });
    value.start.name.local().len() + attributes.chain(children).sum::<usize>()
}

/// Page de membres.
#[derive(Default)]
pub struct MemberPage {
    /// Membres ; un au moins si `more`.
    pub members: Vec<DavResource>,
    /// Il en reste.
    pub more: bool,
}

/// Page de changements.
pub struct SyncPage {
    /// Changements ; un au moins si `more`.
    pub changes: Vec<SyncChange>,
    /// Jeton de l'état atteint, sans préfixe. Une adresse peut le porter.
    pub token: String,
    /// Il en reste.
    pub more: bool,
}

/// Membre changé.
pub struct SyncChange {
    /// Adresse.
    pub path: ResourcePath,
    /// `None` : supprimé, même s'il a aussi été créé depuis le jeton (RFC 6578 §3.5.2).
    pub resource: Option<DavResource>,
}

/// État lu par le moteur, sur lequel les conditions du client ont été jugées. Si la ressource n'est
/// plus dans cet état au moment d'écrire, le magasin n'écrit rien et rend
/// [`WriteRefusal::Changed`].
#[derive(Clone)]
pub struct ExpectedState {
    /// Ressource.
    pub path: ResourcePath,
    /// Son état ; `None` : absente.
    pub state: Option<ResourceState>,
}

/// État d'une ressource présente. Un champ vide n'est pas comparé.
#[derive(Clone)]
pub struct ResourceState {
    /// `ETag`.
    pub etag: Option<ETag>,
    /// Date de modification, à la précision du magasin : donnée quand le client en dépend, car une
    /// collection n'a pas d'`ETag`.
    pub modified: Option<Timestamp>,
    /// Jeton de la collection, sans préfixe.
    pub sync_token: Option<String>,
    /// `Schedule-Tag`, donné quand le client en dépend. Les réponses d'invités rangées
    /// depuis sont alors à garder dans le texte écrit (RFC 6638 §3.2.10.1).
    pub schedule_tag: Option<ETag>,
}

/// Objet écrit.
pub struct Stored {
    /// Créé, et non remplacé.
    pub created: bool,
    /// `ETag`, seulement si le texte rangé est celui qui a été reçu, à l'octet près
    /// (RFC 4791 §5.3.4).
    pub etag: Option<ETag>,
    /// `Schedule-Tag` d'une réunion, même si l'`ETag` est tu.
    pub schedule_tag: Option<ETag>,
}

/// Copie ou déplacement.
pub struct Relocation {
    /// Source.
    pub from: ResourcePath,
    /// Destination, hors de la source.
    pub to: ResourcePath,
    /// Copie ou déplacement.
    pub mode: RelocationMode,
    /// Remplacer une destination existante ; sinon [`WriteRefusal::Exists`].
    pub overwrite: bool,
}

/// Ce que [`DavStore::relocate`] fait de la source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocationMode {
    /// `MOVE`.
    Move,
    /// `COPY`, avec ce que contient une collection.
    Copy,
    /// `COPY` avec `Depth: 0` : une collection sans ses membres.
    CopyAlone,
}

/// Collection à créer.
pub struct NewCollection {
    /// Adresse.
    pub path: ResourcePath,
    /// Types demandés en plus de `collection`. Un type inconnu est refusé
    /// ([`WriteRefusal::Properties`], `valid-resourcetype`).
    pub types: Vec<XmlName>,
    /// Propriétés, sans `resourcetype`.
    pub properties: Vec<XmlValue>,
}

/// Écriture refusée ; rien n'a été écrit.
///
/// Une ressource que la personne ne voit pas n'est jamais remplacée ni supprimée, même avec la
/// collection qui la contient : l'écriture est refusée ([`WriteRefusal::Denied`]). Ce refus se
/// distingue d'une création : un magasin ne range donc aucune ressource invisible dans une
/// collection où la personne peut écrire.
pub enum WriteRefusal {
    /// Une des ressources d'`expected` a changé : le moteur relit et juge de nouveau.
    Changed,
    /// Ressource absente ou invisible.
    NotFound,
    /// La collection qui doit recevoir la ressource est absente ou invisible.
    NoParent,
    /// La destination existe déjà.
    Exists,
    /// Cette opération n'a pas de sens sur cette sorte de ressource.
    NotAllowed,
    /// Droits manquants, sur des ressources que la personne voit.
    Denied(Vec<(ResourcePath, Privilege)>),
    /// Précondition de la norme.
    Condition(DavCondition),
    /// Propriétés refusées, une au moins.
    Properties(Vec<PropertyRefusal>),
    /// Quota ou taille dépassés.
    Full,
}

/// Propriété refusée.
pub struct PropertyRefusal {
    /// Nom.
    pub name: XmlName,
    /// Statut.
    pub status: DavStatus,
    /// Précondition.
    pub condition: Option<DavCondition>,
}

/// Personne dont on demande le temps occupé.
#[derive(Clone)]
pub struct BusyPerson {
    /// Ses adresses : sa réponse à une invitation se lit sur leur ligne.
    pub addresses: Vec<Address>,
    /// Ses agendas qui comptent.
    pub calendars: Vec<BusyCalendar>,
    /// Nom de ses heures de travail pour le magasin, jamais montré ; `None` : elle n'en dit rien.
    pub availability: Option<String>,
}

/// Agenda de cette personne.
#[derive(Clone)]
pub struct BusyCalendar {
    /// Nom pour le magasin, jamais montré.
    pub key: String,
    /// Fuseau des heures flottantes.
    pub zone: Option<Zone>,
    /// N'y comptent que les réunions auxquelles la personne participe, sûrement ou peut-être.
    pub attending: bool,
}

/// Suite d'une contre-proposition, ou de son refus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proposed {
    /// En file pour son destinataire ; `status` : code et texte (RFC 6638 §3.2.9).
    Sent {
        /// À qui.
        recipient: Address,
        /// Par exemple `1.2;Delivered`.
        status: &'static str,
    },
    /// Réunion ou occurrence inconnue de la personne.
    Unknown,
    /// Trop de messages envoyés.
    Full,
    /// Refus.
    Refused(DavCondition),
}

/// Textes d'un agenda, sans rien d'autre.
#[derive(Default)]
pub struct BusyPage {
    /// Textes.
    pub texts: Vec<String>,
    /// Où reprendre, plus grand à chaque page ; `None` : fin.
    pub next: Option<String>,
}
