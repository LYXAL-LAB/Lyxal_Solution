//! Jetons d'accès des connexions OAuth (décision L12) : [`TokenSource`].
//!
//! * **Cache en mémoire** par nœud : jeton d'accès gardé jusqu'à son échéance moins la marge, clé
//!   `(connexion, version du secret)` ; [`TokenSource::forget`] vide l'entrée (un `401` reçu).
//! * **Renouvellement réservé** ([`TokenSource::refresh`]) : `fn::connect_refresh_claim` (30 s, à
//!   génération croissante) ; réservation tenue par un autre nœud : attente de l'issue qu'il
//!   enregistre (état de la connexion lu **avant** la tentative de réservation), puis relecture du
//!   secret ; jeton de renouvellement lu dans `lyxal_secrets`, échangé par `lyxal_outbound`
//!   (adresse fixe de la définition). **Pendant l'échange**, la réservation est prolongée toutes
//!   les 10 s (`fn::connect_refresh_extend`, gardé par la génération) : les reprises sur `429` et
//!   `Retry-After` (jusqu'à 60 s) ne la laissent pas échoir ; réservation perdue
//!   (`CONNECT_REFRESH_FENCED`) : échange abandonné. La nouvelle valeur est scellée par
//!   `lyxal_secrets` ([`SecretsClient::seal_managed_token`]) puis écrite **dans la transaction qui
//!   vérifie la réservation** (`fn::connect_refresh_complete`, numéro de version attendu) : un nœud
//!   qui a perdu sa réservation, ou en retard sur une valeur plus récente, n'écrit rien ;
//!   `invalid_grant` → `reauth_required` ; écriture du secret refusée après un renouvellement
//!   réussi chez un fournisseur à rotation → `reauth_required` (rien n'est masqué) ; autre échec
//!   compté (`fn::connect_refresh_fail`, abandon après les jours d'échecs réglés).
//! * **Usage** ([`TokenSource::access_token`]) : connexion active ou en erreur seulement (sinon
//!   refus et cache vidé) ; jeton du cache, sinon du secret ; à moins de la marge de son échéance,
//!   renouvelé d'abord.
//!
//! Aucun jeton dans une erreur, un journal ou un événement ; jetons en [`SecretString`].

use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_outbound::auth::oauth2::{refresh_token, ClientAuth, OAuthClient, TokenError};
use lyxal_outbound::OutboundClient;
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_surreal::{Datetime, LyxalCallError, LyxalSurrealError, ToSql};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::credentials::{client_secret, copy, OAuthTokens, SECRET_UNAVAILABLE};
use crate::endpoints::Endpoints;
use crate::error::{ConnectError, ConnectResult};
use crate::models::{
    AppRefParams, ConnectDatetime, ConnectionRefParams, ConnectionState, DefinitionAuthParams,
    RefreshClaim, RefreshClaimParams, RefreshCompleteParams, RefreshExtendParams,
    RefreshFailParams, RefreshHealth, RefreshReleaseParams,
};
use crate::store::ConnectStore;
use crate::usage::{ConnectMetrics, RefreshMetric};

/// Renouvellement réservé par un autre nœud.
pub const REFRESH_IN_PROGRESS: &str = "CONNECT_REFRESH_IN_PROGRESS";
/// Renouvellement en échec (passager ou définitif).
pub const REFRESH_FAILED: &str = "CONNECT_REFRESH_FAILED";
/// Jeton refusé par le fournisseur : nouvelle autorisation nécessaire.
pub const REAUTH_REQUIRED: &str = "CONNECT_REAUTH_REQUIRED";
/// Réservation de renouvellement perdue (échue, reprise par un autre nœud, connexion révoquée).
pub const REFRESH_FENCED: &str = "CONNECT_REFRESH_FENCED";
/// Connexion inutilisable dans son état (en attente, révoquée, supprimée).
pub const STATE_INVALID: &str = "CONNECT_CONNECTION_STATE_INVALID";

