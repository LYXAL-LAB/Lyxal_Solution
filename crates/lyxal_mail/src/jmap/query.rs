// SPDX-License-Identifier: AGPL-3.0-only

//! `Email/query` et `Email/queryChanges` (RFC 8621 §4.4, §4.5), `Mailbox/query` et
//! `Mailbox/queryChanges` (§2.3, §2.4).
//!
//! Une recherche sans texte lit les messages du compte ou du dossier par date, fenêtre après fenêtre, et
//! s'arrête dès que la page demandée est connue ; un autre tri, un total ou une position comptée
//! depuis la fin obligent à lire tous les résultats. Au-delà de [`MAX_SCANNED`] messages lus, la
//! recherche est refusée : jamais une liste ou un total incomplets.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use lyxal_jmap::error::{MethodError, MethodErrorKind};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::filter::Filter;
use lyxal_jmap::method::{
    read_sort, AddedItem, Comparator, QueryArguments, QueryChangesArguments, QueryChangesResponse,
    QueryResponse, Sort,
};
use lyxal_jmap::types::Id;
use lyxal_mail_proto::imap::Flag;
use lyxal_mail_proto::jmap::mail::mailbox::{Mailbox, MailboxCondition, MailboxSort, MailboxTree};
use lyxal_mail_proto::jmap::mail::search::{collapse_threads, EmailSort, SearchProgram};
use lyxal_surreal::{RecordId, ToSql};
use serde_json::Value;

use super::filter::{translate, Selection, Translated};
use super::objects::{count, ids, mailbox};
use super::{id, json_of, method_error, state, unreadable, MailScope};
use crate::models::{
    EmailGetParams, EmailQueryChanges, EmailQueryChangesParams, EmailQueryPage, EmailQueryParams,
    FoundEmail, MailDatetime, RankedEmail, SearchNode, SyncPoint,
};
use lyxal_jmap::service::Meter;

/// Messages lus par recherche au plus.
const MAX_SCANNED: u64 = 200_000;
/// Fiches d'une fenêtre au plus (contrat de `fn::mail_email_query`).
const MAX_WINDOW: u64 = 5_000;
/// Fiches d'une fenêtre quand il faut lire aussi les fils : chacun coûte une lecture.
const MAX_THREAD_WINDOW: u64 = 1_000;
/// Fiches de la première fenêtre au moins.
const MIN_WINDOW: u64 = 50;
/// Place d'une ligne reçue de la base, sans puis avec ses clés de tri.
const ROW_BYTES: u64 = 512;
const KEYED_ROW_BYTES: u64 = 1_536;
/// Place des dossiers d'un compte : 10 000 au plus (borne du réglage `max_mailboxes_per_account`).
const MAILBOXES_BYTES: u64 = 10_000 * 1_024;
/// Place des changements d'une liste : 10 000 messages partis et 1 000 apparus au plus (contrat de
/// `fn::mail_email_query_changes`), reçus de la base puis en JSON.
const CHANGES_BYTES: u64 = 11_000 * 512;
/// Messages touchés au plus entre deux états d'une liste filtrée.
const MAX_TOUCHED: i64 = 1_000;
/// Messages lus à la fois (contrat de `fn::mail_email_get`).
const MAX_EMAILS: usize = 500;

/// Clé de tri d'un message.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Flag(bool),
    Number(i64),
    Text(Box<str>),
}

/// Message trouvé.
#[derive(Debug)]
pub(super) struct Found {
    id: String,
    thread: String,
    received_at: i64,
    /// Clé de fiche, qui départage deux messages d'un dossier.
    uid: Option<String>,
    keys: Vec<Key>,
}

impl Found {
    pub(super) fn bytes(&self) -> u64 {
        let texts = self
            .keys
            .iter()
            .map(|key| match key {
                Key::Text(text) => text.len(),
                _ => 0,
            })
            .sum::<usize>();
        let keys = self.keys.len() * std::mem::size_of::<Key>();
        let uid = self.uid.as_ref().map_or(0, String::len);
        (std::mem::size_of::<Self>() + self.id.len() + self.thread.len() + uid + keys + texts)
            as u64
    }

    /// Ordre des lectures par date : le plus récent d'abord ; à égalité, l'ordre de la base.
    fn natural(&self, other: &Self) -> Ordering {
        other
            .received_at
            .cmp(&self.received_at)
            .then_with(|| other.uid.cmp(&self.uid))
            .then_with(|| self.id.cmp(&other.id))
    }
}

