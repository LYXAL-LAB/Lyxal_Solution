/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `common/src/expr/tokenizer.rs` (commit 3adead9, option AGPL de la double licence) ; `matches`,
// `metric`, `system`, constantes nommées, durées et filtre des variables par contexte
// (`TokenMap`) non repris (décision J25) ; jetons de type `Token` locaux.

use super::{functions::lookup_function, BinaryOperator, Constant, SpamVariable, UnaryOperator};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
    Variable(SpamVariable),
    Global(Box<str>),
    Function {
        name: &'static str,
        id: u32,
        num_args: u32,
    },
    Constant(Constant),
    BinaryOperator(BinaryOperator),
    UnaryOperator(UnaryOperator),
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    Comma,
}

pub(crate) struct Tokenizer<'x> {
    input: &'x str,
    pos: usize,
    word_start: usize,
    word_end: usize,
    depth: u32,
    next_token: Option<Token>,
    has_number: bool,
    has_dot: bool,
    has_alpha: bool,
    is_start: bool,
    is_eof: bool,
}

impl<'x> Tokenizer<'x> {
    #[allow(clippy::should_implement_trait)]
    pub(crate) fn new(expr: &'x str) -> Self {
        Self {
            input: expr,
            pos: 0,
            word_start: 0,
            word_end: 0,
            depth: 0,
            next_token: None,
            has_number: false,
            has_dot: false,
            has_alpha: false,
            is_start: true,
            is_eof: false,
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub(crate) fn next(&mut self) -> Result<Option<Token>, String> {
        if let Some(token) = self.next_token.take() {
            return Ok(Some(token));
        } else if self.is_eof {
            return Ok(None);
        }

        while let Some(ch) = self.next_byte() {
            match ch {
                b'A'..=b'Z' | b'a'..=b'z' | b'_' | b'$' | b'0'..=b'9' | b'.' => {
                    self.push_word();
                    self.scan_word(ch);
                }
                b'}' => {
                    self.is_eof = true;
                    break;
                }
                b'-' if self.word().last().is_some_and(|c| *c == b'[') => {
                    self.push_word();
                }
                b':' if self.has_dot => {
                    self.push_word();
                }
                b']' if self.word().contains(&b'[') => {
                    self.push_word();
                }
                b'*' if self.word().last().is_some_and(|&c| c == b'[' || c == b'.') => {
                    self.push_word();
                }
                _ => {
                    let (prev_token, ch) = if !self.word().is_empty() {
                        self.is_start = false;
                        (self.parse_word()?.into(), ch)
                    } else {
                        (None, ch)
                    };
                    let token = match ch {
                        b'&' => {
                            if self.peek_byte() == Some(b'&') {
                                self.pos += 1;
                            }
                            Token::BinaryOperator(BinaryOperator::And)
                        }
                        b'|' => {
                            if self.peek_byte() == Some(b'|') {
                                self.pos += 1;
                            }
                            Token::BinaryOperator(BinaryOperator::Or)
                        }
                        b'!' => {
                            if self.peek_byte() == Some(b'=') {
                                self.pos += 1;
                                Token::BinaryOperator(BinaryOperator::Ne)
                            } else {
                                Token::UnaryOperator(UnaryOperator::Not)
                            }
                        }
                        b'^' => Token::BinaryOperator(BinaryOperator::Xor),
                        b'(' => {
                            self.depth += 1;
                            Token::OpenParen
                        }
                        b')' => {
                            if self.depth == 0 {
                                return Err("Unmatched close parenthesis".to_string());
                            }
                            self.depth -= 1;
                            Token::CloseParen
                        }
                        b'+' => Token::BinaryOperator(BinaryOperator::Add),
                        b'*' => Token::BinaryOperator(BinaryOperator::Multiply),
                        b'/' => Token::BinaryOperator(BinaryOperator::Divide),
                        b'-' => {
                            if self.is_start {
                                Token::UnaryOperator(UnaryOperator::Minus)
                            } else {
                                Token::BinaryOperator(BinaryOperator::Subtract)
                            }
                        }
                        b'=' => match self.peek_byte() {
                            Some(b'=') => {
                                self.pos += 1;
                                Token::BinaryOperator(BinaryOperator::Eq)
                            }
                            Some(b'>') => {
                                self.pos += 1;
                                Token::BinaryOperator(BinaryOperator::Ge)
                            }
                            Some(b'<') => {
                                self.pos += 1;
                                Token::BinaryOperator(BinaryOperator::Le)
                            }
                            _ => Token::BinaryOperator(BinaryOperator::Eq),
                        },
                        b'>' => match self.peek_byte() {
                            Some(b'=') => {
                                self.pos += 1;
                                Token::BinaryOperator(BinaryOperator::Ge)
                            }
                            _ => Token::BinaryOperator(BinaryOperator::Gt),
                        },
                        b'<' => match self.peek_byte() {
                            Some(b'=') => {
                                self.pos += 1;
                                Token::BinaryOperator(BinaryOperator::Le)
                            }
                            _ => Token::BinaryOperator(BinaryOperator::Lt),
                        },
                        b',' => Token::Comma,
                        b'[' => Token::OpenBracket,
                        b']' => Token::CloseBracket,
                        b' ' | b'\r' | b'\n' => {
                            if prev_token.is_some() {
                                return Ok(prev_token);
                            } else {
                                continue;
                            }
                        }
                        b'\"' | b'\'' => Token::Constant(Constant::String(self.parse_string(ch)?)),
                        _ => {
                            return Err(format!("Invalid character {:?}", char::from(ch),));
                        }
                    };
                    self.is_start = matches!(
                        token,
                        Token::OpenParen | Token::Comma | Token::BinaryOperator(_)
                    );

                    return if prev_token.is_some() {
                        self.next_token = Some(token);
                        Ok(prev_token)
                    } else {
                        Ok(Some(token))
                    };
                }
            }
        }

        if self.depth > 0 {
            Err("Unmatched open parenthesis".to_string())
        } else if !self.word().is_empty() {
            self.parse_word().map(Some)
        } else {
            Ok(None)
        }
    }

    fn next_byte(&mut self) -> Option<u8> {
        let ch = *self.input.as_bytes().get(self.pos)?;
        self.pos += 1;
        Some(ch)
    }

    fn peek_byte(&self) -> Option<u8> {
        self.input.as_bytes().get(self.pos).copied()
    }

    fn word(&self) -> &'x [u8] {
        self.input
            .as_bytes()
            .get(self.word_start..self.word_end)
            .unwrap_or_default()
    }

    fn push_word(&mut self) {
        if self.word_start == self.word_end {
            self.word_start = self.pos - 1;
        }
        self.word_end = self.pos;
    }

    fn scan_word(&mut self, first: u8) {
        self.mark_word_class(first);
        while let Some(&ch) = self.input.as_bytes().get(self.pos) {
            if !self.mark_word_class(ch) {
                break;
            }
            self.pos += 1;
        }
        self.word_end = self.pos;
    }

    fn mark_word_class(&mut self, ch: u8) -> bool {
        match ch {
            b'A'..=b'Z' | b'a'..=b'z' | b'_' | b'$' => self.has_alpha = true,
            b'0'..=b'9' => self.has_number = true,
            b'.' => self.has_dot = true,
            _ => return false,
        }
        true
    }

    fn clear_word(&mut self) {
        self.word_end = self.word_start;
    }

    fn parse_string(&mut self, stop_ch: u8) -> Result<Box<str>, String> {
        let start = self.pos;
        let mut last_ch = 0;
        let mut translate = false;

        while let Some(ch) = self.next_byte() {
            if last_ch != b'\\' {
                if ch == stop_ch {
                    let raw = self.input.get(start..self.pos - 1);
                    return match raw {
                        Some(raw) if !translate => Ok(Box::from(raw)),
                        Some(raw) => String::from_utf8(unescape(raw.as_bytes()))
                            .map(String::into_boxed_str)
                            .map_err(|_| "Invalid UTF-8".into()),
                        None => Err("Invalid UTF-8".into()),
                    };
                }
            } else if matches!(ch, b'n' | b'r' | b't') {
                translate = true;
            }
            last_ch = ch;
        }

        Err("Unterminated string".to_string())
    }

    fn parse_word(&mut self) -> Result<Token, String> {
        let word = self
            .input
            .get(self.word_start..self.word_end)
            .unwrap_or_default();
        let has_number = self.has_number;
        let has_alpha = self.has_alpha;
        let has_dot = self.has_dot;
        self.clear_word();
        self.has_alpha = false;
        self.has_number = false;
        self.has_dot = false;

        if has_number && !has_alpha {
            if has_dot {
                word.parse::<f64>()
                    .map(|f| Token::Constant(Constant::Float(f)))
                    .map_err(|_| format!("Invalid float value {}", word,))
            } else {
                word.parse::<i64>()
                    .map(|i| Token::Constant(Constant::Integer(i)))
                    .map_err(|_| format!("Invalid integer value {}", word,))
            }
        } else if let Some(value) = match word {
            "true" => Some(1),
            "false" => Some(0),
            _ => None,
        } {
            Ok(Token::Constant(Constant::Integer(value)))
        } else if let Some(variable) = word.strip_prefix('$').filter(|s| !s.is_empty()) {
            Ok(Token::Global(variable.into()))
        } else if let Some((id, function)) = lookup_function(word) {
            Ok(Token::Function {
                name: function.name,
                id,
                num_args: function.num_args,
            })
        } else if let Some(variable) = SpamVariable::parse(word) {
            Ok(Token::Variable(variable))
        } else {
            Err(format!("Invalid variable or function {word:?}"))
        }
    }
}

fn unescape(raw: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(raw.len());
    let mut last_ch = 0;
    for &ch in raw {
        if last_ch != b'\\' {
            buf.push(ch);
        } else {
            buf.push(match ch {
                b'n' => b'\n',
                b'r' => b'\r',
                b't' => b'\t',
                _ => ch,
            });
        }
        last_ch = ch;
    }
    buf
}
