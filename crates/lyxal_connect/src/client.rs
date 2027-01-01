//! Exécution d'une opération de connecteur (décisions L27, L33) : [`ConnectClient`].
//!
//! Schéma « préparer, appeler hors transaction, lire » (décision L27) :
//!
//! 1. **Préparation** (`fn::connect_operation_prepare`, au nom de l'appelant ou de l'acteur
//!    désigné par la session système) : droits, visibilité, état, connecteur permis, portées,
//!    entrées validées par `lyxal_core`, version en service et son empreinte ;
//! 2. **Identifiants** : jeton d'accès OAuth par [`TokenSource`] (cache par nœud, renouvellement
//!    réservé), jeton `client_credentials`, de compte de service (assertion JWT RS256 signée
//!    par `lyxal_crypto`, plan §5.3) ou d'installation d'une application GitHub (JWT RS256 de
//!    l'application, PR A7) ou de session (appel de connexion fait avec les valeurs saisies,
//!    lot M1 : une connexion à la fois par connexion Lyxal, recul après un refus) gardé en
//!    mémoire, ou valeur saisie lue dans `lyxal_secrets` (clé,
//!    Basic, Bearer, clé composée, clé d'accès AWS signée à chaque essai par `lyxal_outbound`) ;
//!    jamais visibles des fonctions du connecteur ; un jeton appliqué en `bearer` prend le
//!    gabarit `token_template` du moyen quand il en déclare un ;
//! 3. **Fonction de requête** (`ConnectorRunner`, accès sans droits) : fonction déclarée du
//!    module (`fn::connect_declared_request`, avec la déclaration de l'opération) ou fonction
//!    propre du connecteur ; description contrôlée par [`RequestDescription`] ; adresse =
//!    adresse de base (déclarée, ou choisie et contrôlée pour le connecteur HTTP générique) +
//!    segments encodés, ou adresse complète d'une page suivante (même contrôle de l'hôte) ;
//! 4. **Transport** par `lyxal_outbound` (destination déclarée ou choisie, TLS de
//!    `lyxal_crypto`, débit, reprises sur `429`, `5xx` et panne pour une lecture ou une écriture
//!    idempotente, `outcome_unknown` d'une écriture jamais rejouée, annulation) ;
//! 5. **Fonction de réponse** (déclarée ou propre) : `fn::result_ok({ output, next })` ou un
//!    code de la liste fermée ;
//!    `CONNECT_REMOTE_RATE_LIMITED` et `CONNECT_REMOTE_UNAVAILABLE` sont repris dans le même
//!    budget d'essais (lecture ou écriture idempotente), `CONNECT_REMOTE_AUTH_FAILED` provoque au
//!    plus un renouvellement du jeton ;
//! 6. **Pagination** par `next`, remis tel quel comme `page` à la fonction de requête, jusqu'au
//!    plafond demandé et à celui des données ; une pagination `continue_operation` appelle
//!    l'opération de suite avec `next` pour entrées.
//!
//! Chaque sortie et chaque erreur portent la version et les empreintes du code qui les a
//! produites ([`DefinitionRef`]). Le dernier usage d'une connexion est noté au plus une fois par
//! minute et par nœud (`fn::connect_usage_touch`). Les durées des allers-retours vers la base et
//! de l'appel HTTP sont rendues ([`CallTimings`]) ; chaque appel est compté dans les mesures du
//! nœud et dans le cumul de son organisation ([`ConnectMetrics`], PR A6).
//!
//! [`ConnectClient::test`] mène l'opération d'essai d'une connexion (et « qui suis-je ») et
//! active une connexion par clé ; [`ConnectClient::whoami_with_token`] lit le compte extérieur
//! d'une autorisation OAuth dont la réponse du point de jeton ne le porte pas.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_outbound::auth::github_app::{app_jwt, installation_token};
use lyxal_outbound::auth::oauth2::{
    client_credentials, jwt_bearer, jwt_bearer_assertion, ClientAuth, JwtClaims, OAuthClient,
    TokenCache, TokenError,
};
use lyxal_outbound::auth::session::{login, logout, SessionBody, SessionLogin};
use lyxal_outbound::header::{HeaderMap, HeaderName, HeaderValue};
use lyxal_outbound::{
    Auth, Body, CancellationToken, Destination, Effect, Failure, HostRule, Method, OutboundClient,
    OutboundError, OutboundRequest, OutboundResponse, RateLimiter, SigV4Credentials, Url,
    WaitHeader,
};
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_surreal::{LyxalCallError, LyxalSurrealError, SurrealValue, ToSql};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Map, Value};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;
use tokio::sync::OnceCell;

use crate::address;
use crate::body_key::BodyKey;
use crate::catalog::{Catalog, Profile, RateLevel};
use crate::composite;
use crate::credentials::{
    client_secret, AppSigningKey, GithubAppKey, ServiceAccountKey, StaticCredentials,
};
use crate::encoder;
use crate::endpoints::Endpoints;
use crate::error::{
    ConnectError, ConnectResult, CANCELLED, CONNECTOR_FAILED, DEFINITION_INVALID,
    DESTINATION_FORBIDDEN, OUTCOME_UNKNOWN, REMOTE_AUTH_FAILED, REMOTE_RATE_LIMITED,
    REMOTE_UNAVAILABLE, REQUEST_INVALID, RESPONSE_INVALID, RESPONSE_TOO_LARGE, SCOPE_MISSING,
    SECRET_UNAVAILABLE, SIGNING_KEY_INVALID,
};
use crate::models::{
    AppRefParams, AppView, ConnectionActivateParams, ConnectionRefParams, ConnectionState,
    ConnectionTestParams, ConnectionView, DefinitionAuthParams, HostList, OperationPrepareParams,
    OperationPrepared, UsageTouchParams,
};
use crate::redact::Redaction;
use crate::redirect;
use crate::request::{RequestBody, RequestDescription, RequestRules, RESERVED_HEADERS};
use crate::response::{redaction_of, response_value, ResponseFormat};
use crate::runner::{ConnectorRunner, ResponseOutcome, RunnerKey};
use crate::session::{self, LoginBody};
use crate::signing::{self, RequestSigner};
use crate::store::ConnectStore;
use crate::tokens::{now_unix, TokenSource};
use crate::usage::{CallBytes, CallLabels, CallOutcome, CallOwner, ConnectMetrics};
use crate::MODULE_ID;

/// Plafond absolu de pages d'un appel.
pub const MAX_PAGES: u32 = 100;
/// Intervalle minimal entre deux notes du dernier usage d'une connexion (par nœud).
const TOUCH_EVERY: Duration = Duration::from_secs(60);
/// Intervalle de relecture du nombre de nœuds vivants (division du débit).
const NODES_EVERY: Duration = Duration::from_secs(60);
/// Attente plafond demandée par une fonction de réponse (`retry_after`).
const MAX_RETRY_AFTER: Duration = Duration::from_secs(60);
/// Marge avant l'échéance d'un jeton `client_credentials` ou de compte de service gardé.
const APP_TOKEN_MARGIN: i64 = 60;
/// Recul après un appel de connexion refusé (moyen `session`) : premier délai.
const SESSION_BACKOFF: Duration = Duration::from_secs(300);
/// Recul après des refus répétés : plafond.
const SESSION_BACKOFF_MAX: Duration = Duration::from_secs(3600);
/// Déconnexion refusée par le fournisseur.
const REMOTE_REJECTED: &str = "CONNECT_REMOTE_REJECTED";
/// Durée de vie demandée pour l'assertion d'un compte de service (une heure au plus chez Google).
const ASSERTION_SECONDS: i64 = 3600;

/// Code et version du connecteur qui ont produit une sortie ou une erreur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionRef {
    /// Connecteur.
    pub id: String,
    /// Version en service à la préparation.
    pub version: String,
    /// Empreinte en service lue avec la fonction de requête (dernière page).
    pub request_fingerprint: Option<String>,
    /// Empreinte en service lue avec la fonction de réponse (dernière page) ; différente de la
    /// précédente seulement si une publication a eu lieu entre les deux (noté, pas refusé).
    pub response_fingerprint: Option<String>,
}

/// Durées d'un appel (mesure des allers-retours vers la base).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CallTimings {
    /// `fn::connect_operation_prepare`.
    pub prepare: Duration,
    /// Lecture des identifiants (coffre-fort, renouvellement éventuel) ; nul si le jeton est
    /// gardé en mémoire.
    pub credentials: Duration,
    /// Fonctions de requête (toutes les pages).
    pub request_functions: Duration,
    /// Appels HTTP (toutes les pages, reprises comprises).
    pub http: Duration,
    /// Fonctions de réponse (toutes les pages).
    pub response_functions: Duration,
    /// Allers-retours vers la base : préparation, identifiants, fonctions du connecteur, dernier
    /// usage.
    pub round_trips: u32,
}

/// Demande d'exécution d'une opération (contrat des autres modules).
#[derive(Debug, Clone, Default)]
pub struct ExecuteRequest {
    /// Organisation (`auth_organization:<clé>`).
    pub tenant: String,
    /// Connexion (`connect_connection:<clé>`).
    pub connection: String,
    /// Opération `<connecteur>@<majeure>/<opération>`.
    pub operation: String,
    /// Entrées (validées par le schéma de l'opération).
    pub input: Value,
    /// Acteur au nom de qui l'appel est fait (obligatoire par la session système ; sinon
    /// l'appelant).
    pub actor: Option<String>,
    /// Clé d'idempotence d'une écriture (sinon tirée par `OsRng` si l'opération en déclare une).
    pub idempotency_key: Option<String>,
    /// Pages au plus (1 par défaut, plafonné par les données et à [`MAX_PAGES`]).
    pub max_pages: Option<u32>,
    /// Page de départ (`next` d'un appel précédent).
    pub page: Option<Value>,
    /// Langue des erreurs.
    pub language: Option<String>,
    /// Arrêt demandé par l'appelant.
    pub cancellation: Option<CancellationToken>,
}

/// Résultat d'une exécution.
#[derive(Debug, Clone)]
pub struct ExecuteOutput {
    /// Opération exécutée.
    pub operation: String,
    /// Statut HTTP de la dernière réponse.
    pub status: u16,
    /// Sortie : celle de la page si une seule page a été lue, sinon la liste des sorties.
    pub output: Value,
    /// Sortie de chaque page lue, dans l'ordre.
    pub pages: Vec<Value>,
    /// Page suivante non lue (plafond atteint) : à remettre dans [`ExecuteRequest::page`].
    pub next: Option<Value>,
    /// Vrai si la liste s'arrête avant sa fin parce que le service refuse de lire plus loin
    /// (plafond de rang) : la recherche est à resserrer pour lire le reste.
    pub truncated: bool,
    /// Version et empreintes du code du connecteur.
    pub definition: DefinitionRef,
    /// Durées de l'appel.
    pub timings: CallTimings,
}

/// Échec d'une exécution : code `CONNECT_*` (ou de la base), détail sans secret, issue inconnue
/// d'une écriture, version et empreintes quand l'appel a été préparé.
#[derive(Debug)]
pub struct ExecuteError {
    /// Erreur.
    pub error: ConnectError,
    /// Détail rendu par la fonction de réponse (`provider_code`, `status`, `retry_after`) ou
    /// par Rust ; jamais de secret ni d'adresse.
    pub details: Value,
    /// Écriture partie sans issue connue : elle a pu être appliquée, jamais rejouée.
    pub outcome_unknown: bool,
    /// Version et empreintes du code du connecteur, si l'appel a été préparé.
    pub definition: Option<DefinitionRef>,
    /// Vrai si l'échec vient du service ou du connecteur (après la préparation) : un essai le
    /// note comme un essai en échec ; faux pour un refus de la préparation (droits, état).
    pub remote: bool,
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)
    }
}

impl std::error::Error for ExecuteError {}

impl ExecuteError {
    fn local(error: ConnectError) -> Self {
        // Détail d'un refus de la base (champs refusés, portées manquantes…), sans secret
        let details = match &error {
            ConnectError::Surreal(LyxalSurrealError::Call(LyxalCallError::Business(business))) => {
                business.details.clone()
            }
            _ => Value::Null,
        };
        Self {
            error,
            details,
            outcome_unknown: false,
            definition: None,
            remote: false,
        }
    }

    fn remote(error: ConnectError, definition: &DefinitionRef) -> Self {
        Self {
            error,
            details: Value::Null,
            outcome_unknown: false,
            definition: Some(definition.clone()),
            remote: true,
        }
    }

    /// Code stable.
    pub fn code(&self) -> String {
        self.error.code()
    }

    /// Une nouvelle tentative peut réussir (jamais pour une écriture d'issue inconnue).
    pub fn is_retryable(&self) -> bool {
        !self.outcome_unknown && self.error.is_retryable()
    }
}

impl From<ExecuteError> for ConnectError {
    fn from(error: ExecuteError) -> Self {
        error.error
    }
}

/// Résultat d'un essai de connexion.
#[derive(Debug, Clone)]
pub struct TestOutcome {
    /// Essai réussi.
    pub ok: bool,
    /// Code de l'échec (sans détail sensible).
    pub code: Option<String>,
    /// Connexion après l'essai (activée si l'essai a réussi pour une connexion par clé).
    pub connection: ConnectionView,
}

/// Compte extérieur lu par l'opération « qui suis-je ».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// Identifiant.
    pub id: String,
    /// Libellé.
    pub label: Option<String>,
}

/// Exécutant des fonctions de connecteurs : prêt, ou ouvert au premier appel (l'accès
/// `lyxal_connect_runner` est défini par l'hôte après l'installation des modules).
enum RunnerSource {
    Ready(Arc<ConnectorRunner>),
    Lazy {
        base: Surreal<Any>,
        key: RunnerKey,
        timeout: Duration,
        cell: OnceCell<Arc<ConnectorRunner>>,
    },
}

/// Parties saisies d'une connexion, par nom déclaré.
type Parts = BTreeMap<String, SecretString>;

/// Identifiants d'un appel.
enum CallCredentials {
    None,
    Static(StaticCredentials),
    Token(SecretString),
    /// Jeton et parties saisies dont le moyen compose des en-têtes posés en plus du jeton
    /// (décision L49) : les parties sont lues dans `lyxal_secrets` pour l'appel, jamais gardées
    /// d'un appel à l'autre.
    Joined {
        token: SecretString,
        parts: Parts,
    },
}

impl CallCredentials {
    /// Jeton seul, ou jeton et parties jointes.
    fn of(token: SecretString, parts: Option<Parts>) -> Self {
        match parts {
            Some(parts) => Self::Joined { token, parts },
            None => Self::Token(token),
        }
    }
}

/// Moyen effectif de l'appel (`auth` du contexte préparé), en JSON.
fn declared_auth(prepared: &OperationPrepared) -> Value {
    prepared
        .auth
        .clone()
        .map(lyxal_surreal::Value::into_json_value)
        .unwrap_or(Value::Null)
}

/// Recul d'une connexion dont l'appel de connexion a été refusé.
#[derive(Debug, Clone, Copy)]
struct Refusal {
    /// Aucun nouvel appel de connexion avant cet instant.
    until: Instant,
    /// Délai appliqué (doublé au refus suivant).
    delay: Duration,
}