fn micros(date: &MailDatetime) -> i64 {
    date.timestamp_micros()
}

/// Clés de `row` pour `sort`.
fn keys(row: &FoundEmail, sort: &[Sort<EmailSort>]) -> Result<Vec<Key>, MethodError> {
    let text = |text: &str| Key::Text(text.to_ascii_uppercase().into());
    sort.iter()
        .map(|sort| {
            if sort.key == EmailSort::ReceivedAt {
                return Ok(Key::Number(micros(&row.received_at)));
            }
            let keys = row.keys.as_ref().ok_or_else(|| unreadable("clés de tri"))?;
            Ok(match &sort.key {
                EmailSort::ReceivedAt => Key::Number(micros(&row.received_at)),
                EmailSort::SentAt => Key::Number(micros(&keys.sent_at)),
                EmailSort::Size => Key::Number(keys.size),
                EmailSort::From => text(&keys.from),
                EmailSort::To => text(&keys.to),
                EmailSort::Subject => text(&keys.subject),
                EmailSort::HasKeyword(flag) => Key::Flag(match flag {
                    Flag::Seen => keys.seen,
                    Flag::Answered => keys.answered,
                    Flag::Flagged => keys.flagged,
                    Flag::Draft => keys.draft,
                    Flag::Keyword(keyword) => keys
                        .keywords
                        .contains(&keyword.as_str().to_ascii_lowercase()),
                    Flag::Deleted | Flag::Recent => false,
                }),
            })
        })
        .collect()
}

/// Compare selon `sort`, puis par l'ordre de la vue. Le tri par la seule réception croissante est
/// l'exact inverse de l'ordre de la vue : `Email/queryChanges` compte sur lui.
fn compare(one: &Found, other: &Found, sort: &[Sort<EmailSort>]) -> Ordering {
    let natural = one.natural(other);
    if let [Sort {
        key: EmailSort::ReceivedAt,
        is_ascending,
    }] = sort
    {
        return if *is_ascending {
            natural.reverse()
        } else {
            natural
        };
    }
    sort.iter()
        .zip(one.keys.iter().zip(&other.keys))
        .map(|(sort, (one, other))| {
            let order = one.cmp(other);
            if sort.is_ascending {
                order
            } else {
                order.reverse()
            }
        })
        .find(|order| order.is_ne())
        .unwrap_or(natural)
}

/// Lignes d'une fenêtre qui satisfont les critères.
pub(super) fn matching(page: &mut EmailQueryPage) -> Vec<FoundEmail> {
    let mut rows = std::mem::take(&mut page.rows);
    if let Some(matched) = &page.matched {
        let matched: HashSet<&str> = matched.iter().map(String::as_str).collect();
        rows.retain(|row| matched.contains(row.uid.as_str()));
    }
    rows
}

/// Arguments d'`Email/query` lus et traduits.
pub(super) struct EmailQuery {
    query: QueryArguments,
    pub(super) translated: Translated,
    sort: Vec<Sort<EmailSort>>,
    collapse: bool,
    can_calculate_changes: bool,
}

impl EmailQuery {
    fn is_latest_first(&self) -> bool {
        matches!(
            self.sort.as_slice(),
            [Sort {
                key: EmailSort::ReceivedAt,
                is_ascending: false
            }]
        )
    }

    /// Vrai si le tri demande plus que la date de réception.
    pub(super) fn needs_keys(&self) -> bool {
        self.sort
            .iter()
            .any(|sort| sort.key != EmailSort::ReceivedAt)
    }

    /// Message à garder pour la suite. `in_mailbox` : tous viennent d'un même dossier.
    pub(super) fn found(&self, row: FoundEmail, in_mailbox: bool) -> Result<Found, MethodError> {
        let keys = if matches!(
            self.sort.as_slice(),
            [Sort {
                key: EmailSort::ReceivedAt,
                ..
            }]
        ) {
            Vec::new()
        } else {
            keys(&row, &self.sort)?
        };
        Ok(Found {
            id: row.id,
            thread: if self.collapse {
                row.thread
            } else {
                String::new()
            },
            received_at: micros(&row.received_at),
            uid: in_mailbox.then_some(row.uid),
            keys,
        })
    }
}

