// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur JMAP du courrier (RFC 8620, 8621, 9425 et 9661), sans HTTP : l'hôte remet le corps d'une
//! requête et la session de base de la personne, et reçoit le corps de la réponse.
//!
//! Registre et exécution : [`lyxal_jmap::service`]. Ici, [`MailJmap`] : méthodes du courrier,
//! contenus à télécharger et fichiers téléversés.
//!
//! Écrit pour Lyxal depuis les RFC. Un seul contrôle du titulaire par requête
//! ([`AccountGrant::check`], au nom de la personne) ; toutes les opérations suivantes passent par la
//! session système de l'hôte et des fonctions qui filtrent par le compte contrôlé. Un identifiant
//! d'un autre compte répond exactement comme un identifiant inconnu.

mod blob;
mod compose;
mod email;
mod email_set;
mod error;
mod filter;
mod identity;
mod mailbox_set;
mod metrics;
mod objects;
pub mod push;
mod push_subscription;
mod query;
mod read;
mod set;
mod sieve;
mod state;
mod submission;
mod text;
mod upload;
mod vacation;

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use lyxal_jmap::error::{MethodError, MethodErrorKind};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::method::CoreMethod;
use lyxal_jmap::request::CoreLimits;
use lyxal_jmap::service::{Call, Download, JmapScope, JmapService, Login, Meter};
use lyxal_jmap::session::{Account, VapidCapability, CORE, WEBPUSH_VAPID};
use lyxal_jmap::subscription::PushSubscriptions;
use lyxal_jmap::types::Id;
use lyxal_mail_proto::jmap::mail::method::{
    MailCapability, MailMethod, SieveCapability, SieveServerCapability, SubmissionCapability, MAIL,
    QUOTA, SIEVE, SUBMISSION, VACATION_RESPONSE,
};
use lyxal_mail_proto::jmap::mail::search::EmailSort;
use lyxal_mail_proto::jmap::mail::sieve::MAX_SCRIPT_NAME_BYTES;
use lyxal_mail_proto::sieve::Profile;
use lyxal_storage::ContentScanner;
use lyxal_surreal::{SurrealPool, ToSql};
use serde_json::{json, Value};
use surrealdb::types::RecordIdKey;

use crate::content::MailContent;
use crate::delivery::AntivirusStage;
use crate::grant::AccountGrant;
use crate::ingest::MailIngest;
use crate::login::MAILBOX_PERMISSION;
use crate::models::MailRecordId;
use crate::net::MemoryBudget;
use crate::push::PushService;
use crate::search::SearchIndex;
use crate::store::MailStore;

use error::{method_error, unreadable};
use metrics::SendingMetrics;
use read::PreviewCache;
pub use upload::UploadError;

/// Cache d'aperçus d'un nœud, en octets.
const PREVIEW_CACHE_BYTES: usize = 8 * 1024 * 1024;
/// Longueur d'un nom de dossier au plus, en octets : ce que `fn::mail_mailbox_create` admet.
const MAX_MAILBOX_NAME_BYTES: u64 = 255;
/// Départ différé au plus, en secondes : 30 jours, comme `fn::mail_submission_begin`.
const MAX_DELAYED_SEND: u64 = 2_592_000;

/// Méthodes du courrier servies par ce nœud.
#[derive(Clone)]
pub struct MailJmap(Arc<Inner>);

/// Ce que l'hôte remet au courrier.
pub struct MailParts {
    /// Session système de l'hôte.
    pub store: MailStore,
    /// Fichiers lus.
    pub content: MailContent,
    /// Fichiers écrits et envois mis en file.
    pub ingest: MailIngest,
    /// Index plein texte ; sans lui, une recherche dans le texte est refusée.
    pub search: Option<SearchIndex>,
    /// Antivirus des messages envoyés, le même qu'aux ports 587 et 465.
    pub scanner: Option<Arc<dyn ContentScanner>>,
    /// Nom de l'hôte, pour les en-têtes ajoutés aux messages envoyés.
    pub hostname: String,
    /// Les filtres sont exécutés à la réception : absence et scripts servis.
    pub filters: bool,
    /// Notifications application fermée ; sans elles, ni capacité ni abonnement.
    pub push: Option<PushService>,
}

