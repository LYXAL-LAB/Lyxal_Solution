//! Réception des webhooks (plan §9.1, décision L14) : [`WebhookReceiver`], appelé par la route
//! `POST /api/v1/connect/webhooks/<clé>` de l'hôte, sans session.
//!
//! 1. [`WebhookReceiver::open`] : débit par adresse IP de l'expéditeur puis par point d'arrivée
//!    ([`InboundLimiter`]) ; `fn::connect_webhook_resolve` (session système) par l'empreinte
//!    SHA-256 de la clé de l'adresse — clé inconnue, point retiré, expiré ou connexion révoquée :
//!    `404` identique (une seule requête à la base dans tous les cas) ; taille annoncée au-delà
//!    du réglage (`webhook_max_bytes`, 256 Kio par défaut) : `413` avant toute lecture. L'hôte
//!    lit ensuite le corps, borné à cette taille ;
//! 2. [`WebhookReceiver::handle`] : poignée de main `validationToken` de Microsoft (texte, avant
//!    la vérification : Microsoft ne signe pas ce message) ; secret de signature lu dans
//!    `lyxal_secrets` (cache de 60 s par nœud) ; vérification par le schéma nommé du déclencheur
//!    ([`verify`]) — échec : `401` sans détail, compté pour la sonde ([`WebhookStats`]) ; défi
//!    `url_verification` de Slack et message `sync` de Google, servis après la vérification ;
//!    corps lu (objet JSON, ou lot d'éléments au pointeur `items`) ; pour chaque élément :
//!    identifiant de l'événement (pointeur, en-têtes déclarés, sinon empreinte SHA-256),
//!    type, champ de routage d'un webhook d'application, en-têtes gardés ; notifications de
//!    cycle de vie de Microsoft passées à `fn::connect_webhook_lifecycle` ;
//!    `fn::connect_inbox_record` (déduplication, événement `connect.webhook.received`) ; `200`.
//!
//! Aucun traitement métier pendant la requête. Les réponses n'ont pas de corps (sauf poignée de
//! main) ; aucun journal ne porte l'adresse IP complète (réseau masqué par l'hôte), la clé, le
//! corps ni un secret.

pub mod limiter;
pub mod stats;
pub mod verify;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use lyxal_crypto::{sha256_hex, SecretString};
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::{Map, Value};

use crate::credentials::{copy, signing_secret};
use crate::error::ConnectError;
use crate::models::{
    InboxRecordParams, LifecycleEvent, WebhookLifecycleParams, WebhookResolveParams,
    WebhookResolved,
};
use crate::store::ConnectStore;
use crate::tokens::now_unix;

pub use limiter::{InboundLimiter, RateLimits};
pub use stats::{Outcome, WebhookCounts, WebhookStats};
pub use verify::{Refusal, Verification};

/// Chemin des adresses des points d'arrivée sous l'adresse publique de l'hôte.
pub const WEBHOOK_PATH: &str = "/api/v1/connect/webhooks/";
/// Corps refusé (taille dépassée).
pub const TOO_LARGE: &str = "CONNECT_WEBHOOK_TOO_LARGE";
/// Corps illisible ou hors de la forme déclarée par le déclencheur.
pub const BODY_INVALID: &str = "CONNECT_WEBHOOK_BODY_INVALID";
/// Débit dépassé.
pub const RATE_LIMITED: &str = "CONNECT_WEBHOOK_RATE_LIMITED";
/// Durée de vie d'un secret de signature gardé en mémoire.
const SECRET_CACHE: Duration = Duration::from_secs(60);
/// Secrets gardés au plus.
const SECRET_CACHE_ENTRIES: usize = 1024;
/// Longueur maximale d'un défi de poignée de main renvoyé.
const MAX_CHALLENGE: usize = 1024;
/// Éléments d'un lot au plus.
const MAX_ITEMS: usize = 500;
/// Octets au plus des en-têtes gardés d'un message.
const MAX_KEPT_HEADERS: usize = 4096;
/// Longueur maximale d'un identifiant d'événement lu (sinon son empreinte).
const MAX_EVENT_ID: usize = 256;

/// Réponse à l'expéditeur : statut, et corps d'une poignée de main seulement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// Statut HTTP.
    pub status: u16,
    /// Type de contenu du corps.
    pub content_type: Option<&'static str>,
    /// Corps (défi d'une poignée de main), vide sinon.
    pub body: Vec<u8>,
}

