// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/calcard/src/icalendar/mod.rs (composants à
// plat reliés par des identifiants). Positions dans le texte source écrites pour Lyxal.

//! Modèle d'un texte iCalendar lu : composants à plat, sans récursion ni à la lecture ni à la
//! libération, et position de chaque ligne.

use super::{
    names::{ComponentKind, Property, ValueType},
    value::Value,
};
use crate::text::{Edit, LineId, Param, Source};
use std::fmt;

/// Composant d'un [`Calendar`]. N'a de sens que pour l'agenda qui l'a donné.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComponentId(pub(super) u32);

/// Texte iCalendar lu : un ou plusieurs `VCALENDAR`, et le texte reçu.
#[derive(Debug, Clone)]
pub struct Calendar {
    pub(super) components: Vec<Component>,
    pub(super) roots: Vec<ComponentId>,
    pub(super) source: Source,
}

/// Composant : `VCALENDAR`, `VEVENT`, `VALARM`…
#[derive(Debug, Clone)]
pub struct Component {
    pub(super) kind: ComponentKind,
    pub(super) entries: Vec<Entry>,
    pub(super) children: Vec<ComponentId>,
    pub(super) begin: LineId,
    pub(super) end: LineId,
}

/// Propriété : nom, paramètres, valeurs. `Debug` n'écrit ni paramètre ni valeur.
#[derive(Clone)]
pub struct Entry {
    pub(super) name: Property,
    pub(super) params: Vec<Param>,
    pub(super) values: Vec<Value>,
    pub(super) line: Option<LineId>,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("name", &self.name)
            .field("params", &self.params.len())
            .field("values", &self.values)
            .finish()
    }
}

/// Même nom, mêmes paramètres, mêmes valeurs ; la position ne compte pas.
impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.params == other.params && self.values == other.values
    }
}

impl Calendar {
    /// Texte reçu, à l'octet près.
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// `VCALENDAR` du texte, dans l'ordre : un seul pour un objet, plusieurs pour certains
    /// imports.
    pub fn roots(&self) -> &[ComponentId] {
        &self.roots
    }

    /// Composant d'identifiant `id`.
    pub fn component(&self, id: ComponentId) -> Option<&Component> {
        self.components.get(usize::try_from(id.0).ok()?)
    }

    /// Composants enfants de `id`, dans l'ordre du texte.
    pub fn children(&self, id: ComponentId) -> impl Iterator<Item = (ComponentId, &Component)> {
        self.component(id)
            .map(|component| component.children.as_slice())
            .unwrap_or_default()
            .iter()
            .filter_map(|&child| Some((child, self.component(child)?)))
    }

    /// Composants directement sous un `VCALENDAR`, dans l'ordre du texte.
    pub fn top_level(&self) -> impl Iterator<Item = (ComponentId, &Component)> {
        self.roots.iter().flat_map(|&root| self.children(root))
    }

    /// `id` et tous ses descendants.
    pub(crate) fn subtree(&self, id: ComponentId) -> impl Iterator<Item = &Component> {
        let mut pending = vec![id];
        std::iter::from_fn(move || {
            let component = self.component(pending.pop()?)?;
            pending.extend_from_slice(&component.children);
            Some(component)
        })
    }

    /// Octets reçus d'un composant, de son `BEGIN` à son `END`.
    pub(crate) fn raw(&self, component: &Component) -> &str {
        self.source
            .raw_lines(component.begin, component.end)
            .unwrap_or_default()
    }
}

impl Component {
    /// Sorte du composant.
    pub fn kind(&self) -> &ComponentKind {
        &self.kind
    }

    /// Propriétés, dans l'ordre du texte.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Première propriété de ce nom.
    pub fn entry(&self, name: &Property) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.name == *name)
    }

    /// Propriétés de ce nom.
    pub fn entries_named<'c>(&'c self, name: &'c Property) -> impl Iterator<Item = &'c Entry> {
        self.entries.iter().filter(move |entry| entry.name == *name)
    }

    /// Ligne `BEGIN` : une propriété ajoutée après elle est dans le composant.
    pub fn begin(&self) -> LineId {
        self.begin
    }

    /// Ligne `END`.
    pub(crate) fn end(&self) -> LineId {
        self.end
    }

    /// Édition qui retire le composant entier, enfants compris.
    pub fn removal(&self) -> Edit {
        Edit::remove_lines(self.begin, self.end)
    }

    /// Texte de la première propriété de ce nom.
    pub fn text(&self, name: &Property) -> Option<&str> {
        self.entry(name)?.text()
    }
}

impl Entry {
    /// Propriété nouvelle, pour une écriture ou une édition. `VALUE` est ajouté si le type de la
    /// valeur n'est pas celui que la propriété suppose, `ENCODING` pour un contenu binaire.
    pub fn new(name: Property, value: Value) -> Self {
        let default = match name.default_type() {
            ValueType::CalAddress => ValueType::Uri,
            other => other,
        };
        let mut params = Vec::new();
        if let Some(kind) = value.value_type().filter(|kind| *kind != default) {
            params.push(Param::new("VALUE", kind.as_str()));
            if kind == ValueType::Binary {
                params.push(Param::new("ENCODING", "BASE64"));
            }
        }
        Self {
            name,
            params,
            values: vec![value],
            line: None,
        }
    }

    /// Propriété sans aucun paramètre, quel que soit le type de sa valeur.
    pub(crate) fn raw(name: Property, value: Value) -> Self {
        Self {
            name,
            params: Vec::new(),
            values: vec![value],
            line: None,
        }
    }

    /// La même sans les valeurs de ces rangs ; `None` s'il n'en reste pas.
    pub(crate) fn without_values(&self, ranks: &[usize]) -> Option<Self> {
        let mut rest = self.clone().detached();
        let mut rank = 0;
        rest.values.retain(|_| {
            rank += 1;
            !ranks.contains(&(rank - 1))
        });
        (!rest.values.is_empty()).then_some(rest)
    }

    /// Donne un paramètre ; remplace celui de même nom.
    pub fn with_param(mut self, param: Param) -> Self {
        self.params.retain(|other| !other.is(param.name()));
        self.params.push(param);
        self
    }

    /// Retire un paramètre, sans casse.
    pub(crate) fn without_param(mut self, name: &str) -> Self {
        self.params.retain(|param| !param.is(name));
        self
    }

    /// La même, sans sa ligne d'origine : elle s'écrit telle qu'elle est maintenant.
    pub(crate) fn detached(mut self) -> Self {
        self.line = None;
        self
    }

    /// Ajoute une valeur, du même type que la première, à une propriété qui en porte plusieurs.
    pub fn with_value(mut self, value: Value) -> Self {
        self.values.push(value);
        self
    }

    /// Nom de la propriété.
    pub fn name(&self) -> &Property {
        &self.name
    }

    /// Paramètres, dans l'ordre du texte.
    pub fn params(&self) -> &[Param] {
        &self.params
    }

    /// Première valeur du premier paramètre de ce nom, sans casse.
    pub fn param(&self, name: &str) -> Option<&str> {
        let param = self.params.iter().find(|param| param.is(name))?;
        param.values().first().map(String::as_str)
    }

    /// Valeurs ; il y en a toujours une au moins.
    pub fn values(&self) -> &[Value] {
        &self.values
    }

    /// Ligne du texte reçu ; `None` pour une propriété créée.
    pub fn line(&self) -> Option<LineId> {
        self.line
    }

    /// Première valeur, si c'est un texte.
    pub fn text(&self) -> Option<&str> {
        match self.values.first() {
            Some(Value::Text(text)) => Some(text),
            _ => None,
        }
    }
}
