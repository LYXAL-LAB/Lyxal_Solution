// SPDX-License-Identifier: AGPL-3.0-only

//! Découpage d'un texte en mots et normalisation (plan du lot 9, §3.6.1).
//!
//! * Mots : frontières de mots Unicode (UAX #29, `unicode-segmentation`) ; un mot qui porte une
//!   ponctuation interne (`jean.dupont`, `l'été`, `12,50`) donne aussi chacun de ses morceaux
//!   alphanumériques. Chinois, japonais et coréen : bigrammes de caractères d'une suite d'idéogrammes,
//!   de kana ou de syllabes hangûl (un caractère seul s'il est isolé), sans dictionnaire.
//! * Normalisation : minuscules Unicode, décomposition NFKD, marques diacritiques retirées
//!   (`Été` → `ete`, `ﬁ` → `fi`) ; mot gardé de 1 à [`MAX_WORD_CHARS`] caractères.
//!
//! Le même découpage sert l'indexation d'un message et le texte cherché : un mot cherché se
//! retrouve exactement comme il a été rangé.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// Caractères au plus d'un mot rangé (normalisé) ; un mot plus long est écarté.
pub const MAX_WORD_CHARS: usize = 64;

/// Mot lu dans un texte : forme en minuscules (pour la racine) et forme normalisée (rangée).
#[derive(Clone, PartialEq, Eq)]
pub struct Word {
    /// Minuscules Unicode, accents gardés (entrée de la racinisation).
    pub lower: String,
    /// Forme normalisée (minuscules, NFKD, sans marque diacritique).
    pub normalized: String,
    /// Bigramme d'idéogrammes (jamais racinisé ni pris par préfixe).
    pub cjk: bool,
}

impl std::fmt::Debug for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Aucun texte du message dans une trace
        f.debug_struct("Word").finish_non_exhaustive()
    }
}

/// Forme normalisée d'un texte court (minuscules, NFKD, marques retirées).
pub fn normalize(text: &str) -> String {
    text.to_lowercase()
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .collect()
}

/// Vrai pour un caractère écrit sans espace entre les mots (idéogramme, kana, hangûl).
pub(crate) fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF       // jamos hangûl
        | 0x3040..=0x30FF     // hiragana, katakana
        | 0x3130..=0x318F     // jamos de compatibilité
        | 0x31F0..=0x31FF     // katakana phonétiques
        | 0x3400..=0x4DBF     // extension A
        | 0x4E00..=0x9FFF     // idéogrammes unifiés
        | 0xAC00..=0xD7AF     // syllabes hangûl
        | 0xF900..=0xFAFF     // idéogrammes de compatibilité
        | 0xFF66..=0xFF9F     // katakana demi-chasse
        | 0x20000..=0x3134F) // extensions B à G
}

/// Rangée d'un mot normalisé ; `None` hors des bornes.
fn word(lower: &str, cjk: bool) -> Option<Word> {
    let normalized = normalize(lower);
    let chars = normalized.chars().count();
    if chars == 0 || chars > MAX_WORD_CHARS || !normalized.chars().any(char::is_alphanumeric) {
        return None;
    }
    Some(Word {
        lower: lower.to_string(),
        normalized,
        cjk,
    })
}

/// Bigrammes d'une suite de caractères CJK (le caractère seul pour une suite d'un caractère).
fn bigrams(run: &[char], out: &mut impl FnMut(Word)) {
    if run.len() == 1 {
        let text: String = run.iter().collect();
        if let Some(word) = word(&text.to_lowercase(), true) {
            out(word);
        }
        return;
    }
    for pair in run.windows(2) {
        let text: String = pair.iter().collect();
        if let Some(word) = word(&text.to_lowercase(), true) {
            out(word);
        }
    }
}

/// Appelle `out` pour chaque mot de `text`, dans l'ordre (doublons compris).
pub fn words(text: &str, mut out: impl FnMut(Word)) {
    let mut run: Vec<char> = Vec::new();
    for segment in text.split_word_bounds() {
        let mut chars = segment.chars();
        let Some(first) = chars.next() else {
            continue;
        };
        if is_cjk(first) {
            run.extend(segment.chars().filter(|c| is_cjk(*c)));
            continue;
        }
        if !run.is_empty() {
            bigrams(&run, &mut out);
            run.clear();
        }
        if !segment.chars().any(char::is_alphanumeric) {
            continue;
        }
        let lower = segment.to_lowercase();
        let whole = word(&lower, false);
        // Ponctuation interne : chaque morceau alphanumérique est aussi un mot
        let split = lower.chars().any(|c| !c.is_alphanumeric());
        if let Some(whole) = whole {
            out(whole);
        }
        if split {
            for piece in lower.split(|c: char| !c.is_alphanumeric()) {
                if let Some(piece) = word(piece, false) {
                    out(piece);
                }
            }
        }
    }
    if !run.is_empty() {
        bigrams(&run, &mut out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Vec<String> {
        let mut found = Vec::new();
        words(text, |word| found.push(word.normalized));
        found
    }

    #[test]
    fn latin_words_lose_case_accents_and_ligatures() {
        assert_eq!(all("Été À l'ŒUVRE"), ["ete", "a", "l'œuvre", "l", "œuvre"]);
        assert_eq!(all("ﬁchier Ångström"), ["fichier", "angstrom"]);
        assert_eq!(normalize("RÉGLER"), "regler");
    }

    #[test]
    fn addresses_and_numbers_give_their_pieces() {
        assert_eq!(
            all("jean.dupont@exemple.fr 12,50 €"),
            [
                "jean.dupont",
                "jean",
                "dupont",
                "exemple.fr",
                "exemple",
                "fr",
                "12,50",
                "12",
                "50"
            ]
        );
    }

    #[test]
    fn other_scripts_are_words_too() {
        assert_eq!(all("Привет мир"), ["привет", "мир"]);
        assert_eq!(all("Καλημέρα"), ["καλημερα"]);
        assert_eq!(all("مرحبا بالعالم"), ["مرحبا", "بالعالم"]);
    }

    #[test]
    fn cjk_runs_become_bigrams() {
        assert_eq!(
            all("東京都に行く"),
            ["東京", "京都", "都に", "に行", "行く"]
        );
        assert_eq!(all("会 議"), ["会", "議"]);
        // Syllabes hangûl décomposées en jamos par NFKD, des deux côtés
        assert_eq!(
            all("한국어 abc"),
            [normalize("한국"), normalize("국어"), "abc".to_string()]
        );
    }

    #[test]
    fn bounds_and_punctuation() {
        assert!(all("  ... --- !!! ").is_empty());
        let long = "a".repeat(MAX_WORD_CHARS + 1);
        assert!(all(&long).is_empty());
        assert_eq!(all(&"b".repeat(MAX_WORD_CHARS)).len(), 1);
        assert_eq!(
            format!(
                "{:?}",
                Word {
                    lower: "x".into(),
                    normalized: "x".into(),
                    cjk: false
                }
            ),
            "Word { .. }"
        );
    }
}
