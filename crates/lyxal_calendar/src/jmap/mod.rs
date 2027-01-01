// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas en JMAP (`draft-ietf-jmap-calendars-36`), sans HTTP : service inscrit au registre de
//! [`lyxal_jmap::service`]. Lecture seulement.
//!
//! Un compte par propriétaire d'agendas que la personne lit. Le droit d'utiliser les agendas est
//! contrôlé une fois par requête, au nom de la personne ; les lectures passent ensuite par la session
//! système en son nom, et la base rejuge le droit sur chaque agenda. Un identifiant d'un autre compte,
//! ou d'un événement secret, répond exactement comme un identifiant inconnu.

mod alerts;
mod calendars;
mod error;
mod events;
mod ids;
mod query;

use crate::{
    models::{
        AccountCalendar, AccountChangesParams, AccountListParams, CalendarRecordId, PersonRef,
        ScheduleContextParams,
    },
    object::MAX_ATTENDEES,
    schedule::addresses,
    search::{CalendarSearch, MAX_EXPANDED_DAYS},
    CalendarStore,
};
use async_trait::async_trait;
use error::{method_error, unreadable};
use ids::key;
use lyxal_dav::Address;
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    request::CoreLimits,
    service::{Call, JmapScope, JmapService, Login},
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
use tokio::sync::OnceCell;

/// Capacité des agendas.
pub const CALENDARS: &str = "urn:ietf:params:jmap:calendars";
/// Permission d'utiliser ses agendas.
const PERMISSION: &str = "calendar.access";

/// Méthodes des agendas servies par ce nœud.
#[derive(Clone)]
pub struct CalendarJmap(Arc<Inner>);

struct Inner {
    /// Session système de l'hôte.
    store: CalendarStore,
    bodies: SealedTexts,
    search: CalendarSearch,
    limits: CoreLimits,
    /// Événements rangés qui ne se lisent pas en JSCalendar.
    unreadable: AtomicU64,
    /// Alarmes par défaut d'un agenda que JMAP ne sait pas dire.
    unreadable_alarms: AtomicU64,
}

impl CalendarJmap {
    /// `store` : session système de l'hôte.
    pub fn new(store: CalendarStore, bodies: SealedTexts, limits: CoreLimits) -> Self {
        Self(Arc::new(Inner {
            search: CalendarSearch::new(store.clone(), bodies.clone()),
            store,
            bodies,
            limits,
            unreadable: AtomicU64::default(),
            unreadable_alarms: AtomicU64::default(),
        }))
    }

    /// Mesures du nœud, sans rien de ce qui est lu ou cherché.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let counts = self.0.search.counts();
        [
            ("unreadable", self.0.unreadable.load(Relaxed)),
            ("unreadable_alarms", self.0.unreadable_alarms.load(Relaxed)),
            ("search.done", counts.done),
            ("search.opened", counts.opened),
            ("search.unreadable", counts.unreadable),
            ("search.refused.scanned", counts.refused_scanned),
            ("search.refused.opened", counts.refused_opened),
            ("search.refused.bytes", counts.refused_bytes),
            ("search.refused.occurrences", counts.refused_occurrences),
            ("search.refused.memory", counts.refused_memory),
        ]
        .into_iter()
        .map(|(name, count)| (format!("calendars.{name}"), count))
        .collect()
    }

    /// Personne de la session, si elle peut utiliser ses agendas.
    async fn person(&self, user: CalendarStore) -> Result<Option<Person>, MethodError> {
        // Sans agenda, cet appel ne fait que contrôler le droit de la personne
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
    identity: CalendarRecordId,
    tenant: CalendarRecordId,
}

impl Person {
    fn named(&self) -> PersonRef {
        PersonRef {
            identity: self.identity.to_sql(),
            tenant: self.tenant.to_sql(),
        }
    }
}

fn json_of(value: &impl Serialize) -> Result<Value, MethodError> {
    serde_json::to_value(value).map_err(|_| unreadable("réponse"))
}

#[async_trait]
impl JmapService for CalendarJmap {
    fn permission(&self) -> &'static str {
        PERMISSION
    }

    fn capabilities(&self) -> BTreeMap<&'static str, Value> {
        BTreeMap::from([(CALENDARS, json!({}))])
    }

    fn method_capability(&self, method: &str) -> Option<&'static str> {
        Method::parse(method).map(|_| CALENDARS)
    }

    async fn open(&self, login: Login) -> Result<Vec<Box<dyn JmapScope>>, MethodError> {
        let Some(person) = self.person(CalendarStore::new(login.client)).await? else {
            return Ok(Vec::new());
        };
        let accounts = self.0.accounts(&person).await?;
        let opened = Arc::new(Opened {
            calendars: self.0.clone(),
            person,
            addresses: OnceCell::new(),
        });
        let scopes = accounts.into_iter().map(|account| {
            let scope = CalendarScope {
                opened: opened.clone(),
                account,
            };
            Box::new(scope) as Box<dyn JmapScope>
        });
        Ok(scopes.collect())
    }
}

