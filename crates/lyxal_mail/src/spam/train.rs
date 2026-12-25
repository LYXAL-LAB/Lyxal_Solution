// SPDX-License-Identifier: AGPL-3.0-only

//! Apprentissage du classifieur (plan du lot 11, §4.4 ; décisions J1, J16, J20).
//!
//! [`SpamTrainer`] est l'entraîneur d'un nœud. Deux usages, exclus l'un de l'autre sur un nœud et,
//! pour une même organisation, entre nœuds (bail du modèle, génération contrôlée à l'écriture) :
//!
//! * **en ligne** ([`SpamTrainer::train_pending`], worker `lyxal_mail:mail.spam_train`) : un lot
//!   d'échantillons réservés, le contenu de chacun lu et déchiffré, ses traits hachés sous la clé
//!   de l'organisation, l'état de l'entraîneur mis à jour, une version écrite ;
//! * **complet** ([`SpamTrainer::retrain_due`], tâche planifiée `mail.spam_retrain`) : modèle
//!   neuf appris des traits gardés des échantillons, quand une étiquette a changé ; fichiers des
//!   versions remplacées supprimés.
//!
//! **Ordre des écritures** : fichier, version du modèle, puis échantillons marqués appris. Un
//! arrêt entre les deux derniers fait réapprendre le lot (sans gravité pour une régression en
//! ligne) ; l'ordre inverse perdrait des retours d'utilisateurs. Un contenu illisible ou effacé
//! est marqué appris sans traits, pour ne pas revenir à chaque lot ; une panne du stockage laisse
//! l'échantillon à apprendre.
//!
//! **Équilibre des classes** : un lot déséquilibré est complété par les échantillons déjà appris
//! les plus récents de l'autre étiquette ([`MAX_REPLAY`] au plus), sinon quelques dizaines de
//! messages déplacés vers « Junk » suffiraient à faire pencher tout le modèle.
//!
//! Rien n'est journalisé d'un message : nombres d'échantillons et codes d'erreur seulement.

use std::collections::{BTreeMap, VecDeque};
use std::net::IpAddr;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use futures::StreamExt;
use lyxal_mail_proto::spam::classifier::{
    epochs, MessageFeatures, MessageTokens, Trainer, TrainingSample,
};
use lyxal_mail_proto::spam::{DmarcResult, MessageTexts, RuleSet, SpamInput, TextLimits};
use lyxal_storage::models::ObjectState;
use lyxal_surreal::ToSql;
use tokio_util::sync::CancellationToken;

use super::model::{blocking, lost, model_bits, FeatureKey, LoadedModel, ModelCache, SpamLearning};
use super::reputation::{Checks, Origin};
use super::{unix_now, SpamMetrics, SpamSettings, NO_ACCOUNT};
use crate::auth::{read_results, MessageHeaders};
use crate::error::{MailError, MailResult};
use crate::ingest::CONFLICT_REPLAY;
use crate::models::{
    MailBytes, MailRecordId, SpamClaimedSample, SpamIdentity, SpamLabel, SpamModelClaimParams,
    SpamModelCommitParams, SpamModelLease, SpamRetrainDueParams, SpamSampleClaimParams,
    SpamSamplePageParams, SpamSampleRecordItem, SpamSampleRecordParams, SpamTrainKind,
};
use crate::net::{MemoryBudget, MemoryClass};

/// Bail des échantillons d'un lot et du modèle, en secondes.
const LEASE_SECONDS: i64 = 900;
/// Une clé annoncée sans fichier depuis ce délai (secondes) est oubliée : deux baux passés, son
/// écriture n'a pas abouti, et un écrivain attardé supprime lui-même le fichier d'une version
/// refusée. Court, pour qu'une panne du stockage ne remplisse pas le journal (64 clés).
const ABANDONED_AFTER: i64 = 2 * LEASE_SECONDS;
/// Échantillons rejoués au plus pour équilibrer un lot.
pub const MAX_REPLAY: usize = 1_024;
/// Échantillons d'une étiquette repris au plus par un réentraînement complet (les plus récents).
const MAX_RETRAIN: usize = 50_000;
/// Échantillons d'une étiquette lus par page.
const PAGE: i64 = 128;
/// Contenus lus de front.
const READERS: usize = 4;
/// Taille au plus d'un message appris ; au-delà, marqué appris sans traits.
const MAX_MESSAGE: u64 = 64 << 20;
/// Traits gardés en mémoire au plus par lot ; le reste attend le lot suivant.
const MAX_BATCH_FEATURES: usize = 64 << 20;
/// Échantillons marqués par appel.
const RECORD_CHUNK: usize = 200;
/// Délai de la lecture d'un message (adresses, liens, jetons).
const READ_DEADLINE: Duration = Duration::from_secs(2);
/// Réentraînements d'affilée en échec qui font passer la sonde à « dégradé » (plan §7.4).
const FAILURES_ALERT: u32 = 3;

/// Bilan d'un lot d'apprentissage.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrainReport {
    /// Échantillons réservés.
    pub claimed: usize,
    /// Échantillons appris et marqués.
    pub trained: usize,
    /// Versions de modèle écrites.
    pub versions: usize,
}

/// Bilan d'un passage de la tâche `mail.spam_retrain`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetrainReport {
    /// Modèles réentraînés.
    pub retrained: usize,
    /// Échantillons repris.
    pub samples: usize,
    /// Fichiers de versions remplacées, ou jamais validées, supprimés.
    pub files_removed: usize,
    /// Organisations en échec (reprises au passage suivant).
    pub failed: usize,
}

