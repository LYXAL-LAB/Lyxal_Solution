// SPDX-License-Identifier: AGPL-3.0-only

//! Index plein texte : jetons et indexation (plan du lot 9, §3.6, sous-lot 9b).
//!
//! * **Clé de recherche** ([`SearchKeys`]) : une clé HMAC de 32 octets par compte, tirée par
//!   `OsRng` (`HmacKey::generate`), scellée en `enc:v2` par la clé « fichiers » de l'organisation
//!   (`FileKeys::seal_hmac_key`, contexte `lyxal_mail / mail_account / <compte> / search_key`) et
//!   posée une fois par `fn::mail_search_key_set` (deux nœuds : la première gagne, l'autre la
//!   relit). Clés ouvertes gardées en mémoire 60 s au plus, 1 024 comptes au plus, effacées à
//!   l'éviction ; jamais journalisées.
//! * **Jeton** ([`token`]) : HMAC-SHA256 de `champ ‖ 0x00 ‖ terme` (termes de
//!   `lyxal_mail_proto::text`) sous la clé du compte, tronqué à 80 bits, base32 en minuscules
//!   (16 caractères).
//! * **Indexation** ([`SearchIndex`]) : à la remise et au dépôt (après l'inscription, hors de sa
//!   transaction, décision R4 : un échec laisse le contenu `pending`), et par le worker
//!   [`SearchIndexWorker`] (`lyxal_mail:mail.search_index`), qui réserve les contenus `pending`
//!   sous bail (`fn::mail_search_pending`), lit et déchiffre leur fichier sous la session système,
//!   calcule les termes hors de la boucle asynchrone sous délai, écrit les jetons
//!   (`fn::mail_search_index_write`) et note les échecs (`fn::mail_search_failed`). Au repos, il
//!   remet à indexer les contenus rangés par une version plus basse du découpage
//!   (`fn::mail_search_reindex`, par lots de 1 000, puis toutes les 10 minutes).
//! * **Pièces jointes** (sous-lot 9c) : le découpage lit aussi le texte des pièces jointes
//!   (`lyxal_mail_proto::extract` : PDF non chiffrés, Office Open XML, OpenDocument, EPUB, RTF)
//!   dans les bornes de `TextLimits::attachments` (section `[search]` de l'hôte) ; leurs comptes
//!   (lues, non lues, illisibles) sont rangés avec les jetons (`extracted`), les PDF chiffrés
//!   comptés dans les mesures (`search_pdf_encrypted`, question Q5 du plan).
//! * **Recherche** (décisions du CTO après 9a) : la session contrôle d'abord les droits du
//!   titulaire sur le dossier, une fois ([`MailboxGrant::check`] → `fn::mail_mailbox_scope`, au
//!   nom de l'utilisateur) ; la lecture de l'index ([`SearchIndex::resolve`] →
//!   `fn::mail_search_text_resolve`, session système) n'est possible qu'avec la preuve de ce
//!   contrôle ([`MailboxGrant`], que seul `check` construit). Les ensembles trouvés sont gardés
//!   par la session d'une fenêtre à l'autre.
//!
//! Aucun texte de message, aucun texte cherché, aucune clé n'est journalisé : les journaux et les
//! mesures ne portent que des nombres et des codes.

mod worker;

pub use lyxal_mail_proto::text::{AttachmentCounts, AttachmentLimits, Language, TextLimits};
pub use worker::SearchIndexWorker;

use bytes::Bytes;
use futures::StreamExt;
use lyxal_crypto::{sign_hmac_sha256, HmacKey, SecretContext};
use lyxal_mail_proto::text::{Criterion, CriterionKind, MessageTerms, Term, TEXT_VERSION};
use lyxal_secrets::{FileKeys, SealedFileKey};
use lyxal_storage::models::ObjectGetParams;
use lyxal_storage::StorageService;
use lyxal_surreal::{RecordId, ToSql};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use surrealdb::types::RecordIdKey;

