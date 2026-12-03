/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/actions/action_flags.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use crate::sieve::engine::compiler::{
    grammar::instruction::{CompilerState, Instruction},
    lexer::{word::Word, Token},
    CompileError, ErrorType, Value, VariableType,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EditFlags {
    pub action: Action,
    pub name: Option<VariableType>,
    pub flags: Box<[Value]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
#[repr(u8)]
pub(crate) enum Action {
    Set = 0,
    Add = 1,
    Remove = 2,
}

impl CompilerState<'_> {
    pub(crate) fn parse_flag_action(&mut self, word: Word) -> Result<(), CompileError> {
        let token_info = self.tokens.unwrap_next()?;
        let action = match word {
            Word::SetFlag => Action::Set,
            Word::AddFlag => Action::Add,
            // Seuls `setflag`, `addflag` et `removeflag` mènent ici.
            _ => Action::Remove,
        };

        let instruction = Instruction::EditFlags(Box::new(
            match (
                &token_info.token,
                self.tokens.peek().map(|r| r.map(|t| &t.token)),
            ) {
                (
                    Token::StringConstant(_),
                    Some(Ok(
                        Token::StringConstant(_) | Token::StringVariable(_) | Token::BracketOpen,
                    )),
                ) => EditFlags {
                    name: self.parse_variable_name(token_info, false)?.into(),
                    flags: self.parse_strings(false)?.into(),
                    action,
                },
                (Token::BracketOpen, _)
                | (
                    Token::StringConstant(_) | Token::StringVariable(_),
                    Some(Ok(Token::Semicolon)),
                ) => EditFlags {
                    name: None,
                    flags: self.parse_strings_token(token_info)?.into(),
                    action,
                },
                _ => {
                    return Err(token_info.custom(ErrorType::InvalidArguments));
                }
            },
        ));

        self.instructions.push(instruction);

        Ok(())
    }
}