struct Inner {
    learning: SpamLearning,
    settings: SpamSettings,
    rules: Arc<RuleSet>,
    budget: MemoryBudget,
    metrics: Arc<SpamMetrics>,
    cache: Arc<ModelCache>,
    /// Un seul entraînement à la fois sur le nœud : le bail d'un modèle se renouvelle pour le
    /// même nœud, il n'exclut que les autres.
    turn: tokio::sync::Mutex<()>,
    claims: AtomicI64,
    failures: AtomicU32,
}

/// Entraîneur d'un nœud. Clonable : les clones partagent leur tour.
#[derive(Clone)]
pub struct SpamTrainer {
    inner: Arc<Inner>,
}

/// Échantillon prêt à apprendre.
struct Prepared {
    sample: MailRecordId,
    account: u64,
    spam: bool,
    features: MessageFeatures,
    /// Contenu lu par ce lot : traits et identités de réputation à ranger avec l'échantillon ;
    /// absent : déjà rangés.
    fresh: Option<Vec<SpamIdentity>>,
}

impl Prepared {
    fn training(&self) -> TrainingSample<'_> {
        TrainingSample {
            features: &self.features,
            account: self.account,
            spam: self.spam,
        }
    }
}

/// Lecture d'un contenu.
enum Read {
    Message(MessageFeatures, Vec<SpamIdentity>),
    /// Illisible, effacé ou trop grand : rien à en apprendre.
    Nothing,
    /// Panne : à relire plus tard.
    Later,
}

