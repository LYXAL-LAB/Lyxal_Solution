// SPDX-License-Identifier: AGPL-3.0-only

//! Modèle du classifieur d'une organisation, vu d'un nœud (plan du lot 11, §4.4 ; décisions J1 et
//! J16) : clé de hachage, fichier, cache.
//!
//! * **Clé** : 32 octets tirés par `OsRng` ([`HmacKey::generate`]), une par organisation, scellée
//!   par sa clé « fichiers » ([`FileKeys::seal_hmac_key`]) et rangée avec le modèle ; tout jeton
//!   d'un message est remplacé par les 64 premiers bits de son HMAC-SHA256 avant d'être appris ou
//!   cherché. Sans la clé, ni le fichier du modèle ni les traits d'un échantillon ne disent quels
//!   mots ils contiennent.
//! * **Cache** : poids seulement (jamais l'état de l'entraîneur), une version par organisation,
//!   les moins récemment employés retirés au-delà de `[spam] model_cache_bytes`. Un modèle absent
//!   est demandé au worker d'apprentissage du nœud, qui le charge en arrière-plan : la remise
//!   n'attend jamais un fichier. Une version plus ancienne sert pendant le chargement de la
//!   suivante, sauf si l'organisation a remis son modèle à zéro entre-temps.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use bytes::Bytes;
use futures::StreamExt;
use lyxal_crypto::{sign_hmac_sha256, HmacKey, SecretContext};
use lyxal_mail_proto::spam::classifier::{Classifier, MessageFeatures, MessageTokens, Trainer};
use lyxal_secrets::{FileKeys, SealedFileKey};
use lyxal_storage::models::ObjectGetParams;
use lyxal_surreal::ToSql;
use surrealdb::types::RecordIdKey;
use tokio::sync::mpsc;

use super::SpamMetrics;
use crate::error::{MailError, MailResult};
use crate::ingest::{MailIngest, CONFLICT_REPLAY};
use crate::models::{
    MailDatetime, MailRecordId, SpamKeySetParams, SpamModelKey, SpamModelOpenParams,
    SpamPreparedModel,
};
use crate::MODULE_ID;

/// Taille au plus d'un fichier de modèle lu (état dense de 2^22 cases, en-tête compris).
const MAX_MODEL_FILE: u64 = 96 << 20;
/// Attente avant de redemander un modèle dont le chargement a échoué.
const RETRY_LOAD: Duration = Duration::from_secs(60);
/// Durée de vie d'une clé de réputation gardée par le nœud.
const KEY_TTL: Duration = Duration::from_secs(60);
/// Clés de réputation gardées au plus.
const KEY_CACHE: usize = 4_096;
/// Demandes de chargement en attente au plus : au-delà, refaite par un message suivant.
const LOAD_QUEUE: usize = 256;

/// Ce que le classifieur et son entraînement demandent de plus à l'hôte.
#[derive(Clone)]
pub struct SpamLearning {
    /// Dépôt des messages : session système, stockage, bucket chiffré des organisations.
    pub ingest: MailIngest,
    /// Service des clés « fichiers » (scelle et ouvre la clé de hachage).
    pub files: FileKeys,
    /// Identifiant du nœud (bail de l'entraîneur).
    pub node: String,
}

/// Clé de hachage ouverte d'une organisation.
#[derive(Clone)]
pub(super) struct FeatureKey(Arc<HmacKey>);

impl FeatureKey {
    /// 64 premiers bits du HMAC-SHA256 de `data`.
    fn hash(&self, data: &[u8]) -> MailResult<u64> {
        let tag = sign_hmac_sha256(&self.0, data)?;
        let mut first = [0; 8];
        first.copy_from_slice(&tag[..8]);
        Ok(u64::from_le_bytes(first))
    }

    /// Traits d'un message : chaque jeton remplacé par son empreinte à clé.
    pub(super) fn features(&self, tokens: &MessageTokens) -> MailResult<MessageFeatures> {
        tokens.features(|token| self.hash(token))
    }

    /// Empreinte d'un compte (`mail_account:<clé>`) : place des traits qui lui sont propres.
    /// Préfixe hors de ceux des jetons (deuxième octet à `0xff`).
    pub(super) fn account(&self, account: &str) -> MailResult<u64> {
        self.hash(&[&[0x00, 0xff], account.as_bytes()].concat())
    }