/// Cause rendue par `lyxal_secrets` quand une autre version a été écrite entre-temps.
const VERSION_CONFLICT: &str = "SECRETS_VERSION_CONFLICT";
/// Cause rendue par `lyxal_secrets` quand la clé de l'organisation a changé : resceller.
const TENANT_KEY_CONFLICT: &str = "SECRETS_TENANT_KEY_CONFLICT";
/// Scellements d'une même valeur (clé d'organisation changée entre le scellement et l'écriture).
const STORE_ATTEMPTS: usize = 3;

/// Secondes Unix de l'horloge du nœud.
pub(crate) fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Date SurrealDB de secondes Unix.
pub(crate) fn datetime_from_unix(seconds: i64) -> Option<ConnectDatetime> {
    Datetime::from_timestamp(seconds, 0)
}

/// Portées d'une réponse de jeton, séparées par des virgules ou des blancs, quel que soit le
/// séparateur de la demande : un service peut rendre `repo,gist` à qui demandait `repo gist`
/// (GitHub). Aucun nom de portée ne contient de virgule ni de blanc (RFC 6749 §3.3 pour le blanc) ;
/// chaque portée est gardée telle que rendue.
pub(crate) fn split_scopes(scope: &str) -> Vec<String> {
    let mut scopes: Vec<String> = Vec::new();
    for part in scope.split(|c: char| c == ',' || c.is_whitespace()) {
        if !part.is_empty() && !scopes.iter().any(|known| known == part) {
            scopes.push(part.to_string());
        }
    }
    scopes
}

/// Réglages de [`TokenSource`].
#[derive(Debug, Clone, Copy)]
pub struct TokenSettings {
    /// Marge avant l'échéance d'un jeton d'accès sous laquelle il est renouvelé (5 min).
    pub margin: Duration,
    /// Attente de la fin d'un renouvellement réservé par un autre nœud (35 s : la réservation
    /// dure 30 s ; un échange plus long, prolongé, rend `CONNECT_REFRESH_IN_PROGRESS`).
    pub wait: Duration,
    /// Intervalle entre deux relectures pendant cette attente.
    pub poll: Duration,
    /// Durée d'une réservation de renouvellement, à la prise et à chaque prolongation (30 s ;
    /// 1 à 300 s).
    pub claim: Duration,
    /// Intervalle des prolongations pendant l'échange chez le fournisseur (10 s : trois chances
    /// par réservation).
    pub heartbeat: Duration,
}

impl Default for TokenSettings {
    fn default() -> Self {
        Self {
            margin: Duration::from_secs(300),
            wait: Duration::from_secs(35),
            poll: Duration::from_millis(500),
            claim: Duration::from_secs(30),
            heartbeat: Duration::from_secs(10),
        }
    }
}

/// Jeton d'accès d'une connexion, prêt à appliquer (`Authorization: Bearer`).
pub struct AccessToken {
    /// Jeton (jamais affiché).
    pub token: SecretString,
    /// Échéance (secondes Unix), si le fournisseur la donne.
    pub expires_at: Option<i64>,
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessToken")
            .field("token", &"[REDACTED]")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Issue d'un renouvellement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshOutcome {
    /// Renouvelé par ce nœud.
    Refreshed,
    /// Renouvelé par un autre nœud pendant l'attente (secret relu).
    RefreshedElsewhere,
}

struct Cached {
    version: i64,
    token: SecretString,
    until: i64,
}

/// Source des jetons d'accès des connexions OAuth, sur la session système de l'hôte.
#[derive(Clone)]
pub struct TokenSource {
    system: ConnectStore,
    secrets: SecretsClient,
    http: Arc<OutboundClient>,
    endpoints: Endpoints,
    node: String,
    settings: TokenSettings,
    cache: Arc<Mutex<HashMap<String, Cached>>>,
    metrics: ConnectMetrics,
}

impl fmt::Debug for TokenSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenSource")
            .field("node", &self.node)
            .finish_non_exhaustive()
    }
}

impl TokenSource {
    /// Source du nœud `node` (identifiant du nœud du runtime, porté par la réservation).
    pub fn new(
        system: ConnectStore,
        secrets: SecretsClient,
        http: Arc<OutboundClient>,
        endpoints: Endpoints,
        node: impl Into<String>,
        settings: TokenSettings,
    ) -> Self {
        Self {
            system,
            secrets,
            http,
            endpoints,
            node: node.into(),
            settings,
            cache: Arc::new(Mutex::new(HashMap::new())),
            metrics: ConnectMetrics::new(),
        }
    }

