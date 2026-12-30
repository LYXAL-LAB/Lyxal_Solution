// SPDX-License-Identifier: AGPL-3.0-only

//! `Email/get` et `Email/parse` (RFC 8621 §4.2, §4.9).
//!
//! Métadonnées, enveloppe et structure viennent de la base ; le fichier chiffré n'est ouvert que
//! pour les en-têtes, le texte et l'aperçu, par plages. Les messages sont traités par lots : la
//! mémoire d'un lot est rendue avant le suivant.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use futures::{StreamExt, TryStreamExt};
use lyxal_mail_proto::imap::{Flag, Keyword};
use lyxal_mail_proto::jmap::core::error::{MethodError, MethodErrorKind};
use lyxal_mail_proto::jmap::core::fields::Fields;
use lyxal_mail_proto::jmap::core::method::{GetArguments, GetResponse};
use lyxal_mail_proto::jmap::core::types::{Id, UtcDate};
use lyxal_mail_proto::jmap::mail::blob::{BlobRef, BlobSource};
use lyxal_mail_proto::jmap::mail::body::{BodyStructure, RawPart};
use lyxal_mail_proto::jmap::mail::email::{
    keyword_of, BodyArguments, BodyProperty, EmailProperty, ParseArguments, ParseResponse,
};
use lyxal_mail_proto::jmap::mail::header::HeaderFields;
use lyxal_mail_proto::jmap::mail::preview::{preview, preview_bytes};
use lyxal_mail_proto::mime::{self, BodyPart, Envelope, MimeLimits, ParsedMessage};
use lyxal_surreal::ToSql;
use serde_json::{Map, Value};
use time::OffsetDateTime;

use super::objects::{ids, texts};
use super::read::{length, merge, Pieces};
use super::service::Meter;
use super::state;
use super::{id, json_of, key, method_error, unreadable, MailScope};
use crate::error::MailError;
use crate::imap::structure;
use crate::models::{EmailGetParams, EmailPart, EmailRow, EmailRows, SyncPoint};

/// Messages lus et rendus ensemble.
const BATCH: usize = 50;
/// Fichiers lus en parallèle.
const PARALLEL_READS: usize = 8;

/// Ce que les propriétés demandées obligent à lire.
struct Needs {
    parts: Vec<EmailPart>,
    preview: bool,
}

impl Needs {
    fn of(properties: &[EmailProperty], body: &BodyArguments) -> Self {
        let any = |wanted: fn(&EmailProperty) -> bool| properties.iter().any(wanted);
        let in_headers = body
            .properties
            .iter()
            .any(|property| matches!(property, BodyProperty::Headers | BodyProperty::Header(_)));
        let lists = any(|property| {
            matches!(
                property,
                EmailProperty::TextBody
                    | EmailProperty::HtmlBody
                    | EmailProperty::Attachments
                    | EmailProperty::BodyStructure
            )
        });
        let values = any(|property| *property == EmailProperty::BodyValues)
            && (body.fetch_text || body.fetch_html || body.fetch_all);
        let preview = any(|property| *property == EmailProperty::Preview);
        let headers =
            any(|property| matches!(property, EmailProperty::Headers | EmailProperty::Header(_)));
        let bytes = headers || preview || values || lists && in_headers;
        let mut parts = Vec::new();
        if properties
            .iter()
            .any(|property| property.from_envelope(&Envelope::default()).is_some())
        {
            parts.push(EmailPart::Envelope);
        }
        if bytes || lists {
            parts.push(EmailPart::Structure);
        }
        if bytes {
            parts.push(EmailPart::Content);
        }
        Self { parts, preview }
    }
}

/// Message d'un lot, avant et après la lecture de ses octets.
struct Item {
    row: EmailRow,
    root: Option<BodyPart>,
    ranges: Vec<Range<u64>>,
    /// Aperçu trouvé dans le cache.
    preview: Option<String>,
}

/// Plage qui sert d'aperçu : début du corps de la partie.
fn preview_range(part: &BodyPart) -> Option<Range<u64>> {
    let position = part.position?;
    let end = position.body_offset.saturating_add(preview_bytes(part));
    Some(position.body_offset..end.min(position.end_offset))
}

impl Item {
    fn new(
        row: EmailRow,
        properties: &[EmailProperty],
        body: &BodyArguments,
        preview: Option<String>,
        wants_preview: bool,
    ) -> Result<Self, MethodError> {
        let root = row
            .structure
            .as_ref()
            .map(|value| structure::body_part(value).ok_or_else(|| unreadable("structure MIME")))
            .transpose()?;
        let mut ranges = Vec::new();
        if let Some(root) = &root {
            let structure = body_structure(root)?;
            ranges = structure.ranges(properties, body);
            if wants_preview && preview.is_none() {
                ranges.extend(structure.preview_part().and_then(preview_range));
            }
        }
        Ok(Self {
            row,
            root,
            ranges: merge(ranges),
            preview,
        })
    }
}

