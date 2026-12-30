// SPDX-License-Identifier: AGPL-3.0-only

//! Carnets d'une personne pour le moteur DAV.
//!
//! Adresses : `<dossier personnel>/<carnet>/<fiche>`. `ETag` et jetons : [`StoreToken`].
//!
//! Chaque opération passe d'abord par la session de la personne : la base y juge son droit. Seules
//! les lectures de fiches qui suivent prennent celle de l'hôte, en son nom.

mod properties;

use crate::{
    models::*,
    text::{datetime, timestamp, CardText},
    ContactsError, ContactsStore,
};
use async_trait::async_trait;
use lyxal_dav::{
    webdav::{
        CardCondition, Collection, Content, ContentRead, DavCondition, DavFailure, DavKind,
        DavResource, DavStatus, DavStore, ETag, ExpectedState, MemberPage, NewCollection, Object,
        PrincipalSearch, Privilege, PropertyChange, PropertyQuery, PropertyRefusal, Relocation,
        RelocationMode, ResourcePath, Rights, StoreToken, Stored, SyncChange, SyncPage,
        WriteRefusal,
    },
    xml::{XmlName, XmlNamespace, XmlNode, XmlValue},
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::{LyxalCallError, LyxalSurrealError, ToSql};
use properties::Draft;
use uuid::Uuid;

/// Fiches lus au plus par appel.
const PAGE: usize = 1_000;
/// Poids d'une fiche au plus : une fiche et trois adresses courtes.
const CARD_WEIGHT: usize = 2_048;
/// Octets d'un nom au plus, comme dans la base : rien n'existe sous un nom plus long.
const MAX_NAME: usize = 255;
const CONTENT_TYPE: &str = "text/vcard";

/// Personne connectée et ses adresses.
#[derive(Clone)]
pub struct ContactsPerson {
    /// Personne.
    pub identity: ContactsRecordId,
    /// Organisation active.
    pub organization: ContactsRecordId,
    /// Dossier de ses carnets.
    pub home: ResourcePath,
    /// Son adresse de personne.
    pub principal: ResourcePath,
}

/// Magasin DAV des carnets d'une personne.
pub struct ContactsDav {
    user: ContactsStore,
    host: ContactsStore,
    bodies: SealedTexts,
    person: ContactsPerson,
}

/// Ce que désigne une adresse.
#[derive(Clone, Copy)]
enum Place<'p> {
    Home,
    Book(&'p str),
    Card(&'p str, &'p str),
    Nothing,
}

fn rights(level: AccessLevel) -> Rights {
    if level.writes() {
        Rights::Write
    } else {
        Rights::Read
    }
}

type Written<T> = Result<Result<T, WriteRefusal>, DavFailure>;

/// Panne : le journal a le code, le client une erreur sans détail.
fn failure(error: impl Into<ContactsError>) -> DavFailure {
    let error = error.into();
    tracing::error!(code = %error.code(), error = %error, "carnet indisponible");
    DavFailure::Store
}

/// `None` si le carnet n'existe pas, ou n'est plus à cette personne.
fn found<T>(result: Result<T, LyxalSurrealError>) -> Result<Option<T>, DavFailure> {
    match result.map_err(ContactsError::from) {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.refusal() == Some("CONTACTS_NOT_FOUND") => Ok(None),
        Err(error) => Err(failure(error)),
    }
}

impl ContactsDav {
    /// `user` : session de la personne ; `host` : session système.
    pub fn new(
        user: ContactsStore,
        host: ContactsStore,
        bodies: SealedTexts,
        person: ContactsPerson,
    ) -> Self {
        Self {
            user,
            host,
            bodies,
            person,
        }
    }

    fn place<'p>(&self, path: &'p ResourcePath) -> Place<'p> {
        if !path.is_within(&self.person.home) {
            return Place::Nothing;
        }
        if path.segments().any(|name| name.len() > MAX_NAME) {
            return Place::Nothing;
        }
        let mut rest = path.segments().skip(self.person.home.segments().len());
        match (rest.next(), rest.next(), rest.next()) {
            (None, ..) => Place::Home,
            (Some(book), None, _) => Place::Book(book),
            (Some(book), Some(name), None) => Place::Card(book, name),
            _ => Place::Nothing,
        }
    }

    fn book_path(&self, book: &str) -> Result<ResourcePath, DavFailure> {
        let path = self.person.home.member(book, true);
        path.ok_or(DavFailure::Unwritable)
    }

    fn card_path(&self, book: &str, name: &str) -> Result<ResourcePath, DavFailure> {
        let path = self.book_path(book)?.member(name, false);
        path.ok_or(DavFailure::Unwritable)
    }

    fn reader(&self) -> Option<PersonRef> {
        Some(PersonRef {
            identity: self.person.identity.to_sql(),
            tenant: self.person.organization.to_sql(),
        })
    }

    /// Dossier des carnets ; ses carnets ne sont lus que pour `me-card`.
    async fn describe_home(&self, query: &PropertyQuery) -> Result<DavResource, DavFailure> {
        let mut properties = Vec::new();
        if query.wants(&properties::me_card(), false) {
            let books = self.books().await?;
            properties.extend(books.iter().find_map(properties::me_card_of));
        }
        Ok(DavResource {
            path: self.person.home.clone(),
            kind: DavKind::Collection(Collection::default()),
            rights: Rights::Write,
            owner: Some(self.person.principal.clone()),
            etag: None,
            modified: None,
            created: None,
            properties,
        })
    }

    async fn books(&self) -> Result<Vec<Book>, DavFailure> {
        let books = self.user.home_open(ContactsHomeParams::default()).await;
        books.map_err(failure)
    }

    /// Range `me-card` avec le carnet de la fiche qu'elle nomme, et l'ôte des autres.
    async fn set_me_card(&self, path: &ResourcePath, changes: &[PropertyChange]) -> Written<()> {
        let name = properties::me_card();
        let mut wanted = None;
        for change in changes {
            wanted = match change {
                PropertyChange::Set(value) if value.start.name == name => Some(value),
                PropertyChange::Remove(other) if *other == name => None,
                _ => return denied(path, Privilege::WriteProperties),
            };
        }
        let target = match wanted {
            None => None,
            Some(value) => {
                let address = href(value).and_then(|address| ResourcePath::parse(&address).ok());
                let place = address.as_ref().map(|address| self.place(address));
                let found = match place {
                    Some(Place::Card(book, card)) => self.card(book, card, false).await?,
                    _ => None,
                };
                match (place, found) {
                    (Some(Place::Card(book, _)), Some(_)) => Some((book.to_string(), value)),
                    _ => {
                        return Ok(Err(WriteRefusal::Properties(vec![PropertyRefusal {
                            name,
                            status: DavStatus::Conflict,
                            condition: None,
                        }])))
                    }
                }
            }
        };
        let params = properties::set_me_card(target);
        if let Err(error) = self.user.home_property_set(params).await {
            let (write, missing) = (Privilege::WriteProperties, WriteRefusal::Changed);
            return Ok(Err(self.refusal(error, path, write, missing)?));
        }
        Ok(Ok(()))
    }

    /// Adresse du propriétaire ; celle d'un autre n'est pas connue ici.
    fn owner(&self, level: AccessLevel) -> Option<ResourcePath> {
        (level == AccessLevel::Owner).then(|| self.person.principal.clone())
    }

    fn describe(&self, book: &Book, query: &PropertyQuery) -> Result<DavResource, DavFailure> {
        Ok(DavResource {
            path: self.book_path(&book.book)?,
            kind: DavKind::Collection(Collection {
                types: vec![XmlName::new(XmlNamespace::CardDav, "addressbook")],
                reports: ["addressbook-query", "addressbook-multiget"]
                    .map(|name| XmlName::new(XmlNamespace::CardDav, name))
                    .to_vec(),
                sync_token: Some(StoreToken::new(&book.epoch, book.seq).to_string()),
                zone: None,
                leaf: true,
            }),
            rights: rights(book.level),
            owner: self.owner(book.level),
            etag: None,
            modified: timestamp(&book.modified_at),
            created: timestamp(&book.created_at),
            properties: properties::of(book, query),
        })
    }

    fn describe_card(
        &self,
        book: &str,
        (epoch, level): (&str, AccessLevel),
        card: &Card,
    ) -> Result<DavResource, DavFailure> {
        Ok(DavResource {
            path: self.card_path(book, &card.name)?,
            kind: DavKind::Object(Object {
                content_type: format!("{CONTENT_TYPE}; charset=utf-8"),
                length: u64::try_from(card.size).unwrap_or(0),
                schedule_tag: None,
            }),
            rights: rights(level),
            owner: self.owner(level),
            etag: ETag::strong(format!("{epoch}-{}", card.seq)),
            modified: timestamp(&card.modified_at),
            created: timestamp(&card.created_at),
            properties: Vec::new(),
        })
    }

    /// Agenda de la personne : la base a jugé son droit.
    async fn book(&self, book: &str) -> Result<Option<Book>, DavFailure> {
        let book = book.to_string();
        found(self.user.book_get(BookGetParams { book }).await)
    }

    async fn cards(
        &self,
        book: &str,
        names: Vec<String>,
        content: bool,
        max_bytes: Option<usize>,
    ) -> Result<Option<FoundCards>, DavFailure> {
        if self.book(book).await?.is_none() {
            return Ok(None);
        }
        let params = CardGetParams {
            book: book.to_string(),
            names,
            content: Some(content),
            max_bytes: max_bytes.and_then(|max| i64::try_from(max).ok()),
            person: self.reader(),
        };
        found(self.host.card_get_many(params).await)
    }

    async fn card(
        &self,
        book: &str,
        name: &str,
        content: bool,
    ) -> Result<Option<(String, FoundCard)>, DavFailure> {
        let found = self.cards(book, vec![name.to_string()], content, None);
        let Some(mut found) = found.await? else {
            return Ok(None);
        };
        let one = found.items.pop().filter(|one| one.card.is_some());
        Ok(one.map(|one| (found.epoch, one)))
    }

    /// Fiche et texte en clair d'une fiche, lus ensemble.
    async fn text(
        &self,
        book: &str,
        name: &str,
    ) -> Result<Option<(String, Card, Vec<u8>)>, DavFailure> {
        let Some((epoch, one)) = self.card(book, name, true).await? else {
            return Ok(None);
        };
        let (card, text) = self.open(one).await?;
        Ok(Some((epoch, card, text)))
    }

    /// Texte en clair d'une fiche lu avec lui.
    async fn open(&self, one: FoundCard) -> Result<(Card, Vec<u8>), DavFailure> {
        let (Some(card), Some(content), Some(key)) = (one.card, one.content, one.sealed_key) else {
            tracing::error!("fiche sans texte");
            return Err(DavFailure::Store);
        };
        let organization = &self.person.organization;
        let text = self.bodies.open(organization, &card.id, &content, &key);
        let text = text.await.map_err(failure)?;
        Ok((card, text))
    }

    /// Fiches d'un carnet après `after`.
    async fn list(
        &self,
        book: &str,
        after: Option<&str>,
        max_bytes: usize,
    ) -> Result<MemberPage, DavFailure> {
        if self.book(book).await?.is_none() {
            return Ok(MemberPage::default());
        }
        let params = CardListParams {
            book: book.to_string(),
            after: after.map(str::to_string),
            limit: i64::try_from(page(max_bytes)).ok(),
            person: self.reader(),
        };
        let Some(found) = found(self.host.card_list(params).await)? else {
            return Ok(MemberPage::default());
        };
        let describe = |one: &Card| self.describe_card(book, (&found.epoch, found.level), one);
        let members: Result<_, _> = found.items.iter().map(describe).collect();
        Ok(MemberPage {
            members: members?,
            more: found.more,
        })
    }

    /// États attendus sous le dossier de la personne ; `None` s'il est déjà sûr que l'un d'eux ne
    /// vaut plus. Rien d'autre ne change pendant l'écriture : ni le dossier, ni ce qui est ailleurs.
    fn expected(&self, expected: &[ExpectedState]) -> Option<Vec<ExpectedEntry>> {
        let mut entries = Vec::new();
        for ExpectedState { path, state } in expected {
            let (book, name) = match self.place(path) {
                Place::Book(book) => (book, None),
                Place::Card(book, name) => (book, Some(name.to_string())),
                Place::Home | Place::Nothing => continue,
            };
            let mut entry = ExpectedEntry {
                book: book.to_string(),
                name,
                ..ExpectedEntry::default()
            };
            match state {
                None => entry.absent = Some(true),
                Some(state) => {
                    let etag = state.etag.as_ref().map(ToString::to_string);
                    let tag = etag.as_deref().map(|etag| etag.trim_matches('"'));
                    if let Some(tag) = tag.or(state.sync_token.as_deref()) {
                        let token = StoreToken::parse(tag)?;
                        entry.epoch = Some(token.epoch);
                        entry.seq = Some(token.seq);
                    }
                    entry.modified_at = match state.modified {
                        Some(at) => Some(datetime(at)?),
                        None => None,
                    };
                }
            }
            entries.push(entry);
        }
        Some(entries)
    }

    /// Refus de la base à `path`, ou panne. `missing` : ce que veut dire un carnet introuvable.
    fn refusal(
        &self,
        error: impl Into<ContactsError>,
        path: &ResourcePath,
        privilege: Privilege,
        missing: WriteRefusal,
    ) -> Result<WriteRefusal, DavFailure> {
        let error = error.into();
        Ok(match error.refusal() {
            Some("CONTACTS_CHANGED") => WriteRefusal::Changed,
            Some("CONTACTS_NOT_FOUND") => missing,
            Some("CONTACTS_CARD_NOT_FOUND") => WriteRefusal::NotFound,
            Some("CONTACTS_NAME_EXISTS" | "CONTACTS_KEY_EXISTS") => WriteRefusal::Exists,
            Some("CONTACTS_UID_CONFLICT") => {
                let holder = details(&error).and_then(|details| details.get("name")?.as_str());
                let Place::Card(book, name) = self.place(path) else {
                    return Err(failure(error));
                };
                let holder = self.card_path(book, holder.unwrap_or(name))?;
                WriteRefusal::Condition(DavCondition::Card(CardCondition::NoUidConflict(holder)))
            }
            Some("CONTACTS_CARD_TOO_LARGE") => {
                WriteRefusal::Condition(DavCondition::Card(CardCondition::MaxResourceSize))
            }
            Some("CONTACTS_QUOTA_EXCEEDED" | "CONTACTS_CARD_LIMIT" | "CONTACTS_BOOK_LIMIT") => {
                WriteRefusal::Full
            }
            Some(
                "CONTACTS_PERMISSION_DENIED"
                | "CONTACTS_ACCESS_DENIED"
                | "CONTACTS_WRITE_FORBIDDEN",
            ) => WriteRefusal::Denied(vec![(path.clone(), privilege)]),
            _ => return Err(failure(error)),
        })
    }

    async fn store(
        &self,
        path: &ResourcePath,
        (book, name): (&str, &str),
        text: CardText,
        expected: Vec<ExpectedEntry>,
    ) -> Written<Stored> {
        // La clé du texte est liée à la fiche : celui qui est là, ou un nouveau. Un autre arrivé
        // entre-temps est refusé par la base (`CONTACTS_CHANGED`).
        let previous = self.card(book, name, false).await?;
        let card = match previous.and_then(|(_, one)| one.card) {
            Some(previous) => previous.id,
            None => {
                // Une lettre d'abord : l'identifiant s'écrit sans guillemets
                let key = format!("o{}", Uuid::now_v7().simple());
                ContactsRecordId::new("contacts_card", key)
            }
        };
        let organization = &self.person.organization;
        let sealed = self.bodies.seal(organization, &card, &text.text).await;
        let sealed = sealed.map_err(failure)?;
        let params = CardPutParams {
            book: book.to_string(),
            name: name.to_string(),
            card: card.to_sql(),
            uid: text.uid,
            kind: text.kind.to_string(),
            display_name: text.display_name,
            organization: text.organization,
            emails: text.emails,
            members: text.members,
            size: i64::try_from(text.text.len()).unwrap_or(i64::MAX),
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
            expected,
        };
        Ok(match self.user.card_put(params).await {
            Ok(written) => Ok(stored(written, text.unchanged)),
            Err(error) => {
                Err(self.refusal(error, path, Privilege::WriteContent, WriteRefusal::NoParent)?)
            }
        })
    }

    /// Refus d'une écriture de propriétés : celles que la base a jugées impossibles, ou le reste.
    fn property_refusal(
        &self,
        error: LyxalSurrealError,
        asked: properties::Asked,
        path: &ResourcePath,
        privilege: Privilege,
        missing: WriteRefusal,
    ) -> Result<WriteRefusal, DavFailure> {
        let error = ContactsError::from(error);
        if error.refusal() == Some("CONTACTS_INVALID_PARAMETERS") {
            let fields = details(&error).and_then(|details| details.get("fields")?.as_object());
            let fields = fields.into_iter().flat_map(|fields| fields.keys());
            let refused = asked.refusals(fields.map(String::as_str));
            if !refused.is_empty() {
                return Ok(WriteRefusal::Properties(refused));
            }
        }
        self.refusal(error, path, privilege, missing)
    }
}

