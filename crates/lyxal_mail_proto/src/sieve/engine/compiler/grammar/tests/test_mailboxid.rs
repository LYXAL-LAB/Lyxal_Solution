/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/tests/test_mailboxid.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use crate::sieve::engine::compiler::grammar::instruction::CompilerState;
use crate::sieve::engine::compiler::CompileError;
use crate::sieve::engine::compiler::Value;

use crate::sieve::engine::compiler::grammar::test::Test;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestMailboxIdExists {
    pub mailbox_ids: Box<[Value]>,
    pub is_not: bool,
}

impl CompilerState<'_> {
    pub(crate) fn parse_test_mailboxidexists(&mut self) -> Result<Test, CompileError> {
        Ok(Test::MailboxIdExists(Box::new(TestMailboxIdExists {
            mailbox_ids: self.parse_strings(false)?.into(),
            is_not: false,
        })))
    }
}
