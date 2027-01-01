//! Client sortant : un par module, partagé ([`OutboundClient`]).
//!
//! * TLS : toujours `lyxal_crypto::tls_client_config(WebPki)` (autorités figées de
//!   `webpki-roots`, fournisseur `aws-lc-rs`) remis à `reqwest` par `use_preconfigured_tls` ;
//!   aucune configuration TLS n'est construite ici (§11.3, règle 10).
//! * Aucune redirection suivie, `User-Agent` du module, délais de connexion et de requête,
//!   réponse lue jusqu'à la limite des réglages ([`BodyRead`]).
//! * Reprises (décision L6) : une **lecture** (et une écriture idempotente, clé renvoyée à chaque
//!   essai) est reprise sur `429`, `5xx` (ou toute réponse classée passagère par l'appelant),
//!   panne de réseau ou délai ; une **écriture** seulement sur `429` (refus certain avant
//!   exécution) : partie sans réponse (coupure, délai, réponse interrompue ou trop grande, `5xx`),
//!   elle porte `outcome_unknown` et n'est jamais rejouée. `Retry-After` (secondes ou date HTTP),
//!   à défaut l'en-tête d'attente propre au service ([`WaitHeader`], sur `429`), respecté et
//!   borné, sinon recul exponentiel à gigue complète ; un `429` avec une attente met aussi le
//!   seau de débit en pause.
//! * Réponse compressée : `gzip` décodé dans la même limite de taille, tout autre
//!   `Content-Encoding` refusé ([`Failure::Unreadable`]).
//! * Authentification appliquée à chaque essai ([`Auth`]) : en-têtes sensibles, clé en
//!   paramètre, champs secrets du corps, ou signature AWS SigV4 calculée sur l'adresse et le
//!   corps de l'essai.
//! * Annulation : vérifiée avant chaque envoi et pendant les attentes ; une lecture en cours est
//!   abandonnée ; une écriture partie est menée à son terme (son issue doit être connue).
//! * Un statut HTTP reçu n'est pas une erreur : la réponse est rendue (dernier essai), classée
//!   ([`OutboundResponse::class`]) ; l'appelant traduit en ses codes.

use lyxal_crypto::rustls::ClientConfig;
use lyxal_crypto::SecretString;
use lyxal_crypto::{tls_client_config, TlsClientOptions, TlsServerVerification};
use reqwest::header::{
    HeaderMap, HeaderName, HeaderValue, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE,
    RETRY_AFTER, SET_COOKIE,
};
use reqwest::redirect::Policy;
use reqwest::{Client, Method, Url};
use serde::de::IgnoredAny;
use std::collections::BTreeMap;
use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

use crate::auth::{now_unix, sigv4, Auth, HttpSignature};
use crate::destination::{vet, Destination, HostRule};
use crate::encoding::{encoding, gunzip, DecodeError, Encoding};
use crate::error::{ErrorClass, Failure, OutboundError};
use crate::limiter::RateLimiter;
use crate::resolve::{forbidden_ip, HostResolver, SystemResolver};
use crate::settings::{HttpSettings, HttpVersion, MAX_RESPONSE_BYTES_LIMIT};

/// Effet d'une requête sur le service : décide des reprises.
#[derive(Clone)]
pub enum Effect {
    /// Lecture : reprise sur `429`, réponse passagère, panne de réseau ou délai.
    Read,
    /// Écriture : reprise sur `429` seulement ; issue inconnue jamais rejouée.
    Write,
    /// Écriture idempotente : la même clé est envoyée à chaque essai (`Idempotency-Key`) ;
    /// reprise comme une lecture.
    IdempotentWrite {
        /// En-tête de la clé.
        key_header: HeaderName,
        /// Clé (de l'appelant, ou tirée par le générateur du système).
        key: HeaderValue,
    },
}

impl fmt::Debug for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Read => "Read",
            Self::Write => "Write",
            Self::IdempotentWrite { .. } => "IdempotentWrite",
        })
    }
}

/// Lecture du corps de la réponse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyRead {
    /// Réponse trop grande ou interrompue : erreur (`TooLarge`, `Interrupted`).
    Strict,
    /// Réponse trop grande ou interrompue : corps absent (`None`), statut gardé.
    Lenient,
}

/// Unité d'un en-tête d'attente propre à un service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitUnit {
    /// Durée en secondes.
    Seconds,
    /// Durée en millisecondes.
    Milliseconds,
    /// Heure de reprise, en secondes Unix.
    UnixSeconds,
    /// Heure de reprise, en millisecondes Unix.
    UnixMilliseconds,
}

/// En-tête par lequel un service dit combien attendre après un `429`, lu quand la réponse n'a pas
/// de `Retry-After`. L'attente reste bornée par [`crate::RetryPolicy::max_retry_after`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitHeader {
    /// Nom de l'en-tête.
    pub name: HeaderName,
    /// Unité de sa valeur.
    pub unit: WaitUnit,
}

