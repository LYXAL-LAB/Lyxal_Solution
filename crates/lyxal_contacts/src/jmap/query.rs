// SPDX-License-Identifier: AGPL-3.0-only

//! `ContactCard/query` et `/queryChanges` (RFC 9610 §3.3 et §3.4).

use super::{error::search_error, json_of, key, AccountView};
use crate::{
    models::ContactsRecordId,
    search::{
        CardCondition, CardField, CardFilter, CardOrder, CardSearch, CardSort, Room, SearchError,
        Words,
    },
};
use jiff::Timestamp;
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    filter::{Filter, FilterOperator, FilterStep},
    method::{
        read_sort, Comparator, QueryArguments, QueryChangesArguments, QueryChangesResponse,
        QueryResponse,
    },
    service::Meter,
    types::{Id, UtcDate},
};
use serde_json::{Map, Value};

/// Textes cherchés dans un filtre, et longueur de chacun.
const MAX_TEXTS: usize = 32;
const MAX_TEXT_BYTES: usize = 1_024;
/// Place d'un identifiant trouvé.
const ID_BYTES: u64 = 128;

impl AccountView {
    pub(super) async fn card_query(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let query = QueryArguments::read(&mut fields);
        let mut query = fields.arguments(Some(query))?;
        let search = self.search(query.filter.take(), std::mem::take(&mut query.sort))?;
        let found = self.run(search, meter).await?;
        let max = self.contacts.limits.max_objects_in_get as u64;
        let page = query.page(&found, max)?;
        json_of(&QueryResponse {
            account_id: self.id.clone(),
            query_state: self.card_state().write(),
            can_calculate_changes: false,
            position: page.position,
            ids: page.ids,
            total: query.calculate_total.then_some(found.len() as u64),
            limit: page.limit,
        })
    }

    /// Seul un compte inchangé a une réponse : aucune.
    pub(super) async fn card_query_changes(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let query = QueryChangesArguments::read(&mut fields)?;
        let query = fields.arguments(Some(query))?;
        let search = self.search(query.filter, query.sort)?;
        let state = self.card_state().write();
        if query.since_query_state != state {
            return Err(MethodErrorKind::CannotCalculateChanges.into());
        }
        let total = if query.calculate_total {
            Some(self.run(search, meter).await?.len() as u64)
        } else {
            None
        };
        json_of(&QueryChangesResponse {
            account_id: self.id.clone(),
            old_query_state: query.since_query_state,
            new_query_state: state,
            total,
            removed: Vec::new(),
            added: Vec::new(),
        })
    }

    fn search(
        &self,
        filter: Option<Value>,
        sort: Vec<Comparator>,
    ) -> Result<CardSearch, MethodError> {
        let filter = filter.map_or_else(|| Ok(CardFilter::All(Vec::new())), card_filter)?;
        let sort = read_sort(sort, |property, _| {
            Some(match property {
                "created" => CardOrder::Created,
                "updated" => CardOrder::Updated,
                "name/given" => CardOrder::Given,
                "name/surname" => CardOrder::Surname,
                _ => return None,
            })
        })?;
        Ok(CardSearch {
            identity: self.person.identity.clone(),
            tenant: self.person.tenant.clone(),
            books: self.book_ids(),
            filter,
            sort: sort
                .into_iter()
                .map(|sort| CardSort {
                    by: sort.key,
                    descending: !sort.is_ascending,
                })
                .collect(),
        })
    }

    async fn run(&self, search: CardSearch, meter: &mut Meter) -> Result<Vec<Id>, MethodError> {
        let mut room = meter.split_off(meter.used());
        let found = self.contacts.search.run(search, &mut room).await;
        let found = found.map_err(search_error)?;
        meter.join(room);
        // Les identifiants, recopiés, prennent ensuite la place de ce qui a été trouvé
        let start = meter.used();
        meter.take(ID_BYTES * found.len() as u64)?;
        let ids = move || found.into_iter().map(|one| key(&one)).collect();
        meter.blocking(start, ids).await?
    }
}

impl Room for Meter {
    fn take(&mut self, bytes: u64) -> Result<(), SearchError> {
        let taken = Self::take(self, bytes);
        taken.map_err(|error| match error.kind {
            MethodErrorKind::ServerUnavailable => SearchError::Busy,
            _ => SearchError::NoRoom,
        })
    }

