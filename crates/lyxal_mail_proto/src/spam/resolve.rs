/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `spam-filter/src/modules/expression.rs` et `modules/dnsbl.rs`, et de `IpResolver`
// (`common/src/config/mailstore/spamfilter.rs`) (commit 3adead9, option AGPL de la double
// licence). Variables du pays et de l'ASN retirées ; `key_exists` lu dans les listes embarquées
// (décision J25) ; requêtes DNS des listes **différées** en questions remises à l'appelant, sans
// cache ni résolveur (décision J27) ; interrogation des listes plafonnée par sorte comme Stalwart.

use super::{
    analysis::url::UrlParts,
    context::{
        ContextToken, Element, Input, Location, Recipient, SpamContext, SpamOutput, TextPart,
    },
    expr::{ResolveVariable, SpamVariable, Variable},
    tokens::TokenType,
    RuleSet,
};
use ahash::{AHashMap, AHashSet};
use bumpalo::{collections::String as BumpString, Bump};
use mail_parser::{DateTime, Header, HeaderValue};
use std::{
    fmt::Write,
    net::{IpAddr, Ipv4Addr},
};

/// Nombre de questions au plus par analyse.
pub const MAX_QUESTIONS: usize = 512;

/// Sorte d'enregistrement d'une question d'existence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordKind {
    /// Adresse (`A` ou `AAAA`).
    Address,
    /// Échangeur de courrier (`MX`).
    Mx,
}

/// Question DNS posée par l'analyse ; l'appelant y répond (temps 2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Question {
    /// Le nom a-t-il au moins un enregistrement de cette sorte ?
    Exists {
        /// Nom interrogé.
        name: String,
        /// Sorte d'enregistrement.
        kind: RecordKind,
    },
    /// Adresses `A` d'un nom d'une liste DNS (DNSBL).
    Dnsbl {
        /// Identifiant de la liste au jeu de règles (`STWT_RBL_SPAMHAUS_IP`…).
        list: String,
        /// Nom interrogé (zone comprise).
        name: String,
    },
}

/// Réponse de l'appelant à une [`Question`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Réponse à [`Question::Exists`].
    Exists(bool),
    /// Réponse à [`Question::Dnsbl`] : adresses rendues (vide : nom absent de la liste).
    Addresses(Vec<Ipv4Addr>),
    /// Aucune réponse dans le délai, ou erreur : aucune étiquette.
    Unknown,
}

#[derive(Debug)]
pub(crate) enum Deferred {
    /// Étiquette posée quand le nom n'a ni adresse ni `MX`.
    NoRecord {
        address: usize,
        mx: usize,
        tag: &'static str,
    },
    /// Étiquette posée quand le nom a une adresse.
    Exists { address: usize, tag: &'static str },
    /// Liste DNS : étiquettes calculées sur les adresses rendues.
    Dnsbl {
        question: usize,
        list: usize,
        location: Location,
    },
}

/// Questions et décisions en attente des réponses.
#[derive(Debug, Default)]
pub(crate) struct Pending {
    pub(crate) questions: Vec<Question>,
    index: AHashMap<Question, usize>,
    pub(crate) deferred: Vec<Deferred>,
    checks: [usize; 4],
}

impl Pending {
    fn ask(&mut self, question: Question) -> Option<usize> {
        if let Some(idx) = self.index.get(&question) {
            return Some(*idx);
        }
        if self.questions.len() >= MAX_QUESTIONS {
            return None;
        }
        let idx = self.questions.len();
        self.index.insert(question.clone(), idx);
        self.questions.push(question);
        Some(idx)
    }

    /// Étiquette `tag` si `name` n'a ni adresse ni `MX`.
    pub(crate) fn no_record(&mut self, name: &str, tag: &'static str) {
        let address = self.ask(Question::Exists {
            name: name.to_string(),
            kind: RecordKind::Address,
        });
        let mx = self.ask(Question::Exists {
            name: name.to_string(),
            kind: RecordKind::Mx,
        });
        if let (Some(address), Some(mx)) = (address, mx) {
            self.deferred.push(Deferred::NoRecord { address, mx, tag });
        }
    }

