// SPDX-License-Identifier: AGPL-3.0-only

//! Termes de l'index plein texte du courrier (plan du lot 9, §3.6.1 et §3.6.2, sous-lot 9b).
//!
//! Un message devient un ensemble de **termes**, chacun le texte normalisé d'un mot rangé dans un
//! **champ** ([`Field`]) ; `lyxal_mail` calcule ensuite le jeton opaque de chaque terme avec la
//! clé de recherche du compte (HMAC-SHA256 de `champ ‖ 0x00 ‖ terme`, [`Term::hmac_input`]).
//! Un critère de recherche devient de même une conjonction de groupes de termes, chaque groupe
//! une disjonction (un mot : sa forme et ses racines ; dans plusieurs champs pour `BODY`) :
//! [`Criterion`].
//!
//! | Champ | Contenu | Termes | Critères |
//! | :- | :--- | :--- | :--- |
//! | `s` | sujet décodé | mots et préfixes (3 caractères et plus) | `SUBJECT` |
//! | `f`, `t`, `c`, `k` | `From`, `To`, `Cc`, `Bcc` : noms, groupes, adresses entières et leurs mots | mots et préfixes | `FROM`, `TO`, `CC`, `BCC` |
//! | `b` | texte des parties `text/*` (HTML ramené au texte) | mots et racines | `BODY` |
//! | `a` | pièces jointes : noms de fichiers, texte des documents lus ([`crate::extract`]), des parties texte et HTML, des messages joints | mots et racines | `BODY` |
//! | `h` | autres en-têtes : `nom:mot` pour chaque mot de la valeur décodée | mots liés au nom | `HEADER <nom> <texte>` |
//! | `n` | noms des en-têtes présents | nom | `HEADER <nom> ""` |
//! | `x` | tout mot du message (en-têtes et corps) | mots et racines | `TEXT` |
//!
//! Une racine est rangée comme le terme `~<racine>` (jamais confondue avec un mot). La langue
//! d'un message est détectée sur son texte ; celle d'un critère n'est pas devinée sur quelques
//! mots : ses racines sont calculées dans les langues données par l'appelant (réglage de l'hôte).
//!
//! Les pièces jointes (sous-lot 9c, [`attachments`]) partagent le budget de texte du message,
//! après les en-têtes et le corps : un gros document ne chasse jamais le corps de l'index.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`crates/nlp` : découpage par mots, langue
//! détectée par message, racines Snowball ; champs et borne de texte de `store/search`), sans
//! code repris. Aucun texte n'est journalisé : `Debug` des termes et des messages masqué.

pub mod attachments;
mod language;
mod words;

pub use attachments::{AttachmentCounts, AttachmentLimits};
pub use language::Language;
pub(crate) use words::is_cjk;
pub use words::{normalize, words, Word, MAX_WORD_CHARS};

use std::collections::BTreeSet;
use std::time::Instant;

/// Version du découpage : toute évolution qui change les termes l'augmente (réindexation des
/// contenus rangés par une version plus basse). Version 2 (sous-lot 9c) : texte des pièces
/// jointes dans `a`.
pub const TEXT_VERSION: u32 = 2;
/// Caractères au moins d'un préfixe rangé (sujet et adresses).
pub const MIN_PREFIX_CHARS: usize = 3;
/// Marque d'une racine dans un terme.
const STEM_MARK: char = '~';
/// Octets de texte lus au plus par message (en-têtes et corps), comme Stalwart.
pub const DEFAULT_MAX_TEXT_BYTES: usize = 1 << 20;
/// Termes au plus par message.
pub const DEFAULT_MAX_TERMS: usize = 200_000;
/// Langues des racines d'un critère au plus.
pub const MAX_QUERY_LANGUAGES: usize = 4;

/// Champ d'un terme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// Sujet.
    Subject,
    /// `From`.
    From,
    /// `To`.
    To,
    /// `Cc`.
    Cc,
    /// `Bcc`.
    Bcc,
    /// Texte des parties `text/*`.
    Body,
    /// Texte des pièces jointes.
    Attachment,
    /// Mot de la valeur d'un autre en-tête, lié à son nom.
    Header,
    /// Nom d'un en-tête présent.
    Name,
    /// Tout mot du message.
    Any,
}

