// SPDX-License-Identifier: AGPL-3.0-only

//! Langue d'un texte et racine de ses mots (plan du lot 9, §3.6.1) : langue détectée par
//! `whatlang` (MIT), racine par les algorithmes Snowball de `rust-stemmers` (MIT) pour les
//! 18 langues qu'il offre ; ailleurs, aucune racine (le mot seul est rangé).

use rust_stemmers::{Algorithm, Stemmer};

use super::words::normalize;

/// Octets lus au plus pour détecter la langue d'un texte (début du texte).
const DETECT_SAMPLE_BYTES: usize = 16 * 1024;

/// Langue à racines (algorithme Snowball).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language {
    /// Arabe.
    Arabic,
    /// Danois.
    Danish,
    /// Néerlandais.
    Dutch,
    /// Anglais.
    English,
    /// Finnois.
    Finnish,
    /// Français.
    French,
    /// Allemand.
    German,
    /// Grec.
    Greek,
    /// Hongrois.
    Hungarian,
    /// Italien.
    Italian,
    /// Norvégien.
    Norwegian,
    /// Portugais.
    Portuguese,
    /// Roumain.
    Romanian,
    /// Russe.
    Russian,
    /// Espagnol.
    Spanish,
    /// Suédois.
    Swedish,
    /// Tamoul.
    Tamil,
    /// Turc.
    Turkish,
}

impl Language {
    /// Langue d'un code ISO 639-1 (`fr`, `en`…), sans casse ; `None` pour une langue sans
    /// racines.
    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code.to_ascii_lowercase().as_str() {
            "ar" => Self::Arabic,
            "da" => Self::Danish,
            "nl" => Self::Dutch,
            "en" => Self::English,
            "fi" => Self::Finnish,
            "fr" => Self::French,
            "de" => Self::German,
            "el" => Self::Greek,
            "hu" => Self::Hungarian,
            "it" => Self::Italian,
            "no" | "nb" | "nn" => Self::Norwegian,
            "pt" => Self::Portuguese,
            "ro" => Self::Romanian,
            "ru" => Self::Russian,
            "es" => Self::Spanish,
            "sv" => Self::Swedish,
            "ta" => Self::Tamil,
            "tr" => Self::Turkish,
            _ => return None,
        })
    }

    fn algorithm(self) -> Algorithm {
        match self {
            Self::Arabic => Algorithm::Arabic,
            Self::Danish => Algorithm::Danish,
            Self::Dutch => Algorithm::Dutch,
            Self::English => Algorithm::English,
            Self::Finnish => Algorithm::Finnish,
            Self::French => Algorithm::French,
            Self::German => Algorithm::German,
            Self::Greek => Algorithm::Greek,
            Self::Hungarian => Algorithm::Hungarian,
            Self::Italian => Algorithm::Italian,
            Self::Norwegian => Algorithm::Norwegian,
            Self::Portuguese => Algorithm::Portuguese,
            Self::Romanian => Algorithm::Romanian,
            Self::Russian => Algorithm::Russian,
            Self::Spanish => Algorithm::Spanish,
            Self::Swedish => Algorithm::Swedish,
            Self::Tamil => Algorithm::Tamil,
            Self::Turkish => Algorithm::Turkish,
        }
    }

    /// Langue détectée d'un texte, si `whatlang` la juge sûre et qu'elle a des racines.
    pub fn detect(text: &str) -> Option<Self> {
        let mut end = text.len().min(DETECT_SAMPLE_BYTES);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let info = whatlang::detect(&text[..end])?;
        if !info.is_reliable() {
            return None;
        }
        use whatlang::Lang;
        Some(match info.lang() {
            Lang::Ara => Self::Arabic,
            Lang::Dan => Self::Danish,
            Lang::Nld => Self::Dutch,
            Lang::Eng => Self::English,
            Lang::Fin => Self::Finnish,
            Lang::Fra => Self::French,
            Lang::Deu => Self::German,
            Lang::Ell => Self::Greek,
            Lang::Hun => Self::Hungarian,
            Lang::Ita => Self::Italian,
            Lang::Nob => Self::Norwegian,
            Lang::Por => Self::Portuguese,
            Lang::Ron => Self::Romanian,
            Lang::Rus => Self::Russian,
            Lang::Spa => Self::Spanish,
            Lang::Swe => Self::Swedish,
            Lang::Tam => Self::Tamil,
            Lang::Tur => Self::Turkish,
            _ => return None,
        })
    }

    /// Racine normalisée d'un mot en minuscules (`lower`, accents gardés : les algorithmes
    /// Snowball les lisent), même quand elle est égale au mot : l'index et la recherche
    /// produisent ainsi le même terme de racine (`walk` trouve `walked`, et l'inverse).
    pub fn stem(self, lower: &str) -> Option<String> {
        let stem = normalize(&Stemmer::create(self.algorithm()).stem(lower));
        (!stem.is_empty()).then_some(stem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_stems() {
        assert_eq!(Language::from_code("FR"), Some(Language::French));
        assert_eq!(Language::from_code("zh"), None);
        assert_eq!(Language::French.stem("factures").as_deref(), Some("factur"));
        assert_eq!(Language::French.stem("facturé").as_deref(), Some("factur"));
        assert_eq!(
            Language::English.stem("invoices").as_deref(),
            Some("invoic")
        );
        assert_eq!(Language::English.stem("walk").as_deref(), Some("walk"));
        assert_eq!(Language::English.stem("walked").as_deref(), Some("walk"));
    }

    #[test]
    fn detection_needs_a_reliable_guess() {
        let french = "Bonjour, je vous envoie la facture du mois de novembre. \
            Merci de bien vouloir la régler avant la fin du mois prochain.";
        assert_eq!(Language::detect(french), Some(Language::French));
        let english = "Hello, please find attached the invoice for the month of November. \
            Kindly settle it before the end of next month. We would like to thank you for \
            your business and we are looking forward to working with you again next year.";
        assert_eq!(Language::detect(english), Some(Language::English));
        assert_eq!(Language::detect("ok"), None);
    }
}
