// SPDX-License-Identifier: AGPL-3.0-only

//! Abonnements IMAP (`fn::mail_subscription_*`, lot 8, décision I10).

use lyxal_surreal::SurrealValue;

/// Paramètres de `fn::mail_subscription_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SubscriptionListParams {
    /// Compte (absent : celui de la session).
    pub account: Option<String>,
}

/// Chemin abonné.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct Subscription {
    /// Chemin, tel que rangé (INBOX quelle que soit la casse demandée).
    pub path: String,
    /// Le dossier existe (faux : `\NonExistent` de `LIST (SUBSCRIBED)`).
    pub exists: bool,
}

/// Résultat de `fn::mail_subscription_list` : abonnements triés par chemin, 2 000 au plus.
#[derive(Debug, Clone, SurrealValue)]
pub struct SubscriptionPage {
    /// Abonnements.
    pub items: Vec<Subscription>,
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
