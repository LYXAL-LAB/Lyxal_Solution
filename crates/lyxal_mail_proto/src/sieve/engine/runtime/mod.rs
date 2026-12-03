/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/mod.rs`, commit 3adead9, option AGPL de la double licence). Changements :
// réglages du `Runtime` fixés par la façade (profil et bornes du plan, §5 et §6) au lieu des
// méthodes `with_*` ; erreur `Deadline` (échéance de temps) ; expressions, fonctions,
// métadonnées, listes extérieures, notifications et scripts inclus gardés par le `Runtime`
// non portés.

pub(crate) mod actions;
mod arena;
pub(crate) mod context;
pub(crate) mod eval;
pub(crate) mod handler;
pub(crate) mod message;
pub(crate) mod platform;
pub(crate) mod tests;
pub(crate) mod variable;
pub(crate) mod variables;

pub(crate) use arena::Arena;
pub(crate) use handler::{Action, Handler, Input, Mailbox, MessageSource, Reply, SeenKind, Status};
pub(crate) use variable::Variable;

use crate::sieve::engine::{
    bytecode::Corrupt,
    compiler::{grammar::Capability, Number},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RuntimeError {
    TooManyIncludes,
    ScriptNotFound(String),
    InvalidInstruction {
        name: String,
        line_num: u32,
        line_pos: u32,
    },
    ScriptErrorMessage(String),
    CapabilityNotAllowed(Capability),
    CapabilityNotSupported(String),
    CPULimitReached,
    MemoryLimitReached,
    Deadline,
    InvalidBytecode,
    AwaitingInput,
}

impl From<Corrupt> for RuntimeError {
    fn from(_: Corrupt) -> Self {
        RuntimeError::InvalidBytecode
    }
}

impl Number {
    pub fn is_non_zero(&self) -> bool {
        match self {
            Number::Integer(n) => *n != 0,
            Number::Float(n) => *n != 0.0,
        }
    }
}

impl Default for Number {
    fn default() -> Self {
        Number::Integer(0)
    }
}

impl From<bool> for Number {
    #[inline(always)]
    fn from(b: bool) -> Self {
        Number::Integer(i64::from(b))
    }
}

impl From<i64> for Number {
    #[inline(always)]
    fn from(n: i64) -> Self {
        Number::Integer(n)
    }
}

impl From<f64> for Number {
    #[inline(always)]
    fn from(n: f64) -> Self {
        Number::Float(n)
    }
}

impl From<i32> for Number {
    #[inline(always)]
    fn from(n: i32) -> Self {
        Number::Integer(n as i64)
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Integer(a), Self::Integer(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a == b,
            (Self::Integer(a), Self::Float(b)) => (*a as f64) == *b,
            (Self::Float(a), Self::Integer(b)) => *a == (*b as f64),
        }
    }
}

impl Eq for Number {}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let (a, b) = match (self, other) {
            (Number::Integer(a), Number::Integer(b)) => return a.partial_cmp(b),
            (Number::Float(a), Number::Float(b)) => (*a, *b),
            (Number::Integer(a), Number::Float(b)) => (*a as f64, *b),
            (Number::Float(a), Number::Integer(b)) => (*a, *b as f64),
        };
        a.partial_cmp(&b)
    }
}