/// Jeton de session gardé par ce nœud, rangé **avec** l'identité de l'appel de connexion qui l'a
/// rendu ([`session::login_identity`]) et son échéance : les trois se lisent ensemble.
struct KeptSession {
    token: SecretString,
    identity: String,
    /// Échéance moins la marge (secondes Unix, exclue).
    until: i64,
}

/// Gardes des appels de connexion du moyen `session`, par nœud : un seul appel de connexion à la
/// fois par connexion Lyxal, recul après un refus des identifiants (5 minutes, doublées
/// jusqu'à 1 heure) pour ne pas faire verrouiller le compte chez le fournisseur, et jeton gardé
/// en mémoire, jamais rangé ailleurs.
#[derive(Default)]
struct SessionGuards {
    locks: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    refusals: Mutex<HashMap<String, Refusal>>,
    /// Jeton gardé de chaque connexion, avec l'identité de son appel de connexion : une seule
    /// entrée, lue d'une seule prise du verrou. Un jeton gardé sous une autre identité n'est
    /// jamais servi.
    tokens: Mutex<HashMap<String, KeptSession>>,
}

impl SessionGuards {
    /// Verrou de la connexion `connection`.
    fn lock_of(&self, connection: &str) -> Arc<tokio::sync::Mutex<()>> {
        self.locks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(connection.to_string())
            .or_default()
            .clone()
    }

    /// Vrai si un refus récent interdit encore un appel de connexion à `now`.
    fn backing_off(&self, connection: &str, now: Instant) -> bool {
        self.refusals
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(connection)
            .is_some_and(|refusal| now < refusal.until)
    }

    /// Note un refus à `now` : délai de 5 minutes, doublé à chaque refus suivant, 1 heure au plus.
    fn refused(&self, connection: &str, now: Instant) {
        let mut refusals = self.refusals.lock().unwrap_or_else(PoisonError::into_inner);
        let delay = match refusals.get(connection) {
            Some(previous) => (previous.delay * 2).min(SESSION_BACKOFF_MAX),
            None => SESSION_BACKOFF,
        };
        refusals.insert(
            connection.to_string(),
            Refusal {
                until: now + delay,
                delay,
            },
        );
    }

    /// Connexion acceptée : recul levé.
    fn accepted(&self, connection: &str) {
        self.refusals
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(connection);
    }

    /// Copie du jeton gardé de `connection` s'il vient d'un appel de connexion d'identité
    /// `identity` et vaut encore à `now` (secondes Unix) : jeton, identité et échéance lus
    /// ensemble. Un jeton gardé sous une autre identité n'est jamais rendu.
    fn kept(
        &self,
        connection: &str,
        identity: &str,
        now: i64,
    ) -> ConnectResult<Option<SecretString>> {
        let tokens = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
        match tokens.get(connection) {
            Some(kept) if kept.identity == identity && kept.until > now => {
                crate::credentials::copy(&kept.token).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// Garde `token`, rendu par un appel de connexion d'identité `identity`, jusqu'à `until`
    /// (exclu) : remplace le jeton gardé, quelle que soit son identité.
    fn keep(&self, connection: &str, identity: String, token: SecretString, until: i64) {
        self.tokens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                connection.to_string(),
                KeptSession {
                    token,
                    identity,
                    until,
                },
            );
    }

    /// Oublie le jeton gardé de `connection` s'il est encore `refused` (jeton que le service
    /// vient de refuser) ; un jeton déjà remplacé reste gardé.
    fn drop_refused(&self, connection: &str, refused: &SecretString) {
        let mut tokens = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
        if tokens
            .get(connection)
            .is_some_and(|kept| kept.token.expose_secret() == refused.expose_secret())
        {
            tokens.remove(connection);
        }
    }

    /// Connexion révoquée ou supprimée : gardes oubliées ; rend le jeton encore valable à `now`
    /// que ce nœud gardait (quelle que soit son identité), pour la déconnexion.
    fn forget(&self, connection: &str, now: i64) -> Option<SecretString> {
        self.accepted(connection);
        self.locks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(connection);
        self.tokens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(connection)
            .filter(|kept| kept.until > now)
            .map(|kept| kept.token)
    }
}

/// Lectures des parties jointes à un jeton (une à la fois par connexion et par nœud) et de la clé
/// de signature d'une application (une à la fois par application et par nœud, lot M3) : chaque
/// appel relit son secret dans `lyxal_secrets`, et deux lectures simultanées du même secret se
/// gênent (conflit de transaction sur son journal). Aucune valeur n'est gardée ici.
#[derive(Default)]
struct PartsReads {
    locks: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

impl PartsReads {
    /// Verrou des lectures de la connexion `connection`.
    fn lock_of(&self, connection: &str) -> Arc<tokio::sync::Mutex<()>> {
        self.locks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(connection.to_string())
            .or_default()
            .clone()
    }

    /// Lecture finie : le verrou `lock` de `connection` est retiré si plus aucun appel ne
    /// l'attend (il ne reste que cette référence et celle de la table).
    fn release(&self, connection: &str, lock: Arc<tokio::sync::Mutex<()>>) {
        let mut locks = self.locks.lock().unwrap_or_else(PoisonError::into_inner);
        if Arc::strong_count(&lock) <= 2 {
            locks.remove(connection);
        }
    }
}

/// Ce qu'il faut pour envoyer une requête décrite.
struct Target<'a> {
    base_url: &'a str,
    hosts: &'a HostList,
    user_chosen: bool,
    apply: &'a str,
    auth: &'a Value,
    /// Région d'une signature AWS (`aws_sigv4`), résolue avant l'envoi.
    region: Option<&'a str>,
    /// Signature de chaque requête par la clé de l'application (`request_signature` du moyen,
    /// décision L50), lue avant l'envoi.
    signature: Option<&'a RequestSigner>,
}

/// Client d'exécution des opérations, sur la session système de l'hôte.
pub struct ConnectClient {
    system: ConnectStore,
    system_client: Surreal<Any>,
    runner: RunnerSource,
    tokens: TokenSource,
    secrets: SecretsClient,
    http: Arc<OutboundClient>,
    endpoints: Endpoints,
    catalog: Catalog,
    app_tokens: TokenCache,
    sessions: SessionGuards,
    parts_reads: PartsReads,
    limiters: Mutex<HashMap<String, Arc<RateLimiter>>>,
    nodes: Mutex<(u32, Option<Instant>)>,
    touched: Mutex<HashMap<String, Instant>>,
    metrics: ConnectMetrics,
}

impl fmt::Debug for ConnectClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectClient").finish_non_exhaustive()
    }
}

/// Pièces d'un [`ConnectClient`].
pub struct ClientParts {
    /// Store de la session système (pool de l'hôte).
    pub system: ConnectStore,
    /// Connexion fixe de la session système (nœuds vivants, exécutant).
    pub system_client: Surreal<Any>,
    /// Jetons OAuth.
    pub tokens: TokenSource,
    /// Coffre-fort (client du module).
    pub secrets: SecretsClient,
    /// Client sortant du module.
    pub http: Arc<OutboundClient>,
    /// Adresses fixes des points de jeton (`client_credentials`).
    pub endpoints: Endpoints,
}

impl ConnectClient {
    /// Client sur un exécutant déjà ouvert.
    pub fn new(parts: ClientParts, runner: Arc<ConnectorRunner>) -> Self {
        Self::build(parts, RunnerSource::Ready(runner))
    }

    /// Client dont l'exécutant est ouvert au premier appel sur `base` (connexion fixe), avec la
    /// clé de l'accès `lyxal_connect_runner` et le délai d'instruction `timeout`.
    pub fn lazy(parts: ClientParts, key: RunnerKey, timeout: Duration) -> Self {
        let base = parts.system_client.clone();
        Self::build(
            parts,
            RunnerSource::Lazy {
                base,
                key,
                timeout,
                cell: OnceCell::new(),
            },
        )
    }

    fn build(parts: ClientParts, runner: RunnerSource) -> Self {
        Self {
            system: parts.system,
            system_client: parts.system_client,
            runner,
            tokens: parts.tokens,
            secrets: parts.secrets,
            http: parts.http,
            endpoints: parts.endpoints,
            catalog: Catalog::new(),
            app_tokens: TokenCache::new(),
            sessions: SessionGuards::default(),
            parts_reads: PartsReads::default(),
            limiters: Mutex::new(HashMap::new()),
            nodes: Mutex::new((1, None)),
            touched: Mutex::new(HashMap::new()),
            metrics: ConnectMetrics::new(),
        }
    }

