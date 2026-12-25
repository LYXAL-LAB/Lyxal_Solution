/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : passe des règles portée de
// Stalwart `spam-filter/src/analysis/rules.rs` (commit 3adead9, option AGPL de la double
// licence) en une seule passe (pas d'IA : `BeforeAi` / `AfterAi` confondus), sans optimiseur de
// sélection (`guard.rs`) : chaque règle d'une portée est évaluée sur chaque élément. Lecture du
// jeu de règles écrite pour Lyxal : fichiers TOML et listes de `stalwartlabs/spam-filter`
// v3.0.8 embarqués (décision J2), lus comme `generate_rules_json.py` de ce dépôt.

use super::{
    context::{Element, Location, SpamContext, TextPart},
    expr::{Expression, ExpressionError, IfBlock, ResolveVariable, Variable},
    resolve::{EmailHeader, IpResolver, ScoreVariables, SpamResolver, StringResolver},
    score::ScoreTable,
};
use ahash::{AHashMap, AHashSet};
use bumpalo::Bump;
use std::time::Instant;

/// Plus grand nombre d'interrogations d'une liste DNS par sorte d'élément (Stalwart : 50).
pub const DNSBL_MAX_CHECKS: usize = 50;

/// Fichiers du jeu de règles embarqué (`stalwartlabs/spam-filter`, commit `3a8ce00`).
const RULE_FILES: [(&str, &str); 7] = [
    (
        "composites.toml",
        include_str!("data/rules/composites.toml"),
    ),
    ("dnsbl.toml", include_str!("data/rules/dnsbl.toml")),
    ("from.toml", include_str!("data/rules/from.toml")),
    ("header.toml", include_str!("data/rules/header.toml")),
    ("recipient.toml", include_str!("data/rules/recipient.toml")),
    ("subject.toml", include_str!("data/rules/subject.toml")),
    ("url.toml", include_str!("data/rules/url.toml")),
];
const SCORES: &str = include_str!("data/lists/scores.txt");
/// Étiquettes propres à Lyxal (réputation, listes d'expéditeurs), écrites hors du fichier copié.
const LYXAL_SCORES: &str = include_str!("data/lists/lyxal_scores.txt");
const FILE_EXTENSIONS: &str = include_str!("data/lists/file_extensions.txt");
const TRUSTED_DOMAINS: &str = include_str!("data/lists/trusted_domains.txt");
const URL_REDIRECTORS: &str = include_str!("data/lists/url_redirectors.txt");
const DISPOSABLE_DOMAINS: &str = include_str!("data/lists/disposable_domains.txt");

/// Règles du jeu embarqué écartées volontairement (décision J28), avec leur raison.
const DISCARDED_RULES: [(&str, &str); 3] = [
    (
        "STWT_PHISHED_OPEN",
        "liste OpenPhish non embarquée (usage commercial interdit, décision J3)",
    ),
    (
        "STWT_PHISHED_TANK",
        "liste PhishTank non embarquée (inscription fermée, décision J3)",
    ),
    (
        "STWT_BLOCKED_DOMAIN",
        "liste « blocked-domains » de Stalwart remplacée par les listes d'expéditeurs (décision J13)",
    ),
];

/// Erreur de lecture du jeu de règles.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuleSetError {
    /// Fichier TOML illisible.
    #[error("fichier {file} illisible : {reason}")]
    Toml {
        /// Fichier.
        file: String,
        /// Raison.
        reason: String,
    },
    /// Entrée mal formée.
    #[error("entrée {id} mal formée : {reason}")]
    Entry {
        /// Identifiant.
        id: String,
        /// Raison.
        reason: String,
    },
    /// Liste mal formée.
    #[error("liste {list}, ligne {line} : {reason}")]
    List {
        /// Liste.
        list: &'static str,
        /// Numéro de ligne.
        line: usize,
        /// Raison.
        reason: String,
    },
}

/// Règle écartée (non compilée ou retirée), jamais en silence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscardedRule {
    /// Identifiant au jeu de règles.
    pub id: String,
    /// Raison.
    pub reason: String,
}

#[derive(Debug)]
pub(crate) struct Rule {
    pub(crate) id: String,
    pub(crate) priority: i64,
    pub(crate) condition: IfBlock,
}