struct Inner {
    /// Session système de l'hôte.
    store: MailStore,
    content: MailContent,
    ingest: MailIngest,
    /// Budget du nœud : messages en préparation et fichiers téléversés.
    memory: MemoryBudget,
    limits: CoreLimits,
    /// Index plein texte ; sans lui, une recherche dans le texte est refusée.
    search: Option<SearchIndex>,
    previews: PreviewCache,
    antivirus: AntivirusStage,
    hostname: String,
    filters: bool,
    push: Option<PushService>,
    sending: SendingMetrics,
}

impl MailJmap {
    /// Service sur ce que l'hôte lui remet, dans le budget de mémoire du nœud.
    pub fn new(parts: MailParts, memory: MemoryBudget, limits: CoreLimits) -> Self {
        Self(Arc::new(Inner {
            store: parts.store,
            content: parts.content,
            ingest: parts.ingest,
            memory,
            limits,
            search: parts.search,
            previews: PreviewCache::new(PREVIEW_CACHE_BYTES),
            antivirus: AntivirusStage::new(parts.scanner),
            hostname: parts.hostname,
            filters: parts.filters,
            push: parts.push,
            sending: SendingMetrics::default(),
        }))
    }

    /// Mesures des envois du nœud, sans adresse ni compte.
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        self.0.sending.snapshot()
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

    fn scope(&self, login: Login, id: Id, grant: AccountGrant) -> MailScope {
        MailScope {
            mail: Arc::clone(&self.0),
            login,
            grant,
            id,
        }
    }
}

/// Identifiant JMAP d'une fiche : sa clé.
pub(crate) fn key(record: &MailRecordId) -> Option<Id> {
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
    /// La personne : contrôle d'un second compte (`/copy`), et ses abonnements.
    login: Login,
    grant: AccountGrant,
    id: Id,
}

impl MailScope {
    /// Compte d'origine d'une copie, contrôlé comme le premier. Inconnu ou d'autrui :
    /// `fromAccountNotFound`.
    async fn other_account(&self, account: &Id) -> Result<Self, MethodError> {
        let record = MailRecordId::new("mail_account", account.as_str()).to_sql();
        let user = MailStore::new(self.login.client.clone());
        match AccountGrant::check(&user, Some(&record)).await {
            Ok(grant) => Ok(Self {
                mail: Arc::clone(&self.mail),
                login: self.login.clone(),
                grant,
                id: account.clone(),
            }),
            Err(error) => {
                let error = method_error(error);
                Err(match error.kind {
                    MethodErrorKind::AccountNotFound => MethodErrorKind::FromAccountNotFound.into(),
                    _ => error,
                })
            }
        }
    }
}

/// Méthode du courrier servie. `filters` : le nœud exécute les filtres ; sans eux, ni absence ni
/// scripts : une absence que personne n'enverrait n'est jamais acceptée.
fn served(method: &str, filters: bool) -> Option<MailMethod> {
    MailMethod::parse(method)
        .filter(|method| filters || !matches!(method.capability(), VACATION_RESPONSE | SIEVE))
}

