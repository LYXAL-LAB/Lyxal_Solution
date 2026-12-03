/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/grammar/test.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use super::{
    actions::action_vacation::TestVacation,
    instruction::{CompilerState, Instruction},
    tests::{
        test_address::TestAddress,
        test_body::TestBody,
        test_date::{TestCurrentDate, TestDate},
        test_duplicate::TestDuplicate,
        test_envelope::TestEnvelope,
        test_exists::TestExists,
        test_hasflag::TestHasFlag,
        test_header::TestHeader,
        test_ihave::TestIhave,
        test_mailbox::TestMailboxExists,
        test_mailboxid::TestMailboxIdExists,
        test_size::TestSize,
        test_spamtest::{TestSpamTest, TestVirusTest},
        test_specialuse::TestSpecialUseExists,
        test_string::TestString,
    },
    Capability, Invalid,
};
use crate::sieve::engine::compiler::{
    lexer::{tokenizer::TokenInfo, word::Word, Token},
    CompileError, ErrorType,
};

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Test {
    True = 0,
    False = 1,
    Address(Box<TestAddress>) = 2,
    Envelope(Box<TestEnvelope>) = 3,
    Exists(Box<TestExists>) = 4,
    Header(Box<TestHeader>) = 5,
    Size(Box<TestSize>) = 6,
    Invalid(Box<Invalid>) = 7,

    // RFC 5173
    Body(Box<TestBody>) = 8,

    // RFC 5260
    Date(Box<TestDate>) = 10,
    CurrentDate(Box<TestCurrentDate>) = 11,

    // RFC 7352
    Duplicate(Box<TestDuplicate>) = 12,

    // RFC 5229 & RFC 5183
    String(Box<TestString>) = 13,
    Environment(Box<TestString>) = 14,

    // RFC 5463
    Ihave(Box<TestIhave>) = 18,

    // RFC 5232
    HasFlag(Box<TestHasFlag>) = 19,

    // RFC 5490
    MailboxExists(Box<TestMailboxExists>) = 20,

    // RFC 9042
    MailboxIdExists(Box<TestMailboxIdExists>) = 23,

    // RFC 5235
    SpamTest(Box<TestSpamTest>) = 24,
    VirusTest(Box<TestVirusTest>) = 25,

    // RFC 8579
    SpecialUseExists(Box<TestSpecialUseExists>) = 26,

    // RFC 5230
    Vacation(Box<TestVacation>) = 27,

    // Only test
    #[cfg(feature = "sieve-testsuite")]
    TestCmd(Box<TestCommand>) = 0x7f,
}

#[cfg(feature = "sieve-testsuite")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestCommand {
    pub(crate) arguments: Box<[crate::sieve::engine::compiler::Value]>,
    pub(crate) is_not: bool,
}

#[derive(Debug)]
struct Block {
    is_all: bool,
    is_not: bool,
    p_count: u32,
    jmps: Vec<usize>,
}

