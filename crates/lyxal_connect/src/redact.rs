//! Secrets retirés de la réponse d'une opération (`output.redact`, lot F4).
//!
//! Un secret (mot de passe, clé, jeton d'accès, code d'accès, adresse signée) ne passe jamais par
//! une opération déclarée. Quand il est accessoire dans une réponse utile, l'opération nomme les
//! propriétés à retirer :
//!
//! ```json
//! { "output": { "redact": ["temp_clone_token", "/config/secret", "/users/*/code"] } }
//! ```
//!
//! * un **nom** retire la propriété à toute profondeur (réponses récursives comprises) ;
//! * un **pointeur** (`/…`, relatif au corps entier de la réponse, `~0` et `~1` de la RFC 6901) la
//!   retire à cet endroit seulement, `*` valant pour chaque élément d'un tableau ou chaque valeur
//!   d'un objet ; son dernier segment est une propriété ;
//! * `/**/…` retire le chemin qui suit à toute profondeur (`/**/file/url` : l'adresse signée d'un
//!   fichier où qu'il soit, sans toucher aux autres `url`).
//!
//! Le retrait est fait par [`crate::client`] sur la réponse décodée, avant toute fonction
//! SurrealQL (déclarée ou propre), pour toutes les pages et tous les statuts : le secret n'entre
//! ni dans la base, ni dans une boîte d'arrivée, ni dans une erreur. La propriété disparaît
//! entièrement (aucune valeur masquée). Un corps que l'on ne sait pas lire en JSON n'est jamais
//! remis tel quel quand un retrait est déclaré ([`Redaction::is_empty`]).
//!
//! Contrôle de la forme par `ConnectorPackage::check` : [`problems`].

use std::collections::HashSet;

use serde_json::Value;

use crate::package::format::Operation;

/// Entrées de `output.redact` au plus.
pub const MAX_ENTRIES: usize = 64;
/// Caractères d'un nom de propriété au plus.
const MAX_NAME: usize = 128;
/// Caractères d'un pointeur au plus.
const MAX_POINTER: usize = 512;

/// Texte mis à la place d'un secret répété par une réponse.
pub const HIDDEN: &str = "[REDACTED]";

/// Remplace dans toute la réponse `value` (textes et noms de propriétés, à toute profondeur)
/// chaque valeur saisie de `secrets` que le service répéterait par [`HIDDEN`].
pub fn hide(value: &mut Value, secrets: &[&str]) {
    let hidden = |text: &str| -> Option<String> {
        let mut out: Option<String> = None;
        for secret in secrets.iter().filter(|secret| !secret.is_empty()) {
            let current = out.as_deref().unwrap_or(text);
            if current.contains(secret) {
                out = Some(current.replace(secret, HIDDEN));
            }
        }
        out
    };
    match value {
        Value::String(text) => {
            if let Some(clean) = hidden(text) {
                *text = clean;
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|item| hide(item, secrets)),
        Value::Object(map) => {
            let named: Vec<(String, String)> = map
                .keys()
                .filter_map(|key| Some((key.clone(), hidden(key)?)))
                .collect();
            for (key, clean) in named {
                if let Some(item) = map.remove(&key) {
                    map.insert(clean, item);
                }
            }
            map.values_mut().for_each(|item| hide(item, secrets));
        }
        _ => {}
    }
}

/// Segment d'un pointeur de retrait.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Segment {
    /// `*` : chaque élément d'un tableau, chaque valeur d'un objet.
    Any,
    /// Propriété d'un objet.
    Name(String),
}

impl Segment {
    fn matches(&self, key: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Name(name) => name == key,
        }
    }
}

/// Propriétés à retirer d'une réponse.
#[derive(Debug, Clone, Default)]
pub struct Redaction {
    names: HashSet<String>,
    /// Chemins depuis la racine du corps.
    pointers: Vec<Vec<Segment>>,
    /// Chemins cherchés à toute profondeur (`/**/…`).
    floating: Vec<Vec<Segment>>,
}