    /// Empreinte d'une identité de réputation : 128 premiers bits, en hexadécimal. Préfixe hors
    /// de ceux des jetons et des comptes (`0xfe` ne figure dans aucun texte UTF-8).
    pub(super) fn identity(&self, identity: &str) -> MailResult<String> {
        let tag = sign_hmac_sha256(&self.0, &[&[0x00, 0xfe], identity.as_bytes()].concat())?;
        Ok(tag[..16].iter().map(|byte| format!("{byte:02x}")).collect())
    }

    /// Clé tirée pour un essai.
    #[cfg(test)]
    pub(super) fn random() -> MailResult<Self> {
        Ok(Self(Arc::new(HmacKey::generate()?)))
    }
}

/// Clé (texte) de l'organisation dans le contexte de scellement.
fn tenant_key(tenant: &MailRecordId) -> MailResult<String> {
    match &tenant.key {
        RecordIdKey::String(key) => Ok(key.clone()),
        RecordIdKey::Number(key) => Ok(key.to_string()),
        _ => Err(MailError::Unavailable(
            "identifiant d'organisation inattendu".to_string(),
        )),
    }
}

pub(crate) fn key_context(tenant: &MailRecordId) -> MailResult<SecretContext> {
    Ok(SecretContext::with_tenant(
        &FileKeys::context_tenant(Some(tenant))?,
        MODULE_ID,
        "mail_spam_model",
        &tenant_key(tenant)?,
        "key",
    )?)
}

impl SpamLearning {
    async fn open_key(
        &self,
        tenant: &MailRecordId,
        stored: &SpamModelKey,
    ) -> MailResult<FeatureKey> {
        let sealed = SealedFileKey::parse(&stored.sealed)?;
        let key = self
            .files
            .open_hmac_key(Some(tenant), &sealed, &key_context(tenant)?)
            .await?;
        Ok(FeatureKey(Arc::new(key)))
    }

    /// Clé du modèle, rendue par le bail ; tirée, scellée et posée si le modèle n'en a pas (un
    /// autre nœud l'a posée d'abord : la sienne sert).
    pub(super) async fn feature_key(
        &self,
        tenant: &MailRecordId,
        stored: Option<&SpamModelKey>,
    ) -> MailResult<FeatureKey> {
        if let Some(stored) = stored {
            return self.open_key(tenant, stored).await;
        }
        let key = HmacKey::generate()?;
        let sealed = self
            .files
            .seal_hmac_key(Some(tenant), &key, &key_context(tenant)?)
            .await?;
        let params = SpamKeySetParams {
            tenant: tenant.to_sql(),
            sealed: sealed.as_str().to_string(),
            key_id: sealed.key_id().to_string(),
        };
        let posed = CONFLICT_REPLAY
            .run(|| self.ingest.system().spam_key_set(params.clone()))
            .await?;
        if posed.created == Some(true) {
            Ok(FeatureKey(Arc::new(key)))
        } else {
            self.open_key(tenant, &posed).await
        }
    }

    /// Clé de l'organisation pour les empreintes de réputation, sans la créer.
    pub(super) async fn opened_key(&self, tenant: &MailRecordId) -> MailResult<OpenedKey> {
        let opened = self
            .ingest
            .system()
            .spam_key_open(SpamModelOpenParams {
                tenant: tenant.to_sql(),
            })
            .await?;
        let key = match &opened.key {
            Some(stored) => Some(self.open_key(tenant, stored).await?),
            None => None,
        };
        Ok(OpenedKey {
            key,
            reset_at: opened.reset_at,
            learning: opened.learning,
        })
    }

