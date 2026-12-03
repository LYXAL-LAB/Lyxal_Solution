// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche (plan du lot 8, §13 ; décision I17, question Q5 ; sous-lot 8e) : `SEARCH`,
//! `UID SEARCH`, réponses `SEARCH` (IMAP4rev1) et `ESEARCH` (RFC 4731 : `MIN`, `MAX`, `COUNT`,
//! `ALL`), résultat gardé (`SAVE`, puis `$` : RFC 5182), `OLDER` et `YOUNGER` (RFC 5032),
//! `MODSEQ` (RFC 7162 §3.1.5), `EMAILID` et `THREADID` (RFC 8474).
//!
//! * **Métadonnées en SurrealQL** : l'arbre des critères est aplati en un programme postfixe et
//!   évalué par `fn::mail_message_search` sur tout le dossier, fenêtre par fenêtre, au nom de
//!   l'utilisateur (permissions complètes) ; aucun fichier lu.
//! * **Texte en Rust, borné** : `BODY`, `TEXT` et `HEADER` d'un champ absent de l'enveloppe
//!   rangée ne sont cherchés que dans les messages qui peuvent encore satisfaire les critères
//!   (programme « relâché » : un critère de texte vaut vrai sous un nombre pair de `NOT`, faux
//!   sous un nombre impair, ce qui donne un sur-ensemble du résultat) ; au-delà de
//!   `imap.search_content_max_messages` messages ou `imap.search_content_max_bytes` octets,
//!   `NO [LIMIT]` sans rien lire. Le contenu est lu par plage du fichier chiffré (lecture du
//!   lot 4), en mémoire réservée sur le budget du nœud, un message à la fois.
//! * **Index plein texte** (lot 9, sous-lot 9b), quand l'hôte le fournit : `BODY`, `TEXT`,
//!   `HEADER` d'un autre champ et, pour un texte de mots de trois caractères au moins,
//!   `SUBJECT`, `FROM`, `TO`, `CC`, `BCC` deviennent des critères de termes
//!   (`lyxal_mail_proto::text`). La session contrôle une fois les droits du titulaire sur le
//!   dossier (`fn::mail_mailbox_scope`, [`crate::MailboxGrant`]), puis lit l'index sous la session système de l'hôte
//!   (`fn::mail_search_text_resolve`) : un ensemble d'UID par critère et l'ensemble des contenus
//!   pas encore indexés, calculés une fois et gardés d'une fenêtre à l'autre (décisions du CTO
//!   après 9a). Critères de texte seuls en conjonction : résultat calculé ici ; sinon parcours
//!   par fenêtres avec la part des ensembles de chaque fenêtre. Les messages dont le contenu
//!   n'est pas encore indexé et qui peuvent satisfaire la recherche sont lus et découpés ici
//!   (mêmes termes que l'index) dans les bornes du texte : jamais un résultat faux pendant un
//!   rattrapage. Un critère que l'index ne peut pas servir (plus de 32 mots) fait chercher toute
//!   la commande par la lecture bornée.
//! * **Bornes** : `imap.search_max_messages` messages parcourus en base, `imap.search_timeout`
//!   au plus ; au-delà, `NO [LIMIT]`. Une recherche ne rend jamais un résultat partiel.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`imap/src/op/search.rs`) et de Mox
//! (`imapserver/search.go`), sans code repris. Le texte cherché n'est jamais journalisé
//! (décision I26).

use bytes::Bytes;
use lyxal_mail_proto::imap::response::search::{
    Arguments, Response as SearchResponse, ResultOption, SearchKey,
};
use lyxal_mail_proto::imap::{Command, Flag, ResponseCode, StatusResponse};
use lyxal_mail_proto::mime::search::{normalize_needle, SearchableMessage};
use lyxal_mail_proto::text::{Criterion, CriterionKind, Field, TextLimits};
use lyxal_storage::ByteRange;
use roaring::RoaringBitmap;
use std::time::Instant;
use time::{Date, Duration as TimeDuration, OffsetDateTime, Time};

use super::{ErrorContext, Flow, ImapSession};
use crate::error::MailError;
use crate::grant::MailboxGrant;
use crate::imap::selected::bitmap_ranges;
use crate::models::{
    MailDatetime, MessageListParams, MessageSearchParams, SearchHeader, SearchNode, SearchTexts,
    SystemFlag, UidRange,
};
use crate::net::MemoryClass;
use crate::search::SearchIndex;
use crate::store::MailStore;

/// Intervalles d'UID au plus par feuille `uid` (contrat de `fn::mail_message_search`).
const MAX_LEAF_RANGES: usize = 1_000;
/// Nœuds au plus d'un programme (contrat de `fn::mail_message_search`).
const MAX_PROGRAM_NODES: usize = 1_000;
/// Pile au plus d'un programme (contrat de `fn::mail_message_search`).
const MAX_PROGRAM_HEIGHT: usize = 64;
/// Évaluations au plus par appel ((nœuds + intervalles) × messages parcourus).
const MAX_EVALUATIONS: usize = 5_000_000;
/// Messages parcourus au plus, puis au moins, par appel de `fn::mail_message_search`.
const MAX_WINDOW: usize = 50_000;
const MIN_WINDOW: usize = 1_000;
/// Opérandes ajoutés au plus par nœud `and` / `or` (au-delà, un nœud de plus).
const COMBINE_CHUNK: usize = 31;
/// UID au plus par appel de `fn::mail_message_list` en liste.
const LIST_UIDS: usize = 1_000;

/// Programme postfixe de `fn::mail_message_search` et pile qu'il demande.
#[derive(Clone, Debug, PartialEq)]
struct Program {
    nodes: Vec<SearchNode>,
    height: usize,
}

impl Program {
    fn leaf(node: SearchNode) -> Self {
        Self {
            nodes: vec![node],
            height: 1,
        }
    }

    fn all() -> Self {
        Self::leaf(SearchNode::All)
    }

    fn none() -> Self {
        Self::all().not()
    }

    fn not(mut self) -> Self {
        self.nodes.push(SearchNode::Not);
        self
    }

    /// Ranges (évaluées en ordre décroissant de pile demandée) : `and` ou `or` par groupes de
    /// [`COMBINE_CHUNK`] opérandes, pile au plus haut de chaque opérande comptée.
    fn combine(mut programs: Vec<Program>, conjunction: bool) -> Self {
        programs.sort_by_key(|program| std::cmp::Reverse(program.height));
        let mut programs = programs.into_iter();
        let Some(first) = programs.next() else {
            return if conjunction {
                Self::all()
            } else {
                Self::none()
            };
        };
        let rest: Vec<Program> = programs.collect();
        let mut nodes = first.nodes;
        let mut height = first.height;
        for chunk in rest.chunks(COMBINE_CHUNK) {
            for (position, program) in chunk.iter().enumerate() {
                height = height.max(1 + position + program.height);
                nodes.extend(program.nodes.iter().cloned());
            }
            let count = i64::try_from(chunk.len() + 1).unwrap_or(i64::MAX);
            nodes.push(if conjunction {
                SearchNode::And { count }
            } else {
                SearchNode::Or { count }
            });
        }
        Self { nodes, height }
    }

