// SPDX-License-Identifier: AGPL-3.0-only

//! JSCalendar 2.0 (`draft-ietf-calext-jscalendarbis-25`) et iCalendar, selon
//! `draft-ietf-calext-jscalendar-icalendar-33` (écrit pour Lyxal) : lecture des `VEVENT`.
//!
//! Le texte iCalendar fait foi. Les dates viennent de [`crate::recur`] : le JSON dit les mêmes
//! occurrences que l'agenda, ou dit qu'il ne les montre pas toutes ([`EventObject::fixed_dates`]).

mod alarm;
mod dates;
mod draft;
mod event;
mod extensions;
mod jcal;
mod kept;
mod links;
mod overrides;
mod people;
mod places;
mod read;
mod rule;
mod validate;

use crate::{
    ical::Calendar,
    json::{check_rendered, ConvertError, JsonLimit, Object, ReadOptions},
    tz::ZoneResolver,
    Budget, Parsed,
};
use kept::ICALENDAR;
use serde_json::Value;

/// Événements d'un texte, vus en JSCalendar.
#[derive(Debug, Clone)]
pub struct EventView {
    objects: Vec<EventObject>,
}

/// Un événement : une série et ses exceptions, ou une exception reçue sans sa série. `Debug`
/// n'écrit pas son contenu.
#[derive(Clone)]
pub struct EventObject {
    object: Object,
    fixed: Option<FixedDates>,
}

/// Pourquoi l'objet ne montre pas toutes les dates de la série. Seul le reste (titre, lieu,
/// participants, alarmes) peut alors en être modifié.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FixedDates {
    /// Répétition que `recurrenceRule` et `recurrenceOverrides` ne savent pas dire : plusieurs
    /// `RRULE`, `EXRULE`, règle illisible, deux exceptions d'une même date…
    ExtraRules,
    /// Exception `RANGE=THISANDFUTURE`, rendue pour sa seule date.
    ThisAndFuture,
    /// Fuseau sans nom IANA : la série est écrite en `Etc/UTC`, sans ses changements d'heure.
    UnknownZone,
}

impl std::fmt::Debug for EventObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventObject")
            .field("properties", &self.object.len())
            .field("fixed", &self.fixed)
            .finish()
    }
}

impl EventView {
    /// Lit les `VEVENT` d'un agenda, dans l'ordre du texte ; aucun objet s'il n'y en a pas.
    ///
    /// Un budget épuisé est une erreur, jamais un résultat partiel. Au-delà de 64 Kio de texte, à
    /// appeler hors de la boucle asynchrone.
    pub fn read(
        calendar: &Calendar,
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
        options: &ReadOptions<'_>,
    ) -> Result<Parsed<Self>, ConvertError> {
        let read = read::read(calendar, zones, budget, options);
        if budget.is_exhausted() {
            return Err(ConvertError::TooLarge {
                limit: JsonLimit::Work,
            });
        }
        for one in &read.value {
            check_rendered(&one.object, options.limits)?;
            debug_assert!(one
                .object
                .iter()
                .all(|(name, value)| name == "@type" || validate::EVENT.accepts(name, value)));
        }
        Ok(Parsed {
            value: Self {
                objects: read.value,
            },
            diagnostics: read.diagnostics,
        })
    }

    /// Un objet par événement ou par série, dans l'ordre du texte ; chaque exception reçue sans sa
    /// série en est un.
    pub fn objects(&self) -> &[EventObject] {
        &self.objects
    }
}

/// Propriétés dont chaque élément peut porter `iCalendar`.
const COMPONENTS: [&str; 3] = ["alerts", "locations", "participants"];

impl EventObject {
    /// Objet `Event` complet.
    pub fn object(&self) -> &Object {
        &self.object
    }

    /// Dates que l'objet ne montre pas toutes ; `None` si elles y sont.
    pub fn fixed_dates(&self) -> Option<FixedDates> {
        self.fixed
    }

    /// Objet sans `iCalendar`, à aucun niveau : cette propriété ne décrit que le texte.
    pub fn public_object(&self) -> Object {
        let mut object = self.object.clone();
        object.remove(ICALENDAR);
        for (name, value) in &mut object {
            clean(name, value);
        }
        let overrides = object.get_mut("recurrenceOverrides");
        let patches = overrides.and_then(Value::as_object_mut);
        for patch in patches.into_iter().flat_map(Object::values_mut) {
            if let Some(patch) = patch.as_object_mut() {
                patch.retain(|path, _| {
                    let path: Vec<&str> = path.split('/').collect();
                    !matches!(path.as_slice(), [ICALENDAR, ..])
                        && !matches!(path.as_slice(), [first, _, ICALENDAR, ..]
                            if COMPONENTS.contains(first))
                });
                for (path, value) in patch {
                    clean(path, value);
                }
            }
        }
        object
    }
}

/// Retire `iCalendar` des éléments que nomme un chemin : `alerts`, ou `alerts/<clé>`.
fn clean(path: &str, value: &mut Value) {
    let (first, rest) = path.split_once('/').unwrap_or((path, ""));
    let Some(fields) = value
        .as_object_mut()
        .filter(|_| COMPONENTS.contains(&first))
    else {
        return;
    };
    if rest.is_empty() {
        for element in fields.values_mut().filter_map(Value::as_object_mut) {
            element.remove(ICALENDAR);
        }
    } else if !rest.contains('/') {
        fields.remove(ICALENDAR);
    }
}