impl SpamTrainer {
    pub(super) fn new(
        learning: SpamLearning,
        settings: SpamSettings,
        rules: Arc<RuleSet>,
        budget: MemoryBudget,
        metrics: Arc<SpamMetrics>,
        cache: Arc<ModelCache>,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                learning,
                settings,
                rules,
                budget,
                metrics,
                cache,
                turn: tokio::sync::Mutex::new(()),
                // Jeton de réservation propre à ce processus : distinct de celui d'un processus
                // précédent du même nom
                claims: AtomicI64::new(unix_now().max(1)),
                failures: AtomicU32::new(0),
            }),
        }
    }

    /// Attente du worker quand rien n'est à apprendre.
    pub(super) fn idle(&self) -> Duration {
        Duration::from_secs(self.inner.settings.train_interval_seconds)
    }

    /// Vrai si les derniers réentraînements ont échoué trois fois de suite ou plus.
    pub fn retraining_failing(&self) -> bool {
        self.inner.failures.load(Ordering::Relaxed) >= FAILURES_ALERT
    }

    /// Prochaine demande de chargement d'un modèle, servie (boucle du worker).
    pub(super) async fn serve_load(&self) -> bool {
        let Some(tenant) = self.inner.cache.next().await else {
            return false;
        };
        self.load(&tenant).await;
        true
    }

    /// Sert les demandes de chargement déjà en attente ; rend leur nombre.
    pub async fn load_requested(&self) -> usize {
        let mut served = 0;
        while let Some(tenant) = self.inner.cache.try_next().await {
            self.load(&tenant).await;
            served += 1;
        }
        served
    }

    async fn load(&self, tenant: &MailRecordId) {
        self.inner
            .cache
            .load(&self.inner.learning, tenant, &self.inner.metrics)
            .await;
    }

    /// Un lot d'apprentissage en ligne : échantillons réservés, une version par organisation. Une
    /// organisation en échec n'arrête pas les autres : ses échantillons reviennent à la fin de
    /// leur bail.
    pub async fn train_pending(&self) -> MailResult<TrainReport> {
        let inner = &self.inner;
        let _turn = inner.turn.lock().await;
        let started = Instant::now();
        let generation = inner.claims.fetch_add(1, Ordering::Relaxed);
        let system = inner.learning.ingest.system();
        let claim = SpamSampleClaimParams {
            node: inner.learning.node.clone(),
            generation,
            limit: Some(i64::from(inner.settings.train_batch)),
            lease_seconds: Some(LEASE_SECONDS),
        };
        let batch = CONFLICT_REPLAY
            .run(|| system.spam_sample_claim(claim.clone()))
            .await?;
        let mut report = TrainReport {
            claimed: batch.samples.len(),
            ..TrainReport::default()
        };
        if batch.samples.is_empty() {
            return Ok(report);
        }
        let mut tenants: BTreeMap<String, (MailRecordId, Vec<SpamClaimedSample>)> = BTreeMap::new();
        for sample in batch.samples {
            tenants
                .entry(sample.tenant.to_sql())
                .or_insert_with(|| (sample.tenant.clone(), Vec::new()))
                .1
                .push(sample);
        }
        for (tenant, samples) in tenants.into_values() {
            match self.train_tenant(&tenant, samples, generation).await {
                Ok(0) => {}
                Ok(trained) => {
                    report.trained += trained;
                    report.versions += 1;
                }
                Err(error) => {
                    inner.metrics.learning("batch_failed", 1);
                    tracing::warn!(code = %error.code(), "lot d'apprentissage anti-spam en échec : échantillons repris après leur bail");
                }
            }
        }
        inner.metrics.duration("train_batch", started.elapsed());
        tracing::info!(
            claimed = report.claimed,
            trained = report.trained,
            versions = report.versions,
            "lot d'apprentissage anti-spam"
        );
        Ok(report)
    }

    /// Bail du modèle ; `None` : tenu par un autre nœud.
    /// `writing` : clé du fichier que le nœud va écrire, annoncée avec le renouvellement.
    async fn claim(
        &self,
        tenant: &MailRecordId,
        writing: Option<&str>,
    ) -> MailResult<Option<Lease>> {
        let claim = SpamModelClaimParams {
            tenant: tenant.to_sql(),
            node: self.inner.learning.node.clone(),
            lease_seconds: Some(LEASE_SECONDS),
            writing: writing.map(str::to_string),
        };
        let system = self.inner.learning.ingest.system();
        let attempt = || CONFLICT_REPLAY.run(|| system.spam_model_claim(claim.clone()));
        let lease = match attempt().await.map_err(MailError::from) {
            // Premier apprentissage de l'organisation : la fiche naît avec sa clé
            Err(error) if error.code() == "MAIL_SPAM_MODEL_NOT_FOUND" => {
                self.inner.learning.feature_key(tenant, None).await?;
                attempt().await?
            }
            lease => lease?,
        };
        if !lease.acquired {
            self.inner.metrics.learning("model_busy", 1);
            return Ok(None);
        }
        let (Some(generation), Some(version), Some(bits)) =
            (lease.generation, lease.version, lease.bits)
        else {
            return Err(MailError::Unavailable("bail du modèle anti-spam".into()));
        };
        Ok(Some(Lease {
            tenant: tenant.clone(),
            generation,
            version,
            bits: model_bits(bits)?,
            stored: lease,
        }))
    }

    /// Apprend les échantillons réservés d'une organisation ; rend leur nombre.
    async fn train_tenant(
        &self,
        tenant: &MailRecordId,
        samples: Vec<SpamClaimedSample>,
        generation: i64,
    ) -> MailResult<usize> {
        let Some(mut lease) = self.claim(tenant, None).await? else {
            return Ok(0);
        };
        let done = self.train_leased(&mut lease, samples, generation).await;
        // Bail rendu dans tous les cas ; un échec le laisse expirer
        if let Err(error) = self.release(&lease).await {
            tracing::warn!(code = %error.code(), "bail du modèle anti-spam non rendu");
        }
        done
    }

    async fn train_leased(
        &self,
        lease: &mut Lease,
        samples: Vec<SpamClaimedSample>,
        generation: i64,
    ) -> MailResult<usize> {
        let inner = &self.inner;
        let key = inner
            .learning
            .feature_key(&lease.tenant, lease.stored.key.as_ref())
            .await?;
        let batch = self.prepare(&key, samples).await?;
        if batch.is_empty() {
            return Ok(0);
        }
        let _memory = self.trainer_memory(lease.bits)?;
        let state = match &lease.stored.object {
            Some(object) => inner.learning.read_trainer(object, lease.bits).await?,
            None => Some(Trainer::new(lease.bits).map_err(|_| bad_model())?),
        };
        let trainer = match state {
            Some(trainer) => trainer,
            // Fichier perdu, altéré ou d'une autre taille : reconstruit des traits gardés
            None => {
                tracing::warn!("fichier du modèle anti-spam illisible : reconstruit depuis les échantillons gardés");
                self.rebuild(lease, &key).await?.0
            }
        };
        let (ham, spam) = count(&batch);
        let replayed = self.replay(&lease.tenant, &key, ham, spam).await?;
        let (trainer, batch) = blocking(move || {
            let mut trainer = trainer;
            let useful: Vec<TrainingSample<'_>> = batch
                .iter()
                .chain(&replayed)
                .filter(|sample| !sample.features.is_empty())
                .map(Prepared::training)
                .collect();
            trainer.count(ham, spam);
            let seen = trainer.seen();
            trainer.fit(&useful, epochs(seen.0.min(seen.1)));
            drop(useful);
            (trainer, batch)
        })
        .await?;
        self.commit(lease, &key, trainer, SpamTrainKind::Online)
            .await?;
        let trained = batch.len();
        self.record(batch, generation).await?;
        inner.metrics.learning("samples_ham", ham);
        inner.metrics.learning("samples_spam", spam);
        Ok(trained)
    }

    /// Traits de chaque échantillon : rangés, ou calculés du contenu. Un contenu en panne, ou de
    /// trop pour la mémoire du lot, est laissé au lot suivant.
    async fn prepare(
        &self,
        key: &FeatureKey,
        samples: Vec<SpamClaimedSample>,
    ) -> MailResult<Vec<Prepared>> {
        let metrics = &self.inner.metrics;
        let mut batch = Vec::with_capacity(samples.len());
        let mut kept = 0;
        let mut results = futures::stream::iter(samples)
            .map(|sample| async move {
                let stored = sample
                    .features
                    .as_ref()
                    .and_then(|bytes| MessageFeatures::from_bytes(bytes));
                let read = match stored {
                    Some(features) => Ok(features),
                    None => Err(self.read(key, &sample).await?),
                };
                Ok::<_, MailError>((sample, read))
            })
            .buffered(READERS);
        while let Some(result) = results.next().await {
            let (sample, read) = result?;
            let (features, fresh) = match read {
                Ok(features) => (features, None),
                Err(Read::Message(features, identities)) => (features, Some(identities)),
                Err(Read::Nothing) => {
                    metrics.learning("samples_unreadable", 1);
                    (MessageFeatures::default(), Some(Vec::new()))
                }
                Err(Read::Later) => {
                    metrics.learning("samples_postponed", 1);
                    continue;
                }
            };
            kept += features.len() * 12;
            batch.push(Prepared {
                account: account_trait(key, sample.account.as_ref())?,
                sample: sample.sample,
                spam: sample.label == SpamLabel::Spam,
                features,
                fresh,
            });
            if kept >= MAX_BATCH_FEATURES {
                break;
            }
        }
        Ok(batch)
    }

    async fn read(&self, key: &FeatureKey, sample: &SpamClaimedSample) -> MailResult<Read> {
        let inner = &self.inner;
        let Some(object) = &sample.object else {
            return Ok(Read::Nothing);
        };
        let size = u64::try_from(sample.size.unwrap_or(0)).unwrap_or(u64::MAX);
        if size > MAX_MESSAGE {
            return Ok(Read::Nothing);
        }
        // Message, arbre MIME et textes décodés, le temps de la lecture
        let needed = size
            .saturating_mul(3)
            .saturating_add(inner.settings.max_message_text_bytes as u64);
        let mut memory = inner.budget.reservation(MemoryClass::Read, needed);
        if memory.try_reserve_within_limit(needed).is_err() {
            return Ok(Read::Later);
        }
        let raw = match inner
            .learning
            .read_file(&object.to_sql(), MAX_MESSAGE)
            .await
        {
            Ok(raw) => raw,
            Err(error) => {
                tracing::warn!(code = %error.code(), "contenu d'un échantillon anti-spam non lu");
                return Ok(if lost(&error) {
                    Read::Nothing
                } else {
                    Read::Later
                });
            }
        };
        let rules = inner.rules.clone();
        let limits = inner.settings.text_limits();
        let domain = sample.domain.clone();
        let account = sample.account.as_ref().map(ToSql::to_sql);
        let key = key.clone();
        blocking(move || {
            let _memory = memory;
            let Some((tokens, origin)) = read_message(&rules, &raw, domain.as_deref(), limits)
            else {
                return Ok(Read::Nothing);
            };
            let identities = match (origin, account) {
                (Some(origin), Some(account)) => origin.identities(&key, &account)?,
                _ => Vec::new(),
            };
            Ok(Read::Message(key.features(&tokens)?, identities))
        })
        .await?
    }

    /// Échantillons déjà appris, les plus récents, de l'étiquette qui manque au lot.
    async fn replay(
        &self,
        tenant: &MailRecordId,
        key: &FeatureKey,
        ham: u64,
        spam: u64,
    ) -> MailResult<Vec<Prepared>> {
        let (label, missing) = if ham < spam {
            (SpamLabel::Ham, spam - ham)
        } else {
            (SpamLabel::Spam, ham - spam)
        };
        let missing = usize::try_from(missing)
            .unwrap_or(MAX_REPLAY)
            .min(MAX_REPLAY);
        let mut pages = Pages::new(tenant, label, true);
        let mut replayed = Vec::with_capacity(missing);
        while replayed.len() < missing {
            let Some(page) = pages.next(self, key).await? else {
                break;
            };
            replayed.extend(page);
        }
        replayed.truncate(missing);
        self.inner
            .metrics
            .learning("samples_replayed", replayed.len() as u64);
        Ok(replayed)
    }

    /// Modèle neuf appris des traits gardés de l'organisation : pages des deux étiquettes, les
    /// plus récentes d'abord ; celle qui en a moins est complétée par ses échantillons déjà lus,
    /// repris à tour de rôle ([`Kept`]), pour que chaque lot garde les classes à égalité. Rend
    /// l'entraîneur et le nombre d'échantillons repris.
    async fn rebuild(&self, lease: &Lease, key: &FeatureKey) -> MailResult<(Trainer, usize)> {
        let mut trainer = Trainer::new(lease.bits).map_err(|_| bad_model())?;
        let passes = epochs(
            u64::try_from(
                lease
                    .stored
                    .ham_samples
                    .unwrap_or(0)
                    .min(lease.stored.spam_samples.unwrap_or(0)),
            )
            .unwrap_or(0),
        );
        let mut sources = [SpamLabel::Ham, SpamLabel::Spam]
            .map(|label| (Pages::new(&lease.tenant, label, false), Kept::default()));
        let mut samples = 0;
        loop {
            let mut fresh = [0_u64; 2];
            let mut chunk: Vec<Arc<Prepared>> = Vec::new();
            for (index, (pages, kept)) in sources.iter_mut().enumerate() {
                if pages.read >= MAX_RETRAIN {
                    continue;
                }
                if let Some(page) = pages.next(self, key).await? {
                    fresh[index] = page.len() as u64;
                    for sample in page.into_iter().map(Arc::new) {
                        chunk.push(sample.clone());
                        kept.add(sample);
                    }
                }
            }
            if sources
                .iter()
                .all(|(pages, _)| pages.done || pages.read >= MAX_RETRAIN)
                && fresh == [0, 0]
            {
                break;
            }
            if fresh == [0, 0] {
                continue;
            }
            samples += usize::try_from(fresh[0] + fresh[1]).unwrap_or(usize::MAX);
            let largest = fresh[0].max(fresh[1]);
            for (own, (_, kept)) in fresh.iter().zip(&mut sources) {
                kept.draw(largest - own, &mut chunk);
            }
            trainer = blocking(move || {
                let samples: Vec<TrainingSample<'_>> =
                    chunk.iter().map(|sample| sample.training()).collect();
                trainer.count(fresh[0], fresh[1]);
                trainer.fit(&samples, passes);
                drop(samples);
                trainer
            })
            .await?;
            self.renew(lease, None).await?;
        }
        Ok((trainer, samples))
    }

    /// Bail renouvelé (même nœud, même génération), en annonçant `writing` ; perdu : tout est
    /// abandonné.
    async fn renew(&self, lease: &Lease, writing: Option<&str>) -> MailResult<()> {
        match self.claim(&lease.tenant, writing).await? {
            Some(renewed) if renewed.generation == lease.generation => Ok(()),
            _ => Err(MailError::Unavailable(
                "bail du modèle anti-spam perdu".into(),
            )),
        }
    }

    /// Écrit une version : clé annoncée sous le bail, fichier chiffré, puis `fn::mail_spam_model_commit` sous le bail ; un
    /// refus supprime le fichier. Le nœud garde aussitôt les poids.
    async fn commit(
        &self,
        lease: &mut Lease,
        key: &FeatureKey,
        trainer: Trainer,
        kind: SpamTrainKind,
    ) -> MailResult<()> {
        let inner = &self.inner;
        let bits = trainer.bits();
        let (bytes, classifier) =
            blocking(move || (trainer.to_bytes(), trainer.classifier())).await?;
        // Annoncée avant l'écriture : un arrêt brutal laisse de quoi retrouver le fichier (J50)
        let file = crate::ingest::MailIngest::model_key();
        self.renew(lease, Some(&file)).await?;
        let object = inner
            .learning
            .ingest
            .write_model(&lease.tenant, &file, Bytes::from(bytes))
            .await?;
        let params = SpamModelCommitParams {
            tenant: lease.tenant.to_sql(),
            node: inner.learning.node.clone(),
            generation: lease.generation,
            version: lease.version + 1,
            object: Some(object.clone()),
            kind: Some(kind),
            relabeled_at: lease.stored.relabeled_at,
            cleared: Vec::new(),
            abandoned: Vec::new(),
            release: false,
        };
        let written = CONFLICT_REPLAY
            .run(|| {
                inner
                    .learning
                    .ingest
                    .system()
                    .spam_model_commit(params.clone())
            })
            .await;
        let committed = match written {
            Ok(committed) => committed,
            Err(error) => {
                return Err(inner.learning.ingest.abandon(&object, error.into()).await);
            }
        };
        lease.version = committed.version;
        inner.metrics.learning("versions", 1);
        if inner.cache.fits(bits) {
            inner.cache.keep(
                &lease.tenant,
                LoadedModel {
                    version: committed.version,
                    reset_at: lease.stored.reset_at,
                    key: key.clone(),
                    classifier,
                },
            );
        }
        Ok(())
    }

    /// Marque les échantillons du lot appris, avec les traits calculés.
    async fn record(&self, batch: Vec<Prepared>, generation: i64) -> MailResult<()> {
        let inner = &self.inner;
        for chunk in batch.chunks(RECORD_CHUNK) {
            let params = SpamSampleRecordParams {
                node: inner.learning.node.clone(),
                generation,
                items: chunk
                    .iter()
                    .map(|sample| SpamSampleRecordItem {
                        sample: sample.sample.to_sql(),
                        features: sample
                            .fresh
                            .is_some()
                            .then(|| MailBytes::from(sample.features.to_bytes())),
                        reputation: sample.fresh.clone(),
                    })
                    .collect(),
            };
            let recorded = CONFLICT_REPLAY
                .run(|| {
                    inner
                        .learning
                        .ingest
                        .system()
                        .spam_sample_record(params.clone())
                })
                .await?;
            inner
                .metrics
                .learning("samples_lost", recorded.lost.len() as u64);
        }
        Ok(())
    }

    /// Supprime les fichiers des versions déjà remplacées **avant** ce bail (celui que ce bail
    /// remplace sert encore une fois à un nœud en train de le lire) et ceux qu'un bail précédent
    /// a écrits sans les valider, puis rend le bail. Rend le nombre de fichiers supprimés.
    async fn release(&self, lease: &Lease) -> MailResult<usize> {
        let inner = &self.inner;
        let mut cleared = Vec::new();
        for object in lease.stored.retired.iter().flatten() {
            let object = object.to_sql();
            match inner.learning.ingest.storage().delete(&object).await {
                Ok(_) => cleared.push(object),
                // Supprimé par un passage arrêté avant de le noter
                Err(error)
                    if matches!(
                        error.code().as_str(),
                        "STORAGE_OBJECT_NOT_FOUND" | "STORAGE_OBJECT_STATE_INVALID"
                    ) =>
                {
                    cleared.push(object);
                }
                Err(error) => {
                    tracing::warn!(code = %error.code(), "fichier d'un ancien modèle anti-spam non supprimé : repris plus tard");
                }
            }
        }
        let (abandoned, unreferenced) = self.sweep(lease).await;
        let removed = cleared.len() + unreferenced;
        let params = SpamModelCommitParams {
            tenant: lease.tenant.to_sql(),
            node: inner.learning.node.clone(),
            generation: lease.generation,
            version: lease.version,
            object: None,
            kind: None,
            relabeled_at: None,
            cleared,
            abandoned,
            release: true,
        };
        CONFLICT_REPLAY
            .run(|| {
                inner
                    .learning
                    .ingest
                    .system()
                    .spam_model_commit(params.clone())
            })
            .await?;
        inner.metrics.learning("files_removed", removed as u64);
        Ok(removed)
    }

    /// Fichiers annoncés par un bail précédent et jamais validés (arrêt brutal, refus) : rend les
    /// clés soldées et le nombre de fichiers supprimés. Le bail qui les écrivait est échu ou
    /// rendu : aucune validation ne peut plus les prendre. Un fichier encore absent ou en cours
    /// d'écriture est revu au bail suivant, pendant [`ABANDONED_AFTER`].
    async fn sweep(&self, lease: &Lease) -> (Vec<String>, usize) {
        let ingest = &self.inner.learning.ingest;
        let (mut settled, mut removed) = (Vec::new(), 0);
        let stored = &lease.stored;
        let referenced: Vec<&MailRecordId> = stored
            .object
            .iter()
            .chain(stored.retired.iter().flatten())
            .collect();
        for writing in lease.stored.writing.iter().flatten() {
            let old = writing.at.timestamp() + ABANDONED_AFTER < unix_now();
            let found = match ingest.find_model(&lease.tenant, &writing.key).await {
                Ok(found) => found,
                Err(error) => {
                    tracing::warn!(code = %error.code(), "fichier d'un modèle anti-spam jamais validé illisible : repris plus tard");
                    continue;
                }
            };
            match found {
                // Garde : jamais un fichier que la fiche référence
                Some(object) if referenced.contains(&&object.id) => {
                    settled.push(writing.key.clone());
                }
                Some(object) if object.state == ObjectState::Available => {
                    match ingest.storage().delete(&object.id.to_sql()).await {
                        Ok(_) => {
                            settled.push(writing.key.clone());
                            removed += 1;
                        }
                        Err(error) => {
                            tracing::warn!(code = %error.code(), "fichier d'un modèle anti-spam jamais validé non supprimé : repris plus tard");
                        }
                    }
                }
                // Écriture interrompue : `lyxal_storage` retire lui-même ce qui reste en attente
                _ if old => settled.push(writing.key.clone()),
                _ => {}
            }
        }
        (settled, removed)
    }

    /// Passage de la tâche `mail.spam_retrain` : réentraîne les modèles dont une étiquette a
    /// changé, supprime les fichiers retirés des autres. S'arrête entre deux organisations.
    pub async fn retrain_due(&self, cancel: &CancellationToken) -> MailResult<RetrainReport> {
        let system = self.inner.learning.ingest.system();
        let mut report = RetrainReport::default();
        let mut after = None;
        loop {
            let page = system
                .spam_retrain_due(SpamRetrainDueParams { limit: None, after })
                .await?;
            for due in page.models {
                if cancel.is_cancelled() {
                    return Ok(report);
                }
                let _turn = self.inner.turn.lock().await;
                if let Err(error) = self.retrain(&due.tenant, due.retrain, &mut report).await {
                    report.failed += 1;
                    self.inner.metrics.learning("retrain_failed", 1);
                    tracing::warn!(code = %error.code(), "réentraînement anti-spam d'une organisation en échec");
                }
            }
            match page.next {
                Some(next) => after = Some(next.to_sql()),
                None => break,
            }
        }
        if report.failed > 0 {
            self.inner.failures.fetch_add(1, Ordering::Relaxed);
        } else {
            self.inner.failures.store(0, Ordering::Relaxed);
        }
        Ok(report)
    }

    async fn retrain(
        &self,
        tenant: &MailRecordId,
        full: bool,
        report: &mut RetrainReport,
    ) -> MailResult<()> {
        let Some(mut lease) = self.claim(tenant, None).await? else {
            return Ok(());
        };
        let done = if full {
            self.retrain_leased(&mut lease).await
        } else {
            Ok(0)
        };
        let released = self.release(&lease).await;
        let samples = done?;
        report.files_removed += released?;
        if full {
            report.retrained += 1;
            report.samples += samples;
        }
        Ok(())
    }

    async fn retrain_leased(&self, lease: &mut Lease) -> MailResult<usize> {
        let started = Instant::now();
        let key = self
            .inner
            .learning
            .feature_key(&lease.tenant, lease.stored.key.as_ref())
            .await?;
        let _memory = self.trainer_memory(lease.bits)?;
        let (trainer, samples) = self.rebuild(lease, &key).await?;
        self.commit(lease, &key, trainer, SpamTrainKind::Full)
            .await?;
        self.inner.metrics.learning("retrained", 1);
        self.inner.metrics.duration("retrain", started.elapsed());
        Ok(samples)
    }

    /// Mémoire de l'état d'un entraîneur et de son fichier, prise sur le budget du nœud.
    fn trainer_memory(&self, bits: u8) -> MailResult<crate::net::MemoryReservation> {
        let needed = 32_u64 << bits;
        let mut memory = self.inner.budget.reservation(MemoryClass::Read, needed);
        memory
            .try_reserve_within_limit(needed)
            .map_err(|_| MailError::Unavailable("mémoire de l'apprentissage anti-spam".into()))?;
        Ok(memory)
    }
}

