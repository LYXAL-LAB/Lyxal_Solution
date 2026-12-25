// SPDX-License-Identifier: AGPL-3.0-only

//! Mots vides du classifieur : listes de Stalwart (`stopwords.txt`), lues une fois.

use crate::text::Language;
use ahash::AHashSet;
use std::sync::LazyLock;

const WORDS: &str = include_str!("stopwords.txt");

/// Listes par langue, dans l'ordre du fichier.
static LISTS: LazyLock<Vec<(&'static str, AHashSet<&'static str>)>> = LazyLock::new(|| {
    let mut lists: Vec<(&'static str, AHashSet<&'static str>)> = Vec::new();
    for line in WORDS.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            lists.push((name, AHashSet::new()));
        } else if let Some((_, words)) = lists.last_mut() {
            words.extend(line.split_ascii_whitespace());
        }
    }
    lists
});

fn section(language: Language) -> &'static str {
    match language {
        Language::Arabic => "arabic",
        Language::Danish => "danish",
        Language::Dutch => "dutch",
        Language::English => "english",
        Language::Finnish => "finnish",
        Language::French => "french",
        Language::German => "german",
        Language::Greek => "greek",
        Language::Hungarian => "hungarian",
        Language::Italian => "italian",
        Language::Norwegian => "norwegian",
        Language::Portuguese => "portuguese",
        Language::Romanian => "romanian",
        Language::Russian => "russian",
        Language::Spanish => "spanish",
        Language::Swedish => "swedish",
        Language::Tamil => "tamil",
        Language::Turkish => "turkish",
    }
}

/// Mots vides d'une langue (en minuscules) ; `None` : aucune liste.
pub(super) fn stop_words(language: Language) -> Option<&'static AHashSet<&'static str>> {
    let name = section(language);
    LISTS
        .iter()
        .find(|(section, _)| *section == name)
        .map(|(_, words)| words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_is_read() {
        assert_eq!(LISTS.len(), 17);
        assert!(LISTS.iter().all(|(_, words)| words.len() > 40));
        assert!(stop_words(Language::English).is_some_and(|words| words.contains("the")));
        assert!(stop_words(Language::French).is_some_and(|words| words.contains("avec")));
        assert!(stop_words(Language::Tamil).is_none());
    }
}