#[derive(Debug, Default)]
pub(crate) struct ScopedRules {
    pub(crate) url: Vec<Rule>,
    pub(crate) domain: Vec<Rule>,
    pub(crate) email: Vec<Rule>,
    pub(crate) ip: Vec<Rule>,
    pub(crate) header: Vec<Rule>,
    pub(crate) body: Vec<Rule>,
    pub(crate) any: Vec<Rule>,
}

impl ScopedRules {
    fn scope_mut(&mut self, scope: Element) -> &mut Vec<Rule> {
        match scope {
            Element::Url => &mut self.url,
            Element::Domain => &mut self.domain,
            Element::Email => &mut self.email,
            Element::Ip => &mut self.ip,
            Element::Header => &mut self.header,
            Element::Body => &mut self.body,
            Element::Any => &mut self.any,
        }
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = &Rule> {
        self.url
            .iter()
            .chain(&self.domain)
            .chain(&self.email)
            .chain(&self.ip)
            .chain(&self.header)
            .chain(&self.body)
            .chain(&self.any)
    }
}

/// Liste DNS (DNSBL) déclarée par le jeu de règles.
#[derive(Debug)]
pub(crate) struct DnsblList {
    pub(crate) id: String,
    pub(crate) zone: IfBlock,
    pub(crate) tag: IfBlock,
    pub(crate) scope: Element,
    pub(crate) enabled: bool,
    pub(crate) upstream_enabled: bool,
}

/// Extension de fichier connue (`file_extensions.txt`).
#[derive(Debug, Default, Clone)]
pub(crate) struct FileExtension {
    pub(crate) known_types: AHashSet<String>,
    pub(crate) is_bad: bool,
    pub(crate) is_archive: bool,
    pub(crate) is_nz: bool,
}

/// Listes embarquées.
#[derive(Debug, Default)]
pub(crate) struct Lists {
    pub(crate) trusted_domains: AHashSet<String>,
    pub(crate) url_redirectors: AHashSet<String>,
    pub(crate) disposable_domains: AHashSet<String>,
    /// Messageries gratuites : vide (aucune liste sous licence connue, décision J28), remplie
    /// par l'appelant s'il en a une.
    pub(crate) free_domains: AHashSet<String>,
    pub(crate) file_extensions: AHashMap<String, FileExtension>,
}

impl Lists {
    /// `key_exists` des règles : listes embarquées seulement, absentes ⇒ faux (décision J25).
    pub(crate) fn key_exists(&self, list: &str, key: &str) -> bool {
        let set = if list.eq_ignore_ascii_case("trusted-domains") {
            &self.trusted_domains
        } else if list.eq_ignore_ascii_case("url-redirectors") {
            &self.url_redirectors
        } else if list.eq_ignore_ascii_case("stwt_disposable_domains") {
            &self.disposable_domains
        } else if list.eq_ignore_ascii_case("stwt_free_domains") {
            &self.free_domains
        } else {
            return false;
        };
        set.contains(key)
    }
}

/// Jeu de règles compilé : règles, listes DNS, listes et scores.
#[derive(Debug)]
pub struct RuleSet {
    pub(crate) rules: ScopedRules,
    pub(crate) dnsbl: Vec<DnsblList>,
    pub(crate) dnsbl_max_checks: usize,
    pub(crate) lists: Lists,
    pub(crate) scores: ScoreTable,
    discarded: Vec<DiscardedRule>,
}

impl RuleSet {
    /// Jeu de règles embarqué (`stalwartlabs/spam-filter` v3.0.8), toutes les listes DNS
    /// désactivées (décision J4).
    pub fn embedded() -> Result<Self, RuleSetError> {
        let mut set = RuleSet {
            rules: ScopedRules::default(),
            dnsbl: Vec::new(),
            dnsbl_max_checks: DNSBL_MAX_CHECKS,
            lists: Lists {
                trusted_domains: read_set(TRUSTED_DOMAINS),
                url_redirectors: read_set(URL_REDIRECTORS),
                disposable_domains: read_set(DISPOSABLE_DOMAINS),
                free_domains: AHashSet::new(),
                file_extensions: read_file_extensions(FILE_EXTENSIONS)?,
            },
            scores: ScoreTable::parse(&[SCORES, LYXAL_SCORES].concat())?,
            discarded: Vec::new(),
        };
        for (file, text) in RULE_FILES {
            set.load(file, text)?;
        }
        for rules in [
            &mut set.rules.url,
            &mut set.rules.domain,
            &mut set.rules.email,
            &mut set.rules.ip,
            &mut set.rules.header,
            &mut set.rules.body,
            &mut set.rules.any,
        ] {
            rules.sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| a.id.cmp(&b.id)));
        }
        Ok(set)
    }

    fn load(&mut self, file: &str, text: &str) -> Result<(), RuleSetError> {
        let table: toml::Table =
            toml::from_str(&collapse_newlines(text)).map_err(|err| RuleSetError::Toml {
                file: file.to_string(),
                reason: err.message().to_string(),
            })?;
        for (kind, entries) in &table {
            let Some(entries) = entries.as_table() else {
                return Err(RuleSetError::Toml {
                    file: file.to_string(),
                    reason: format!("section {kind} attendue en table"),
                });
            };
            for (id, entry) in entries {
                let entry_err = |reason: &str| RuleSetError::Entry {
                    id: id.clone(),
                    reason: reason.to_string(),
                };
                let Some(entry) = entry.as_table() else {
                    return Err(entry_err("table attendue"));
                };
                let scope = entry
                    .get("scope")
                    .and_then(|v| v.as_str())
                    .and_then(Element::parse)
                    .ok_or_else(|| entry_err("portée absente ou inconnue"))?;
                match kind.as_str() {
                    "rule" => {
                        if let Some((_, reason)) =
                            DISCARDED_RULES.iter().find(|(rule, _)| rule == id)
                        {
                            self.discard(id, (*reason).to_string());
                            continue;
                        }
                        let priority = entry
                            .get("priority")
                            .and_then(|v| v.as_integer())
                            .unwrap_or_default();
                        let condition = entry
                            .get("condition")
                            .ok_or_else(|| entry_err("condition absente"))?;
                        match parse_if_block(condition) {
                            Ok(condition) => self.rules.scope_mut(scope).push(Rule {
                                id: id.clone(),
                                priority,
                                condition,
                            }),
                            Err(err) => self.discard(id, err.0),
                        }
                    }
                    "dnsbl" => {
                        let zone = entry.get("zone").ok_or_else(|| entry_err("zone absente"))?;
                        let tag = entry.get("tag").ok_or_else(|| entry_err("tag absent"))?;
                        match parse_if_block(zone).and_then(|zone| Ok((zone, parse_if_block(tag)?)))
                        {
                            Ok((zone, tag)) => self.dnsbl.push(DnsblList {
                                id: id.clone(),
                                zone,
                                tag,
                                scope,
                                enabled: false,
                                upstream_enabled: entry
                                    .get("enable")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(true),
                            }),
                            Err(err) => self.discard(id, err.0),
                        }
                    }
                    _ => return Err(entry_err("section inconnue")),
                }
            }
        }
        Ok(())
    }

    fn discard(&mut self, id: &str, reason: String) {
        self.discarded.push(DiscardedRule {
            id: id.to_string(),
            reason,
        });
    }

    /// Nombre de règles chargées (hors listes DNS).
    pub fn rule_count(&self) -> usize {
        self.rules.all().count()
    }

    /// Identifiants des règles chargées.
    pub fn rule_ids(&self) -> impl Iterator<Item = &str> {
        self.rules.all().map(|rule| rule.id.as_str())
    }

    /// Identifiants des listes DNS chargées.
    pub fn dnsbl_ids(&self) -> impl Iterator<Item = &str> {
        self.dnsbl.iter().map(|list| list.id.as_str())
    }

    /// Sorte d'élément interrogé par une liste DNS (adresse IP, domaine, adresse, lien) ;
    /// `None` si l'identifiant est inconnu. L'appelant borne ses questions par sorte (plan du
    /// lot 11, §4.10).
    pub fn dnsbl_scope(&self, id: &str) -> Option<Element> {
        self.dnsbl
            .iter()
            .find(|list| list.id == id)
            .map(|list| list.scope)
    }

    /// Règles et listes DNS écartées, avec leur raison.
    pub fn discarded(&self) -> &[DiscardedRule] {
        &self.discarded
    }

    /// Active ou désactive une liste DNS ; faux si l'identifiant est inconnu.
    pub fn set_dnsbl_enabled(&mut self, id: &str, enabled: bool) -> bool {
        match self.dnsbl.iter_mut().find(|list| list.id == id) {
            Some(list) => {
                list.enabled = enabled;
                true
            }
            None => false,
        }
    }

    /// Active les listes DNS activées par le jeu de règles d'origine (`enable` absent ou vrai) ;
    /// réservé aux essais et à l'exploitant qui a lu les conditions de chaque liste (J4).
    pub fn enable_upstream_dnsbl(&mut self) {
        for list in &mut self.dnsbl {
            list.enabled = list.upstream_enabled;
        }
    }

    /// Plafond d'interrogations d'une liste DNS par sorte d'élément (0 à 50).
    pub fn set_dnsbl_max_checks(&mut self, max: usize) {
        self.dnsbl_max_checks = max.min(DNSBL_MAX_CHECKS);
    }

    /// Table des scores du jeu de règles.
    pub fn scores(&self) -> &ScoreTable {
        &self.scores
    }

    /// Remplace le contenu d'une liste lue par `key_exists` (`trusted-domains`,
    /// `url-redirectors`, `stwt_disposable_domains`, `stwt_free_domains`, cette dernière vide
    /// par défaut) ; faux si la liste est inconnue.
    pub fn replace_list<'a>(
        &mut self,
        list: &str,
        keys: impl IntoIterator<Item = &'a str>,
    ) -> bool {
        let set = match list {
            "trusted-domains" => &mut self.lists.trusted_domains,
            "url-redirectors" => &mut self.lists.url_redirectors,
            "stwt_disposable_domains" => &mut self.lists.disposable_domains,
            "stwt_free_domains" => &mut self.lists.free_domains,
            _ => return false,
        };
        *set = keys.into_iter().map(|key| key.to_lowercase()).collect();
        true
    }

    /// Remplace la table des extensions de fichier (format de `file_extensions.txt`).
    pub fn replace_file_extensions(&mut self, text: &str) -> Result<(), RuleSetError> {
        self.lists.file_extensions = read_file_extensions(text)?;
        Ok(())
    }
}

