// SPDX-License-Identifier: AGPL-3.0-only

//! Contenus à télécharger (RFC 8620 §6.2) : message ou fichier téléversé entier, ou partie
//! décodée en flux. Écrit depuis les RFC.

use std::collections::{BTreeSet, HashMap};

use bytes::Bytes;
use futures::stream::{self, BoxStream};
use futures::StreamExt;
use lyxal_mail_proto::jmap::core::error::MethodError;
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_mail_proto::jmap::mail::blob::{BlobRef, BlobSource, PartPath};
use lyxal_mail_proto::jmap::mail::body::{blob_part, part_content};
use lyxal_mail_proto::jmap::mail::decode::PartDecoder;
use lyxal_mail_proto::mime::{self, BodyPart, MimeLimits};
use lyxal_storage::ByteRange;
use lyxal_surreal::{SurrealPool, ToSql};

use super::email::BATCH;
use super::read::Pieces;
use super::service::Meter;
use super::{id, method_error, unreadable, Inner, MailJmap, MailScope};
use crate::error::{MailError, MailResult};
use crate::imap::structure;
use crate::ingest::CONFLICT_REPLAY;
use crate::models::{ContentLocation, EmailPart, EmailRow, UploadOpenParams};
use crate::net::MemoryReservation;

/// Fichiers téléversés lus ensemble : borne de `fn::mail_upload_open`.
const MAX_UPLOADS: usize = 500;

/// Contenu prêt à envoyer.
pub struct Download {
    /// Taille exacte, en octets.
    pub size: u64,
    /// Octets ; une erreur met fin au flux, jamais une fin normale.
    pub content: BoxStream<'static, MailResult<Bytes>>,
}

impl MailJmap {
    /// Contenu `blob` du compte `account`, au nom de la personne (`user` : sa session). `None` si
    /// le compte n'est pas le sien ou si le contenu n'existe pas, sans distinction.
    ///
    /// # Errors
    ///
    /// Erreur de méthode : borne de mémoire, service indisponible, échec.
    pub async fn download(
        &self,
        user: SurrealPool,
        account: &str,
        blob: &str,
        mut meter: Meter,
    ) -> Result<Option<Download>, MethodError> {
        let Some((id, grant)) = self.grant(user.clone()).await? else {
            return Ok(None);
        };
        let blob = Id::new(blob).and_then(|blob| BlobRef::parse(&blob));
        let Some(blob) = blob.filter(|_| id.as_str() == account) else {
            return Ok(None);
        };
        let scope = self.scope(user, id, grant);
        if let BlobSource::Sieve { script, version } = &blob.source {
            let text = scope.sieve_text(script, *version, &mut meter).await?;
            return Ok(text.map(|text| {
                let size = text.len() as u64;
                let chunk = std::future::ready(Ok(Bytes::from(text)));
                let content = stream::once(chunk).boxed();
                Download {
                    size,
                    content: hold(content, meter.into_reservation()),
                }
            }));
        }
        let stored = scope.stored(std::iter::once(&blob)).await?;
        let Some(file) = stored.get(&blob.source) else {
            return Ok(None);
        };
        self.0
            .open_blob(file, &blob.part, &mut meter)
            .await
            .map(|opened| {
                opened.map(|(size, content)| Download {
                    size,
                    content: hold(content, meter.into_reservation()),
                })
            })
    }
}

/// Flux qui garde la mémoire réservée jusqu'à sa fin.
fn hold(
    content: BoxStream<'static, MailResult<Bytes>>,
    reservation: MemoryReservation,
) -> BoxStream<'static, MailResult<Bytes>> {
    content
        .map(move |chunk| {
            let _held = &reservation;
            chunk
        })
        .boxed()
}

/// Contenu rangé d'un compte : message, ou fichier téléversé.
pub(super) struct Stored {
    file: ContentLocation,
    /// Structure, connue pour un message seulement.
    root: Option<BodyPart>,
    /// Type annoncé.
    pub(super) media_type: String,
}

impl MailScope {
    /// Contenus du compte désignés par `blobs`. Inconnu, échu ou d'un autre compte : absent ; un
    /// script aussi, qui ne se joint pas à un message.
    pub(super) async fn stored(
        &self,
        blobs: impl Iterator<Item = &BlobRef>,
    ) -> Result<HashMap<BlobSource, Stored>, MethodError> {
        let (mut emails, mut uploads) = (BTreeSet::new(), BTreeSet::new());
        for blob in blobs {
            match &blob.source {
                BlobSource::Email(id) => emails.insert(id.as_str().to_owned()),
                BlobSource::Upload(id) => uploads.insert(id.as_str().to_owned()),
                // Texte en base, pas un fichier : `MailScope::sieve_text`
                BlobSource::Sieve { .. } => false,
            };
        }
        let mut stored = HashMap::with_capacity(emails.len() + uploads.len());
        let emails: Vec<String> = emails.into_iter().collect();
        for batch in emails.chunks(BATCH) {
            let parts = [EmailPart::Structure, EmailPart::Content];
            let read = self.email_rows(Some(batch.to_vec()), &parts).await?;
            for row in read.emails {
                stored.insert(
                    BlobSource::Email(id(row.email_id.clone())?),
                    Stored::email(row)?,
                );
            }
        }
        if uploads.is_empty() {
            return Ok(stored);
        }
        let uploads: Vec<String> = uploads.into_iter().collect();
        for batch in uploads.chunks(MAX_UPLOADS) {
            let params = UploadOpenParams {
                account: self.grant.account().to_sql(),
                uploads: batch.to_vec(),
            };
            let read = CONFLICT_REPLAY
                .run(|| self.mail.store.upload_open(params.clone()))
                .await
                .map_err(method_error)?;
            for row in read.uploads {
                let file = Stored {
                    file: row.file,
                    root: None,
                    media_type: row.media_type,
                };
                stored.insert(BlobSource::Upload(id(row.id)?), file);
            }
        }
        Ok(stored)
    }
}

