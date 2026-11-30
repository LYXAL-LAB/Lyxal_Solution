/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/store.rs`,
// commit 3adead9) ; les réponses `FETCH` de `STORE` sont écrites par `fetch` ; forme `UID`
// notée.

//! `STORE` (RFC 9051 §6.4.6, RFC 7162 §3.1.3).

use crate::imap::{Flag, Sequence};

/// Arguments de `STORE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Messages désignés (numéros de séquence, ou UID si `is_uid`).
    pub sequence_set: Sequence,
    /// Opération.
    pub operation: Operation,
    /// `.SILENT` : pas de réponse `FETCH`.
    pub is_silent: bool,
    /// Drapeaux, sans doublon.
    pub flags: Vec<Flag>,
    /// `UNCHANGEDSINCE` (RFC 7162).
    pub unchanged_since: Option<u64>,
    /// Forme `UID STORE`.
    pub is_uid: bool,
}

/// Opération de `STORE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// `FLAGS` : remplacement.
    Set,
    /// `+FLAGS` : ajout.
    Add,
    /// `-FLAGS` : retrait.
    Clear,
}
