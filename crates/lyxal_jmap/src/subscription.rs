// SPDX-License-Identifier: AGPL-3.0-only

//! `PushSubscription/get` et `/set` (RFC 8620 §7.2), communs aux services : ni compte, ni état. Où
//! les abonnements sont rangés et qui envoie : [`PushSubscriptions`].

use std::collections::HashSet;
use std::time::Duration;

use async_trait::async_trait;
use serde::Serialize;
use serde_json::{json, Value};
use tokio::time::Instant;

use crate::error::{MethodError, MethodErrorKind, SetError};
use crate::fields::Fields;
use crate::method::{project, GetArguments, GetResponse, SetArguments, SetResponse};
use crate::patch::PatchObject;
use crate::push::{PushSubscription, PushSubscriptionCreate, PushSubscriptionUpdate};
use crate::request::CoreLimits;
use crate::service::Call;
use crate::types::{Id, IdRef, UtcDate};

/// Durée après laquelle aucun objet n'est commencé : la réponse part avant la fin du délai de la
/// méthode.
const TIME_TO_START: Duration = Duration::from_secs(20);

/// Objet écrit, ou refusé ; l'erreur extérieure arrête la méthode.
pub type Written<T> = Result<Result<T, SetError>, MethodError>;

/// Abonnements créés avec le même mot de passe que la connexion ; ceux d'un autre répondent comme
/// des absents.
#[async_trait]
pub trait PushSubscriptions: Send + Sync {
    /// Tous, sans adresse ni clés.
    ///
    /// # Errors
    ///
    /// Service indisponible.
    async fn list(&self) -> Result<Vec<PushSubscription>, MethodError>;

    /// Range un abonnement et envoie son code, une seule fois ; rend son identifiant et l'expiration
    /// retenue.
    ///
    /// # Errors
    ///
    /// Service indisponible, ou issue inconnue.
    async fn create(
        &self,
        asked: PushSubscriptionCreate,
        call: &mut Call<'_>,
    ) -> Written<(Id, UtcDate)>;

    /// Modifie un abonnement ; rend l'expiration retenue.
    ///
    /// # Errors
    ///
    /// Service indisponible, ou issue inconnue.
    async fn update(
        &self,
        id: &Id,
        asked: PushSubscriptionUpdate,
        call: &mut Call<'_>,
    ) -> Written<UtcDate>;

