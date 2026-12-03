/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a, décision V9) : moteur `regex` (temps linéaire, sans
// retour arrière) au lieu de `fancy-regex` ; une référence arrière ou une assertion de
// contexte est refusée par `regex` à la construction (à la compilation du script pour un motif
// constant ; motif sans correspondance pour un motif calculé à l'exécution).

use regex::{Error, Regex, RegexBuilder};

/// Taille du programme compilé et du cache de l'automate d'un motif.
const SIZE_LIMIT: usize = 1 << 20;
/// Profondeur d'imbrication des groupes d'un motif.
const NEST_LIMIT: u32 = 64;

pub(crate) fn build(pattern: &str) -> Result<Regex, Error> {
    RegexBuilder::new(pattern)
        .size_limit(SIZE_LIMIT)
        .dfa_size_limit(SIZE_LIMIT)
        .nest_limit(NEST_LIMIT)
        .build()
}

pub(crate) fn compile(pattern: &str) -> Option<Regex> {
    build(pattern).ok()
}