    /// Étiquette `tag` si `name` a une adresse.
    pub(crate) fn exists(&mut self, name: &str, tag: &'static str) {
        if let Some(address) = self.ask(Question::Exists {
            name: name.to_string(),
            kind: RecordKind::Address,
        }) {
            self.deferred.push(Deferred::Exists { address, tag });
        }
    }
}

fn scope_slot(scope: Element) -> Option<usize> {
    match scope {
        Element::Email => Some(0),
        Element::Ip => Some(1),
        Element::Url => Some(2),
        Element::Domain => Some(3),
        Element::Header | Element::Body | Element::Any => None,
    }
}

/// Pose les questions des listes DNS activées de la sorte `scope` pour un élément.
pub(crate) fn check_dnsbl(
    ctx: &mut SpamContext<'_>,
    resolver: &impl ResolveVariable,
    scope: Element,
    location: Location,
) {
    if ctx.input.local_route {
        return;
    }
    let Some(slot) = scope_slot(scope) else {
        return;
    };
    let max_checks = ctx.rules.dnsbl_max_checks;
    let mut arena = Bump::new();
    for (list_idx, dnsbl) in ctx.rules.dnsbl.iter().enumerate() {
        if !dnsbl.enabled || dnsbl.scope != scope {
            continue;
        }
        if ctx
            .pending
            .checks
            .get(slot)
            .is_none_or(|n| *n >= max_checks)
        {
            break;
        }
        arena.reset();
        let spam_resolver = SpamResolver::new(
            &ctx.input,
            &ctx.output,
            &ctx.result.tags,
            ctx.rules,
            resolver,
            location,
        );
        let zone = match dnsbl.zone.eval(&spam_resolver, &arena) {
            Variable::String(zone) if !zone.is_empty() => zone.trim_end_matches('.').to_string(),
            _ => continue,
        };
        let question = Question::Dnsbl {
            list: dnsbl.id.clone(),
            name: zone,
        };
        let is_new = !ctx.pending.index.contains_key(&question);
        if let Some(question) = ctx.pending.ask(question) {
            if is_new {
                if let Some(n) = ctx.pending.checks.get_mut(slot) {
                    *n += 1;
                }
            }
            ctx.pending.deferred.push(Deferred::Dnsbl {
                question,
                list: list_idx,
                location,
            });
        }
    }
}

/// Applique les réponses aux questions en attente.
pub(crate) fn apply_answers(ctx: &mut SpamContext<'_>, answers: &[Answer]) -> Vec<String> {
    let mut refused = Vec::new();
    let deferred = std::mem::take(&mut ctx.pending.deferred);
    let mut arena = Bump::new();
    for item in &deferred {
        match item {
            Deferred::NoRecord { address, mx, tag } => {
                if matches!(answers.get(*address), Some(Answer::Exists(false)))
                    && matches!(answers.get(*mx), Some(Answer::Exists(false)))
                {
                    ctx.result.add_tag(*tag);
                }
            }
            Deferred::Exists { address, tag } => {
                if matches!(answers.get(*address), Some(Answer::Exists(true))) {
                    ctx.result.add_tag(*tag);
                }
            }
            Deferred::Dnsbl {
                question,
                list,
                location,
            } => {
                let (Some(Answer::Addresses(codes)), Some(dnsbl)) =
                    (answers.get(*question), ctx.rules.dnsbl.get(*list))
                else {
                    continue;
                };
                for code in codes {
                    // Réponse hors de 127.0.0.0/8 : zone détournée ou refus de l'opérateur
                    // (plan §4.10) ; aucune étiquette, zone signalée à l'appelant.
                    if code.octets()[0] != 127 {
                        if !refused.contains(&dnsbl.id) {
                            refused.push(dnsbl.id.clone());
                        }
                        continue;
                    }
                    arena.reset();
                    let ip = IpResolver::new(IpAddr::V4(*code));
                    let tag = {
                        let spam_resolver = SpamResolver::new(
                            &ctx.input,
                            &ctx.output,
                            &ctx.result.tags,
                            ctx.rules,
                            &ip,
                            *location,
                        );
                        match dnsbl.tag.eval(&spam_resolver, &arena) {
                            Variable::String(tag)
                                if !tag.is_empty() && !ctx.result.tags.contains(tag) =>
                            {
                                Some(tag.to_string())
                            }
                            _ => None,
                        }
                    };
                    if let Some(tag) = tag {
                        ctx.result.add_tag(tag);
                    }
                }
            }
        }
    }
    refused
}

/// Variables du score lues par une règle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ScoreVariables {
    pub(crate) score: f32,
    pub(crate) probability: f32,
    pub(crate) threshold: f32,
}