use crate::error::{MailError, MailResult};
use crate::grant::{AccountGrant, MailboxGrant};
use crate::models::{
    AccountResolution, MailRecordId, PendingSearchContent, SearchAccountResolveParams,
    SearchExtracted, SearchFailedParams, SearchFailure, SearchIndexItem, SearchIndexWriteParams,
    SearchKeyGetParams, SearchKeySetParams, SearchLeaf, SearchPendingParams, SearchReindexParams,
    SearchReindexResult, SearchTextResolveParams, SearchTexts,
};
use crate::store::MailStore;
use crate::MODULE_ID;

/// Durée de garde d'une clé de recherche ouverte, en secondes.
pub const SEARCH_KEY_CACHE_SECONDS: u64 = 60;
/// Comptes au plus dont la clé ouverte est gardée.
pub const SEARCH_KEY_CACHE_ENTRIES: usize = 1_024;
/// Contenus au plus d'un lot du worker (contrat de `fn::mail_search_index_write`).
pub const MAX_INDEX_BATCH: u32 = 32;
/// Documents remis à indexer par appel de `fn::mail_search_reindex`.
pub const REINDEX_BATCH: i64 = 1_000;

const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

/// Jeton opaque d'un terme : HMAC-SHA256 de `champ ‖ 0x00 ‖ terme` sous la clé du compte,
/// tronqué à 80 bits, base32 en minuscules (16 caractères).
pub fn token(key: &HmacKey, term: &Term) -> MailResult<String> {
    let tag = sign_hmac_sha256(key, &term.hmac_input())?;
    let mut bits: u128 = 0;
    for byte in &tag[..10] {
        bits = (bits << 8) | u128::from(*byte);
    }
    Ok((0..16)
        .map(|index| {
            let symbol = (bits >> (75 - 5 * index)) & 31;
            char::from(ALPHABET[symbol as usize])
        })
        .collect())
}

/// Termes d'un message calculés hors de la boucle asynchrone (le découpage lit aussi les pièces
/// jointes, borné en temps par `limits.attachments.time`) ; `None` : message illisible, ou
/// calcul interrompu (aucune donnée du message dans l'erreur).
pub async fn message_terms(raw: Bytes, limits: TextLimits) -> Option<MessageTerms> {
    tokio::task::spawn_blocking(move || MessageTerms::from_raw(&raw, &limits))
        .await
        .ok()
        .flatten()
}

/// Réglages de l'index (section `[search]` de l'hôte).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchSettings {
    /// Langues des racines d'un critère cherché (4 au plus).
    pub languages: Vec<Language>,
    /// Bornes du découpage d'un message.
    pub limits: TextLimits,
    /// Contenus réservés par lot du worker (1 à 32).
    pub batch: u32,
    /// Bail d'une réservation, en secondes (30 à 3 600).
    pub lease_seconds: u32,
    /// Attente du worker quand rien n'est à indexer.
    pub idle: Duration,
    /// Délai du découpage d'un message.
    pub timeout: Duration,
    /// Taille au plus d'un message lu par le worker, en octets.
    pub max_message_bytes: u64,
}

impl Default for SearchSettings {
    fn default() -> Self {
        Self {
            languages: vec![Language::French, Language::English],
            limits: TextLimits {
                default_language: Some(Language::French),
                ..TextLimits::default()
            },
            batch: MAX_INDEX_BATCH,
            lease_seconds: 300,
            idle: Duration::from_secs(5),
            timeout: Duration::from_secs(5),
            max_message_bytes: 64 * 1024 * 1024,
        }
    }
}

/// Mesures de l'index (nombres seulement).
#[derive(Default)]
struct Metrics {
    indexed: AtomicU64,
    failed: AtomicU64,
    skipped: AtomicU64,
    on_delivery: AtomicU64,
    on_delivery_failed: AtomicU64,
    keys_created: AtomicU64,
    resolves: AtomicU64,
    attachments_read: AtomicU64,
    attachments_unread: AtomicU64,
    attachments_unreadable: AtomicU64,
    pdf_encrypted: AtomicU64,
    reindexed: AtomicU64,
}