impl Redaction {
    /// Propriétés déclarées (`output.redact`) ; erreur : première entrée mal formée.
    pub fn parse<'a>(entries: impl IntoIterator<Item = &'a str>) -> Result<Self, String> {
        let mut redaction = Self::default();
        for entry in entries {
            if let Some(path) = entry.strip_prefix("/**").filter(|p| p.starts_with('/')) {
                redaction
                    .floating
                    .push(pointer(path).ok_or_else(|| entry.to_string())?);
            } else if entry.starts_with('/') {
                redaction
                    .pointers
                    .push(pointer(entry).ok_or_else(|| entry.to_string())?);
            } else if entry.is_empty() || entry.chars().count() > MAX_NAME || entry == "*" {
                return Err(entry.to_string());
            } else {
                redaction.names.insert(entry.to_string());
            }
        }
        Ok(redaction)
    }

    /// Retrait de la déclaration d'une opération installée (`declaration.output.redact`), lu quelle
    /// que soit sa fonction de réponse. Une déclaration illisible est refusée, jamais ignorée.
    pub fn of_declaration(declaration: Option<&Value>) -> Result<Self, String> {
        match declaration.and_then(|d| d.pointer("/output/redact")) {
            None | Some(Value::Null) => Ok(Self::default()),
            Some(Value::Array(entries)) => {
                let mut names = Vec::with_capacity(entries.len());
                for entry in entries {
                    names.push(entry.as_str().ok_or("texte attendu")?);
                }
                Self::parse(names)
            }
            Some(_) => Err("liste attendue".to_string()),
        }
    }

    /// Vrai si l'opération ne retire rien.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty() && self.pointers.is_empty() && self.floating.is_empty()
    }

    /// Retire les propriétés déclarées de `value`, en un seul parcours.
    pub fn apply(&self, value: &mut Value) {
        if self.is_empty() {
            return;
        }
        let active: Vec<&[Segment]> = self.pointers.iter().map(Vec::as_slice).collect();
        self.walk(value, &active);
    }

    /// Chemins à suivre depuis une valeur : ceux en cours, et ceux cherchés à toute profondeur.
    fn starting<'a>(
        &'a self,
        active: &'a [&'a [Segment]],
    ) -> impl Iterator<Item = &'a [Segment]> + 'a {
        active
            .iter()
            .copied()
            .chain(self.floating.iter().map(Vec::as_slice))
    }

    fn walk(&self, value: &mut Value, active: &[&[Segment]]) {
        match value {
            Value::Object(map) => map.retain(|key, item| {
                if self.names.contains(key) {
                    return false;
                }
                let following: Vec<&[Segment]> = self
                    .starting(active)
                    .filter(|p| p.first().is_some_and(|segment| segment.matches(key)))
                    .map(|p| &p[1..])
                    .collect();
                if following.iter().any(|p| p.is_empty()) {
                    return false;
                }
                self.walk(item, &following);
                true
            }),
            Value::Array(items) => {
                let following: Vec<&[Segment]> = self
                    .starting(active)
                    .filter(|p| p.first() == Some(&Segment::Any))
                    .map(|p| &p[1..])
                    .collect();
                for item in items {
                    self.walk(item, &following);
                }
            }
            _ => {}
        }
    }

    /// Vrai si le retrait enlève la valeur du pointeur JSON `path` (ou un de ses parents).
    fn covers(&self, path: &str) -> bool {
        let segments: Vec<String> = path.split('/').skip(1).map(unescape).collect();
        let starts = |pointer: &[Segment], path: &[String]| {
            pointer.len() <= path.len()
                && pointer
                    .iter()
                    .zip(path)
                    .all(|(wanted, segment)| wanted.matches(segment))
        };
        segments.iter().any(|segment| self.names.contains(segment))
            || self.pointers.iter().any(|p| starts(p, &segments))
            || self
                .floating
                .iter()
                .any(|p| (0..segments.len()).any(|at| starts(p, &segments[at..])))
    }
}

fn unescape(segment: &str) -> String {
    segment.replace("~1", "/").replace("~0", "~")
}

