// SPDX-License-Identifier: AGPL-3.0-only

//! Dossiers (`fn::mail_mailbox_*`).

use lyxal_surreal::SurrealValue;

use super::types::{MailDatetime, MailRecordId};

/// Dossier d'un compte et ses compteurs.
#[derive(Debug, Clone, SurrealValue)]
pub struct Mailbox {
    /// Fiche.
    pub id: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Compte.
    pub account: MailRecordId,
    /// Dossier parent.
    pub parent: Option<MailRecordId>,
    /// Nom (segment).
    pub name: String,
    /// Chemin complet (`/`).
    pub path: String,
    /// Rôle `SPECIAL-USE` (`inbox`, `drafts`, `sent`, `junk`, `trash`, `archive`).
    pub role: Option<String>,
    /// Ordre d'affichage.
    pub sort_order: i64,
    /// `UIDVALIDITY`.
    pub uid_validity: i64,
    /// Prochain UID.
    pub uid_next: i64,
    /// Numéro de modification du dernier changement du dossier lui-même.
    pub modseq: i64,
    /// `HIGHESTMODSEQ`.
    pub highest_modseq: i64,
    /// Numéro de modification de la création du dossier.
    pub create_modseq: i64,
    /// Numéro de modification du dernier changement des quatre compteurs de JMAP ci-dessous.
    pub counters_modseq: i64,
    /// Messages sans `\Deleted` (`totalEmails` de JMAP).
    pub visible_total: i64,
    /// Messages non lus, sans brouillon ni `\Deleted` (`unreadEmails` de JMAP).
    pub unread: i64,
    /// Fils qui ont au moins un message sans `\Deleted` ici (`totalThreads` de JMAP).
    pub total_threads: i64,
    /// Fils montrés non lus ici (`unreadThreads` de JMAP, RFC 8621 §2).
    pub unread_threads: i64,
    /// Messages.
    pub total: i64,
    /// Messages non lus.
    pub unseen: i64,
    /// Messages `\Deleted` (`STATUS DELETED`).
    pub deleted_count: i64,
    /// Volume, en octets.
    pub size: i64,
    /// Mots-clés en usage dans le dossier (`FLAGS`, `PERMANENTFLAGS`), en minuscules, triés.
    pub keywords: Vec<String>,
    /// Limite des mots-clés du dossier atteinte : aucun mot-clé nouveau (`\*` retiré de
    /// `PERMANENTFLAGS`) ; rendu par `fn::mail_mailbox_get` et `fn::mail_mailbox_list`, absent
    /// des résultats de création et de modification.
    pub keywords_full: Option<bool>,
    /// Création.
    pub created_at: MailDatetime,
    /// Dernière modification.
    pub updated_at: MailDatetime,
}

/// Paramètres de `fn::mail_mailbox_create` : un nom (et son parent), ou un chemin complet.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct MailboxCreateParams {
    /// Compte (absent : celui du parent, sinon celui de la session).
    pub account: Option<String>,
    /// Nom (segment du chemin).
    pub name: Option<String>,
    /// Dossier parent.
    pub parent: Option<String>,
    /// Chemin complet (`/`, 16 niveaux au plus) : parents manquants créés dans la même
    /// transaction (`CREATE` d'IMAP) ; exclusif de `name` et `parent`.
    pub path: Option<String>,
    /// Rôle (`drafts`, `sent`, `junk`, `trash`, `archive`), posé sur le dernier dossier.
    pub role: Option<String>,
}

/// Paramètres de `fn::mail_mailbox_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MailboxRefParams {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
}

/// Paramètres de `fn::mail_mailbox_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct MailboxListParams {
    /// Compte (absent : celui de la session).
    pub account: Option<String>,
}

/// Paramètres de `fn::mail_mailbox_update` : un champ absent est conservé.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct MailboxUpdateParams {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Nouveau nom.
    pub name: Option<String>,
    /// Nouveau parent.
    pub parent: Option<String>,
    /// Nouveau chemin complet (renommage et déplacement en un appel, parents manquants créés :
    /// `RENAME` d'IMAP) ; exclusif de `name`, `parent` et de l'effacement du parent.
    pub path: Option<String>,
    /// Rôle.
    pub role: Option<String>,
    /// Ordre d'affichage.
    pub sort_order: Option<i64>,
    /// Champs à effacer (`parent`, `role`).
    pub clear: Vec<String>,
}

/// Paramètres de `fn::mail_mailbox_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MailboxDeleteParams {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Effacer aussi ses messages (5 000 au plus ; au-delà, vider d'abord par
    /// `fn::mail_message_expunge` en mode `all`).
    pub remove_messages: bool,
}

/// Résultat de `fn::mail_mailbox_delete`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct MailboxDeleted {
    /// Dossier supprimé.
    pub deleted: bool,
    /// Messages effacés avec lui.
    pub expunged: i64,
}

/// Paramètres de `fn::mail_mailbox_scope`.
#[derive(Debug, Clone, SurrealValue)]
pub struct MailboxScopeParams {
    /// Dossier (`mail_mailbox:<clé>`).
    pub mailbox: String,
}

/// Résultat de `fn::mail_mailbox_scope` : dossier contrôlé au nom du titulaire
/// ([`crate::MailboxGrant`]).
#[derive(Debug, Clone, SurrealValue)]
pub struct MailboxScope {
    /// Dossier.
    pub mailbox: MailRecordId,
    /// Compte du dossier.
    pub account: MailRecordId,
    /// Organisation.
    pub tenant: MailRecordId,
    /// Prochain UID.
    pub uid_next: i64,
}