pub(crate) const NO_PROBABILITY: f32 = -1.0;

impl Default for ScoreVariables {
    fn default() -> Self {
        ScoreVariables {
            score: 0.0,
            probability: NO_PROBABILITY,
            threshold: 0.0,
        }
    }
}

const RFC3339_LEN: usize = 25;
const IP_TEXT_MAX_LEN: usize = 39;

/// Résolveur des règles : message, entrée, étiquettes et élément courant.
pub(crate) struct SpamResolver<'x, T: ResolveVariable> {
    pub(crate) input: &'x Input<'x>,
    pub(crate) output: &'x SpamOutput<'x>,
    pub(crate) tags: &'x AHashSet<String>,
    pub(crate) rules: &'x RuleSet,
    pub(crate) item: &'x T,
    pub(crate) location: Location,
    pub(crate) scores: ScoreVariables,
}

pub(crate) struct EmailHeader<'h> {
    pub(crate) header: Header<'h>,
    pub(crate) name: &'h str,
    pub(crate) name_lower: &'h str,
}

pub(crate) struct StringResolver<'x>(pub(crate) &'x str);

#[derive(Clone, Copy)]
enum RecipientPart {
    Address,
    Name,
    Local,
    Domain,
}

impl<'x, T: ResolveVariable> SpamResolver<'x, T> {
    pub(crate) fn new(
        input: &'x Input<'x>,
        output: &'x SpamOutput<'x>,
        tags: &'x AHashSet<String>,
        rules: &'x RuleSet,
        item: &'x T,
        location: Location,
    ) -> Self {
        Self {
            input,
            output,
            tags,
            rules,
            item,
            location,
            scores: ScoreVariables::default(),
        }
    }

    fn list<'a>(&'a self, variable: SpamVariable, arena: &'a Bump) -> &'a [Variable<'a>] {
        let output = self.output;
        match variable {
            SpamVariable::To => recipients(arena, &output.recipients_to, RecipientPart::Address),
            SpamVariable::ToName => recipients(arena, &output.recipients_to, RecipientPart::Name),
            SpamVariable::ToLocal => recipients(arena, &output.recipients_to, RecipientPart::Local),
            SpamVariable::ToDomain => {
                recipients(arena, &output.recipients_to, RecipientPart::Domain)
            }
            SpamVariable::Cc => recipients(arena, &output.recipients_cc, RecipientPart::Address),
            SpamVariable::CcName => recipients(arena, &output.recipients_cc, RecipientPart::Name),
            SpamVariable::CcLocal => recipients(arena, &output.recipients_cc, RecipientPart::Local),
            SpamVariable::CcDomain => {
                recipients(arena, &output.recipients_cc, RecipientPart::Domain)
            }
            SpamVariable::Bcc => recipients(arena, &output.recipients_bcc, RecipientPart::Address),
            SpamVariable::BccName => recipients(arena, &output.recipients_bcc, RecipientPart::Name),
            SpamVariable::BccLocal => {
                recipients(arena, &output.recipients_bcc, RecipientPart::Local)
            }
            SpamVariable::BccDomain => {
                recipients(arena, &output.recipients_bcc, RecipientPart::Domain)
            }
            SpamVariable::EnvTo => strs(
                arena,
                output.env_to_orig_addr.iter().map(|e| e.address.as_str()),
            ),
            SpamVariable::SubjectWords => words(arena, &output.subject_tokens),
            SpamVariable::BodyWords => self
                .input
                .message
                .html_body()
                .next()
                .and_then(|part| output.text_parts.get(part.id() as usize))
                .map(|part| match part {
                    TextPart::Plain { tokens, .. } | TextPart::Html { tokens, .. } => {
                        words(arena, tokens)
                    }
                    TextPart::None => &[],
                })
                .unwrap_or_default(),
            _ => &[],
        }
    }

