// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts en JMAP (RFC 9610), sans HTTP : service inscrit au registre de
//! [`lyxal_jmap::service`].
//!
//! Un compte par propriétaire de carnets que la personne lit. Le droit d'utiliser les contacts est
//! contrôlé une fois par requête, au nom de la personne ; les lectures passent ensuite par la session
//! système en son nom, et la base rejuge le droit sur chaque carnet. Les écritures passent par la
//! session de la personne. Un identifiant d'un autre compte
//! répond exactement comme un identifiant inconnu.

mod book_set;
mod books;
mod card_set;
mod cards;
mod compose;
mod error;
mod query;
mod set;

use crate::{
    models::{AccountBook, AccountChangesParams, AccountListParams, ContactsRecordId, PersonRef},
    search::ContactsSearch,
    ContactsStore,
};
use async_trait::async_trait;
use error::{method_error, unreadable};
use lyxal_dav::jscontact::PhotoId;
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    request::CoreLimits,
    service::{Call, Download, JmapScope, JmapService, Login, Meter},
    session::Account,
    types::Id,
};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::ToSql;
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
use tokio::sync::Mutex;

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

    async fn open(&self, login: Login) -> Result<Vec<Box<dyn JmapScope>>, MethodError> {
        let user = ContactsStore::new(login.client);
        let Some(person) = self.person(user.clone()).await? else {
            return Ok(Vec::new());
        };
        let opened = Arc::new(Opened {
            contacts: self.0.clone(),
            person: Arc::new(person),
            user,
            accounts: Mutex::default(),
        });
        let accounts = opened.accounts().await?;
        let scopes = accounts.iter().map(|one| {
            let scope = ContactsScope {
                opened: opened.clone(),
                account: one.clone(),
            };
            Box::new(scope) as Box<dyn JmapScope>
        });
        Ok(scopes.collect())
    }
}

/// Comptes d'une personne, pour la durée d'une requête.
struct Opened {
    contacts: Arc<Inner>,
    person: Arc<Person>,
    /// Session de la personne.
    user: ContactsStore,
    /// Dernière lecture ; oubliée par une écriture, refaite pour la méthode suivante.
    accounts: Mutex<Option<Arc<Vec<OwnerAccount>>>>,
}

/// Carnets d'un même propriétaire.
#[derive(Clone)]
struct OwnerAccount {
    id: Id,
    /// Absent : propriétaire supprimé, carnets de l'organisation.
    owner: Option<ContactsRecordId>,
    is_personal: bool,
    name: String,
    books: Arc<Vec<AccountBook>>,
}

impl OwnerAccount {
    /// Une fiche au moins peut s'écrire.
    fn is_writable(&self) -> bool {
        self.is_personal || self.books.iter().any(|book| book.level.writes())
    }
}

impl Opened {
    async fn accounts(&self) -> Result<Arc<Vec<OwnerAccount>>, MethodError> {
        let mut known = self.accounts.lock().await;
        if let Some(known) = known.as_ref() {
            return Ok(known.clone());
        }
        let params = AccountListParams {
            person: Some(self.person.named()),
        };
        let found = self.contacts.store.account_list(params).await;
        let found = found.map_err(method_error)?.into_iter().map(|account| {
            let owner = account.owner.as_ref().unwrap_or(&self.person.tenant);
            let is_personal = *owner == self.person.identity;
            let first = account.books.first().filter(|_| !is_personal);
            let name = account.name.filter(|name| !name.is_empty());
            Ok(OwnerAccount {
                id: key(owner)?,
                is_personal,
                name: name
                    .or_else(|| first.map(|book| book.name.clone()))
                    .unwrap_or_default(),
                owner: account.owner,
                books: Arc::new(account.books),
            })
        });
        let found = Arc::new(found.collect::<Result<Vec<_>, MethodError>>()?);
        *known = Some(found.clone());
        Ok(found)
    }

    async fn forget(&self) {
        *self.accounts.lock().await = None;
    }