    fn hand_over(&mut self) -> Self {
        self.split_off(0)
    }

    fn take_back(&mut self, held: Self) {
        self.join(held);
    }
}

/// Filtre d'un client, traduit pour la recherche.
fn card_filter(filter: Value) -> Result<CardFilter, MethodError> {
    let filter = Filter::parse(filter, condition)?;
    // Résultats en attente d'un opérateur
    let mut open: Vec<CardFilter> = Vec::new();
    for step in filter.steps() {
        let next = match step {
            FilterStep::Condition(condition) => condition.clone(),
            FilterStep::Operator { operator, count } => {
                let operands = open.split_off(open.len().saturating_sub(*count));
                match operator {
                    FilterOperator::And => CardFilter::All(operands),
                    FilterOperator::Or => CardFilter::Any(operands),
                    FilterOperator::Not => CardFilter::None(operands),
                }
            }
        };
        open.push(next);
    }
    let filter = open.pop().unwrap_or(CardFilter::All(Vec::new()));
    if texts(&filter) > MAX_TEXTS {
        return Err(too_long());
    }
    Ok(filter)
}

fn texts(filter: &CardFilter) -> usize {
    match filter {
        CardFilter::All(all) | CardFilter::Any(all) | CardFilter::None(all) => {
            all.iter().map(texts).sum()
        }
        CardFilter::Is(condition) => usize::from(matches!(condition, CardCondition::Matches(..))),
    }
}

fn too_long() -> MethodError {
    MethodError::new(
        MethodErrorKind::UnsupportedFilter,
        format!("At most {MAX_TEXTS} text conditions of {MAX_TEXT_BYTES} bytes are allowed."),
    )
}

/// Lit une condition : toutes ses propriétés doivent convenir (§3.3.1).
fn condition(object: Map<String, Value>) -> Result<CardFilter, MethodError> {
    let mut fields = Fields::new(object);
    let mut all = Vec::new();
    if let Some(id) = fields.value::<Id>("inAddressBook") {
        let book = ContactsRecordId::new("contacts_book", id.as_str());
        all.push(CardCondition::Book(book));
    }
    type Named = fn(String) -> CardCondition;
    let named: [(&str, Named); 3] = [
        ("uid", CardCondition::Uid),
        ("hasMember", CardCondition::Member),
        ("kind", CardCondition::Kind),
    ];
    for (name, condition) in named {
        all.extend(fields.value(name).map(condition));
    }
    type Dated = fn(Timestamp) -> CardCondition;
    let dated: [(&str, Dated); 4] = [
        ("createdBefore", CardCondition::CreatedBefore),
        ("createdAfter", CardCondition::CreatedAfter),
        ("updatedBefore", CardCondition::UpdatedBefore),
        ("updatedAfter", CardCondition::UpdatedAfter),
    ];
    for (name, condition) in dated {
        if let Some(date) = fields.value::<UtcDate>(name) {
            let at = i32::try_from(date.get().nanosecond()).ok();
            let at = at.and_then(|rest| Timestamp::new(date.get().unix_timestamp(), rest).ok());
            match at {
                Some(at) => all.push(condition(at)),
                None => fields.reject(name),
            }
        }
    }
    for (name, field) in [
        ("text", CardField::Any),
        ("name", CardField::Name),
        ("name/given", CardField::Given),
        ("name/surname", CardField::Surname),
        ("name/surname2", CardField::Surname2),
        ("nickname", CardField::Nickname),
        ("organization", CardField::Organization),
        ("email", CardField::Email),
        ("phone", CardField::Phone),
        ("onlineService", CardField::OnlineService),
        ("address", CardField::Address),
        ("note", CardField::Note),
    ] {
        if let Some(text) = fields.value::<String>(name) {
            if text.len() > MAX_TEXT_BYTES {
                return Err(too_long());
            }
            all.push(CardCondition::Matches(field, Words::parse(&text)));
        }
    }
    let all = all.into_iter().map(CardFilter::Is).collect();
    fields
        .arguments(Some(CardFilter::All(all)))
        .map_err(|_| MethodError::invalid_arguments(["filter"]))
}