/// Tri du client, ou réception décroissante.
fn email_sort(sort: Vec<Comparator>) -> Result<Vec<Sort<EmailSort>>, MethodError> {
    let sort = read_sort(sort, EmailSort::read)?;
    Ok(if sort.is_empty() {
        vec![Sort {
            key: EmailSort::ReceivedAt,
            is_ascending: false,
        }]
    } else {
        sort
    })
}

/// Résultats dans l'ordre, un seul message par fil s'il le faut.
struct Results {
    ids: Vec<Id>,
    threads: Option<HashSet<String>>,
    /// Rang de l'ancre, une fois trouvée.
    anchor: Option<u64>,
}

impl Results {
    fn new(collapse: bool) -> Self {
        Self {
            ids: Vec::new(),
            threads: collapse.then(HashSet::new),
            anchor: None,
        }
    }

    fn push(
        &mut self,
        found: Found,
        query: &QueryArguments,
        meter: &mut Meter,
    ) -> Result<(), MethodError> {
        if let Some(threads) = &mut self.threads {
            if threads.contains(&found.thread) {
                return Ok(());
            }
            meter.take((std::mem::size_of::<String>() + found.thread.len()) as u64)?;
            threads.insert(found.thread);
        }
        let id = id(found.id)?;
        if query.anchor.as_ref() == Some(&id) {
            self.anchor = Some(self.ids.len() as u64);
        }
        meter.take((std::mem::size_of::<Id>() + id.as_str().len()) as u64)?;
        self.ids.push(id);
        Ok(())
    }

    /// Vrai si la page demandée est connue sans lire la suite.
    fn is_enough(&self, query: &QueryArguments, max: u64) -> bool {
        let limit = query.limit.unwrap_or(max).min(max);
        let start = match (&query.anchor, self.anchor) {
            (Some(_), None) => return false,
            (Some(_), Some(anchor)) => anchor.saturating_add_signed(query.anchor_offset),
            (None, _) => u64::try_from(query.position).unwrap_or(u64::MAX),
        };
        self.ids.len() as u64 >= start.saturating_add(limit)
    }
}

/// Fenêtre suivante d'une lecture.
struct Windows {
    size: u64,
    max: u64,
    scanned: u64,
}

impl Windows {
    /// `wanted` : messages attendus ; `None` : tous.
    fn new(selection: &Selection, wanted: Option<u64>) -> Self {
        let reads_threads = selection.nodes.iter().any(|node| {
            matches!(
                node,
                SearchNode::ThreadSome { .. } | SearchNode::ThreadAll { .. }
            )
        });
        let max = if reads_threads {
            MAX_THREAD_WINDOW
        } else {
            MAX_WINDOW
        };
        Self {
            size: wanted.unwrap_or(max).clamp(MIN_WINDOW, max),
            max,
            scanned: 0,
        }
    }

    /// Compte une fenêtre et agrandit la suivante ; faux au-delà de [`MAX_SCANNED`].
    fn advance(&mut self) -> bool {
        self.scanned += self.size;
        self.size = (self.size * 4).min(self.max);
        self.scanned <= MAX_SCANNED
    }
}

impl MailScope {
    fn read_email_query(
        &self,
        filter: Option<Value>,
        sort: Vec<Comparator>,
        collapse: bool,
        query: QueryArguments,
    ) -> Result<EmailQuery, MethodError> {
        let program = SearchProgram::parse(filter)?;
        let sort = email_sort(sort)?;
        Ok(EmailQuery {
            translated: translate(program.steps(), self.languages())?,
            can_calculate_changes: program.can_calculate_changes(&sort, collapse),
            query,
            sort,
            collapse,
        })
    }

    /// Lit une fenêtre, ou des messages nommés, et rend la place qu'elle prend : à rendre par
    /// [`Meter::give_back`] une fois la fenêtre consommée.
    pub(super) async fn email_window(
        &self,
        params: EmailQueryParams,
        meter: &mut Meter,
    ) -> Result<(EmailQueryPage, u64), MethodError> {
        let rows = match &params.messages {
            Some(messages) => messages.len() as u64,
            None => params.limit.map_or(MAX_WINDOW, count),
        };
        let row = if params.keys {
            KEYED_ROW_BYTES
        } else {
            ROW_BYTES
        };
        let bytes = rows * row;
        meter.take(bytes)?;
        let page = self.mail.store.email_query(params).await;
        page.map(|page| (page, bytes))
            .map_err(|error| match method_error(error).kind {
                // Critères lus et bornés plus haut : seule leur taille peut encore être refusée
                MethodErrorKind::InvalidArguments => MethodErrorKind::UnsupportedFilter.into(),
                kind => kind.into(),
            })
    }

