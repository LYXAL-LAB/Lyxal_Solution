/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11d du programme courrier) : porté de Stalwart
// `spam-filter/src/modules/classifier.rs` (`spam_collect_tokens`, `TokenBuilder`, `Tokens`,
// `Token`) et `nlp/src/tokenizers/stream.rs` (`WordStemTokenizer`) (commit 3adead9, option AGPL
// de la double licence) ; numéro d'AS (`Token::Asn`) non repris ; jetons rendus en octets
// (emplacement ‖ valeur) triés et bornés ([`MAX_TOKENS`]) ; langue et racines par
// [`crate::text`] (racines sans accents), découpage des langues sans espaces par bigrammes à la
// place des dictionnaires chinois et japonais ; catégories Unicode par `unicode-properties` ;
// un mot de moins de seize caractères n'est plus amputé quand il dépasse seize octets.

//! Jetons d'un message pour le classifieur.

use super::super::{
    context::{Email, Hostname, Location, SpamContext, TextPart},
    html::{HtmlToken, A, ALT, HREF, IMG, SRC, TITLE},
    input::DmarcResult,
    tokens::{TokenType, TypesTokenizer},
};
use super::stopwords::stop_words;
use crate::text::{words, Language};
use ahash::{AHashMap, AHashSet};
use std::borrow::Cow;
use unicode_normalization::UnicodeNormalization;
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};
use unicode_security::mixed_script::AugmentedScriptSet;

/// Caractères gardés d'un mot.
const MAX_TOKEN_LENGTH: usize = 16;

/// Jetons gardés d'un message : au-delà, les plus fréquents (puis l'ordre des octets).
pub const MAX_TOKENS: usize = 10_000;

/// Emplacement d'un jeton : les deux premiers octets, comme dans la source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub(crate) enum Prefix {
    Word = 0,
    Number = 1,
    Alphanumeric = 2,
    UnicodeCategory = 3,
    Sender = 4,
    Url = 6,
    Email = 7,
    Hostname = 8,
    Attachment = 9,
    MimeType = 10,
    HtmlImage = 11,
    HtmlAnchor = 12,
}

/// Jetons d'un message, sans rien garder du message : emplacement et valeur en octets, poids en
/// échelle logarithmique, triés. Contiennent des mots du message : jamais journalisés, jamais
/// rangés ([`MessageTokens::features`] rend des empreintes à clé).
#[derive(Clone, Default, PartialEq)]
pub struct MessageTokens {
    pub(crate) tokens: Vec<(Vec<u8>, f32)>,
}

impl std::fmt::Debug for MessageTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageTokens")
            .field("len", &self.tokens.len())
            .finish_non_exhaustive()
    }
}

impl MessageTokens {
    /// Nombre de jetons ([`MAX_TOKENS`] au plus).
    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    /// Vrai sans aucun jeton.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// Jetons d'un message lu (étapes « domaines » et « liens » de l'analyse faites).
    pub(crate) fn collect(ctx: &SpamContext<'_>) -> Self {
        let counts = collect(ctx).counts;
        let mut tokens: Vec<(Vec<u8>, f32)> = counts.into_iter().collect();
        if tokens.len() > MAX_TOKENS {
            tokens.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            tokens.truncate(MAX_TOKENS);
        }
        tokens.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        for (_, weight) in &mut tokens {
            *weight = weight.ln_1p();
        }
        Self { tokens }
    }
}

/// Racines des mots d'un texte, dans sa langue (anglais si elle n'est pas sûre, comme la source).
struct WordStems {
    language: Language,
    stop_words: Option<&'static AHashSet<&'static str>>,
}

impl WordStems {
    fn new(text: &str) -> Self {
        let language = Language::detect(text).unwrap_or(Language::English);
        Self {
            language,
            stop_words: stop_words(language),
        }
    }

    /// Racines de `lower` (minuscules) : aucune pour un mot vide, une pour un mot, ses bigrammes
    /// pour une suite sans espaces (chinois, japonais, coréen).
    fn stems(&self, lower: &str, mut out: impl FnMut(&str)) {
        if self.stop_words.is_some_and(|words| words.contains(lower)) {
            return;
        }
        if lower.is_ascii() {
            if let Some(stem) = self.language.stem(lower) {
                out(truncate_word(&stem));
            }
            return;
        }
        let mut cjk = false;
        words(lower, |word| {
            if word.cjk {
                cjk = true;
                out(&word.normalized);
            }
        });
        if !cjk {
            if let Some(stem) = self.language.stem(lower) {
                out(truncate_word(&stem));
            }
        }
    }
}

