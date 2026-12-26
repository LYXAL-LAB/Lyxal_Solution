// SPDX-License-Identifier: AGPL-3.0-only

//! Texte reçu, partagé et jamais modifié, et position de chaque ligne logique (écrit pour Lyxal).

use crate::{DavFormatError, Diagnostic, DiagnosticKind, Limit, Limits, MalformedReason};
use memchr::memchr;
use std::{borrow::Cow, fmt, sync::Arc};

const BOM: char = '\u{feff}';

/// Ligne logique (replis compris) d'un [`Source`]. N'a de sens que pour le texte qui l'a donnée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineId(pub(crate) u32);

/// Position d'une ligne logique, en octets.
#[derive(Clone, Copy)]
pub(crate) struct LineSpan {
    /// Premier octet.
    pub start: usize,
    /// Fin du contenu, sans la fin de ligne.
    pub end: usize,
    /// Premier octet après la fin de ligne.
    pub next: usize,
    /// Ligne du fichier, comptée depuis 1.
    pub number: u32,
}

/// [`LineSpan`] rangé sur 32 bits : 16 octets par ligne, contre 32.
#[derive(Clone, Copy)]
struct PackedSpan([u32; 4]);

impl PackedSpan {
    /// `None` au-delà de 4 Gio de texte.
    fn pack(span: LineSpan) -> Option<Self> {
        let pack = |position: usize| u32::try_from(position).ok();
        Some(Self([
            pack(span.start)?,
            pack(span.end)?,
            pack(span.next)?,
            span.number,
        ]))
    }

    fn unpack(self) -> Option<LineSpan> {
        let Self([start, end, next, number]) = self;
        Some(LineSpan {
            start: usize::try_from(start).ok()?,
            end: usize::try_from(end).ok()?,
            next: usize::try_from(next).ok()?,
            number,
        })
    }
}

/// Fin de ligne employée pour les lignes neuves.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Newline {
    CrLf,
    Lf,
}

impl Newline {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::CrLf => "\r\n",
            Self::Lf => "\n",
        }
    }
}

/// Texte reçu, à l'octet près, et position de ses lignes logiques. Copie peu coûteuse.
#[derive(Clone)]
pub struct Source {
    text: Arc<str>,
    lines: Arc<[PackedSpan]>,
    newline: Newline,
}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Source")
            .field("bytes", &self.text.len())
            .field("lines", &self.lines.len())
            .finish()
    }
}

/// Conduite devant des octets qui ne sont pas de l'UTF-8.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InvalidUtf8 {
    Reject,
    Replace,
}

/// Contrôle la taille et l'encodage. Un repli placé dans un caractère est d'abord déplacé après
/// lui (RFC 5545 §3.1) ; `invalid` ne vaut que pour ce qui reste.
pub(crate) fn decode<'x>(
    input: &'x [u8],
    limits: &Limits,
    invalid: InvalidUtf8,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<Cow<'x, str>, DavFormatError> {
    let check_size = |len: usize| {
        if len > limits.max_input_bytes {
            Err(DavFormatError::too_large(Limit::InputBytes))
        } else {
            Ok(())
        }
    };
    check_size(input.len())?;
    if let Ok(text) = std::str::from_utf8(input) {
        return Ok(Cow::Borrowed(text));
    }
    let (bytes, moved) = move_folds_out_of_characters(input);
    if let Some(line) = moved {
        diagnostics.push(Diagnostic {
            kind: DiagnosticKind::FoldInsideCharacter,
            line,
        });
    }
    let error = match String::from_utf8(bytes) {
        Ok(text) => return Ok(Cow::Owned(text)),
        Err(error) => error,
    };
    let valid_up_to = error.utf8_error().valid_up_to();
    let line = line_after(error.as_bytes().get(..valid_up_to).unwrap_or_default());
    if invalid == InvalidUtf8::Reject {
        return Err(DavFormatError::malformed(
            MalformedReason::InvalidUtf8,
            line,
        ));
    }
    let text = String::from_utf8_lossy(error.as_bytes()).into_owned();
    // U+FFFD tient sur trois octets : le texte a pu grossir.
    check_size(text.len())?;
    diagnostics.push(Diagnostic {
        kind: DiagnosticKind::InvalidUtf8Replaced,
        line,
    });
    Ok(Cow::Owned(text))
}

