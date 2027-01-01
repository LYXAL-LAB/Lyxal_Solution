// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts en JMAP (RFC 9610), en lecture, sans HTTP : service inscrit au registre de
//! [`lyxal_jmap::service`].
//!
//! Un compte par propriétaire de carnets que la personne lit. Le droit d'utiliser les contacts est
//! contrôlé une fois par requête, au nom de la personne ; les lectures passent ensuite par la session
//! système en son nom, et la base rejuge le droit sur chaque carnet. Un identifiant d'un autre compte
//! répond exactement comme un identifiant inconnu.

mod books;
mod cards;
mod error;
mod query;
mod state;

use crate::{
    models::{AccountBook, AccountChangesParams, AccountListParams, ContactsRecordId, PersonRef},
    search::ContactsSearch,
    ContactsStore,
};
use async_trait::async_trait;
use error::{method_error, unreadable};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    request::CoreLimits,
    service::{Call, Download, JmapScope, JmapService, Meter},
    session::Account,
    types::Id,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::{SurrealPool, ToSql};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        Arc,
    },
};
use surrealdb::types::RecordIdKey;

/// Capacité des contacts.
pub const CONTACTS: &str = "urn:ietf:params:jmap:contacts";
/// Permission d'utiliser ses contacts.
const PERMISSION: &str = "contacts.access";

/// Méthodes des contacts servies par ce nœud.
#[derive(Clone)]
pub struct ContactsJmap(Arc<Inner>);

struct Inner {
    /// Session système de l'hôte.
    store: ContactsStore,
    bodies: SealedTexts,
    search: ContactsSearch,
    limits: CoreLimits,
    /// Fiches rangées qui ne se lisent pas en JSContact.
    unreadable: AtomicU64,
}

impl ContactsJmap {
    /// `store` : session système de l'hôte.
    pub fn new(store: ContactsStore, bodies: SealedTexts, limits: CoreLimits) -> Self {
        Self(Arc::new(Inner {
            search: ContactsSearch::new(store.clone(), bodies.clone()),
            store,
            bodies,
            limits,
            unreadable: AtomicU64::default(),
        }))
    }

    /// Mesures du nœud, sans rien de ce qui est lu ou cherché.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let counts = self.0.search.counts();
        [
            ("unreadable", self.0.unreadable.load(Relaxed)),
            ("search.done", counts.done),
            ("search.opened", counts.opened),
            ("search.unreadable", counts.unreadable),
            ("search.refused.scanned", counts.refused_scanned),
            ("search.refused.opened", counts.refused_opened),
            ("search.refused.bytes", counts.refused_bytes),
            ("search.refused.memory", counts.refused_memory),
        ]
        .into_iter()
        .map(|(name, count)| (format!("contacts.{name}"), count))
        .collect()
    }

    /// Personne de la session, si elle peut utiliser ses contacts.
    async fn person(&self, user: ContactsStore) -> Result<Option<Person>, MethodError> {
        // Sans carnet, cet appel ne fait que contrôler le droit de la personne
        let (caller, allowed) = futures::join!(
            user.caller_context(),
            user.account_changes(AccountChangesParams::default())
        );
        match allowed.map_err(method_error) {
            Ok(_) => {}
            Err(error) if error.kind == MethodErrorKind::AccountNotFound => return Ok(None),
            Err(error) => return Err(error),
        }
        let caller = caller.map_err(method_error)?;
        Ok(caller
            .identity
            .zip(caller.organization)
            .map(|(identity, tenant)| Person { identity, tenant }))
    }
}

/// Personne de la requête.
struct Person {
    identity: ContactsRecordId,
    tenant: ContactsRecordId,
}

impl Person {
    fn named(&self) -> PersonRef {
        PersonRef {
            identity: self.identity.to_sql(),
            tenant: self.tenant.to_sql(),
        }
    }
}

/// Identifiant JMAP d'une fiche ou d'un carnet : sa clé.
fn key(record: &ContactsRecordId) -> Result<Id, MethodError> {
    let id = match &record.key {
        RecordIdKey::String(key) => Id::new(key.as_str()),
        _ => None,
    };
    id.ok_or_else(|| unreadable("clé"))
}