/// État rendu après une écriture. `ETag` tu si le texte rangé n'est pas celui reçu (RFC 4791
/// §5.3.4) : le logiciel relit alors la fiche.
fn stored(written: CardWritten, unchanged: bool) -> Stored {
    let etag = ETag::strong(format!("{}-{}", written.epoch, written.seq));
    Stored {
        created: written.created,
        etag: etag.filter(|_| unchanged),
        schedule_tag: None,
    }
}

fn details(error: &ContactsError) -> Option<&serde_json::Value> {
    match error {
        ContactsError::Surreal(error) => match error.as_ref() {
            LyxalSurrealError::Call(LyxalCallError::Business(refusal)) => Some(&refusal.details),
            _ => None,
        },
        _ => None,
    }
}

/// Texte du premier `href` d'une propriété.
fn href(value: &XmlValue) -> Option<String> {
    let mut children = value.children.iter();
    children.find_map(|child| match child {
        XmlNode::Element(one) if one.start.name.is(&XmlNamespace::Dav, "href") => {
            Some(one.text().trim().to_string())
        }
        _ => None,
    })
}

fn denied<T>(path: &ResourcePath, privilege: Privilege) -> Written<T> {
    Ok(Err(WriteRefusal::Denied(vec![(path.clone(), privilege)])))
}