    /// Nœuds et intervalles d'UID : le coût d'évaluation d'un message.
    fn weight(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| match node {
                SearchNode::Uid { ranges } => 1 + ranges.len(),
                _ => 1,
            })
            .sum()
    }
}

/// Critère qui lit le texte d'un message : sous-chaîne (lecture bornée du lot 8) ou termes de
/// l'index plein texte (lot 9).
#[derive(Clone, Debug, PartialEq, Eq)]
enum ContentKey {
    Body(String),
    Text(String),
    Header(String, String),
    Index(Criterion),
}

/// Arbre des critères traduit : métadonnées (programme), texte, opérateurs.
#[derive(Clone, Debug, PartialEq)]
enum Node {
    Db(Program),
    /// Indice du critère de texte dans la liste de la recherche.
    Content(usize),
    And(Vec<Node>),
    Or(Vec<Node>),
    Not(Box<Node>),
}

impl Node {
    fn has_content(&self) -> bool {
        match self {
            Node::Db(_) => false,
            Node::Content(_) => true,
            Node::And(children) | Node::Or(children) => children.iter().any(Node::has_content),
            Node::Not(child) => child.has_content(),
        }
    }

    /// Programme du nœud ; un critère de texte vaut `relaxed_content` (vrai ou faux) selon la
    /// parité des `NOT` qui l'entourent (`None` : critère de texte interdit).
    fn program(&self, relaxed_content: Option<bool>) -> Option<Program> {
        Some(match self {
            Node::Db(program) => program.clone(),
            Node::Content(_) => match relaxed_content? {
                true => Program::all(),
                false => Program::none(),
            },
            Node::And(children) | Node::Or(children) => Program::combine(
                children
                    .iter()
                    .map(|child| child.program(relaxed_content))
                    .collect::<Option<Vec<_>>>()?,
                matches!(self, Node::And(_)),
            ),
            Node::Not(child) => child.program(relaxed_content.map(|value| !value))?.not(),
        })
    }
}

impl Node {
    /// Programme où chaque critère de texte est la feuille de son ensemble (`text`, rang = rang
    /// du critère) : parcours par fenêtres avec les ensembles de l'index.
    fn text_program(&self) -> Program {
        match self {
            Node::Db(program) => program.clone(),
            Node::Content(index) => Program::leaf(SearchNode::Text {
                set: i64::try_from(*index).unwrap_or(i64::MAX),
            }),
            Node::And(children) | Node::Or(children) => Program::combine(
                children.iter().map(Node::text_program).collect(),
                matches!(self, Node::And(_)),
            ),
            Node::Not(child) => child.text_program().not(),
        }
    }

    /// Rangs des critères de texte si l'arbre n'est fait que d'eux, en conjonction.
    fn text_conjunction(&self) -> Option<Vec<usize>> {
        match self {
            Node::Content(index) => Some(vec![*index]),
            Node::And(children) => children
                .iter()
                .map(|child| match child {
                    Node::Content(index) => Some(*index),
                    _ => None,
                })
                .collect(),
            _ => None,
        }
    }
}

/// Ensembles de l'index d'une recherche, ramenés aux UID connus de la vue.
struct TextSets {
    found: Vec<RoaringBitmap>,
    unindexed: RoaringBitmap,
}

impl TextSets {
    fn new(texts: SearchTexts, known: &RoaringBitmap) -> Self {
        let bitmap = |uids: Vec<i64>| {
            let mut set: RoaringBitmap = uids
                .into_iter()
                .filter_map(|uid| u32::try_from(uid).ok())
                .collect();
            set &= known;
            set
        };
        Self {
            found: texts.found.into_iter().map(bitmap).collect(),
            unindexed: bitmap(texts.unindexed),
        }
    }

    /// Part des ensembles comprise entre `low` et `high` (paramètre `texts` d'une fenêtre).
    fn window(&self, low: u32, high: u32) -> SearchTexts {
        let part =
            |set: &RoaringBitmap| -> Vec<i64> { set.range(low..=high).map(i64::from).collect() };
        SearchTexts {
            found: self.found.iter().map(part).collect(),
            unindexed: part(&self.unindexed),
        }
    }
}

/// Construit un nœud `and`, `or` ou `not` : fondu en un seul programme si aucun enfant ne lit
/// le texte.
fn merge(node: Node) -> Node {
    if node.has_content() {
        return node;
    }
    match node.program(None) {
        Some(program) => Node::Db(program),
        None => node,
    }
}

/// Texte du refus d'une recherche qui dépasse `imap.search_timeout`.
const SEARCH_TOO_LONG: &str = "Search took too long, narrow it down.";

/// Refus de la recherche avant toute réponse.
pub(super) enum Refusal {
    /// Borne (`NO [LIMIT]`).
    Limit(&'static str),
    /// Erreur d'un service.
    Error(MailError),
    /// Réponse déjà écrite (session close ou commande refusée).
    Flow(Flow),
}

impl From<MailError> for Refusal {
    fn from(error: MailError) -> Self {
        Self::Error(error)
    }
}

/// Critère de date d'IMAP (jour, sans heure ni fuseau, RFC 9051 §6.4.4) : minuit UTC.
fn day_start(date: Date) -> MailDatetime {
    let at = date.with_time(Time::MIDNIGHT).assume_utc();
    MailDatetime::from_timestamp(at.unix_timestamp(), 0).unwrap_or_default()
}

fn next_day(date: Date) -> MailDatetime {
    match date.next_day() {
        Some(next) => day_start(next),
        None => day_start(date),
    }
}

fn seconds_ago(now: OffsetDateTime, seconds: u32) -> MailDatetime {
    let at = now - TimeDuration::seconds(i64::from(seconds));
    MailDatetime::from_timestamp(at.unix_timestamp(), at.nanosecond()).unwrap_or_default()
}

fn uid_leaf(ranges: &[(u32, u32)]) -> Program {
    if ranges.is_empty() {
        return Program::none();
    }
    let leaves = ranges
        .chunks(MAX_LEAF_RANGES)
        .map(|chunk| {
            Program::leaf(SearchNode::Uid {
                ranges: chunk
                    .iter()
                    .map(|(min, max)| UidRange {
                        min: i64::from(*min),
                        max: i64::from(*max),
                    })
                    .collect(),
            })
        })
        .collect();
    Program::combine(leaves, false)
}

fn flag_leaf(flag: &Flag) -> Program {
    let name = match flag {
        Flag::Seen => SystemFlag::Seen,
        Flag::Answered => SystemFlag::Answered,
        Flag::Flagged => SystemFlag::Flagged,
        Flag::Deleted => SystemFlag::Deleted,
        Flag::Draft => SystemFlag::Draft,
        // `\Recent` n'est jamais posé (décision I16)
        Flag::Recent => return Program::none(),
        Flag::Keyword(keyword) => {
            return Program::leaf(SearchNode::Keyword {
                value: keyword.as_str().to_ascii_lowercase(),
            })
        }
    };
    Program::leaf(SearchNode::Flag { name })
}

fn header_leaf(field: SearchHeader, value: &str) -> Program {
    Program::leaf(SearchNode::Header {
        field,
        value: value.to_string(),
    })
}

/// Texte cherché dans un identifiant de message, sans les chevrons que la fiche ne garde pas.
fn strip_angle_brackets(value: &str) -> String {
    value.replace(['<', '>'], "")
}

/// Champ d'en-tête rangé dans l'enveloppe (recherche en base) ; sinon lu dans le message.
fn envelope_field(field: &str) -> Option<SearchHeader> {
    Some(match field.to_ascii_lowercase().as_str() {
        "from" => SearchHeader::From,
        "to" => SearchHeader::To,
        "cc" => SearchHeader::Cc,
        "bcc" => SearchHeader::Bcc,
        "subject" => SearchHeader::Subject,
        "message-id" => SearchHeader::MessageId,
        "in-reply-to" => SearchHeader::InReplyTo,
        "references" => SearchHeader::References,
        _ => return None,
    })
}

/// Traduction d'un arbre de critères, avec la vue du dossier (numéros de séquence, `$`).
struct Translator<'a> {
    view: &'a crate::imap::selected::SelectedMailbox,
    now: OffsetDateTime,
    contents: Vec<ContentKey>,
    modseq: bool,
    index: Option<&'a SearchIndex>,
}

