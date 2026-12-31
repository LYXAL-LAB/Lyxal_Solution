// SPDX-License-Identifier: AGPL-3.0-only

//! D'où vient, dans le texte, ce que dit un objet : c'est là que l'écriture le change.

use crate::{ical::ComponentId, text::LineId};
use jiff::civil::DateTime;
use std::collections::HashMap;

/// Lignes d'un composant.
#[derive(Clone, Default)]
pub(super) struct Trace {
    pub id: Option<ComponentId>,
    /// Lignes converties, par chemin de `convertedProperties`.
    pub lines: Vec<(String, LineId)>,
    /// Lignes de `iCalendar.properties`, dans son ordre.
    pub extras: Vec<LineId>,
    /// Composants de `iCalendar.components`, dans son ordre.
    pub components: Vec<ComponentId>,
    /// Éléments tirés d'un composant : `alerts/k`.
    pub children: HashMap<String, Trace>,
    /// `JSPROP` appliqués, par chemin.
    pub applied: Vec<(String, LineId)>,
    /// `JSPROP` sans effet.
    pub ignored: Vec<LineId>,
    /// Éléments dont la clé dépend des autres lignes : `links/k`.
    pub loose: Vec<String>,
}

/// Lignes d'une série.
#[derive(Clone, Default)]
pub(super) struct SeriesTrace {
    pub main: Trace,
    /// Exceptions, par clé.
    pub exceptions: HashMap<String, Trace>,
    /// Dates de `EXDATE` et de `RDATE` : clé, ligne et rang dans la ligne.
    pub excluded: Vec<(String, LineId, usize)>,
    pub added: Vec<(String, LineId, usize)>,
    /// Date d'origine, à l'heure écrite, d'une exception reçue sans sa série.
    pub origin: Option<DateTime>,
    /// Tous les composants de la série.
    pub all: Vec<ComponentId>,
}

impl Trace {
    /// Lignes d'une propriété ou d'un élément, et de ce qu'ils contiennent.
    pub fn of<'t>(&'t self, role: &'t str) -> impl Iterator<Item = LineId> + 't {
        let lines = self.lines.iter();
        lines
            .filter(move |(path, _)| {
                let rest = path.strip_prefix(role);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
            .map(|(_, line)| *line)
    }

    pub fn has(&self, role: &str) -> bool {
        self.of(role).next().is_some()
    }
}
