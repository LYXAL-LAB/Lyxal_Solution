// SPDX-License-Identifier: AGPL-3.0-only

//! Classifieur anti-spam (sous-lot 11d, plan du lot 11, §4.4) : jetons d'un message, traits
//! hachés à clé, modèle appris par FTRL-Proximal, porté de Stalwart (option AGPL).
//!
//! ```text
//! message ──► MessageTokens ──(clé de l'organisation)──► MessageFeatures ──► Classifier ──► probabilité
//!                                                              │
//!                                                              └──► Trainer (échantillons étiquetés)
//! ```
//!
//! * [`MessageTokens`] : mots (racines), adresses, liens, nombres, types de parties, chacun sous
//!   son emplacement ; ne sortent jamais de la mémoire du nœud.
//! * [`MessageFeatures`] : une empreinte à clé de 64 bits et un poids par jeton. La clé et la
//!   fonction HMAC appartiennent à l'appelant (décision J16) : ce crate n'a aucune cryptographie.
//!   Chaque jeton compte deux fois, pour l'organisation et pour le compte.
//! * [`Trainer`] et [`Classifier`] : état complet pour apprendre, poids seuls pour juger.
//!
//! Aucune entrée-sortie, aucune horloge, aucun hasard : un même lot donne toujours le même
//! modèle. L'appelant exécute tout hors de la boucle asynchrone.

mod features;
mod ftrl;
mod stopwords;
mod tokens;

pub use features::MessageFeatures;
pub use ftrl::{epochs, BaseScore, Classifier, ModelError, Trainer, TrainingSample, MODEL_BITS};
pub use tokens::{MessageTokens, MAX_TOKENS};

use super::context::SpamContext;
use super::{analysis, MessageTexts, RuleSet, SpamInput};
use mail_parser::Message;

impl MessageTokens {
    /// Jetons d'un message à apprendre : lecture du message, de ses adresses et de ses liens
    /// seulement (aucune étiquette, aucune question). `input` porte ce que l'échantillon garde
    /// de la réception : expéditeur de l'enveloppe, nom annoncé, nom inverse, DMARC.
    pub fn read<'x>(
        rules: &'x RuleSet,
        message: &'x Message<'x>,
        texts: &'x MessageTexts<'x>,
        input: SpamInput<'x>,
    ) -> Self {
        let mut ctx = SpamContext::new(rules, message, texts, input);
        analysis::domain::analyze_domain(&mut ctx);
        analysis::url::analyze_url(&mut ctx);
        Self::collect(&ctx)
    }
}
