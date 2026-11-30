/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/list.rs`,
// commit 3adead9). Changements : option `METADATA` et `OBJECTID` de liste propres à Stalwart
// retirées (écartées au lot 8) ; attributs `\Important`, `\Memos`, `\Scheduled`, `\Snoozed`
// retirés ; données étendues `CHILDINFO` et `OLDNAME` en champs ; nom des réponses `STATUS` de
// `LIST-STATUS` écrit dans le même codage que la réponse `LIST` (Stalwart y passait la version
// au lieu du codage).

//! `LIST` (RFC 9051 §6.3.9, RFC 5258, RFC 5819, RFC 6154) et `LSUB` (RFC 3501 §6.3.9).

use super::status::{Status, StatusItem};
use super::{quoted_mailbox_name, ImapResponse};

/// Arguments de `LIST` (et de `LSUB`, rendu comme `LIST (SUBSCRIBED)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arguments {
    /// `LIST reference pattern`.
    Basic {
        /// Nom de référence.
        reference_name: String,
        /// Motif (`*`, `%`).
        mailbox_name: String,
    },
    /// `LIST [(selection)] reference (patterns) [RETURN (options)]` (RFC 5258).
    Extended {
        /// Nom de référence.
        reference_name: String,
        /// Motifs.
        mailbox_name: Vec<String>,
        /// Options de sélection.
        selection_options: Vec<SelectionOption>,
        /// Options de retour (sans doublon, la dernière l'emporte).
        return_options: Vec<ReturnOption>,
    },
}

impl Arguments {
    /// Vrai pour `LIST "" ""` : demande du délimiteur (RFC 9051 §6.3.9).
    pub fn is_separator_query(&self) -> bool {
        match self {
            Arguments::Basic {
                mailbox_name,
                reference_name,
            } => mailbox_name.is_empty() && reference_name.is_empty(),
            Arguments::Extended {
                mailbox_name,
                reference_name,
                ..
            } => reference_name.is_empty() && mailbox_name.iter().all(String::is_empty),
        }
    }
}

/// Option de sélection (RFC 5258 §3.1, RFC 6154 §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionOption {
    /// `SUBSCRIBED`.
    Subscribed,
    /// `REMOTE`.
    Remote,
    /// `RECURSIVEMATCH`.
    RecursiveMatch,
    /// `SPECIAL-USE`.
    SpecialUse,
}

/// Option de retour (RFC 5258 §3.2, RFC 5819, RFC 6154 §5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReturnOption {
    /// `SUBSCRIBED`.
    Subscribed,
    /// `CHILDREN`.
    Children,
    /// `STATUS (…)` (`LIST-STATUS`).
    Status(Vec<Status>),
    /// `SPECIAL-USE`.
    SpecialUse,
}

/// Attribut d'un dossier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Attribute {
    /// `\NoInferiors`.
    NoInferiors,
    /// `\NoSelect` (jamais employé par Lyxal, décision I12).
    NoSelect,
    /// `\Marked`.
    Marked,
    /// `\Unmarked`.
    Unmarked,
    /// `\NonExistent`.
    NonExistent,
    /// `\HasChildren`.
    HasChildren,
    /// `\HasNoChildren`.
    HasNoChildren,
    /// `\Subscribed`.
    Subscribed,
    /// `\Remote`.
    Remote,
    /// `\All`.
    All,
    /// `\Archive`.
    Archive,
    /// `\Drafts`.
    Drafts,
    /// `\Flagged`.
    Flagged,
    /// `\Junk`.
    Junk,
    /// `\Sent`.
    Sent,
    /// `\Trash`.
    Trash,
}

impl Attribute {
    /// Attribut d'usage reçu par `CREATE … (USE (…))`, sans égard à la casse ; `\All` et
    /// `\Flagged` (dossiers virtuels, écartés) ne sont pas acceptés.
    pub fn parse_special_use(value: &[u8]) -> Option<Self> {
        [
            (&b"\\Archive"[..], Attribute::Archive),
            (b"\\Drafts", Attribute::Drafts),
            (b"\\Junk", Attribute::Junk),
            (b"\\Sent", Attribute::Sent),
            (b"\\Trash", Attribute::Trash),
        ]
        .into_iter()
        .find_map(|(name, attribute)| value.eq_ignore_ascii_case(name).then_some(attribute))
    }

