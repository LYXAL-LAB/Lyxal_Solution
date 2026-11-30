/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/namespace.rs`,
// commit 3adead9) ; espace personnel seul (dossiers partagés écartés, décision I19).

//! `NAMESPACE` (RFC 2342, RFC 9051 §6.3.10).

use super::ImapResponse;

/// Réponse `* NAMESPACE (("" "/")) NIL NIL` : espace personnel seul, délimiteur `/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Response;

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(b"* NAMESPACE ((\"\" \"/\")) NIL NIL\r\n");
    }
}