impl WaitHeader {
    /// Attente lue dans `headers` à l'heure `now` ; une heure passée donne une attente nulle, une
    /// valeur absente ou illisible aucune.
    fn read(&self, headers: &HeaderMap, now: SystemTime) -> Option<Duration> {
        let value: f64 = headers
            .get(&self.name)?
            .to_str()
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let seconds = match self.unit {
            WaitUnit::Seconds | WaitUnit::UnixSeconds => value,
            WaitUnit::Milliseconds | WaitUnit::UnixMilliseconds => value / 1000.0,
        };
        let read = Duration::try_from_secs_f64(seconds).ok()?;
        match self.unit {
            WaitUnit::Seconds | WaitUnit::Milliseconds => Some(read),
            WaitUnit::UnixSeconds | WaitUnit::UnixMilliseconds => {
                Some(read.saturating_sub(now.duration_since(UNIX_EPOCH).ok()?))
            }
        }
    }
}

/// `Retry-After` : secondes, ou date HTTP (RFC 9110 §10.2.3) comptée depuis `now` (une date
/// passée donne une attente nulle).
fn retry_after(headers: &HeaderMap, now: SystemTime) -> Option<Duration> {
    let text = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    match text.parse::<u64>() {
        Ok(seconds) => Some(Duration::from_secs(seconds)),
        Err(_) => httpdate::parse_http_date(text)
            .ok()
            .map(|date| date.duration_since(now).unwrap_or_default()),
    }
}

/// Vrai si des champs encodés (paramètres d'une adresse, formulaire) portent déjà `name`.
fn carries(encoded: &[u8], name: &str) -> bool {
    form_urlencoded::parse(encoded).any(|(field, _)| field == name)
}

/// Refus d'un nom de champ secret déjà porté par la requête.
fn field_taken() -> OutboundError {
    OutboundError::invalid("champs secrets du corps : nom déjà pris")
}

/// Corps d'une requête, effacé de la mémoire à la libération.
pub struct Body {
    content_type: HeaderValue,
    bytes: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Body")
            .field("content_type", &self.content_type)
            .field("len", &self.bytes.len())
            .finish()
    }
}

impl Body {
    /// Document JSON (`application/json`).
    pub fn json(value: &serde_json::Value) -> Result<Self, OutboundError> {
        serde_json::to_vec(value)
            .map(Self::json_bytes)
            .map_err(|_| OutboundError::invalid("corps impossible à encoder"))
    }

    /// Octets d'un document JSON déjà encodé.
    pub fn json_bytes(bytes: Vec<u8>) -> Self {
        Self::bytes(HeaderValue::from_static("application/json"), bytes)
    }

    /// Formulaire (`application/x-www-form-urlencoded`), champs encodés.
    pub fn form(pairs: &[(&str, &str)]) -> Self {
        let mut serializer = form_urlencoded::Serializer::new(String::new());
        for (name, value) in pairs {
            serializer.append_pair(name, value);
        }
        Self::bytes(
            HeaderValue::from_static("application/x-www-form-urlencoded"),
            serializer.finish().into_bytes(),
        )
    }

    /// Même corps avec les champs secrets `fields` : à la fin d'un formulaire, ou au début d'un
    /// objet JSON. Refus si le corps n'est ni l'un ni l'autre, ou porte déjà un de ces noms au
    /// premier niveau.
    fn with_secret_fields(&self, fields: &[(&str, &SecretString)]) -> Result<Self, OutboundError> {
        let kind = self
            .content_type
            .to_str()
            .ok()
            .and_then(|kind| kind.split(';').next())
            .map(|kind| kind.trim().to_ascii_lowercase());
        let bytes = match kind.as_deref() {
            Some("application/x-www-form-urlencoded") => self.form_with(fields)?,
            Some("application/json") => self.json_with(fields)?,
            _ => {
                return Err(OutboundError::invalid(
                    "champs secrets du corps : formulaire ou objet JSON attendu",
                ))
            }
        };
        Ok(Self {
            content_type: self.content_type.clone(),
            bytes,
        })
    }

    fn form_with(
        &self,
        fields: &[(&str, &SecretString)],
    ) -> Result<Zeroizing<Vec<u8>>, OutboundError> {
        if fields.iter().any(|(name, _)| carries(&self.bytes, name)) {
            return Err(field_taken());
        }
        let encoded_len = |text: &str| -> usize {
            form_urlencoded::byte_serialize(text.as_bytes())
                .map(str::len)
                .sum()
        };
        // Taille exacte réservée avant d'écrire : aucune copie d'un secret laissée par une
        // réallocation
        let added: usize = fields
            .iter()
            .map(|(name, value)| encoded_len(name) + encoded_len(value.expose_secret()) + 2)
            .sum();
        let mut bytes = Zeroizing::new(Vec::with_capacity(self.bytes.len() + added));
        bytes.extend_from_slice(&self.bytes);
        for (name, value) in fields {
            if !bytes.is_empty() {
                bytes.push(b'&');
            }
            for part in form_urlencoded::byte_serialize(name.as_bytes()) {
                bytes.extend_from_slice(part.as_bytes());
            }
            bytes.push(b'=');
            for part in form_urlencoded::byte_serialize(value.expose_secret().as_bytes()) {
                bytes.extend_from_slice(part.as_bytes());
            }
        }
        Ok(bytes)
    }

