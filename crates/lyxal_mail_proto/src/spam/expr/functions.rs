/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `common/src/expr/functions/{mod,text,array,email,misc}.rs` et des fonctions de texte de
// `utils/src/text` (commit 3adead9, option AGPL de la double licence). Liste fermée du profil
// Lyxal (décision J25) : `hash` (MD5, SHA-1, SHA-2 hors de `lyxal_crypto`), `is_ip_in_cidr`,
// `ip_reverse_name` et les fonctions asynchrones (`is_local_domain`, `key_get`, `key_set`,
// `key_incr`, `dns_query`, `sql_query`) non reprises ; `key_exists` gardée, synchrone, sur les
// seules listes embarquées ; versions accélérées des fonctions de texte (`kernels`) remplacées par
// leur forme directe, même résultat.

use super::{ResolveVariable, Variable};
use bumpalo::{collections::Vec as BumpVec, Bump};
use std::net::IpAddr;

pub(crate) const MAX_ARGS: usize = 3;

pub(crate) struct FnCtx<'a> {
    pub(crate) arena: &'a Bump,
    pub(crate) resolver: &'a dyn ResolveVariableDyn,
}

/// Forme objet de [`ResolveVariable::key_exists`] pour les fonctions.
pub(crate) trait ResolveVariableDyn {
    fn key_exists(&self, list: &str, key: &str) -> bool;
}

impl<T: ResolveVariable> ResolveVariableDyn for T {
    fn key_exists(&self, list: &str, key: &str) -> bool {
        ResolveVariable::key_exists(self, list, key)
    }
}

/// Fonction de la liste fermée.
pub struct Function {
    /// Nom dans une expression.
    pub name: &'static str,
    /// Nombre d'arguments.
    pub num_args: u32,
    pub(crate) call: for<'a> fn(&FnCtx<'a>, &[Variable<'a>]) -> Variable<'a>,
}

impl std::fmt::Debug for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Function")
            .field("name", &self.name)
            .field("num_args", &self.num_args)
            .finish()
    }
}

macro_rules! function {
    ($name:literal, $args:literal, $call:path) => {
        Function {
            name: $name,
            num_args: $args,
            call: $call,
        }
    };
}

/// Liste fermée des fonctions des règles anti-spam (profil Lyxal).
pub static FUNCTIONS: &[Function] = &[
    function!("count", 1, fn_count),
    function!("sort", 2, fn_sort),
    function!("dedup", 1, fn_dedup),
    function!("winnow", 1, fn_winnow),
    function!("is_intersect", 2, fn_is_intersect),
    function!("is_email", 1, fn_is_email),
    function!("email_part", 2, fn_email_part),
    function!("is_empty", 1, fn_is_empty),
    function!("is_number", 1, fn_is_number),
    function!("bit_and", 2, fn_bit_and),
    function!("is_ip_addr", 1, fn_is_ip_addr),
    function!("is_ipv4_addr", 1, fn_is_ipv4_addr),
    function!("is_ipv6_addr", 1, fn_is_ipv6_addr),
    function!("trim", 1, fn_trim),
    function!("trim_end", 1, fn_trim_end),
    function!("trim_start", 1, fn_trim_start),
    function!("len", 1, fn_len),
    function!("to_lowercase", 1, fn_to_lowercase),
    function!("to_uppercase", 1, fn_to_uppercase),
    function!("is_uppercase", 1, fn_is_uppercase),
    function!("is_lowercase", 1, fn_is_lowercase),
    function!("has_digits", 1, fn_has_digits),
    function!("count_spaces", 1, fn_count_spaces),
    function!("count_uppercase", 1, fn_count_uppercase),
    function!("count_lowercase", 1, fn_count_lowercase),
    function!("count_chars", 1, fn_count_chars),
    function!("contains", 2, fn_contains),
    function!("contains_ignore_case", 2, fn_contains_ignore_case),
    function!("eq_ignore_case", 2, fn_eq_ignore_case),
    function!("starts_with", 2, fn_starts_with),
    function!("ends_with", 2, fn_ends_with),
    function!("lines", 1, fn_lines),
    function!("substring", 3, fn_substring),
    function!("strip_prefix", 2, fn_strip_prefix),
    function!("strip_suffix", 2, fn_strip_suffix),
    function!("split", 2, fn_split),
    function!("rsplit", 2, fn_rsplit),
    function!("split_once", 2, fn_split_once),
    function!("rsplit_once", 2, fn_rsplit_once),
    function!("split_n", 3, fn_split_n),
    function!("split_words", 1, fn_split_words),
    function!("if_then", 3, fn_if_then),
    function!("key_exists", 2, fn_key_exists),
];

