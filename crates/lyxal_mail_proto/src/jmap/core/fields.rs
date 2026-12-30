// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture typée des arguments d'une méthode et des propriétés d'un objet.
//!
//! [`Fields`] réunit tous les noms en cause au lieu de s'arrêter au premier : une erreur
//! `invalidProperties` doit les citer tous (RFC 8620 §5.3). Un nom que personne n'a lu est une
//! erreur aussi : une faute de frappe du logiciel ne passe pas inaperçue.

use std::fmt;

use serde_json::{Map, Value};

use super::error::{MethodError, SetError};
use super::types::{Date, Id, IdRef, UtcDate, MAX_SAFE_INTEGER};

/// Valeur lue d'un JSON ; `None` si le type ou la valeur ne convient pas.
pub trait FromJson: Sized {
    /// Lit la valeur.
    fn from_json(value: Value) -> Option<Self>;
}

impl FromJson for Value {
    fn from_json(value: Value) -> Option<Self> {
        Some(value)
    }
}

impl FromJson for bool {
    fn from_json(value: Value) -> Option<Self> {
        value.as_bool()
    }
}

impl FromJson for String {
    fn from_json(value: Value) -> Option<Self> {
        match value {
            Value::String(text) => Some(text),
            _ => None,
        }
    }
}

impl FromJson for i64 {
    /// `Int` : de −2^53 + 1 à 2^53 − 1. `1.0` vaut `1` : JSON n'a qu'une sorte de nombre.
    fn from_json(value: Value) -> Option<Self> {
        let number = match value.as_i64() {
            Some(number) => number,
            None => {
                let number = value.as_f64()?;
                if number.fract() != 0.0 || number.abs() > MAX_SAFE_INTEGER as f64 {
                    return None;
                }
                number as i64
            }
        };
        (number.unsigned_abs() <= MAX_SAFE_INTEGER).then_some(number)
    }
}

impl FromJson for u64 {
    /// `UnsignedInt` : de 0 à 2^53 − 1.
    fn from_json(value: Value) -> Option<Self> {
        i64::from_json(value).and_then(|number| u64::try_from(number).ok())
    }
}

impl FromJson for Id {
    fn from_json(value: Value) -> Option<Self> {
        String::from_json(value).and_then(Id::new)
    }
}

impl FromJson for IdRef {
    fn from_json(value: Value) -> Option<Self> {
        IdRef::new(value.as_str()?)
    }
}

impl FromJson for Date {
    fn from_json(value: Value) -> Option<Self> {
        Date::parse(value.as_str()?)
    }
}

impl FromJson for UtcDate {
    fn from_json(value: Value) -> Option<Self> {
        UtcDate::parse(value.as_str()?)
    }
}

impl FromJson for Map<String, Value> {
    fn from_json(value: Value) -> Option<Self> {
        match value {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }
}

impl FromJson for Fields {
    fn from_json(value: Value) -> Option<Self> {
        Map::from_json(value).map(Fields::new)
    }
}

impl<T: FromJson> FromJson for Vec<T> {
    fn from_json(value: Value) -> Option<Self> {
        match value {
            Value::Array(items) => items.into_iter().map(T::from_json).collect(),
            _ => None,
        }
    }
}

/// Ensemble écrit en objet dont chaque valeur est `true` (`Id[Boolean]`, `String[Boolean]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrueSet(pub Vec<String>);

impl FromJson for TrueSet {
    fn from_json(value: Value) -> Option<Self> {
        Map::from_json(value)?
            .into_iter()
            .map(|(member, value)| (value == Value::Bool(true)).then_some(member))
            .collect::<Option<_>>()
            .map(Self)
    }
}

/// Membres d'un objet JSON, retirés un à un.
pub struct Fields {
    values: Map<String, Value>,
    invalid: Vec<String>,
}

impl fmt::Debug for Fields {
    /// Les noms seulement, jamais les valeurs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fields")
            .field("values", &self.values.len())
            .field("invalid", &self.invalid.len())
            .finish()
    }
}

impl Fields {
    /// Membres à lire.
    pub fn new(values: Map<String, Value>) -> Self {
        Self {
            values,
            invalid: Vec::new(),
        }
    }

    /// Valeur facultative qui n'admet pas `null` : `None` si elle est absente ou fausse, la
    /// seconde étant notée.
    pub fn value<T: FromJson>(&mut self, name: &str) -> Option<T> {
        let value = self.values.remove(name)?;
        let read = T::from_json(value);
        if read.is_none() {
            self.reject(name);
        }
        read
    }

