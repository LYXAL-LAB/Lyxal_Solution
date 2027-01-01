// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans le texte des messages, et `SearchSnippet/get` (RFC 8621 §5).
//!
//! L'index plein texte donne les messages trouvés, et ceux dont le contenu n'est pas encore
//! indexé : ces derniers sont lus et comparés de la même façon, dans des bornes. Au-delà, la
//! recherche est refusée.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use bytes::Bytes;
use futures::{StreamExt, TryStreamExt};
use lyxal_jmap::error::{MethodError, MethodErrorKind};
use lyxal_jmap::fields::Fields;
use lyxal_mail_proto::jmap::mail::body::BodyStructure;
use lyxal_mail_proto::jmap::mail::highlight::Needles;
use lyxal_mail_proto::jmap::mail::preview::plain_text;
use lyxal_mail_proto::jmap::mail::search::{SearchProgram, SearchStep, TextScope};
use lyxal_mail_proto::jmap::mail::snippet::{
    SearchSnippet, SnippetArguments, SnippetResponse, MAX_PREVIEW_BYTES,
};
use lyxal_mail_proto::mime::BodyPart;
use lyxal_mail_proto::text::{Criterion, CriterionKind, Field, Language, MessageTerms};
use serde_json::Value;

use super::email::Unread;
use super::filter::{translate, Selection};
use super::objects::{count, ids, texts};
use super::query::{matching, EmailQuery, Found};
use super::read::{length, merge, Pieces};
use super::{compute, id, json_of, method_error, unreadable, MailScope};
use crate::error::MailError;
use crate::imap::structure;
use crate::models::{AccountTexts, EmailPart, EmailQueryParams, EmailRow, FoundEmail};
use crate::search::SearchIndex;
use lyxal_jmap::service::Meter;

/// Messages évalués ensemble (contrat de `fn::mail_email_query`).
const NAMED: usize = 1_000;
/// Messages dont le contenu est lu ensemble.
const BATCH: usize = 50;
/// Clés lues dans l'index sans en connaître d'abord le nombre.
const FIRST_KEYS: i64 = 10_000;
/// Place d'une clé : dans la réponse de la base, puis dans les ensembles tirés d'elle.
const KEY_BYTES: u64 = 256;
/// Place d'un message dont le contenu est à lire.
const UNSURE_BYTES: u64 = 1_536;
/// Contenus pas encore indexés lus par recherche au plus, comme IMAP.
const MAX_READ_MESSAGES: usize = 2_000;
const MAX_READ_BYTES: u64 = 256 * 1024 * 1024;
/// Texte lu par extrait, puis par appel, en octets encodés.
const SNIPPET_BYTES: u64 = 256 * 1024;
const SNIPPETS_BYTES: u64 = 16 * 1024 * 1024;
/// Sujet marqué au plus, en octets.
const MAX_SUBJECT_BYTES: usize = 4 * 1024;
/// Fichiers lus en parallèle.
const PARALLEL_READS: usize = 8;

/// Messages que l'index donne, triés et sans doublon, et ses ensembles coupés par lots de [`NAMED`]
/// d'entre eux.
fn split(texts: AccountTexts) -> (Vec<String>, Vec<AccountTexts>) {
    let sets = texts.found.iter().chain([&texts.unindexed]);
    let mut known: Vec<String> = sets.flatten().cloned().collect();
    known.sort_unstable();
    known.dedup();
    let ends: Vec<&String> = known.chunks(NAMED).filter_map(<[_]>::last).collect();
    let cut = |mut set: Vec<String>| {
        set.sort_unstable();
        let mut set = set.into_iter().peekable();
        let parts = ends
            .iter()
            .map(|end| std::iter::from_fn(|| set.next_if(|uid| uid <= *end)).collect());
        parts.collect::<Vec<Vec<String>>>()
    };
    let unindexed = cut(texts.unindexed).into_iter();
    let mut batches: Vec<AccountTexts> = unindexed
        .map(|unindexed| AccountTexts {
            found: Vec::with_capacity(texts.found.len()),
            unindexed,
        })
        .collect();
    for set in texts.found {
        for (batch, part) in batches.iter_mut().zip(cut(set)) {
            batch.found.push(part);
        }
    }
    (known, batches)
}

