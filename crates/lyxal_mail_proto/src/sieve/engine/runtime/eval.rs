/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/eval.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10.

use super::{RuntimeError, Variable};
use crate::sieve::engine::{
    bytecode::{
        rec::{tag, Range, Rec},
        Corrupt, Decoded,
    },
    Context, Envelope, Sieve,
};
use bumpalo::Bump;
use mail_parser::HeaderName;
use smallvec::SmallVec;

pub(crate) type Values<'x> = SmallVec<[Variable<'x>; 4]>;

#[derive(Debug, Clone, Copy)]
pub(crate) enum ValueRef<'x> {
    Text(&'x str),
    Int(i64),
    Float(f64),
    Local(u16),
    Match(u8),
    Global(&'x str),
    Env(&'x str),
    Envelope(Envelope),
    Regex { pattern: &'x str },
    Glob { pattern: &'x str },
    HeaderName(&'x HeaderName<'static>),
    List(Range),
    None,
}

impl<'x> ValueRef<'x> {
    pub(crate) fn decode(script: &'x Sieve<'x>, rec: Rec) -> Decoded<ValueRef<'x>> {
        Ok(match rec.tag {
            tag::TEXT => ValueRef::Text(script.str(rec.str())?),
            tag::INT => ValueRef::Int(rec.e as i64),
            tag::FLOAT => ValueRef::Float(f64::from_bits(rec.e)),
            tag::VAR_LOCAL => ValueRef::Local(rec.c),
            tag::VAR_MATCH => ValueRef::Match(rec.b),
            tag::VAR_GLOBAL => ValueRef::Global(script.str(rec.str())?),
            tag::VAR_ENV => ValueRef::Env(script.str(rec.str())?),
            tag::ENVELOPE => ValueRef::Envelope(Envelope::from_code(rec.b)),
            tag::REF => return ValueRef::decode(script, script.rec(rec.d)?),
            tag::REGEX => ValueRef::Regex {
                pattern: script.str(rec.str())?,
            },
            tag::GLOB => ValueRef::Glob {
                pattern: script.str(rec.str())?,
            },
            tag::HEADER => ValueRef::HeaderName(script.header_name(rec.c)?),
            tag::LIST => ValueRef::List(rec.range()),
            tag::NONE | tag::VARIABLE_NONE => ValueRef::None,
            _ => return Err(Corrupt),
        })
    }
}

impl<'x> Context<'x> {
    #[inline(always)]
    pub(crate) fn eval_value(
        &self,
        script: &'x Sieve<'x>,
        rec: Rec,
    ) -> Result<Variable<'x>, RuntimeError> {
        match rec.tag {
            tag::TEXT => Ok(Variable::borrowed(script.str(rec.str())?)),
            tag::VAR_LOCAL => Ok(self.local_variable(rec.c)),
            _ => {
                let value = ValueRef::decode(script, rec)?;
                self.eval_value_ref(script, value)
            }
        }
    }

    pub(crate) fn eval_value_ref(
        &self,
        script: &'x Sieve<'x>,
        value: ValueRef<'x>,
    ) -> Result<Variable<'x>, RuntimeError> {
        Ok(match value {
            ValueRef::Text(text) => Variable::borrowed(text),
            ValueRef::Int(n) => Variable::Integer(n),
            ValueRef::Float(n) => Variable::Float(n),
            ValueRef::List(range) => {
                let arena: &'x super::Arena = self.arena;
                let mut data = ArenaString::new_in(&arena.bump);
                let iter = script.recs(range)?;
                for item in iter {
                    match item.tag {
                        tag::TEXT => data.push_str(script.str(item.str())?)?,
                        tag::VAR_LOCAL => {
                            if let Some(value) =
                                self.vars_local.get(self.local_base() + item.c as usize)
                            {
                                data.push_variable(value)?;
                            }
                        }
                        tag::INT => data.push_str(&(item.e as i64).to_string())?,
                        tag::FLOAT => data.push_str(&f64::from_bits(item.e).to_string())?,
                        tag::REGEX | tag::GLOB => (),
                        tag::HEADER => data.push_str(script.header_name(item.c)?.as_str())?,
                        _ => {
                            let item = ValueRef::decode(script, item)?;
                            if let Some(value) = self.variable_ref(script, item)? {
                                data.push_variable(&value)?;
                            }
                        }
                    }
                }
                Variable::borrowed(data.into_str())
            }
            ValueRef::Regex { pattern, .. } | ValueRef::Glob { pattern, .. } => {
                Variable::borrowed(pattern)
            }
            ValueRef::HeaderName(name) => Variable::borrowed(name.as_str()),
            ValueRef::None => Variable::default(),
            other => self.variable_ref(script, other)?.unwrap_or_default(),
        })
    }

    #[inline(always)]
    pub(crate) fn local_variable(&self, id: u16) -> Variable<'x> {
        self.vars_local
            .get(self.local_base() + id as usize)
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn variable_ref(
        &self,
        script: &'x Sieve<'x>,
        value: ValueRef<'x>,
    ) -> Result<Option<Variable<'x>>, RuntimeError> {
        Ok(match value {
            ValueRef::Local(id) => self
                .vars_local
                .get(self.local_base() + id as usize)
                .cloned(),
            ValueRef::Match(id) => self
                .vars_match
                .get(self.match_base() + id as usize)
                .cloned(),
            ValueRef::Global(name) => self.vars_global.get(name).cloned(),
            ValueRef::Env(name) => self
                .vars_env
                .get(name)
                .or_else(|| self.runtime.environment.get(name))
                .cloned(),
            ValueRef::Envelope(envelope) => self.envelope.iter().find_map(|(e, v)| {
                if *e == envelope {
                    Some(v.clone())
                } else {
                    None
                }
            }),
            ValueRef::Text(text) => Some(Variable::borrowed(text)),
            ValueRef::Int(n) => Some(Variable::Integer(n)),
            ValueRef::Float(n) => Some(Variable::Float(n)),
            other => Some(self.eval_value_ref(script, other)?),
        })
    }

    pub(crate) fn eval_values(
        &self,
        script: &'x Sieve<'x>,
        range: Range,
    ) -> Result<Values<'x>, RuntimeError> {
        let mut result = Values::with_capacity(range.len as usize);
        let iter = script.recs(range)?;
        for rec in iter {
            let value = ValueRef::decode(script, rec)?;
            result.push(self.eval_value_ref(script, value)?);
        }
        Ok(result)
    }

    pub(crate) fn eval_strings(
        &self,
        script: &'x Sieve<'x>,
        range: Range,
    ) -> Result<SmallVec<[&'x str; 4]>, RuntimeError> {
        let mut result = SmallVec::with_capacity(range.len as usize);
        let iter = script.recs(range)?;
        for rec in iter {
            let value = ValueRef::decode(script, rec)?;
            let value = self.eval_value_ref(script, value)?;
            result.push(self.intern_cow(value.into_string()));
        }
        Ok(result)
    }

    pub(crate) fn eval_opt(
        &self,
        script: &'x Sieve<'x>,
        rec: Rec,
    ) -> Result<Option<Variable<'x>>, RuntimeError> {
        if rec.tag == tag::NONE {
            Ok(None)
        } else {
            self.eval_value(script, rec).map(Some)
        }
    }

    pub(crate) fn eval_str(
        &self,
        script: &'x Sieve<'x>,
        rec: Rec,
    ) -> Result<&'x str, RuntimeError> {
        Ok(self.intern_cow(self.eval_value(script, rec)?.into_string()))
    }

    pub(crate) fn eval_opt_str(
        &self,
        script: &'x Sieve<'x>,
        rec: Rec,
    ) -> Result<Option<&'x str>, RuntimeError> {
        if rec.tag == tag::NONE {
            Ok(None)
        } else {
            self.eval_str(script, rec).map(Some)
        }
    }
}

