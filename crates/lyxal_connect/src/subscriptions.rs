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
//! Pour le lot B (plan §5.4 ; forme écrite d'après la documentation publique des fournisseurs,
//! confirmée à la PR B qui ajoute leurs connecteurs : `github_hook` en B1, `brevo_webhook` en B2,
//! les trois autres en B3) :
//!
//! * `github_hook` : crochet d'un dépôt ou d'une organisation (`POST <path>`, `path` des options,
//!   `:owner` et `:repo` ou `:org` de la configuration ; secret de signature dans
//!   `config.secret`), secret changé par `PATCH`, supprimé par `DELETE <path>/<id>` ;
//! * `shopify_webhook_subscription` : mutation GraphQL `webhookSubscriptionCreate` (sujet de la
//!   configuration ou des options, adresse dans `uri` : `callbackUrl` est déprécié en 2026-10),
//!   suppression par `webhookSubscriptionDelete` ; le secret est celui de l'application, jamais
//!   envoyé (forme corrigée en B3 sur le schéma de Shopify) ;
//! * `brevo_webhook` : `POST webhooks` (adresse, événements, sorte ; réponse `201` `{ id }`),
//!   jeton porteur rendu par Brevo dans `Authorization` (`auth { type: bearer, token }`), changé
//!   par `PUT webhooks/<id>` (sans sorte, `204`), supprimé par `DELETE webhooks/<id>` (forme
//!   confirmée en B2 sur la spécification de Brevo) ;
//! * `qonto_webhook_subscription`, `pennylane_webhook_subscription` : `POST <path>` (adresse,
//!   sortes d'événements : `types` pour Qonto, `events` pour Pennylane), secret de signature rendu
//!   une seule fois par le fournisseur, supprimé par `DELETE <path>/<id>` ; chemin par défaut
//!   `v2/webhook_subscriptions` pour Qonto (adresse de base à la racine de l'hôte), corrigé en B3,
//!   `webhook_subscriptions` pour Pennylane, confirmé en B3 (forme vérifiée sur les
//!   spécifications et guides des deux fournisseurs).
//!
//! Rotation du secret de signature (plan §5.4, [`rotate`]) : un schéma qui porte le secret chez le
//! fournisseur le reçoit à nouveau — canal Google et abonnement Microsoft recréés, crochet GitHub
//! et webhook Brevo modifiés en place ; un schéma dont le fournisseur rend le secret (Stripe,
//! Qonto, Pennylane) est recréé ; Shopify n'a rien à changer chez le fournisseur. Un abonnement
//! recréé garde l'ancien jusqu'à la fin du chevauchement, où la tâche `connect.purge` le supprime
//! (décision du CTO du 2026-12-02).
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
use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID, OUTCOME_UNKNOWN};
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
    GithubHook,
    Shopify,
    Brevo,
    Qonto,
    Pennylane,
}

/// Abonnement recréé ou modifié par une rotation du secret de signature.
pub struct Rotated {
    /// Abonnement chez le fournisseur après la rotation.
    pub outcome: SubscriptionOutcome,
    /// Vrai si l'abonnement est nouveau : l'ancien est gardé jusqu'à la fin du chevauchement,
    /// puis supprimé par la tâche `connect.purge`.
    pub replaced: bool,
}

/// Vrai si le schéma envoie le secret de signature au fournisseur (une rotation le lui renvoie).
pub(crate) fn carries_secret(subscription: &str) -> bool {
    matches!(
        subscription,
        "google_watch" | "ms_graph_subscription" | "github_hook" | "brevo_webhook"
    )
}

/// Vrai si une rotation modifie l'abonnement en place chez le fournisseur (crochet GitHub,
/// webhook Brevo) : écriture idempotente du nouveau secret, rejouable, dont l'issue peut rester
/// inconnue ([`OUTCOME_UNKNOWN`]).
pub(crate) fn rewrites_in_place(subscription: &str) -> bool {
    matches!(subscription, "github_hook" | "brevo_webhook")
}