/// Clé ouverte gardée.
struct CachedKey {
    key: Arc<HmacKey>,
    at: Instant,
}

/// Clés de recherche des comptes : création, scellement, ouverture, cache par nœud.
#[derive(Clone)]
pub struct SearchKeys {
    system: MailStore,
    files: FileKeys,
    cache: Arc<Mutex<HashMap<String, CachedKey>>>,
}

impl std::fmt::Debug for SearchKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchKeys").finish_non_exhaustive()
    }
}

/// Clé (texte) d'un identifiant d'enregistrement.
fn record_key(id: &RecordId) -> MailResult<String> {
    match &id.key {
        RecordIdKey::String(key) => Ok(key.clone()),
        RecordIdKey::Number(key) => Ok(key.to_string()),
        _ => Err(MailError::Unavailable(
            "identifiant de compte inattendu".to_string(),
        )),
    }
}

impl SearchKeys {
    /// Clés sur la session système de l'hôte et le service des clés « fichiers ».
    pub fn new(system: MailStore, files: FileKeys) -> Self {
        Self {
            system,
            files,
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub(crate) fn context(tenant: &RecordId, account: &RecordId) -> MailResult<SecretContext> {
        let organization = FileKeys::context_tenant(Some(tenant))?;
        Ok(SecretContext::with_tenant(
            &organization,
            MODULE_ID,
            "mail_account",
            &record_key(account)?,
            "search_key",
        )?)
    }

    fn cached(&self, account: &str) -> Option<Arc<HmacKey>> {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        let ttl = Duration::from_secs(SEARCH_KEY_CACHE_SECONDS);
        match cache.get(account) {
            Some(entry) if entry.at.elapsed() < ttl => Some(entry.key.clone()),
            Some(_) => {
                cache.remove(account);
                None
            }
            None => None,
        }
    }

    fn keep(&self, account: &str, key: Arc<HmacKey>) {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        let ttl = Duration::from_secs(SEARCH_KEY_CACHE_SECONDS);
        if !cache.contains_key(account) && cache.len() >= SEARCH_KEY_CACHE_ENTRIES {
            cache.retain(|_, entry| entry.at.elapsed() < ttl);
            if cache.len() >= SEARCH_KEY_CACHE_ENTRIES {
                let oldest = cache
                    .iter()
                    .min_by_key(|(_, entry)| entry.at)
                    .map(|(account, _)| account.clone());
                if let Some(oldest) = oldest {
                    cache.remove(&oldest);
                }
            }
        }
        cache.insert(
            account.to_string(),
            CachedKey {
                key,
                at: Instant::now(),
            },
        );
    }

    /// Clés gardées à cet instant.
    pub fn cached_entries(&self) -> usize {
        self.cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Clé du compte, ouverte ; créée et posée si le compte n'en a pas. Vrai en second si elle
    /// vient d'être créée par cet appel.
    pub async fn key(
        &self,
        tenant: &RecordId,
        account: &RecordId,
    ) -> MailResult<(Arc<HmacKey>, bool)> {
        let name = account.to_sql();
        if let Some(key) = self.cached(&name) {
            return Ok((key, false));
        }
        let context = Self::context(tenant, account)?;
        let stored = match self
            .system
            .search_key_get(SearchKeyGetParams {
                account: name.clone(),
            })
            .await
        {
            Ok(stored) => Some(stored),
            Err(error) => {
                let error = MailError::from(error);
                if error.code() != "MAIL_SEARCH_KEY_NOT_FOUND" {
                    return Err(error);
                }
                None
            }
        };
        let (key, created) = match stored {
            Some(stored) => (self.open(tenant, &stored.sealed, &context).await?, false),
            None => {
                let key = HmacKey::generate()?;
                let sealed = self
                    .files
                    .seal_hmac_key(Some(tenant), &key, &context)
                    .await?;
                let posed = self
                    .system
                    .search_key_set(SearchKeySetParams {
                        account: name.clone(),
                        sealed: sealed.as_str().to_string(),
                        key_id: sealed.key_id().to_string(),
                    })
                    .await?;
                if posed.created == Some(true) {
                    (key, true)
                } else {
                    // Un autre nœud l'a posée d'abord : la sienne sert
                    (self.open(tenant, &posed.sealed, &context).await?, false)
                }
            }
        };
        let key = Arc::new(key);
        self.keep(&name, key.clone());
        Ok((key, created))
    }

    async fn open(
        &self,
        tenant: &RecordId,
        sealed: &str,
        context: &SecretContext,
    ) -> MailResult<HmacKey> {
        let sealed = SealedFileKey::parse(sealed)?;
        Ok(self
            .files
            .open_hmac_key(Some(tenant), &sealed, context)
            .await?)
    }
}

/// Termes calculés d'un message, prêts à devenir les jetons de chaque compte servi (calculés une
/// fois par l'étape « index » de la chaîne de remise). `Debug` sans aucun texte.
#[derive(Clone)]
pub struct SearchTerms {
    terms: Arc<MessageTerms>,
}

impl std::fmt::Debug for SearchTerms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchTerms")
            .field("terms", &self.terms.len())
            .finish_non_exhaustive()
    }
}

/// Index plein texte du nœud : clés, jetons, indexation, lecture de l'index.
#[derive(Clone)]
pub struct SearchIndex {
    inner: Arc<IndexInner>,
}

/// Services et état partagés par les copies d'un index.
struct IndexInner {
    system: MailStore,
    storage: StorageService,
    keys: SearchKeys,
    settings: SearchSettings,
    metrics: Metrics,
}

impl std::fmt::Debug for SearchIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchIndex")
            .field("settings", &self.inner.settings)
            .finish_non_exhaustive()
    }
}

