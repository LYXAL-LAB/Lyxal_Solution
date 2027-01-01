// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans des fiches dont le texte est chiffré : mots cherchés, et conditions que ce qui est
//! en clair ne tranche pas toujours. Commun aux agendas et aux contacts.

use std::fmt;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Conditions liées entre elles (RFC 8620 §5.5).
#[derive(Debug, Clone)]
pub enum Filter<C> {
    /// Toutes ; vraie si elle est vide.
    All(Vec<Filter<C>>),
    /// Au moins une.
    Any(Vec<Filter<C>>),
    /// Aucune.
    None(Vec<Filter<C>>),
    /// Une condition.
    Is(C),
}

impl<C> Filter<C> {
    /// Réponse, d'après celle que `judge` donne à chaque condition : `None` s'il ne sait pas, et
    /// que les autres ne suffisent pas.
    pub fn judge(&self, judge: &mut impl FnMut(&C) -> Option<bool>) -> Option<bool> {
        let mut any = |all: &[Self], wanted: bool| {
            let mut unsure = false;
            for one in all {
                match one.judge(judge) {
                    Some(answer) if answer == wanted => return Some(true),
                    Some(_) => {}
                    None => unsure = true,
                }
            }
            (!unsure).then_some(false)
        };
        match self {
            Self::All(all) => any(all, false).map(|refused| !refused),
            Self::Any(all) => any(all, true),
            Self::None(all) => any(all, true).map(|found| !found),
            Self::Is(condition) => judge(condition),
        }
    }

    /// Conditions, dans l'ordre.
    pub fn conditions(&self) -> Vec<&C> {
        match self {
            Self::All(all) | Self::Any(all) | Self::None(all) => {
                all.iter().flat_map(Self::conditions).collect()
            }
            Self::Is(condition) => vec![condition],
        }
    }

    /// L'une des conditions est-elle ainsi ?
    pub fn contains(&self, is: &impl Fn(&C) -> bool) -> bool {
        match self {
            Self::All(all) | Self::Any(all) | Self::None(all) => {
                all.iter().any(|one| one.contains(is))
            }
            Self::Is(condition) => is(condition),
        }
    }

    /// Première condition que tout résultat remplit, parmi celles que `pick` reconnaît.
    pub fn required<'f, T>(&'f self, pick: &impl Fn(&'f C) -> Option<T>) -> Option<T> {
        match self {
            Self::All(all) => all.iter().find_map(|one| one.required(pick)),
            Self::Is(condition) => pick(condition),
            Self::Any(_) | Self::None(_) => None,
        }
    }
}

/// Mots et expressions d'une recherche, sans casse ni accents : tous exigés, `"…"` ou `'…'`
/// cherchés tels quels (RFC 9610 §3.3.1). Un mot se trouve au milieu d'un autre.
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

    /// Rien à chercher.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Chacun est-il dans l'un de ces textes, déjà pliés ?
    pub fn are_in(&self, texts: &[String]) -> bool {
        self.0
            .iter()
            .all(|word| texts.iter().any(|text| text.contains(word)))
    }

    /// De même, pour les seuls mots qui ont un `@`.
    pub fn addresses_are_in(&self, texts: &[String]) -> bool {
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
pub fn fold(text: &str) -> String {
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
    fn an_unknown_answer_counts_only_if_the_others_do_not_decide() {
        use Filter::{All, Any, None as Neither};
        let is = |answer| Filter::Is(answer);
        let (yes, no, unsure) = (Some(true), Some(false), None);
        for (filter, answer) in [
            (All(vec![]), yes),
            (Any(vec![]), no),
            (Neither(vec![]), yes),
            (All(vec![is(yes), is(unsure)]), unsure),
            (All(vec![is(unsure), is(no)]), no),
            (Any(vec![is(unsure), is(yes)]), yes),
            (Any(vec![is(no), is(unsure)]), unsure),
            (Neither(vec![is(unsure), is(yes)]), no),
            (Neither(vec![is(no), is(unsure)]), unsure),
            (Neither(vec![Neither(vec![is(yes)])]), yes),
        ] {
            assert_eq!(filter.judge(&mut |answer| *answer), answer, "{filter:?}");
        }
        let number = |one: &i32| (*one > 1).then_some(*one);
        let one = Filter::Is;
        let nested = All(vec![Any(vec![one(3)]), All(vec![one(1), one(2)])]);
        assert_eq!(nested.required(&number), Some(2));
        assert_eq!(nested.conditions(), [&3, &1, &2]);
        assert!(nested.contains(&|one| *one == 3) && !nested.contains(&|one| *one == 4));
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
