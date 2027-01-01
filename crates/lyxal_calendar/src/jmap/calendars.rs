// SPDX-License-Identifier: AGPL-3.0-only

//! `Calendar/get` et `/changes` (§4), sur les agendas lus à l'ouverture du compte. Description et alarmes
//! par défaut, jusqu'à 80 Kio par agenda, ne sont lues que demandées ; l'état n'en prend que l'empreinte.

use super::{
    alerts::{defaults, WITHOUT_TIME, WITH_TIME},
    json_of, key, method_error, CalendarScope,
};
use crate::models::{
    AccessLevel, AccountCalendar, AccountDetailsParams, Availability, CalendarDetails,
};
use lyxal_dav::{json::Object, text::reading_weight};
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
use std::{
    collections::{BTreeSet, HashMap},
    sync::atomic::Ordering::Relaxed,
};

/// Place d'un agenda en JSON, sans ses détails.
const CALENDAR_BYTES: u64 = 8 * 1024;
/// Place d'un agenda dans un état.
const STATE_BYTES: u64 = 256;
/// Agendas dont les détails sont lus ensemble.
const DETAILED: usize = 16;
/// Place des détails d'un agenda : 16 Kio de description et 64 Kio d'alarmes au plus, reçus puis lus.
const DETAILS_BYTES: u64 = 2 * 80 * 1024;
/// Propriétés tirées des détails.
const DETAILS: [&str; 3] = [
    "description",
    "defaultAlertsWithTime",
    "defaultAlertsWithoutTime",
];

/// Propriétés connues.
const PROPERTIES: [&str; 14] = [
    "id",
    "name",
    "description",
    "color",
    "sortOrder",
    "isSubscribed",
    "isVisible",
    "isDefault",
    "includeInAvailability",
    "defaultAlertsWithTime",
    "defaultAlertsWithoutTime",
    "timeZone",
    "shareWith",
    "myRights",
];

/// Agenda tel qu'une personne le voit.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Calendar<'c> {
    id: Id,
    name: &'c str,
    description: Option<&'c str>,
    color: Option<&'c str>,
    sort_order: i64,
    is_subscribed: bool,
    is_visible: bool,
    is_default: bool,
    include_in_availability: &'static str,
    default_alerts_with_time: Option<Object>,
    default_alerts_without_time: Option<Object>,
    time_zone: Option<&'c str>,
    /// Toujours `null` : ce serveur n'offre pas encore le partage par JMAP, et `mayShare` est faux.
    share_with: Option<()>,
    my_rights: Rights,
}

/// Un agenda ouvert pour la seule occupation n'est pas rendu : `mayReadItems` est toujours vrai.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Rights {
    may_read_free_busy: bool,
    may_read_items: bool,
    may_write_all: bool,
    may_write_own: bool,
    may_update_private: bool,
    #[serde(rename = "mayRSVP")]
    may_rsvp: bool,
    may_share: bool,
    may_delete: bool,
}

impl<'c> Calendar<'c> {
    /// Sans `details` : ce qu'il en est tiré est `null`. Rend aussi combien d'alarmes sont illisibles.
    fn new(
        calendar: &'c AccountCalendar,
        details: Option<&'c CalendarDetails>,
    ) -> Result<(Self, u64), MethodError> {
        let writes = calendar.level.writes();
        let mut unreadable = 0;
        let mut alerts = |kind| {
            let read = details.map_or(Ok(None), |details| defaults(details, kind));
            read.unwrap_or_else(|()| {
                unreadable += 1;
                None
            })
        };
        let shown = Self {
            id: key(&calendar.id)?,
            name: &calendar.name,
            description: details.and_then(|one| one.description.as_deref()),
            // Le canal alpha de macOS n'a pas de place en JSCalendar
            color: calendar
                .color
                .as_deref()
                .map(|color| color.get(..7).unwrap_or(color)),
            sort_order: calendar.sort_order.unwrap_or(0).max(0),
            is_subscribed: calendar.subscribed,
            is_visible: calendar.visible,
            is_default: calendar.default,
            include_in_availability: match calendar.availability {
                Availability::All => "all",
                Availability::Attending => "attending",
                Availability::None => "none",
            },
            default_alerts_with_time: alerts(WITH_TIME),
            default_alerts_without_time: alerts(WITHOUT_TIME),
            time_zone: calendar.timezone.as_deref(),
            share_with: None,
            my_rights: Rights {
                may_read_free_busy: true,
                may_read_items: true,
                may_write_all: writes,
                may_write_own: writes,
                may_update_private: true,
                may_rsvp: writes,
                may_share: false,
                may_delete: calendar.level == AccessLevel::Owner,
            },
        };
        Ok((shown, unreadable))
    }
}

/// Place de la conversion de ces détails.
fn converted_weight(details: &CalendarDetails) -> u64 {
    let description = details.description.as_ref().map_or(0, String::len);
    let alarms = details.alarms.iter();
    let alarms = alarms.map(|one| reading_weight(one.value.as_bytes()));
    2 * description as u64 + 3 * alarms.sum::<u64>()
}

