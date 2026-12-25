// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'un agenda créé par le serveur (écrit pour Lyxal). Un texte reçu n'est jamais
//! réécrit : il se modifie par [`crate::text::Edit`].

use super::{
    model::Entry,
    names::{ComponentKind, Property},
    value::Value,
};
use crate::{
    text::{is_token, ContentLine, Newline},
    DavFormatError, Limit, Limits,
};

/// Composant à écrire.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentDraft {
    /// Sorte du composant.
    pub kind: ComponentKind,
    /// Propriétés, dans l'ordre d'écriture.
    pub entries: Vec<Entry>,
    /// Composants enfants, écrits après les propriétés.
    pub children: Vec<ComponentDraft>,
}

impl ComponentDraft {
    /// Composant vide.
    pub fn new(kind: ComponentKind) -> Self {
        Self {
            kind,
            entries: Vec::new(),
            children: Vec::new(),
        }
    }

    /// `VCALENDAR` avec les deux propriétés que la norme exige.
    pub fn calendar(prodid: impl Into<String>) -> Self {
        let mut calendar = Self::new(ComponentKind::VCalendar);
        calendar.entries = vec![
            Entry::new(Property::Version, Value::Text("2.0".into())),
            Entry::new(Property::Prodid, Value::Text(prodid.into())),
        ];
        calendar
    }
}

impl Entry {
    /// Ligne de contenu, pour une édition. Refusée si une valeur ne peut pas s'écrire : caractère
    /// de contrôle, plusieurs valeurs là où la propriété n'en porte qu'une.
    pub fn to_line(&self) -> Result<ContentLine, DavFormatError> {
        let separator = self.name.separator();
        let mut value = String::new();
        for (index, item) in self.values.iter().enumerate() {
            if index > 0 {
                value.push(separator.ok_or(DavFormatError::Unwritable)?);
            }
            item.write(&mut value, separator)?;
        }
        ContentLine::compose(self.name.as_str(), &self.params, &value)
    }
}

/// Écrit un `VCALENDAR` : `CRLF`, lignes repliées à 75 octets. Les bornes d'imbrication et de
/// taille s'appliquent.
pub fn write_calendar(
    calendar: &ComponentDraft,
    limits: &Limits,
) -> Result<String, DavFormatError> {
    if calendar.kind != ComponentKind::VCalendar || calendar.children.is_empty() {
        return Err(DavFormatError::Unwritable);
    }
    let mut out = String::new();
    write_component(&mut out, calendar, 1, limits)?;
    Ok(out)
}

fn write_component(
    out: &mut String,
    component: &ComponentDraft,
    depth: usize,
    limits: &Limits,
) -> Result<(), DavFormatError> {
    if depth > limits.max_component_depth {
        return Err(DavFormatError::too_large(Limit::ComponentDepth));
    }
    let name = component.kind.as_str();
    if !is_token(name) {
        return Err(DavFormatError::Unwritable);
    }
    push_line(out, &ContentLine::compose("BEGIN", &[], name)?, limits)?;
    for entry in &component.entries {
        push_line(out, &entry.to_line()?, limits)?;
    }
    for child in &component.children {
        write_component(out, child, depth + 1, limits)?;
    }
    push_line(out, &ContentLine::compose("END", &[], name)?, limits)
}

fn push_line(out: &mut String, line: &ContentLine, limits: &Limits) -> Result<(), DavFormatError> {
    line.fold_into(out, Newline::CrLf);
    out.push_str(Newline::CrLf.as_str());
    if out.len() > limits.max_input_bytes {
        return Err(DavFormatError::too_large(Limit::InputBytes));
    }
    Ok(())
}