/// Vrai si le texte cherché n'a aucun mot (contenu dans tout message au sens des mots).
fn wordless(text: &str) -> bool {
    let mut any = false;
    lyxal_mail_proto::text::words(text, |_| any = true);
    !any
}

impl Translator<'_> {
    fn content(&mut self, key: ContentKey) -> Node {
        self.contents.push(key);
        Node::Content(self.contents.len() - 1)
    }

    /// Critère de texte : par l'index s'il le sert, sinon sous-chaîne lue dans le message.
    fn text(&mut self, kind: CriterionKind<'_>, value: &str, fallback: ContentKey) -> Node {
        let Some(index) = self.index else {
            return self.content(fallback);
        };
        if wordless(value) && !matches!(kind, CriterionKind::Header(_)) {
            return Node::Db(Program::all());
        }
        match index.criterion(kind, value) {
            Some(criterion) => self.content(ContentKey::Index(criterion)),
            None => self.content(fallback),
        }
    }

    /// Champ de l'enveloppe par ses débuts de mots dans l'index, sinon sous-chaîne en base.
    fn prefix(&mut self, field: Field, header: SearchHeader, value: &str) -> Node {
        match self
            .index
            .and_then(|index| index.criterion(CriterionKind::Prefix(field), value))
        {
            Some(criterion) => self.content(ContentKey::Index(criterion)),
            None => Node::Db(header_leaf(header, value)),
        }
    }

    fn translate(&mut self, key: &SearchKey) -> Node {
        let leaf = |node: SearchNode| Node::Db(Program::leaf(node));
        match key {
            SearchKey::All | SearchKey::Old => Node::Db(Program::all()),
            SearchKey::Recent | SearchKey::New => Node::Db(Program::none()),
            SearchKey::Answered => Node::Db(flag_leaf(&Flag::Answered)),
            SearchKey::Deleted => Node::Db(flag_leaf(&Flag::Deleted)),
            SearchKey::Draft => Node::Db(flag_leaf(&Flag::Draft)),
            SearchKey::Flagged => Node::Db(flag_leaf(&Flag::Flagged)),
            SearchKey::Seen => Node::Db(flag_leaf(&Flag::Seen)),
            SearchKey::Unanswered => Node::Db(flag_leaf(&Flag::Answered).not()),
            SearchKey::Undeleted => Node::Db(flag_leaf(&Flag::Deleted).not()),
            SearchKey::Undraft => Node::Db(flag_leaf(&Flag::Draft).not()),
            SearchKey::Unflagged => Node::Db(flag_leaf(&Flag::Flagged).not()),
            SearchKey::Unseen => Node::Db(flag_leaf(&Flag::Seen).not()),
            SearchKey::Keyword(flag) => Node::Db(flag_leaf(flag)),
            SearchKey::Unkeyword(flag) => Node::Db(flag_leaf(flag).not()),
            SearchKey::From(value) => self.prefix(Field::From, SearchHeader::From, value),
            SearchKey::To(value) => self.prefix(Field::To, SearchHeader::To, value),
            SearchKey::Cc(value) => self.prefix(Field::Cc, SearchHeader::Cc, value),
            SearchKey::Bcc(value) => self.prefix(Field::Bcc, SearchHeader::Bcc, value),
            SearchKey::Subject(value) => self.prefix(Field::Subject, SearchHeader::Subject, value),
            SearchKey::Header(name, value) => match envelope_field(name) {
                // Identifiants rangés sans chevrons : le texte cherché perd les siens
                Some(
                    field @ (SearchHeader::MessageId
                    | SearchHeader::InReplyTo
                    | SearchHeader::References),
                ) => Node::Db(header_leaf(field, &strip_angle_brackets(value))),
                // Adresses rangées en noms et adresses séparés : un texte qui porte la mise en
                // forme du champ (chevrons, guillemets) est cherché dans le message lui-même
                Some(
                    header @ (SearchHeader::From
                    | SearchHeader::To
                    | SearchHeader::Cc
                    | SearchHeader::Bcc
                    | SearchHeader::Subject),
                ) if self.index.is_some() && !value.is_empty() => {
                    let field = match header {
                        SearchHeader::From => Field::From,
                        SearchHeader::To => Field::To,
                        SearchHeader::Cc => Field::Cc,
                        SearchHeader::Bcc => Field::Bcc,
                        _ => Field::Subject,
                    };
                    match self
                        .index
                        .and_then(|index| index.criterion(CriterionKind::Prefix(field), value))
                    {
                        Some(criterion) => self.content(ContentKey::Index(criterion)),
                        None if value.contains(['<', '>', '"']) => {
                            self.content(ContentKey::Header(name.clone(), value.clone()))
                        }
                        None => Node::Db(header_leaf(header, value)),
                    }
                }
                Some(
                    SearchHeader::From | SearchHeader::To | SearchHeader::Cc | SearchHeader::Bcc,
                ) if value.contains(['<', '>', '"']) => {
                    self.content(ContentKey::Header(name.clone(), value.clone()))
                }
                Some(field) => Node::Db(header_leaf(field, value)),
                None => {
                    let lower = name.to_ascii_lowercase();
                    self.text(
                        CriterionKind::Header(&lower),
                        value,
                        ContentKey::Header(name.clone(), value.clone()),
                    )
                }
            },
            SearchKey::Body(value) => {
                self.text(CriterionKind::Body, value, ContentKey::Body(value.clone()))
            }
            SearchKey::Text(value) => {
                self.text(CriterionKind::Text, value, ContentKey::Text(value.clone()))
            }
            SearchKey::Before(date) => leaf(SearchNode::ReceivedBefore {
                value: day_start(*date),
            }),
            SearchKey::Since(date) => leaf(SearchNode::ReceivedSince {
                value: day_start(*date),
            }),
            SearchKey::On(date) => Node::Db(Program::combine(
                vec![
                    Program::leaf(SearchNode::ReceivedSince {
                        value: day_start(*date),
                    }),
                    Program::leaf(SearchNode::ReceivedBefore {
                        value: next_day(*date),
                    }),
                ],
                true,
            )),
            SearchKey::SentBefore(date) => leaf(SearchNode::SentBefore {
                value: day_start(*date),
            }),
            SearchKey::SentSince(date) => leaf(SearchNode::SentSince {
                value: day_start(*date),
            }),
            SearchKey::SentOn(date) => Node::Db(Program::combine(
                vec![
                    Program::leaf(SearchNode::SentSince {
                        value: day_start(*date),
                    }),
                    Program::leaf(SearchNode::SentBefore {
                        value: next_day(*date),
                    }),
                ],
                true,
            )),
            SearchKey::Larger(size) => leaf(SearchNode::Larger {
                value: i64::try_from(*size).unwrap_or(i64::MAX),
            }),
            SearchKey::Smaller(size) => leaf(SearchNode::Smaller {
                value: i64::try_from(*size).unwrap_or(i64::MAX),
            }),
            // RFC 5032 : plus vieux (ou plus jeune) que n secondes
            SearchKey::Older(seconds) => leaf(SearchNode::ReceivedBefore {
                value: seconds_ago(self.now, *seconds),
            }),
            SearchKey::Younger(seconds) => leaf(SearchNode::ReceivedSince {
                value: seconds_ago(self.now, *seconds),
            }),
            SearchKey::SequenceSet(set) => Node::Db(uid_leaf(&self.view.uid_ranges(set, false))),
            SearchKey::Uid(set) => Node::Db(uid_leaf(&self.view.uid_ranges(set, true))),
            // Le numéro de modification d'un drapeau est celui du message (RFC 7162 §3.1.5)
            SearchKey::ModSeq { modseq, .. } => {
                self.modseq = true;
                leaf(SearchNode::Modseq {
                    value: i64::try_from(*modseq).unwrap_or(i64::MAX),
                })
            }
            SearchKey::EmailId(id) => leaf(SearchNode::EmailId {
                value: id.as_str().to_string(),
            }),
            SearchKey::ThreadId(id) => leaf(SearchNode::ThreadId {
                value: id.as_str().to_string(),
            }),
            SearchKey::And(keys) => merge(Node::And(
                keys.iter().map(|key| self.translate(key)).collect(),
            )),
            SearchKey::Or(first, second) => merge(Node::Or(vec![
                self.translate(first),
                self.translate(second),
            ])),
            SearchKey::Not(key) => merge(Node::Not(Box::new(self.translate(key)))),
        }
    }
}

