// SPDX-License-Identifier: AGPL-3.0-only

//! `Email/set` (RFC 8621 §4.6) : créations, puis modifications, puis suppressions. Les
//! modifications identiques et les suppressions sont réunies par lots, chacun tout ou rien ; un lot
//! refusé est refait message par message.

use std::collections::{HashMap, HashSet};

use lyxal_jmap::error::{MethodError, SetError};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::method::{SetArguments, SetResponse};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::types::{Id, IdRef};
use lyxal_mail_proto::imap::Flag;
use lyxal_mail_proto::jmap::mail::email::{keyword_of, EmailUpdate, SetChange};
use lyxal_surreal::ToSql;
use serde_json::Value;

use super::email::{is_unchanged, BATCH};
use super::query::mailbox_record;
use super::set::{self, Failure, Writer, Written};
use super::{json_of, key, unreadable, MailScope};
use crate::models::{EmailDestroyParams, EmailRow, EmailUpdateParams};
use lyxal_jmap::service::Call;

/// Changement à appliquer, le même pour plusieurs messages.
#[derive(Default, PartialEq, Eq, Hash)]
struct Change {
    /// Clé du dossier d'arrivée.
    mailbox: Option<Id>,
    add: Vec<String>,
    remove: Vec<String>,
    replace: Option<Vec<String>>,
}

/// Mots-clés écrits par la base, dans un ordre fixe.
fn names(flags: &[Flag]) -> Vec<String> {
    let mut names: Vec<String> = flags.iter().filter_map(keyword_of).collect();
    names.sort_unstable();
    names
}

/// Message désigné par le client : sa référence, et son identifiant.
type Target = (String, Id);