#[derive(Default)]
struct Tokens {
    counts: AHashMap<Vec<u8>, f32>,
}

/// Mots d'une partie et leur nombre : chaque mot distinct n'est mis en racine qu'une fois.
#[derive(Default)]
struct WordCounts<'x>(AHashMap<&'x str, u32>);

impl<'x> WordCounts<'x> {
    fn push(&mut self, word: &'x str) {
        let count = self.0.entry(word).or_insert(0);
        *count = count.saturating_add(1);
    }
}

fn collect(ctx: &SpamContext<'_>) -> Tokens {
    let mut tokens = Tokens::default();

    // Expéditeurs ; `!` quand DMARC n'est pas `pass`
    if ctx
        .input
        .dmarc
        .is_some_and(|result| result != DmarcResult::Pass)
    {
        tokens.insert(Prefix::Sender, "!");
    }
    for email in [&ctx.output.env_from_addr, &ctx.output.from.email] {
        tokens.insert_email(email, true);
    }

    // Adresses écrites dans le message
    for email in &ctx.output.emails {
        let address = &email.element.email;
        match email.location {
            Location::HeaderReplyTo | Location::HeaderDnt => tokens.insert_email(address, true),
            Location::BodyText
            | Location::BodyHtml
            | Location::Attachment
            | Location::HeaderSubject => {
                if !ctx.is_trusted_domain(address.domain_part.sld_or_default()) {
                    tokens.insert_email(address, false);
                }
            }
            _ => {}
        }
    }

    // Liens
    for url in &ctx.output.urls {
        let Some(url) = &url.element.url_parsed else {
            continue;
        };
        if ctx.is_trusted_domain(url.host.sld_or_default()) {
            continue;
        }
        if let Some(sld) = &url.host.sld {
            tokens.insert(Prefix::Url, sld);
            if sld != &url.host.fqdn {
                tokens.insert(Prefix::Url, &url.host.fqdn);
            }
        } else {
            tokens.insert(Prefix::Url, &url.host.fqdn);
        }
        tokens.insert_path(url.parts.path());
    }

    // Noms de machines
    for domain in &ctx.output.domains {
        if matches!(
            domain.location,
            Location::HeaderReceived | Location::HeaderMid | Location::Ehlo | Location::Tcp
        ) {
            let host = Hostname::new(&domain.element);
            let sld = host.sld_or_default();
            if !ctx.is_trusted_domain(sld) {
                if !sld.is_empty() && sld != host.fqdn {
                    tokens.insert(Prefix::Hostname, sld);
                }
                tokens.insert(Prefix::Hostname, &host.fqdn);
            }
        }
    }

    // Pièces jointes et types MIME
    for part in ctx.input.message.root().parts() {
        if let Some((name, extension)) = part
            .attachment_name()
            .and_then(|name| name.rsplit_once('.'))
        {
            if !extension.is_empty() {
                tokens.insert_marked(
                    Prefix::Attachment,
                    "!",
                    &truncate_word(extension).to_lowercase(),
                );
            }
            let name = name.to_lowercase();
            let stems = WordStems::new(&name);
            for token in TypesTokenizer::new(&name) {
                if let TokenType::Alphabetic(word) = token.word {
                    stems.stems(word, |stem| {
                        tokens.insert_marked(Prefix::Attachment, "_", stem);
                    });
                }
            }
        }
        if let Some(content_type) = part.content_type() {
            let mut value = content_type.ctype().to_ascii_lowercase();
            if let Some(subtype) = content_type.subtype() {
                value.push('/');
                value.push_str(&subtype.to_ascii_lowercase());
            }
            tokens.insert(Prefix::MimeType, &value);
        }
    }

    // Sujet
    if !ctx.output.subject_tokens.is_empty() {
        let stems = WordStems::new(&ctx.output.subject_thread_lc);
        for token in &ctx.output.subject_tokens {
            tokens.insert_type(&stems, token, false);
        }
    }

    // Parties en texte ; l'autre forme du corps n'ajoute que les jetons absents de la première
    let body = ctx
        .input
        .message
        .html_body()
        .next()
        .or_else(|| ctx.input.message.text_body().next())
        .map(|part| part.id() as usize);
    let mut alternative = Tokens::default();
    for (index, part) in ctx.output.text_parts.iter().enumerate() {
        let is_body = Some(index) == body;
        if is_body || !ctx.input.is_body(index as u32) {
            tokens.insert_text_part(part, is_body);
        } else {
            alternative.insert_text_part(part, false);
        }
    }
    for (token, count) in alternative.counts {
        tokens.counts.entry(token).or_insert(count);
    }
    tokens
}