impl Field {
    /// Lettre du champ (première partie de l'entrée du HMAC).
    pub fn code(self) -> u8 {
        match self {
            Self::Subject => b's',
            Self::From => b'f',
            Self::To => b't',
            Self::Cc => b'c',
            Self::Bcc => b'k',
            Self::Body => b'b',
            Self::Attachment => b'a',
            Self::Header => b'h',
            Self::Name => b'n',
            Self::Any => b'x',
        }
    }

    /// Champs rangés avec leurs préfixes.
    fn prefixed(self) -> bool {
        matches!(
            self,
            Self::Subject | Self::From | Self::To | Self::Cc | Self::Bcc
        )
    }
}

/// Terme : texte normalisé d'un mot dans un champ. `Debug` sans le texte.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Term {
    field: Field,
    text: String,
}

impl Term {
    /// Terme d'un champ.
    pub fn new(field: Field, text: impl Into<String>) -> Self {
        Self {
            field,
            text: text.into(),
        }
    }

    /// Champ.
    pub fn field(&self) -> Field {
        self.field
    }

    /// Texte normalisé (jamais journalisé).
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Octets signés par la clé de recherche : `champ ‖ 0x00 ‖ terme`.
    pub fn hmac_input(&self) -> Vec<u8> {
        let mut input = Vec::with_capacity(self.text.len() + 2);
        input.push(self.field.code());
        input.push(0);
        input.extend_from_slice(self.text.as_bytes());
        input
    }
}

impl std::fmt::Debug for Term {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Term")
            .field("field", &self.field)
            .finish_non_exhaustive()
    }
}

/// Bornes du découpage d'un message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextLimits {
    /// Octets de texte lus au plus (en-têtes et corps) ; au-delà, le reste n'est pas lu et le
    /// message est noté tronqué.
    pub max_text_bytes: usize,
    /// Termes au plus.
    pub max_terms: usize,
    /// Langue des racines d'un message dont la langue n'est pas détectée avec sûreté (texte
    /// court) : langue principale de l'installation ; `None` : aucune racine.
    pub default_language: Option<Language>,
    /// Bornes de la lecture des pièces jointes.
    pub attachments: AttachmentLimits,
}

impl Default for TextLimits {
    fn default() -> Self {
        Self {
            max_text_bytes: DEFAULT_MAX_TEXT_BYTES,
            max_terms: DEFAULT_MAX_TERMS,
            default_language: None,
            attachments: AttachmentLimits::default(),
        }
    }
}

/// Termes d'un message.
pub struct MessageTerms {
    terms: BTreeSet<Term>,
    truncated: bool,
    attachments: AttachmentCounts,
    language: Option<Language>,
}

impl std::fmt::Debug for MessageTerms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageTerms")
            .field("terms", &self.terms.len())
            .field("truncated", &self.truncated)
            .finish_non_exhaustive()
    }
}

/// Construction des termes d'un message, dans ses bornes.
struct Builder {
    terms: BTreeSet<Term>,
    budget: usize,
    max_terms: usize,
    truncated: bool,
    language: Option<Language>,
}

impl Builder {
    fn insert(&mut self, term: Term) {
        if self.terms.len() >= self.max_terms {
            self.truncated = true;
            return;
        }
        self.terms.insert(term);
    }

