// SPDX-License-Identifier: AGPL-3.0-only

//! Synchronisation JMAP d'un compte (`fn::mail_account_scope`, `fn::mail_jmap_states`,
//! `fn::mail_email_changes`, `fn::mail_thread_changes`, `fn::mail_mailbox_changes`).

// `Value` : nommé par le code dérivé des types aplatis (`flatten`)
use lyxal_surreal::{SurrealValue, Value};

use super::types::MailRecordId;

/// Paramètres de `fn::mail_account_scope` et de `fn::mail_jmap_states`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountScopeParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
}

/// Résultat de `fn::mail_account_scope`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountScope {
    /// Compte contrôlé.
    pub account: MailRecordId,
    /// Organisation du compte.
    pub tenant: MailRecordId,
}

/// États JMAP d'un compte : numéro de modification du dernier changement de chaque type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct JmapStates {
    /// Dossiers, compteurs compris (`Mailbox`).
    pub mailbox: i64,
    /// Messages (`Email`).
    pub email: i64,
    /// Fils (`Thread`).
    pub thread: i64,
    /// Messages remis (`EmailDelivery`).
    pub delivery: i64,
}

/// Point d'une synchronisation : tout est rendu jusqu'à `state`, et le client tenait `base`
/// quand il a commencé. Les deux nombres diffèrent seulement entre deux pages d'une même
/// synchronisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncPoint {
    /// Numéro jusqu'auquel tout est rendu (`since` de l'appel suivant).
    pub state: i64,
    /// État de départ du client, qui juge « créé » ou « modifié ».
    pub base: i64,
}

impl SyncPoint {
    /// Point d'un client à jour à l'état `state`.
    pub fn at(state: i64) -> Self {
        Self { state, base: state }
    }
}

/// Paramètres des fonctions `/changes`. Construits par
/// [`AccountGrant::changes`](crate::AccountGrant::changes).
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapChangesParams {
    /// Compte (`mail_account:<clé>` ; absent : celui de la session).
    pub account: Option<String>,
    /// Numéro jusqu'auquel tout est déjà rendu.
    pub since: i64,
    /// État de départ de la synchronisation (absent : `since`).
    pub base: Option<i64>,
    /// Changements au plus (500 par défaut, 5 000 au plus).
    pub limit: Option<i64>,
}

/// Changements de messages (identifiants `email_id`) ou de fils depuis un état. Les trois listes
/// n'ont aucun identifiant commun.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct JmapChanges {
    /// Créés ; un client peut en connaître déjà un (rendu par la page précédente, puis modifié).
    pub created: Vec<String>,
    /// Modifiés.
    pub updated: Vec<String>,
    /// Détruits ; un client peut ne pas les connaître.
    pub destroyed: Vec<String>,
    /// Numéro jusqu'auquel tout est rendu.
    pub state: i64,
    /// État de départ, à renvoyer avec `state` tant que `more` est vrai.
    pub base: i64,
    /// D'autres changements suivent.
    pub more: bool,
}

impl JmapChanges {
    /// Point de l'appel suivant.
    pub fn next(&self) -> SyncPoint {
        SyncPoint {
            state: self.state,
            base: self.base,
        }
    }
}

/// Changements de dossiers (clés de `mail_mailbox`) depuis un état.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct MailboxChanges {
    /// Changements.
    #[surreal(flatten)]
    pub changes: JmapChanges,
    /// Vrai si seuls les compteurs des dossiers modifiés ont changé (`updatedProperties`).
    pub counters_only: bool,
}
