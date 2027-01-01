// SPDX-License-Identifier: AGPL-3.0-only

//! `VacationResponse/get` et `/set` (RFC 8621 §8) : la réponse d'absence du compte, un seul objet.
//! Aucun script n'est lu ni écrit ici.

use lyxal_jmap::error::{MethodError, MethodErrorKind, SetError};
use lyxal_jmap::fields::Fields;
use lyxal_jmap::method::{select_properties, GetArguments, SetArguments, SetResponse};
use lyxal_jmap::patch::PatchObject;
use lyxal_jmap::types::{Id, IdRef, UtcDate};
use lyxal_mail_proto::jmap::mail::vacation::{VacationResponse, SINGLETON_ID};
use lyxal_surreal::ToSql;
use serde::Serialize;
use serde_json::Value;
use time::OffsetDateTime;

use super::filter::date;
use super::set::{self, Failure, Writer, Written};
use super::{id, json_of, method_error, state, unreadable, MailScope};
use crate::models::{MailDatetime, SyncPoint, VacationGetParams, VacationSetParams};
use lyxal_jmap::service::{Call, Meter};

/// Place d'une absence lue puis rendue : sujet de 255 caractères, textes de 32 et 64 Kio, quatre fois.
const VACATION_BYTES: u64 = 512 * 1024;
/// Écritures étrangères passées entre la lecture et l'écriture, au plus.
const MAX_ATTEMPTS: usize = 4;

/// Objet tel que `/get` le rend.
#[derive(Serialize)]
struct Shown {
    id: Id,
    #[serde(flatten)]
    response: VacationResponse,
}

/// Date rangée, fraction de seconde comprise : une date relue puis réécrite ne change pas.
pub(super) fn instant(date: &MailDatetime) -> Result<UtcDate, MethodError> {
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(date.timestamp_micros()) * 1_000)
        .ok()
        .and_then(UtcDate::new)
        .ok_or_else(|| unreadable("date d'une absence"))
}

impl MailScope {
    /// Absence du compte ; sa place doit être prise.
    async fn vacation(&self) -> Result<(VacationResponse, i64), MethodError> {
        let params = VacationGetParams {
            account: Some(self.grant.account().to_sql()),
        };
        let read = self.mail.store.vacation_get(params).await;
        let read = read.map_err(method_error)?;
        let row = read.vacation;
        let response = VacationResponse {
            is_enabled: row.enabled,
            from_date: row.from_date.as_ref().map(instant).transpose()?,
            to_date: row.to_date.as_ref().map(instant).transpose()?,
            subject: row.subject,
            text_body: row.text_body,
            html_body: row.html_body,
        };
        Ok((response, read.state))
    }

    pub(super) async fn vacation_get(
        &self,
        mut fields: Fields,
        meter: &mut Meter,
    ) -> Result<Value, MethodError> {
        let get = GetArguments::read(&mut fields, &self.mail.limits)?;
        let get = fields.arguments(Some(get))?;
        let properties =
            select_properties(get.properties.as_deref(), &VacationResponse::PROPERTIES)?;
        meter.take(VACATION_BYTES)?;
        let (response, at) = self.vacation().await?;
        let shown = Shown {
            id: id(SINGLETON_ID.to_owned())?,
            response,
        };
        self.select(
            get.ids,
            vec![shown],
            |shown| &shown.id,
            properties,
            state::write(SyncPoint::at(at)),
        )(meter)
    }

    pub(super) async fn vacation_set(
        &self,
        mut fields: Fields,
        call: &mut Call<'_>,
    ) -> Result<Value, MethodError> {
        let set = SetArguments::read(&mut fields, &self.mail.limits)?;
        let set = fields.arguments(Some(set))?;
        let expected = set.if_in_state.as_deref();
        let mut writer = Writer::open(self, Written::Vacation, expected).await?;
        let mut response = SetResponse::default();
        // Ni créée ni détruite
        for (creation, _) in set.create {
            let refused = SetError::new(SetError::SINGLETON);
            response.not_created.insert(creation, refused);
        }
        for reference in set.will_destroy {
            let refused = SetError::new(SetError::WILL_DESTROY);
            response.not_updated.insert(reference.to_string(), refused);
        }
        for reference in set.destroy {
            let kind = match call.created.resolve(&reference) {
                Some(id) if id.as_str() == SINGLETON_ID => SetError::SINGLETON,
                _ => SetError::NOT_FOUND,
            };
            let refused = SetError::new(kind);
            response
                .not_destroyed
                .insert(reference.to_string(), refused);
        }
        if !set.update.is_empty() {
            call.meter.take(VACATION_BYTES)?;
        }
        for (reference, patch) in set.update {
            let name = reference.to_string();
            match self
                .vacation_update(&reference, patch, &mut writer, call)
                .await
            {
                Ok(id) => {
                    response.updated.insert(id, Value::Null);
                }
                Err(failure) => {
                    response.not_updated.insert(name, failure.object()?);
                }
            }
        }
        writer.finish(&mut response).await?;
        response.into_value()
    }

    /// Lit la réponse, la change et l'écrit entière. Une écriture passée entre-temps fait relire :
    /// aucun champ d'un autre client n'est écrasé sans être vu.
    async fn vacation_update(
        &self,
        reference: &IdRef,
        patch: Result<PatchObject, SetError>,
        writer: &mut Writer<'_>,
        call: &mut Call<'_>,
    ) -> Result<Id, Failure> {
        let patch = patch?;
        let singleton = call.created.resolve(reference);
        let singleton = singleton
            .filter(|id| id.as_str() == SINGLETON_ID)
            .ok_or_else(|| SetError::new(SetError::NOT_FOUND))?;
        for _ in 0..MAX_ATTEMPTS {
            let (current, at) = self.vacation().await?;
            let Value::Object(shown) = json_of(&Shown {
                id: singleton.clone(),
                response: current.clone(),
            })?
            else {
                return Err(unreadable("réponse d'absence").into());
            };
            let changed = patch.changes(&shown, &VacationResponse::FIXED)?;
            if changed.is_empty() {
                return Ok(singleton);
            }
            let next = current.apply(Fields::new(changed))?;
            if writer.is_late() {
                break;
            }
            let expected = writer.if_state();
            let params = VacationSetParams {
                account: self.grant.account().to_sql(),
                if_state: expected.or(Some(at)),
                enabled: next.is_enabled,
                from_date: next.from_date.map(date).transpose()?,
                to_date: next.to_date.map(date).transpose()?,
                subject: next.subject,
                text_body: next.text_body,
                html_body: next.html_body,
            };
            let store = &self.mail.store;
            match set::write(call, || store.vacation_set(params.clone())).await {
                Ok(done) => {
                    writer.note(done.old_state, done.new_state);
                    return Ok(singleton);
                }
                Err(Failure::Method(error))
                    if error.kind == MethodErrorKind::StateMismatch && expected.is_none() => {}
                Err(failure) => return Err(failure),
            }
        }
        Err(SetError::try_later().into())
    }
}