fn body_structure(root: &BodyPart) -> Result<BodyStructure<'_>, MethodError> {
    BodyStructure::new(root).ok_or_else(|| unreadable("structure MIME"))
}

/// Propriétés tirées du message lui-même, communes à `Email/get` et `Email/parse`.
struct Content<'a, R> {
    envelope: Option<&'a Envelope>,
    root: Option<&'a BodyPart>,
    structure: Option<BodyStructure<'a>>,
    container: &'a BlobRef,
    has_attachment: bool,
    preview: Option<&'a str>,
    read: R,
}

impl<'a, R: Fn(&BodyPart) -> RawPart<'a>> Content<'a, R> {
    /// Valeur d'une propriété ; `null` pour une métadonnée, que seul un message rangé possède.
    fn value(&self, property: &EmailProperty, body: &BodyArguments) -> Result<Value, MethodError> {
        let missing = || unreadable("octets d'un message");
        match property {
            EmailProperty::HasAttachment => return Ok(self.has_attachment.into()),
            EmailProperty::Preview => return Ok(self.preview.unwrap_or_default().into()),
            EmailProperty::Headers | EmailProperty::Header(_) => {
                let root = self.root.ok_or_else(missing)?;
                let fields = HeaderFields::parse((self.read)(root).header.ok_or_else(missing)?);
                return Ok(match property {
                    EmailProperty::Header(header) => header.json(&fields),
                    _ => fields.json(),
                });
            }
            _ => {}
        }
        if let Some(envelope) = self.envelope {
            if let Some(value) = property.from_envelope(envelope) {
                return Ok(value);
            }
        }
        match &self.structure {
            Some(structure) => Ok(structure
                .property(property, body, self.container, &self.read)
                .map_err(|_| missing())?
                .unwrap_or_default()),
            // `bodyValues` sans texte demandé : rien à lire
            None if *property == EmailProperty::BodyValues => Ok(Value::Object(Map::new())),
            None => Ok(Value::Null),
        }
    }
}

/// Mots-clés d'un message rangé.
fn keywords(row: &EmailRow) -> Value {
    let system = [
        (row.seen, Flag::Seen),
        (row.answered, Flag::Answered),
        (row.flagged, Flag::Flagged),
        (row.draft, Flag::Draft),
    ];
    let system = system
        .into_iter()
        .filter_map(|(set, flag)| set.then_some(flag));
    let own = row
        .keywords
        .iter()
        .filter_map(|keyword| Keyword::new(keyword).map(Flag::Keyword));
    let names = system.chain(own).filter_map(|flag| keyword_of(&flag));
    Value::Object(names.map(|name| (name, Value::Bool(true))).collect())
}

/// Message rendu par `Email/get`, et aperçu calculé à garder.
fn render(
    item: &Item,
    pieces: &Pieces,
    properties: &[EmailProperty],
    body: &BodyArguments,
) -> Result<(Value, Option<String>), MethodError> {
    let row = &item.row;
    let email = id(row.email_id.clone())?;
    let container = BlobRef::whole(BlobSource::Email(email.clone()));
    let structure = item.root.as_ref().map(body_structure).transpose()?;
    let mut fresh = None;
    if item.preview.is_none() && properties.contains(&EmailProperty::Preview) {
        let part = structure.as_ref().and_then(BodyStructure::preview_part);
        fresh = Some(match part {
            Some(part) => {
                let head = preview_range(part)
                    .and_then(|range| pieces.get(range))
                    .ok_or_else(|| unreadable("début d'un message"))?;
                preview(part, head)
            }
            None => String::new(),
        });
    }
    let envelope = row
        .envelope
        .as_ref()
        .map(|stored| structure::envelope(stored, row.sent_offset));
    let content = Content {
        envelope: envelope.as_ref(),
        root: item.root.as_ref(),
        structure,
        container: &container,
        has_attachment: row.has_attachment,
        preview: item.preview.as_deref().or(fresh.as_deref()),
        read: |part: &BodyPart| pieces.part(part),
    };
    let mut object = Map::with_capacity(properties.len());
    for property in properties {
        let value = match property {
            EmailProperty::Id => email.as_str().into(),
            EmailProperty::BlobId => container.id().map(Id::into_string).into(),
            EmailProperty::ThreadId => row.thread.clone().into(),
            EmailProperty::MailboxIds => {
                let mailbox = key(&row.mailbox).ok_or_else(|| unreadable("clé d'un dossier"))?;
                Value::Object(Map::from_iter([(mailbox.into_string(), true.into())]))
            }
            EmailProperty::Keywords => keywords(row),
            EmailProperty::Size => row.size.into(),
            EmailProperty::ReceivedAt => {
                OffsetDateTime::from_unix_timestamp(row.received_at.timestamp())
                    .ok()
                    .and_then(UtcDate::new)
                    .map(|date| date.to_string())
                    .into()
            }
            _ => content.value(property, body)?,
        };
        object.insert(property.name().to_owned(), value);
    }
    Ok((Value::Object(object), fresh))
}