    /// Texte de `text` admis dans le budget (coupé à une frontière de caractère).
    fn admit<'t>(&mut self, text: &'t str) -> &'t str {
        if text.len() <= self.budget {
            self.budget -= text.len();
            return text;
        }
        self.truncated = true;
        let mut end = self.budget;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        self.budget = 0;
        &text[..end]
    }

    /// Mot dans `field` (préfixes pour les champs courts, racine pour le corps) et dans `x`.
    fn word(&mut self, field: Field, word: &Word) {
        let stem = match (self.language, word.cjk) {
            (Some(language), false) => language.stem(&word.lower),
            _ => None,
        };
        if field.prefixed() && !word.cjk {
            for prefix in prefixes(&word.normalized) {
                self.insert(Term::new(field, prefix));
            }
        } else if field != Field::Any {
            self.insert(Term::new(field, word.normalized.clone()));
            if let Some(stem) = &stem {
                if field == Field::Body || field == Field::Attachment {
                    self.insert(Term::new(field, format!("{STEM_MARK}{stem}")));
                }
            }
        }
        self.insert(Term::new(Field::Any, word.normalized.clone()));
        if let Some(stem) = stem {
            self.insert(Term::new(Field::Any, format!("{STEM_MARK}{stem}")));
        }
    }

    fn text(&mut self, field: Field, text: &str) {
        let text = self.admit(text);
        let mut found = Vec::new();
        words(text, |word| found.push(word));
        for word in &found {
            self.word(field, word);
        }
    }

    /// Adresse : nom et adresse entière (préfixes) et leurs mots.
    fn mailbox(&mut self, field: Field, name: Option<&str>, address: Option<&str>) {
        if let Some(name) = name {
            self.text(field, name);
        }
        if let Some(address) = address {
            let address = self.admit(address);
            let whole = normalize(address);
            if whole.chars().count() <= MAX_WORD_CHARS && !whole.is_empty() {
                for prefix in prefixes(&whole) {
                    self.insert(Term::new(field, prefix));
                }
            }
            let mut found = Vec::new();
            words(address, |word| found.push(word));
            for word in &found {
                self.word(field, word);
            }
        }
    }

    fn addresses(&mut self, field: Field, list: Option<mail_parser::AddressList<'_>>) {
        let Some(list) = list else {
            return;
        };
        for (group, _) in list.groups() {
            if let Some(group) = group {
                self.text(field, group);
            }
        }
        for mailbox in list.mailboxes() {
            self.mailbox(field, mailbox.name(), mailbox.address());
        }
    }
}

/// Préfixes rangés d'un mot normalisé : lui-même, et ses débuts de [`MIN_PREFIX_CHARS`]
/// caractères et plus.
fn prefixes(word: &str) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    if chars.len() <= MIN_PREFIX_CHARS {
        return vec![word.to_string()];
    }
    (MIN_PREFIX_CHARS..=chars.len())
        .map(|end| chars[..end].iter().collect())
        .collect()
}

/// En-têtes servis par leurs champs propres (sujet et adresses), et non par `h`.
const OWN_FIELDS: [&str; 5] = ["subject", "from", "to", "cc", "bcc"];

impl MessageTerms {
    /// Termes d'un message brut ; `None` s'il n'a aucun en-tête lisible.
    pub fn from_raw(raw: &[u8], limits: &TextLimits) -> Option<Self> {
        let started = Instant::now();
        let message = mail_parser::MessageParser::new()
            .unknown_headers(mail_parser::HeaderForm::Text)
            .max_depth(8)
            .max_parts(2_000)
            .parse(raw)?;
        let bodies: Vec<String> = message
            .text_bodies()
            .map(|body| body.into_owned())
            .collect();
        let sample = bodies
            .first()
            .map(String::as_str)
            .or(message.subject())
            .unwrap_or_default();
        let mut builder = Builder {
            terms: BTreeSet::new(),
            budget: limits.max_text_bytes,
            max_terms: limits.max_terms,
            truncated: false,
            language: Language::detect(sample).or(limits.default_language),
        };
        if let Some(subject) = message.subject() {
            builder.text(Field::Subject, subject);
        }
        builder.addresses(Field::From, message.from());
        builder.addresses(Field::To, message.to());
        builder.addresses(Field::Cc, message.cc());
        builder.addresses(Field::Bcc, message.bcc());
        for header in message.root().headers().iter() {
            let name = header.raw_name().to_ascii_lowercase();
            if name.is_empty() || name.len() > MAX_WORD_CHARS {
                continue;
            }
            builder.insert(Term::new(Field::Name, name.clone()));
            // Nom du champ : aussi un mot du message (`TEXT`, RFC 9051 §6.4.4)
            let mut found = Vec::new();
            words(&name, |word| found.push(word));
            for word in &found {
                builder.word(Field::Any, word);
            }
            if OWN_FIELDS.contains(&name.as_str()) {
                continue;
            }
            let parsed = header.parse_as(mail_parser::HeaderForm::Text);
            let Some(value) = parsed.value().as_text() else {
                continue;
            };
            let value = builder.admit(value);
            let mut found = Vec::new();
            words(value, |word| found.push(word));
            for word in &found {
                builder.insert(Term::new(
                    Field::Header,
                    format!("{name}:{}", word.normalized),
                ));
                builder.word(Field::Any, word);
            }
        }
        for body in &bodies {
            builder.text(Field::Body, body);
        }
        let mut reader = attachments::AttachmentReader::new(limits.attachments, started);
        reader.read(&mut builder, message.root());
        let attachments = reader.counts;
        Some(Self {
            terms: builder.terms,
            truncated: builder.truncated,
            attachments,
            language: builder.language,
        })
    }

