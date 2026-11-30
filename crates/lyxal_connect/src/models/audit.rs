//! Journal chaîné (`fn::connect_audit_list`, `fn::connect_audit_verify`).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectDatetime, ConnectValue};

/// Paramètres de `fn::connect_audit_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AuditListParams {
    /// Organisation ; `None` : installation.
    pub tenant: Option<String>,
    /// Action.
    pub action: Option<String>,
    /// Depuis.
    pub since: Option<ConnectDatetime>,
    /// Taille de la page.
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Entrée du journal.
#[derive(Debug, Clone, SurrealValue)]
pub struct AuditItem {
    /// Rang.
    pub seq: i64,
    /// Entrée : `{ seq, action, outcome, actor, target, details, at }`.
    pub event: ConnectValue,
    /// Empreinte.
    pub entry_hash: String,
    /// Écriture.
    pub created_at: ConnectDatetime,
}

/// Résultat de `fn::connect_audit_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AuditListResult {
    /// Page, les plus récentes d'abord.
    pub items: Vec<AuditItem>,
    /// Total.
    pub total: i64,
}

/// Paramètres de `fn::connect_audit_verify`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AuditVerifyParams {
    /// Organisation ; `None` : installation.
    pub tenant: Option<String>,
    /// Premier rang vérifié.
    pub from_seq: Option<i64>,
    /// Entrées au plus.
    pub limit: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_audit_verify`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AuditVerifyResult {
    /// Chaîne intacte.
    pub valid: bool,
    /// Entrées vérifiées.
    pub checked: i64,
    /// Premier rang en défaut.
    pub broken_at: Option<i64>,
    /// Accord avec la tête de chaîne.
    pub head_matches: bool,
    /// Plage allée jusqu'au bout.
    pub complete: bool,
}
