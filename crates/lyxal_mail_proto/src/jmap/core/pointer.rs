// SPDX-License-Identifier: AGPL-3.0-only

//! Pointeurs JSON (RFC 6901, avec le `*` de RFC 8620 §3.7) et références aux résultats d'appels
//! précédents (`#argument`).
//!
//! Une référence copie des données : un client pourrait enchaîner des copies de copies et faire
//! grossir la mémoire sans fin. Chaque résultat est donc borné en valeurs, en octets et en
//! profondeur, et chaque appel en nombre de références.

use serde_json::{Map, Value};

use super::error::{MethodError, MethodErrorKind};
use super::fields::{Fields, FromJson};
use super::request::Invocation;
use super::MAX_JSON_DEPTH;

/// Segments d'un pointeur au plus.
pub const MAX_POINTER_TOKENS: usize = 32;
/// Éléments de la liste rendue par une référence au plus : 5 000 identifiants.
pub const MAX_REFERENCE_ITEMS: usize = 5_000;
/// Valeurs parcourues au plus pour une référence, tableaux et objets compris.
pub const MAX_REFERENCE_VALUES: usize = 20_000;
/// Octets de texte rendus au plus par une référence.
pub const MAX_REFERENCE_BYTES: usize = 512 * 1024;
/// Références au plus dans un appel.
pub const MAX_REFERENCES_PER_CALL: usize = 8;

/// Pointeur JSON.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pointer {
    tokens: Vec<String>,
}

/// Échec d'un pointeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerError {
    /// Rien à cet endroit.
    NotFound,
    /// Résultat au-delà des bornes.
    TooLarge,
}

impl Pointer {
    /// Lit un pointeur ; `None` s'il est mal formé ou trop long. Le pointeur vide désigne toute la
    /// valeur, les autres commencent par `/`.
    pub fn parse(text: &str) -> Option<Self> {
        if text.is_empty() {
            return Some(Self { tokens: Vec::new() });
        }
        let tokens = text
            .strip_prefix('/')?
            .split('/')
            .take(MAX_POINTER_TOKENS + 1)
            .map(unescape)
            .collect::<Option<Vec<_>>>()?;
        (tokens.len() <= MAX_POINTER_TOKENS).then_some(Self { tokens })
    }

    /// Segments, échappements décodés.
    pub fn tokens(&self) -> &[String] {
        &self.tokens
    }

    /// Copie de la valeur visée. `*` appliqué à un tableau vise chacun de ses éléments ; les
    /// résultats qui sont eux-mêmes des tableaux sont mis bout à bout.
    ///
    /// # Errors
    ///
    /// [`PointerError`] si rien ne s'y trouve ou si le résultat dépasse les bornes.
    pub fn evaluate(&self, root: &Map<String, Value>) -> Result<Value, PointerError> {
        let mut budget = Budget {
            values: MAX_REFERENCE_VALUES,
            bytes: MAX_REFERENCE_BYTES,
        };
        let result = match self.tokens.split_first() {
            None => budget.copy_object(root, 1)?,
            Some((token, rest)) => {
                let value = root.get(token).ok_or(PointerError::NotFound)?;
                walk(value, rest, &mut budget)?
            }
        };
        match result.as_array() {
            Some(items) if items.len() > MAX_REFERENCE_ITEMS => Err(PointerError::TooLarge),
            _ => Ok(result),
        }
    }
}

/// Décode `~1` et `~0` ; tout autre `~` est une faute.
fn unescape(token: &str) -> Option<String> {
    let mut text = String::with_capacity(token.len());
    let mut chars = token.chars();
    while let Some(c) = chars.next() {
        text.push(match c {
            '~' => match chars.next()? {
                '0' => '~',
                '1' => '/',
                _ => return None,
            },
            c => c,
        });
    }
    Some(text)
}