    /// Lit les messages de `selection`, du plus récent au plus ancien, jusqu'à ce que `keep` rende
    /// faux. Rend l'état du compte avant la lecture.
    pub(super) async fn scan(
        &self,
        selection: &Selection,
        query: &EmailQuery,
        wanted: Option<u64>,
        meter: &mut Meter,
        mut keep: impl FnMut(Vec<FoundEmail>, &mut Meter) -> Result<bool, MethodError> + Send,
    ) -> Result<i64, MethodError> {
        let mut windows = Windows::new(selection, wanted);
        let mut params = EmailQueryParams {
            criteria: (!selection.nodes.is_empty()).then(|| selection.nodes.clone()),
            mailbox: selection.mailbox.as_deref().map(mailbox_record),
            keys: query.needs_keys(),
            ..self.grant.query()
        };
        let mut state = None;
        loop {
            params.limit = Some(windows.size.try_into().unwrap_or(i64::MAX));
            let (mut page, bytes) = self.email_window(params.clone(), meter).await?;
            let state = *state.get_or_insert(page.state);
            let rows = matching(&mut page);
            let more = keep(rows, meter)?;
            meter.give_back(bytes);
            if !more || page.next.is_none() {
                return Ok(state);
            }
            params.after = page.next;
            if !windows.advance() {
                return Err(if selection.nodes.is_empty() && !query.is_latest_first() {
                    MethodErrorKind::UnsupportedSort.into()
                } else {
                    MethodErrorKind::UnsupportedFilter.into()
                });
            }
        }
    }

    pub(super) async fn email_state(&self) -> Result<i64, MethodError> {
        let states = self.mail.store.jmap_states(self.grant.scope()).await;
        Ok(states.map_err(method_error)?.email)
    }

    /// Nombre de résultats tiré des compteurs des dossiers, s'ils le donnent.
    async fn counted(
        &self,
        selection: &Selection,
        collapse: bool,
        meter: &mut Meter,
    ) -> Result<Option<u64>, MethodError> {
        // Un fil réparti sur deux dossiers est compté dans chacun
        if !selection.nodes.is_empty() || collapse && selection.mailbox.is_none() {
            return Ok(None);
        }
        meter.take(MAILBOXES_BYTES)?;
        let read = self.mail.store.jmap_mailboxes(self.grant.scope()).await;
        let total = read
            .map_err(method_error)?
            .mailboxes
            .into_iter()
            .map(mailbox)
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .filter(|found| {
                selection
                    .mailbox
                    .as_deref()
                    .is_none_or(|wanted| wanted == found.id.as_str())
            })
            .map(|found| {
                if collapse {
                    found.total_threads
                } else {
                    found.total_emails
                }
            })
            .sum();
        meter.give_back(MAILBOXES_BYTES);
        Ok(Some(total))
    }

    pub(super) async fn email_query(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let mut query = QueryArguments::read(&mut fields);
        let collapse = collapse_threads(&mut fields);
        fields.arguments(Some(()))?;
        let (filter, sort) = (query.filter.take(), std::mem::take(&mut query.sort));
        let query = self.read_email_query(filter, sort, collapse, query)?;
        let max = self.mail.limits.max_objects_in_get as u64;
        let mut results = Results::new(collapse);
        let start = meter.used();
        let mut total = None;
        let state = match &query.translated.selection {
            None => self.email_state().await?,
            Some(_) if !query.translated.texts.is_empty() => {
                let state = self.email_state().await?;
                let found = self.text_results(&query, meter).await?;
                self.arrange(found, start, &query, &mut results, meter)
                    .await?;
                state
            }
            Some(selection) => {
                if query.query.calculate_total {
                    total = self.counted(selection, collapse, meter).await?;
                }
                let from_end = query.query.anchor.is_none() && query.query.position < 0;
                let counts = query.query.calculate_total && total.is_none();
                if query.is_latest_first() {
                    let all = from_end || counts;
                    let limit = query.query.limit.unwrap_or(max).min(max);
                    let wanted = count(query.query.position).saturating_add(limit);
                    let wanted = (!all).then_some(wanted);
                    self.scan(selection, &query, wanted, meter, |rows, meter| {
                        for row in rows {
                            results.push(query.found(row, false)?, &query.query, meter)?;
                        }
                        Ok(all || !results.is_enough(&query.query, max))
                    })
                    .await?
                } else {
                    let in_mailbox = selection.mailbox.is_some();
                    let mut found = Vec::new();
                    let state = self
                        .scan(selection, &query, None, meter, |rows, meter| {
                            for row in rows {
                                let row = query.found(row, in_mailbox)?;
                                meter.take(row.bytes())?;
                                found.push(row);
                            }
                            Ok(true)
                        })
                        .await?;
                    self.arrange(found, start, &query, &mut results, meter)
                        .await?;
                    state
                }
            }
        };
        let page = query.query.page(&results.ids, max)?;
        json_of(&QueryResponse {
            account_id: self.id.clone(),
            query_state: state::write(SyncPoint::at(state)),
            can_calculate_changes: query.can_calculate_changes,
            position: page.position,
            ids: page.ids,
            total: query
                .query
                .calculate_total
                .then(|| total.unwrap_or(results.ids.len() as u64)),
            limit: page.limit,
        })
    }