    /// Source qui compte ses renouvellements dans les mesures `metrics` du nœud.
    pub fn with_metrics(mut self, metrics: ConnectMetrics) -> Self {
        self.metrics = metrics;
        self
    }

    /// Store de la session système.
    pub fn store(&self) -> &ConnectStore {
        &self.system
    }

    /// Oublie le jeton gardé d'une connexion (refusé par le service : `401`).
    pub fn forget(&self, connection: &str) {
        self.cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(connection);
    }

    fn margin_seconds(&self) -> i64 {
        i64::try_from(self.settings.margin.as_secs()).unwrap_or(i64::MAX)
    }

    /// Durée d'une réservation, en secondes (1 à 300, bornes de `fn::connect_refresh_claim`).
    fn claim_seconds(&self) -> i64 {
        i64::try_from(self.settings.claim.as_secs())
            .unwrap_or(i64::MAX)
            .clamp(1, 300)
    }

    fn connection_ref(connection: &str) -> ConnectionRefParams {
        ConnectionRefParams {
            connection: connection.to_string(),
            language: None,
        }
    }

    /// Jeton d'accès d'une connexion OAuth active (ou en erreur de renouvellement, son jeton
    /// restant utilisable jusqu'à son échéance) : cache, sinon secret ; renouvelé d'abord s'il
    /// expire dans la marge. Connexion à réautoriser : `CONNECT_REAUTH_REQUIRED` ; en attente,
    /// révoquée ou supprimée : `CONNECT_CONNECTION_STATE_INVALID` ; l'état est contrôlé avant le
    /// cache et le coffre-fort, et un refus vide le cache.
    pub async fn access_token(&self, connection: &str) -> ConnectResult<AccessToken> {
        let view = self
            .system
            .connection_get(Self::connection_ref(connection))
            .await?;
        match view.state {
            ConnectionState::Active | ConnectionState::Error => {}
            ConnectionState::ReauthRequired => {
                self.forget(connection);
                return Err(ConnectError::refused(
                    REAUTH_REQUIRED,
                    "connexion à réautoriser",
                ));
            }
            ConnectionState::Pending | ConnectionState::Revoked | ConnectionState::Deleted => {
                self.forget(connection);
                return Err(ConnectError::refused(
                    STATE_INVALID,
                    "connexion inutilisable dans son état",
                ));
            }
        }
        let now = now_unix();
        let margin = self.margin_seconds();
        let tenant = Some(view.tenant.to_sql());
        let read = self
            .secrets
            .read_managed_token(tenant.clone(), view.secret_path.clone())
            .await
            .map_err(|error| secret_unavailable(&error))?;
        {
            let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(cached) = cache.get(connection) {
                if cached.version == read.number && cached.until - margin > now {
                    return Ok(AccessToken {
                        token: copy(&cached.token)?,
                        expires_at: Some(cached.until),
                    });
                }
            }
        }
        let tokens = OAuthTokens::from_secret(&read.value)?;
        if tokens.expires_at.is_some_and(|until| until - margin <= now) {
            self.refresh(connection).await?;
            return self
                .cached_or_read(connection, &view.tenant.to_sql(), &view.secret_path)
                .await;
        }
        self.remember(connection, read.number, &tokens);
        Ok(AccessToken {
            token: tokens.access_token,
            expires_at: tokens.expires_at,
        })
    }