/// Appels imbriqués : un au plus par segment, donc [`MAX_POINTER_TOKENS`].
fn walk(value: &Value, tokens: &[String], budget: &mut Budget) -> Result<Value, PointerError> {
    let Some((token, rest)) = tokens.split_first() else {
        return budget.copy(value, 1);
    };
    match value {
        Value::Object(object) => {
            let value = object.get(token).ok_or(PointerError::NotFound)?;
            walk(value, rest, budget)
        }
        Value::Array(items) if token == "*" => {
            let mut results = Vec::new();
            for item in items {
                // Un élément sans résultat à copier coûte aussi : `/*/*` sur des tableaux vides
                budget.spend(0)?;
                match walk(item, rest, budget)? {
                    Value::Array(list) => results.extend(list),
                    result => results.push(result),
                }
            }
            Ok(Value::Array(results))
        }
        Value::Array(items) => {
            let index = array_index(token).ok_or(PointerError::NotFound)?;
            let value = items.get(index).ok_or(PointerError::NotFound)?;
            walk(value, rest, budget)
        }
        _ => Err(PointerError::NotFound),
    }
}

/// Rang dans un tableau : décimal, sans zéro de tête.
fn array_index(token: &str) -> Option<usize> {
    let canonical = token == "0"
        || (!token.starts_with('0') && token.bytes().all(|byte| byte.is_ascii_digit()));
    canonical.then(|| token.parse().ok()).flatten()
}

struct Budget {
    values: usize,
    bytes: usize,
}

impl Budget {
    /// Compte une valeur et `bytes` octets de texte.
    fn spend(&mut self, bytes: usize) -> Result<(), PointerError> {
        self.values = self.values.checked_sub(1).ok_or(PointerError::TooLarge)?;
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or(PointerError::TooLarge)?;
        Ok(())
    }

