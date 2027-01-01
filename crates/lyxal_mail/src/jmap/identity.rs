// SPDX-License-Identifier: AGPL-3.0-only

//! `Identity/get`, `/set` (RFC 8621 §6). Les identités automatiques sont tenues par la base : lire
//! n'écrit jamais.

use lyxal_jmap::error::{MethodError, MethodErrorKind, SetError};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::method::{select_properties, GetArguments, SetArguments, SetResponse};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::types::{Id, IdRef};
use lyxal_mail_proto::jmap::mail::address::EmailAddress;
use lyxal_mail_proto::jmap::mail::identity::{Identity, IdentityCreate, IdentityUpdate};
use lyxal_surreal::ToSql;
use serde_json::Value;

use super::objects::count;
use super::set::{self, Failure, Writer, Written};
use super::{compute, id, json_of, method_error, state, unreadable, MailScope};
use crate::models::{
    IdentityAddress, IdentityCreateParams, IdentityDeleteParams, IdentityListParams, IdentityRow,
    IdentityUpdateParams, SyncPoint,
};
use lyxal_jmap::service::{Call, Meter};

/// Place des identités lues sans la connaître d'abord, et ce qu'en prend chaque octet : réponse de la
/// base, objet, puis JSON.
const FIRST_BYTES: i64 = 128 * 1024;
const FACTOR: u64 = 4;

fn shown(addresses: Vec<IdentityAddress>) -> Option<Vec<EmailAddress>> {
    let shown = addresses.into_iter().map(|address| EmailAddress {
        name: address.name,
        email: address.email,
    });
    Some(shown.collect()).filter(|addresses: &Vec<_>| !addresses.is_empty())
}

fn stored(addresses: Option<Vec<EmailAddress>>) -> Vec<IdentityAddress> {
    let addresses = addresses.into_iter().flatten();
    addresses
        .map(|address| IdentityAddress {
            name: address.name,
            email: address.email,
        })
        .collect()
}

fn identity(row: IdentityRow) -> Result<Identity, MethodError> {
    Ok(Identity {
        id: id(row.id)?,
        name: row.name,
        email: row.address,
        reply_to: shown(row.reply_to),
        bcc: shown(row.bcc),
        text_signature: row.text_signature,
        html_signature: row.html_signature,
        may_delete: !row.automatic,
    })
}

impl MailScope {
    /// Identités du compte et leur état ; leur place reste prise, celle de leur JSON comprise.
    pub(super) async fn identities(
        &self,
        meter: &mut Meter,
    ) -> Result<(Vec<Identity>, i64), MethodError> {
        let store = &self.mail.store;
        let mut params = IdentityListParams {
            account: self.grant.scope().account,
            identities: None,
            max_bytes: FIRST_BYTES,
        };
        meter.take(count(params.max_bytes) * FACTOR)?;
        let mut read = store
            .identity_list(params.clone())
            .await
            .map_err(method_error)?;
        if read.more {
            meter.take(count(read.bytes - params.max_bytes).saturating_mul(FACTOR))?;
            params.max_bytes = read.bytes;
            read = store
                .identity_list(params.clone())
                .await
                .map_err(method_error)?;
            // Une identité a grandi entre les deux lectures
            if read.more {
                return Err(MethodErrorKind::ServerUnavailable.into());
            }
        }
        meter.give_back(count(params.max_bytes - read.bytes) * FACTOR);
        let rows = read.identities.into_iter().map(identity);
        Ok((rows.collect::<Result<_, _>>()?, read.state))
    }