    fn json_with(
        &self,
        fields: &[(&str, &SecretString)],
    ) -> Result<Zeroizing<Vec<u8>>, OutboundError> {
        let not_object = || OutboundError::invalid("champs secrets du corps : objet JSON attendu");
        let members: BTreeMap<String, IgnoredAny> =
            serde_json::from_slice(&self.bytes).map_err(|_| not_object())?;
        if fields.iter().any(|(name, _)| members.contains_key(*name)) {
            return Err(field_taken());
        }
        // Le premier octet non blanc d'un objet JSON lisible est son accolade ouvrante
        let open = self
            .bytes
            .iter()
            .position(|byte| *byte == b'{')
            .ok_or_else(not_object)?;
        let rest = &self.bytes[open + 1..];
        // Taille écrite au plus : un octet s'écrit en six au plus (`\u00XX`)
        let added: usize = fields
            .iter()
            .map(|(name, value)| 6 * (name.len() + value.expose_secret().len()) + 6)
            .sum();
        let mut bytes = Zeroizing::new(Vec::with_capacity(rest.len() + 1 + added));
        bytes.push(b'{');
        for (index, (name, value)) in fields.iter().enumerate() {
            if index > 0 {
                bytes.push(b',');
            }
            serde_json::to_writer(&mut *bytes, name).map_err(|_| not_object())?;
            bytes.push(b':');
            serde_json::to_writer(&mut *bytes, value.expose_secret()).map_err(|_| not_object())?;
        }
        if !members.is_empty() && !fields.is_empty() {
            bytes.push(b',');
        }
        bytes.extend_from_slice(rest);
        Ok(bytes)
    }

    /// Octets avec leur type.
    pub fn bytes(content_type: HeaderValue, bytes: Vec<u8>) -> Self {
        Self {
            content_type,
            bytes: Zeroizing::new(bytes),
        }
    }

    /// Taille du corps en octets (mesures d'un module : jamais le contenu).
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Vrai si le corps est vide.
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

/// Classement d'une réponse hors `2xx` propre à un service (type d'erreur lu dans le corps).
pub type Classifier = fn(u16, &[u8]) -> ErrorClass;

fn status_class(status: u16, _body: &[u8]) -> ErrorClass {
    ErrorClass::of_status(status)
}

/// Requête sortante.
pub struct OutboundRequest<'a> {
    destination: Destination<'a>,
    method: Method,
    effect: Effect,
    headers: HeaderMap,
    auth: Option<Auth<'a>>,
    signature: Option<HttpSignature<'a>>,
    body: Option<Body>,
    operation: &'static str,
    read: BodyRead,
    classifier: Classifier,
    limiter: Option<&'a RateLimiter>,
    cancellation: Option<&'a CancellationToken>,
    max_attempts: Option<u32>,
    wait_header: Option<&'a WaitHeader>,
}

impl fmt::Debug for OutboundRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutboundRequest")
            .field("operation", &self.operation)
            .field("method", &self.method)
            .field("destination", &self.destination)
            .field("effect", &self.effect)
            .finish_non_exhaustive()
    }
}

impl<'a> OutboundRequest<'a> {
    /// Requête `method` vers `destination` ; `operation` nomme l'appel dans les mesures et les
    /// journaux (jamais d'adresse). Effet par défaut : lecture pour `GET`, `HEAD`, `OPTIONS`,
    /// écriture sinon. Corps lu strictement, statuts classés par [`ErrorClass::of_status`].
    pub fn new(operation: &'static str, method: Method, destination: Destination<'a>) -> Self {
        let effect = if matches!(method, Method::GET | Method::HEAD | Method::OPTIONS) {
            Effect::Read
        } else {
            Effect::Write
        };
        Self {
            destination,
            method,
            effect,
            headers: HeaderMap::new(),
            auth: None,
            signature: None,
            body: None,
            operation,
            read: BodyRead::Strict,
            classifier: status_class,
            limiter: None,
            cancellation: None,
            max_attempts: None,
            wait_header: None,
        }
    }

    /// Effet déclaré.
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// En-tête ajouté (valeur sensible déjà marquée par l'appelant).
    pub fn header(mut self, name: HeaderName, value: HeaderValue) -> Self {
        self.headers.insert(name, value);
        self
    }

    /// En-têtes ajoutés.
    pub fn headers(mut self, headers: HeaderMap) -> Self {
        self.headers.extend(headers);
        self
    }

    /// Authentification appliquée au dernier moment.
    pub fn auth(mut self, auth: Auth<'a>) -> Self {
        self.auth = Some(auth);
        self
    }

