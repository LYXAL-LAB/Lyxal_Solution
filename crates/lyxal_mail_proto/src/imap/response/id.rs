/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/protocol/id.rs`, commit
// 3adead9) ; le nom du logiciel est gardé (journal des connexions de `lyxal_auth`, plan §5.1)
// au lieu d'être réduit à une liste de logiciels connus ; réponse sans version du serveur.

//! `ID` (RFC 2971).

use super::ImapResponse;

/// Longueur maximale gardée du nom du logiciel, en caractères (plan §5.1).
pub const MAX_CLIENT_NAME_CHARS: usize = 64;

/// Arguments d'`ID`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Valeur du champ `name` (64 caractères au plus, caractères de commande retirés) ;
    /// `None` pour `ID NIL` ou sans champ `name`.
    pub client_name: Option<String>,
}

/// Réponse `* ID NIL` : le serveur ne se décrit pas (plan §3.2, aucune version annoncée).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Response;

impl ImapResponse for Response {
    fn serialize_into(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(b"* ID NIL\r\n");
    }
}