/// Critères de l'index si tous les critères de texte en sont : la recherche passe par l'index ;
/// sinon `None` (lecture bornée du lot 8 pour toute la commande).
fn indexed(contents: &[ContentKey]) -> Option<Vec<Criterion>> {
    contents
        .iter()
        .map(|key| match key {
            ContentKey::Index(criterion) => Some(criterion.clone()),
            _ => None,
        })
        .collect()
}

/// Opérandes d'un programme qui finit par une conjonction (conjonctions imbriquées
/// déroulées) ; sinon le programme lui-même.
fn conjuncts(nodes: &[SearchNode]) -> Vec<&[SearchNode]> {
    let Some((SearchNode::And { count }, body)) = nodes.split_last() else {
        return vec![nodes];
    };
    // Début de chaque valeur de la pile
    let mut starts: Vec<usize> = Vec::new();
    for (position, node) in body.iter().enumerate() {
        match node {
            SearchNode::Not => {}
            SearchNode::And { count } | SearchNode::Or { count } => {
                let count = usize::try_from(*count).unwrap_or(usize::MAX);
                if count == 0 || count > starts.len() {
                    return vec![nodes];
                }
                let first = starts.len() - count;
                let start = starts[first];
                starts.truncate(first);
                starts.push(start);
            }
            _ => starts.push(position),
        }
    }
    if usize::try_from(*count).ok() != Some(starts.len()) {
        return vec![nodes];
    }
    let mut operands = Vec::with_capacity(starts.len());
    for (index, start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(body.len());
        operands.extend(conjuncts(&body[*start..end]));
    }
    operands
}

/// Bornes d'UID d'un programme : intersection des feuilles `uid` de sa conjonction de premier
/// niveau.
fn uid_bounds(program: &Program) -> Option<(u32, u32)> {
    conjuncts(&program.nodes)
        .into_iter()
        .filter_map(|operand| match operand {
            [SearchNode::Uid { ranges }] => {
                let min = ranges.iter().map(|range| range.min).min()?;
                let max = ranges.iter().map(|range| range.max).max()?;
                Some((
                    u32::try_from(min).unwrap_or(u32::MAX),
                    u32::try_from(max).unwrap_or(u32::MAX),
                ))
            }
            _ => None,
        })
        .reduce(|a, b| (a.0.max(b.0), a.1.min(b.1)))
}

/// Parcours de la base : messages parcourus et temps, pour les bornes de la recherche.
pub(super) struct Budget {
    pub(super) started: Instant,
    scanned: u64,
    content_read: u64,
}

impl Budget {
    pub(super) fn new() -> Self {
        Self {
            started: Instant::now(),
            scanned: 0,
            content_read: 0,
        }
    }
}

impl ImapSession {
    /// `SEARCH` / `UID SEARCH` (§13).
    pub(super) async fn search(&mut self, tag: &str, arguments: Arguments) -> Flow {
        let save = arguments.result_options.contains(&ResultOption::Save);
        let mut budget = Budget::new();
        // Délai absolu : couvre aussi chaque appel à la base en cours (parcours, lecture du
        // contenu, `MODSEQ`), qu'un contrôle entre deux pages ne peut pas interrompre
        let timeout = self.shared.config.search_timeout;
        let outcome =
            match tokio::time::timeout(timeout, self.search_uids(tag, &arguments, &mut budget))
                .await
            {
                Ok(outcome) => outcome,
                Err(_) => Err(Refusal::Limit(SEARCH_TOO_LONG)),
            };
        match outcome {
            Ok((found, modseq)) => {
                self.searched(&budget);
                self.search_respond(tag, &arguments, found, modseq);
                Flow::Continue
            }
            Err(refusal) => self.refuse_search(tag, refusal, save),
        }
    }

    /// Compte d'une recherche menée à son terme (messages parcourus, contenus lus).
    pub(super) fn searched(&self, budget: &Budget) {
        self.shared
            .metrics
            .searched(budget.scanned, budget.content_read);
    }

    /// Refus d'une recherche, d'un tri ou d'un calcul de fils : `NO [LIMIT]` d'une borne,
    /// erreur traduite, ou réponse déjà écrite ; `save` : le résultat gardé est vidé.
    pub(super) fn refuse_search(&mut self, tag: &str, refusal: Refusal, save: bool) -> Flow {
        // RFC 5182 §2.1 : une recherche `SAVE` en échec vide le résultat gardé
        if save {
            if let Some(view) = self.selected.as_mut() {
                view.save_search(RoaringBitmap::new());
            }
        }
        match refusal {
            Refusal::Limit(text) => {
                self.shared.metrics.search_limited();
                self.finish(tag, StatusResponse::no(text).with_code(ResponseCode::Limit));
                Flow::Continue
            }
            Refusal::Error(error) => {
                if error.code() == "MAIL_SEARCH_LIMIT" {
                    self.shared.metrics.search_limited();
                }
                self.finish_error(tag, &error, ErrorContext::Mailbox);
                Flow::Continue
            }
            Refusal::Flow(flow) => flow,
        }
    }