pub(crate) fn lookup_function(name: &str) -> Option<(u32, &'static Function)> {
    FUNCTIONS
        .iter()
        .enumerate()
        .find(|(_, function)| function.name == name)
        .map(|(id, function)| (id as u32, function))
}

fn args<'a, const N: usize>(v: &[Variable<'a>]) -> [Variable<'a>; N] {
    let mut out = [Variable::default(); N];
    for (slot, value) in out.iter_mut().zip(v) {
        *slot = *value;
    }
    out
}

fn collect_strs<'a>(arena: &'a Bump, items: impl Iterator<Item = &'a str>) -> Variable<'a> {
    let mut out = BumpVec::new_in(arena);
    out.extend(items.map(Variable::String));
    Variable::Array(out.into_bump_slice())
}

fn pair<'a>(arena: &'a Bump, (a, b): (&'a str, &'a str)) -> Variable<'a> {
    Variable::Array(arena.alloc_slice_copy(&[Variable::String(a), Variable::String(b)]))
}

fn lowercase<'a>(text: &'a str, arena: &'a Bump) -> &'a str {
    if text.is_ascii() {
        if text.bytes().any(|b| b.is_ascii_uppercase()) {
            let out = arena.alloc_str(text);
            out.make_ascii_lowercase();
            out
        } else {
            text
        }
    } else {
        arena.alloc_str(&text.to_lowercase())
    }
}

fn uppercase<'a>(text: &'a str, arena: &'a Bump) -> &'a str {
    if text.is_ascii() {
        if text.bytes().any(|b| b.is_ascii_lowercase()) {
            let out = arena.alloc_str(text);
            out.make_ascii_uppercase();
            out
        } else {
            text
        }
    } else {
        arena.alloc_str(&text.to_uppercase())
    }
}

pub(crate) fn contains_ignore_case_str(haystack: &str, needle: &str) -> bool {
    if haystack.is_ascii() && needle.is_ascii() {
        let needle = needle.as_bytes();
        needle.is_empty()
            || haystack
                .as_bytes()
                .windows(needle.len())
                .any(|window| window.eq_ignore_ascii_case(needle))
    } else {
        haystack.to_lowercase().contains(&needle.to_lowercase())
    }
}

fn is_ascii_space(byte: u8) -> bool {
    byte == b' ' || byte.wrapping_sub(b'\t') < 5
}

fn split_words(text: &str) -> impl Iterator<Item = &str> {
    // Mots d'une suite de lettres et de chiffres seulement, séparés par des blancs.
    let ascii = text.is_ascii();
    text.split(move |c: char| {
        if ascii {
            c.is_ascii() && is_ascii_space(c as u8)
        } else {
            c.is_whitespace()
        }
    })
    .filter(move |word| {
        !word.is_empty()
            && if ascii {
                word.bytes().all(|b| b.is_ascii_alphanumeric())
            } else {
                word.chars().all(char::is_alphanumeric)
            }
    })
}

fn substring(text: &str, start: usize, len: usize) -> &str {
    let mut chars = text.char_indices().skip(start);
    let Some((from, _)) = chars.next() else {
        return "";
    };
    if len == 0 {
        return "";
    }
    match text
        .get(from..)
        .and_then(|rest| rest.char_indices().nth(len))
    {
        Some((to, _)) => text.get(from..from + to).unwrap_or_default(),
        None => text.get(from..).unwrap_or_default(),
    }
}

