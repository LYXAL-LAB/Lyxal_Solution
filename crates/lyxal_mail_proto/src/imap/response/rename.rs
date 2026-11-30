/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/rename.rs`,
// commit 3adead9) ; étiquette portée par la requête.

//! `RENAME` (RFC 9051 §6.3.5).

/// Arguments de `RENAME`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Nom actuel.
    pub mailbox_name: String,
    /// Nouveau nom.
    pub new_mailbox_name: String,
}