impl MailScope {
    pub(super) async fn email_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let set = SetArguments::read(&mut fields, &self.mail.limits)?;
        let set = fields.arguments(Some(set))?;
        let expected = set.if_in_state.as_deref();
        let mut writer = Writer::open(self, Written::Email, expected).await?;
        let mut response = SetResponse::default();
        let mailboxes = if set.create.is_empty() {
            HashSet::new()
        } else {
            self.mailbox_ids(call.meter).await?
        };
        for (creation, fields) in set.create {
            let made = if writer.is_late() {
                Err(SetError::try_later().into())
            } else {
                self.email_create(fields, &mailboxes, &mut writer, call)
                    .await
            };
            match made {
                Ok(email) => {
                    call.created.insert(creation.clone(), email.id.clone());
                    response.created.insert(creation, json_of(&email)?);
                }
                Err(failure) => {
                    response.not_created.insert(creation, failure.object()?);
                }
            }
        }
        for reference in set.will_destroy {
            let refused = SetError::new(SetError::WILL_DESTROY);
            response.not_updated.insert(reference.to_string(), refused);
        }
        self.update_emails(set.update, &mut response, &mut writer, call)
            .await?;
        self.destroy_emails(set.destroy, &mut response, &mut writer, call)
            .await?;
        writer.finish(&mut response).await?;
        response.into_value()
    }

    /// `Email/set` implicite qui suit une autre méthode (copie, envoi) : son échec est le sien, pas
    /// celui de cette méthode. Un message modifié et détruit n'est que détruit.
    pub(super) async fn implicit_email_set(
        &self,
        mut update: Vec<(IdRef, Result<PatchObject, SetError>)>,
        destroy: Vec<IdRef>,
        if_in_state: Option<&str>,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let wrote = std::mem::replace(&mut call.wrote, false);
        let work = async {
            let mut writer = Writer::open(self, Written::Email, if_in_state).await?;
            let mut response = SetResponse::default();
            update.retain(|(id, _)| {
                let doomed = destroy.contains(id);
                if doomed {
                    let refused = SetError::new(SetError::WILL_DESTROY);
                    response.not_updated.insert(id.to_string(), refused);
                }
                !doomed
            });
            self.update_emails(update, &mut response, &mut writer, call)
                .await?;
            self.destroy_emails(destroy, &mut response, &mut writer, call)
                .await?;
            writer.finish(&mut response).await?;
            response.into_value()
        };
        let result = work.await;
        let result = result.map_err(|error| call.failure(error));
        call.wrote |= wrote;
        result
    }

    async fn update_emails(
        &self,
        updates: Vec<(IdRef, Result<PatchObject, SetError>)>,
        response: &mut SetResponse,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(), MethodError> {
        let mut seen = HashSet::new();
        let mut asked = Vec::with_capacity(updates.len());
        for (reference, patch) in updates {
            let name = reference.to_string();
            let read = patch.and_then(|patch| EmailUpdate::read(&patch));
            let ready = match (call.created.resolve(&reference), read) {
                (None, _) => Err(SetError::new(SetError::NOT_FOUND)),
                (_, Err(error)) => Err(error),
                // Le même message, par son identifiant et par celui de sa création
                (Some(id), _) if !seen.insert(id.clone()) => {
                    Err(SetError::new(SetError::INVALID_PATCH)
                        .describe("This object is already updated by this call."))
                }
                (Some(id), Ok(update)) => Ok((id, update)),
            };
            match ready {
                Ok((id, update)) => asked.push(((name, id), update)),
                Err(error) => {
                    response.not_updated.insert(name, error);
                }
            }
        }
        let mut groups: HashMap<Change, Vec<Target>> = HashMap::new();
        for batch in asked.chunks(BATCH) {
            let ids = batch.iter().map(|((_, id), _)| id.as_str().to_owned());
            let start = call.meter.used();
            let read = self.email_rows(ids.collect(), &[], call.meter).await?;
            let rows: HashMap<&str, &EmailRow> = read
                .iter()
                .map(|row| (row.email_id.as_str(), row))
                .collect();
            for ((name, id), update) in batch {
                let change = match rows.get(id.as_str()) {
                    Some(row) => change_of(row, update, call)?,
                    None => Err(SetError::new(SetError::NOT_FOUND)),
                };
                match change {
                    Ok(change) if change == Change::default() => {
                        response.updated.insert(id.clone(), Value::Null);
                    }
                    Ok(change) => {
                        let group = groups.entry(change).or_default();
                        group.push((name.clone(), id.clone()));
                    }
                    Err(error) => {
                        response.not_updated.insert(name.clone(), error);
                    }
                }
            }
            drop(read);
            call.meter.release_to(start);
        }
        let account = self.grant.account().to_sql();
        for (change, targets) in groups {
            let keywords = |names: &Vec<String>| (!names.is_empty()).then(|| names.clone());
            let mut params = EmailUpdateParams {
                account: account.clone(),
                mailbox: change.mailbox.map(|key| mailbox_record(key.as_str())),
                add: keywords(&change.add),
                remove: keywords(&change.remove),
                replace: change.replace,
                ..EmailUpdateParams::default()
            };
            let mut pending = batches(targets);
            while let Some(batch) = pending.pop() {
                if writer.is_late() {
                    refuse(&mut response.not_updated, batch, &SetError::try_later());
                    continue;
                }
                params.if_state = writer.if_state();
                params.emails = keys(&batch);
                let store = &self.mail.store;
                match set::write(call, || store.email_update(params.clone())).await {
                    Ok(done) => {
                        writer.note(done.old_state, done.new_state);
                        for (name, id) in batch {
                            if done.missing.iter().any(|missing| missing == id.as_str()) {
                                let unknown = SetError::new(SetError::NOT_FOUND);
                                response.not_updated.insert(name, unknown);
                            } else {
                                response.updated.insert(id, Value::Null);
                            }
                        }
                    }
                    Err(failure) => {
                        retry_or_refuse(failure, batch, &mut pending, &mut response.not_updated)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Efface des messages.
    async fn destroy_emails(
        &self,
        destroy: Vec<IdRef>,
        response: &mut SetResponse,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(), MethodError> {
        let mut seen = HashSet::new();
        let mut targets = Vec::with_capacity(destroy.len());
        for reference in destroy {
            match call.created.resolve(&reference) {
                Some(id) if seen.insert(id.clone()) => targets.push((reference.to_string(), id)),
                Some(_) => {}
                None => {
                    let unknown = SetError::new(SetError::NOT_FOUND);
                    response
                        .not_destroyed
                        .insert(reference.to_string(), unknown);
                }
            }
        }
        let mut pending = batches(targets);
        while let Some(batch) = pending.pop() {
            if writer.is_late() {
                refuse(&mut response.not_destroyed, batch, &SetError::try_later());
                continue;
            }
            let params = EmailDestroyParams {
                account: self.grant.account().to_sql(),
                if_state: writer.if_state(),
                emails: keys(&batch),
            };
            let store = &self.mail.store;
            match set::write(call, || store.email_destroy(params.clone())).await {
                Ok(done) => {
                    writer.note(done.old_state, done.new_state);
                    for (name, id) in batch {
                        if done.missing.iter().any(|missing| missing == id.as_str()) {
                            let unknown = SetError::new(SetError::NOT_FOUND);
                            response.not_destroyed.insert(name, unknown);
                        } else {
                            response.destroyed.push(id);
                        }
                    }
                }
                Err(failure) => {
                    retry_or_refuse(failure, batch, &mut pending, &mut response.not_destroyed)?;
                }
            }
        }
        Ok(())
    }
}

/// Changement que demande une modification, d'après l'état du message.
fn change_of(
    row: &EmailRow,
    update: &EmailUpdate,
    call: &Call<'_>,
) -> Result<Result<Change, SetError>, MethodError> {
    if !is_unchanged(row, &update.unchanged) {
        let sent = update.unchanged.iter().map(|(property, _)| property.name());
        return Ok(Err(SetError::invalid_properties(sent)));
    }
    let current = key(&row.mailbox).ok_or_else(|| unreadable("clé d'un dossier"))?;
    let mailbox = match update.mailbox(&current, call.created) {
        Ok(mailbox) => mailbox,
        Err(error) => return Ok(Err(error)),
    };
    let mut change = Change {
        mailbox: (mailbox != current).then_some(mailbox),
        ..Change::default()
    };
    match &update.keywords {
        Some(SetChange::Replace(flags)) => change.replace = Some(names(flags)),
        Some(SetChange::Patch { add, remove }) => {
            change.add = names(add);
            change.remove = names(remove);
        }
        None => {}
    }
    Ok(Ok(change))
}

/// Lots de [`BATCH`] messages au plus, à prendre par la fin.
fn batches(targets: Vec<Target>) -> Vec<Vec<Target>> {
    let mut batches: Vec<Vec<Target>> = targets.chunks(BATCH).map(<[_]>::to_vec).collect();
    batches.reverse();
    batches
}

fn keys(batch: &[Target]) -> Vec<String> {
    batch.iter().map(|(_, id)| id.as_str().to_owned()).collect()
}

type Refused = std::collections::BTreeMap<String, SetError>;

fn refuse(refused: &mut Refused, batch: Vec<Target>, error: &SetError) {
    refused.extend(batch.into_iter().map(|(name, _)| (name, error.clone())));
}

/// Lot refusé : chacun de ses messages est refait seul, et reçoit sa propre réponse.
fn retry_or_refuse(
    failure: Failure,
    batch: Vec<Target>,
    pending: &mut Vec<Vec<Target>>,
    refused: &mut Refused,
) -> Result<(), MethodError> {
    let error = failure.object()?;
    if batch.len() == 1 {
        refuse(refused, batch, &error);
    } else {
        pending.extend(batch.into_iter().map(|target| vec![target]));
    }
    Ok(())
}
