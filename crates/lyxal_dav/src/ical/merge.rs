// SPDX-License-Identifier: AGPL-3.0-only

//! Réunion d'objets d'agenda en un seul fichier, pour un export (écrit pour Lyxal). L'inverse de
//! [`super::split_by_uid`].

use super::{
    model::{Calendar, Component, Entry},
    names::{ComponentKind, Property},
    parse_calendar,
    value::Value,
};
use crate::{
    text::{push_line, Edit, Param},
    tz::known_zone,
    DavFormatError, Limits,
};
use std::{
    collections::HashMap,
    fmt,
    hash::{BuildHasher, RandomState},
};

/// Auteur des textes écrits par le serveur.
pub(crate) const PRODID: &str = "-//Lyxal//Lyxal OS//FR";
/// Mémoire d'un nom de fuseau, en plus de son texte.
const NAME: usize = 128;

/// Fichier en cours. Les composants y sont écrits tels quels, en `CRLF` ; les propriétés de chaque
/// `VCALENDAR` reçu sont laissées. Un fuseau n'est écrit qu'une fois ; deux fuseaux différents du
/// même nom restent distincts : le second change de nom, dans ses dates aussi.
pub struct CalendarMerge {
    out: String,
    limits: Limits,
    hasher: RandomState,
    /// Par nom de fuseau reçu : nom écrit de chaque définition, reconnue à son empreinte.
    zones: HashMap<String, HashMap<u64, String>>,
    kept: usize,
}

/// N'écrit aucun contenu.
impl fmt::Debug for CalendarMerge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CalendarMerge")
            .field("pending", &self.out.len())
            .field("zones", &self.zones.len())
            .finish()
    }
}

/// `VTIMEZONE` d'un objet : à écrire ou déjà écrit, sous ce nom.
struct Placed {
    received: String,
    written: String,
    new: bool,
}

impl CalendarMerge {
    /// Commence un fichier ; `name` : nom de l'agenda, lu par les logiciels (`X-WR-CALNAME`).
    pub fn new(name: Option<&str>, limits: Limits) -> Result<Self, DavFormatError> {
        let mut merge = Self {
            out: String::from("BEGIN:VCALENDAR\r\n"),
            limits,
            hasher: RandomState::new(),
            zones: HashMap::new(),
            kept: 0,
        };
        let text = |name, value: &str| Entry::new(name, Value::Text(value.to_string()));
        let mut head = vec![
            text(Property::Version, "2.0"),
            text(Property::Prodid, PRODID),
        ];
        if let Some(name) = name {
            head.push(text(Property::Other("X-WR-CALNAME".into()), name));
        }
        for entry in head {
            merge.describe(&entry)?;
        }
        Ok(merge)
    }

    /// Propriété du fichier lui-même, avant le premier objet.
    pub fn describe(&mut self, entry: &Entry) -> Result<(), DavFormatError> {
        push_line(&mut self.out, &entry.to_line()?, &self.limits)
    }

    /// Ajoute un objet. Un texte illisible est une erreur : le fichier serait incomplet.
    pub fn add(&mut self, text: &str) -> Result<(), DavFormatError> {
        let calendar = parse_calendar(text.as_bytes(), &self.limits)?.value;
        let placed = self.place(&calendar);
        let renamed: HashMap<&str, &str> = placed
            .iter()
            .flatten()
            .filter(|zone| zone.received != zone.written)
            .map(|zone| (zone.received.as_str(), zone.written.as_str()))
            .collect();
        if renamed.is_empty() {
            self.copy(&calendar, &placed);
            return Ok(());
        }
        let edits = rename(&calendar, &renamed)?;
        let calendar = calendar.apply(edits, &self.limits)?.value;
        self.copy(&calendar, &placed);
        Ok(())
    }