impl Tokens {
    fn add(&mut self, prefix: Prefix, value: &[u8], count: u32) {
        *self.counts.entry(key(prefix, value)).or_insert(0.0) += count as f32;
    }

    fn insert(&mut self, prefix: Prefix, value: &str) {
        self.add(prefix, value.as_bytes(), 1);
    }

    fn insert_marked(&mut self, prefix: Prefix, mark: &str, value: &str) {
        self.add(prefix, [mark, value].concat().as_bytes(), 1);
    }

    fn insert_if_missing(&mut self, prefix: Prefix, value: &str) {
        self.counts
            .entry(key(prefix, value.as_bytes()))
            .or_insert(1.0);
    }

    fn insert_email(&mut self, email: &Email, is_sender: bool) {
        if email.address.is_empty() {
            return;
        }
        let prefix = if is_sender {
            Prefix::Sender
        } else {
            Prefix::Email
        };
        self.insert_if_missing(prefix, &email.address);
        self.insert_if_missing(prefix, &email.domain_part.fqdn);
        if let Some(sld) = &email.domain_part.sld {
            if !sld.is_empty() && sld != &email.domain_part.fqdn {
                self.insert_if_missing(prefix, sld);
            }
        }
    }

    /// Mots d'un chemin de lien.
    fn insert_path(&mut self, path: &str) {
        for word in path
            .split(['/', '.', '_'])
            .filter(|word| word.len() > 2 && word.chars().all(char::is_alphabetic))
        {
            self.insert_marked(Prefix::Url, "_", truncate_word(word));
        }
    }

    fn insert_text_part(&mut self, part: &TextPart<'_>, is_body: bool) {
        let (text, tokens, html) = match part {
            TextPart::Plain { text_body, tokens } => (text_body, tokens, &[][..]),
            TextPart::Html {
                text_body,
                tokens,
                html_tokens,
                ..
            } => (text_body, tokens, html_tokens.as_slice()),
            TextPart::None => return,
        };
        let stems = WordStems::new(text);
        let mut counts = WordCounts::default();
        for token in tokens {
            if let TokenType::Alphabetic(word) = token {
                counts.push(word.as_ref());
            } else {
                self.insert_type(&stems, token, is_body);
            }
        }
        if is_body {
            if !tokens
                .iter()
                .any(|token| matches!(token, TokenType::Alphabetic(_)))
            {
                self.insert(Prefix::Word, "_null");
            }
            for token in html {
                if let HtmlToken::StartTag {
                    name: A | IMG,
                    attributes,
                    ..
                } = token
                {
                    for (name, value) in attributes {
                        let Some(value) = value else { continue };
                        match *name {
                            ALT | TITLE => {
                                for token in TypesTokenizer::new(value) {
                                    if let TokenType::Alphabetic(word) = token.word {
                                        counts.push(word);
                                    } else {
                                        self.insert_type(&stems, &token.word, is_body);
                                    }
                                }
                            }
                            SRC => self.insert(Prefix::HtmlImage, scheme(value)),
                            HREF => self.insert(Prefix::HtmlAnchor, scheme(value)),
                            _ => {}
                        }
                    }
                }
            }
        }
        for (word, count) in counts.0 {
            self.insert_alphabetic(&stems, word, is_body, count);
        }
    }

    fn insert_type<T: AsRef<str>, E, U, I>(
        &mut self,
        stems: &WordStems,
        token: &TokenType<T, E, U, I>,
        is_body: bool,
    ) {
        match token {
            TokenType::Alphabetic(word) => self.insert_alphabetic(stems, word.as_ref(), is_body, 1),
            TokenType::Alphanumeric(word) => self.insert_alphanumeric(word.as_ref()),
            TokenType::UrlNoHost(url) => self.insert_path(&url.as_ref().to_lowercase()),
            TokenType::Integer(number) => self.insert_number(number.as_ref(), false),
            TokenType::Float(number) => self.insert_number(number.as_ref(), true),
            TokenType::Other(ch) | TokenType::Punctuation(ch) => {
                if let Some(category) = category(*ch) {
                    self.insert(Prefix::UnicodeCategory, category);
                }
            }
            TokenType::IpAddr(_) => self.insert(Prefix::Url, "!ip"),
            TokenType::Email(_)
            | TokenType::Url(_)
            | TokenType::UrlNoScheme(_)
            | TokenType::Space => {}
        }
    }