/// Déplace juste après le caractère un repli qui le coupe ; un caractère coupé plusieurs fois
/// garde son premier repli. Tous les autres octets sont recopiés. Rend aussi la ligne du premier
/// caractère rétabli. Temps linéaire : après un essai manqué, seuls des octets qui ne commencent
/// pas un caractère ont été relus.
fn move_folds_out_of_characters(input: &[u8]) -> (Vec<u8>, Option<u32>) {
    let mut out = Vec::with_capacity(input.len());
    let mut first = None;
    let mut position = 0;
    while let Some(&byte) = input.get(position) {
        if let Some(cut) = cut_character(input, position) {
            first.get_or_insert_with(|| line_after(&out));
            out.extend_from_slice(cut.character.as_bytes());
            out.extend_from_slice(cut.fold);
            position = cut.next;
        } else {
            out.push(byte);
            position += 1;
        }
    }
    (out, first)
}

/// Caractère coupé par un repli au moins.
struct CutCharacter<'x> {
    character: String,
    fold: &'x [u8],
    next: usize,
}

fn cut_character(input: &[u8], start: usize) -> Option<CutCharacter<'_>> {
    let length = match input.get(start)? {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return None,
    };
    let mut bytes = Vec::with_capacity(length);
    let mut fold = None;
    let mut next = start;
    while bytes.len() < length {
        if !bytes.is_empty() {
            let size = fold_length(input.get(next..)?);
            if size > 0 {
                let found = input.get(next..next + size)?;
                fold.get_or_insert(found);
                next += size;
                continue;
            }
        }
        let byte = *input.get(next)?;
        if !bytes.is_empty() && !matches!(byte, 0x80..=0xbf) {
            return None;
        }
        bytes.push(byte);
        next += 1;
    }
    Some(CutCharacter {
        fold: fold?,
        character: String::from_utf8(bytes).ok()?,
        next,
    })
}

/// Longueur du repli en tête de `bytes` (`CR` éventuels, `LF`, espace ou tabulation), ou 0.
fn fold_length(bytes: &[u8]) -> usize {
    let returns = bytes.iter().take_while(|&&byte| byte == b'\r').count();
    match bytes.get(returns..) {
        Some([b'\n', b' ' | b'\t', ..]) => returns + 2,
        _ => 0,
    }
}

fn line_after(before: &[u8]) -> u32 {
    let count = memchr::memchr_iter(b'\n', before).count();
    u32::try_from(count).unwrap_or(u32::MAX).saturating_add(1)
}

fn has_control(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .any(|&byte| (byte < 0x20 && byte != b'\t') || byte == 0x7f)
}

/// Retire les `CR` de fin ; un seul est attendu, plusieurs sont tolérés.
fn trim_cr(bytes: &[u8]) -> &[u8] {
    let mut rest = bytes;
    while let [head @ .., b'\r'] = rest {
        rest = head;
    }
    rest
}

/// Relevé d'une ligne logique pendant le découpage.
struct Scanned {
    span: LineSpan,
    content: usize,
    control: bool,
}

impl Source {
    /// Découpe un texte en lignes logiques, dans les bornes.
    pub(crate) fn scan(
        text: &str,
        limits: &Limits,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<Self, DavFormatError> {
        let mut lines = Vec::new();
        let mut position = if text.starts_with(BOM) {
            BOM.len_utf8()
        } else {
            0
        };
        let mut number = 1u32;
        let mut endings = Endings::default();
        let mut empty_reported = false;
        while position < text.len() {
            let line = scan_line(text, position, &mut number, limits, &mut endings)?;
            position = line.span.next;
            let mut report = |kind| {
                diagnostics.push(Diagnostic {
                    kind,
                    line: line.span.number,
                });
            };
            if endings.bare_reported_now() {
                report(DiagnosticKind::BareLineFeed);
            }
            if line.control {
                report(DiagnosticKind::ControlCharacter);
            }
            if line.content == 0 {
                if !empty_reported {
                    empty_reported = true;
                    report(DiagnosticKind::EmptyLine);
                }
                continue;
            }
            if lines.len() >= limits.max_lines || u32::try_from(lines.len()).is_err() {
                return Err(DavFormatError::too_large(Limit::Lines));
            }
            let packed = PackedSpan::pack(line.span);
            lines.push(packed.ok_or(DavFormatError::too_large(Limit::InputBytes))?);
        }
        Ok(Self {
            text: Arc::from(text),
            lines: Arc::from(lines),
            newline: endings.newline(),
        })
    }

    /// Texte reçu, à l'octet près.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub(crate) fn newline(&self) -> Newline {
        self.newline
    }

    pub(crate) fn line_ids(&self) -> impl Iterator<Item = LineId> + use<> {
        // Le nombre de lignes tient sur 32 bits : contrôlé par `scan`.
        (0..u32::try_from(self.lines.len()).unwrap_or(u32::MAX)).map(LineId)
    }

