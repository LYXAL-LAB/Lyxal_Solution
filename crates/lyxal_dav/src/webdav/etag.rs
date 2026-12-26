// SPDX-License-Identifier: AGPL-3.0-only

//! Validateurs et conditions d'écriture (RFC 9110 §8.8.3, §13.1 et §13.2.2 ; écrit pour Lyxal).

use std::fmt;

/// `ETag`. `Display` l'écrit avec ses guillemets ; `Debug` n'en écrit rien.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ETag {
    tag: String,
    weak: bool,
}

impl fmt::Debug for ETag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ETag({} octets)", self.tag.len())
    }
}

impl fmt::Display for ETag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\"{}\"", if self.weak { "W/" } else { "" }, self.tag)
    }
}

impl ETag {
    /// `ETag` fort du serveur ; `None` si `tag` contient un guillemet ou un caractère de contrôle.
    pub fn strong(tag: impl Into<String>) -> Option<Self> {
        let tag = tag.into();
        (!tag.contains(|c: char| c == '"' || c.is_control())).then_some(Self { tag, weak: false })
    }

    /// Comparaison forte : même valeur, aucun des deux n'est faible.
    pub fn strong_eq(&self, other: &Self) -> bool {
        !self.weak && !other.weak && self.tag == other.tag
    }

    /// Comparaison faible : même valeur.
    pub fn weak_eq(&self, other: &Self) -> bool {
        self.tag == other.tag
    }

    /// Lit un `ETag` en tête de `text` ; rend aussi ce qui le suit.
    pub(super) fn read(text: &str) -> Option<(Self, &str)> {
        let (weak, rest) = match text.strip_prefix("W/") {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        // Evolution écrit parfois `\"abc\"` (constaté par sabre/dav, `Server::checkPreconditions`).
        let (rest, close) = match rest.strip_prefix("\\\"") {
            Some(rest) => (rest, "\\\""),
            None => (rest.strip_prefix('"')?, "\""),
        };
        let (tag, rest) = rest.split_once(close)?;
        let tag = Self::strong(tag)?;
        Some((Self { weak, ..tag }, rest))
    }
}

/// Valeur de `If-Match` ou de `If-None-Match`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ETagCondition {
    /// `*` : la ressource existe.
    Any,
    /// Un de ces `ETag`.
    OneOf(Vec<ETag>),
}

impl ETagCondition {
    /// `None` si la liste est vide ou illisible.
    pub(super) fn parse(value: &str) -> Option<Self> {
        let mut rest = value.trim();
        if rest == "*" {
            return Some(Self::Any);
        }
        let mut tags = Vec::new();
        loop {
            rest = rest.trim_start_matches([' ', '\t', ',']);
            if rest.is_empty() {
                break;
            }
            let (tag, after) = ETag::read(rest)?;
            tags.push(tag);
            rest = after.trim_start();
            if !rest.is_empty() && !rest.starts_with(',') {
                return None;
            }
        }
        (!tags.is_empty()).then_some(Self::OneOf(tags))
    }

    fn holds(&self, exists: bool, matches: impl Fn(&ETag) -> bool) -> bool {
        match self {
            Self::Any => exists,
            Self::OneOf(tags) => tags.iter().any(matches),
        }
    }
}

/// Ce que `If-Match` et `If-None-Match` décident.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ETagOutcome {
    /// Exécuter la requête.
    Proceed,
    /// `304`, avec l'`ETag`.
    NotModified,
    /// `412`.
    Failed,
}

/// Applique les deux conditions, dans l'ordre de la RFC 9110 §13.2.2. `current` : `ETag` de la
/// ressource, si elle existe et en a un ; `read` : la méthode est `GET` ou `HEAD`.
pub(super) fn check(
    if_match: Option<&ETagCondition>,
    if_none_match: Option<&ETagCondition>,
    exists: bool,
    current: Option<&ETag>,
    read: bool,
) -> ETagOutcome {
    let current = current.filter(|_| exists);
    if let Some(condition) = if_match {
        if !condition.holds(exists, |tag| current.is_some_and(|c| c.strong_eq(tag))) {
            return ETagOutcome::Failed;
        }
    }
    if let Some(condition) = if_none_match {
        if condition.holds(exists, |tag| current.is_some_and(|c| c.weak_eq(tag))) {
            return if read {
                ETagOutcome::NotModified
            } else {
                ETagOutcome::Failed
            };
        }
    }
    ETagOutcome::Proceed
}