    /// Jeton d'accès pour un appel d'opération : l'état de la connexion vient d'être contrôlé
    /// par `fn::connect_operation_prepare` (active, ou en attente et en erreur pour un essai).
    /// Jeton gardé et loin de son échéance : servi sans lire le coffre-fort (un renouvellement
    /// fait ailleurs ne l'invalide pas ; un `401` le fait oublier) ; sinon lu, et renouvelé
    /// d'abord s'il expire dans la marge.
    pub(crate) async fn token_for_call(
        &self,
        connection: &str,
        tenant: &str,
        secret_path: &str,
    ) -> ConnectResult<AccessToken> {
        let now = now_unix();
        let margin = self.margin_seconds();
        {
            let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(cached) = cache.get(connection) {
                if cached.until - margin > now {
                    return Ok(AccessToken {
                        token: copy(&cached.token)?,
                        expires_at: Some(cached.until),
                    });
                }
            }
        }
        let read = self
            .secrets
            .read_managed_token(Some(tenant.to_string()), secret_path.to_string())
            .await
            .map_err(|error| secret_unavailable(&error))?;
        let tokens = OAuthTokens::from_secret(&read.value)?;
        if tokens.expires_at.is_some_and(|until| until - margin <= now) {
            self.refresh(connection).await?;
            return self.cached_or_read(connection, tenant, secret_path).await;
        }
        self.remember(connection, read.number, &tokens);
        Ok(AccessToken {
            token: tokens.access_token,
            expires_at: tokens.expires_at,
        })
    }

    /// Jeton relu dans le secret après un renouvellement.
    async fn cached_or_read(
        &self,
        connection: &str,
        tenant: &str,
        path: &str,
    ) -> ConnectResult<AccessToken> {
        let read = self
            .secrets
            .read_managed_token(Some(tenant.to_string()), path.to_string())
            .await
            .map_err(|error| secret_unavailable(&error))?;
        let tokens = OAuthTokens::from_secret(&read.value)?;
        self.remember(connection, read.number, &tokens);
        Ok(AccessToken {
            token: tokens.access_token,
            expires_at: tokens.expires_at,
        })
    }

    fn remember(&self, connection: &str, version: i64, tokens: &OAuthTokens) {
        // Sans échéance connue, rien n'est gardé : le secret est relu à chaque usage
        if let (Some(until), Ok(token)) = (tokens.expires_at, copy(&tokens.access_token)) {
            self.cache
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(
                    connection.to_string(),
                    Cached {
                        version,
                        token,
                        until,
                    },
                );
        }
    }

    /// Renouvelle le jeton d'une connexion sous réservation à génération. Réservation tenue par
    /// un autre nœud : attente de sa fin (au plus `wait`), puis [`RefreshOutcome::RefreshedElsewhere`] ;
    /// toujours tenue : `CONNECT_REFRESH_IN_PROGRESS`.
    pub async fn refresh(&self, connection: &str) -> ConnectResult<RefreshOutcome> {
        // Issue du renouvellement lue AVANT la tentative de réservation : un autre nœud qui
        // termine entre son refus et cette lecture serait sinon attendu pour rien
        let before = self
            .system
            .connection_get(Self::connection_ref(connection))
            .await?
            .refresh;
        let claim = match self.claim(connection).await {
            Ok(claim) => claim,
            Err(error) => {
                // Réservation tenue, ou prise au même instant par un autre nœud (conflit de
                // transaction de l'écriture conditionnelle) : l'autre renouvelle
                let conflict = error.is_transient_conflict();
                let error = ConnectError::from(error);
                if !conflict && !error.is_code(REFRESH_IN_PROGRESS) {
                    return Err(error);
                }
                let busy = ConnectError::refused(REFRESH_IN_PROGRESS, "renouvellement réservé");
                return self.await_other(connection, before, busy).await;
            }
        };
        self.run_claimed(&claim).await?;
        Ok(RefreshOutcome::Refreshed)
    }

    async fn claim(&self, connection: &str) -> Result<RefreshClaim, LyxalSurrealError> {
        self.system
            .refresh_claim(RefreshClaimParams {
                connection: connection.to_string(),
                node: self.node.clone(),
                seconds: Some(self.claim_seconds()),
                language: None,
            })
            .await
    }

    /// Renouvellement de fond (tâche `connect.refresh`) : sans attente ; une connexion réservée
    /// par un autre nœud rend `CONNECT_REFRESH_IN_PROGRESS` aussitôt.
    pub async fn refresh_once(&self, connection: &str) -> ConnectResult<()> {
        let claim = self.claim(connection).await.map_err(|error| {
            if error.is_transient_conflict() {
                ConnectError::refused(REFRESH_IN_PROGRESS, "renouvellement réservé")
            } else {
                error.into()
            }
        })?;
        self.run_claimed(&claim).await
    }

