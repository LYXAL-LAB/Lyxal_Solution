// SPDX-License-Identifier: AGPL-3.0-only

//! Filtre d'`Email/query` traduit en critères de `fn::mail_email_query`.
//!
//! Le programme est simplifié en chemin : un critère toujours vrai ou toujours faux disparaît, et
//! le dossier exigé de tous les résultats devient la source de la recherche, dont le
//! parcours par date est bien plus court que celui du compte.

use lyxal_mail_proto::imap::Flag;
use lyxal_mail_proto::jmap::core::error::{MethodError, MethodErrorKind};
use lyxal_mail_proto::jmap::core::types::{Id, UtcDate};
use lyxal_mail_proto::jmap::mail::search::{SearchStep, TextScope};
use lyxal_mail_proto::text::{words, Criterion, CriterionKind, Field, Language};

use crate::models::{MailDatetime, SearchHeader, SearchNode, SystemFlag};

/// Nœuds au plus (contrat de `fn::mail_email_query`).
const MAX_NODES: usize = 1_000;
/// Résultats en attente au plus (contrat de `fn::mail_search_check`).
const MAX_DEPTH: usize = 64;

/// Textes différents au plus (contrat de `fn::mail_search_account_resolve`).
const MAX_TEXTS: usize = 32;

/// Ce que les résultats ont en commun.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Selection {
    /// Dossier de tous les résultats (clé).
    pub mailbox: Option<String>,
    /// Autres critères ; vide : aucun.
    pub nodes: Vec<SearchNode>,
}

impl Selection {
    fn node(node: SearchNode) -> Self {
        Self {
            mailbox: None,
            nodes: vec![node],
        }
    }

    fn is_all(&self) -> bool {
        self.mailbox.is_none() && self.nodes.is_empty()
    }

    /// Les mêmes critères, dossier compris.
    pub fn whole(self) -> Vec<SearchNode> {
        match self.mailbox {
            Some(value) => {
                Self::node(SearchNode::Mailbox { value })
                    .and(Self {
                        mailbox: None,
                        nodes: self.nodes,
                    })
                    .nodes
            }
            None => self.nodes,
        }
    }

    fn and(self, other: Self) -> Self {
        let (mailbox, extra) = match (self.mailbox, other.mailbox) {
            (Some(one), Some(other)) => (Some(one), Some(SearchNode::Mailbox { value: other })),
            (one, other) => (one.or(other), None),
        };
        let mut nodes = self.nodes;
        for operand in [extra.into_iter().collect(), other.nodes] {
            join(&mut nodes, operand, SearchNode::And { count: 2 });
        }
        Self { mailbox, nodes }
    }
}

fn join(nodes: &mut Vec<SearchNode>, operand: Vec<SearchNode>, operator: SearchNode) {
    let both = !nodes.is_empty() && !operand.is_empty();
    nodes.extend(operand);
    if both {
        nodes.push(operator);
    }
}

/// Résultat d'une partie du filtre ; `None` : aucun message.
type Partial = Option<Selection>;

fn not(operand: Partial) -> Partial {
    let Some(selection) = operand else {
        return Some(Selection::default());
    };
    if selection.is_all() {
        return None;
    }
    let mut nodes = selection.whole();
    if nodes.last() == Some(&SearchNode::Not) {
        nodes.pop();
    } else {
        nodes.push(SearchNode::Not);
    }
    Some(Selection {
        mailbox: None,
        nodes,
    })
}

fn or(one: Partial, other: Partial) -> Partial {
    let (one, other) = match (one, other) {
        (Some(one), Some(other)) => (one, other),
        (one, other) => return one.or(other),
    };
    if one.is_all() || other.is_all() {
        return Some(Selection::default());
    }
    let mut nodes = one.whole();
    join(&mut nodes, other.whole(), SearchNode::Or { count: 2 });
    Some(Selection {
        mailbox: None,
        nodes,
    })
}

/// Filtre traduit.
#[derive(Debug)]
pub(super) struct Translated {
    /// Critères ; `None` : aucun message ne peut convenir.
    pub selection: Option<Selection>,
    /// Critères des messages qui ne portent aucun des textes cherchés ; `None` : ils ne peuvent
    /// pas convenir.
    pub textless: Option<Selection>,
    /// Textes à chercher dans l'index : ensemble de chaque feuille [`SearchNode::Text`].
    pub texts: Vec<Criterion>,
}