fn fn_count<'a>(_: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    match value {
        Variable::Array(a) => a.len(),
        v => usize::from(!v.is_empty()),
    }
    .into()
}

fn fn_sort<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, ascending] = args(v);
    let items = ctx.arena.alloc_slice_copy(value.into_array(ctx.arena));
    let ascending = ascending.to_bool();
    items.sort_by(|a, b| {
        let order = a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Greater);
        if ascending {
            order
        } else {
            order.reverse()
        }
    });
    Variable::Array(items)
}

fn fn_dedup<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    let items = value.into_array(ctx.arena);
    let mut result = BumpVec::with_capacity_in(items.len(), ctx.arena);
    for item in items {
        if !result.contains(item) {
            result.push(*item);
        }
    }
    Variable::Array(result.into_bump_slice())
}

fn fn_is_intersect<'a>(_: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [a, b] = args(v);
    match (a, b) {
        (Variable::Array(a), Variable::Array(b)) => a.iter().any(|x| b.contains(x)),
        (Variable::Array(a), item) | (item, Variable::Array(a)) => a.contains(&item),
        _ => false,
    }
    .into()
}

fn fn_winnow<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    match value {
        Variable::Array(a) => {
            let mut result = BumpVec::with_capacity_in(a.len(), ctx.arena);
            result.extend(a.iter().filter(|i| !i.is_empty()).copied());
            Variable::Array(result.into_bump_slice())
        }
        v => v,
    }
}

fn fn_is_email<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    let mut last_ch = 0;
    let mut in_quote = false;
    let mut at_count = 0;
    let mut dot_count = 0;
    let mut lp_len = 0;
    let mut value_len = 0;

    for &ch in value.to_str(ctx.arena).as_bytes() {
        match ch {
            b'0'..=b'9'
            | b'a'..=b'z'
            | b'A'..=b'Z'
            | b'!'
            | b'#'
            | b'$'
            | b'%'
            | b'&'
            | b'\''
            | b'*'
            | b'+'
            | b'-'
            | b'/'
            | b'='
            | b'?'
            | b'^'
            | b'_'
            | b'`'
            | b'{'
            | b'|'
            | b'}'
            | b'~'
            | 0x7f..=u8::MAX => {
                value_len += 1;
            }
            b'.' if !in_quote => {
                if last_ch != b'.' && last_ch != b'@' && value_len != 0 {
                    value_len += 1;
                    if at_count == 1 {
                        dot_count += 1;
                    }
                } else {
                    return false.into();
                }
            }
            b'@' if !in_quote => {
                at_count += 1;
                lp_len = value_len;
                value_len = 0;
            }
            b'>' | b':' | b',' | b' ' if in_quote => {
                value_len += 1;
            }
            b'\"' if !in_quote || last_ch != b'\\' => {
                in_quote = !in_quote;
            }
            b'\\' if in_quote && last_ch != b'\\' => (),
            _ => {
                if !in_quote {
                    return false.into();
                }
            }
        }

        last_ch = ch;
    }

    (at_count == 1 && dot_count > 0 && lp_len > 0 && value_len > 0).into()
}

fn fn_email_part<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, part] = args(v);
    let part = part.to_str(ctx.arena);
    let local = match part {
        "local" => Some(true),
        "domain" => Some(false),
        _ => None,
    };
    value.transform(ctx.arena, |s| match (local, s.rsplit_once('@')) {
        (Some(true), Some((local, _))) => Variable::String(local.trim()),
        (Some(false), Some((_, domain))) => Variable::String(domain.trim()),
        _ => Variable::default(),
    })
}

fn fn_is_empty<'a>(_: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    match value {
        Variable::String(s) => s.is_empty(),
        Variable::Integer(_) | Variable::Float(_) => false,
        Variable::Array(a) => a.is_empty(),
    }
    .into()
}