    fn insert_alphabetic(&mut self, stems: &WordStems, word: &str, is_body: bool, count: u32) {
        if word.is_ascii() {
            stems.stems(&word.to_ascii_lowercase(), |stem| {
                self.add(Prefix::Word, stem.as_bytes(), count);
            });
            if is_body && word.len() > 3 && word.bytes().all(|byte| byte.is_ascii_uppercase()) {
                self.add(Prefix::Word, b"_allcaps", count);
            }
            return;
        }
        if is_confusable(word) {
            if let Ok(cured) = decancer::cure(word, decancer::Options::default()) {
                let cured = String::from(cured);
                self.add(Prefix::Word, truncate_word(&cured).as_bytes(), count);
                return;
            }
        }
        stems.stems(&word.to_lowercase(), |stem| {
            self.add(Prefix::Word, stem.as_bytes(), count);
        });
    }

    /// Mot mêlé de chiffres : nombre hexadécimal, mot d'un seul chiffre glissé, ou forme.
    fn insert_alphanumeric(&mut self, word: &str) {
        let digits = word.bytes().filter(u8::is_ascii_digit).count();
        if word.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            self.add(
                Prefix::Number,
                &[b'X', word.len().min(usize::from(u8::MAX)) as u8],
                1,
            );
        } else if !word.is_ascii() {
            let cured = decancer::cure(word, decancer::Options::default())
                .map(String::from)
                .unwrap_or_else(|_| word.to_lowercase());
            let letters: String = cured
                .chars()
                .filter(|ch| ch.is_alphabetic())
                .take(MAX_TOKEN_LENGTH)
                .collect();
            self.insert(Prefix::Word, &letters);
        } else if word.len() > 3 && digits == 1 {
            let letters: String = word
                .chars()
                .filter(char::is_ascii_alphabetic)
                .take(MAX_TOKEN_LENGTH)
                .map(|ch| ch.to_ascii_lowercase())
                .collect();
            self.insert(Prefix::Word, &letters);
        } else {
            self.add(Prefix::Alphanumeric, &shape(word.as_bytes()), 1);
        }
    }

    fn insert_number(&mut self, number: &str, float: bool) {
        let sort = match (number.starts_with('-'), float) {
            (true, true) => b'F',
            (true, false) => b'I',
            (false, true) => b'f',
            (false, false) => b'i',
        };
        let digits = number.bytes().filter(u8::is_ascii_digit).count();
        self.add(
            Prefix::Number,
            &[sort, digits.min(usize::from(u8::MAX)) as u8],
            1,
        );
    }
}

fn key(prefix: Prefix, value: &[u8]) -> Vec<u8> {
    let mut key = Vec::with_capacity(2 + value.len());
    key.extend_from_slice(&(prefix as u16).to_be_bytes());
    key.extend_from_slice(value);
    key
}

/// Schéma d'une adresse d'image ou de lien (`https`, `cid`…), vide sans schéma.
fn scheme<'a>(value: &'a Cow<'_, str>) -> &'a str {
    value.split_once(':').unwrap_or_default().0
}

/// Mot composé de caractères de compatibilité, ou qui mêle des écritures (homographe).
fn is_confusable(word: &str) -> bool {
    let mut set: Option<AugmentedScriptSet> = None;
    word.chars().any(|ch| {
        if !ch.is_ascii() && !std::iter::once(ch).nfc().eq(std::iter::once(ch).nfkc()) {
            return true;
        }
        let set = set.get_or_insert_default();
        set.intersect_with(ch.into());
        set.is_empty()
    })
}

/// Seize premiers caractères d'un mot.
fn truncate_word(word: &str) -> &str {
    match word.char_indices().nth(MAX_TOKEN_LENGTH) {
        Some((end, _)) => word.get(..end).unwrap_or(word),
        None => word,
    }
}