    /// Nom de l'attribut.
    pub fn as_bytes(&self) -> &'static [u8] {
        match self {
            Attribute::NoInferiors => b"\\NoInferiors",
            Attribute::NoSelect => b"\\NoSelect",
            Attribute::Marked => b"\\Marked",
            Attribute::Unmarked => b"\\Unmarked",
            Attribute::NonExistent => b"\\NonExistent",
            Attribute::HasChildren => b"\\HasChildren",
            Attribute::HasNoChildren => b"\\HasNoChildren",
            Attribute::Subscribed => b"\\Subscribed",
            Attribute::Remote => b"\\Remote",
            Attribute::All => b"\\All",
            Attribute::Archive => b"\\Archive",
            Attribute::Drafts => b"\\Drafts",
            Attribute::Flagged => b"\\Flagged",
            Attribute::Junk => b"\\Junk",
            Attribute::Sent => b"\\Sent",
            Attribute::Trash => b"\\Trash",
        }
    }

    /// Vrai pour un attribut d'usage (RFC 6154).
    pub fn is_special_use(&self) -> bool {
        matches!(
            self,
            Attribute::All
                | Attribute::Archive
                | Attribute::Drafts
                | Attribute::Flagged
                | Attribute::Junk
                | Attribute::Sent
                | Attribute::Trash
        )
    }
}

/// Ligne `* LIST` (ou `* LSUB`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    /// Nom du dossier (UTF-8, tel que rangé).
    pub mailbox_name: String,
    /// Attributs.
    pub attributes: Vec<Attribute>,
    /// Donnée étendue `CHILDINFO ("SUBSCRIBED")` (RFC 5258 §4).
    pub child_info_subscribed: bool,
    /// Donnée étendue `OLDNAME` (RFC 9051 §6.3.9.7).
    pub old_name: Option<String>,
}

impl ListItem {
    /// Ligne sans attribut.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            mailbox_name: name.into(),
            attributes: Vec::new(),
            child_info_subscribed: false,
            old_name: None,
        }
    }

    /// Écrit la ligne ; `is_utf8` : noms en UTF-8 (sinon UTF-7 modifié).
    pub fn serialize(&self, buf: &mut Vec<u8>, is_utf8: bool, is_lsub: bool) {
        buf.extend_from_slice(if is_lsub { b"* LSUB (" } else { b"* LIST (" });
        for (pos, attribute) in self.attributes.iter().enumerate() {
            if pos > 0 {
                buf.push(b' ');
            }
            buf.extend_from_slice(attribute.as_bytes());
        }
        buf.extend_from_slice(b") \"/\" ");
        quoted_mailbox_name(buf, &self.mailbox_name, is_utf8);
        if self.child_info_subscribed || self.old_name.is_some() {
            buf.extend_from_slice(b" (");
            if self.child_info_subscribed {
                buf.extend_from_slice(b"\"CHILDINFO\" (\"SUBSCRIBED\")");
            }
            if let Some(old_name) = &self.old_name {
                if self.child_info_subscribed {
                    buf.push(b' ');
                }
                buf.extend_from_slice(b"\"OLDNAME\" (");
                quoted_mailbox_name(buf, old_name, is_utf8);
                buf.push(b')');
            }
            buf.push(b')');
        }
        buf.extend_from_slice(b"\r\n");
    }
}

/// Réponse à `LIST` / `LSUB` : lignes `LIST`, chacune suivie de sa réponse `STATUS`
/// (`LIST-STATUS`, RFC 5819 §2) si elle en a une.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Noms en UTF-8.
    pub is_utf8: bool,
    /// Réponse à `LSUB`.
    pub is_lsub: bool,
    /// Lignes.
    pub list_items: Vec<ListItem>,
    /// Réponses `STATUS`, dans l'ordre des lignes.
    pub status_items: Vec<StatusItem>,
}

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        let mut status_items = self.status_items.iter().peekable();
        for list_item in &self.list_items {
            list_item.serialize(buf, self.is_utf8, self.is_lsub);
            if let Some(status_item) =
                status_items.next_if(|status| status.mailbox_name == list_item.mailbox_name)
            {
                status_item.serialize(buf, self.is_utf8);
            }
        }
        for status_item in status_items {
            status_item.serialize(buf, self.is_utf8);
        }
    }
}
