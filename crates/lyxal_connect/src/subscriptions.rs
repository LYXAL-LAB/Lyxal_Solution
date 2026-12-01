//! Cycle de vie d'un abonnement chez le fournisseur (schémas spéciaux de la
//! liste fermée [`crate::schemes::SUBSCRIPTION`]) : création, renouvellement et suppression, écrits
//! une fois en Rust parce qu'ils portent le secret de signature (jeton du canal Google,
//! `clientState` Microsoft) ou en reçoivent un (secret `whsec_…` d'un point d'arrivée Stripe,
//! rendu une seule fois) : ce secret ne passe donc jamais par une fonction SurrealQL.
//!
//! * `google_watch` : canal `watch` (`POST <path>` du déclencheur, segments `:nom` remplacés par
//!   la configuration du point d'arrivée) ; un canal ne se prolonge pas : il est recréé (nouvel
//!   identifiant, même adresse et même jeton) puis l'ancien est arrêté (`stop_path`) ;
//! * `ms_graph_subscription` : `POST subscriptions` (ressource, sortes de changement, adresse
//!   des notifications et du cycle de vie, `clientState`), prolongé par `PATCH` ; un abonnement
//!   disparu chez Microsoft (`404`, ou `subscriptionRemoved`) est recréé ;
//! * `stripe_webhook_endpoint` : `POST webhook_endpoints` (adresse, événements de la
//!   configuration ou des options), secret rendu une seule fois ; jamais renouvelé (pas
//!   d'échéance) ; suppression par `DELETE`.
//!
//! Chaque requête part par [`ConnectClient::call_scheme`] (destination déclarée par les données
//! du connecteur, secret de la connexion appliqué au dernier moment, `lyxal_outbound`). Un refus
//! du fournisseur donne `CONNECT_WEBHOOK_SUBSCRIPTION_FAILED` avec le seul statut HTTP.

use std::collections::BTreeMap;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, SecondsFormat, Utc};
use lyxal_crypto::SecretString;
use lyxal_outbound::{Effect, OutboundResponse};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};

use crate::client::ConnectClient;
use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID};
use crate::models::{OperationPrepared, WebhookCallTarget};
use crate::request::{RequestBody, RequestDescription};

/// Abonnement refusé ou illisible chez le fournisseur.
pub const SUBSCRIPTION_FAILED: &str = "CONNECT_WEBHOOK_SUBSCRIPTION_FAILED";

/// Ce qu'un abonnement créé ou renouvelé rend.
pub struct SubscriptionOutcome {
    /// Identifiant de l'abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Ressource de l'abonnement (`resourceId` d'un canal Google).
    pub resource: Option<String>,
    /// Échéance (secondes Unix), si le fournisseur en donne une.
    pub expires_at: Option<i64>,
    /// Secret de signature rendu une seule fois par le fournisseur (Stripe).
    pub provider_secret: Option<SecretString>,
}

impl std::fmt::Debug for SubscriptionOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionOutcome")
            .field("subscription_id", &self.subscription_id)
            .field("resource", &self.resource)
            .field("expires_at", &self.expires_at)
            .field(
                "provider_secret",
                &self.provider_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

/// Schéma d'abonnement de la liste fermée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scheme {
    GoogleWatch,
    MsGraph,
    StripeEndpoint,
}

impl Scheme {
    fn of(target: &WebhookCallTarget) -> ConnectResult<(Self, Value, Value)> {
        let trigger = target.trigger.clone().into_json_value();
        let config = target.config.clone().into_json_value();
        let scheme = match trigger.get("subscription").and_then(Value::as_str) {
            Some("google_watch") => Self::GoogleWatch,
            Some("ms_graph_subscription") => Self::MsGraph,
            Some("stripe_webhook_endpoint") => Self::StripeEndpoint,
            _ => {
                return Err(ConnectError::refused(
                    DEFINITION_INVALID,
                    "schéma d'abonnement inconnu du binaire",
                ))
            }
        };
        Ok((scheme, trigger, config))
    }
}

fn invalid(detail: &str) -> ConnectError {
    ConnectError::refused(DEFINITION_INVALID, detail.to_string())
}

