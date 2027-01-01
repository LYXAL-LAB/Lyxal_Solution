// SPDX-License-Identifier: AGPL-3.0-only

//! `CalendarEvent/query` et `/queryChanges` (§5.11 et §5.12).

use super::{error::search_error, events::zone, ids::event_id, json_of, CalendarScope};
use crate::{
    models::CalendarRecordId,
    search::{
        EventCondition, EventField, EventFilter, EventOrder, EventSearch, EventSort, Room,
        SearchError, Words,
    },
};
use jiff::Timestamp;
use lyxal_dav::{
    jscalendar::instant_in,
    tz::{database_version, Zone},
};
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    filter::{Filter, FilterOperator, FilterStep},
    method::{
        read_sort, Comparator, QueryArguments, QueryChangesArguments, QueryChangesResponse,
        QueryResponse,
    },
    service::Meter,
    types::Id,
};
use serde_json::{Map, Value};

/// Textes cherchés dans un filtre, et longueur de chacun.
const MAX_TEXTS: usize = 32;
const MAX_TEXT_BYTES: usize = 1_024;
/// Place d'un identifiant trouvé.
const ID_BYTES: u64 = 128;

/// Ce que ces méthodes ajoutent à celles de la RFC 8620.
struct Reading {
    expand: bool,
    zone: Zone,
}

impl Reading {
    fn read(fields: &mut Fields) -> Self {
        Self {
            expand: fields.value("expandRecurrences").unwrap_or(false),
            zone: zone(fields),
        }
    }
}

impl CalendarScope {
    /// Une date calculée change aussi avec la base des fuseaux du nœud.
    fn query_state(&self) -> String {
        format!("{}~{}", self.event_state().write(), database_version())
    }

    pub(super) async fn event_query(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let reading = Reading::read(&mut fields);
        let query = QueryArguments::read(&mut fields);
        let mut query = fields.arguments(Some(query))?;
        let sort = std::mem::take(&mut query.sort);
        let search = self.search(query.filter.take(), sort, reading)?;
        let found = self.run(search, meter).await?;
        let max = self.opened.calendars.limits.max_objects_in_get as u64;
        let page = query.page(&found, max)?;
        json_of(&QueryResponse {
            account_id: self.account.id.clone(),
            query_state: self.query_state(),
            can_calculate_changes: false,
            position: page.position,
            ids: page.ids,
            total: query.calculate_total.then_some(found.len() as u64),
            limit: page.limit,
        })
    }