    fn text_body(&self) -> &'x str {
        self.input
            .first_body_part()
            .and_then(|idx| self.output.text_parts.get(idx as usize))
            .and_then(|part| match part {
                TextPart::Plain { text_body, .. } => Some(*text_body),
                TextPart::Html { text_body, .. } => Some(*text_body),
                TextPart::None => None,
            })
            .unwrap_or_default()
    }
}

impl<T: ResolveVariable> ResolveVariable for SpamResolver<'_, T> {
    fn resolve_variable<'a>(&'a self, variable: SpamVariable, arena: &'a Bump) -> Variable<'a> {
        let (input, output) = (self.input, self.output);
        match variable {
            SpamVariable::RemoteIp => {
                let mut ip = BumpString::with_capacity_in(IP_TEXT_MAX_LEN, arena);
                let _ = write!(ip, "{}", input.remote_ip);
                Variable::String(ip.into_bump_str())
            }
            SpamVariable::RemoteIpPtr => output.iprev_ptr.as_deref().unwrap_or_default().into(),
            SpamVariable::HeloDomain => output.ehlo_host.fqdn.as_str().into(),
            SpamVariable::AuthenticatedAs => input.authenticated_as.unwrap_or_default().into(),
            SpamVariable::IsTls => input.is_tls.into(),
            SpamVariable::EnvFrom => output.env_from_addr.address.as_str().into(),
            SpamVariable::EnvFromLocal => output.env_from_addr.local_part.as_str().into(),
            SpamVariable::EnvFromDomain => output.env_from_addr.domain_part.fqdn.as_str().into(),
            SpamVariable::From => output.from.email.address.as_str().into(),
            SpamVariable::FromName => output.from.name.as_deref().unwrap_or_default().into(),
            SpamVariable::FromLocal => output.from.email.local_part.as_str().into(),
            SpamVariable::FromDomain => output.from.email.domain_part.fqdn.as_str().into(),
            SpamVariable::ReplyTo => output
                .reply_to
                .as_ref()
                .map(|r| r.email.address.as_str())
                .unwrap_or_default()
                .into(),
            SpamVariable::ReplyToName => output
                .reply_to
                .as_ref()
                .and_then(|r| r.name.as_deref())
                .unwrap_or_default()
                .into(),
            SpamVariable::ReplyToLocal => output
                .reply_to
                .as_ref()
                .map(|r| r.email.local_part.as_str())
                .unwrap_or_default()
                .into(),
            SpamVariable::ReplyToDomain => output
                .reply_to
                .as_ref()
                .map(|r| r.email.domain_part.fqdn.as_str())
                .unwrap_or_default()
                .into(),
            SpamVariable::EnvTo
            | SpamVariable::To
            | SpamVariable::ToName
            | SpamVariable::ToLocal
            | SpamVariable::ToDomain
            | SpamVariable::Cc
            | SpamVariable::CcName
            | SpamVariable::CcLocal
            | SpamVariable::CcDomain
            | SpamVariable::Bcc
            | SpamVariable::BccName
            | SpamVariable::BccLocal
            | SpamVariable::BccDomain
            | SpamVariable::SubjectWords
            | SpamVariable::BodyWords => Variable::Array(self.list(variable, arena)),
            SpamVariable::Body | SpamVariable::BodyText => self.text_body().into(),
            SpamVariable::BodyHtml => input
                .message
                .html_body()
                .next()
                .and_then(|part| output.text_parts.get(part.id() as usize))
                .map(|part| {
                    if let TextPart::Html { text_body, .. } = part {
                        *text_body
                    } else {
                        ""
                    }
                })
                .unwrap_or_default()
                .into(),
            SpamVariable::BodyRaw => utf8_lossy(input.message.raw(), arena).into(),
            SpamVariable::Subject => output.subject_lc.as_str().into(),
            SpamVariable::SubjectThread => output.subject_thread_lc.as_str().into(),
            SpamVariable::Location => self.location.as_str().into(),
            SpamVariable::SpamScore => Variable::Float(f64::from(self.scores.score)),
            SpamVariable::SpamProbability => Variable::Float(f64::from(self.scores.probability)),
            SpamVariable::SpamThreshold => Variable::Float(f64::from(self.scores.threshold)),
            variable => self.item.resolve_variable(variable, arena),
        }
    }

    fn resolve_global<'a>(&'a self, name: &str, _: &'a Bump) -> Variable<'a> {
        Variable::Integer(self.tags.contains(name).into())
    }

    fn key_exists(&self, list: &str, key: &str) -> bool {
        self.rules.lists.key_exists(list, key)
    }
}