/// Segments d'un pointeur de retrait : aucun segment vide ni indice (`*` pour un tableau), dernier
/// segment nommé, `~` suivi de `0` ou `1` seulement.
fn pointer(text: &str) -> Option<Vec<Segment>> {
    if text.len() > MAX_POINTER || text.contains("**") {
        return None;
    }
    let mut segments = Vec::new();
    for raw in text.split('/').skip(1) {
        let escapes = raw.match_indices('~');
        let escaped = |at: usize| matches!(raw.as_bytes().get(at + 1), Some(b'0' | b'1'));
        if raw.is_empty()
            || raw.bytes().all(|b| b.is_ascii_digit())
            || !escapes.clone().all(|(at, _)| escaped(at))
        {
            return None;
        }
        segments.push(match raw {
            "*" => Segment::Any,
            name => Segment::Name(unescape(name)),
        });
    }
    matches!(segments.last(), Some(Segment::Name(_))).then_some(segments)
}

/// Champs du corps que `fn::connect_declared_failure` lit pour un style d'erreur, en plus des
/// pointeurs déclarés.
fn error_paths(style: &str) -> &'static [&'static str] {
    match style {
        "stripe" => &["/error/code", "/error/type", "/error/param"],
        "google" => &[
            "/error/status",
            "/error/errors/0/reason",
            "/error/details/0/reason",
        ],
        "graph" => &["/error/code"],
        "slack_ok" => &["/ok", "/error"],
        "graphql_errors" => &["/errors/0/extensions/code", "/extensions/cost"],
        "github" => &["/errors/0/code", "/errors/0/field"],
        "meta" => &["/error/code"],
        "hubspot" => &["/category"],
        _ => &[],
    }
}