    /// Renouvellement sous la réservation `claim`, issue enregistrée (succès par
    /// `fn::connect_refresh_complete`, échec par `fn::connect_refresh_fail`).
    async fn run_claimed(&self, claim: &RefreshClaim) -> ConnectResult<()> {
        let connection = claim.connection.to_sql();
        self.forget(&connection);
        match self.refresh_claimed(claim).await {
            Ok(()) => {
                self.metrics.refresh(RefreshMetric::Refreshed);
                Ok(())
            }
            // Réservation perdue : l'issue appartient au nœud qui la tient (rien à enregistrer)
            Err(failure) if failure.fenced => {
                self.metrics.refresh(RefreshMetric::Fenced);
                tracing::warn!(code = %failure.error.code(), "réservation de renouvellement perdue");
                Err(failure.error)
            }
            // Jeton remplacé entre-temps par une valeur plus récente (nouvelle autorisation :
            // SECRETS_VERSION_CONFLICT) : ni succès ni échec du renouvellement ; la réservation
            // est libérée sans rien compter et la valeur en place sera relue
            Err(failure) if failure.superseded => {
                self.metrics.refresh(RefreshMetric::Superseded);
                let released = self
                    .system
                    .refresh_release(RefreshReleaseParams {
                        connection: claim.connection.to_sql(),
                        node: self.node.clone(),
                        generation: claim.generation,
                        language: None,
                    })
                    .await;
                if let Err(error) = released {
                    // Réservation non libérée : elle échoira d'elle-même (30 s), rien n'est compté
                    tracing::warn!(code = %ConnectError::from(error).code(), "réservation de renouvellement non libérée");
                }
                tracing::info!(
                    "jeton remplacé pendant son renouvellement : valeur plus récente gardée"
                );
                Ok(())
            }
            Err(failure) => {
                self.metrics.refresh(RefreshMetric::Failed);
                let code = failure.error.code();
                let recorded = self
                    .system
                    .refresh_fail(RefreshFailParams {
                        connection: claim.connection.to_sql(),
                        node: self.node.clone(),
                        generation: claim.generation,
                        code: code.clone(),
                        reauth: Some(failure.reauth),
                        language: None,
                    })
                    .await;
                if let Err(error) = recorded {
                    tracing::warn!(code = %ConnectError::from(error).code(), "échec de renouvellement non enregistré");
                }
                tracing::warn!(code = %code, reauth = failure.reauth, "renouvellement d'un jeton en échec");
                Err(failure.error)
            }
        }
    }

    /// Renouvellement réservé par un autre nœud : attend qu'il enregistre son issue (dernier
    /// succès ou dernier échec de la connexion changé depuis `before`, lu avant la tentative de
    /// réservation), au plus `wait`, sans réserver ni appeler le fournisseur (un seul
    /// renouvellement chez lui). Issue déjà enregistrée : constatée dès la première lecture.
    /// Succès : le secret sera relu ; échec : `CONNECT_REFRESH_FAILED` ; toujours en cours :
    /// `in_progress`.
    async fn await_other(
        &self,
        connection: &str,
        before: RefreshHealth,
        in_progress: ConnectError,
    ) -> ConnectResult<RefreshOutcome> {
        let started = std::time::Instant::now();
        loop {
            let now = self
                .system
                .connection_get(Self::connection_ref(connection))
                .await?
                .refresh;
            if now.last_success != before.last_success {
                self.forget(connection);
                return Ok(RefreshOutcome::RefreshedElsewhere);
            }
            if now.last_failure != before.last_failure {
                return Err(ConnectError::refused(
                    REFRESH_FAILED,
                    "renouvellement en échec sur un autre nœud",
                ));
            }
            if started.elapsed() >= self.settings.wait {
                return Err(in_progress);
            }
            tokio::time::sleep(self.settings.poll).await;
        }
    }

