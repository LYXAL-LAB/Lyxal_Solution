// SPDX-License-Identifier: AGPL-3.0-only

//! `Mailbox/get`, `Thread/get`, les trois `/changes` du courrier et les méthodes de `Quota`.

use std::collections::HashSet;

use lyxal_jmap::error::{MethodError, MethodErrorKind};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::filter::Filter;
use lyxal_jmap::method::{
    project, read_sort, select_properties, ChangesArguments, ChangesResponse, GetArguments,
    GetResponse, QueryArguments, QueryChangesArguments, QueryResponse, UpdatedProperties,
};
use lyxal_jmap::types::Id;
use lyxal_mail_proto::jmap::mail::mailbox::{Mailbox, MailboxRights};
use lyxal_mail_proto::jmap::mail::quota::{
    Quota, QuotaCondition, QuotaScope, QuotaSort, ResourceType,
};
use lyxal_mail_proto::jmap::mail::thread::Thread;
use serde_json::Value;

use super::state::{self, QuotaState};
use super::{compute, id, json_of, key, method_error, unreadable, MailScope};
use crate::error::MailError;
use crate::models::{
    AccountGetParams, JmapChanges, JmapMailbox, JmapMailboxesParams, SyncPoint, ThreadGetParams,
};
use lyxal_jmap::service::Meter;

/// Changements rendus quand le client n'en borne pas le nombre : ce qu'un `/get` peut relire.
const DEFAULT_CHANGES: i64 = 500;
/// Changements au plus : borne de `fn::mail_email_changes` et des deux autres.
const MAX_CHANGES: i64 = 5_000;
/// Messages de fils lus sans en connaître d'abord le nombre.
const FIRST_THREAD_EMAILS: i64 = 2_000;
/// Place d'un identifiant : dans la réponse de la base, puis en JSON.
const ID_BYTES: u64 = 512;
/// Dossiers lus sans en connaître d'abord le nombre, et place d'un dossier (nom de 255 octets au
/// plus) : réponse de la base, objet, puis JSON s'il est choisi.
const FIRST_MAILBOXES: i64 = 100;
const MAILBOX_BYTES: u64 = 2 * 1024;
const MAILBOX_JSON_BYTES: u64 = 4 * 1024;
/// Identifiant du seul quota : volume des messages.
const STORAGE_QUOTA: &str = "storage";

/// Type synchronisé par numéros de modification.
#[derive(Clone, Copy)]
pub(super) enum Synced {
    Mailbox,
    Thread,
    Email,
    Identity,
    Submission,
}

/// Compteur de la base, jamais négatif.
pub(super) fn count(value: i64) -> u64 {
    u64::try_from(value).unwrap_or_default()
}

/// Dossier tel que JMAP le montre à son titulaire.
pub(super) fn mailbox(row: JmapMailbox) -> Result<Mailbox, MethodError> {
    // Un dossier à rôle garde son nom, sa place et son existence
    let ordinary = row.role.is_none();
    let id = |record| key(record).ok_or_else(|| unreadable("clé d'un dossier"));
    Ok(Mailbox {
        id: id(&row.id)?,
        name: row.name,
        parent_id: row.parent.as_ref().map(id).transpose()?,
        role: row.role,
        sort_order: count(row.sort_order),
        total_emails: count(row.visible_total),
        unread_emails: count(row.unread),
        total_threads: count(row.total_threads),
        unread_threads: count(row.unread_threads),
        my_rights: MailboxRights {
            may_read_items: true,
            may_add_items: true,
            may_remove_items: true,
            may_set_seen: true,
            may_set_keywords: true,
            may_create_child: true,
            may_rename: ordinary,
            may_delete: ordinary,
            may_submit: true,
        },
        is_subscribed: row.subscribed,
    })
}