struct ArenaString<'a> {
    bytes: bumpalo::collections::Vec<'a, u8>,
}

impl<'a> ArenaString<'a> {
    #[inline(always)]
    fn new_in(arena: &'a Bump) -> Self {
        ArenaString {
            bytes: bumpalo::collections::Vec::new_in(arena),
        }
    }

    #[inline(always)]
    fn push_str(&mut self, s: &str) -> Result<(), RuntimeError> {
        self.bytes
            .try_reserve(s.len())
            .map_err(|_| RuntimeError::MemoryLimitReached)?;
        self.bytes.extend_from_slice(s.as_bytes());
        Ok(())
    }

    fn push_variable(&mut self, value: &Variable<'_>) -> Result<(), RuntimeError> {
        match value {
            Variable::String(s) => self.push_str(s),
            Variable::Integer(n) => self.push_str(&n.to_string()),
            Variable::Float(n) => self.push_str(&n.to_string()),
            Variable::Array(items) => self.push_str(&super::variable::array_to_string(items)),
        }
    }

    /// Texte construit, rendu sans copie ; les octets ne viennent que de `&str`, la vérification
    /// UTF-8 réussit toujours (texte vide sinon).
    #[inline(always)]
    fn into_str(self) -> &'a str {
        bumpalo::collections::String::from_utf8(self.bytes)
            .map(bumpalo::collections::String::into_bump_str)
            .unwrap_or_default()
    }
}

pub(crate) trait IntoString: Sized {
    fn into_string(self) -> String;
}

impl IntoString for Vec<u8> {
    fn into_string(self) -> String {
        String::from_utf8(self)
            .unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned())
    }
}
