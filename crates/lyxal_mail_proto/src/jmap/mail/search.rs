// SPDX-License-Identifier: AGPL-3.0-only

//! Filtre et tri d'`Email/query` (RFC 8621 §4.4), traduits en programme postfixe de critères.
//!
//! Le programme a la forme de celui de la recherche d'IMAP (`fn::mail_message_search` de
//! `lyxal_mail`) : 1 000 nœuds au plus, opérateurs `not` à un opérande, `and` et `or` à deux,
//! chaque opérande rejoint dès qu'il est écrit pour garder la pile basse. Les critères propres à
//! JMAP (dossiers, fil, pièce jointe) y sont des feuilles de plus.

use std::fmt;

use serde_json::{Map, Value};

use super::email::flag_of;
use crate::imap::Flag;
use lyxal_jmap::error::{MethodError, MethodErrorKind};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::filter::{Filter, FilterOperator, FilterStep};
use lyxal_jmap::method::Sort;
use lyxal_jmap::types::{Id, UtcDate};

/// Nœuds d'un programme au plus.
pub const MAX_STEPS: usize = 1_000;
/// Feuilles de texte d'un programme au plus : chacune interroge l'index plein texte.
pub const MAX_TEXT_LEAVES: usize = 32;
/// Mots ou suites de mots d'une feuille de texte au plus.
pub const MAX_TERMS: usize = 32;
/// Longueur d'un texte cherché au plus, en octets.
pub const MAX_TEXT_BYTES: usize = 1_024;
/// Dossiers d'`inMailboxOtherThan` au plus.
pub const MAX_MAILBOXES: usize = 500;

/// Où chercher un texte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextScope {
    /// Adresses, sujet, corps et pièces jointes.
    All,
    /// Corps et pièces jointes.
    Body,
    /// `From`.
    From,
    /// `To`.
    To,
    /// `Cc`.
    Cc,
    /// `Bcc`.
    Bcc,
    /// `Subject`.
    Subject,
}

/// Nœud d'un programme de recherche.
#[derive(Clone, PartialEq, Eq)]
pub enum SearchStep {
    /// Tous les messages.
    All,
    /// Message dans ce dossier.
    InMailbox(Id),
    /// Message dans un dossier hors de cette liste.
    InMailboxOtherThan(Vec<Id>),
    /// Reçu avant cet instant.
    ReceivedBefore(UtcDate),
    /// Reçu à cet instant ou après.
    ReceivedSince(UtcDate),
    /// Taille strictement supérieure, en octets.
    Larger(u64),
    /// Taille strictement inférieure, en octets.
    Smaller(u64),
    /// Drapeau ou mot-clé posé.
    Keyword(Flag),
    /// Posé sur tous les messages du fil.
    AllInThread(Flag),
    /// Posé sur un message du fil au moins.
    SomeInThread(Flag),
    /// Message avec une pièce jointe.
    HasAttachment,
    /// Mots ou suites de mots, tous exigés (un au moins).
    Text {
        /// Où chercher.
        scope: TextScope,
        /// Mots ou suites de mots.
        terms: Vec<String>,
    },
    /// Champ d'en-tête présent, et qui contient ce texte s'il est donné.
    Header {
        /// Nom du champ, en minuscules.
        name: String,
        /// Texte cherché.
        value: Option<String>,
    },
    /// Négation du dernier résultat.
    Not,
    /// Conjonction des deux derniers résultats.
    And,
    /// Disjonction des deux derniers résultats.
    Or,
}

impl fmt::Debug for SearchStep {
    /// Le texte cherché n'est jamais écrit.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::All => "All",
            Self::InMailbox(_) => "InMailbox",
            Self::InMailboxOtherThan(_) => "InMailboxOtherThan",
            Self::ReceivedBefore(_) => "ReceivedBefore",
            Self::ReceivedSince(_) => "ReceivedSince",
            Self::Larger(_) => "Larger",
            Self::Smaller(_) => "Smaller",
            Self::Keyword(_) => "Keyword",
            Self::AllInThread(_) => "AllInThread",
            Self::SomeInThread(_) => "SomeInThread",
            Self::HasAttachment => "HasAttachment",
            Self::Text { .. } => "Text",
            Self::Header { .. } => "Header",
            Self::Not => "Not",
            Self::And => "And",
            Self::Or => "Or",
        };
        f.write_str(name)
    }
}

