/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/compiler/mod.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use self::{
    grammar::Capability,
    lexer::{tokenizer::TokenInfo, StringConstant},
};
use crate::sieve::engine::{
    runtime::{tests::glob::CompiledGlob, RuntimeError},
    Compiler,
};
use ahash::AHashSet;
use mail_parser::HeaderName;
use std::{borrow::Cow, fmt::Display};

pub(crate) mod emit;
pub mod grammar;
pub mod lexer;

#[derive(Debug)]
pub struct CompileError {
    line_num: usize,
    line_pos: usize,
    error_type: ErrorType,
}

#[derive(Debug)]
pub enum ErrorType {
    InvalidCharacter(u8),
    InvalidNumber(String),
    InvalidMatchVariable(usize),
    InvalidUnicodeSequence(u32),
    InvalidNamespace(String),
    InvalidRegex(String),
    InvalidHeaderName,
    InvalidArguments,
    InvalidEnvelope(String),
    UnterminatedString,
    UnterminatedComment,
    UnterminatedMultiline,
    UnterminatedBlock,
    ScriptTooLong,
    StringTooLong,
    VariableTooLong,
    VariableIsLocal(String),
    HeaderTooLong,
    ExpectedConstantString,
    UnexpectedToken {
        expected: Cow<'static, str>,
        found: String,
    },
    UnexpectedEOF,
    GlobalIncludeRefused,
    TooManyNestedBlocks,
    TooManyNestedTests,
    TooManyNestedForEveryParts,
    TooManyIncludes,
    LabelAlreadyDefined(String),
    LabelUndefined(String),
    BreakOutsideLoop,
    ExtractTextOutsideLoop,
    DuplicatedParameter,
    UndeclaredCapability(Capability),
    UnsupportedCapability(Capability),
    MissingTag(Cow<'static, str>),
}

impl Default for Compiler {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Value {
    Text(ConstantId) = 0,
    Number(Number) = 1,
    Variable(VariableType) = 2,
    Regex(Regex) = 3,
    Glob(Glob) = 4,
    Header(HeaderName<'static>) = 5,
    List(Box<[Value]>) = 6,
}

#[derive(Debug)]
pub(crate) enum RawValue {
    Text(String),
    Number(Number),
    Value(Value),
}

impl From<StringConstant> for RawValue {
    fn from(value: StringConstant) -> Self {
        match value {
            StringConstant::String(text) => RawValue::Text(text),
            StringConstant::Number(number) => RawValue::Number(number),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ConstantId(u32);

impl ConstantId {
    #[inline(always)]
    pub(crate) fn new(index: usize) -> Self {
        ConstantId(index as u32)
    }

    #[inline(always)]
    pub(crate) fn index(&self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone)]
pub struct Regex {
    pub expr: String,
}

#[derive(Debug, Clone)]
pub struct Glob {
    pub(crate) glob: CompiledGlob,
    pub expr: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum VariableType {
    Local(u16) = 0,
    Match(u8) = 1,
    Global(String) = 2,
    Environment(String) = 3,
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum Number {
    Integer(i64) = 0,
    Float(f64) = 1,
}

impl From<Number> for usize {
    fn from(value: Number) -> Self {
        match value {
            Number::Integer(i) => i as usize,
            Number::Float(fl) => fl as usize,
        }
    }
}

impl Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Number::Integer(i) => i.fmt(f),
            Number::Float(fl) => fl.fmt(f),
        }
    }
}

impl Compiler {
    /// Compilateur aux bornes de Stalwart, sans aucune extension permise ; la façade fixe le
    /// profil et les bornes du plan (§5, §6).
    pub(crate) fn new() -> Self {
        Compiler {
            max_script_size: 1024 * 1024,
            max_string_size: 4096,
            max_variable_name_size: 32,
            max_nested_blocks: 15,
            max_nested_tests: 15,
            max_nested_foreverypart: 3,
            max_match_variables: 30,
            max_local_variables: 128,
            max_header_size: 1024,
            max_includes: 6,
            allowed_capabilities: AHashSet::new(),
        }
    }
}

impl CompileError {
    pub fn line_num(&self) -> usize {
        self.line_num
    }

    pub fn line_pos(&self) -> usize {
        self.line_pos
    }

    pub fn error_type(&self) -> &ErrorType {
        &self.error_type
    }
}

impl PartialEq for Regex {
    fn eq(&self, other: &Self) -> bool {
        self.expr == other.expr
    }
}

impl Eq for Regex {}

impl TokenInfo {
    pub fn expected(self, expected: impl Into<Cow<'static, str>>) -> CompileError {
        CompileError {
            line_num: self.line_num,
            line_pos: self.line_pos,
            error_type: ErrorType::UnexpectedToken {
                expected: expected.into(),
                found: self.token.to_string(),
            },
        }
    }

    pub fn missing_tag(self, tag: impl Into<Cow<'static, str>>) -> CompileError {
        CompileError {
            line_num: self.line_num,
            line_pos: self.line_pos,
            error_type: ErrorType::MissingTag(tag.into()),
        }
    }

    pub fn custom(self, error_type: ErrorType) -> CompileError {
        CompileError {
            line_num: self.line_num,
            line_pos: self.line_pos,
            error_type,
        }
    }
}

impl Glob {
    pub fn new(expr: String, to_lower: bool) -> Self {
        let glob = CompiledGlob::compile(&expr, to_lower);
        Self { expr, glob }
    }
}

impl PartialEq for Glob {
    fn eq(&self, other: &Self) -> bool {
        self.expr == other.expr
    }
}

impl Eq for Glob {}

impl Regex {
    pub fn new(expr: String) -> Self {
        Self { expr }
    }
}

impl Display for ErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorType::InvalidCharacter(value) => {
                write!(f, "Invalid character {:?}", char::from(*value))
            }
            ErrorType::InvalidNumber(value) => write!(f, "Invalid number {value:?}"),
            ErrorType::InvalidMatchVariable(value) => {
                write!(f, "Match variable {value} out of range")
            }
            ErrorType::InvalidUnicodeSequence(value) => {
                write!(f, "Invalid Unicode sequence {value:04x}")
            }
            ErrorType::InvalidNamespace(value) => write!(f, "Invalid namespace {value:?}"),
            ErrorType::InvalidRegex(value) => write!(f, "Invalid regular expression {value:?}"),
            ErrorType::InvalidHeaderName => write!(f, "Invalid header name"),
            ErrorType::InvalidArguments => write!(f, "Invalid Arguments"),
            ErrorType::InvalidEnvelope(value) => write!(f, "Invalid envelope {value:?}"),
            ErrorType::UnterminatedString => write!(f, "Unterminated string"),
            ErrorType::UnterminatedComment => write!(f, "Unterminated comment"),
            ErrorType::UnterminatedMultiline => write!(f, "Unterminated multi-line string"),
            ErrorType::UnterminatedBlock => write!(f, "Unterminated block"),
            ErrorType::ScriptTooLong => write!(f, "Sieve script is too large"),
            ErrorType::StringTooLong => write!(f, "String is too long"),
            ErrorType::VariableTooLong => write!(f, "Variable name is too long"),
            ErrorType::VariableIsLocal(value) => {
                write!(f, "Variable {value:?} was already defined as local")
            }
            ErrorType::HeaderTooLong => write!(f, "Header value is too long"),
            ErrorType::ExpectedConstantString => write!(f, "Expected a constant string"),
            ErrorType::UnexpectedToken { expected, found } => {
                write!(f, "Expected token {expected:?} but found {found:?}")
            }
            ErrorType::UnexpectedEOF => write!(f, "Unexpected end of file"),
            ErrorType::TooManyNestedBlocks => write!(f, "Too many nested blocks"),
            ErrorType::TooManyNestedTests => write!(f, "Too many nested tests"),
            ErrorType::TooManyNestedForEveryParts => {
                write!(f, "Too many nested foreverypart blocks")
            }
            ErrorType::TooManyIncludes => write!(f, "Too many includes"),
            ErrorType::LabelAlreadyDefined(value) => write!(f, "Label {value:?} already defined"),
            ErrorType::LabelUndefined(value) => write!(f, "Label {value:?} does not exist"),
            ErrorType::BreakOutsideLoop => write!(f, "Break used outside of foreverypart loop"),
            ErrorType::ExtractTextOutsideLoop => {
                write!(f, "Extracttext used outside of foreverypart loop")
            }
            ErrorType::DuplicatedParameter => write!(f, "Duplicated argument"),
            ErrorType::UndeclaredCapability(value) => {
                write!(f, "Undeclared capability '{value}'")
            }
            ErrorType::UnsupportedCapability(value) => {
                write!(f, "Capability '{value}' is not supported")
            }
            ErrorType::MissingTag(value) => write!(f, "Missing tag {value:?}"),
            ErrorType::GlobalIncludeRefused => {
                f.write_str("Global scripts (include :global) are not supported")
            }
        }
    }
}

impl Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at line {}, column {}.",
            self.error_type,
            self.line_num(),
            self.line_pos()
        )
    }
}

