/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/tests/test_mailbox.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use crate::sieve::engine::compiler::{
    grammar::{instruction::CompilerState, test::Test},
    CompileError, Value,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestMailboxExists {
    pub mailbox_names: Box<[Value]>,
    pub is_not: bool,
}

impl CompilerState<'_> {
    pub(crate) fn parse_test_mailboxexists(&mut self) -> Result<Test, CompileError> {
        Ok(Test::MailboxExists(Box::new(TestMailboxExists {
            mailbox_names: self.parse_strings(false)?.into(),
            is_not: false,
        })))
    }
}