    /// Termes, chacun une fois, dans un ordre stable.
    pub fn terms(&self) -> impl Iterator<Item = &Term> {
        self.terms.iter()
    }

    /// Nombre de termes.
    pub fn len(&self) -> usize {
        self.terms.len()
    }

    /// Vrai sans aucun terme.
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    /// Texte ou termes coupés par les bornes.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    /// Comptes des pièces jointes du message (lues, non lues, illisibles, PDF chiffrés).
    pub fn attachments(&self) -> AttachmentCounts {
        self.attachments
    }

    /// Langue détectée.
    pub fn language(&self) -> Option<Language> {
        self.language
    }

    /// Vrai si le message satisfait le critère (chaque groupe a un terme présent) : même sens
    /// que l'index, pour un contenu pas encore indexé.
    pub fn matches(&self, criterion: &Criterion) -> bool {
        criterion
            .groups
            .iter()
            .all(|group| group.iter().any(|term| self.terms.contains(term)))
    }
}

/// Critère de recherche : conjonction de groupes, chaque groupe une disjonction de termes.
#[derive(Clone, PartialEq, Eq)]
pub struct Criterion {
    groups: Vec<Vec<Term>>,
}

impl std::fmt::Debug for Criterion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Criterion")
            .field("groups", &self.groups.len())
            .finish_non_exhaustive()
    }
}

/// Sorte d'un critère servi par l'index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CriterionKind<'a> {
    /// `BODY` : mots (ou racines) du corps et des pièces jointes.
    Body,
    /// `TEXT` : mots (ou racines) de tout le message.
    Text,
    /// `SUBJECT`, `FROM`, `TO`, `CC`, `BCC` : débuts de mots du champ.
    Prefix(Field),
    /// `HEADER <nom> <texte>` d'un autre en-tête (nom en minuscules).
    Header(&'a str),
}

/// Groupes au plus d'un critère (contrat de `fn::mail_message_search`).
pub const MAX_GROUPS: usize = 32;
/// Termes au plus d'un groupe.
pub const MAX_GROUP_TERMS: usize = 16;