/// Remplace les fins de ligne nues dans les chaînes de base par une espace, comme
/// `generate_rules_json.py` du jeu de règles (ses conditions s'étendent sur plusieurs lignes).
fn collapse_newlines(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    let mut in_string = false;
    let mut in_multiline = false;
    let mut quotes = 0usize;
    while let Some(ch) = chars.next() {
        if in_multiline {
            out.push(ch);
            if ch == '"' {
                quotes += 1;
                if quotes == 3 {
                    in_multiline = false;
                    quotes = 0;
                }
            } else {
                quotes = 0;
            }
            continue;
        }
        if in_string {
            match ch {
                '\\' => {
                    out.push(ch);
                    if let Some(next) = chars.next() {
                        out.push(next);
                    }
                }
                '"' => {
                    out.push(ch);
                    in_string = false;
                }
                '\n' => out.push(' '),
                _ => out.push(ch),
            }
            continue;
        }
        if ch == '"' {
            if chars.peek() == Some(&'"') {
                let mut lookahead = chars.clone();
                lookahead.next();
                if lookahead.peek() == Some(&'"') {
                    out.push_str("\"\"\"");
                    chars.next();
                    chars.next();
                    in_multiline = true;
                    continue;
                }
            }
            in_string = true;
        }
        out.push(ch);
    }
    out
}