    /// Client qui compte ses appels dans les mesures `metrics` du nœud (et leur cumul par
    /// organisation) ; sans elles, il les compte dans des mesures propres.
    pub fn with_metrics(mut self, metrics: ConnectMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Mesures du client.
    pub fn metrics(&self) -> &ConnectMetrics {
        &self.metrics
    }

    /// Catalogue (profils, liste et recherche).
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    async fn runner(&self) -> ConnectResult<Arc<ConnectorRunner>> {
        match &self.runner {
            RunnerSource::Ready(runner) => Ok(runner.clone()),
            RunnerSource::Lazy {
                base,
                key,
                timeout,
                cell,
            } => cell
                .get_or_try_init(|| async {
                    ConnectorRunner::connect(base, key.duplicate()?, *timeout)
                        .await
                        .map(Arc::new)
                })
                .await
                .cloned(),
        }
    }

    /// Exécute une opération au nom de l'appelant (`caller` : sa session, ou la session système
    /// avec un acteur désigné).
    pub async fn execute(
        &self,
        caller: &ConnectStore,
        request: ExecuteRequest,
    ) -> Result<ExecuteOutput, ExecuteError> {
        let options = RunOptions {
            max_pages: request.max_pages,
            page: request.page,
            language: request.language.clone(),
            cancellation: request.cancellation,
        };
        let prepare = OperationPrepareParams {
            tenant: request.tenant,
            connection: request.connection,
            operation: Some(request.operation),
            input: Some(request.input.into_value()),
            actor: request.actor,
            test: None,
            idempotency_key: request.idempotency_key,
            language: request.language,
        };
        self.run(caller, prepare, options)
            .await
            .map(|(output, _)| output)
    }

    /// Essai d'une connexion au nom de l'appelant : opération d'essai des données, puis
    /// « qui suis-je » si elle est déclarée et différente ; résultat noté
    /// (`fn::connect_connection_test_record`) ; connexion par clé en attente ou en erreur activée
    /// si l'essai réussit (`fn::connect_connection_activate`, compte extérieur lu par « qui
    /// suis-je »). Un refus de la préparation (droits, état) est rendu en erreur ; un échec chez
    /// le service est un essai en échec.
    pub async fn test(
        &self,
        caller: &ConnectStore,
        connection: &str,
        language: Option<String>,
    ) -> ConnectResult<TestOutcome> {
        let view = caller
            .connection_get(ConnectionRefParams {
                connection: connection.to_string(),
                language: language.clone(),
            })
            .await?;
        let probe = |operation: Option<String>| OperationPrepareParams {
            tenant: view.tenant.to_sql(),
            connection: view.id.to_sql(),
            operation,
            test: Some(true),
            language: language.clone(),
            ..Default::default()
        };
        let options = || RunOptions {
            language: language.clone(),
            ..RunOptions::default()
        };
        let mut outcome = self.run(caller, probe(None), options()).await;
        let mut account = None;
        if let Ok((output, prepared)) = &outcome {
            match prepared.whoami_operation.as_deref() {
                Some(whoami) if whoami == prepared.operation => {
                    account = account_of(&output.output);
                }
                Some(whoami) => {
                    let reference = format!("{}@{}/{whoami}", prepared.connector, prepared.major);
                    match self.run(caller, probe(Some(reference)), options()).await {
                        Ok((found, _)) => account = account_of(&found.output),
                        Err(error) => outcome = Err(error),
                    }
                }
                None => {}
            }
        }
        let failure = match outcome {
            Ok(_) => None,
            Err(error) if error.remote => Some(error.code()),
            Err(error) => return Err(error.error),
        };
        let mut failure = failure;
        let activable = failure.is_none()
            && view.auth_mode != "oauth2_code"
            && matches!(
                view.state,
                ConnectionState::Pending | ConnectionState::Error
            );
        if activable {
            let activated = self
                .system
                .connection_activate(ConnectionActivateParams {
                    connection: view.id.to_sql(),
                    account_id: account.as_ref().map(|a: &Account| a.id.clone()),
                    account_label: account.as_ref().and_then(|a| a.label.clone()),
                    language: language.clone(),
                })
                .await;
            if let Err(error) = activated {
                let error = ConnectError::from(error);
                // Base injoignable : rendue ; refus métier (compte déjà relié…) : essai en échec
                if matches!(
                    error,
                    ConnectError::Surreal(ref inner)
                        if !matches!(inner, LyxalSurrealError::Call(LyxalCallError::Business(_)))
                ) {
                    return Err(error);
                }
                failure = Some(error.code());
            }
        }
        let recorded = self
            .system
            .connection_test_record(ConnectionTestParams {
                connection: view.id.to_sql(),
                ok: failure.is_none(),
                code: failure.clone(),
                language,
            })
            .await?;
        Ok(TestOutcome {
            ok: failure.is_none(),
            code: failure,
            connection: recorded,
        })
    }

    /// Compte extérieur d'une autorisation OAuth par l'opération « qui suis-je » de la version
    /// en service (`whoami` des données), appelée avec le jeton d'accès qui vient d'être obtenu
    /// (la connexion n'existe pas encore) et signée par la clé de l'application `app` quand le
    /// moyen le déclare, avec les en-têtes secrets que le moyen joint à son jeton pour l'hôte
    /// appelé (parties rangées dans `app_secret`, secret de l'application). `None` : le connecteur
    /// ne déclare pas d'opération « qui suis-je ».
    pub async fn whoami_with_token(
        &self,
        connector: &str,
        major: i64,
        token: &SecretString,
        address: &Map<String, Value>,
        app: &str,
        app_secret: &SecretBytes,
    ) -> ConnectResult<Option<Account>> {
        let mode = self
            .system
            .definition_auth(DefinitionAuthParams {
                connector: connector.to_string(),
                major,
                kind: "oauth2_code".to_string(),
                whoami: Some(true),
                connection: None,
                app: None,
            })
            .await?;
        let Some(whoami) = mode.whoami else {
            return Ok(None);
        };
        let hosts = address::host_list(&mode.hosts.into_json_value());
        let base_url = address::resolve(
            mode.base_url.as_deref().ok_or_else(|| {
                ConnectError::refused(DEFINITION_INVALID, "adresse de base absente")
            })?,
            address,
            &hosts,
        )?;
        let mut call_hosts = address::call_hosts(
            mode.base_url.as_deref().unwrap_or_default(),
            &base_url,
            &hosts,
        );
        let auth = mode.auth.into_json_value();
        let apply = auth
            .get("apply")
            .and_then(Value::as_str)
            .unwrap_or("bearer")
            .to_string();
        let service = format!("{connector}@{major}");
        let runner = self.runner().await?;
        let mut params = Map::new();
        params.insert("input".into(), json!({}));
        params.insert("config".into(), json!({}));
        params.insert("account".into(), json!({}));
        params.insert("language".into(), json!("fr"));
        // Requêtes signées par la clé de l'application (décision L50) : en-têtes de la
        // signature refusés à la fonction de requête
        let signer = self.signer(&auth, Some(app)).await?;
        let secret_headers = signing::headers(&auth);
        let secret_headers: Vec<&str> = secret_headers.iter().map(String::as_str).collect();
        let body_key = BodyKey::of(&apply, &auth);
        let rules = RequestRules {
            apply: &apply,
            secret_headers: &secret_headers,
            body_key: body_key.as_ref(),
        };
        let mut declaration = whoami.declaration.into_json_value();
        address::own_base(Some(&mut declaration), address, &hosts, &mut call_hosts)?;
        let redaction = redaction_of(Some(&declaration))?;
        let format = ResponseFormat::of_declaration(Some(&declaration))?;
        let declared = |function: &str| {
            crate::runner::DECLARED_FUNCTIONS
                .contains(&function)
                .then_some(&declaration)
        };
        let (description, _) = runner
            .request(
                &whoami.request_function,
                declared(&whoami.request_function),
                &service,
                params,
                &rules,
            )
            .await?;
        let called = declared_base(&declaration).unwrap_or(&base_url);
        let parts = composite::joined_for(&auth, &address::host_of(called))
            .map(|_| crate::credentials::joined_parts(app_secret, &auth))
            .transpose()?;
        let credentials = CallCredentials::of(crate::credentials::copy(token)?, parts);
        let target = Target {
            base_url: &base_url,
            hosts: &call_hosts,
            user_chosen: false,
            apply: &apply,
            auth: &auth,
            region: None,
            signature: signer.as_ref(),
        };
        let response = self
            .send(
                &target,
                &description,
                &credentials,
                // Budget entier du client : aucune reprise propre à « qui suis-je »
                Sending {
                    effect: Effect::Read,
                    attempts: u32::MAX,
                    wait: None,
                    redirect: &[],
                },
                None,
                None,
                &mut 0,
            )
            .await
            .map_err(|error| ConnectError::refused(outbound_code(&error), error.detail))?;
        let mut params = Map::new();
        params.insert(
            "response".into(),
            response_value(&response, &redaction, format)?,
        );
        params.insert("input".into(), json!({}));
        params.insert("language".into(), json!("fr"));
        let (outcome, _) = runner
            .response(
                &whoami.response_function,
                declared(&whoami.response_function),
                &service,
                params,
            )
            .await?;
        match outcome {
            ResponseOutcome::Ok { output, .. } => account_of(&output).map(Some).ok_or_else(|| {
                ConnectError::refused(CONNECTOR_FAILED, "« qui suis-je » sans account_id")
            }),
            ResponseOutcome::Err { code, .. } => Err(ConnectError::refused(
                closed_code(&code),
                "« qui suis-je » refusé",
            )),
        }
    }

    /// Préparation, identifiants, pages ; rend aussi le résultat de la préparation. L'appel est
    /// compté dans les mesures du nœud et dans le cumul de l'organisation (PR A6).
    async fn run(
        &self,
        caller: &ConnectStore,
        prepare: OperationPrepareParams,
        options: RunOptions,
    ) -> Result<(ExecuteOutput, OperationPrepared), ExecuteError> {
        let tenant = prepare.tenant.clone();
        let connection = prepare.connection.clone();
        let mut trace = Trace::default();
        let result = self.run_traced(caller, prepare, options, &mut trace).await;
        self.observe(&tenant, &connection, trace, &result);
        result
    }

    /// Mesures et cumul d'un appel terminé.
    fn observe(
        &self,
        tenant: &str,
        connection: &str,
        trace: Trace,
        result: &Result<(ExecuteOutput, OperationPrepared), ExecuteError>,
    ) {
        let Some(prepared) = trace.prepared else {
            let Err(error) = result else { return };
            // Identifiants lus par la préparation : refus d'une connexion existante (droits,
            // état, portées, entrées), compté pour l'organisation ; paramètres illisibles ou
            // connexion introuvable : mesures seulement
            let read = matches!(
                &error.error,
                ConnectError::Surreal(LyxalSurrealError::Call(LyxalCallError::Business(business)))
                    if business.code != "CONNECT_INVALID_PARAMETERS"
                        && business.code != "CONNECT_CONNECTION_NOT_FOUND"
            );
            let owner = CallOwner {
                tenant,
                connection,
                service: None,
            };
            self.metrics
                .unprepared(&error.code(), read.then_some(&owner));
            return;
        };
        let outcome = match result {
            Ok(_) => CallOutcome::Succeeded,
            Err(error) => CallOutcome::of_failure(&error.code(), trace.sent, error.outcome_unknown),
        };
        let owner = CallOwner {
            tenant: &prepared.tenant,
            connection: &prepared.connection,
            service: Some(&prepared.labels.service),
        };
        self.metrics.call(
            &owner,
            prepared.labels.clone(),
            outcome,
            &trace.timings,
            trace.bytes,
        );
    }

    /// Corps de [`Self::run`], qui note dans `trace` ce que les mesures comptent.
    async fn run_traced(
        &self,
        caller: &ConnectStore,
        prepare: OperationPrepareParams,
        options: RunOptions,
        trace: &mut Trace,
    ) -> Result<(ExecuteOutput, OperationPrepared), ExecuteError> {
        let timings = &mut trace.timings;
        let started = Instant::now();
        let prepared = caller
            .operation_prepare(prepare)
            .await
            .map_err(|error| ExecuteError::local(error.into()))?;
        timings.prepare = started.elapsed();
        timings.round_trips += 1;
        trace.prepared = Some(PreparedTrace {
            tenant: prepared.tenant.to_sql(),
            connection: prepared.connection.to_sql(),
            labels: CallLabels {
                connector: prepared.connector.clone(),
                service: prepared.service.clone().unwrap_or_default(),
                operation: prepared.operation.clone(),
                version: prepared.version.clone(),
            },
        });
        let mut definition = DefinitionRef {
            id: prepared.connector.clone(),
            version: prepared.version.clone(),
            request_fingerprint: None,
            response_fingerprint: None,
        };
        let remote = |error: ConnectError, definition: &DefinitionRef| {
            ExecuteError::remote(error, definition)
        };
        let profile = self
            .catalog
            .profile(&prepared)
            .map_err(|error| remote(error, &definition))?;
        let started = Instant::now();
        let (mut credentials, read) = self
            .credentials(&prepared)
            .await
            .map_err(|error| remote(error, &definition))?;
        timings.credentials = started.elapsed();
        timings.round_trips += read;
        let runner = self
            .runner()
            .await
            .map_err(|error| remote(error, &definition))?;
        let service = format!("{}@{}", prepared.connector, prepared.major);
        let auth = prepared
            .auth
            .clone()
            .map(lyxal_surreal::Value::into_json_value)
            .unwrap_or(Value::Null);
        // En-têtes posés par le moyen d'authentification : refusés aux fonctions de requête
        let mut secret_headers = composite::secret_headers(&prepared.apply, &auth);
        secret_headers.extend(signing::headers(&auth));
        let secret_headers: Vec<&str> = secret_headers.iter().map(String::as_str).collect();
        let body_key = BodyKey::of(&prepared.apply, &auth);
        let rules = RequestRules {
            apply: &prepared.apply,
            secret_headers: &secret_headers,
            body_key: body_key.as_ref(),
        };
        let effect = self
            .effect(&prepared)
            .map_err(|error| remote(error, &definition))?;
        let limiter = self.limiter(&prepared, &profile).await;
        let input = prepared.input.clone().into_json_value();
        let config = prepared.config.clone().into_json_value();
        let mut account = Map::new();
        if let Some(id) = &prepared.account.id {
            account.insert("id".into(), json!(id));
        }
        if let Some(label) = &prepared.account.label {
            account.insert("label".into(), json!(label));
        }
        let language = options.language.clone().unwrap_or_else(|| "fr".to_string());
        let base_url = base_url_of(&prepared).map_err(|error| remote(error, &definition))?;
        let mut hosts = call_hosts_of(&prepared, &base_url);
        let first = Functions::of(
            &prepared.request_function,
            &prepared.response_function,
            prepared.declaration.clone(),
            &prepared,
            &mut hosts,
        )
        .map_err(|error| remote(error, &definition))?;
        let continuation = prepared
            .continuation
            .clone()
            .map(|next| {
                Functions::of(
                    &next.request_function,
                    &next.response_function,
                    Some(next.declaration),
                    &prepared,
                    &mut hosts,
                )
            })
            .transpose()
            .map_err(|error| remote(error, &definition))?;
        let region = region_of(&prepared, &auth).map_err(|error| remote(error, &definition))?;
        let signer = self
            .signer(&auth, prepared.app.as_ref().map(ToSql::to_sql).as_deref())
            .await
            .map_err(|error| remote(error, &definition))?;
        let target = Target {
            base_url: &base_url,
            hosts: &hosts,
            user_chosen: prepared.destination == "user_chosen",
            apply: &prepared.apply,
            auth: &auth,
            region: region.as_deref(),
            signature: signer.as_ref(),
        };
        let max_pages = options
            .max_pages
            .unwrap_or(1)
            .clamp(1, MAX_PAGES)
            .min(u32::try_from(prepared.max_pages.max(1)).unwrap_or(1));
        let budget = self.http.settings().retry.attempts.max(1);
        let mut page = options.page.clone();
        let mut pages = Vec::new();
        let mut next_page = None;
        let mut truncated = false;
        let mut previous_items: Option<Value> = None;
        let mut status: u16;
        let mut refreshed = false;
        loop {
            // Suite par une autre opération (continue_operation) : la page devient ses entrées
            let (functions, input, page_param) = match (&continuation, &page) {
                (Some(next), Some(page)) => (next, page.clone(), None),
                _ => (&first, input.clone(), page.clone()),
            };
            let mut params = Map::new();
            params.insert("input".into(), input.clone());
            params.insert("config".into(), config.clone());
            params.insert("account".into(), Value::Object(account.clone()));
            if let Some(page) = &page_param {
                params.insert("page".into(), page.clone());
            }
            params.insert("language".into(), json!(language));
            let started = Instant::now();
            let (description, fingerprint) = runner
                .request(
                    &functions.request,
                    functions.request_declaration(),
                    &service,
                    params,
                    &rules,
                )
                .await
                .map_err(|error| remote(error, &definition))?;
            timings.request_functions += started.elapsed();
            timings.round_trips += 1;
            definition.request_fingerprint = fingerprint;
            if definition.request_fingerprint.is_none() {
                return Err(remote(
                    ConnectError::refused(CONNECTOR_FAILED, "aucune version en service"),
                    &definition,
                ));
            }
            let mut attempts = 0;
            let (output, next, last_status, items) = loop {
                let started = Instant::now();
                let sent = self
                    .send(
                        &target,
                        &description,
                        &credentials,
                        Sending {
                            effect: effect.clone(),
                            attempts: budget.saturating_sub(attempts),
                            wait: profile.wait.as_ref(),
                            redirect: &functions.redirect,
                        },
                        limiter.as_deref(),
                        options.cancellation.as_ref(),
                        &mut trace.bytes.sent,
                    )
                    .await;
                timings.http += started.elapsed();
                trace.sent |= sent.as_ref().map_or_else(departed, |_| true);
                if let Ok(response) = &sent {
                    trace.bytes.received +=
                        u64::try_from(response.body_bytes().len()).unwrap_or(u64::MAX);
                }
                let response = sent.map_err(|error| {
                    let mut failure = remote(
                        ConnectError::refused(outbound_code(&error), error.detail),
                        &definition,
                    );
                    failure.outcome_unknown = error.outcome_unknown;
                    failure.details = json!({ "status": error.status });
                    failure
                })?;
                attempts += response.attempts;
                let mut params = Map::new();
                let mut value = response_value(&response, &functions.redaction, functions.format)
                    .map_err(|error| {
                    let mut failure = remote(error, &definition);
                    failure.details = json!({ "status": response.status });
                    // Écriture reçue en 2xx mais réponse illisible : elle a pu être faite
                    failure.outcome_unknown = matches!(effect, Effect::Write);
                    failure
                })?;
                // Champ secret du corps que le service répéterait : jamais rendu
                if let (Some(_), CallCredentials::Static(StaticCredentials::Composite(parts))) =
                    (&body_key, &credentials)
                {
                    let secrets: Vec<&str> =
                        parts.values().map(SecretString::expose_secret).collect();
                    crate::redact::hide(&mut value, &secrets);
                }
                let items = functions
                    .counted
                    .as_deref()
                    .and_then(|pointer| page_items(&value, pointer));
                params.insert("response".into(), value);
                params.insert("input".into(), input.clone());
                if let Some(page) = &page_param {
                    params.insert("page".into(), page.clone());
                }
                params.insert("language".into(), json!(language));
                let started = Instant::now();
                let (outcome, fingerprint) = runner
                    .response(
                        &functions.response,
                        functions.response_declaration(),
                        &service,
                        params,
                    )
                    .await
                    .map_err(|error| remote(error, &definition))?;
                timings.response_functions += started.elapsed();
                timings.round_trips += 1;
                definition.response_fingerprint = fingerprint;
                let (code, details) = match outcome {
                    ResponseOutcome::Ok {
                        output,
                        next,
                        truncated: cut,
                    } => {
                        truncated |= cut;
                        break (output, next, response.status, items);
                    }
                    ResponseOutcome::Err { code, details } => (code, details),
                };
                // Identifiants refusés : jeton oublié et renouvelé une fois au plus
                if code == REMOTE_AUTH_FAILED && !refreshed && self.renewable(&prepared) {
                    refreshed = true;
                    let started = Instant::now();
                    credentials = self
                        .renew(&prepared, &credentials)
                        .await
                        .map_err(|error| remote(error, &definition))?;
                    timings.credentials += started.elapsed();
                    continue;
                }
                let retryable = matches!(code.as_str(), REMOTE_RATE_LIMITED | REMOTE_UNAVAILABLE)
                    && !matches!(effect, Effect::Write)
                    && attempts < budget;
                if retryable {
                    let wait = retry_after(&details)
                        .unwrap_or_else(|| self.http.settings().retry.backoff(attempts));
                    if let Some(limiter) = &limiter {
                        if code == REMOTE_RATE_LIMITED {
                            limiter.pause(wait).await;
                        }
                    }
                    match &options.cancellation {
                        Some(cancellation) => tokio::select! {
                            biased;
                            _ = cancellation.cancelled() => {
                                return Err(remote(ConnectError::refused(CANCELLED, "arrêt demandé"), &definition));
                            }
                            _ = tokio::time::sleep(wait) => {}
                        },
                        None => tokio::time::sleep(wait).await,
                    }
                    continue;
                }
                let write = matches!(effect, Effect::Write);
                let mut failure = remote(
                    ConnectError::refused(closed_code(&code), "refus rendu par le connecteur"),
                    &definition,
                );
                failure.details = details;
                failure.outcome_unknown = response.outcome_unknown
                    || (write && code == REMOTE_UNAVAILABLE && response.status >= 500);
                return Err(failure);
            };
            status = last_status;
            // Page égale à la précédente : le service ignore le numéro demandé, la liste n'avance pas
            if items.is_some() && items == previous_items {
                let mut failure = remote(
                    ConnectError::refused(RESPONSE_INVALID, "page suivante égale à la précédente"),
                    &definition,
                );
                failure.details = json!({ "status": status });
                return Err(failure);
            }
            previous_items = items;
            pages.push(output);
            match next {
                Some(next) if pages.len() < max_pages as usize => page = Some(next),
                Some(next) => {
                    next_page = Some(next);
                    break;
                }
                None => break,
            }
        }
        timings.round_trips += self.touch(&prepared).await;
        let output = if pages.len() == 1 {
            pages[0].clone()
        } else {
            Value::Array(pages.clone())
        };
        let operation = format!("{service}/{}", prepared.operation);
        Ok((
            ExecuteOutput {
                operation,
                status,
                output,
                pages,
                next: next_page,
                truncated,
                definition,
                timings: *timings,
            },
            prepared,
        ))
    }

    /// Requête d'un schéma spécial écrit en Rust (cycle de vie d'un abonnement chez le
    /// fournisseur, [`crate::subscriptions`]) avec le contexte `prepared` de
    /// `fn::connect_webhook_call_prepare` : même transport qu'une opération (destination déclarée
    /// par les données, secret de la connexion appliqué au dernier moment, débit, reprises
    /// génériques de `lyxal_outbound`), sans fonction de connecteur : la requête est fabriquée
    /// par le schéma, la réponse lue par lui (elle peut porter un secret rendu une seule fois,
    /// qui ne passe donc jamais par SurrealDB). Jeton refusé (`401`) d'une connexion OAuth :
    /// renouvelé une fois puis requête renvoyée. Rend la réponse, quel que soit son statut.
    pub(crate) async fn call_scheme(
        &self,
        prepared: &OperationPrepared,
        description: &RequestDescription,
        effect: Effect,
    ) -> ConnectResult<OutboundResponse> {
        let profile = self.catalog.profile(prepared)?;
        let (mut credentials, _) = self.credentials(prepared).await?;
        let auth = prepared
            .auth
            .clone()
            .map(lyxal_surreal::Value::into_json_value)
            .unwrap_or(Value::Null);
        let base_url = base_url_of(prepared)?;
        let hosts = call_hosts_of(prepared, &base_url);
        let region = region_of(prepared, &auth)?;
        let signer = self
            .signer(&auth, prepared.app.as_ref().map(ToSql::to_sql).as_deref())
            .await?;
        let target = Target {
            base_url: &base_url,
            hosts: &hosts,
            user_chosen: prepared.destination == "user_chosen",
            apply: &prepared.apply,
            auth: &auth,
            region: region.as_deref(),
            signature: signer.as_ref(),
        };
        let limiter = self.limiter(prepared, &profile).await;
        let attempts = self.http.settings().retry.attempts.max(1);
        let mut renewed = false;
        loop {
            let response = self
                .send(
                    &target,
                    description,
                    &credentials,
                    Sending {
                        effect: effect.clone(),
                        attempts,
                        wait: profile.wait.as_ref(),
                        redirect: &[],
                    },
                    limiter.as_deref(),
                    None,
                    &mut 0,
                )
                .await
                .map_err(|error| ConnectError::refused(outbound_code(&error), error.detail))?;
            if response.status == 401 && !renewed && self.renewable(prepared) {
                renewed = true;
                credentials = self.renew(prepared, &credentials).await?;
                continue;
            }
            return Ok(response);
        }
    }

    /// Effet de l'appel : lecture, écriture, ou écriture idempotente (en-tête déclaré, clé de
    /// l'appelant ou tirée par `OsRng`, la même à chaque essai).
    fn effect(&self, prepared: &OperationPrepared) -> ConnectResult<Effect> {
        if prepared.effect == "read" {
            return Ok(Effect::Read);
        }
        let Some(header) = &prepared.idempotency_header else {
            return Ok(Effect::Write);
        };
        let key_header = HeaderName::from_bytes(header.to_ascii_lowercase().as_bytes())
            .map_err(|_| ConnectError::refused(DEFINITION_INVALID, "en-tête d'idempotence"))?;
        let key = match &prepared.idempotency_key {
            Some(key) => key.clone(),
            None => {
                let mut bytes = [0u8; 24];
                OsRng.fill_bytes(&mut bytes);
                URL_SAFE_NO_PAD.encode(bytes)
            }
        };
        let key = HeaderValue::from_str(&key)
            .map_err(|_| ConnectError::refused(REQUEST_INVALID, "clé d'idempotence"))?;
        Ok(Effect::IdempotentWrite { key_header, key })
    }

    /// Vrai si les identifiants de la connexion se renouvellent (OAuth, application GitHub,
    /// jeton de session).
    fn renewable(&self, prepared: &OperationPrepared) -> bool {
        matches!(
            prepared.auth_mode.as_str(),
            "oauth2_code"
                | "oauth2_client_credentials"
                | "oauth2_jwt_bearer"
                | "github_app_installation"
                | "session"
        )
    }

    /// Identifiants de l'appel et allers-retours faits pour les lire.
    async fn credentials(
        &self,
        prepared: &OperationPrepared,
    ) -> ConnectResult<(CallCredentials, u32)> {
        let connection = prepared.connection.to_sql();
        match prepared.auth_mode.as_str() {
            "none" => Ok((CallCredentials::None, 0)),
            "oauth2_code" => {
                let (parts, read) = self.joined_parts(prepared).await?;
                let token = self
                    .tokens
                    .token_for_call(
                        &connection,
                        &prepared.tenant.to_sql(),
                        &prepared.secret_path,
                    )
                    .await?;
                Ok((CallCredentials::of(token.token, parts), read + 1))
            }
            "oauth2_client_credentials" | "session" => {
                let (parts, read) = self.joined_parts(prepared).await?;
                let (token, more) = if prepared.auth_mode == "session" {
                    self.session_token(prepared, None, parts.as_ref()).await?
                } else {
                    self.app_token(prepared).await?
                };
                Ok((CallCredentials::of(token, parts), read + more))
            }
            "oauth2_jwt_bearer" => {
                let (parts, read) = self.joined_parts(prepared).await?;
                let (token, more) = self.service_account_token(prepared).await?;
                Ok((CallCredentials::of(token, parts), read + more))
            }
            "github_app_installation" => self.installation_token(prepared).await,
            _ => {
                let read = self
                    .secrets
                    .read(ClientRead {
                        tenant: Some(prepared.tenant.to_sql()),
                        path: prepared.secret_path.clone(),
                        label: None,
                    })
                    .await
                    .map_err(|error| {
                        tracing::warn!(code = %error.code(), "secret d'une connexion illisible");
                        ConnectError::refused(SECRET_UNAVAILABLE, error.code())
                    })?;
                Ok((
                    CallCredentials::Static(StaticCredentials::from_secret(&read.value)?),
                    1,
                ))
            }
        }
    }

    /// Identifiants refusés par le service : jeton oublié puis renouvelé (OAuth : réservation
    /// à génération ; `client_credentials` et compte de service : nouvelle demande ; session :
    /// nouvel appel de connexion, sauf si un autre appel a déjà remplacé le jeton refusé
    /// `current`).
    async fn renew(
        &self,
        prepared: &OperationPrepared,
        current: &CallCredentials,
    ) -> ConnectResult<CallCredentials> {
        let connection = prepared.connection.to_sql();
        // Parties jointes déjà lues pour cet appel : reprises telles quelles, jamais relues
        let (refused, parts) = match current {
            CallCredentials::Token(token) => (Some(token), None),
            CallCredentials::Joined { token, parts } => {
                let mut copied = Parts::new();
                for (name, part) in parts {
                    copied.insert(name.clone(), crate::credentials::copy(part)?);
                }
                (Some(token), Some(copied))
            }
            _ => (None, None),
        };
        if matches!(
            prepared.auth_mode.as_str(),
            "session" | "oauth2_client_credentials"
        ) {
            let (token, _) = if prepared.auth_mode == "session" {
                self.session_token(prepared, refused, parts.as_ref())
                    .await?
            } else {
                self.app_tokens.forget(&connection);
                self.app_token(prepared).await?
            };
            return Ok(CallCredentials::of(token, parts));
        }
        if prepared.auth_mode == "oauth2_jwt_bearer" {
            self.app_tokens.forget(&connection);
            let (token, _) = self.service_account_token(prepared).await?;
            return Ok(CallCredentials::of(token, parts));
        }
        if prepared.auth_mode == "github_app_installation" {
            self.app_tokens.forget(&connection);
            return self
                .installation_token(prepared)
                .await
                .map(|(found, _)| found);
        }
        self.tokens.forget(&connection);
        self.tokens.refresh(&connection).await?;
        let token = self
            .tokens
            .token_for_call(
                &connection,
                &prepared.tenant.to_sql(),
                &prepared.secret_path,
            )
            .await?;
        Ok(CallCredentials::of(token.token, parts))
    }

    /// Parties des en-têtes secrets que le moyen joint à son jeton pour l'hôte appelé (décision
    /// L49, lot F6) et nombre de lectures : lues pour l'appel, jamais gardées, une lecture à la
    /// fois par connexion (des appels simultanés ne se gênent pas dans le coffre-fort). Aucun
    /// en-tête pour cet hôte : rien n'est lu.
    async fn joined_parts(
        &self,
        prepared: &OperationPrepared,
    ) -> ConnectResult<(Option<Parts>, u32)> {
        let auth = declared_auth(prepared);
        if !composite::joined(&auth) {
            return Ok((None, 0));
        }
        let mut declaration = prepared
            .declaration
            .clone()
            .map(lyxal_surreal::Value::into_json_value);
        address::own_base(
            declaration.as_mut(),
            &address::values_of(prepared.address.as_ref()),
            &prepared.hosts,
            &mut HostList::default(),
        )?;
        let base_url = match declaration.as_ref().and_then(declared_base) {
            Some(base_url) => base_url.to_string(),
            None => base_url_of(prepared)?,
        };
        if composite::joined_for(&auth, &address::host_of(&base_url)).is_none() {
            return Ok((None, 0));
        }
        let connection = prepared.connection.to_sql();
        let lock = self.parts_reads.lock_of(&connection);
        let read = {
            let _guard = lock.lock().await;
            self.read_parts(prepared).await
        };
        self.parts_reads.release(&connection, lock);
        Ok((Some(read?), 1))
    }

    /// Application OAuth de la connexion et son secret rangé, lus en session système.
    async fn app_secret(
        &self,
        prepared: &OperationPrepared,
    ) -> ConnectResult<(AppView, SecretBytes)> {
        let app = prepared
            .app
            .as_ref()
            .ok_or_else(|| ConnectError::refused("CONNECT_APP_NOT_FOUND", "application absente"))?;
        let app = self
            .system
            .app_get(AppRefParams {
                app: app.to_sql(),
                language: None,
            })
            .await?;
        let read = self
            .secrets
            .read(ClientRead {
                tenant: app.tenant.as_ref().map(ToSql::to_sql),
                path: app.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| ConnectError::refused(SECRET_UNAVAILABLE, error.code()))?;
        Ok((app, read.value))
    }

    /// Jeton `client_credentials` d'une connexion : gardé en mémoire jusqu'à son échéance (moins
    /// une minute), jamais rangé ; sinon demandé au point de jeton déclaré avec le secret client
    /// de l'application.
    async fn app_token(&self, prepared: &OperationPrepared) -> ConnectResult<(SecretString, u32)> {
        let connection = prepared.connection.to_sql();
        if let Some(token) = self.kept_token(&connection)? {
            return Ok((token, 0));
        }
        let (app, secret) = self.app_secret(prepared).await?;
        let secret = client_secret(&secret)?;
        let auth = prepared
            .auth
            .clone()
            .map(lyxal_surreal::Value::into_json_value)
            .unwrap_or(Value::Null);
        // Point de jeton : gabarit rempli (locataire de l'application, décision L42), hôte
        // déclaré ; ou adresse saisie de l'application propre (HTTP générique), destination choisie
        let token_url = self.endpoints.oauth_point(
            auth.get("token_url").and_then(Value::as_str).unwrap_or(""),
            prepared.destination == "user_chosen",
            &address::values_of(prepared.address.as_ref()),
            &prepared.hosts,
        )?;
        let scopes: Vec<&str> = auth
            .get("default_scopes")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let client = OAuthClient {
            client_id: &app.client_id,
            client_secret: Some(&secret),
            auth: match auth.get("client_auth").and_then(Value::as_str) {
                Some("client_secret_post") => ClientAuth::Post,
                _ => ClientAuth::Basic,
            },
            headers: &[],
        };
        // Champs que le fournisseur exige en plus dans le formulaire (`token_params` : valeur
        // tirée de l'identifiant du client seulement) ; déclaration illisible : rien n'est envoyé
        let extra = crate::token_params::fields(&auth, &app.client_id).ok_or_else(|| {
            ConnectError::refused(DEFINITION_INVALID, "champs de la demande de jeton refusés")
        })?;
        let extra: Vec<(&str, &str)> = extra
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let token = client_credentials(
            &self.http,
            token_url.destination(),
            &client,
            &scopes,
            &extra,
        )
        .await
        .map_err(|error| {
            tracing::warn!(error = %error, "jeton client_credentials refusé");
            crate::endpoints::token_failure(
                &error,
                REMOTE_AUTH_FAILED,
                "jeton client_credentials refusé",
            )
        })?;
        let until = now_unix() + token.expires_in.unwrap_or(300) - APP_TOKEN_MARGIN;
        self.app_tokens.insert(
            &connection,
            crate::credentials::copy(&token.access_token)?,
            until,
        );
        Ok((token.access_token, 2))
    }

    /// Signataire des requêtes d'un appel (décision L50), quand le moyen effectif `auth` déclare
    /// `request_signature` : application lue en session système (identifiant du client, chemin
    /// et état de sa clé), clé lue dans `lyxal_secrets` pour cet appel — une lecture à la fois
    /// par application et par nœud — et importée par `lyxal_crypto` ; jamais gardée. `None` : le
    /// moyen ne signe pas.
    ///
    /// Application absente ou clé pas encore rangée : `CONNECT_SIGNING_KEY_INVALID` (rien n'est
    /// envoyé) ; clé illisible dans le coffre-fort : `CONNECT_SECRET_UNAVAILABLE`.
    async fn signer(
        &self,
        auth: &Value,
        app: Option<&str>,
    ) -> ConnectResult<Option<RequestSigner>> {
        let Some(request_id_header) = signing::declared(auth) else {
            return Ok(None);
        };
        let missing = |detail: &'static str| ConnectError::refused(SIGNING_KEY_INVALID, detail);
        let app = app.ok_or_else(|| missing("application absente"))?;
        let view = self
            .system
            .app_get(AppRefParams {
                app: app.to_string(),
                language: None,
            })
            .await?;
        let path = view
            .signing_key_path
            .clone()
            .filter(|_| view.signing_key_configured)
            .ok_or_else(|| missing("clé de signature de l'application non rangée"))?;
        let lock_key = format!("app:{app}");
        let lock = self.parts_reads.lock_of(&lock_key);
        let read = {
            let _guard = lock.lock().await;
            self.secrets
                .read(ClientRead {
                    tenant: view.tenant.as_ref().map(ToSql::to_sql),
                    path,
                    label: None,
                })
                .await
        };
        self.parts_reads.release(&lock_key, lock);
        let read = read.map_err(|error| {
            tracing::warn!(code = %error.code(), "clé de signature d'une application illisible");
            ConnectError::refused(SECRET_UNAVAILABLE, error.code())
        })?;
        let key = AppSigningKey::from_secret(&read.value)?.signing_key()?;
        RequestSigner::new(key, view.client_id, request_id_header)
            .map(Some)
            .map_err(|error| ConnectError::refused(DEFINITION_INVALID, error.detail))
    }

    /// Parties saisies d'une connexion (`{ parts }` rangé à son `secret_path`) ; illisibles ou
    /// d'une autre forme : `CONNECT_SECRET_UNAVAILABLE`. Moyen `oauth2_code` : parties rangées
    /// avec le secret client de l'application ; `oauth2_jwt_bearer` : avec la clé du compte de
    /// service. Partie jamais saisie : même code, avec le nom de la partie, rien n'est envoyé.
    async fn read_parts(&self, prepared: &OperationPrepared) -> ConnectResult<Parts> {
        if prepared.auth_mode == "oauth2_code" {
            let (_, secret) = self.app_secret(prepared).await?;
            return crate::credentials::joined_parts(&secret, &declared_auth(prepared));
        }
        let read = self
            .secrets
            .read(ClientRead {
                tenant: Some(prepared.tenant.to_sql()),
                path: prepared.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| {
                tracing::warn!(code = %error.code(), "parties saisies d'une connexion illisibles");
                ConnectError::refused(SECRET_UNAVAILABLE, error.code())
            })?;
        if prepared.auth_mode == "oauth2_jwt_bearer" {
            return crate::credentials::joined_parts(&read.value, &declared_auth(prepared));
        }
        match StaticCredentials::from_secret(&read.value)? {
            StaticCredentials::Composite(parts) => Ok(parts),
            _ => Err(ConnectError::refused(
                SECRET_UNAVAILABLE,
                "identifiants sans rapport avec les parties déclarées",
            )),
        }
    }

    /// Jeton de session d'une connexion (décision L48) : gardé en mémoire par nœud jusqu'à son
    /// échéance (moins la marge), jamais rangé ; sinon appel de connexion au point déclaré
    /// (gabarit rempli par les étiquettes de la connexion, hôte contrôlé) avec les parties
    /// saisies lues dans `lyxal_secrets` et la configuration de la connexion
    /// (`lyxal_outbound::auth::session::login`). Un seul appel de connexion à la fois par
    /// connexion Lyxal : les appels simultanés attendent le jeton du premier. `refused` : jeton
    /// que le service vient de refuser (`401`), oublié s'il est encore le jeton gardé. Le jeton
    /// gardé ne vaut que pour la configuration lue par son appel de connexion
    /// ([`session::login_identity`]) : un champ lu modifié depuis, ce nœud se reconnecte et
    /// l'ancien jeton, oublié sans déconnexion, expire seul chez le fournisseur.
    ///
    /// Identifiants refusés par le fournisseur : `CONNECT_REMOTE_AUTH_FAILED`, puis aucun nouvel
    /// appel de connexion de ce nœud pendant 5 minutes (doublées jusqu'à 1 heure), l'appel
    /// rendant le même code sans rien envoyer ; débit : `CONNECT_REMOTE_RATE_LIMITED` ; panne :
    /// `CONNECT_REMOTE_UNAVAILABLE` ; réponse sans jeton au pointeur : `CONNECT_RESPONSE_INVALID` ;
    /// hôte refusé : `CONNECT_DESTINATION_FORBIDDEN` ; parties illisibles :
    /// `CONNECT_SECRET_UNAVAILABLE`. Jamais de valeur saisie, de jeton ni d'adresse dans une
    /// erreur ou un journal.
    async fn session_token(
        &self,
        prepared: &OperationPrepared,
        refused: Option<&SecretString>,
        given: Option<&Parts>,
    ) -> ConnectResult<(SecretString, u32)> {
        let connection = prepared.connection.to_sql();
        let auth = declared_auth(prepared);
        // `config.<champ>` : réglage de la connexion, sinon valeur d'une étiquette d'adresse de
        // source config (gardée à part dans `address`, retirée de `config` à la création)
        let mut settings = address::values_of(prepared.address.as_ref());
        if let Value::Object(config) = prepared.config.clone().into_json_value() {
            settings.extend(config);
        }
        let settings = Value::Object(settings);
        // Le jeton gardé ne vaut que pour la configuration que son appel de connexion a lue :
        // un champ lu modifié depuis (`fn::connect_connection_update`) demande un nouvel appel.
        // Jeton et identité sont rangés et lus ensemble : un jeton remplacé entre-temps par un
        // appel d'une autre identité n'est jamais rendu à celui-ci
        let identity = session::login_identity(&auth, &settings);
        if refused.is_none() {
            if let Some(kept) = self.sessions.kept(&connection, &identity, now_unix())? {
                return Ok((kept, 0));
            }
        }
        let lock = self.sessions.lock_of(&connection);
        let _guard = lock.lock().await;
        // Un autre appel a pu se connecter pendant l'attente du verrou : le jeton refusé n'est
        // oublié que s'il est encore le jeton gardé. Un jeton gardé sous une autre identité
        // (configuration remplacée) n'est pas servi : il sera remplacé sans déconnexion et
        // expire seul chez le fournisseur
        if let Some(refused) = refused {
            self.sessions.drop_refused(&connection, refused);
        }
        if let Some(kept) = self.sessions.kept(&connection, &identity, now_unix())? {
            return Ok((kept, 0));
        }
        if self.sessions.backing_off(&connection, Instant::now()) {
            return Err(ConnectError::refused(
                REMOTE_AUTH_FAILED,
                "connexion refusée récemment : nouvelle tentative différée",
            ));
        }
        // Parties déjà lues pour l'appel (en-têtes joints), sinon lues ici
        let read;
        let parts = match given {
            Some(parts) => parts,
            None => {
                read = self.read_parts(prepared).await?;
                &read
            }
        };
        let declared = session::Declared::read(&auth)?;
        let composed = session::compose_login(&auth, parts, &settings)?;
        let mut headers = Vec::with_capacity(composed.headers.len());
        for (name, value) in composed.headers {
            headers.push((
                HeaderName::from_bytes(name.as_bytes()).map_err(|_| {
                    ConnectError::refused(DEFINITION_INVALID, "en-tête de connexion")
                })?,
                value,
            ));
        }
        let login_url = self.endpoints.oauth_point(
            declared.url,
            false,
            &address::values_of(prepared.address.as_ref()),
            &prepared.hosts,
        )?;
        let request = SessionLogin {
            body: match &composed.body {
                LoginBody::Json(bytes) => SessionBody::Json(bytes),
                LoginBody::Form(fields) => SessionBody::Form(fields),
                LoginBody::Get => SessionBody::Get,
            },
            headers: &headers,
            token: declared.token,
            expires_in: declared.expires_in,
            expires_at: declared.expires_at,
        };
        let token = login(&self.http, login_url.destination(), &request)
            .await
            .map_err(|error| {
                tracing::warn!(error = %error, connector = %prepared.connector, "jeton de session refusé");
                let (code, credentials_refused) = session_failure(&error);
                if credentials_refused {
                    self.sessions.refused(&connection, Instant::now());
                }
                ConnectError::refused(code, "appel de connexion en échec")
            })?;
        self.sessions.accepted(&connection);
        // Durée lue plafonnée par la durée déclarée ; marge d'une minute, de la moitié de la durée
        // pour un jeton plus court que deux minutes
        let lifetime = declared.lifetime(token.expires_in).max(0);
        let until = now_unix() + lifetime - APP_TOKEN_MARGIN.min(lifetime / 2);
        self.sessions.keep(
            &connection,
            identity,
            crate::credentials::copy(&token.access_token)?,
            until,
        );
        Ok((token.access_token, u32::from(given.is_none())))
    }

    /// Déconnexion au mieux d'une connexion `session` révoquée ou supprimée (décision L48, même
    /// place que la révocation d'un jeton OAuth) : appel de déconnexion déclaré par le moyen
    /// `auth` (gabarit rempli par les étiquettes `values`, hôte contrôlé contre `hosts`), fait
    /// avec le jeton que ce nœud garde, appliqué comme à un appel. Le jeton gardé et les gardes
    /// de la connexion sont oubliés dans tous les cas. `Ok(false)` : aucune déconnexion déclarée,
    /// ou aucun jeton gardé par ce nœud (rien à déconnecter) ; refus du fournisseur :
    /// `CONNECT_REMOTE_REJECTED`.
    pub async fn session_logout(
        &self,
        connection: &str,
        auth: &Value,
        values: &Map<String, Value>,
        hosts: &HostList,
    ) -> ConnectResult<bool> {
        let kept = self.sessions.forget(connection, now_unix());
        let (Some(token), Some((method, url))) = (kept, session::logout_of(auth)) else {
            return Ok(false);
        };
        let method = match method {
            "POST" => Method::POST,
            "DELETE" => Method::DELETE,
            _ => {
                return Err(ConnectError::refused(
                    DEFINITION_INVALID,
                    "méthode de déconnexion",
                ))
            }
        };
        let point = self.endpoints.oauth_point(url, false, values, hosts)?;
        let credentials = CallCredentials::Token(token);
        // Déconnexion : jeton seul, sans les en-têtes secrets joints aux opérations
        let mut alone = auth.clone();
        if let Some(fields) = alone.as_object_mut() {
            fields.remove("headers");
        }
        let auth = &alone;
        let target = Target {
            base_url: "",
            hosts,
            user_chosen: false,
            apply: auth
                .get("apply")
                .and_then(Value::as_str)
                .unwrap_or("bearer"),
            auth,
            region: None,
            signature: None,
        };
        let applied = apply(&target, &credentials, "")
            .map_err(|error| ConnectError::refused(outbound_code(&error), error.detail))?
            .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "jeton non appliqué"))?;
        logout(&self.http, point.destination(), method, applied)
            .await
            .map_err(|error| {
                crate::endpoints::token_failure(&error, REMOTE_REJECTED, "déconnexion refusée")
            })?;
        Ok(true)
    }

    /// Jeton gardé en mémoire pour la connexion `connection`, s'il vaut encore la marge.
    fn kept_token(&self, connection: &str) -> ConnectResult<Option<SecretString>> {
        let unreadable = || ConnectError::refused(SECRET_UNAVAILABLE, "jeton gardé illisible");
        let Some(header) = self
            .app_tokens
            .header(connection, now_unix(), "")
            .map_err(|_| unreadable())?
        else {
            return Ok(None);
        };
        let token = header.to_str().map_err(|_| unreadable())?;
        SecretString::new(token.to_string())
            .map(Some)
            .map_err(|_| ConnectError::refused(SECRET_UNAVAILABLE, "jeton trop long"))
    }

    /// Jeton d'une connexion à un compte de service (plan §5.3) : gardé en mémoire par nœud
    /// jusqu'à son échéance (moins une minute), jamais rangé ; sinon assertion JWT RS256
    /// (`lyxal_outbound`, signée par `lyxal_crypto::RsaSigningKey::sign_rs256` avec la clé lue
    /// dans `lyxal_secrets` : émetteur = adresse du compte, `sub` = utilisateur incarné, portées
    /// de la connexion, audience = point de jeton déclaré) échangée au point de jeton déclaré.
    /// Refus du fournisseur : `CONNECT_SCOPE_MISSING` (délégation ou portées non accordées :
    /// `unauthorized_client`, `invalid_scope`, `access_denied`), sinon
    /// `CONNECT_REMOTE_AUTH_FAILED` ; jamais la clé, l'assertion ni le jeton dans une erreur.
    async fn service_account_token(
        &self,
        prepared: &OperationPrepared,
    ) -> ConnectResult<(SecretString, u32)> {
        let connection = prepared.connection.to_sql();
        if let Some(token) = self.kept_token(&connection)? {
            return Ok((token, 0));
        }
        let account = prepared
            .service_account
            .as_ref()
            .ok_or_else(|| ConnectError::refused(SECRET_UNAVAILABLE, "compte de service absent"))?;
        let read = self
            .secrets
            .read(ClientRead {
                tenant: Some(prepared.tenant.to_sql()),
                path: prepared.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| {
                tracing::warn!(code = %error.code(), "clé d'un compte de service illisible");
                ConnectError::refused(SECRET_UNAVAILABLE, error.code())
            })?;
        let key = ServiceAccountKey::from_secret(&read.value)?;
        // La clé rangée est celle du compte gardé avec la connexion
        if key.client_email != account.client_email {
            return Err(ConnectError::refused(
                SECRET_UNAVAILABLE,
                "clé d'un autre compte de service",
            ));
        }
        let signing = key.signing_key()?;
        let auth = prepared
            .auth
            .clone()
            .map(lyxal_surreal::Value::into_json_value)
            .unwrap_or(Value::Null);
        let declared = auth.get("token_url").and_then(Value::as_str).unwrap_or("");
        let values = address::values_of(prepared.address.as_ref());
        // Audience : l'adresse déclarée du point de jeton (gabarit rempli, hôte contrôlé)
        let audience = address::resolve(declared, &values, &prepared.hosts)?;
        let token_url = self
            .endpoints
            .oauth_point(declared, false, &values, &prepared.hosts)?;
        let scope = prepared.granted_scopes.join(" ");
        let assertion = jwt_bearer_assertion(
            &signing,
            &JwtClaims {
                key_id: account.key_id.as_deref(),
                issuer: &account.client_email,
                subject: account.subject.as_deref(),
                scope: &scope,
                audience: &audience,
                issued_at: now_unix(),
                lifetime_seconds: ASSERTION_SECONDS,
            },
        )
        .map_err(|_| ConnectError::refused(SECRET_UNAVAILABLE, "assertion impossible à signer"))?;
        let token = jwt_bearer(&self.http, token_url.destination(), &assertion)
            .await
            .map_err(|error| {
                tracing::warn!(error = %error, "jeton d'un compte de service refusé");
                service_account_refusal(&error)
            })?;
        let until = now_unix() + token.expires_in.unwrap_or(3600) - APP_TOKEN_MARGIN;
        self.app_tokens.insert(
            &connection,
            crate::credentials::copy(&token.access_token)?,
            until,
        );
        Ok((token.access_token, 1))
    }

    /// Jeton d'une connexion à une installation d'application GitHub (PR A7) : gardé en mémoire
    /// par nœud jusqu'à son échéance (moins une minute), jamais rangé ; sinon jeton JWT de
    /// l'application (`lyxal_outbound::auth::github_app::app_jwt`, signé par
    /// `lyxal_crypto::RsaSigningKey::sign_rs256` avec la clé lue dans `lyxal_secrets` ; émetteur
    /// = identifiant de l'application gardé avec la connexion) échangé au point de jeton déclaré
    /// (gabarit rempli par l'installation de la connexion, hôte contrôlé). Clé d'une autre
    /// application ou illisible : `CONNECT_SECRET_UNAVAILABLE` ; refus de GitHub :
    /// `CONNECT_REMOTE_AUTH_FAILED` (destination refusée : `CONNECT_DESTINATION_FORBIDDEN`).
    async fn installation_token(
        &self,
        prepared: &OperationPrepared,
    ) -> ConnectResult<(CallCredentials, u32)> {
        let connection = prepared.connection.to_sql();
        if let Some(token) = self.kept_token(&connection)? {
            return Ok((CallCredentials::Token(token), 0));
        }
        let app = prepared.app_installation.as_ref().ok_or_else(|| {
            ConnectError::refused(SECRET_UNAVAILABLE, "application GitHub absente")
        })?;
        let read = self
            .secrets
            .read(ClientRead {
                tenant: Some(prepared.tenant.to_sql()),
                path: prepared.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| {
                tracing::warn!(code = %error.code(), "clé d'une application GitHub illisible");
                ConnectError::refused(SECRET_UNAVAILABLE, error.code())
            })?;
        let key = GithubAppKey::from_secret(&read.value)?;
        if key.app_id != app.app_id {
            return Err(ConnectError::refused(
                SECRET_UNAVAILABLE,
                "clé d'une autre application",
            ));
        }
        let signing = key.signing_key()?;
        let jwt = app_jwt(&signing, &app.app_id, now_unix()).map_err(|_| {
            ConnectError::refused(SECRET_UNAVAILABLE, "jeton de l'application impossible")
        })?;
        let auth = prepared
            .auth
            .clone()
            .map(lyxal_surreal::Value::into_json_value)
            .unwrap_or(Value::Null);
        let token_url = self.endpoints.oauth_point(
            auth.get("token_url").and_then(Value::as_str).unwrap_or(""),
            false,
            &address::values_of(prepared.address.as_ref()),
            &prepared.hosts,
        )?;
        let token = installation_token(&self.http, token_url.destination(), &jwt)
            .await
            .map_err(|error| {
                tracing::warn!(error = %error, "jeton d'installation GitHub refusé");
                crate::endpoints::token_failure(
                    &error,
                    REMOTE_AUTH_FAILED,
                    "jeton d'installation refusé",
                )
            })?;
        let until = now_unix() + token.expires_in.unwrap_or(3300) - APP_TOKEN_MARGIN;
        self.app_tokens.insert(
            &connection,
            crate::credentials::copy(&token.access_token)?,
            until,
        );
        Ok((CallCredentials::Token(token.access_token), 1))
    }

    /// Envoie une requête décrite par `lyxal_outbound` ; ajoute à `bytes` la taille du corps
    /// s'il est parti (mesures).
    // Aide privée : `bytes` est le seul retour secondaire, gardé à part du résultat de l'envoi
    #[allow(clippy::too_many_arguments)]
    async fn send(
        &self,
        target: &Target<'_>,
        description: &RequestDescription,
        credentials: &CallCredentials,
        sending: Sending<'_>,
        limiter: Option<&RateLimiter>,
        cancellation: Option<&CancellationToken>,
        bytes: &mut u64,
    ) -> Result<OutboundResponse, OutboundError> {
        let mut url = match &description.url {
            // Page suivante en chemin absolu (« /v3/… » de Bridge) : rendue complète sur l'hôte
            // de l'adresse de base (celle de l'opération si elle en déclare une) ; elle n'en
            // change jamais l'hôte, le port ni le schéma
            Some(next) if description.relative_url() => {
                let base = description.base_url.as_deref().unwrap_or(target.base_url);
                let base = Url::parse(base)
                    .map_err(|_| OutboundError::invalid("adresse de base illisible"))?;
                let url = base
                    .join(next)
                    .map_err(|_| OutboundError::invalid("adresse suivante illisible"))?;
                if url.origin() != base.origin() {
                    return Err(OutboundError::invalid("adresse suivante hors de l'hôte"));
                }
                url
            }
            // Adresse complète d'une page suivante : hôte contrôlé ci-dessous comme celui de
            // l'adresse de base (destination déclarée ou choisie)
            Some(next) => Url::parse(next)
                .map_err(|_| OutboundError::invalid("adresse suivante illisible"))?,
            None => {
                // Adresse de base propre à l'opération (autre hôte déclaré, API Google) : hôte
                // contrôlé ci-dessous comme celui de l'adresse de base du connecteur
                let base = description.base_url.as_deref().unwrap_or(target.base_url);
                let mut url = Url::parse(base)
                    .map_err(|_| OutboundError::invalid("adresse de base illisible"))?;
                {
                    let mut segments = url
                        .path_segments_mut()
                        .map_err(|_| OutboundError::invalid("adresse de base sans chemin"))?;
                    segments.pop_if_empty().extend(description.path.iter());
                    // Barre oblique finale (chemins de Django REST Framework) : segment vide
                    // ajouté par le transport seul, jamais reçu d'une description
                    if description.trailing_slash {
                        segments.push("");
                    }
                }
                url
            }
        };
        // Chemin absolu : schéma de l'adresse de base, déjà contrôlé avec elle
        let absolute = description.url.is_some() && !description.relative_url();
        if url.scheme() != "https" && (absolute || description.base_url.is_some()) {
            return Err(OutboundError::invalid("adresse suivante hors HTTPS"));
        }
        if !description.query.is_empty() {
            url.query_pairs_mut().extend_pairs(
                description
                    .query
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str())),
            );
        }
        let url = url.to_string();
        // Suffixes déclarés : le nom lui-même et ses sous-noms
        let mut exact: Vec<&str> = target.hosts.exact.iter().map(String::as_str).collect();
        exact.extend(target.hosts.suffixes.iter().map(String::as_str));
        let dotted: Vec<String> = target
            .hosts
            .suffixes
            .iter()
            .map(|suffix| format!(".{suffix}"))
            .collect();
        let suffixes: Vec<&str> = dotted.iter().map(String::as_str).collect();
        let hosts = HostRule::Listed {
            exact: &exact,
            suffixes: &suffixes,
        };
        let destination = if target.user_chosen {
            Destination::UserChosen {
                url: &url,
                hosts,
                allowed_hosts: &[],
            }
        } else {
            Destination::Declared { url: &url, hosts }
        };
        let method = Method::from_bytes(description.method.as_bytes())
            .map_err(|_| OutboundError::invalid("méthode"))?;
        let mut headers = HeaderMap::new();
        for (name, value) in &description.headers {
            headers.insert(
                HeaderName::from_bytes(name.as_bytes())
                    .map_err(|_| OutboundError::invalid("en-tête"))?,
                HeaderValue::from_str(value).map_err(|_| OutboundError::invalid("en-tête"))?,
            );
        }
        let mut request = OutboundRequest::new("connect_operation", method, destination)
            .effect(sending.effect.clone())
            .headers(headers)
            .max_attempts(sending.attempts);
        if description.authenticated {
            if let Some(auth) = apply(target, credentials, &address::host_of(&url))? {
                request = request.auth(auth);
            }
            // Signature de la requête, calculée par le transport à chaque essai
            if let Some(signer) = target.signature {
                request = request.signature(signer.signature()?);
            }
        }
        let mut length = 0;
        if let Some(body) = &description.body {
            // Type de contenu déclaré par la fonction de requête (charset) pour un corps JSON
            let declared = description
                .headers
                .iter()
                .find(|(name, _)| name == "content-type")
                .map(|(_, value)| value.as_str());
            let body = body_of(body, declared)?;
            length = u64::try_from(body.len()).unwrap_or(u64::MAX);
            request = request.body(body);
        }
        if let Some(limiter) = limiter {
            request = request.limiter(limiter);
        }
        if let Some(wait) = sending.wait {
            request = request.wait_header(wait);
        }
        if let Some(cancellation) = cancellation {
            request = request.cancellation(cancellation);
        }
        let mut sent = self.http.send(request).await;
        // Fichier rendu par une redirection déclarée : suivie une seule fois, sans le jeton
        if !sending.redirect.is_empty() {
            if let Some(found) = sent.as_ref().ok().and_then(redirect::location) {
                sent = self.follow(found, &sending, cancellation).await;
            }
        }
        // Octets du corps comptés s'il est parti (mesures)
        if sent.as_ref().map_or_else(departed, |_| true) {
            *bytes += length;
        }
        sent
    }

    /// Seconde requête d'une redirection déclarée ([`crate::redirect`]) : `GET` sans
    /// identifiants ni en-tête, vers un hôte sous un des suffixes déclarés ; réponse qui redirige
    /// encore : refusée.
    async fn follow(
        &self,
        found: Result<Url, &'static str>,
        sending: &Sending<'_>,
        cancellation: Option<&CancellationToken>,
    ) -> Result<OutboundResponse, OutboundError> {
        let url = found.map_err(OutboundError::invalid)?.to_string();
        let exact: Vec<&str> = sending.redirect.iter().map(String::as_str).collect();
        let dotted: Vec<String> = exact.iter().map(|suffix| format!(".{suffix}")).collect();
        let suffixes: Vec<&str> = dotted.iter().map(String::as_str).collect();
        let destination = Destination::Declared {
            url: &url,
            hosts: HostRule::Listed {
                exact: &exact,
                suffixes: &suffixes,
            },
        };
        let mut request =
            OutboundRequest::new("connect_operation_redirect", Method::GET, destination)
                .effect(Effect::Read)
                .max_attempts(sending.attempts);
        if let Some(cancellation) = cancellation {
            request = request.cancellation(cancellation);
        }
        let response = self.http.send(request).await?;
        if redirect::location(&response).is_some() {
            return Err(OutboundError::invalid("seconde redirection refusée"));
        }
        Ok(response)
    }

    /// Seau de débit de l'appel (débit déclaré divisé par le nombre de nœuds vivants qui
    /// hébergent `lyxal_connect`, relu chaque minute).
    async fn limiter(
        &self,
        prepared: &OperationPrepared,
        profile: &Profile,
    ) -> Option<Arc<RateLimiter>> {
        let spec = profile.rate?;
        let key = match spec.level {
            RateLevel::Connection => format!("connection:{}", prepared.connection.to_sql()),
            RateLevel::App => match &prepared.app {
                Some(app) => format!("app:{}", app.to_sql()),
                None => format!("connection:{}", prepared.connection.to_sql()),
            },
            RateLevel::Provider => format!("provider:{}", prepared.connector),
        };
        let nodes = self.live_nodes().await;
        let rate = spec.per_second.div_ceil(nodes).max(1);
        let mut limiters = self.limiters.lock().unwrap_or_else(PoisonError::into_inner);
        let limiter = limiters
            .entry(key)
            .or_insert_with(|| Arc::new(RateLimiter::new(rate)))
            .clone();
        limiter.set_rate(rate);
        Some(limiter)
    }

    /// Nœuds vivants qui hébergent `lyxal_connect` (au moins 1), relus chaque minute par le
    /// contrat public `fn::runtime_node_list` ; une lecture en échec garde la valeur précédente.
    async fn live_nodes(&self) -> u32 {
        {
            let nodes = self.nodes.lock().unwrap_or_else(PoisonError::into_inner);
            if nodes.1.is_some_and(|read| read.elapsed() < NODES_EVERY) {
                return nodes.0;
            }
        }
        let read = lyxal_runtime::PresenceStore::new(self.system_client.clone())
            .list_nodes(Duration::from_secs(30))
            .await;
        let mut nodes = self.nodes.lock().unwrap_or_else(PoisonError::into_inner);
        match read {
            Ok(list) => {
                let alive = list
                    .iter()
                    .filter(|node| {
                        node.alive == Some(true) && node.modules.iter().any(|m| m == MODULE_ID)
                    })
                    .count();
                nodes.0 = u32::try_from(alive).unwrap_or(u32::MAX).max(1);
            }
            Err(error) => {
                tracing::warn!(error = %error, "nœuds vivants illisibles : débit inchangé");
            }
        }
        nodes.1 = Some(Instant::now());
        nodes.0
    }

    /// Dernier usage noté au plus une fois par minute et par nœud ; rend les allers-retours
    /// faits. Un échec est journalisé (l'appel a réussi).
    async fn touch(&self, prepared: &OperationPrepared) -> u32 {
        let connection = prepared.connection.to_sql();
        {
            let mut touched = self.touched.lock().unwrap_or_else(PoisonError::into_inner);
            if touched
                .get(&connection)
                .is_some_and(|at| at.elapsed() < TOUCH_EVERY)
            {
                return 0;
            }
            touched.insert(connection.clone(), Instant::now());
        }
        if let Err(error) = self
            .system
            .usage_touch(UsageTouchParams {
                connection,
                language: None,
            })
            .await
        {
            tracing::warn!(code = %ConnectError::from(error).code(), "dernier usage non noté");
        }
        1
    }
}

/// Ce qu'un appel a fait, pour les mesures (PR A6).
#[derive(Default)]
struct Trace {
    /// Appel préparé : organisation, connexion et noms du catalogue.
    prepared: Option<PreparedTrace>,
    /// Une requête au moins est partie.
    sent: bool,
    /// Octets des corps envoyés et reçus.
    bytes: CallBytes,
    /// Durées.
    timings: CallTimings,
}

/// Appel préparé (mesures).
struct PreparedTrace {
    tenant: String,
    connection: String,
    labels: CallLabels,
}

/// Vrai si l'envoi en échec a pu partir vers le service : faux quand rien n'est parti
/// (destination refusée, requête invalide, identifiants, nom introuvable, connexion
/// impossible, arrêt avant l'envoi), selon `OutboundError::is_unsent` de `lyxal_outbound`.
fn departed(error: &OutboundError) -> bool {
    !error.is_unsent()
}

/// Options d'un appel.
#[derive(Default)]
struct RunOptions {
    max_pages: Option<u32>,
    page: Option<Value>,
    language: Option<String>,
    cancellation: Option<CancellationToken>,
}

/// Adresse de base d'un appel : gabarit de la version en service rempli par les valeurs des
/// étiquettes (décision L42) et hôte contrôlé ; adresse choisie du connecteur HTTP générique
/// telle quelle (déjà contrôlée par les réglages).
/// Refus du point de jeton à l'assertion d'un compte de service : délégation ou portées non
/// accordées (`unauthorized_client`, `invalid_scope`, `access_denied`) en `CONNECT_SCOPE_MISSING`,
/// destination refusée par le contrôle de `lyxal_outbound` en `CONNECT_DESTINATION_FORBIDDEN`,
/// sinon `CONNECT_REMOTE_AUTH_FAILED` (clé inconnue ou retirée, utilisateur incarné inconnu…).
fn service_account_refusal(error: &TokenError) -> ConnectError {
    match error {
        TokenError::Refused {
            error: Some(code), ..
        } if matches!(
            code.as_str(),
            "unauthorized_client" | "invalid_scope" | "access_denied"
        ) =>
        {
            ConnectError::refused(SCOPE_MISSING, "délégation ou portées refusées")
        }
        _ => crate::endpoints::token_failure(
            error,
            REMOTE_AUTH_FAILED,
            "jeton d'un compte de service refusé",
        ),
    }
}

/// Région de la signature d'un appel `aws_sigv4` (littérale, ou étiquette d'adresse de la
/// connexion) ; aucune pour les autres moyens.
fn region_of(prepared: &OperationPrepared, auth: &Value) -> ConnectResult<Option<String>> {
    if prepared.apply != "aws_sigv4" {
        return Ok(None);
    }
    composite::aws_region(auth, &address::values_of(prepared.address.as_ref())).map(Some)
}

fn base_url_of(prepared: &OperationPrepared) -> ConnectResult<String> {
    let base_url = prepared
        .base_url
        .as_deref()
        .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "adresse de base absente"))?;
    if prepared.destination == "user_chosen" {
        return Ok(base_url.to_string());
    }
    address::resolve(
        base_url,
        &address::values_of(prepared.address.as_ref()),
        &prepared.hosts,
    )
}

