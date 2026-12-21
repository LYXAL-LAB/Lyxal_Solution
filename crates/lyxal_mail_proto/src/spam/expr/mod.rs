/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 11a du programme courrier) : porté de Stalwart
// `common/src/expr/{mod,if_block,eval}.rs` (commit 3adead9, option AGPL de la double licence).
// Sous-ensemble des règles anti-spam (décision J25) : variables du filtre seulement
// (`SpamVariable`, liste fermée), aucune constante nommée, aucune variable système ni mesure,
// aucune fonction asynchrone sauf `key_exists` sur les listes embarquées ; programme compilé et
// optimiseur de sélection (`program.rs`, `guard.rs`) remplacés par une pile qui lit les éléments
// en notation polonaise inverse ; `matches` (expressions régulières) et `hash` non repris.

//! Moteur d'expressions des règles anti-spam, porté de Stalwart (sous-ensemble).
//!
//! Une expression est lue une fois ([`Expression::parse`]) en notation polonaise inverse, puis
//! évaluée sur une pile bornée par sa longueur ; les chaînes produites vivent dans une arène
//! remise à zéro entre deux évaluations. Les fonctions sont celles d'une **liste fermée**
//! ([`FUNCTIONS`]) : un nom absent est refusé à la lecture.

mod functions;
mod parser;
mod tokenizer;
mod variable;

pub use functions::FUNCTIONS;

use bumpalo::Bump;

/// Plus grande longueur (octets) d'une expression lue.
pub const MAX_EXPRESSION_LEN: usize = 4096;

/// Expression lue, en notation polonaise inverse.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Expression {
    pub(crate) items: Box<[ExpressionItem]>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ExpressionItem {
    Variable(SpamVariable),
    Global(Box<str>),
    Constant(Constant),
    BinaryOperator(BinaryOperator),
    UnaryOperator(UnaryOperator),
    JmpIf { val: bool, pos: u32 },
    Function { id: u32, num_args: u32 },
    ArrayAccess,
    ArrayBuild(u32),
}

#[derive(Debug, PartialEq, Clone)]
pub(crate) enum Constant {
    Integer(i64),
    Float(f64),
    String(Box<str>),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    And,
    Or,
    Xor,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum UnaryOperator {
    Not,
    Minus,
}

/// Valeur manipulée par une expression ; les chaînes et tableaux vivent dans l'arène.
#[derive(Debug, Clone, Copy)]
pub enum Variable<'x> {
    /// Texte.
    String(&'x str),
    /// Entier.
    Integer(i64),
    /// Nombre flottant.
    Float(f64),
    /// Tableau.
    Array(&'x [Variable<'x>]),
}

impl Default for Variable<'_> {
    fn default() -> Self {
        Variable::String("")
    }
}

macro_rules! spam_variables {
    ($($name:literal => $variant:ident,)*) => {
        /// Variable lisible par une règle anti-spam (liste fermée du profil Lyxal).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(missing_docs)]
        pub enum SpamVariable {
            $($variant,)*
        }

        impl SpamVariable {
            /// Variable de ce nom.
            pub fn parse(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(SpamVariable::$variant),)*
                    _ => None,
                }
            }

            /// Nom de la variable dans une règle.
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(SpamVariable::$variant => $name,)*
                }
            }
        }
    };
}

