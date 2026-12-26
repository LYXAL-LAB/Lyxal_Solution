//! Parcours d'autorisation OAuth 2.0 (décision L13) pour les routes de l'hôte :
//!
//! 1. [`OAuthFlow::start`] (session de l'utilisateur) : `state` (256 bits), vérificateur PKCE et
//!    témoin de navigateur tirés par `OsRng` (`lyxal_outbound`) ; `fn::connect_oauth_begin`
//!    contrôle le droit, le connecteur, les portées et l'adresse de retour, et range les
//!    empreintes SHA-256 du `state` et du témoin (`lyxal_crypto`) avec le vérificateur ; l'hôte
//!    pose le témoin dans un cookie `__Host-` et envoie le navigateur à l'adresse rendue ;
//! 2. [`OAuthFlow::callback`] (sans session, le témoin du cookie fait foi) :
//!    `fn::connect_oauth_consume` (usage unique, 10 minutes, témoin identique), émetteur `iss`
//!    comparé à celui de la définition quand le fournisseur le renvoie (RFC 9207), secret client
//!    lu dans `lyxal_secrets`, échange du code avec PKCE S256 par `lyxal_outbound` (adresse fixe
//!    de la définition), compte extérieur lu aux pointeurs déclarés de la réponse (sinon par
//!    l'opération « qui suis-je » du connecteur, [`OAuthFlow::with_client`]), même compte
//!    exigé pour une réautorisation (vérifié **avant** d'écrire), jetons rangés dans
//!    `lyxal_secrets` (sorte `managed_token`), puis `fn::connect_oauth_complete` ; tout échec
//!    conclut le parcours par `fn::connect_oauth_fail` (journalisé, sans détail sensible).
//!
//! Le résultat n'est jamais un jeton : l'hôte redirige vers l'adresse de retour de la console
//! avec un code de résultat.

use lyxal_crypto::{sha256_hex, SecretString};
use lyxal_outbound::auth::oauth2::{
    authorization_url, exchange_code, random_state, AuthorizationRequest, ClientAuth, OAuthClient,
    Pkce, TokenResponse,
};
use lyxal_outbound::OutboundClient;
use lyxal_secrets::{ClientRead, SecretsClient};
use lyxal_surreal::ToSql;
use serde_json::Value;
use std::fmt;
use std::sync::Arc;

use crate::address;
use crate::client::ConnectClient;
use crate::credentials::{client_secret, OAuthTokens};
use crate::endpoints::Endpoints;
use crate::error::{ConnectError, ConnectResult};
use crate::models::{
    ConnectDatetime, ConnectRecordId, ConnectionRefParams, ConnectionView, DefinitionAuthParams,
    OauthAddressCheckParams, OauthBeginParams, OauthCompleteParams, OauthConsumeParams,
    OauthConsumed, OauthFailParams,
};
use crate::package::format::AuthEntry;
use crate::store::ConnectStore;
use crate::tokens::{datetime_from_unix, now_unix, split_scopes};

/// Chemin du retour OAuth sous l'adresse publique de la console (`public_base_url`).
pub const CALLBACK_PATH: &str = "/api/v1/connect/oauth/callback";

/// Échange du code ou lecture de la réponse du fournisseur en échec.
pub const OAUTH_EXCHANGE_FAILED: &str = "CONNECT_OAUTH_EXCHANGE_FAILED";
/// Parcours inconnu, rejoué, d'un autre navigateur ou d'un autre émetteur.
pub const OAUTH_STATE_INVALID: &str = "CONNECT_OAUTH_STATE_INVALID";
/// Réautorisation revenue avec un autre compte extérieur.
pub const OAUTH_ACCOUNT_MISMATCH: &str = "CONNECT_OAUTH_ACCOUNT_MISMATCH";