    /// Signature HTTP de la requête, en plus de son authentification : calculée à chaque essai
    /// sur l'adresse envoyée, le corps et l'heure de l'essai ([`HttpSignature`]). Ses en-têtes
    /// (`date`, `digest`, identifiant de requête, `signature`) remplacent ceux du même nom.
    pub fn signature(mut self, signature: HttpSignature<'a>) -> Self {
        self.signature = Some(signature);
        self
    }

    /// Corps.
    pub fn body(mut self, body: Body) -> Self {
        self.body = Some(body);
        self
    }

    /// Lecture du corps de la réponse.
    pub fn read(mut self, read: BodyRead) -> Self {
        self.read = read;
        self
    }

    /// Classement des réponses hors `2xx` propre au service.
    pub fn classifier(mut self, classifier: Classifier) -> Self {
        self.classifier = classifier;
        self
    }

    /// Seau de débit à respecter avant chaque essai.
    pub fn limiter(mut self, limiter: &'a RateLimiter) -> Self {
        self.limiter = Some(limiter);
        self
    }

    /// Jeton d'annulation.
    pub fn cancellation(mut self, cancellation: &'a CancellationToken) -> Self {
        self.cancellation = Some(cancellation);
        self
    }

    /// Essais au plus pour cette requête, sans dépasser la politique du client (au moins un) :
    /// un appelant qui reprend lui-même y passe le reste de son budget d'essais.
    pub fn max_attempts(mut self, attempts: u32) -> Self {
        self.max_attempts = Some(attempts.max(1));
        self
    }

    /// En-tête d'attente propre au service, lu sur un `429` sans `Retry-After`.
    pub fn wait_header(mut self, header: &'a WaitHeader) -> Self {
        self.wait_header = Some(header);
        self
    }

    fn is_write(&self) -> bool {
        matches!(self.effect, Effect::Write)
    }

    fn is_cancelled(&self) -> bool {
        self.cancellation
            .is_some_and(CancellationToken::is_cancelled)
    }
}

/// Réponse reçue (dernier essai).
pub struct OutboundResponse {
    /// Statut HTTP.
    pub status: u16,
    /// En-têtes (sans `Set-Cookie` ; sans `Content-Encoding` ni `Content-Length` d'un corps
    /// décompressé).
    pub headers: HeaderMap,
    /// Corps, décompressé ; `None` en lecture tolérante d'une réponse trop grande, interrompue ou
    /// illisible, et pour une réponse illisible hors `2xx`.
    pub body: Option<Vec<u8>>,
    /// Attente demandée : `Retry-After` (secondes ou date), sinon, sur un `429`, l'en-tête propre
    /// au service ([`WaitHeader`]).
    pub retry_after: Option<Duration>,
    /// Classe d'une réponse hors `2xx` (`None` : succès).
    pub class: Option<ErrorClass>,
    /// Écriture qui a reçu un `5xx` : elle a pu être appliquée, jamais rejouée.
    pub outcome_unknown: bool,
    /// Essais faits.
    pub attempts: u32,
}

impl fmt::Debug for OutboundResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Ni en-têtes ni corps : ils peuvent porter un jeton
        f.debug_struct("OutboundResponse")
            .field("status", &self.status)
            .field("class", &self.class)
            .field("body_len", &self.body.as_ref().map(Vec::len))
            .field("outcome_unknown", &self.outcome_unknown)
            .field("attempts", &self.attempts)
            .finish_non_exhaustive()
    }
}

impl OutboundResponse {
    /// Statut `2xx`.
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Corps lu (vide s'il est absent).
    pub fn body_bytes(&self) -> &[u8] {
        self.body.as_deref().unwrap_or_default()
    }
}

/// Observation de chaque essai (mesures d'un module) : réponse reçue ou échec, durée.
pub trait AttemptObserver: Send + Sync {
    /// Un essai de l'opération `operation` est terminé.
    fn attempt(
        &self,
        operation: &'static str,
        outcome: Result<&OutboundResponse, &OutboundError>,
        elapsed: Duration,
    );
}

/// Client sortant d'un module.
pub struct OutboundClient {
    user_agent: &'static str,
    settings: HttpSettings,
    tls: Arc<ClientConfig>,
    /// Adresses fixes de production (HTTPS seulement).
    fixed: Client,
    /// Adresses fixes de la boucle locale des essais (HTTP, sans mandataire).
    local: Client,
    resolver: Arc<dyn HostResolver>,
    local_tests: bool,
    observer: Option<Arc<dyn AttemptObserver>>,
}

impl fmt::Debug for OutboundClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutboundClient")
            .field("user_agent", &self.user_agent)
            .field("local_tests", &self.local_tests)
            .finish_non_exhaustive()
    }
}