    /// Détruit un abonnement, donc son adresse.
    ///
    /// # Errors
    ///
    /// Service indisponible, ou issue inconnue.
    async fn destroy(&self, id: &Id, call: &mut Call<'_>) -> Written<()>;
}

fn written(value: &impl Serialize) -> Result<Value, MethodError> {
    serde_json::to_value(value).map_err(|_| MethodErrorKind::ServerFail.into())
}

/// `PushSubscription/get`.
pub(crate) async fn get(
    kept: &dyn PushSubscriptions,
    mut fields: Fields,
    limits: &CoreLimits,
) -> Result<Value, MethodError> {
    let get = GetArguments::read(&mut fields, limits)?;
    let get = fields.arguments(Some(get))?;
    let properties = PushSubscription::select(get.properties.as_deref())?;
    let mut list = kept.list().await?;
    let mut not_found = Vec::new();
    if let Some(ids) = get.ids {
        let asked: HashSet<&Id> = ids.iter().collect();
        list.retain(|one| asked.contains(&one.id));
        let found: HashSet<&Id> = list.iter().map(|one| &one.id).collect();
        not_found = ids
            .iter()
            .filter(|id| !found.contains(id))
            .cloned()
            .collect();
    }
    let list = list.iter().map(|one| project(one, &properties));
    written(&GetResponse {
        account_id: None,
        state: None,
        list: list.collect::<Result<_, _>>()?,
        not_found,
    })
}

/// `PushSubscription/set`.
pub(crate) async fn set(
    kept: &dyn PushSubscriptions,
    mut fields: Fields,
    limits: &CoreLimits,
    call: &mut Call<'_>,
) -> Result<Value, MethodError> {
    let set = SetArguments::read(&mut fields, limits)?;
    let set = fields.arguments(Some(set))?;
    // Un abonnement n'a pas d'état (§7.2.2)
    if set.if_in_state.is_some() {
        return Err(MethodError::invalid_arguments(["ifInState"]));
    }
    let until = Instant::now() + TIME_TO_START;
    let late = || {
        let later = SetError::new(SetError::RATE_LIMIT).describe("Try again later.");
        (Instant::now() >= until).then_some(later)
    };
    let mut response = SetResponse::default();
    for (creation, fields) in set.create {
        let made = match (late(), PushSubscriptionCreate::read(fields)) {
            (Some(refused), _) | (None, Err(refused)) => Err(refused),
            (None, Ok(asked)) => kept.create(asked, call).await?,
        };
        match made {
            Ok((id, expires)) => {
                let shown = json!({ "id": &id, "expires": written(&expires)? });
                call.created.insert(creation.clone(), id);
                response.created.insert(creation, shown);
            }
            Err(refused) => {
                response.not_created.insert(creation, refused);
            }
        }
    }
    for reference in set.will_destroy {
        let refused = SetError::new(SetError::WILL_DESTROY);
        response.not_updated.insert(reference.to_string(), refused);
    }
    if !set.update.is_empty() {
        let mut known = kept.list().await?;
        for (reference, patch) in set.update {
            let done = match late() {
                Some(refused) => Err(refused),
                None => update(kept, &reference, patch, &mut known, call).await?,
            };
            match done {
                Ok((id, changed)) => {
                    response.updated.insert(id, changed);
                }
                Err(refused) => {
                    response.not_updated.insert(reference.to_string(), refused);
                }
            }
        }
    }
    for reference in set.destroy {
        let done = match (late(), call.created.resolve(&reference)) {
            (Some(refused), _) => Err(refused),
            (None, None) => Err(SetError::new(SetError::NOT_FOUND)),
            (None, Some(id)) => kept.destroy(&id, call).await?.map(|()| id),
        };
        match done {
            Ok(id) => response.destroyed.push(id),
            Err(refused) => {
                response
                    .not_destroyed
                    .insert(reference.to_string(), refused);
            }
        }
    }
    written(&response)
}

/// Modifie un abonnement, et le garde à jour dans `known` ; rend ce qui diffère de la demande.
async fn update(
    kept: &dyn PushSubscriptions,
    reference: &IdRef,
    patch: Result<PatchObject, SetError>,
    known: &mut [PushSubscription],
    call: &mut Call<'_>,
) -> Written<(Id, Value)> {
    let id = call.created.resolve(reference);
    let Some(current) = known.iter_mut().find(|one| id.as_ref() == Some(&one.id)) else {
        return Ok(Err(SetError::new(SetError::NOT_FOUND)));
    };
    let Value::Object(shown) = written(current)? else {
        return Err(MethodErrorKind::ServerFail.into());
    };
    let changed = patch.and_then(|patch| patch.changes(&shown, &["id"]));
    let changed = match changed {
        Ok(changed) if changed.is_empty() => return Ok(Ok((current.id.clone(), Value::Null))),
        Ok(changed) => changed,
        Err(refused) => return Ok(Err(refused)),
    };
    let asked = match PushSubscriptionUpdate::read(Fields::new(changed)) {
        Ok(asked) => asked,
        Err(refused) => return Ok(Err(refused)),
    };
    let expires = match kept.update(&current.id, asked.clone(), call).await? {
        Ok(expires) => expires,
        Err(refused) => return Ok(Err(refused)),
    };
    let wanted = asked.expires.unwrap_or(current.expires);
    if let Some(code) = asked.verification_code {
        current.verification_code = Some(code);
    }
    if let Some(types) = asked.types {
        current.types = types.names();
    }
    current.expires = Some(expires);
    let differs = wanted != Some(expires);
    let changed = if differs {
        json!({ "expires": written(&expires)? })
    } else {
        Value::Null
    };
    Ok(Ok((current.id.clone(), changed)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::memory::{MemoryBudget, MemoryClass};
    use crate::push::PushTypes;
    use crate::request::CreatedIds;
    use crate::service::{
        tests::{opened, server},
        Meter,
    };
    use std::sync::Mutex;

    /// Abonnements en mémoire : la fin demandée ne dépasse jamais 2024-08-01.
    #[derive(Default)]
    struct Kept(Mutex<Vec<PushSubscription>>);

    const LAST: &str = "2024-08-01T00:00:00Z";

    fn kept_until(asked: Option<UtcDate>) -> UtcDate {
        let last = UtcDate::parse(LAST).unwrap();
        asked.map_or(last, |asked| asked.min(last))
    }

    #[async_trait]
    impl PushSubscriptions for Kept {
        async fn list(&self) -> Result<Vec<PushSubscription>, MethodError> {
            Ok(self.0.lock().unwrap().clone())
        }
        async fn create(
            &self,
            asked: PushSubscriptionCreate,
            _: &mut Call<'_>,
        ) -> Written<(Id, UtcDate)> {
            if asked.keys.is_none() {
                return Ok(Err(SetError::invalid_properties(["keys"])));
            }
            let mut kept = self.0.lock().unwrap();
            let id = Id::new(format!("P{}", kept.len())).unwrap();
            let expires = kept_until(asked.expires);
            kept.push(PushSubscription {
                id: id.clone(),
                device_client_id: asked.device_client_id,
                verification_code: None,
                expires: Some(expires),
                types: asked.types.names(),
            });
            Ok(Ok((id, expires)))
        }
        async fn update(
            &self,
            id: &Id,
            asked: PushSubscriptionUpdate,
            _: &mut Call<'_>,
        ) -> Written<UtcDate> {
            if asked
                .verification_code
                .as_deref()
                .is_some_and(|code| code != "bon")
            {
                return Ok(Err(SetError::invalid_properties(["verificationCode"])));
            }
            let mut kept = self.0.lock().unwrap();
            let one = kept.iter_mut().find(|one| one.id == *id).unwrap();
            if let Some(expires) = asked.expires {
                one.expires = Some(kept_until(expires));
            }
            Ok(Ok(one.expires.unwrap()))
        }
        async fn destroy(&self, id: &Id, _: &mut Call<'_>) -> Written<()> {
            let mut kept = self.0.lock().unwrap();
            let before = kept.len();
            kept.retain(|one| one.id != *id);
            Ok(if kept.len() < before {
                Ok(())
            } else {
                Err(SetError::new(SetError::NOT_FOUND))
            })
        }
    }

    async fn run(kept: &Kept, method: &str, arguments: Value) -> Result<Value, MethodError> {
        let Value::Object(arguments) = arguments else {
            return Err(MethodErrorKind::ServerFail.into());
        };
        let fields = Fields::new(arguments);
        let limits = CoreLimits::default();
        if method == "get" {
            return get(kept, fields, &limits).await;
        }
        let budget = MemoryBudget::new(1 << 20);
        let mut meter = Meter::new(budget.reservation(MemoryClass::Read, 1 << 20));
        let session = opened(&server(Vec::new())).await;
        let mut created = CreatedIds::default();
        let mut call = Call::new(&mut meter, &mut created, &session);
        set(kept, fields, &limits, &mut call).await
    }

    fn asked(expires: &str) -> Value {
        json!({
            "deviceClientId": "a889-ffea-910", "url": "https://example.com/push/?device=X8980fc",
            "keys": {
                "p256dh": "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
                "auth": "BTBZMqHH6r4Tts7J_aSIgg"
            },
            "expires": expires, "types": null
        })
    }

    #[tokio::test]
    async fn a_subscription_lives_without_account_or_state() {
        let kept = Kept::default();
        let later = "2024-07-31T00:00:00Z";
        // Exemple de la RFC 8620 §7.2.2
        let made = run(&kept, "set", json!({ "create": { "4f29": asked(later) } }));
        let made = made.await.unwrap();
        let expected = json!({ "4f29": { "id": "P0", "expires": later } });
        assert_eq!(made["created"], expected);
        for absent in ["accountId", "oldState", "newState"] {
            assert_eq!(made.get(absent), None, "{absent}");
        }
        let update = |change: Value| run(&kept, "set", json!({ "update": { "P0": change } }));
        let wrong = update(json!({ "verificationCode": "faux" })).await.unwrap();
        let named = &wrong["notUpdated"]["P0"];
        assert_eq!(named["properties"], json!(["verificationCode"]));
        let proved = update(json!({ "verificationCode": "bon" })).await.unwrap();
        assert_eq!(proved["updated"], json!({ "P0": null }));
        // Ramenée : rendue
        let far = update(json!({ "expires": "2030-01-01T00:00:00Z" }));
        assert_eq!(
            far.await.unwrap()["updated"],
            json!({ "P0": { "expires": LAST } })
        );
        for (fixed, value) in [
            ("url", json!("https://autre.example/")),
            ("keys", json!(null)),
            ("deviceClientId", json!("autre")),
        ] {
            let refused = update(json!({ fixed: value })).await.unwrap();
            let named = &refused["notUpdated"]["P0"];
            if fixed == "keys" {
                // Absente des propriétés rendues, donc déjà nulle pour le client
                assert_eq!(refused["updated"], json!({ "P0": null }));
            } else {
                assert_eq!(named["properties"], json!([fixed]));
            }
        }
        let gone = json!({ "update": { "P0": {}, "P9": {} }, "destroy": ["P0", "P8"] });
        let gone = run(&kept, "set", gone).await.unwrap();
        assert_eq!(gone["destroyed"], json!(["P0"]));
        assert_eq!(gone["notUpdated"]["P0"]["type"], "willDestroy");
        assert_eq!(gone["notUpdated"]["P9"]["type"], "notFound");
        assert_eq!(gone["notDestroyed"]["P8"]["type"], "notFound");
    }

    #[tokio::test]
    async fn the_address_is_never_given_back() {
        let kept = Kept::default();
        run(&kept, "set", json!({ "create": { "a": asked(LAST) } }))
            .await
            .unwrap();
        let all = run(&kept, "get", json!({ "ids": null })).await.unwrap();
        assert_eq!(
            all,
            json!({
                "list": [{ "id": "P0", "deviceClientId": "a889-ffea-910", "verificationCode": null, "expires": LAST, "types": null }],
                "notFound": []
            })
        );
        let some = json!({ "ids": ["P0", "P1"], "properties": ["expires"] });
        assert_eq!(
            run(&kept, "get", some).await.unwrap(),
            json!({ "list": [{ "id": "P0", "expires": LAST }], "notFound": ["P1"] })
        );
        for secret in ["url", "keys"] {
            let refused = run(&kept, "get", json!({ "properties": ["id", secret] })).await;
            assert_eq!(refused.unwrap_err().kind, MethodErrorKind::Forbidden);
        }
        for (method, arguments) in [
            ("get", json!({ "accountId": "a" })),
            ("set", json!({ "accountId": "a" })),
            ("set", json!({ "ifInState": "1" })),
        ] {
            let refused = run(&kept, method, arguments).await.unwrap_err();
            assert_eq!(refused.kind, MethodErrorKind::InvalidArguments);
        }
    }

    #[test]
    fn types_are_written_back() {
        let only = PushTypes::from_names(Some(vec!["Email".into()])).unwrap();
        assert_eq!(only.names(), Some(vec!["Email".to_owned()]));
        assert_eq!(PushTypes::All.names(), None);
    }
}
