// SPDX-License-Identifier: AGPL-3.0-only

//! Alarmes d'une fenêtre (RFC 5545 §3.6.6, RFC 9074), écrit pour Lyxal.

use super::{
    expand::{expand, Occurrence, Window},
    moment::{Context, Length, Moment},
};
use crate::{
    civil,
    ical::{Calendar, Component, ComponentId, ComponentKind, Property, ResourceKind, Value},
    tz::{Zone, ZoneResolver},
    Budget, Diagnostic,
};
use jiff::Timestamp;

/// Déclenchements rendus pour un agenda.
const MAX_ALARMS: usize = 3_000;

/// Déclenchement d'une alarme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alarm {
    /// `VALARM`.
    pub component: ComponentId,
    /// Occurrence rappelée ; `None` pour une alarme à date fixe, qui ne sonne qu'une fois pour
    /// toute la série.
    pub occurrence: Option<Occurrence>,
    /// Instant du déclenchement.
    pub trigger: Timestamp,
    /// Rang de la répétition (`REPEAT`) ; 0 : la première fois.
    pub repetition: i64,
}

/// Alarmes trouvées, triées par instant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlarmExpansion {
    /// Déclenchements.
    pub alarms: Vec<Alarm>,
    /// Faux si d'autres peuvent manquer.
    pub complete: bool,
    /// Anomalies.
    pub diagnostics: Vec<Diagnostic>,
}

/// Quand une alarme se déclenche.
#[derive(Clone, Copy)]
enum Trigger {
    /// Écart avec le début, ou avec la fin.
    Related { from_end: bool, offset: Length },
    /// Instant fixe.
    At(i64),
}

/// Alarme lue.
struct Definition {
    id: ComponentId,
    parent: ComponentId,
    trigger: Trigger,
    /// Répétitions après la première, et leur écart.
    repeat: i64,
    every: Length,
}

/// Alarmes de `calendar` qui se déclenchent dans la fenêtre, répétitions comprises. Une alarme
/// déjà acquittée (`ACKNOWLEDGED`) et une occurrence annulée sont rendues : l'appelant décide.
pub fn expand_alarms(
    calendar: &Calendar,
    window: &Window,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> AlarmExpansion {
    let definitions = definitions(calendar, budget);
    // Une alarme sonne parfois loin de son occurrence : la fenêtre s'élargit d'autant.
    let (mut before, mut after) = (0, 0);
    for definition in &definitions {
        if let Trigger::Related { offset, .. } = definition.trigger {
            let repeats = definition.every.times(definition.repeat).reach();
            if offset.is_negative() {
                after = after.max(offset.reach());
                before = before.max(repeats);
            } else {
                before = before.max(offset.reach().saturating_add(repeats));
            }
        }
    }
    let related = definitions
        .iter()
        .any(|definition| matches!(definition.trigger, Trigger::Related { .. }));
    let mut result = AlarmExpansion {
        alarms: Vec::new(),
        complete: true,
        diagnostics: Vec::new(),
    };
    let occurrences = if related {
        let shifted = |at: Timestamp, by: i64| civil::timestamp(at.as_second().saturating_add(by));
        let wide = Window {
            // Une seconde de plus : une occurrence sans durée finit au bord de la fenêtre.
            start: window
                .start
                .map(|at| shifted(at, (-before).saturating_sub(1))),
            end: shifted(window.end, after.saturating_add(1)),
        };
        let expansion = expand(calendar, &wide, zones, budget);
        result.complete = expansion.complete;
        result.diagnostics = expansion.diagnostics;
        expansion.occurrences
    } else {
        Vec::new()
    };
    let mut context = Context::new(calendar, zones, budget);
    for definition in &definitions {
        if let Trigger::At(at) = definition.trigger {
            let first = context.place_instant(at, &Zone::Utc);
            result.ring(&mut context, window, definition, None, &first);
        }
    }
    for occurrence in &occurrences {
        for definition in definitions
            .iter()
            .filter(|definition| definition.parent == occurrence.component)
        {
            if let Trigger::Related { from_end, offset } = definition.trigger {
                let base = Moment::from(if from_end {
                    &occurrence.end
                } else {
                    &occurrence.start
                });
                let first = context.after(&base, offset, &base.zone);
                result.ring(&mut context, window, definition, Some(occurrence), &first);
            }
        }
    }
    result.complete &= !context.budget.is_exhausted();
    result
        .alarms
        .sort_by_key(|alarm| (alarm.trigger, alarm.component));
    result
}

impl AlarmExpansion {
    /// Ajoute les déclenchements d'une alarme, répétitions comprises.
    fn ring(
        &mut self,
        context: &mut Context<'_, '_>,
        window: &Window,
        definition: &Definition,
        occurrence: Option<&Occurrence>,
        first: &Moment,
    ) {
        for index in 0..=definition.repeat {
            if !context.budget.spend(1) {
                return;
            }
            let moment = context.after(first, definition.every.times(index), &first.zone);
            let trigger = civil::timestamp(moment.at);
            if trigger >= window.end {
                return;
            }
            if window.start.is_some_and(|start| trigger < start) {
                continue;
            }
            if self.alarms.len() == MAX_ALARMS {
                self.complete = false;
                return;
            }
            self.alarms.push(Alarm {
                component: definition.id,
                occurrence: occurrence.cloned(),
                trigger,
                repetition: index,
            });
        }
    }
}

/// Alarmes de tous les événements, tâches et notes.
fn definitions(calendar: &Calendar, budget: &mut Budget) -> Vec<Definition> {
    let mut found = Vec::new();
    for (parent, component) in calendar.top_level() {
        if ResourceKind::of(component.kind()).is_none() {
            continue;
        }
        for (id, alarm) in calendar.children(parent) {
            if *alarm.kind() == ComponentKind::VAlarm && budget.spend(1) {
                found.extend(definition(id, parent, alarm));
            }
        }
    }
    found
}

/// Lit une alarme ; `None` sans `TRIGGER` lisible, déjà signalé à la lecture du texte.
fn definition(id: ComponentId, parent: ComponentId, alarm: &Component) -> Option<Definition> {
    let entry = alarm.entry(&Property::Trigger)?;
    let trigger = match entry.values().first()? {
        Value::Duration(offset) => Trigger::Related {
            from_end: entry
                .param("RELATED")
                .is_some_and(|related| related.trim().eq_ignore_ascii_case("END")),
            offset: Length::signed(offset),
        },
        // La norme exige l'UTC.
        Value::DateTime(at) => Trigger::At(civil::seconds(at.local)),
        _ => return None,
    };
    // `REPEAT` et `DURATION` vont ensemble (RFC 5545 §3.6.6).
    let every = alarm
        .entry(&Property::Duration)
        .and_then(|entry| match entry.values().first()? {
            Value::Duration(every) => Some(Length::signed(every)),
            _ => None,
        })
        .filter(|every| every.is_positive());
    let repeat = match alarm
        .entry(&Property::Repeat)
        .and_then(|entry| entry.values().first())
    {
        Some(Value::Integer(repeat)) if every.is_some() => (*repeat).max(0),
        _ => 0,
    };
    Some(Definition {
        id,
        parent,
        trigger,
        repeat,
        every: every.unwrap_or(Length::ZERO),
    })
}
