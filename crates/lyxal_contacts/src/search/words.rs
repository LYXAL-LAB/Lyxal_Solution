// SPDX-License-Identifier: AGPL-3.0-only

//! Mots cherchés (RFC 9610 §3.3.1) : tous exigés, `"…"` ou `'…'` cherchés tels quels.

use std::fmt;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Mots et expressions d'une recherche, sans casse ni accents. Un mot se trouve au milieu d'un autre.
#[derive(Clone, PartialEq, Eq)]
pub struct Words(Vec<String>);

/// N'écrit que leur nombre.
impl fmt::Debug for Words {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Words({})", self.0.len())
    }
}

impl Words {
    /// Découpe `text`. Vide, il se trouve partout.
    pub fn parse(text: &str) -> Self {
        let mut words = Vec::new();
        let mut rest = text.trim_start();
        while let Some(first) = rest.chars().next() {
            let quoted = matches!(first, '"' | '\'').then(|| phrase(rest, first));
            let (word, tail) = quoted.flatten().unwrap_or_else(|| {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                let (word, tail) = rest.split_at(end);
                (word.to_string(), tail)
            });
            words.push(fold(&word));
            rest = tail.trim_start();
        }
        words.retain(|word| !word.is_empty());
        Self(words)
    }

    /// Chacun est-il dans l'un de ces textes, déjà pliés ?
    pub(super) fn are_in(&self, texts: &[String]) -> bool {
        self.0
            .iter()
            .all(|word| texts.iter().any(|text| text.contains(word)))
    }

    /// De même, pour les seuls mots qui ont un `@`.
    pub(super) fn addresses_are_in(&self, texts: &[String]) -> bool {
        let mut addresses = self.0.iter().filter(|word| word.contains('@'));
        addresses.all(|word| texts.iter().any(|text| text.contains(word)))
    }
}

/// Expression entre guillemets et la suite ; `None` si le second guillemet manque.
fn phrase(text: &str, quote: char) -> Option<(String, &str)> {
    let mut found = String::new();
    let mut chars = text.strip_prefix(quote)?.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => found.push(chars.next()?),
            c if c == quote => return Some((found, chars.as_str())),
            c => found.push(c),
        }
    }
    None
}

/// Texte sans casse ni accents, chaque suite d'espaces réduite à une.
pub(super) fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    let plain = text.nfkd().filter(|c| !is_combining_mark(*c));
    for c in plain.flat_map(char::to_lowercase) {
        match c {
            c if !c.is_whitespace() => folded.push(c),
            _ if folded.ends_with(' ') || folded.is_empty() => {}
            _ => folded.push(' '),
        }
    }
    folded.truncate(folded.trim_end().len());
    folded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_phrases_are_cut_apart() {
        for (text, words) in [
            ("", &[][..]),
            ("  ", &[]),
            ("Zoé  MARTIN", &["zoe", "martin"]),
            ("\"Rue  de l'Été\" 12", &["rue de l'ete", "12"]),
            ("'a b'c", &["a b", "c"]),
            (r#""a \"b\" \\ c""#, &["a \"b\" \\ c"]),
            ("\"sans fin", &["\"sans", "fin"]),
            ("l'eau", &["l'eau"]),
            ("'hui", &["'hui"]),
            ("\"\"", &[]),
            ("ﬁn Ⅳ", &["fin", "iv"]),
        ] {
            assert_eq!(Words::parse(text).0, words, "{text}");
        }
        assert_eq!(format!("{:?}", Words::parse("a b")), "Words(2)");
    }

    #[test]
    fn every_word_is_wanted() {
        let texts = ["alix exemple".to_string(), "atelier".to_string()];
        for (text, found) in [
            ("ALIX atel", true),
            ("\"alix exemple\"", true),
            ("\"exemple atelier\"", false),
            ("alix absent", false),
            ("", true),
        ] {
            assert_eq!(Words::parse(text).are_in(&texts), found, "{text}");
        }
    }
}
