// SPDX-License-Identifier: AGPL-3.0-only

//! Modèle d'une carte lue (écrit pour Lyxal) : propriétés dans l'ordre du texte, position de
//! chacune, texte reçu.

use super::{
    names::{Dialect, Property},
    value::Value,
};
use crate::text::{is_token, is_writable, LineId, Param, Source};
use std::fmt;

/// Version écrite par Lyxal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VcardVersion {
    /// vCard 3.0 (RFC 2426), celle des téléphones.
    V3,
    /// vCard 4.0 (RFC 6350).
    V4,
}

impl VcardVersion {
    pub(super) fn dialect(self) -> Dialect {
        match self {
            Self::V3 => Dialect::V3,
            Self::V4 => Dialect::V4,
        }
    }

    /// `LABEL` devient une propriété en 3.0, où sa valeur est un texte.
    pub(crate) fn can_write(self, param: &Param) -> bool {
        let is_text = self == Self::V3 && param.is("LABEL");
        let dialect = if is_text { Dialect::V4 } else { self.dialect() };
        is_writable(param, super::parse::caret(dialect))
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::V3 => "3.0",
            Self::V4 => "4.0",
        }
    }
}

/// Carte lue et son texte reçu.
#[derive(Debug, Clone)]
pub struct Vcard {
    pub(super) dialect: Dialect,
    pub(super) entries: Vec<Entry>,
    pub(super) source: Source,
    pub(super) begin: LineId,
}

/// Propriété : groupe, nom, paramètres, valeur. `Debug` n'écrit ni groupe, ni paramètre, ni
/// valeur.
#[derive(Clone)]
pub struct Entry {
    pub(super) group: Option<String>,
    pub(super) name: Property,
    pub(super) params: Vec<Param>,
    pub(super) value: Value,
    pub(super) lines: Option<(LineId, LineId)>,
    /// La ligne suivante, si elle changeait, serait lue comme la suite de la valeur.
    pub(super) is_open: bool,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("name", &self.name)
            .field("params", &self.params.len())
            .field("value", &self.value)
            .finish()
    }
}

/// Même groupe, même nom, mêmes paramètres, même valeur ; la position ne compte pas.
impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.group == other.group
            && self.name == other.name
            && self.params == other.params
            && self.value == other.value
    }
}

impl Vcard {
    /// Version de la carte ; `None` pour la 2.1, que Lyxal n'écrit pas. Une version absente ou
    /// inconnue est lue comme la 3.0.
    pub fn version(&self) -> Option<VcardVersion> {
        match self.dialect {
            Dialect::Legacy => None,
            Dialect::V3 => Some(VcardVersion::V3),
            Dialect::V4 => Some(VcardVersion::V4),
        }
    }

    /// Aucune ligne ne peut y être éditée seule : carte 2.1, ou valeur qui continue, ou pourrait
    /// continuer, sur des lignes non repliées.
    pub(crate) fn needs_rewriting(&self) -> bool {
        let plain = |entry: &Entry| {
            let lines = entry.lines;
            !entry.is_open && lines.is_none_or(|(first, last)| first == last)
        };
        self.dialect == Dialect::Legacy || !self.entries.iter().all(plain)
    }

    /// Un nom ou un paramètre contient un caractère de contrôle : sans lui, il peut prendre un sens
    /// (`ENC<NUL>ODING`) qui change la lecture des lignes suivantes.
    pub(crate) fn has_hidden_names(&self) -> bool {
        // `^n` d'un paramètre a déjà été lu comme un saut de ligne.
        let is_hidden = |c: char| c.is_ascii_control() && !matches!(c, '\t' | '\n');
        let hidden = |text: &str| text.contains(is_hidden);
        self.entries.iter().any(|entry| {
            let mut params = entry.params.iter();
            hidden(entry.name.as_str())
                || entry.group.as_deref().is_some_and(hidden)
                || params.any(|one| hidden(one.name()) || one.values().iter().any(|v| hidden(v)))
        })
    }

    /// Texte reçu, à l'octet près. Dans un fichier de plusieurs cartes, chacune a le sien, de son
    /// `BEGIN` à son `END`.
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// Ligne `BEGIN` : une propriété ajoutée après elle est dans la carte.
    pub fn begin(&self) -> LineId {
        self.begin
    }