impl Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuntimeError::TooManyIncludes => f.write_str("Too many nested includes"),
            RuntimeError::ScriptNotFound(name) => write!(f, "Included script {name:?} not found."),
            RuntimeError::InvalidInstruction {
                name,
                line_num,
                line_pos,
            } => write!(
                f,
                "Script executed invalid instruction {name:?} at line {line_num}, column {line_pos}."
            ),
            RuntimeError::ScriptErrorMessage(value) => {
                write!(f, "Script reported error {value:?}.")
            }
            RuntimeError::CapabilityNotAllowed(value) => {
                write!(f, "Capability '{value}' has been disabled.")
            }
            RuntimeError::CapabilityNotSupported(value) => {
                write!(f, "Capability '{value}' not supported.")
            }
            RuntimeError::Deadline => f.write_str("Script exceeded its execution deadline."),
            RuntimeError::CPULimitReached => write!(
                f,
                "Script exceeded the maximum number of instructions allowed to execute."
            ),
            RuntimeError::MemoryLimitReached => {
                write!(f, "Script exceeded the maximum amount of memory allowed.")
            }
            RuntimeError::InvalidBytecode => write!(f, "Compiled script is corrupted."),
            RuntimeError::AwaitingInput => f.write_str("Script is waiting for a pending result"),
        }
    }
}