/// Problèmes du retrait déclaré par une opération : 1 à [`MAX_ENTRIES`] entrées distinctes et bien
/// formées, dont aucune n'enlève un champ que la sortie, la pagination ou la lecture d'erreur
/// déclarées lisent.
pub fn problems(op: &Operation) -> Vec<String> {
    let Some(entries) = op.output.as_ref().and_then(|output| output.redact.as_ref()) else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    if entries.is_empty() || entries.len() > MAX_ENTRIES {
        problems.push(format!("output.redact : 1 à {MAX_ENTRIES} entrées"));
    }
    if entries
        .iter()
        .enumerate()
        .any(|(at, entry)| entries[..at].contains(entry))
    {
        problems.push("output.redact : entrée répétée".to_string());
    }
    let redaction = match Redaction::parse(entries.iter().map(String::as_str)) {
        Ok(redaction) => redaction,
        Err(entry) => {
            problems.push(format!(
                "output.redact : nom de propriété ou pointeur /… (« * » pour chaque élément, « /**/… » à toute profondeur, dernier segment nommé, aucun indice) attendu : {entry}"
            ));
            return problems;
        }
    };
    let mut read: Vec<(&str, String)> = Vec::new();
    let mut reads = |field: &'static str, path: Option<&String>| {
        if let Some(path) = path {
            read.push((field, path.clone()));
        }
    };
    reads(
        "output.pointer",
        op.output
            .as_ref()
            .and_then(|output| output.pointer.as_ref()),
    );
    for path in op
        .output
        .as_ref()
        .and_then(|output| output.keep.as_ref())
        .into_iter()
        .flat_map(|keep| keep.values())
    {
        reads("output.keep", Some(path));
    }
    if let Some(pagination) = &op.pagination {
        reads("pagination.next", pagination.next.as_ref());
        reads("pagination.has_more", pagination.has_more.as_ref());
        reads("pagination.items", pagination.items.as_ref());
        reads("pagination.total", pagination.total.as_ref());
    }
    if let Some(errors) = &op.errors {
        reads("errors.code", errors.code.as_ref());
        reads("errors.partial", errors.partial.as_ref());
        reads(
            "errors.user_errors",
            errors
                .user_errors
                .as_ref()
                .map(|path| format!("{path}/0/code"))
                .as_ref(),
        );
        reads(
            "errors.rejection",
            errors
                .rejection
                .as_ref()
                .map(|rejection| format!("{}/__typename", rejection.pointer))
                .as_ref(),
        );
        for path in error_paths(&errors.style) {
            read.push(("errors.style", (*path).to_string()));
        }
    }
    for (field, path) in read {
        if redaction.covers(&path) {
            problems.push(format!("output.redact : retire {path}, lu par {field}"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn repeated_secrets_are_hidden_everywhere() {
        let mut value = json!({
            "status": 400,
            "body": { "Message": "jeton secret-exemple refusé", "secret-exemple": ["autre", 3] }
        });
        hide(&mut value, &["secret-exemple", ""]);
        assert_eq!(
            value,
            json!({
                "status": 400,
                "body": { "Message": "jeton [REDACTED] refusé", "[REDACTED]": ["autre", 3] }
            })
        );
    }

    fn redacted(entries: &[&str], mut value: Value) -> Value {
        Redaction::parse(entries.iter().copied())
            .expect("entrées")
            .apply(&mut value);
        value
    }

    #[test]
    fn names_are_removed_at_any_depth_and_pointers_at_their_place() {
        let value = json!({
            "token": "jeton-exemple",
            "items": [{ "id": 1, "token": "jeton-exemple", "child": { "token": ["jeton-exemple"], "id": 2 } }],
            "config": { "secret": "jeton-exemple", "a/b": "jeton-exemple", "id": 3 },
            "secret": "gardé"
        });
        assert_eq!(
            redacted(&["token", "/config/secret", "/config/a~1b"], value.clone()),
            json!({ "items": [{ "id": 1, "child": { "id": 2 } }], "config": { "id": 3 }, "secret": "gardé" })
        );
        // `*` : chaque élément d'un tableau ou chaque valeur d'un objet, à ce niveau seulement
        assert_eq!(
            redacted(&["/*/id"], json!([{ "id": 1, "n": { "id": 2 } }, 4])),
            json!([{ "n": { "id": 2 } }, 4])
        );
        assert_eq!(
            redacted(
                &["/users/*/code", "/users/*/*/pin"],
                json!({ "users": { "a": { "code": 1, "b": { "pin": 2, "id": 3 } } }, "code": 4 })
            ),
            json!({ "users": { "a": { "b": { "id": 3 } } }, "code": 4 })
        );
        // `/**/…` : le chemin à toute profondeur, y compris à la racine et sous lui-même
        assert_eq!(
            redacted(
                &["/**/file/url", "/**/files/*/href"],
                json!({ "file": { "url": 1, "n": { "file": { "url": 2, "file": { "url": 3, "id": 4 } } } }, "url": 5,
                    "l": [{ "files": { "a": { "href": 6, "id": 7 } } }, { "files": [{ "href": 8 }] }] })
            ),
            json!({ "file": { "n": { "file": { "file": { "id": 4 } } } }, "url": 5,
                "l": [{ "files": { "a": { "id": 7 } } }, { "files": [{}] }] })
        );
        // Rien de déclaré, rien de touché ; valeur simple inchangée
        assert_eq!(redacted(&[], value.clone()), value);
        assert_eq!(redacted(&["token"], json!("texte")), json!("texte"));
    }

    #[test]
    fn malformed_entries_are_refused() {
        for entry in [
            "", "*", "/", "/a/", "//a", "/a/*", "/a/0/b", "/a~2", "/a~", "/**", "/**/", "/**/*",
            "/a/**/b",
        ] {
            assert!(Redaction::parse([entry]).is_err(), "{entry}");
        }
        assert!(Redaction::parse([format!("/{}", "a".repeat(600)).as_str()]).is_err());
        assert!(Redaction::parse(["a".repeat(129).as_str()]).is_err());
        for refused in [
            json!("token"),
            json!([1]),
            json!({ "a": 1 }),
            json!(["/a/*"]),
        ] {
            let declaration = json!({ "output": { "redact": refused } });
            assert!(Redaction::of_declaration(Some(&declaration)).is_err());
        }
        assert!(Redaction::of_declaration(None).expect("absent").is_empty());
        assert!(Redaction::of_declaration(Some(&json!({ "output": null })))
            .expect("absent")
            .is_empty());
    }

    #[test]
    fn covered_paths() {
        let redaction =
            Redaction::parse(["token", "/data/*/next", "/**/file/url"]).expect("entrées");
        for path in [
            "/token",
            "/a/0/token/b",
            "/data/0/next",
            "/data/x/next/y",
            "/file/url",
            "/a/0/file/url",
        ] {
            assert!(redaction.covers(path), "{path}");
        }
        for path in [
            "", "/data", "/data/0", "/next", "/tokens", "/url", "/a/file",
        ] {
            assert!(!redaction.covers(path), "{path}");
        }
    }
}
