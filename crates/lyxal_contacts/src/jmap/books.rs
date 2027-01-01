// SPDX-License-Identifier: AGPL-3.0-only

//! `AddressBook/get` et `/changes` (RFC 9610 §2), sur les carnets lus à l'ouverture du compte. Les
//! descriptions, jusqu'à 16 Kio par carnet, ne sont lues que demandées ; l'état n'en prend que l'empreinte.

use super::{json_of, key, method_error, AccountView};
use crate::models::{AccessLevel, AccountBook, AccountDetailsParams, ContactsRecordId};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    method::{project, select_properties, ChangesArguments, GetArguments, GetResponse},
    service::Meter,
    state::SeenState,
    types::Id,
};
use lyxal_surreal::ToSql;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

/// Place d'un carnet en JSON, sans sa description.
pub(super) const BOOK_BYTES: u64 = 4 * 1024;
/// Place d'un carnet dans un état.
const STATE_BYTES: u64 = 256;
/// Carnets dont les descriptions sont lues ensemble.
const DETAILED: usize = 50;
/// Place d'une description, 16 Kio au plus : reçue, lue, puis en JSON.
pub(super) const DESCRIPTION_BYTES: u64 = 3 * 16 * 1024;
pub(super) const DESCRIPTION: &str = "description";

/// Propriétés connues.
const PROPERTIES: [&str; 8] = [
    "id",
    "name",
    DESCRIPTION,
    "sortOrder",
    "isDefault",
    "isSubscribed",
    "shareWith",
    "myRights",
];

/// Carnet tel qu'une personne le voit.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AddressBook<'b> {
    pub(super) id: Id,
    name: &'b str,
    description: Option<&'b str>,
    sort_order: i64,
    is_default: bool,
    is_subscribed: bool,
    /// Toujours `null` : ce serveur n'offre pas la RFC 9670 (RFC 9610 §2), et `mayShare` est faux.
    share_with: Option<()>,
    my_rights: Rights,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Rights {
    may_read: bool,
    may_write: bool,
    /// Modifier `shareWith`, ce que ce serveur n'offre pas encore.
    may_share: bool,
    may_delete: bool,
}

impl<'b> AddressBook<'b> {
    pub(super) fn new(
        book: &'b AccountBook,
        description: Option<&'b str>,
    ) -> Result<Self, MethodError> {
        Ok(Self {
            id: key(&book.id)?,
            name: &book.name,
            description,
            sort_order: book.sort_order,
            is_default: book.default,
            is_subscribed: book.subscribed,
            share_with: None,
            my_rights: Rights {
                may_read: true,
                may_write: book.level.writes(),
                may_share: false,
                may_delete: book.level == AccessLevel::Owner,
            },
        })
    }
}

/// État de ces carnets.
pub(super) fn state_of(books: &[AccountBook]) -> Result<SeenState, MethodError> {
    let mut state = SeenState::default();
    for book in books {
        let one = AddressBook::new(book, None)?;
        let seen = format!("{}{}", json_of(&one)?, book.details);
        state.insert(one.id, &seen);
    }
    Ok(state)
}

impl AccountView {
    /// État des carnets du compte.
    async fn books_state(&self, meter: &mut Meter) -> Result<SeenState, MethodError> {
        let books = self.books.clone();
        let start = meter.used();
        meter.take(BOOK_BYTES * books.len() as u64)?;
        let state = meter.blocking(start, move || state_of(&books)).await??;
        meter.take(STATE_BYTES * self.books.len() as u64)?;
        Ok(state)
    }

    pub(super) async fn book_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let limits = &self.contacts.limits;
        let get = GetArguments::read(&mut fields, limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &PROPERTIES)?;
        let is_detailed = properties.contains(&DESCRIPTION);
        if get.ids.is_none() && self.books.len() > limits.max_objects_in_get {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        // Rangs des carnets à rendre
        let mut asked: Option<BTreeSet<Id>> = get.ids.map(|ids| ids.into_iter().collect());
        let mut ranks = Vec::new();
        for (rank, one) in self.books.iter().enumerate() {
            let id = key(&one.id)?;
            if asked.as_mut().is_none_or(|ids| ids.remove(&id)) {
                ranks.push(rank);
            }
        }
        let mut not_found: Vec<Id> = asked.into_iter().flatten().collect();
        // Avant les descriptions : un changement survenu depuis sera rendu par `/changes`
        let state = self.books_state(meter).await?.write();
        let mut list = Vec::with_capacity(ranks.len());
        for page in ranks.chunks(DETAILED) {
            let start = meter.used();
            let place = BOOK_BYTES + if is_detailed { DESCRIPTION_BYTES } else { 0 };
            meter.take(place * page.len() as u64)?;
            let books = page.iter().filter_map(|&rank| self.books.get(rank));
            let mut work = Vec::with_capacity(page.len());
            if is_detailed {
                let ids = books.clone().map(|one| one.id.clone()).collect();
                let mut found = self.descriptions(ids).await?;
                for (one, &rank) in books.zip(page) {
                    match found.remove(&one.id.to_sql()) {
                        Some(description) => work.push((rank, description)),
                        // Fermé à la personne depuis l'ouverture du compte
                        None => not_found.push(key(&one.id)?),
                    }
                }
            } else {
                work.extend(page.iter().map(|&rank| (rank, None)));
            }
            let (books, properties) = (self.books.clone(), properties.clone());
            let shown = move || shown(&books, &work, &properties);
            for one in meter.blocking(start, shown).await?? {
                meter.hold(&one)?;
                list.push(one);
            }
        }
        GetResponse {
            account_id: Some(self.id.clone()),
            state: Some(state),
            list,
            not_found,
        }
        .into_value()
    }

    /// Descriptions de ces carnets ([`DETAILED`] au plus), sans ceux que la personne ne lit plus.
    pub(super) async fn descriptions(
        &self,
        books: Vec<ContactsRecordId>,
    ) -> Result<HashMap<String, Option<String>>, MethodError> {
        let params = AccountDetailsParams {
            books,
            person: Some(self.person.named()),
        };
        let found = self.contacts.store.account_details(params).await;
        let found = found.map_err(method_error)?.into_iter();
        Ok(found
            .map(|one| (one.id.to_sql(), one.description))
            .collect())
    }

    pub(super) async fn book_changes(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let since = SeenState::read(&arguments.since_state);
        let since = since.ok_or(MethodErrorKind::CannotCalculateChanges)?;
        let now = self.books_state(meter).await?;
        json_of(&since.changes(&now, self.id.clone(), arguments))
    }
}

/// Carnets de ces rangs, avec leur description, réduits à ces propriétés.
fn shown(
    books: &[AccountBook],
    asked: &[(usize, Option<String>)],
    properties: &[&str],
) -> Result<Vec<Value>, MethodError> {
    let asked = asked.iter();
    let asked = asked.filter_map(|(rank, description)| Some((books.get(*rank)?, description)));
    asked
        .map(|(book, description)| {
            project(&AddressBook::new(book, description.as_deref())?, properties)
        })
        .collect()
}