/// Début de parcours demandé par une personne.
#[derive(Debug, Clone, Default)]
pub struct StartRequest {
    /// Organisation active (`auth_organization:<clé>`).
    pub tenant: String,
    /// Connecteur.
    pub connector: String,
    /// Version majeure (la plus haute en service si absente).
    pub major: Option<i64>,
    /// Portées supplémentaires (au plus celles du connecteur).
    pub scopes: Vec<String>,
    /// Chemin relatif de la console où revenir.
    pub return_to: Option<String>,
    /// Libellé de la nouvelle connexion.
    pub label: Option<String>,
    /// Connexion à réautoriser.
    pub connection: Option<String>,
    /// Configuration non secrète de la nouvelle connexion, recopiée par elle au retour : adresse
    /// de base du connecteur HTTP générique (`{ "base_url": … }`) et valeurs des étiquettes
    /// d'adresse `config` (décision L42 ; `{ "shop": "boutique" }`).
    pub config: Option<Value>,
    /// Application propre à la nouvelle connexion (connecteur HTTP générique : adresses saisies,
    /// [`crate::Connections::create_dedicated_app`]).
    pub app: Option<String>,
    /// Langue des erreurs.
    pub language: Option<String>,
}

/// Parcours ouvert : adresse du fournisseur et témoin à poser dans le cookie du navigateur.
pub struct Started {
    /// Adresse d'autorisation chez le fournisseur (porte le `state`, jamais un secret durable).
    pub authorize_url: String,
    /// Témoin du navigateur, valeur du cookie `__Host-` (seule son empreinte est en base).
    pub browser_token: SecretString,
    /// Session d'autorisation (`connect_oauth_session:<clé>`).
    pub session: ConnectRecordId,
    /// Échéance (10 minutes).
    pub expires_at: ConnectDatetime,
}

impl fmt::Debug for Started {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Started")
            .field("session", &self.session)
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

/// Retour du fournisseur sur l'adresse de retour de l'installation.
#[derive(Default)]
pub struct CallbackRequest {
    /// `state` rendu.
    pub state: Option<SecretString>,
    /// Code d'autorisation.
    pub code: Option<SecretString>,
    /// Erreur rendue par le fournisseur (`access_denied`…).
    pub error: Option<String>,
    /// Émetteur (`iss`, RFC 9207) s'il est renvoyé.
    pub issuer: Option<String>,
    /// Témoin lu dans le cookie du navigateur.
    pub browser_token: Option<SecretString>,
}

impl fmt::Debug for CallbackRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallbackRequest")
            .field("error", &self.error)
            .field("issuer", &self.issuer)
            .finish_non_exhaustive()
    }
}

/// Issue d'un retour : connexion active, ou code d'erreur ; toujours une adresse de retour de la
/// console (chemin relatif contrôlé par `fn::sanitize_safe_redirect`).
#[derive(Debug, Clone)]
pub struct CallbackOutcome {
    /// Chemin relatif de la console.
    pub return_to: String,
    /// Connexion active, ou code `CONNECT_*` (jamais de détail du fournisseur).
    pub result: Result<ConnectionView, String>,
}

/// Parcours d'autorisation sur la session système de l'hôte.
#[derive(Clone)]
pub struct OAuthFlow {
    system: ConnectStore,
    secrets: SecretsClient,
    http: Arc<OutboundClient>,
    endpoints: Endpoints,
    redirect_uri: String,
    client: Option<Arc<ConnectClient>>,
}

impl OAuthFlow {
    /// Parcours sur la session système `system`, le coffre-fort (client du module
    /// `lyxal_connect`), le client sortant du module et l'adresse publique de la console
    /// (`public_base_url`, sans chemin) : l'adresse de retour inscrite chez chaque fournisseur
    /// est `<public_base_url>/api/v1/connect/oauth/callback`.
    pub fn new(
        system: ConnectStore,
        secrets: SecretsClient,
        http: Arc<OutboundClient>,
        endpoints: Endpoints,
        public_base_url: &str,
    ) -> Self {
        Self {
            system,
            secrets,
            http,
            endpoints,
            redirect_uri: format!("{}{CALLBACK_PATH}", public_base_url.trim_end_matches('/')),
            client: None,
        }
    }

    /// Même parcours, avec l'exécution des opérations : le compte extérieur est lu par
    /// l'opération « qui suis-je » du connecteur quand la réponse du point de jeton ne le porte
    /// pas (Google, Microsoft).
    pub fn with_client(mut self, client: Arc<ConnectClient>) -> Self {
        self.client = Some(client);
        self
    }

