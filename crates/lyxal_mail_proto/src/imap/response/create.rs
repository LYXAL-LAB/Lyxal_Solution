/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/create.rs`,
// commit 3adead9) ; étiquette portée par la requête ; attributs `USE` en liste (RFC 6154 §3).

//! `CREATE` (RFC 9051 §6.3.4) et `CREATE-SPECIAL-USE` (RFC 6154 §3).

use super::list::Attribute;

/// Arguments de `CREATE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Nom du dossier.
    pub mailbox_name: String,
    /// Attributs d'usage demandés (`USE (\Sent)`), sans doublon ; la session n'en accepte
    /// qu'un (rôle du dossier, lot 4) et répond `NO [USEATTR]` sinon.
    pub special_use: Vec<Attribute>,
}
