// SPDX-License-Identifier: AGPL-3.0-only

//! `PatchObject` (RFC 8620 §5.3) : modification partielle d'un objet, écrite en pointeurs JSON
//! sans leur `/` de tête.

use std::fmt;

use serde_json::{Map, Value};

use super::error::SetError;
use super::pointer::Pointer;

/// Modification contrôlée : aucun pointeur mal formé, aucun n'est le début d'un autre.
#[derive(Clone, PartialEq)]
pub struct PatchObject {
    /// Trié par pointeur.
    changes: Vec<(Pointer, Value)>,
}

impl fmt::Debug for PatchObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PatchObject")
            .field("changes", &self.changes.len())
            .finish_non_exhaustive()
    }
}

fn invalid(description: &str) -> SetError {
    SetError::new(SetError::INVALID_PATCH).describe(description)
}

impl PatchObject {
    /// Lit une modification.
    ///
    /// # Errors
    ///
    /// `invalidPatch` pour un pointeur mal formé, répété, ou qui est le début d'un autre.
    pub fn parse(members: Map<String, Value>) -> Result<Self, SetError> {
        let mut changes = members
            .into_iter()
            .map(|(path, value)| Some((Pointer::parse(&format!("/{path}"))?, value)))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| invalid("A path is not a valid JSON pointer."))?;
        changes.sort_by(|(left, _), (right, _)| left.cmp(right));
        // Dans l'ordre des segments, le début d'un pointeur précède aussitôt l'un de ceux qui le
        // prolongent : comparer les voisins suffit
        let overlap = changes
            .iter()
            .zip(changes.iter().skip(1))
            .any(|((shorter, _), (longer, _))| longer.tokens().starts_with(shorter.tokens()));
        if overlap {
            return Err(invalid("A path is a prefix of another one."));
        }
        Ok(Self { changes })
    }

    /// Modifications : segments du chemin (un au moins) et nouvelle valeur, `null` pour la valeur
    /// par défaut.
    pub fn iter(&self) -> impl Iterator<Item = (&[String], &Value)> {
        self.changes
            .iter()
            .map(|(path, value)| (path.tokens(), value))
    }

    /// Applique la modification à `current` et rend les seules propriétés de premier niveau
    /// changées, `null` pour une propriété ramenée à sa valeur par défaut. Une valeur identique à
    /// l'actuelle ne compte pas : la RFC permet de renvoyer ainsi une propriété fixe.
    ///
    /// `current` doit porter toutes les propriétés de l'objet, comme `/get` les rend.
    ///
    /// # Errors
    ///
    /// * `invalidPatch` : chemin dans un tableau, ou dont le parent n'existe pas ;
    /// * `invalidProperties` : propriété de `fixed` (posée par le serveur, ou immuable) changée.
    pub fn changes(
        &self,
        current: &Map<String, Value>,
        fixed: &[&str],
    ) -> Result<Map<String, Value>, SetError> {
        let mut changed: Map<String, Value> = Map::new();
        for (path, value) in self.iter() {
            let Some((property, inner)) = path.split_first() else {
                return Err(invalid("A path is empty."));
            };
            let Some((last, parents)) = inner.split_last() else {
                changed.insert(property.clone(), value.clone());
                continue;
            };
            let mut target = changed
                .entry(property)
                .or_insert_with(|| current.get(property).cloned().unwrap_or(Value::Null));
            for parent in parents {
                target = target
                    .as_object_mut()
                    .and_then(|object| object.get_mut(parent))
                    .ok_or_else(|| invalid("The parent of a path does not exist."))?;
            }
            let object = target.as_object_mut().ok_or_else(|| {
                invalid("The parent of a path does not exist or is not an object.")
            })?;
            if value.is_null() {
                object.remove(last);
            } else {
                object.insert(last.clone(), value.clone());
            }
        }
        changed.retain(|property, value| current.get(property).unwrap_or(&Value::Null) != value);
        let refused: Vec<&str> = changed
            .keys()
            .map(String::as_str)
            .filter(|property| fixed.contains(property))
            .collect();
        if !refused.is_empty() {
            return Err(SetError::invalid_properties(refused));
        }
        Ok(changed)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::core::fields::FromJson;
    use serde_json::json;

    fn object(value: Value) -> Map<String, Value> {
        Map::from_json(value).unwrap()
    }

    fn patch(value: Value) -> Result<PatchObject, SetError> {
        PatchObject::parse(object(value))
    }

    fn changes(current: Value, change: Value) -> Result<Value, &'static str> {
        patch(change)
            .and_then(|patch| patch.changes(&object(current), &["id"]))
            .map(Value::Object)
            .map_err(|error| error.kind())
    }

    #[test]
    fn suit_l_exemple_de_la_rfc() {
        // RFC 8620 §5.7 : une liste de tâches et ses mots-clés
        let current = json!({
            "id": "a", "title": "Practise Piano",
            "keywords": {"music": true, "beethoven": true}, "neuralNetworkTimeEstimation": 1
        });
        assert_eq!(
            changes(
                current.clone(),
                json!({"keywords/chopin": true, "keywords/beethoven": null, "id": "a"})
            ),
            Ok(json!({"keywords": {"music": true, "chopin": true}}))
        );
        assert_eq!(
            changes(current.clone(), json!({"title": null})),
            Ok(json!({"title": null}))
        );
        assert_eq!(
            changes(current, json!({"id": "b"})),
            Err("invalidProperties")
        );
    }

    #[test]
    fn applique_les_regles_de_la_rfc() {
        let current = || json!({"list": [{"x": 1}], "map": {"in": {"x": 1}}, "a/b": {"~": 1}});
        // Ni dans un tableau, ni sous un parent absent
        for bad in [
            json!({"list/0": 1}),
            json!({"list/0/x": 1}),
            json!({"map/absent/x": 1}),
            json!({"absent/x": 1}),
            json!({"map/in/x/y": 1}),
            json!({"map/~3": 1}),
            json!({"map": {}, "map/in": 1}),
            json!({"map/in": {}, "map/in/x": 1}),
        ] {
            assert_eq!(
                changes(current(), bad.clone()),
                Err("invalidPatch"),
                "{bad}"
            );
        }
        assert_eq!(
            changes(
                current(),
                json!({"map/in/x": 2, "map/in/y": null, "a~1b/~0": 3})
            ),
            Ok(json!({"map": {"in": {"x": 2}}, "a/b": {"~": 3}}))
        );
        // Pas de conflit entre des noms qui se ressemblent sans se prolonger
        assert_eq!(
            changes(current(), json!({"map/in": 1, "map/in!": 2, "map-": 3})),
            Ok(json!({"map": {"in": 1, "in!": 2}, "map-": 3}))
        );
    }

    #[test]
    fn reste_lineaire_sur_beaucoup_de_chemins() {
        let many: Map<String, Value> = (0..50_000)
            .map(|n| (format!("map/k{n}"), json!(true)))
            .collect();
        let patch = PatchObject::parse(many).unwrap();
        let changed = patch.changes(&object(json!({"map": {}})), &[]).unwrap();
        assert_eq!(changed["map"].as_object().unwrap().len(), 50_000);
    }
}