fn value_text(value: &toml::Value) -> Option<String> {
    match value {
        toml::Value::String(text) => Some(text.clone()),
        toml::Value::Boolean(value) => Some(if *value { "true" } else { "false" }.into()),
        toml::Value::Integer(value) => Some(value.to_string()),
        toml::Value::Float(value) => Some(value.to_string()),
        _ => None,
    }
}

/// Lit une condition : expression seule, ou liste `{ if, then }` terminée par `{ else }`.
fn parse_if_block(value: &toml::Value) -> Result<IfBlock, ExpressionError> {
    match value {
        toml::Value::Array(items) => {
            let mut if_then = Vec::with_capacity(items.len());
            let mut default = Expression::parse("false")?;
            for item in items {
                let Some(item) = item.as_table() else {
                    return Err(ExpressionError("élément de condition mal formé".into()));
                };
                if let Some(condition) = item.get("if") {
                    let condition = value_text(condition)
                        .ok_or_else(|| ExpressionError("condition mal formée".into()))?;
                    let then = item.get("then").and_then(value_text).unwrap_or_default();
                    if_then.push((Expression::parse(&condition)?, Expression::parse(&then)?));
                } else if let Some(otherwise) = item.get("else") {
                    let otherwise = value_text(otherwise)
                        .ok_or_else(|| ExpressionError("valeur par défaut mal formée".into()))?;
                    default = Expression::parse(&otherwise)?;
                }
            }
            Ok(IfBlock::new(if_then, default))
        }
        value => {
            let text =
                value_text(value).ok_or_else(|| ExpressionError("expression mal formée".into()))?;
            Ok(IfBlock::single(Expression::parse(&text)?))
        }
    }
}