    /// Adresse de retour inscrite chez les fournisseurs.
    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }

    /// Ouvre un parcours au nom de l'appelant (`caller` : sa session).
    pub async fn start(
        &self,
        caller: &ConnectStore,
        request: StartRequest,
    ) -> ConnectResult<Started> {
        let draw = |error: lyxal_outbound::OutboundError| {
            ConnectError::refused(OAUTH_EXCHANGE_FAILED, error.detail)
        };
        let state = random_state().map_err(draw)?;
        let browser = random_state().map_err(draw)?;
        let pkce = Pkce::generate().map_err(draw)?;
        let begun = caller
            .oauth_begin(OauthBeginParams {
                tenant: request.tenant,
                connector: request.connector,
                major: request.major,
                state_hash: sha256_hex(state.expose_secret().as_bytes()),
                browser_hash: sha256_hex(browser.expose_secret().as_bytes()),
                code_verifier: Some(pkce.verifier().expose_secret().to_string()),
                scopes: Some(request.scopes),
                return_to: request.return_to,
                label: request.label,
                connection: request.connection,
                config: request.config.map(lyxal_surreal::SurrealValue::into_value),
                app: request.app,
                language: request.language,
            })
            .await?;
        let authorize = &begun.authorize;
        // Gabarit rempli par les étiquettes (décision L42), hôte contrôlé ; ou adresse saisie de
        // l'application propre (HTTP générique), vérifiée par la base
        let endpoint = self.endpoints.authorize_endpoint(
            &authorize.authorize_url,
            authorize.destination == "user_chosen",
            &address::values_of(authorize.address.as_ref()),
            &authorize.hosts,
        )?;
        let scopes: Vec<&str> = authorize.scopes.iter().map(String::as_str).collect();
        let extra = string_pairs(&authorize.extra.clone().into_json_value());
        let extra: Vec<(&str, &str)> = extra
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let url = authorization_url(
            &endpoint,
            &AuthorizationRequest {
                client_id: &authorize.client_id,
                redirect_uri: &self.redirect_uri,
                scopes: &scopes,
                scope_separator: &authorize.scope_separator,
                state: &state,
                pkce: (authorize.pkce != "none").then_some(&pkce),
                extra: &extra,
            },
        );
        Ok(Started {
            authorize_url: url.to_string(),
            browser_token: browser,
            session: begun.session,
            expires_at: begun.expires_at,
        })
    }

    /// Traite le retour du fournisseur ; ne rend jamais d'erreur à part : un échec est un code
    /// dans [`CallbackOutcome::result`], avec l'adresse de retour du parcours quand il est connu.
    pub async fn callback(&self, request: CallbackRequest) -> CallbackOutcome {
        let fallback = |code: String| CallbackOutcome {
            return_to: "/".to_string(),
            result: Err(code),
        };
        let Some(state) = request.state.as_ref() else {
            return fallback(OAUTH_STATE_INVALID.to_string());
        };
        let consumed = self
            .system
            .oauth_consume(OauthConsumeParams {
                state_hash: sha256_hex(state.expose_secret().as_bytes()),
                browser_hash: request
                    .browser_token
                    .as_ref()
                    .map(|token| sha256_hex(token.expose_secret().as_bytes())),
                error: request.error.clone(),
                language: None,
            })
            .await;
        let consumed = match consumed {
            Ok(consumed) => consumed,
            Err(error) => {
                let error = ConnectError::from(error);
                // Refus de l'utilisateur chez le fournisseur : le parcours connaît son retour
                let return_to = match &error {
                    ConnectError::Surreal(lyxal_surreal::LyxalSurrealError::Call(
                        lyxal_surreal::LyxalCallError::Business(business),
                    )) => business
                        .details
                        .get("return_to")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    _ => None,
                };
                return CallbackOutcome {
                    return_to: return_to.unwrap_or_else(|| "/".to_string()),
                    result: Err(error.code()),
                };
            }
        };
        let session = consumed.session.to_sql();
        match self.exchange(&consumed, &request).await {
            Ok(connection) => CallbackOutcome {
                return_to: consumed.return_to,
                result: Ok(connection),
            },
            Err(error) => {
                let code = error.code();
                tracing::warn!(code = %code, connector = %consumed.connector, "autorisation OAuth en échec");
                let return_to = match self
                    .system
                    .oauth_fail(OauthFailParams {
                        session,
                        code: code.clone(),
                        language: None,
                    })
                    .await
                {
                    Ok(failed) => failed.return_to,
                    Err(failure) => {
                        tracing::warn!(error = %ConnectError::from(failure).code(), "échec d'autorisation non journalisé");
                        consumed.return_to.clone()
                    }
                };
                CallbackOutcome {
                    return_to,
                    result: Err(code),
                }
            }
        }
    }

    /// Échange du code, jetons rangés, parcours conclu.
    async fn exchange(
        &self,
        consumed: &OauthConsumed,
        request: &CallbackRequest,
    ) -> ConnectResult<ConnectionView> {
        let mode = self
            .system
            .definition_auth(DefinitionAuthParams {
                connector: consumed.connector.clone(),
                major: consumed.major,
                kind: "oauth2_code".to_string(),
                whoami: None,
                connection: None,
                app: Some(consumed.app.to_sql()),
            })
            .await?;
        let auth = mode.auth.clone().into_json_value();
        let mut address = address::values_of(consumed.address.as_ref());
        // Émetteur (RFC 9207) : comparé quand le fournisseur le renvoie et que la définition le
        // déclare (parade contre le mélange de fournisseurs)
        if let (Some(issuer), Some(expected)) = (
            request.issuer.as_deref(),
            auth.get("issuer").and_then(Value::as_str),
        ) {
            if issuer != expected {
                return Err(ConnectError::refused(
                    OAUTH_STATE_INVALID,
                    "émetteur différent de celui du connecteur",
                ));
            }
        }
        let code = request
            .code
            .as_ref()
            .ok_or_else(|| ConnectError::refused(OAUTH_EXCHANGE_FAILED, "code absent"))?;
        let declared = auth.get("token_url").and_then(Value::as_str).unwrap_or("");
        let token_url = self.endpoints.oauth_point(
            declared,
            mode.destination == "user_chosen",
            &address,
            &consumed.hosts,
        )?;
        let secret = self
            .secrets
            .read(ClientRead {
                tenant: consumed.app_secret_tenant.as_ref().map(ToSql::to_sql),
                path: consumed.app_secret_path.clone(),
                label: None,
            })
            .await
            .map_err(|error| {
                tracing::warn!(code = %error.code(), "secret client de l'application illisible");
                ConnectError::refused(crate::credentials::SECRET_UNAVAILABLE, "secret client")
            })?;
        // En-têtes secrets exigés par le point de jeton de cet hôte (`token_request`)
        let headers = crate::composite::token_headers(
            &auth,
            declared,
            &address,
            &consumed.hosts,
            &secret.value,
        )?;
        let app_secret = secret.value;
        let secret = client_secret(&app_secret)?;
        let pkce = consumed
            .code_verifier
            .as_ref()
            .map(|verifier| {
                SecretString::new(verifier.clone())
                    .map_err(|_| ConnectError::refused(OAUTH_EXCHANGE_FAILED, "vérificateur"))
                    .and_then(|verifier| {
                        Pkce::from_verifier(verifier).map_err(|error| {
                            ConnectError::refused(OAUTH_EXCHANGE_FAILED, error.detail)
                        })
                    })
            })
            .transpose()?;
        let client = OAuthClient {
            client_id: &consumed.app_client_id,
            client_secret: Some(&secret),
            auth: client_auth(&auth),
            headers: &headers,
        };
        // Champs que le fournisseur exige en plus dans l'échange (`token_params`) ; déclaration
        // illisible : rien n'est envoyé
        let extra =
            crate::token_params::fields(&auth, &consumed.app_client_id).ok_or_else(|| {
                ConnectError::refused(
                    crate::error::DEFINITION_INVALID,
                    "champs de la demande de jeton refusés",
                )
            })?;
        let extra: Vec<(&str, &str)> = extra
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let tokens = exchange_code(
            &self.http,
            token_url.destination(),
            &client,
            code,
            &self.redirect_uri,
            pkce.as_ref(),
            &extra,
        )
        .await
        .map_err(|error| {
            tracing::warn!(error = %error, "échange du code refusé");
            crate::endpoints::token_failure(&error, OAUTH_EXCHANGE_FAILED, "échange du code refusé")
        })?;
        // Étiquettes rendues par le point de jeton (décision L42) : textes aux pointeurs déclarés,
        // vérifiés par les règles du connecteur avant tout usage des jetons et avant de
        // remplacer ceux d'une connexion réautorisée (fn::connect_oauth_address_check)
        let mut from_token = serde_json::Map::new();
        for label in &consumed.token_labels {
            let value = tokens
                .extra
                .pointer(&label.pointer)
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    ConnectError::refused(
                        address::ADDRESS_LABEL_INVALID,
                        format!(
                            "étiquette {} absente de la réponse du point de jeton",
                            label.name
                        ),
                    )
                })?;
            // Étiquette de début d'hôte ({instance.*}) : lue dans l'adresse rendue
            let value = address::leading_labels(
                mode.base_url.as_deref().unwrap_or_default(),
                &label.name,
                value,
            )?
            .unwrap_or_else(|| value.to_string());
            from_token.insert(label.name.clone(), Value::String(value));
        }
        if !consumed.token_labels.is_empty() {
            self.system
                .oauth_address_check(OauthAddressCheckParams {
                    session: consumed.session.to_sql(),
                    address: Some(lyxal_surreal::SurrealValue::into_value(Value::Object(
                        from_token.clone(),
                    ))),
                    language: None,
                })
                .await?;
        }
        address.extend(from_token.clone());
        let (account_id, account_label) = match account(&auth, &tokens) {
            Ok(found) => found,
            // Compte absent de la réponse du point de jeton : opération « qui suis-je »
            Err(missing) => match &self.client {
                Some(client) => {
                    let found = client
                        .whoami_with_token(
                            &consumed.connector,
                            consumed.major,
                            &tokens.access_token,
                            &address,
                            &consumed.app.to_sql(),
                            &app_secret,
                        )
                        .await
                        .map_err(|error| {
                            tracing::warn!(code = %error.code(), "« qui suis-je » en échec");
                            ConnectError::refused(
                                OAUTH_EXCHANGE_FAILED,
                                "compte extérieur illisible",
                            )
                        })?;
                    match found {
                        Some(account) => (account.id, account.label),
                        None => return Err(missing),
                    }
                }
                None => return Err(missing),
            },
        };

        // Réautorisation : le même compte, vérifié avant d'écrire sur le secret existant
        if let Some(connection) = &consumed.connection {
            let existing = self
                .system
                .connection_get(ConnectionRefParams {
                    connection: connection.to_sql(),
                    language: None,
                })
                .await?;
            if existing
                .account_id
                .as_deref()
                .is_some_and(|known| known != account_id)
            {
                return Err(ConnectError::refused(
                    OAUTH_ACCOUNT_MISMATCH,
                    "autre compte extérieur",
                ));
            }
        }

        let granted = tokens
            .scope
            .as_deref()
            .map(split_scopes)
            .unwrap_or_else(|| consumed.scopes.clone());
        let expires_at = tokens.expires_in.map(|seconds| now_unix() + seconds);
        let stored = OAuthTokens {
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
            token_type: tokens.token_type,
            expires_at,
            scope: tokens.scope,
        };
        let tenant = Some(consumed.tenant.to_sql());
        let created = match self
            .secrets
            .create_managed_token(
                tenant.clone(),
                consumed.secret_path.clone(),
                Some(format!(
                    "Jetons OAuth d'une connexion {}",
                    consumed.connector
                )),
            )
            .await
        {
            Ok(_) => true,
            Err(error) if error.is_code("SECRETS_SECRET_EXISTS") => false,
            Err(error) => {
                tracing::warn!(code = %error.code(), "fiche des jetons non créée");
                return Err(ConnectError::refused(
                    crate::credentials::SECRET_UNAVAILABLE,
                    "fiche des jetons",
                ));
            }
        };
        if let Err(error) = self
            .secrets
            .write_managed_token(
                tenant.clone(),
                consumed.secret_path.clone(),
                stored.to_secret()?,
            )
            .await
        {
            tracing::warn!(code = %error.code(), "jetons non rangés");
            return Err(ConnectError::refused(
                crate::credentials::SECRET_UNAVAILABLE,
                "jetons non rangés",
            ));
        }
        let completed = self
            .system
            .oauth_complete(OauthCompleteParams {
                session: consumed.session.to_sql(),
                account_id,
                account_label,
                scopes: Some(granted),
                token_expires_at: expires_at.and_then(datetime_from_unix),
                address: Some(lyxal_surreal::SurrealValue::into_value(Value::Object(
                    from_token,
                ))),
                language: None,
            })
            .await;
        match completed {
            Ok(completed) => Ok(completed.connection),
            Err(error) => {
                // Nouvelle connexion refusée (compte déjà relié…) : ses jetons ne restent pas
                if created && consumed.connection.is_none() {
                    if let Err(purge) = self
                        .secrets
                        .delete_managed_token(tenant, consumed.secret_path.clone())
                        .await
                    {
                        tracing::warn!(code = %purge.code(), "jetons d'une connexion refusée non détruits");
                    }
                }
                Err(error.into())
            }
        }
    }
}