fn bad_model() -> MailError {
    MailError::Unavailable("taille du modèle anti-spam inattendue".to_string())
}

fn count(batch: &[Prepared]) -> (u64, u64) {
    let useful = || batch.iter().filter(|sample| !sample.features.is_empty());
    let spam = useful().filter(|sample| sample.spam).count() as u64;
    (useful().count() as u64 - spam, spam)
}

/// Bail tenu sur le modèle d'une organisation.
struct Lease {
    tenant: MailRecordId,
    generation: i64,
    version: i64,
    bits: u8,
    stored: SpamModelLease,
}

/// Échantillons d'une étiquette déjà lus par un réentraînement, les derniers gardés dans des
/// bornes et repris à tour de rôle : aucun ne revient avant que tous aient servi.
#[derive(Default)]
struct Kept {
    samples: VecDeque<Arc<Prepared>>,
    bytes: usize,
}

impl Kept {
    fn add(&mut self, sample: Arc<Prepared>) {
        self.bytes += sample.features.len() * 12;
        self.samples.push_back(sample);
        while self.samples.len() > MAX_REPLAY
            || (self.bytes > MAX_BATCH_FEATURES / 2 && self.samples.len() > 1)
        {
            if let Some(oldest) = self.samples.pop_front() {
                self.bytes -= oldest.features.len() * 12;
            }
        }
    }