/// Client `reqwest` avec la configuration TLS de `lyxal_crypto`.
fn http_client(
    tls: &ClientConfig,
    user_agent: &'static str,
    settings: &HttpSettings,
    https_only: bool,
    proxy: bool,
    pinned: Option<(&str, &[SocketAddr])>,
) -> Result<Client, OutboundError> {
    let mut builder = Client::builder()
        .use_preconfigured_tls(tls.clone())
        .https_only(https_only)
        .redirect(Policy::none())
        .connect_timeout(settings.connect_timeout)
        .timeout(settings.request_timeout)
        .user_agent(user_agent);
    if !proxy {
        builder = builder.no_proxy();
    }
    builder = match settings.version {
        HttpVersion::Http1 => builder.http1_only(),
        HttpVersion::Auto => builder,
        HttpVersion::Http2Only => builder.http2_prior_knowledge(),
    };
    if let Some((host, addresses)) = pinned {
        builder = builder.resolve_to_addrs(host, addresses);
    }
    builder
        .build()
        .map_err(|_| OutboundError::invalid("client HTTP impossible"))
}

impl OutboundClient {
    /// Client de production : noms résolus par le système, `User-Agent: user_agent`
    /// (`lyxal-<module>`).
    pub fn new(user_agent: &'static str, settings: HttpSettings) -> Result<Self, OutboundError> {
        Self::build(user_agent, settings, Arc::new(SystemResolver), false)
    }

    /// Réservé aux essais : noms des destinations déclarées ou choisies résolus par `resolver` ;
    /// seule la boucle locale est permise en plus des adresses publiques, et l'appel d'une
    /// adresse `https://` est fait en HTTP vers le faux service local. Tous les autres contrôles
    /// restent appliqués.
    pub fn for_local_tests(
        user_agent: &'static str,
        settings: HttpSettings,
        resolver: impl HostResolver + 'static,
    ) -> Result<Self, OutboundError> {
        Self::build(user_agent, settings, Arc::new(resolver), true)
    }

    fn build(
        user_agent: &'static str,
        mut settings: HttpSettings,
        resolver: Arc<dyn HostResolver>,
        local_tests: bool,
    ) -> Result<Self, OutboundError> {
        settings.max_response_bytes = settings.max_response_bytes.min(MAX_RESPONSE_BYTES_LIMIT);
        settings.retry.attempts = settings.retry.attempts.max(1);
        let alpn_protocols = match settings.version {
            HttpVersion::Http1 => Vec::new(),
            HttpVersion::Auto => vec![b"h2".to_vec(), b"http/1.1".to_vec()],
            HttpVersion::Http2Only => vec![b"h2".to_vec()],
        };
        let tls = tls_client_config(&TlsClientOptions {
            verification: TlsServerVerification::WebPki,
            alpn_protocols,
            ..TlsClientOptions::default()
        })
        .map_err(|_| OutboundError::invalid("configuration TLS impossible"))?;
        let fixed = http_client(
            &tls,
            user_agent,
            &settings,
            true,
            settings.system_proxy,
            None,
        )?;
        let local = http_client(&tls, user_agent, &settings, false, false, None)?;
        Ok(Self {
            user_agent,
            settings,
            tls,
            fixed,
            local,
            resolver,
            local_tests,
            observer: None,
        })
    }

    /// Même client, chaque essai observé (mesures).
    pub fn with_observer(mut self, observer: Arc<dyn AttemptObserver>) -> Self {
        self.observer = Some(observer);
        self
    }

    /// Réglages.
    pub fn settings(&self) -> &HttpSettings {
        &self.settings
    }

    /// Envoie la requête avec débit, reprises et annulation ; rend la réponse du dernier essai
    /// (tout statut) ou l'échec du dernier essai.
    pub async fn send(
        &self,
        request: OutboundRequest<'_>,
    ) -> Result<OutboundResponse, OutboundError> {
        let mut retry = self.settings.retry;
        if let Some(max) = request.max_attempts {
            retry.attempts = retry.attempts.min(max);
        }
        let mut attempt = 1;
        loop {
            match (request.limiter, request.cancellation) {
                (Some(limiter), Some(cancellation)) => tokio::select! {
                    biased;
                    _ = cancellation.cancelled() => return Err(OutboundError::cancelled()),
                    _ = limiter.acquire() => {}
                },
                (Some(limiter), None) => limiter.acquire().await,
                (None, _) if request.is_cancelled() => return Err(OutboundError::cancelled()),
                (None, _) => {}
            }
            let started = Instant::now();
            let outcome = match request.cancellation {
                // Une écriture partie n'est jamais abandonnée : son issue serait inconnue
                Some(cancellation) if !request.is_write() => tokio::select! {
                    biased;
                    _ = cancellation.cancelled() => return Err(OutboundError::cancelled()),
                    outcome = self.once(&request, attempt) => outcome,
                },
                _ => self.once(&request, attempt).await,
            };
            if let Some(observer) = &self.observer {
                observer.attempt(request.operation, outcome.as_ref(), started.elapsed());
            }
            let (retryable, class, retry_after, status) = match &outcome {
                Ok(response) if response.is_success() => return outcome,
                Ok(response) => {
                    let class = response.class.unwrap_or(ErrorClass::Permanent);
                    let retryable = if request.is_write() {
                        class == ErrorClass::RateLimited
                    } else {
                        class.is_retryable()
                    };
                    let retry_after =
                        (class == ErrorClass::RateLimited).then_some(response.retry_after);
                    (
                        retryable,
                        class,
                        retry_after.flatten(),
                        Some(response.status),
                    )
                }
                Err(error) => {
                    // Écriture : jamais reprise sur un échec de transport (décision I17)
                    let retryable = !request.is_write()
                        && matches!(
                            error.failure,
                            Failure::Resolve
                                | Failure::Connect
                                | Failure::Timeout
                                | Failure::Interrupted
                        );
                    (retryable, error.class(), None, error.status)
                }
            };
            // Un `Retry-After` met en pause le limiteur partagé, même quand cet appel ne reprend
            // plus (dernier essai, `RetryPolicy::NONE`) : les appels suivants du même compte
            // respectent l'attente demandée par le fournisseur.
            if let (Some(limiter), Some(after)) = (request.limiter, retry_after) {
                limiter.pause(after.min(retry.max_retry_after)).await;
            }
            if !retryable || attempt >= retry.attempts {
                return outcome;
            }
            let wait = retry.wait(retry_after, attempt);
            tracing::info!(
                operation = request.operation,
                class = ?class,
                status,
                attempt,
                wait_ms = u64::try_from(wait.as_millis()).unwrap_or(u64::MAX),
                "appel sortant repris"
            );
            match request.cancellation {
                Some(cancellation) => tokio::select! {
                    biased;
                    _ = cancellation.cancelled() => return Err(OutboundError::cancelled()),
                    _ = tokio::time::sleep(wait) => {}
                },
                None => tokio::time::sleep(wait).await,
            }
            attempt += 1;
        }
    }