    /// Fichier déchiffré, `limit` octets au plus ([`MailError::Unavailable`] au-delà).
    pub(super) async fn read_file(&self, object: &str, limit: u64) -> MailResult<Bytes> {
        let opened = self
            .ingest
            .storage()
            .open(ObjectGetParams::by_id(object.to_string()), None)
            .await?;
        let mut content = opened.content;
        let mut bytes = Vec::new();
        while let Some(chunk) = content.next().await {
            let chunk = chunk?;
            if (bytes.len() + chunk.len()) as u64 > limit {
                return Err(MailError::Unavailable("fichier trop grand".to_string()));
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(Bytes::from(bytes))
    }

    /// État de l'entraîneur lu du fichier d'une version ; `None` : fichier perdu, altéré, d'un
    /// autre format ou d'une autre taille (à reconstruire depuis les échantillons gardés).
    pub(super) async fn read_trainer(
        &self,
        object: &MailRecordId,
        bits: u8,
    ) -> MailResult<Option<Trainer>> {
        let bytes = match self.read_file(&object.to_sql(), MAX_MODEL_FILE).await {
            Ok(bytes) => bytes,
            Err(error) if lost(&error) => return Ok(None),
            Err(error) => return Err(error),
        };
        blocking(move || Trainer::from_bytes(&bytes, bits).ok()).await
    }

    /// Charge le modèle courant d'une organisation (`fn::mail_spam_model_open`).
    async fn load(&self, tenant: &MailRecordId) -> MailResult<LoadedModel> {
        let opened = self
            .ingest
            .system()
            .spam_model_open(SpamModelOpenParams {
                tenant: tenant.to_sql(),
            })
            .await?;
        let key = self.open_key(tenant, &opened.key).await?;
        let bits = model_bits(opened.bits)?;
        let bytes = self
            .read_file(&opened.object.to_sql(), MAX_MODEL_FILE)
            .await?;
        let classifier =
            blocking(move || Trainer::from_bytes(&bytes, bits).map(|state| state.classifier()))
                .await?
                .map_err(|_| MailError::Unavailable("modèle anti-spam illisible".to_string()))?;
        Ok(LoadedModel {
            version: opened.version,
            reset_at: opened.reset_at,
            key,
            classifier,
        })
    }
}

/// Clé de réputation d'une organisation, vue d'un nœud.
#[derive(Clone)]
pub(super) struct OpenedKey {
    /// Clé ; absente : rien d'appris encore.
    pub(super) key: Option<FeatureKey>,
    /// Dernière remise à zéro.
    pub(super) reset_at: Option<MailDatetime>,
    /// Apprentissage de l'organisation.
    pub(super) learning: bool,
}

/// Clés de réputation gardées [`KEY_TTL`] par le nœud.
#[derive(Default)]
pub(super) struct KeyCache(Mutex<HashMap<String, (Instant, OpenedKey)>>);

impl KeyCache {
    fn entries(&self) -> std::sync::MutexGuard<'_, HashMap<String, (Instant, OpenedKey)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Clé de l'organisation, lue et ouverte si elle n'est pas gardée.
    pub(super) async fn get(
        &self,
        learning: &SpamLearning,
        tenant: &MailRecordId,
    ) -> MailResult<OpenedKey> {
        let name = tenant.to_sql();
        if let Some((read_at, opened)) = self.entries().get(&name) {
            if read_at.elapsed() < KEY_TTL {
                return Ok(opened.clone());
            }
        }
        let opened = learning.opened_key(tenant).await?;
        self.keep(name, opened.clone());
        Ok(opened)
    }

    /// Comme [`KeyCache::get`], la clé étant créée si l'organisation apprend et n'en a pas ;
    /// organisation qui n'apprend pas : aucune clé.
    pub(super) async fn get_or_create(
        &self,
        learning: &SpamLearning,
        tenant: &MailRecordId,
    ) -> MailResult<OpenedKey> {
        let mut opened = self.get(learning, tenant).await?;
        if !opened.learning {
            opened.key = None;
            return Ok(opened);
        }
        if opened.key.is_none() {
            opened.key = Some(learning.feature_key(tenant, None).await?);
            self.keep(tenant.to_sql(), opened.clone());
        }
        Ok(opened)
    }

    fn keep(&self, name: String, opened: OpenedKey) {
        let mut entries = self.entries();
        if entries.len() >= KEY_CACHE {
            entries.retain(|_, (read_at, _)| read_at.elapsed() < KEY_TTL);
            if entries.len() >= KEY_CACHE {
                entries.clear();
            }
        }
        entries.insert(name, (Instant::now(), opened));
    }

    /// Oublie une clé d'avant la remise à zéro `reset_at`, et l'absence de clé notée avant la
    /// naissance du modèle : le message suivant la relit.
    pub(super) fn check(&self, tenant: &MailRecordId, reset_at: Option<MailDatetime>) {
        let name = tenant.to_sql();
        let mut entries = self.entries();
        if entries
            .get(&name)
            .is_some_and(|(_, opened)| opened.key.is_none() || opened.reset_at != reset_at)
        {
            entries.remove(&name);
        }
    }
}

/// Vrai si un fichier est définitivement perdu (effacé, altéré) ; faux pour une panne du support,
/// après laquelle il se relira.
pub(super) fn lost(error: &MailError) -> bool {
    matches!(
        error.code().as_str(),
        "STORAGE_OBJECT_NOT_FOUND" | "STORAGE_OBJECT_STATE_INVALID" | "STORAGE_INTEGRITY_FAILED"
    )
}

/// Taille de la table d'un modèle ; bornée par le schéma, contrôlée avant toute allocation.
pub(super) fn model_bits(bits: i64) -> MailResult<u8> {
    u8::try_from(bits)
        .ok()
        .filter(|bits| lyxal_mail_proto::spam::classifier::MODEL_BITS.contains(bits))
        .ok_or_else(|| MailError::Unavailable("taille du modèle anti-spam inattendue".to_string()))
}

/// Calcul hors de la boucle asynchrone.
pub(super) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> MailResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| MailError::Unavailable("calcul anti-spam interrompu".to_string()))
}