fn refused(response: &OutboundResponse) -> ConnectError {
    ConnectError::refused(
        SUBSCRIPTION_FAILED,
        format!("statut {} du fournisseur", response.status),
    )
}

fn success(response: &OutboundResponse) -> bool {
    (200..300).contains(&response.status)
}

fn json_body(response: &OutboundResponse) -> ConnectResult<Value> {
    serde_json::from_slice(response.body.as_deref().unwrap_or_default())
        .map_err(|_| ConnectError::refused(SUBSCRIPTION_FAILED, "réponse du fournisseur illisible"))
}

fn text(value: &Value, name: &str) -> Option<String> {
    value.get(name).and_then(Value::as_str).map(str::to_string)
}

fn options(trigger: &Value) -> &Value {
    trigger.get("subscription_options").unwrap_or(&Value::Null)
}

fn ttl(trigger: &Value, default: i64) -> i64 {
    options(trigger)
        .get("ttl_seconds")
        .and_then(Value::as_i64)
        .filter(|seconds| *seconds > 0)
        .unwrap_or(default)
}

/// Segments d'un chemin des options ; `:nom` est remplacé par la valeur `nom` de la
/// configuration du point d'arrivée (texte, validé par le schéma `config` du déclencheur).
fn path(trigger: &Value, name: &str, config: &Value) -> ConnectResult<Vec<String>> {
    let segments = options(trigger)
        .get(name)
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("chemin de l'abonnement absent des options"))?;
    segments
        .iter()
        .map(|segment| {
            let segment = segment
                .as_str()
                .ok_or_else(|| invalid("segment de chemin non textuel"))?;
            match segment.strip_prefix(':') {
                Some(key) => config
                    .get(key)
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string)
                    .ok_or_else(|| invalid("valeur de configuration absente du chemin")),
                None => Ok(segment.to_string()),
            }
        })
        .collect()
}

fn json_request(method: &str, path: Vec<String>, body: Option<Value>) -> RequestDescription {
    RequestDescription {
        method: method.to_string(),
        path,
        url: None,
        query: Vec::new(),
        headers: vec![("accept".to_string(), "application/json".to_string())],
        body: body.map(RequestBody::Json),
        authenticated: true,
    }
}

/// Date RFC 3339 (UTC, secondes) de secondes Unix.
fn rfc3339(seconds: i64) -> ConnectResult<String> {
    DateTime::<Utc>::from_timestamp(seconds, 0)
        .map(|date| date.to_rfc3339_opts(SecondsFormat::Secs, true))
        .ok_or_else(|| invalid("échéance hors des dates"))
}

/// Secondes Unix d'une date RFC 3339 rendue par le fournisseur.
fn unix_of_rfc3339(text: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|date| date.timestamp())
}