/// Le type annoncé est celui d'un carnet, ou rien n'est annoncé.
fn is_card(content_type: Option<&str>) -> bool {
    content_type.is_none_or(|kind| {
        let kind = kind.split(';').next().unwrap_or_default();
        // Les deux derniers : noms d'avant la RFC 6350
        let known = [CONTENT_TYPE, "text/x-vcard", "text/directory"];
        known
            .iter()
            .any(|one| kind.trim().eq_ignore_ascii_case(one))
    })
}

/// Fiches d'une page de `max_bytes`.
fn page(max_bytes: usize) -> usize {
    (max_bytes / CARD_WEIGHT).clamp(1, PAGE)
}

#[async_trait]
impl DavStore for ContactsDav {
    async fn read(
        &self,
        paths: &[ResourcePath],
        query: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Vec<Option<DavResource>>, DavFailure> {
        // Les premières adresses d'un même carnet ; le moteur demande la suite
        let Some(first) = paths.first() else {
            return Ok(Vec::new());
        };
        let book = match self.place(first) {
            Place::Nothing => return Ok(vec![None]),
            Place::Home => return Ok(vec![Some(self.describe_home(query).await?)]),
            Place::Book(book) => {
                let book = self.book(book).await?;
                let one = book.map(|book| self.describe(&book, query));
                return Ok(vec![one.transpose()?]);
            }
            Place::Card(book, _) => book,
        };
        let names = paths.iter().map_while(|path| match self.place(path) {
            Place::Card(other, name) if other == book => Some(name.to_string()),
            _ => None,
        });
        let names: Vec<_> = names.take(page(max_bytes)).collect();
        let count = names.len();
        let Some(found) = self.cards(book, names, false, None).await? else {
            return Ok(vec![None; count]);
        };
        let describe = |one: &FoundCard| {
            let card = one.card.as_ref();
            let card = card.map(|one| self.describe_card(book, (&found.epoch, found.level), one));
            card.transpose()
        };
        found.items.iter().map(describe).collect()
    }

    async fn contents(
        &self,
        paths: &[ResourcePath],
        max_bytes: usize,
    ) -> Result<Vec<ContentRead>, DavFailure> {
        let mut read = Vec::with_capacity(paths.len());
        let mut left = max_bytes;
        while let Some(path) = paths.get(read.len()) {
            let Place::Card(book, _) = self.place(path) else {
                read.push(ContentRead::Absent);
                continue;
            };
            let rest = paths.iter().skip(read.len());
            let names = rest.map_while(|path| match self.place(path) {
                Place::Card(other, name) if other == book => Some(name.to_string()),
                _ => None,
            });
            let names: Vec<_> = names.take(PAGE).collect();
            let count = names.len();
            let Some(found) = self.cards(book, names, true, Some(left)).await? else {
                read.resize_with(read.len() + count, || ContentRead::Absent);
                continue;
            };
            let cut = found
                .items
                .last()
                .is_some_and(|one| one.too_long == Some(true));
            if found.items.len() > count || (found.items.len() < count && !cut) {
                return Err(DavFailure::Store);
            }
            for one in found.items {
                let Some(card) = &one.card else {
                    read.push(ContentRead::Absent);
                    continue;
                };
                if one.too_long == Some(true) {
                    let length = usize::try_from(card.size).map_err(|_| DavFailure::Store)?;
                    read.push(ContentRead::TooLong(length));
                    return Ok(read);
                }
                let (card, bytes) = self.open(one).await?;
                left = left.saturating_sub(bytes.len());
                let resource = self.describe_card(book, (&found.epoch, found.level), &card)?;
                read.push(ContentRead::Found(Box::new(Content { resource, bytes })));
            }
        }
        Ok(read)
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
        let book = match self.place(collection) {
            Place::Home => {
                let books = self.books().await?.into_iter();
                let next = |one: &Book| after.is_none_or(|after| one.book.as_str() > after);
                let mut members = Vec::new();
                let mut total = 0;
                for book in books.filter(next) {
                    let member = self.describe(&book, query)?;
                    total += member.weight();
                    if !members.is_empty() && total > max_bytes {
                        return Ok(MemberPage {
                            members,
                            more: true,
                        });
                    }
                    members.push(member);
                }
                return Ok(MemberPage {
                    members,
                    more: false,
                });
            }
            Place::Book(book) => book,
            Place::Card(..) | Place::Nothing => return Ok(MemberPage::default()),
        };
        self.list(book, after, max_bytes).await
    }

    async fn changes(
        &self,
        collection: &ResourcePath,
        since: Option<&str>,
        limit: usize,
        _: &PropertyQuery,
        max_bytes: usize,
    ) -> Result<Option<SyncPage>, DavFailure> {
        let Place::Book(book) = self.place(collection) else {
            return Ok(None);
        };
        let token = match since.map(StoreToken::parse) {
            None => None,
            Some(Some(token)) => Some(token),
            Some(None) => return Ok(None),
        };
        if self.book(book).await?.is_none() {
            return Ok(None);
        }
        let initial = token.as_ref().is_none_or(|token| token.initial);
        let params = ChangesParams {
            book: book.to_string(),
            epoch: token.as_ref().map(|token| token.epoch.clone()),
            since: token.as_ref().map(|token| token.seq),
            until: token.as_ref().and_then(|token| token.until),
            initial: Some(initial),
            limit: i64::try_from(limit.clamp(1, page(max_bytes))).ok(),
            person: self.reader(),
        };
        let found = match self.host.changes(params).await.map_err(ContactsError::from) {
            Ok(found) => found,
            Err(error) => {
                return match error.refusal() {
                    Some("CONTACTS_SYNC_TOKEN_EXPIRED" | "CONTACTS_NOT_FOUND") => Ok(None),
                    _ => Err(failure(error)),
                }
            }
        };
        let token = StoreToken {
            until: found.more.then_some(found.until),
            initial,
            ..StoreToken::new(&found.epoch, found.seq)
        };
        let changes = found.changes.iter().map(|change| {
            let card = change.card.as_ref();
            let card = card.map(|one| self.describe_card(book, (&found.epoch, found.level), one));
            Ok(SyncChange {
                path: self.card_path(book, &change.name)?,
                resource: card.transpose()?,
            })
        });
        Ok(Some(SyncPage {
            changes: changes.collect::<Result<_, DavFailure>>()?,
            token: token.to_string(),
            more: found.more,
        }))
    }

    /// Les personnes sont cherchées par le site de l'hôte.
    fn searchable(&self) -> Vec<(XmlName, &'static str)> {
        Vec::new()
    }

    async fn search(
        &self,
        _: &PrincipalSearch,
        _: &PropertyQuery,
        _: usize,
        _: usize,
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
    ) -> Written<Stored> {
        let place = match self.place(path) {
            Place::Card(book, name) => (book, name),
            Place::Home | Place::Book(_) => return Ok(Err(WriteRefusal::NotAllowed)),
            Place::Nothing => return Ok(Err(WriteRefusal::NoParent)),
        };
        if !is_card(content_type) {
            return Ok(Err(WriteRefusal::Condition(DavCondition::Card(
                CardCondition::SupportedAddressData,
            ))));
        }
        let Some(expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        let text = CardText::read(content.to_vec()).await;
        match text.ok_or(DavFailure::Store)? {
            Ok(text) => self.store(path, place, text, expected).await,
            Err(condition) => Ok(Err(WriteRefusal::Condition(condition))),
        }
    }

    async fn delete(
        &self,
        path: &ResourcePath,
        expected: &[ExpectedState],
        _reply: bool,
    ) -> Written<()> {
        let Some(expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        let deleted = match self.place(path) {
            Place::Nothing => return Ok(Err(WriteRefusal::NotFound)),
            Place::Home => return denied(path, Privilege::Unbind),
            Place::Book(book) => {
                let book = book.to_string();
                let params = BookDeleteParams { book, expected };
                self.user.book_delete(params).await.map(drop)
            }
            Place::Card(book, name) => {
                let params = CardDeleteParams {
                    book: book.to_string(),
                    name: name.to_string(),
                    expected,
                };
                self.user.card_delete(params).await.map(drop)
            }
        };
        Ok(match deleted {
            Ok(()) => Ok(()),
            Err(error) => {
                Err(self.refusal(error, path, Privilege::Unbind, WriteRefusal::NotFound)?)
            }
        })
    }

    async fn relocate(
        &self,
        relocation: &Relocation,
        expected: &[ExpectedState],
    ) -> Written<Stored> {
        let (from, to) = (&relocation.from, &relocation.to);
        let copy = relocation.mode != RelocationMode::Move;
        let source = match self.place(from) {
            Place::Nothing => return Ok(Err(WriteRefusal::NotFound)),
            // Ni le dossier ni un carnet entier ne se copient ou ne changent d'adresse
            Place::Home | Place::Book(_) if copy => return denied(to, Privilege::Bind),
            Place::Home | Place::Book(_) => return denied(from, Privilege::Unbind),
            Place::Card(book, name) => (book, name),
        };
        let target = match self.place(to) {
            Place::Card(book, name) => (book, name),
            Place::Home | Place::Book(_) => return denied(to, Privilege::Bind),
            Place::Nothing => return Ok(Err(WriteRefusal::NoParent)),
        };
        let Some(mut expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        if !copy {
            let params = CardMoveParams {
                book: source.0.to_string(),
                name: source.1.to_string(),
                to_book: target.0.to_string(),
                to_name: target.1.to_string(),
                overwrite: relocation.overwrite,
                expected,
            };
            return Ok(match self.user.card_move(params).await {
                Ok(written) => Ok(stored(written, true)),
                Err(error) => {
                    // Le carnet introuvable est celui d'arrivée si `field` le dit
                    let error = ContactsError::from(error);
                    let arrival = details(&error).is_some_and(|all| all.get("field").is_some());
                    let (path, privilege, missing) = if arrival {
                        (to, Privilege::Bind, WriteRefusal::NoParent)
                    } else if error.refusal() == Some("CONTACTS_ACCESS_DENIED") {
                        (from, Privilege::Unbind, WriteRefusal::NotFound)
                    } else {
                        (to, Privilege::Bind, WriteRefusal::NotFound)
                    };
                    Err(self.refusal(error, path, privilege, missing)?)
                }
            });
        }
        let Some((epoch, card, bytes)) = self.text(source.0, source.1).await? else {
            return Ok(Err(WriteRefusal::NotFound));
        };
        if !relocation.overwrite {
            if self.card(target.0, target.1, false).await?.is_some() {
                return Ok(Err(WriteRefusal::Exists));
            }
            // Relu par la base dans l'écriture : une fiche créé entre-temps n'est pas remplacé
            expected.push(ExpectedEntry {
                book: target.0.to_string(),
                name: Some(target.1.to_string()),
                absent: Some(true),
                ..ExpectedEntry::default()
            });
        }
        // La copie est celle du texte lu ici
        expected.push(ExpectedEntry {
            book: source.0.to_string(),
            name: Some(source.1.to_string()),
            seq: Some(card.seq),
            epoch: Some(epoch),
            ..ExpectedEntry::default()
        });
        match CardText::read(bytes).await.ok_or(DavFailure::Store)? {
            Ok(text) => self.store(to, target, text, expected).await,
            Err(condition) => Ok(Err(WriteRefusal::Condition(condition))),
        }
    }

    async fn create_collection(
        &self,
        collection: &NewCollection,
        expected: &[ExpectedState],
    ) -> Written<()> {
        let path = &collection.path;
        let book = match self.place(path) {
            Place::Book(book) => book,
            Place::Home => return Ok(Err(WriteRefusal::Exists)),
            Place::Card(book, _) => {
                return Ok(Err(match self.book(book).await? {
                    Some(_) => WriteRefusal::Condition(DavCondition::Card(CardCondition::Location)),
                    None => WriteRefusal::NoParent,
                }))
            }
            Place::Nothing => return Ok(Err(WriteRefusal::NoParent)),
        };
        // Rien d'autre qu'un carnet dans ce dossier
        if !matches!(collection.types.as_slice(), [kind] if kind.is(&XmlNamespace::CardDav, "addressbook"))
        {
            return Ok(Err(WriteRefusal::Properties(vec![PropertyRefusal {
                name: XmlName::new(XmlNamespace::Dav, "resourcetype"),
                status: DavStatus::Forbidden,
                condition: Some(DavCondition::ValidResourceType),
            }])));
        }
        let Some(expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        let draft = Draft::create(&collection.properties);
        let (params, asked) = match draft.into_create(book, expected) {
            Ok(ready) => ready,
            Err(refused) => return Ok(Err(WriteRefusal::Properties(refused))),
        };
        Ok(match self.user.book_create(params).await {
            Ok(_) => Ok(()),
            Err(error) => {
                let (bind, missing) = (Privilege::Bind, WriteRefusal::NoParent);
                Err(self.property_refusal(error, asked, path, bind, missing)?)
            }
        })
    }

    async fn update_properties(
        &self,
        path: &ResourcePath,
        changes: &[PropertyChange],
        expected: &[ExpectedState],
    ) -> Written<()> {
        let book = match self.place(path) {
            Place::Book(book) => self.book(book).await?,
            Place::Nothing => None,
            Place::Home => return self.set_me_card(path, changes).await,
            Place::Card(book, name) => {
                return match self.card(book, name, false).await? {
                    Some(_) => denied(path, Privilege::WriteProperties),
                    None => Ok(Err(WriteRefusal::NotFound)),
                }
            }
        };
        let Some(book) = book else {
            return Ok(Err(WriteRefusal::NotFound));
        };
        let Some(mut expected) = self.expected(expected) else {
            return Ok(Err(WriteRefusal::Changed));
        };
        // Les propriétés inconnues sont remplacées ensemble : la liste lue ici doit encore valoir
        expected.push(ExpectedEntry {
            book: book.book.clone(),
            modified_at: Some(book.modified_at),
            ..ExpectedEntry::default()
        });
        let draft = Draft::update(&book, changes);
        let (params, asked) = match draft.into_update(&book.book, expected) {
            Ok(ready) => ready,
            Err(refused) => return Ok(Err(WriteRefusal::Properties(refused))),
        };
        Ok(match self.user.book_update(params).await {
            Ok(_) => Ok(()),
            Err(error) => {
                let (write, missing) = (Privilege::WriteProperties, WriteRefusal::NotFound);
                Err(self.property_refusal(error, asked, path, write, missing)?)
            }
        })
    }
}