    /// Appels imbriqués : [`MAX_JSON_DEPTH`] au plus.
    fn copy(&mut self, value: &Value, depth: usize) -> Result<Value, PointerError> {
        if depth > MAX_JSON_DEPTH {
            return Err(PointerError::TooLarge);
        }
        match value {
            Value::Array(items) => {
                self.spend(0)?;
                items
                    .iter()
                    .map(|item| self.copy(item, depth + 1))
                    .collect::<Result<_, _>>()
                    .map(Value::Array)
            }
            Value::Object(object) => self.copy_object(object, depth),
            Value::String(text) => {
                self.spend(text.len())?;
                Ok(value.clone())
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {
                self.spend(0)?;
                Ok(value.clone())
            }
        }
    }

    fn copy_object(
        &mut self,
        object: &Map<String, Value>,
        depth: usize,
    ) -> Result<Value, PointerError> {
        self.spend(0)?;
        object
            .iter()
            .map(|(name, value)| {
                self.bytes = self
                    .bytes
                    .checked_sub(name.len())
                    .ok_or(PointerError::TooLarge)?;
                Ok((name.clone(), self.copy(value, depth + 1)?))
            })
            .collect::<Result<_, _>>()
            .map(Value::Object)
    }
}

/// Remplace chaque argument `#x` par le résultat qu'il désigne parmi les réponses déjà données
/// (RFC 8620 §3.7).
///
/// # Errors
///
/// * `invalidArguments` : `x` et `#x` tous deux présents, ou référence mal formée ;
/// * `invalidResultReference` : appel absent, autre méthode, ou rien au bout du pointeur ;
/// * `requestTooLarge` : trop de références, ou résultat trop grand.
pub fn resolve_references(
    arguments: &mut Map<String, Value>,
    responses: &[Invocation],
) -> Result<(), MethodError> {
    let references: Vec<String> = arguments
        .keys()
        .filter(|name| name.starts_with('#'))
        .take(MAX_REFERENCES_PER_CALL + 1)
        .cloned()
        .collect();
    if references.len() > MAX_REFERENCES_PER_CALL {
        return Err(MethodErrorKind::RequestTooLarge.into());
    }
    for name in references {
        let target = name.trim_start_matches('#').to_owned();
        let reference = arguments.remove(&name).and_then(Fields::from_json);
        let read = reference.and_then(|mut fields| {
            let call_id: String = fields.required("resultOf")?;
            let method: String = fields.required("name")?;
            let path: String = fields.required("path")?;
            fields.arguments(Some((call_id, method, path))).ok()
        });
        // `##x` n'est ni un argument ni une référence
        let (Some((call_id, method, path)), false, false) = (
            read,
            arguments.contains_key(&target),
            name.starts_with("##"),
        ) else {
            return Err(MethodError::invalid_arguments([name.as_str()]));
        };
        let unresolved = || {
            MethodError::new(
                MethodErrorKind::InvalidResultReference,
                "The result reference did not resolve.",
            )
        };
        let response = responses
            .iter()
            .find(|response| response.call_id == call_id)
            .filter(|response| response.name == method)
            .ok_or_else(unresolved)?;
        let value = Pointer::parse(&path)
            .ok_or_else(unresolved)?
            .evaluate(&response.arguments)
            .map_err(|error| match error {
                PointerError::NotFound => unresolved(),
                PointerError::TooLarge => MethodErrorKind::RequestTooLarge.into(),
            })?;
        arguments.insert(target, value);
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn object(value: Value) -> Map<String, Value> {
        Map::from_json(value).unwrap()
    }

    fn evaluate(root: Value, pointer: &str) -> Result<Value, PointerError> {
        Pointer::parse(pointer).unwrap().evaluate(&object(root))
    }

    #[test]
    fn suit_les_exemples_de_la_rfc_6901() {
        let document = || {
            json!({
                "foo": ["bar", "baz"], "": 0, "a/b": 1, "c%d": 2, "e^f": 3, "g|h": 4,
                "i\\j": 5, "k\"l": 6, " ": 7, "m~n": 8
            })
        };
        assert_eq!(evaluate(document(), ""), Ok(document()));
        for (pointer, expected) in [
            ("/foo", json!(["bar", "baz"])),
            ("/foo/0", json!("bar")),
            ("/", json!(0)),
            ("/a~1b", json!(1)),
            ("/c%d", json!(2)),
            ("/e^f", json!(3)),
            ("/g|h", json!(4)),
            ("/i\\j", json!(5)),
            ("/k\"l", json!(6)),
            ("/ ", json!(7)),
            ("/m~0n", json!(8)),
        ] {
            assert_eq!(evaluate(document(), pointer), Ok(expected), "{pointer}");
        }
        for missing in ["/foo/2", "/foo/01", "/foo/-", "/foo/+1", "/absent", "/ /x"] {
            assert_eq!(
                evaluate(document(), missing),
                Err(PointerError::NotFound),
                "{missing}"
            );
        }
        for malformed in ["foo", "/~", "/~2", &"/a".repeat(33)] {
            assert_eq!(Pointer::parse(malformed), None, "{malformed}");
        }
    }

    #[test]
    fn etale_les_tableaux_de_l_etoile() {
        let root = || {
            json!({"list": [{"ids": ["a", "b"], "n": 1}, {"ids": ["c"], "n": 2}], "*": "clé",
                   "nested": [[["x"], ["y"]], [["z"]]]})
        };
        assert_eq!(evaluate(root(), "/list/*/n"), Ok(json!([1, 2])));
        assert_eq!(evaluate(root(), "/list/*/ids"), Ok(json!(["a", "b", "c"])));
        assert_eq!(evaluate(root(), "/list/*/ids/0"), Ok(json!(["a", "c"])));
        assert_eq!(
            evaluate(root(), "/nested/*"),
            Ok(json!([["x"], ["y"], ["z"]]))
        );
        assert_eq!(evaluate(root(), "/nested/*/*"), Ok(json!(["x", "y", "z"])));
        assert_eq!(evaluate(root(), "/*"), Ok(json!("clé")));
        assert_eq!(
            evaluate(root(), "/list/*/absent"),
            Err(PointerError::NotFound)
        );
        assert_eq!(evaluate(json!({"l": []}), "/l/*/x"), Ok(json!([])));
    }

    #[test]
    fn borne_le_resultat() {
        let ids = |count: usize| json!({"ids": vec!["a"; count]});
        assert!(evaluate(ids(5_000), "/ids").is_ok());
        assert_eq!(evaluate(ids(5_001), "/ids"), Err(PointerError::TooLarge));
        let threads = |count: usize| json!({"l": vec![ids(10); count]});
        assert!(evaluate(threads(500), "/l/*/ids").is_ok());
        assert_eq!(
            evaluate(threads(501), "/l/*/ids"),
            Err(PointerError::TooLarge)
        );
        assert_eq!(
            evaluate(json!({"x": vec![Value::Array(vec![]); 20_001]}), "/x/*/*"),
            Err(PointerError::TooLarge)
        );
        assert_eq!(
            evaluate(json!({"x": "a".repeat(MAX_REFERENCE_BYTES + 1)}), "/x"),
            Err(PointerError::TooLarge)
        );
        let deep = (0..40).fold(json!(1), |value, _| json!([value]));
        assert_eq!(
            evaluate(json!({"x": deep}), "/x"),
            Err(PointerError::TooLarge)
        );
    }

    fn responses() -> Vec<Invocation> {
        let answer = |name: &str, arguments: Value, call_id: &str| Invocation {
            name: name.into(),
            arguments: object(arguments),
            call_id: call_id.into(),
        };
        // RFC 8620 §3.7, exemple de conversation
        vec![
            answer(
                "Email/query",
                json!({"accountId": "A1", "ids": ["msg1023", "msg223", "msg110"]}),
                "t0",
            ),
            answer(
                "Email/get",
                json!({"list": [
                    {"id": "msg1023", "threadId": "trd194"},
                    {"id": "msg223", "threadId": "trd114"}
                ]}),
                "t1",
            ),
            answer(
                "Thread/get",
                json!({"list": [
                    {"id": "trd194", "emailIds": ["msg1020", "msg1021", "msg1023"]},
                    {"id": "trd114", "emailIds": ["msg201", "msg223"]}
                ]}),
                "t2",
            ),
        ]
    }

    #[test]
    fn remplace_les_references_de_la_rfc() {
        let responses = responses();
        for (result_of, name, path, expected) in [
            (
                "t0",
                "Email/query",
                "/ids",
                json!(["msg1023", "msg223", "msg110"]),
            ),
            (
                "t1",
                "Email/get",
                "/list/*/threadId",
                json!(["trd194", "trd114"]),
            ),
            (
                "t2",
                "Thread/get",
                "/list/*/emailIds",
                json!(["msg1020", "msg1021", "msg1023", "msg201", "msg223"]),
            ),
        ] {
            let mut arguments = object(json!({
                "accountId": "A1",
                "#ids": {"resultOf": result_of, "name": name, "path": path}
            }));
            resolve_references(&mut arguments, &responses).unwrap();
            assert_eq!(
                Value::Object(arguments),
                json!({"accountId": "A1", "ids": expected})
            );
        }
    }

    #[test]
    fn refuse_les_references_fausses() {
        let responses = responses();
        let kind = |arguments: Value| {
            resolve_references(&mut object(arguments), &responses)
                .unwrap_err()
                .kind
        };
        let good = json!({"resultOf": "t0", "name": "Email/query", "path": "/ids"});
        assert_eq!(
            kind(json!({"ids": [], "#ids": good})),
            MethodErrorKind::InvalidArguments
        );
        assert_eq!(
            kind(json!({"##ids": good})),
            MethodErrorKind::InvalidArguments
        );
        assert_eq!(kind(json!({"#ids": 1})), MethodErrorKind::InvalidArguments);
        assert_eq!(
            kind(json!({"#ids": {"resultOf": "t0", "path": "/ids"}})),
            MethodErrorKind::InvalidArguments
        );
        for (result_of, name, path) in [
            ("t9", "Email/query", "/ids"),
            ("t0", "Email/get", "/ids"),
            ("t0", "Email/query", "/absent"),
            ("t0", "Email/query", "ids"),
        ] {
            assert_eq!(
                kind(json!({"#ids": {"resultOf": result_of, "name": name, "path": path}})),
                MethodErrorKind::InvalidResultReference
            );
        }
        let many: Map<String, Value> = (0..9).map(|n| (format!("#a{n}"), good.clone())).collect();
        assert_eq!(kind(Value::Object(many)), MethodErrorKind::RequestTooLarge);
    }
}