impl Reply {
    fn status(status: u16) -> Self {
        Self {
            status,
            content_type: None,
            body: Vec::new(),
        }
    }

    fn text(text: &str) -> Self {
        Self {
            status: 200,
            content_type: Some("text/plain; charset=utf-8"),
            body: text.as_bytes().to_vec(),
        }
    }
}

/// Point d'arrivée trouvé, avant la lecture du corps.
#[derive(Debug, Clone)]
pub struct Opened {
    resolved: WebhookResolved,
    trigger: Value,
    /// Taille maximale du corps, en octets (réglage de l'organisation).
    pub max_bytes: usize,
}

/// Message reçu, corps lu.
#[derive(Debug, Clone, Default)]
pub struct Incoming {
    /// En-têtes (noms en minuscules).
    pub headers: Vec<(String, String)>,
    /// Paramètres de l'adresse (décodés).
    pub query: Vec<(String, String)>,
    /// Corps tel que reçu.
    pub body: Vec<u8>,
}

/// Réception des webhooks, sur la session système de l'hôte.
pub struct WebhookReceiver {
    system: ConnectStore,
    secrets: SecretsClient,
    limiter: InboundLimiter,
    stats: Arc<WebhookStats>,
    cache: Mutex<HashMap<String, (SecretString, Instant)>>,
}

impl std::fmt::Debug for WebhookReceiver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhookReceiver").finish_non_exhaustive()
    }
}

