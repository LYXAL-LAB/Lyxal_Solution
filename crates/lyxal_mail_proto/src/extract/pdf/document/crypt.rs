/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9c du programme courrier) : porté de Stalwart `text-extract`
// (`src/pdf/document/crypt.rs`, commit 3adead9, option AGPL de la double licence) ; le
// déchiffrement n'est pas porté (module `pdf/crypt` de Stalwart : RC4, AES-CBC, MD5 et SHA-2 hors
// de `lyxal_crypto`, plan du lot 9 §4, décisions R5 et Q5) : seule reste la détection d'un
// document chiffré, refusé et compté par l'appelant.

use super::{table::Table, Document, OpenError};
use crate::extract::pdf::object::{Dict, Object};

impl<'a> Document<'a> {
    /// Refuse un document qui déclare un dictionnaire `/Encrypt` (aucun déchiffrement).
    pub(super) fn check_crypt(
        &self,
        table: &Table<'_>,
        trailers: &[Dict<'a>],
    ) -> Result<(), OpenError> {
        let Some(encrypt) = trailers.iter().find_map(|trailer| trailer.get(b"Encrypt")) else {
            return Ok(());
        };
        match self.resolve_in(table, encrypt) {
            Object::Null => Ok(()),
            _ => Err(OpenError::Encrypted),
        }
    }
}
