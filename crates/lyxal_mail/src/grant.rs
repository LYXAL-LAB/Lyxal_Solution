// SPDX-License-Identifier: AGPL-3.0-only

//! Preuve du contrôle des droits du titulaire sur un dossier (`fn::mail_mailbox_scope`) ou sur un
//! compte entier (`fn::mail_account_scope`), au nom de l'utilisateur : les lectures que la session
//! fait ensuite sous la session système de l'hôte ne sont offertes qu'avec elle, et seuls
//! [`MailboxGrant::check`] et [`AccountGrant::check`] la construisent.
//!
//! * index plein texte (décision du CTO après le sous-lot 9a) :
//!   [`SearchIndex::resolve`](crate::SearchIndex::resolve) → `fn::mail_search_text_resolve` ;
//! * clés des messages (décision du CTO du 2026-12-03) : [`MailboxGrant::keys`] →
//!   `fn::mail_message_keys` (`SORT`, `THREAD`, photographie de POP3) ;
//! * lecture et synchronisation JMAP (sous-lots 12a et 12c) : [`AccountGrant::scope`] →
//!   `fn::mail_jmap_states`, `fn::mail_jmap_mailboxes`, `fn::mail_email_get` et
//!   `fn::mail_thread_get`, [`AccountGrant::changes`] → `fn::mail_email_changes`, `fn::mail_thread_changes` et
//!   `fn::mail_mailbox_changes` ;
//! * recherche JMAP (sous-lot 12d) : [`AccountGrant::query`] → `fn::mail_email_query`, et
//!   [`SearchIndex::resolve_account`](crate::SearchIndex::resolve_account) →
//!   `fn::mail_search_account_resolve` ;
//! * écriture JMAP (sous-lot 12e) : `fn::mail_email_create`, `_update` et `_destroy`,
//!   `fn::mail_jmap_mailbox_*` et `fn::mail_upload_*`, avec le compte de la preuve ;
//! * absence et scripts par JMAP (sous-lot 12g) : `fn::mail_vacation_get`, `_set` et
//!   `fn::mail_jmap_sieve_*`, de même.
//!
//! Un seul `fn::mail_can` au nom de l'utilisateur par commande, par photographie ou par requête.
//! Les deux premières fonctions refusent toute autre identité que la session système et un dossier
//! d'un autre compte que celui contrôlé ; celles de JMAP filtrent chaque lecture et chaque écriture par compte.

use crate::error::MailResult;
use crate::models::{
    AccountScopeParams, EmailQueryParams, JmapChangesParams, MailRecordId, MailboxScopeParams,
    MessageKeysParams, SieveBounds, SyncPoint,
};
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

/// Compte contrôlé au nom de son titulaire.
#[derive(Clone)]
pub struct AccountGrant {
    account: MailRecordId,
    tenant: MailRecordId,
    name: Option<String>,
    max_message_bytes: u64,
    may_send: bool,
    read_only: bool,
    default_quota_bytes: Option<i64>,
    sieve: SieveBounds,
}

impl std::fmt::Debug for AccountGrant {
    /// Sans l'adresse du compte.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccountGrant")
            .field("account", &self.account)
            .field("tenant", &self.tenant)
            .finish_non_exhaustive()
    }
}

impl AccountGrant {
    /// Contrôle des droits du titulaire sur le compte (`mail_account:<clé>` ; `None` : celui de
    /// la session), au nom de l'utilisateur (`user` : sa session).
    ///
    /// # Errors
    ///
    /// `MAIL_ACCOUNT_NOT_FOUND` (compte invisible), `MAIL_PERMISSION_DENIED` (autre identité,
    /// administrateur compris).
    pub async fn check(user: &MailStore, account: Option<&str>) -> MailResult<Self> {
        let scope = user
            .account_scope(AccountScopeParams {
                account: account.map(str::to_string),
            })
            .await?;
        Ok(Self {
            account: scope.account,
            tenant: scope.tenant,
            name: scope.name,
            max_message_bytes: u64::try_from(scope.max_message_bytes).unwrap_or_default(),
            may_send: scope.may_send,
            read_only: scope.read_only,
            default_quota_bytes: scope.default_quota_bytes,
            sieve: scope.sieve,
        })
    }

    /// Limites des scripts Sieve du compte.
    pub fn sieve(&self) -> SieveBounds {
        self.sieve
    }

    /// Compte contrôlé.
    pub fn account(&self) -> &MailRecordId {
        &self.account
    }

    /// Organisation du compte.
    pub fn tenant(&self) -> &MailRecordId {
        &self.tenant
    }

    /// Adresse principale du compte : donnée personnelle, jamais journalisée.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Taille d'un message au plus, en octets.
    pub fn max_message_bytes(&self) -> u64 {
        self.max_message_bytes
    }

    /// La personne a le droit d'envoyer. Seulement pour l'annoncer : la base le contrôle à chaque
    /// envoi.
    pub fn may_send(&self) -> bool {
        self.may_send
    }

    /// Le compte n'accepte aucune écriture. Seulement pour l'annoncer, comme [`Self::may_send`].
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Limite de l'organisation, pour un compte sans limite propre.
    pub fn default_quota_bytes(&self) -> Option<i64> {
        self.default_quota_bytes
    }

    /// Paramètres d'une lecture de tout le compte ([`MailStore::jmap_states`],
    /// [`MailStore::jmap_mailboxes`]), à passer à la session système de l'hôte.
    pub fn scope(&self) -> AccountScopeParams {
        AccountScopeParams {
            account: Some(self.account.to_sql()),
        }
    }

    /// Paramètres d'une recherche dans le compte ([`MailStore::email_query`]), à compléter et à
    /// passer à la session système de l'hôte.
    pub fn query(&self) -> EmailQueryParams {
        EmailQueryParams {
            account: Some(self.account.to_sql()),
            ..EmailQueryParams::default()
        }
    }

    /// Paramètres d'un appel `/changes` depuis `point` ([`MailStore::email_changes`] et
    /// suivants), à passer à la session système de l'hôte.
    pub fn changes(&self, point: SyncPoint, limit: Option<i64>) -> JmapChangesParams {
        JmapChangesParams {
            account: Some(self.account.to_sql()),
            since: point.state,
            base: Some(point.base),
            limit,
        }
    }
}
