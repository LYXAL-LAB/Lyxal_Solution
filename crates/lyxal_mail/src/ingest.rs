// SPDX-License-Identifier: AGPL-3.0-only

//! Dépôt d'un message brut (RFC 5322) dans un compte : les deux chemins d'écriture d'un message.
//!
//! **Dépôt par un titulaire** ([`MailIngest::deliver`], plan du lot 4, §3 ; `APPEND`, lot 8) :
//!
//! 1. lecture MIME (`lyxal_mail_proto::mime::parse_deposit`), en mémoire réservée sur le budget
//!    des dépôts ; un message sans aucun champ d'en-tête est accepté au seul dépôt du titulaire
//!    (enveloppe vide, une partie `text/plain` ; décision du CTO du 2026-12-03, question Q1 du
//!    lot 9), refusé à la réception SMTP et au dépôt authentifié (587, 465) ;
//! 2. `fn::mail_content_begin` sous la session de l'appelant (droits, taille, quota) ;
//! 3. écriture chiffrée du fichier par `lyxal_storage` sous la session système de l'hôte, dans
//!    le bucket chiffré `lyxal-mail` de l'organisation (créé à la première écriture) ;
//! 4. `fn::mail_content_attach` sous la session système ;
//! 5. `fn::mail_message_create` sous la session de l'appelant.
//!
//! Un message écrit, importé ou copié par JMAP suit le même chemin ([`MailIngest::store_content`]),
//! sous la session système après une preuve `AccountGrant` ; un fichier téléversé aussi, en flux
//! ([`MailIngest::store_upload`], `fn::mail_upload_*`).
//!
//! **Remise d'un message reçu par SMTP** ([`MailIngest::receive`], plan du lot 5, §9 et §10.3),
//! sous la session système de l'hôte, en quatre allers-retours par compte au lieu de six :
//!
//! 1. lecture MIME, en mémoire réservée ;
//! 2. `fn::mail_delivery_begin` (compte, taille, quota, idempotence) : un message déjà remis à
//!    ce compte s'arrête ici, sans rien écrire ;
//! 3. écriture chiffrée du fichier par `lyxal_storage` ;
//! 4. `fn::mail_delivery_commit`, à son tour dans l'ordre du compte et groupée avec les remises
//!    qui attendent ([`AccountQueue`]) : lien du fichier, inscription, fiche d'idempotence,
//!    événement `mail.message.received`, en une transaction.
//!
//! Le chiffrement est obligatoire (décision M1) : sans service de clés ni support, rien n'est
//! réservé ni écrit (`MAIL_CONTENT_UNAVAILABLE`, à réessayer), jamais en clair. Atomicité en cas
//! d'échec (aucun octet en clair n'est jamais rangé) :
//!
//! * écriture du fichier en échec : `lyxal_storage` retire ses octets et sa fiche ;
//! * refus du lien (dépôt, étape 4) ou de l'élément du lot (remise, étape 4) : le fichier, que
//!   rien ne référence, est supprimé aussitôt (ses octets chiffrés et sa clé scellée sont retirés
//!   par le nettoyage du stockage) ;
//! * refus de l'inscription (dépôt, étape 5) : le contenu lié au fichier reste sans lecteur ; la
//!   maintenance le retire avec son fichier, dans la même transaction, à la fin de son délai
//!   d'une heure (`fn::mail_content_expire`). Le fichier ne peut pas être supprimé avant : il est
//!   référencé par le contenu (`STORAGE_OBJECT_IN_USE`) ;
//! * contenu réservé sans fichier : retiré par la maintenance à la fin de son délai.
//!
//! Une panne dont on ne sait pas si l'écriture a eu lieu (transport) ne fait rien supprimer :
//! la maintenance tranche (un contenu inscrit a un lecteur et reste). Une écriture refusée pour
//! conflit de transaction est rejouée, trois fois au plus.

