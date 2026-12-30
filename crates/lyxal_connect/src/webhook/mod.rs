//! Réception des webhooks (décision L14) : [`WebhookReceiver`], appelé par les routes
//! `POST` et `GET /api/v1/connect/webhooks/<clé>` de l'hôte, sans session.
//!
//! 1. [`WebhookReceiver::open`] : débit par adresse IP de l'expéditeur puis par point d'arrivée
//!    ([`InboundLimiter`]) ; `fn::connect_webhook_resolve` (session système) par l'empreinte
//!    SHA-256 de la clé de l'adresse — clé inconnue, point retiré, expiré ou connexion révoquée :
//!    `404` identique (une seule requête à la base dans tous les cas) ; taille annoncée au-delà
//!    du réglage (`webhook_max_bytes`, 256 Kio par défaut) : `413` avant toute lecture. L'hôte
//!    lit ensuite le corps, borné à cette taille ;
//! 2. [`WebhookReceiver::handle`] :
//!    * `GET` : poignée de main déclarée servie en `GET` seulement (`meta_hub_challenge` : défi
//!      renvoyé si le jeton de vérification est celui du point ; `dropbox_challenge` : défi
//!      renvoyé ; `twitter_crc` : réponse HMAC du jeton) ; toute autre requête `GET` : `404`
//!      identique ;
//!    * `POST` : poignée de main `validationToken` de Microsoft (texte, avant la vérification :
//!      Microsoft ne signe pas ce message) ; secret reçu à la poignée de main tant qu'il est
//!      attendu (`X-Hook-Secret` d'Asana, `verification_token` de Notion : rangé une seule fois
//!      dans `lyxal_secrets`) ; secrets de signature lus dans `lyxal_secrets` (cache de 60 s par
//!      nœud) : secret en service, nouveau secret d'une rotation en attente, ancien secret
//!      pendant le chevauchement — un seul suffit ; vérification par le schéma nommé du
//!      déclencheur ([`verify`]) — échec : `401` sans détail, compté pour la sonde
//!      ([`WebhookStats`]) ; défi `url_verification` de Slack, `endpoint.url_validation` de
//!      Zoom et message `sync` de Google, servis après la vérification ; corps lu (objet JSON, ou
//!      formulaire encodé déclaré `body_format: "form"`, ou lot d'éléments au pointeur `items`) ;
//!      pour chaque élément : identifiant de l'événement (pointeur, en-têtes déclarés, sinon
//!      empreinte SHA-256), type, champ de routage d'un webhook d'application, en-têtes gardés ;
//!      notifications de cycle de vie de Microsoft passées à `fn::connect_webhook_lifecycle` ;
//!      `fn::connect_inbox_record` (déduplication, événement `connect.webhook.received`) ; `200`.
//!
//! Aucun traitement métier pendant la requête. Les réponses n'ont pas de corps (sauf poignée de
//! main) ; aucun journal ne porte l'adresse IP complète (réseau masqué par l'hôte), la clé, le
//! corps ni un secret.

pub mod form;
pub mod limiter;
pub mod stats;
pub mod verify;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_crypto::{sha256_hex, SecretString};
use lyxal_secrets::models::Stage;
use lyxal_secrets::{ClientRead, ClientWrite, SecretsClient};
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::{json, Map, Value};

use crate::credentials::{copy, SigningRecord};
use crate::error::ConnectError;
use crate::models::{
    InboxRecordParams, LifecycleEvent, WebhookLearnParams, WebhookLearnStep,
    WebhookLifecycleParams, WebhookResolveParams, WebhookResolved,
};
use crate::store::ConnectStore;
use crate::tokens::now_unix;

pub use limiter::{InboundLimiter, RateLimits};
pub use stats::{Outcome, WebhookCounts, WebhookStats};
pub use verify::{Refusal, Verification};

/// Délai d'écriture du secret reçu à la poignée de main dans `lyxal_secrets`, bien en deçà de la
/// réservation de 5 minutes de `fn::connect_webhook_secret_learn`.
pub const LEARN_WRITE_BUDGET: Duration = Duration::from_secs(30);

