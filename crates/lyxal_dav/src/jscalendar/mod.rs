// SPDX-License-Identifier: AGPL-3.0-only

//! JSCalendar 2.0 (`draft-ietf-calext-jscalendarbis-25`) et iCalendar, selon
//! `draft-ietf-calext-jscalendar-icalendar-33` (écrit pour Lyxal) : `VEVENT` seulement.
//!
//! Le texte iCalendar fait foi : un événement modifié en JSON garde toutes les lignes que la
//! modification ne vise pas. Les dates viennent de [`crate::recur`] : le JSON dit les mêmes
//! occurrences que l'agenda, ou dit qu'il ne les montre pas toutes ([`EventObject::fixed_dates`]).

mod alarm;
mod dates;
mod draft;
mod event;
mod extensions;
mod instants;
mod jcal;
mod kept;
mod links;
mod occurrence;
mod overrides;
mod people;
mod places;
mod read;
mod rule;
mod trace;
mod validate;
mod write;

use crate::{
    ical::Calendar,
    json::{check_rendered, ConvertError, JsonLimit, Object, ReadOptions, Shape, WriteOptions},
    text::Edit,
    tz::{Zone, ZoneResolver},
    Budget, Parsed,
};
pub use instants::{instant_in, instants, keep_dates, set_instants};
use kept::ICALENDAR;
pub use occurrence::{exceptions, restrict, EventOccurrence, EventOccurrences, RecurrenceKey};

/// Événements d'un texte, vus en JSCalendar.
#[derive(Clone)]
pub struct EventView<'a> {
    calendar: &'a Calendar,
    default_zone: Zone,
    options: ReadOptions<'a>,
    objects: Vec<EventObject>,
}

impl std::fmt::Debug for EventView<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventView")
            .field("objects", &self.objects)
            .finish_non_exhaustive()
    }
}

/// Un événement : une série et ses exceptions, ou une exception reçue sans sa série. `Debug`
/// n'écrit pas son contenu.
#[derive(Clone)]
pub struct EventObject {
    object: Object,
    fixed: Option<FixedDates>,
    trace: trace::SeriesTrace,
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

impl<'a> EventView<'a> {
    /// Lit les `VEVENT` d'un agenda, dans l'ordre du texte ; aucun objet s'il n'y en a pas.
    ///
    /// Un budget épuisé est une erreur, jamais un résultat partiel. Au-delà de 64 Kio de texte, à
    /// appeler hors de la boucle asynchrone.
    pub fn read(
        calendar: &'a Calendar,
        zones: &ZoneResolver<'a>,
        budget: &mut Budget,
        options: &ReadOptions<'a>,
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
                calendar,
                default_zone: zones.default_zone().clone(),
                options: *options,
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

    /// Éditions de l'agenda qui font dire `wanted` à l'objet de ce rang : l'objet complet modifié,
    /// ou l'objet public. Un `iCalendar` absent n'est pas touché. Vide si rien ne change.
    ///
    /// Tout ou rien : le texte produit est relu, et la première propriété qu'il dirait autrement
    /// est refusée. Des dates figées ([`EventObject::fixed_dates`]) le restent. `updated` et
    /// `sequence` sont l'affaire de l'appelant.
    ///
    /// À appeler hors de la boucle asynchrone au-delà de 64 Kio.
    pub fn edits(
        &self,
        object: usize,
        wanted: &Object,
        budget: &mut Budget,
    ) -> Result<Vec<Edit>, ConvertError> {
        write::edits(self, object, wanted, budget, false)
    }

    /// Agenda auquel s'ajoute `wanted`, une autre date du même événement reçue sans sa série
    /// (`recurrenceId` et `start` exigés, même `uid`).
    pub fn add_instance(
        &self,
        wanted: &Object,
        budget: &mut Budget,
    ) -> Result<Calendar, ConvertError> {
        write::add_instance(self, wanted, budget)
    }

    /// Éditions qui retirent une date sans sa série. L'agenda doit en garder une autre.
    pub fn remove_instance(&self, object: usize) -> Result<Vec<Edit>, ConvertError> {
        write::remove_instance(self, object)
    }
}

/// Vrai si une propriété connue d'un événement peut avoir cette valeur.
pub fn is_valid(name: &str, value: &serde_json::Value) -> bool {
    validate::EVENT.field(name).is_some() && validate::EVENT.accepts(name, value)
}

/// Un client peut-il demander cette propriété d'un événement ? Celles de la norme, ou celle d'un
/// éditeur, dont le nom commence par son domaine (`exemple.fr:chantier`).
pub fn is_event_property(name: &str) -> bool {
    name == "@type" || validate::EVENT.field(name).is_some() || name.contains(':')
}

/// Vrai si un objet porte `iCalendar`, à quelque niveau que ce soit.
pub fn has_icalendar(object: &Object) -> bool {
    public(object) != *object
}

/// Agenda d'un événement neuf : le `VEVENT`, ses exceptions et ses fuseaux. `start` est exigé ;
/// l'appelant pose `updated`, que la RFC 5545 exige aussi.
pub fn write_event(
    wanted: &Object,
    options: &WriteOptions<'_>,
    budget: &mut Budget,
) -> Result<String, ConvertError> {
    write::write_event(wanted, options, budget)
}

impl EventObject {
    /// Objet `Event` complet.
    pub fn object(&self) -> &Object {
        &self.object
    }

    /// Une série ? Une exception reçue sans la sienne n'en est pas une.
    pub fn is_series(&self) -> bool {
        let has = |name| self.object.contains_key(name);
        let repeats = has("recurrenceRule") || has("recurrenceOverrides") || self.fixed.is_some();
        repeats && !has("recurrenceId")
    }

    /// Date d'origine d'une exception reçue sans sa série, telle que l'écrit le texte.
    pub fn instance(&self) -> Option<RecurrenceKey> {
        self.trace.origin.map(RecurrenceKey::from)
    }

    /// Dates que l'objet ne montre pas toutes ; `None` si elles y sont.
    pub fn fixed_dates(&self) -> Option<FixedDates> {
        self.fixed
    }

    /// Objet sans `iCalendar`, à aucun niveau : cette propriété ne décrit que le texte.
    pub fn public_object(&self) -> Object {
        public(&self.object)
    }
}

fn public(object: &Object) -> Object {
    let fields = object.iter().filter(|(name, _)| *name != ICALENDAR);
    let shape = Shape::Object(&validate::EVENT);
    let fields = fields.map(|(name, value)| {
        let value = shape.child(name, value).without(value, &[ICALENDAR]);
        (name.clone(), value)
    });
    fields.collect()
}