/// Corps rangé d'un élément vérifié : le jeton partagé lu dans l'élément (`clientState` de
/// Microsoft) en est retiré, pour qu'aucun secret ne soit gardé dans la boîte d'arrivée.
fn stored_body(item: &Value, verification: &verify::Verification<'_>) -> Value {
    let mut body = item.clone();
    if let (true, Some(pointer)) = (verification.reads_items(), verification.pointer) {
        if let Some((parent, last)) = pointer.rsplit_once('/') {
            let last = last.replace("~1", "/").replace("~0", "~");
            match body.pointer_mut(parent) {
                Some(Value::Object(map)) => {
                    map.remove(&last);
                }
                Some(Value::Array(list)) => {
                    if let Ok(index) = last.parse::<usize>() {
                        if index < list.len() {
                            list.remove(index);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    body
}

fn text_at(value: &Value, pointer: Option<&str>) -> Option<String> {
    let found = value.pointer(pointer?)?;
    match found {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

fn strings<'a>(value: &'a Value, name: &str) -> Vec<&'a str> {
    value
        .get(name)
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Champ du déclencheur.
fn field<'a>(trigger: &'a Value, name: &str) -> Option<&'a str> {
    trigger.get(name).and_then(Value::as_str)
}

impl WebhookReceiver {
    /// Réception sur la session système `system`, avec le client du coffre-fort du module, les
    /// plafonds de débit `limits` et les compteurs partagés avec la sonde.
    pub fn new(
        system: ConnectStore,
        secrets: SecretsClient,
        limits: RateLimits,
        stats: Arc<WebhookStats>,
    ) -> Self {
        Self {
            system,
            secrets,
            limiter: InboundLimiter::new(limits),
            stats,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Compteurs (partagés avec la sonde).
    pub fn stats(&self) -> &Arc<WebhookStats> {
        &self.stats
    }

    fn refuse(&self, outcome: Outcome, status: u16) -> Reply {
        self.stats.record(outcome);
        Reply::status(status)
    }

    /// Premier temps : débit, point d'arrivée de la clé `key` (adresse reçue), taille annoncée.
    /// `ip` : adresse de l'expéditeur (clé de débit, jamais journalisée). Rend le point d'arrivée,
    /// ou la réponse à faire sans lire le corps.
    pub async fn open(
        &self,
        key: &str,
        ip: &str,
        content_length: Option<u64>,
    ) -> Result<Opened, Reply> {
        if !self.limiter.allow_ip(ip) {
            return Err(self.refuse(Outcome::RateLimited, 429));
        }
        // Toute clé, même mal formée, coûte une recherche : même réponse et même délai approché
        let key_hash = sha256_hex(key.as_bytes());
        let resolved = match self
            .system
            .webhook_resolve(WebhookResolveParams {
                key_hash: key_hash.clone(),
                language: None,
            })
            .await
        {
            Ok(resolved) => resolved,
            Err(error) => {
                let error = ConnectError::from(error);
                if error.is_code("CONNECT_WEBHOOK_NOT_FOUND")
                    || error.is_code("CONNECT_INVALID_PARAMETERS")
                {
                    return Err(self.refuse(Outcome::NotFound, 404));
                }
                tracing::warn!(code = %error.code(), "webhook reçu : point d'arrivée illisible");
                return Err(self.refuse(Outcome::Unavailable, 503));
            }
        };
        if !self.limiter.allow_address(&key_hash) {
            return Err(self.refuse(Outcome::RateLimited, 429));
        }
        let max_bytes = usize::try_from(resolved.max_bytes.max(0)).unwrap_or(usize::MAX);
        if content_length.is_some_and(|length| length > max_bytes as u64) {
            return Err(self.refuse(Outcome::TooLarge, 413));
        }
        let trigger = resolved.trigger.clone().into_json_value();
        Ok(Opened {
            resolved,
            trigger,
            max_bytes,
        })
    }

    /// Corps lu plus gros que la taille permise (sans `Content-Length`, ou annonce fausse).
    pub fn too_large(&self) -> Reply {
        self.refuse(Outcome::TooLarge, 413)
    }

    /// Secret de signature du point d'arrivée (cache de 60 s par nœud).
    async fn secret(&self, opened: &Opened) -> Result<SecretString, ConnectError> {
        let id = opened.resolved.webhook.to_sql();
        {
            let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((secret, at)) = cache.get(&id) {
                if at.elapsed() < SECRET_CACHE {
                    return copy(secret);
                }
            }
        }
        let read = self
            .secrets
            .read(ClientRead {
                tenant: opened.resolved.tenant.as_ref().map(ToSql::to_sql),
                path: opened.resolved.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| {
                ConnectError::refused(crate::error::SECRET_UNAVAILABLE, error.code())
            })?;
        let secret = signing_secret(&read.value)?;
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        if cache.len() >= SECRET_CACHE_ENTRIES {
            cache.retain(|_, (_, at)| at.elapsed() < SECRET_CACHE);
            if cache.len() >= SECRET_CACHE_ENTRIES {
                cache.clear();
            }
        }
        cache.insert(id, (copy(&secret)?, Instant::now()));
        Ok(secret)
    }

    /// Oublie le secret gardé d'un point d'arrivée (point retiré ou secret détruit par ce nœud).
    pub fn forget(&self, webhook: &str) {
        self.cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(webhook);
    }

    /// Second temps : poignées de main, vérification, rangement de chaque élément.
    pub async fn handle(&self, opened: &Opened, incoming: &Incoming) -> Reply {
        self.handle_at(opened, incoming, now_unix()).await
    }

    async fn handle_at(&self, opened: &Opened, incoming: &Incoming, now: i64) -> Reply {
        let trigger = &opened.trigger;
        if incoming.body.len() > opened.max_bytes {
            return self.too_large();
        }
        let handshake = field(trigger, "handshake");
        // Microsoft valide l'adresse sans signature ni clientState : le défi est renvoyé tel
        // quel, en texte, pour un abonnement seulement
        if handshake == Some("ms_graph_validation_token") {
            if let Some((_, token)) = incoming
                .query
                .iter()
                .find(|(name, _)| name == "validationToken")
            {
                if token.is_empty()
                    || token.len() > MAX_CHALLENGE
                    || token.chars().any(char::is_control)
                {
                    return self.refuse(Outcome::Invalid, 400);
                }
                self.stats.record(Outcome::Handshake);
                return Reply::text(token);
            }
        }
        let secret = match self.secret(opened).await {
            Ok(secret) => secret,
            Err(error) => {
                tracing::warn!(code = %error.code(), "webhook reçu : secret de signature illisible");
                return self.refuse(Outcome::Unavailable, 503);
            }
        };
        let verification = Verification::of(trigger);
        // Jeton lu dans chaque élément : le corps est lu d'abord ; sinon signature d'abord
        let mut parsed = None;
        if verification.reads_items() {
            match self.items(trigger, &incoming.body) {
                Ok(items) => parsed = Some(items),
                Err(reply) => return reply,
            }
        }
        if let Err(refusal) = verify::verify(
            &verification,
            &incoming.headers,
            &incoming.body,
            parsed
                .as_ref()
                .map_or(&[][..], |(_, items)| items.as_slice()),
            &secret,
            now,
        ) {
            tracing::warn!(code = refusal.code(), connector = %opened.resolved.connector, "webhook reçu refusé");
            return self.refuse(Outcome::Rejected, 401);
        }
        let (body, items) = match parsed {
            Some(parsed) => parsed,
            None => match self.items(trigger, &incoming.body) {
                Ok(parsed) => parsed,
                Err(reply) => return reply,
            },
        };
        if handshake == Some("slack_url_verification")
            && body.get("type").and_then(Value::as_str) == Some("url_verification")
        {
            return match body.get("challenge").and_then(Value::as_str) {
                Some(challenge)
                    if !challenge.is_empty()
                        && challenge.len() <= MAX_CHALLENGE
                        && !challenge.chars().any(char::is_control) =>
                {
                    self.stats.record(Outcome::Handshake);
                    Reply::text(challenge)
                }
                _ => self.refuse(Outcome::Invalid, 400),
            };
        }
        if handshake == Some("google_channel_sync")
            && verify::header(&incoming.headers, "x-goog-resource-state") == Some("sync")
        {
            self.stats.record(Outcome::Handshake);
            return Reply::status(200);
        }
        let single = field(trigger, "items").is_none();
        for item in &items {
            if let Some(reply) = self
                .record(opened, incoming, item, single.then_some(&incoming.body[..]))
                .await
            {
                return reply;
            }
        }
        Reply::status(200)
    }

    /// Corps (objet JSON ; vide : `{}`) et éléments du lot (`items` du déclencheur, sinon le
    /// corps lui-même).
    fn items(&self, trigger: &Value, bytes: &[u8]) -> Result<(Value, Vec<Value>), Reply> {
        let body = if bytes.iter().all(u8::is_ascii_whitespace) {
            Value::Object(Map::new())
        } else {
            match serde_json::from_slice::<Value>(bytes) {
                Ok(value @ Value::Object(_)) => value,
                _ => return Err(self.refuse(Outcome::Invalid, 400)),
            }
        };
        let items = match field(trigger, "items") {
            None => vec![body.clone()],
            Some(pointer) => match body.pointer(pointer).and_then(Value::as_array) {
                Some(items)
                    if !items.is_empty()
                        && items.len() <= MAX_ITEMS
                        && items.iter().all(Value::is_object) =>
                {
                    items.clone()
                }
                _ => return Err(self.refuse(Outcome::Invalid, 400)),
            },
        };
        Ok((body, items))
    }

    /// Range un élément vérifié ; rend la réponse à faire tout de suite si le rangement doit
    /// s'arrêter (point retiré entre-temps, base indisponible).
    async fn record(
        &self,
        opened: &Opened,
        incoming: &Incoming,
        item: &Value,
        raw: Option<&[u8]>,
    ) -> Option<Reply> {
        let trigger = &opened.trigger;
        let webhook = opened.resolved.webhook.to_sql();
        let serialized;
        let bytes = match raw {
            Some(raw) => raw,
            None => {
                serialized = serde_json::to_vec(item).unwrap_or_default();
                &serialized[..]
            }
        };
        let body_hash = sha256_hex(bytes);
        // Notifications de cycle de vie d'un abonnement Microsoft : renouvellement demandé
        // (rien n'est rangé) ; « missed » est rangé pour que l'abonné relise la ressource
        let lifecycle = (field(trigger, "subscription") == Some("ms_graph_subscription"))
            .then(|| item.get("lifecycleEvent").and_then(Value::as_str))
            .flatten();
        let event = match lifecycle {
            Some("reauthorizationRequired") => Some(LifecycleEvent::ReauthorizationRequired),
            Some("subscriptionRemoved") => Some(LifecycleEvent::SubscriptionRemoved),
            _ => None,
        };
        if let Some(event) = event {
            return match self
                .system
                .webhook_lifecycle(WebhookLifecycleParams {
                    webhook,
                    event,
                    language: None,
                })
                .await
            {
                Ok(_) => {
                    self.stats.record(Outcome::Handshake);
                    None
                }
                Err(error) => Some(self.failed(ConnectError::from(error))),
            };
        }
        let headers = &incoming.headers;
        let named: Vec<&str> = strings(trigger, "event_id_headers")
            .into_iter()
            .filter_map(|name| verify::header(headers, name))
            .collect();
        let declared = strings(trigger, "event_id_headers").len();
        let provider_event_id = text_at(item, field(trigger, "event_id"))
            .or_else(|| (declared > 0 && named.len() == declared).then(|| named.join(":")))
            .filter(|id| id.len() <= MAX_EVENT_ID)
            .unwrap_or_else(|| body_hash.clone());
        let event_type = match lifecycle {
            Some(name) => Some(format!("lifecycle.{name}")),
            None => text_at(item, field(trigger, "event_type")).or_else(|| {
                field(trigger, "event_type_header")
                    .and_then(|name| verify::header(headers, name))
                    .map(str::to_string)
            }),
        }
        .filter(|kind| kind.len() <= 128);
        let route_key = match opened.resolved.app {
            Some(_) => match text_at(item, field(trigger, "route_by")) {
                Some(key) if key.len() <= 256 => Some(key),
                _ => return Some(self.refuse(Outcome::Invalid, 400)),
            },
            None => None,
        };
        let verification = verify::Verification::of(trigger);
        let mut kept = Map::new();
        let mut size = 0;
        for name in strings(trigger, "keep_headers") {
            // Le jeton ou la signature ne sont jamais gardés avec le message
            if verification
                .header
                .is_some_and(|secret| secret.eq_ignore_ascii_case(name))
            {
                continue;
            }
            if let Some(value) = verify::header(headers, name) {
                size += name.len() + value.len();
                if size <= MAX_KEPT_HEADERS {
                    kept.insert(name.to_string(), Value::String(value.to_string()));
                }
            }
        }
        let params = InboxRecordParams {
            webhook,
            route_key,
            provider_event_id,
            event_type,
            body_hash,
            body: stored_body(item, &verification).into_value(),
            headers: (!kept.is_empty()).then(|| Value::Object(kept).into_value()),
            language: None,
        };
        match self.system.inbox_record(params).await {
            Ok(recorded) => {
                self.stats.record(if recorded.duplicate {
                    Outcome::Duplicate
                } else {
                    Outcome::Accepted
                });
                None
            }
            Err(error) => {
                let error = ConnectError::from(error);
                if error.is_code("CONNECT_CONNECTION_NOT_FOUND") {
                    // Espace sans connexion : rien à ranger ; 200 pour que le service ne
                    // réessaie pas un message que personne n'attend
                    self.stats.record(Outcome::Unrouted);
                    return None;
                }
                Some(self.failed(error))
            }
        }
    }

    fn failed(&self, error: ConnectError) -> Reply {
        if error.is_code("CONNECT_WEBHOOK_NOT_FOUND") {
            return self.refuse(Outcome::NotFound, 404);
        }
        if error.is_code("CONNECT_INVALID_PARAMETERS") {
            return self.refuse(Outcome::Invalid, 400);
        }
        tracing::warn!(code = %error.code(), "webhook reçu non rangé");
        self.refuse(Outcome::Unavailable, 503)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shared_tokens_are_removed_from_stored_bodies() {
        let trigger =
            json!({ "verification": "shared_token", "signature": { "pointer": "/clientState" } });
        let item = json!({ "clientState": "secret", "resource": "me/messages/1" });
        let stored = stored_body(&item, &verify::Verification::of(&trigger));
        assert_eq!(stored, json!({ "resource": "me/messages/1" }));
        let nested =
            json!({ "verification": "shared_token", "signature": { "pointer": "/a~1b/token" } });
        let item = json!({ "a/b": { "token": "secret", "keep": 1 } });
        let stored = stored_body(&item, &verify::Verification::of(&nested));
        assert_eq!(stored, json!({ "a/b": { "keep": 1 } }));
        let header =
            json!({ "verification": "shared_token", "signature": { "header": "x-token" } });
        let item = json!({ "clientState": "kept" });
        assert_eq!(stored_body(&item, &verify::Verification::of(&header)), item);
    }

    #[test]
    fn values_are_read_at_pointers() {
        let value = json!({ "id": "evt_1", "n": 42, "empty": "", "nested": { "team": "T1" } });
        assert_eq!(text_at(&value, Some("/id")).as_deref(), Some("evt_1"));
        assert_eq!(text_at(&value, Some("/n")).as_deref(), Some("42"));
        assert_eq!(text_at(&value, Some("/empty")), None);
        assert_eq!(text_at(&value, Some("/nested/team")).as_deref(), Some("T1"));
        assert_eq!(text_at(&value, None), None);
        assert_eq!(strings(&json!({ "a": ["x", 1, "y"] }), "a"), vec!["x", "y"]);
    }
}
