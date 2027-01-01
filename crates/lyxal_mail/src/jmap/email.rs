// SPDX-License-Identifier: AGPL-3.0-only

//! `Email/get` et `Email/parse` (RFC 8621 §4.2, §4.9).
//!
//! Métadonnées, enveloppe et structure viennent de la base ; le fichier chiffré n'est ouvert que
//! pour les en-têtes, le texte et l'aperçu, par plages. Les messages sont traités par lots : la
//! mémoire d'un lot est rendue avant le suivant.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use futures::{StreamExt, TryStreamExt};
use lyxal_jmap::error::{MethodError, MethodErrorKind};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::method::{GetArguments, GetResponse};
use lyxal_jmap::types::{Id, UtcDate};
use lyxal_mail_proto::imap::{Flag, Keyword};
use lyxal_mail_proto::jmap::mail::blob::{BlobRef, BlobSource};
use lyxal_mail_proto::jmap::mail::body::{BodyStructure, RawPart};
use lyxal_mail_proto::jmap::mail::bound::envelope_bound;
use lyxal_mail_proto::jmap::mail::build::BUILD_OVERHEAD;
use lyxal_mail_proto::jmap::mail::email::{
    keyword_of, BodyArguments, BodyProperty, EmailProperty, ParseArguments, ParseResponse,
};
use lyxal_mail_proto::jmap::mail::header::{header_bound, HeaderFields, HeaderProperty};
use lyxal_mail_proto::jmap::mail::preview::{preview, preview_bytes};
use lyxal_mail_proto::mime::{self, BodyPart, Envelope, MimeLimits, ParsedMessage};
use lyxal_surreal::ToSql;
use serde_json::{Map, Value};
use time::OffsetDateTime;

use super::objects::{count, texts};
use super::read::{length, merge, Pieces};
use super::state;
use super::{compute, id, key, method_error, unreadable, MailScope};
use crate::error::MailError;
use crate::imap::structure;
use crate::models::{EmailGetParams, EmailPart, EmailRow, EmailRows, SyncPoint};
use lyxal_jmap::service::{weight, Meter};

/// Messages lus et rendus ensemble.
pub(super) const BATCH: usize = 50;
/// Fichiers lus en parallèle.
const PARALLEL_READS: usize = 8;
/// Place d'une fiche, sans son texte : la réponse de la base et la fiche qui en est tirée.
pub(super) const ROW_BYTES: u64 = 4 * 1024;
/// Place d'un octet du texte d'une fiche (enveloppe, structure, mots-clés). Le pire est une adresse
/// courte : 24 octets, et un objet de 700.
const TEXT_FACTOR: u64 = 32;
/// Texte lu sans en connaître d'abord la taille : par fiche, puis par lecture.
const FIRST_ROW_TEXT: u64 = 4 * 1024;
const FIRST_TEXT: u64 = 256 * 1024;
/// Place d'un message lu dans ses octets, en plus d'eux : parties, adresses et champs.
const PARSED_BYTES: u64 = BUILD_OVERHEAD;

/// Messages à lire, dans l'ordre, et le texte de tous puis du premier, une fois connu.
pub(super) struct Unread {
    ids: Vec<String>,
    sizes: Option<(u64, u64)>,
}