/// Modèle prêt à juger.
pub(super) struct LoadedModel {
    pub(super) version: i64,
    pub(super) reset_at: Option<MailDatetime>,
    pub(super) key: FeatureKey,
    pub(super) classifier: Classifier,
}

struct Entry {
    model: Arc<LoadedModel>,
    used: u64,
}

#[derive(Default)]
struct State {
    models: HashMap<String, Entry>,
    bytes: usize,
    tick: u64,
    /// Organisations dont le chargement est demandé.
    asked: HashSet<String>,
    /// Chargements en échec, et leur date.
    failed: HashMap<String, Instant>,
}

/// Modèles gardés par le nœud.
pub(super) struct ModelCache {
    limit: usize,
    state: Mutex<State>,
    ask: mpsc::Sender<MailRecordId>,
    asked: tokio::sync::Mutex<mpsc::Receiver<MailRecordId>>,
}

impl ModelCache {
    pub(super) fn new(limit: usize) -> Self {
        let (ask, asked) = mpsc::channel(LOAD_QUEUE);
        Self {
            limit,
            state: Mutex::new(State::default()),
            ask,
            asked: tokio::sync::Mutex::new(asked),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Vrai si un modèle de cette taille peut être gardé.
    pub(super) fn fits(&self, bits: u8) -> bool {
        (std::mem::size_of::<f32>() << bits) <= self.limit
    }

    /// Modèle à employer pour un message : la version courante, ou la précédente le temps du
    /// chargement (demandé ici) ; `None` : aucune, ou modèle remis à zéro depuis.
    pub(super) fn get(
        &self,
        tenant: &MailRecordId,
        current: &SpamPreparedModel,
    ) -> Option<Arc<LoadedModel>> {
        let name = tenant.to_sql();
        let mut state = self.state();
        state.tick += 1;
        let tick = state.tick;
        let found = state
            .models
            .get_mut(&name)
            .filter(|entry| entry.model.reset_at == current.reset_at)
            .map(|entry| {
                entry.used = tick;
                entry.model.clone()
            });
        if found
            .as_ref()
            .is_some_and(|model| model.version >= current.version)
        {
            return found;
        }
        let waiting = state
            .failed
            .get(&name)
            .is_some_and(|at| at.elapsed() < RETRY_LOAD);
        if !waiting && !state.asked.contains(&name) && self.ask.try_send(tenant.clone()).is_ok() {
            state.asked.insert(name);
        }
        found
    }

    /// Garde un modèle, retire les moins récemment employés au-delà de la borne.
    pub(super) fn keep(&self, tenant: &MailRecordId, model: LoadedModel) {
        let size = model.classifier.memory_bytes();
        let name = tenant.to_sql();
        let mut state = self.state();
        state.failed.remove(&name);
        // Un chargement plus lent qu'un entraînement ne remplace pas une version plus récente
        if state.models.get(&name).is_some_and(|entry| {
            entry.model.reset_at == model.reset_at && entry.model.version > model.version
        }) {
            return;
        }
        if let Some(previous) = state.models.remove(&name) {
            state.bytes -= previous.model.classifier.memory_bytes();
        }
        if size > self.limit {
            return;
        }
        while state.bytes + size > self.limit {
            let Some(oldest) = state
                .models
                .iter()
                .min_by_key(|(_, entry)| entry.used)
                .map(|(name, _)| name.clone())
            else {
                break;
            };
            if let Some(removed) = state.models.remove(&oldest) {
                state.bytes -= removed.model.classifier.memory_bytes();
            }
        }
        state.tick += 1;
        let used = state.tick;
        state.bytes += size;
        state.models.insert(
            name,
            Entry {
                model: Arc::new(model),
                used,
            },
        );
    }

    /// Modèles gardés et leur mémoire, en octets.
    pub(super) fn size(&self) -> (usize, usize) {
        let state = self.state();
        (state.models.len(), state.bytes)
    }

    /// Attend une demande de chargement.
    pub(super) async fn next(&self) -> Option<MailRecordId> {
        self.asked.lock().await.recv().await
    }

    /// Demande déjà en attente, sans attendre.
    pub(super) async fn try_next(&self) -> Option<MailRecordId> {
        self.asked.lock().await.try_recv().ok()
    }

    /// Charge le modèle demandé et le garde ; un échec est compté, journalisé et redemandé au
    /// plus tôt une minute plus tard.
    pub(super) async fn load(
        &self,
        learning: &SpamLearning,
        tenant: &MailRecordId,
        metrics: &SpamMetrics,
    ) {
        let started = Instant::now();
        let loaded = learning.load(tenant).await;
        let name = tenant.to_sql();
        match loaded {
            Ok(model) => {
                self.keep(tenant, model);
                metrics.duration("model_load", started.elapsed());
            }
            Err(error) => {
                tracing::warn!(code = %error.code(), "modèle anti-spam non chargé : verdicts sans classifieur");
                metrics.learning("model_load_failed", 1);
                let mut state = self.state();
                state.failed.retain(|_, at| at.elapsed() < RETRY_LOAD);
                state.failed.insert(name.clone(), Instant::now());
            }
        }
        self.state().asked.remove(&name);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn tenant(name: &str) -> MailRecordId {
        MailRecordId::new("auth_organization", name)
    }

    fn model(version: i64, bits: u8) -> LoadedModel {
        LoadedModel {
            version,
            reset_at: None,
            key: FeatureKey(Arc::new(HmacKey::generate().expect("clé"))),
            classifier: Trainer::new(bits).expect("taille").classifier(),
        }
    }

    fn current(version: i64, reset_at: Option<MailDatetime>) -> SpamPreparedModel {
        SpamPreparedModel {
            version,
            bits: 16,
            active: true,
            reset_at,
        }
    }

    #[test]
    fn the_cache_is_bounded_and_drops_the_least_used() {
        // Deux modèles de 2^16 poids (256 Kio) au plus
        let cache = ModelCache::new(512 << 10);
        assert!(cache.fits(17) && !cache.fits(18));
        cache.keep(&tenant("a"), model(1, 16));
        cache.keep(&tenant("b"), model(1, 16));
        assert!(cache.get(&tenant("a"), &current(1, None)).is_some());
        cache.keep(&tenant("c"), model(1, 16));
        assert_eq!(cache.size(), (2, 512 << 10));
        assert!(cache.get(&tenant("a"), &current(1, None)).is_some());
        assert!(cache.get(&tenant("b"), &current(1, None)).is_none());
        cache.keep(&tenant("d"), model(1, 18));
        assert_eq!(cache.size().0, 2);
    }

    #[tokio::test]
    async fn an_older_version_serves_until_the_next_one_but_never_after_a_reset() {
        let cache = ModelCache::new(1 << 20);
        cache.keep(&tenant("a"), model(3, 16));
        let used = cache.get(&tenant("a"), &current(4, None)).expect("modèle");
        assert_eq!(used.version, 3);
        // Demandé une seule fois
        assert!(cache.get(&tenant("a"), &current(4, None)).is_some());
        assert_eq!(cache.try_next().await, Some(tenant("a")));
        assert_eq!(cache.try_next().await, None);
        assert!(cache
            .get(&tenant("a"), &current(4, Some(MailDatetime::now())))
            .is_none());
        // Un chargement en retard ne remplace pas une version plus récente
        cache.keep(&tenant("a"), model(2, 16));
        let kept = cache.get(&tenant("a"), &current(3, None)).expect("modèle");
        assert_eq!(kept.version, 3);
    }

    #[test]
    fn features_depend_on_the_key_of_the_organisation() {
        let (one, other) = (model(1, 16).key, model(1, 16).key);
        assert_ne!(
            one.account("mail_account:a").expect("empreinte"),
            other.account("mail_account:a").expect("empreinte")
        );
        assert_ne!(
            one.account("mail_account:a").expect("empreinte"),
            one.account("mail_account:b").expect("empreinte")
        );
    }
}