/// Feuille traduite : critères en base, et rang d'un texte à chercher dans l'index.
struct Leaf {
    selection: Partial,
    text: Option<usize>,
}

/// Traduit un programme. `languages` : langues des racines, ou `None` sans index plein texte.
///
/// # Errors
///
/// `unsupportedFilter` pour un critère que ce nœud ne sait pas servir, ou au-delà des bornes.
pub(super) fn translate(
    steps: &[SearchStep],
    languages: Option<&[Language]>,
) -> Result<Translated, MethodError> {
    let mut texts = Vec::new();
    // Les deux programmes à la fois : avec les textes, et sans eux
    let mut results: Vec<(Partial, Partial)> = Vec::new();
    for step in steps {
        let mut operand = || results.pop().ok_or_else(unsupported);
        let result = match step {
            SearchStep::Not => {
                let (one, textless) = operand()?;
                (not(one), not(textless))
            }
            SearchStep::And => {
                let (second, first) = (operand()?, operand()?);
                let and = |one: Partial, other: Partial| Some(one?.and(other?));
                (and(first.0, second.0), and(first.1, second.1))
            }
            SearchStep::Or => {
                let (second, first) = (operand()?, operand()?);
                (or(first.0, second.0), or(first.1, second.1))
            }
            _ => {
                let leaf = leaf(step, languages, &mut texts)?;
                match leaf.text {
                    Some(set) => {
                        let set = i64::try_from(set).unwrap_or(i64::MAX);
                        let text = Selection::node(SearchNode::Text { set });
                        (leaf.selection.map(|other| other.and(text)), None)
                    }
                    None => (leaf.selection.clone(), leaf.selection),
                }
            }
        };
        results.push(result);
    }
    let (selection, textless) = results.pop().ok_or_else(unsupported)?;
    // La simplification a pu retirer tous les textes : la recherche est alors sans texte
    let mut nodes = selection.iter().flat_map(|selection| &selection.nodes);
    if !nodes.any(|node| matches!(node, SearchNode::Text { .. })) {
        texts.clear();
    }
    if texts.len() > MAX_TEXTS {
        return Err(unsupported());
    }
    for selection in [&selection, &textless].into_iter().flatten() {
        check(&selection.nodes)?;
    }
    Ok(Translated {
        selection,
        textless,
        texts,
    })
}

fn unsupported() -> MethodError {
    MethodErrorKind::UnsupportedFilter.into()
}

/// Contrôle un programme contre les bornes de la base, dossier source en plus.
fn check(nodes: &[SearchNode]) -> Result<(), MethodError> {
    let (mut depth, mut deepest) = (0_usize, 0);
    for node in nodes {
        depth = match node {
            SearchNode::Not => depth,
            SearchNode::And { .. } | SearchNode::Or { .. } => depth.saturating_sub(1),
            _ => depth + 1,
        };
        deepest = deepest.max(depth);
    }
    if nodes.len() + 2 > MAX_NODES || deepest + 1 > MAX_DEPTH {
        return Err(unsupported());
    }
    Ok(())
}