    /// Seul un compte inchangé a une réponse : aucune.
    pub(super) async fn event_query_changes(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let reading = Reading::read(&mut fields);
        let query = QueryChangesArguments::read(&mut fields)?;
        let query = fields.arguments(Some(query))?;
        let search = self.search(query.filter, query.sort, reading)?;
        let state = self.query_state();
        if query.since_query_state != state {
            return Err(MethodErrorKind::CannotCalculateChanges.into());
        }
        let total = if query.calculate_total {
            Some(self.run(search, meter).await?.len() as u64)
        } else {
            None
        };
        json_of(&QueryChangesResponse {
            account_id: self.account.id.clone(),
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
        Reading { expand, zone }: Reading,
    ) -> Result<EventSearch, MethodError> {
        // Développer demande une seule condition, qui borne la période (§5.11)
        let is_bounded = filter.as_ref().is_some_and(|filter| {
            let has = |name| filter.get(name).is_some_and(|value| !value.is_null());
            filter.get("operator").is_none() && has("after") && has("before")
        });
        if expand && !is_bounded {
            return Err(MethodError::invalid_arguments(["filter"]));
        }
        let filter = match filter {
            Some(filter) => event_filter(filter, &zone)?,
            None => EventFilter::All(Vec::new()),
        };
        let sort = read_sort(sort, |property, _| {
            Some(match property {
                "id" => EventOrder::Id,
                "uid" => EventOrder::Uid,
                "start" => EventOrder::Start,
                "created" => EventOrder::Created,
                "updated" => EventOrder::Updated,
                _ => return None,
            })
        })?;
        let person = &self.opened.person;
        let sort = sort.into_iter().map(|sort| EventSort {
            by: sort.key,
            descending: !sort.is_ascending,
        });
        Ok(EventSearch {
            identity: person.identity.clone(),
            tenant: person.tenant.clone(),
            calendars: self.calendar_ids(),
            filter,
            sort: sort.collect(),
            expand,
            zone,
        })
    }

    async fn run(&self, search: EventSearch, meter: &mut Meter) -> Result<Vec<Id>, MethodError> {
        let mut room = meter.split_off(meter.used());
        let found = self.opened.calendars.search.run(search, &mut room).await;
        let found = found.map_err(search_error)?;
        meter.join(room);
        // Les identifiants, recopiés, prennent ensuite la place de ce qui a été trouvé
        let start = meter.used();
        meter.take(ID_BYTES * found.len() as u64)?;
        let ids = move || {
            let found = found.into_iter();
            found
                .map(|hit| event_id(&hit.object, hit.instance))
                .collect()
        };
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
fn event_filter(filter: Value, zone: &Zone) -> Result<EventFilter, MethodError> {
    let filter = Filter::parse(filter, |object| condition(object, zone))?;
    // Résultats en attente d'un opérateur
    let mut open: Vec<EventFilter> = Vec::new();
    for step in filter.steps() {
        let next = match step {
            FilterStep::Condition(condition) => condition.clone(),
            FilterStep::Operator { operator, count } => {
                let operands = open.split_off(open.len().saturating_sub(*count));
                match operator {
                    FilterOperator::And => EventFilter::All(operands),
                    FilterOperator::Or => EventFilter::Any(operands),
                    FilterOperator::Not => EventFilter::None(operands),
                }
            }
        };
        open.push(next);
    }
    let filter = open.pop().unwrap_or(EventFilter::All(Vec::new()));
    let is_text = |one: &&EventCondition| matches!(one, EventCondition::Matches(..));
    if filter.conditions().into_iter().filter(is_text).count() > MAX_TEXTS {
        return Err(too_long());
    }
    Ok(filter)
}

fn too_long() -> MethodError {
    MethodError::new(
        MethodErrorKind::UnsupportedFilter,
        format!("At most {MAX_TEXTS} text conditions of {MAX_TEXT_BYTES} bytes are allowed."),
    )
}

/// Lit une condition : toutes ses propriétés doivent convenir (§5.11.1).
fn condition(object: Map<String, Value>, zone: &Zone) -> Result<EventFilter, MethodError> {
    let mut fields = Fields::new(object);
    let mut all = Vec::new();
    if let Some(id) = fields.value::<Id>("inCalendar") {
        let calendar = CalendarRecordId::new("calendar_collection", id.as_str());
        all.push(EventCondition::Calendar(calendar));
    }
    type Dated = fn(Timestamp) -> EventCondition;
    let dated: [(&str, Dated); 2] = [
        ("after", EventCondition::After),
        ("before", EventCondition::Before),
    ];
    for (name, condition) in dated {
        if let Some(date) = fields.value::<String>(name) {
            match instant_in(&date, zone) {
                Some(at) => all.push(condition(at)),
                None => fields.reject(name),
            }
        }
    }
    all.extend(fields.value("uid").map(EventCondition::Uid));
    for (name, field) in [
        ("text", EventField::Any),
        ("title", EventField::Title),
        ("description", EventField::Description),
        ("location", EventField::Location),
        ("owner", EventField::Owner),
        ("participant", EventField::Participant),
    ] {
        if let Some(text) = fields.value::<String>(name) {
            if text.len() > MAX_TEXT_BYTES {
                return Err(too_long());
            }
            all.push(EventCondition::Matches(field, Words::parse(&text)));
        }
    }
    let all = all.into_iter().map(EventFilter::Is).collect();
    fields
        .arguments(Some(EventFilter::All(all)))
        .map_err(|_| MethodError::invalid_arguments(["filter"]))
}
