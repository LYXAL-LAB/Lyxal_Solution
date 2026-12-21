/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `common/src/expr/variable.rs` (commit 3adead9, option AGPL de la double licence) ; constantes
// nommées et conversions des réglages du serveur non reprises ; nombres écrits par `std::fmt`
// (au lieu de `itoa` et `zmij`).

use super::{BinaryOperator, Variable};
use bumpalo::{
    collections::{String as BumpString, Vec as BumpVec},
    Bump,
};
use std::{cmp::Ordering, fmt::Write};

impl<'x> Variable<'x> {
    pub(crate) fn op_add(self, other: Variable<'x>, arena: &'x Bump) -> Variable<'x> {
        match (self, other) {
            (Variable::Integer(a), Variable::Integer(b)) => Variable::Integer(a.saturating_add(b)),
            (Variable::Float(a), Variable::Float(b)) => Variable::Float(a + b),
            (Variable::Integer(i), Variable::Float(f))
            | (Variable::Float(f), Variable::Integer(i)) => Variable::Float(i as f64 + f),
            (Variable::Array(a), Variable::Array(b)) => Variable::Array(concat(arena, a, b)),
            (Variable::Array(a), b) => Variable::Array(concat(arena, a, &[b])),
            (a, Variable::Array(b)) => Variable::Array(concat(arena, &[a], b)),
            (Variable::String(a), b) => {
                if !a.is_empty() {
                    Variable::String(concat_display(arena, self, b))
                } else {
                    b
                }
            }
            (a, Variable::String(b)) => {
                if !b.is_empty() {
                    Variable::String(concat_display(arena, a, other))
                } else {
                    a
                }
            }
        }
    }

    pub(crate) fn op_subtract(self, other: Variable<'x>, arena: &'x Bump) -> Variable<'x> {
        match (self, other) {
            (Variable::Array(a), b) | (b, Variable::Array(a)) => {
                let mut items = BumpVec::with_capacity_in(a.len(), arena);
                items.extend(a.iter().filter(|v| *v != &b).copied());
                Variable::Array(items.into_bump_slice())
            }
            (a, b) => a.op_subtract_number(b),
        }
    }

    fn op_subtract_number(self, other: Variable<'_>) -> Variable<'static> {
        match (self, other) {
            (Variable::Integer(a), Variable::Integer(b)) => Variable::Integer(a.saturating_sub(b)),
            (Variable::Float(a), Variable::Float(b)) => Variable::Float(a - b),
            (Variable::Integer(a), Variable::Float(b)) => Variable::Float(a as f64 - b),
            (Variable::Float(a), Variable::Integer(b)) => Variable::Float(a - b as f64),
            (a, b) => a.parse_number().op_subtract_number(b.parse_number()),
        }
    }

    pub(crate) fn op_multiply(self, other: Variable<'_>) -> Variable<'static> {
        match (self, other) {
            (Variable::Integer(a), Variable::Integer(b)) => Variable::Integer(a.saturating_mul(b)),
            (Variable::Float(a), Variable::Float(b)) => Variable::Float(a * b),
            (Variable::Integer(i), Variable::Float(f))
            | (Variable::Float(f), Variable::Integer(i)) => Variable::Float(i as f64 * f),
            (a, b) => a.parse_number().op_multiply(b.parse_number()),
        }
    }

    pub(crate) fn op_divide(self, other: Variable<'_>) -> Variable<'static> {
        match (self, other) {
            (Variable::Integer(a), Variable::Integer(b)) => {
                Variable::Float(if b != 0 { a as f64 / b as f64 } else { 0.0 })
            }
            (Variable::Float(a), Variable::Float(b)) => {
                Variable::Float(if b != 0.0 { a / b } else { 0.0 })
            }
            (Variable::Integer(a), Variable::Float(b)) => {
                Variable::Float(if b != 0.0 { a as f64 / b } else { 0.0 })
            }
            (Variable::Float(a), Variable::Integer(b)) => {
                Variable::Float(if b != 0 { a / b as f64 } else { 0.0 })
            }
            (a, b) => a.parse_number().op_divide(b.parse_number()),
        }
    }

    pub(crate) fn op_binary(
        self,
        op: BinaryOperator,
        other: Variable<'x>,
        arena: &'x Bump,
    ) -> Variable<'x> {
        match op {
            BinaryOperator::Add => self.op_add(other, arena),
            BinaryOperator::Subtract => self.op_subtract(other, arena),
            BinaryOperator::Multiply => self.op_multiply(other),
            BinaryOperator::Divide => self.op_divide(other),
            BinaryOperator::And => Variable::Integer(i64::from(self.to_bool() & other.to_bool())),
            BinaryOperator::Or => Variable::Integer(i64::from(self.to_bool() | other.to_bool())),
            BinaryOperator::Xor => Variable::Integer(i64::from(self.to_bool() ^ other.to_bool())),
            BinaryOperator::Eq
            | BinaryOperator::Ne
            | BinaryOperator::Lt
            | BinaryOperator::Le
            | BinaryOperator::Gt
            | BinaryOperator::Ge => Variable::Integer(i64::from(self.compare(op, &other))),
        }
    }

    fn compare(&self, op: BinaryOperator, other: &Variable<'_>) -> bool {
        match op {
            BinaryOperator::Eq => self == other,
            BinaryOperator::Ne => self != other,
            BinaryOperator::Lt => self < other,
            BinaryOperator::Le => self <= other,
            BinaryOperator::Gt => self > other,
            BinaryOperator::Ge => self >= other,
            _ => false,
        }
    }

    pub(crate) fn op_not(self) -> Variable<'static> {
        Variable::Integer(i64::from(!self.to_bool()))
    }

    pub(crate) fn op_minus(self) -> Variable<'static> {
        match self {
            Variable::Integer(n) => Variable::Integer(n.wrapping_neg()),
            Variable::Float(n) => Variable::Float(-n),
            _ => match self.parse_number() {
                Variable::Integer(n) => Variable::Integer(n.wrapping_neg()),
                Variable::Float(n) => Variable::Float(-n),
                _ => Variable::Integer(0),
            },
        }
    }

    pub(crate) fn parse_number(&self) -> Variable<'static> {
        match self {
            Variable::String(s) if !s.is_empty() => {
                if let Ok(n) = s.parse::<i64>() {
                    Variable::Integer(n)
                } else if let Ok(n) = s.parse::<f64>() {
                    Variable::Float(n)
                } else {
                    Variable::Integer(0)
                }
            }
            Variable::Integer(n) => Variable::Integer(*n),
            Variable::Float(n) => Variable::Float(*n),
            Variable::Array(l) => Variable::Integer(l.is_empty() as i64),
            _ => Variable::Integer(0),
        }
    }

    /// Valeur de vérité.
    pub fn to_bool(&self) -> bool {
        match self {
            Variable::Float(f) => *f != 0.0,
            Variable::Integer(n) => *n != 0,
            Variable::String(s) => !s.is_empty(),
            Variable::Array(a) => !a.is_empty(),
        }
    }

    /// Texte de la valeur (tableau : lignes jointes par CRLF).
    pub fn to_str(self, arena: &'x Bump) -> &'x str {
        match self {
            Variable::String(s) => s,
            Variable::Integer(n) => {
                let mut out = BumpString::new_in(arena);
                let _ = write!(out, "{n}");
                out.into_bump_str()
            }
            Variable::Float(n) => {
                let mut out = BumpString::new_in(arena);
                let _ = write!(out, "{n}");
                out.into_bump_str()
            }
            Variable::Array(items) => join_lines(items, arena),
        }
    }

    pub(crate) fn to_integer(self) -> Option<i64> {
        match self {
            Variable::Integer(n) => Some(n),
            Variable::Float(n) => Some(n as i64),
            Variable::String(s) if !s.is_empty() => s.parse::<i64>().ok(),
            _ => None,
        }
    }

    pub(crate) fn to_usize(self) -> Option<usize> {
        match self {
            Variable::Integer(n) => usize::try_from(n).ok(),
            Variable::Float(n) if n >= 0.0 => Some(n as usize),
            Variable::String(s) if !s.is_empty() => s.parse::<usize>().ok(),
            _ => None,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Variable::String(s) => s.is_empty(),
            _ => false,
        }
    }

    pub(crate) fn into_array(self, arena: &'x Bump) -> &'x [Variable<'x>] {
        match self {
            Variable::Array(l) => l,
            v if !v.is_empty() => arena.alloc_slice_copy(&[v]),
            _ => &[],
        }
    }

    pub(crate) fn index(self, index: usize) -> Variable<'x> {
        match self {
            Variable::Array(l) => l.get(index).copied().unwrap_or_default(),
            v if !v.is_empty() && index == 0 => v,
            _ => Variable::default(),
        }
    }

    pub(crate) fn transform(
        self,
        arena: &'x Bump,
        f: impl Fn(&'x str) -> Variable<'x>,
    ) -> Variable<'x> {
        match self {
            Variable::String(s) => f(s),
            Variable::Array(list) => Variable::Array(
                arena.alloc_slice_fill_iter(list.iter().map(|v| f(v.to_str(arena)))),
            ),
            v => f(v.to_str(arena)),
        }
    }

    fn write_display(&self, out: &mut BumpString<'_>) {
        match self {
            Variable::String(s) => out.push_str(s),
            Variable::Integer(n) => {
                let _ = write!(out, "{n}");
            }
            Variable::Float(n) => {
                let _ = write!(out, "{n}");
            }
            Variable::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push('\n');
                    }
                    item.write_display(out);
                }
            }
        }
    }
}