    pub(crate) fn span(&self, line: LineId) -> Option<LineSpan> {
        self.lines.get(usize::try_from(line.0).ok()?)?.unpack()
    }

    /// Ligne du fichier, comptée depuis 1.
    pub(crate) fn number(&self, line: LineId) -> u32 {
        self.span(line).map_or(0, |span| span.number)
    }

    /// Contenu d'une ligne logique, replis retirés.
    pub(crate) fn unfolded(&self, line: LineId) -> Option<Cow<'_, str>> {
        let span = self.span(line)?;
        self.text.get(span.start..span.end).map(unfold)
    }

    /// Octets reçus de `first` à `last` compris, fins de ligne comprises.
    pub(crate) fn raw_lines(&self, first: LineId, last: LineId) -> Option<&str> {
        self.text
            .get(self.span(first)?.start..self.span(last)?.next)
    }
}

impl Source {
    /// Texte des lignes de `first` à `last` comprises, avec ses propres positions. Les numéros de
    /// ligne restent ceux du fichier.
    pub(crate) fn section(&self, first: LineId, last: LineId) -> Option<Self> {
        let start = self.span(first)?.start;
        let text = self.raw_lines(first, last)?;
        let lines = self
            .lines
            .get(usize::try_from(first.0).ok()?..=usize::try_from(last.0).ok()?)?
            .iter()
            .map(|span| {
                let span = span.unpack()?;
                PackedSpan::pack(LineSpan {
                    start: span.start - start,
                    end: span.end - start,
                    next: span.next - start,
                    number: span.number,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            text: Arc::from(text),
            lines: Arc::from(lines),
            newline: self.newline,
        })
    }
}

/// Fins de ligne rencontrées.
#[derive(Default)]
struct Endings {
    crlf: bool,
    bare: bool,
    bare_reported: bool,
}

impl Endings {
    fn bare_reported_now(&mut self) -> bool {
        let now = self.bare && !self.bare_reported;
        self.bare_reported |= self.bare;
        now
    }

    fn newline(&self) -> Newline {
        if self.bare && !self.crlf {
            Newline::Lf
        } else {
            Newline::CrLf
        }
    }
}

fn scan_line(
    text: &str,
    start: usize,
    number: &mut u32,
    limits: &Limits,
    endings: &mut Endings,
) -> Result<Scanned, DavFormatError> {
    let bytes = text.as_bytes();
    let first_number = *number;
    let mut content = 0usize;
    let mut control = false;
    let mut segment = start;
    loop {
        let rest = bytes.get(segment..).unwrap_or_default();
        let feed = memchr(b'\n', rest);
        let raw = rest.get(..feed.unwrap_or(rest.len())).unwrap_or_default();
        let body = trim_cr(raw);
        let returns = raw.len() - body.len();
        let next = segment + raw.len() + usize::from(feed.is_some());
        if feed.is_some() {
            *number = number.saturating_add(1);
            endings.crlf |= returns > 0;
            endings.bare |= returns == 0;
        }
        control |= returns > usize::from(feed.is_some()) || has_control(body);
        content += body.len();
        if content > limits.max_line_bytes {
            return Err(DavFormatError::too_large(Limit::LineBytes));
        }
        let folded = feed.is_some() && matches!(bytes.get(next), Some(b' ' | b'\t'));
        if folded {
            segment = next + 1;
            continue;
        }
        return Ok(Scanned {
            span: LineSpan {
                start,
                end: segment + body.len(),
                next,
                number: first_number,
            },
            content,
            control,
        });
    }
}

/// Retire les replis d'une ligne logique (RFC 5545 §3.1) : fin de ligne suivie d'une espace ou
/// d'une tabulation.
fn unfold(raw: &str) -> Cow<'_, str> {
    if memchr(b'\n', raw.as_bytes()).is_none() {
        return Cow::Borrowed(raw);
    }
    let mut text = String::with_capacity(raw.len());
    let mut segments = raw.split('\n').enumerate().peekable();
    while let Some((index, segment)) = segments.next() {
        let segment = match index {
            0 => segment,
            _ => segment.strip_prefix([' ', '\t']).unwrap_or(segment),
        };
        text.push_str(match segments.peek() {
            Some(_) => segment.trim_end_matches('\r'),
            None => segment,
        });
    }
    Cow::Owned(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(text: &str) -> (Source, Vec<DiagnosticKind>) {
        let mut diagnostics = Vec::new();
        let source = Source::scan(text, &Limits::default(), &mut diagnostics).unwrap();
        (source, diagnostics.iter().map(|d| d.kind).collect())
    }

    fn contents(source: &Source) -> Vec<String> {
        source
            .line_ids()
            .map(|id| source.unfolded(id).unwrap().into_owned())
            .collect()
    }

    #[test]
    fn folded_lines_keep_their_position() {
        let (source, diagnostics) = scan("A:un\r\n  deux\r\n\ttrois\r\nB:x\r\n");
        assert_eq!(contents(&source), ["A:un deuxtrois", "B:x"]);
        assert!(diagnostics.is_empty());
        assert_eq!(source.number(LineId(1)), 4);
        assert_eq!(
            source.raw_lines(LineId(0), LineId(0)),
            Some("A:un\r\n  deux\r\n\ttrois\r\n")
        );
    }

    #[test]
    fn unusual_endings_are_reported_once() {
        let (source, diagnostics) = scan("\u{feff}A:1\nB:2\r\n\r\n\nC:3\r\r\nD:4");
        assert_eq!(contents(&source), ["A:1", "B:2", "C:3", "D:4"]);
        assert_eq!(
            diagnostics,
            [
                DiagnosticKind::BareLineFeed,
                DiagnosticKind::EmptyLine,
                DiagnosticKind::ControlCharacter
            ]
        );
        assert!(source.newline() == Newline::CrLf);
        assert!(scan("A:1\nB:2\n").0.newline() == Newline::Lf);
        assert!(source.as_str().starts_with('\u{feff}'));
    }

    fn decoded(input: &[u8], invalid: InvalidUtf8) -> Option<(String, Vec<DiagnosticKind>)> {
        let mut diagnostics = Vec::new();
        let text = decode(input, &Limits::default(), invalid, &mut diagnostics).ok()?;
        let kinds = diagnostics.iter().map(|d| d.kind).collect();
        Some((text.into_owned(), kinds))
    }

    #[test]
    fn folds_inside_a_character_are_moved_after_it() {
        let moved = vec![DiagnosticKind::FoldInsideCharacter];
        for (input, expected) in [
            (&b"a\xc3\r\n \xa9b"[..], "aé\r\n b"),
            (b"a\xc3\n\t\xa9b", "aé\n\tb"),
            (b"\xe2\x82\r\n \xac.", "€\r\n ."),
            (b"\xe2\r\n \x82\n \xac.", "€\r\n ."),
            (b"\xf0\r\n \x9f\r\n \x8e\r\n \x89", "🎉\r\n "),
            (b"\xf0\r\n \r\n \x9f\x8e\x89", "🎉\r\n "),
            (b"\xc3\r\r\n \xa9", "é\r\r\n "),
            (b"x\r\n y\xc3\r\n \xa9\r\nz\r\n ", "x\r\n yé\r\n \r\nz\r\n "),
        ] {
            let expected = Some((expected.to_string(), moved.clone()));
            assert_eq!(decoded(input, InvalidUtf8::Reject), expected);
            assert_eq!(decoded(input, InvalidUtf8::Replace), expected);
        }
    }

    #[test]
    fn other_invalid_bytes_are_not_repaired() {
        for input in [
            &b"\xc3\r\n\xa9"[..],
            b"\xc3\r\n a",
            b"\xc3 \xa9",
            b"\xc3\r\n ",
            b"\xed\r\n \xa0\x80",
            b"\xff\r\n \xa9",
            b"\r\n \xa9",
        ] {
            assert_eq!(decoded(input, InvalidUtf8::Reject), None);
            let (_, kinds) = decoded(input, InvalidUtf8::Replace).unwrap();
            assert_eq!(kinds, [DiagnosticKind::InvalidUtf8Replaced]);
        }
        let mixed = b"\xc3\r\n \xa9\xff";
        assert_eq!(decoded(mixed, InvalidUtf8::Reject), None);
        assert_eq!(
            decoded(mixed, InvalidUtf8::Replace),
            Some((
                "é\r\n \u{fffd}".into(),
                vec![
                    DiagnosticKind::FoldInsideCharacter,
                    DiagnosticKind::InvalidUtf8Replaced
                ]
            ))
        );
    }

    #[test]
    fn bounds_apply_to_unfolded_content() {
        let limits = Limits {
            max_line_bytes: 4,
            max_lines: 2,
            ..Limits::default()
        };
        let read = |text| Source::scan(text, &limits, &mut Vec::new()).map(|_| ());
        assert_eq!(read("A:1\r\n 2\r\nB:1"), Ok(()));
        assert_eq!(
            read("A:1\r\n 2\r\n 3"),
            Err(DavFormatError::too_large(Limit::LineBytes))
        );
        assert_eq!(
            read("A:\r\nB:\r\nC:"),
            Err(DavFormatError::too_large(Limit::Lines))
        );
    }
}