/// Place qui manque à une requête : son filtre demande trop.
fn too_wide(error: MethodError) -> MethodError {
    match error.kind {
        MethodErrorKind::RequestTooLarge => MethodErrorKind::UnsupportedFilter.into(),
        _ => error,
    }
}

impl MailScope {
    /// Langues des textes cherchés ; `None` si ce nœud n'a pas d'index.
    pub(super) fn languages(&self) -> Option<&[Language]> {
        let index = self.mail.search.as_ref()?;
        Some(&index.settings().languages)
    }

    /// Messages nommés qui satisfont `selection` ; en second, ceux dont le texte reste à vérifier.
    /// Leur place, prise ici, est à rendre une fois qu'ils sont rangés.
    async fn evaluate(
        &self,
        selection: &Selection,
        messages: Vec<String>,
        texts: AccountTexts,
        keys: bool,
        meter: &mut Meter,
    ) -> Result<(Vec<FoundEmail>, Vec<FoundEmail>), MethodError> {
        let params = EmailQueryParams {
            criteria: Some(selection.clone().whole()),
            messages: Some(messages),
            texts: Some(texts),
            keys,
            ..self.grant.query()
        };
        let (mut page, _) = self.email_window(params, meter).await?;
        let rows = matching(&mut page);
        let unsure: HashSet<String> = page.unindexed.into_iter().collect();
        Ok(rows
            .into_iter()
            .partition(|row| !unsure.contains(row.uid.as_str())))
    }

    /// Résultats d'une recherche qui porte sur du texte, sans ordre.
    pub(super) async fn text_results(
        &self,
        query: &EmailQuery,
        meter: &mut Meter,
    ) -> Result<Vec<Found>, MethodError> {
        let unsupported = || MethodError::from(MethodErrorKind::UnsupportedFilter);
        let index = self.mail.search.as_ref().ok_or_else(unsupported)?;
        let translated = &query.translated;
        let selection = translated.selection.as_ref().ok_or_else(unsupported)?;
        let in_mailbox = selection.mailbox.is_some();
        let start = meter.used();
        let texts = self.account_texts(index, &translated.texts, meter).await?;
        let work = move |_: &mut Meter| Ok(split(texts));
        let (known, batches) = compute(meter, start, work).await?;

        let mut results = Vec::new();
        let mut keep = |rows: Vec<FoundEmail>, meter: &mut Meter| {
            for row in rows {
                let row = query.found(row, in_mailbox)?;
                meter.take(row.bytes())?;
                results.push(row);
            }
            Ok::<_, MethodError>(true)
        };
        let mut unsure = Vec::new();
        for (batch, texts) in known.chunks(NAMED).zip(batches) {
            let keys = query.needs_keys();
            let start = meter.used();
            let (sure, more) = self
                .evaluate(selection, batch.to_vec(), texts, keys, meter)
                .await?;
            let window = meter.used() - start;
            if unsure.len() + more.len() > MAX_READ_MESSAGES {
                return Err(unsupported());
            }
            meter.take(more.len() as u64 * UNSURE_BYTES)?;
            unsure.extend(more);
            keep(sure, meter)?;
            meter.give_back(window);
        }
        for batch in unsure.chunks(NAMED) {
            let read = self
                .read_texts(index, batch, &translated.texts, meter)
                .await?;
            let batch = batch.iter().map(|row| row.uid.clone()).collect();
            let keys = query.needs_keys();
            let start = meter.used();
            let (sure, _) = self.evaluate(selection, batch, read, keys, meter).await?;
            let window = meter.used() - start;
            keep(sure, meter)?;
            meter.give_back(window);
        }
        if let Some(textless) = &translated.textless {
            self.scan(textless, query, None, meter, |mut rows, meter| {
                rows.retain(|row| known.binary_search(&row.uid).is_err());
                keep(rows, meter)
            })
            .await?;
        }
        Ok(results)
    }

