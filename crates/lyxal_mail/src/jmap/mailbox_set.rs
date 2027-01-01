// SPDX-License-Identifier: AGPL-3.0-only

//! `Mailbox/set` (RFC 8621 §2.5). Les opérations d'un appel dépendent les unes des autres : un nom
//! peut être libéré par une autre, un parent créé par une autre. Elles sont tentées par passes,
//! jusqu'à ce qu'aucune n'avance ; deux dossiers qui échangent leurs noms sont alors modifiés
//! ensemble.

use std::collections::HashMap;

use lyxal_jmap::error::{MethodError, MethodErrorKind, SetError};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::method::{SetArguments, SetResponse};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::types::{Id, IdRef};
use lyxal_mail_proto::jmap::mail::mailbox::{
    on_destroy_remove_emails, Mailbox, MailboxCreate, MailboxUpdate,
};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use super::query::mailbox_record;
use super::set::{self, Failure, Writer, Written};
use super::{json_of, key, unreadable, MailScope};
use crate::models::{
    JmapMailboxChange, JmapMailboxCreateParams, JmapMailboxDestroyParams, JmapMailboxUpdateParams,
};
use lyxal_jmap::service::{Call, Meter};

/// Dossiers du compte.
type Tree = HashMap<Id, Mailbox>;

/// Création à faire, et son dernier refus.
struct Creation {
    id: Id,
    mailbox: MailboxCreate,
    refused: Option<SetError>,
}

/// Modification à faire, et son dernier refus.
struct Update {
    reference: IdRef,
    patch: PatchObject,
    refused: Option<SetError>,
}

/// Suppression à faire, et son dernier refus.
struct Destruction {
    reference: IdRef,
    refused: Option<SetError>,
}

/// État d'un appel entre deux passes.
struct Work<'w> {
    writer: Writer<'w>,
    response: SetResponse,
    /// Place prise avant la lecture des dossiers.
    start: u64,
    tree: Tree,
    creations: Vec<Creation>,
    updates: Vec<Update>,
    destructions: Vec<Destruction>,
    remove_messages: bool,
    /// Noms demandés : la base les nettoie, et le client doit alors apprendre le nom gardé.
    renamed: Vec<(Id, String)>,
}

fn late(refused: Option<SetError>) -> SetError {
    refused.unwrap_or_else(SetError::try_later)
}

fn not_found() -> SetError {
    SetError::new(SetError::NOT_FOUND)
}

/// Niveau d'un dossier : 0 au premier.
fn depth(tree: &Tree, id: &Id) -> usize {
    let mut depth = 0;
    let mut above = tree.get(id).and_then(|found| found.parent_id.as_ref());
    while let Some(parent) = above.filter(|_| depth < tree.len()) {
        depth += 1;
        above = tree.get(parent).and_then(|found| found.parent_id.as_ref());
    }
    depth
}

impl MailScope {
    async fn tree(&self, meter: &mut Meter) -> Result<Tree, MethodError> {
        let (boxes, _) = self.mailboxes(meter).await?;
        let boxes = boxes.into_iter().map(|found| (found.id.clone(), found));
        Ok(boxes.collect())
    }

    /// Relit les dossiers, à la place des précédents.
    async fn reread(&self, work: &mut Work<'_>, meter: &mut Meter) -> Result<(), MethodError> {
        work.tree = Tree::new();
        meter.release_to(work.start);
        work.tree = self.tree(meter).await?;
        Ok(())
    }