fn json_of(value: &impl Serialize) -> Result<Value, MethodError> {
    serde_json::to_value(value).map_err(|_| unreadable("réponse"))
}

#[async_trait]
impl JmapService for ContactsJmap {
    fn permission(&self) -> &'static str {
        PERMISSION
    }

    fn capabilities(&self) -> BTreeMap<&'static str, Value> {
        BTreeMap::from([(CONTACTS, json!({}))])
    }

    fn method_capability(&self, method: &str) -> Option<&'static str> {
        Method::parse(method).map(|_| CONTACTS)
    }

    async fn open(&self, user: SurrealPool) -> Result<Vec<Box<dyn JmapScope>>, MethodError> {
        let Some(person) = self.person(ContactsStore::new(user)).await? else {
            return Ok(Vec::new());
        };
        let params = AccountListParams {
            person: Some(person.named()),
        };
        let accounts = self.0.store.account_list(params).await;
        let person = Arc::new(person);
        let mut scopes: Vec<Box<dyn JmapScope>> = Vec::new();
        for account in accounts.map_err(method_error)? {
            // Propriétaire parti : carnets de l'organisation
            let owner = account.owner.as_ref().unwrap_or(&person.tenant);
            let is_personal = *owner == person.identity;
            let first = account.books.first().filter(|_| !is_personal);
            let name = account.name.filter(|name| !name.is_empty());
            scopes.push(Box::new(ContactsScope {
                contacts: self.0.clone(),
                id: key(owner)?,
                is_personal,
                name: name
                    .or_else(|| first.map(|book| book.name.clone()))
                    .unwrap_or_default(),
                books: account.books,
                person: person.clone(),
            }));
        }
        Ok(scopes)
    }
}

/// Méthode servie.
#[derive(Clone, Copy)]
enum Method {
    BookGet,
    BookChanges,
    CardGet,
    CardChanges,
    CardQuery,
    CardQueryChanges,
}

impl Method {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "AddressBook/get" => Self::BookGet,
            "AddressBook/changes" => Self::BookChanges,
            "ContactCard/get" => Self::CardGet,
            "ContactCard/changes" => Self::CardChanges,
            "ContactCard/query" => Self::CardQuery,
            "ContactCard/queryChanges" => Self::CardQueryChanges,
            _ => return None,
        })
    }
}

/// Carnets d'un même propriétaire, pour la durée d'une requête.
struct ContactsScope {
    contacts: Arc<Inner>,
    person: Arc<Person>,
    id: Id,
    is_personal: bool,
    name: String,
    books: Vec<AccountBook>,
}

impl ContactsScope {
    fn holds(&self, book: &ContactsRecordId) -> bool {
        self.books.iter().any(|one| one.id == *book)
    }
}

#[async_trait]
impl JmapScope for ContactsScope {
    fn account_id(&self) -> &Id {
        &self.id
    }

    fn account(&self) -> Account {
        let capability = json!({ "maxAddressBooksPerCard": 1, "mayCreateAddressBook": false });
        Account {
            name: self.name.clone(),
            is_personal: self.is_personal,
            // Aucune méthode d'écriture n'est servie
            is_read_only: true,
            account_capabilities: BTreeMap::from([(CONTACTS, capability)]),
        }
    }

    async fn call(
        &self,
        method: &str,
        arguments: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        match Method::parse(method).ok_or(MethodErrorKind::UnknownMethod)? {
            Method::BookGet => self.book_get(arguments),
            Method::BookChanges => self.book_changes(arguments),
            Method::CardGet => self.card_get(arguments, call.meter).await,
            Method::CardChanges => self.card_changes(arguments, call.meter).await,
            Method::CardQuery => self.card_query(arguments, call.meter).await,
            Method::CardQueryChanges => self.card_query_changes(arguments, call.meter).await,
        }
    }

    async fn download(
        &self,
        blob: &Id,
        meter: &mut Meter,
    ) -> Result<Option<Download>, MethodError> {
        self.photo(blob, meter).await
    }
}
