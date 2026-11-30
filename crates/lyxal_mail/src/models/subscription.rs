// SPDX-License-Identifier: AGPL-3.0-only

//! Abonnements IMAP (`fn::mail_subscription_*`, lot 8, décision I10).

use lyxal_surreal::SurrealValue;

/// Paramètres de `fn::mail_subscription_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SubscriptionListParams {
    /// Compte (absent : celui de la session).
    pub account: Option<String>,
    /// Curseur : chemin du dernier abonnement de la page précédente.
    pub after: Option<String>,
    /// Abonnements au plus (1 000 par défaut, 2 000 au plus).
    pub limit: Option<i64>,
}

/// Chemin abonné.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct Subscription {
    /// Chemin, tel que rangé (INBOX quelle que soit la casse demandée).
    pub path: String,
    /// Le dossier existe (faux : `\NonExistent` de `LIST (SUBSCRIBED)`).
    pub exists: bool,
}

/// Résultat de `fn::mail_subscription_list` : une page d'abonnements triés par chemin.
///
/// Les abonnements des dossiers créés ne sont pas bornés par la limite des abonnements demandés :
/// un appelant qui veut tous les abonnements (`LSUB`, `LIST (SUBSCRIBED)`) suit `next`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SubscriptionPage {
    /// Abonnements.
    pub items: Vec<Subscription>,
    /// Curseur de la page suivante (`after`), absent à la fin.
    pub next: Option<String>,
}

/// Paramètres de `fn::mail_subscription_set` (idempotente).
#[derive(Debug, Clone, SurrealValue)]
pub struct SubscriptionSetParams {
    /// Chemin, existant ou non.
    pub path: String,
    /// Abonner (vrai) ou désabonner (faux).
    pub subscribed: bool,
    /// Compte (absent : celui de la session).
    pub account: Option<String>,
}

/// Résultat de `fn::mail_subscription_set`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SubscriptionState {
    /// Chemin, tel que rangé.
    pub path: String,
    /// Abonné après l'appel.
    pub subscribed: bool,
}