    /// Mène l'échange chez le fournisseur (`work`) sous la réservation `claim` en la prolongeant
    /// toutes les `heartbeat` (`fn::connect_refresh_extend`) : les reprises de l'échange (`429`,
    /// `Retry-After`) ne la laissent pas échoir. Réservation perdue (`CONNECT_REFRESH_FENCED`) :
    /// `work` est abandonné. Une prolongation en panne (base injoignable) est journalisée et
    /// retentée au battement suivant : l'écriture finale reste gardée par la réservation. Cette
    /// écriture n'est pas menée ici (une prolongation qui la suivrait la croirait perdue).
    async fn hold<T, F>(&self, claim: &RefreshClaim, work: F) -> Result<T, Failure>
    where
        F: std::future::Future<Output = Result<T, Failure>>,
    {
        tokio::pin!(work);
        let period = self.settings.heartbeat.max(Duration::from_millis(10));
        let mut beats = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
        beats.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                biased;
                done = &mut work => return done,
                _ = beats.tick() => {
                    let extended = self
                        .system
                        .refresh_extend(RefreshExtendParams {
                            connection: claim.connection.to_sql(),
                            node: self.node.clone(),
                            generation: claim.generation,
                            seconds: Some(self.claim_seconds()),
                            language: None,
                        })
                        .await;
                    if let Err(error) = extended {
                        let error = ConnectError::from(error);
                        if error.is_code(REFRESH_FENCED) {
                            return Err(Failure::fenced(error));
                        }
                        tracing::warn!(code = %error.code(), "réservation de renouvellement non prolongée");
                    }
                }
            }
        }
    }

    /// Renouvellement sous la réservation `claim` ; l'erreur dit si une nouvelle autorisation
    /// est nécessaire.
    async fn refresh_claimed(&self, claim: &RefreshClaim) -> Result<(), Failure> {
        let mode = self
            .system
            .definition_auth(DefinitionAuthParams {
                connector: claim.connector.clone(),
                major: claim.major,
                kind: "oauth2_code".to_string(),
                whoami: None,
                connection: Some(claim.connection.to_sql()),
                app: None,
            })
            .await
            .map_err(|error| Failure::transient(error.into()))?;
        let auth = mode.auth.into_json_value();
        // Gabarit rempli par les étiquettes de la connexion (décision L42), hôte contrôlé ; ou
        // adresse saisie de l'application propre (HTTP générique), destination choisie
        let declared = auth.get("token_url").and_then(Value::as_str).unwrap_or("");
        let address = crate::address::values_of(mode.address.as_ref());
        let hosts = crate::address::host_list(&mode.hosts.into_json_value());
        let token_url = self
            .endpoints
            .oauth_point(
                declared,
                mode.destination == "user_chosen",
                &address,
                &hosts,
            )
            .map_err(Failure::transient)?;
        let app = claim.app.as_ref().ok_or_else(|| {
            Failure::reauth(ConnectError::refused(
                REAUTH_REQUIRED,
                "application absente",
            ))
        })?;
        let app = self
            .system
            .app_get(AppRefParams {
                app: app.to_sql(),
                language: None,
            })
            .await
            .map_err(|error| Failure::transient(error.into()))?;
        let secret = self
            .secrets
            .read(ClientRead {
                tenant: app.tenant.as_ref().map(ToSql::to_sql),
                path: app.secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| Failure::transient(secret_unavailable(&error)))?;
        // En-têtes secrets exigés par le point de jeton de cet hôte (`token_request`)
        let headers =
            crate::composite::token_headers(&auth, declared, &address, &hosts, &secret.value)
                .map_err(Failure::transient)?;
        let secret = client_secret(&secret.value).map_err(Failure::transient)?;
        let tenant = Some(claim.tenant.to_sql());
        let current = self
            .secrets
            .read_managed_token(tenant.clone(), claim.secret_path.clone())
            .await
            .map_err(|error| Failure::transient(secret_unavailable(&error)))?;
        // Version attendue à l'écriture : celle qui suit la valeur échangée ; une valeur écrite
        // pendant l'échange (nouvelle autorisation) est plus récente : elle n'est jamais remplacée
        let expected = current.number + 1;
        let current = OAuthTokens::from_secret(&current.value).map_err(Failure::transient)?;
        let Some(refresh) = current.refresh_token.as_ref() else {
            return Err(Failure::reauth(ConnectError::refused(
                REAUTH_REQUIRED,
                "aucun jeton de renouvellement",
            )));
        };
        let client = OAuthClient {
            client_id: &app.client_id,
            client_secret: Some(&secret),
            auth: match auth.get("client_auth").and_then(Value::as_str) {
                Some("client_secret_post") => ClientAuth::Post,
                _ => ClientAuth::Basic,
            },
            headers: &headers,
        };
        // Échange sous réservation prolongée (reprises sur 429 et Retry-After de lyxal_outbound)
        let exchange = async {
            refresh_token(&self.http, token_url.destination(), &client, refresh, &[])
                .await
                .map_err(|error| match &error {
                    TokenError::Refused { .. } if error.is_invalid_grant() => {
                        Failure::reauth(ConnectError::refused(REAUTH_REQUIRED, "jeton refusé"))
                    }
                    _ => Failure::transient(crate::endpoints::token_failure(
                        &error,
                        REFRESH_FAILED,
                        "renouvellement refusé",
                    )),
                })
        };
        let renewed = self.hold(claim, exchange).await?;
        let rotated = renewed.refresh_token.is_some();
        let scopes = renewed.scope.as_deref().map(split_scopes);
        let expires_at = renewed.expires_in.map(|seconds| now_unix() + seconds);
        let stored = OAuthTokens {
            access_token: renewed.access_token,
            // Sans nouveau jeton de renouvellement, l'ancien reste valable
            refresh_token: match renewed.refresh_token {
                Some(token) => Some(token),
                None => current
                    .refresh_token
                    .as_ref()
                    .map(copy)
                    .transpose()
                    .map_err(Failure::transient)?,
            },
            token_type: renewed.token_type.or(current.token_type.clone()),
            expires_at,
            scope: renewed.scope.or(current.scope.clone()),
        };
        let value = stored.to_secret().map_err(Failure::transient)?;
        self.store_refreshed(claim, tenant, &value, expected, expires_at, scopes)
            .await
            .map_err(|failure| match failure {
                // Jeton de renouvellement changé chez le fournisseur mais non rangé : l'ancien
                // ne vaut plus rien, une nouvelle autorisation est nécessaire ; sauf réservation
                // perdue (l'issue appartient à l'autre nœud) ou valeur plus récente écrite
                // entre-temps (nouvelle autorisation : elle reste valable)
                Stored::Fenced(error) => Failure::fenced(error),
                Stored::Superseded(error) => Failure::superseded(error),
                Stored::Refused(error) if rotated => Failure::reauth(error),
                Stored::Refused(error) => Failure::transient(error),
            })
    }

    /// Écrit la nouvelle valeur et enregistre le renouvellement dans une seule transaction
    /// gardée par la réservation (`fn::connect_refresh_complete`) : valeur scellée par
    /// `lyxal_secrets` pour le numéro de version suivant, qui doit être `expected` (celui qui
    /// suit la valeur échangée) ; une autre valeur écrite entre-temps (pendant l'échange, ou
    /// entre le scellement et l'écriture : `SECRETS_VERSION_CONFLICT`) est plus récente et reste
    /// en place ([`Stored::Superseded`]). Clé de l'organisation changée entre le scellement et
    /// l'écriture, ou conflit de transaction : rescellée et réécrite (3 fois au plus).
    async fn store_refreshed(
        &self,
        claim: &RefreshClaim,
        tenant: Option<String>,
        value: &SecretBytes,
        expected: i64,
        expires_at: Option<i64>,
        scopes: Option<Vec<String>>,
    ) -> Result<(), Stored> {
        let mut attempt = 0;
        loop {
            attempt += 1;
            let version = self
                .secrets
                .seal_managed_token(tenant.clone(), claim.secret_path.clone(), value)
                .await
                .map_err(|error| Stored::Refused(secret_unavailable(&error)))?;
            if version.number != expected {
                return Err(Stored::Superseded(ConnectError::refused(
                    SECRET_UNAVAILABLE,
                    VERSION_CONFLICT,
                )));
            }
            let completed = self
                .system
                .refresh_complete(RefreshCompleteParams {
                    connection: claim.connection.to_sql(),
                    node: self.node.clone(),
                    generation: claim.generation,
                    version,
                    token_expires_at: expires_at.and_then(datetime_from_unix),
                    scopes: scopes.clone(),
                    language: None,
                })
                .await;
            let error = match completed {
                Ok(_) => return Ok(()),
                Err(error) => error,
            };
            let conflict = error.is_transient_conflict();
            let error = ConnectError::from(error);
            let cause = secret_cause(&error);
            if error.is_code(REFRESH_FENCED) {
                return Err(Stored::Fenced(error));
            }
            if cause.as_deref() == Some(VERSION_CONFLICT) {
                return Err(Stored::Superseded(error));
            }
            let reseal = conflict || cause.as_deref() == Some(TENANT_KEY_CONFLICT);
            if !reseal || attempt >= STORE_ATTEMPTS {
                tracing::warn!(code = %error.code(), cause = cause.as_deref().unwrap_or(""), "jeton renouvelé non rangé");
                return Err(Stored::Refused(error));
            }
        }
    }
}