    /// Ajoute `missing` échantillons à `chunk` ; rien si l'étiquette n'en a encore aucun.
    fn draw(&mut self, missing: u64, chunk: &mut Vec<Arc<Prepared>>) {
        for _ in 0..missing {
            let Some(sample) = self.samples.pop_front() else {
                return;
            };
            chunk.push(sample.clone());
            self.samples.push_back(sample);
        }
    }
}

/// Lecture page par page des échantillons gardés d'une étiquette.
struct Pages {
    params: SpamSamplePageParams,
    read: usize,
    done: bool,
}

impl Pages {
    fn new(tenant: &MailRecordId, label: SpamLabel, trained: bool) -> Self {
        Self {
            params: SpamSamplePageParams {
                tenant: tenant.to_sql(),
                label,
                trained,
                cursor: None,
                limit: PAGE,
            },
            read: 0,
            done: false,
        }
    }

    /// Page suivante (vide si ses échantillons n'ont pas de traits) ; `None` à la fin.
    async fn next(
        &mut self,
        trainer: &SpamTrainer,
        key: &FeatureKey,
    ) -> MailResult<Option<Vec<Prepared>>> {
        if self.done {
            return Ok(None);
        }
        let page = trainer
            .inner
            .learning
            .ingest
            .system()
            .spam_sample_page(self.params.clone())
            .await?;
        self.done = page.cursor.is_none();
        self.params.cursor = page.cursor;
        self.read += usize::try_from(PAGE).unwrap_or_default();
        let spam = self.params.label == SpamLabel::Spam;
        let mut samples = Vec::with_capacity(page.samples.len());
        for kept in page.samples {
            let Some(features) = MessageFeatures::from_bytes(&kept.features) else {
                trainer.inner.metrics.learning("samples_unreadable", 1);
                continue;
            };
            if features.is_empty() {
                continue;
            }
            samples.push(Prepared {
                account: account_trait(key, kept.account.as_ref())?,
                sample: kept.sample,
                spam,
                features,
                fresh: None,
            });
        }
        Ok(Some(samples))
    }
}