use bytes::Bytes;
use futures::{Stream, StreamExt};
use lyxal_mail_proto::mime::{parse, parse_deposit, MimeLimits, ParsedMessage};
use lyxal_storage::models::{
    Bucket, BucketCreateParams, BucketListParams, ObjectGetParams, StoredObject,
};
use lyxal_storage::{PutRequest, StorageService};
use lyxal_surreal::{ConflictReplay, LyxalSurrealError, RecordId, ToSql};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::delivery::{AccountQueue, DeliveryOutcome, QueueStats};
use crate::error::{MailError, MailResult};
use crate::mime::{delivery_item, message_params, DeliveryFlags};
use crate::models::{
    ContentAttachParams, ContentBeginParams, ContentReservation, DeliveryBeginParams,
    DeliveryLearn, DeliveryReservation, DeliverySieve, DeliveryTarget, MailDatetime, MailRecordId,
    Message, Reception, UploadBeginParams, UploadCommitParams, UploadReleaseParams,
    UploadReservation, UploadStored,
};
use crate::net::{MemoryBudget, MemoryClass, MemoryReservation};
use crate::search::{SearchIndex, SearchTerms};
use crate::store::MailStore;

/// Nom du bucket chiffré du courrier dans chaque organisation.
pub const MAIL_BUCKET: &str = "lyxal-mail";
/// Nom de fichier d'un message dans le stockage (sans donnée personnelle).
const FILE_NAME: &str = "message.eml";
/// Type annoncé d'un message.
const CONTENT_TYPE: &str = "message/rfc822";
/// Rejeu d'une écriture refusée pour conflit de transaction (annulée par la base, sans effet) :
/// 3 rejeux au plus ; toute autre erreur est rendue telle quelle (`lyxal_surreal::ConflictReplay`).
pub(crate) const CONFLICT_REPLAY: ConflictReplay = ConflictReplay::new(3);
/// Buckets lus par page dans une organisation pour trouver celui du courrier.
const BUCKET_PAGE: i64 = 1_000;
/// Organisations dont le bucket du courrier est gardé en mémoire (au-delà : table vidée).
const KNOWN_BUCKETS: usize = 4_096;

/// Mémoire d'un fichier écrit en flux : deux parties du stockage, l'une remplie et l'autre envoyée.
pub(crate) const UPLOAD_MEMORY: u64 = 2 * lyxal_storage::PART_SIZE as u64;

/// Message à déposer par son titulaire.
#[derive(Debug, Clone)]
pub struct Delivery {
    /// Compte (`mail_account:<clé>`).
    pub account: String,
    /// Dossier du compte (`mail_mailbox:<clé>`).
    pub mailbox: String,
    /// Message brut (RFC 5322).
    pub raw: Bytes,
    /// Date interne (absente : maintenant).
    pub received_at: Option<MailDatetime>,
    /// Drapeaux et mots-clés.
    pub flags: DeliveryFlags,
}

/// Message reçu par SMTP, à remettre à un compte destinataire.
#[derive(Debug, Clone)]
pub struct ReceivedDelivery {
    /// Compte destinataire (`mail_account:<clé>`, rendu par `fn::mail_recipient_resolve`).
    pub account: String,
    /// Organisation du compte (rendue par `fn::mail_recipient_resolve`).
    pub tenant: MailRecordId,
    /// Dossiers de remise (1 à 8 ; aucun : message écarté, rien n'est inscrit).
    pub targets: Vec<DeliveryTarget>,
    /// Message brut à ranger (RFC 5322, nos en-têtes de réception compris).
    pub raw: Bytes,
    /// Date interne (absente : maintenant).
    pub received_at: Option<MailDatetime>,
    /// Empreinte d'idempotence ([`crate::delivery_key`]).
    pub delivery_key: String,
    /// Résultats des contrôles à la réception.
    pub reception: Reception,
    /// Termes de l'index plein texte, calculés une fois par l'étape « index » de la chaîne de
    /// remise pour tous les comptes servis ; absents : calculés au dépôt, si l'index est actif.
    pub terms: Option<SearchTerms>,
    /// Échantillon d'apprentissage écrit avec l'inscription (réponse reconnue, message jugé
    /// sain ; plan du lot 11, décision J6).
    pub learn: Option<DeliveryLearn>,
    /// Avis de non-remise : admis dans un compte suspendu, dont un envoi différé vient d'être
    /// arrêté.
    pub notice: bool,
}

/// Remise réservée par [`MailIngest::reserve`], à finir par [`MailIngest::complete`].
pub(crate) struct Reserved {
    content: MailRecordId,
    storage_key: String,
    parsed: ParsedMessage,
    size: u64,
    _memory: Option<MemoryReservation>,
}

