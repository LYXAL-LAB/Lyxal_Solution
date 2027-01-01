// SPDX-License-Identifier: AGPL-3.0-only

//! `AddressBook/get` et `/changes` (RFC 9610 §2), sur les carnets lus à l'ouverture du compte.

use super::{json_of, key, AccountView};
use crate::models::{AccessLevel, AccountBook};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    method::{project, select_properties, ChangesArguments, GetArguments, GetResponse},
    state::SeenState,
    types::Id,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;

/// Propriétés connues.
const PROPERTIES: [&str; 8] = [
    "id",
    "name",
    "description",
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
    pub(super) fn new(book: &'b AccountBook) -> Result<Self, MethodError> {
        Ok(Self {
            id: key(&book.id)?,
            name: &book.name,
            description: book.description.as_deref(),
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
        let book = AddressBook::new(book)?;
        let seen = json_of(&book)?.to_string();
        state.insert(book.id, &seen);
    }
    Ok(state)
}

impl AccountView {
    pub(super) fn book_get(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let limits = &self.contacts.limits;
        let get = GetArguments::read(&mut fields, limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &PROPERTIES)?;
        let books: Vec<_> = self
            .books
            .iter()
            .map(AddressBook::new)
            .collect::<Result<_, _>>()?;
        if get.ids.is_none() && books.len() > limits.max_objects_in_get {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let asked: Option<BTreeSet<&Id>> = get.ids.as_ref().map(|ids| ids.iter().collect());
        let known: BTreeSet<&Id> = books.iter().map(|book| &book.id).collect();
        let ids = get.ids.iter().flatten();
        let not_found = ids.filter(|id| !known.contains(id)).cloned().collect();
        let list = books
            .iter()
            .filter(|book| asked.as_ref().is_none_or(|ids| ids.contains(&book.id)))
            .map(|book| project(book, &properties))
            .collect::<Result<_, _>>()?;
        json_of(&GetResponse {
            account_id: Some(self.id.clone()),
            state: Some(state_of(&self.books)?.write()),
            list,
            not_found,
        })
    }

    pub(super) fn book_changes(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let since = SeenState::read(&arguments.since_state);
        let since = since.ok_or(MethodErrorKind::CannotCalculateChanges)?;
        let now = state_of(&self.books)?;
        json_of(&since.changes(&now, self.id.clone(), arguments))
    }
}