/// Adresse de base propre à l'opération `declaration`, si elle en déclare une.
fn declared_base(declaration: &Value) -> Option<&str> {
    declaration
        .pointer("/http/base_url")
        .and_then(Value::as_str)
}

/// Hôtes permis à l'appel préparé, adresses de page suivante comprises ([`address::call_hosts`]).
fn call_hosts_of(prepared: &OperationPrepared, base_url: &str) -> HostList {
    if prepared.destination == "user_chosen" {
        return prepared.hosts.clone();
    }
    address::call_hosts(
        prepared.base_url.as_deref().unwrap_or_default(),
        base_url,
        &prepared.hosts,
    )
}

/// Authentification `apply` de la cible appliquée avec les identifiants de l'appel.
fn apply<'a>(
    target: &Target<'a>,
    credentials: &'a CallCredentials,
    host: &str,
) -> Result<Option<Auth<'a>>, OutboundError> {
    let auth = target.auth;
    let joined = composite::joined_for(auth, host);
    let secret = match credentials {
        CallCredentials::None => return Ok(None),
        CallCredentials::Joined { token, parts } => match &joined {
            Some(auth) => return joined_auth(target, auth, token, parts).map(Some),
            // Aucun en-tête joint pour cet hôte : jeton seul
            None => Some(token),
        },
        // Hôte qui attend des en-têtes joints dont les parties n'ont pas été lues : refusé avant
        // l'envoi, jamais envoyé sans eux
        CallCredentials::Token(_) if joined.is_some() => {
            return Err(OutboundError::credentials("en-têtes joints incomplets"))
        }
        CallCredentials::Token(token) => Some(token),
        CallCredentials::Static(StaticCredentials::ApiKey(key)) => Some(key),
        CallCredentials::Static(StaticCredentials::Bearer(token)) => Some(token),
        CallCredentials::Static(
            StaticCredentials::Basic { .. }
            | StaticCredentials::Composite(_)
            | StaticCredentials::Aws { .. },
        ) => None,
    };
    let missing = || OutboundError::credentials("identifiants sans rapport avec le moyen");
    Ok(Some(match target.apply {
        "composite_key" => match credentials {
            CallCredentials::Static(StaticCredentials::Composite(parts)) => {
                // En-têtes réservés à d'autres hôtes : ni posés, ni leurs parties exigées
                let key = composite::key_for(auth, host).ok_or_else(missing)?;
                let composed = composite::compose_headers(&key, parts)
                    .map_err(|_| OutboundError::credentials("clé composée incomplète"))?;
                let mut headers = Vec::with_capacity(composed.len());
                for (name, value) in composed {
                    headers.push((
                        HeaderName::from_bytes(name.as_bytes())
                            .map_err(|_| OutboundError::invalid("en-tête de la clé"))?,
                        value,
                    ));
                }
                Auth::Headers(headers)
            }
            _ => return Err(missing()),
        },
        "aws_sigv4" => match credentials {
            CallCredentials::Static(StaticCredentials::Aws {
                access_key_id,
                secret_access_key,
                session_token,
            }) => Auth::AwsSigV4(SigV4Credentials {
                access_key_id,
                secret_access_key,
                session_token: session_token.as_ref(),
                region: target
                    .region
                    .ok_or_else(|| OutboundError::invalid("région AWS absente"))?,
                service: auth
                    .get("service")
                    .and_then(Value::as_str)
                    .ok_or_else(|| OutboundError::invalid("service AWS non déclaré"))?,
            }),
            _ => return Err(missing()),
        },
        "none" => return Ok(None),
        "bearer" => {
            let token = secret.ok_or_else(missing)?;
            // Gabarit déclaré de l'en-tête du jeton (décision L47) : `Bearer {token}` sinon
            match session::authorization(auth, token).map_err(|error| {
                if error.code() == DEFINITION_INVALID {
                    OutboundError::invalid("gabarit de l'en-tête du jeton")
                } else {
                    OutboundError::credentials("jeton inutilisable dans un en-tête")
                }
            })? {
                Some(value) => Auth::Headers(vec![(lyxal_outbound::header::AUTHORIZATION, value)]),
                None => Auth::Bearer(token),
            }
        }
        "basic" => match credentials {
            CallCredentials::Static(StaticCredentials::Basic { username, password }) => {
                Auth::Basic { username, password }
            }
            _ => return Err(missing()),
        },
        "api_key_header" => {
            let name = auth
                .get("header")
                .and_then(Value::as_str)
                .ok_or_else(|| OutboundError::invalid("en-tête de la clé non déclaré"))?;
            // Nom choisi par une connexion (header_config) : jamais un en-tête réservé
            if RESERVED_HEADERS.contains(&name.to_ascii_lowercase().as_str()) {
                return Err(OutboundError::invalid("en-tête de la clé réservé"));
            }
            Auth::ApiKeyHeader {
                name: HeaderName::from_bytes(name.to_ascii_lowercase().as_bytes())
                    .map_err(|_| OutboundError::invalid("en-tête de la clé"))?,
                key: secret.ok_or_else(missing)?,
            }
        }
        "api_key_query" => Auth::ApiKeyQuery {
            name: auth
                .get("param")
                .and_then(Value::as_str)
                .ok_or_else(|| OutboundError::invalid("paramètre de la clé non déclaré"))?,
            key: secret.ok_or_else(missing)?,
        },
        // Champs du corps, ajoutés par lyxal_outbound à l'envoi : jamais dans l'adresse
        "body_key" => match credentials {
            CallCredentials::Static(StaticCredentials::Composite(parts)) => {
                Auth::BodyFields(crate::body_key::values(auth, parts).ok_or_else(missing)?)
            }
            _ => return Err(missing()),
        },
        _ => return Err(OutboundError::invalid("moyen d'authentification inconnu")),
    }))
}