/// Identifiant d'un canal Google (`[A-Za-z0-9_-]`, 24 caractères), tiré par `OsRng`.
fn channel_id() -> String {
    let mut bytes = [0u8; 18];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Crée l'abonnement d'un point d'arrivée chez le fournisseur : adresse publique `address`,
/// secret de signature `secret` (jeton du canal, `clientState` ; aucun pour Stripe, qui en rend
/// un), échéance demandée `now + ttl`.
pub(crate) async fn create(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    target: &WebhookCallTarget,
    address: &str,
    secret: Option<&SecretString>,
    now: i64,
) -> ConnectResult<SubscriptionOutcome> {
    let (scheme, trigger, config) = Scheme::of(target)?;
    match scheme {
        Scheme::GoogleWatch => {
            let secret = secret.ok_or_else(|| invalid("jeton du canal absent"))?;
            google_watch(client, prepared, &trigger, &config, address, secret).await
        }
        Scheme::MsGraph => {
            let secret = secret.ok_or_else(|| invalid("clientState absent"))?;
            graph_create(client, prepared, &trigger, address, secret, now).await
        }
        Scheme::StripeEndpoint => stripe_create(client, prepared, &trigger, &config, address).await,
    }
}

/// Renouvelle l'abonnement d'un point d'arrivée avant son échéance (ou à la demande du
/// fournisseur) : canal Google recréé puis l'ancien arrêté au mieux ; abonnement Microsoft
/// prolongé, recréé s'il a disparu ; point Stripe : rien à renouveler.
pub(crate) async fn renew(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    target: &WebhookCallTarget,
    address: &str,
    secret: &SecretString,
    now: i64,
) -> ConnectResult<SubscriptionOutcome> {
    let (scheme, trigger, config) = Scheme::of(target)?;
    match scheme {
        Scheme::GoogleWatch => {
            let created =
                google_watch(client, prepared, &trigger, &config, address, secret).await?;
            if let Err(error) = delete(client, prepared, target).await {
                // L'ancien canal s'éteint de lui-même à son échéance ; ses notifications
                // portent l'ancien identifiant, encore reçues jusque-là
                tracing::warn!(code = %error.code(), "ancien canal Google non arrêté");
            }
            Ok(created)
        }
        Scheme::MsGraph => {
            let Some(id) = target.subscription_id.clone() else {
                return graph_create(client, prepared, &trigger, address, secret, now).await;
            };
            let expires = now + ttl(&trigger, 3 * 24 * 3600);
            let response = client
                .call_scheme(
                    prepared,
                    &json_request(
                        "PATCH",
                        vec!["subscriptions".to_string(), id.clone()],
                        Some(json!({ "expirationDateTime": rfc3339(expires)? })),
                    ),
                    Effect::Write,
                )
                .await?;
            if response.status == 404 {
                // Abonnement retiré chez Microsoft (subscriptionRemoved) : recréé
                return graph_create(client, prepared, &trigger, address, secret, now).await;
            }
            if !success(&response) {
                return Err(refused(&response));
            }
            let body = json_body(&response)?;
            Ok(SubscriptionOutcome {
                subscription_id: Some(id),
                resource: None,
                expires_at: text(&body, "expirationDateTime")
                    .and_then(|date| unix_of_rfc3339(&date))
                    .or(Some(expires)),
                provider_secret: None,
            })
        }
        Scheme::StripeEndpoint => Ok(SubscriptionOutcome {
            subscription_id: target.subscription_id.clone(),
            resource: None,
            expires_at: None,
            provider_secret: None,
        }),
    }
}

/// Supprime l'abonnement d'un point d'arrivée chez le fournisseur (déjà absent : réussi).
pub(crate) async fn delete(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    target: &WebhookCallTarget,
) -> ConnectResult<()> {
    let (scheme, trigger, config) = Scheme::of(target)?;
    let Some(id) = target.subscription_id.clone() else {
        return Ok(());
    };
    let request = match scheme {
        Scheme::GoogleWatch => json_request(
            "POST",
            path(&trigger, "stop_path", &config)?,
            Some(json!({ "id": id, "resourceId": target.subscription_resource })),
        ),
        Scheme::MsGraph => json_request("DELETE", vec!["subscriptions".to_string(), id], None),
        Scheme::StripeEndpoint => {
            json_request("DELETE", vec!["webhook_endpoints".to_string(), id], None)
        }
    };
    let response = client
        .call_scheme(prepared, &request, Effect::Write)
        .await?;
    if success(&response) || response.status == 404 {
        Ok(())
    } else {
        Err(refused(&response))
    }
}

async fn google_watch(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    trigger: &Value,
    config: &Value,
    address: &str,
    secret: &SecretString,
) -> ConnectResult<SubscriptionOutcome> {
    let body = json!({
        "id": channel_id(),
        "type": "web_hook",
        "address": address,
        "token": secret.expose_secret(),
        "params": { "ttl": ttl(trigger, 7 * 24 * 3600).to_string() },
    });
    let response = client
        .call_scheme(
            prepared,
            &json_request("POST", path(trigger, "path", config)?, Some(body)),
            Effect::Write,
        )
        .await?;
    if !success(&response) {
        return Err(refused(&response));
    }
    let body = json_body(&response)?;
    // Échéance en millisecondes Unix, rendue en texte
    let expires_at = body
        .get("expiration")
        .and_then(|value| {
            value
                .as_str()
                .and_then(|text| text.parse::<i64>().ok())
                .or_else(|| value.as_i64())
        })
        .map(|milliseconds| milliseconds / 1000);
    Ok(SubscriptionOutcome {
        subscription_id: text(&body, "id"),
        resource: text(&body, "resourceId"),
        expires_at,
        provider_secret: None,
    })
}

async fn graph_create(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    trigger: &Value,
    address: &str,
    secret: &SecretString,
    now: i64,
) -> ConnectResult<SubscriptionOutcome> {
    let options = options(trigger);
    let resource = options
        .get("resource")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("ressource de l'abonnement absente des options"))?;
    let change_type = options
        .get("change_type")
        .and_then(Value::as_str)
        .unwrap_or("created");
    let expires = now + ttl(trigger, 3 * 24 * 3600);
    let body = json!({
        "changeType": change_type,
        "notificationUrl": address,
        "lifecycleNotificationUrl": address,
        "resource": resource,
        "expirationDateTime": rfc3339(expires)?,
        "clientState": secret.expose_secret(),
    });
    let response = client
        .call_scheme(
            prepared,
            &json_request("POST", vec!["subscriptions".to_string()], Some(body)),
            Effect::Write,
        )
        .await?;
    if !success(&response) {
        return Err(refused(&response));
    }
    let body = json_body(&response)?;
    Ok(SubscriptionOutcome {
        subscription_id: text(&body, "id"),
        resource: None,
        expires_at: text(&body, "expirationDateTime")
            .and_then(|date| unix_of_rfc3339(&date))
            .or(Some(expires)),
        provider_secret: None,
    })
}