/// Authentification du client au point de jeton déclarée par la définition
/// (`client_secret_basic` par défaut, RFC 6749 §2.3.1).
fn client_auth(auth: &Value) -> ClientAuth {
    match auth.get("client_auth").and_then(Value::as_str) {
        Some("client_secret_post") => ClientAuth::Post,
        _ => ClientAuth::Basic,
    }
}

/// Paramètres propres au fournisseur (`{ access_type: "offline" }`), valeurs textuelles seulement.
fn string_pairs(value: &Value) -> Vec<(String, String)> {
    value
        .as_object()
        .map(|object| {
            object
                .iter()
                .filter_map(|(name, field)| {
                    field.as_str().map(|text| (name.clone(), text.to_string()))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Problèmes d'un moyen `oauth2_code` d'un paquet : sans source du compte extérieur, aucune
/// autorisation ne se conclurait (le retour OAuth identifie le compte avant de ranger les jetons).
/// Sources : `token_fields.account_id` du moyen, son « qui suis-je », ou celui du connecteur
/// (`whoami`). Un connecteur à adresse choisie n'en a pas besoin : l'application propre à la
/// connexion est le compte (`account_default`).
pub(crate) fn auth_problems(
    index: usize,
    auth: &AuthEntry,
    whoami: bool,
    destination: Option<&str>,
) -> Vec<String> {
    let identified = whoami
        || auth.whoami.is_some()
        || auth
            .token_fields
            .as_ref()
            .is_some_and(|fields| fields.account_id.is_some());
    if auth.kind != "oauth2_code"
        || identified
        || destination.is_some_and(|destination| destination != "declared")
    {
        return Vec::new();
    }
    vec![format!(
        "auth[{index}] : oauth2_code sans compte extérieur : déclarer token_fields.account_id, \
         ou whoami (du moyen ou du connecteur)"
    )]
}

/// Compte extérieur lu aux pointeurs JSON `token_fields.account_id` et `.account_label` de la
/// définition (ou des réglages de l'application propre d'une connexion HTTP générique), dans la
/// réponse du point de jeton (jetons exclus) ; à défaut, `account_default` du moyen effectif.
fn account(auth: &Value, tokens: &TokenResponse) -> ConnectResult<(String, Option<String>)> {
    let field = |name: &str| {
        auth.get("token_fields")
            .and_then(|fields| fields.get(name))
            .and_then(Value::as_str)
            .and_then(|pointer| tokens.extra.pointer(pointer))
            .and_then(|value| match value {
                Value::String(text) if !text.is_empty() => Some(text.clone()),
                Value::Number(number) => Some(number.to_string()),
                _ => None,
            })
            .map(|text| text.chars().take(256).collect::<String>())
    };
    // Application propre à une connexion (HTTP générique) sans pointeur ou champ absent : le
    // compte est l'application elle-même (`app:<clé>`, une seule connexion s'en sert)
    let account_id = field("account_id")
        .or_else(|| {
            auth.get("account_default")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .ok_or_else(|| {
            ConnectError::refused(
                OAUTH_EXCHANGE_FAILED,
                "compte extérieur absent de la réponse",
            )
        })?;
    Ok((account_id, field("account_label")))
}
