/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/expunge.rs`,
// commit 3adead9) ; le filtre `VanishedFilter` est remplacé par `Sequence::resolve`.

//! `EXPUNGE` (RFC 9051 §7.5.1) et `VANISHED` (RFC 7162 §3.2.10).

use super::{push_int, serialize_sequence, ImapResponse};

/// Messages effacés, annoncés par `EXPUNGE` (numéros de séquence) ou par `VANISHED` (UID,
/// session `QRESYNC`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Vrai : `VANISHED` (UID) ; faux : `EXPUNGE` (numéros).
    pub use_vanished: bool,
    /// Numéros de séquence d'avant l'effacement (croissants), ou UID (croissants).
    pub ids: Vec<u32>,
}

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        if self.use_vanished {
            Vanished {
                earlier: false,
                uids: self.ids.clone(),
            }
            .serialize_into(buf);
        } else {
            // Chaque `EXPUNGE` décale les numéros suivants (RFC 9051 §7.5.1) : le n-ième
            // numéro croissant est diminué de n.
            for (num_deletions, id) in self.ids.iter().enumerate() {
                buf.extend_from_slice(b"* ");
                push_int(
                    buf,
                    id.saturating_sub(u32::try_from(num_deletions).unwrap_or(u32::MAX)),
                );
                buf.extend_from_slice(b" EXPUNGE\r\n");
            }
        }
    }
}

/// `* VANISHED [(EARLIER)] uids`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vanished {
    /// `(EARLIER)` : effacements antérieurs à la commande (`SELECT … QRESYNC`,
    /// `FETCH … VANISHED`).
    pub earlier: bool,
    /// UID croissants.
    pub uids: Vec<u32>,
}

impl ImapResponse for Vanished {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        if self.uids.is_empty() {
            return;
        }
        buf.extend_from_slice(if self.earlier {
            b"* VANISHED (EARLIER) ".as_slice()
        } else {
            b"* VANISHED ".as_slice()
        });
        serialize_sequence(buf, &self.uids);
        buf.extend_from_slice(b"\r\n");
    }
}