/// Ce que nos en-têtes de réception disent d'un message rangé, et le message sans eux : à la
/// remise, les jetons sont tirés des octets reçus ; l'apprentissage doit voir les mêmes.
#[derive(Debug, Default, PartialEq, Eq)]
struct Stored<'x> {
    sender: String,
    ehlo: Option<String>,
    reverse: Option<String>,
    dmarc: Option<DmarcResult>,
    /// Contrôles réussis ; absents : message sans nos en-têtes de réception.
    checks: Option<Checks>,
    message: &'x [u8],
}

/// Sépare nos en-têtes de tête (`Return-Path`, `X-Spam-*`, un `Received`, un
/// `Authentication-Results`) du message reçu. Sans `Return-Path` en tête (message déposé par
/// son titulaire), rien n'est retiré.
fn stored_parts(raw: &[u8]) -> Stored<'_> {
    let mut parts = Stored {
        message: raw,
        ..Stored::default()
    };
    let Ok(headers) = MessageHeaders::parse(raw) else {
        return parts;
    };
    let mut position = 0;
    let (mut received, mut results) = (false, false);
    let mut client = None;
    for (index, field) in headers.fields.iter().enumerate() {
        let value = String::from_utf8_lossy(field.value);
        if index == 0 {
            if !field.is("Return-Path") {
                return parts;
            }
            parts.sender = value
                .trim()
                .trim_start_matches('<')
                .trim_end_matches('>')
                .to_string();
        } else if field.is("X-Spam-Status") || field.is("X-Spam-Score") {
        } else if field.is("Received") && !received {
            received = true;
            (parts.ehlo, parts.reverse, client) = received_from(&value);
        } else if field.is("Authentication-Results") && received && !results {
            results = true;
            let found = read_results(field.value).map(|(_, results)| results);
            let found = found.unwrap_or_default();
            parts.dmarc =
                found
                    .iter()
                    .find(|entry| entry.method == "dmarc")
                    .map(|entry| match entry.result.as_str() {
                        "pass" => DmarcResult::Pass,
                        "fail" => DmarcResult::Fail,
                        "temperror" => DmarcResult::TempError,
                        "permerror" => DmarcResult::PermError,
                        _ => DmarcResult::None,
                    });
            let passed = |method: &str, property: &str| {
                found
                    .iter()
                    .filter(|entry| entry.method == method && entry.result == "pass")
                    .filter_map(|entry| entry.property(property).map(str::to_string))
                    .collect::<Vec<_>>()
            };
            parts.checks = Some(Checks {
                dmarc: passed("dmarc", "header.from"),
                dkim: passed("dkim", "header.d"),
                spf: !passed("spf", "smtp.mailfrom").is_empty(),
                ip: client,
            });
        } else {
            break;
        }
        position += field.raw.len();
    }
    parts.message = raw.get(position..).unwrap_or_default();
    parts
}

