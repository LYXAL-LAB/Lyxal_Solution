/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/bytecode/mod.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

pub(crate) mod cursor;
pub(crate) mod emit;
pub(crate) mod header_id;
pub(crate) mod ops;
pub(crate) mod rec;
pub(crate) mod verify;

pub(crate) const REC_LEN: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Corrupt;

pub(crate) type Decoded<T> = Result<T, Corrupt>;