    /// UID trouvés (connus de la vue) et, pour un critère `MODSEQ`, le plus haut numéro de
    /// modification des messages trouvés.
    async fn search_uids(
        &mut self,
        tag: &str,
        arguments: &Arguments,
        budget: &mut Budget,
    ) -> Result<(RoaringBitmap, Option<u64>), Refusal> {
        let (found, modseq_wanted) = self.matching(tag, &arguments.criteria, budget).await?;
        // RFC 7162 §3.1.5 et 4731 : MODSEQ des seuls messages rendus (MIN, MAX seuls : ces deux)
        let options = &arguments.result_options;
        let wants = |option: ResultOption| options.contains(&option);
        let only_bounds = arguments.is_esearch
            && !wants(ResultOption::All)
            && !wants(ResultOption::Count)
            && (wants(ResultOption::Min) || wants(ResultOption::Max));
        let returned = if only_bounds {
            let mut bounds = RoaringBitmap::new();
            if wants(ResultOption::Min) {
                bounds.extend(found.min());
            }
            if wants(ResultOption::Max) {
                bounds.extend(found.max());
            }
            bounds
        } else {
            found.clone()
        };
        let modseq = self.modseq_of(tag, &returned, modseq_wanted).await?;
        Ok((found, modseq))
    }

    /// `MODSEQ` de la réponse (RFC 7162 §3.1.5) : plus haut numéro de modification des messages
    /// rendus, si un critère `MODSEQ` a été donné.
    pub(super) async fn modseq_of(
        &mut self,
        tag: &str,
        returned: &RoaringBitmap,
        wanted: bool,
    ) -> Result<Option<u64>, Refusal> {
        if !wanted || returned.is_empty() {
            return Ok(None);
        }
        let Some(mailbox) = self.selected.as_ref().map(|view| view.id.clone()) else {
            return Ok(None);
        };
        let store = self.user_store(tag).await.map_err(Refusal::Flow)?;
        Ok(Some(self.highest_modseq(&store, &mailbox, returned).await?))
    }

    /// UID qui satisfont les critères (connus de la vue), et vrai si un critère `MODSEQ` a été
    /// donné (`CONDSTORE` alors activé). Recherche commune à `SEARCH`, `SORT` et `THREAD`.
    pub(super) async fn matching(
        &mut self,
        tag: &str,
        criteria: &SearchKey,
        budget: &mut Budget,
    ) -> Result<(RoaringBitmap, bool), Refusal> {
        let Some(view) = &self.selected else {
            self.finish(tag, StatusResponse::bad("No mailbox selected."));
            return Err(Refusal::Flow(Flow::Continue));
        };
        let mailbox = view.id.clone();
        let search = self.shared.search.clone();
        let mut translator = Translator {
            view,
            now: OffsetDateTime::now_utc(),
            contents: Vec::new(),
            modseq: false,
            index: search.as_ref(),
        };
        let tree = translator.translate(criteria);
        let contents = std::mem::take(&mut translator.contents);
        let modseq_wanted = translator.modseq;
        let known = view.uids.clone();
        if modseq_wanted {
            self.enable_condstore();
        }
        let store = self.user_store(tag).await.map_err(Refusal::Flow)?;
        let mut found = if known.is_empty() {
            RoaringBitmap::new()
        } else if contents.is_empty() {
            let program = tree.program(None).unwrap_or_else(Program::none);
            self.scan(&store, &mailbox, &program, &known, budget)
                .await?
        } else if let (Some(index), Some(criteria)) = (search.as_ref(), indexed(&contents)) {
            self.search_with_index(index, &store, &mailbox, &tree, &criteria, &known, budget)
                .await?
        } else {
            self.search_with_contents(&store, &mailbox, &tree, &contents, &known, budget)
                .await?
        };
        found &= &known;
        Ok((found, modseq_wanted))
    }

    /// Critères de texte servis par l'index (décisions du CTO après 9a) : contrôle du titulaire
    /// une fois, ensembles lus sous la session système et gardés pour toutes les fenêtres,
    /// contenus pas encore indexés vérifiés par la lecture bornée.
    #[allow(clippy::too_many_arguments)]
    async fn search_with_index(
        &mut self,
        index: &SearchIndex,
        store: &MailStore,
        mailbox: &str,
        tree: &Node,
        criteria: &[Criterion],
        known: &RoaringBitmap,
        budget: &mut Budget,
    ) -> Result<RoaringBitmap, Refusal> {
        // Seul contrôle des droits, au nom de l'utilisateur, avant toute lecture de l'index
        let grant = MailboxGrant::check(store, mailbox).await?;
        let texts = index.resolve(&grant, criteria, known.max()).await?;
        let sets = TextSets::new(texts, known);
        let (result, maybe) = match tree.text_conjunction() {
            // Critères de texte seuls en conjonction : aucun parcours
            Some(ranks) => {
                let mut sure = known.clone();
                let mut upper = known.clone();
                for rank in ranks {
                    let found = sets.found.get(rank).cloned().unwrap_or_default();
                    upper &= &found | &sets.unindexed;
                    sure &= found;
                }
                let maybe = &upper - &sure;
                budget.scanned = budget.scanned.saturating_add(upper.len());
                (upper, maybe)
            }
            None => {
                self.scan_with_sets(store, mailbox, &tree.text_program(), known, &sets, budget)
                    .await?
            }
        };
        if maybe.is_empty() {
            return Ok(result);
        }
        // Contenus pas encore indexés : lus et découpés ici, arbre évalué exactement sur eux
        let keys: Vec<ContentKey> = criteria.iter().cloned().map(ContentKey::Index).collect();
        let limit = u64::from(self.shared.config.search_content_max_messages);
        if maybe.len() > limit {
            return Err(Refusal::Limit(
                "Index under construction, narrow the search or try again later.",
            ));
        }
        let matches = self
            .read_contents(store, mailbox, &maybe, &keys, budget)
            .await?;
        let exact = Box::pin(self.evaluate(store, mailbox, tree, &maybe, &matches, budget)).await?;
        Ok((&result - &maybe) | exact)
    }

