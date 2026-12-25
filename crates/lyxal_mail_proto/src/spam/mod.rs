// SPDX-License-Identifier: AGPL-3.0-only

//! Anti-spam (lot 11 du programme courrier, sous-lot 11a) : analyse d'un message sans
//! entrée-sortie, portée de Stalwart (`spam-filter`, commit `3adead9`, option AGPL).
//!
//! L'analyse se fait en trois temps, comme l'interprète Sieve (plan §4.2) :
//!
//! 1. [`Analysis::new`] (synchrone, CPU) lit le message une fois, pose les étiquettes qui ne
//!    demandent pas le réseau et rend une liste **bornée** de [`Question`]s DNS ;
//! 2. l'appelant répond aux questions ([`Answer`]) avec le résolveur de son nœud, sous un délai ;
//!    une question sans réponse vaut [`Answer::Unknown`] (aucune étiquette) ;
//! 3. [`Analysis::finish`] applique les réponses (listes DNS), évalue les règles du jeu
//!    embarqué ([`RuleSet`]) et rend les [`Tags`], notés par une [`ScoreTable`] en [`Score`],
//!    puis en [`Verdict`] contre des [`Thresholds`].
//!
//! Le crate ne lit l'horloge que pour l'échéance ([`SpamInput::deadline`] ; heure de réception
//! remise dans [`SpamInput`]), ne fait aucune requête et ne garde aucun état entre deux messages. Toutes les étapes sont bornées (texte des
//! parties par [`TextLimits`], questions par [`MAX_QUESTIONS`], expressions par
//! [`expr::MAX_EXPRESSION_LEN`]) et s'exécutent hors de la boucle asynchrone chez l'appelant.

mod analysis;
mod chars;
pub mod classifier;
mod context;
pub mod expr;
mod html;
mod input;
mod resolve;
mod rules;
mod score;
mod texts;
mod tokens;
mod util;

#[cfg(test)]
mod tests;

pub use context::{Element, Location};
pub use input::{
    DkimResult, DkimSignature, DmarcPolicy, DmarcResult, IprevResult, SpamInput, SpfResult,
};
pub use resolve::{Answer, Question, RecordKind, MAX_QUESTIONS};
pub use rules::{DiscardedRule, RuleSet, RuleSetError, DNSBL_MAX_CHECKS};
pub use score::{probability_tag, Score, ScoreTable, TagScore, Thresholds, Verdict};
pub use texts::{MessageTexts, TextLimits};

use ahash::AHashSet;
use context::SpamContext;
use mail_parser::Message;
use resolve::ScoreVariables;
use std::time::{Duration, Instant};

/// Analyse d'un message, entre la lecture (temps 1) et les règles (temps 3).
pub struct Analysis<'x> {
    ctx: SpamContext<'x>,
    /// Temps d'analyse restant à la fin du temps 1 : l'attente du DNS n'est pas comptée
    /// ([`SpamInput::deadline`]), l'échéance du temps 3 repart de [`Analysis::finish`].
    remaining: Option<Duration>,
}

impl<'x> Analysis<'x> {
    /// Temps 1 : lit le message et pose les étiquettes sans réseau.
    ///
    /// `texts` est construit sur le même message par [`MessageTexts::new`] (bornes du texte lu).
    pub fn new(
        rules: &'x RuleSet,
        message: &'x Message<'x>,
        texts: &'x MessageTexts<'x>,
        input: SpamInput<'x>,
    ) -> Self {
        let mut ctx = SpamContext::new(rules, message, texts, input);
        analysis::run(&mut ctx);
        if ctx.input.local_route {
            // Route locale (décision J12) : aucune question DNS.
            ctx.pending = Default::default();
        }
        let remaining = ctx
            .input
            .params
            .deadline
            .map(|deadline| deadline.saturating_duration_since(Instant::now()));
        Analysis { ctx, remaining }
    }

    /// Questions DNS à poser (sans doublon, [`MAX_QUESTIONS`] au plus).
    pub fn questions(&self) -> &[Question] {
        &self.ctx.pending.questions
    }

    /// Jetons du message pour le classifieur (sous-lot 11d), lus après le temps 1 ; `None` quand
    /// l'échéance est passée : message partiellement lu, jugé sans classifieur.
    pub fn tokens(&self) -> Option<classifier::MessageTokens> {
        (!self.ctx.timed_out).then(|| classifier::MessageTokens::collect(&self.ctx))
    }

    /// Temps 3 : applique les réponses (dans l'ordre de [`Analysis::questions`] ; une réponse
    /// manquante vaut [`Answer::Unknown`]) puis évalue les règles.
    pub fn finish(mut self, answers: &[Answer]) -> Tags {
        self.ctx.input.params.deadline = self.remaining.map(|remaining| Instant::now() + remaining);
        let refused_dnsbl = resolve::apply_answers(&mut self.ctx, answers);
        rules::analyze_rules(&mut self.ctx, ScoreVariables::default());
        Tags {
            tags: self.ctx.result.tags,
            refused_dnsbl,
            timed_out: self.ctx.timed_out,
        }
    }
}

/// Étiquettes d'un message.
#[derive(Debug, Clone, Default)]
pub struct Tags {
    tags: AHashSet<String>,
    refused_dnsbl: Vec<String>,
    timed_out: bool,
}

impl Tags {
    /// Vrai si l'étiquette est posée.
    pub fn contains(&self, tag: &str) -> bool {
        self.tags.contains(tag)
    }

    /// Ajoute une étiquette (classifieur, réputation, listes d'un compte : plan §4.2).
    pub fn insert(&mut self, tag: impl Into<String>) {
        self.tags.insert(tag.into());
    }

    /// Retire une étiquette.
    pub fn remove(&mut self, tag: &str) -> bool {
        self.tags.remove(tag)
    }

    /// Étiquettes, sans ordre.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.tags.iter().map(String::as_str)
    }

    /// Nombre d'étiquettes.
    pub fn len(&self) -> usize {
        self.tags.len()
    }

    /// Vrai si aucune étiquette n'est posée.
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }

    /// Listes DNS qui ont répondu hors de `127.0.0.0/8` (refus de l'opérateur ou zone
    /// détournée) : aucune étiquette, à compter et signaler (plan §4.10).
    pub fn refused_dnsbl(&self) -> &[String] {
        &self.refused_dnsbl
    }

    /// Échéance de l'analyse dépassée ([`SpamInput::deadline`]) : étiquettes incomplètes, à
    /// compter et signaler.
    pub fn timed_out(&self) -> bool {
        self.timed_out
    }

    /// Score des étiquettes selon `table`.
    pub fn score(&self, table: &ScoreTable) -> Score {
        table.score(self.iter())
    }
}