/// Écriture du jeton renouvelé refusée.
enum Stored {
    /// Réservation perdue : rien n'a été écrit.
    Fenced(ConnectError),
    /// Une autre valeur a été écrite entre le scellement et l'écriture (nouvelle autorisation) :
    /// elle reste en place.
    Superseded(ConnectError),
    /// Coffre-fort ou base en échec.
    Refused(ConnectError),
}

/// Code de `lyxal_secrets` porté par un refus `CONNECT_SECRET_UNAVAILABLE` de la base
/// (`details.cause`).
fn secret_cause(error: &ConnectError) -> Option<String> {
    match error {
        ConnectError::Surreal(LyxalSurrealError::Call(LyxalCallError::Business(business)))
            if business.code == SECRET_UNAVAILABLE =>
        {
            business
                .details
                .get("cause")
                .and_then(Value::as_str)
                .map(str::to_string)
        }
        _ => None,
    }
}

/// Échec d'un renouvellement : erreur, nouvelle autorisation nécessaire ou non, réservation
/// perdue (rien à enregistrer) ou non, jeton remplacé entre-temps (ni succès ni échec) ou non.
struct Failure {
    error: ConnectError,
    reauth: bool,
    fenced: bool,
    superseded: bool,
}

impl Failure {
    fn transient(error: ConnectError) -> Self {
        Self {
            error,
            reauth: false,
            fenced: false,
            superseded: false,
        }
    }