    /// Parcours par fenêtres d'un programme à feuilles `text` : chaque appel reçoit la part
    /// des ensembles de sa fenêtre. Rend les UID trouvés et ceux qui ne le sont que peut-être.
    async fn scan_with_sets(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        program: &Program,
        known: &RoaringBitmap,
        sets: &TextSets,
        budget: &mut Budget,
    ) -> Result<(RoaringBitmap, RoaringBitmap), Refusal> {
        let mut found = RoaringBitmap::new();
        let mut maybe = RoaringBitmap::new();
        let (Some(low), Some(high)) = (known.min(), known.max()) else {
            return Ok((found, maybe));
        };
        let (low, high) = match uid_bounds(program) {
            Some((min, max)) => (low.max(min), high.min(max)),
            None => (low, high),
        };
        if low > high {
            return Ok((found, maybe));
        }
        if program.nodes.len() > MAX_PROGRAM_NODES || program.height > MAX_PROGRAM_HEIGHT {
            return Err(Refusal::Limit("Search criteria too complex."));
        }
        let max = u64::from(self.shared.config.search_max_messages);
        let window = (MAX_EVALUATIONS / program.weight().max(1)).clamp(MIN_WINDOW, MAX_WINDOW);
        let mut start = low;
        loop {
            if budget.started.elapsed() > self.shared.config.search_timeout {
                return Err(Refusal::Limit(SEARCH_TOO_LONG));
            }
            // Fenêtre : `window` UID connus au plus à partir de `start`
            let before = known.rank(start.saturating_sub(1));
            let rank = u32::try_from(before + window as u64 - 1).unwrap_or(u32::MAX);
            let end = known.select(rank).map_or(high, |uid| uid.min(high));
            let page = store
                .message_search(MessageSearchParams {
                    mailbox: mailbox.to_string(),
                    criteria: program.nodes.clone(),
                    uid_min: Some(i64::from(start)),
                    uid_max: Some(i64::from(end)),
                    limit: Some(i64::try_from(window).unwrap_or(i64::MAX)),
                    texts: Some(sets.window(start, end)),
                })
                .await
                .map_err(MailError::from)?;
            budget.scanned = budget
                .scanned
                .saturating_add(u64::try_from(page.scanned).unwrap_or(0));
            if budget.scanned > max {
                return Err(Refusal::Limit(
                    "Search covers too many messages, narrow it down.",
                ));
            }
            found.extend(page.uids.iter().filter_map(|uid| u32::try_from(*uid).ok()));
            maybe.extend(
                page.unindexed
                    .iter()
                    .filter_map(|uid| u32::try_from(*uid).ok()),
            );
            start = match page.next_uid {
                Some(next) => u32::try_from(next).unwrap_or(u32::MAX),
                None if end < high => end + 1,
                None => break,
            };
            if start > high {
                break;
            }
        }
        Ok((found, maybe))
    }

    /// Critères de texte : candidats par le programme relâché, texte lu dans les bornes, arbre
    /// évalué exactement sur les candidats.
    async fn search_with_contents(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        tree: &Node,
        contents: &[ContentKey],
        known: &RoaringBitmap,
        budget: &mut Budget,
    ) -> Result<RoaringBitmap, Refusal> {
        let relaxed = tree.program(Some(true)).unwrap_or_else(Program::all);
        let mut candidates = self.scan(store, mailbox, &relaxed, known, budget).await?;
        candidates &= known;
        if candidates.is_empty() {
            return Ok(candidates);
        }
        let limit = u64::from(self.shared.config.search_content_max_messages);
        if candidates.len() > limit {
            return Err(Refusal::Limit(
                "Text search is limited to small mailboxes or narrower criteria.",
            ));
        }
        let matches = self
            .read_contents(store, mailbox, &candidates, contents, budget)
            .await?;
        // Conjonction de premier niveau : ses opérandes sans texte sont satisfaits par tous les
        // candidats (programme relâché)
        let top_level = matches!(tree, Node::And(_));
        let mut found = RoaringBitmap::new();
        let children: Vec<&Node> = match tree {
            Node::And(children) => children.iter().collect(),
            other => vec![other],
        };
        let mut first = true;
        for child in children {
            let set = match child {
                Node::Db(_) if top_level => continue,
                _ => {
                    Box::pin(self.evaluate(store, mailbox, child, &candidates, &matches, budget))
                        .await?
                }
            };
            if first {
                found = set;
                first = false;
            } else {
                found &= set;
            }
        }
        if first {
            found = candidates;
        }
        Ok(found)
    }

    /// Valeur exacte d'un nœud parmi les candidats.
    async fn evaluate(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        node: &Node,
        candidates: &RoaringBitmap,
        matches: &[RoaringBitmap],
        budget: &mut Budget,
    ) -> Result<RoaringBitmap, Refusal> {
        Ok(match node {
            Node::Content(index) => matches.get(*index).cloned().unwrap_or_default(),
            Node::Db(program) => {
                // Programme restreint aux candidats (fenêtres bornées par leurs UID)
                let restricted = Program::combine(
                    vec![program.clone(), uid_leaf(&bitmap_ranges(candidates))],
                    true,
                );
                let mut set = self
                    .scan(store, mailbox, &restricted, candidates, budget)
                    .await?;
                set &= candidates;
                set
            }
            Node::And(children) => {
                let mut set = candidates.clone();
                for child in children {
                    set &=
                        Box::pin(self.evaluate(store, mailbox, child, candidates, matches, budget))
                            .await?;
                }
                set
            }
            Node::Or(children) => {
                let mut set = RoaringBitmap::new();
                for child in children {
                    set |=
                        Box::pin(self.evaluate(store, mailbox, child, candidates, matches, budget))
                            .await?;
                }
                set
            }
            Node::Not(child) => {
                candidates
                    - Box::pin(self.evaluate(store, mailbox, child, candidates, matches, budget))
                        .await?
            }
        })
    }

    /// Parcours du dossier par `fn::mail_message_search`, fenêtre par fenêtre, borné à l'UID le
    /// plus haut connu de la vue (et aux feuilles `uid` de premier niveau).
    async fn scan(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        program: &Program,
        known: &RoaringBitmap,
        budget: &mut Budget,
    ) -> Result<RoaringBitmap, Refusal> {
        let mut found = RoaringBitmap::new();
        let (Some(low), Some(high)) = (known.min(), known.max()) else {
            return Ok(found);
        };
        let (low, high) = match uid_bounds(program) {
            Some((min, max)) => (low.max(min), high.min(max)),
            None => (low, high),
        };
        if low > high {
            return Ok(found);
        }
        if program.nodes.len() > MAX_PROGRAM_NODES || program.height > MAX_PROGRAM_HEIGHT {
            return Err(Refusal::Limit("Search criteria too complex."));
        }
        let max = u64::from(self.shared.config.search_max_messages);
        let window = (MAX_EVALUATIONS / program.weight().max(1)).clamp(MIN_WINDOW, MAX_WINDOW);
        let mut next = Some(i64::from(low));
        while let Some(uid_min) = next {
            if budget.started.elapsed() > self.shared.config.search_timeout {
                return Err(Refusal::Limit(SEARCH_TOO_LONG));
            }
            let page = store
                .message_search(MessageSearchParams {
                    mailbox: mailbox.to_string(),
                    criteria: program.nodes.clone(),
                    uid_min: Some(uid_min),
                    uid_max: Some(i64::from(high)),
                    limit: Some(i64::try_from(window).unwrap_or(i64::MAX)),
                    texts: None,
                })
                .await
                .map_err(MailError::from)?;
            budget.scanned = budget
                .scanned
                .saturating_add(u64::try_from(page.scanned).unwrap_or(0));
            if budget.scanned > max {
                return Err(Refusal::Limit(
                    "Search covers too many messages, narrow it down.",
                ));
            }
            found.extend(page.uids.iter().filter_map(|uid| u32::try_from(*uid).ok()));
            next = page.next_uid;
        }
        Ok(found)
    }