impl CompilerState<'_> {
    pub(crate) fn parse_test(&mut self) -> Result<(), CompileError> {
        let mut block_stack: Vec<Block> = Vec::new();
        let mut block = Block {
            is_all: false,
            is_not: false,
            p_count: 0,
            jmps: Vec::new(),
        };
        let mut is_not = false;

        loop {
            let token_info = self.tokens.unwrap_next()?;
            self.reset_param_check();
            let test: Instruction =
                match token_info.token {
                    Token::Comma
                        if !block_stack.is_empty()
                            && matches!(self.instructions.last(), Some(Instruction::Test(_)))
                            && matches!(
                                self.tokens.peek(),
                                Some(Ok(TokenInfo {
                                    token: Token::Identifier(_) | Token::Unknown(_),
                                    ..
                                }))
                            ) =>
                    {
                        is_not = block.is_not;
                        block.jmps.push(self.instructions.len());
                        self.instructions.push(if block.is_all {
                            Instruction::Jz(u32::MAX)
                        } else {
                            Instruction::Jnz(u32::MAX)
                        });
                        continue;
                    }
                    Token::ParenthesisOpen => {
                        block.p_count += 1;
                        continue;
                    }
                    Token::ParenthesisClose => {
                        if block.p_count > 0 {
                            block.p_count -= 1;
                            continue;
                        } else if let Some(prev_block) = block_stack.pop() {
                            let cur_pos = self.instructions.len();
                            for jmp_pos in block.jmps {
                                if let Instruction::Jnz(jmp_pos) | Instruction::Jz(jmp_pos) =
                                    &mut self.instructions[jmp_pos]
                                {
                                    *jmp_pos = cur_pos as u32;
                                }
                            }

                            block = prev_block;
                            is_not = block.is_not;
                            if block_stack.is_empty() {
                                break;
                            } else {
                                continue;
                            }
                        } else {
                            return Err(token_info.expected("test name"));
                        }
                    }
                    Token::Identifier(Word::Not) => {
                        if !matches!(
                            self.tokens.peek(),
                            Some(Ok(TokenInfo {
                                token: Token::Identifier(_) | Token::Unknown(_),
                                ..
                            }))
                        ) {
                            return Err(token_info.expected("test name"));
                        }
                        is_not = !is_not;
                        continue;
                    }
                    Token::Identifier(word @ (Word::AnyOf | Word::AllOf)) => {
                        if block_stack.len() < self.tokens.compiler.max_nested_tests {
                            self.tokens.expect_token(Token::ParenthesisOpen)?;
                            block_stack.push(block);
                            let (is_all, block_is_not) = if word == Word::AllOf {
                                if !is_not {
                                    (true, false)
                                } else {
                                    (false, true)
                                }
                            } else if !is_not {
                                (false, false)
                            } else {
                                (true, true)
                            };
                            block = Block {
                                is_all,
                                is_not: block_is_not,
                                p_count: 0,
                                jmps: Vec::new(),
                            };
                            is_not = block_is_not;
                            continue;
                        } else {
                            return Err(CompileError {
                                line_num: token_info.line_num,
                                line_pos: token_info.line_pos,
                                error_type: ErrorType::TooManyNestedTests,
                            });
                        }
                    }
                    Token::Identifier(Word::True) => if !is_not {
                        Test::True
                    } else {
                        is_not = false;
                        Test::False
                    }
                    .into(),
                    Token::Identifier(Word::False) => if !is_not {
                        Test::False
                    } else {
                        is_not = false;
                        Test::True
                    }
                    .into(),
                    Token::Identifier(Word::Address) => self.parse_test_address()?.into(),
                    Token::Identifier(Word::Envelope) => {
                        self.validate_argument(
                            0,
                            Capability::Envelope.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_envelope()?.into()
                    }
                    Token::Identifier(Word::Header) => self.parse_test_header()?.into(),
                    Token::Identifier(Word::Size) => self.parse_test_size()?.into(),
                    Token::Identifier(Word::Exists) => self.parse_test_exists()?.into(),

                    // RFC 5173
                    Token::Identifier(Word::Body) => {
                        self.validate_argument(
                            0,
                            Capability::Body.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_body()?.into()
                    }

                    // RFC 5260
                    Token::Identifier(Word::Date) => {
                        self.validate_argument(
                            0,
                            Capability::Date.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_date()?.into()
                    }
                    Token::Identifier(Word::CurrentDate) => {
                        self.validate_argument(
                            0,
                            Capability::Date.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_currentdate()?.into()
                    }

                    // RFC 7352
                    Token::Identifier(Word::Duplicate) => {
                        self.validate_argument(
                            0,
                            Capability::Duplicate.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_duplicate()?.into()
                    }

                    // RFC 5229
                    Token::Identifier(Word::String) => {
                        self.validate_argument(
                            0,
                            Capability::Variables.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_string()?.into()
                    }

                    // RFC 5183
                    Token::Identifier(Word::Environment) => {
                        self.validate_argument(
                            0,
                            Capability::Environment.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_environment()?.into()
                    }

                    // RFC 5463
                    Token::Identifier(Word::Ihave) => {
                        self.validate_argument(
                            0,
                            Capability::Ihave.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_ihave()?.into()
                    }

                    // RFC 5232
                    Token::Identifier(Word::HasFlag) => {
                        self.validate_argument(
                            0,
                            Capability::Imap4Flags.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_hasflag()?.into()
                    }

                    // RFC 5490
                    Token::Identifier(Word::MailboxExists) => {
                        self.validate_argument(
                            0,
                            Capability::Mailbox.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_mailboxexists()?.into()
                    }

                    // RFC 9042
                    Token::Identifier(Word::MailboxIdExists) => {
                        self.validate_argument(
                            0,
                            Capability::MailboxId.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_mailboxidexists()?.into()
                    }

                    // RFC 5235
                    Token::Identifier(Word::SpamTest) => {
                        self.validate_argument(
                            0,
                            Capability::SpamTest.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_spamtest()?.into()
                    }
                    Token::Identifier(Word::VirusTest) => {
                        self.validate_argument(
                            0,
                            Capability::VirusTest.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_virustest()?.into()
                    }

                    // RFC 8579
                    Token::Identifier(Word::SpecialUseExists) => {
                        self.validate_argument(
                            0,
                            Capability::SpecialUse.into(),
                            token_info.line_num,
                            token_info.line_pos,
                        )?;
                        self.parse_test_specialuseexists()?.into()
                    }

                    Token::Identifier(word) => {
                        self.ignore_test()?;
                        Test::Invalid(Box::new(Invalid {
                            name: word.to_string(),
                            line_num: token_info.line_num as u32,
                            line_pos: (token_info.line_pos) as u32,
                        }))
                        .into()
                    }
                    #[cfg(feature = "sieve-testsuite")]
                    Token::Unknown(name) if name.contains("test") => {
                        use crate::sieve::engine::compiler::Value;

                        let mut arguments = Vec::new();
                        arguments.push(self.text(&name));
                        while !matches!(
                            self.tokens.peek().map(|r| r.map(|t| &t.token)),
                            Some(Ok(Token::Comma
                                | Token::ParenthesisClose
                                | Token::CurlyOpen))
                        ) {
                            let token_info = self.tokens.unwrap_next()?;
                            arguments.push(match token_info.token {
                                Token::BracketOpen => {
                                    self.testsuite_list(&mut arguments)?;
                                    continue;
                                }
                                Token::StringConstant(s) => self.intern_raw(s.into()),
                                Token::StringVariable(s) => self
                                    .tokenize_string(&s, true)
                                    .map_err(|error_type| CompileError {
                                        line_num: 0,
                                        line_pos: 0,
                                        error_type,
                                    })?,
                                Token::Number(n) => Value::Number(
                                    crate::sieve::engine::compiler::Number::Integer(n as i64),
                                ),
                                Token::Identifier(s) => self.text(s.to_string()),
                                Token::Tag(s) => self.text(format!(":{s}")),
                                Token::Unknown(s) => self.text(s),
                                _ => {
                                    return Err(CompileError {
                                        line_num: token_info.line_num,
                                        line_pos: token_info.line_pos,
                                        error_type: ErrorType::InvalidArguments,
                                    });
                                }
                            });
                        }
                        Test::TestCmd(Box::new(TestCommand {
                            arguments: arguments.into(),
                            is_not: false,
                        }))
                        .into()
                    }
                    Token::Unknown(name) => {
                        self.ignore_test()?;
                        Test::Invalid(Box::new(Invalid {
                            name,
                            line_num: token_info.line_num as u32,
                            line_pos: (token_info.line_pos) as u32,
                        }))
                        .into()
                    }
                    _ => return Err(token_info.expected("test name")),
                };

            while block.p_count > 0 {
                self.tokens.expect_token(Token::ParenthesisClose)?;
                block.p_count -= 1;
            }

            self.instructions
                .push(if !is_not { test } else { test.set_not() });

            if block_stack.is_empty() {
                break;
            }
        }

        self.instructions.push(Instruction::Jz(u32::MAX));
        Ok(())
    }
}

impl From<Test> for Instruction {
    fn from(test: Test) -> Self {
        Instruction::Test(Box::new(test))
    }
}

impl Instruction {
    pub fn set_not(mut self) -> Self {
        if let Instruction::Test(test) = &mut self {
            match &mut **test {
                Test::True => return Instruction::Test(Box::new(Test::False)),
                Test::False => return Instruction::Test(Box::new(Test::True)),
                Test::Address(op) => {
                    op.is_not = true;
                }
                Test::Envelope(op) => {
                    op.is_not = true;
                }
                Test::Exists(op) => {
                    op.is_not = true;
                }
                Test::Header(op) => {
                    op.is_not = true;
                }
                Test::Size(op) => {
                    op.is_not = true;
                }
                Test::Body(op) => {
                    op.is_not = true;
                }
                Test::Date(op) => {
                    op.is_not = true;
                }
                Test::CurrentDate(op) => {
                    op.is_not = true;
                }
                Test::Duplicate(op) => {
                    op.is_not = true;
                }
                Test::String(op) | Test::Environment(op) => {
                    op.is_not = true;
                }
                Test::Ihave(op) => {
                    op.is_not = true;
                }
                Test::HasFlag(op) => {
                    op.is_not = true;
                }
                Test::MailboxExists(op) => {
                    op.is_not = true;
                }
                Test::MailboxIdExists(op) => {
                    op.is_not = true;
                }
                Test::SpamTest(op) => {
                    op.is_not = true;
                }
                Test::VirusTest(op) => {
                    op.is_not = true;
                }
                Test::SpecialUseExists(op) => {
                    op.is_not = true;
                }
                #[cfg(feature = "sieve-testsuite")]
                Test::TestCmd(op) => {
                    op.is_not = true;
                }
                Test::Vacation(_) | Test::Invalid(_) => {}
            }
        }
        self
    }
}