    fn reauth(error: ConnectError) -> Self {
        Self {
            reauth: true,
            ..Self::transient(error)
        }
    }

    fn fenced(error: ConnectError) -> Self {
        Self {
            fenced: true,
            ..Self::transient(error)
        }
    }

    fn superseded(error: ConnectError) -> Self {
        Self {
            superseded: true,
            ..Self::transient(error)
        }
    }
}

/// Secret illisible dans `lyxal_secrets` (code de `lyxal_secrets` journalisé, jamais rendu avec
/// une valeur).
fn secret_unavailable(error: &lyxal_secrets::SecretsError) -> ConnectError {
    tracing::warn!(code = %error.code(), "secret d'une connexion illisible");
    ConnectError::refused(SECRET_UNAVAILABLE, error.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes_are_split_and_deduplicated() {
        assert_eq!(split_scopes("a b  a"), vec!["a", "b"]);
        assert_eq!(
            split_scopes("chat:write,channels:read"),
            vec!["chat:write", "channels:read"]
        );
        // Séparateurs mêlés : chaque portée rendue, aucune autre
        assert_eq!(
            split_scopes("repo, read:org admin:org_hook"),
            vec!["repo", "read:org", "admin:org_hook"]
        );
        assert!(split_scopes(" , ").is_empty());
        assert!(datetime_from_unix(1_700_000_000).is_some());
        assert!(now_unix() > 1_700_000_000);
    }
}