/// Issue de [`MailIngest::reserve`].
pub(crate) enum Reservation {
    /// Contenu réservé : remise à finir.
    Reserved(Box<Reserved>),
    /// Message déjà remis à ce compte : rien à faire.
    Duplicate {
        /// Fiches inscrites par la première remise (vide : message écarté ou refusé).
        messages: Vec<MailRecordId>,
        /// Raison du refus du filtre Sieve à la première remise (`reject`, `ereject`).
        rejected: Option<String>,
    },
}

/// Service de dépôt des messages.
#[derive(Clone)]
pub struct MailIngest {
    system: MailStore,
    storage: StorageService,
    backend: String,
    limits: MimeLimits,
    memory: Option<MemoryBudget>,
    queue: Arc<AccountQueue>,
    buckets: Arc<Mutex<HashMap<String, String>>>,
    search: Option<SearchIndex>,
}

impl MailIngest {
    /// Dépôt sur la session système de l'hôte (`system`) et le stockage de l'hôte (`storage` :
    /// session système, supports et service de clés des buckets chiffrés). Le bucket du courrier
    /// d'une organisation est créé sur le support `backend` à sa première écriture.
    pub fn new(system: MailStore, storage: StorageService, backend: impl Into<String>) -> Self {
        Self {
            queue: Arc::new(AccountQueue::new(system.clone())),
            system,
            storage,
            backend: backend.into(),
            limits: MimeLimits::default(),
            memory: None,
            buckets: Arc::new(Mutex::new(HashMap::new())),
            search: None,
        }
    }

    /// Indexe chaque message inscrit dans l'index plein texte, après l'inscription et hors de
    /// sa transaction (plan du lot 9, décision R4) ; un échec laisse le contenu au worker.
    pub fn with_search(mut self, search: SearchIndex) -> Self {
        self.search = Some(search);
        self
    }