    pub(super) async fn mailbox_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let remove_messages = on_destroy_remove_emails(&mut fields);
        let set = SetArguments::read(&mut fields, &self.mail.limits)?;
        let set = fields.arguments(Some(set))?;
        let expected = set.if_in_state.as_deref();
        let mut work = Work {
            writer: Writer::open(self, Written::Mailbox, expected).await?,
            response: SetResponse::default(),
            start: call.meter.used(),
            tree: self.tree(call.meter).await?,
            creations: Vec::with_capacity(set.create.len()),
            updates: Vec::with_capacity(set.update.len()),
            destructions: Vec::with_capacity(set.destroy.len()),
            remove_messages,
            renamed: Vec::new(),
        };
        for (id, fields) in set.create {
            match MailboxCreate::read(fields) {
                Ok(mailbox) => work.creations.push(Creation {
                    id,
                    mailbox,
                    refused: None,
                }),
                Err(error) => {
                    work.response.not_created.insert(id, error);
                }
            }
        }
        for reference in set.will_destroy {
            let refused = SetError::new(SetError::WILL_DESTROY);
            let name = reference.to_string();
            work.response.not_updated.insert(name, refused);
        }
        for (reference, patch) in set.update {
            match patch {
                Ok(patch) => work.updates.push(Update {
                    reference,
                    patch,
                    refused: None,
                }),
                Err(error) => {
                    let name = reference.to_string();
                    work.response.not_updated.insert(name, error);
                }
            }
        }
        let destroy = set.destroy.into_iter();
        work.destructions = destroy
            .map(|reference| Destruction {
                reference,
                refused: None,
            })
            .collect();