/// Chemin des adresses des points d'arrivée sous l'adresse publique de l'hôte.
pub const WEBHOOK_PATH: &str = "/api/v1/connect/webhooks/";
/// Corps refusé (taille dépassée).
pub const TOO_LARGE: &str = "CONNECT_WEBHOOK_TOO_LARGE";
/// Corps illisible ou hors de la forme déclarée par le déclencheur.
pub const BODY_INVALID: &str = "CONNECT_WEBHOOK_BODY_INVALID";
/// Débit dépassé.
pub const RATE_LIMITED: &str = "CONNECT_WEBHOOK_RATE_LIMITED";
/// Poignée de main refusée (jeton de vérification faux, secret déjà reçu).
pub const HANDSHAKE_INVALID: &str = "CONNECT_HANDSHAKE_INVALID";
/// Durée de vie d'une fiche de secret gardée en mémoire.
const SECRET_CACHE: Duration = Duration::from_secs(60);
/// Fiches gardées au plus.
const SECRET_CACHE_ENTRIES: usize = 1024;
/// Longueur maximale d'un défi de poignée de main renvoyé, ou d'un secret reçu.
const MAX_CHALLENGE: usize = 1024;
/// Éléments d'un lot au plus.
const MAX_ITEMS: usize = 500;
/// Octets au plus des en-têtes gardés d'un message.
const MAX_KEPT_HEADERS: usize = 4096;
/// Longueur maximale d'un identifiant d'événement lu (sinon son empreinte).
const MAX_EVENT_ID: usize = 256;

/// Réponse à l'expéditeur : statut, en-têtes et corps d'une poignée de main seulement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// Statut HTTP.
    pub status: u16,
    /// Type de contenu du corps.
    pub content_type: Option<&'static str>,
    /// En-têtes de la réponse (poignée de main : `X-Hook-Secret` d'Asana,
    /// `X-Content-Type-Options` d'un défi renvoyé).
    pub headers: Vec<(&'static str, String)>,
    /// Corps (défi d'une poignée de main), vide sinon.
    pub body: Vec<u8>,
}

