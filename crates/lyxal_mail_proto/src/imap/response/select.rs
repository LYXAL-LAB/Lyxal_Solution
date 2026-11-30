/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/select.rs`,
// commit 3adead9). Changements : `OBJECTID` de Stalwart remplacé par `MAILBOXID` (RFC 8474) ;
// drapeaux du dossier fournis par la session (mots-clés tenus par dossier, décision I11) au
// lieu d'une liste fixe ; `PERMANENTFLAGS` par code de réponse ; droits ACL (`Bitmap<Acl>`)
// retirés (ACL écartées, décision I19) ; jamais de `\Recent` ni de code `UNSEEN` (décision
// I16) ; `NOMODSEQ` (RFC 7162).

//! `SELECT` / `EXAMINE` (RFC 9051 §6.3.2, §6.3.3 ; RFC 7162 §3.1.2, §3.2.5).

use super::list::ListItem;
use super::{push_int, ImapResponse, ObjectId};
use crate::imap::{Flag, ResponseCode, Sequence, StatusResponse};

/// Arguments de `SELECT` et `EXAMINE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Nom du dossier.
    pub mailbox_name: String,
    /// Paramètre `CONDSTORE`.
    pub condstore: bool,
    /// Paramètre `QRESYNC`.
    pub qresync: Option<QResync>,
}

/// Paramètre `QRESYNC (uidvalidity modseq [known-uids [seq-match-data]])` (RFC 7162 §3.2.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QResync {
    /// `UIDVALIDITY` connue du client.
    pub uid_validity: u32,
    /// Dernier numéro de modification connu.
    pub modseq: u64,
    /// UID connus du client.
    pub known_uids: Option<Sequence>,
    /// Correspondance numéros de séquence ↔ UID connue du client.
    pub seq_match: Option<(Sequence, Sequence)>,
}

/// Données non étiquetées de la réponse à `SELECT` / `EXAMINE`. Le `OK [READ-WRITE]` ou
/// `[READ-ONLY]` étiqueté est écrit par la session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Nombre de messages (`EXISTS`).
    pub total_messages: u32,
    /// Drapeaux définis du dossier (`FLAGS`) : drapeaux système et mots-clés du dossier.
    pub flags: Vec<Flag>,
    /// Drapeaux modifiables (`PERMANENTFLAGS`) ; vide pour `EXAMINE`.
    pub permanent_flags: Vec<Flag>,
    /// Le client peut créer des mots-clés (`\*`).
    pub allow_new_keywords: bool,
    /// `UIDVALIDITY`.
    pub uid_validity: u32,
    /// `UIDNEXT`.
    pub uid_next: u32,
    /// `HIGHESTMODSEQ` ; `None` : `NOMODSEQ` si `condstore`, rien sinon.
    pub highest_modseq: Option<u64>,
    /// Vrai si la session a activé `CONDSTORE` ou `QRESYNC`.
    pub condstore: bool,
    /// `MAILBOXID` (RFC 8474).
    pub mailbox_id: Option<ObjectId>,
    /// Réponse `LIST` du dossier (IMAP4rev2, RFC 9051 §6.3.2).
    pub list_item: Option<ListItem>,
    /// Session IMAP4rev2 (pas de `RECENT`).
    pub is_rev2: bool,
    /// Noms en UTF-8 (pour la réponse `LIST`).
    pub is_utf8: bool,
    /// Un dossier précédemment sélectionné a été fermé (`OK [CLOSED]`, RFC 7162 §3.2.11).
    pub closed_previous: bool,
}

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        if self.closed_previous {
            StatusResponse::ok("Previous mailbox closed.")
                .with_code(ResponseCode::Closed)
                .serialize_into(buf);
        }
        write_exists(buf, self.total_messages);
        buf.extend_from_slice(b"* FLAGS (");
        crate::imap::flag::write_list(buf, &self.flags);
        buf.extend_from_slice(b")\r\n");
        if let Some(list_item) = &self.list_item {
            list_item.serialize(buf, self.is_utf8, false);
        }
        if !self.is_rev2 {
            buf.extend_from_slice(b"* 0 RECENT\r\n");
        }
        let permanent = ResponseCode::PermanentFlags {
            flags: self.permanent_flags.clone(),
            allow_new: self.allow_new_keywords,
        };
        StatusResponse::ok("Permanent flags.")
            .with_code(permanent)
            .serialize_into(buf);
        StatusResponse::ok("UIDs valid.")
            .with_code(ResponseCode::UidValidity(self.uid_validity))
            .serialize_into(buf);
        StatusResponse::ok("Next predicted UID.")
            .with_code(ResponseCode::UidNext(self.uid_next))
            .serialize_into(buf);
        match self.highest_modseq {
            Some(modseq) => StatusResponse::ok("Highest modseq.")
                .with_code(ResponseCode::HighestModseq(modseq))
                .serialize_into(buf),
            None if self.condstore => StatusResponse::ok("No persistent modseq.")
                .with_code(ResponseCode::NoModseq)
                .serialize_into(buf),
            None => {}
        }
        if let Some(mailbox_id) = &self.mailbox_id {
            StatusResponse::ok("Mailbox identifier.")
                .with_code(ResponseCode::MailboxId(mailbox_id.clone()))
                .serialize_into(buf);
        }
    }
}

/// Écrit `* n EXISTS`.
pub fn write_exists(buf: &mut Vec<u8>, total_messages: u32) {
    buf.extend_from_slice(b"* ");
    push_int(buf, total_messages);
    buf.extend_from_slice(b" EXISTS\r\n");
}