    /// Limites de la lecture MIME (par défaut : 20 niveaux, 1 000 parties, 1 000 adresses).
    pub fn with_limits(mut self, limits: MimeLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Réserve la mémoire de chaque dépôt (taille du message) sur ce budget ; un budget épuisé
    /// fait refuser le dépôt (`MAIL_CONTENT_UNAVAILABLE`, à réessayer).
    pub fn with_memory(mut self, budget: MemoryBudget) -> Self {
        self.memory = Some(budget);
        self
    }

    /// Vrai si un dépôt peut aboutir : au moins un support et le service de clés des fichiers.
    pub fn is_available(&self) -> bool {
        self.storage.is_configured() && self.storage.encryption_available()
    }

    /// Index plein texte, s'il est actif.
    pub(crate) fn search(&self) -> Option<&SearchIndex> {
        self.search.as_ref()
    }

    /// Session système de l'hôte.
    pub(crate) fn system(&self) -> &MailStore {
        &self.system
    }

    /// Relevé de l'ordre des inscriptions des remises (lots, conflits rejoués).
    pub fn delivery_stats(&self) -> QueueStats {
        self.queue.stats()
    }

    /// Dépose un message au nom de l'appelant (`caller` : sa session, qui détermine ses droits)
    /// et rend le message inscrit.
    pub async fn deliver(&self, caller: &MailStore, delivery: Delivery) -> MailResult<Message> {
        let _reservation = self.admit(&delivery.raw)?;
        let parsed = parse_deposit(&delivery.raw, &self.limits)?;
        let reserved = self
            .store_content(caller, &delivery.account, delivery.raw.clone())
            .await?;
        let params = message_params(
            &parsed,
            reserved.content.to_sql(),
            delivery.mailbox,
            delivery.received_at.unwrap_or_else(MailDatetime::now),
            delivery.flags,
        );
        // Inscription refusée : contenu et fichier retirés ensemble par la maintenance
        let message = CONFLICT_REPLAY
            .run(|| caller.message_create(params.clone()))
            .await?;
        if let Ok(account) = RecordId::parse_simple(&delivery.account) {
            self.index(&reserved, &account, delivery.raw).await;
        }
        Ok(message)
    }

    /// Range un message, sans l'inscrire : contenu réservé sous la session `caller` (celle du
    /// titulaire, ou celle de l'hôte après une preuve `AccountGrant`), fichier chiffré, lien.
    pub(crate) async fn store_content(
        &self,
        caller: &MailStore,
        account: &str,
        raw: Bytes,
    ) -> MailResult<ContentReservation> {
        self.ready()?;
        let size = raw.len() as u64;
        let begin = ContentBeginParams {
            account: account.to_string(),
            size: i64::try_from(size).unwrap_or(i64::MAX),
            protection: None,
        };
        let reserved = CONFLICT_REPLAY
            .run(|| caller.content_begin(begin.clone()))
            .await?;
        let object_id = self
            .write_file(
                &reserved.tenant,
                &reserved.bucket_name,
                &reserved.key,
                raw,
                size,
            )
            .await?;
        let attach = ContentAttachParams {
            content: reserved.content.to_sql(),
            object: object_id.clone(),
        };
        if let Err(error) = CONFLICT_REPLAY
            .run(|| self.system.content_attach(attach.clone()))
            .await
        {
            return Err(self.abandon(&object_id, error.into()).await);
        }
        Ok(reserved)
    }

    /// Indexe un message inscrit ; un échec laisse le contenu au worker.
    pub(crate) async fn index(
        &self,
        reserved: &ContentReservation,
        account: &MailRecordId,
        raw: Bytes,
    ) {
        if let Some(search) = &self.search {
            search
                .index_new(&reserved.tenant, account, &reserved.content, None, raw)
                .await;
        }
    }

    /// Range un fichier téléversé, lu en flux, après une preuve `AccountGrant` : place réservée,
    /// fichier chiffré, fiche. Au-delà de la taille permise, la lecture s'arrête
    /// (`MAIL_MESSAGE_TOO_LARGE`) ; en échec, la place est rendue. Mémoire :
    /// [`UPLOAD_MEMORY`], à compter par l'appelant.
    pub(crate) async fn store_upload<S, E>(
        &self,
        params: UploadBeginParams,
        content: S,
    ) -> MailResult<UploadStored>
    where
        S: Stream<Item = Result<Bytes, E>> + Send,
        E: std::fmt::Display + Send,
    {
        self.ready()?;
        let reserved = CONFLICT_REPLAY
            .run(|| self.system.upload_begin(params.clone()))
            .await?;
        let max = u64::try_from(reserved.max_size).unwrap_or_default();
        let too_large = AtomicBool::new(false);
        let mut read = 0;
        let content = content.map(|chunk| {
            let chunk = chunk.map_err(|error| error.to_string())?;
            read += chunk.len() as u64;
            if read > max {
                too_large.store(true, Ordering::Relaxed);
                return Err("fichier trop grand".to_string());
            }
            Ok(chunk)
        });
        let stored = self.write_upload(&reserved, &params, content).await;
        if stored.is_err() {
            let release = UploadReleaseParams {
                account: params.account,
                upload: reserved.upload,
            };
            let released = CONFLICT_REPLAY
                .run(|| self.system.upload_release(release.clone()))
                .await;
            if let Err(error) = released.map_err(MailError::from) {
                tracing::warn!(code = %error.code(), "place d'un téléversement non rendue : retirée par la maintenance");
            }
        }
        if too_large.load(Ordering::Relaxed) {
            return Err(MailError::Refused {
                code: "MAIL_MESSAGE_TOO_LARGE".to_string(),
                retryable: false,
            });
        }
        stored
    }

    async fn write_upload(
        &self,
        reserved: &UploadReservation,
        params: &UploadBeginParams,
        content: impl Stream<Item = Result<Bytes, String>> + Send,
    ) -> MailResult<UploadStored> {
        // Le type annoncé par le client reste dans la fiche : il ne concerne pas le stockage
        let object = self
            .put_file(
                &reserved.tenant,
                &reserved.bucket_name,
                &reserved.key,
                content,
                params.size.and_then(|size| u64::try_from(size).ok()),
                ("upload", "application/octet-stream"),
            )
            .await?;
        let commit = UploadCommitParams {
            account: params.account.clone(),
            upload: reserved.upload.clone(),
            object: object.clone(),
        };
        match CONFLICT_REPLAY
            .run(|| self.system.upload_commit(commit.clone()))
            .await
        {
            Ok(stored) => Ok(stored),
            Err(error) => Err(self.abandon(&object, error.into()).await),
        }
    }

    /// Remet un message reçu par SMTP à un compte, sous la session système : inscrit à son tour
    /// dans l'ordre du compte, avec les remises du même compte qui attendent. Un message déjà
    /// remis à ce compte (même empreinte) n'est ni écrit ni inscrit à nouveau.
    pub async fn receive(&self, delivery: ReceivedDelivery) -> MailResult<DeliveryOutcome> {
        match self
            .reserve(
                &delivery.account,
                &delivery.raw,
                &delivery.delivery_key,
                delivery.notice,
            )
            .await?
        {
            Reservation::Duplicate { messages, rejected } => {
                Ok(DeliveryOutcome::replayed(messages, rejected))
            }
            Reservation::Reserved(reserved) => self.complete(reserved, delivery, None).await,
        }
    }

    /// Première moitié d'une remise : contrôles, lecture MIME et `fn::mail_delivery_begin`
    /// (contenu réservé, ou message déjà remis à ce compte). La chaîne de remise exécute le
    /// script Sieve du compte entre les deux moitiés : un message déjà remis ne rejoue aucun
    /// script (plan du lot 10, §4.4, point 2).
    pub(crate) async fn reserve(
        &self,
        account: &str,
        raw: &Bytes,
        delivery_key: &str,
        notice: bool,
    ) -> MailResult<Reservation> {
        let memory = self.admit(raw)?;
        let size = raw.len() as u64;
        let parsed = parse(raw, &self.limits)?;
        let begin = DeliveryBeginParams {
            account: account.to_string(),
            size: i64::try_from(size).unwrap_or(i64::MAX),
            delivery_key: delivery_key.to_string(),
            notice,
        };
        match CONFLICT_REPLAY
            .run(|| self.system.delivery_begin(begin.clone()))
            .await?
        {
            DeliveryReservation::Duplicate { messages, rejected } => {
                Ok(Reservation::Duplicate { messages, rejected })
            }
            DeliveryReservation::Reserved {
                content,
                storage_key,
            } => Ok(Reservation::Reserved(Box::new(Reserved {
                content,
                storage_key,
                parsed,
                size,
                _memory: memory,
            }))),
        }
    }

    /// Seconde moitié d'une remise : fichier chiffré écrit (seulement s'il y a un dossier de
    /// remise ; message écarté : rien n'est écrit, le contenu réservé est libéré par
    /// l'inscription), puis `fn::mail_delivery_commit` à son tour dans l'ordre du compte, avec
    /// les identifiants déjà vus du script (`sieve`) ; jetons de l'index écrits après une
    /// inscription.
    pub(crate) async fn complete(
        &self,
        reserved: Box<Reserved>,
        delivery: ReceivedDelivery,
        sieve: Option<DeliverySieve>,
    ) -> MailResult<DeliveryOutcome> {
        let object_id = if delivery.targets.is_empty() {
            None
        } else {
            Some(
                self.write_file(
                    &delivery.tenant,
                    MAIL_BUCKET,
                    &reserved.storage_key,
                    delivery.raw.clone(),
                    reserved.size,
                )
                .await?,
            )
        };
        let mut item = delivery_item(
            &reserved.parsed,
            delivery.received_at.unwrap_or_else(MailDatetime::now),
            delivery.targets,
            delivery.delivery_key,
            delivery.reception,
        );
        item.content = reserved.content.to_sql();
        item.object = object_id.clone();
        item.sieve = sieve;
        // Message écarté : rien à apprendre
        item.learn = delivery.learn.filter(|_| item.object.is_some());
        let committed = self
            .queue
            .commit(&delivery.account, item, delivery.notice)
            .await;
        match committed {
            Ok(outcome) => {
                // Un message retenu en quarantaine est indexé aussi : prêt à sa libération
                if let (
                    Some(search),
                    DeliveryOutcome::Delivered { .. } | DeliveryOutcome::Quarantined { .. },
                ) = (&self.search, &outcome)
                {
                    if let Ok(account) = RecordId::parse_simple(&delivery.account) {
                        search
                            .index_new(
                                &delivery.tenant,
                                &account,
                                &reserved.content,
                                delivery.terms,
                                delivery.raw,
                            )
                            .await;
                    }
                }
                Ok(outcome)
            }
            Err(error) => match object_id {
                Some(object) => Err(self.abandon(&object, error).await),
                None => Err(error),
            },
        }
    }

    /// Contrôles avant tout dépôt : support et service de clés présents, mémoire du message
    /// réservée sur le budget. Rend sa réservation.
    fn admit(&self, raw: &Bytes) -> MailResult<Option<MemoryReservation>> {
        self.ready()?;
        let Some(budget) = &self.memory else {
            return Ok(None);
        };
        let size = raw.len() as u64;
        let mut reservation = budget.reservation(MemoryClass::Inbound, size);
        if reservation.try_reserve_within_limit(size).is_err() {
            return Err(MailError::Unavailable(
                "mémoire des dépôts épuisée".to_string(),
            ));
        }
        Ok(Some(reservation))
    }

    /// Support de stockage et service de clés présents.
    fn ready(&self) -> MailResult<()> {
        if !self.storage.is_configured() {
            return Err(MailError::Unavailable(
                "aucun support de stockage configuré".to_string(),
            ));
        }
        if !self.storage.encryption_available() {
            return Err(MailError::Unavailable(
                "service de clés des fichiers absent (clé maîtresse du coffre-fort)".to_string(),
            ));
        }
        Ok(())
    }

    /// Écrit le fichier chiffré d'un message à la clé réservée, dans le bucket du courrier de
    /// l'organisation ; rend sa fiche (`storage_object:<clé>`). Un refus du stockage fait
    /// oublier le bucket gardé en mémoire (retiré ou remplacé entre-temps : relu au dépôt suivant).
    pub(crate) async fn write_file(
        &self,
        tenant: &MailRecordId,
        bucket_name: &str,
        key: &str,
        raw: Bytes,
        size: u64,
    ) -> MailResult<String> {
        self.put_file(
            tenant,
            bucket_name,
            key,
            one(raw),
            Some(size),
            (FILE_NAME, CONTENT_TYPE),
        )
        .await
    }

    /// Écrit le fichier chiffré d'une version du modèle anti-spam d'une organisation, dans le
    /// même bucket que ses messages, sous `key` ([`Self::model_key`], annoncée avant l'écriture par
    /// `fn::mail_spam_model_claim`) ; rend sa fiche. Rien ne le référence avant
    /// `fn::mail_spam_model_commit` : l'entraîneur le supprime si la version est refusée, le bail
    /// suivant si le nœud s'arrête entre les deux.
    pub(crate) async fn write_model(
        &self,
        tenant: &MailRecordId,
        key: &str,
        raw: Bytes,
    ) -> MailResult<String> {
        let size = raw.len() as u64;
        self.put_file(
            tenant,
            MAIL_BUCKET,
            key,
            one(raw),
            Some(size),
            ("model.bin", "application/octet-stream"),
        )
        .await
    }

    /// Clé d'un nouveau fichier de modèle.
    pub(crate) fn model_key() -> String {
        format!("spam-model/{}", uuid::Uuid::now_v7())
    }

    /// Fiche du fichier de modèle rangé sous `key`, s'il existe.
    pub(crate) async fn find_model(
        &self,
        tenant: &MailRecordId,
        key: &str,
    ) -> MailResult<Option<StoredObject>> {
        let bucket = self.bucket(&tenant.to_sql(), MAIL_BUCKET).await?;
        let found = self
            .storage
            .store()
            .object_get(ObjectGetParams {
                bucket: Some(bucket),
                key: Some(key.to_string()),
                ..ObjectGetParams::default()
            })
            .await;
        match found {
            Ok(object) => Ok(Some(object)),
            Err(error) if is_code(&error, "STORAGE_OBJECT_NOT_FOUND") => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Stockage de l'hôte (session système).
    pub(crate) fn storage(&self) -> &StorageService {
        &self.storage
    }

    async fn put_file(
        &self,
        tenant: &MailRecordId,
        bucket_name: &str,
        key: &str,
        content: impl Stream<Item = Result<Bytes, String>> + Send,
        size: Option<u64>,
        (filename, content_type): (&str, &str),
    ) -> MailResult<String> {
        let scope = tenant.to_sql();
        let bucket = self.bucket(&scope, bucket_name).await?;
        let written = self
            .storage
            .put(
                PutRequest {
                    bucket,
                    key: key.to_string(),
                    filename: filename.to_string(),
                    content_type: Some(content_type.to_string()),
                    size,
                },
                content,
            )
            .await;
        match written {
            Ok(object) => Ok(object.id.to_sql()),
            Err(error) => {
                if error.is_business() {
                    self.known_buckets().remove(&scope);
                }
                Err(error.into())
            }
        }
    }

    /// Lien ou inscription refusés : sur un refus de la base (l'écriture n'a pas eu lieu), le
    /// fichier, que rien ne référence, est supprimé ; sur une panne, il est laissé à la
    /// maintenance. Rend l'erreur d'origine ; un échec de la suppression est journalisé.
    pub(crate) async fn abandon(&self, object: &str, error: MailError) -> MailError {
        if error.is_business() {
            if let Err(removal) = self.storage.delete(object).await {
                tracing::warn!(object, code = %removal.code(), "fichier d'un dépôt refusé non supprimé : retiré par la maintenance");
            }
        }
        error
    }

    fn known_buckets(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.buckets.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Bucket chiffré du courrier d'une organisation (`tenant` : `auth_organization:<clé>`),
    /// créé s'il n'existe pas ; gardé en mémoire du nœud après sa première lecture (un
    /// aller-retour de moins par dépôt). Un bucket de ce nom trouvé en clair (créé par ailleurs :
    /// le chiffrement est absent par défaut) fait refuser le dépôt avant toute écriture
    /// (`MAIL_CONTENT_UNAVAILABLE`) : aucun octet de message n'est jamais rangé en clair, et
    /// l'inscription vérifie à nouveau le bucket du fichier.
    async fn bucket(&self, tenant: &str, name: &str) -> MailResult<String> {
        if let Some(known) = self.known_buckets().get(tenant) {
            return Ok(known.clone());
        }
        let scope = Some(tenant.to_string());
        let bucket = match self.find_bucket(&scope, name).await? {
            Some(found) => encrypted_bucket(found)?,
            None => {
                let params = BucketCreateParams {
                    encrypted: true,
                    // Le courrier publie ses propres événements (`mail.message.*`), sans donnée
                    // personnelle : aucun `storage.object.*` pour ses fichiers (décision S14)
                    emit_events: false,
                    backend: self.backend.clone(),
                    description: Some("Messages du courrier (lyxal_mail)".to_string()),
                    ..BucketCreateParams::named(scope.clone(), name.to_string())
                };
                // Deux premiers dépôts simultanés d'une organisation : l'un crée le bucket,
                // l'autre, refusé pour conflit puis rejoué, le trouve déjà créé
                let created = CONFLICT_REPLAY
                    .run(|| self.storage.store().bucket_create(params.clone()))
                    .await;
                match created {
                    Ok(bucket) => encrypted_bucket(bucket)?,
                    // Créé au même moment par un autre dépôt, ou par un autre appelant
                    Err(error) if is_code(&error, "STORAGE_BUCKET_EXISTS") => {
                        match self.find_bucket(&scope, name).await? {
                            Some(found) => encrypted_bucket(found)?,
                            None => return Err(error.into()),
                        }
                    }
                    Err(error) => return Err(error.into()),
                }
            }
        };
        let mut known = self.known_buckets();
        if known.len() >= KNOWN_BUCKETS {
            known.clear();
        }
        known.insert(tenant.to_string(), bucket.clone());
        Ok(bucket)
    }

    /// Bucket de ce nom dans la portée, cherché page par page jusqu'à la fin de la liste
    /// (`total` relu à chaque page ; une page vide arrête la lecture).
    async fn find_bucket(&self, tenant: &Option<String>, name: &str) -> MailResult<Option<Bucket>> {
        let mut start = 0;
        loop {
            let page = self
                .storage
                .store()
                .bucket_list(BucketListParams {
                    tenant: tenant.clone(),
                    limit: BUCKET_PAGE,
                    start,
                })
                .await?;
            let read = page.items.len();
            if let Some(found) = page.items.into_iter().find(|bucket| bucket.name == name) {
                return Ok(Some(found));
            }
            start += i64::try_from(read).unwrap_or(BUCKET_PAGE);
            if read == 0 || start >= page.total {
                return Ok(None);
            }
        }
    }
}

/// Contenu déjà en mémoire, en flux.
fn one(raw: Bytes) -> impl Stream<Item = Result<Bytes, String>> + Send {
    futures::stream::iter([Ok(raw)])
}

/// Identifiant du bucket du courrier s'il est chiffré ; un bucket en clair fait refuser le
/// dépôt (`MAIL_CONTENT_UNAVAILABLE`) avant toute écriture.
fn encrypted_bucket(bucket: Bucket) -> MailResult<String> {
    if bucket.encrypted {
        Ok(bucket.id.to_sql())
    } else {
        Err(MailError::Unavailable(
            "bucket du courrier de l'organisation non chiffré".to_string(),
        ))
    }
}

fn is_code(error: &LyxalSurrealError, code: &str) -> bool {
    matches!(error, LyxalSurrealError::Call(lyxal_surreal::LyxalCallError::Business(business)) if business.code == code)
}
