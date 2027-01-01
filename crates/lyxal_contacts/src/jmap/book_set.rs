// SPDX-License-Identifier: AGPL-3.0-only

//! `AddressBook/set` (RFC 9610 §2.3). Chaque carnet a sa transaction. Nom, description, rang et
//! abonnement sont propres à la personne ; un carnet se crée et se supprime chez soi seulement.

use super::{
    books::{AddressBook, BOOK_BYTES, DESCRIPTION, DESCRIPTION_BYTES},
    compose::differences,
    json_of, key,
    set::{forbidden, not_found, BookWriter, Failure},
    AccountView,
};
use crate::models::{
    AccountBook, AccountSeen, BookCreateParams, BookDefaultParams, BookDeleteParams,
    BookUpdateParams, ContactsRecordId,
};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind, SetError},
    fields::Fields,
    method::{SetArguments, SetResponse},
    patch::PatchObject,
    service::Call,
    types::{Id, IdRef},
};
use lyxal_surreal::ToSql;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use uuid::Uuid;

/// Propriétés posées par le serveur.
const FIXED: [&str; 3] = ["id", "isDefault", "myRights"];
/// Octets d'un nom (RFC 9610 §2).
const MAX_NAME: usize = 255;

impl AccountView {
    pub(super) async fn book_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let set = SetArguments::read(&mut fields, &self.contacts.limits)?;
        let remove_contents = fields.value("onDestroyRemoveContents").unwrap_or(false);
        let default: Option<IdRef> = fields.nullable("onSuccessSetIsDefault");
        let set = fields.arguments(Some(set))?;
        // Carnets du compte avant et après chaque écriture, exigés, et reçus de la base ; puis un carnet
        // et sa description, lus, demandés et écrits
        let place = 4 * BOOK_BYTES * (self.books.len() + set.create.len() + 1) as u64;
        call.meter.take(place + 3 * DESCRIPTION_BYTES)?;
        let mut writer = BookWriter::open(self, set.if_in_state.as_deref())?;
        let mut response = SetResponse::default();
        // Identifiant de création de chaque carnet neuf
        let mut creations = BTreeMap::new();
        for (creation, fields) in set.create {
            match self.book_create(fields, &mut writer, call).await {
                Ok((id, answer)) => {
                    call.created.insert(creation.clone(), id.clone());
                    creations.insert(id, creation.clone());
                    response.created.insert(creation, answer);
                }
                Err(failure) => {
                    response.not_created.insert(creation, failure.object()?);
                }
            }
        }
        for reference in set.will_destroy {
            let refused = SetError::new(SetError::WILL_DESTROY);
            response.not_updated.insert(reference.to_string(), refused);
        }
        for (reference, patch) in set.update {
            let done = match (patch, call.created.resolve(&reference)) {
                (Err(error), _) => Err(error.into()),
                (_, None) => Err(not_found().into()),
                (Ok(patch), Some(id)) => {
                    let updated = self.book_update(&id, &patch, &mut writer, call).await;
                    updated.map(|answer| (id, answer))
                }
            };
            match done {
                Ok((id, answer)) => {
                    response.updated.insert(id, answer);
                }
                Err(failure) => {
                    let name = reference.to_string();
                    response.not_updated.insert(name, failure.object()?);
                }
            }
        }
        for reference in set.destroy {
            let done = match call.created.resolve(&reference) {
                Some(id) => {
                    let gone = self.book_destroy(&id, remove_contents, &mut writer, call);
                    gone.await.map(|()| id)
                }
                None => Err(not_found().into()),
            };
            match done {
                Ok(id) => response.destroyed.push(id),
                Err(failure) => {
                    let name = reference.to_string();
                    response.not_destroyed.insert(name, failure.object()?);
                }
            }
        }
        let refused = response.not_created.len() + response.not_updated.len();
        if refused + response.not_destroyed.len() == 0 {
            if let Some(id) = default.and_then(|default| call.created.resolve(&default)) {
                self.book_default(&id, &mut writer, call).await?;
            }
        }
        tell_default(&writer, &creations, &mut response)?;
        let (old_state, new_state) = writer.states()?;
        response.account_id = Some(self.id.clone());
        response.old_state = Some(old_state);
        response.new_state = Some(new_state);
        response.into_value()
    }

    async fn book_create(
        &self,
        mut fields: Fields,
        writer: &mut BookWriter,
        call: &mut Call<'_>,
    ) -> Result<(Id, Value), Failure> {
        if writer.until.is_late() {
            return Err(SetError::try_later().into());
        }
        if !self.is_personal {
            return Err(forbidden().into());
        }
        let asked = fields.take_rest();
        let mut wanted = Wanted::read(asked.clone())?;
        let name = wanted.name.take().flatten();
        let name = name.ok_or_else(|| SetError::invalid_properties(["name"]))?;
        if wanted.subscribed.flatten() == Some(false) {
            return Err(forbidden().into());
        }
        let address = Uuid::now_v7().to_string();
        let params = BookCreateParams {
            book: address.clone(),
            name: Some(name),
            description: wanted.description.flatten(),
            sort_order: wanted.sort_order.flatten(),
            account: Some(self.books_seen(writer)),
            ..BookCreateParams::default()
        };
        let writing = self.opened.user.account_book_create(params);
        let written = self.write(call, writing).await?;
        writer.note(written.account)?;
        let mut books = writer.now().iter();
        let book = books.find(|book| book.book.as_deref() == Some(&address));
        let book = book.ok_or_else(|| super::unreadable("carnet neuf"))?;
        let book_id = key(&book.id)?;
        let shown = object(book, written.description)?;
        let answer = differences(shown, &asked);
        Ok((book_id, Value::Object(answer)))
    }

    async fn book_update(
        &self,
        id: &Id,
        patch: &PatchObject,
        writer: &mut BookWriter,
        call: &mut Call<'_>,
    ) -> Result<Value, Failure> {
        if writer.until.is_late() {
            return Err(SetError::try_later().into());
        }
        let book = known(writer, id).ok_or_else(not_found)?;
        // Partager un carnet passe d'ordinaire par un chemin dans `shareWith`
        let shares = |path: &[String]| path.len() > 1 && path[0] == SHARE_WITH;
        if patch.iter().any(|(path, _)| shares(path)) {
            return Err(SetError::invalid_properties([SHARE_WITH]).into());
        }
        // Lue si elle change ; sinon elle ne compte pas
        let is_described = patch
            .iter()
            .any(|(path, _)| path.first().is_some_and(|one| one == DESCRIPTION));
        let description = if is_described {
            let mut found = self.descriptions(vec![book.id.clone()]).await?;
            found.remove(&book.id.to_sql()).ok_or_else(not_found)?
        } else {
            None
        };
        let current = object(book, description)?;
        let changes = patch.changes(&current, &FIXED)?;
        if changes.is_empty() {
            return Ok(Value::Null);
        }
        let mut asked = current;
        asked.extend(changes.clone());
        let wanted = Wanted::read(changes)?;
        if wanted.name == Some(None) {
            return Err(SetError::invalid_properties(["name"]).into());
        }
        // `null` : la valeur par défaut
        let clears = wanted.description == Some(None);
        let params = BookUpdateParams {
            book: record(id).into(),
            name: wanted.name.flatten(),
            description: wanted.description.flatten(),
            sort_order: wanted.sort_order.map(Option::unwrap_or_default),
            subscribed: wanted.subscribed.map(|one| one.unwrap_or(self.is_personal)),
            clear: if clears {
                vec!["description".into()]
            } else {
                Vec::new()
            },
            account: Some(self.books_seen(writer)),
            ..BookUpdateParams::default()
        };
        if self.is_personal && params.subscribed == Some(false) {
            return Err(forbidden().into());
        }
        let writing = self.opened.user.account_book_update(params);
        let written = self.write(call, writing).await?;
        writer.note(written.account)?;
        let book = known(writer, id).ok_or_else(|| super::unreadable("carnet modifié"))?;
        let description = written.description.filter(|_| is_described);
        let answer = differences(object(book, description)?, &asked);
        Ok(if answer.is_empty() {
            Value::Null
        } else {
            Value::Object(answer)
        })
    }

    async fn book_destroy(
        &self,
        id: &Id,
        remove_contents: bool,
        writer: &mut BookWriter,
        call: &mut Call<'_>,
    ) -> Result<(), Failure> {
        if writer.until.is_late() {
            return Err(SetError::try_later().into());
        }
        known(writer, id).ok_or_else(not_found)?;
        let params = BookDeleteParams {
            book: record(id).into(),
            if_empty: Some(!remove_contents),
            account: Some(self.books_seen(writer)),
            ..BookDeleteParams::default()
        };
        let writing = self.opened.user.account_book_delete(params);
        writer.note(self.write(call, writing).await?.account)?;
        Ok(())
    }

    /// Choisit le carnet par défaut. Inconnu ou d'un autre, il est ignoré sans rien dire (RFC 9610
    /// §2.3) ; tout autre échec arrête la méthode : aucune réponse ne dirait que le choix n'est pas fait.
    async fn book_default(
        &self,
        id: &Id,
        writer: &mut BookWriter,
        call: &mut Call<'_>,
    ) -> Result<(), MethodError> {
        let possible = self.is_personal && known(writer, id).is_some_and(|book| !book.default);
        if !possible {
            return Ok(());
        }
        let busy = || Err(MethodErrorKind::ServerUnavailable.into());
        if writer.until.is_late() {
            return busy();
        }
        let params = BookDefaultParams {
            book: record(id).into(),
            account: Some(self.books_seen(writer)),
        };
        let writing = self.opened.user.account_book_default(params);
        match self.write(call, writing).await {
            Ok(written) => writer.note(written.account),
            Err(Failure::Method(error)) => Err(error),
            Err(Failure::Object(error))
                if [SetError::NOT_FOUND, SetError::FORBIDDEN].contains(&error.kind()) =>
            {
                Ok(())
            }
            Err(Failure::Object(_) | Failure::Changed) => busy(),
        }
    }

    fn books_seen(&self, writer: &BookWriter) -> AccountSeen {
        AccountSeen {
            books: writer.expected(),
            ..self.seen()
        }
    }
}