impl Criterion {
    /// Critère d'un texte cherché ; `None` s'il ne peut pas être servi par l'index (aucun mot,
    /// mot de moins de [`MIN_PREFIX_CHARS`] caractères pour un critère par débuts de mots, plus
    /// de [`MAX_GROUPS`] mots) : l'appelant le cherche autrement.
    pub fn new(kind: CriterionKind<'_>, text: &str, languages: &[Language]) -> Option<Self> {
        if let CriterionKind::Header(name) = kind {
            if name.is_empty() || name.len() > MAX_WORD_CHARS {
                return None;
            }
            if text.is_empty() {
                return Some(Self {
                    groups: vec![vec![Term::new(Field::Name, name.to_ascii_lowercase())]],
                });
            }
        }
        let mut found: Vec<Word> = Vec::new();
        words(text, |word| {
            if !found.contains(&word) {
                found.push(word)
            }
        });
        let mut groups: Vec<Vec<Term>> = Vec::new();
        if let CriterionKind::Prefix(field) = kind {
            // Adresse entière cherchée par son début (texte d'un seul tenant)
            let whole = normalize(text.trim());
            if whole.contains('@')
                && !whole.contains(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"'))
            {
                let chars = whole.chars().count();
                if !(MIN_PREFIX_CHARS..=MAX_WORD_CHARS).contains(&chars) {
                    return None;
                }
                groups.push(vec![Term::new(field, whole)]);
            }
        }
        for word in &found {
            let group = match kind {
                CriterionKind::Prefix(field) => {
                    if !word.cjk && word.normalized.chars().count() < MIN_PREFIX_CHARS {
                        return None;
                    }
                    vec![Term::new(field, word.normalized.clone())]
                }
                CriterionKind::Header(name) => vec![Term::new(
                    Field::Header,
                    format!("{}:{}", name.to_ascii_lowercase(), word.normalized),
                )],
                CriterionKind::Body => {
                    in_fields(&[Field::Body, Field::Attachment], word, languages)
                }
                CriterionKind::Text => in_fields(&[Field::Any], word, languages),
            };
            if !groups.contains(&group) {
                groups.push(group);
            }
        }
        if groups.is_empty() || groups.len() > MAX_GROUPS {
            return None;
        }
        Some(Self { groups })
    }

    /// Exige aussi `other` ; faux, sans rien changer, au-delà de [`MAX_GROUPS`].
    pub fn and(&mut self, other: Self) -> bool {
        let new: Vec<Vec<Term>> = other
            .groups
            .into_iter()
            .filter(|group| !self.groups.contains(group))
            .collect();
        let fits = self.groups.len() + new.len() <= MAX_GROUPS;
        if fits {
            self.groups.extend(new);
        }
        fits
    }

    /// Groupes (conjonction), chacun une disjonction de termes.
    pub fn groups(&self) -> &[Vec<Term>] {
        &self.groups
    }
}

/// Forme et racines d'un mot, sans doublon.
pub(crate) fn stemmed(word: &Word, languages: &[Language]) -> Vec<String> {
    let mut texts = vec![word.normalized.clone()];
    if !word.cjk {
        for language in languages.iter().take(MAX_QUERY_LANGUAGES) {
            if let Some(stem) = language.stem(&word.lower) {
                let stem = format!("{STEM_MARK}{stem}");
                if !texts.contains(&stem) {
                    texts.push(stem);
                }
            }
        }
    }
    texts
}

/// Forme et racines d'un mot dans chacun des champs, sans dépassement.
fn in_fields(fields: &[Field], word: &Word, languages: &[Language]) -> Vec<Term> {
    let texts = stemmed(word, languages);
    let mut group = Vec::new();
    for field in fields {
        for text in &texts {
            if group.len() < MAX_GROUP_TERMS {
                group.push(Term::new(*field, text.clone()));
            }
        }
    }
    group
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    const MESSAGE: &[u8] = "From: =?UTF-8?Q?Ren=C3=A9e_Martin?= <renee.martin@example.test>\r\n\
To: Équipe: jean@example.test, paul@example.test;\r\n\
Subject: Factures de novembre\r\n\
X-Ticket: ABC-123\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=b\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\
\r\n\
Bonjour, je vous envoie les factures du mois de novembre. Merci de bien vouloir les r=C3=A9gler avant la fin du mois prochain.\r\n\
--b\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p>Le <b>montant</b> total est indiqu=C3=A9 ci-dessous.</p>\r\n\
--b\r\n\
Content-Type: application/pdf\r\n\
Content-Disposition: attachment; filename=f.pdf\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
c2VjcmV0\r\n\
--b--\r\n"
        .as_bytes();

    fn terms() -> MessageTerms {
        MessageTerms::from_raw(MESSAGE, &TextLimits::default()).expect("message")
    }

    fn criterion(kind: CriterionKind<'_>, text: &str) -> Option<Criterion> {
        Criterion::new(kind, text, &[Language::French, Language::English])
    }

    #[test]
    fn a_message_gives_the_terms_of_each_field() {
        let terms = terms();
        assert_eq!(terms.language(), Some(Language::French));
        // `f.pdf` annoncé PDF mais illisible : compté, son nom rangé dans `a`
        assert_eq!(
            terms.attachments(),
            AttachmentCounts {
                unreadable: 1,
                ..AttachmentCounts::default()
            }
        );
        assert!(!terms.truncated());
        let has = |field, text: &str| terms.terms.contains(&Term::new(field, text));
        assert!(has(Field::Subject, "fac"));
        assert!(has(Field::Subject, "factures"));
        assert!(has(Field::From, "renee"));
        assert!(has(Field::From, "renee.martin@example.test"));
        assert!(has(Field::From, "renee.mar"));
        assert!(has(Field::To, "equipe"));
        assert!(has(Field::To, "paul@example.test"));
        assert!(has(Field::Body, "regler"));
        assert!(has(Field::Body, "~regl"));
        // HTML ramené au texte, balises retirées
        assert!(has(Field::Body, "montant"));
        assert!(!has(Field::Body, "p"));
        // Pièce jointe illisible : ni dans le corps ni dans `a` ; son nom l'est
        assert!(!has(Field::Body, "secret"));
        assert!(!has(Field::Attachment, "secret"));
        assert!(has(Field::Attachment, "pdf"));
        assert!(has(Field::Header, "x-ticket:abc"));
        assert!(has(Field::Name, "x-ticket"));
        assert!(has(Field::Any, "abc"));
        assert!(has(Field::Any, "novembre"));
        assert!(has(Field::Any, "~factur"));
        // Aucun préfixe hors du sujet et des adresses
        assert!(!has(Field::Body, "fac"));
        assert!(!has(Field::Any, "fac"));
        assert_eq!(
            format!("{:?}", Term::new(Field::Body, "secret")),
            "Term { field: Body, .. }"
        );
    }

    #[test]
    fn criteria_follow_the_meaning_of_the_index() {
        let terms = terms();
        let matches = |kind, text: &str| {
            terms.matches(&criterion(kind, text).expect("critère servi par l'index"))
        };
        // Mots et racines, dans n'importe quel ordre
        assert!(matches(CriterionKind::Body, "facture"));
        assert!(matches(CriterionKind::Body, "RÉGLÉ novembre"));
        assert!(!matches(CriterionKind::Body, "facture absente"));
        assert!(!matches(CriterionKind::Body, "ticket"));
        assert!(matches(CriterionKind::Text, "ticket abc"));
        // Débuts de mots
        assert!(matches(CriterionKind::Prefix(Field::Subject), "fact nov"));
        assert!(!matches(CriterionKind::Prefix(Field::Subject), "actures"));
        assert!(matches(CriterionKind::Prefix(Field::From), "Renée"));
        assert!(matches(
            CriterionKind::Prefix(Field::From),
            "renee.martin@exa"
        ));
        assert!(!matches(CriterionKind::Prefix(Field::To), "renee"));
        assert!(matches(
            CriterionKind::Prefix(Field::From),
            "Renée <renee.mar"
        ));
        assert!(criterion(CriterionKind::Prefix(Field::From), "jo").is_none());
        // En-têtes : mot lié au nom, présence
        assert!(matches(CriterionKind::Header("x-ticket"), "abc-123"));
        assert!(!matches(CriterionKind::Header("x-autre"), "abc"));
        assert!(matches(CriterionKind::Header("x-ticket"), ""));
        assert!(!matches(CriterionKind::Header("x-absent"), ""));
        assert!(criterion(CriterionKind::Body, " ... ").is_none());
    }

    #[test]
    fn a_base_form_and_its_inflections_find_each_other() {
        let english = TextLimits {
            default_language: Some(Language::English),
            ..TextLimits::default()
        };
        let walked = "Subject: x\r\n\r\nwalked\r\n".as_bytes();
        let walk = "Subject: x\r\n\r\nwalk\r\n".as_bytes();
        let walked = MessageTerms::from_raw(walked, &english).expect("message");
        let walk = MessageTerms::from_raw(walk, &english).expect("message");
        let languages = [Language::English];
        let body = |text| Criterion::new(CriterionKind::Body, text, &languages).expect("critère");
        assert!(walked.matches(&body("walk")));
        assert!(walk.matches(&body("walked")));
        assert!(walk.matches(&body("walk")));
    }

    #[test]
    fn bounds_truncate_and_are_noted() {
        let limits = TextLimits {
            max_text_bytes: 40,
            ..TextLimits::default()
        };
        let terms = MessageTerms::from_raw(MESSAGE, &limits).expect("message");
        assert!(terms.truncated());
        let limits = TextLimits {
            max_terms: 10,
            ..TextLimits::default()
        };
        // Langue non détectée : celle de l'installation pour les racines
        let short = "Subject: x\r\n\r\nfactures\r\n".as_bytes();
        let none = MessageTerms::from_raw(short, &TextLimits::default()).expect("message");
        assert!(!none.terms.contains(&Term::new(Field::Body, "~factur")));
        let french = TextLimits {
            default_language: Some(Language::French),
            ..TextLimits::default()
        };
        let stemmed = MessageTerms::from_raw(short, &french).expect("message");
        assert!(stemmed.terms.contains(&Term::new(Field::Body, "~factur")));
        let terms = MessageTerms::from_raw(MESSAGE, &limits).expect("message");
        assert!(terms.truncated());
        assert_eq!(terms.len(), 10);
        let many: String = (0..40).map(|n| format!("mot{n} ")).collect();
        assert!(criterion(CriterionKind::Body, &many).is_none());
        assert_eq!(
            Term::new(Field::Body, "été").hmac_input(),
            [b'b', 0, b'\xc3', b'\xa9', b't', b'\xc3', b'\xa9']
        );
    }
}
