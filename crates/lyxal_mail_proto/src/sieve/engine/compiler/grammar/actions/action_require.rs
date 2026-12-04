/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/actions/action_require.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.
// Sous-lot 10e (conformité Pigeonhole) : `vacation-seconds` implique `vacation` (RFC 6131 §2).

use crate::sieve::engine::compiler::{
    grammar::{
        instruction::{CompilerState, Instruction},
        Capability,
    },
    lexer::{tokenizer::TokenInfo, Token},
    CompileError, ErrorType,
};

impl CompilerState<'_> {
    fn add_capability(
        &mut self,
        capabilities: &mut Vec<Capability>,
        capability: Capability,
        token_info: &TokenInfo,
    ) -> Result<(), CompileError> {
        // Lyxal : seules les extensions du profil sont acceptées (plan du lot 10, §5) ; toute
        // autre, connue ou non, est refusée à la compilation.
        if !self.compiler.allowed_capabilities.contains(&capability) {
            return Err(CompileError {
                line_num: token_info.line_num,
                line_pos: token_info.line_pos,
                error_type: ErrorType::UnsupportedCapability(capability),
            });
        }
        if !self.has_capability(&capability) {
            // `spamtestplus` comprend `spamtest` (RFC 5235 §3.2) ; Lyxal : `vacation-seconds`
            // comprend `vacation` (RFC 6131 §2, comme Pigeonhole).
            let parent_capability = match &capability {
                Capability::SpamTestPlus => Some(Capability::SpamTest),
                Capability::VacationSeconds => Some(Capability::Vacation),
                _ => None,
            };
            capabilities.push(capability.clone());
            self.block.capabilities.insert(capability);

            if let Some(capability) = parent_capability.filter(|c| !self.has_capability(c)) {
                capabilities.push(capability.clone());
                self.block.capabilities.insert(capability);
            }
        }
        Ok(())
    }

    pub(crate) fn parse_require(&mut self) -> Result<(), CompileError> {
        let mut capabilities = Vec::new();

        let token_info = self.tokens.unwrap_next()?;
        match token_info.token {
            Token::BracketOpen => loop {
                let token_info = self.tokens.unwrap_next()?;
                match token_info.token {
                    Token::StringConstant(ref value) => {
                        self.add_capability(
                            &mut capabilities,
                            Capability::parse(value.to_string().as_ref()),
                            &token_info,
                        )?;
                        let token_info = self.tokens.unwrap_next()?;
                        match token_info.token {
                            Token::Comma => (),
                            Token::BracketClose => break,
                            _ => {
                                return Err(token_info.expected("']' or ','"));
                            }
                        }
                    }
                    _ => {
                        return Err(token_info.expected("string"));
                    }
                }
            },
            Token::StringConstant(ref value) => {
                self.add_capability(
                    &mut capabilities,
                    Capability::parse(value.to_string().as_ref()),
                    &token_info,
                )?;
            }
            _ => {
                return Err(token_info.expected("'[' or string"));
            }
        }

        if !capabilities.is_empty() {
            if self.block.require_pos == usize::MAX {
                self.block.require_pos = self.instructions.len();
                self.instructions
                    .push(Instruction::Require(capabilities.into_boxed_slice()));
            } else if let Some(Instruction::Require(capabilties)) =
                self.instructions.get_mut(self.block.require_pos)
            {
                let mut merged = std::mem::take(capabilties).into_vec();
                merged.extend(capabilities);
                *capabilties = merged.into_boxed_slice();
            }
        }

        Ok(())
    }
}
