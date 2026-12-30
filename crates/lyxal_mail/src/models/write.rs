// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture JMAP d'un compte (`fn::mail_email_create`, `_update`, `_destroy` et
//! `fn::mail_jmap_mailbox_*`). `if_state` : numéro d'état exigé, comparé dans la transaction.

use lyxal_surreal::SurrealValue;

use super::message::MessageCreateParams;
use super::types::MailRecordId;

/// Paramètres de `fn::mail_email_create`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmailCreateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Message à inscrire.
    pub message: MessageCreateParams,
}

/// Message inscrit.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct EmailCreatedRow {
    /// Identifiant JMAP.
    pub email_id: String,
    /// Fil.
    pub thread: String,
    /// Taille, en octets.
    pub size: i64,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}

/// Paramètres de `fn::mail_email_update` : même changement pour chaque message.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct EmailUpdateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Identifiants JMAP (1 à 50).
    pub emails: Vec<String>,
    /// Dossier d'arrivée (`mail_mailbox:<clé>`).
    pub mailbox: Option<String>,
    /// Mots-clés ajoutés.
    pub add: Option<Vec<String>>,
    /// Mots-clés retirés.
    pub remove: Option<Vec<String>>,
    /// Mots-clés qui remplacent les autres.
    pub replace: Option<Vec<String>>,
}

/// Résultat de `fn::mail_email_update`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct EmailUpdated {
    /// Messages dans l'état demandé.
    pub updated: Vec<String>,
    /// Inconnus dans ce compte.
    pub missing: Vec<String>,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}

/// Paramètres de `fn::mail_email_destroy`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EmailDestroyParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Identifiants JMAP (1 à 50).
    pub emails: Vec<String>,
}

/// Résultat de `fn::mail_email_destroy`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct EmailDestroyed {
    /// Messages effacés.
    pub destroyed: Vec<String>,
    /// Inconnus dans ce compte.
    pub missing: Vec<String>,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}

/// Paramètres de `fn::mail_jmap_mailbox_create`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapMailboxCreateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Nom.
    pub name: String,
    /// Parent (`mail_mailbox:<clé>`).
    pub parent: Option<String>,
    /// Rôle.
    pub role: Option<String>,
    /// Rang d'affichage.
    pub sort_order: i64,
    /// Dossier suivi.
    pub subscribed: bool,
}

/// Dossier créé.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct JmapMailboxCreated {
    /// Fiche.
    pub mailbox: MailRecordId,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}

/// Modification d'un dossier ; `None` : inchangé.
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct JmapMailboxChange {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Nom.
    pub name: Option<String>,
    /// Parent (`mail_mailbox:<clé>`).
    pub parent: Option<String>,
    /// Rôle.
    pub role: Option<String>,
    /// Rang d'affichage.
    pub sort_order: Option<i64>,
    /// `parent` (premier niveau) et `role` retirés.
    pub clear: Vec<String>,
    /// Dossier suivi.
    pub subscribed: Option<bool>,
}

/// Paramètres de `fn::mail_jmap_mailbox_update`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapMailboxUpdateParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Modifications (1 à 500), tout ou rien.
    pub updates: Vec<JmapMailboxChange>,
}

/// Résultat de `fn::mail_jmap_mailbox_update`.
#[derive(Debug, Clone, PartialEq, SurrealValue)]
pub struct JmapMailboxUpdated {
    /// Dossiers modifiés.
    pub mailboxes: Vec<MailRecordId>,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}

/// Paramètres de `fn::mail_jmap_mailbox_destroy`.
#[derive(Debug, Clone, SurrealValue)]
pub struct JmapMailboxDestroyParams {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// État exigé.
    pub if_state: Option<i64>,
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Effacer aussi ses messages.
    pub remove_messages: bool,
}

/// Résultat de `fn::mail_jmap_mailbox_destroy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct JmapMailboxDestroyed {
    /// Faux : une partie des messages est effacée, à rappeler.
    pub destroyed: bool,
    /// État avant l'écriture.
    pub old_state: i64,
    /// État après.
    pub new_state: i64,
}
