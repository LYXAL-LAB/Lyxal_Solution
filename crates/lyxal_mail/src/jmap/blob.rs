// SPDX-License-Identifier: AGPL-3.0-only

//! Contenus à télécharger (RFC 8620 §6.2) : message entier, ou partie décodée en flux. Écrit
//! depuis les RFC.

use bytes::Bytes;
use futures::stream::{self, BoxStream};
use futures::StreamExt;
use lyxal_mail_proto::jmap::core::error::MethodError;
use lyxal_mail_proto::jmap::core::types::Id;
use lyxal_mail_proto::jmap::mail::blob::{BlobRef, BlobSource, PartPath};
use lyxal_mail_proto::jmap::mail::body::{blob_part, part_content};
use lyxal_mail_proto::jmap::mail::decode::PartDecoder;
use lyxal_mail_proto::mime::MimeLimits;
use lyxal_storage::ByteRange;
use lyxal_surreal::SurrealPool;

use super::read::Pieces;
use super::service::Meter;
use super::{method_error, unreadable, Inner, MailJmap, MailScope};
use crate::error::{MailError, MailResult};
use crate::imap::structure;
use crate::models::EmailRow;
use crate::net::MemoryReservation;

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
        let Some((id, grant)) = self.grant(user).await? else {
            return Ok(None);
        };
        let blob = Id::new(blob).and_then(|blob| BlobRef::parse(&blob));
        let Some(blob) = blob.filter(|_| id.as_str() == account) else {
            return Ok(None);
        };
        let scope = MailScope {
            mail: self.0.clone(),
            grant,
            id,
        };
        let BlobSource::Email(email) = &blob.source else {
            return Ok(None);
        };
        let mut rows = scope.blob_rows(std::iter::once(&blob)).await?;
        let Some(row) = rows.remove(email.as_str()) else {
            return Ok(None);
        };
        self.0
            .open_blob(&row, &blob.part, &mut meter)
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

impl Inner {
    /// Ouvre un contenu : flux et taille exacte. `None` si le message n'a pas cette partie.
    async fn open_blob(
        &self,
        row: &EmailRow,
        path: &PartPath,
        meter: &mut Meter,
    ) -> Result<Option<(u64, BoxStream<'static, MailResult<Bytes>>)>, MethodError> {
        let empty = || stream::empty().boxed();
        let file = row.file.clone().ok_or_else(not_stored)?;
        if path.numbers().is_empty() {
            let size = u64::try_from(file.size).unwrap_or_default();
            let opened = self
                .content
                .open_located(file, None)
                .await
                .map_err(method_error)?;
            return Ok(Some((size, opened.content)));
        }
        let root = row
            .structure
            .as_ref()
            .and_then(structure::body_part)
            .ok_or_else(|| unreadable("structure MIME"))?;
        let Some(part) = blob_part(&root, path) else {
            return Ok(None);
        };
        let Some(position) = part.position else {
            let bytes = self.blob_bytes(row, path, meter).await?;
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

    /// Contenu entier en mémoire, réservée avant d'être prise. `None` si le message n'a pas cette
    /// partie.
    pub(super) async fn blob_bytes(
        &self,
        row: &EmailRow,
        path: &PartPath,
        meter: &mut Meter,
    ) -> Result<Option<Vec<u8>>, MethodError> {
        let root = row
            .structure
            .as_ref()
            .and_then(structure::body_part)
            .ok_or_else(|| unreadable("structure MIME"))?;
        let positioned = match blob_part(&root, path) {
            Some(part) => part.position.is_some(),
            None if path.numbers().is_empty() => true,
            None => return Ok(None),
        };
        if positioned {
            let Some((size, mut content)) = Box::pin(self.open_blob(row, path, meter)).await?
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
        // Partie d'un message joint encodé : le message entier est relu
        let file = row.file.as_ref().ok_or_else(not_stored)?;
        let size = u64::try_from(file.size).unwrap_or_default();
        let start = meter.used();
        meter.take(size.saturating_mul(2))?;
        let pieces = Pieces::read(&self.content, file, std::iter::once(0..size).collect())
            .await
            .map_err(method_error)?;
        let path = path.clone();
        let work = move || {
            let message = pieces.get(0..size)?;
            part_content(message, &root, &path, &MimeLimits::default())
                .map(|part| part.into_owned())
        };
        let part = meter.blocking(start, work).await?;
        meter.take(part.as_ref().map_or(0, |part| part.len() as u64))?;
        Ok(part)
    }
}

fn not_stored() -> MethodError {
    method_error(MailError::Unavailable("contenu non rangé".to_string()))
}
