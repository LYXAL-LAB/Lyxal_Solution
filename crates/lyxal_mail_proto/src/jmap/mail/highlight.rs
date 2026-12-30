// SPDX-License-Identifier: AGPL-3.0-only

//! Mots cherchés mis en évidence dans un texte (`SearchSnippet`, RFC 8621 §5).
//!
//! Un mot du texte est trouvé comme l'index plein texte le trouve : par sa forme normalisée, par
//! sa racine, ou par son début (sujet). Le résultat est du HTML : tout le texte y est échappé, et
//! seules les marques `<mark>` et `</mark>` y sont des balises.

use std::collections::HashSet;
use std::fmt;
use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::text::{is_cjk, stemmed, words, Criterion, Language, Word};

const OPEN: &str = "<mark>";
const CLOSE: &str = "</mark>";
/// Texte gardé avant le premier mot trouvé, en octets échappés.
const CONTEXT_BYTES: usize = 80;

/// Mots à mettre en évidence.
#[derive(Clone, Default)]
pub struct Needles {
    /// Formes et racines, comme l'index les range.
    whole: HashSet<String>,
    /// Débuts de mots.
    prefixes: HashSet<String>,
    languages: Vec<Language>,
}

impl fmt::Debug for Needles {
    /// Les mots cherchés ne sont jamais écrits.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Needles").finish_non_exhaustive()
    }
}

impl Needles {
    /// Aucun mot ; `languages` : langues des racines des critères.
    pub fn new(languages: &[Language]) -> Self {
        Self {
            languages: languages.to_vec(),
            ..Self::default()
        }
    }

    /// Ajoute les mots d'un critère de mots entiers ou de racines.
    pub fn whole(&mut self, criterion: &Criterion) {
        self.whole.extend(texts(criterion));
    }

    /// Ajoute les mots d'un critère de débuts de mots.
    pub fn prefixes(&mut self, criterion: &Criterion) {
        self.prefixes.extend(texts(criterion));
    }

    /// Vrai sans aucun mot.
    pub fn is_empty(&self) -> bool {
        self.whole.is_empty() && self.prefixes.is_empty()
    }

    fn matches(&self, word: &Word) -> bool {
        let normalized = word.normalized.as_str();
        self.whole.contains(normalized)
            || stemmed(word, &self.languages)
                .iter()
                .any(|form| self.whole.contains(form))
            || self
                .prefixes
                .iter()
                .any(|prefix| normalized.starts_with(prefix.as_str()))
    }

    /// Vrai si un des mots de `text`, morceau d'un segment, est cherché.
    fn found(&self, text: &str) -> bool {
        let mut found = false;
        words(text, |word| found = found || self.matches(&word));
        found
    }

    /// Passages de `text` à marquer, dans l'ordre et sans recouvrement ; s'arrête au premier qui
    /// commence à plus de `reach` octets du premier trouvé.
    fn spans(&self, text: &str, reach: usize) -> Vec<Range<usize>> {
        let mut spans: Vec<Range<usize>> = Vec::new();
        // Caractère précédent d'une suite sans espaces (idéogrammes) : cherchée par paires
        let mut previous: Option<Range<usize>> = None;
        for (start, segment) in text.split_word_bound_indices() {
            if spans
                .first()
                .is_some_and(|first| start > first.start + reach)
            {
                break;
            }
            if segment.starts_with(is_cjk) {
                for (at, c) in segment.char_indices().filter(|(_, c)| is_cjk(*c)) {
                    let here = start + at..start + at + c.len_utf8();
                    let pair = previous.replace(here.clone());
                    let pair = pair.map_or(here.start, |previous| previous.start)..here.end;
                    if text.get(pair.clone()).is_some_and(|text| self.found(text)) {
                        push(&mut spans, pair);
                    }
                }
                continue;
            }
            previous = None;
            if !segment.contains(char::is_alphanumeric) {
                continue;
            }
            let pieces = pieces(segment);
            // Un mot d'un seul morceau est déjà vu en entier
            let mut seen = pieces.first() == Some(&(0..segment.len()));
            for piece in pieces {
                if segment
                    .get(piece.clone())
                    .is_some_and(|text| self.found(text))
                {
                    seen = true;
                    push(&mut spans, start + piece.start..start + piece.end);
                }
            }
            if !seen && self.found(segment) {
                push(&mut spans, start..start + segment.len());
            }
        }
        spans
    }