/// Travail de calcul hors de la boucle asynchrone.
pub(super) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, MethodError> {
    tokio::task::spawn_blocking(work).await.map_err(|_| {
        tracing::error!("JMAP : calcul interrompu");
        MethodErrorKind::ServerFail.into()
    })
}

impl MailScope {
    pub(super) async fn email_rows(
        &self,
        ids: Option<Vec<String>>,
        parts: &[EmailPart],
    ) -> Result<EmailRows, MethodError> {
        self.mail
            .store
            .email_get(EmailGetParams {
                account: self.grant.scope().account,
                ids,
                parts: parts.to_vec(),
            })
            .await
            .map_err(method_error)
    }

    pub(super) async fn email_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let body = BodyArguments::read(&mut fields)?;
        let get = fields.arguments(Some(get))?;
        let properties = EmailProperty::select(get.properties.as_deref())?;
        let needs = Needs::of(&properties, &body);
        // État lu avec le premier lot : un changement survenu depuis sera rendu par `/changes`
        let mut state = None;
        let asked = match get.ids {
            Some(ids) => texts(ids),
            None => {
                let all = self.email_rows(None, &[]).await?;
                if all.more {
                    return Err(MethodErrorKind::RequestTooLarge.into());
                }
                state = Some(all.state);
                all.emails.into_iter().map(|row| row.email_id).collect()
            }
        };
        let mut list = Vec::with_capacity(asked.len());
        let mut not_found = Vec::new();
        let mut batches: Vec<&[String]> = asked.chunks(BATCH).collect();
        if batches.is_empty() && state.is_none() {
            batches.push(&[]);
        }
        for batch in batches {
            let read = self.email_rows(Some(batch.to_vec()), &needs.parts).await?;
            state.get_or_insert(read.state);
            not_found.extend(ids(read.missing)?);
            list.extend(
                self.email_batch(read.emails, &properties, &body, &needs, meter)
                    .await?,
            );
        }
        json_of(&GetResponse {
            account_id: Some(self.id.clone()),
            state: state.map(|state| state::write(SyncPoint::at(state))),
            list,
            not_found,
        })
    }

    /// Lit les octets d'un lot, puis le rend.
    async fn email_batch(
        &self,
        rows: Vec<EmailRow>,
        properties: &[EmailProperty],
        body: &BodyArguments,
        needs: &Needs,
        meter: &mut Meter,
    ) -> Result<Vec<Value>, MethodError> {
        let mut items = Vec::with_capacity(rows.len());
        for row in rows {
            let known = needs
                .preview
                .then(|| self.mail.previews.get(&row.content.to_sql()))
                .flatten();
            items.push(Item::new(row, properties, body, known, needs.preview)?);
        }
        let start = meter.used();
        // Octets lus, puis leur texte
        let bytes: u64 = items.iter().map(|item| length(&item.ranges)).sum();
        meter.take(bytes.saturating_mul(2))?;
        let reads = items.iter_mut().map(|item| {
            let ranges = std::mem::take(&mut item.ranges);
            let file = item.row.file.take();
            async move {
                match file {
                    _ if ranges.is_empty() => Ok(Pieces::default()),
                    Some(file) => Pieces::read(&self.mail.content, &file, ranges).await,
                    None => Err(MailError::Unavailable("contenu non rangé".to_string())),
                }
            }
        });
        let pieces: Vec<Pieces> = futures::stream::iter(reads.collect::<Vec<_>>())
            .buffered(PARALLEL_READS)
            .try_collect()
            .await
            .map_err(method_error)?;
        let (properties, body) = (properties.to_vec(), body.clone());
        let work = move || {
            items
                .iter()
                .zip(&pieces)
                .map(|(item, pieces)| {
                    let (value, fresh) = render(item, pieces, &properties, &body)?;
                    Ok((value, fresh.map(|fresh| (item.row.content.to_sql(), fresh))))
                })
                .collect::<Result<Vec<_>, MethodError>>()
        };
        let rendered = if bytes == 0 {
            work()?
        } else {
            blocking(work).await??
        };
        meter.release_to(start);
        let mut values = Vec::with_capacity(rendered.len());
        for (value, fresh) in rendered {
            if let Some((content, preview)) = fresh {
                self.mail.previews.put(content, preview);
            }
            meter.hold(&value)?;
            values.push(value);
        }
        Ok(values)
    }

    pub(super) async fn email_parse(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let parse = ParseArguments::read(&mut fields, &self.mail.limits)?;
        let ParseArguments {
            blob_ids,
            properties,
            body,
        } = fields.arguments(Some(parse))?;
        let mut parsed = BTreeMap::new();
        let mut not_parsable = Vec::new();
        let mut not_found = Vec::new();
        for batch in blob_ids.chunks(BATCH) {
            let blobs: Vec<(Id, Option<BlobRef>)> = batch
                .iter()
                .map(|id| (id.clone(), BlobRef::parse(id)))
                .collect();
            let rows = self
                .blob_rows(blobs.iter().filter_map(|(_, blob)| blob.as_ref()))
                .await?;
            for (id, blob) in blobs {
                let row = blob.as_ref().and_then(|blob| match &blob.source {
                    BlobSource::Email(email) => rows.get(email.as_str()),
                    BlobSource::Upload(_) => None,
                });
                let (Some(blob), Some(row)) = (blob, row) else {
                    not_found.push(id);
                    continue;
                };
                let start = meter.used();
                let Some(bytes) = self.mail.blob_bytes(row, &blob.part, meter).await? else {
                    not_found.push(id);
                    continue;
                };
                // Structure et texte tirés du message
                meter.take(bytes.len() as u64)?;
                let (properties, body) = (properties.clone(), body.clone());
                let value =
                    blocking(move || render_parsed(&bytes, &blob, &properties, &body)).await??;
                meter.release_to(start);
                match value {
                    Some(value) => {
                        meter.hold(&value)?;
                        parsed.insert(id, value);
                    }
                    None => not_parsable.push(id),
                }
            }
        }
        json_of(&ParseResponse {
            account_id: self.id.clone(),
            parsed: (!parsed.is_empty()).then_some(parsed),
            not_parsable: (!not_parsable.is_empty()).then_some(not_parsable),
            not_found: (!not_found.is_empty()).then_some(not_found),
        })
    }

    /// Messages du compte désignés par des contenus, par identifiant.
    pub(super) async fn blob_rows(
        &self,
        blobs: impl Iterator<Item = &BlobRef>,
    ) -> Result<HashMap<String, EmailRow>, MethodError> {
        let mut emails: Vec<String> = blobs
            .filter_map(|blob| match &blob.source {
                BlobSource::Email(email) => Some(email.as_str().to_owned()),
                BlobSource::Upload(_) => None,
            })
            .collect();
        emails.sort_unstable();
        emails.dedup();
        if emails.is_empty() {
            return Ok(HashMap::new());
        }
        let parts = [EmailPart::Structure, EmailPart::Content];
        let read = self.email_rows(Some(emails), &parts).await?;
        Ok(read
            .emails
            .into_iter()
            .map(|row| (row.email_id.clone(), row))
            .collect())
    }
}

