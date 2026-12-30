// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur JMAP du courrier (RFC 8620, 8621 et 9425), sans HTTP : l'hôte remet le corps d'une
//! requête et la session de base de la personne, et reçoit le corps de la réponse.
//!
//! * [`service`] : registre et exécution, neutres ;
//! * [`MailJmap`] : méthodes du courrier en lecture, recherche et contenus à télécharger.
//!
//! Écrit pour Lyxal depuis les RFC. Un seul contrôle du titulaire par requête
//! ([`AccountGrant::check`], au nom de la personne) ; toutes les lectures suivantes passent par la
//! session système de l'hôte et des fonctions qui filtrent par le compte contrôlé. Un identifiant
//! d'un autre compte répond exactement comme un identifiant inconnu.

mod blob;
mod email;
mod error;
mod filter;
mod objects;
mod query;
mod read;
pub mod service;
mod state;
mod text;

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use lyxal_mail_proto::jmap::core::error::{MethodError, MethodErrorKind};
use lyxal_mail_proto::jmap::core::fields::Fields;
use lyxal_mail_proto::jmap::core::request::CoreLimits;
use lyxal_mail_proto::jmap::core::session::Account;
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_mail_proto::jmap::mail::method::{MailCapability, MailMethod, MAIL, QUOTA};
use lyxal_mail_proto::jmap::mail::search::EmailSort;
use lyxal_surreal::SurrealPool;
use serde_json::{json, Value};
use surrealdb::types::RecordIdKey;

use crate::content::MailContent;
use crate::grant::AccountGrant;
use crate::models::MailRecordId;
use crate::search::SearchIndex;
use crate::store::MailStore;

pub use blob::Download;
use error::{method_error, unreadable};
use read::PreviewCache;
use service::{JmapScope, JmapService, Meter};

/// Cache d'aperçus d'un nœud, en octets (plan du lot 12, C4).
const PREVIEW_CACHE_BYTES: usize = 8 * 1024 * 1024;
/// Longueur d'un nom de dossier au plus, en octets : ce que `fn::mail_mailbox_create` admet.
const MAX_MAILBOX_NAME_BYTES: u64 = 255;

/// Méthodes du courrier servies par ce nœud.
#[derive(Clone)]
pub struct MailJmap(Arc<Inner>);

struct Inner {
    /// Session système de l'hôte.
    store: MailStore,
    content: MailContent,
    limits: CoreLimits,
    /// Index plein texte ; sans lui, une recherche dans le texte est refusée.
    search: Option<SearchIndex>,
    previews: PreviewCache,
}

impl MailJmap {
    /// Service sur la session système de l'hôte (`store`), ses fichiers (`content`) et l'index
    /// plein texte du nœud (`search`), s'il en a un.
    pub fn new(
        store: MailStore,
        content: MailContent,
        search: Option<SearchIndex>,
        limits: CoreLimits,
    ) -> Self {
        Self(Arc::new(Inner {
            store,
            content,
            limits,
            search,
            previews: PreviewCache::new(PREVIEW_CACHE_BYTES),
        }))
    }

    /// Contrôle le titulaire ; `None` sans compte de courrier utilisable par cette personne.
    async fn grant(&self, user: SurrealPool) -> Result<Option<(Id, AccountGrant)>, MethodError> {
        match AccountGrant::check(&MailStore::new(user), None).await {
            Ok(grant) => {
                let id = key(grant.account()).ok_or_else(|| unreadable("clé du compte"))?;
                Ok(Some((id, grant)))
            }
            Err(error)
                if matches!(
                    error.code().as_str(),
                    "MAIL_ACCOUNT_NOT_FOUND" | "MAIL_PERMISSION_DENIED"
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(method_error(error)),
        }
    }
}

/// Identifiant JMAP d'une fiche : sa clé.
fn key(record: &MailRecordId) -> Option<Id> {
    match &record.key {
        RecordIdKey::String(key) => Id::new(key.as_str()),
        _ => None,
    }
}

/// Identifiant JMAP d'un texte rangé.
fn id(text: String) -> Result<Id, MethodError> {
    Id::new(text).ok_or_else(|| unreadable("identifiant"))
}

/// Compte du titulaire pour la durée d'une requête.
struct MailScope {
    mail: Arc<Inner>,
    grant: AccountGrant,
    id: Id,
}

/// Méthodes en lecture et recherche (sous-lots 12c et 12d) ; les autres n'existent pas encore.
fn served(method: &str) -> Option<MailMethod> {
    MailMethod::parse(method).filter(|method| {
        matches!(
            method,
            MailMethod::MailboxGet
                | MailMethod::MailboxChanges
                | MailMethod::MailboxQuery
                | MailMethod::MailboxQueryChanges
                | MailMethod::ThreadGet
                | MailMethod::ThreadChanges
                | MailMethod::EmailGet
                | MailMethod::EmailChanges
                | MailMethod::EmailQuery
                | MailMethod::EmailQueryChanges
                | MailMethod::EmailParse
                | MailMethod::SearchSnippetGet
                | MailMethod::QuotaGet
                | MailMethod::QuotaChanges
                | MailMethod::QuotaQuery
                | MailMethod::QuotaQueryChanges
        )
    })
}

#[async_trait]
impl JmapService for MailJmap {
    fn capabilities(&self) -> BTreeMap<&'static str, Value> {
        BTreeMap::from([(MAIL, json!({})), (QUOTA, json!({}))])
    }

