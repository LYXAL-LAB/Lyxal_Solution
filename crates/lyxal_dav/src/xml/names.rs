// SPDX-License-Identifier: AGPL-3.0-only

//! Noms et espaces de noms (Namespaces in XML 1.0), et caractères permis (XML 1.0, 5ᵉ édition).
//! Écrit pour Lyxal.

use std::{borrow::Cow, fmt, sync::Arc};

/// Espace de noms. Les noms se comparent par lui, jamais par le préfixe qu'emploie un logiciel.
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum XmlNamespace {
    /// Aucun.
    None,
    /// `DAV:` (RFC 4918).
    Dav,
    /// CalDAV (RFC 4791).
    CalDav,
    /// CardDAV (RFC 6352).
    CardDav,
    /// Extensions d'Apple aux agendas (couleur, ordre).
    Apple,
    /// Extensions de Calendar Server (`getctag`, partage).
    CalendarServer,
    /// Espace réservé du préfixe `xml` (`xml:lang`).
    Xml,
    /// Tout autre espace, donné par [`XmlNamespace::from_uri`].
    #[non_exhaustive]
    Other(Arc<str>),
}

impl fmt::Debug for XmlNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Other(uri) => write!(f, "Other({} octets)", uri.len()),
            known => f.write_str(known.uri()),
        }
    }
}

impl XmlNamespace {
    /// Espace que désigne cette adresse, comparée à l'octet près ; vide : aucun.
    pub fn from_uri(uri: &str) -> Self {
        match uri {
            "" => Self::None,
            "DAV:" => Self::Dav,
            "urn:ietf:params:xml:ns:caldav" => Self::CalDav,
            "urn:ietf:params:xml:ns:carddav" => Self::CardDav,
            "http://apple.com/ns/ical/" => Self::Apple,
            "http://calendarserver.org/ns/" => Self::CalendarServer,
            "http://www.w3.org/XML/1998/namespace" => Self::Xml,
            other => Self::Other(Arc::from(other)),
        }
    }

    /// Adresse de l'espace.
    pub fn uri(&self) -> &str {
        match self {
            Self::None => "",
            Self::Dav => "DAV:",
            Self::CalDav => "urn:ietf:params:xml:ns:caldav",
            Self::CardDav => "urn:ietf:params:xml:ns:carddav",
            Self::Apple => "http://apple.com/ns/ical/",
            Self::CalendarServer => "http://calendarserver.org/ns/",
            Self::Xml => "http://www.w3.org/XML/1998/namespace",
            Self::Other(uri) => uri,
        }
    }

    /// Préfixe employé à l'écriture ; `None` pour un espace que Lyxal ne connaît pas, et sans
    /// espace.
    pub(super) fn prefix(&self) -> Option<&'static str> {
        match self {
            Self::Dav => Some("d"),
            Self::CalDav => Some("cal"),
            Self::CardDav => Some("card"),
            Self::Apple => Some("ical"),
            Self::CalendarServer => Some("cs"),
            Self::Xml => Some("xml"),
            Self::None | Self::Other(_) => None,
        }
    }
}

/// Nom d'un élément ou d'un attribut : espace et nom local, sensible à la casse.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct XmlName {
    namespace: XmlNamespace,
    local: Cow<'static, str>,
}

impl fmt::Debug for XmlName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} ({} octets)", self.namespace, self.local.len())
    }
}

impl XmlName {
    /// Nom. Un nom local invalide est refusé à l'écriture.
    pub fn new(namespace: XmlNamespace, local: impl Into<Cow<'static, str>>) -> Self {
        Self {
            namespace,
            local: local.into(),
        }
    }

    /// Espace de noms.
    pub fn namespace(&self) -> &XmlNamespace {
        &self.namespace
    }

    /// Nom local, sans préfixe.
    pub fn local(&self) -> &str {
        &self.local
    }

    /// Peut s'écrire.
    pub(crate) fn is_valid(&self) -> bool {
        is_local_name(&self.local)
    }

    /// Compare l'espace et le nom local.
    pub fn is(&self, namespace: &XmlNamespace, local: &str) -> bool {
        self.local == local && self.namespace == *namespace
    }
}

/// Caractère permis dans un document (production `Char`).
pub(super) fn is_allowed(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..)
}

/// Nom sans `:` (production `NCName`).
pub(super) fn is_local_name(name: &str) -> bool {
    let start = |c: char| {
        matches!(c, 'A'..='Z' | '_' | 'a'..='z' | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}'
            | '\u{f8}'..='\u{2ff}' | '\u{370}'..='\u{37d}' | '\u{37f}'..='\u{1fff}'
            | '\u{200c}'..='\u{200d}' | '\u{2070}'..='\u{218f}' | '\u{2c00}'..='\u{2fef}'
            | '\u{3001}'..='\u{d7ff}' | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}'
            | '\u{10000}'..='\u{effff}')
    };
    let next = |c: char| {
        start(c)
            || matches!(c, '-' | '.' | '0'..='9' | '\u{b7}' | '\u{300}'..='\u{36f}'
                | '\u{203f}'..='\u{2040}')
    };
    let mut chars = name.chars();
    chars.next().is_some_and(start) && chars.all(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_namespace_is_found_by_its_uri_only() {
        for namespace in [
            XmlNamespace::Dav,
            XmlNamespace::CalDav,
            XmlNamespace::CardDav,
            XmlNamespace::Apple,
            XmlNamespace::CalendarServer,
            XmlNamespace::Xml,
            XmlNamespace::None,
        ] {
            assert_eq!(XmlNamespace::from_uri(namespace.uri()), namespace);
        }
        assert_eq!(XmlNamespace::from_uri("dav:").uri(), "dav:");
        assert_ne!(XmlNamespace::from_uri("dav:"), XmlNamespace::Dav);
    }

    #[test]
    fn local_names_follow_the_standard() {
        for name in ["href", "_a", "é", "a-b.c1", "Ω·"] {
            assert!(is_local_name(name), "{name}");
        }
        for name in ["", "1a", "-a", "a:b", "a b", "a>", "a×", "\u{300}"] {
            assert!(!is_local_name(name), "{name}");
        }
    }

    #[test]
    fn control_characters_are_forbidden() {
        assert!("\t\n\r é\u{85}\u{fffd}\u{1f600}".chars().all(is_allowed));
        for c in ['\0', '\u{8}', '\u{b}', '\u{1f}', '\u{fffe}', '\u{ffff}'] {
            assert!(!is_allowed(c));
        }
    }
}
