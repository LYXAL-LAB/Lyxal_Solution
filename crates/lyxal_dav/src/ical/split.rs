// SPDX-License-Identifier: AGPL-3.0-only

//! Découpage d'un import en objets, un par `UID` (écrit pour Lyxal).

use super::{
    model::{Calendar, Component, ComponentId},
    names::{ComponentKind, Property},
};
use crate::{DavFormatError, Diagnostic, DiagnosticKind, Limit, Limits};
use std::{
    collections::{HashMap, HashSet},
    fmt,
    hash::{BuildHasher, RandomState},
};

/// Composants d'un import qui partagent un `UID`, et les fuseaux qu'ils nomment.
pub struct UidGroup<'c> {
    calendar: &'c Calendar,
    uid: Option<&'c str>,
    root: ComponentId,
    zones: Vec<ComponentId>,
    members: Vec<ComponentId>,
    diagnostics: Vec<Diagnostic>,
}

/// N'écrit pas l'`UID`.
impl fmt::Debug for UidGroup<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UidGroup")
            .field("has_uid", &self.uid.is_some())
            .field("zones", &self.zones.len())
            .field("members", &self.members.len())
            .finish()
    }
}

/// Découpe un agenda par `UID`, dans l'ordre du texte. Un composant sans `UID` forme son propre
/// groupe. Rien n'est écarté : un groupe dont le contenu n'est pas une ressource est refusé plus
/// tard, par [`super::check_resource`], sans faire échouer les autres.
pub fn split_by_uid(calendar: &Calendar) -> Vec<UidGroup<'_>> {
    let mut groups: Vec<UidGroup<'_>> = Vec::new();
    let mut by_uid: HashMap<&str, usize> = HashMap::new();
    let mut named: Vec<HashMap<&str, Option<Zone>>> = Vec::new();
    let hasher = RandomState::new();
    for &root in calendar.roots() {
        let zones = Zones::of(calendar, root, &hasher);
        for (id, component) in calendar.children(root) {
            if *component.kind() == ComponentKind::VTimeZone {
                continue;
            }
            let uid = component
                .text(&Property::Uid)
                .filter(|uid| !uid.trim().is_empty());
            let next = groups.len();
            let index = uid.map_or(next, |uid| *by_uid.entry(uid).or_insert(next));
            if index == next {
                named.push(HashMap::new());
                groups.push(UidGroup {
                    calendar,
                    uid,
                    root,
                    zones: Vec::new(),
                    members: Vec::new(),
                    diagnostics: Vec::new(),
                });
            }
            if let (Some(group), Some(named)) = (groups.get_mut(index), named.get_mut(index)) {
                group.members.push(id);
                zones.add_to(group, named, id);
            }
        }
    }
    groups
}

/// `VTIMEZONE` et empreinte de son texte.
#[derive(Clone, Copy)]
struct Zone {
    id: ComponentId,
    digest: u64,
}

/// `VTIMEZONE` d'un `VCALENDAR`, par nom.
struct Zones<'c> {
    calendar: &'c Calendar,
    /// Première définition, et ligne de la première qui la contredit.
    by_name: HashMap<&'c str, (Zone, Option<ComponentId>)>,
}

impl<'c> Zones<'c> {
    fn of(calendar: &'c Calendar, root: ComponentId, hasher: &RandomState) -> Self {
        let mut by_name: HashMap<&str, (Zone, Option<ComponentId>)> = HashMap::new();
        for (id, component) in calendar.children(root) {
            if *component.kind() != ComponentKind::VTimeZone {
                continue;
            }
            let Some(name) = component.text(&Property::Tzid) else {
                continue;
            };
            let digest = hasher.hash_one(calendar.raw(component).trim_end());
            let (first, conflict) = by_name
                .entry(name.trim_end())
                .or_insert((Zone { id, digest }, None));
            if first.digest != digest {
                conflict.get_or_insert(id);
            }
        }
        Self { calendar, by_name }
    }

    /// Ajoute au groupe les fuseaux que nomme le composant `member`.
    fn add_to(
        &self,
        group: &mut UidGroup<'c>,
        named: &mut HashMap<&'c str, Option<Zone>>,
        member: ComponentId,
    ) {
        // Un nom n'est regardé qu'une fois par composant, quel que soit le nombre de dates.
        let mut seen = HashSet::new();
        for name in self
            .calendar
            .subtree(member)
            .flat_map(Component::entries)
            .filter_map(|entry| entry.param("TZID"))
            .map(str::trim_end)
        {
            if !seen.insert(name) {
                continue;
            }
            let Some(&(zone, conflict)) = self.by_name.get(name) else {
                continue;
            };
            let known = named.entry(name).or_insert(None);
            let conflict = match known {
                None => {
                    *known = Some(zone);
                    group.zones.push(zone.id);
                    conflict
                }
                Some(first) if first.digest != zone.digest => Some(zone.id),
                Some(_) => None,
            };
            if let Some(component) = conflict.and_then(|id| self.calendar.component(id)) {
                group.diagnostics.push(Diagnostic {
                    kind: DiagnosticKind::ConflictingTimeZones,
                    line: self.calendar.source().number(component.begin()),
                });
            }
        }
    }
}

impl UidGroup<'_> {
    /// `UID` commun ; `None` pour un composant qui n'en a pas.
    pub fn uid(&self) -> Option<&str> {
        self.uid
    }

    /// Anomalies du regroupement ; lignes de l'import.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Texte de l'objet : les propriétés du premier `VCALENDAR` sauf `METHOD` (interdit dans une
    /// ressource, RFC 4791 §4.1), les fuseaux nommés et les composants, chacun à l'octet près.
    /// Refusé au-delà de `limits.max_input_bytes`. Écrit à la demande : un import ne tient jamais
    /// tous ses objets en mémoire à la fois.
    pub fn render(&self, limits: &Limits) -> Result<String, DavFormatError> {
        let source = self.calendar.source();
        let newline = source.newline().as_str();
        let mut out = String::new();
        let mut add = |lines: &str| {
            // Marge d'une fin de ligne ajoutée après la dernière ligne du texte.
            if out.len() + lines.len() + newline.len() > limits.max_input_bytes {
                return Err(DavFormatError::too_large(Limit::InputBytes));
            }
            out.push_str(lines);
            if !lines.ends_with('\n') {
                out.push_str(newline);
            }
            Ok(())
        };
        add("BEGIN:VCALENDAR")?;
        let header = self
            .calendar
            .component(self.root)
            .map(Component::entries)
            .unwrap_or_default();
        for entry in header {
            if *entry.name() != Property::Method {
                let line = entry.line().and_then(|line| source.raw_lines(line, line));
                add(line.unwrap_or_default())?;
            }
        }
        for &id in self.zones.iter().chain(&self.members) {
            if let Some(component) = self.calendar.component(id) {
                add(self.calendar.raw(component))?;
            }
        }
        add("END:VCALENDAR")?;
        Ok(out)
    }
}