    /// Lit le texte des candidats (tailles contrôlées d'abord) ; rend, par critère de texte,
    /// les UID qui le satisfont.
    async fn read_contents(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        candidates: &RoaringBitmap,
        contents: &[ContentKey],
        budget: &mut Budget,
    ) -> Result<Vec<RoaringBitmap>, Refusal> {
        let uids: Vec<u32> = candidates.iter().collect();
        let mut messages = Vec::with_capacity(uids.len());
        for chunk in uids.chunks(LIST_UIDS) {
            let page = store
                .message_list(MessageListParams {
                    mailbox: mailbox.to_string(),
                    uids: Some(chunk.iter().map(|uid| i64::from(*uid)).collect()),
                    limit: Some(i64::try_from(chunk.len()).unwrap_or(i64::MAX)),
                    fields: Some("summary".to_string()),
                    ..MessageListParams::default()
                })
                .await
                .map_err(MailError::from)?;
            messages.extend(page.items.into_iter().filter_map(|message| {
                let uid = u32::try_from(message.uid).ok()?;
                let size = u64::try_from(message.size).unwrap_or(0);
                Some((uid, lyxal_surreal::ToSql::to_sql(&message.id), size))
            }));
        }
        let total: u64 = messages.iter().map(|(_, _, size)| *size).sum();
        if total > self.shared.config.search_content_max_bytes {
            return Err(Refusal::Limit(
                "Text search is limited to small mailboxes or narrower criteria.",
            ));
        }
        let needles: Vec<ContentKey> = contents
            .iter()
            .map(|key| match key {
                ContentKey::Body(value) => ContentKey::Body(normalize_needle(value)),
                ContentKey::Text(value) => ContentKey::Text(normalize_needle(value)),
                ContentKey::Header(field, value) => {
                    ContentKey::Header(field.clone(), normalize_needle(value))
                }
                ContentKey::Index(criterion) => ContentKey::Index(criterion.clone()),
            })
            .collect();
        let wants_terms = needles
            .iter()
            .any(|key| matches!(key, ContentKey::Index(_)));
        let limits = self
            .shared
            .search
            .as_ref()
            .map_or_else(TextLimits::default, |index| index.settings().limits);
        let mut matches = vec![RoaringBitmap::new(); needles.len()];
        let budget_memory = &self.shared.budget;
        let mut memory = budget_memory.reservation(MemoryClass::Read, budget_memory.limit());
        for (uid, id, size) in messages {
            if budget.started.elapsed() > self.shared.config.search_timeout {
                return Err(Refusal::Limit(SEARCH_TOO_LONG));
            }
            if size == 0 {
                continue;
            }
            if memory.try_reserve_within_limit(size).is_err() {
                return Err(Refusal::Limit("Server memory exhausted, try again later."));
            }
            let raw = match self
                .shared
                .content
                .read(store, &id, Some(ByteRange::FromTo(0, size - 1)))
                .await
            {
                Ok(raw) => raw,
                // Message effacé entre-temps : il ne satisfait plus rien
                Err(error) if error.code() == "MAIL_MESSAGE_NOT_FOUND" => {
                    memory.shrink_to(0);
                    continue;
                }
                Err(error) => return Err(Refusal::Error(error)),
            };
            budget.content_read += 1;
            let raw = Bytes::from(raw);
            // Pièces jointes comprises : hors de la boucle asynchrone, comme l'indexation
            let terms = if wants_terms {
                crate::search::message_terms(raw.clone(), limits).await
            } else {
                None
            };
            if let Some(message) = SearchableMessage::parse(&raw) {
                for (needle, set) in needles.iter().zip(matches.iter_mut()) {
                    let hit = match needle {
                        ContentKey::Body(value) => message.body_contains(value),
                        ContentKey::Text(value) => message.text_contains(value),
                        ContentKey::Header(field, value) => message.header_contains(field, value),
                        ContentKey::Index(criterion) => {
                            terms.as_ref().is_some_and(|terms| terms.matches(criterion))
                        }
                    };
                    if hit {
                        set.insert(uid);
                    }
                }
            }
            drop(raw);
            memory.shrink_to(0);
        }
        Ok(matches)
    }

    /// Plus haut numéro de modification des messages trouvés (`MODSEQ` de la réponse).
    async fn highest_modseq(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        found: &RoaringBitmap,
    ) -> Result<u64, Refusal> {
        let mut highest = 0i64;
        let uids: Vec<u32> = found.iter().collect();
        for chunk in uids.chunks(LIST_UIDS) {
            let page = store
                .message_list_flags(MessageListParams {
                    mailbox: mailbox.to_string(),
                    uids: Some(chunk.iter().map(|uid| i64::from(*uid)).collect()),
                    limit: Some(i64::try_from(chunk.len()).unwrap_or(i64::MAX)),
                    fields: Some("flags".to_string()),
                    ..MessageListParams::default()
                })
                .await
                .map_err(MailError::from)?;
            highest = page
                .items
                .iter()
                .map(|row| row.modseq)
                .fold(highest, i64::max);
        }
        Ok(u64::try_from(highest).unwrap_or(0))
    }

