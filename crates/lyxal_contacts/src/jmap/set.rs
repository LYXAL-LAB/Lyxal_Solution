// SPDX-License-Identifier: AGPL-3.0-only

//! Commun aux méthodes qui écrivent (RFC 8620 §5.3) : états d'avant et d'après, et refus de la base
//! traduits en erreurs d'objet.
//!
//! Chaque objet a sa transaction. `ifInState` est comparé dans celle de la première écriture ; si une
//! écriture étrangère passe ensuite entre deux objets, `oldState` est `null` : le client relit les
//! changements au lieu de sauter à `newState`.

use super::{
    books::state_of,
    method_error,
    state::{card_mark, CardState, Received},
    AccountView,
};
use crate::{
    models::{AccountBook, AccountSeen, AccountStep, BookSeq, ContactsRecordId},
    ContactsError,
};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind, SetError},
    service::{Call, WriteError, TIME_TO_START},
    types::Id,
};
use lyxal_surreal::{LyxalSurrealError, ToSql};
use std::{collections::BTreeMap, future::Future, sync::Arc};
use surrealdb::types::RecordIdKey;
use tokio::time::Instant;

/// Échec d'un objet, ou de toute la méthode.
#[derive(Debug)]
pub(super) enum Failure {
    /// Objet refusé.
    Object(SetError),
    /// L'objet a changé depuis sa lecture : à relire.
    Changed,
    /// Méthode arrêtée.
    Method(MethodError),
}

impl From<SetError> for Failure {
    fn from(error: SetError) -> Self {
        Self::Object(error)
    }
}

impl From<MethodError> for Failure {
    fn from(error: MethodError) -> Self {
        Self::Method(error)
    }
}

impl Failure {
    /// Refus de l'objet, ou erreur qui arrête la méthode.
    pub(super) fn object(self) -> Result<SetError, MethodError> {
        match self {
            Self::Object(error) => Ok(error),
            Self::Changed => Ok(SetError::try_later()),
            Self::Method(error) => Err(error),
        }
    }
}

pub(super) fn forbidden() -> SetError {
    SetError::new(SetError::FORBIDDEN)
}

pub(super) fn not_found() -> SetError {
    SetError::new(SetError::NOT_FOUND)
}

/// Heure après laquelle aucun objet n'est commencé.
pub(super) struct Until(Instant);

impl Until {
    pub(super) fn now() -> Self {
        Self(Instant::now() + TIME_TO_START)
    }

    pub(super) fn is_late(&self) -> bool {
        Instant::now() >= self.0
    }
}

/// États des fiches pendant une méthode qui écrit.
pub(super) struct CardWriter {
    opening: CardState,
    /// Numéros exigés, jusqu'à la première écriture.
    expected: Option<Vec<BookSeq>>,
    /// Par carnet écrit : numéro avant la première écriture et après la dernière.
    written: BTreeMap<String, (i64, i64)>,
    /// Une écriture étrangère est passée entre deux objets.
    interleaved: bool,
    pub(super) until: Until,
}

impl CardWriter {
    /// Compare `ifInState` à l'état d'ouverture du compte ; la première écriture le compare encore.
    pub(super) fn open(view: &AccountView, if_in_state: Option<&str>) -> Result<Self, MethodError> {
        let opening = view.card_state();
        // L'état d'une page de `/changes` n'est pas un état entier : il ne convient jamais
        if if_in_state.is_some_and(|expected| expected != opening.write()) {
            return Err(MethodErrorKind::StateMismatch.into());
        }
        let books = || view.books.iter().map(BookSeq::from).collect();
        Ok(Self {
            opening,
            expected: if_in_state.map(|_| books()),
            written: BTreeMap::new(),
            interleaved: false,
            until: Until::now(),
        })
    }

    /// Numéros exigés de la prochaine écriture.
    pub(super) fn expected(&self) -> Option<Vec<BookSeq>> {
        self.expected.clone()
    }

    /// Note une écriture faite : carnets touchés, chacun avancé d'un numéro.
    pub(super) fn note(&mut self, books: &[BookSeq]) {
        self.expected = None;
        for book in books {
            let (old, new) = (book.seq - 1, book.seq);
            let written = self.written.entry(card_mark(&book.id, &book.epoch));
            let (_, last) = written.or_insert((old, old));
            self.interleaved |= *last != old;
            *last = new;
        }
    }

    /// `oldState` et `newState`.
    pub(super) fn states(&self) -> (Option<String>, String) {
        let at = |pick: fn(&(i64, i64)) -> i64| {
            let mut state = self.opening.clone();
            let written = self.written.iter();
            let written = written.map(|(mark, seqs)| (mark.clone(), Received::at(pick(seqs))));
            state.0.extend(written);
            state.write()
        };
        (
            (!self.interleaved).then(|| at(|one| one.0)),
            at(|one| one.1),
        )
    }
}

/// Carnets d'un compte pendant une méthode qui les écrit.
pub(super) struct BookWriter {
    /// Avant la première écriture, sinon à l'ouverture.
    before: Arc<Vec<AccountBook>>,
    /// Après la dernière.
    after: Option<Vec<AccountBook>>,
    exact: bool,
    interleaved: bool,
    pub(super) until: Until,
}

