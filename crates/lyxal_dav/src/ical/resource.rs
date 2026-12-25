// SPDX-License-Identifier: AGPL-3.0-only

//! Règles d'une ressource CalDAV (RFC 4791 §4.1), écrites pour Lyxal.

use super::{
    model::Calendar,
    names::{ComponentKind, Property},
};

/// Sorte d'une ressource d'agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ResourceKind {
    /// Événement.
    Event,
    /// Tâche.
    Todo,
    /// Note de journal.
    Journal,
    /// Disponibilités.
    FreeBusy,
}

impl ResourceKind {
    pub(super) fn of(kind: &ComponentKind) -> Option<Self> {
        match kind {
            ComponentKind::VEvent => Some(Self::Event),
            ComponentKind::VTodo => Some(Self::Todo),
            ComponentKind::VJournal => Some(Self::Journal),
            ComponentKind::VFreeBusy => Some(Self::FreeBusy),
            _ => None,
        }
    }
}

/// Raison pour laquelle un texte lisible n'est pas une ressource d'agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ResourceError {
    /// Plusieurs `VCALENDAR`.
    #[error("plusieurs agendas dans une même ressource")]
    MultipleCalendars,
    /// Ni événement, ni tâche, ni note, ni disponibilité.
    #[error("aucun composant accepté")]
    UnsupportedComponent,
    /// Plusieurs sortes de composants.
    #[error("plusieurs sortes de composants")]
    MixedComponents,
    /// Composant sans `UID`.
    #[error("composant sans UID")]
    MissingUid,
    /// Plusieurs `UID`.
    #[error("plusieurs UID")]
    MixedUids,
}

/// Contrôle qu'un texte est une ressource : un `VCALENDAR`, une sorte de composant, un `UID`.
/// Fuseaux et composants inconnus sont permis à côté. `METHOD` est signalé à la lecture, pas ici.
pub fn check_resource(calendar: &Calendar) -> Result<ResourceKind, ResourceError> {
    check(calendar).map(|(kind, _)| kind)
}

/// Sorte et `UID` de la ressource.
pub(super) fn check(calendar: &Calendar) -> Result<(ResourceKind, &str), ResourceError> {
    if calendar.roots().len() != 1 {
        return Err(ResourceError::MultipleCalendars);
    }
    let mut found: Option<(ResourceKind, &str)> = None;
    for (_, component) in calendar.top_level() {
        let Some(kind) = ResourceKind::of(component.kind()) else {
            continue;
        };
        let uid = component
            .text(&Property::Uid)
            .filter(|uid| !uid.trim().is_empty())
            .ok_or(ResourceError::MissingUid)?;
        match found {
            None => found = Some((kind, uid)),
            Some((first, _)) if first != kind => return Err(ResourceError::MixedComponents),
            Some((_, first)) if first != uid => return Err(ResourceError::MixedUids),
            Some(_) => {}
        }
    }
    found.ok_or(ResourceError::UnsupportedComponent)
}