impl Reply {
    fn status(status: u16) -> Self {
        Self {
            status,
            content_type: None,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    fn text(text: &str) -> Self {
        Self {
            status: 200,
            content_type: Some("text/plain; charset=utf-8"),
            headers: vec![("x-content-type-options", "nosniff".to_string())],
            body: text.as_bytes().to_vec(),
        }
    }

    fn json(value: &Value) -> Self {
        Self {
            status: 200,
            content_type: Some("application/json"),
            headers: Vec::new(),
            body: serde_json::to_vec(value).unwrap_or_default(),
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
    /// Méthode HTTP (`POST` par défaut, `GET` pour une poignée de main).
    pub method: String,
    /// Adresse publique complète appelée par l'expéditeur (paramètres compris) : contenu signé
    /// d'un HMAC qui porte l'adresse (Twilio, HubSpot, Trello).
    pub url: Option<String>,
    /// En-têtes (noms en minuscules).
    pub headers: Vec<(String, String)>,
    /// Paramètres de l'adresse (décodés).
    pub query: Vec<(String, String)>,
    /// Corps tel que reçu.
    pub body: Vec<u8>,
}

impl Incoming {
    fn is_get(&self) -> bool {
        self.method.eq_ignore_ascii_case("GET")
    }

    fn query(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Fiche de secret gardée en mémoire : secret de signature et jeton de vérification.
struct Cached {
    secret: Option<SecretString>,
    verify_token: Option<SecretString>,
    at: Instant,
}

/// Réception des webhooks, sur la session système de l'hôte.
pub struct WebhookReceiver {
    system: ConnectStore,
    secrets: SecretsClient,
    limiter: InboundLimiter,
    stats: Arc<WebhookStats>,
    cache: Mutex<HashMap<String, Cached>>,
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

/// Vrai si le corps est la requête de contrôle de WooCommerce : `webhook_id=<nombre>`, sans plus.
fn webhook_id_ping(body: &[u8]) -> bool {
    body.trim_ascii()
        .strip_prefix(b"webhook_id=")
        .is_some_and(|id| (1..=20).contains(&id.len()) && id.iter().all(u8::is_ascii_digit))
}

/// Défi d'une poignée de main renvoyable tel quel (non vide, borné, sans caractère de contrôle).
fn challenge(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_CHALLENGE && !text.chars().any(char::is_control)
}

/// Clé du cache d'une fiche : point d'arrivée et chemin.
fn cache_key(webhook: &str, path: &str) -> String {
    format!("{webhook}|{path}")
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

    /// Fiche du secret au chemin `path` (cache de 60 s par nœud) : secret de signature (absent
    /// tant qu'un secret de poignée de main n'est pas reçu) et jeton de vérification.
    async fn fiche(
        &self,
        opened: &Opened,
        path: &str,
    ) -> Result<(Option<SecretString>, Option<SecretString>), ConnectError> {
        let id = cache_key(&opened.resolved.webhook.to_sql(), path);
        let copied = |value: &Option<SecretString>| value.as_ref().map(copy).transpose();
        {
            let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(cached) = cache.get(&id) {
                if cached.at.elapsed() < SECRET_CACHE {
                    return Ok((copied(&cached.secret)?, copied(&cached.verify_token)?));
                }
            }
        }
        let read = self
            .secrets
            .read(ClientRead {
                tenant: opened.resolved.tenant.as_ref().map(ToSql::to_sql),
                path: path.to_string(),
                label: None,
            })
            .await
            .map_err(|error| {
                ConnectError::refused(crate::error::SECRET_UNAVAILABLE, error.code())
            })?;
        let record = SigningRecord::read(&read.value)?;
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        if cache.len() >= SECRET_CACHE_ENTRIES {
            cache.retain(|_, cached| cached.at.elapsed() < SECRET_CACHE);
            if cache.len() >= SECRET_CACHE_ENTRIES {
                cache.clear();
            }
        }
        cache.insert(
            id,
            Cached {
                secret: copied(&record.secret)?,
                verify_token: copied(&record.verify_token)?,
                at: Instant::now(),
            },
        );
        Ok((record.secret, record.verify_token))
    }

    /// Secrets acceptés : en service (exigé), nouveau secret d'une rotation en attente (s'il est
    /// déjà rangé), ancien secret pendant le chevauchement (s'il est encore lisible).
    async fn accepted_secrets(&self, opened: &Opened) -> Result<Vec<SecretString>, ConnectError> {
        let resolved = &opened.resolved;
        let (current, _) = self.fiche(opened, &resolved.secret_path).await?;
        let mut secrets = vec![current.ok_or_else(|| {
            ConnectError::refused(
                crate::error::SECRET_UNAVAILABLE,
                "secret de signature absent",
            )
        })?];
        for path in [
            &resolved.pending_secret_path,
            &resolved.previous_secret_path,
        ]
        .into_iter()
        .flatten()
        {
            // Nouveau secret pas encore rangé, ancien déjà détruit : ignorés
            if let Ok((Some(secret), _)) = self.fiche(opened, path).await {
                secrets.push(secret);
            }
        }
        Ok(secrets)
    }

    /// Oublie les fiches gardées d'un point d'arrivée (point retiré, secret détruit, rotation ou
    /// secret reçu par ce nœud).
    pub fn forget(&self, webhook: &str) {
        let prefix = cache_key(webhook, "");
        self.cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|key, _| !key.starts_with(&prefix));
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
        // Adresse contrôlée par une requête `HEAD` à la création du webhook (Trello) : `200` pour
        // le déclencheur qui le déclare, rien n'est lu ni rangé
        if incoming.method.eq_ignore_ascii_case("HEAD") {
            if handshake != Some("head_ok") {
                return self.refuse(Outcome::NotFound, 404);
            }
            self.stats.record(Outcome::Handshake);
            return Reply::status(200);
        }
        if incoming.is_get() {
            return self.get_handshake(opened, incoming, handshake).await;
        }
        // Microsoft valide l'adresse sans signature ni clientState : le défi est renvoyé tel
        // quel, en texte, pour un abonnement seulement
        if handshake == Some("ms_graph_validation_token") {
            if let Some(token) = incoming.query("validationToken") {
                if !challenge(token) {
                    return self.refuse(Outcome::Invalid, 400);
                }
                self.stats.record(Outcome::Handshake);
                return Reply::text(token);
            }
        }
        // WooCommerce contrôle l'adresse par un formulaire `webhook_id=<n>` sans signature ni
        // sujet : `200` pour qu'il active le webhook, rien n'est rangé
        if handshake == Some("webhook_id_ping") && webhook_id_ping(&incoming.body) {
            self.stats.record(Outcome::Handshake);
            return Reply::status(200);
        }
        if opened.resolved.awaiting_secret {
            return self.learn(opened, incoming, handshake).await;
        }
        let secrets = match self.accepted_secrets(opened).await {
            Ok(secrets) => secrets,
            Err(error) => {
                tracing::warn!(code = %error.code(), "webhook reçu : secret de signature illisible");
                return self.refuse(Outcome::Unavailable, 503);
            }
        };
        let verification = Verification::of(trigger);
        let form_body = field(trigger, "body_format") == Some("form");
        let form = if form_body {
            match form::parse(&incoming.body) {
                Some(form) => form,
                None => return self.refuse(Outcome::Invalid, 400),
            }
        } else {
            Vec::new()
        };
        // Jeton lu dans chaque élément : le corps est lu d'abord ; sinon signature d'abord
        let mut parsed = None;
        if verification.reads_items() {
            match self.items(trigger, &incoming.body, &form) {
                // Lot vide : aucun jeton à vérifier, jamais acquitté
                Ok((_, items)) if items.is_empty() => {
                    return self.refuse(Outcome::Invalid, 400);
                }
                Ok(items) => parsed = Some(items),
                Err(reply) => return reply,
            }
        }
        let message = verify::Message {
            headers: &incoming.headers,
            body: &incoming.body,
            items: parsed
                .as_ref()
                .map_or(&[][..], |(_, items)| items.as_slice()),
            method: if incoming.method.is_empty() {
                "POST"
            } else {
                &incoming.method
            },
            url: incoming.url.as_deref(),
            form: &form,
        };
        let mut outcome = Err(Refusal::Signature);
        for secret in &secrets {
            outcome = verify::verify(&verification, &message, secret, now);
            // Un horodatage refusé l'est pour tous les secrets
            if matches!(outcome, Ok(()) | Err(Refusal::Timestamp)) {
                break;
            }
        }
        if let Err(refusal) = outcome {
            tracing::warn!(code = refusal.code(), connector = %opened.resolved.connector, "webhook reçu refusé");
            return self.refuse(Outcome::Rejected, 401);
        }
        let (body, items) = match parsed {
            Some(parsed) => parsed,
            None => match self.items(trigger, &incoming.body, &form) {
                Ok(parsed) => parsed,
                Err(reply) => return reply,
            },
        };
        if let Some(reply) = self.post_handshake(handshake, incoming, &body, &secrets[0]) {
            return reply;
        }
        // Lot vide signé : contrôle de l'adresse par le fournisseur (« intent to receive » de
        // Xero), acquitté sans rien ranger
        if items.is_empty() {
            self.stats.record(Outcome::Handshake);
            return Reply::status(200);
        }
        let single = field(trigger, "items").is_none() && !form_body;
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

    /// Poignées de main servies après la vérification (Slack, Zoom, Google) ; `None` : message
    /// ordinaire.
    fn post_handshake(
        &self,
        handshake: Option<&str>,
        incoming: &Incoming,
        body: &Value,
        secret: &SecretString,
    ) -> Option<Reply> {
        match handshake {
            Some("slack_url_verification")
                if body.get("type").and_then(Value::as_str) == Some("url_verification") =>
            {
                Some(match body.get("challenge").and_then(Value::as_str) {
                    Some(text) if challenge(text) => {
                        self.stats.record(Outcome::Handshake);
                        Reply::text(text)
                    }
                    _ => self.refuse(Outcome::Invalid, 400),
                })
            }
            Some("zoom_url_validation")
                if body.get("event").and_then(Value::as_str) == Some("endpoint.url_validation") =>
            {
                let plain = body.pointer("/payload/plainToken").and_then(Value::as_str);
                Some(match plain {
                    Some(plain) if challenge(plain) => {
                        match verify::hmac_sha256(secret, plain.as_bytes()) {
                            Ok(tag) => {
                                self.stats.record(Outcome::Handshake);
                                Reply::json(
                                    &json!({ "plainToken": plain, "encryptedToken": verify::hex_encode(&tag) }),
                                )
                            }
                            Err(_) => self.refuse(Outcome::Unavailable, 503),
                        }
                    }
                    _ => self.refuse(Outcome::Invalid, 400),
                })
            }
            Some("google_channel_sync")
                if verify::header(&incoming.headers, "x-goog-resource-state") == Some("sync") =>
            {
                self.stats.record(Outcome::Handshake);
                Some(Reply::status(200))
            }
            _ => None,
        }
    }

    /// Poignées de main servies en `GET` ; toute autre requête `GET` : `404` identique.
    async fn get_handshake(
        &self,
        opened: &Opened,
        incoming: &Incoming,
        handshake: Option<&str>,
    ) -> Reply {
        if !handshake.is_some_and(|name| crate::schemes::GET_HANDSHAKE.contains(&name)) {
            return self.refuse(Outcome::NotFound, 404);
        }
        match handshake {
            Some("dropbox_challenge") => match incoming.query("challenge") {
                Some(text) if challenge(text) => {
                    self.stats.record(Outcome::Handshake);
                    Reply::text(text)
                }
                _ => self.refuse(Outcome::Invalid, 400),
            },
            Some("meta_hub_challenge") => {
                let (Some("subscribe"), Some(token), Some(text)) = (
                    incoming.query("hub.mode"),
                    incoming.query("hub.verify_token"),
                    incoming.query("hub.challenge"),
                ) else {
                    return self.refuse(Outcome::Invalid, 400);
                };
                if !challenge(text) {
                    return self.refuse(Outcome::Invalid, 400);
                }
                let expected = match self.fiche(opened, &opened.resolved.secret_path).await {
                    Ok((_, Some(expected))) => expected,
                    Ok((_, None)) => return self.refuse(Outcome::Rejected, 403),
                    Err(error) => {
                        tracing::warn!(code = %error.code(), "poignée de main : jeton de vérification illisible");
                        return self.refuse(Outcome::Unavailable, 503);
                    }
                };
                if verify::same_token(&expected, token) == Ok(true) {
                    self.stats.record(Outcome::Handshake);
                    Reply::text(text)
                } else {
                    tracing::warn!(code = HANDSHAKE_INVALID, connector = %opened.resolved.connector, "poignée de main refusée");
                    self.refuse(Outcome::Rejected, 403)
                }
            }
            Some("twitter_crc") => {
                let Some(token) = incoming.query("crc_token").filter(|text| challenge(text)) else {
                    return self.refuse(Outcome::Invalid, 400);
                };
                let secret = match self.fiche(opened, &opened.resolved.secret_path).await {
                    Ok((Some(secret), _)) => secret,
                    Ok((None, _)) => return self.refuse(Outcome::Unavailable, 503),
                    Err(error) => {
                        tracing::warn!(code = %error.code(), "poignée de main : secret illisible");
                        return self.refuse(Outcome::Unavailable, 503);
                    }
                };
                match verify::hmac_sha256(&secret, token.as_bytes()) {
                    Ok(tag) => {
                        self.stats.record(Outcome::Handshake);
                        Reply::json(
                            &json!({ "response_token": format!("sha256={}", STANDARD.encode(tag)) }),
                        )
                    }
                    Err(_) => self.refuse(Outcome::Unavailable, 503),
                }
            }
            _ => self.refuse(Outcome::NotFound, 404),
        }
    }

    /// Secret de signature reçu à la poignée de main, tant qu'il est attendu, en trois temps
    /// (`fn::connect_webhook_secret_learn`) : rangement réservé pour 5 minutes (jeton), secret
    /// écrit dans `lyxal_secrets` dans un délai borné ([`LEARN_WRITE_BUDGET`]), puis marqué reçu
    /// (confirmation au jeton de la réservation). Un arrêt du nœud entre la réservation et la
    /// confirmation ne bloque rien : la réservation échue est reprise par la poignée de main
    /// suivante. Une fois confirmé, aucun autre secret n'est appris. Tout autre message est
    /// refusé (`401`) tant que le secret n'est pas reçu ; une réservation vivante d'un autre
    /// envoi : `403`.
    async fn learn(&self, opened: &Opened, incoming: &Incoming, handshake: Option<&str>) -> Reply {
        let received = match handshake {
            Some("asana_hook_secret") => {
                verify::header(&incoming.headers, "x-hook-secret").map(str::to_string)
            }
            Some("notion_verification_token") => serde_json::from_slice::<Value>(&incoming.body)
                .ok()
                .and_then(|body| {
                    body.get("verification_token")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                }),
            _ => None,
        };
        let Some(received) = received.filter(|text| challenge(text)) else {
            return self.refuse(Outcome::Rejected, 401);
        };
        let webhook = opened.resolved.webhook.to_sql();
        let reserved = match self
            .system
            .webhook_secret_learn(WebhookLearnParams::new(
                webhook.clone(),
                WebhookLearnStep::Reserve,
                None,
            ))
            .await
        {
            Ok(reserved) => reserved,
            Err(error) => {
                let error = ConnectError::from(error);
                tracing::warn!(code = %error.code(), connector = %opened.resolved.connector, "poignée de main refusée");
                return self.refuse(Outcome::Rejected, 403);
            }
        };
        let Some(token) = reserved.token else {
            return self.refuse(Outcome::Unavailable, 503);
        };
        let step = match self.prepare_learned(opened, &received).await {
            Ok(write) => {
                // Écriture bornée, bien en deçà de la réservation : une écriture partie ne peut
                // pas arriver après qu'un autre envoi a repris une réservation échue
                match tokio::time::timeout(LEARN_WRITE_BUDGET, self.secrets.write(write)).await {
                    Ok(Ok(_)) => WebhookLearnStep::Confirm,
                    Ok(Err(error)) => {
                        // Écriture peut-être appliquée : la réservation n'est pas levée, elle
                        // échoit (aucune confirmation, la poignée de main suivante reprend)
                        tracing::warn!(code = %error.code(), "secret de la poignée de main non rangé");
                        return self.refuse(Outcome::Unavailable, 503);
                    }
                    Err(_) => {
                        tracing::warn!("secret de la poignée de main : rangement trop long");
                        return self.refuse(Outcome::Unavailable, 503);
                    }
                }
            }
            Err(error) => {
                // Rien n'est parti vers le coffre-fort : réservation levée
                tracing::warn!(code = %error.code(), "secret de la poignée de main non rangé");
                WebhookLearnStep::Release
            }
        };
        let done = self
            .system
            .webhook_secret_learn(WebhookLearnParams::new(webhook.clone(), step, Some(token)))
            .await;
        if let Err(error) = done {
            // Confirmation perdue : le secret n'est pas marqué reçu, la poignée de main est
            // refusée et sera rejouée par le fournisseur
            tracing::warn!(code = %ConnectError::from(error).code(), "réservation du secret non soldée");
            return self.refuse(Outcome::Unavailable, 503);
        }
        if step == WebhookLearnStep::Release {
            return self.refuse(Outcome::Unavailable, 503);
        }
        self.forget(&webhook);
        self.stats.record(Outcome::Handshake);
        let mut reply = Reply::status(200);
        if handshake == Some("asana_hook_secret") {
            reply.headers.push(("x-hook-secret", received));
        }
        reply
    }

    /// Écriture du secret reçu dans la fiche du point (clé de l'adresse gardée), préparée sans
    /// rien envoyer au coffre-fort.
    async fn prepare_learned(
        &self,
        opened: &Opened,
        received: &str,
    ) -> Result<ClientWrite, ConnectError> {
        let tenant = opened.resolved.tenant.as_ref().map(ToSql::to_sql);
        let read = self
            .secrets
            .read(ClientRead {
                tenant: tenant.clone(),
                path: opened.resolved.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| {
                ConnectError::refused(crate::error::SECRET_UNAVAILABLE, error.code())
            })?;
        let mut record = SigningRecord::read(&read.value)?;
        record.secret = Some(SecretString::new(received.to_string()).map_err(|_| {
            ConnectError::refused(crate::error::SECRET_UNAVAILABLE, "secret trop long")
        })?);
        Ok(ClientWrite {
            tenant,
            path: opened.resolved.secret_path.clone(),
            value: record.value()?,
            stage: Stage::Current,
        })
    }

    /// Corps (objet JSON, tableau JSON d'un déclencheur à `items` vide, ou formulaire en objet de
    /// textes ; vide : `{}`) et éléments du lot (`items` du déclencheur, sinon le corps lui-même ;
    /// lot vide rendu à l'appelant, qui décide, sauf un tableau vide à la racine, refusé).
    fn items(
        &self,
        trigger: &Value,
        bytes: &[u8],
        form: &[(String, String)],
    ) -> Result<(Value, Vec<Value>), Reply> {
        let body = if field(trigger, "body_format") == Some("form") {
            form::object(form)
        } else if bytes.iter().all(u8::is_ascii_whitespace) {
            Value::Object(Map::new())
        } else {
            // Tableau à la racine : seulement si le déclencheur déclare qu'il est le lot
            match serde_json::from_slice::<Value>(bytes) {
                Ok(value @ Value::Object(_)) => value,
                Ok(value @ Value::Array(_)) if field(trigger, "items") == Some("") => value,
                _ => return Err(self.refuse(Outcome::Invalid, 400)),
            }
        };
        let items = match field(trigger, "items") {
            None => vec![body.clone()],
            Some(pointer) => match body.pointer(pointer).and_then(Value::as_array) {
                Some(items)
                    if (!items.is_empty() || !pointer.is_empty())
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
        // Ancien abonnement d'une rotation, gardé jusqu'à la fin du chevauchement (décision du CTO
        // du 2026-12-02) : ses messages sont reçus, mais il n'est jamais renouvelé ; sa
        // notification de cycle de vie est acquittée sans rien demander
        let previous = opened.resolved.previous_subscription_id.as_deref();
        if event.is_some()
            && previous.is_some()
            && item.get("subscriptionId").and_then(Value::as_str) == previous
        {
            self.stats.record(Outcome::Handshake);
            return None;
        }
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
        // Valeurs réunies : toutes présentes, sinon l'empreinte de l'élément
        let fields = strings(trigger, "event_id_fields");
        let joined: Option<Vec<String>> = fields
            .iter()
            .map(|pointer| text_at(item, Some(pointer)))
            .collect();
        let provider_event_id = text_at(item, field(trigger, "event_id"))
            .or_else(|| {
                joined
                    .filter(|values| !values.is_empty())
                    .map(|values| values.join(":"))
            })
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

    #[test]
    fn challenges_are_bounded_and_without_control_characters() {
        assert!(challenge("abc-123"));
        assert!(!challenge(""));
        assert!(!challenge("a\nb"));
        assert!(!challenge(&"x".repeat(MAX_CHALLENGE + 1)));
        assert_eq!(cache_key("connect_webhook:k1", "p"), "connect_webhook:k1|p");
    }
}