    /// Réponse `SEARCH` ou `ESEARCH`, résultat gardé (`SAVE`), réponse étiquetée.
    fn search_respond(
        &mut self,
        tag: &str,
        arguments: &Arguments,
        found: RoaringBitmap,
        modseq: Option<u64>,
    ) {
        let options = &arguments.result_options;
        let wants = |option: ResultOption| options.contains(&option);
        let Some(view) = self.selected.as_mut() else {
            self.finish(tag, StatusResponse::bad("No mailbox selected."));
            return;
        };
        let ids: Vec<u32> = if arguments.is_uid {
            found.iter().collect()
        } else {
            found
                .iter()
                .filter_map(|uid| view.sequence_of(uid))
                .collect()
        };
        let (min, max) = (ids.first().copied(), ids.last().copied());
        if wants(ResultOption::Save) {
            // RFC 5182 §2.4 : avec MIN ou MAX seuls, seuls ces messages sont gardés
            let only_bounds = !wants(ResultOption::All)
                && !wants(ResultOption::Count)
                && (wants(ResultOption::Min) || wants(ResultOption::Max));
            let saved = if only_bounds {
                let mut saved = RoaringBitmap::new();
                if wants(ResultOption::Min) {
                    saved.extend(found.min());
                }
                if wants(ResultOption::Max) {
                    saved.extend(found.max());
                }
                saved
            } else {
                found.clone()
            };
            view.save_search(saved);
        }
        let response = if !arguments.is_esearch {
            Some(SearchResponse {
                is_uid: arguments.is_uid,
                is_esearch: false,
                ids,
                min: None,
                max: None,
                count: None,
                highest_modseq: modseq,
            })
        } else if options.len() == 1 && wants(ResultOption::Save) {
            // RFC 5182 §2.4 : `RETURN (SAVE)` seul ne rend aucune réponse ESEARCH
            None
        } else {
            let all = options.is_empty() || wants(ResultOption::All);
            Some(SearchResponse {
                is_uid: arguments.is_uid,
                is_esearch: true,
                min: wants(ResultOption::Min).then_some(min).flatten(),
                max: wants(ResultOption::Max).then_some(max).flatten(),
                count: wants(ResultOption::Count)
                    .then(|| u32::try_from(ids.len()).unwrap_or(u32::MAX)),
                ids: if all { ids } else { Vec::new() },
                highest_modseq: modseq,
            })
        };
        if let Some(response) = response {
            response.serialize_into(&mut self.io.out, tag);
        }
        // Effacements annoncés seulement après une commande UID (RFC 9051 §7.5.1)
        self.write_updates(arguments.is_uid);
        self.finish(
            tag,
            StatusResponse::completed(Command::Search(arguments.is_uid)),
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::imap::selected::SelectedMailbox;
    use lyxal_mail_proto::imap::parse_sequence_set;
    use lyxal_mail_proto::imap::parser::{ParseContext, ParsedCommand};
    use lyxal_mail_proto::imap::{Received, Receiver};

    fn view(uids: &[u32]) -> SelectedMailbox {
        SelectedMailbox::new(
            "mail_mailbox:b".into(),
            None,
            false,
            7,
            uids.iter().copied().collect(),
            10,
        )
    }

    fn criteria(text: &str) -> SearchKey {
        let mut receiver = Receiver::new(&lyxal_mail_proto::imap::ImapLimits::default());
        let line = format!("a SEARCH {text}\r\n");
        let ingested = receiver.ingest(line.as_bytes());
        let Some(Ok(Received::Request(request))) = ingested.item else {
            panic!("commande illisible");
        };
        match request.parse(ParseContext::default()) {
            Ok((_, ParsedCommand::Search(arguments))) => arguments.criteria,
            _ => panic!("recherche illisible"),
        }
    }

    fn translate(view: &SelectedMailbox, text: &str) -> (Node, Vec<ContentKey>) {
        let mut translator = Translator {
            view,
            now: OffsetDateTime::UNIX_EPOCH + TimeDuration::days(20_000),
            contents: Vec::new(),
            modseq: false,
            index: None,
        };
        let node = translator.translate(&criteria(text));
        (node, translator.contents)
    }

    #[test]
    fn metadata_criteria_become_one_postfix_program() {
        let view = view(&[3, 5, 9, 10]);
        let (node, contents) = translate(&view, "UNSEEN FROM \"x\" 2:3");
        assert!(contents.is_empty());
        let Node::Db(program) = node else {
            panic!("programme attendu");
        };
        assert_eq!(
            program.nodes,
            vec![
                SearchNode::Flag {
                    name: SystemFlag::Seen
                },
                SearchNode::Not,
                SearchNode::Header {
                    field: SearchHeader::From,
                    value: "x".into()
                },
                SearchNode::Uid {
                    ranges: vec![UidRange { min: 5, max: 9 }]
                },
                SearchNode::And { count: 3 },
            ]
        );
        assert_eq!(uid_bounds(&program), Some((5, 9)));
        let (node, _) = translate(&view, "OR SEEN KEYWORD $Label1");
        let Node::Db(program) = node else {
            panic!("programme attendu");
        };
        assert_eq!(
            program.nodes[1],
            SearchNode::Keyword {
                value: "$label1".into()
            }
        );
        assert_eq!(uid_bounds(&program), None);
    }

    #[test]
    fn header_criteria_keep_their_meaning_against_stored_values() {
        let view = view(&[1, 2]);
        // Identifiant : chevrons retirés, comme dans la fiche
        let (node, contents) = translate(&view, "HEADER Message-ID \"<devis@ailleurs.test>\"");
        assert!(contents.is_empty());
        let Node::Db(program) = node else {
            panic!("programme attendu");
        };
        assert_eq!(
            program.nodes,
            vec![SearchNode::Header {
                field: SearchHeader::MessageId,
                value: "devis@ailleurs.test".into()
            }]
        );
        // Adresse mise en forme : cherchée dans le message
        let (node, contents) = translate(&view, "HEADER From \"Jean <jean@\"");
        assert!(node.has_content());
        assert_eq!(
            contents,
            vec![ContentKey::Header("From".into(), "Jean <jean@".into())]
        );
        // Adresse seule : en base
        let (_, contents) = translate(&view, "HEADER From \"jean@\"");
        assert!(contents.is_empty());
    }

    #[test]
    fn text_criteria_are_relaxed_by_the_parity_of_not() {
        let view = view(&[1, 2]);
        let (node, contents) = translate(&view, "SEEN NOT BODY \"facture\" HEADER X-Ticket \"7\"");
        assert_eq!(
            contents,
            vec![
                ContentKey::Body("facture".into()),
                ContentKey::Header("X-Ticket".into(), "7".into())
            ]
        );
        assert!(node.has_content());
        let relaxed = node.program(Some(true)).expect("programme");
        // NOT BODY → NOT (faux) ; HEADER → vrai
        assert_eq!(
            relaxed.nodes,
            vec![
                SearchNode::Flag {
                    name: SystemFlag::Seen
                },
                SearchNode::All,
                SearchNode::Not,
                SearchNode::Not,
                SearchNode::All,
                SearchNode::And { count: 3 },
            ]
        );
        assert!(node.program(None).is_none());
        let (node, contents) = translate(&view, "HEADER Subject \"x\" HEADER message-id \"y\"");
        assert!(contents.is_empty());
        assert!(matches!(node, Node::Db(_)));
    }

    #[test]
    fn dates_and_ages_follow_rfc_9051_and_5032() {
        let view = view(&[1]);
        let (node, _) = translate(&view, "ON 1-Feb-2026 YOUNGER 60");
        let Node::Db(program) = node else {
            panic!("programme attendu");
        };
        let day = |text: &str| {
            MailDatetime::from_timestamp(
                OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339)
                    .expect("date")
                    .unix_timestamp(),
                0,
            )
            .expect("date")
        };
        assert_eq!(
            program.nodes[..3],
            [
                SearchNode::ReceivedSince {
                    value: day("2026-02-01T00:00:00Z")
                },
                SearchNode::ReceivedBefore {
                    value: day("2026-02-02T00:00:00Z")
                },
                SearchNode::And { count: 2 },
            ]
        );
        assert!(matches!(program.nodes[3], SearchNode::ReceivedSince { .. }));
    }

    #[test]
    fn wide_conjunctions_stay_within_the_stack_of_the_database() {
        let leaves: Vec<Program> = (0..200)
            .map(|n| Program::leaf(SearchNode::Larger { value: n }))
            .collect();
        let program = Program::combine(leaves, true);
        assert!(program.height <= COMBINE_CHUNK + 1, "{}", program.height);
        assert_eq!(
            program.nodes.len(),
            200 + 200_usize.div_ceil(COMBINE_CHUNK) - 1 + 1
        );
        let ranges: Vec<(u32, u32)> = (0..2_500).map(|n| (n * 3 + 1, n * 3 + 1)).collect();
        let program = uid_leaf(&ranges);
        assert_eq!(program.weight(), 3 + 2_500 + 1);
        assert_eq!(uid_leaf(&[]).nodes, Program::none().nodes);
        let set = parse_sequence_set(b"1:*").expect("ensemble");
        assert_eq!(view(&[]).uid_ranges(&set, false), Vec::new());
    }
}