/// Programme de recherche : un nœud au moins, un seul résultat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchProgram {
    steps: Vec<SearchStep>,
}

impl SearchProgram {
    /// Traduit un filtre ; sans filtre, tous les messages.
    ///
    /// # Errors
    ///
    /// * `invalidArguments` pour un filtre mal formé, une condition inconnue ou une valeur fausse ;
    /// * `unsupportedFilter` au-delà des bornes de ce module.
    pub fn parse(filter: Option<Value>) -> Result<Self, MethodError> {
        let Some(filter) = filter else {
            return Ok(Self {
                steps: vec![SearchStep::All],
            });
        };
        let filter = Filter::parse(filter, condition)?;
        let mut steps = Vec::new();
        // Début de chaque résultat encore sur la pile
        let mut starts: Vec<usize> = Vec::new();
        for step in filter.steps() {
            match step {
                FilterStep::Condition(leaves) => {
                    starts.push(steps.len());
                    steps.extend_from_slice(leaves);
                }
                FilterStep::Operator { operator, count } => {
                    let operands = starts.split_off(starts.len().saturating_sub(*count));
                    let start = operands.first().copied().unwrap_or(steps.len());
                    starts.push(start);
                    combine(&mut steps, start, &operands, *operator);
                }
            }
            if steps.len() > MAX_STEPS {
                return Err(unsupported());
            }
        }
        let texts = steps
            .iter()
            .filter(|step| matches!(step, SearchStep::Text { .. }))
            .count();
        if texts > MAX_TEXT_LEAVES {
            return Err(unsupported());
        }
        Ok(Self { steps })
    }

    /// Nœuds, opérandes avant leur opérateur.
    pub fn steps(&self) -> &[SearchStep] {
        &self.steps
    }

    /// Vrai si `Email/queryChanges` sait répondre : résultats triés par date de réception, dont
    /// l'appartenance ne dépend que de champs du message. Un texte dépend de l'index, refait sans
    /// toucher au message ; un mot-clé de fil, des autres messages du fil.
    pub fn can_calculate_changes(&self, sort: &[Sort<EmailSort>], collapse_threads: bool) -> bool {
        let by_date = matches!(sort, [sort] if sort.key == EmailSort::ReceivedAt);
        let own = !self.steps.iter().any(|step| {
            matches!(
                step,
                SearchStep::AllInThread(_)
                    | SearchStep::SomeInThread(_)
                    | SearchStep::Text { .. }
                    | SearchStep::Header { .. }
            )
        });
        by_date && own && !collapse_threads
    }
}

fn unsupported() -> MethodError {
    MethodErrorKind::UnsupportedFilter.into()
}

/// Applique un opérateur aux derniers résultats, qui commencent à `operands` : `a b & c & …`.
fn combine(
    steps: &mut Vec<SearchStep>,
    start: usize,
    operands: &[usize],
    operator: FilterOperator,
) {
    let join = match operator {
        FilterOperator::And => SearchStep::And,
        // « aucune » : la négation d'« une au moins »
        FilterOperator::Or | FilterOperator::Not => SearchStep::Or,
    };
    let mut rest = steps.split_off(start).into_iter();
    for (rank, from) in operands.iter().enumerate() {
        match operands.get(rank + 1) {
            Some(to) => steps.extend(rest.by_ref().take(to - from)),
            None => steps.extend(rest.by_ref()),
        }
        if rank > 0 {
            steps.push(join.clone());
        }
    }
    if operands.is_empty() {
        // Sans condition, `AND` et `NOT` valent vrai, `OR` vaut faux
        steps.push(SearchStep::All);
        if operator == FilterOperator::Or {
            steps.push(SearchStep::Not);
        }
    } else if operator == FilterOperator::Not {
        steps.push(SearchStep::Not);
    }
}

