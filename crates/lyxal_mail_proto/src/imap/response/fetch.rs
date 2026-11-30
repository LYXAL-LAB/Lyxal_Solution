/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/fetch.rs`,
// commit 3adead9). Changements : `PREVIEW` retiré (décision M8) ; `OBJECTID` de Stalwart
// remplacé par `EMAILID` et `THREADID` (RFC 8474 §5) ; `ENVELOPE` et `BODYSTRUCTURE` écrits
// depuis les types de `mime` (module `envelope`) ; contenus empruntés (`&[u8]`) au lieu de
// `ChainedBytes` ; en-têtes de littéral séparés pour l'écriture en flux des grands contenus
// (décision I30) ; `UIDFETCH` (`UIDONLY`, écarté) retiré ; date écrite avec son décalage.

//! `FETCH` (RFC 9051 §6.4.5, §7.5.2 ; RFC 3516, RFC 7162, RFC 8474) : arguments et réponses.

use time::OffsetDateTime;

use super::envelope::{write_body_structure, write_envelope};
use super::{push_int, quoted_or_literal_string, write_literal_header, ObjectId};
use crate::imap::date::write_date_time;
use crate::imap::flag::{is_atom_char, Flag};
use crate::imap::Sequence;
use crate::mime::{BodyPart, Envelope};

/// Arguments de `FETCH`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Messages désignés (numéros de séquence, ou UID si `is_uid`).
    pub sequence_set: Sequence,
    /// Éléments demandés, sans doublon (macros `ALL`, `FAST`, `FULL` développées).
    pub attributes: Vec<Attribute>,
    /// `CHANGEDSINCE` (RFC 7162).
    pub changed_since: Option<u64>,
    /// `VANISHED` (RFC 7162, `UID FETCH` seulement).
    pub include_vanished: bool,
    /// Forme `UID FETCH` (l'élément `UID` est alors toujours rendu).
    pub is_uid: bool,
}

impl Arguments {
    /// Vrai si la lecture pose `\Seen` (`BODY[…]` sans `.PEEK`, `BINARY[…]` sans `.PEEK`,
    /// `RFC822`, `RFC822.TEXT`).
    pub fn sets_seen(&self) -> bool {
        self.attributes.iter().any(|attribute| {
            matches!(
                attribute,
                Attribute::BodySection { peek: false, .. }
                    | Attribute::Binary { peek: false, .. }
                    | Attribute::Rfc822
                    | Attribute::Rfc822Text
            )
        })
    }
}

/// Élément demandé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attribute {
    /// `ENVELOPE`.
    Envelope,
    /// `FLAGS`.
    Flags,
    /// `INTERNALDATE`.
    InternalDate,
    /// `RFC822` (rev1).
    Rfc822,
    /// `RFC822.SIZE`.
    Rfc822Size,
    /// `RFC822.HEADER` (rev1).
    Rfc822Header,
    /// `RFC822.TEXT` (rev1).
    Rfc822Text,
    /// `BODY` (structure sans extensions).
    Body,
    /// `BODYSTRUCTURE`.
    BodyStructure,
    /// `BODY[section]<partiel>` ou `BODY.PEEK[…]`.
    BodySection {
        /// `.PEEK` : `\Seen` n'est pas posé.
        peek: bool,
        /// Section (vide : message entier).
        sections: Vec<Section>,
        /// Partiel `<début.longueur>`.
        partial: Option<(u32, u32)>,
    },
    /// `UID`.
    Uid,
    /// `BINARY[part]<partiel>` ou `BINARY.PEEK[…]` (RFC 3516).
    Binary {
        /// `.PEEK`.
        peek: bool,
        /// Numéros de partie.
        sections: Vec<u32>,
        /// Partiel.
        partial: Option<(u32, u32)>,
    },
    /// `BINARY.SIZE[part]` (RFC 3516).
    BinarySize {
        /// Numéros de partie.
        sections: Vec<u32>,
    },
    /// `MODSEQ` (RFC 7162).
    ModSeq,
    /// `EMAILID` (RFC 8474).
    EmailId,
    /// `THREADID` (RFC 8474).
    ThreadId,
}

impl Attribute {
    /// Noms des champs de `BODY[HEADER.FIELDS (…)]`, s'il s'agit de cette section.
    pub fn header_fields(&self) -> Option<&[String]> {
        match self {
            Attribute::BodySection { sections, .. } => match sections.last() {
                Some(Section::HeaderFields { fields, .. }) => Some(fields),
                _ => None,
            },
            _ => None,
        }
    }
}

/// Élément d'une section (`section-spec`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Section {
    /// Numéro de partie (non nul).
    Part {
        /// Numéro.
        num: u32,
    },
    /// `HEADER`.
    Header,
    /// `HEADER.FIELDS [.NOT] (champs)`.
    HeaderFields {
        /// `.NOT`.
        not: bool,
        /// Noms des champs (RFC 5322 `field-name`).
        fields: Vec<String>,
    },
    /// `TEXT`.
    Text,
    /// `MIME`.
    Mime,
}

impl Section {
    /// Écrit l'élément de section.
    pub fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Section::Part { num } => push_int(buf, *num),
            Section::Header => buf.extend_from_slice(b"HEADER"),
            Section::HeaderFields { not, fields } => {
                buf.extend_from_slice(if *not {
                    b"HEADER.FIELDS.NOT (".as_slice()
                } else {
                    b"HEADER.FIELDS (".as_slice()
                });
                for (pos, field) in fields.iter().enumerate() {
                    if pos > 0 {
                        buf.push(b' ');
                    }
                    let upper = field.to_ascii_uppercase();
                    if !upper.is_empty() && upper.bytes().all(is_atom_char) {
                        buf.extend_from_slice(upper.as_bytes());
                    } else {
                        quoted_or_literal_string(buf, &upper);
                    }
                }
                buf.push(b')');
            }
            Section::Text => buf.extend_from_slice(b"TEXT"),
            Section::Mime => buf.extend_from_slice(b"MIME"),
        }
    }
}

/// Forme rev1 d'une lecture entière.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rfc822Kind {
    /// `RFC822`.
    Full,
    /// `RFC822.HEADER`.
    Header,
    /// `RFC822.TEXT`.
    Text,
}

/// Élément d'une réponse `FETCH`. Les contenus sont empruntés ; un grand contenu s'écrit en
/// flux par [`write_body_section_prefix`], [`write_binary_prefix`] ou [`write_rfc822_prefix`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataItem<'a> {
    /// `FLAGS (…)`.
    Flags(&'a [Flag]),
    /// `INTERNALDATE "…"`.
    InternalDate(OffsetDateTime),
    /// `UID n`.
    Uid(u32),
    /// `RFC822.SIZE n`.
    Rfc822Size(u64),
    /// `MODSEQ (n)`.
    ModSeq(u64),
    /// `EMAILID (id)`.
    EmailId(&'a ObjectId),
    /// `THREADID (id)` ou `THREADID NIL`.
    ThreadId(Option<&'a ObjectId>),
    /// `ENVELOPE (…)`.
    Envelope {
        /// Enveloppe.
        envelope: &'a Envelope,
        /// Session UTF-8 (sinon textes non ASCII en mots encodés).
        is_utf8: bool,
    },
    /// `BODYSTRUCTURE (…)` ou `BODY (…)`.
    BodyStructure {
        /// Partie racine.
        part: &'a BodyPart,
        /// Vrai : `BODYSTRUCTURE` (données d'extension) ; faux : `BODY`.
        extensible: bool,
        /// Session UTF-8.
        is_utf8: bool,
    },
    /// `BINARY.SIZE[…] n`.
    BinarySize {
        /// Numéros de partie.
        sections: &'a [u32],
        /// Taille décodée.
        size: u64,
    },
    /// `BODY[…]<origine> {n}` et son contenu.
    BodySection {
        /// Section.
        sections: &'a [Section],
        /// Origine d'un partiel.
        origin: Option<u32>,
        /// Contenu (déjà coupé au partiel).
        contents: &'a [u8],
    },
    /// `BINARY[…]<origine> ~{n}` et son contenu décodé.
    Binary {
        /// Numéros de partie.
        sections: &'a [u32],
        /// Origine d'un partiel.
        origin: Option<u32>,
        /// Contenu décodé (déjà coupé au partiel).
        contents: &'a [u8],
    },
    /// `RFC822[.HEADER|.TEXT] {n}` et son contenu.
    Rfc822 {
        /// Forme.
        kind: Rfc822Kind,
        /// Contenu.
        contents: &'a [u8],
    },
}

impl DataItem<'_> {
    /// Écrit l'élément.
    pub fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            DataItem::Flags(flags) => Flag::write_fetch_item(buf, flags.iter()),
            DataItem::InternalDate(date) => {
                buf.extend_from_slice(b"INTERNALDATE ");
                write_date_time(buf, *date);
            }
            DataItem::Uid(uid) => {
                buf.extend_from_slice(b"UID ");
                push_int(buf, *uid);
            }
            DataItem::Rfc822Size(size) => {
                buf.extend_from_slice(b"RFC822.SIZE ");
                push_int(buf, *size);
            }
            DataItem::ModSeq(modseq) => {
                buf.extend_from_slice(b"MODSEQ (");
                push_int(buf, *modseq);
                buf.push(b')');
            }
            DataItem::EmailId(id) => {
                buf.extend_from_slice(b"EMAILID ");
                id.serialize_parenthesized(buf);
            }
            DataItem::ThreadId(id) => {
                buf.extend_from_slice(b"THREADID ");
                match id {
                    Some(id) => id.serialize_parenthesized(buf),
                    None => buf.extend_from_slice(b"NIL"),
                }
            }
            DataItem::Envelope { envelope, is_utf8 } => {
                buf.extend_from_slice(b"ENVELOPE ");
                write_envelope(buf, envelope, *is_utf8);
            }
            DataItem::BodyStructure {
                part,
                extensible,
                is_utf8,
            } => {
                buf.extend_from_slice(if *extensible {
                    b"BODYSTRUCTURE ".as_slice()
                } else {
                    b"BODY ".as_slice()
                });
                write_body_structure(buf, part, *extensible, *is_utf8);
            }
            DataItem::BinarySize { sections, size } => {
                buf.extend_from_slice(b"BINARY.SIZE[");
                write_part_numbers(buf, sections);
                buf.extend_from_slice(b"] ");
                push_int(buf, *size);
            }
            DataItem::BodySection {
                sections,
                origin,
                contents,
            } => {
                write_body_section_prefix(buf, sections, *origin, contents.len() as u64);
                buf.extend_from_slice(contents);
            }
            DataItem::Binary {
                sections,
                origin,
                contents,
            } => {
                write_binary_prefix(buf, sections, *origin, contents.len() as u64, true);
                buf.extend_from_slice(contents);
            }
            DataItem::Rfc822 { kind, contents } => {
                write_rfc822_prefix(buf, *kind, contents.len() as u64);
                buf.extend_from_slice(contents);
            }
        }
    }
}

fn write_part_numbers(buf: &mut Vec<u8>, sections: &[u32]) {
    for (pos, section) in sections.iter().enumerate() {
        if pos > 0 {
            buf.push(b'.');
        }
        push_int(buf, *section);
    }
}

/// Écrit `BODY[section]<origine> {len}\r\n` ; l'appelant envoie ensuite `len` octets.
pub fn write_body_section_prefix(
    buf: &mut Vec<u8>,
    sections: &[Section],
    origin: Option<u32>,
    len: u64,
) {
    buf.extend_from_slice(b"BODY[");
    for (pos, section) in sections.iter().enumerate() {
        if pos > 0 {
            buf.push(b'.');
        }
        section.serialize(buf);
    }
    buf.push(b']');
    write_origin(buf, origin);
    write_literal_header(buf, len, false);
}

/// Écrit `BINARY[part]<origine> ~{len}\r\n` (ou `{len}` si `literal8` est faux : contenu sans
/// octet nul) ; l'appelant envoie ensuite `len` octets.
pub fn write_binary_prefix(
    buf: &mut Vec<u8>,
    sections: &[u32],
    origin: Option<u32>,
    len: u64,
    literal8: bool,
) {
    buf.extend_from_slice(b"BINARY[");
    write_part_numbers(buf, sections);
    buf.push(b']');
    write_origin(buf, origin);
    write_literal_header(buf, len, literal8);
}

/// Écrit `RFC822[.HEADER|.TEXT] {len}\r\n` ; l'appelant envoie ensuite `len` octets.
pub fn write_rfc822_prefix(buf: &mut Vec<u8>, kind: Rfc822Kind, len: u64) {
    buf.extend_from_slice(match kind {
        Rfc822Kind::Full => b"RFC822 ".as_slice(),
        Rfc822Kind::Header => b"RFC822.HEADER ".as_slice(),
        Rfc822Kind::Text => b"RFC822.TEXT ".as_slice(),
    });
    write_literal_header(buf, len, false);
}

fn write_origin(buf: &mut Vec<u8>, origin: Option<u32>) {
    if let Some(origin) = origin {
        buf.push(b'<');
        push_int(buf, origin);
        buf.push(b'>');
    }
    buf.push(b' ');
}

/// Écrit `* n FETCH (` ; les éléments suivent, séparés par [`write_separator`].
pub fn write_open(buf: &mut Vec<u8>, sequence_number: u32) {
    buf.extend_from_slice(b"* ");
    push_int(buf, sequence_number);
    buf.extend_from_slice(b" FETCH (");
}

/// Écrit l'espace entre deux éléments.
pub fn write_separator(buf: &mut Vec<u8>) {
    buf.push(b' ');
}

/// Écrit `)\r\n`.
pub fn write_close(buf: &mut Vec<u8>) {
    buf.extend_from_slice(b")\r\n");
}

/// Réponse `FETCH` complète d'un message (petits contenus).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchItem<'a> {
    /// Numéro de séquence.
    pub sequence_number: u32,
    /// Éléments.
    pub items: Vec<DataItem<'a>>,
}

impl super::ImapResponse for FetchItem<'_> {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        write_open(buf, self.sequence_number);
        for (pos, item) in self.items.iter().enumerate() {
            if pos > 0 {
                write_separator(buf);
            }
            item.serialize(buf);
        }
        write_close(buf);
    }
}