#[async_trait]
impl JmapService for MailJmap {
    fn permission(&self) -> &'static str {
        MAILBOX_PERMISSION
    }

    fn capabilities(&self) -> BTreeMap<&'static str, Value> {
        let mut capabilities = BTreeMap::from([
            (MAIL, json!({})),
            (QUOTA, json!({})),
            (SUBMISSION, json!({})),
        ]);
        if self.0.filters {
            // Sans numéro de version, comme ManageSieve
            let sieve = SieveServerCapability {
                implementation: "Lyxal".to_owned(),
            };
            let sieve = serde_json::to_value(sieve).unwrap_or_default();
            capabilities.extend([(VACATION_RESPONSE, json!({})), (SIEVE, sieve)]);
        }
        if let Some(application_server_key) = self.0.push.as_ref().and_then(PushService::public_key)
        {
            let vapid = VapidCapability {
                application_server_key,
            };
            let vapid = serde_json::to_value(vapid).unwrap_or_default();
            capabilities.insert(WEBPUSH_VAPID, vapid);
        }
        capabilities
    }

    fn method_capability(&self, method: &str) -> Option<&'static str> {
        // Les fichiers téléversés sont au courrier
        if CoreMethod::parse(method) == Some(CoreMethod::BlobCopy) {
            return Some(CORE);
        }
        served(method, self.0.filters).map(MailMethod::capability)
    }

    async fn open(&self, login: Login) -> Result<Vec<Box<dyn JmapScope>>, MethodError> {
        let opened = self.grant(login.client.clone()).await?;
        Ok(opened
            .into_iter()
            .map(|(id, grant)| -> Box<dyn JmapScope> {
                Box::new(self.scope(login.clone(), id, grant))
            })
            .collect())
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
            may_create_top_level_mailbox: true,
        };
        let mut account_capabilities = BTreeMap::from([
            (MAIL, serde_json::to_value(mail).unwrap_or_default()),
            (QUOTA, json!({})),
        ]);
        if self.grant.may_send() {
            let submission = SubmissionCapability {
                max_delayed_send: MAX_DELAYED_SEND,
                submission_extensions: ["FUTURERELEASE", "SIZE", "DSN", "REQUIRETLS"]
                    .map(|extension| (extension, Vec::new()))
                    .into(),
            };
            let submission = serde_json::to_value(submission).unwrap_or_default();
            account_capabilities.insert(SUBMISSION, submission);
        }
        if self.mail.filters {
            let bounds = self.grant.sieve();
            let bound = |bound: i64| Some(u64::try_from(bound).unwrap_or_default());
            let sieve = SieveCapability {
                max_size_script_name: MAX_SCRIPT_NAME_BYTES as u64,
                max_size_script: bound(bounds.max_script_bytes),
                max_number_scripts: bound(bounds.max_scripts),
                max_number_redirects: bound(bounds.max_redirects),
                sieve_extensions: Profile::lyxal().extensions(),
                notification_methods: None,
                external_lists: None,
            };
            let sieve = serde_json::to_value(sieve).unwrap_or_default();
            account_capabilities.extend([(VACATION_RESPONSE, json!({})), (SIEVE, sieve)]);
        }
        Account {
            name: self.grant.name().unwrap_or_default().to_owned(),
            is_personal: true,
            is_read_only: self.grant.is_read_only(),
            account_capabilities,
        }
    }

    async fn call(
        &self,
        method: &str,
        arguments: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        if CoreMethod::parse(method) == Some(CoreMethod::BlobCopy) {
            return self.blob_copy(arguments, call.meter).await;
        }
        let meter = &mut *call.meter;
        match served(method, self.mail.filters) {
            Some(MailMethod::MailboxGet) => self.mailbox_get(arguments, meter).await,
            Some(MailMethod::MailboxChanges) => {
                self.changes(objects::Synced::Mailbox, arguments, meter)
                    .await
            }
            Some(MailMethod::ThreadGet) => self.thread_get(arguments, meter).await,
            Some(MailMethod::ThreadChanges) => {
                self.changes(objects::Synced::Thread, arguments, meter)
                    .await
            }
            Some(MailMethod::EmailGet) => self.email_get(arguments, meter).await,
            Some(MailMethod::EmailChanges) => {
                self.changes(objects::Synced::Email, arguments, meter).await
            }
            Some(MailMethod::MailboxQuery) => self.mailbox_query(arguments, meter).await,
            Some(MailMethod::MailboxQueryChanges) => self.mailbox_query_changes(arguments),
            Some(MailMethod::EmailQuery) => self.email_query(arguments, meter).await,
            Some(MailMethod::EmailQueryChanges) => self.email_query_changes(arguments, meter).await,
            Some(MailMethod::SearchSnippetGet) => self.snippet_get(arguments, meter).await,
            Some(MailMethod::EmailParse) => self.email_parse(arguments, meter).await,
            Some(MailMethod::QuotaGet) => self.quota_get(arguments, meter).await,
            Some(MailMethod::QuotaChanges) => self.quota_changes(arguments).await,
            Some(MailMethod::QuotaQuery) => self.quota_query(arguments).await,
            Some(MailMethod::QuotaQueryChanges) => self.quota_query_changes(arguments),
            Some(MailMethod::MailboxSet) => self.mailbox_set(arguments, call).await,
            Some(MailMethod::EmailSet) => self.email_set(arguments, call).await,
            Some(MailMethod::EmailCopy) => self.email_copy(arguments, call).await,
            Some(MailMethod::EmailImport) => self.email_import(arguments, call).await,
            Some(MailMethod::IdentityGet) => self.identity_get(arguments, meter).await,
            Some(MailMethod::IdentityChanges) => {
                self.changes(objects::Synced::Identity, arguments, meter)
                    .await
            }
            Some(MailMethod::IdentitySet) => self.identity_set(arguments, call).await,
            Some(MailMethod::EmailSubmissionGet) => self.submission_get(arguments, meter).await,
            Some(MailMethod::EmailSubmissionChanges) => {
                self.changes(objects::Synced::Submission, arguments, meter)
                    .await
            }
            Some(MailMethod::EmailSubmissionQuery) => self.submission_query(arguments, meter).await,
            Some(MailMethod::EmailSubmissionQueryChanges) => {
                self.submission_query_changes(arguments)
            }
            Some(MailMethod::EmailSubmissionSet) => self.submission_set(arguments, call).await,
            Some(MailMethod::VacationResponseGet) => self.vacation_get(arguments, meter).await,
            Some(MailMethod::VacationResponseSet) => self.vacation_set(arguments, call).await,
            Some(MailMethod::SieveScriptGet) => self.sieve_get(arguments, meter).await,
            Some(MailMethod::SieveScriptQuery) => self.sieve_query(arguments, meter).await,
            Some(MailMethod::SieveScriptSet) => self.sieve_set(arguments, call).await,
            Some(MailMethod::SieveScriptValidate) => self.sieve_validate(arguments, call).await,
            None => Err(MethodErrorKind::UnknownMethod.into()),
        }
    }

    async fn download(
        &self,
        blob: &Id,
        meter: &mut Meter,
    ) -> Result<Option<Download>, MethodError> {
        self.open_download(blob, meter).await
    }

    fn subscriptions(&self) -> Option<&dyn PushSubscriptions> {
        self.mail.push.is_some().then_some(self)
    }
}

