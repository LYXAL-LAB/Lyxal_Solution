// SPDX-License-Identifier: AGPL-3.0-only

//! `SieveScript/get`, `/set`, `/query` et `/validate` (RFC 9661) : les mêmes scripts, limites et
//! contrôles que ManageSieve. La réponse d'absence du compte n'est pas un script : elle n'y paraît
//! pas, et rien ici ne la change.

use std::cmp::Ordering;

use lyxal_jmap::error::{MethodError, MethodErrorKind, SetError};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::filter::Filter;
use lyxal_jmap::method::{
    read_sort, select_properties, GetArguments, QueryArguments, QueryResponse, SetArguments,
    SetResponse,
};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::types::{Id, IdRef};
use lyxal_mail_proto::jmap::mail::blob::{BlobRef, BlobSource};
use lyxal_mail_proto::jmap::mail::sieve::{
    validate_arguments, SieveActivation, SieveCondition, SieveScript, SieveScriptChange, SieveSort,
    ValidateResponse, INVALID_SIEVE,
};
use lyxal_mail_proto::sieve::Profile;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};
use unicode_normalization::UnicodeNormalization;

use super::set::{self, Failure, Writer, Written};
use super::{compute, id, json_of, method_error, state, unreadable, MailScope};
use crate::models::{
    JmapSieveActivateParams, JmapSieveCreateParams, JmapSieveDeleteParams, JmapSieveListParams,
    JmapSieveRow, JmapSieveUpdateParams, JmapSieveWritten, MailRecordId, SieveScriptGetParams,
    SieveSummary, SyncPoint,
};
use crate::sieve::check_script;
use lyxal_jmap::service::{Call, Meter};

/// Place des scripts d'un compte sans leur texte : 256 au plus (borne du réglage
/// `sieve_max_scripts`, qui peut avoir baissé depuis), 4 Kio chacun.
const SCRIPTS_BYTES: u64 = 256 * 4 * 1024;

/// Script tel que `/get` le rend.
fn script(row: JmapSieveRow) -> Result<SieveScript, MethodError> {
    let id = id(row.id)?;
    Ok(SieveScript {
        blob_id: blob_id(&id, row.version)?,
        name: Some(row.name),
        is_active: row.active,
        id,
    })
}

fn blob_id(script: &Id, version: i64) -> Result<Id, MethodError> {
    let version = u32::try_from(version).map_err(|_| unreadable("version d'un script"))?;
    let script = script.clone();
    BlobRef::whole(BlobSource::Sieve { script, version })
        .id()
        .ok_or_else(|| unreadable("identifiant d'un script"))
}

fn invalid_sieve(description: impl Into<String>) -> SetError {
    SetError::new(INVALID_SIEVE).describe(description)
}

/// Marque un script dans la réponse, là où il a été créé ou modifié.
fn mark(response: &mut SetResponse, script: String, is_active: bool) -> Result<(), MethodError> {
    let created = response
        .created
        .values_mut()
        .find(|made| made.get("id").and_then(Value::as_str) == Some(&script));
    let shown = match created {
        Some(made) => made,
        None => response.updated.entry(id(script)?).or_insert(Value::Null),
    };
    match shown.as_object_mut() {
        Some(shown) => {
            shown.insert("isActive".to_owned(), is_active.into());
        }
        None => *shown = json!({ "isActive": is_active }),
    }
    Ok(())
}

impl MailScope {
    /// Scripts du compte et leur état ; leur place reste prise, celle de leur JSON comprise.
    async fn scripts(&self, meter: &mut Meter) -> Result<(Vec<SieveScript>, i64), MethodError> {
        meter.take(SCRIPTS_BYTES)?;
        let params = JmapSieveListParams {
            account: Some(self.grant.account().to_sql()),
            scripts: None,
        };
        let read = self.mail.store.jmap_sieve_list(params).await;
        let read = read.map_err(method_error)?;
        let scripts = read.scripts.into_iter().map(script);
        Ok((scripts.collect::<Result<_, _>>()?, read.state))
    }