    /// Un essai.
    async fn once(
        &self,
        request: &OutboundRequest<'_>,
        attempt: u32,
    ) -> Result<OutboundResponse, OutboundError> {
        let write = request.is_write();
        let (client, mut url) = match request.destination {
            Destination::Fixed(fixed) => {
                let client = if fixed.is_local() {
                    self.local.clone()
                } else {
                    self.fixed.clone()
                };
                (client, Url::clone(fixed))
            }
            Destination::Declared { url, hosts } => {
                if hosts == HostRule::AnyPublic {
                    return Err(OutboundError::forbidden("hôtes non déclarés"));
                }
                self.pinned(url, hosts, &[]).await?
            }
            Destination::UserChosen {
                url,
                hosts,
                allowed_hosts,
            } => self.pinned(url, hosts, allowed_hosts).await?,
        };
        let mut builder_headers = request.headers.clone();
        // Champs secrets du corps : corps de l'essai avec eux, jamais dans l'adresse
        let keyed = match &request.auth {
            Some(Auth::BodyFields(fields)) => {
                let query = url.query().unwrap_or_default().as_bytes();
                if fields.iter().any(|(name, _)| carries(query, name)) {
                    return Err(field_taken());
                }
                let body = request.body.as_ref().ok_or_else(|| {
                    OutboundError::invalid("champs secrets du corps : aucun corps")
                })?;
                Some(body.with_secret_fields(fields)?)
            }
            _ => None,
        };
        let sent = keyed.as_ref().or(request.body.as_ref());
        if let Some(auth) = &request.auth {
            match auth {
                Auth::ApiKeyQuery { name, key } => {
                    url.query_pairs_mut().append_pair(name, key.expose_secret());
                }
                // Signature AWS : calculée à chaque essai sur l'adresse envoyée et le corps
                Auth::AwsSigV4(credentials) => {
                    let payload = sent.map_or(&[][..], |body| body.bytes.as_slice());
                    for (name, value) in
                        sigv4::sign(credentials, &request.method, &mut url, payload, now_unix())?
                    {
                        builder_headers.insert(name, value);
                    }
                }
                _ => {}
            }
            for (name, value) in auth.headers()? {
                builder_headers.insert(name, value);
            }
        }
        if let Effect::IdempotentWrite { key_header, key } = &request.effect {
            builder_headers.insert(key_header.clone(), key.clone());
        }
        // Signature HTTP : calculée à chaque essai, une fois l'adresse envoyée connue
        // (paramètre d'une clé compris), sur les octets du corps et l'heure de l'essai
        if let Some(signature) = &request.signature {
            let body = sent.map(|body| body.bytes.as_slice());
            for (name, value) in signature.sign(&request.method, &url, body, now_unix())? {
                builder_headers.insert(name, value);
            }
        }
        let mut builder = client.request(request.method.clone(), url);
        if let Some(body) = sent {
            builder_headers.insert(CONTENT_TYPE, body.content_type.clone());
            builder = builder.body(body.bytes.to_vec());
        }
        let mut response = builder
            .headers(builder_headers)
            .send()
            .await
            .map_err(|error| {
                // L'erreur n'est jamais affichée : elle peut contenir l'adresse (un secret)
                if error.is_builder() {
                    OutboundError::invalid("requête refusée avant l'envoi")
                } else if error.is_connect() {
                    OutboundError::new(Failure::Connect, "connexion impossible")
                } else if error.is_timeout() {
                    OutboundError {
                        outcome_unknown: write,
                        ..OutboundError::new(Failure::Timeout, "délai dépassé")
                    }
                } else {
                    OutboundError {
                        outcome_unknown: write,
                        ..OutboundError::new(Failure::Interrupted, "échange interrompu")
                    }
                }
            })?;
        let status = response.status().as_u16();
        let mut headers = response.headers().clone();
        headers.remove(SET_COOKIE);
        let now = SystemTime::now();
        let retry_after = retry_after(&headers, now).or_else(|| {
            request
                .wait_header
                .filter(|_| status == 429)
                .and_then(|header| header.read(&headers, now))
        });
        let limit = self.settings.max_response_bytes;
        let body = read_body(&mut response, limit, request.read, write, status).await?;
        let body = match body {
            Some(bytes) => decoded_body(&mut headers, bytes, limit, request.read, write, status)?,
            None => None,
        };
        let class = (!(200..300).contains(&status))
            .then(|| (request.classifier)(status, body.as_deref().unwrap_or_default()));
        Ok(OutboundResponse {
            status,
            headers,
            body,
            retry_after,
            class,
            // 5xx : le service a pu appliquer l'écriture avant d'échouer
            outcome_unknown: write && status >= 500,
            attempts: attempt,
        })
    }