/// Lit une condition : toutes ses propriétés doivent convenir (§4.4.1).
fn condition(object: Map<String, Value>) -> Result<Vec<SearchStep>, MethodError> {
    let mut fields = Fields::new(object);
    let mut all = Conjunction::default();
    if let Some(id) = fields.value("inMailbox") {
        all.push([SearchStep::InMailbox(id)]);
    }
    if let Some(ids) = fields.value::<Vec<Id>>("inMailboxOtherThan") {
        if ids.len() > MAX_MAILBOXES {
            return Err(unsupported());
        }
        if !ids.is_empty() {
            all.push([SearchStep::InMailboxOtherThan(ids)]);
        }
    }
    if let Some(date) = fields.value("before") {
        all.push([SearchStep::ReceivedBefore(date)]);
    }
    if let Some(date) = fields.value("after") {
        all.push([SearchStep::ReceivedSince(date)]);
    }
    // `minSize` comprend la borne, `Larger` non ; zéro convient à tous
    if let Some(size) = fields.value::<u64>("minSize") {
        if let Some(size) = size.checked_sub(1) {
            all.push([SearchStep::Larger(size)]);
        }
    }
    if let Some(size) = fields.value("maxSize") {
        all.push([SearchStep::Smaller(size)]);
    }
    if let Some(flag) = keyword(&mut fields, "allInThreadHaveKeyword") {
        all.push([SearchStep::AllInThread(flag)]);
    }
    if let Some(flag) = keyword(&mut fields, "someInThreadHaveKeyword") {
        all.push([SearchStep::SomeInThread(flag)]);
    }
    if let Some(flag) = keyword(&mut fields, "noneInThreadHaveKeyword") {
        all.push([SearchStep::SomeInThread(flag), SearchStep::Not]);
    }
    if let Some(flag) = keyword(&mut fields, "hasKeyword") {
        all.push([SearchStep::Keyword(flag)]);
    }
    if let Some(flag) = keyword(&mut fields, "notKeyword") {
        all.push([SearchStep::Keyword(flag), SearchStep::Not]);
    }
    match fields.value("hasAttachment") {
        Some(true) => all.push([SearchStep::HasAttachment]),
        Some(false) => all.push([SearchStep::HasAttachment, SearchStep::Not]),
        None => {}
    }
    for (name, scope) in [
        ("text", TextScope::All),
        ("from", TextScope::From),
        ("to", TextScope::To),
        ("cc", TextScope::Cc),
        ("bcc", TextScope::Bcc),
        ("subject", TextScope::Subject),
        ("body", TextScope::Body),
    ] {
        if let Some(text) = fields.value::<String>(name) {
            let terms = terms(&text).ok_or_else(unsupported)?;
            if !terms.is_empty() {
                all.push([SearchStep::Text { scope, terms }]);
            }
        }
    }
    if let Some(header) = fields.value::<Vec<String>>("header") {
        match header_step(header) {
            Some(step) => all.push([step]),
            None => fields.reject("header"),
        }
    }
    fields.arguments(Some(()))?;
    Ok(if all.0.is_empty() {
        vec![SearchStep::All]
    } else {
        all.0
    })
}

/// Conjonction écrite au fur et à mesure.
#[derive(Default)]
struct Conjunction(Vec<SearchStep>);

impl Conjunction {
    fn push(&mut self, steps: impl IntoIterator<Item = SearchStep>) {
        let joined = !self.0.is_empty();
        self.0.extend(steps);
        if joined {
            self.0.push(SearchStep::And);
        }
    }
}

fn keyword(fields: &mut Fields, name: &str) -> Option<Flag> {
    let keyword: String = fields.value(name)?;
    let flag = flag_of(&keyword);
    if flag.is_none() {
        fields.reject(name);
    }
    flag
}

fn header_step(header: Vec<String>) -> Option<SearchStep> {
    let mut header = header.into_iter();
    let (name, value) = (header.next()?, header.next());
    let valid = (1..=super::header::MAX_NAME_BYTES).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && byte != b':')
        && value
            .as_deref()
            .is_none_or(|value| value.len() <= MAX_TEXT_BYTES)
        && header.next().is_none();
    valid.then(|| SearchStep::Header {
        name: name.to_ascii_lowercase(),
        value,
    })
}

