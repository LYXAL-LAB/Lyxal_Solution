/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/tests/test_specialuse.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use crate::sieve::engine::compiler::{
    grammar::instruction::CompilerState, lexer::Token, CompileError, Value,
};

use crate::sieve::engine::compiler::grammar::test::Test;

/*
   Usage:  specialuse_exists [<mailbox: string>]
                             <special-use-attrs: string-list>
*/

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestSpecialUseExists {
    pub mailbox: Option<Value>,
    pub attributes: Box<[Value]>,
    pub is_not: bool,
}

impl CompilerState<'_> {
    pub(crate) fn parse_test_specialuseexists(&mut self) -> Result<Test, CompileError> {
        let mut maybe_attributes = self.parse_strings(false)?;

        match self.tokens.peek().map(|r| r.map(|t| &t.token)) {
            Some(Ok(Token::StringConstant(_) | Token::StringVariable(_) | Token::BracketOpen)) => {
                if maybe_attributes.len() == 1 {
                    Ok(Test::SpecialUseExists(Box::new(TestSpecialUseExists {
                        mailbox: maybe_attributes.pop(),
                        attributes: self.parse_strings(false)?.into(),
                        is_not: false,
                    })))
                } else {
                    Err(self.tokens.unwrap_next()?.expected("string"))
                }
            }
            _ => Ok(Test::SpecialUseExists(Box::new(TestSpecialUseExists {
                mailbox: None,
                attributes: maybe_attributes.into(),
                is_not: false,
            }))),
        }
    }
}
