/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/delete.rs`,
// commit 3adead9) ; étiquette portée par la requête.

//! `DELETE` (RFC 9051 §6.3.4).

/// Arguments de `DELETE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Nom du dossier.
    pub mailbox_name: String,
}