    /// Texte entier, mots trouvés marqués, coupé à `max` octets ; `None` si aucun n'est trouvé.
    pub fn mark(&self, text: &str, max: usize) -> Option<String> {
        let line = one_line(text);
        // Rien n'est montré au-delà de `max`
        let spans = self.spans(&line, max);
        (!spans.is_empty()).then(|| write(&line, 0, &spans, max))
    }

    /// Passage de `text` autour du premier mot trouvé, `max` octets au plus, marques comprises ;
    /// `None` si aucun n'est trouvé.
    pub fn passage(&self, text: &str, max: usize) -> Option<String> {
        let line = one_line(text);
        let spans = self.spans(&line, max);
        let first = spans.first()?.start;
        // Recule d'un mot à la fois tant que le contexte est court
        let mut start = first;
        let mut context = 0;
        for (at, c) in line.get(..first)?.char_indices().rev() {
            context += escaped(c).map_or(c.len_utf8(), str::len);
            if context > CONTEXT_BYTES.min(max / 3) {
                break;
            }
            if at == 0 || line.get(..at).is_some_and(|before| before.ends_with(' ')) {
                start = at;
            }
        }
        Some(write(&line, start, &spans, max))
    }
}

fn texts(criterion: &Criterion) -> impl Iterator<Item = String> + '_ {
    criterion
        .groups()
        .iter()
        .flatten()
        .map(|term| term.text().to_owned())
}

/// Ajoute un passage, réuni au précédent s'ils se touchent.
fn push(spans: &mut Vec<Range<usize>>, span: Range<usize>) {
    match spans.last_mut() {
        Some(last) if span.start <= last.end => last.end = last.end.max(span.end),
        _ => spans.push(span),
    }
}

/// Morceaux alphanumériques d'un segment.
fn pieces(segment: &str) -> Vec<Range<usize>> {
    let mut pieces: Vec<Range<usize>> = Vec::new();
    for (at, c) in segment.char_indices().filter(|(_, c)| c.is_alphanumeric()) {
        match pieces.last_mut() {
            Some(last) if last.end == at => last.end = at + c.len_utf8(),
            _ => pieces.push(at..at + c.len_utf8()),
        }
    }
    pieces
}

/// Mots séparés par une seule espace, sans caractère de commande.
fn one_line(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        if !line.is_empty() {
            line.push(' ');
        }
        line.extend(word.chars().filter(|c| !c.is_control()));
    }
    line
}

fn escaped(c: char) -> Option<&'static str> {
    Some(match c {
        '&' => "&amp;",
        '<' => "&lt;",
        '>' => "&gt;",
        '"' => "&quot;",
        '\'' => "&#39;",
        _ => return None,
    })
}