fn read_set(text: &str) -> AHashSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_lowercase)
        .collect()
}

fn read_file_extensions(text: &str) -> Result<AHashMap<String, FileExtension>, RuleSetError> {
    let mut map = AHashMap::new();
    for (idx, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((ext, rest)) = line.split_once('=') else {
            return Err(RuleSetError::List {
                list: "file_extensions",
                line: idx + 1,
                reason: "« = » attendu".into(),
            });
        };
        let mut entry = FileExtension::default();
        for part in rest.split(',').map(str::trim) {
            match part {
                "BAD" => entry.is_bad = true,
                "NZ" => entry.is_nz = true,
                "AR" => entry.is_archive = true,
                part if part.contains('/') => {
                    entry.known_types.insert(part.to_lowercase());
                }
                _ => {}
            }
        }
        map.insert(ext.trim().to_lowercase(), entry);
    }
    Ok(map)
}

/// Évalue toutes les règles (une passe, ordre de Stalwart : liens, domaines, adresses, adresses
/// IP, en-têtes, corps, message).
pub(crate) fn analyze_rules(ctx: &mut SpamContext<'_>, scores: ScoreVariables) {
    let rules = &ctx.rules.rules;
    let input = &ctx.input;
    let output = &ctx.output;
    let set = ctx.rules;
    let tags = &mut ctx.result.tags;
    let deadline = input.deadline;
    let timed_out = &mut ctx.timed_out;
    let mut arena = Bump::new();
    let mut pass = |selection: &[Rule], item: &dyn ResolveVariable, location: Location| {
        for rule in selection {
            if *timed_out || deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                *timed_out = true;
                return;
            }
            arena.reset();
            let tag = {
                let resolver = SpamResolver::new(input, output, tags, set, &item, location);
                let resolver = SpamResolver { scores, ..resolver };
                match rule.condition.eval(&resolver, &arena) {
                    Variable::String(tag) if !tag.is_empty() => Some(tag.to_string()),
                    _ => None,
                }
            };
            if let Some(tag) = tag {
                tags.insert(tag);
            }
        }
    };

    if !rules.url.is_empty() {
        for url in &output.urls {
            pass(&rules.url, &url.element, url.location);
        }
    }

    if !rules.domain.is_empty() {
        for domain in &output.domains {
            pass(
                &rules.domain,
                &StringResolver(domain.element.as_str()),
                domain.location,
            );
        }
    }

    if !rules.email.is_empty() {
        for email in &output.emails {
            pass(&rules.email, &email.element, email.location);
        }
        for (rcpt, location) in [
            (&output.recipients_to, Location::HeaderTo),
            (&output.recipients_cc, Location::HeaderCc),
            (&output.recipients_bcc, Location::HeaderBcc),
        ] {
            for email in rcpt {
                pass(&rules.email, email, location);
            }
        }
    }

    if !rules.ip.is_empty() {
        for ip in &output.ips {
            pass(&rules.ip, &IpResolver::new(ip.element), ip.location);
        }
    }

    if !rules.header.is_empty() {
        for header in input.message.headers() {
            let name = header.raw_name();
            let name_lower = name.to_ascii_lowercase();
            let header = EmailHeader {
                header,
                name,
                name_lower: &name_lower,
            };
            pass(&rules.header, &header, Location::BodyText);
        }
    }

    if !rules.body.is_empty() {
        for (idx, part) in output.text_parts.iter().enumerate() {
            let text = match part {
                TextPart::Plain { text_body, .. } => *text_body,
                TextPart::Html { text_body, .. } => *text_body,
                TextPart::None => continue,
            };
            let idx = idx as u32;
            let location = if input.is_text_body(idx) {
                Location::BodyText
            } else if input.is_html_body(idx) {
                Location::BodyHtml
            } else {
                Location::Attachment
            };
            pass(&rules.body, &StringResolver(text), location);
        }
    }

    if !rules.any.is_empty() {
        pass(&rules.any, &StringResolver(""), Location::BodyText);
    }
}

impl ResolveVariable for &dyn ResolveVariable {
    fn resolve_variable<'a>(
        &'a self,
        variable: super::expr::SpamVariable,
        arena: &'a Bump,
    ) -> Variable<'a> {
        (**self).resolve_variable(variable, arena)
    }
}