/// Exécute `work` hors de la boucle asynchrone. Il emporte ce que `meter` a pris au-delà de `start`,
/// peut prendre le reste, et rend le tout avec son résultat ; abandonné par l'appelant (délai
/// dépassé), il garde sa mémoire comptée jusqu'à sa fin.
async fn compute<T: Send + 'static>(
    meter: &mut Meter,
    start: u64,
    work: impl FnOnce(&mut Meter) -> Result<T, MethodError> + Send + 'static,
) -> Result<T, MethodError> {
    let mut held = meter.split_off(start);
    // Un résultat que personne ne lit est libéré avant sa réservation
    let task = tokio::task::spawn_blocking(move || (work(&mut held), held));
    let (result, held) = task.await.map_err(|_| {
        tracing::error!("JMAP : calcul interrompu");
        MethodError::from(MethodErrorKind::ServerFail)
    })?;
    meter.join(held);
    result
}

/// Réponse d'une méthode en valeur JSON.
fn json_of(response: &impl serde::Serialize) -> Result<Value, MethodError> {
    serde_json::to_value(response).map_err(|_| MethodErrorKind::ServerFail.into())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::compute;
    use crate::net::{MemoryBudget, MemoryClass};
    use lyxal_jmap::error::{MethodError, MethodErrorKind};
    use lyxal_jmap::service::Meter;

    /// Pas de la réservation.
    const STEP: u64 = 64 * 1024;

    #[tokio::test]
    async fn an_abandoned_computation_keeps_its_memory_until_its_end() {
        let budget = MemoryBudget::new(100 * STEP);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, 12 * STEP));
        meter.take(2 * STEP).unwrap();
        meter.take(4 * STEP).unwrap();
        // Il rend ce qu'il libère et garde ce qu'il prend
        let work = |meter: &mut Meter| {
            meter.take(STEP)?;
            meter.give_back(4 * STEP);
            Ok(())
        };
        compute(&mut meter, 2 * STEP, work).await.unwrap();
        assert_eq!((meter.used(), budget.used()), (3 * STEP, 3 * STEP));
        // Borné comme la requête
        let refused = compute(&mut meter, 3 * STEP, |meter: &mut Meter| {
            meter.take(10 * STEP)
        })
        .await;
        assert_eq!(refused.unwrap_err().kind, MethodErrorKind::RequestTooLarge);

        let (started, starting) = tokio::sync::oneshot::channel();
        let (finish, finishing) = std::sync::mpsc::channel::<()>();
        let work = move |meter: &mut Meter| {
            meter.take(6 * STEP)?;
            let _ = started.send(());
            let _ = finishing.recv();
            Ok::<_, MethodError>(())
        };
        tokio::select! {
            _ = compute(&mut meter, 2 * STEP, work) => unreachable!(),
            _ = starting => {}
        }
        drop(meter);
        assert_eq!(budget.used(), 7 * STEP);
        finish.send(()).unwrap();
        while budget.used() > 0 {
            tokio::task::yield_now().await;
        }
    }
}