    fn method_capability(&self, method: &str) -> Option<&'static str> {
        served(method).map(MailMethod::capability)
    }

    async fn open(&self, user: SurrealPool) -> Result<Option<Box<dyn JmapScope>>, MethodError> {
        let opened = self.grant(user).await?;
        Ok(opened.map(|(id, grant)| -> Box<dyn JmapScope> {
            Box::new(MailScope {
                mail: Arc::clone(&self.0),
                grant,
                id,
            })
        }))
    }
}

#[async_trait]
impl JmapScope for MailScope {
    fn account_id(&self) -> &Id {
        &self.id
    }

    fn account(&self) -> Account {
        let mail = MailCapability {
            max_mailboxes_per_email: Some(1),
            max_mailbox_depth: None,
            max_size_mailbox_name: MAX_MAILBOX_NAME_BYTES,
            max_size_attachments_per_email: self.grant.max_message_bytes(),
            email_query_sort_options: EmailSort::PROPERTIES.to_vec(),
            // Aucune écriture avant le sous-lot 12e
            may_create_top_level_mailbox: false,
        };
        Account {
            name: self.grant.name().unwrap_or_default().to_owned(),
            is_personal: true,
            is_read_only: true,
            account_capabilities: BTreeMap::from([
                (MAIL, serde_json::to_value(mail).unwrap_or_default()),
                (QUOTA, json!({})),
            ]),
        }
    }

    async fn call(
        &self,
        method: &str,
        arguments: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        match served(method) {
            Some(MailMethod::MailboxGet) => self.mailbox_get(arguments).await,
            Some(MailMethod::MailboxChanges) => {
                self.changes(objects::Synced::Mailbox, arguments).await
            }
            Some(MailMethod::ThreadGet) => self.thread_get(arguments, meter).await,
            Some(MailMethod::ThreadChanges) => {
                self.changes(objects::Synced::Thread, arguments).await
            }
            Some(MailMethod::EmailGet) => self.email_get(arguments, meter).await,
            Some(MailMethod::EmailChanges) => self.changes(objects::Synced::Email, arguments).await,
            Some(MailMethod::MailboxQuery) => self.mailbox_query(arguments, meter).await,
            Some(MailMethod::MailboxQueryChanges) => self.mailbox_query_changes(arguments),
            Some(MailMethod::EmailQuery) => self.email_query(arguments, meter).await,
            Some(MailMethod::EmailQueryChanges) => self.email_query_changes(arguments, meter).await,
            Some(MailMethod::SearchSnippetGet) => self.snippet_get(arguments, meter).await,
            Some(MailMethod::EmailParse) => self.email_parse(arguments, meter).await,
            Some(MailMethod::QuotaGet) => self.quota_get(arguments).await,
            Some(MailMethod::QuotaChanges) => self.quota_changes(arguments).await,
            Some(MailMethod::QuotaQuery) => self.quota_query(arguments).await,
            Some(MailMethod::QuotaQueryChanges) => self.quota_query_changes(arguments),
            _ => Err(MethodErrorKind::UnknownMethod.into()),
        }
    }
}

/// Réponse d'une méthode en valeur JSON.
fn json_of(response: &impl serde::Serialize) -> Result<Value, MethodError> {
    serde_json::to_value(response).map_err(|_| MethodErrorKind::ServerFail.into())
}
