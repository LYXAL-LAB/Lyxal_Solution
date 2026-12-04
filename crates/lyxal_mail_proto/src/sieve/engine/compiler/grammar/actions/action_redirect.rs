/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/actions/action_redirect.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.
// Sous-lot 10e (conformité Pigeonhole) : paramètres DSN (`redirect-dsn`) et délai de remise (`redirect-deliverby`)
// retirés : seule l'étiquette `:copy` est lue.

use crate::sieve::engine::compiler::{
    grammar::{
        instruction::{CompilerState, Instruction},
        Capability,
    },
    lexer::{word::Word, Token},
    CompileError, Value,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Redirect {
    pub copy: bool,
    pub address: Value,
}

impl CompilerState<'_> {
    pub(crate) fn parse_redirect(&mut self) -> Result<(), CompileError> {
        // Lyxal : ni paramètres DSN (`redirect-dsn`) ni délai de remise (`redirect-deliverby`),
        // hors du profil (plan du lot 10, §5.2) : leurs étiquettes sont inconnues.
        let address;
        let mut copy = false;

        loop {
            let token_info = self.tokens.unwrap_next()?;
            match token_info.token {
                Token::Tag(Word::Copy) => {
                    self.validate_argument(
                        1,
                        Capability::Copy.into(),
                        token_info.line_num,
                        token_info.line_pos,
                    )?;
                    copy = true;
                }
                _ => {
                    address = self.parse_string_token(token_info)?;
                    break;
                }
            }
        }

        self.instructions
            .push(Instruction::Redirect(Box::new(Redirect { address, copy })));
        Ok(())
    }
}