async fn stripe_create(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    trigger: &Value,
    config: &Value,
    address: &str,
) -> ConnectResult<SubscriptionOutcome> {
    let events: Vec<String> = config
        .get("events")
        .or_else(|| options(trigger).get("enabled_events"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if events.is_empty() {
        return Err(invalid("événements du point d'arrivée Stripe absents"));
    }
    let mut form = BTreeMap::new();
    form.insert("url".to_string(), address.to_string());
    form.insert(
        "description".to_string(),
        "Lyxal (lyxal_connect)".to_string(),
    );
    for (index, event) in events.iter().enumerate() {
        form.insert(format!("enabled_events[{index}]"), event.clone());
    }
    let request = RequestDescription {
        method: "POST".to_string(),
        path: vec!["webhook_endpoints".to_string()],
        url: None,
        query: Vec::new(),
        headers: vec![("accept".to_string(), "application/json".to_string())],
        body: Some(RequestBody::Form(form)),
        authenticated: true,
    };
    let response = client
        .call_scheme(prepared, &request, Effect::Write)
        .await?;
    if !success(&response) {
        return Err(refused(&response));
    }
    let body = json_body(&response)?;
    let secret = text(&body, "secret")
        .filter(|secret| !secret.is_empty())
        .ok_or_else(|| {
            ConnectError::refused(SUBSCRIPTION_FAILED, "secret du point d'arrivée absent")
        })?;
    Ok(SubscriptionOutcome {
        subscription_id: text(&body, "id"),
        resource: None,
        expires_at: None,
        provider_secret: Some(
            SecretString::new(secret)
                .map_err(|_| ConnectError::refused(SUBSCRIPTION_FAILED, "secret trop long"))?,
        ),
    })
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_written_and_read_in_rfc3339() {
        assert_eq!(rfc3339(0).expect("date"), "1970-01-01T00:00:00Z");
        assert_eq!(
            unix_of_rfc3339("2026-12-01T10:00:00.1234567Z"),
            Some(1_796_119_200)
        );
        assert_eq!(unix_of_rfc3339("pas une date"), None);
    }

    #[test]
    fn path_placeholders_come_from_the_configuration() {
        let trigger = json!({ "subscription_options": { "path": ["calendars", ":calendar_id", "events", "watch"] } });
        assert_eq!(
            path(&trigger, "path", &json!({ "calendar_id": "a/b" })).expect("chemin"),
            vec!["calendars", "a/b", "events", "watch"]
        );
        assert!(path(&trigger, "path", &json!({})).is_err());
        assert!(path(&trigger, "stop_path", &json!({})).is_err());
        assert_eq!(channel_id().len(), 24);
    }
}
