// SPDX-License-Identifier: AGPL-3.0-only

//! Lignes logiques d'un fichier d'import, sans l'interpréter ni le copier : de quoi trouver où
//! commence et finit chaque élément.

use std::{borrow::Cow, ops::Range};

/// Lignes logiques, replis et fins de ligne compris.
pub(crate) struct RawLines<'x> {
    input: &'x [u8],
    next: usize,
}

impl<'x> RawLines<'x> {
    /// Lignes de `input`, après une éventuelle marque d'ordre des octets.
    pub(crate) fn new(input: &'x [u8]) -> Self {
        let next = if input.starts_with(b"\xef\xbb\xbf") {
            3
        } else {
            0
        };
        Self { input, next }
    }
}

impl Iterator for RawLines<'_> {
    type Item = Range<usize>;

    fn next(&mut self) -> Option<Range<usize>> {
        let start = self.next;
        let mut end = start;
        loop {
            let rest = self.input.get(end..).filter(|rest| !rest.is_empty())?;
            end += memchr::memchr(b'\n', rest).map_or(rest.len(), |at| at + 1);
            if !matches!(self.input.get(end), Some(b' ' | b'\t')) {
                self.next = end;
                return Some(start..end);
            }
        }
    }
}

/// `BEGIN` ou `END` d'un composant, et son nom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Boundary<'x> {
    Begin(&'x [u8]),
    End(&'x [u8]),
}

/// Borne que porte cette ligne.
pub(crate) fn boundary(line: &[u8]) -> Option<Boundary<'_>> {
    let (name, kind) = line.split_at_checked(memchr::memchr(b':', line.get(..6)?)?)?;
    let kind = kind.get(1..)?.trim_ascii();
    if name.eq_ignore_ascii_case(b"BEGIN") {
        Some(Boundary::Begin(kind))
    } else if name.eq_ignore_ascii_case(b"END") {
        Some(Boundary::End(kind))
    } else {
        None
    }
}

/// Texte sans ses replis.
pub(crate) fn unfolded(text: &[u8]) -> Cow<'_, [u8]> {
    let folded = |at: usize| matches!(text.get(at + 1), Some(b' ' | b'\t'));
    if !memchr::memchr_iter(b'\n', text).any(folded) {
        return Cow::Borrowed(text);
    }
    let mut out = Vec::with_capacity(text.len());
    let mut start = 0;
    for at in memchr::memchr_iter(b'\n', text) {
        if folded(at) {
            let line = text.get(start..at).unwrap_or_default();
            out.extend_from_slice(line.strip_suffix(b"\r").unwrap_or(line));
            start = at + 2;
        }
    }
    out.extend_from_slice(text.get(start..).unwrap_or_default());
    Cow::Owned(out)
}