impl Stored {
    /// Fichier d'un message lu avec sa structure et son contenu.
    pub(super) fn email(row: EmailRow) -> Result<Self, MethodError> {
        let root = row.structure.as_ref().and_then(structure::body_part);
        Ok(Self {
            file: row
                .file
                .ok_or_else(|| method_error(MailError::Unavailable("contenu non rangé".into())))?,
            root: Some(root.ok_or_else(|| unreadable("structure MIME"))?),
            media_type: "message/rfc822".to_owned(),
        })
    }

    /// Taille du contenant entier, en octets.
    pub(super) fn size(&self) -> u64 {
        u64::try_from(self.file.size).unwrap_or_default()
    }
}

impl Inner {
    /// Ouvre un contenu : flux et taille exacte. `None` si le fichier n'a pas cette partie.
    pub(super) async fn open_blob(
        &self,
        stored: &Stored,
        path: &PartPath,
        meter: &mut Meter,
    ) -> Result<Option<(u64, BoxStream<'static, MailResult<Bytes>>)>, MethodError> {
        let empty = || stream::empty().boxed();
        let file = stored.file.clone();
        if path.numbers().is_empty() {
            let opened = self
                .content
                .open_located(file, None)
                .await
                .map_err(method_error)?;
            return Ok(Some((stored.size(), opened.content)));
        }
        let part = match &stored.root {
            Some(root) => match blob_part(root, path) {
                Some(part) => Some(part),
                None => return Ok(None),
            },
            None => None,
        };
        // Partie sans position connue : tirée du fichier entier
        let Some((part, position)) = part.and_then(|part| Some((part, part.position?))) else {
            let bytes = self.blob_bytes(stored, path, meter).await?;
            return Ok(bytes.map(|bytes| {
                let size = bytes.len() as u64;
                let chunk = std::future::ready(Ok(Bytes::from(bytes)));
                (size, stream::once(chunk).boxed())
            }));
        };
        if position.body_offset >= position.end_offset {
            return Ok(Some((0, empty())));
        }
        let range = ByteRange::FromTo(position.body_offset, position.end_offset - 1);
        let opened = self
            .content
            .open_located(file, Some(range))
            .await
            .map_err(method_error)?;
        let decoder = PartDecoder::new(part);
        let decoded = stream::unfold(Some((opened.content, decoder)), |state| async move {
            let (mut encoded, mut decoder) = state?;
            loop {
                match encoded.next().await {
                    Some(Ok(chunk)) => {
                        let bytes = decoder.feed(&chunk);
                        if !bytes.is_empty() {
                            return Some((Ok(Bytes::from(bytes)), Some((encoded, decoder))));
                        }
                    }
                    Some(Err(error)) => return Some((Err(error), None)),
                    None => return Some((Ok(Bytes::from(decoder.finish())), None)),
                }
            }
        });
        // Un dernier morceau vide n'a pas à être envoyé
        let decoded = decoded.filter(|chunk| {
            let useful = !matches!(chunk, Ok(bytes) if bytes.is_empty());
            std::future::ready(useful)
        });
        Ok(Some((part.decoded_size, decoded.boxed())))
    }

    /// Contenu entier en mémoire, réservée avant d'être prise. `None` si le fichier n'a pas cette
    /// partie.
    pub(super) async fn blob_bytes(
        &self,
        stored: &Stored,
        path: &PartPath,
        meter: &mut Meter,
    ) -> Result<Option<Vec<u8>>, MethodError> {
        let positioned = path.numbers().is_empty()
            || match &stored.root {
                Some(root) => match blob_part(root, path) {
                    Some(part) => part.position.is_some(),
                    None => return Ok(None),
                },
                None => false,
            };
        if positioned {
            let Some((size, mut content)) = Box::pin(self.open_blob(stored, path, meter)).await?
            else {
                return Ok(None);
            };
            meter.take(size)?;
            let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or_default());
            while let Some(chunk) = content.next().await {
                bytes.extend_from_slice(&chunk.map_err(method_error)?);
            }
            return Ok(Some(bytes));
        }
        // Partie d'un message joint encodé, ou d'un fichier téléversé : le fichier entier est relu
        let size = stored.size();
        let start = meter.used();
        meter.take(size.saturating_mul(3))?;
        let whole = std::iter::once(0..size).collect();
        let pieces = Pieces::read(&self.content, &stored.file, whole)
            .await
            .map_err(method_error)?;
        let (path, root) = (path.clone(), stored.root.clone());
        let work = move || {
            let message = pieces.get(0..size)?;
            let limits = MimeLimits::default();
            let root = match root {
                Some(root) => root,
                None => mime::parse(message, &limits).ok()?.structure,
            };
            part_content(message, &root, &path, &limits).map(|part| part.into_owned())
        };
        let part = meter.blocking(start, work).await?;
        meter.take(part.as_ref().map_or(0, |part| part.len() as u64))?;
        Ok(part)
    }
}