    /// Trie des messages, dont la place est prise au-delà de `start`, puis en garde un par fil s'il
    /// le faut.
    async fn arrange(
        &self,
        mut found: Vec<Found>,
        start: u64,
        query: &EmailQuery,
        results: &mut Results,
        meter: &mut Meter,
    ) -> Result<(), MethodError> {
        let sort = query.sort.clone();
        let bytes = meter.used().saturating_sub(start);
        let work = move || {
            found.sort_by(|one, other| compare(one, other, &sort));
            found
        };
        let found = meter.blocking(start, work).await?;
        // Les messages reviennent avec leur place
        meter.take(bytes)?;
        for row in found {
            results.push(row, &query.query, meter)?;
        }
        meter.give_back(bytes);
        Ok(())
    }

    pub(super) async fn email_query_changes(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let mut query = QueryChangesArguments::read(&mut fields)?;
        let collapse = collapse_threads(&mut fields);
        fields.arguments(Some(()))?;
        let (filter, sort) = (query.filter.take(), std::mem::take(&mut query.sort));
        let list = self.read_email_query(filter, sort, collapse, QueryArguments::default())?;
        if !list.can_calculate_changes {
            return Err(cannot_calculate());
        }
        let since = state::read(&query.since_query_state)
            .filter(|point| point.state == point.base)
            .ok_or_else(cannot_calculate)?
            .state;
        let max = query
            .max_changes
            .map(|max| i64::try_from(max).unwrap_or(i64::MAX));
        // `run` rend cette place à la fin de l'appel
        meter.take(CHANGES_BYTES)?;
        let changes = match &list.translated.selection {
            Some(selection) if selection.nodes.is_empty() => {
                self.plain_changes(selection, since, max).await?
            }
            _ => {
                let total = query.calculate_total;
                // Une écriture pendant la lecture fausse les rangs : une seule reprise
                match self.filtered_changes(&list, since, total, meter).await? {
                    Some(changes) => changes,
                    None => self
                        .filtered_changes(&list, since, total, meter)
                        .await?
                        .ok_or_else(cannot_calculate)?,
                }
            }
        };
        if max.is_some_and(|max| count(max) < (changes.removed.len() + changes.added.len()) as u64)
        {
            return Err(MethodErrorKind::TooManyChanges.into());
        }
        let total = count(changes.total);
        let is_ascending = !list.is_latest_first();
        let mut added = changes
            .added
            .into_iter()
            .map(|added| {
                let rank = count(added.rank);
                Ok(AddedItem {
                    id: id(added.id)?,
                    index: if is_ascending {
                        total.saturating_sub(rank + 1)
                    } else {
                        rank
                    },
                })
            })
            .collect::<Result<Vec<_>, MethodError>>()?;
        if is_ascending {
            added.reverse();
        }
        json_of(&QueryChangesResponse {
            account_id: self.id.clone(),
            old_query_state: query.since_query_state,
            new_query_state: state::write(SyncPoint::at(changes.state)),
            total: query.calculate_total.then_some(total),
            removed: ids(changes.removed)?,
            added,
        })
    }

    /// Changements d'un dossier entier, ou du compte : la base les compte sans lire la liste.
    async fn plain_changes(
        &self,
        selection: &Selection,
        since: i64,
        max_changes: Option<i64>,
    ) -> Result<EmailQueryChanges, MethodError> {
        let params = EmailQueryChangesParams {
            account: self.grant.scope().account,
            since,
            mailbox: selection.mailbox.as_deref().map(mailbox_record),
            max_changes,
        };
        let read = self.mail.store.email_query_changes(params).await;
        read.map_err(method_error)
    }