/// Jeton et en-têtes secrets joints (décision L49) en un seul [`Auth::Headers`] : l'en-tête du
/// jeton d'abord (`authorization` au gabarit déclaré, `Bearer <jeton>` sinon ; ou l'en-tête
/// `header` d'un jeton appliqué en `api_key_header`), puis les en-têtes composés des parties
/// saisies. Chaque valeur est marquée sensible par `lyxal_outbound`.
fn joined_auth<'a>(
    target: &Target<'_>,
    auth: &Value,
    token: &SecretString,
    parts: &Parts,
) -> Result<Auth<'a>, OutboundError> {
    let unusable = || OutboundError::credentials("jeton inutilisable dans un en-tête");
    let token_header = match target.apply {
        "bearer" => {
            let value = match session::authorization(auth, token).map_err(|error| {
                if error.code() == DEFINITION_INVALID {
                    OutboundError::invalid("gabarit de l'en-tête du jeton")
                } else {
                    unusable()
                }
            })? {
                Some(value) => value,
                None => session::bearer(token).map_err(|_| unusable())?,
            };
            (lyxal_outbound::header::AUTHORIZATION, value)
        }
        "api_key_header" => {
            let name = auth
                .get("header")
                .and_then(Value::as_str)
                .map(str::to_ascii_lowercase)
                .ok_or_else(|| OutboundError::invalid("en-tête du jeton non déclaré"))?;
            if RESERVED_HEADERS.contains(&name.as_str()) {
                return Err(OutboundError::invalid("en-tête du jeton réservé"));
            }
            (
                HeaderName::from_bytes(name.as_bytes())
                    .map_err(|_| OutboundError::invalid("en-tête du jeton"))?,
                crate::credentials::copy(token).map_err(|_| unusable())?,
            )
        }
        _ => {
            return Err(OutboundError::invalid(
                "en-têtes joints : jeton appliqué en bearer ou api_key_header",
            ))
        }
    };
    let composed = composite::compose_headers(auth, parts)
        .map_err(|_| OutboundError::credentials("en-têtes joints incomplets"))?;
    let mut headers = Vec::with_capacity(composed.len() + 1);
    headers.push(token_header);
    for (name, value) in composed {
        // Jamais l'en-tête du jeton (refusé au paquet, revérifié ici)
        if name == headers[0].0.as_str() {
            return Err(OutboundError::invalid("en-tête joint : nom du jeton"));
        }
        headers.push((
            HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| OutboundError::invalid("en-tête joint"))?,
            value,
        ));
    }
    Ok(Auth::Headers(headers))
}

