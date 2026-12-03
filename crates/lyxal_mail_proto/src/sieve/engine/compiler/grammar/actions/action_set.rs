/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/actions/action_set.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use crate::sieve::engine::compiler::{
    grammar::instruction::{CompilerState, Instruction},
    lexer::{tokenizer::TokenInfo, word::Word, Token},
    CompileError, ErrorType, Value, VariableType,
};

#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Modifier {
    Lower = 0,
    Upper = 1,
    LowerFirst = 2,
    UpperFirst = 3,
    QuoteWildcard = 4,
    QuoteRegex = 5,
    EncodeUrl = 6,
    Length = 7,
    Replace(Box<Replacement>) = 8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Replacement {
    pub find: Value,
    pub replace: Value,
}

impl Modifier {
    pub fn order(&self) -> usize {
        match self {
            Modifier::Lower => 41,
            Modifier::Upper => 40,
            Modifier::LowerFirst => 31,
            Modifier::UpperFirst => 30,
            Modifier::QuoteWildcard => 20,
            Modifier::QuoteRegex => 21,
            Modifier::EncodeUrl => 15,
            Modifier::Length => 10,
            Modifier::Replace(_) => 40,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Set {
    pub modifiers: Box<[Modifier]>,
    pub name: VariableType,
    pub value: Value,
}

impl CompilerState<'_> {
    pub(crate) fn parse_set(&mut self) -> Result<(), CompileError> {
        let mut modifiers = Vec::new();
        let mut name = None;
        let mut is_local = false;
        let value;

        loop {
            let token_info = self.tokens.unwrap_next()?;
            match token_info.token {
                Token::Tag(
                    word @ (Word::Lower
                    | Word::Upper
                    | Word::LowerFirst
                    | Word::UpperFirst
                    | Word::QuoteWildcard
                    | Word::QuoteRegex
                    | Word::Length
                    | Word::EncodeUrl),
                ) => {
                    let modifier = word.into();
                    if !modifiers.contains(&modifier) {
                        modifiers.push(modifier);
                    }
                }
                Token::Tag(Word::Replace) => {
                    let find = self.tokens.unwrap_next()?;
                    let replace = self.tokens.unwrap_next()?;
                    modifiers.push(Modifier::Replace(Box::new(Replacement {
                        find: self.parse_string_token(find)?,
                        replace: self.parse_string_token(replace)?,
                    })));
                }
                Token::Tag(Word::Local) => {
                    is_local = true;
                }
                _ => {
                    if name.is_none() {
                        name = self.parse_variable_name(token_info, is_local)?.into();
                    } else {
                        value = self.parse_string_token(token_info)?;
                        break;
                    }
                }
            }
        }

        modifiers.sort_unstable_by_key(|m| std::cmp::Reverse(m.order()));

        self.instructions.push(Instruction::Set(Box::new(Set {
            modifiers: modifiers.into(),
            name: self.required(name)?,
            value,
        })));
        Ok(())
    }

    pub(crate) fn parse_variable_name(
        &mut self,
        token_info: TokenInfo,
        register_as_local: bool,
    ) -> Result<VariableType, CompileError> {
        match token_info.token {
            Token::StringConstant(value) => self
                .register_variable(value.into_string(), register_as_local)
                .map_err(|error_type| CompileError {
                    line_num: token_info.line_num,
                    line_pos: token_info.line_pos,
                    error_type,
                }),
            _ => Err(token_info.custom(ErrorType::ExpectedConstantString)),
        }
    }

    pub(crate) fn register_variable(
        &mut self,
        name: String,
        register_as_local: bool,
    ) -> Result<VariableType, ErrorType> {
        let name = name.to_lowercase();
        if let Some((namespace, part)) = name.split_once('.') {
            // Lyxal : seul l'espace de noms `global` (RFC 6609 §3.5) est reconnu.
            if namespace == "global" {
                Ok(VariableType::Global(part.to_string()))
            } else {
                Err(ErrorType::InvalidNamespace(namespace.to_string()))
            }
        } else {
            Ok(if !self.is_var_global(&name) {
                VariableType::Local(self.register_local_var(name, register_as_local))
            } else {
                VariableType::Global(name)
            })
        }
    }
}

impl From<Word> for Modifier {
    fn from(word: Word) -> Self {
        match word {
            Word::Lower => Modifier::Lower,
            Word::Upper => Modifier::Upper,
            Word::LowerFirst => Modifier::LowerFirst,
            Word::UpperFirst => Modifier::UpperFirst,
            Word::QuoteWildcard => Modifier::QuoteWildcard,
            Word::QuoteRegex => Modifier::QuoteRegex,
            Word::Length => Modifier::Length,
            // Seuls les mots des modificateurs mènent ici (`:encodeurl` en dernier).
            _ => Modifier::EncodeUrl,
        }
    }
}

pub(crate) const MODIFIER_LOWER: u8 = 0;
pub(crate) const MODIFIER_UPPER: u8 = 1;
pub(crate) const MODIFIER_LOWER_FIRST: u8 = 2;
pub(crate) const MODIFIER_UPPER_FIRST: u8 = 3;
pub(crate) const MODIFIER_QUOTE_WILDCARD: u8 = 4;
pub(crate) const MODIFIER_QUOTE_REGEX: u8 = 5;
pub(crate) const MODIFIER_ENCODE_URL: u8 = 6;
pub(crate) const MODIFIER_LENGTH: u8 = 7;
pub(crate) const MODIFIER_REPLACE: u8 = 8;

impl Modifier {
    pub(crate) fn code(&self) -> u8 {
        match self {
            Modifier::Lower => MODIFIER_LOWER,
            Modifier::Upper => MODIFIER_UPPER,
            Modifier::LowerFirst => MODIFIER_LOWER_FIRST,
            Modifier::UpperFirst => MODIFIER_UPPER_FIRST,
            Modifier::QuoteWildcard => MODIFIER_QUOTE_WILDCARD,
            Modifier::QuoteRegex => MODIFIER_QUOTE_REGEX,
            Modifier::EncodeUrl => MODIFIER_ENCODE_URL,
            Modifier::Length => MODIFIER_LENGTH,
            Modifier::Replace(_) => MODIFIER_REPLACE,
        }
    }
}
