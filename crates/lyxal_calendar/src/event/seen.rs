// SPDX-License-Identifier: AGPL-3.0-only

//! Ce qu'une personne voit d'un événement : ce que l'agenda lui montre, et ce qu'elle y a posé.

use super::personal::{Personal, OVERRIDES};
use crate::view::Reader;
use lyxal_dav::{
    jscalendar::{EventView, RecurrenceKey},
    json::{ConvertError, Object},
    tz::ZoneResolver,
    Budget,
};
use serde_json::Value;

/// Où est ce que désigne un identifiant.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Target {
    /// Tout un objet : événement, série, ou date reçue sans sa série.
    Whole(usize),
    /// Une date d'une série.
    Date(usize, RecurrenceKey),
}

/// Ce qu'elle voit de `full`, l'événement entier que désigne `target` ; `None` : rien.
pub(crate) fn seen(
    view: &EventView<'_>,
    zones: &ZoneResolver<'_>,
    (target, full): (Target, &Object),
    (reader, personal): (&Reader, &Personal),
    budget: &mut Budget,
) -> Result<Option<Object>, ConvertError> {
    let Some(seen) = reader.see(full, budget)? else {
        return Ok(None);
    };
    let mut seen = seen.into_owned();
    if reader.is_owner() {
        return Ok(Some(seen));
    }
    let alone = match target {
        Target::Date(_, key) => Some(key),
        Target::Whole(rank) => {
            let object = view.objects().get(rank);
            object.and_then(|object| object.instance())
        }
    };
    match (alone, target) {
        (Some(key), _) => {
            let own = Personal {
                base: personal.at(key),
                updated: personal.updated.clone(),
                ..Personal::default()
            };
            own.join(&mut seen, |_| false);
        }
        (None, Target::Whole(rank) | Target::Date(rank, _)) => {
            let keys = personal.dates.keys();
            let keys: Vec<_> = keys
                .filter(|key| said_at(&seen, key).is_none())
                .filter_map(|key| RecurrenceKey::from_local(key))
                .collect();
            let known = known(view, zones, (rank, &keys), budget)?;
            personal.join(&mut seen, |key| known.contains(&key));
        }
    }
    Ok(Some(seen))
}

/// Dates de `keys` que la série a sans qu'une exception les dise.
pub(super) fn known(
    view: &EventView<'_>,
    zones: &ZoneResolver<'_>,
    (rank, keys): (usize, &[RecurrenceKey]),
    budget: &mut Budget,
) -> Result<Vec<RecurrenceKey>, ConvertError> {
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let found = view.occurrences_at(rank, keys, zones, budget)?;
    let found = keys.iter().zip(found).filter(|(_, one)| one.is_some());
    Ok(found.map(|(key, _)| *key).collect())
}

/// Exception que dit une série à cette date.
pub(super) fn said_at<'o>(series: &'o Object, key: &str) -> Option<&'o Value> {
    series.get(OVERRIDES)?.get(key)
}