/// Découpe un texte cherché (§4.4.1) : ce qui est entre deux `"` ou deux `'` est une suite de
/// mots, `\` y protège le caractère qui suit ; le reste se coupe aux blancs. Une apostrophe dans un
/// mot (`l'été`), ou un guillemet jamais fermé, reste du texte. `None` au-delà des bornes.
fn terms(text: &str) -> Option<Vec<String>> {
    if text.len() > MAX_TEXT_BYTES {
        return None;
    }
    let mut terms = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let phrase = matches!(first, '"' | '\'')
            .then(|| phrase(rest, first))
            .flatten();
        let (term, after) = phrase.unwrap_or_else(|| {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let (word, after) = rest.split_at(end);
            (word.to_owned(), after)
        });
        let term = term.trim();
        if !term.is_empty() {
            terms.push(term.to_owned());
        }
        if terms.len() > MAX_TERMS {
            return None;
        }
        rest = after.trim_start();
    }
    Some(terms)
}

/// Suite de mots en tête de `text`, qui commence par `quote`, et ce qui la suit.
fn phrase(text: &str, quote: char) -> Option<(String, &str)> {
    let mut phrase = String::new();
    let mut chars = text.char_indices().skip(1);
    while let Some((at, c)) = chars.next() {
        if c == quote {
            return Some((phrase, text.get(at + quote.len_utf8()..)?));
        }
        phrase.push(if c == '\\' { chars.next()?.1 } else { c });
    }
    None
}

/// Clé de tri d'`Email/query` (§4.4.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmailSort {
    /// Date de réception.
    ReceivedAt,
    /// Date de l'en-tête.
    SentAt,
    /// Taille.
    Size,
    /// Premier expéditeur.
    From,
    /// Premier destinataire.
    To,
    /// Sujet de base (RFC 5256 §2.1).
    Subject,
    /// Messages qui portent ce mot-clé.
    HasKeyword(Flag),
}

impl EmailSort {
    /// Tris servis, à annoncer dans `emailQuerySortOptions`.
    pub const PROPERTIES: [&'static str; 7] = [
        "receivedAt",
        "sentAt",
        "size",
        "from",
        "to",
        "subject",
        "hasKeyword",
    ];

    /// Lit une clé, pour [`lyxal_jmap::method::read_sort`].
    pub fn read(property: &str, fields: &mut Fields) -> Option<Self> {
        Some(match property {
            "receivedAt" => Self::ReceivedAt,
            "sentAt" => Self::SentAt,
            "size" => Self::Size,
            "from" => Self::From,
            "to" => Self::To,
            "subject" => Self::Subject,
            "hasKeyword" => fields
                .required::<String>("keyword")
                .and_then(|keyword| {
                    let flag = flag_of(&keyword);
                    if flag.is_none() {
                        fields.reject("keyword");
                    }
                    flag
                })
                .map(Self::HasKeyword)?,
            _ => return None,
        })
    }
}

