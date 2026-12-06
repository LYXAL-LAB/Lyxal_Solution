// SPDX-License-Identifier: AGPL-3.0-only

//! MTA-STS (`fn::mail_sts_*`, sous-lot 7b) : cache partagé des politiques des domaines
//! destinataires et politique servie de nos domaines.

use lyxal_surreal::SurrealValue;

use super::types::MailDatetime;

/// Paramètres de `fn::mail_sts_policy_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct StsPolicyGetParams {
    /// Domaines destinataires (1 à 100).
    pub domains: Vec<String>,
}

/// Politique en cache encore valide.
#[derive(Debug, Clone, SurrealValue)]
pub struct StsStoredPolicy {
    /// Domaine, en minuscules.
    pub domain: String,
    /// Identifiant `id=` du TXT lu avec la politique.
    pub txt_id: String,
    /// Mode : `enforce`, `testing` ou `none`.
    pub mode: String,
    /// Motifs `mx`.
    pub mx: Vec<String>,
    /// Durée de vie annoncée, en secondes.
    pub max_age: i64,
    /// Dernière lecture réussie.
    pub fetched_at: MailDatetime,
    /// Fin de validité.
    pub expires_at: MailDatetime,
}

/// Résultat de `fn::mail_sts_policy_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct StsPolicies {
    /// Politiques valides (un domaine sans politique valide est absent).
    pub policies: Vec<StsStoredPolicy>,
}

/// Paramètres de `fn::mail_sts_policy_store` : politique lue (`txt_id`, `mode`, `mx`, `max_age`)
/// ou échec de lecture (`error`).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct StsPolicyStoreParams {
    /// Domaine destinataire.
    pub domain: String,
    /// Identifiant `id=` du TXT.
    pub txt_id: Option<String>,
    /// Mode.
    pub mode: Option<String>,
    /// Motifs `mx` (32 au plus).
    pub mx: Option<Vec<String>>,
    /// Durée de vie, en secondes.
    pub max_age: Option<i64>,
    /// Type de l'échec de lecture (RFC 8460) : `sts-policy-fetch-error`, `sts-policy-invalid`,
    /// `sts-webpki-invalid`.
    pub error: Option<String>,
}

/// Résultat de `fn::mail_sts_policy_store`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct StsPolicyStoreResult {
    /// Politique rangée.
    pub stored: bool,
    /// Politique nouvelle ou différente de celle du cache.
    pub changed: bool,
}

/// Paramètres de `fn::mail_sts_due`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct StsDueParams {
    /// Domaines rendus et politiques retirées au plus (100 par défaut).
    pub limit: Option<i64>,
}

/// Résultat de `fn::mail_sts_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct StsDue {
    /// Domaines dont la politique expire dans les 24 heures.
    pub refresh: Vec<String>,
    /// Politiques expirées depuis plus de 7 jours retirées.
    pub expired: i64,
}

/// Paramètres de `fn::mail_sts_policy_serve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct StsServeParams {
    /// Nom demandé (`mta-sts.<domaine>`).
    pub host: String,
    /// MX publiés par l'hôte (1 à 5).
    pub mx: Vec<String>,
}

/// Résultat de `fn::mail_sts_policy_serve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct StsServed {
    /// Texte de la politique.
    pub body: String,
    /// Durée de vie, en secondes.
    pub max_age: i64,
}