spam_variables! {
    "remote_ip" => RemoteIp,
    "remote_ip.ptr" => RemoteIpPtr,
    "helo_domain" => HeloDomain,
    "authenticated_as" => AuthenticatedAs,
    "is_tls" => IsTls,
    "env_from" => EnvFrom,
    "env_from.local" => EnvFromLocal,
    "env_from.domain" => EnvFromDomain,
    "env_to" => EnvTo,
    "from" => From,
    "from.name" => FromName,
    "from.local" => FromLocal,
    "from.domain" => FromDomain,
    "reply_to" => ReplyTo,
    "reply_to.name" => ReplyToName,
    "reply_to.local" => ReplyToLocal,
    "reply_to.domain" => ReplyToDomain,
    "to" => To,
    "to.name" => ToName,
    "to.local" => ToLocal,
    "to.domain" => ToDomain,
    "cc" => Cc,
    "cc.name" => CcName,
    "cc.local" => CcLocal,
    "cc.domain" => CcDomain,
    "bcc" => Bcc,
    "bcc.name" => BccName,
    "bcc.local" => BccLocal,
    "bcc.domain" => BccDomain,
    "body" => Body,
    "body.text" => BodyText,
    "body.html" => BodyHtml,
    "body.raw" => BodyRaw,
    "body.words" => BodyWords,
    "subject" => Subject,
    "subject.thread" => SubjectThread,
    "subject.words" => SubjectWords,
    "location" => Location,
    "spam_score" => SpamScore,
    "spam_probability" => SpamProbability,
    "spam_threshold" => SpamThreshold,
    "name" => Name,
    "name_lower" => NameLower,
    "value" => Value,
    "value_lower" => ValueLower,
    "attributes" => Attributes,
    "raw" => Raw,
    "raw_lower" => RawLower,
    "email" => Email,
    "local" => Local,
    "domain" => Domain,
    "sld" => Sld,
    "url" => Url,
    "url_original" => UrlOriginal,
    "path_query" => PathQuery,
    "path" => Path,
    "query" => Query,
    "scheme" => Scheme,
    "authority" => Authority,
    "host" => Host,
    "port" => Port,
    "ip" => Ip,
    "ip_reverse" => IpReverse,
    "octets" => Octets,
    "is_v4" => IsV4,
    "is_v6" => IsV6,
}

/// Source des variables et des étiquettes (`$TAG`) d'une évaluation.
pub trait ResolveVariable {
    /// Valeur d'une variable.
    fn resolve_variable<'a>(&'a self, variable: SpamVariable, arena: &'a Bump) -> Variable<'a>;

    /// Valeur d'un nom global (`$NOM`) : présence de l'étiquette.
    fn resolve_global<'a>(&'a self, _name: &str, _arena: &'a Bump) -> Variable<'a> {
        Variable::Integer(0)
    }

    /// Présence d'une clé dans une liste embarquée nommée (`key_exists`).
    fn key_exists(&self, _list: &str, _key: &str) -> bool {
        false
    }
}

/// Résolveur vide (essais, fuzzing).
pub struct EmptyResolver;

impl ResolveVariable for EmptyResolver {
    fn resolve_variable<'a>(&'a self, _: SpamVariable, _: &'a Bump) -> Variable<'a> {
        Variable::Integer(0)
    }
}

/// Erreur de lecture d'une expression (message lisible, sans donnée de message).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ExpressionError(pub String);

impl Expression {
    /// Lit une expression ; une fonction ou une variable hors des listes fermées est refusée.
    pub fn parse(expr: &str) -> Result<Self, ExpressionError> {
        if expr.len() > MAX_EXPRESSION_LEN {
            return Err(ExpressionError("expression trop longue".into()));
        }
        parser::ExpressionParser::default()
            .parse(tokenizer::Tokenizer::new(expr))
            .map_err(ExpressionError)
    }

