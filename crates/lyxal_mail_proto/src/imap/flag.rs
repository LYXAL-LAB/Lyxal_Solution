/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/mod.rs`,
// `Flag`, et `src/parser/mod.rs`, `Flag::parse_imap`, commit 3adead9) ; le type `Keyword` du
// crate interne `types` de Stalwart est remplacé par [`Keyword`], atome IMAP de 128 octets au
// plus (même règle que `fn::mail_keywords_rule` de `lyxal_mail`) ; les mots-clés JMAP connus
// de Stalwart (`$Junk`, `$Forwarded`…) restent des mots-clés ordinaires.

use std::fmt;

use super::error::{syntax, ImapParseError};

/// Longueur maximale d'un mot-clé, en octets (règle `fn::mail_keywords_rule`).
pub const MAX_KEYWORD_BYTES: usize = 128;

/// Mot-clé IMAP (`flag-keyword`) : atome ASCII de 1 à [`MAX_KEYWORD_BYTES`] octets, sans
/// `( ) { % * " \ ]`, espace ni caractère de commande. Casse gardée telle que reçue ; la base
/// compare les mots-clés sans tenir compte de la casse (RFC 9051 §2.3.2).
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Keyword(String);

impl Keyword {
    /// Mot-clé contrôlé ; `None` s'il n'est pas un atome valide.
    pub fn new(value: &str) -> Option<Self> {
        Self::is_valid(value.as_bytes()).then(|| Self(value.to_owned()))
    }

    /// Vrai si `value` est un mot-clé valide.
    pub fn is_valid(value: &[u8]) -> bool {
        !value.is_empty()
            && value.len() <= MAX_KEYWORD_BYTES
            && value.iter().all(|&b| is_atom_char(b))
    }

    /// Texte du mot-clé.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Keyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Keyword").field(&self.0).finish()
    }
}

/// `ATOM-CHAR` (RFC 9051 §9) : ASCII visible sauf `atom-specials`.
pub(crate) const fn is_atom_char(byte: u8) -> bool {
    matches!(byte, 0x21..=0x7e)
        && !matches!(byte, b'(' | b')' | b'{' | b'%' | b'*' | b'"' | b'\\' | b']')
}

/// Drapeau d'un message : drapeaux système (RFC 9051 §2.3.2) ou mot-clé.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Flag {
    /// `\Seen`.
    Seen,
    /// `\Answered`.
    Answered,
    /// `\Flagged`.
    Flagged,
    /// `\Deleted`.
    Deleted,
    /// `\Draft`.
    Draft,
    /// `\Recent` (IMAP4rev1 ; jamais posé par Lyxal, décision I16).
    Recent,
    /// Mot-clé.
    Keyword(Keyword),
}

impl Flag {
    /// Drapeau reçu (`flag`, RFC 9051 §9) : drapeau système sans égard à la casse, sinon
    /// mot-clé. Un drapeau `\…` inconnu est refusé.
    pub fn parse_imap(value: &[u8]) -> Result<Self, ImapParseError> {
        if let Some(name) = value.strip_prefix(b"\\") {
            let flag = if name.eq_ignore_ascii_case(b"Seen") {
                Flag::Seen
            } else if name.eq_ignore_ascii_case(b"Answered") {
                Flag::Answered
            } else if name.eq_ignore_ascii_case(b"Flagged") {
                Flag::Flagged
            } else if name.eq_ignore_ascii_case(b"Deleted") {
                Flag::Deleted
            } else if name.eq_ignore_ascii_case(b"Draft") {
                Flag::Draft
            } else if name.eq_ignore_ascii_case(b"Recent") {
                Flag::Recent
            } else {
                return Err(syntax("Unsupported system flag."));
            };
            return Ok(flag);
        }
        if !Keyword::is_valid(value) {
            return Err(syntax("Invalid keyword."));
        }
        // `is_valid` garantit de l'ASCII.
        let keyword = std::str::from_utf8(value).map_err(|_| syntax("Invalid keyword."))?;
        Ok(Flag::Keyword(Keyword(keyword.to_owned())))
    }

    /// Écrit le drapeau.
    pub fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(match self {
            Flag::Seen => b"\\Seen",
            Flag::Answered => b"\\Answered",
            Flag::Flagged => b"\\Flagged",
            Flag::Deleted => b"\\Deleted",
            Flag::Draft => b"\\Draft",
            Flag::Recent => b"\\Recent",
            Flag::Keyword(keyword) => keyword.as_str().as_bytes(),
        });
    }

    /// Écrit `FLAGS (…)` d'une réponse `FETCH` (porté de Stalwart `Flag::write_fetch_item`).
    pub fn write_fetch_item<'a>(buf: &mut Vec<u8>, flags: impl IntoIterator<Item = &'a Flag>) {
        buf.extend_from_slice(b"FLAGS (");
        write_list(buf, flags);
        buf.push(b')');
    }
}

/// Écrit des drapeaux séparés par une espace.
pub(crate) fn write_list<'a>(buf: &mut Vec<u8>, flags: impl IntoIterator<Item = &'a Flag>) {
    for (pos, flag) in flags.into_iter().enumerate() {
        if pos > 0 {
            buf.push(b' ');
        }
        flag.serialize(buf);
    }
}