    /// Compte tel qu'il est maintenant ; `None` s'il n'est pas de ceux de la personne.
    async fn view(self: &Arc<Self>, id: &Id) -> Result<Option<AccountView>, MethodError> {
        let accounts = self.accounts().await?;
        let found = accounts.iter().find(|one| one.id == *id);
        Ok(found.map(|one| AccountView {
            contacts: self.contacts.clone(),
            person: self.person.clone(),
            opened: self.clone(),
            id: one.id.clone(),
            owner: one.owner.clone(),
            is_personal: one.is_personal,
            is_writable: one.is_writable(),
            books: one.books.clone(),
        }))
    }
}

/// Méthode servie.
#[derive(Clone, Copy)]
enum Method {
    BookGet,
    BookChanges,
    BookSet,
    CardGet,
    CardChanges,
    CardQuery,
    CardQueryChanges,
    CardSet,
    CardCopy,
}

impl Method {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "AddressBook/get" => Self::BookGet,
            "AddressBook/changes" => Self::BookChanges,
            "AddressBook/set" => Self::BookSet,
            "ContactCard/get" => Self::CardGet,
            "ContactCard/changes" => Self::CardChanges,
            "ContactCard/query" => Self::CardQuery,
            "ContactCard/queryChanges" => Self::CardQueryChanges,
            "ContactCard/set" => Self::CardSet,
            "ContactCard/copy" => Self::CardCopy,
            _ => return None,
        })
    }
}

/// Un compte pendant une méthode.
struct AccountView {
    contacts: Arc<Inner>,
    person: Arc<Person>,
    opened: Arc<Opened>,
    id: Id,
    owner: Option<ContactsRecordId>,
    is_personal: bool,
    is_writable: bool,
    books: Arc<Vec<AccountBook>>,
}

impl AccountView {
    fn held(&self, book: &ContactsRecordId) -> Option<&AccountBook> {
        self.books.iter().find(|one| one.id == *book)
    }

    fn book(&self, id: &Id) -> Option<&AccountBook> {
        self.held(&ContactsRecordId::new("contacts_book", id.as_str()))
    }
}

/// Compte inscrit au registre, tel qu'à l'ouverture de la requête.
struct ContactsScope {
    opened: Arc<Opened>,
    account: OwnerAccount,
}

impl ContactsScope {
    async fn view(&self) -> Result<AccountView, MethodError> {
        let view = self.opened.view(&self.account.id).await?;
        // Dernier partage retiré depuis l'ouverture de la requête
        view.ok_or_else(|| MethodErrorKind::AccountNotFound.into())
    }
}

#[async_trait]
impl JmapScope for ContactsScope {
    fn account_id(&self) -> &Id {
        &self.account.id
    }

    fn account(&self) -> Account {
        let account = &self.account;
        // Un carnet neuf est à celui qui le crée : jamais dans le compte d'un autre
        let may_create = account.is_personal;
        let capability = json!({ "maxAddressBooksPerCard": 1, "mayCreateAddressBook": may_create });
        Account {
            name: account.name.clone(),
            is_personal: account.is_personal,
            is_read_only: !account.is_writable(),
            account_capabilities: BTreeMap::from([(CONTACTS, capability)]),
        }
    }

    async fn call(
        &self,
        method: &str,
        arguments: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let method = Method::parse(method).ok_or(MethodErrorKind::UnknownMethod)?;
        let view = self.view().await?;
        match method {
            Method::BookGet => view.book_get(arguments, call.meter).await,
            Method::BookChanges => view.book_changes(arguments, call.meter).await,
            Method::BookSet => view.book_set(arguments, call).await,
            Method::CardGet => view.card_get(arguments, call.meter).await,
            Method::CardChanges => view.card_changes(arguments, call.meter).await,
            Method::CardQuery => view.card_query(arguments, call.meter).await,
            Method::CardQueryChanges => view.card_query_changes(arguments, call.meter).await,
            Method::CardSet => view.card_set(arguments, call).await,
            Method::CardCopy => view.card_copy(arguments, call).await,
        }
    }

    async fn download(
        &self,
        blob: &Id,
        meter: &mut Meter,
    ) -> Result<Option<Download>, MethodError> {
        // D'une autre forme que nos images : sans interroger la base
        if PhotoId::parse(blob.as_str()).is_none() {
            return Ok(None);
        }
        self.view().await?.photo(blob, meter).await
    }
}
