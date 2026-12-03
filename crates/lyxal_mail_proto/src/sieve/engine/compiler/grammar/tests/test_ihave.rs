/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/tests/test_ihave.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use crate::sieve::engine::compiler::grammar::instruction::{CompilerState, Instruction};
use crate::sieve::engine::compiler::grammar::Capability;
use crate::sieve::engine::compiler::CompileError;
use crate::sieve::engine::compiler::Value;

use crate::sieve::engine::compiler::grammar::test::Test;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestIhave {
    pub capabilities: Box<[Capability]>,
    pub is_not: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Error {
    pub message: Value,
}

impl CompilerState<'_> {
    pub(crate) fn parse_test_ihave(&mut self) -> Result<Test, CompileError> {
        Ok(Test::Ihave(Box::new(TestIhave {
            capabilities: self
                .parse_static_strings()?
                .into_iter()
                .map(|n| n.into())
                .collect(),
            is_not: false,
        })))
    }

    pub(crate) fn parse_error(&mut self) -> Result<(), CompileError> {
        let cmd = Instruction::Error(Box::new(Error {
            message: self.parse_string()?,
        }));
        self.instructions.push(cmd);
        Ok(())
    }
}