        loop {
            let created = self.create_pass(&mut work, call).await?;
            if created {
                self.reread(&mut work, call.meter).await?;
            }
            let updated = self.update_pass(&mut work, call).await?;
            if updated {
                self.reread(&mut work, call.meter).await?;
            }
            let destroyed = self.destroy_pass(&mut work, call).await?;
            let left = work.creations.len() + work.updates.len() + work.destructions.len();
            if left == 0 || work.writer.is_late() {
                break;
            }
            if created || updated || destroyed {
                continue;
            }
            if !self.update_together(&mut work, call).await? {
                break;
            }
            self.reread(&mut work, call.meter).await?;
        }
        self.mailbox_set_response(work, call.meter).await
    }

    async fn mailbox_set_response(
        &self,
        mut work: Work<'_>,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        if !work.response.created.is_empty() || !work.renamed.is_empty() {
            self.reread(&mut work, meter).await?;
        }
        let tree = work.tree;
        let mut response = work.response;
        for left in work.creations {
            response.not_created.insert(left.id, late(left.refused));
        }
        for left in work.updates {
            let name = left.reference.to_string();
            response.not_updated.insert(name, late(left.refused));
        }
        for left in work.destructions {
            let name = left.reference.to_string();
            response.not_destroyed.insert(name, late(left.refused));
        }
        if !response.created.is_empty() || !work.renamed.is_empty() {
            for made in response.created.values_mut() {
                let id = made.get("id").and_then(Value::as_str).and_then(Id::new);
                if let Some(found) = id.and_then(|id| tree.get(&id)) {
                    *made = json_of(found)?;
                    meter.hold(made)?;
                }
            }
            for (id, name) in work.renamed {
                if let Some(kept) = tree.get(&id).filter(|found| found.name != name) {
                    let changed = json!({ "name": kept.name });
                    response.updated.insert(id, changed);
                }
            }
        }
        work.writer.finish(&mut response).await?;
        response.into_value()
    }

    /// Tente chaque création une fois ; vrai si une a réussi.
    async fn create_pass(
        &self,
        work: &mut Work<'_>,
        call: &mut Call<'_>,
    ) -> Result<bool, MethodError> {
        let mut progress = false;
        // Une création peut attendre celle de son parent, plus loin dans la liste
        let mut advanced = true;
        while advanced {
            advanced = false;
            for mut creation in std::mem::take(&mut work.creations) {
                if work.writer.is_late() {
                    work.creations.push(creation);
                    continue;
                }
                let parent = match &creation.mailbox.parent_id {
                    None => None,
                    Some(reference) => match call.created.resolve(reference) {
                        Some(id) => Some(mailbox_record(id.as_str())),
                        None => {
                            // Reste en attente : refusée si son parent ne vient jamais
                            creation.refused = Some(SetError::invalid_properties(["parentId"]));
                            work.creations.push(creation);
                            continue;
                        }
                    },
                };
                let asked = &creation.mailbox;
                let params = JmapMailboxCreateParams {
                    account: self.grant.account().to_sql(),
                    if_state: work.writer.if_state(),
                    name: asked.name.clone(),
                    parent,
                    role: asked.role.clone(),
                    sort_order: i64::try_from(asked.sort_order).unwrap_or(i64::MAX),
                    subscribed: asked.is_subscribed,
                };
                let store = &self.mail.store;
                match set::write(call, || store.jmap_mailbox_create(params.clone())).await {
                    Ok(made) => {
                        work.writer.note(made.old_state, made.new_state);
                        let id =
                            key(&made.mailbox).ok_or_else(|| unreadable("clé d'un dossier"))?;
                        let created = json!({ "id": id.as_str() });
                        call.created.insert(creation.id.clone(), id);
                        work.response.created.insert(creation.id, created);
                        (progress, advanced) = (true, true);
                    }
                    Err(Failure::Conflict(error)) => {
                        creation.refused = Some(error);
                        work.creations.push(creation);
                    }
                    Err(Failure::NoMailbox) => {
                        let error = SetError::invalid_properties(["parentId"]);
                        work.response.not_created.insert(creation.id, error);
                    }
                    Err(failure) => {
                        let error = failure.object()?;
                        work.response.not_created.insert(creation.id, error);
                    }
                }
            }
        }
        Ok(progress)
    }

    /// Changement que demande une modification ; `None` s'il n'y a rien à écrire.
    fn mailbox_change(
        update: &Update,
        tree: &Tree,
        call: &Call<'_>,
    ) -> Result<(Id, Option<JmapMailboxChange>), Failure> {
        let id = call.created.resolve(&update.reference);
        // Une création de cet appel peut encore venir
        let waits = |reference: &IdRef| matches!(reference, IdRef::Created(_));
        let Some(id) = id else {
            return Err(if waits(&update.reference) {
                Failure::Conflict(not_found())
            } else {
                not_found().into()
            });
        };
        let current = tree.get(&id).ok_or_else(not_found)?;
        let Value::Object(current) = json_of(current)? else {
            return Err(unreadable("dossier").into());
        };
        let changed = update.patch.changes(&current, &Mailbox::FIXED)?;
        let empty = changed.is_empty();
        let asked = MailboxUpdate::read(Fields::new(changed))?;
        if empty {
            return Ok((id, None));
        }
        let mut change = JmapMailboxChange {
            mailbox: mailbox_record(id.as_str()),
            name: asked.name,
            sort_order: asked
                .sort_order
                .map(|rank| i64::try_from(rank).unwrap_or(i64::MAX)),
            subscribed: asked.is_subscribed,
            ..JmapMailboxChange::default()
        };
        match asked.parent_id {
            Some(Some(reference)) => {
                let parent = call.created.resolve(&reference);
                let unknown = SetError::invalid_properties(["parentId"]);
                let Some(parent) = parent.filter(|parent| tree.contains_key(parent)) else {
                    return Err(if waits(&reference) {
                        Failure::Conflict(unknown)
                    } else {
                        unknown.into()
                    });
                };
                change.parent = Some(mailbox_record(parent.as_str()));
            }
            Some(None) => change.clear.push("parent".to_owned()),
            None => {}
        }
        match asked.role {
            Some(Some(role)) => change.role = Some(role),
            Some(None) => change.clear.push("role".to_owned()),
            None => {}
        }
        Ok((id, Some(change)))
    }

    /// Tente chaque modification une fois ; vrai si une a réussi.
    async fn update_pass(
        &self,
        work: &mut Work<'_>,
        call: &mut Call<'_>,
    ) -> Result<bool, MethodError> {
        let mut progress = false;
        for mut update in std::mem::take(&mut work.updates) {
            if work.writer.is_late() {
                work.updates.push(update);
                continue;
            }
            let done = match Self::mailbox_change(&update, &work.tree, call) {
                Ok((id, None)) => Ok((id, None)),
                Ok((id, Some(change))) => {
                    let name = change.name.clone();
                    let written = self.write_mailboxes(vec![change], &mut work.writer, call);
                    written.await.map(|()| {
                        progress = true;
                        (id, name)
                    })
                }
                Err(failure) => Err(failure),
            };
            match done {
                Ok((id, name)) => {
                    work.renamed.extend(name.map(|name| (id.clone(), name)));
                    work.response.updated.insert(id, Value::Null);
                }
                Err(Failure::Conflict(error)) => {
                    update.refused = Some(error);
                    work.updates.push(update);
                }
                Err(failure) => {
                    let name = update.reference.to_string();
                    work.response.not_updated.insert(name, failure.object()?);
                }
            }
        }
        Ok(progress)
    }

    /// Modifie ensemble les dossiers dont les changements se gênent ; vrai si c'est fait.
    async fn update_together(
        &self,
        work: &mut Work<'_>,
        call: &mut Call<'_>,
    ) -> Result<bool, MethodError> {
        let mut changes = Vec::with_capacity(work.updates.len());
        let mut done = Vec::with_capacity(work.updates.len());
        for (rank, update) in work.updates.iter().enumerate() {
            if let Ok((id, Some(change))) = Self::mailbox_change(update, &work.tree, call) {
                done.push((rank, id, change.name.clone()));
                changes.push(change);
            }
        }
        if changes.len() < 2 {
            return Ok(false);
        }
        match self.write_mailboxes(changes, &mut work.writer, call).await {
            Ok(()) => {
                for (rank, id, name) in done.into_iter().rev() {
                    work.updates.remove(rank);
                    work.renamed.extend(name.map(|name| (id.clone(), name)));
                    work.response.updated.insert(id, Value::Null);
                }
                Ok(true)
            }
            // Chacune garde son propre refus ; celui du groupe ne dit pas laquelle est en cause
            Err(Failure::Method(error)) if error.kind == MethodErrorKind::InvalidArguments => {
                Ok(false)
            }
            Err(failure) => failure.object().map(|_| false),
        }
    }

    async fn write_mailboxes(
        &self,
        updates: Vec<JmapMailboxChange>,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(), Failure> {
        let params = JmapMailboxUpdateParams {
            account: self.grant.account().to_sql(),
            if_state: writer.if_state(),
            updates,
        };
        let store = &self.mail.store;
        let done = set::write(call, || store.jmap_mailbox_update(params.clone())).await;
        let done = done.map_err(|failure| match failure {
            Failure::NoMailbox => not_found().into(),
            failure => failure,
        })?;
        writer.note(done.old_state, done.new_state);
        Ok(())
    }

    /// Tente chaque suppression une fois, les plus profonds d'abord ; vrai si une a réussi.
    async fn destroy_pass(
        &self,
        work: &mut Work<'_>,
        call: &mut Call<'_>,
    ) -> Result<bool, MethodError> {
        let mut progress = false;
        let mut pending = std::mem::take(&mut work.destructions);
        let tree = &work.tree;
        pending.sort_by_cached_key(|pending| {
            let id = call.created.resolve(&pending.reference);
            std::cmp::Reverse(id.map_or(0, |id| depth(tree, &id)))
        });
        for mut destruction in pending {
            let name = destruction.reference.to_string();
            let Some(id) = call.created.resolve(&destruction.reference) else {
                if matches!(destruction.reference, IdRef::Created(_)) {
                    destruction.refused = Some(not_found());
                    work.destructions.push(destruction);
                } else {
                    work.response.not_destroyed.insert(name, not_found());
                }
                continue;
            };
            let removed = self
                .destroy_mailbox(&id, work.remove_messages, &mut work.writer, call)
                .await;
            match removed {
                Ok(()) => {
                    progress = true;
                    work.response.destroyed.push(id);
                }
                Err(Failure::Conflict(error)) => {
                    destruction.refused = Some(error);
                    work.destructions.push(destruction);
                }
                Err(Failure::NoMailbox) => {
                    work.response.not_destroyed.insert(name, not_found());
                }
                Err(failure) => {
                    work.response.not_destroyed.insert(name, failure.object()?);
                }
            }
        }
        Ok(progress)
    }

    /// Supprime un dossier ; ses messages partent par lots, le dossier avec le dernier.
    async fn destroy_mailbox(
        &self,
        id: &Id,
        remove_messages: bool,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(), Failure> {
        let store = &self.mail.store;
        while !writer.is_late() {
            let params = JmapMailboxDestroyParams {
                account: self.grant.account().to_sql(),
                if_state: writer.if_state(),
                mailbox: mailbox_record(id.as_str()),
                remove_messages,
            };
            let done = set::write(call, || store.jmap_mailbox_destroy(params.clone())).await?;
            writer.note(done.old_state, done.new_state);
            if done.destroyed {
                return Ok(());
            }
        }
        Err(SetError::try_later().into())
    }
}
