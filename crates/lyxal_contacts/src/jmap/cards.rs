// SPDX-License-Identifier: AGPL-3.0-only

//! `ContactCard/get` et `/changes` (RFC 9610 §3), et photos des fiches.

use super::{json_of, key, method_error, AccountView};
use crate::{
    models::{
        AccountBook, AccountChangesParams, BookMark, CardFindParams, CardScanParams,
        ContactsRecordId, PlacedCard,
    },
    ContactsError,
};
use bytes::Bytes;
use futures::{stream, StreamExt};
use lyxal_dav::{
    jscontact::{is_card_property, CardPhotos, CardView, PhotoId},
    json::{Blobs, ReadOptions},
    text::reading_weight,
    vcard::{parse_vcards, Vcard},
    Limits,
};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    method::{ChangesArguments, ChangesResponse, GetArguments, GetResponse, UpdatedProperties},
    service::{Download, Meter},
    state::{self, ItemsState, Received},
    types::Id,
};
use lyxal_surreal::ToSql;
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{atomic::Ordering::Relaxed, Arc},
};

const DEFAULT_CHANGES: i64 = 500;
/// Borne de `fn::contacts_account_changes`.
const MAX_CHANGES: i64 = 5_000;
/// Place d'un changement, reçu de la base puis en JSON.
const CHANGE_BYTES: u64 = 256;
/// Fiches et octets de texte d'un appel à la base.
const TEXTS: usize = 500;
const TEXT_BYTES: u32 = 4 * 1024 * 1024;
/// Place des textes d'un appel : scellés, puis ouverts.
const PAGE_BYTES: u64 = 2 * TEXT_BYTES as u64;
/// Place, par excès, des fiches converties ensemble ; une plus grosse l'est seule.
const CONVERTED_BYTES: u64 = 4 * 1024 * 1024;
/// Place d'une photo à télécharger : sa fiche d'un Mio scellée, ouverte et lue, puis ses images.
const PHOTO_BYTES: u64 = 8 * 1024 * 1024;

/// Marque d'un carnet à son époque : un carnet qui en change devient inconnu.
pub(super) fn card_mark(book: &ContactsRecordId, epoch: &str) -> String {
    state::mark(&[&book.to_sql(), epoch])
}

fn mark(book: &AccountBook) -> String {
    card_mark(&book.id, &book.epoch)
}

/// Fiche à rendre.
struct Opened {
    id: Id,
    book: Id,
    /// Absent si les propriétés demandées ne demandent pas le texte.
    text: Option<Vec<u8>>,
}

impl AccountView {
    /// État des fiches à l'ouverture du compte : un changement survenu depuis sera rendu par
    /// `/changes`.
    pub(super) fn card_state(&self) -> ItemsState {
        let books = self.books.iter();
        let marks = books.map(|book| (mark(book), Received::at(book.seq)));
        ItemsState {
            personal: None,
            marks: marks.collect(),
        }
    }

    pub(super) async fn card_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let max = self.contacts.limits.max_objects_in_get;
        let get = GetArguments::read(&mut fields, &self.contacts.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = get.properties.as_deref();
        if !properties.is_none_or(|all| all.iter().all(|one| is_known(one))) {
            return Err(MethodError::invalid_arguments(["properties"]));
        }
        let asked = match get.ids {
            Some(ids) => ids,
            None => self.all_cards(max, meter).await?,
        };
        let properties = get.properties.map(Arc::new);
        let (mut list, mut not_found) = (Vec::with_capacity(asked.len()), Vec::new());
        let mut rest = asked.as_slice();
        while !rest.is_empty() {
            // Les fiches trouvées de cette page gardent leur place dans `meter`
            meter.take(PAGE_BYTES)?;
            let page = &rest[..rest.len().min(TEXTS)];
            let (opened, read) = self.open_cards(page, &properties, &mut not_found).await?;
            rest = &rest[read..];
            self.convert(opened, &properties, &mut list, &mut not_found, meter)
                .await?;
            meter.give_back(PAGE_BYTES);
        }
        GetResponse {
            account_id: Some(self.id.clone()),
            state: Some(self.card_state().write()),
            list,
            not_found,
        }
        .into_value()
    }