    pub(super) async fn identity_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties = select_properties(get.properties.as_deref(), &Identity::PROPERTIES)?;
        let (identities, at) = self.identities(meter).await?;
        let select = self.select(
            get.ids,
            identities,
            |found| &found.id,
            properties,
            state::write(SyncPoint::at(at)),
        );
        compute(meter, 0, select).await
    }

    pub(super) async fn identity_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let set = SetArguments::read(&mut fields, &self.mail.limits)?;
        let set = fields.arguments(Some(set))?;
        let expected = set.if_in_state.as_deref();
        let mut writer = Writer::open(self, Written::Identity, expected).await?;
        let mut response = SetResponse::default();
        for (creation, fields) in set.create {
            match self.identity_create(fields, &mut writer, call).await {
                Ok(made) => {
                    call.created.insert(creation.clone(), made.id.clone());
                    let made = json_of(&made)?;
                    call.meter.hold(&made)?;
                    response.created.insert(creation, made);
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
        if !set.update.is_empty() {
            let (mut known, _) = self.identities(call.meter).await?;
            for (reference, patch) in set.update {
                let name = reference.to_string();
                let one = self.identity_update(&reference, patch, &mut known, &mut writer, call);
                match one.await {
                    Ok(id) => {
                        response.updated.insert(id, Value::Null);
                    }
                    Err(failure) => {
                        response.not_updated.insert(name, failure.object()?);
                    }
                }
            }
        }
        for reference in set.destroy {
            let name = reference.to_string();
            match self.identity_destroy(&reference, &mut writer, call).await {
                Ok(id) => response.destroyed.push(id),
                Err(failure) => {
                    response.not_destroyed.insert(name, failure.object()?);
                }
            }
        }
        writer.finish(&mut response).await?;
        response.into_value()
    }

    async fn identity_create(
        &self,
        fields: Fields,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<Identity, Failure> {
        let asked = IdentityCreate::read(fields)?;
        if writer.is_late() {
            return Err(SetError::try_later().into());
        }
        let settings = asked.settings;
        let params = IdentityCreateParams {
            account: self.grant.account().to_sql(),
            if_state: writer.if_state(),
            address: asked.email,
            name: Some(settings.name),
            reply_to: Some(stored(settings.reply_to)),
            bcc: Some(stored(settings.bcc)),
            text_signature: Some(settings.text_signature),
            html_signature: Some(settings.html_signature),
        };
        let store = &self.mail.store;
        let made = set::write(call, || store.identity_create(params.clone())).await?;
        writer.note(made.old_state, made.new_state);
        Ok(identity(made.identity)?)
    }

    /// Modifie une identité, et la garde à jour dans `known`.
    async fn identity_update(
        &self,
        reference: &IdRef,
        patch: Result<PatchObject, SetError>,
        known: &mut [Identity],
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<Id, Failure> {
        let patch = patch?;
        let id = call.created.resolve(reference);
        let current = known
            .iter_mut()
            .find(|found| id.as_ref() == Some(&found.id))
            .ok_or_else(|| SetError::new(SetError::NOT_FOUND))?;
        let Value::Object(shown) = json_of(current)? else {
            return Err(unreadable("identité").into());
        };
        let changed = patch.changes(&shown, &Identity::FIXED)?;
        let empty = changed.is_empty();
        let asked = IdentityUpdate::read(Fields::new(changed))?;
        if empty {
            return Ok(current.id.clone());
        }
        if writer.is_late() {
            return Err(SetError::try_later().into());
        }
        let params = IdentityUpdateParams {
            account: self.grant.account().to_sql(),
            if_state: writer.if_state(),
            identity: current.id.as_str().to_owned(),
            name: asked.name,
            reply_to: asked.reply_to.map(stored),
            bcc: asked.bcc.map(stored),
            text_signature: asked.text_signature,
            html_signature: asked.html_signature,
        };
        let store = &self.mail.store;
        let made = set::write(call, || store.identity_update(params.clone())).await?;
        writer.note(made.old_state, made.new_state);
        *current = identity(made.identity)?;
        Ok(current.id.clone())
    }

    async fn identity_destroy(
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
        let params = IdentityDeleteParams {
            account: self.grant.account().to_sql(),
            if_state: writer.if_state(),
            identity: id.as_str().to_owned(),
        };
        let store = &self.mail.store;
        let done = set::write(call, || store.identity_delete(params.clone())).await?;
        writer.note(done.old_state, done.new_state);
        Ok(id)
    }
}