/// Message lu dans `bytes` ; `None` s'il n'en est pas un.
fn render_parsed(
    bytes: &[u8],
    blob: &BlobRef,
    properties: &[EmailProperty],
    body: &BodyArguments,
) -> Result<Option<Value>, MethodError> {
    let Ok(message) = mime::parse(bytes, &MimeLimits::default()) else {
        return Ok(None);
    };
    let ParsedMessage {
        envelope,
        structure: root,
        has_attachment,
        ..
    } = &message;
    let structure = body_structure(root)?;
    let preview = structure.preview_part().and_then(|part| {
        let range = preview_range(part)?;
        let start = usize::try_from(range.start).ok()?;
        let head = bytes.get(start..usize::try_from(range.end).ok()?)?;
        Some(preview(part, head))
    });
    let content = Content {
        envelope: Some(envelope),
        root: Some(root),
        structure: Some(structure),
        container: blob,
        has_attachment: *has_attachment,
        preview: preview.as_deref(),
        read: |part: &BodyPart| RawPart::of(bytes, part),
    };
    let mut object = Map::with_capacity(properties.len());
    for property in properties {
        let value = match property {
            EmailProperty::BlobId => blob.id().map(Id::into_string).into(),
            EmailProperty::Size => bytes.len().into(),
            _ => content.value(property, body)?,
        };
        object.insert(property.name().to_owned(), value);
    }
    Ok(Some(Value::Object(object)))
}