impl ResolveVariable for EmailHeader<'_> {
    fn resolve_variable<'a>(&'a self, variable: SpamVariable, arena: &'a Bump) -> Variable<'a> {
        match variable {
            SpamVariable::Name => self.name.into(),
            SpamVariable::NameLower => self.name_lower.into(),
            SpamVariable::Value | SpamVariable::ValueLower | SpamVariable::Attributes => {
                header_value(self.header, variable, arena)
            }
            SpamVariable::Raw => utf8_lossy(self.header.raw_value(), arena).into(),
            SpamVariable::RawLower => {
                to_lowercase(utf8_lossy(self.header.raw_value(), arena), arena).into()
            }
            _ => Variable::Integer(0),
        }
    }
}

pub(crate) fn utf8_lossy<'a>(bytes: &'a [u8], arena: &'a Bump) -> &'a str {
    match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => arena.alloc_str(&String::from_utf8_lossy(bytes)),
    }
}

pub(crate) fn to_lowercase<'a>(text: &'a str, arena: &'a Bump) -> &'a str {
    if text.is_ascii() {
        if text.bytes().any(|b| b.is_ascii_uppercase()) {
            let out = arena.alloc_str(text);
            out.make_ascii_lowercase();
            out
        } else {
            text
        }
    } else {
        arena.alloc_str(&text.to_lowercase())
    }
}

fn rfc3339<'a>(date: &DateTime, arena: &'a Bump) -> &'a str {
    let mut out = BumpString::with_capacity_in(RFC3339_LEN, arena);
    let _ = write!(
        out,
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        date.year, date.month, date.day, date.hour, date.minute, date.second
    );
    let _ = if date.tz_hour != 0 || date.tz_minute != 0 {
        let sign = if date.tz_before_gmt { '-' } else { '+' };
        write!(out, "{sign}{:02}:{:02}", date.tz_hour, date.tz_minute)
    } else {
        out.write_char('Z')
    };
    out.into_bump_str()
}