impl BookWriter {
    /// Comme [`CardWriter::open`].
    pub(super) fn open(view: &AccountView, if_in_state: Option<&str>) -> Result<Self, MethodError> {
        if let Some(expected) = if_in_state {
            if expected != state_of(&view.books)?.write() {
                return Err(MethodErrorKind::StateMismatch.into());
            }
        }
        Ok(Self {
            before: view.books.clone(),
            after: None,
            exact: if_in_state.is_some(),
            interleaved: false,
            until: Until::now(),
        })
    }

    /// Carnets exigés de la prochaine écriture.
    pub(super) fn expected(&self) -> Option<Vec<AccountBook>> {
        (self.exact && self.after.is_none()).then(|| self.before.to_vec())
    }

    pub(super) fn note(&mut self, step: AccountStep) -> Result<(), MethodError> {
        match &self.after {
            Some(after) => self.interleaved |= state_of(after)? != state_of(&step.before)?,
            None => self.before = Arc::new(step.before),
        }
        self.after = Some(step.after);
        Ok(())
    }

    pub(super) fn before(&self) -> &[AccountBook] {
        &self.before
    }

    /// Carnets connus.
    pub(super) fn now(&self) -> &[AccountBook] {
        self.after.as_ref().unwrap_or(&self.before)
    }

    /// `oldState` et `newState`.
    pub(super) fn states(&self) -> Result<(Option<String>, String), MethodError> {
        let old = (!self.interleaved).then(|| state_of(&self.before));
        let old = old.transpose()?.map(|state| state.write());
        Ok((old, state_of(self.now())?.write()))
    }
}

impl AccountView {
    /// Ce compte, sans état exigé.
    pub(super) fn seen(&self) -> AccountSeen {
        AccountSeen {
            owner: self.owner.as_ref().map(ToSql::to_sql),
            ..AccountSeen::default()
        }
    }

    /// Exécute une écriture. Annulée par un conflit, elle est à refaire ; son issue inconnue arrête la
    /// méthode, dont l'échec est alors partiel.
    pub(super) async fn write<T>(
        &self,
        call: &mut Call<'_>,
        writing: impl Future<Output = Result<T, LyxalSurrealError>>,
    ) -> Result<T, Failure> {
        // Les comptes lus à l'ouverture ne valent plus pour la méthode suivante
        self.opened.forget().await;
        match call.write(writing).await {
            Ok(written) => Ok(written),
            Err(WriteError::Conflict) => Err(SetError::try_later().into()),
            Err(WriteError::Refused(error)) => Err(refusal((*error).into())),
            Err(WriteError::Unknown(error)) => Err(method_error(*error).into()),
        }
    }
}

/// Refus d'une écriture qui n'a pas eu lieu : la seule table.
fn refusal(error: ContactsError) -> Failure {
    let over_quota = || SetError::new(SetError::OVER_QUOTA);
    Failure::Object(match error.refusal().unwrap_or_default() {
        "CONTACTS_STATE_CHANGED" => {
            return Failure::Method(MethodErrorKind::StateMismatch.into());
        }
        // Modifiée, déplacée ou supprimée entre la lecture et l'écriture
        "CONTACTS_CHANGED" | "CONTACTS_CARD_NOT_FOUND" => return Failure::Changed,
        "CONTACTS_NOT_FOUND" => not_found(),
        "CONTACTS_ACCESS_DENIED" | "CONTACTS_PERMISSION_DENIED" => forbidden(),
        "CONTACTS_UID_CONFLICT" | "CONTACTS_UID_EXISTS" => match existing(&error) {
            Some(card) => SetError::already_exists(&card),
            None => return Failure::Method(super::unreadable("fiche existante")),
        },
        "CONTACTS_CARD_TOO_LARGE" => SetError::new(SetError::TOO_LARGE),
        "CONTACTS_QUOTA_EXCEEDED" | "CONTACTS_CARD_LIMIT" | "CONTACTS_BOOK_LIMIT" => over_quota(),
        "CONTACTS_BOOK_NOT_EMPTY" => SetError::new(ADDRESS_BOOK_HAS_CONTENTS),
        "CONTACTS_INVALID_PARAMETERS" => {
            let fields = error
                .details()
                .and_then(|all| all.get("fields")?.as_object());
            let names = fields.into_iter().flat_map(|fields| fields.keys());
            let names: Vec<&str> = names.filter_map(|name| property(name)).collect();
            if names.is_empty() {
                return Failure::Method(method_error(error));
            }
            SetError::invalid_properties(names)
        }
        code if error.is_retryable() => {
            tracing::warn!(code, "JMAP : écriture de contacts remise à plus tard");
            SetError::try_later()
        }
        _ => return Failure::Method(method_error(error)),
    })
}

/// Carnet à détruire qui a encore des fiches (RFC 9610 §2.3).
const ADDRESS_BOOK_HAS_CONTENTS: &str = "addressBookHasContents";

/// Fiche du compte qui porte déjà l'`UID`.
fn existing(error: &ContactsError) -> Option<Id> {
    let card = ContactsRecordId::parse_simple(error.details()?.get("card")?.as_str()?).ok()?;
    match card.key {
        RecordIdKey::String(key) => Id::new(key),
        _ => None,
    }
}

/// Propriété JMAP d'un paramètre refusé ; `None` : une faute du serveur.
fn property(field: &str) -> Option<&'static str> {
    Some(match field {
        "name" => "name",
        "description" => "description",
        "sort_order" => "sortOrder",
        "subscribed" => "isSubscribed",
        "uid" => "uid",
        _ => return None,
    })
}