    /// Vrai si l'expression est vide.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Évalue l'expression ; jamais de panique, une pile vide rend la chaîne vide.
    pub fn eval<'a, V: ResolveVariable>(
        &'a self,
        resolver: &'a V,
        arena: &'a Bump,
    ) -> Variable<'a> {
        let mut stack: Vec<Variable<'a>> = Vec::with_capacity(self.items.len().min(64));
        let mut pc = 0;
        while let Some(item) = self.items.get(pc) {
            pc += 1;
            match item {
                ExpressionItem::Variable(variable) => {
                    stack.push(resolver.resolve_variable(*variable, arena))
                }
                ExpressionItem::Global(name) => stack.push(resolver.resolve_global(name, arena)),
                ExpressionItem::Constant(constant) => stack.push(match constant {
                    Constant::Integer(value) => Variable::Integer(*value),
                    Constant::Float(value) => Variable::Float(*value),
                    Constant::String(value) => Variable::String(value),
                }),
                ExpressionItem::BinaryOperator(op) => {
                    let right = stack.pop().unwrap_or_default();
                    let left = stack.pop().unwrap_or_default();
                    stack.push(left.op_binary(*op, right, arena));
                }
                ExpressionItem::UnaryOperator(op) => {
                    let value = stack.pop().unwrap_or_default();
                    stack.push(match op {
                        UnaryOperator::Not => value.op_not(),
                        UnaryOperator::Minus => value.op_minus(),
                    });
                }
                ExpressionItem::JmpIf { val, pos } => {
                    // Court-circuit de `&&` et `||` : l'opérande gauche reste le résultat, la
                    // partie droite et l'opérateur sont sautés.
                    if stack.last().is_some_and(|value| value.to_bool() == *val) {
                        pc = pc.saturating_add(*pos as usize);
                    }
                }
                ExpressionItem::Function { id, num_args } => {
                    let num_args = *num_args as usize;
                    let base = stack.len().saturating_sub(num_args);
                    let mut args = [Variable::default(); functions::MAX_ARGS];
                    let missing = num_args.saturating_sub(stack.len() - base);
                    for (slot, value) in args.iter_mut().skip(missing).zip(stack.drain(base..)) {
                        *slot = value;
                    }
                    let result = match FUNCTIONS.get(*id as usize) {
                        Some(function) => (function.call)(
                            &functions::FnCtx { arena, resolver },
                            args.get(..num_args).unwrap_or(&args),
                        ),
                        None => Variable::default(),
                    };
                    stack.push(result);
                }
                ExpressionItem::ArrayAccess => {
                    let index = stack
                        .pop()
                        .unwrap_or_default()
                        .to_usize()
                        .unwrap_or_default();
                    let value = stack.pop().unwrap_or_default();
                    stack.push(value.index(index));
                }
                ExpressionItem::ArrayBuild(count) => {
                    let base = stack.len().saturating_sub(*count as usize);
                    let items = arena.alloc_slice_fill_iter(stack.drain(base..));
                    stack.push(Variable::Array(items));
                }
            }
        }
        stack.pop().unwrap_or_default()
    }
}

/// Bloc `if` / `then` / `else` d'une règle.
#[derive(Debug, Clone, Default)]
pub struct IfBlock {
    pub(crate) if_then: Box<[(Expression, Expression)]>,
    pub(crate) default: Expression,
}

impl IfBlock {
    /// Bloc réduit à une expression.
    pub fn single(expr: Expression) -> Self {
        IfBlock {
            if_then: Box::new([]),
            default: expr,
        }
    }

    /// Bloc complet.
    pub fn new(if_then: Vec<(Expression, Expression)>, default: Expression) -> Self {
        IfBlock {
            if_then: if_then.into_boxed_slice(),
            default,
        }
    }

    /// Évalue le bloc : première condition vraie, sinon `else`.
    pub fn eval<'a, V: ResolveVariable>(
        &'a self,
        resolver: &'a V,
        arena: &'a Bump,
    ) -> Variable<'a> {
        for (condition, then) in self.if_then.iter() {
            if condition.eval(resolver, arena).to_bool() {
                return then.eval(resolver, arena);
            }
        }
        self.default.eval(resolver, arena)
    }

    /// Étiquettes littérales que le bloc peut produire (essais).
    #[cfg(test)]
    pub(crate) fn constant_tags(&self) -> impl Iterator<Item = &str> {
        self.if_then
            .iter()
            .map(|(_, then)| then)
            .chain([&self.default])
            .filter_map(|expr| match expr.items.as_ref() {
                [ExpressionItem::Constant(Constant::String(tag))] => Some(tag.as_ref()),
                _ => None,
            })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests;
