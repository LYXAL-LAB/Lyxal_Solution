// SPDX-License-Identifier: AGPL-3.0-only

//! Fichiers téléversés (RFC 8620 §6.1) et copiés d'un compte à l'autre (`Blob/copy`, §6.3) : écrits
//! en flux, chiffrés, gardés un jour au plus s'ils ne servent pas.

use std::collections::BTreeMap;

use bytes::Bytes;
use futures::Stream;
use lyxal_mail_proto::jmap::core::error::{MethodError, SetError};
use lyxal_mail_proto::jmap::core::fields::Fields;
use lyxal_mail_proto::jmap::core::method::{BlobCopyArguments, BlobCopyResponse, UploadResponse};
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_mail_proto::jmap::mail::blob::{BlobRef, BlobSource};
use lyxal_surreal::{SurrealPool, ToSql};
use serde_json::Value;
use tokio::time::Instant;

use super::objects::count;
use super::service::Meter;
use super::set::{self, try_later, TIME_TO_START};
use super::{id, json_of, method_error, unreadable, MailJmap, MailScope};
use crate::ingest::UPLOAD_MEMORY;
use crate::models::{UploadBeginParams, UploadStored};
use crate::net::MemoryClass;

/// Téléversement refusé.
#[derive(Debug, PartialEq, Eq)]
pub enum UploadError {
    /// Compte d'autrui ou inconnu, sans distinction.
    NotFound,
    /// Au-delà de la taille permise.
    TooLarge,
    /// Quota du compte, ou place des téléversements en attente, dépassé.
    OverQuota,
    /// Autre échec ; rien n'est gardé.
    Method(MethodError),
}

impl From<MethodError> for UploadError {
    fn from(error: MethodError) -> Self {
        Self::Method(error)
    }
}

/// Contenu téléversé, par son identifiant JMAP.
fn blob_of(stored: &UploadStored) -> Result<Id, MethodError> {
    BlobRef::whole(BlobSource::Upload(id(stored.id.clone())?))
        .id()
        .ok_or_else(|| unreadable("identifiant"))
}

impl MailJmap {
    /// Range un fichier du compte `account`, au nom de la personne (`user` : sa session).
    /// `media_type` : type annoncé, sans paramètre ; `size` : taille annoncée.
    ///
    /// # Errors
    ///
    /// Refus, ou échec sans rien garder. Un flux en erreur est un échec.
    pub async fn upload<S, E>(
        &self,
        user: SurrealPool,
        account: &str,
        media_type: Option<String>,
        size: Option<u64>,
        content: S,
    ) -> Result<UploadResponse, UploadError>
    where
        S: Stream<Item = Result<Bytes, E>> + Send,
        E: std::fmt::Display + Send,
    {
        let granted = self.grant(user.clone()).await?;
        let Some((id, grant)) = granted.filter(|(id, _)| id.as_str() == account) else {
            return Err(UploadError::NotFound);
        };
        let scope = self.scope(user, id, grant);
        let mut meter = scope.upload_meter();
        meter.take(UPLOAD_MEMORY)?;
        let params = scope.upload_params(media_type, size);
        let stored = self.0.ingest.store_upload(params, content).await;
        let stored = stored.map_err(|error| match error.code().as_str() {
            "MAIL_MESSAGE_TOO_LARGE" => UploadError::TooLarge,
            "MAIL_QUOTA_EXCEEDED" | "MAIL_UPLOAD_QUOTA_EXCEEDED" => UploadError::OverQuota,
            _ => UploadError::Method(method_error(error)),
        })?;
        Ok(UploadResponse {
            blob_id: blob_of(&stored)?,
            account_id: scope.id,
            size: count(stored.size),
            media_type: stored.media_type,
        })
    }
}

impl MailScope {
    fn upload_meter(&self) -> Meter {
        let budget = &self.mail.memory;
        Meter::new(budget.reservation(MemoryClass::Inbound, UPLOAD_MEMORY))
    }

    fn upload_params(&self, media_type: Option<String>, size: Option<u64>) -> UploadBeginParams {
        UploadBeginParams {
            account: self.grant.account().to_sql(),
            size: size.map(|size| i64::try_from(size).unwrap_or(i64::MAX)),
            media_type,
        }
    }

    pub(super) async fn blob_copy(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let copy = BlobCopyArguments::read(&mut fields, &self.id, &self.mail.limits)?;
        let copy = fields.arguments(Some(copy))?;
        let from = self.other_account(&copy.from_account_id).await?;
        let blobs: Vec<(Id, Option<BlobRef>)> = copy
            .blob_ids
            .into_iter()
            .map(|id| {
                let blob = BlobRef::parse(&id);
                (id, blob)
            })
            .collect();
        let known = blobs.iter().filter_map(|(_, blob)| blob.as_ref());
        let stored = from.stored(known).await?;
        let until = Instant::now() + TIME_TO_START;
        let mut copied = BTreeMap::new();
        let mut not_copied = BTreeMap::new();
        for (id, blob) in blobs {
            let file = blob
                .as_ref()
                .and_then(|blob| Some((blob, stored.get(&blob.source)?)));
            let Some((blob, file)) = file else {
                not_copied.insert(id, SetError::new(SetError::NOT_FOUND));
                continue;
            };
            if Instant::now() >= until {
                not_copied.insert(id, try_later());
                continue;
            }
            // Le type d'une partie n'est pas celui de son message
            let whole = blob.part.numbers().is_empty();
            let media_type = whole.then(|| file.media_type.clone());
            let mut meter = self.compose_meter();
            let opened = self.mail.open_blob(file, &blob.part, &mut meter).await;
            let opened = match opened {
                Ok(Some(opened)) => opened,
                Ok(None) => {
                    not_copied.insert(id, SetError::new(SetError::NOT_FOUND));
                    continue;
                }
                Err(error) => {
                    not_copied.insert(id, self.not_ready(error).object()?);
                    continue;
                }
            };
            let mut writing = self.upload_meter();
            if writing.take(UPLOAD_MEMORY).is_err() {
                not_copied.insert(id, try_later());
                continue;
            }
            let (size, content) = opened;
            let params = self.upload_params(media_type, Some(size));
            match self.mail.ingest.store_upload(params, content).await {
                Ok(stored) => {
                    copied.insert(id, blob_of(&stored)?);
                }
                Err(error) => {
                    not_copied.insert(id, set::refusal(error).object()?);
                }
            }
        }
        json_of(&BlobCopyResponse {
            from_account_id: copy.from_account_id,
            account_id: self.id.clone(),
            copied,
            not_copied,
        })
    }
}