impl CalendarScope {
    /// État des agendas du compte.
    async fn calendars_state(&self, meter: &mut Meter) -> Result<SeenState, MethodError> {
        let calendars = self.account.calendars.clone();
        let start = meter.used();
        meter.take(CALENDAR_BYTES * calendars.len() as u64)?;
        let state = meter
            .blocking(start, move || state_of(&calendars))
            .await??;
        meter.take(STATE_BYTES * self.account.calendars.len() as u64)?;
        Ok(state)
    }

    pub(super) async fn calendar_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let limits = &self.opened.calendars.limits;
        let get = GetArguments::read(&mut fields, limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &PROPERTIES)?;
        let is_detailed = DETAILS.iter().any(|one| properties.contains(one));
        let calendars = &self.account.calendars;
        if get.ids.is_none() && calendars.len() > limits.max_objects_in_get {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        // Rangs des agendas à rendre
        let mut asked: Option<BTreeSet<Id>> = get.ids.map(|ids| ids.into_iter().collect());
        let mut ranks = Vec::new();
        for (rank, one) in calendars.iter().enumerate() {
            let id = key(&one.id)?;
            if asked.as_mut().is_none_or(|ids| ids.remove(&id)) {
                ranks.push(rank);
            }
        }
        let mut not_found: Vec<Id> = asked.into_iter().flatten().collect();
        // Avant les détails : un changement survenu depuis sera rendu par `/changes`
        let state = self.calendars_state(meter).await?.write();
        let mut list = Vec::with_capacity(ranks.len());
        // Les alarmes de chaque agenda ont leur propre place
        let (page, together) = if is_detailed {
            (DETAILED, 1)
        } else {
            (ranks.len().max(1), usize::MAX)
        };
        for page in ranks.chunks(page) {
            let held = if is_detailed {
                DETAILS_BYTES * page.len() as u64
            } else {
                0
            };
            meter.take(held)?;
            let mut details = if is_detailed {
                self.details(page).await?
            } else {
                HashMap::new()
            };
            for group in page.chunks(together) {
                let mut work = Vec::with_capacity(group.len());
                let start = meter.used();
                for &rank in group {
                    let Some(one) = calendars.get(rank) else {
                        continue;
                    };
                    let details = details.remove(&one.id.to_sql());
                    // Fermé à la personne depuis l'ouverture du compte
                    if is_detailed && details.is_none() {
                        not_found.push(key(&one.id)?);
                        continue;
                    }
                    meter.take(CALENDAR_BYTES + details.as_ref().map_or(0, converted_weight))?;
                    work.push((rank, details));
                }
                let (calendars, properties) = (calendars.clone(), properties.clone());
                let shown = move || shown(&calendars, &work, &properties);
                let (found, unreadable) = meter.blocking(start, shown).await??;
                let counter = &self.opened.calendars.unreadable_alarms;
                counter.fetch_add(unreadable, Relaxed);
                for one in found {
                    meter.hold(&one)?;
                    list.push(one);
                }
            }
            meter.give_back(held);
        }
        GetResponse {
            account_id: Some(self.account.id.clone()),
            state: Some(state),
            list,
            not_found,
        }
        .into_value()
    }

    /// Détails des agendas de ces rangs, par identifiant.
    async fn details(
        &self,
        ranks: &[usize],
    ) -> Result<HashMap<String, CalendarDetails>, MethodError> {
        let calendars = &self.account.calendars;
        let ids = ranks.iter().filter_map(|&rank| calendars.get(rank));
        let params = AccountDetailsParams {
            calendars: ids.map(|one| one.id.clone()).collect(),
            person: Some(self.opened.person.named()),
        };
        let found = self.opened.calendars.store.account_details(params).await;
        let found = found.map_err(method_error)?.into_iter();
        Ok(found.map(|one| (one.id.to_sql(), one)).collect())
    }

    pub(super) async fn calendar_changes(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let since = SeenState::read(&arguments.since_state);
        let since = since.ok_or(MethodErrorKind::CannotCalculateChanges)?;
        let now = self.calendars_state(meter).await?;
        json_of(&since.changes(&now, self.account.id.clone(), arguments))
    }
}

/// Agendas de ces rangs, réduits à ces propriétés, et combien d'alarmes y sont illisibles.
fn shown(
    calendars: &[AccountCalendar],
    asked: &[(usize, Option<CalendarDetails>)],
    properties: &[&str],
) -> Result<(Vec<Value>, u64), MethodError> {
    let (mut list, mut unreadable) = (Vec::with_capacity(asked.len()), 0);
    for (rank, details) in asked {
        let Some(one) = calendars.get(*rank) else {
            continue;
        };
        let (one, failed) = Calendar::new(one, details.as_ref())?;
        unreadable += failed;
        list.push(project(&one, properties)?);
    }
    Ok((list, unreadable))
}

/// État de ces agendas.
fn state_of(calendars: &[AccountCalendar]) -> Result<SeenState, MethodError> {
    let mut state = SeenState::default();
    for calendar in calendars {
        let (one, _) = Calendar::new(calendar, None)?;
        let seen = format!("{}{}", json_of(&one)?, calendar.details);
        state.insert(one.id, &seen);
    }
    Ok(state)
}
