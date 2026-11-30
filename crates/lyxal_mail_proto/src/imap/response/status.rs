/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/status.rs`,
// commit 3adead9) ; `OBJECTID` de Stalwart remplacé par `MAILBOXID` (RFC 8474 §4.1) ; valeurs
// typées (nombre ou identifiant).

//! `STATUS` (RFC 9051 §6.3.11 ; RFC 8438, RFC 7162, RFC 9208, RFC 8474).

use super::{push_int, quoted_mailbox_name, ObjectId};

/// Arguments de `STATUS`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Nom du dossier.
    pub mailbox_name: String,
    /// Éléments demandés, sans doublon.
    pub items: Vec<Status>,
}

/// Élément de `STATUS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// `MESSAGES`.
    Messages,
    /// `UIDNEXT`.
    UidNext,
    /// `UIDVALIDITY`.
    UidValidity,
    /// `UNSEEN`.
    Unseen,
    /// `DELETED` (IMAP4rev2).
    Deleted,
    /// `SIZE` (RFC 8438).
    Size,
    /// `RECENT` (IMAP4rev1 ; toujours 0, décision I16).
    Recent,
    /// `HIGHESTMODSEQ` (RFC 7162).
    HighestModSeq,
    /// `MAILBOXID` (RFC 8474).
    MailboxId,
    /// `DELETED-STORAGE` (RFC 9208).
    DeletedStorage,
}

impl Status {
    /// Élément nommé, sans égard à la casse.
    pub fn parse(value: &[u8]) -> Option<Self> {
        [
            (&b"MESSAGES"[..], Status::Messages),
            (b"UIDNEXT", Status::UidNext),
            (b"UIDVALIDITY", Status::UidValidity),
            (b"UNSEEN", Status::Unseen),
            (b"DELETED", Status::Deleted),
            (b"SIZE", Status::Size),
            (b"RECENT", Status::Recent),
            (b"HIGHESTMODSEQ", Status::HighestModSeq),
            (b"MAILBOXID", Status::MailboxId),
            (b"DELETED-STORAGE", Status::DeletedStorage),
        ]
        .into_iter()
        .find_map(|(name, status)| value.eq_ignore_ascii_case(name).then_some(status))
    }

    fn as_bytes(&self) -> &'static [u8] {
        match self {
            Status::Messages => b"MESSAGES ",
            Status::UidNext => b"UIDNEXT ",
            Status::UidValidity => b"UIDVALIDITY ",
            Status::Unseen => b"UNSEEN ",
            Status::Deleted => b"DELETED ",
            Status::Size => b"SIZE ",
            Status::Recent => b"RECENT ",
            Status::HighestModSeq => b"HIGHESTMODSEQ ",
            Status::MailboxId => b"MAILBOXID ",
            Status::DeletedStorage => b"DELETED-STORAGE ",
        }
    }
}

/// Valeur d'un élément.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusValue {
    /// Nombre.
    Number(u64),
    /// Identifiant (`MAILBOXID`).
    ObjectId(ObjectId),
}

/// Réponse `* STATUS mailbox (…)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusItem {
    /// Nom du dossier.
    pub mailbox_name: String,
    /// Éléments et valeurs.
    pub items: Vec<(Status, StatusValue)>,
}

impl StatusItem {
    /// Écrit la réponse ; `is_utf8` : nom en UTF-8 (sinon UTF-7 modifié).
    pub fn serialize(&self, buf: &mut Vec<u8>, is_utf8: bool) {
        buf.extend_from_slice(b"* STATUS ");
        quoted_mailbox_name(buf, &self.mailbox_name, is_utf8);
        buf.extend_from_slice(b" (");
        for (pos, (status, value)) in self.items.iter().enumerate() {
            if pos > 0 {
                buf.push(b' ');
            }
            buf.extend_from_slice(status.as_bytes());
            match value {
                StatusValue::Number(number) => push_int(buf, *number),
                StatusValue::ObjectId(id) => id.serialize_parenthesized(buf),
            }
        }
        buf.extend_from_slice(b")\r\n");
    }
}