/// Vrai si l'échec d'une écriture chez le fournisseur laisse son issue inconnue (délai dépassé,
/// échange interrompu, réponse `5xx` à une écriture) : le fournisseur a pu l'appliquer.
pub(crate) fn outcome_unknown(error: &ConnectError) -> bool {
    error.code() == OUTCOME_UNKNOWN
}

impl Scheme {
    fn of(target: &WebhookCallTarget) -> ConnectResult<(Self, Value, Value)> {
        let trigger = target.trigger.clone().into_json_value();
        let config = target.config.clone().into_json_value();
        let scheme = match trigger.get("subscription").and_then(Value::as_str) {
            Some("google_watch") => Self::GoogleWatch,
            Some("ms_graph_subscription") => Self::MsGraph,
            Some("stripe_webhook_endpoint") => Self::StripeEndpoint,
            Some("github_hook") => Self::GithubHook,
            Some("shopify_webhook_subscription") => Self::Shopify,
            Some("brevo_webhook") => Self::Brevo,
            Some("qonto_webhook_subscription") => Self::Qonto,
            Some("pennylane_webhook_subscription") => Self::Pennylane,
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

/// Refus d'une écriture en place (rotation) : réponse `5xx` à une écriture, issue inconnue
/// ([`OUTCOME_UNKNOWN`], le fournisseur a pu l'appliquer) ; sinon [`refused`].
fn refused_in_place(response: &OutboundResponse) -> ConnectError {
    if response.outcome_unknown {
        return ConnectError::refused(
            OUTCOME_UNKNOWN,
            format!("statut {} du fournisseur, issue inconnue", response.status),
        );
    }
    refused(response)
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
        trailing_slash: false,
        url: None,
        base_url: None,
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
        Scheme::GithubHook => {
            let secret = secret.ok_or_else(|| invalid("secret du crochet absent"))?;
            github_create(client, prepared, &trigger, &config, address, secret).await
        }
        Scheme::Shopify => shopify_create(client, prepared, &trigger, &config, address).await,
        Scheme::Brevo => {
            let secret = secret.ok_or_else(|| invalid("jeton du webhook absent"))?;
            brevo_write(client, prepared, &trigger, &config, address, secret, None).await
        }
        Scheme::Qonto | Scheme::Pennylane => {
            provider_create(client, prepared, scheme, &trigger, &config, address).await
        }
    }
}

/// Rotation du secret de signature chez le fournisseur ([`Rotated`]) : `secret` est le nouveau
/// secret (aucun pour un schéma dont le fournisseur rend le secret).
pub(crate) async fn rotate(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    target: &WebhookCallTarget,
    address: &str,
    secret: Option<&SecretString>,
    now: i64,
) -> ConnectResult<Rotated> {
    let (scheme, trigger, config) = Scheme::of(target)?;
    let same = |outcome: SubscriptionOutcome| Rotated {
        outcome,
        replaced: false,
    };
    match scheme {
        Scheme::GithubHook => {
            let secret = secret.ok_or_else(|| invalid("secret du crochet absent"))?;
            let id = target
                .subscription_id
                .clone()
                .ok_or_else(|| invalid("crochet absent"))?;
            let mut hook_path = path(&trigger, "path", &config)?;
            hook_path.push(id.clone());
            let response = client
                .call_scheme(
                    prepared,
                    &json_request(
                        "PATCH",
                        hook_path,
                        Some(json!({ "config": github_config(address, secret) })),
                    ),
                    Effect::Write,
                )
                .await?;
            if !success(&response) {
                return Err(refused_in_place(&response));
            }
            Ok(same(SubscriptionOutcome {
                subscription_id: Some(id),
                resource: None,
                expires_at: None,
                provider_secret: None,
            }))
        }
        Scheme::Brevo => {
            let secret = secret.ok_or_else(|| invalid("jeton du webhook absent"))?;
            let id = target
                .subscription_id
                .clone()
                .ok_or_else(|| invalid("webhook absent"))?;
            Ok(same(
                brevo_write(
                    client,
                    prepared,
                    &trigger,
                    &config,
                    address,
                    secret,
                    Some(id),
                )
                .await?,
            ))
        }
        Scheme::Shopify => Ok(same(SubscriptionOutcome {
            subscription_id: target.subscription_id.clone(),
            resource: target.subscription_resource.clone(),
            expires_at: None,
            provider_secret: None,
        })),
        // Nouvel abonnement (nouveau secret porté, ou rendu par le fournisseur) ; l'ancien est
        // gardé jusqu'à la fin du chevauchement, puis supprimé par connect.purge
        _ => Ok(Rotated {
            outcome: create(client, prepared, target, address, secret, now).await?,
            replaced: true,
        }),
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
        // Sans échéance chez le fournisseur : rien à renouveler
        Scheme::StripeEndpoint
        | Scheme::GithubHook
        | Scheme::Shopify
        | Scheme::Brevo
        | Scheme::Qonto
        | Scheme::Pennylane => Ok(SubscriptionOutcome {
            subscription_id: target.subscription_id.clone(),
            resource: target.subscription_resource.clone(),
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
        Scheme::GithubHook | Scheme::Brevo | Scheme::Qonto | Scheme::Pennylane => {
            let mut hook_path = scheme_path(scheme, &trigger, &config)?;
            hook_path.push(id);
            json_request("DELETE", hook_path, None)
        }
        Scheme::Shopify => {
            return shopify_delete(client, prepared, &trigger, &config, &id).await;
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
        trailing_slash: false,
        url: None,
        base_url: None,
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

/// Chemin des abonnements d'un schéma : `path` des options (segments `:nom` de la
/// configuration), sinon le chemin par défaut du fournisseur.
fn scheme_path(scheme: Scheme, trigger: &Value, config: &Value) -> ConnectResult<Vec<String>> {
    if options(trigger).get("path").is_some() {
        return path(trigger, "path", config);
    }
    let default: &[&str] = match scheme {
        Scheme::Brevo => &["webhooks"],
        // Qonto : adresse de base à la racine de l'hôte, version dans le chemin ; Pennylane :
        // adresse de base qui porte déjà /api/external/v2
        Scheme::Qonto => &["v2", "webhook_subscriptions"],
        Scheme::Pennylane => &["webhook_subscriptions"],
        Scheme::Shopify => &["graphql.json"],
        _ => return Err(invalid("chemin de l'abonnement absent des options")),
    };
    Ok(default.iter().map(|s| (*s).to_string()).collect())
}

/// Événements demandés : `events` de la configuration, sinon `events` des options.
fn events(trigger: &Value, config: &Value) -> Vec<String> {
    config
        .get("events")
        .or_else(|| options(trigger).get("events"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Texte d'un identifiant rendu (texte ou nombre) au premier pointeur présent.
fn id_at(body: &Value, pointers: &[&str]) -> Option<String> {
    pointers
        .iter()
        .find_map(|pointer| match body.pointer(pointer) {
            Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
            Some(Value::Number(number)) => Some(number.to_string()),
            _ => None,
        })
}

fn github_config(address: &str, secret: &SecretString) -> Value {
    json!({
        "url": address,
        "content_type": "json",
        "secret": secret.expose_secret(),
        "insecure_ssl": "0",
    })
}

async fn github_create(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    trigger: &Value,
    config: &Value,
    address: &str,
    secret: &SecretString,
) -> ConnectResult<SubscriptionOutcome> {
    let mut wanted = events(trigger, config);
    if wanted.is_empty() {
        wanted.push("push".to_string());
    }
    let body = json!({
        "name": "web",
        "active": true,
        "events": wanted,
        "config": github_config(address, secret),
    });
    let response = client
        .call_scheme(
            prepared,
            &json_request(
                "POST",
                scheme_path(Scheme::GithubHook, trigger, config)?,
                Some(body),
            ),
            Effect::Write,
        )
        .await?;
    if !success(&response) {
        return Err(refused(&response));
    }
    let body = json_body(&response)?;
    Ok(SubscriptionOutcome {
        subscription_id: id_at(&body, &["/id"]),
        resource: None,
        expires_at: None,
        provider_secret: None,
    })
}

/// Requête GraphQL d'une mutation de l'API d'administration de Shopify.
fn shopify_request(
    trigger: &Value,
    config: &Value,
    query: &str,
    variables: Value,
) -> ConnectResult<RequestDescription> {
    Ok(json_request(
        "POST",
        scheme_path(Scheme::Shopify, trigger, config)?,
        Some(json!({ "query": query, "variables": variables })),
    ))
}

/// Erreurs d'une réponse GraphQL de Shopify (`errors`, ou `userErrors` de la mutation).
fn shopify_failed(body: &Value, mutation: &str) -> bool {
    let errors = body.get("errors").and_then(Value::as_array);
    let user = body
        .pointer(&format!("/data/{mutation}/userErrors"))
        .and_then(Value::as_array);
    errors.is_some_and(|list| !list.is_empty()) || user.is_some_and(|list| !list.is_empty())
}

async fn shopify_create(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    trigger: &Value,
    config: &Value,
    address: &str,
) -> ConnectResult<SubscriptionOutcome> {
    let topic = config
        .get("topic")
        .or_else(|| options(trigger).get("topic"))
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("sujet de l'abonnement Shopify absent"))?;
    let request = shopify_request(
        trigger,
        config,
        "mutation lyxalWebhookCreate($topic: WebhookSubscriptionTopic!, $subscription: WebhookSubscriptionInput!) { webhookSubscriptionCreate(topic: $topic, webhookSubscription: $subscription) { webhookSubscription { id } userErrors { field message } } }",
        json!({ "topic": topic, "subscription": { "uri": address, "format": "JSON" } }),
    )?;
    let response = client
        .call_scheme(prepared, &request, Effect::Write)
        .await?;
    if !success(&response) {
        return Err(refused(&response));
    }
    let body = json_body(&response)?;
    if shopify_failed(&body, "webhookSubscriptionCreate") {
        return Err(ConnectError::refused(
            SUBSCRIPTION_FAILED,
            "abonnement refusé par Shopify",
        ));
    }
    Ok(SubscriptionOutcome {
        subscription_id: id_at(
            &body,
            &["/data/webhookSubscriptionCreate/webhookSubscription/id"],
        ),
        resource: None,
        expires_at: None,
        provider_secret: None,
    })
}

async fn shopify_delete(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    trigger: &Value,
    config: &Value,
    id: &str,
) -> ConnectResult<()> {
    let request = shopify_request(
        trigger,
        config,
        "mutation lyxalWebhookDelete($id: ID!) { webhookSubscriptionDelete(id: $id) { deletedWebhookSubscriptionId userErrors { field message } } }",
        json!({ "id": id }),
    )?;
    let response = client
        .call_scheme(prepared, &request, Effect::Write)
        .await?;
    if response.status == 404 {
        return Ok(());
    }
    if !success(&response) {
        return Err(refused(&response));
    }
    if shopify_failed(&json_body(&response)?, "webhookSubscriptionDelete") {
        return Err(ConnectError::refused(
            SUBSCRIPTION_FAILED,
            "suppression refusée par Shopify",
        ));
    }
    Ok(())
}

/// Webhook Brevo créé (`id` absent) ou modifié (`PUT`, rotation du jeton).
async fn brevo_write(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    trigger: &Value,
    config: &Value,
    address: &str,
    secret: &SecretString,
    id: Option<String>,
) -> ConnectResult<SubscriptionOutcome> {
    let wanted = events(trigger, config);
    if wanted.is_empty() {
        return Err(invalid("événements du webhook Brevo absents"));
    }
    let mut body = json!({
        "url": address,
        "description": "Lyxal (lyxal_connect)",
        "events": wanted,
        "auth": { "type": "bearer", "token": secret.expose_secret() },
    });
    let mut hook_path = scheme_path(Scheme::Brevo, trigger, config)?;
    let method = match &id {
        Some(id) => {
            hook_path.push(id.clone());
            "PUT"
        }
        None => {
            let kind = config
                .get("type")
                .or_else(|| options(trigger).get("type"))
                .and_then(Value::as_str)
                .unwrap_or("transactional");
            body["type"] = json!(kind);
            "POST"
        }
    };
    let response = client
        .call_scheme(
            prepared,
            &json_request(method, hook_path, Some(body)),
            Effect::Write,
        )
        .await?;
    if !success(&response) {
        return Err(if id.is_some() {
            refused_in_place(&response)
        } else {
            refused(&response)
        });
    }
    let subscription_id = match id {
        Some(id) => Some(id),
        None => id_at(&json_body(&response)?, &["/id"]),
    };
    Ok(SubscriptionOutcome {
        subscription_id,
        resource: None,
        expires_at: None,
        provider_secret: None,
    })
}

/// Abonnement dont le fournisseur rend le secret de signature (Qonto, Pennylane).
async fn provider_create(
    client: &ConnectClient,
    prepared: &OperationPrepared,
    scheme: Scheme,
    trigger: &Value,
    config: &Value,
    address: &str,
) -> ConnectResult<SubscriptionOutcome> {
    let wanted = events(trigger, config);
    if wanted.is_empty() {
        return Err(invalid("événements de l'abonnement absents"));
    }
    let body = match scheme {
        Scheme::Qonto => json!({ "callback_url": address, "types": wanted }),
        _ => json!({ "callback_url": address, "events": wanted }),
    };
    let response = client
        .call_scheme(
            prepared,
            &json_request("POST", scheme_path(scheme, trigger, config)?, Some(body)),
            Effect::Write,
        )
        .await?;
    if !success(&response) {
        return Err(refused(&response));
    }
    let body = json_body(&response)?;
    let secret = id_at(
        &body,
        &["/secret", "/webhook_subscription/secret", "/data/secret"],
    )
    .ok_or_else(|| ConnectError::refused(SUBSCRIPTION_FAILED, "secret de l'abonnement absent"))?;
    Ok(SubscriptionOutcome {
        subscription_id: id_at(&body, &["/id", "/webhook_subscription/id", "/data/id"]),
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

    #[test]
    fn lot_b_schemes_have_default_paths_and_read_identifiers() {
        let none = json!({});
        assert_eq!(
            scheme_path(Scheme::Brevo, &none, &none).expect("chemin"),
            vec!["webhooks"]
        );
        assert_eq!(
            scheme_path(Scheme::Qonto, &none, &none).expect("chemin"),
            vec!["v2", "webhook_subscriptions"]
        );
        assert_eq!(
            scheme_path(Scheme::Pennylane, &none, &none).expect("chemin"),
            vec!["webhook_subscriptions"]
        );
        assert!(scheme_path(Scheme::GithubHook, &none, &none).is_err());
        let github =
            json!({ "subscription_options": { "path": ["repos", ":owner", ":repo", "hooks"] } });
        assert_eq!(
            scheme_path(
                Scheme::GithubHook,
                &github,
                &json!({ "owner": "lyxal", "repo": "os" })
            )
            .expect("chemin"),
            vec!["repos", "lyxal", "os", "hooks"]
        );
        assert_eq!(id_at(&json!({ "id": 42 }), &["/id"]).as_deref(), Some("42"));
        assert_eq!(
            id_at(
                &json!({ "webhook_subscription": { "id": "w1" } }),
                &["/id", "/webhook_subscription/id"]
            )
            .as_deref(),
            Some("w1")
        );
        assert_eq!(
            events(
                &json!({ "subscription_options": { "events": ["a"] } }),
                &json!({ "events": ["b"] })
            ),
            vec!["b"]
        );
        assert!(carries_secret("github_hook") && carries_secret("google_watch"));
        assert!(
            !carries_secret("stripe_webhook_endpoint")
                && !carries_secret("shopify_webhook_subscription")
        );
        assert!(shopify_failed(
            &json!({ "data": { "m": { "userErrors": [{ "message": "x" }] } } }),
            "m"
        ));
        assert!(!shopify_failed(
            &json!({ "data": { "m": { "userErrors": [] } } }),
            "m"
        ));
    }
}