    /// Destination déclarée ou choisie : adresse vérifiée, nom résolu, chaque adresse obtenue
    /// vérifiée ; client épinglé sur ces adresses, sans mandataire.
    async fn pinned(
        &self,
        url: &str,
        hosts: HostRule<'_>,
        allowed_hosts: &[String],
    ) -> Result<(Client, Url), OutboundError> {
        let mut vetted = vet(url, hosts, allowed_hosts)?;
        let addresses = tokio::time::timeout(
            self.settings.request_timeout,
            self.resolver.lookup(&vetted.host, vetted.port),
        )
        .await
        .map_err(|_| OutboundError::new(Failure::Resolve, "résolution trop longue"))?
        .map_err(|_| OutboundError::new(Failure::Resolve, "nom introuvable"))?;
        if addresses.is_empty() {
            return Err(OutboundError::new(Failure::Resolve, "nom introuvable"));
        }
        let allowed = |address: &SocketAddr| {
            let ip = address.ip();
            !forbidden_ip(ip) || (self.local_tests && ip.is_loopback())
        };
        if !addresses.iter().all(allowed) {
            return Err(OutboundError::forbidden(
                "adresse résolue privée, locale ou réservée",
            ));
        }
        if self.local_tests {
            // Faux service local en HTTP : même chemin, même hôte annoncé
            vetted
                .url
                .set_scheme("http")
                .map_err(|_| OutboundError::invalid("adresse de test invalide"))?;
        }
        let client = http_client(
            &self.tls,
            self.user_agent,
            &self.settings,
            !self.local_tests,
            false,
            Some((&vetted.host, &addresses)),
        )?;
        Ok((client, vetted.url))
    }
}

/// Corps d'une réponse, `limit` octets au plus.
async fn read_body(
    response: &mut reqwest::Response,
    limit: usize,
    read: BodyRead,
    write: bool,
    status: u16,
) -> Result<Option<Vec<u8>>, OutboundError> {
    let failed = |failure: Failure, detail: &'static str| OutboundError {
        failure,
        status: Some(status),
        // Écriture reçue, réponse illisible : issue inconnue
        outcome_unknown: write,
        detail,
    };
    let too_large = || match read {
        BodyRead::Strict => Err(failed(Failure::TooLarge, "réponse trop grande")),
        BodyRead::Lenient => Ok(None),
    };
    if response
        .content_length()
        .is_some_and(|length| length > limit as u64)
    {
        return too_large();
    }
    let mut body = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                if body.len() + chunk.len() > limit {
                    return too_large();
                }
                body.extend_from_slice(&chunk);
            }
            Ok(None) => return Ok(Some(body)),
            Err(_) => {
                return match read {
                    BodyRead::Strict => Err(failed(Failure::Interrupted, "réponse interrompue")),
                    BodyRead::Lenient => Ok(None),
                }
            }
        }
    }
}