/// Lit `collapseThreads`, argument propre à `Email/query` et `Email/queryChanges`.
pub fn collapse_threads(fields: &mut Fields) -> bool {
    fields.value("collapseThreads").unwrap_or(false)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use lyxal_jmap::fields::FromJson;
    use lyxal_jmap::method::{read_sort, Comparator};
    use serde_json::json;
    use SearchStep::{All, And, Keyword, Not, Or};

    fn parse(filter: Value) -> Result<Vec<SearchStep>, MethodErrorKind> {
        SearchProgram::parse(Some(filter))
            .map(|program| program.steps)
            .map_err(|error| error.kind)
    }

    fn flag(name: &str) -> SearchStep {
        Keyword(flag_of(name).unwrap())
    }

    #[test]
    fn traduit_les_operateurs() {
        let is = |name: &str| json!({ "hasKeyword": name });
        let of = |operator: &str, names: &[&str]| {
            let conditions: Vec<Value> = names.iter().map(|name| is(name)).collect();
            json!({"operator": operator, "conditions": conditions})
        };
        let (a, b, c) = (flag("a"), flag("b"), flag("c"));
        for (filter, expected) in [
            (of("AND", &["a"]), vec![a.clone()]),
            (
                of("AND", &["a", "b", "c"]),
                vec![a.clone(), b.clone(), And, c.clone(), And],
            ),
            (of("NOT", &["a", "b"]), vec![a.clone(), b.clone(), Or, Not]),
            (of("AND", &[]), vec![All]),
            (of("OR", &[]), vec![All, Not]),
            (of("NOT", &[]), vec![All]),
            (
                json!({"operator": "OR", "conditions": [
                    is("a"), of("NOT", &["b"]), of("OR", &[]), of("AND", &["b", "c"])
                ]}),
                vec![a, b.clone(), Not, Or, All, Not, Or, b, c, And, Or],
            ),
        ] {
            assert_eq!(parse(filter.clone()).unwrap(), expected, "{filter}");
        }
    }

    #[test]
    fn traduit_les_conditions() {
        let id = |id: &str| Id::new(id).unwrap();
        let seen = flag_of("$seen").unwrap();
        let date = UtcDate::parse("2026-01-01T00:00:00Z").unwrap();
        for (filter, expected) in [
            (json!({}), vec![All]),
            (
                json!({"inMailbox": "a"}),
                vec![SearchStep::InMailbox(id("a"))],
            ),
            (json!({"inMailboxOtherThan": []}), vec![All]),
            (
                json!({"inMailboxOtherThan": ["a"], "notKeyword": "$Seen"}),
                vec![
                    SearchStep::InMailboxOtherThan(vec![id("a")]),
                    Keyword(seen.clone()),
                    Not,
                    And,
                ],
            ),
            (
                json!({"before": date.to_string(), "after": date.to_string()}),
                vec![
                    SearchStep::ReceivedBefore(date),
                    SearchStep::ReceivedSince(date),
                    And,
                ],
            ),
            (
                json!({"minSize": 10, "maxSize": 20}),
                vec![SearchStep::Larger(9), SearchStep::Smaller(20), And],
            ),
            (json!({"minSize": 0}), vec![All]),
            (
                json!({"hasAttachment": false}),
                vec![SearchStep::HasAttachment, Not],
            ),
            (
                json!({"noneInThreadHaveKeyword": "$seen"}),
                vec![SearchStep::SomeInThread(seen), Not],
            ),
            (
                json!({"header": ["List-Id"]}),
                vec![SearchStep::Header {
                    name: "list-id".into(),
                    value: None,
                }],
            ),
            (json!({"text": "  "}), vec![All]),
        ] {
            assert_eq!(parse(filter.clone()).unwrap(), expected, "{filter}");
        }
        for bad in [
            json!({"inMailbox": "a b"}),
            json!({"hasKeyword": "a b"}),
            json!({"header": []}),
            json!({"header": ["a", "b", "c"]}),
            json!({"header": ["a:b"]}),
            json!({"before": "hier"}),
            json!({"autre": 1}),
            json!({"operator": "XOR", "conditions": []}),
        ] {
            assert_eq!(
                parse(bad.clone()),
                Err(MethodErrorKind::InvalidArguments),
                "{bad}"
            );
        }
    }

    #[test]
    fn decoupe_le_texte_cherche() {
        for (text, expected) in [
            ("bus  jaune", vec!["bus", "jaune"]),
            (
                r#""bus jaune" 'le soir'x"#,
                vec!["bus jaune", "le soir", "x"],
            ),
            (r#""dit \"oui\" \\ non""#, vec![r#"dit "oui" \ non"#]),
            ("l'été d'hier", vec!["l'été", "d'hier"]),
            (r#""jamais fermé"#, vec!["\"jamais", "fermé"]),
            (r#""" ' ' "\"#, vec!["\"\\"]),
        ] {
            assert_eq!(terms(text).unwrap(), expected, "{text}");
        }
        assert_eq!(terms(&"a ".repeat(MAX_TERMS + 1)), None);
        assert_eq!(terms(&"a".repeat(MAX_TEXT_BYTES + 1)), None);
        let shown = SearchProgram::parse(Some(json!({"text": "secret"}))).unwrap();
        assert!(!format!("{shown:?}").contains("secret"));
    }

    #[test]
    fn borne_le_programme() {
        let conditions = |count: usize, condition: Value| json!({"operator": "OR", "conditions": vec![condition; count]});
        assert_eq!(parse(conditions(500, json!({}))).unwrap().len(), 999);
        for filter in [
            conditions(501, json!({})),
            conditions(MAX_TEXT_LEAVES + 1, json!({"text": "a"})),
            json!({"text": "a".repeat(MAX_TEXT_BYTES + 1)}),
            json!({"inMailboxOtherThan": vec!["a"; MAX_MAILBOXES + 1]}),
        ] {
            assert_eq!(parse(filter), Err(MethodErrorKind::UnsupportedFilter));
        }
    }

    #[test]
    fn lit_le_tri() {
        let sort = |value: Value| {
            read_sort(
                Vec::<Comparator>::from_json(value).unwrap(),
                EmailSort::read,
            )
            .map_err(|error| error.kind)
        };
        // RFC 8621 §4.4.2, avec un tri servi en premier
        let read = sort(json!([
            {"property": "hasKeyword", "keyword": "$flagged", "isAscending": false},
            {"property": "subject", "collation": "i;ascii-casemap"},
            {"property": "receivedAt", "isAscending": false}
        ]))
        .unwrap();
        assert_eq!(read[0].key, EmailSort::HasKeyword(Flag::Flagged));
        assert_eq!(
            (&read[1].key, read[1].is_ascending),
            (&EmailSort::Subject, true)
        );
        for property in EmailSort::PROPERTIES {
            let mut fields = Fields::from_json(json!({"keyword": "a"})).unwrap();
            assert!(EmailSort::read(property, &mut fields).is_some());
        }
        for (bad, kind) in [
            (
                json!([{"property": "someInThreadHaveKeyword", "keyword": "a"}]),
                MethodErrorKind::UnsupportedSort,
            ),
            (
                json!([{"property": "size", "collation": "x"}]),
                MethodErrorKind::UnsupportedSort,
            ),
            (
                json!([{"property": "hasKeyword"}]),
                MethodErrorKind::InvalidArguments,
            ),
            (
                json!([{"property": "hasKeyword", "keyword": "a b"}]),
                MethodErrorKind::InvalidArguments,
            ),
            (
                json!([{"property": "size", "keyword": "a"}]),
                MethodErrorKind::InvalidArguments,
            ),
        ] {
            assert_eq!(sort(bad.clone()), Err(kind), "{bad}");
        }
    }

    #[test]
    fn sait_quand_calculer_les_changements() {
        let program = |filter| SearchProgram::parse(filter).unwrap();
        let by = |key| {
            vec![Sort {
                key,
                is_ascending: false,
            }]
        };
        let date = by(EmailSort::ReceivedAt);
        assert!(program(None).can_calculate_changes(&date, false));
        assert!(program(Some(json!({"inMailbox": "a"}))).can_calculate_changes(&date, false));
        assert!(!program(None).can_calculate_changes(&date, true));
        assert!(!program(None).can_calculate_changes(&by(EmailSort::Size), false));
        let message = json!({"operator": "NOT", "conditions": [
            {"inMailboxOtherThan": ["a"], "hasKeyword": "a", "hasAttachment": true},
            {"minSize": 1, "maxSize": 9, "after": "2027-01-01T00:00:00Z"},
        ]});
        assert!(program(Some(message)).can_calculate_changes(&date, false));
        for other in [
            json!({"text": "a"}),
            json!({"header": ["X-A"]}),
            json!({"someInThreadHaveKeyword": "a"}),
            json!({"allInThreadHaveKeyword": "a"}),
        ] {
            let filter = json!({"operator": "OR", "conditions": [{"inMailbox": "a"}, other]});
            assert!(!program(Some(filter)).can_calculate_changes(&date, false));
        }
    }
}
