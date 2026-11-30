/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/copy_move.rs`,
// commit 3adead9) ; étiquette portée par la requête ; forme `UID` notée.

//! `COPY` (RFC 9051 §6.4.7) et `MOVE` (RFC 6851).

use crate::imap::Sequence;

/// Arguments de `COPY` et `MOVE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Messages désignés (numéros de séquence, ou UID si `is_uid`).
    pub sequence_set: Sequence,
    /// Dossier de destination.
    pub mailbox_name: String,
    /// Forme `UID COPY` / `UID MOVE`.
    pub is_uid: bool,
}
