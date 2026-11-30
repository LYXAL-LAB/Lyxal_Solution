//! Tâches du worker (`fn::secrets_purge_due`, `fn::secrets_managed_token_activity`).

use lyxal_surreal::SurrealValue;

/// Paramètres de `fn::secrets_purge_due`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PurgeDueParams {
    /// Secrets purgés au plus (1000 au plus).
    pub limit: Option<i64>,
}

/// Paramètres de `fn::secrets_managed_token_activity`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct TokenActivityParams {
    /// Jetons résumés au plus (1000 au plus).
    pub limit: Option<i64>,
}

/// Résultat de `fn::secrets_managed_token_activity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct TokenActivityReport {
    /// Jetons dont le jour d'activité a été résumé au journal (`token.activity`).
    pub summarized: i64,
}

/// Résultat de `fn::secrets_purge_due`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct PurgeReport {
    /// Secrets purgés.
    pub purged: i64,
    /// Tickets de lecture échus retirés.
    pub tickets_removed: i64,
}
