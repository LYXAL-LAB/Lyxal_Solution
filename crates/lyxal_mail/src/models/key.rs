// SPDX-License-Identifier: AGPL-3.0-only

//! Enveloppes du courrier rescellées après la rotation de la clé « fichiers » (`fn::mail_key_*`).
//! Structures internes : jamais publiques, `Debug` masqué (§12.3).

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Paramètres de `fn::mail_key_reseal_list`.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct KeyResealListParams {
    pub(crate) tenant: String,
    pub(crate) key_id: String,
    pub(crate) retired_at: MailDatetime,
    pub(crate) after: Option<String>,
    pub(crate) limit: i64,
}

/// Clé de recherche d'un compte à resceller.
#[derive(Clone, SurrealValue)]
pub(crate) struct KeyResealAccount {
    pub(crate) id: MailRecordId,
    pub(crate) sealed: String,
}

/// Résultat de `fn::mail_key_reseal_list`.
#[derive(Clone, SurrealValue)]
pub(crate) struct KeyResealList {
    pub(crate) accounts: Vec<KeyResealAccount>,
    /// Clé de hachage de l'anti-spam.
    pub(crate) model: Option<String>,
    /// Une enveloppe scellée juste avant la rotation peut encore être posée.
    pub(crate) waiting: bool,
}

impl std::fmt::Debug for KeyResealList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyResealList")
            .field("accounts", &self.accounts.len())
            .field("model", &self.model.is_some())
            .field("waiting", &self.waiting)
            .finish()
    }
}

/// Paramètres de `fn::mail_key_reseal`.
#[derive(Clone, SurrealValue)]
pub(crate) struct KeyResealParams {
    pub(crate) tenant: String,
    /// Compte ; absent : clé de hachage de l'anti-spam.
    pub(crate) account: Option<String>,
    pub(crate) expected_key_id: String,
    pub(crate) sealed: String,
    pub(crate) key_id: String,
}

/// Résultat de `fn::mail_key_reseal`.
#[derive(Debug, Clone, Copy, SurrealValue)]
pub(crate) struct KeyResealed {
    pub(crate) resealed: bool,
}