fn header_value<'a>(header: Header<'a>, variable: SpamVariable, arena: &'a Bump) -> Variable<'a> {
    let lower = variable == SpamVariable::ValueLower;
    let text = |text: &'a str| -> &'a str {
        if lower {
            to_lowercase(text, arena)
        } else {
            text
        }
    };
    match header.value() {
        HeaderValue::Text(value) => text(value).into(),
        HeaderValue::TextList(list) if list.len() == 1 => {
            text(list.first().unwrap_or_default()).into()
        }
        HeaderValue::TextList(list) => Variable::Array(strs(arena, list.iter().map(&text))),
        HeaderValue::Address(address) => Variable::Array(if variable != SpamVariable::Attributes {
            filtered_strs(arena, || {
                address
                    .mailboxes()
                    .filter_map(|mailbox| mailbox.address())
                    .map(&text)
            })
        } else {
            filtered_strs(arena, || {
                address.mailboxes().filter_map(|mailbox| mailbox.name())
            })
        }),
        HeaderValue::DateTime(date_time) => Variable::String(rfc3339(&date_time, arena)),
        HeaderValue::ContentType(ct) => {
            if variable != SpamVariable::Attributes {
                if let Some(st) = ct.subtype() {
                    let mut out =
                        BumpString::with_capacity_in(ct.ctype().len() + st.len() + 1, arena);
                    out.push_str(ct.ctype());
                    out.push('/');
                    out.push_str(st);
                    Variable::String(out.into_bump_str())
                } else {
                    ct.ctype().into()
                }
            } else {
                Variable::Array(arena.alloc_slice_fill_iter(ct.attributes().map(
                    |(name, value)| {
                        let mut out =
                            BumpString::with_capacity_in(name.len() + value.len() + 1, arena);
                        out.push_str(name);
                        out.push('=');
                        out.push_str(value);
                        Variable::String(out.into_bump_str())
                    },
                )))
            }
        }
        HeaderValue::Received(_) => text(utf8_lossy(header.raw_value(), arena).trim()).into(),
        HeaderValue::Empty => "".into(),
    }
}

fn strs<'a, I>(arena: &'a Bump, items: I) -> &'a [Variable<'a>]
where
    I: IntoIterator<Item = &'a str>,
    I::IntoIter: ExactSizeIterator,
{
    arena.alloc_slice_fill_iter(items.into_iter().map(Variable::String))
}

fn filtered_strs<'a, I>(arena: &'a Bump, items: impl Fn() -> I) -> &'a [Variable<'a>]
where
    I: Iterator<Item = &'a str>,
{
    let len = items().count();
    let out = arena.alloc_slice_fill_copy(len, Variable::Integer(0));
    for (slot, item) in out.iter_mut().zip(items()) {
        *slot = Variable::String(item);
    }
    out
}

fn words<'a>(arena: &'a Bump, tokens: &'a [ContextToken<'_>]) -> &'a [Variable<'a>] {
    filtered_strs(arena, || {
        tokens.iter().filter_map(|token| match token {
            TokenType::Alphabetic(word)
            | TokenType::Alphanumeric(word)
            | TokenType::Integer(word)
            | TokenType::Float(word) => Some(word.as_ref()),
            _ => None,
        })
    })
}

fn recipients<'a>(
    arena: &'a Bump,
    list: &'a [Recipient],
    part: RecipientPart,
) -> &'a [Variable<'a>] {
    match part {
        RecipientPart::Address => strs(arena, list.iter().map(|r| r.email.address.as_str())),
        RecipientPart::Name => {
            filtered_strs(arena, || list.iter().filter_map(|r| r.name.as_deref()))
        }
        RecipientPart::Local => strs(arena, list.iter().map(|r| r.email.local_part.as_str())),
        RecipientPart::Domain => strs(
            arena,
            list.iter().map(|r| r.email.domain_part.fqdn.as_str()),
        ),
    }
}

impl ResolveVariable for Recipient {
    fn resolve_variable<'a>(&'a self, variable: SpamVariable, _: &'a Bump) -> Variable<'a> {
        match variable {
            SpamVariable::Email | SpamVariable::Value => {
                Variable::from(self.email.address.as_str())
            }
            SpamVariable::Name => Variable::from(self.name.as_deref().unwrap_or_default()),
            SpamVariable::Local => Variable::from(self.email.local_part.as_str()),
            SpamVariable::Domain => Variable::from(self.email.domain_part.fqdn.as_str()),
            SpamVariable::Sld => Variable::from(self.email.domain_part.sld_or_default()),
            _ => Variable::Integer(0),
        }
    }
}