fn fn_is_number<'a>(_: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    matches!(value, Variable::Integer(_) | Variable::Float(_)).into()
}

fn fn_bit_and<'a>(_: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [a, b] = args(v);
    match (a.to_integer(), b.to_integer()) {
        (Some(lhs), Some(rhs)) => Variable::Integer(lhs & rhs),
        _ => Variable::Integer(0),
    }
}

fn parse_ip<'a>(ctx: &FnCtx<'a>, value: Variable<'a>) -> Option<IpAddr> {
    value.to_str(ctx.arena).parse::<IpAddr>().ok()
}

fn fn_is_ip_addr<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    parse_ip(ctx, value).is_some().into()
}

fn fn_is_ipv4_addr<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    parse_ip(ctx, value).is_some_and(|ip| ip.is_ipv4()).into()
}

fn fn_is_ipv6_addr<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    parse_ip(ctx, value).is_some_and(|ip| ip.is_ipv6()).into()
}

fn fn_if_then<'a>(_: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [condition, then, otherwise] = args(v);
    if condition.to_bool() {
        then
    } else {
        otherwise
    }
}

fn fn_key_exists<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [list, key] = args(v);
    let list = list.to_str(ctx.arena);
    let key = key.to_str(ctx.arena);
    ctx.resolver.key_exists(list, key).into()
}

fn fn_trim<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value.transform(ctx.arena, |s| Variable::String(s.trim()))
}

fn fn_trim_end<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value.transform(ctx.arena, |s| Variable::String(s.trim_end()))
}

fn fn_trim_start<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value.transform(ctx.arena, |s| Variable::String(s.trim_start()))
}

fn fn_len<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    match value {
        Variable::String(s) => s.len(),
        Variable::Array(a) => a.len(),
        value => value.to_str(ctx.arena).len(),
    }
    .into()
}

fn fn_to_lowercase<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    let arena = ctx.arena;
    value.transform(arena, |s| Variable::String(lowercase(s, arena)))
}

fn fn_to_uppercase<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    let arena = ctx.arena;
    value.transform(arena, |s| Variable::String(uppercase(s, arena)))
}

fn fn_is_uppercase<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value.transform(ctx.arena, |s| {
        s.chars()
            .all(|c| !c.is_alphabetic() || c.is_uppercase())
            .into()
    })
}

fn fn_is_lowercase<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value.transform(ctx.arena, |s| {
        s.chars()
            .all(|c| !c.is_alphabetic() || c.is_lowercase())
            .into()
    })
}

fn fn_has_digits<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value.transform(ctx.arena, |s| s.bytes().any(|b| b.is_ascii_digit()).into())
}

fn fn_split_words<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    collect_strs(ctx.arena, split_words(value.to_str(ctx.arena)))
}

fn fn_count_spaces<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value
        .to_str(ctx.arena)
        .chars()
        .filter(|c| c.is_whitespace())
        .count()
        .into()
}

fn fn_count_uppercase<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value
        .to_str(ctx.arena)
        .chars()
        .filter(|c| c.is_alphabetic() && c.is_uppercase())
        .count()
        .into()
}

fn fn_count_lowercase<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value
        .to_str(ctx.arena)
        .chars()
        .filter(|c| c.is_alphabetic() && c.is_lowercase())
        .count()
        .into()
}

fn fn_count_chars<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    value.to_str(ctx.arena).chars().count().into()
}

fn fn_eq_ignore_case<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [a, b] = args(v);
    a.to_str(ctx.arena)
        .eq_ignore_ascii_case(b.to_str(ctx.arena))
        .into()
}

fn fn_contains<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [haystack, needle] = args(v);
    match haystack {
        Variable::String(s) => s.contains(needle.to_str(ctx.arena)),
        Variable::Array(items) => items.contains(&needle),
        value => value.to_str(ctx.arena).contains(needle.to_str(ctx.arena)),
    }
    .into()
}