fn number(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

pub(super) fn date(value: UtcDate) -> Result<MailDatetime, MethodError> {
    let value = value.get();
    MailDatetime::from_timestamp(value.unix_timestamp(), value.nanosecond()).ok_or_else(unsupported)
}

/// Mot-clé tel que la base le compare.
fn keyword(flag: &Flag) -> Option<String> {
    Some(match flag {
        Flag::Seen => "$seen".into(),
        Flag::Answered => "$answered".into(),
        Flag::Flagged => "$flagged".into(),
        Flag::Draft => "$draft".into(),
        Flag::Keyword(keyword) => keyword.as_str().to_ascii_lowercase(),
        // Aucun message visible ne les porte
        Flag::Deleted | Flag::Recent => return None,
    })
}

fn flag(flag: &Flag) -> Option<SearchNode> {
    let name = match flag {
        Flag::Seen => SystemFlag::Seen,
        Flag::Answered => SystemFlag::Answered,
        Flag::Flagged => SystemFlag::Flagged,
        Flag::Draft => SystemFlag::Draft,
        other => return keyword(other).map(|value| SearchNode::Keyword { value }),
    };
    Some(SearchNode::Flag { name })
}

fn leaf(
    step: &SearchStep,
    languages: Option<&[Language]>,
    texts: &mut Vec<Criterion>,
) -> Result<Leaf, MethodError> {
    let node = match step {
        SearchStep::InMailbox(id) => {
            return Ok(Leaf {
                selection: Some(Selection {
                    mailbox: Some(id.as_str().to_owned()),
                    nodes: Vec::new(),
                }),
                text: None,
            });
        }
        SearchStep::Text { scope, terms } => return text(*scope, terms, languages, texts),
        SearchStep::Header { name, value } => {
            return header(name, value.as_deref().unwrap_or_default(), languages, texts)
        }
        SearchStep::InMailboxOtherThan(ids) => Some(SearchNode::MailboxOther {
            values: ids.iter().cloned().map(Id::into_string).collect(),
        }),
        SearchStep::ReceivedBefore(at) => Some(SearchNode::ReceivedBefore { value: date(*at)? }),
        SearchStep::ReceivedSince(at) => Some(SearchNode::ReceivedSince { value: date(*at)? }),
        SearchStep::Larger(size) => Some(SearchNode::Larger {
            value: number(*size),
        }),
        SearchStep::Smaller(size) => Some(SearchNode::Smaller {
            value: number(*size),
        }),
        SearchStep::Keyword(name) => flag(name),
        SearchStep::AllInThread(flag) => keyword(flag).map(|value| SearchNode::ThreadAll { value }),
        SearchStep::SomeInThread(flag) => {
            keyword(flag).map(|value| SearchNode::ThreadSome { value })
        }
        SearchStep::HasAttachment => Some(SearchNode::Attachment),
        // Opérateurs : traités par l'appelant
        SearchStep::All | SearchStep::Not | SearchStep::And | SearchStep::Or => {
            return Ok(Leaf {
                selection: Some(Selection::default()),
                text: None,
            })
        }
    };
    Ok(Leaf {
        selection: node.map(Selection::node),
        text: None,
    })
}

/// Vrai si un texte n'a aucun mot : il n'exige rien.
fn is_wordless(text: &str) -> bool {
    let mut wordless = true;
    words(text, |_| wordless = false);
    wordless
}

/// Mots cherchés, tous exigés : dans l'index, ou en base pour un champ d'adresse ou de sujet que
/// l'index ne sert pas (mot de moins de trois caractères, nœud sans index).
fn text(
    scope: TextScope,
    terms: &[String],
    languages: Option<&[Language]>,
    texts: &mut Vec<Criterion>,
) -> Result<Leaf, MethodError> {
    let (kind, field) = match scope {
        TextScope::All => (CriterionKind::Text, None),
        TextScope::Body => (CriterionKind::Body, None),
        TextScope::From => (CriterionKind::Prefix(Field::From), Some(SearchHeader::From)),
        TextScope::To => (CriterionKind::Prefix(Field::To), Some(SearchHeader::To)),
        TextScope::Cc => (CriterionKind::Prefix(Field::Cc), Some(SearchHeader::Cc)),
        TextScope::Bcc => (CriterionKind::Prefix(Field::Bcc), Some(SearchHeader::Bcc)),
        TextScope::Subject => (
            CriterionKind::Prefix(Field::Subject),
            Some(SearchHeader::Subject),
        ),
    };
    let mut selection = Selection::default();
    let mut indexed: Option<Criterion> = None;
    for term in terms {
        if is_wordless(term) {
            continue;
        }
        let criterion = languages.and_then(|languages| Criterion::new(kind, term, languages));
        match (criterion, field) {
            (Some(criterion), _) => {
                let fits = match &mut indexed {
                    Some(indexed) => indexed.and(criterion),
                    None => {
                        indexed = Some(criterion);
                        true
                    }
                };
                if !fits {
                    return Err(unsupported());
                }
            }
            (None, Some(field)) => {
                selection = selection.and(Selection::node(SearchNode::Header {
                    field,
                    value: term.clone(),
                }));
            }
            (None, None) => return Err(unsupported()),
        }
    }
    Ok(Leaf {
        selection: Some(selection),
        text: indexed.map(|criterion| push(texts, criterion)),
    })
}

/// Rang d'un texte à chercher.
fn push(texts: &mut Vec<Criterion>, criterion: Criterion) -> usize {
    if let Some(known) = texts.iter().position(|known| *known == criterion) {
        return known;
    }
    texts.push(criterion);
    texts.len() - 1
}

/// Champ d'en-tête : dans l'enveloppe rangée en base, sinon dans l'index.
fn header(
    name: &str,
    value: &str,
    languages: Option<&[Language]>,
    texts: &mut Vec<Criterion>,
) -> Result<Leaf, MethodError> {
    let envelope = match name {
        "from" => Some(SearchHeader::From),
        "to" => Some(SearchHeader::To),
        "cc" => Some(SearchHeader::Cc),
        "bcc" => Some(SearchHeader::Bcc),
        "subject" => Some(SearchHeader::Subject),
        "message-id" => Some(SearchHeader::MessageId),
        "in-reply-to" => Some(SearchHeader::InReplyTo),
        "references" => Some(SearchHeader::References),
        _ => None,
    };
    let Some(field) = envelope else {
        let kind = CriterionKind::Header(name);
        let criterion = languages.and_then(|languages| Criterion::new(kind, value, languages));
        return Ok(Leaf {
            selection: Some(Selection::default()),
            text: Some(push(texts, criterion.ok_or_else(unsupported)?)),
        });
    };
    let contains = |value: &str| {
        Selection::node(SearchNode::Header {
            field,
            value: value.to_owned(),
        })
    };
    // Adresses et identifiants sont rangés sans chevrons ni guillemets, le nom à part : chaque
    // morceau est cherché
    let selection = if field == SearchHeader::Subject || !value.contains(['<', '>', '"']) {
        contains(value)
    } else {
        value
            .split(['<', '>', '"'])
            .map(|part| part.trim_matches(|c: char| c == ',' || c.is_whitespace()))
            .filter(|part| !part.is_empty())
            .map(contains)
            .reduce(Selection::and)
            .unwrap_or_else(|| contains(""))
    };
    Ok(Leaf {
        selection: Some(selection),
        text: None,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use lyxal_mail_proto::jmap::mail::search::SearchProgram;
    use serde_json::{json, Value};
    use SearchNode::{And, Attachment, Not, Or, Text};

    fn read(filter: Value, languages: Option<&[Language]>) -> Result<Translated, MethodErrorKind> {
        let program = SearchProgram::parse(Some(filter)).unwrap();
        translate(program.steps(), languages).map_err(|error| error.kind)
    }

    fn indexed(filter: Value) -> Translated {
        read(filter, Some(&[Language::French])).unwrap()
    }

    fn selection(mailbox: Option<&str>, nodes: Vec<SearchNode>) -> Option<Selection> {
        Some(Selection {
            mailbox: mailbox.map(str::to_owned),
            nodes,
        })
    }

    #[test]
    fn a_mailbox_common_to_all_results_is_the_source() {
        let read = indexed(json!({"inMailbox": "a", "hasAttachment": true}));
        assert_eq!(read.selection, selection(Some("a"), vec![Attachment]));
        assert_eq!(read.textless, read.selection);
        let both = indexed(json!({"operator": "AND", "conditions": [
            {"inMailbox": "a"}, {"inMailbox": "b"}
        ]}));
        let b = SearchNode::Mailbox { value: "b".into() };
        assert_eq!(both.selection, selection(Some("a"), vec![b.clone()]));
        // Sous une disjonction ou une négation, le dossier redevient un critère
        let a = SearchNode::Mailbox { value: "a".into() };
        let either = indexed(json!({"operator": "OR", "conditions": [
            {"inMailbox": "a"}, {"inMailbox": "b", "hasAttachment": true}
        ]}));
        let nodes = vec![a.clone(), b, Attachment, And { count: 2 }, Or { count: 2 }];
        assert_eq!(either.selection, selection(None, nodes));
        let neither = indexed(json!({"operator": "NOT", "conditions": [{"inMailbox": "a"}]}));
        assert_eq!(neither.selection, selection(None, vec![a, Not]));
    }

    #[test]
    fn constants_disappear() {
        for (filter, expected) in [
            (json!({}), selection(None, vec![])),
            (json!({"text": "!!"}), selection(None, vec![])),
            (json!({"operator": "OR", "conditions": []}), None),
            (json!({"operator": "NOT", "conditions": [{}]}), None),
            (
                json!({"operator": "OR", "conditions": [{}, {"hasAttachment": true}]}),
                selection(None, vec![]),
            ),
            (
                json!({"operator": "NOT", "conditions": [{"hasAttachment": false}]}),
                selection(None, vec![Attachment]),
            ),
        ] {
            assert_eq!(indexed(filter.clone()).selection, expected, "{filter}");
        }
        // Un texte qui ne décide plus de rien n'est pas cherché
        let all = json!({"operator": "OR", "conditions": [{}, {"text": "toiture"}]});
        let all = indexed(all);
        assert_eq!(all.selection, selection(None, vec![]));
        assert!(all.texts.is_empty());
    }

    #[test]
    fn messages_without_the_text_are_read_only_if_they_can_match() {
        let read = indexed(json!({"inMailbox": "a", "text": "chantier nord"}));
        assert_eq!(read.selection, selection(Some("a"), vec![Text { set: 0 }]));
        assert_eq!(read.textless, None);
        assert_eq!(read.texts.len(), 1);
        assert_eq!(read.texts[0].groups().len(), 2);
        let either = indexed(json!({"operator": "OR", "conditions": [
            {"body": "chantier"}, {"hasAttachment": true}
        ]}));
        assert_eq!(either.textless, selection(None, vec![Attachment]));
        let without = indexed(json!({"operator": "NOT", "conditions": [{"body": "chantier"}]}));
        assert_eq!(
            without.selection,
            selection(None, vec![Text { set: 0 }, Not])
        );
        assert_eq!(without.textless, selection(None, vec![]));
    }

    #[test]
    fn what_the_index_cannot_serve_is_searched_in_the_envelope_or_refused() {
        let header = |field, value: &str| SearchNode::Header {
            field,
            value: value.into(),
        };
        let short = indexed(json!({"from": "li martin"}));
        assert_eq!(
            short.selection,
            selection(
                None,
                vec![
                    header(SearchHeader::From, "li"),
                    Text { set: 0 },
                    And { count: 2 }
                ]
            )
        );
        let none = read(json!({"subject": "devis"}), None).unwrap();
        assert_eq!(
            none.selection,
            selection(None, vec![header(SearchHeader::Subject, "devis")])
        );
        for filter in [
            json!({"text": "devis"}),
            json!({"body": "devis"}),
            json!({"header": ["X-Ticket"]}),
        ] {
            let refused = read(filter.clone(), None).unwrap_err();
            assert_eq!(refused, MethodErrorKind::UnsupportedFilter, "{filter}");
            assert_eq!(indexed(filter).texts.len(), 1);
        }
        let whole = json!({"header": ["From", "\"Jean\" <jean@x.test>"]});
        let nodes = vec![
            header(SearchHeader::From, "Jean"),
            header(SearchHeader::From, "jean@x.test"),
            And { count: 2 },
        ];
        assert_eq!(read(whole, None).unwrap().selection, selection(None, nodes));
        let id = read(json!({"header": ["Message-ID", "<a@b>"]}), None).unwrap();
        let expected = vec![header(SearchHeader::MessageId, "a@b")];
        assert_eq!(id.selection, selection(None, expected));
    }

    #[test]
    fn a_program_the_database_would_refuse_is_unsupported() {
        // « OR » de « AND » emboîtés à droite : la pile grandit à chaque niveau
        let deep = (0..70).fold(json!({"hasAttachment": true}), |inner, _| {
            json!({"operator": "OR", "conditions": [
                {"minSize": 5},
                {"operator": "AND", "conditions": [{"maxSize": 9}, inner]}
            ]})
        });
        let steps = SearchProgram::parse(Some(deep));
        if let Ok(program) = steps {
            let refused = translate(program.steps(), None).unwrap_err();
            assert_eq!(refused.kind, MethodErrorKind::UnsupportedFilter);
        }
    }
}