/// Catégorie Unicode d'un symbole ; `None` pour une ponctuation ou une espace.
fn category(ch: char) -> Option<&'static str> {
    Some(match ch.general_category() {
        GeneralCategory::ClosePunctuation
        | GeneralCategory::ConnectorPunctuation
        | GeneralCategory::DashPunctuation
        | GeneralCategory::FinalPunctuation
        | GeneralCategory::InitialPunctuation
        | GeneralCategory::OpenPunctuation
        | GeneralCategory::OtherPunctuation
        | GeneralCategory::SpaceSeparator => return None,
        GeneralCategory::UppercaseLetter => "Lu",
        GeneralCategory::LowercaseLetter => "Ll",
        GeneralCategory::TitlecaseLetter => "Lt",
        GeneralCategory::ModifierLetter => "Lm",
        GeneralCategory::OtherLetter => "Lo",
        GeneralCategory::NonspacingMark => "Mn",
        GeneralCategory::SpacingMark => "Mc",
        GeneralCategory::EnclosingMark => "Me",
        GeneralCategory::DecimalNumber => "Nd",
        GeneralCategory::LetterNumber => "Nl",
        GeneralCategory::OtherNumber => "No",
        GeneralCategory::MathSymbol => "Sm",
        GeneralCategory::CurrencySymbol => "Sc",
        GeneralCategory::ModifierSymbol => "Sk",
        GeneralCategory::OtherSymbol => "So",
        GeneralCategory::LineSeparator => "Zl",
        GeneralCategory::ParagraphSeparator => "Zp",
        GeneralCategory::Control => "Cc",
        GeneralCategory::Format => "Cf",
        GeneralCategory::Surrogate => "Cs",
        GeneralCategory::PrivateUse => "Co",
        GeneralCategory::Unassigned => "Cn",
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharType {
    Upper,
    Lower,
    Digit,
    Other,
}

/// Forme d'un mot mêlé de chiffres : composition, longueur, classe dominante, alternance.
fn shape(word: &[u8]) -> [u8; 4] {
    let (mut upper, mut lower, mut digit, mut runs) = (0u32, 0u32, 0u32, 0u32);
    let mut previous = None;
    for byte in word {
        let class = match byte {
            b'A'..=b'Z' => {
                upper += 1;
                CharType::Upper
            }
            b'a'..=b'z' => {
                lower += 1;
                CharType::Lower
            }
            b'0'..=b'9' => {
                digit += 1;
                CharType::Digit
            }
            _ => CharType::Other,
        };
        if previous.is_some_and(|previous| previous != class) {
            runs += 1;
        }
        previous = Some(class);
    }
    let composition = match (upper > 0, lower > 0, digit > 0) {
        (true, false, false) => b'U',
        (false, true, false) => b'L',
        (false, false, true) => b'D',
        (true, true, false) => b'A',
        (true, false, true) => b'H',
        (false, true, true) => b'M',
        (true, true, true) => b'X',
        (false, false, false) => b'E',
    };
    let length = match word.len() {
        0 | 1 => b'1',
        2 => b'2',
        3 => b'3',
        4 => b'4',
        5..=6 => b'5',
        7..=8 => b'6',
        9..=12 => b'7',
        13..=16 => b'8',
        17..=32 => b'9',
        _ => b'Z',
    };
    // Part de la source : `max × 100` n'est jamais divisé par la longueur, un mot non vide vaut
    // toujours `O` ; gardé tel quel, un trait constant n'apprend rien
    let dominance = if upper.max(lower).max(digit) == 0 {
        b'B'
    } else {
        b'O'
    };
    let alternation = f64::from(runs) / (word.len().saturating_sub(1).max(1)) as f64;
    let alternation = match alternation {
        ratio if ratio <= 0.1 => b'0',
        ratio if ratio <= 0.3 => b'1',
        ratio if ratio <= 0.5 => b'2',
        ratio if ratio <= 0.7 => b'3',
        _ => b'4',
    };
    [composition, length, dominance, alternation]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stems(text: &str, word: &str) -> Vec<String> {
        let mut found = Vec::new();
        WordStems::new(text).stems(word, |stem| found.push(stem.to_string()));
        found
    }

    #[test]
    fn stems_skip_stop_words_and_split_ideograms() {
        assert_eq!(stems("", "the"), Vec::<String>::new());
        assert_eq!(stems("", "invoices"), ["invoic"]);
        assert_eq!(stems("", "東京都庁"), ["東京", "京都", "都庁"]);
    }

    #[test]
    fn long_words_are_cut_on_characters() {
        assert_eq!(truncate_word("abcdefghijklmnopqrstu"), "abcdefghijklmnop");
        assert_eq!(truncate_word("προσφορές"), "προσφορές");
        assert_eq!(truncate_word("éééééééééééééééééé").chars().count(), 16);
    }

    #[test]
    fn shapes_of_codes() {
        assert_eq!(&shape(b"A1B2C3"), b"H5O4");
        assert_eq!(&shape(b"abc123xyz"), b"M7O1");
        assert_eq!(&shape(b"1"), b"D1O0");
        assert_eq!(shape(b"")[0], b'E');
    }

    #[test]
    fn debug_shows_no_word() {
        let tokens = MessageTokens {
            tokens: vec![(key(Prefix::Word, b"facture"), 1.0)],
        };
        assert!(!format!("{tokens:?}").contains("facture"));
        assert_eq!(tokens.len(), 1);
    }
}
