// SPDX-License-Identifier: AGPL-3.0-only

//! Preuve du contrôle des droits du titulaire sur un dossier (`fn::mail_mailbox_scope`, au nom
//! de l'utilisateur) : les lectures que la session fait ensuite sous la session système de l'hôte
//! ne sont offertes qu'avec elle, et seul [`MailboxGrant::check`] la construit.
//!
//! * index plein texte (décision du CTO après le sous-lot 9a) :
//!   [`SearchIndex::resolve`](crate::SearchIndex::resolve) → `fn::mail_search_text_resolve` ;
//! * clés des messages (décision du CTO du 2026-12-03) : [`MailboxGrant::keys`] →
//!   `fn::mail_message_keys` (`SORT`, `THREAD`, photographie de POP3).
//!
//! Un seul `fn::mail_can` par commande ou par photographie ; ces deux fonctions refusent toute
//! autre identité que la session système et un dossier d'un autre compte que celui contrôlé.

use crate::error::MailResult;
use crate::models::{MailRecordId, MailboxScopeParams, MessageKeysParams};
use crate::store::MailStore;
use lyxal_surreal::ToSql;

/// Dossier contrôlé au nom de son titulaire.
#[derive(Debug, Clone)]
pub struct MailboxGrant {
    mailbox: MailRecordId,
    account: MailRecordId,
    tenant: MailRecordId,
}

impl MailboxGrant {
    /// Contrôle des droits du titulaire sur le dossier (`mailbox` : `mail_mailbox:<clé>`), au nom
    /// de l'utilisateur (`user` : sa session) : le seul contrôle `fn::mail_can` d'une recherche
    /// dans l'index ou d'une lecture des clés.
    ///
    /// # Errors
    ///
    /// `MAIL_MAILBOX_NOT_FOUND` (dossier invisible), `MAIL_PERMISSION_DENIED` (autre identité).
    pub async fn check(user: &MailStore, mailbox: &str) -> MailResult<Self> {
        let scope = user
            .mailbox_scope(MailboxScopeParams {
                mailbox: mailbox.to_string(),
            })
            .await?;
        Ok(Self {
            mailbox: scope.mailbox,
            account: scope.account,
            tenant: scope.tenant,
        })
    }

    /// Dossier contrôlé.
    pub fn mailbox(&self) -> &MailRecordId {
        &self.mailbox
    }

    /// Compte du dossier.
    pub fn account(&self) -> &MailRecordId {
        &self.account
    }

    /// Organisation du compte.
    pub fn tenant(&self) -> &MailRecordId {
        &self.tenant
    }

    /// Paramètres de `fn::mail_message_keys` pour ce dossier (dossier et compte posés ; sélection
    /// à compléter), à passer à la session système de l'hôte
    /// ([`MailStore::message_keys_sort`] et suivants).
    pub fn keys(&self) -> MessageKeysParams {
        MessageKeysParams {
            mailbox: self.mailbox.to_sql(),
            account: self.account.to_sql(),
            ..MessageKeysParams::default()
        }
    }
}