fn concat<'x>(arena: &'x Bump, a: &[Variable<'x>], b: &[Variable<'x>]) -> &'x [Variable<'x>] {
    let mut items = BumpVec::with_capacity_in(a.len() + b.len(), arena);
    items.extend_from_slice(a);
    items.extend_from_slice(b);
    items.into_bump_slice()
}

fn concat_display<'x>(arena: &'x Bump, left: Variable<'_>, right: Variable<'_>) -> &'x str {
    let mut out = BumpString::new_in(arena);
    left.write_display(&mut out);
    right.write_display(&mut out);
    out.into_bump_str()
}

fn join_lines<'x>(items: &[Variable<'_>], arena: &'x Bump) -> &'x str {
    let mut out = BumpString::new_in(arena);
    for item in items {
        if !out.is_empty() {
            out.push_str("\r\n");
        }
        if !matches!(item, Variable::Array(_)) {
            item.write_display(&mut out);
        }
    }
    out.into_bump_str()
}

impl PartialEq for Variable<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Integer(a), Self::Integer(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a == b,
            (Self::Integer(a), Self::Float(b)) | (Self::Float(b), Self::Integer(a)) => {
                *a as f64 == *b
            }
            (Self::String(a), Self::String(b)) => a == b,
            (Self::String(_), Self::Integer(_) | Self::Float(_)) => &self.parse_number() == other,
            (Self::Integer(_) | Self::Float(_), Self::String(_)) => self == &other.parse_number(),
            (Self::Array(a), Self::Array(b)) => a == b,
            _ => false,
        }
    }
}

#[allow(clippy::non_canonical_partial_ord_impl)]
impl PartialOrd for Variable<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Integer(a), Self::Integer(b)) => a.partial_cmp(b),
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(b),
            (Self::Integer(a), Self::Float(b)) => (*a as f64).partial_cmp(b),
            (Self::Float(a), Self::Integer(b)) => a.partial_cmp(&(*b as f64)),
            (Self::String(a), Self::String(b)) => a.partial_cmp(b),
            (Self::String(_), Self::Integer(_) | Self::Float(_)) => {
                self.parse_number().partial_cmp(other)
            }
            (Self::Integer(_) | Self::Float(_), Self::String(_)) => {
                self.partial_cmp(&other.parse_number())
            }
            (Self::Array(a), Self::Array(b)) => a.partial_cmp(b),
            (Self::Array(_) | Self::String(_), _) => Ordering::Greater.into(),
            (_, Self::Array(_)) => Ordering::Less.into(),
        }
    }
}