    /// Texte d'un script du compte à cette version. Remplacé, supprimé, inconnu ou d'un autre
    /// compte : `None`, sans distinction.
    pub(super) async fn sieve_text(
        &self,
        script: &Id,
        version: u32,
        meter: &mut Meter,
    ) -> Result<Option<String>, MethodError> {
        let params = JmapSieveListParams {
            account: Some(self.grant.account().to_sql()),
            scripts: Some(vec![script.as_str().to_owned()]),
        };
        let read = self.mail.store.jmap_sieve_list(params).await;
        let read = read.map_err(method_error)?;
        let Some(row) = read.scripts.into_iter().next() else {
            return Ok(None);
        };
        if row.version != i64::from(version) {
            return Ok(None);
        }
        // Réponse de la base et texte
        meter.take(
            u64::try_from(row.size)
                .unwrap_or(u64::MAX)
                .saturating_mul(2),
        )?;
        let params = SieveScriptGetParams {
            script: Some(MailRecordId::new("mail_sieve_script", script.as_str()).to_sql()),
            ..SieveScriptGetParams::default()
        };
        match self.mail.store.sieve_script_get(params).await {
            Ok(found) => Ok((found.version == i64::from(version)).then_some(found.content)),
            Err(error) => {
                let error = crate::error::MailError::from(error);
                if error.code() == "MAIL_SIEVE_SCRIPT_NOT_FOUND" {
                    return Ok(None);
                }
                Err(method_error(error))
            }
        }
    }

    /// Octets d'un script donné par un `blobId`, dans la limite de taille du compte. `None` :
    /// contenu inconnu.
    async fn sieve_source(
        &self,
        blob: &Id,
        meter: &mut Meter,
    ) -> Result<Option<Result<Vec<u8>, SetError>>, MethodError> {
        let max = u64::try_from(self.grant.sieve().max_script_bytes).unwrap_or_default();
        let too_large = || Ok(Some(Err(SetError::new(SetError::TOO_LARGE))));
        let Some(blob) = BlobRef::parse(blob) else {
            return Ok(None);
        };
        let bytes = if let BlobSource::Sieve { script, version } = &blob.source {
            let text = self.sieve_text(script, *version, meter).await?;
            text.map(String::into_bytes)
        } else {
            let stored = self.stored(std::iter::once(&blob), meter).await?;
            let Some(file) = stored.get(&blob.source) else {
                return Ok(None);
            };
            // Contenant entier : sa taille est connue avant de le lire
            if blob.part.numbers().is_empty() && file.size() > max {
                return too_large();
            }
            self.mail.blob_bytes(file, &blob.part, meter).await?
        };
        match bytes {
            Some(bytes) if bytes.len() as u64 > max => too_large(),
            bytes => Ok(bytes.map(Ok)),
        }
    }

    /// Lit et compile un script. Refus du script : `invalidSieve`, avec la ligne.
    async fn sieve_compiled(
        &self,
        blob: &Id,
        call: &mut Call<'_>,
    ) -> Result<Option<Result<(String, SieveSummary), SetError>>, MethodError> {
        let start = call.meter.used();
        let source = self.sieve_source(blob, call.meter).await?;
        let bytes = match source {
            Some(Ok(bytes)) => bytes,
            Some(Err(refused)) => return Ok(Some(Err(refused))),
            None => return Ok(None),
        };
        let max = usize::try_from(self.grant.sieve().max_script_bytes).unwrap_or_default();
        // Le texte garde sa place jusqu'à son écriture
        let work = move |_: &mut Meter| Ok(check_script(&Profile::lyxal(), bytes, max));
        let compiled = compute(call.meter, start, work).await?;
        Ok(Some(
            compiled.map_err(|error| invalid_sieve(error.to_string())),
        ))
    }

