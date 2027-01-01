// SPDX-License-Identifier: AGPL-3.0-only

//! `Calendar/get` et `/changes` (§4), sur les agendas lus à l'ouverture du compte.

use super::{
    alerts::{defaults, WITHOUT_TIME, WITH_TIME},
    json_of, key, CalendarScope, Inner,
};
use crate::models::{AccessLevel, AccountCalendar, Availability};
use lyxal_dav::json::Object;
use lyxal_jmap::{
    error::{MethodError, MethodErrorKind},
    fields::Fields,
    method::{project, select_properties, ChangesArguments, GetArguments, GetResponse},
    state::SeenState,
    types::Id,
};
use serde::Serialize;
use serde_json::Value;
use std::{collections::BTreeSet, sync::atomic::Ordering::Relaxed};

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
    fn new(calendars: &Inner, calendar: &'c AccountCalendar) -> Result<Self, MethodError> {
        let writes = calendar.level.writes();
        let alerts = |kind| {
            defaults(calendar, kind).unwrap_or_else(|()| {
                calendars.unreadable_alarms.fetch_add(1, Relaxed);
                None
            })
        };
        Ok(Self {
            id: key(&calendar.id)?,
            name: &calendar.name,
            description: calendar.description.as_deref(),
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
        })
    }
}

impl CalendarScope {
    fn shown(&self) -> Result<Vec<Calendar<'_>>, MethodError> {
        let calendars = self.account.calendars.iter();
        let inner = &self.opened.calendars;
        calendars.map(|one| Calendar::new(inner, one)).collect()
    }

    pub(super) fn calendar_get(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let limits = &self.opened.calendars.limits;
        let get = GetArguments::read(&mut fields, limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &PROPERTIES)?;
        let calendars = self.shown()?;
        if get.ids.is_none() && calendars.len() > limits.max_objects_in_get {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let asked: Option<BTreeSet<&Id>> = get.ids.as_ref().map(|ids| ids.iter().collect());
        let known: BTreeSet<&Id> = calendars.iter().map(|one| &one.id).collect();
        let ids = get.ids.iter().flatten();
        let not_found = ids.filter(|id| !known.contains(id)).cloned().collect();
        let list = calendars
            .iter()
            .filter(|one| asked.as_ref().is_none_or(|ids| ids.contains(&one.id)))
            .map(|one| project(one, &properties))
            .collect::<Result<_, _>>()?;
        json_of(&GetResponse {
            account_id: Some(self.account.id.clone()),
            state: Some(state_of(&calendars)?.write()),
            list,
            not_found,
        })
    }

    pub(super) fn calendar_changes(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let since = SeenState::read(&arguments.since_state);
        let since = since.ok_or(MethodErrorKind::CannotCalculateChanges)?;
        let now = state_of(&self.shown()?)?;
        json_of(&since.changes(&now, self.account.id.clone(), arguments))
    }
}

/// État de ces agendas.
fn state_of(calendars: &[Calendar<'_>]) -> Result<SeenState, MethodError> {
    let mut state = SeenState::default();
    for one in calendars {
        state.insert(one.id.clone(), &json_of(one)?.to_string());
    }
    Ok(state)
}