fn fn_contains_ignore_case<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [haystack, needle] = args(v);
    let needle = needle.to_str(ctx.arena);
    match haystack {
        Variable::String(s) => contains_ignore_case_str(s, needle),
        Variable::Array(items) => items
            .iter()
            .any(|item| matches!(item, Variable::String(s) if s.eq_ignore_ascii_case(needle))),
        value => value.to_str(ctx.arena).contains(needle),
    }
    .into()
}

fn fn_starts_with<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [a, b] = args(v);
    a.to_str(ctx.arena).starts_with(b.to_str(ctx.arena)).into()
}

fn fn_ends_with<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [a, b] = args(v);
    a.to_str(ctx.arena).ends_with(b.to_str(ctx.arena)).into()
}

fn fn_lines<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value] = args(v);
    match value {
        Variable::String(s) => collect_strs(ctx.arena, s.lines()),
        value => value,
    }
}

fn fn_substring<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, start, count] = args(v);
    Variable::String(substring(
        value.to_str(ctx.arena),
        start.to_usize().unwrap_or_default(),
        count.to_usize().unwrap_or_default(),
    ))
}

fn fn_strip_prefix<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, prefix] = args(v);
    let prefix = prefix.to_str(ctx.arena);
    value.transform(ctx.arena, |s| {
        s.strip_prefix(prefix)
            .map(Variable::String)
            .unwrap_or_default()
    })
}

fn fn_strip_suffix<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, suffix] = args(v);
    let suffix = suffix.to_str(ctx.arena);
    value.transform(ctx.arena, |s| {
        s.strip_suffix(suffix)
            .map(Variable::String)
            .unwrap_or_default()
    })
}

fn fn_split<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, separator] = args(v);
    let value = value.to_str(ctx.arena);
    let separator = separator.to_str(ctx.arena);
    collect_strs(ctx.arena, value.split(separator))
}

fn fn_rsplit<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, separator] = args(v);
    let value = value.to_str(ctx.arena);
    let separator = separator.to_str(ctx.arena);
    collect_strs(ctx.arena, value.rsplit(separator))
}

fn fn_split_n<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, separator, count] = args(v);
    let mut rest = value.to_str(ctx.arena);
    let separator = separator.to_str(ctx.arena);
    let count = count.to_usize().unwrap_or_default();
    if separator.is_empty() {
        return collect_strs(ctx.arena, rest.splitn(count.saturating_add(1), ""));
    }
    let mut out = BumpVec::new_in(ctx.arena);
    for _ in 0..count {
        match rest.split_once(separator) {
            Some((head, tail)) => {
                out.push(Variable::String(head));
                rest = tail;
            }
            None => break,
        }
    }
    out.push(Variable::String(rest));
    Variable::Array(out.into_bump_slice())
}

fn fn_split_once<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, separator] = args(v);
    value
        .to_str(ctx.arena)
        .split_once(separator.to_str(ctx.arena))
        .map(|parts| pair(ctx.arena, parts))
        .unwrap_or_default()
}

fn fn_rsplit_once<'a>(ctx: &FnCtx<'a>, v: &[Variable<'a>]) -> Variable<'a> {
    let [value, separator] = args(v);
    value
        .to_str(ctx.arena)
        .rsplit_once(separator.to_str(ctx.arena))
        .map(|parts| pair(ctx.arena, parts))
        .unwrap_or_default()
}

impl From<usize> for Variable<'_> {
    fn from(value: usize) -> Self {
        Variable::Integer(i64::try_from(value).unwrap_or(i64::MAX))
    }
}

impl From<bool> for Variable<'_> {
    fn from(value: bool) -> Self {
        Variable::Integer(value as i64)
    }
}

impl From<i64> for Variable<'_> {
    fn from(value: i64) -> Self {
        Variable::Integer(value)
    }
}

impl<'x> From<&'x str> for Variable<'x> {
    fn from(value: &'x str) -> Self {
        Variable::String(value)
    }
}