impl SearchIndex {
    /// Index sur la session système de l'hôte (`system`), son stockage (lecture des fichiers
    /// chiffrés) et ses clés « fichiers » (`files`, cache compris).
    pub fn new(
        system: MailStore,
        storage: StorageService,
        files: FileKeys,
        settings: SearchSettings,
    ) -> Self {
        Self {
            inner: Arc::new(IndexInner {
                keys: SearchKeys::new(system.clone(), files),
                system,
                storage,
                settings,
                metrics: Metrics::default(),
            }),
        }
    }

    /// Réglages.
    pub fn settings(&self) -> &SearchSettings {
        &self.inner.settings
    }

    /// Clés de recherche du nœud.
    pub fn keys(&self) -> &SearchKeys {
        &self.inner.keys
    }

    /// Mesures (nombres seulement).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let m = &self.inner.metrics;
        [
            ("search_indexed", &m.indexed),
            ("search_failed", &m.failed),
            ("search_skipped", &m.skipped),
            ("search_indexed_on_delivery", &m.on_delivery),
            ("search_delivery_index_failed", &m.on_delivery_failed),
            ("search_keys_created", &m.keys_created),
            ("search_index_reads", &m.resolves),
            ("search_attachments_read", &m.attachments_read),
            ("search_attachments_unread", &m.attachments_unread),
            ("search_attachments_unreadable", &m.attachments_unreadable),
            ("search_pdf_encrypted", &m.pdf_encrypted),
            ("search_reindexed", &m.reindexed),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.load(Ordering::Relaxed)))
        .collect()
    }

    /// Critère d'un texte cherché, dans les langues des réglages ; `None` s'il ne peut pas être
    /// servi par l'index.
    pub fn criterion(&self, kind: CriterionKind<'_>, text: &str) -> Option<Criterion> {
        Criterion::new(kind, text, &self.inner.settings.languages)
    }

    /// Ensembles d'UID du dossier contrôlé pour chaque critère (UID jusqu'à `uid_max`), lus
    /// dans l'index sous la session système de l'hôte.
    pub async fn resolve(
        &self,
        grant: &MailboxGrant,
        criteria: &[Criterion],
        uid_max: Option<u32>,
    ) -> MailResult<SearchTexts> {
        let leaves = self
            .leaves(grant.tenant(), grant.account(), criteria)
            .await?;
        self.inner.metrics.resolves.fetch_add(1, Ordering::Relaxed);
        Ok(self
            .inner
            .system
            .search_text_resolve(SearchTextResolveParams {
                mailbox: grant.mailbox().to_sql(),
                account: grant.account().to_sql(),
                leaves,
                text_version: i64::from(TEXT_VERSION),
                uid_min: None,
                uid_max: uid_max.map(i64::from),
            })
            .await?)
    }

    /// Messages du compte contrôlé trouvés par chaque critère, lus dans l'index sous la session
    /// système de l'hôte.
    ///
    /// # Errors
    ///
    /// `MAIL_SEARCH_LIMIT` au-delà des bornes de `fn::mail_search_account_resolve`.
    pub async fn resolve_account(
        &self,
        grant: &AccountGrant,
        criteria: &[Criterion],
        max_keys: i64,
    ) -> MailResult<AccountResolution> {
        let leaves = self
            .leaves(grant.tenant(), grant.account(), criteria)
            .await?;
        self.inner.metrics.resolves.fetch_add(1, Ordering::Relaxed);
        Ok(self
            .inner
            .system
            .search_account_resolve(SearchAccountResolveParams {
                account: grant.account().to_sql(),
                leaves,
                max_keys,
                text_version: i64::from(TEXT_VERSION),
            })
            .await?)
    }

    /// Critères en jetons opaques du compte.
    async fn leaves(
        &self,
        tenant: &RecordId,
        account: &RecordId,
        criteria: &[Criterion],
    ) -> MailResult<Vec<SearchLeaf>> {
        let (key, created) = self.inner.keys.key(tenant, account).await?;
        if created {
            self.inner
                .metrics
                .keys_created
                .fetch_add(1, Ordering::Relaxed);
        }
        let mut leaves = Vec::with_capacity(criteria.len());
        for criterion in criteria {
            let mut groups = Vec::with_capacity(criterion.groups().len());
            for group in criterion.groups() {
                let mut tokens = Vec::with_capacity(group.len());
                for term in group {
                    let token = token(&key, term)?;
                    if !tokens.contains(&token) {
                        tokens.push(token);
                    }
                }
                groups.push(tokens);
            }
            leaves.push(SearchLeaf { terms: groups });
        }
        Ok(leaves)
    }

    /// Termes d'un message, calculés hors de la boucle asynchrone sous le délai des réglages ;
    /// échec : raison courte (`timeout`, `unreadable`, `empty`), sans donnée du message.
    pub async fn terms(&self, raw: Bytes) -> Result<SearchTerms, &'static str> {
        let limits = self.inner.settings.limits;
        let work = tokio::task::spawn_blocking(move || MessageTerms::from_raw(&raw, &limits));
        match tokio::time::timeout(self.inner.settings.timeout, work).await {
            Err(_) => Err("timeout"),
            Ok(Err(_)) => Err("worker"),
            Ok(Ok(None)) => Err("unreadable"),
            Ok(Ok(Some(terms))) if terms.is_empty() => Err("empty"),
            Ok(Ok(Some(terms))) => {
                self.count_attachments(terms.attachments());
                Ok(SearchTerms {
                    terms: Arc::new(terms),
                })
            }
        }
    }

    fn count_attachments(&self, counts: AttachmentCounts) {
        let m = &self.inner.metrics;
        for (counter, value) in [
            (&m.attachments_read, counts.read),
            (&m.attachments_unread, counts.unread),
            (&m.attachments_unreadable, counts.unreadable),
            (&m.pdf_encrypted, counts.encrypted),
        ] {
            counter.fetch_add(u64::from(value), Ordering::Relaxed);
        }
    }

    /// Remet à indexer un lot de contenus rangés par une version plus basse du découpage (session
    /// système) ; rend le nombre remis et s'il en reste.
    pub async fn reindex_older(&self) -> MailResult<SearchReindexResult> {
        let result = self
            .inner
            .system
            .search_reindex(SearchReindexParams {
                below_version: i64::from(TEXT_VERSION),
                account: None,
                limit: Some(REINDEX_BATCH),
            })
            .await?;
        self.inner
            .metrics
            .reindexed
            .fetch_add(u64::try_from(result.marked).unwrap_or(0), Ordering::Relaxed);
        Ok(result)
    }

    /// Élément d'écriture des jetons d'un contenu.
    fn item(content: &str, prepared: &SearchTerms, key: &HmacKey) -> MailResult<SearchIndexItem> {
        let counts = prepared.terms.attachments();
        let mut terms = String::with_capacity(prepared.terms.len() * 17);
        for term in prepared.terms.terms() {
            if !terms.is_empty() {
                terms.push(' ');
            }
            terms.push_str(&token(key, term)?);
        }
        Ok(SearchIndexItem {
            content: content.to_string(),
            version: i64::from(TEXT_VERSION),
            terms,
            truncated: prepared.terms.truncated(),
            extracted: SearchExtracted {
                read: i64::from(counts.read),
                unread: i64::from(counts.unread),
                unreadable: i64::from(counts.unreadable),
            },
        })
    }

    /// Indexe un contenu juste inscrit (remise ou dépôt), dont le message est déjà en mémoire,
    /// hors de la transaction d'inscription ; `terms` : termes déjà calculés par l'étape
    /// « index » de la chaîne (sinon calculés ici depuis `raw`). Un échec est compté et journalisé
    /// (code seul) : le contenu reste `pending` et le worker le reprend.
    pub async fn index_new(
        &self,
        tenant: &MailRecordId,
        account: &MailRecordId,
        content: &MailRecordId,
        terms: Option<SearchTerms>,
        raw: Bytes,
    ) {
        let outcome = self
            .try_index_new(tenant, account, content, terms, raw)
            .await;
        match outcome {
            Ok(true) => {
                self.inner
                    .metrics
                    .on_delivery
                    .fetch_add(1, Ordering::Relaxed);
            }
            Ok(false) => {}
            Err(code) => {
                self.inner
                    .metrics
                    .on_delivery_failed
                    .fetch_add(1, Ordering::Relaxed);
                tracing::debug!(code = %code, "indexation à la remise différée au worker");
            }
        }
    }

    async fn try_index_new(
        &self,
        tenant: &MailRecordId,
        account: &MailRecordId,
        content: &MailRecordId,
        terms: Option<SearchTerms>,
        raw: Bytes,
    ) -> Result<bool, String> {
        let prepared = match terms {
            Some(terms) => terms,
            None => self.terms(raw).await.map_err(str::to_string)?,
        };
        let (key, created) = self
            .inner
            .keys
            .key(tenant, account)
            .await
            .map_err(|error| error.code())?;
        if created {
            self.inner
                .metrics
                .keys_created
                .fetch_add(1, Ordering::Relaxed);
        }
        let item = Self::item(&content.to_sql(), &prepared, &key).map_err(|error| error.code())?;
        let written = self
            .inner
            .system
            .search_index_write(SearchIndexWriteParams {
                items: vec![item],
                claim: None,
            })
            .await
            .map_err(|error| MailError::from(error).code())?;
        Ok(written.written > 0)
    }

    /// Lit le message d'un contenu réservé (fichier chiffré, session système).
    async fn read(&self, item: &PendingSearchContent) -> Result<Bytes, &'static str> {
        let Some(file) = &item.file else {
            return Err("missing");
        };
        let size = u64::try_from(item.size).unwrap_or(u64::MAX);
        if size > self.inner.settings.max_message_bytes {
            return Err("too_large");
        }
        let opened = self
            .inner
            .storage
            .open(ObjectGetParams::by_id(file.to_sql()), None)
            .await
            .map_err(|_| "storage")?;
        let mut content = opened.content;
        let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
        while let Some(chunk) = content.next().await {
            let chunk = chunk.map_err(|_| "decrypt")?;
            if (bytes.len() + chunk.len()) as u64 > self.inner.settings.max_message_bytes {
                return Err("too_large");
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(Bytes::from(bytes))
    }

    /// Un lot du worker : contenus réservés, lus, découpés, jetons écrits, échecs notés. Rend le
    /// nombre de contenus réservés (0 : rien à faire).
    pub async fn index_pending(&self) -> MailResult<usize> {
        let pending = self
            .inner
            .system
            .search_pending(SearchPendingParams {
                version: i64::from(TEXT_VERSION),
                limit: Some(i64::from(
                    self.inner.settings.batch.clamp(1, MAX_INDEX_BATCH),
                )),
                lease_seconds: Some(i64::from(
                    self.inner.settings.lease_seconds.clamp(30, 3_600),
                )),
            })
            .await?;
        let Some(claim) = pending.claim else {
            return Ok(0);
        };
        let reserved = pending.items.len();
        let mut items = Vec::new();
        let mut failures = Vec::new();
        for item in &pending.items {
            let content = item.content.to_sql();
            let outcome = match self.read(item).await {
                Err(reason) => Err(reason.to_string()),
                Ok(raw) => match self.terms(raw).await {
                    Err(reason) => Err(reason.to_string()),
                    Ok(prepared) => match self.inner.keys.key(&item.tenant, &item.account).await {
                        Err(error) => {
                            tracing::warn!(code = %error.code(), "clé de recherche indisponible");
                            Err("key".to_string())
                        }
                        Ok((key, created)) => {
                            if created {
                                self.inner
                                    .metrics
                                    .keys_created
                                    .fetch_add(1, Ordering::Relaxed);
                            }
                            Self::item(&content, &prepared, &key).map_err(|_| "token".to_string())
                        }
                    },
                },
            };
            match outcome {
                Ok(item) => items.push(item),
                Err(reason) => failures.push(SearchFailure { content, reason }),
            }
        }
        if !items.is_empty() {
            let written = self
                .inner
                .system
                .search_index_write(SearchIndexWriteParams {
                    items,
                    claim: Some(claim.clone()),
                })
                .await?;
            self.inner.metrics.indexed.fetch_add(
                u64::try_from(written.written).unwrap_or(0),
                Ordering::Relaxed,
            );
            self.inner.metrics.skipped.fetch_add(
                u64::try_from(written.skipped.len()).unwrap_or(0),
                Ordering::Relaxed,
            );
        }
        if !failures.is_empty() {
            for failure in &failures {
                tracing::debug!(reason = %failure.reason, "contenu non indexé");
            }
            let noted = self
                .inner
                .system
                .search_failed(SearchFailedParams {
                    items: failures,
                    claim: Some(claim),
                })
                .await?;
            self.inner
                .metrics
                .failed
                .fetch_add(u64::try_from(noted.marked).unwrap_or(0), Ordering::Relaxed);
        }
        Ok(reserved)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use lyxal_crypto::SecretBytes;
    use lyxal_mail_proto::text::Field;

    #[test]
    fn tokens_are_sixteen_base32_characters_bound_to_key_field_and_term() {
        let key = HmacKey::import(SecretBytes::new(vec![7; 32]).expect("clé")).expect("clé");
        let other = HmacKey::import(SecretBytes::new(vec![8; 32]).expect("clé")).expect("clé");
        let facture = token(&key, &Term::new(Field::Body, "facture")).expect("jeton");
        assert_eq!(facture.len(), 16);
        assert!(facture
            .bytes()
            .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b)));
        assert_eq!(
            facture,
            token(&key, &Term::new(Field::Body, "facture")).expect("jeton")
        );
        assert_ne!(
            facture,
            token(&key, &Term::new(Field::Any, "facture")).expect("jeton")
        );
        assert_ne!(
            facture,
            token(&other, &Term::new(Field::Body, "facture")).expect("jeton")
        );
        // Vecteur calculé hors de Lyxal (Python : hmac, base64.b32encode des 10 premiers octets)
        assert_eq!(facture, "43g3slojjksvkq35");
    }
}