    /// Messages que l'index donne pour chaque texte ; leur place est prise avant qu'ils soient lus.
    async fn account_texts(
        &self,
        index: &SearchIndex,
        criteria: &[Criterion],
        meter: &mut Meter,
    ) -> Result<AccountTexts, MethodError> {
        let mut max = FIRST_KEYS;
        meter.take(count(max) * KEY_BYTES).map_err(too_wide)?;
        let resolve = |max| index.resolve_account(&self.grant, criteria, max);
        let mut read = resolve(max).await.map_err(method_error)?;
        if read.more {
            let more = count(read.total.saturating_sub(max));
            meter
                .take(more.saturating_mul(KEY_BYTES))
                .map_err(too_wide)?;
            max = read.total;
            read = resolve(max).await.map_err(method_error)?;
            // Des messages sont arrivés entre les deux lectures
            if read.more {
                return Err(MethodErrorKind::ServerUnavailable.into());
            }
        }
        meter.give_back(count(max.saturating_sub(read.total)) * KEY_BYTES);
        Ok(AccountTexts {
            found: read.found,
            unindexed: read.unindexed,
        })
    }

    /// Compare le contenu de `rows` à chaque texte cherché.
    async fn read_texts(
        &self,
        index: &SearchIndex,
        rows: &[FoundEmail],
        criteria: &[Criterion],
        meter: &mut Meter,
    ) -> Result<AccountTexts, MethodError> {
        let refused = || MethodError::from(MethodErrorKind::UnsupportedFilter);
        let criteria: Arc<[Criterion]> = criteria.into();
        let limits = index.settings().limits;
        let mut texts = AccountTexts {
            found: vec![Vec::new(); criteria.len()],
            unindexed: Vec::new(),
        };
        let mut total = 0_u64;
        for batch in rows.chunks(BATCH) {
            let uids: HashMap<&str, &str> = batch
                .iter()
                .map(|row| (row.id.as_str(), row.uid.as_str()))
                .collect();
            let ids = batch.iter().map(|row| row.id.clone()).collect();
            let start = meter.used();
            let rows = self.email_rows(ids, &[EmailPart::Content], meter).await?;
            for row in &rows {
                let Some(uid) = uids.get(row.email_id.as_str()) else {
                    continue;
                };
                let size = count(row.size);
                total = total.saturating_add(size);
                if total > MAX_READ_BYTES {
                    return Err(refused());
                }
                let start = meter.used();
                // Message, puis son texte
                meter
                    .take(size.saturating_add(limits.max_text_bytes as u64))
                    .map_err(too_wide)?;
                let raw = self.whole_message(row).await?;
                let criteria = Arc::clone(&criteria);
                let work = move || {
                    let terms = MessageTerms::from_raw(&raw, &limits)?;
                    let matches = criteria.iter().map(|criterion| terms.matches(criterion));
                    Some(matches.collect::<Vec<_>>())
                };
                let matches = meter.blocking(start, work).await?.into_iter().flatten();
                for (_, found) in matches
                    .zip(&mut texts.found)
                    .filter(|(matches, _)| *matches)
                {
                    found.push((*uid).to_owned());
                }
            }
            drop(rows);
            meter.release_to(start);
        }
        Ok(texts)
    }

    async fn whole_message(&self, row: &EmailRow) -> Result<Bytes, MethodError> {
        let file = row.file.as_ref().ok_or_else(not_stored)?;
        let range = 0..count(row.size);
        let ranges = std::iter::once(range)
            .filter(|range| range.end > 0)
            .collect();
        Pieces::read(&self.mail.content, file, ranges)
            .await
            .map(|pieces| Bytes::from(pieces.into_first()))
            .map_err(method_error)
    }