    /// Changements d'une liste filtrée : tout message touché depuis `since` en est retiré, puis
    /// remis à son rang s'il y est encore. `None` : le compte a changé pendant la lecture.
    async fn filtered_changes(
        &self,
        list: &EmailQuery,
        since: i64,
        counts: bool,
        meter: &mut Meter,
    ) -> Result<Option<EmailQueryChanges>, MethodError> {
        let store = &self.mail.store;
        let params = self.grant.changes(SyncPoint::at(since), Some(MAX_TOUCHED));
        let touched = store.email_changes(params).await.map_err(method_error)?;
        if touched.more {
            return Err(cannot_calculate());
        }
        let mut changes = EmailQueryChanges {
            added: Vec::new(),
            total: 0,
            state: touched.state,
            removed: touched.destroyed,
        };
        let present = [touched.created, touched.updated].concat();
        // Le plus ancien message touché arrête la lecture ; compter la veut entière
        let mut oldest = None;
        for ids in present.chunks(MAX_EMAILS) {
            let params = EmailGetParams {
                account: self.grant.scope().account,
                ids: Some(ids.to_vec()),
                parts: Vec::new(),
            };
            let read = store.email_get(params).await.map_err(method_error)?;
            let first = read.emails.iter().map(|row| micros(&row.received_at)).min();
            oldest = oldest.into_iter().chain(first).min();
        }
        let whole = counts || !list.is_latest_first() && oldest.is_some();
        if let Some(selection) = &list.translated.selection {
            if whole || oldest.is_some() {
                let wanted = (!whole).then_some(MIN_WINDOW);
                let touched: HashSet<&str> = present.iter().map(String::as_str).collect();
                let scanned = self.scan(selection, list, wanted, meter, |rows, _| {
                    let passed = rows.last().is_some_and(|row| {
                        oldest.is_some_and(|oldest| micros(&row.received_at) < oldest)
                    });
                    for row in rows {
                        if touched.contains(row.id.as_str()) {
                            changes.added.push(RankedEmail {
                                id: row.id,
                                rank: changes.total,
                            });
                        }
                        changes.total += 1;
                    }
                    Ok(whole || !passed)
                });
                scanned.await.map_err(|error| match error.kind {
                    MethodErrorKind::UnsupportedFilter | MethodErrorKind::UnsupportedSort => {
                        cannot_calculate()
                    }
                    _ => error,
                })?;
            }
        }
        changes.removed.extend(present);
        Ok((self.email_state().await? == changes.state).then_some(changes))
    }

    pub(super) async fn mailbox_query(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let mut query = QueryArguments::read(&mut fields);
        let tree = MailboxTree::read(&mut fields);
        fields.arguments(Some(()))?;
        let filter = mailbox_filter(query.filter.take())?;
        let sort = read_sort(std::mem::take(&mut query.sort), MailboxSort::read)?;
        meter.take(MAILBOXES_BYTES)?;
        let read = self.mail.store.jmap_mailboxes(self.grant.scope()).await;
        let read = read.map_err(method_error)?;
        let boxes = read
            .mailboxes
            .into_iter()
            .map(mailbox)
            .collect::<Result<Vec<_>, _>>()?;
        let ids = select_mailboxes(&boxes, filter.as_ref(), &sort, tree);
        let max = self.mail.limits.max_objects_in_get as u64;
        let page = query.page(&ids, max)?;
        json_of(&QueryResponse {
            account_id: self.id.clone(),
            query_state: state::write(SyncPoint::at(read.state)),
            can_calculate_changes: false,
            position: page.position,
            ids: page.ids,
            total: query.calculate_total.then_some(ids.len() as u64),
            limit: page.limit,
        })
    }

    /// `Mailbox/query` annonce `canCalculateChanges: false` : le client relance sa requête.
    pub(super) fn mailbox_query_changes(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let query = QueryChangesArguments::read(&mut fields)?;
        MailboxTree::read(&mut fields);
        let query = fields.arguments(Some(query))?;
        mailbox_filter(query.filter)?;
        read_sort(query.sort, MailboxSort::read)?;
        Err(MethodErrorKind::CannotCalculateChanges.into())
    }
}

