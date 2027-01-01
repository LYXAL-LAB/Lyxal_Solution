// SPDX-License-Identifier: AGPL-3.0-only

//! Abonnements aux notifications (RFC 8620 §7.2) rangés par le courrier : ceux du compte ouvert,
//! créés avec le mot de passe d'application de la connexion. Les méthodes sont dans
//! [`lyxal_jmap::subscription`], l'envoi dans [`crate::push`].

use async_trait::async_trait;
use lyxal_jmap::error::{MethodError, SetError};
use lyxal_jmap::push::{PushSubscription, PushSubscriptionCreate, PushSubscriptionUpdate};
use lyxal_jmap::service::Call;
use lyxal_jmap::subscription::{PushSubscriptions, Written};
use lyxal_jmap::types::{Id, UtcDate};
use lyxal_surreal::ToSql;

use super::filter::date;
use super::set::{self, Failure};
use super::vacation::instant;
use super::{id, method_error, MailScope};
use crate::models::{
    PushSubscriptionCreateParams, PushSubscriptionListParams, PushSubscriptionRefParams,
    PushSubscriptionRow, PushSubscriptionUpdateParams,
};
use crate::push::DraftError;

fn shown(row: PushSubscriptionRow) -> Result<PushSubscription, MethodError> {
    Ok(PushSubscription {
        id: id(row.id)?,
        device_client_id: row.device_client_id,
        verification_code: row.code,
        expires: Some(instant(&row.expires)?),
        types: row.types,
    })
}

/// Refus de l'objet, ou arrêt de la méthode.
fn refused<T>(failure: Failure) -> Written<T> {
    failure.object().map(Err)
}

#[async_trait]
impl PushSubscriptions for MailScope {
    async fn list(&self) -> Result<Vec<PushSubscription>, MethodError> {
        let params = PushSubscriptionListParams {
            account: self.grant.account().to_sql(),
            app_password: self.login.credential.to_sql(),
        };
        let rows = self.mail.store.push_subscription_list(params).await;
        let rows = rows.map_err(method_error)?.subscriptions;
        rows.into_iter().map(shown).collect()
    }

    async fn create(
        &self,
        asked: PushSubscriptionCreate,
        call: &mut Call<'_>,
    ) -> Written<(Id, UtcDate)> {
        let refuse = |name| Ok(Err(SetError::invalid_properties([name])));
        let Some(push) = &self.mail.push else {
            return Ok(Err(SetError::try_later()));
        };
        // Rien n'est envoyé en clair, même à un service push connu
        let Some(keys) = asked.keys else {
            return refuse("keys");
        };
        let Ok(expires) = asked.expires.map(date).transpose() else {
            return refuse("expires");
        };
        let draft = match push.draft(self.grant.tenant(), asked.url, keys) {
            Ok(draft) => draft,
            Err(DraftError::Url) => return refuse("url"),
            Err(DraftError::Keys) => return refuse("keys"),
            Err(DraftError::Busy) => return Ok(Err(SetError::try_later())),
        };
        let params = PushSubscriptionCreateParams {
            account: self.grant.account().to_sql(),
            app_password: self.login.credential.to_sql(),
            id: draft.id.to_string(),
            device_client_id: asked.device_client_id,
            types: asked.types.names(),
            target: draft.target.clone(),
            vapid_key: draft.vapid_key.clone(),
            vapid_version: draft.vapid_version,
            code: draft.code.clone(),
            expires,
        };
        let store = &self.mail.store;
        let created = set::write(call, || store.push_subscription_create(params.clone())).await;
        match created {
            Ok(created) => {
                let kept = (draft.id.clone(), instant(&created.expires)?);
                draft.send_code();
                Ok(Ok(kept))
            }
            // Issue inconnue comprise : le code n'est pas parti, l'abonnement sera détruit
            Err(failure) => refused(failure),
        }
    }

    async fn update(
        &self,
        id: &Id,
        asked: PushSubscriptionUpdate,
        call: &mut Call<'_>,
    ) -> Written<UtcDate> {
        let expires = match asked.expires {
            None => None,
            Some(None) => Some(None),
            Some(Some(asked)) => match date(asked) {
                Ok(asked) => Some(Some(asked)),
                Err(_) => return Ok(Err(SetError::invalid_properties(["expires"]))),
            },
        };
        let params = PushSubscriptionUpdateParams {
            account: self.grant.account().to_sql(),
            app_password: self.login.credential.to_sql(),
            id: id.to_string(),
            code: asked.verification_code,
            expires,
            types: asked.types.map(|types| types.names()),
        };
        let store = &self.mail.store;
        match set::write(call, || store.push_subscription_update(params.clone())).await {
            Ok(updated) => {
                if let Some(push) = self.mail.push.as_ref().filter(|_| updated.verified) {
                    push.verified(self.grant.account());
                }
                Ok(Ok(instant(&updated.expires)?))
            }
            Err(failure) => refused(failure),
        }
    }

    async fn destroy(&self, id: &Id, call: &mut Call<'_>) -> Written<()> {
        let params = PushSubscriptionRefParams {
            account: self.grant.account().to_sql(),
            app_password: self.login.credential.to_sql(),
            id: id.to_string(),
        };
        let store = &self.mail.store;
        match set::write(call, || store.push_subscription_delete(params.clone())).await {
            Ok(_) => Ok(Ok(())),
            Err(failure) => refused(failure),
        }
    }
}
