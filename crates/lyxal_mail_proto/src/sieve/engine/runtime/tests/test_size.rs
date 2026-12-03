/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/tests/test_size.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use super::TestResult;
use crate::sieve::engine::{bytecode::ops, Context};

impl Context<'_> {
    pub(crate) fn test_size(&self, test: &ops::TestSize) -> TestResult {
        let size = self.message_size as u64;
        let result = if test.over {
            size > test.limit
        } else {
            size < test.limit
        };
        TestResult::Bool(result ^ test.is_not)
    }
}