/// Corps `lyxal_outbound` d'un corps décrit ; `declared` : type de contenu posé par la fonction
/// de requête, gardé pour un corps JSON (`application/json; charset=utf-8`).
fn body_of(body: &RequestBody, declared: Option<&str>) -> Result<Body, OutboundError> {
    let content_type = |text: &str| {
        HeaderValue::from_str(text).map_err(|_| OutboundError::invalid("type de contenu"))
    };
    Ok(match body {
        RequestBody::Json(value) => match declared {
            Some(kind) if kind.to_ascii_lowercase().contains("json") => Body::bytes(
                content_type(kind)?,
                serde_json::to_vec(value).map_err(|_| OutboundError::invalid("corps JSON"))?,
            ),
            _ => Body::json(value)?,
        },
        RequestBody::Form(fields) => {
            let pairs: Vec<(&str, &str)> = fields
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect();
            Body::form(&pairs)
        }
        RequestBody::Text {
            text,
            content_type: kind,
        } => Body::bytes(content_type(kind)?, text.as_bytes().to_vec()),
        RequestBody::Bytes {
            bytes,
            content_type: kind,
        } => Body::bytes(content_type(kind)?, bytes.clone()),
        RequestBody::Encoded { encoder, value } => {
            let encoded = encoder::encode(encoder, value)
                .map_err(|_| OutboundError::invalid("corps impossible à encoder"))?;
            Body::bytes(content_type(&encoded.content_type)?, encoded.bytes)
        }
    })
}

