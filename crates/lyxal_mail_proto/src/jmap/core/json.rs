// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture de JSON sous bornes (I-JSON, RFC 7493) : taille, profondeur, nombre de valeurs, aucun
//! nom de membre répété dans un objet. La lecture s'arrête à la première borne franchie, avant
//! d'allouer la suite.

use std::cell::Cell;
use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

use super::MAX_JSON_DEPTH;

/// Bornes de lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonLimits {
    /// Taille du texte, en octets.
    pub max_bytes: usize,
    /// Profondeur : 1 pour une valeur seule, +1 dans chaque tableau ou objet.
    pub max_depth: usize,
    /// Nombre de valeurs, objets et tableaux compris.
    pub max_values: usize,
}

impl Default for JsonLimits {
    /// 10 000 000 octets, 32 niveaux, 200 000 valeurs.
    fn default() -> Self {
        Self {
            max_bytes: 10_000_000,
            max_depth: MAX_JSON_DEPTH,
            max_values: 200_000,
        }
    }
}

/// Refus d'un texte JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum JsonError {
    /// Le texte n'est pas du JSON en UTF-8.
    #[error("JSON illisible")]
    Syntax,
    /// Un objet porte deux fois le même nom.
    #[error("nom de membre répété")]
    DuplicateMember,
    /// Taille au-delà de [`JsonLimits::max_bytes`].
    #[error("texte trop long")]
    TooLarge,
    /// Profondeur au-delà de [`JsonLimits::max_depth`].
    #[error("valeur trop profonde")]
    TooDeep,
    /// Plus de valeurs que [`JsonLimits::max_values`].
    #[error("trop de valeurs")]
    TooManyValues,
}

/// Lit un texte JSON sous bornes.
///
/// # Errors
///
/// [`JsonError`] pour un texte illisible ou au-delà d'une borne.
pub fn parse_json(text: &[u8], limits: &JsonLimits) -> Result<Value, JsonError> {
    if text.len() > limits.max_bytes {
        return Err(JsonError::TooLarge);
    }
    let state = State {
        limits: *limits,
        values: Cell::new(0),
        refusal: Cell::new(None),
    };
    let mut deserializer = serde_json::Deserializer::from_slice(text);
    let value = BoundedValue {
        state: &state,
        depth: 1,
    }
    .deserialize(&mut deserializer)
    .and_then(|value| deserializer.end().map(|()| value));
    value.map_err(|_| state.refusal.get().unwrap_or(JsonError::Syntax))
}

struct State {
    limits: JsonLimits,
    values: Cell<usize>,
    refusal: Cell<Option<JsonError>>,
}

impl State {
    /// Note le refus, que `serde` ne sait pas transporter, et arrête la lecture.
    fn refuse<E: serde::de::Error>(&self, refusal: JsonError) -> E {
        self.refusal.set(Some(refusal));
        E::custom(refusal)
    }
}

#[derive(Clone, Copy)]
struct BoundedValue<'a> {
    state: &'a State,
    depth: usize,
}

impl BoundedValue<'_> {
    fn inner(self) -> Self {
        Self {
            depth: self.depth + 1,
            ..self
        }
    }
}

impl<'de> DeserializeSeed<'de> for BoundedValue<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        if self.depth > self.state.limits.max_depth {
            return Err(self.state.refuse(JsonError::TooDeep));
        }
        let values = self.state.values.get() + 1;
        self.state.values.set(values);
        if values > self.state.limits.max_values {
            return Err(self.state.refuse(JsonError::TooManyValues));
        }
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for BoundedValue<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("une valeur JSON")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Value, E> {
        Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("nombre non fini"))
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut list = Vec::new();
        while let Some(item) = items.next_element_seed(self.inner())? {
            list.push(item);
        }
        Ok(Value::Array(list))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<Value, A::Error> {
        let mut object = Map::new();
        while let Some(name) = members.next_key::<String>()? {
            let value = members.next_value_seed(self.inner())?;
            if object.insert(name, value).is_some() {
                return Err(self.state.refuse::<A::Error>(JsonError::DuplicateMember));
            }
        }
        Ok(Value::Object(object))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse(text: &str) -> Result<Value, JsonError> {
        parse_json(text.as_bytes(), &JsonLimits::default())
    }

    #[test]
    fn lit_toutes_les_sortes_de_valeurs() {
        let text = r#" {"a": [1, -2, 1.5, true, null, "é\u00e9"], "b": {}} "#;
        assert_eq!(
            parse(text).unwrap(),
            json!({"a": [1, -2, 1.5, true, null, "éé"], "b": {}})
        );
    }

    #[test]
    fn refuse_ce_qui_n_est_pas_du_json() {
        for text in [
            "",
            "{",
            "{} x",
            "[1,]",
            "nul",
            r#""\ud800""#,
            "1e999",
            "NaN",
        ] {
            assert_eq!(parse(text), Err(JsonError::Syntax), "{text}");
        }
        assert_eq!(
            parse_json(b"\"\xff\"", &JsonLimits::default()),
            Err(JsonError::Syntax)
        );
    }

    #[test]
    fn refuse_un_nom_repete_meme_ecrit_autrement() {
        assert_eq!(
            parse(r#"{"a": 1, "\u0061": 2}"#),
            Err(JsonError::DuplicateMember)
        );
    }

    #[test]
    fn s_arrete_aux_bornes() {
        let deep = |levels: usize| format!("{}1{}", "[".repeat(levels), "]".repeat(levels));
        assert!(parse(&deep(31)).is_ok());
        assert_eq!(parse(&deep(32)), Err(JsonError::TooDeep));
        assert_eq!(parse(&deep(100_000)), Err(JsonError::TooDeep));

        let limits = JsonLimits {
            max_bytes: 20,
            max_depth: 4,
            max_values: 4,
        };
        assert!(parse_json(b"[1,2,3]", &limits).is_ok());
        assert_eq!(
            parse_json(b"[1,2,3,4]", &limits),
            Err(JsonError::TooManyValues)
        );
        assert_eq!(parse_json(&[b' '; 21], &limits), Err(JsonError::TooLarge));
    }
}