impl MailScope {
    pub(super) async fn mailbox_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &Mailbox::PROPERTIES)?;
        let (boxes, at) = self.mailboxes(meter).await?;
        let most = boxes.len().min(self.mail.limits.max_objects_in_get) as u64;
        meter.take(most * MAILBOX_JSON_BYTES)?;
        let state = state::write(SyncPoint::at(at));
        let select = self.select(get.ids, boxes, |found| &found.id, properties, state);
        compute(meter, 0, select).await
    }

    /// Dossiers du compte et leur état ; leur place reste prise.
    pub(super) async fn mailboxes(
        &self,
        meter: &mut Meter,
    ) -> Result<(Vec<Mailbox>, i64), MethodError> {
        let store = &self.mail.store;
        let mut params = JmapMailboxesParams {
            account: self.grant.scope().account,
            limit: FIRST_MAILBOXES,
        };
        meter.take(count(params.limit) * MAILBOX_BYTES)?;
        let mut read = store
            .jmap_mailboxes(params.clone())
            .await
            .map_err(method_error)?;
        if read.more {
            meter.take(count(read.total - params.limit) * MAILBOX_BYTES)?;
            params.limit = read.total;
            read = store
                .jmap_mailboxes(params.clone())
                .await
                .map_err(method_error)?;
            // Des dossiers sont apparus entre les deux lectures
            if read.more {
                return Err(MethodErrorKind::ServerUnavailable.into());
            }
        }
        meter.give_back(count(params.limit - read.total) * MAILBOX_BYTES);
        let boxes = read.mailboxes.into_iter().map(mailbox);
        Ok((boxes.collect::<Result<_, _>>()?, read.state))
    }

    /// Calcul qui choisit et rend les objets demandés parmi tous ceux du compte. Leur place est
    /// déjà prise : un objet et le JSON qui en est tiré.
    pub(super) fn select<T: serde::Serialize>(
        &self,
        ids: Option<Vec<Id>>,
        all: Vec<T>,
        id: impl Fn(&T) -> &Id,
        properties: Vec<&'static str>,
        state: String,
    ) -> impl FnOnce(&mut Meter) -> Result<Value, MethodError> {
        let most = self.mail.limits.max_objects_in_get;
        let account_id = Some(self.id.clone());
        move |_| {
            let (chosen, not_found) = match ids {
                None if all.len() > most => {
                    return Err(MethodErrorKind::RequestTooLarge.into());
                }
                None => (all, Vec::new()),
                Some(mut missing) => {
                    let asked: HashSet<Id> = missing.iter().cloned().collect();
                    let chosen: Vec<T> = all
                        .into_iter()
                        .filter(|object| asked.contains(id(object)))
                        .collect();
                    let found: HashSet<&Id> = chosen.iter().map(&id).collect();
                    missing.retain(|id| !found.contains(id));
                    (chosen, missing)
                }
            };
            GetResponse {
                account_id,
                state: Some(state),
                list: chosen
                    .iter()
                    .map(|object| project(object, &properties))
                    .collect::<Result<_, _>>()?,
                not_found,
            }
            .into_value()
        }
    }

    pub(super) async fn thread_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &Thread::PROPERTIES)?;
        // Mémoire prise avant chaque lecture ; `run` la rend à la fin de l'appel
        let mut params = ThreadGetParams {
            account: self.grant.scope().account,
            threads: get.ids.map(texts),
            max_emails: FIRST_THREAD_EMAILS,
        };
        meter.take(count(params.max_emails) * ID_BYTES)?;
        let store = &self.mail.store;
        let mut read = store
            .thread_get(params.clone())
            .await
            .map_err(method_error)?;
        if read.more && read.total > params.max_emails {
            let more = count(read.total - params.max_emails);
            meter.take(more.saturating_mul(ID_BYTES))?;
            params.max_emails = read.total;
            read = store.thread_get(params).await.map_err(method_error)?;
        }
        if read.more {
            return Err(MethodErrorKind::RequestTooLarge.into());
        }
        let threads = read.threads;
        let work = move |_: &mut Meter| {
            let threads = threads.into_iter().map(|thread| {
                let thread = Thread {
                    id: id(thread.id)?,
                    email_ids: ids(thread.emails)?,
                };
                project(&thread, &properties)
            });
            threads.collect::<Result<_, _>>()
        };
        let list = compute(meter, 0, work).await?;
        GetResponse {
            account_id: Some(self.id.clone()),
            state: Some(state::write(SyncPoint::at(read.state))),
            list,
            not_found: ids(read.missing)?,
        }
        .into_value()
    }

    pub(super) async fn changes(
        &self,
        synced: Synced,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let since =
            state::read(&arguments.since_state).ok_or(MethodErrorKind::CannotCalculateChanges)?;
        let limit = arguments
            .max_changes
            .map(|max| i64::try_from(max).map_or(MAX_CHANGES, |max| max.min(MAX_CHANGES)));
        let first = limit.unwrap_or(DEFAULT_CHANGES);
        meter.take(count(first) * ID_BYTES)?;
        let mut read = self.changes_since(synced, since, first).await;
        // Un seul changement de plus de 500 objets : rendu entier si le client ne le borne pas
        if limit.is_none()
            && matches!(&read, Err(error) if error.code() == "MAIL_CHANGES_UNAVAILABLE")
        {
            meter.take(count(MAX_CHANGES - first) * ID_BYTES)?;
            read = self.changes_since(synced, since, MAX_CHANGES).await;
        }
        let (changes, updated_properties) = read.map_err(method_error)?;
        json_of(&ChangesResponse {
            account_id: self.id.clone(),
            old_state: arguments.since_state,
            new_state: state::write(changes.next()),
            has_more_changes: changes.more,
            created: ids(changes.created)?,
            updated: ids(changes.updated)?,
            destroyed: ids(changes.destroyed)?,
            updated_properties,
        })
    }

    async fn changes_since(
        &self,
        synced: Synced,
        since: SyncPoint,
        limit: i64,
    ) -> Result<(JmapChanges, UpdatedProperties), MailError> {
        let store = &self.mail.store;
        let params = self.grant.changes(since, Some(limit));
        Ok(match synced {
            Synced::Email => (
                store.email_changes(params).await?,
                UpdatedProperties::NotApplicable,
            ),
            Synced::Thread => (
                store.thread_changes(params).await?,
                UpdatedProperties::NotApplicable,
            ),
            Synced::Identity => (
                store.identity_changes(params).await?,
                UpdatedProperties::NotApplicable,
            ),
            Synced::Submission => (
                store.jmap_submission_changes(params).await?,
                UpdatedProperties::NotApplicable,
            ),
            Synced::Mailbox => {
                let read = store.mailbox_changes(params).await?;
                let properties = if read.counters_only {
                    UpdatedProperties::Only(&Mailbox::COUNT_PROPERTIES)
                } else {
                    UpdatedProperties::Any
                };
                (read.changes, properties)
            }
        })
    }

    /// Quota du compte et son état ; aucun objet sans limite.
    async fn quota(&self) -> Result<(Vec<Quota>, QuotaState), MethodError> {
        let read = self
            .mail
            .store
            .quota_get(AccountGetParams {
                account: self.grant.scope().account,
            })
            .await
            .map_err(method_error)?;
        let state = QuotaState {
            used: read.used_bytes,
            limit: read.quota_bytes,
        };
        let quota = read
            .quota_bytes
            .map(|limit| {
                Ok::<_, MethodError>(Quota {
                    id: id(STORAGE_QUOTA.to_owned())?,
                    resource_type: ResourceType::Octets,
                    used: count(read.used_bytes),
                    hard_limit: count(limit),
                    scope: QuotaScope::Account,
                    name: "Mail".to_owned(),
                    types: vec!["Email"],
                    warn_limit: None,
                    soft_limit: None,
                    description: None,
                })
            })
            .transpose()?;
        Ok((quota.into_iter().collect(), state))
    }

    pub(super) async fn quota_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &Quota::PROPERTIES)?;
        let (quotas, state) = self.quota().await?;
        meter.take(MAILBOX_JSON_BYTES)?;
        self.select(
            get.ids,
            quotas,
            |quota| &quota.id,
            properties,
            state.write(),
        )(meter)
    }

    pub(super) async fn quota_changes(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let arguments = ChangesArguments::read(&mut fields)?;
        let arguments = fields.arguments(Some(arguments))?;
        let since = QuotaState::read(&arguments.since_state)
            .ok_or(MethodErrorKind::CannotCalculateChanges)?;
        let (_, now) = self.quota().await?;
        let mut response = ChangesResponse {
            account_id: self.id.clone(),
            old_state: arguments.since_state,
            new_state: now.write(),
            has_more_changes: false,
            created: Vec::new(),
            updated: Vec::new(),
            destroyed: Vec::new(),
            updated_properties: UpdatedProperties::Any,
        };
        let quota = id(STORAGE_QUOTA.to_owned())?;
        match (since.limit, now.limit) {
            (None, Some(_)) => response.created.push(quota),
            (Some(_), None) => response.destroyed.push(quota),
            (Some(before), Some(after)) if since != now => {
                response.updated.push(quota);
                if before == after {
                    response.updated_properties = UpdatedProperties::Only(&Quota::USAGE_PROPERTIES);
                }
            }
            _ => {}
        }
        json_of(&response)
    }

    pub(super) async fn quota_query(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let query = QueryArguments::read(&mut fields);
        let mut query = fields.arguments(Some(query))?;
        let filter = read_quota_filter(query.filter.take())?;
        // Un seul quota : tout tri servi le laisse à sa place
        read_sort(std::mem::take(&mut query.sort), QuotaSort::read)?;
        let (mut quotas, state) = self.quota().await?;
        quotas.retain(|quota| {
            filter
                .as_ref()
                .is_none_or(|filter| filter.matches(|condition| condition.matches(quota)))
        });
        let ids: Vec<Id> = quotas.into_iter().map(|quota| quota.id).collect();
        let max = self.mail.limits.max_objects_in_get as u64;
        let page = query.page(&ids, max)?;
        json_of(&QueryResponse {
            account_id: self.id.clone(),
            query_state: state.write(),
            can_calculate_changes: false,
            position: page.position,
            ids: page.ids,
            total: query.calculate_total.then_some(ids.len() as u64),
            limit: page.limit,
        })
    }

    /// `Quota/query` annonce `canCalculateChanges: false` : le client relance sa requête.
    pub(super) fn quota_query_changes(&self, mut fields: Fields) -> Result<Value, MethodError> {
        let query = QueryChangesArguments::read(&mut fields)?;
        let query = fields.arguments(Some(query))?;
        read_quota_filter(query.filter)?;
        read_sort(query.sort, QuotaSort::read)?;
        Err(MethodErrorKind::CannotCalculateChanges.into())
    }
}

fn read_quota_filter(filter: Option<Value>) -> Result<Option<Filter<QuotaCondition>>, MethodError> {
    filter
        .map(|filter| Filter::parse(filter, |members| QuotaCondition::read(Fields::new(members))))
        .transpose()
}

pub(super) fn texts(ids: Vec<Id>) -> Vec<String> {
    ids.into_iter().map(Id::into_string).collect()
}

pub(super) fn ids(texts: Vec<String>) -> Result<Vec<Id>, MethodError> {
    texts.into_iter().map(id).collect()
}