/// Écrit `line` depuis `start`, passages marqués, dans `max` octets : ni caractère, ni entité, ni
/// marque coupés.
fn write(line: &str, start: usize, spans: &[Range<usize>], max: usize) -> String {
    let mut out = String::new();
    let mut spans = spans.iter().skip_while(|span| span.end <= start).peekable();
    let mut inside = false;
    // Fin du dernier mot entier hors d'une marque : où couper
    let mut whole = 0;
    for (at, c) in line.get(start..).unwrap_or_default().char_indices() {
        let at = start + at;
        if inside && spans.peek().is_some_and(|span| at >= span.end) {
            out.push_str(CLOSE);
            inside = false;
            whole = out.len();
            spans.next();
        }
        if !inside && c == ' ' {
            whole = out.len();
        }
        let opens = !inside && spans.peek().is_some_and(|span| at >= span.start);
        let mut buffer = [0; 4];
        let text = escaped(c).unwrap_or_else(|| c.encode_utf8(&mut buffer));
        let open = if opens { OPEN.len() } else { 0 };
        let close = if inside || opens { CLOSE.len() } else { 0 };
        if out.len() + open + text.len() + close > max {
            if inside {
                out.push_str(CLOSE);
            } else if out.get(..whole).is_some_and(|kept| kept.contains(CLOSE)) {
                out.truncate(whole);
            }
            return out;
        }
        if opens {
            out.push_str(OPEN);
            inside = true;
        }
        out.push_str(text);
    }
    if inside {
        out.push_str(CLOSE);
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::text::{CriterionKind, Field};

    const LANGUAGES: [Language; 2] = [Language::French, Language::English];

    fn whole(text: &str) -> Needles {
        let mut needles = Needles::new(&LANGUAGES);
        needles.whole(&Criterion::new(CriterionKind::Text, text, &LANGUAGES).unwrap());
        needles
    }

    fn prefix(text: &str) -> Needles {
        let mut needles = Needles::new(&LANGUAGES);
        let kind = CriterionKind::Prefix(Field::Subject);
        needles.prefixes(&Criterion::new(kind, text, &LANGUAGES).unwrap());
        needles
    }

    #[test]
    fn words_are_marked_as_the_index_finds_them() {
        for (needles, text, expected) in [
            (
                whole("facture"),
                "Vos Factures du mois",
                "Vos <mark>Factures</mark> du mois",
            ),
            (
                whole("ete"),
                "L'Été <b>",
                "L&#39;<mark>Été</mark> &lt;b&gt;",
            ),
            (
                prefix("fact"),
                "Re: facturation & co",
                "Re: <mark>facturation</mark> &amp; co",
            ),
            (
                whole("12,50"),
                "Total 12,50 EUR",
                "Total <mark>12</mark>,<mark>50</mark> EUR",
            ),
            (whole("東京"), "我在東京都", "我在<mark>東京</mark>都"),
            (whole("東京都"), "我在東京都", "我在<mark>東京都</mark>"),
        ] {
            assert_eq!(needles.mark(text, 255).as_deref(), Some(expected), "{text}");
        }
        assert_eq!(whole("devis").mark("Vos factures", 255), None);
        assert_eq!(prefix("fact").mark("artefact", 255), None);
        assert!(Needles::new(&LANGUAGES).is_empty());
    }

    #[test]
    fn a_passage_surrounds_the_first_word_found() {
        let before = "mot ".repeat(200);
        let after = "& suite ".repeat(200);
        let text = format!("{before}\r\n\tchantier\u{7} {after}");
        let passage = whole("chantier").passage(&text, 255).unwrap();
        assert!(passage.len() <= 255 && passage.len() > 200, "{passage}");
        assert!(passage.starts_with("mot mot "), "{passage}");
        assert!(
            passage.contains(" <mark>chantier</mark> &amp; suite"),
            "{passage}"
        );
        assert!(
            passage.ends_with("suite") || passage.ends_with("&amp;"),
            "{passage}"
        );
        assert_eq!(whole("chantier").passage(&before, 255), None);
    }

    #[test]
    fn nothing_is_ever_cut_in_the_middle() {
        let text = format!("{} <\"été'> & {}", "é<&".repeat(30), "été ".repeat(60));
        let word = "é".repeat(60);
        for max in [30, 31, 32, 33, 60, 100, 254, 255] {
            for (needles, text) in [
                (whole("été"), text.as_str()),
                (whole(&word), &format!("a {word} b")),
            ] {
                let passage = needles.passage(text, max).unwrap();
                assert!(passage.len() <= max, "{max} {passage}");
                assert_eq!(
                    passage.matches(OPEN).count(),
                    passage.matches(CLOSE).count()
                );
                assert!(passage.contains(OPEN), "{max} {passage}");
                let bare = passage.replace(OPEN, "").replace(CLOSE, "");
                let bare = ["&amp;", "&lt;", "&gt;", "&quot;", "&#39;"]
                    .iter()
                    .fold(bare, |bare, entity| bare.replace(entity, ""));
                assert!(
                    !bare.contains(['&', '<', '>', '"', '\'']),
                    "{max} {passage}"
                );
            }
        }
    }
}