    pub(super) async fn snippet_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let arguments = SnippetArguments::read(&mut fields, &self.mail.limits)?;
        let SnippetArguments { filter, email_ids } = fields.arguments(Some(arguments))?;
        let program = SearchProgram::parse(filter)?;
        // Un filtre que la recherche refuserait l'est ici aussi
        translate(program.steps(), self.languages())?;
        let needles = needles(program.steps(), self.languages().unwrap_or_default());
        let mut list = Vec::with_capacity(email_ids.len());
        let mut not_found = Vec::new();
        let mut room = SNIPPETS_BYTES;
        let asked = texts(email_ids);
        for batch in asked.chunks(BATCH) {
            let mut parts = vec![EmailPart::Envelope];
            if !needles.body.is_empty() {
                parts.extend([EmailPart::Structure, EmailPart::Content]);
            }
            let mut wanted = Unread::new(batch.to_vec());
            while !wanted.is_empty() {
                let start = meter.used();
                let read = self.email_page(&mut wanted, &parts, meter).await?;
                not_found.extend(ids(read.missing)?);
                let snippets = self.snippets(read.emails, &needles, &mut room, start, meter);
                list.extend(snippets.await?);
            }
        }
        Ok(SnippetResponse {
            account_id: self.id.clone(),
            list,
            not_found: (!not_found.is_empty()).then_some(not_found),
        }
        .into_value())
    }

    /// Extraits de quelques messages, dont la place est prise au-delà de `start` : il n'en reste que
    /// les extraits. `room` : octets que l'appel peut encore lire.
    async fn snippets(
        &self,
        rows: Vec<EmailRow>,
        needles: &SnippetNeedles,
        room: &mut u64,
        start: u64,
        meter: &mut Meter,
    ) -> Result<Vec<Value>, MethodError> {
        let mut left = *room;
        let work = move |_: &mut Meter| {
            let mut items = Vec::with_capacity(rows.len());
            for mut row in rows {
                let parts = match row.structure.take() {
                    Some(structure) => text_parts(&structure)?,
                    None => Vec::new(),
                };
                let ranges = merge(parts.iter().map(|(_, range)| range.clone()).collect());
                let bytes = length(&ranges);
                // Appel trop long : les derniers messages n'ont que leur sujet
                let (parts, ranges) = if bytes <= left {
                    left -= bytes;
                    (parts, ranges)
                } else {
                    (Vec::new(), Vec::new())
                };
                items.push((row.file.take(), row, parts, ranges));
            }
            Ok((items, left))
        };
        let (mut items, left) = compute(meter, start, work).await?;
        *room = left;
        let bytes: u64 = items.iter().map(|item| length(&item.3)).sum();
        // Octets lus, puis le texte d'un message à la fois, décodé et converti
        meter.take(bytes.saturating_add(3 * SNIPPET_BYTES))?;
        let reads: Vec<_> = items
            .iter_mut()
            .map(|(file, _, _, ranges)| {
                let (file, ranges) = (file.take(), std::mem::take(ranges));
                async move {
                    match file {
                        _ if ranges.is_empty() => Ok(Pieces::default()),
                        Some(file) => Pieces::read(&self.mail.content, &file, ranges).await,
                        None => Err(MailError::Unavailable("contenu non rangé".to_string())),
                    }
                }
            })
            .collect();
        let pieces: Vec<Pieces> = futures::stream::iter(reads)
            .buffered(PARALLEL_READS)
            .try_collect()
            .await
            .map_err(method_error)?;
        let needles = needles.clone();
        let work = move |meter: &mut Meter| {
            let before = meter.used();
            let snippets = items
                .into_iter()
                .zip(pieces)
                .map(|((_, row, parts, _), pieces)| {
                    let subject = row.envelope.and_then(|envelope| envelope.subject);
                    let preview = parts.iter().find_map(|(part, range)| {
                        let text = plain_text(part, pieces.get(range.clone())?);
                        needles.body.passage(&text, MAX_PREVIEW_BYTES)
                    });
                    let snippet = json_of(&SearchSnippet {
                        email_id: id(row.email_id)?,
                        subject: subject
                            .and_then(|text| needles.subject.mark(&text, MAX_SUBJECT_BYTES)),
                        preview,
                    })?;
                    meter.hold(&snippet)?;
                    Ok(snippet)
                })
                .collect::<Result<Vec<_>, MethodError>>()?;
            // Fiches et octets sont libérés
            meter.give_back(before);
            Ok(snippets)
        };
        compute(meter, start, work).await
    }
}

fn not_stored() -> MethodError {
    method_error(MailError::Unavailable("contenu non rangé".to_string()))
}