/// Corps rendu en clair selon `Content-Encoding`. Hors `2xx`, un corps illisible laisse le statut
/// parler (corps absent).
fn decoded_body(
    headers: &mut HeaderMap,
    bytes: Vec<u8>,
    limit: usize,
    read: BodyRead,
    write: bool,
    status: u16,
) -> Result<Option<Vec<u8>>, OutboundError> {
    let (failure, detail) = match encoding(headers) {
        Encoding::Identity => return Ok(Some(bytes)),
        // Réponse sans contenu (`HEAD`, `204`) : rien à décoder
        _ if bytes.is_empty() => return Ok(Some(bytes)),
        Encoding::Gzip => match gunzip(&bytes, limit) {
            Ok(content) => {
                headers.remove(CONTENT_ENCODING);
                headers.remove(CONTENT_LENGTH);
                return Ok(Some(content));
            }
            Err(DecodeError::TooLarge) => (Failure::TooLarge, "réponse décompressée trop grande"),
            Err(DecodeError::Corrupt) => (Failure::Unreadable, "réponse gzip illisible"),
        },
        Encoding::Unknown => (
            Failure::Unreadable,
            "encodage de la réponse non pris en charge",
        ),
    };
    let unread_status = failure == Failure::Unreadable && !(200..300).contains(&status);
    if read == BodyRead::Lenient || unread_status {
        return Ok(None);
    }
    Err(OutboundError {
        failure,
        status: Some(status),
        outcome_unknown: write,
        detail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(name: &'static str, value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(name, HeaderValue::from_str(value).expect("valeur"));
        headers
    }

    #[test]
    fn retry_after_reads_seconds_and_dates() {
        let now = UNIX_EPOCH + Duration::from_secs(784_111_777);
        let read = |text: &str| retry_after(&headers("retry-after", text), now);
        assert_eq!(read(" 12 "), Some(Duration::from_secs(12)));
        assert_eq!(
            read("Sun, 06 Nov 1994 08:50:07 GMT"),
            Some(Duration::from_secs(30))
        );
        assert_eq!(read("Sun, 06 Nov 1994 08:00:00 GMT"), Some(Duration::ZERO));
        for refused in ["", "-3", "demain", "Sun, 32 Nov 1994 08:50:07 GMT"] {
            assert_eq!(read(refused), None, "{refused}");
        }
    }

    /// Site à l'adresse saisie dont le certificat est signé par lui-même : la poignée de main de la
    /// configuration de production échoue, la requête (et son secret) n'est jamais envoyée.
    #[tokio::test]
    async fn a_self_signed_certificate_receives_no_request() {
        use lyxal_crypto::rustls::{ServerConnection, StreamOwned};
        use lyxal_crypto::{
            tls_server_config, SecretBytes, TlsCertificateStore, TlsCertifiedKey, TlsServerOptions,
        };
        use std::io::Read;

        const CHAIN: &[u8] =
            include_bytes!("../../lyxal_crypto/tests/fixtures/tls_test_only/selfsigned.chain.pem");
        const KEY: &[u8] =
            include_bytes!("../../lyxal_crypto/tests/fixtures/tls_test_only/selfsigned.key.pem");
        let key = TlsCertifiedKey::from_pem(CHAIN, SecretBytes::new(KEY.to_vec()).expect("clé"))
            .expect("certificat");
        let config = tls_server_config(
            TlsCertificateStore::new(Some(key)),
            &TlsServerOptions::default(),
        )
        .expect("serveur TLS");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("écoute");
        let address = listener.local_addr().expect("adresse");
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().expect("connexion");
            let session = ServerConnection::new(config).expect("session");
            let mut stream = StreamOwned::new(session, socket);
            let mut received = [0_u8; 1];
            stream.read(&mut received).unwrap_or(0)
        });

        let settings = HttpSettings::default();
        let client = OutboundClient::new("lyxal-essai", settings).expect("client");
        let pinned = http_client(
            &client.tls,
            "lyxal-essai",
            &client.settings,
            true,
            false,
            Some(("site.example", &[address])),
        )
        .expect("client épinglé");
        let error = pinned
            .get(format!("https://site.example:{}/", address.port()))
            .header("authorization", "Bearer jeton-exemple")
            .send()
            .await
            .expect_err("certificat refusé");
        assert!(error.is_connect(), "échec de connexion (Failure::Connect)");
        assert_eq!(server.join().expect("serveur"), 0, "aucun octet de requête");
    }

    #[test]
    fn a_wait_header_is_read_in_its_unit() {
        let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let read = |unit, text: &str| {
            let name = HeaderName::from_static("x-attente");
            WaitHeader { name, unit }.read(&headers("x-attente", text), now)
        };
        assert_eq!(
            read(WaitUnit::Seconds, "2.5"),
            Some(Duration::from_millis(2500))
        );
        assert_eq!(
            read(WaitUnit::Milliseconds, "1500"),
            Some(Duration::from_millis(1500))
        );
        assert_eq!(
            read(WaitUnit::UnixSeconds, "1700000030"),
            Some(Duration::from_secs(30))
        );
        assert_eq!(
            read(WaitUnit::UnixSeconds, "1600000000"),
            Some(Duration::ZERO)
        );
        assert_eq!(
            read(WaitUnit::UnixMilliseconds, "1700000001000"),
            Some(Duration::from_secs(1))
        );
        for refused in ["", "-1", "NaN", "inf", "1e300", "bientôt"] {
            assert_eq!(read(WaitUnit::Seconds, refused), None, "{refused}");
        }
        let absent = WaitHeader {
            name: HeaderName::from_static("x-autre"),
            unit: WaitUnit::Seconds,
        };
        assert_eq!(absent.read(&headers("x-attente", "2"), now), None);
    }
}