    pub(super) async fn sieve_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &SieveScript::PROPERTIES)?;
        let (scripts, at) = self.scripts(meter).await?;
        self.select(
            get.ids,
            scripts,
            |found| &found.id,
            properties,
            state::write(SyncPoint::at(at)),
        )(meter)
    }

    pub(super) async fn sieve_query(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let query = QueryArguments::read(&mut fields);
        let mut query = fields.arguments(Some(query))?;
        let filter = query.filter.take();
        let filter = filter
            .map(|filter| {
                Filter::parse(filter, |members| SieveCondition::read(Fields::new(members)))
            })
            .transpose()?;
        let sort = read_sort(std::mem::take(&mut query.sort), SieveSort::read)?;
        let (mut scripts, at) = self.scripts(meter).await?;
        scripts.retain(|script| {
            filter
                .as_ref()
                .is_none_or(|filter| filter.matches(|condition| condition.matches(script)))
        });
        scripts.sort_by_cached_key(|script| script.id.clone());
        let name = |script: &SieveScript| script.name.as_deref().map(str::to_ascii_uppercase);
        scripts.sort_by(|a, b| {
            sort.iter().fold(Ordering::Equal, |order, by| {
                order.then_with(|| {
                    let order = match by.key {
                        SieveSort::Name => name(a).cmp(&name(b)),
                        SieveSort::IsActive => a.is_active.cmp(&b.is_active),
                    };
                    if by.is_ascending {
                        order
                    } else {
                        order.reverse()
                    }
                })
            })
        });
        let ids: Vec<Id> = scripts.into_iter().map(|script| script.id).collect();
        let page = query.page(&ids, self.mail.limits.max_objects_in_get as u64)?;
        json_of(&QueryResponse {
            account_id: self.id.clone(),
            query_state: state::write(SyncPoint::at(at)),
            can_calculate_changes: false,
            position: page.position,
            ids: page.ids,
            total: query.calculate_total.then_some(ids.len() as u64),
            limit: page.limit,
        })
    }

    pub(super) async fn sieve_validate(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let blob = validate_arguments(&mut fields)?;
        let blob = fields.arguments(Some(blob))?;
        let compiled = self.sieve_compiled(&blob, call).await?;
        let compiled = compiled.ok_or_else(|| MethodError::invalid_arguments(["blobId"]))?;
        json_of(&ValidateResponse {
            account_id: self.id.clone(),
            error: compiled.err(),
        })
    }

    pub(super) async fn sieve_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let set = SetArguments::read(&mut fields, &self.mail.limits)?;
        let activation = SieveActivation::read(&mut fields);
        let set = fields.arguments(Some(set))?;
        let expected = set.if_in_state.as_deref();
        let mut writer = Writer::open(self, Written::Sieve, expected).await?;
        let mut response = SetResponse::default();
        for (creation, fields) in set.create {
            let start = call.meter.used();
            match self.sieve_create(fields, &mut writer, call).await {
                Ok(made) => {
                    call.created.insert(creation.clone(), made.id.clone());
                    response.created.insert(creation, json_of(&made)?);
                }
                Err(failure) => {
                    response.not_created.insert(creation, failure.object()?);
                }
            }
            call.meter.release_to(start);
        }
        for reference in set.will_destroy {
            let refused = SetError::new(SetError::WILL_DESTROY);
            response.not_updated.insert(reference.to_string(), refused);
        }
        if !set.update.is_empty() {
            let (mut known, _) = self.scripts(call.meter).await?;
            for (reference, patch) in set.update {
                let start = call.meter.used();
                let name = reference.to_string();
                let one = self.sieve_update(&reference, patch, &mut known, &mut writer, call);
                match one.await {
                    Ok((id, changed)) => {
                        response.updated.insert(id, changed);
                    }
                    Err(failure) => {
                        response.not_updated.insert(name, failure.object()?);
                    }
                }
                call.meter.release_to(start);
            }
        }
        for reference in set.destroy {
            let name = reference.to_string();
            match self.sieve_destroy(&reference, &mut writer, call).await {
                Ok(id) => response.destroyed.push(id),
                Err(failure) => {
                    response.not_destroyed.insert(name, failure.object()?);
                }
            }
        }
        let refused = !(response.not_created.is_empty()
            && response.not_updated.is_empty()
            && response.not_destroyed.is_empty());
        if !refused {
            self.sieve_activate(&activation, &mut response, &mut writer, call)
                .await?;
        }
        writer.finish(&mut response).await?;
        response.into_value()
    }

    async fn sieve_create(
        &self,
        fields: Fields,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<SieveScript, Failure> {
        let asked = SieveScriptChange::create(fields)?;
        let blob = asked.blob_id;
        if writer.is_late() {
            return Err(SetError::try_later().into());
        }
        let (content, summary) = self.sieve_content(blob.as_ref(), call).await?;
        let params = JmapSieveCreateParams {
            account: self.grant.account().to_sql(),
            if_state: writer.if_state(),
            name: asked.name.flatten().map(|name| name.nfc().collect()),
            content,
            summary,
        };
        let store = &self.mail.store;
        let made = set::write(call, || store.jmap_sieve_create(params.clone())).await?;
        writer.note(made.old_state, made.new_state);
        Ok(written(made, false)?)
    }

    /// Modifie un script, et le garde à jour dans `known`. Rend ce que le serveur a changé
    /// autrement que demandé.
    async fn sieve_update(
        &self,
        reference: &IdRef,
        patch: Result<PatchObject, SetError>,
        known: &mut [SieveScript],
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(Id, Value), Failure> {
        let patch = patch?;
        let id = call.created.resolve(reference);
        let current = known
            .iter_mut()
            .find(|found| id.as_ref() == Some(&found.id))
            .ok_or_else(|| SetError::new(SetError::NOT_FOUND))?;
        let Value::Object(shown) = json_of(current)? else {
            return Err(unreadable("script").into());
        };
        let changed = patch.changes(&shown, &SieveScript::FIXED)?;
        let asked = SieveScriptChange::update(Fields::new(changed))?;
        // Nom laissé au serveur : il garde le sien
        let name = asked.name.clone().flatten();
        let name = name.map(|name| name.nfc().collect::<String>());
        if name.is_some() || asked.blob_id.is_some() {
            if writer.is_late() {
                return Err(SetError::try_later().into());
            }
            let (content, summary) = match &asked.blob_id {
                Some(blob) => {
                    let (content, summary) = self.sieve_content(Some(blob), call).await?;
                    (Some(content), Some(summary))
                }
                None => (None, None),
            };
            let params = JmapSieveUpdateParams {
                account: self.grant.account().to_sql(),
                if_state: writer.if_state(),
                script: current.id.as_str().to_owned(),
                name,
                content,
                summary,
            };
            let store = &self.mail.store;
            let made = set::write(call, || store.jmap_sieve_update(params.clone())).await?;
            writer.note(made.old_state, made.new_state);
            *current = written(made, current.is_active)?;
        }
        let mut differs = serde_json::Map::new();
        if asked.name.is_some_and(|asked| asked != current.name) {
            differs.insert("name".to_owned(), json!(current.name));
        }
        if asked.blob_id.is_some_and(|asked| asked != current.blob_id) {
            differs.insert("blobId".to_owned(), json!(current.blob_id));
        }
        let differs = if differs.is_empty() {
            Value::Null
        } else {
            differs.into()
        };
        Ok((current.id.clone(), differs))
    }

    /// Texte à écrire. Contenu inconnu : `invalidProperties`.
    async fn sieve_content(
        &self,
        blob: Option<&Id>,
        call: &mut Call<'_>,
    ) -> Result<(String, SieveSummary), Failure> {
        let unknown = || SetError::invalid_properties(["blobId"]);
        let blob = blob.ok_or_else(unknown)?;
        let compiled = self.sieve_compiled(blob, call).await?;
        Ok(compiled.ok_or_else(unknown)??)
    }

    async fn sieve_destroy(
        &self,
        reference: &IdRef,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<Id, Failure> {
        let unknown = || SetError::new(SetError::NOT_FOUND);
        let id = call.created.resolve(reference).ok_or_else(unknown)?;
        if writer.is_late() {
            return Err(SetError::try_later().into());
        }
        let params = JmapSieveDeleteParams {
            account: self.grant.account().to_sql(),
            if_state: writer.if_state(),
            script: id.as_str().to_owned(),
        };
        let store = &self.mail.store;
        let done = set::write(call, || store.jmap_sieve_delete(params.clone())).await?;
        writer.note(done.old_state, done.new_state);
        Ok(id)
    }

    /// Arrêt puis mise en service, quand tout le reste a réussi. Un script inconnu est ignoré,
    /// comme la RFC l'exige ; un script qui ne compile plus est refusé, l'actif reste.
    async fn sieve_activate(
        &self,
        activation: &SieveActivation,
        response: &mut SetResponse,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<(), MethodError> {
        let reference = activation.activate.as_ref();
        let script = reference.and_then(|reference| call.created.resolve(reference));
        if script.is_none() && !activation.deactivate {
            return Ok(());
        }
        let params = JmapSieveActivateParams {
            account: self.grant.account().to_sql(),
            if_state: writer.if_state(),
            deactivate: activation.deactivate,
            script: script.map(Id::into_string),
        };
        let store = &self.mail.store;
        match set::write(call, || store.jmap_sieve_activate(params.clone())).await {
            Ok(done) => {
                writer.note(done.old_state, done.new_state);
                if let Some(previous) = done.previous {
                    mark(response, previous, false)?;
                }
                if let Some(active) = done.active {
                    mark(response, active, true)?;
                }
            }
            Err(failure) => {
                let refused = failure.object()?;
                let Some(reference) = reference else {
                    return Err(MethodErrorKind::ServerUnavailable.into());
                };
                response.not_updated.insert(reference.to_string(), refused);
            }
        }
        Ok(())
    }
}

/// Script tel qu'il vient d'être écrit.
fn written(made: JmapSieveWritten, is_active: bool) -> Result<SieveScript, MethodError> {
    script(JmapSieveRow {
        id: made.script,
        name: made.name,
        version: made.version,
        active: is_active,
        size: 0,
    })
}