    /// Valeur facultative qui admet `null`, lu comme une absence.
    pub fn nullable<T: FromJson>(&mut self, name: &str) -> Option<T> {
        self.change(name).flatten()
    }

    /// Valeur dont `null` se distingue de l'absence : `None` si le membre est absent (propriété
    /// inchangée), `Some(None)` pour `null` (valeur par défaut).
    pub fn change<T: FromJson>(&mut self, name: &str) -> Option<Option<T>> {
        if self.values.get(name).is_some_and(Value::is_null) {
            self.values.remove(name);
            return Some(None);
        }
        self.value(name).map(Some)
    }

    /// Valeur obligatoire.
    pub fn required<T: FromJson>(&mut self, name: &str) -> Option<T> {
        if !self.values.contains_key(name) {
            self.reject(name);
        }
        self.value(name)
    }

    /// Note un nom comme faux.
    pub fn reject(&mut self, name: impl Into<String>) {
        self.invalid.push(name.into());
    }

    /// Vrai si un nom a été noté comme faux.
    pub fn has_invalid(&self) -> bool {
        !self.invalid.is_empty()
    }

    /// Retire et rend les membres pas encore lus.
    pub fn take_rest(&mut self) -> Map<String, Value> {
        std::mem::take(&mut self.values)
    }

    /// Rend `value` si tous les arguments sont justes et connus.
    ///
    /// # Errors
    ///
    /// `invalidArguments` et les noms en cause.
    pub fn arguments<T>(self, value: Option<T>) -> Result<T, MethodError> {
        match value {
            Some(value) if self.invalid.is_empty() && self.values.is_empty() => Ok(value),
            _ => Err(MethodError::invalid_arguments(
                self.invalid
                    .iter()
                    .chain(self.values.keys())
                    .map(String::as_str),
            )),
        }
    }

    /// Rend `value` si toutes les propriétés sont justes et connues.
    ///
    /// # Errors
    ///
    /// `invalidProperties` et les noms en cause.
    pub fn object<T>(self, value: Option<T>) -> Result<T, SetError> {
        match value {
            Some(value) if self.invalid.is_empty() && self.values.is_empty() => Ok(value),
            _ => Err(SetError::invalid_properties(
                self.invalid
                    .into_iter()
                    .chain(self.values.into_iter().map(|(name, _)| name)),
            )),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    #[test]
    fn lit_les_entiers_exacts_seulement() {
        assert_eq!(
            u64::from_json(json!(9_007_199_254_740_991u64)),
            Some(MAX_SAFE_INTEGER)
        );
        assert_eq!(u64::from_json(json!(9_007_199_254_740_992u64)), None);
        assert_eq!(u64::from_json(json!(-1)), None);
        assert_eq!(i64::from_json(json!(-1)), Some(-1));
        assert_eq!(i64::from_json(json!(2.0)), Some(2));
        assert_eq!(i64::from_json(json!(2.5)), None);
        assert_eq!(i64::from_json(json!(1e300)), None);
        assert_eq!(i64::from_json(json!("2")), None);
    }

    #[test]
    fn distingue_l_absence_du_nul() {
        let mut f = fields(json!({"a": null, "b": 1, "c": null}));
        assert_eq!(f.change::<u64>("a"), Some(None));
        assert_eq!(f.change::<u64>("b"), Some(Some(1)));
        assert_eq!(f.change::<u64>("z"), None);
        assert_eq!(f.value::<u64>("c"), None);
        let error = f.object(Some(())).unwrap_err();
        assert_eq!(error.detail("properties"), Some(&json!(["c"])));
    }

    #[test]
    fn reunit_les_noms_faux_absents_et_inconnus() {
        let mut f = fields(json!({"a": "x", "inconnu": 1}));
        assert_eq!(f.value::<bool>("a"), None);
        assert_eq!(f.required::<Id>("b"), None);
        let error = f.arguments(Some(())).unwrap_err();
        assert_eq!(
            error.description.as_deref(),
            Some("Invalid arguments: a, b, inconnu")
        );
    }

    #[test]
    fn lit_un_ensemble_de_vrais() {
        assert_eq!(
            TrueSet::from_json(json!({"a": true, "b": true})),
            Some(TrueSet(vec!["a".into(), "b".into()]))
        );
        assert_eq!(TrueSet::from_json(json!({"a": false})), None);
    }

    #[test]
    fn ne_trace_aucune_valeur() {
        assert!(!format!("{:?}", fields(json!({"secret": "motdepasse"}))).contains("motdepasse"));
    }
}