impl Unread {
    pub(super) fn new(ids: Vec<String>) -> Self {
        Self { ids, sizes: None }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}

/// Propriétés demandées, et ce qu'elles obligent à lire.
struct Asked {
    properties: Vec<EmailProperty>,
    body: BodyArguments,
    needs: Needs,
}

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
    fn new(row: EmailRow, asked: &Asked, preview: Option<String>) -> Result<Self, MethodError> {
        let root = row
            .structure
            .as_ref()
            .map(|value| structure::body_part(value).ok_or_else(|| unreadable("structure MIME")))
            .transpose()?;
        let mut ranges = Vec::new();
        if let Some(root) = &root {
            let structure = body_structure(root)?;
            ranges = structure.ranges(&asked.properties, &asked.body);
            if asked.needs.preview && preview.is_none() {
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

/// Place d'une valeur courte : aperçu, identifiant, date, nombre ou objet vide.
const SHORT_BYTES: u64 = 2 * 1024;

/// Place d'un membre d'objet, sans son nom ni sa valeur si elle est longue.
const MEMBER_BYTES: usize = 80;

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
    /// Valeur d'une propriété, dont la place est prise avant qu'elle ne soit écrite.
    fn value(
        &self,
        property: &EmailProperty,
        body: &BodyArguments,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let (start, bound) = (meter.used(), self.bound(property, body));
        meter.take(bound)?;
        let value = self.written(property, body)?;
        debug_assert!(
            weight(&value) <= bound,
            "{} : place dépassée",
            property.name()
        );
        meter.release_to(start);
        meter.hold(&value)?;
        Ok(value)
    }

    /// Place, par excès, de ce qu'écrit [`Self::written`].
    fn bound(&self, property: &EmailProperty, body: &BodyArguments) -> u64 {
        let header = |whole, asked: Option<&HeaderProperty>| {
            let header = self.root.and_then(|root| (self.read)(root).header);
            SHORT_BYTES + header.map_or(0, |header| header_bound(header, whole, asked.into_iter()))
        };
        match property {
            EmailProperty::Headers => header(true, None),
            EmailProperty::Header(asked) => header(false, Some(asked)),
            EmailProperty::BodyStructure
            | EmailProperty::BodyValues
            | EmailProperty::TextBody
            | EmailProperty::HtmlBody
            | EmailProperty::Attachments => {
                let structure = self.structure.as_ref();
                let parts = structure.map_or(0, |parts| parts.bound(property, body, &self.read));
                SHORT_BYTES + parts
            }
            EmailProperty::HasAttachment | EmailProperty::Preview => SHORT_BYTES,
            _ => SHORT_BYTES + self.envelope.map_or(0, envelope_bound),
        }
    }

    /// Valeur d'une propriété ; `null` pour une métadonnée, que seul un message rangé possède.
    fn written(
        &self,
        property: &EmailProperty,
        body: &BodyArguments,
    ) -> Result<Value, MethodError> {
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

/// Métadonnée qui ne change jamais.
fn fixed(row: &EmailRow, container: &BlobRef, property: &EmailProperty) -> Value {
    match property {
        EmailProperty::Id => row.email_id.clone().into(),
        EmailProperty::BlobId => container.id().map(Id::into_string).into(),
        EmailProperty::ThreadId => row.thread.clone().into(),
        EmailProperty::Size => row.size.into(),
        EmailProperty::ReceivedAt => {
            OffsetDateTime::from_unix_timestamp(row.received_at.timestamp())
                .ok()
                .and_then(UtcDate::new)
                .map(|date| date.to_string())
                .into()
        }
        _ => Value::Null,
    }
}

/// Vrai si ces métadonnées, renvoyées par un client avec une modification, sont celles du message.
pub(super) fn is_unchanged(row: &EmailRow, sent: &[(EmailProperty, Value)]) -> bool {
    let container = Id::new(row.email_id.clone()).map(|id| BlobRef::whole(BlobSource::Email(id)));
    sent.iter().all(|(property, value)| {
        container
            .as_ref()
            .is_some_and(|container| fixed(row, container, property) == *value)
    })
}

/// Message rendu par `Email/get`, et aperçu calculé à garder.
fn render(
    item: &Item,
    pieces: &Pieces,
    properties: &[EmailProperty],
    body: &BodyArguments,
    meter: &mut Meter,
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
    let mut object = new_object(properties, meter)?;
    for property in properties {
        let value = match property {
            EmailProperty::Id
            | EmailProperty::BlobId
            | EmailProperty::ThreadId
            | EmailProperty::Size
            | EmailProperty::ReceivedAt => fixed(row, &container, property),
            EmailProperty::MailboxIds => {
                let mailbox = key(&row.mailbox).ok_or_else(|| unreadable("clé d'un dossier"))?;
                Value::Object(Map::from_iter([(mailbox.into_string(), true.into())]))
            }
            EmailProperty::Keywords => {
                let own: usize = row
                    .keywords
                    .iter()
                    .map(|one| one.len() + MEMBER_BYTES)
                    .sum();
                meter.take(SHORT_BYTES + own as u64)?;
                keywords(row)
            }
            _ => content.value(property, body, meter)?,
        };
        object.insert(property.name().to_owned(), value);
    }
    Ok((Value::Object(object), fresh))
}

/// Objet vide dont la place est prise, noms et valeurs courtes compris.
fn new_object(
    properties: &[EmailProperty],
    meter: &mut Meter,
) -> Result<Map<String, Value>, MethodError> {
    let names: usize = properties.iter().map(|one| one.name().len()).sum();
    meter.take(SHORT_BYTES + (names + properties.len() * MEMBER_BYTES) as u64)?;
    Ok(Map::with_capacity(properties.len()))
}

impl MailScope {
    /// Premières fiches de `wanted` : celles dont le texte tient dans la place prise ici, avant de
    /// les lire. Les autres restent dans `wanted`.
    pub(super) async fn email_page(
        &self,
        wanted: &mut Unread,
        parts: &[EmailPart],
        meter: &mut Meter,
    ) -> Result<EmailRows, MethodError> {
        let asked = wanted.ids.len() as u64;
        let room = meter.limit().saturating_sub(meter.used()) / TEXT_FACTOR;
        let max = match wanted.sizes {
            None => FIRST_TEXT.min(asked * FIRST_ROW_TEXT),
            // La moitié de ce qui reste : l'autre est pour la réponse
            Some((all, next)) => all.min(room / 2).max(next),
        };
        meter.take(asked * ROW_BYTES)?;
        meter.take(max.saturating_mul(TEXT_FACTOR))?;
        let params = EmailGetParams {
            account: self.grant.scope().account,
            ids: Some(std::mem::take(&mut wanted.ids)),
            parts: parts.to_vec(),
            max_bytes: i64::try_from(max).unwrap_or(i64::MAX),
        };
        let mut read = self
            .mail
            .store
            .email_get(params)
            .await
            .map_err(method_error)?;
        meter.give_back(max.saturating_sub(count(read.bytes)) * TEXT_FACTOR);
        wanted.ids = std::mem::take(&mut read.unread);
        wanted.sizes = Some((count(read.unread_bytes), count(read.next_bytes)));
        Ok(read)
    }

    /// Toutes les fiches de `ids`, dans l'ordre ; leur place reste prise. Un inconnu est sauté.
    pub(super) async fn email_rows(
        &self,
        ids: Vec<String>,
        parts: &[EmailPart],
        meter: &mut Meter,
    ) -> Result<Vec<EmailRow>, MethodError> {
        let mut wanted = Unread::new(ids);
        let mut rows = Vec::with_capacity(wanted.ids.len());
        while !wanted.is_empty() {
            rows.extend(self.email_page(&mut wanted, parts, meter).await?.emails);
        }
        Ok(rows)
    }

    /// Identifiants de tous les messages du compte et leur état ; au-delà de ce qu'un `/get` peut
    /// rendre : `requestTooLarge`.
    async fn all_emails(&self, meter: &mut Meter) -> Result<(Vec<String>, i64), MethodError> {
        let start = meter.used();
        let most = self.mail.limits.max_objects_in_get as u64;
        meter.take(most * ROW_BYTES + FIRST_TEXT * TEXT_FACTOR)?;
        let params = EmailGetParams {
            account: self.grant.scope().account,
            ids: None,
            parts: Vec::new(),
            max_bytes: FIRST_TEXT as i64,
        };
        let all = self.mail.store.email_get(params).await;
        let all = all.map_err(method_error)?;
        if all.more {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let read = all.emails.into_iter().map(|row| row.email_id);
        let ids = read.chain(all.unread).collect();
        meter.release_to(start);
        Ok((ids, all.state))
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
        let asked = Arc::new(Asked {
            needs: Needs::of(&properties, &body),
            properties,
            body,
        });
        // État lu avec le premier lot : un changement survenu depuis sera rendu par `/changes`
        let (ids, mut state) = match get.ids {
            Some(ids) => (texts(ids), None),
            None => {
                let (ids, state) = self.all_emails(meter).await?;
                (ids, Some(state))
            }
        };
        let mut list = Vec::with_capacity(ids.len());
        let mut not_found = Vec::new();
        let mut batches: Vec<&[String]> = ids.chunks(BATCH).collect();
        if batches.is_empty() && state.is_none() {
            batches.push(&[]);
        }
        for batch in batches {
            let mut wanted = Unread::new(batch.to_vec());
            loop {
                let start = meter.used();
                let read = self.email_page(&mut wanted, &asked.needs.parts, meter);
                let read = read.await?;
                state.get_or_insert(read.state);
                not_found.extend(super::objects::ids(read.missing)?);
                list.extend(self.email_batch(read.emails, &asked, start, meter).await?);
                if wanted.is_empty() {
                    break;
                }
            }
        }
        GetResponse {
            account_id: Some(self.id.clone()),
            state: state.map(|state| state::write(SyncPoint::at(state))),
            list,
            not_found,
        }
        .into_value()
    }

    /// Lit les octets d'un lot, puis le rend. Des fiches, dont la place a été prise au-delà de
    /// `start`, il ne reste que les objets rendus.
    async fn email_batch(
        &self,
        rows: Vec<EmailRow>,
        asked: &Arc<Asked>,
        start: u64,
        meter: &mut Meter,
    ) -> Result<Vec<Value>, MethodError> {
        let known: Vec<Option<String>> = rows
            .iter()
            .map(|row| {
                let wanted = asked.needs.preview.then(|| row.content.to_sql());
                wanted.and_then(|content| self.mail.previews.get(&content))
            })
            .collect();
        let wanted = Arc::clone(asked);
        let work = move |_: &mut Meter| {
            let rows = rows.into_iter().zip(known);
            rows.map(|(row, known)| Item::new(row, &wanted, known))
                .collect::<Result<Vec<_>, _>>()
        };
        let mut items = compute(meter, start, work).await?;
        meter.take(items.iter().map(|item| length(&item.ranges)).sum())?;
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
        let asked = Arc::clone(asked);
        let work = move |meter: &mut Meter| {
            let before = meter.used();
            let items = items.into_iter().zip(pieces);
            let rendered = items
                .map(|(item, pieces)| {
                    let (value, fresh) =
                        render(&item, &pieces, &asked.properties, &asked.body, meter)?;
                    Ok((value, fresh.map(|fresh| (item.row.content.to_sql(), fresh))))
                })
                .collect::<Result<Vec<_>, MethodError>>()?;
            // Fiches et octets sont libérés
            meter.give_back(before);
            Ok(rendered)
        };
        let rendered = compute(meter, start, work).await?;
        let mut values = Vec::with_capacity(rendered.len());
        for (value, fresh) in rendered {
            if let Some((content, preview)) = fresh {
                self.mail.previews.put(content, preview);
            }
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
            let opened = meter.used();
            let stored = self
                .stored(blobs.iter().filter_map(|(_, blob)| blob.as_ref()), meter)
                .await?;
            let mut rendered = 0;
            for (id, blob) in blobs {
                let file = blob.as_ref().and_then(|blob| stored.get(&blob.source));
                let (Some(blob), Some(file)) = (blob, file) else {
                    not_found.push(id);
                    continue;
                };
                let start = meter.used();
                let Some(bytes) = self.mail.blob_bytes(file, &blob.part, meter).await? else {
                    not_found.push(id);
                    continue;
                };
                // Structure tirée du message
                meter.take(bytes.len() as u64 + PARSED_BYTES)?;
                let (properties, body) = (properties.clone(), body.clone());
                let work = move |meter: &mut Meter| {
                    let before = meter.used();
                    let value = render_parsed(&bytes, &blob, &properties, &body, meter)?;
                    drop(bytes);
                    meter.give_back(before);
                    Ok(value)
                };
                match compute(meter, start, work).await? {
                    Some(value) => {
                        rendered += meter.used() - start;
                        parsed.insert(id, value);
                    }
                    None => {
                        meter.release_to(start);
                        not_parsable.push(id);
                    }
                }
            }
            // Il ne reste que les objets rendus
            drop(stored);
            meter.release_to(opened + rendered);
        }
        Ok(ParseResponse {
            account_id: self.id.clone(),
            parsed: (!parsed.is_empty()).then_some(parsed),
            not_parsable: (!not_parsable.is_empty()).then_some(not_parsable),
            not_found: (!not_found.is_empty()).then_some(not_found),
        }
        .into_value())
    }
}

/// Message lu dans `bytes` ; `None` s'il n'en est pas un.
fn render_parsed(
    bytes: &[u8],
    blob: &BlobRef,
    properties: &[EmailProperty],
    body: &BodyArguments,
    meter: &mut Meter,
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
    let mut object = new_object(properties, meter)?;
    for property in properties {
        let value = match property {
            EmailProperty::BlobId => blob.id().map(Id::into_string).into(),
            EmailProperty::Size => bytes.len().into(),
            _ => content.value(property, body, meter)?,
        };
        object.insert(property.name().to_owned(), value);
    }
    Ok(Some(Value::Object(object)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::path::Path;

    use super::*;
    use crate::net::{MemoryBudget, MemoryClass};
    use lyxal_jmap::fields::FromJson;
    use proptest::prelude::*;
    use serde_json::json;

    const BUDGET: u64 = 1 << 30;

    /// Rend toutes les propriétés d'un message, sous toutes leurs formes : `Content::value` vérifie
    /// que chacune tient dans la place prise avant elle. Rend le message et la place qui lui reste.
    fn render_all(raw: &[u8], limit: u64) -> Result<(Option<Value>, u64), MethodError> {
        let headers = [
            "Subject",
            "From",
            "To",
            "X-A",
            "Message-ID",
            "List-Post",
            "Date",
        ];
        let forms = [
            "Raw",
            "Text",
            "Addresses",
            "GroupedAddresses",
            "MessageIds",
            "Date",
            "URLs",
        ];
        let all = [
            "blobId",
            "size",
            "sender",
            "from",
            "to",
            "cc",
            "bcc",
            "replyTo",
            "subject",
            "sentAt",
            "messageId",
            "inReplyTo",
            "references",
            "headers",
            "bodyStructure",
            "bodyValues",
            "textBody",
            "htmlBody",
            "attachments",
            "hasAttachment",
            "preview",
        ];
        let all = all.map(str::to_owned).into_iter();
        let asked = headers.iter().flat_map(|header| {
            forms.iter().flat_map(move |form| {
                ["", ":all"].map(|all| format!("header:{header}:as{form}{all}"))
            })
        });
        // Une forme interdite pour cet en-tête est sautée
        let properties: Vec<_> = all
            .chain(asked)
            .filter_map(|name| EmailProperty::parse(&name))
            .collect();
        let body = json!({ "fetchAllBodyValues": true, "bodyProperties": [
            "partId", "blobId", "size", "name", "type", "charset", "disposition", "cid", "language",
            "location", "headers", "subParts", "header:X-A:asText:all", "header:Content-Type"
        ]});
        let body = BodyArguments::read(&mut Fields::from_json(body).unwrap()).unwrap();
        let blob = BlobRef::parse(&Id::new("Ma").unwrap()).unwrap();
        let budget = MemoryBudget::new(BUDGET);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, limit));
        let value = render_parsed(raw, &blob, &properties, &body, &mut meter)?;
        Ok((value, meter.used()))
    }

    #[test]
    fn a_rendered_message_fits_in_the_room_taken_before_it() {
        let mut folders =
            vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("../lyxal_mail_proto/tests/corpus")];
        let mut rendered = 0;
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let (value, held) = render_all(&std::fs::read(&path).unwrap(), BUDGET).unwrap();
                if let Some(value) = value {
                    assert!(weight(&value) <= held, "{}", path.display());
                    rendered += 1;
                }
            }
        }
        assert!(rendered > 50, "{rendered} messages");
    }

    #[test]
    fn a_body_is_not_written_without_its_room() {
        let raw = format!("Subject: Long\r\n\r\n{}", "é".repeat(100_000));
        assert!(render_all(raw.as_bytes(), BUDGET).unwrap().0.is_some());
        let refused = render_all(raw.as_bytes(), 200_000).unwrap_err();
        assert_eq!(refused.kind, MethodErrorKind::RequestTooLarge);
    }

    proptest! {
        #[test]
        fn any_message_fits_in_the_room_taken_before_it(
            headers in prop::collection::vec(
                ("(Subject|From|To|Cc|Reply-To|X-A|Message-ID|References|List-Post|Date|Content-Language|Content-Location|Content-ID)",
                 "([ -~]|é|\\x00|, |<a@b>|;|:|=\\?utf-8\\?q\\?=C3=A9\\?=|=\\?iso-8859-1\\?b\\?6enp\\?=|<m@x> ){0,60}"),
                0..12,
            ),
            parts in prop::collection::vec(
                ("(text/plain|text/html; charset=iso-8859-1|text/plain; charset=utf-16|text/x; charset=shift_jis|image/png|message/rfc822|multipart/mixed; boundary=b)",
                 "(7bit|8bit|base64|quoted-printable|x-inconnu)",
                 "([ -~]|é|\r\n|=E9|=\r\n|6enp|\\x01){0,80}"),
                0..6,
            ),
        ) {
            let mut raw = Vec::new();
            for (name, value) in &headers {
                raw.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
            }
            raw.extend_from_slice(b"Content-Type: multipart/mixed; boundary=a\r\n\r\n");
            for (kind, encoding, body) in &parts {
                let part = format!("--a\r\nContent-Type: {kind}\r\nContent-Transfer-Encoding: {encoding}\r\nX-A: {kind}\r\n\r\n{body}\r\n");
                raw.extend_from_slice(part.as_bytes());
            }
            raw.extend_from_slice(b"--a--\r\n");
            let (value, held) = render_all(&raw, BUDGET).unwrap();
            prop_assert!(value.is_none_or(|value| weight(&value) <= held));
        }
    }
}