    /// Toutes les fiches du compte, `max` au plus.
    async fn all_cards(&self, max: usize, meter: &mut Meter) -> Result<Vec<Id>, MethodError> {
        let counted: i64 = self.books.iter().map(|book| book.card_count).sum();
        if usize::try_from(counted).is_ok_and(|counted| counted > max) {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        if self.books.is_empty() {
            return Ok(Vec::new());
        }
        let mut params = CardScanParams {
            books: self.book_ids(),
            uid: None,
            after: None,
            limit: Some(i64::try_from(max).unwrap_or(i64::MAX)),
            max_bytes: None,
            person: Some(self.person.named()),
        };
        meter.take(PAGE_BYTES)?;
        let mut all = BTreeSet::new();
        loop {
            let scan = self.contacts.store.card_scan(params.clone()).await;
            let scan = scan.map_err(method_error)?;
            for card in &scan.items {
                // Modifiée entre deux pages, une fiche revient
                all.insert(key(&card.id)?);
            }
            // Des fiches arrivées depuis l'ouverture du compte
            if all.len() > max {
                return Err(MethodErrorKind::RequestTooLarge.into());
            }
            params.after = scan.next;
            if params.after.is_none() {
                break;
            }
        }
        meter.give_back(PAGE_BYTES);
        Ok(all.into_iter().collect())
    }

    pub(super) fn book_ids(&self) -> Vec<ContactsRecordId> {
        self.books.iter().map(|book| book.id.clone()).collect()
    }

    /// Lit et ouvre le début de `page` ; rend aussi combien de fiches ont été lues.
    async fn open_cards(
        &self,
        page: &[Id],
        properties: &Option<Arc<Vec<String>>>,
        not_found: &mut Vec<Id>,
    ) -> Result<(Vec<Opened>, usize), MethodError> {
        let with_text = properties
            .as_ref()
            .is_none_or(|all| all.iter().any(|one| !is_own(one)));
        let items = self.find(page, with_text).await?;
        let read = items.len();
        let mut opened = Vec::with_capacity(read);
        for (id, item) in page.iter().zip(items) {
            match item.book.as_ref().filter(|book| self.held(book).is_some()) {
                Some(book) => opened.push(Opened {
                    id: id.clone(),
                    book: key(book)?,
                    text: if with_text {
                        Some(self.text(id, item).await?)
                    } else {
                        None
                    },
                }),
                None => not_found.push(id.clone()),
            }
        }
        Ok((opened, read))
    }

    /// Fiches de ces identifiants, dans l'ordre, jusqu'à la borne d'un appel.
    pub(super) async fn find(
        &self,
        ids: &[Id],
        content: bool,
    ) -> Result<Vec<PlacedCard>, MethodError> {
        let cards = ids.iter().map(card_record);
        let params = CardFindParams {
            cards: cards.collect(),
            content: Some(content),
            max_bytes: Some(TEXT_BYTES.into()),
            person: Some(self.person.named()),
        };
        let found = self.contacts.store.card_find(params).await;
        let mut items = found.map_err(method_error)?.items;
        items.retain(|one| one.too_long.is_none());
        // Une fiche tient dans un appel : ne rien lire est une panne, pas une fin
        if items.is_empty() {
            return Err(method_error(ContactsError::Interrupted));
        }
        Ok(items)
    }

    pub(super) async fn text(&self, id: &Id, item: PlacedCard) -> Result<Vec<u8>, MethodError> {
        let sealed = item.content.zip(item.sealed_key);
        let (content, key) = sealed.ok_or_else(|| super::unreadable("texte d'une fiche"))?;
        let (bodies, card) = (&self.contacts.bodies, card_record(id));
        let text = bodies.open(&self.person.tenant, &card, &content, &key);
        text.await.map_err(method_error)
    }

    /// Convertit des fiches, par groupes dont la place est prise d'avance.
    async fn convert(
        &self,
        opened: Vec<Opened>,
        properties: &Option<Arc<Vec<String>>>,
        list: &mut Vec<Value>,
        not_found: &mut Vec<Id>,
        meter: &mut Meter,
    ) -> Result<(), MethodError> {
        let mut opened = opened.into_iter().peekable();
        while let Some(first) = opened.next() {
            let mut bytes = weight(&first);
            let mut group = vec![first];
            while let Some(next) = opened.next_if(|one| bytes + weight(one) <= CONVERTED_BYTES) {
                bytes += weight(&next);
                group.push(next);
            }
            let start = meter.used();
            meter.take(bytes)?;
            let properties = properties.clone();
            let work = move || {
                let asked = properties.as_deref().map(Vec::as_slice);
                let cards = group.into_iter();
                let cards = cards.map(|one| contact(&one, asked).ok_or(one.id));
                cards.collect::<Vec<_>>()
            };
            let cards = meter.blocking(start, work).await?;
            for card in cards {
                match card {
                    Ok(card) => {
                        meter.hold(&card)?;
                        list.push(card);
                    }
                    Err(id) => {
                        self.contacts.unreadable.fetch_add(1, Relaxed);
                        tracing::warn!("JMAP : fiche rangée illisible en JSContact");
                        not_found.push(id);
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) async fn card_changes(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let unknown = || MethodError::from(MethodErrorKind::CannotCalculateChanges);
        let mut state = ItemsState::read(&arguments.since_state).ok_or_else(unknown)?;
        let mut response = ChangesResponse {
            account_id: self.id.clone(),
            new_state: arguments.since_state.clone(),
            old_state: arguments.since_state,
            has_more_changes: false,
            created: Vec::new(),
            updated: Vec::new(),
            destroyed: Vec::new(),
            updated_properties: UpdatedProperties::NotApplicable,
        };
        // Numéros lus à l'ouverture du compte, droits compris : rien n'a avancé depuis
        let now = self.card_state();
        if state == now {
            return json_of(&response);
        }
        // État d'un autre compte
        if state.personal != now.personal {
            return Err(unknown());
        }
        let marks = &mut state.marks;
        let names: BTreeMap<String, &ContactsRecordId> = self
            .books
            .iter()
            .map(|book| (mark(book), &book.id))
            .collect();
        // Carnet supprimé, fermé, ou d'une autre époque : ses fiches ne se disent plus une à une
        if marks.keys().any(|mark| !names.contains_key(mark)) {
            return Err(unknown());
        }
        let (mut known, mut initial) = (Vec::new(), Vec::new());
        for (mark, id) in &names {
            match marks.get(mark) {
                Some(Received { since, base }) => known.push(BookMark {
                    id: (*id).clone(),
                    since: *since,
                    base: *base,
                }),
                None => initial.push((*id).clone()),
            }
        }
        let limit = arguments.max_changes.map_or(DEFAULT_CHANGES, |max| {
            i64::try_from(max).map_or(MAX_CHANGES, |max| max.min(MAX_CHANGES))
        });
        meter.take(CHANGE_BYTES * limit.unsigned_abs())?;
        let params = AccountChangesParams {
            books: known,
            initial,
            limit: Some(limit),
            person: Some(self.person.named()),
        };
        let changes = self.contacts.store.account_changes(params).await;
        let changes = changes.map_err(|error| {
            if error.is_business_code("CONTACTS_NOT_FOUND") {
                return unknown();
            }
            method_error(error)
        })?;
        for (mark, id) in names {
            let received = marks.entry(mark).or_insert(Received::at(0));
            if let Some(reached) = changes.reached.iter().find(|one| one.id == *id) {
                received.since = reached.seq;
            }
            if !changes.more {
                received.base = received.since;
            }
        }
        let ids = |records: &[ContactsRecordId]| -> Result<Vec<Id>, MethodError> {
            records.iter().map(key).collect()
        };
        response.created = ids(&changes.created)?;
        response.updated = ids(&changes.updated)?;
        response.destroyed = ids(&changes.destroyed)?;
        response.new_state = state.write();
        response.has_more_changes = changes.more;
        json_of(&response)
    }

    /// Photo d'une fiche du compte, relue avec les droits du moment ; remplacée, elle n'existe plus.
    pub(super) async fn photo(
        &self,
        blob: &Id,
        meter: &mut Meter,
    ) -> Result<Option<Download>, MethodError> {
        let photo = PhotoId::parse(blob.as_str());
        let Some(card) = photo.and_then(|photo| Id::new(photo.card())) else {
            return Ok(None);
        };
        let start = meter.used();
        meter.take(PHOTO_BYTES)?;
        let found = self.find(std::slice::from_ref(&card), true).await?;
        let found = found.into_iter().next();
        let found = found.filter(|one| {
            one.book
                .as_ref()
                .is_some_and(|book| self.held(book).is_some())
        });
        let Some(found) = found else {
            return Ok(None);
        };
        let text = self.text(&card, found).await?;
        let blob = blob.clone();
        let work = move || {
            let photos = CardPhotos::new(card.as_str(), Some(&parsed(&text)?));
            photos.content(blob.as_str())
        };
        let Some(photo) = meter.blocking(start, work).await? else {
            return Ok(None);
        };
        let size = photo.content.len() as u64;
        meter.take(size)?;
        let content = stream::iter([Ok(Bytes::from(photo.content))]);
        Ok(Some(Download {
            size,
            content: content.boxed(),
        }))
    }
}

/// Propriété que le serveur connaît sans ouvrir le texte.
fn is_own(property: &str) -> bool {
    matches!(property, "id" | "addressBookIds")
}

fn is_known(property: &str) -> bool {
    is_own(property) || is_card_property(property)
}

pub(super) fn card_record(id: &Id) -> ContactsRecordId {
    ContactsRecordId::new("contacts_card", id.as_str())
}

/// Place d'une fiche pendant sa conversion, par excès : son texte, ses lignes et leurs valeurs, lues
/// puis écrites en JSON.
fn weight(card: &Opened) -> u64 {
    reading_weight(card.text.as_deref().unwrap_or_default())
}

pub(super) fn parsed(text: &[u8]) -> Option<Vcard> {
    let cards = parse_vcards(text, &Limits::default()).ok()?.value;
    cards.into_iter().next()
}

pub(super) fn read_options(photos: &CardPhotos) -> ReadOptions<'_> {
    ReadOptions {
        blobs: photos,
        ..ReadOptions::default()
    }
}

/// Objet rendu ; `None` si la fiche ne se lit pas en JSContact.
fn contact(card: &Opened, asked: Option<&[String]>) -> Option<Value> {
    let mut object = match &card.text {
        Some(text) => {
            let photos = CardPhotos::new(card.id.as_str(), None);
            let view = CardView::read(&parsed(text)?, &read_options(&photos)).ok()?;
            view.value.public_object()
        }
        None => Map::new(),
    };
    object.insert("id".into(), json!(card.id));
    object.insert("addressBookIds".into(), json!({ card.book.as_str(): true }));
    if let Some(asked) = asked {
        let asked: BTreeSet<&str> = asked.iter().map(String::as_str).collect();
        object.retain(|name, _| name == "id" || asked.contains(name.as_str()));
    }
    Some(Value::Object(object))
}