/// Fonctions d'une opération (déclarées du module ou propres) et sa déclaration.
struct Functions {
    request: String,
    response: String,
    declaration: Option<Value>,
    /// Secrets retirés de la réponse, quelle que soit la fonction de réponse.
    redaction: Redaction,
    /// Forme attendue d'une réponse `2xx`, quelle que soit la fonction de réponse.
    format: ResponseFormat,
    /// Suffixes d'hôtes d'une redirection déclarée ; vide : jamais suivie.
    redirect: Vec<String>,
    /// Pointeur des éléments d'une page dont le numéro ou le rang est posé dans le corps
    /// ([`counted_in_body`]).
    counted: Option<String>,
}

impl Functions {
    /// Fonctions et déclaration d'une opération de l'appel `prepared` ; son adresse de base propre
    /// prise dans un choix fermé d'hôtes suit la connexion, son hôte est ajouté à `hosts`.
    fn of(
        request: &str,
        response: &str,
        declaration: Option<lyxal_surreal::Value>,
        prepared: &OperationPrepared,
        hosts: &mut HostList,
    ) -> ConnectResult<Self> {
        let mut declaration = declaration.map(lyxal_surreal::Value::into_json_value);
        address::own_base(
            declaration.as_mut(),
            &address::values_of(prepared.address.as_ref()),
            &prepared.hosts,
            hosts,
        )?;
        Ok(Self {
            request: request.to_string(),
            response: response.to_string(),
            redaction: redaction_of(declaration.as_ref())?,
            format: ResponseFormat::of_declaration(declaration.as_ref())?,
            redirect: redirect::of_declaration(declaration.as_ref())?,
            counted: counted_in_body(declaration.as_ref()),
            declaration,
        })
    }

    fn declared(&self, function: &str) -> Option<&Value> {
        crate::runner::DECLARED_FUNCTIONS
            .contains(&function)
            .then_some(self.declaration.as_ref())
            .flatten()
    }

    fn request_declaration(&self) -> Option<&Value> {
        self.declared(&self.request)
    }

    fn response_declaration(&self) -> Option<&Value> {
        self.declared(&self.response)
    }
}

/// Pointeur des éléments d'une page (`page_number`, `offset_limit`) dont le numéro ou le rang est
/// posé dans le corps (`pagination.field`) : un service qui l'ignorerait rendrait toujours la
/// première page. Lyxal calcule seul ce numéro, rien dans la réponse ne le contredit : la page
/// est comparée à la précédente.
fn counted_in_body(declaration: Option<&Value>) -> Option<String> {
    let declaration = declaration?;
    let pagination = declaration.get("pagination")?;
    let counted = matches!(
        pagination.get("style").and_then(Value::as_str),
        Some("page_number" | "offset_limit")
    );
    if !counted || !pagination.get("field").is_some_and(Value::is_string) {
        return None;
    }
    let pointer = pagination
        .get("items")
        .or_else(|| declaration.pointer("/output/pointer"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    Some(pointer.to_string())
}

/// Éléments de la page lue, pris dans la réponse décodée ; `None` : page vide ou sans liste.
fn page_items(response: &Value, pointer: &str) -> Option<Value> {
    response
        .get("body")?
        .pointer(pointer)
        .filter(|items| items.as_array().is_some_and(|list| !list.is_empty()))
        .cloned()
}

/// Code `CONNECT_*` d'un appel de connexion en échec (moyen `session`) et vrai si le
/// fournisseur a refusé les identifiants (recul avant un nouvel appel de connexion).
fn session_failure(error: &TokenError) -> (&'static str, bool) {
    use lyxal_outbound::ErrorClass;
    match error {
        TokenError::Transport(transport) => (
            match transport.failure {
                Failure::Forbidden => DESTINATION_FORBIDDEN,
                Failure::Invalid => DEFINITION_INVALID,
                Failure::Credentials => SECRET_UNAVAILABLE,
                Failure::Cancelled => CANCELLED,
                Failure::Unreadable => RESPONSE_INVALID,
                // Rien n'est su de l'issue d'une connexion interrompue : jamais rejouée ici
                _ => REMOTE_UNAVAILABLE,
            },
            false,
        ),
        TokenError::Refused { class, .. } => match class {
            ErrorClass::RateLimited => (REMOTE_RATE_LIMITED, false),
            ErrorClass::Transient => (REMOTE_UNAVAILABLE, false),
            _ => (REMOTE_AUTH_FAILED, true),
        },
        TokenError::InvalidResponse(_) => (RESPONSE_INVALID, false),
    }
}

/// Code `CONNECT_*` d'un échec de transport.
fn outbound_code(error: &OutboundError) -> &'static str {
    match error.failure {
        Failure::Forbidden => DESTINATION_FORBIDDEN,
        Failure::Invalid => REQUEST_INVALID,
        Failure::Credentials => SECRET_UNAVAILABLE,
        Failure::Cancelled => CANCELLED,
        Failure::TooLarge => RESPONSE_TOO_LARGE,
        _ if error.outcome_unknown => OUTCOME_UNKNOWN,
        Failure::Unreadable => RESPONSE_INVALID,
        _ => REMOTE_UNAVAILABLE,
    }
}

/// Effet d'un envoi et essais qui lui restent dans le budget de l'appel.
struct Sending<'a> {
    effect: Effect,
    attempts: u32,
    /// En-tête d'attente propre au service, lu sur un `429` sans `Retry-After`.
    wait: Option<&'a WaitHeader>,
    /// Suffixes d'hôtes d'une redirection déclarée ([`crate::redirect`]) ; vide : jamais suivie.
    redirect: &'a [String],
}