/// Nom annoncé, nom inverse confirmé et adresse du client de notre `Received` :
/// `from <nom> (<inverse> [<adresse>])` ; aucun pour la route locale (`by <nous> with LOCAL`).
fn received_from(value: &str) -> (Option<String>, Option<String>, Option<IpAddr>) {
    let mut words = value.split_whitespace();
    if words.next() != Some("from") {
        return (None, None, None);
    }
    let ehlo = words.next().map(str::to_string);
    let first = words.next().and_then(|word| word.strip_prefix('('));
    let (reverse, client) = match first {
        Some(word) if word.starts_with('[') => (None, Some(word)),
        Some(word) if !word.is_empty() => (Some(word.to_string()), words.next()),
        _ => (None, None),
    };
    let client = client
        .and_then(|word| word.strip_prefix('[')?.split_once(']'))
        .map(|(address, _)| address.strip_prefix("IPv6:").unwrap_or(address))
        .and_then(|address| address.parse().ok());
    (ehlo, reverse, client)
}

/// Trait du compte d'un échantillon ; adresse piège : aucun, l'organisation seule apprend.
fn account_trait(key: &FeatureKey, account: Option<&MailRecordId>) -> MailResult<u64> {
    match account {
        Some(account) => key.account(&account.to_sql()),
        None => Ok(NO_ACCOUNT),
    }
}