/// Ce que les comptes d'une personne partagent, pour la durée d'une requête.
struct Opened {
    calendars: Arc<Inner>,
    person: Person,
    /// Adresses de la personne, lues si une méthode en a besoin.
    addresses: OnceCell<Arc<[Address]>>,
}

/// Agendas d'un même propriétaire.
struct OwnerAccount {
    id: Id,
    is_personal: bool,
    name: String,
    /// Dernier numéro des valeurs propres à la personne ; absent chez elle : les siennes sont dans le
    /// texte.
    personal: Option<i64>,
    calendars: Arc<Vec<AccountCalendar>>,
}

impl Inner {
    async fn accounts(&self, person: &Person) -> Result<Vec<OwnerAccount>, MethodError> {
        let params = AccountListParams {
            person: Some(person.named()),
        };
        let found = self.store.account_list(params).await;
        let found = found.map_err(method_error)?.into_iter().map(|account| {
            let owner = account.owner.as_ref().unwrap_or(&person.tenant);
            let is_personal = *owner == person.identity;
            let first = account.calendars.first().filter(|_| !is_personal);
            let name = account.name.filter(|name| !name.is_empty());
            Ok(OwnerAccount {
                id: key(owner)?,
                is_personal,
                name: name
                    .or_else(|| first.map(|one| one.name.clone()))
                    .unwrap_or_default(),
                personal: (!is_personal).then_some(account.personal_seq),
                calendars: Arc::new(account.calendars),
            })
        });
        found.collect()
    }
}

impl Opened {
    /// Adresses de la personne.
    async fn own_addresses(&self) -> Result<&Arc<[Address]>, MethodError> {
        let read = || async {
            let params = ScheduleContextParams {
                person: self.person.named(),
                calendar: None,
            };
            let found = self.calendars.store.schedule_context(params).await;
            Ok::<_, MethodError>(addresses(&found.map_err(method_error)?.addresses).into())
        };
        self.addresses.get_or_try_init(read).await
    }
}

/// Méthode servie.
#[derive(Clone, Copy)]
enum Method {
    CalendarGet,
    CalendarChanges,
    EventGet,
    EventChanges,
    EventQuery,
    EventQueryChanges,
}

impl Method {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Calendar/get" => Self::CalendarGet,
            "Calendar/changes" => Self::CalendarChanges,
            "CalendarEvent/get" => Self::EventGet,
            "CalendarEvent/changes" => Self::EventChanges,
            "CalendarEvent/query" => Self::EventQuery,
            "CalendarEvent/queryChanges" => Self::EventQueryChanges,
            _ => return None,
        })
    }
}

/// Compte inscrit au registre, tel qu'à l'ouverture de la requête.
struct CalendarScope {
    opened: Arc<Opened>,
    account: OwnerAccount,
}

impl CalendarScope {
    fn held(&self, calendar: &CalendarRecordId) -> Option<&AccountCalendar> {
        self.account
            .calendars
            .iter()
            .find(|one| one.id == *calendar)
    }

    fn calendar_ids(&self) -> Vec<CalendarRecordId> {
        let calendars = self.account.calendars.iter();
        calendars.map(|one| one.id.clone()).collect()
    }
}

#[async_trait]
impl JmapScope for CalendarScope {
    fn account_id(&self) -> &Id {
        &self.account.id
    }

    fn account(&self) -> Account {
        let account = &self.account;
        let capability = json!({
            "maxCalendarsPerEvent": 1,
            "minDateTime": "0001-01-01T00:00:00Z",
            "maxDateTime": "9999-12-31T23:59:59Z",
            "maxExpandedQueryDuration": format!("P{MAX_EXPANDED_DAYS}D"),
            "maxParticipantsPerEvent": MAX_ATTENDEES,
            "mayCreateCalendar": false,
        });
        Account {
            name: account.name.clone(),
            is_personal: account.is_personal,
            // Ce service n'écrit pas encore, même là où `myRights` le permettrait
            is_read_only: true,
            account_capabilities: BTreeMap::from([(CALENDARS, capability)]),
        }
    }

    async fn call(
        &self,
        method: &str,
        arguments: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let method = Method::parse(method).ok_or(MethodErrorKind::UnknownMethod)?;
        match method {
            Method::CalendarGet => self.calendar_get(arguments, call.meter).await,
            Method::CalendarChanges => self.calendar_changes(arguments, call.meter).await,
            Method::EventGet => self.event_get(arguments, call.meter).await,
            Method::EventChanges => self.event_changes(arguments, call.meter).await,
            Method::EventQuery => self.event_query(arguments, call.meter).await,
            Method::EventQueryChanges => self.event_query_changes(arguments, call.meter).await,
        }
    }
}