/// Code de la liste fermée des fonctions de réponse (déjà contrôlé par le runner), en
/// `&'static str`.
fn closed_code(code: &str) -> &'static str {
    crate::runner::RESPONSE_CODES
        .iter()
        .find(|known| **known == code)
        .copied()
        .unwrap_or(CONNECTOR_FAILED)
}

/// Attente demandée par une fonction de réponse (`retry_after` en secondes, texte ou nombre),
/// plafonnée à 60 s.
fn retry_after(details: &Value) -> Option<Duration> {
    let seconds = match details.get("retry_after")? {
        Value::Number(number) => number.as_f64()?,
        Value::String(text) => text.trim().parse::<f64>().ok()?,
        _ => return None,
    };
    // Plafond appliqué avant la conversion : `from_secs_f64` s'arrête sur une valeur trop grande
    (seconds.is_finite() && seconds >= 0.0)
        .then(|| Duration::from_secs_f64(seconds.min(MAX_RETRY_AFTER.as_secs_f64())))
}

/// Compte extérieur rendu par « qui suis-je » : `{ account_id, account_label }`.
fn account_of(output: &Value) -> Option<Account> {
    let text = |name: &str| match output.get(name)? {
        Value::String(text) if !text.is_empty() => Some(text.chars().take(256).collect()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    };
    Some(Account {
        id: text("account_id")?,
        label: text("account_label"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refused_logins_back_off_from_five_minutes_to_an_hour() {
        let guards = SessionGuards::default();
        let start = Instant::now();
        assert!(!guards.backing_off("c", start));
        let mut expected = [300u64, 600, 1200, 2400, 3600, 3600].into_iter();
        let mut now = start;
        for _ in 0..6 {
            guards.refused("c", now);
            let delay = Duration::from_secs(expected.next().unwrap_or_default());
            assert!(guards.backing_off("c", now));
            assert!(guards.backing_off("c", now + delay - Duration::from_secs(1)));
            assert!(!guards.backing_off("c", now + delay));
            now += delay;
        }
        // Une autre connexion n'est pas retenue ; une connexion acceptée repart de zéro
        assert!(!guards.backing_off("autre", now));
        guards.accepted("c");
        assert!(!guards.backing_off("c", now));
        guards.refused("c", now);
        assert!(!guards.backing_off("c", now + SESSION_BACKOFF));
        assert!(guards.forget("c", 0).is_none());
        assert!(!guards.backing_off("c", now));
        // Même verrou pour une même connexion
        assert!(Arc::ptr_eq(&guards.lock_of("c"), &guards.lock_of("c")));
        assert!(!Arc::ptr_eq(&guards.lock_of("c"), &guards.lock_of("autre")));
    }

    #[test]
    fn a_kept_session_token_is_only_served_to_its_own_identity() {
        let secret =
            |text: &str| SecretString::new(text.to_string()).unwrap_or_else(|_| unreachable!());
        let kept = |guards: &SessionGuards, identity: &str, now: i64| {
            guards
                .kept("c", identity, now)
                .unwrap_or_else(|_| unreachable!())
                .map(|token| token.expose_secret().to_string())
        };
        let guards = SessionGuards::default();
        assert_eq!(kept(&guards, "a", 0), None);
        guards.keep("c", "a".to_string(), secret("jeton-a"), 100);
        assert_eq!(kept(&guards, "a", 99).as_deref(), Some("jeton-a"));
        // Échéance (marge comprise) atteinte : plus servi
        assert_eq!(kept(&guards, "a", 100), None);
        // Un appel d'identité B remplace le jeton gardé : une demande d'identité A, même venue
        // entre-temps, ne reçoit jamais le jeton de B (jeton et identité lus ensemble)
        guards.keep("c", "b".to_string(), secret("jeton-b"), 100);
        assert_eq!(kept(&guards, "a", 0), None);
        assert_eq!(kept(&guards, "b", 0).as_deref(), Some("jeton-b"));
        // Une autre connexion n'a rien
        assert_eq!(
            guards
                .kept("autre", "b", 0)
                .unwrap_or_else(|_| unreachable!())
                .map(|_| ()),
            None
        );
        // Jeton refusé : oublié seulement s'il est encore le jeton gardé
        guards.drop_refused("c", &secret("jeton-a"));
        assert_eq!(kept(&guards, "b", 0).as_deref(), Some("jeton-b"));
        guards.drop_refused("c", &secret("jeton-b"));
        assert_eq!(kept(&guards, "b", 0), None);
        // Connexion supprimée : le jeton encore valable est rendu pour la déconnexion, une fois,
        // quelle que soit son identité ; un jeton échu ne l'est pas
        guards.keep("c", "b".to_string(), secret("jeton-b2"), 100);
        assert_eq!(
            guards
                .forget("c", 50)
                .map(|token| token.expose_secret().to_string())
                .as_deref(),
            Some("jeton-b2")
        );
        assert!(guards.forget("c", 50).is_none());
        guards.keep("c", "b".to_string(), secret("jeton-b3"), 100);
        assert!(guards.forget("c", 100).is_none());
        assert_eq!(kept(&guards, "b", 0), None);
    }

    #[test]
    fn parts_reads_keep_a_lock_only_while_it_is_awaited() {
        let reads = PartsReads::default();
        let first = reads.lock_of("c");
        let second = reads.lock_of("c");
        assert!(Arc::ptr_eq(&first, &second));
        assert!(!Arc::ptr_eq(&first, &reads.lock_of("autre")));
        // Un autre appel attend encore : le verrou reste ; dernier appel : il est retiré
        reads.release("c", first);
        assert!(Arc::ptr_eq(&second, &reads.lock_of("c")));
        reads.release("c", second);
        let table = |reads: &PartsReads| {
            let locks = reads.locks.lock().unwrap_or_else(PoisonError::into_inner);
            let mut names: Vec<String> = locks.keys().cloned().collect();
            names.sort();
            names
        };
        assert_eq!(table(&reads), ["autre"]);
    }

    #[test]
    fn joined_headers_follow_the_token_header() {
        let secret =
            |text: &str| SecretString::new(text.to_string()).unwrap_or_else(|_| unreachable!());
        let hosts = HostList::default();
        let credentials = CallCredentials::of(
            secret("jeton-exemple"),
            Some(Parts::from([
                ("login".to_string(), secret("compte")),
                ("password".to_string(), secret("mot de passé")),
            ])),
        );
        fn target<'a>(hosts: &'a HostList, how: &'a str, auth: &'a Value) -> Target<'a> {
            Target {
                base_url: "",
                hosts,
                user_chosen: false,
                apply: how,
                auth,
                region: None,
                signature: None,
            }
        }
        let headers = |how: &str, auth: &Value| match apply(
            &target(&hosts, how, auth),
            &credentials,
            "api.lyxal.test",
        ) {
            Ok(Some(Auth::Headers(headers))) => headers
                .iter()
                .map(|(name, value)| (name.to_string(), value.expose_secret().to_string()))
                .collect::<Vec<_>>(),
            _ => panic!("en-têtes composés attendus"),
        };
        // Jeton en Bearer, puis l'en-tête joint encodé en Base64 (UTF-8, avec remplissage)
        let chorus = json!({
            "kind": "oauth2_client_credentials",
            "parts": ["login", "password"],
            "headers": [{ "name": "x-account", "template": "{login}:{password}", "encoding": "base64" }]
        });
        assert_eq!(
            headers("bearer", &chorus),
            [
                (
                    "authorization".to_string(),
                    "Bearer jeton-exemple".to_string()
                ),
                (
                    "x-account".to_string(),
                    "Y29tcHRlOm1vdCBkZSBwYXNzw6k=".to_string()
                ),
            ]
        );
        // Gabarit du jeton, et jeton dans son propre en-tête
        let templated = json!({
            "kind": "session", "token_template": "Lyxal-Auth {token}",
            "headers": [{ "name": "x-client-id", "template": "{login}" }]
        });
        assert_eq!(
            headers("bearer", &templated)[0].1,
            "Lyxal-Auth jeton-exemple"
        );
        let own = json!({
            "kind": "session", "header": "X-Token",
            "headers": [{ "name": "x-client-id", "template": "{login}" }]
        });
        assert_eq!(
            headers("api_key_header", &own),
            [
                ("x-token".to_string(), "jeton-exemple".to_string()),
                ("x-client-id".to_string(), "compte".to_string()),
            ]
        );
        // Refus : en-tête joint au nom de celui du jeton, partie absente, autre façon d'appliquer
        let clash = json!({
            "kind": "session", "header": "x-client-id",
            "headers": [{ "name": "x-client-id", "template": "{login}" }]
        });
        assert!(matches!(
            apply(&target(&hosts, "api_key_header", &clash), &credentials, "api.lyxal.test"),
            Err(error) if error.failure == Failure::Invalid
        ));
        let missing = json!({
            "kind": "session",
            "headers": [{ "name": "x-client-id", "template": "{autre}" }]
        });
        assert!(matches!(
            apply(&target(&hosts, "bearer", &missing), &credentials, "api.lyxal.test"),
            Err(error) if error.failure == Failure::Credentials
        ));
        assert!(matches!(
            apply(&target(&hosts, "api_key_query", &chorus), &credentials, "api.lyxal.test"),
            Err(error) if error.failure == Failure::Invalid
        ));
    }

    #[test]
    fn login_failures_are_classified() {
        use lyxal_outbound::ErrorClass;
        let refused = |status: u16| TokenError::Refused {
            status,
            class: ErrorClass::of_status(status),
            error: None,
        };
        for status in [400, 401, 403, 404, 422] {
            assert_eq!(
                session_failure(&refused(status)),
                (REMOTE_AUTH_FAILED, true),
                "{status}"
            );
        }
        assert_eq!(session_failure(&refused(429)), (REMOTE_RATE_LIMITED, false));
        assert_eq!(session_failure(&refused(503)), (REMOTE_UNAVAILABLE, false));
        assert_eq!(
            session_failure(&TokenError::InvalidResponse("jeton absent")),
            (RESPONSE_INVALID, false)
        );
        assert_eq!(
            session_failure(&TokenError::Transport(OutboundError::forbidden("hôte"))),
            (DESTINATION_FORBIDDEN, false)
        );
        assert_eq!(
            session_failure(&TokenError::Transport(OutboundError::new(
                Failure::Timeout,
                "délai"
            ))),
            (REMOTE_UNAVAILABLE, false)
        );
    }

    #[test]
    fn bearer_tokens_take_their_declared_template() {
        let hosts = HostList::default();
        let token = CallCredentials::Token(
            SecretString::new("jeton-exemple".to_string()).unwrap_or_else(|_| unreachable!()),
        );
        let target = |auth| Target {
            base_url: "",
            hosts: &hosts,
            user_chosen: false,
            apply: "bearer",
            auth,
            region: None,
            signature: None,
        };
        let plain = json!({ "kind": "bearer" });
        assert!(matches!(
            apply(&target(&plain), &token, "api.lyxal.test"),
            Ok(Some(Auth::Bearer(_)))
        ));
        let templated = json!({ "kind": "bearer", "token_template": "Alma-Auth {token}" });
        match apply(&target(&templated), &token, "api.lyxal.test") {
            Ok(Some(Auth::Headers(headers))) => {
                assert_eq!(headers.len(), 1);
                assert_eq!(headers[0].0, lyxal_outbound::header::AUTHORIZATION);
                assert_eq!(headers[0].1.expose_secret(), "Alma-Auth jeton-exemple");
            }
            _ => panic!("en-tête composé attendu"),
        }
        let broken = json!({ "token_template": "Alma-Auth {key}" });
        assert!(matches!(
            apply(&target(&broken), &token, "api.lyxal.test"),
            Err(error) if error.failure == Failure::Invalid
        ));
    }

    #[test]
    fn unreachable_services_are_not_counted_as_sent() {
        // Nom introuvable ou connexion impossible : rien n'est parti (refusé, aucun octet)
        for failure in [
            Failure::Resolve,
            Failure::Connect,
            Failure::Forbidden,
            Failure::Invalid,
            Failure::Credentials,
            Failure::Cancelled,
        ] {
            assert!(
                !departed(&OutboundError::new(failure, "essai")),
                "{failure:?}"
            );
        }
        // Délai dépassé ou réponse interrompue : la requête est partie
        for failure in [Failure::Timeout, Failure::Interrupted, Failure::TooLarge] {
            assert!(
                departed(&OutboundError::new(failure, "essai")),
                "{failure:?}"
            );
        }
        // Arrêt pendant l'envoi : issue inconnue, la requête a pu partir
        let mut cancelled = OutboundError::cancelled();
        cancelled.outcome_unknown = true;
        assert!(departed(&cancelled));
    }

    #[test]
    fn retry_after_and_accounts_are_read() {
        assert_eq!(
            retry_after(&json!({ "retry_after": "7" })),
            Some(Duration::from_secs(7))
        );
        assert_eq!(
            retry_after(&json!({ "retry_after": 600 })),
            Some(MAX_RETRY_AFTER)
        );
        assert_eq!(retry_after(&json!({ "retry_after": "bientôt" })), None);
        assert_eq!(
            retry_after(&json!({ "retry_after": "99999999999999999999" })),
            Some(MAX_RETRY_AFTER)
        );
        assert_eq!(
            retry_after(&json!({ "retry_after": 1e300 })),
            Some(MAX_RETRY_AFTER)
        );
        assert_eq!(
            account_of(&json!({ "account_id": 42, "account_label": "Dupont" })),
            Some(Account {
                id: "42".into(),
                label: Some("Dupont".into())
            })
        );
        assert_eq!(account_of(&json!({ "account_label": "x" })), None);
    }

    #[test]
    fn transport_failures_are_translated() {
        assert_eq!(
            outbound_code(&OutboundError::forbidden("x")),
            DESTINATION_FORBIDDEN
        );
        let unknown = OutboundError {
            outcome_unknown: true,
            ..OutboundError::new(Failure::Timeout, "délai")
        };
        assert_eq!(outbound_code(&unknown), OUTCOME_UNKNOWN);
        assert_eq!(
            outbound_code(&OutboundError::new(Failure::Connect, "x")),
            REMOTE_UNAVAILABLE
        );
        assert_eq!(
            closed_code("CONNECT_SCOPE_MISSING"),
            "CONNECT_SCOPE_MISSING"
        );
        assert_eq!(closed_code("AUTRE"), CONNECTOR_FAILED);
    }
}