/// Jetons et origine d'un message rangé ; `None` : illisible. Pas d'origine pour un message
/// déposé par son titulaire : rien n'en garantit l'expéditeur.
fn read_message(
    rules: &RuleSet,
    raw: &[u8],
    domain: Option<&str>,
    limits: TextLimits,
) -> Option<(MessageTokens, Option<Origin>)> {
    let parts = stored_parts(raw);
    let message = lyxal_mail_proto::sieve::parse_message(parts.message)?;
    let origin = parts
        .checks
        .as_ref()
        .map(|checks| Origin::read(&message, &parts.sender, checks));
    let texts = MessageTexts::new(&message, limits);
    let input = SpamInput {
        // Jamais lu par les jetons : l'adresse du client n'en est pas un
        remote_ip: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
        ehlo_domain: parts.ehlo.as_deref(),
        authenticated_as: None,
        is_tls: false,
        env_from: &parts.sender,
        env_from_smtputf8: false,
        env_from_8bit: false,
        env_rcpt_to: Vec::new(),
        spf_mail_from: None,
        spf_ehlo: None,
        dkim: Vec::new(),
        arc: None,
        dmarc: parts.dmarc,
        dmarc_policy: None,
        iprev: None,
        iprev_ptr: parts.reverse.as_deref(),
        received_at: unix_now(),
        local_domains: domain.into_iter().collect(),
        spam_trap: false,
        local_route: false,
        deadline: Some(Instant::now() + READ_DEADLINE),
    };
    Some((MessageTokens::read(rules, &message, &texts, input), origin))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn kept(account: u64) -> Arc<Prepared> {
        Arc::new(Prepared {
            sample: MailRecordId::new("mail_spam_sample", account.to_string()),
            account,
            spam: false,
            features: MessageFeatures::default(),
            fresh: None,
        })
    }

    #[test]
    fn the_smaller_class_is_replayed_in_turn_to_match_the_other() {
        // 129 échantillons sains contre 12 800 indésirables : 100 lots de 128
        let mut samples = Kept::default();
        for account in 0..129 {
            samples.add(kept(account));
        }
        let mut chunk = Vec::new();
        for _ in 0..100 {
            samples.draw(128, &mut chunk);
        }
        assert_eq!(chunk.len(), 12_800);
        let mut uses = BTreeMap::new();
        for sample in &chunk {
            *uses.entry(sample.account).or_insert(0) += 1;
        }
        assert_eq!(uses.len(), 129);
        assert!(uses.values().all(|count| (99..=100).contains(count)));
        // Étiquette sans échantillon : rien à reprendre ; réserve bornée, les derniers gardés
        let mut empty = Vec::new();
        Kept::default().draw(5, &mut empty);
        assert!(empty.is_empty());
        for account in 1_000..1_000 + 2 * MAX_REPLAY as u64 {
            samples.add(kept(account));
        }
        assert_eq!(samples.samples.len(), MAX_REPLAY);
    }

    #[test]
    fn our_reception_headers_are_read_then_removed() {
        let raw = b"Return-Path: <a@b.test>\r\nX-Spam-Status: No, score=1.00, required=5.00\r\nX-Spam-Score: 1.00\r\nReceived: from mail.b.test (host.b.test [192.0.2.1])\r\n\tby mx.alpha.test with ESMTPS id 1;\r\n\tThu, 1 Jan 2026 00:00:00 +0000\r\nAuthentication-Results: mx.alpha.test;\r\n\tspf=pass smtp.mailfrom=b.test;\r\n\tdmarc=pass header.from=b.test\r\nReceived: from x by y\r\nSubject: s\r\n\r\nc\r\n";
        let parts = stored_parts(raw);
        assert_eq!(parts.sender, "a@b.test");
        assert_eq!(parts.ehlo.as_deref(), Some("mail.b.test"));
        assert_eq!(parts.reverse.as_deref(), Some("host.b.test"));
        assert_eq!(parts.dmarc, Some(DmarcResult::Pass));
        assert_eq!(
            parts.checks,
            Some(Checks {
                dmarc: vec!["b.test".into()],
                dkim: Vec::new(),
                spf: true,
                ip: Some("192.0.2.1".parse().unwrap()),
            })
        );
        assert_eq!(
            parts.message,
            b"Received: from x by y\r\nSubject: s\r\n\r\nc\r\n"
        );
    }

    #[test]
    fn a_message_deposited_by_its_owner_is_kept_whole() {
        let raw = b"Received: from x by y\r\nSubject: s\r\n\r\nc\r\n";
        assert_eq!(stored_parts(raw).message, raw);
        assert_eq!(stored_parts(raw).checks, None);
        // Route locale : ni nom annoncé, ni nom inverse
        assert_eq!(
            received_from(" by mail.alpha.test with LOCAL id 1; date"),
            (None, None, None)
        );
        assert_eq!(
            received_from(" from mail.b.test ([IPv6:2001:db8::1])\r\n\tby mx"),
            (
                Some("mail.b.test".to_string()),
                None,
                Some("2001:db8::1".parse().unwrap())
            )
        );
    }
}