impl ResolveVariable for UrlParts<'_> {
    fn resolve_variable<'a>(&'a self, variable: SpamVariable, _: &'a Bump) -> Variable<'a> {
        match variable {
            SpamVariable::Url | SpamVariable::Value => Variable::from(self.url.as_str()),
            SpamVariable::UrlOriginal => Variable::from(self.url_original.as_ref()),
            SpamVariable::PathQuery => Variable::from(
                self.url_parsed
                    .as_ref()
                    .and_then(|p| p.parts.path_and_query().map(|p| p.as_str()))
                    .unwrap_or_default(),
            ),
            SpamVariable::Path => Variable::from(
                self.url_parsed
                    .as_ref()
                    .map(|p| p.parts.path())
                    .unwrap_or_default(),
            ),
            SpamVariable::Query => Variable::from(
                self.url_parsed
                    .as_ref()
                    .and_then(|p| p.parts.query())
                    .unwrap_or_default(),
            ),
            SpamVariable::Scheme => Variable::from(
                self.url_parsed
                    .as_ref()
                    .and_then(|p| p.parts.scheme_str())
                    .unwrap_or_default(),
            ),
            SpamVariable::Authority => Variable::from(
                self.url_parsed
                    .as_ref()
                    .and_then(|p| p.parts.authority().map(|a| a.as_str()))
                    .unwrap_or_default(),
            ),
            SpamVariable::Host => Variable::from(
                self.url_parsed
                    .as_ref()
                    .map(|p| p.host.fqdn.as_str())
                    .unwrap_or_default(),
            ),
            SpamVariable::Sld => Variable::from(
                self.url_parsed
                    .as_ref()
                    .map(|p| p.host.sld_or_default())
                    .unwrap_or_default(),
            ),
            SpamVariable::Port => Variable::Integer(
                self.url_parsed
                    .as_ref()
                    .and_then(|p| p.parts.port_u16())
                    .map_or(0, i64::from),
            ),
            _ => Variable::Integer(0),
        }
    }
}

impl ResolveVariable for StringResolver<'_> {
    fn resolve_variable<'a>(&'a self, _: SpamVariable, _: &'a Bump) -> Variable<'a> {
        Variable::from(self.0)
    }
}

/// Résolveur d'une adresse IP (élément ou réponse d'une liste DNS).
pub(crate) struct IpResolver {
    ip: IpAddr,
    text: String,
    reverse: String,
}

impl IpResolver {
    pub(crate) fn new(ip: IpAddr) -> Self {
        Self {
            ip,
            text: ip.to_string(),
            reverse: reverse_name(ip),
        }
    }
}

/// Nom inverse d'une adresse, sans suffixe (`4.3.2.1`, quartets d'une adresse IPv6).
pub(crate) fn reverse_name(ip: IpAddr) -> String {
    let mut out = String::with_capacity(72);
    match ip {
        IpAddr::V4(ip) => {
            for (idx, octet) in ip.octets().iter().rev().enumerate() {
                if idx > 0 {
                    out.push('.');
                }
                let _ = write!(out, "{octet}");
            }
        }
        IpAddr::V6(ip) => {
            for (idx, octet) in ip.octets().iter().rev().enumerate() {
                if idx > 0 {
                    out.push('.');
                }
                let _ = write!(out, "{:x}.{:x}", octet & 0x0f, octet >> 4);
            }
        }
    }
    out
}

impl ResolveVariable for IpResolver {
    fn resolve_variable<'a>(&'a self, variable: SpamVariable, arena: &'a Bump) -> Variable<'a> {
        match variable {
            SpamVariable::Ip | SpamVariable::Value => self.text.as_str().into(),
            SpamVariable::IpReverse => self.reverse.as_str().into(),
            SpamVariable::Octets => {
                let octets = |octets: &[u8]| {
                    arena.alloc_slice_fill_iter(
                        octets
                            .iter()
                            .map(|octet| Variable::Integer(i64::from(*octet))),
                    )
                };
                Variable::Array(match self.ip {
                    IpAddr::V4(ip) => octets(&ip.octets()),
                    IpAddr::V6(ip) => octets(&ip.octets()),
                })
            }
            SpamVariable::IsV4 => Variable::Integer(self.ip.is_ipv4().into()),
            SpamVariable::IsV6 => Variable::Integer(self.ip.is_ipv6().into()),
            _ => Variable::Integer(0),
        }
    }
}