    /// Propriétés, dans l'ordre du texte, `VERSION` comprise.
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

    /// Libellé donné par Apple aux propriétés d'un groupe (`item1.X-ABLabel`), tel qu'écrit. Les
    /// libellés d'Apple ont la forme `_$!<Anniversary>!$_`.
    pub fn label(&self, entry: &Entry) -> Option<&str> {
        let group = entry.group.as_deref()?;
        self.entries_named(&Property::XAbLabel)
            .find(|label| label.is_in_group(group))?
            .text()
    }
}

impl Entry {
    /// Propriété nouvelle, pour une écriture ou une édition.
    pub fn new(name: Property, value: Value) -> Self {
        Self {
            group: None,
            name,
            params: Vec::new(),
            value,
            lines: None,
            is_open: false,
        }
    }

    /// Donne un paramètre ; remplace celui de même nom.
    pub fn with_param(mut self, param: Param) -> Self {
        self.params.retain(|other| !other.is(param.name()));
        self.params.push(param);
        self
    }

    /// Met la propriété dans un groupe.
    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Groupe (`item1` dans `item1.TEL`), tel qu'écrit.
    pub fn group(&self) -> Option<&str> {
        self.group.as_deref()
    }

    /// Compare le groupe, sans casse (RFC 6350 §3.3).
    pub(super) fn is_in_group(&self, group: &str) -> bool {
        self.group
            .as_deref()
            .is_some_and(|own| own.eq_ignore_ascii_case(group))
    }

    /// Nom de la propriété.
    pub fn name(&self) -> &Property {
        &self.name
    }

    /// Paramètres, dans l'ordre du texte. Ceux que la 2.1 écrit sans nom sont dans `TYPE`,
    /// `ENCODING` ou `VALUE`.
    pub fn params(&self) -> &[Param] {
        &self.params
    }

    /// Première valeur du premier paramètre de ce nom, sans casse.
    pub fn param(&self, name: &str) -> Option<&str> {
        let param = self.params.iter().find(|param| param.is(name))?;
        param.values().first().map(String::as_str)
    }

    /// Valeurs de tous les paramètres `TYPE`.
    pub fn types(&self) -> impl Iterator<Item = &str> {
        self.params
            .iter()
            .filter(|param| param.is("TYPE"))
            .flat_map(|param| param.values().iter().map(String::as_str))
    }

    /// Propriété préférée : `PREF=1` ou `TYPE=PREF`.
    pub fn is_preferred(&self) -> bool {
        self.param("PREF") == Some("1")
            || self.types().any(|kind| kind.eq_ignore_ascii_case("PREF"))
    }

    /// Valeur.
    pub fn value(&self) -> &Value {
        &self.value
    }

    /// Texte de la valeur, sans espace autour ; `None` s'il est vide ou si elle n'en est pas un.
    pub(super) fn text(&self) -> Option<&str> {
        let text = self.value.as_str()?.trim();
        (!text.is_empty()).then_some(text)
    }

    /// Première et dernière ligne dans le texte reçu.
    pub(crate) fn lines(&self) -> Option<(LineId, LineId)> {
        self.lines
    }

    /// Remplace la valeur ; `VALUE` est recalculé à l'écriture.
    pub(crate) fn set_value(&mut self, value: Value) {
        self.params.retain(|param| !param.is("VALUE"));
        self.value = value;
    }

    /// Retire un groupe dont le nom est contraire à la norme : le texte ne sait pas le réécrire.
    pub(crate) fn remove_invalid_group(&mut self) {
        self.group = self.group.take().filter(|group| is_token(group));
    }

    /// Retire les paramètres que le texte ne sait pas réécrire.
    pub(crate) fn remove_invalid_params(&mut self, version: VcardVersion) {
        self.params.retain(|param| version.can_write(param));
    }

    /// Retire un paramètre, sans casse.
    pub(crate) fn remove_param(&mut self, name: &str) {
        self.params.retain(|param| !param.is(name));
    }

    /// Première ligne dans le texte reçu ; `None` pour une propriété créée.
    pub fn line(&self) -> Option<LineId> {
        self.lines.map(|(first, _)| first)
    }
}