/// Dit chaque carnet qui devient ou cesse d'être celui par défaut, choisi ou non par cet appel.
fn tell_default(
    writer: &BookWriter,
    creations: &BTreeMap<Id, Id>,
    response: &mut SetResponse,
) -> Result<(), MethodError> {
    for book in writer.now() {
        let id = key(&book.id)?;
        let before = writer.before().iter().find(|one| one.id == book.id);
        let answer = match creations.get(&id) {
            Some(creation) => response.created.get_mut(creation),
            None if before.is_some_and(|before| before.default != book.default) => {
                Some(response.updated.entry(id).or_insert(Value::Null))
            }
            None => None,
        };
        let Some(answer) = answer else { continue };
        if answer.is_null() {
            *answer = Value::Object(Map::new());
        }
        if let Some(answer) = answer.as_object_mut() {
            answer.insert("isDefault".into(), book.default.into());
        }
    }
    Ok(())
}

const SHARE_WITH: &str = "shareWith";

/// Propriétés données par le client ; `Some(None)` : `null`.
struct Wanted {
    name: Option<Option<String>>,
    description: Option<Option<String>>,
    sort_order: Option<Option<i64>>,
    subscribed: Option<Option<bool>>,
}

impl Wanted {
    fn read(given: Map<String, Value>) -> Result<Self, SetError> {
        let mut fields = Fields::new(given);
        let wanted = Self {
            name: fields.change("name"),
            description: fields.change("description"),
            sort_order: fields.change("sortOrder"),
            subscribed: fields.change("isSubscribed"),
        };
        let name = wanted.name.iter().flatten().next();
        if name.is_some_and(|name| !(1..=MAX_NAME).contains(&name.len())) {
            fields.reject("name");
        }
        // Aucun partage par JMAP (RFC 9670) : rien d'autre que `null`
        if fields.change::<Value>(SHARE_WITH).flatten().is_some() {
            fields.reject(SHARE_WITH);
        }
        fields.object(Some(wanted))
    }
}

fn record(id: &Id) -> ContactsRecordId {
    ContactsRecordId::new("contacts_book", id.as_str())
}

/// Carnet du compte, écritures de cet appel comprises.
fn known<'w>(writer: &'w BookWriter, id: &Id) -> Option<&'w AccountBook> {
    let id = record(id);
    writer.now().iter().find(|book| book.id == id)
}

fn object(
    book: &AccountBook,
    description: Option<String>,
) -> Result<Map<String, Value>, MethodError> {
    match json_of(&AddressBook::new(book, description.as_deref())?)? {
        Value::Object(object) => Ok(object),
        _ => Err(super::unreadable("carnet")),
    }
}