    /// Décide du nom de chaque fuseau de l'objet, dans l'ordre du texte ; `None` pour une seconde
    /// définition du même nom, que personne ne lit.
    fn place(&mut self, calendar: &Calendar) -> Vec<Option<Placed>> {
        let mut placed: Vec<Option<Placed>> = Vec::new();
        let zones = calendar
            .top_level()
            .filter(|(_, component)| is_zone(component));
        for (_, component) in zones {
            let name = component
                .text(&Property::Tzid)
                .unwrap_or_default()
                .trim_end();
            if placed.iter().flatten().any(|zone| zone.received == name) {
                placed.push(None);
                continue;
            }
            // Un fuseau connu vaut par son nom : chaque logiciel en écrit sa propre définition
            let digest = match known_zone(name, component) {
                Some(zone) => self.hasher.hash_one(format!("{zone:?}")),
                None => {
                    // Deux fins de ligne, une seule définition
                    let lines: Vec<&str> = calendar.raw(component).lines().collect();
                    self.hasher.hash_one(lines)
                }
            };
            let written = self.zones.get(name).and_then(|all| all.get(&digest));
            let (written, new) = match written {
                Some(written) => (written.clone(), false),
                None => (self.name(name, digest), true),
            };
            placed.push(Some(Placed {
                received: name.to_string(),
                written,
                new,
            }));
        }
        placed
    }

    /// Réserve un nom libre pour une définition jamais vue.
    fn name(&mut self, name: &str, digest: u64) -> String {
        let mut number = self.zones.get(name).map_or(1, |all| all.len() + 1);
        let mut written = name.to_string();
        while number > 1 {
            written = format!("{name} {number}");
            if !self.zones.contains_key(&written) {
                // Réservé : un objet peut porter ce nom-là
                let own = HashMap::from([(digest, written.clone())]);
                self.zones.insert(written.clone(), own);
                break;
            }
            number += 1;
        }
        let all = self.zones.entry(name.to_string()).or_default();
        all.insert(digest, written.clone());
        self.kept += 3 * (name.len() + NAME);
        written
    }

    fn copy(&mut self, calendar: &Calendar, placed: &[Option<Placed>]) {
        let mut placed = placed.iter();
        for (_, component) in calendar.top_level() {
            let written = !is_zone(component)
                || placed
                    .next()
                    .and_then(Option::as_ref)
                    .is_some_and(|zone| zone.new);
            if written {
                for line in calendar.raw(component).lines() {
                    self.out.push_str(line);
                    self.out.push_str("\r\n");
                }
            }
        }
    }

    /// Octets écrits et pas encore retirés.
    pub fn pending(&self) -> usize {
        self.out.len()
    }

    /// Mémoire des noms de fuseau gardés jusqu'à la fin.
    pub fn kept(&self) -> usize {
        self.kept
    }

    /// Retire ce qui est déjà écrit, à envoyer tel quel.
    pub fn take(&mut self) -> String {
        std::mem::take(&mut self.out)
    }

    /// Ferme le fichier et rend le dernier morceau.
    pub fn finish(mut self) -> String {
        self.out.push_str("END:VCALENDAR\r\n");
        self.out
    }
}

fn is_zone(component: &Component) -> bool {
    *component.kind() == ComponentKind::VTimeZone
}

/// Éditions qui donnent leur nouveau nom aux fuseaux et aux dates qui les nomment.
fn rename(calendar: &Calendar, names: &HashMap<&str, &str>) -> Result<Vec<Edit>, DavFormatError> {
    let mut edits = Vec::new();
    for (id, component) in calendar.top_level() {
        if is_zone(component) {
            for entry in component.entries() {
                let name = (*entry.name() == Property::Tzid)
                    .then(|| entry.text())
                    .flatten()
                    .and_then(|name| names.get(name.trim_end()));
                if let (Some(name), Some(line)) = (name, entry.line()) {
                    let entry = Entry::new(Property::Tzid, Value::Text((*name).to_string()));
                    edits.push(Edit::replace(line, entry.to_line()?));
                }
            }
            continue;
        }
        for entry in calendar.subtree(id).flat_map(Component::entries) {
            let name = entry
                .param("TZID")
                .and_then(|name| names.get(name.trim_end()));
            if let (Some(name), Some(line)) = (name, entry.line()) {
                edits.push(Edit::set_param(line, Param::new("TZID", *name)));
            }
        }
    }
    Ok(edits)
}