/// Parties de texte d'un message et ce qui en est lu, [`SNIPPET_BYTES`] en tout.
fn text_parts(
    stored: &crate::models::MailValue,
) -> Result<Vec<(BodyPart, Range<u64>)>, MethodError> {
    let unreadable = || unreadable("structure MIME");
    let root = structure::body_part(stored).ok_or_else(unreadable)?;
    let structure = BodyStructure::new(&root).ok_or_else(unreadable)?;
    let mut room = SNIPPET_BYTES;
    let mut parts = Vec::new();
    for part in structure.text_parts() {
        let Some(position) = part.position else {
            continue;
        };
        let end = position
            .end_offset
            .min(position.body_offset.saturating_add(room));
        if end > position.body_offset {
            room -= end - position.body_offset;
            parts.push((part.clone(), position.body_offset..end));
        }
    }
    Ok(parts)
}

/// Mots à montrer dans le sujet et dans le corps.
#[derive(Clone)]
struct SnippetNeedles {
    subject: Needles,
    body: Needles,
}

fn needles(steps: &[SearchStep], languages: &[Language]) -> SnippetNeedles {
    let mut needles = SnippetNeedles {
        subject: Needles::new(languages),
        body: Needles::new(languages),
    };
    for step in steps {
        let SearchStep::Text { scope, terms } = step else {
            continue;
        };
        for term in terms {
            let whole = || Criterion::new(CriterionKind::Text, term, languages);
            match scope {
                TextScope::All => {
                    if let Some(criterion) = whole() {
                        needles.subject.whole(&criterion);
                        needles.body.whole(&criterion);
                    }
                }
                TextScope::Body => {
                    if let Some(criterion) = whole() {
                        needles.body.whole(&criterion);
                    }
                }
                TextScope::Subject => {
                    let start = CriterionKind::Prefix(Field::Subject);
                    if let Some(criterion) = Criterion::new(start, term, languages).or_else(whole) {
                        needles.subject.prefixes(&criterion);
                    }
                }
                TextScope::From | TextScope::To | TextScope::Cc | TextScope::Bcc => {}
            }
        }
    }
    needles
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use serde_json::json;

    #[test]
    fn a_batch_carries_only_its_own_messages() {
        let owned = |set: &[&str]| set.iter().map(|uid| (*uid).to_owned()).collect::<Vec<_>>();
        let texts = AccountTexts {
            found: vec![owned(&["a", "b"]), owned(&["c"])],
            unindexed: owned(&["d", "b"]),
        };
        let (known, batches) = split(texts);
        assert_eq!(known, owned(&["a", "b", "c", "d"]));
        assert_eq!(batches[0].found, [owned(&["a", "b"]), owned(&["c"])]);
        assert_eq!(batches[0].unindexed, owned(&["b", "d"]));

        // Deux ensembles qui se recouvrent, sur trois lots
        let uids = |range: Range<usize>| range.rev().map(|n| format!("{n:05}")).collect::<Vec<_>>();
        let (known, batches) = split(AccountTexts {
            found: vec![uids(0..1_500), uids(1_200..2_500)],
            unindexed: uids(2_400..2_401),
        });
        assert_eq!((known.len(), batches.len()), (2_500, 3));
        let sizes = |batch: &AccountTexts| {
            let found: Vec<usize> = batch.found.iter().map(Vec::len).collect();
            (found, batch.unindexed.len())
        };
        let expected = [(vec![1_000, 0], 0), (vec![500, 800], 0), (vec![0, 500], 1)];
        assert_eq!(batches.iter().map(sizes).collect::<Vec<_>>(), expected);
    }

    #[test]
    fn each_text_is_shown_where_it_was_searched() {
        let program = SearchProgram::parse(Some(json!({
            "text": "nord", "body": "devis", "subject": "chan", "from": "jean"
        })));
        let needles = needles(program.unwrap().steps(), &[Language::French]);
        let text = "chantier nord devis jean";
        let subject = needles.subject.mark(text, 255);
        let expected = "<mark>chantier</mark> <mark>nord</mark> devis jean";
        assert_eq!(subject.as_deref(), Some(expected));
        let body = needles.body.passage(text, 255);
        let expected = "chantier <mark>nord</mark> <mark>devis</mark> jean";
        assert_eq!(body.as_deref(), Some(expected));
    }
}
