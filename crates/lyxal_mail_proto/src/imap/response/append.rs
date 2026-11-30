/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/append.rs`,
// commit 3adead9) ; un seul message (`MULTIAPPEND` écarté, décision I3) ; date reçue en
// `time::OffsetDateTime` ; forme `UTF8 (…)` notée (RFC 6855 §4).

//! `APPEND` (RFC 9051 §6.3.12, RFC 6855 §4).

use std::fmt;

use time::OffsetDateTime;

use crate::imap::Flag;

/// Arguments d'`APPEND`.
#[derive(Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Dossier de destination.
    pub mailbox_name: String,
    /// Drapeaux à poser, sans doublon.
    pub flags: Vec<Flag>,
    /// Date de réception demandée (`INTERNALDATE`).
    pub received_at: Option<OffsetDateTime>,
    /// Message brut (littéral).
    pub message: Vec<u8>,
    /// Forme `UTF8 (literal8)` (RFC 6855 §4).
    pub utf8: bool,
}

impl fmt::Debug for Arguments {
    /// Le message n'est jamais affiché : sa taille seulement.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Arguments")
            .field("flags", &self.flags)
            .field("received_at", &self.received_at)
            .field("message_bytes", &self.message.len())
            .field("utf8", &self.utf8)
            .finish_non_exhaustive()
    }
}