fn cannot_calculate() -> MethodError {
    MethodErrorKind::CannotCalculateChanges.into()
}

/// Référence d'un dossier désigné par le client.
pub(super) fn mailbox_record(key: &str) -> String {
    RecordId::new("mail_mailbox", key).to_sql()
}

fn mailbox_filter(filter: Option<Value>) -> Result<Option<Filter<MailboxCondition>>, MethodError> {
    filter
        .map(|filter| {
            Filter::parse(filter, |members| {
                MailboxCondition::read(Fields::new(members))
            })
        })
        .transpose()
}

/// Dossiers qui passent le filtre, dans l'ordre demandé ; à égalité, par rang d'affichage, nom
/// puis identifiant.
fn select_mailboxes(
    boxes: &[Mailbox],
    filter: Option<&Filter<MailboxCondition>>,
    sort: &[Sort<MailboxSort>],
    tree: MailboxTree,
) -> Vec<Id> {
    let names: HashMap<&Id, String> = boxes
        .iter()
        .map(|found| (&found.id, found.name.to_lowercase()))
        .collect();
    let by = |key: MailboxSort, one: &Mailbox, other: &Mailbox| match key {
        MailboxSort::SortOrder => one.sort_order.cmp(&other.sort_order),
        MailboxSort::Name => names.get(&one.id).cmp(&names.get(&other.id)),
    };
    let mut order: Vec<&Mailbox> = boxes.iter().collect();
    order.sort_by(|one, other| {
        sort.iter()
            .map(|sort| {
                let order = by(sort.key, one, other);
                if sort.is_ascending {
                    order
                } else {
                    order.reverse()
                }
            })
            .find(|order| order.is_ne())
            .unwrap_or_else(|| {
                by(MailboxSort::SortOrder, one, other)
                    .then_with(|| by(MailboxSort::Name, one, other))
                    .then_with(|| one.id.cmp(&other.id))
            })
    });
    let passes = |found: &Mailbox| {
        filter.is_none_or(|filter| filter.matches(|condition| condition.matches(found)))
    };
    if !tree.sort && !tree.filter {
        order.retain(|found| passes(found));
        return order.into_iter().map(|found| found.id.clone()).collect();
    }
    // Parcours de l'arbre : un parent avant ses enfants, et son verdict avec lui
    let known: HashSet<&Id> = boxes.iter().map(|found| &found.id).collect();
    let mut children: HashMap<Option<&Id>, Vec<&Mailbox>> = HashMap::new();
    for found in &order {
        let parent = found.parent_id.as_ref().filter(|id| known.contains(id));
        children.entry(parent).or_default().push(found);
    }
    let mut walked = Vec::with_capacity(boxes.len());
    let roots = children.remove(&None).unwrap_or_default();
    let mut pending: Vec<(&Mailbox, bool)> =
        roots.into_iter().rev().map(|root| (root, true)).collect();
    while let Some((found, parent_kept)) = pending.pop() {
        let kept = passes(found) && (parent_kept || !tree.filter);
        if kept {
            walked.push(&found.id);
        }
        let below = children.remove(&Some(&found.id)).unwrap_or_default();
        pending.extend(below.into_iter().rev().map(|child| (child, kept)));
    }
    if tree.sort {
        return walked.into_iter().cloned().collect();
    }
    let kept: HashSet<&Id> = walked.into_iter().collect();
    order
        .into_iter()
        .filter(|found| kept.contains(&found.id))
        .map(|found| found.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use lyxal_jmap::fields::FromJson;
    use lyxal_mail_proto::jmap::mail::mailbox::MailboxRights;
    use serde_json::json;

    fn found(id: &str, received_at: i64, keys: Vec<Key>) -> Found {
        Found {
            id: id.into(),
            thread: String::new(),
            received_at,
            uid: None,
            keys,
        }
    }

    fn sorted(mut rows: Vec<Found>, sort: &[(EmailSort, bool)]) -> String {
        let sort: Vec<_> = sort
            .iter()
            .map(|(key, is_ascending)| Sort {
                key: key.clone(),
                is_ascending: *is_ascending,
            })
            .collect();
        rows.sort_by(|one, other| compare(one, other, &sort));
        rows.into_iter().map(|row| row.id).collect()
    }

    #[test]
    fn ties_follow_the_order_of_the_view() {
        let rows = || {
            vec![
                found("a", 5, vec![Key::Number(1)]),
                found("b", 5, vec![Key::Number(1)]),
                found("c", 9, vec![Key::Number(1)]),
                found("d", 1, vec![Key::Number(0)]),
            ]
        };
        assert_eq!(sorted(rows(), &[(EmailSort::ReceivedAt, false)]), "cabd");
        assert_eq!(sorted(rows(), &[(EmailSort::ReceivedAt, true)]), "dbac");
        assert_eq!(sorted(rows(), &[(EmailSort::Size, true)]), "dcab");
        assert_eq!(sorted(rows(), &[(EmailSort::Size, false)]), "cabd");
        // Dans un dossier, l'UID le plus grand d'abord
        let mut rows = rows();
        for (row, uid) in rows.iter_mut().zip(["f_3", "f_7", "f_1", "f_2"]) {
            row.uid = Some(uid.into());
        }
        assert_eq!(sorted(rows, &[(EmailSort::ReceivedAt, false)]), "cbad");
    }

    #[test]
    fn windows_grow_and_stop() {
        let selection = Selection::default();
        let mut windows = Windows::new(&selection, Some(10));
        assert_eq!(windows.size, MIN_WINDOW);
        assert!(windows.advance());
        assert_eq!(windows.size, 200);
        let mut windows = Windows::new(&selection, None);
        assert_eq!(windows.size, MAX_WINDOW);
        assert_eq!((0..100).take_while(|_| windows.advance()).count(), 40);
        let threads = Selection {
            nodes: vec![SearchNode::ThreadSome {
                value: "$seen".into(),
            }],
            ..Selection::default()
        };
        assert_eq!(Windows::new(&threads, None).size, MAX_THREAD_WINDOW);
    }

    fn folder(id: &str, parent: Option<&str>, name: &str, sort_order: u64) -> Mailbox {
        Mailbox {
            id: Id::new(id).unwrap(),
            name: name.into(),
            parent_id: parent.and_then(Id::new),
            role: None,
            sort_order,
            total_emails: 0,
            unread_emails: 0,
            total_threads: 0,
            unread_threads: 0,
            my_rights: MailboxRights {
                may_read_items: true,
                may_add_items: false,
                may_remove_items: false,
                may_set_seen: false,
                may_set_keywords: false,
                may_create_child: false,
                may_rename: false,
                may_delete: false,
                may_submit: false,
            },
            is_subscribed: true,
        }
    }

    #[test]
    fn mailboxes_are_filtered_and_ordered_as_a_tree() {
        let boxes = [
            folder("z", None, "zèbre", 1),
            folder("a", None, "Alpha", 2),
            folder("a1", Some("a"), "Zoo", 0),
            folder("a2", Some("a"), "alpha 2", 0),
            folder("a21", Some("a2"), "Fin", 0),
            // Parent inconnu : une racine
            folder("o", Some("perdu"), "orphelin", 9),
        ];
        let select = |filter: Value, sort: Value, sort_tree, filter_tree| {
            let filter = mailbox_filter(Some(filter)).unwrap();
            let sort = Vec::<Comparator>::from_json(sort).unwrap();
            let sort = read_sort(sort, MailboxSort::read).unwrap();
            let tree = MailboxTree {
                sort: sort_tree,
                filter: filter_tree,
            };
            select_mailboxes(&boxes, filter.as_ref(), &sort, tree)
                .into_iter()
                .map(Id::into_string)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let by_name = json!([{"property": "name"}]);
        let named = |name: &str| json!({ "name": name });
        assert_eq!(
            select(json!({}), json!([]), false, false),
            "a2 a21 a1 z a o"
        );
        assert_eq!(
            select(json!({}), by_name.clone(), false, false),
            "a a2 a21 o a1 z"
        );
        assert_eq!(
            select(json!({}), by_name.clone(), true, false),
            "a a2 a21 a1 o z"
        );
        let down = json!([{"property": "name", "isAscending": false}]);
        assert_eq!(select(json!({}), down, true, false), "z o a a1 a2 a21");
        assert_eq!(
            select(named("alpha"), by_name.clone(), false, false),
            "a a2"
        );
        // « Fin » convient, pas ses ancêtres
        assert_eq!(select(named("fin"), by_name.clone(), false, false), "a21");
        assert_eq!(select(named("fin"), by_name.clone(), false, true), "");
        assert_eq!(select(named("alpha"), by_name, true, true), "a a2");
        assert!(mailbox_filter(Some(json!({"inconnu": 1}))).is_err());
    }
}
