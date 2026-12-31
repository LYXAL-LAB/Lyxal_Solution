//! Routes des connecteurs `/connect/*` (`lyxal_connect`) :
//!
//! * `POST /oauth/start` (session) : début d'un parcours d'autorisation ; rend l'adresse du
//!   fournisseur et pose le témoin du navigateur dans un cookie `__Host-` (`HttpOnly`, `Secure`,
//!   `SameSite=Lax`, 10 minutes) ; connecteur HTTP générique : l'objet `oauth` du corps crée
//!   d'abord l'application propre à la connexion (adresses saisies, secret client rangé dans
//!   `lyxal_secrets`), retirée si le parcours ne s'ouvre pas ;
//! * `GET /oauth/callback` (sans session : le témoin du cookie fait foi) : retour du fournisseur,
//!   échange du code, jetons rangés dans `lyxal_secrets` ; redirection `303` vers la console
//!   (`connect.public_base_url` + adresse de retour du parcours) avec `connect=ok` et la
//!   connexion, ou `connect_error=<CODE>` ; jamais de jeton ;
//! * `POST /connections` (session) : connexion par clé, Basic ou Bearer (valeur saisie dans le
//!   corps, rangée dans `lyxal_secrets`), sans authentification, ou d'application
//!   (`client_credentials` : `app`, ou objet `oauth` du connecteur HTTP générique qui crée
//!   l'application propre, retirée si la connexion est refusée), ou à un compte de service
//!   (`oauth2_jwt_bearer` : clé JSON dans `credentials.service_account_key`, rangée dans
//!   `lyxal_secrets`, utilisateur incarné `subject`, portées `scopes`), à une installation
//!   d'application GitHub (`github_app_installation` : `credentials.app_id` et
//!   `credentials.private_key` en PEM PKCS#8 ou PKCS#1, rangés dans `lyxal_secrets` (clé en
//!   PKCS#8), installation dans
//!   `config.installation_id`), par clé composée ou jeton de session (`composite_key`,
//!   `session` : `credentials.parts`, objet des parties déclarées, toutes rangées dans
//!   `lyxal_secrets`) ou par clé d'accès AWS (`aws_sigv4` : `credentials.access_key_id`,
//!   `secret_access_key`, `session_token` facultatif), puis opération d'essai : la
//!   connexion est rendue `active` si l'essai réussit (compte extérieur lu par « qui suis-je »),
//!   sinon `pending` avec le code de l'échec (`last_test_ok`, `last_error_code`) ;
//! * `POST /connections/{id}/test` (session) : opération d'essai (et « qui suis-je ») ; résultat
//!   `{ ok, code, connection }` sans détail sensible ; active une connexion par clé en attente ;
//! * `POST /connections/{id}/revoke` et `DELETE /connections/{id}` (session) : révocation au
//!   mieux chez le fournisseur ; suppression (abonnements de ses points d'arrivée supprimés
//!   d'abord chez le fournisseur, au mieux), révocation, destruction des secrets ;
//! * `PUT /apps/{id}/signing-key` (session : `connect.app.manage`) : clé de signature des
//!   requêtes d'une application dont le connecteur signe ses requêtes (`{ private_key }` : PEM
//!   PKCS#8 ou PKCS#1, RSA de 2048 à 4096 bits), importée par `lyxal_crypto` et rangée dans
//!   `lyxal_secrets` ; rend l'application (`signing_key_configured`), jamais la clé ;
//! * `DELETE /apps/{id}` (session : `connect.app.manage`) : application supprimée, clé de
//!   signature puis secret client détruits d'abord dans `lyxal_secrets` (refus tant qu'une
//!   connexion s'en sert ; destruction en échec rendue, suppression rejouable) ;
//! * `POST /definitions` (session : `connect.definition.publish` et assurance la plus haute et
//!   récente) : publication à chaud d'un paquet de connecteur (fichiers du répertoire dans le
//!   corps JSON `{ files: { <chemin>: <texte> } }`, 16 Mio de fichiers au plus) ; rend la
//!   version, l'empreinte et l'action, ou la règle refusée, son fichier et sa ligne ;
//! * `POST /endpoints` (session : `connect.webhook.manage`) : point d'arrivée d'un webhook
//!   (connexion, application ou connecteur de réception seule, déclencheur, configuration,
//!   abonné, secret de signature saisi si le déclencheur l'exige) ; abonnement créé chez le
//!   fournisseur s'il y a lieu ; adresse rendue, et secret tiré par Lyxal d'un point manuel,
//!   **une seule fois** ;
//! * `DELETE /endpoints/{id}` (session) : point retiré, abonnement supprimé au mieux chez le
//!   fournisseur, secret de signature détruit aussitôt ;
//! * `GET /endpoints/{id}/url` (session : `connect.webhook.manage`) : adresse réaffichée au nom de
//!   l'appelant (réaffichage compté et journalisé), avec le jeton de vérification d'une poignée de
//!   main `GET` (Meta) et le jeton reçu de Notion ;
//! * `POST /endpoints/{id}/rotate` (session : `connect.webhook.manage`) : rotation sans coupure
//!   du secret de signature (`{ overlap_seconds, signing_secret }`) ; l'ancien secret reste
//!   accepté pendant le chevauchement ; nouveau secret tiré par Lyxal d'un point manuel rendu
//!   **une seule fois** ;
//! * `POST /triggers` (session : `connect.webhook.manage` et usage de la connexion) : abonnement
//!   d'une connexion à un déclencheur par interrogation (déclencheur, configuration, intervalle,
//!   abonné) ; première passe lancée tout de suite, sans rien signaler de l'existant ;
//! * `GET /triggers?tenant&connection&limit&start` (session) : abonnements d'interrogation ;
//! * `PATCH /triggers/{id}` (session : `connect.webhook.manage`) : intervalle d'un abonnement
//!   modifié (`{ interval_seconds }`), prochaine passe recalculée ;
//! * `DELETE /triggers/{id}` (session) : désabonnement ;
//! * `POST /webhooks/{clé}` (sans session : signature) : réception d'un webhook (débit, `404`
//!   identique, taille bornée avant lecture, poignée de main, vérification, boîte d'arrivée
//!   dédoublonnée) ; réponses sans corps hors poignée de main ;
//! * `GET /webhooks/{clé}` (sans session) : poignée de main `GET` déclarée par le déclencheur
//!   (Meta, Dropbox, X) ; sinon `404` identique.
//!
//! Installation à l'activation (décision L36) : `POST /oauth/start`, `POST /connections` et
//! `POST /endpoints` pour un connecteur de réception seule installent d'abord, par la session
//! système, le paquet enregistré du connecteur s'il n'est pas la version en service
//! (`DefinitionInstaller::ensure_installed`) ; un connecteur sans paquet est refusé ensuite par
//! la fonction SurrealQL (`CONNECT_DEFINITION_NOT_FOUND`).
//!
//! Les droits sont ceux des fonctions `fn::connect_*` appelées au nom de l'appelant ; le reste
//! (listes, réglages, partage, catalogue) passe par les fonctions SurrealQL, que la console
//! appelle directement (charte §15.2). Réponses `Cache-Control: no-store`, au contrat
//! `{ ok, data, error }`, sans détail interne.

use super::auth::{self, ok, ApiError, ApiResult};
use crate::context::AppContext;
use crate::error::ServerError;
use crate::modules::connect::ConnectHost;
use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, RawQuery, State};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::Router;
use lyxal_connect::models::{
    AppCreateParams, ConnectionCreateParams, ConnectionView, InstallAction, Subscriber,
    TriggerListParams, TriggerSubscribeParams, Visibility,
};
use lyxal_connect::{
    AppInstallationConnectionParams, CallbackRequest, ConnectError, ConnectStore, Incoming, Reply,
    ServiceAccountConnectionParams, StartRequest, StaticCredentials, WebhookRequest,
    WebhookRotateRequest, WEBHOOK_PATH,
};
use lyxal_crypto::SecretString;
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::net::SocketAddr;

/// Cookie du témoin du navigateur d'un parcours d'autorisation (préfixe `__Host-` : `Secure`,
/// `Path=/`, sans domaine).
pub const OAUTH_COOKIE: &str = "__Host-lyxal_connect_oauth";
/// Durée de vie du témoin (celle du parcours).
const OAUTH_COOKIE_SECONDS: u32 = 600;
/// Taille maximale du corps d'une publication : 16 Mio de fichiers (limite du contrôle du
/// paquet, décision L40) et leur enveloppe JSON (échappements).
const DEFINITION_BODY_LIMIT: usize = 2 * lyxal_connect::package::MAX_PACKAGE_BYTES;

/// Routes `/connect/*`.
pub fn routes() -> Router<AppContext> {
    Router::new()
        .route("/oauth/start", post(oauth_start))
        .route("/oauth/callback", get(oauth_callback))
        .route("/connections", post(connection_create))
        .route("/connections/:id", delete(connection_delete))
        .route("/connections/:id/revoke", post(connection_revoke))
        .route("/connections/:id/test", post(connection_test))
        .route("/apps/:id", delete(app_delete))
        .route("/apps/:id/signing-key", put(app_signing_key))
        .route(
            "/definitions",
            post(definition_publish).layer(DefaultBodyLimit::max(DEFINITION_BODY_LIMIT)),
        )
        .route("/endpoints", post(endpoint_create))
        .route("/endpoints/:id", delete(endpoint_delete))
        .route("/endpoints/:id/url", get(endpoint_url))
        .route("/endpoints/:id/rotate", post(endpoint_rotate))
        .route("/triggers", post(trigger_subscribe).get(trigger_list))
        .route(
            "/triggers/:id",
            delete(trigger_unsubscribe).patch(trigger_update),
        )
        // Corps lu par la route elle-même, borné au réglage du point d'arrivée
        .route(
            "/webhooks/:key",
            post(webhook_receive)
                .get(webhook_receive)
                .layer(DefaultBodyLimit::disable()),
        )
        .layer(axum::middleware::map_response(auth::no_store))
}

fn connect_host(context: &AppContext) -> Result<&ConnectHost, ApiError> {
    context.connect.as_ref().ok_or_else(|| {
        ApiError::Server(ServerError::Configuration {
            message: "connecteurs non hébergés".to_string(),
        })
    })
}

fn invalid(message: &str) -> ApiError {
    ApiError::Server(ServerError::InvalidRequest {
        message: message.to_string(),
    })
}

/// Corps JSON (objet) ; un corps vide vaut un objet vide.
fn body(bytes: &Bytes) -> Result<Map<String, Value>, ApiError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(Map::new());
    }
    match serde_json::from_slice(bytes) {
        Ok(Value::Object(object)) => Ok(object),
        _ => Err(invalid("corps de la requête : objet JSON attendu")),
    }
}

fn text(object: &Map<String, Value>, name: &str) -> Result<Option<String>, ApiError> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(invalid("champ texte attendu")),
    }
}

fn required(object: &Map<String, Value>, name: &str) -> Result<String, ApiError> {
    text(object, name)?.ok_or_else(|| invalid("champ obligatoire absent"))
}

fn texts(object: &Map<String, Value>, name: &str) -> Result<Option<Vec<String>>, ApiError> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| invalid("liste de textes attendue"))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some),
        Some(_) => Err(invalid("liste de textes attendue")),
    }
}

fn secret(value: String) -> Result<SecretString, ApiError> {
    SecretString::new(value).map_err(|_| invalid("valeur trop longue"))
}

/// Organisation visée : celle du corps, sinon l'organisation active de la session.
fn tenant(
    object: &Map<String, Value>,
    caller: &lyxal_auth::models::SessionCaller,
) -> Result<String, ApiError> {
    match text(object, "tenant")? {
        Some(tenant) => Ok(tenant),
        None => caller
            .organization
            .as_ref()
            .map(ToSql::to_sql)
            .ok_or_else(|| invalid("organisation absente")),
    }
}

/// Application propre à une connexion du connecteur HTTP générique, décrite par l'objet `oauth`
/// du corps (`{ client_id, client_secret, authorize_url, token_url, revoke_url, scopes,
/// scope_separator, client_auth, pkce, account_id_pointer, account_label_pointer }`) : créée au
/// nom de l'appelant (adresses vérifiées par la base), secret client rangé ; `None` sans objet.
async fn dedicated_app(
    host: &ConnectHost,
    user: &ConnectStore,
    object: &Map<String, Value>,
    tenant: &str,
    connector: &str,
    label: &str,
) -> Result<Option<String>, ApiError> {
    let Some(oauth) = object.get("oauth") else {
        return Ok(None);
    };
    let Value::Object(oauth) = oauth else {
        return Err(invalid("oauth : objet attendu"));
    };
    let client_id = required(oauth, "client_id")?;
    let client_secret = secret(required(oauth, "client_secret")?)?;
    // Réglages : tout sauf l'identifiant et le secret, vérifiés par fn::connect_app_create
    let settings: Map<String, Value> = oauth
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "client_id" | "client_secret"))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let app = host
        .connections
        .create_dedicated_app(
            user,
            AppCreateParams {
                tenant: Some(tenant.to_string()),
                connector: connector.to_string(),
                label: label.to_string(),
                client_id,
                settings: Some(Value::Object(settings).into_value()),
                language: None,
            },
            &client_secret,
        )
        .await?;
    Ok(Some(app.id.to_sql()))
}

/// Retire l'application propre créée pour une connexion qui n'a pas pu naître (échec journalisé,
/// reprise par `connect.purge`), puis rend l'erreur d'origine.
async fn discard_app(host: &ConnectHost, app: Option<&String>, error: ApiError) -> ApiError {
    if let Some(app) = app {
        // Échec journalisé par discard_dedicated_app, reprise par connect.purge
        let _ = host.connections.discard_dedicated_app(app).await;
    }
    error
}

/// Installation à l'activation : le paquet enregistré du connecteur est installé s'il n'est pas
/// la version en service. Connecteur sans paquet : rien ici, la fonction SurrealQL appelée
/// ensuite le refuse.
async fn activate(host: &ConnectHost, connector: &str, major: Option<i64>) -> Result<(), ApiError> {
    let major = major.and_then(|m| u32::try_from(m).ok());
    match host.installer.ensure_installed(connector, major).await {
        Ok(_) => Ok(()),
        Err(error) if error.is_code("CONNECT_PACKAGE_NOT_FOUND") => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn connection_json(view: ConnectionView) -> Value {
    view.into_value().into_json_value()
}

/// Exécute une route au nom de l'appelant (session SurrealDB à son nom), puis rend sa réponse
/// ou son erreur.
async fn handle<F, Fut>(context: AppContext, headers: HeaderMap, route: F) -> Response
where
    F: FnOnce(ConnectHost, lyxal_auth::models::SessionCaller, ConnectStore) -> Fut,
    Fut: std::future::Future<Output = ApiResult>,
{
    let result = async {
        let host = connect_host(&context)?.clone();
        let (caller, session) = auth::caller_session(&context, &headers).await?;
        route(host, caller, ConnectStore::new(session)).await
    }
    .await;
    auth::respond(&context, &headers, result).await
}

/// `POST /connect/oauth/start` : `{ connector, tenant, major, scopes, return_to, label,
/// connection, config (configuration de la nouvelle connexion : adresse de base `base_url` du
/// connecteur HTTP générique, valeurs des étiquettes d'adresse), app ou oauth (connecteur HTTP générique :
/// application propre existante, ou créée ici) }` → `{ authorize_url, session, expires_at }` et
/// le cookie du témoin.
async fn oauth_start(
    State(context): State<AppContext>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, caller, user| async move {
        let flow = host.oauth.as_ref().ok_or_else(|| {
            ApiError::Server(ServerError::Configuration {
                message: "connect.public_base_url absent : autorisation OAuth désactivée"
                    .to_string(),
            })
        })?;
        let object = body(&bytes)?;
        let connector = required(&object, "connector")?;
        let major = object.get("major").and_then(Value::as_i64);
        activate(&host, &connector, major).await?;
        let tenant = tenant(&object, &caller)?;
        let label = text(&object, "label")?;
        let created = dedicated_app(
            &host,
            &user,
            &object,
            &tenant,
            &connector,
            label.as_deref().unwrap_or(&connector),
        )
        .await?;
        let started = flow
            .start(
                &user,
                StartRequest {
                    tenant,
                    connector,
                    major,
                    scopes: texts(&object, "scopes")?.unwrap_or_default(),
                    return_to: text(&object, "return_to")?,
                    label,
                    connection: text(&object, "connection")?,
                    // Configuration de la nouvelle connexion (adresse de base, étiquettes
                    // d'adresse : sous-domaine, région…), vérifiée par la base
                    config: object.get("config").cloned(),
                    app: match &created {
                        Some(app) => Some(app.clone()),
                        None => text(&object, "app")?,
                    },
                    language: None,
                },
            )
            .await;
        let started = match started {
            Ok(started) => started,
            Err(error) => return Err(discard_app(&host, created.as_ref(), error.into()).await),
        };
        let cookie = format!(
            "{OAUTH_COOKIE}={}; Path=/; Max-Age={OAUTH_COOKIE_SECONDS}; HttpOnly; Secure; SameSite=Lax",
            started.browser_token.expose_secret()
        );
        let mut response = ok(
            StatusCode::OK,
            json!({
                "authorize_url": started.authorize_url,
                "session": started.session.to_sql(),
                "expires_at": started.expires_at.to_string(),
            }),
        )?;
        response.headers_mut().insert(
            SET_COOKIE,
            HeaderValue::from_str(&cookie).map_err(|_| invalid("témoin illisible"))?,
        );
        Ok(response)
    })
    .await
}

/// Témoin du navigateur lu dans le cookie du parcours.
fn browser_token(headers: &HeaderMap) -> Option<SecretString> {
    headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == OAUTH_COOKIE)
        .and_then(|(_, value)| SecretString::new(value.to_string()).ok())
}

/// Adresse de la console où revenir : `public_base_url` + chemin relatif du parcours, avec le
/// résultat en paramètre.
fn console_location(public: &str, return_to: &str, pairs: &[(&str, &str)]) -> String {
    let path = if return_to.starts_with('/') && !return_to.starts_with("//") {
        return_to
    } else {
        "/"
    };
    let query: String = pairs
        .iter()
        .map(|(name, value)| {
            format!(
                "{name}={}",
                percent_encoding::utf8_percent_encode(value, percent_encoding::NON_ALPHANUMERIC)
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    let separator = if path.contains('?') { '&' } else { '?' };
    format!("{}{path}{separator}{query}", public.trim_end_matches('/'))
}

/// `GET /connect/oauth/callback?state&code&error&iss` : retour du fournisseur ; redirection
/// `303` vers la console, cookie du témoin effacé.
async fn oauth_callback(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let (Some(host), Some(public)) = (
        context.connect.as_ref(),
        context.config.connect.public_base_url.as_deref(),
    ) else {
        return ServerError::Configuration {
            message: "connect.public_base_url absent : autorisation OAuth désactivée".to_string(),
        }
        .into_response();
    };
    let Some(flow) = host.oauth.as_ref() else {
        return ServerError::Configuration {
            message: "autorisation OAuth désactivée".to_string(),
        }
        .into_response();
    };
    let field = |name: &str| {
        query
            .get(name)
            .map(|value| value.chars().take(2048).collect::<String>())
    };
    let outcome = flow
        .callback(CallbackRequest {
            state: field("state").and_then(|state| SecretString::new(state).ok()),
            code: field("code").and_then(|code| SecretString::new(code).ok()),
            error: field("error").map(|error| error.chars().take(64).collect()),
            issuer: field("iss"),
            browser_token: browser_token(&headers),
        })
        .await;
    let location = match &outcome.result {
        Ok(connection) => console_location(
            public,
            &outcome.return_to,
            &[("connect", "ok"), ("connection", &connection.id.to_sql())],
        ),
        Err(code) => console_location(public, &outcome.return_to, &[("connect_error", code)]),
    };
    let mut response = StatusCode::SEE_OTHER.into_response();
    let headers = response.headers_mut();
    match HeaderValue::from_str(&location) {
        Ok(value) => {
            headers.insert(LOCATION, value);
        }
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    }
    headers.insert(
        SET_COOKIE,
        HeaderValue::from_static(
            "__Host-lyxal_connect_oauth=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Lax",
        ),
    );
    response
}

/// Identifiants saisis : `{ api_key }`, `{ username, password }`, `{ token }`, `{ parts }`
/// (clé composée, champs secrets du corps, jeton de session ou parties jointes au jeton d'une connexion d'application :
/// une valeur par partie déclarée) ou `{ access_key_id, secret_access_key,
/// session_token }` (clé d'accès AWS) selon le moyen `auth_mode`.
fn credentials(
    object: &Map<String, Value>,
    auth_mode: &str,
) -> Result<StaticCredentials, ApiError> {
    let Some(Value::Object(fields)) = object.get("credentials") else {
        return Err(invalid("credentials : objet attendu"));
    };
    if matches!(
        auth_mode,
        "composite_key" | "body_key" | "session" | "oauth2_client_credentials"
    ) {
        return Ok(StaticCredentials::Composite(credential_parts(fields)?));
    }
    if auth_mode == "aws_sigv4" {
        let (Some(access_key_id), Some(secret_access_key)) = (
            text(fields, "access_key_id")?,
            text(fields, "secret_access_key")?,
        ) else {
            return Err(invalid(
                "credentials : access_key_id et secret_access_key attendus",
            ));
        };
        return Ok(StaticCredentials::Aws {
            access_key_id,
            secret_access_key: secret(secret_access_key)?,
            session_token: text(fields, "session_token")?.map(secret).transpose()?,
        });
    }
    if let Some(key) = text(fields, "api_key")? {
        return Ok(StaticCredentials::ApiKey(secret(key)?));
    }
    if let Some(token) = text(fields, "token")? {
        return Ok(StaticCredentials::Bearer(secret(token)?));
    }
    match (text(fields, "username")?, text(fields, "password")?) {
        (Some(username), Some(password)) => Ok(StaticCredentials::Basic {
            username,
            password: secret(password)?,
        }),
        _ => Err(invalid(
            "credentials : api_key, token, ou username et password",
        )),
    }
}

fn visibility(object: &Map<String, Value>) -> Result<Option<Visibility>, ApiError> {
    Ok(match text(object, "visibility")?.as_deref() {
        None => None,
        Some("private") => Some(Visibility::Private),
        Some("organization") => Some(Visibility::Organization),
        Some("roles") => Some(Visibility::Roles),
        Some(_) => return Err(invalid("visibility : private, organization ou roles")),
    })
}

/// Parties saisies (`credentials.parts` : textes par nom), jamais renvoyées ni journalisées.
fn credential_parts(
    fields: &Map<String, Value>,
) -> Result<std::collections::BTreeMap<String, SecretString>, ApiError> {
    let Some(Value::Object(parts)) = fields.get("parts") else {
        return Err(invalid("credentials.parts : objet des parties attendu"));
    };
    let mut values = std::collections::BTreeMap::new();
    for (name, value) in parts {
        let Value::String(value) = value else {
            return Err(invalid("credentials.parts : textes attendus"));
        };
        values.insert(name.clone(), secret(value.clone())?);
    }
    Ok(values)
}

/// Parties facultatives d'un compte de service (en-têtes secrets joints à son jeton).
fn service_account_parts(
    object: &Map<String, Value>,
) -> Result<std::collections::BTreeMap<String, SecretString>, ApiError> {
    match object.get("credentials") {
        Some(Value::Object(fields)) if fields.contains_key("parts") => credential_parts(fields),
        _ => Ok(std::collections::BTreeMap::new()),
    }
}

/// Clé JSON d'un compte de service saisie (`credentials.service_account_key` : le texte du fichier
/// rendu par le fournisseur, ou l'objet JSON lui-même), jamais renvoyée ni journalisée.
fn service_account_key(object: &Map<String, Value>) -> Result<SecretString, ApiError> {
    let Some(Value::Object(fields)) = object.get("credentials") else {
        return Err(invalid("credentials : objet attendu"));
    };
    match fields.get("service_account_key") {
        Some(Value::String(text)) => secret(text.clone()),
        Some(file @ Value::Object(_)) => secret(file.to_string()),
        _ => Err(invalid(
            "credentials.service_account_key : clé JSON du compte de service attendue",
        )),
    }
}

/// `POST /connect/connections` : `{ tenant, connector, major, auth_mode, label, visibility, roles,
/// config, app, oauth, credentials, subject, scopes }` (sans `credentials` pour `auth_mode: none`
/// et pour une connexion d'application `oauth2_client_credentials`, qui nomme son `app` ou, pour
/// le connecteur HTTP générique, décrit son application propre dans `oauth` ; un moyen
/// `oauth2_client_credentials` qui joint des en-têtes secrets à son jeton reçoit ses parties
/// dans `credentials.parts` ; compte de service
/// `oauth2_jwt_bearer` : `credentials.service_account_key`, `credentials.parts` si le moyen joint des
/// en-têtes secrets à son jeton (facultatif), utilisateur incarné `subject` et portées `scopes` ; application GitHub `github_app_installation` : `credentials.app_id` et
/// `credentials.private_key`, installation dans `config` ; clé composée et jeton de session : `credentials.parts` ;
/// AWS : `credentials.access_key_id`, `secret_access_key`, `session_token`) → connexion après
/// l'opération d'essai (201) : `active` si l'essai a réussi, sinon `pending` avec le code de
/// l'échec. Sans exécutant (`connect.runner_key` absent) : `pending`, sans essai.
async fn connection_create(
    State(context): State<AppContext>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, caller, user| async move {
        let object = body(&bytes)?;
        let mut params = ConnectionCreateParams {
            tenant: tenant(&object, &caller)?,
            connector: required(&object, "connector")?,
            major: object.get("major").and_then(Value::as_i64),
            auth_mode: required(&object, "auth_mode")?,
            label: required(&object, "label")?,
            visibility: visibility(&object)?,
            roles: texts(&object, "roles")?,
            config: object
                .get("config")
                .cloned()
                .map(|config| config.into_value()),
            app: text(&object, "app")?,
            service_account: None,
            subject: None,
            scopes: None,
            app_installation: None,
            credential_parts: None,
            language: None,
        };
        activate(&host, &params.connector, params.major).await?;
        // Sans identifiant propre : aucune authentification, ou connexion d'application
        // (`client_credentials` : secret client de l'application, locataire dans ses réglages ;
        // HTTP générique : application propre créée ici depuis `oauth`)
        let created = if params.auth_mode == "oauth2_jwt_bearer" {
            // Compte de service : clé lue en Rust, rangée dans lyxal_secrets, jamais en base
            host.connections
                .create_service_account(
                    &user,
                    ServiceAccountConnectionParams {
                        tenant: params.tenant,
                        connector: params.connector,
                        major: params.major,
                        label: params.label,
                        visibility: params.visibility,
                        roles: params.roles,
                        key_json: service_account_key(&object)?,
                        parts: service_account_parts(&object)?,
                        subject: text(&object, "subject")?,
                        scopes: texts(&object, "scopes")?.unwrap_or_default(),
                        language: None,
                    },
                )
                .await?
        } else if params.auth_mode == "github_app_installation" {
            // Application GitHub : clé lue en Rust, rangée dans lyxal_secrets, jamais en base
            let Some(Value::Object(fields)) = object.get("credentials") else {
                return Err(invalid("credentials : objet attendu"));
            };
            let (Some(app_id), Some(private_key)) =
                (text(fields, "app_id")?, text(fields, "private_key")?)
            else {
                return Err(invalid("credentials : app_id et private_key attendus"));
            };
            host.connections
                .create_app_installation(
                    &user,
                    AppInstallationConnectionParams {
                        tenant: params.tenant,
                        connector: params.connector,
                        major: params.major,
                        label: params.label,
                        visibility: params.visibility,
                        roles: params.roles,
                        config: params.config,
                        app_id,
                        private_key: secret(private_key)?,
                        language: None,
                    },
                )
                .await?
        } else if matches!(
            params.auth_mode.as_str(),
            "none" | "oauth2_client_credentials"
        ) {
            let app = if params.auth_mode == "oauth2_client_credentials" {
                dedicated_app(
                    &host,
                    &user,
                    &object,
                    &params.tenant,
                    &params.connector,
                    &params.label,
                )
                .await?
            } else {
                None
            };
            if app.is_some() {
                params.app = app.clone();
            }
            // Parties jointes au jeton d'une connexion d'application (décision L49) : saisies
            // dans `credentials.parts`, rangées dans lyxal_secrets, jamais en base ; un moyen
            // qui n'en déclare pas les refuse (`fn::connect_connection_create`)
            let joined = params.auth_mode == "oauth2_client_credentials"
                && object.contains_key("credentials");
            let created = if joined {
                match credentials(&object, &params.auth_mode) {
                    Ok(given) => host
                        .connections
                        .create_with_credentials(&user, params, given)
                        .await
                        .map_err(ApiError::from),
                    Err(error) => Err(error),
                }
            } else {
                user.connection_create(params)
                    .await
                    .map_err(|error| ApiError::from(ConnectError::from(error)))
            };
            match created {
                Ok(created) => created,
                Err(error) => return Err(discard_app(&host, app.as_ref(), error).await),
            }
        } else {
            let given = credentials(&object, &params.auth_mode)?;
            host.connections
                .create_with_credentials(&user, params, given)
                .await?
        };
        let tested = match &host.client {
            Some(client) => {
                client
                    .test(&user, &created.id.to_sql(), None)
                    .await?
                    .connection
            }
            None => created,
        };
        ok(StatusCode::CREATED, connection_json(tested))
    })
    .await
}

/// `POST /connect/connections/{id}/test` : opération d'essai de la connexion (et « qui
/// suis-je ») → `{ ok, code, connection }`.
async fn connection_test(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let client = host.client.as_ref().ok_or_else(|| {
            ApiError::Server(ServerError::Configuration {
                message: "connect.runner_key absent : exécution des opérations désactivée"
                    .to_string(),
            })
        })?;
        let tested = client.test(&user, &record(&id), None).await?;
        ok(
            StatusCode::OK,
            json!({
                "ok": tested.ok,
                "code": tested.code,
                "connection": connection_json(tested.connection),
            }),
        )
    })
    .await
}

/// `POST /connect/definitions` : paquet de connecteur `{ files: { <chemin>: <texte> } }`
/// (`connector.json`, `services/*.json`, `functions/*.surql`) → `{ connector, version, major,
/// fingerprint, action, previous_version }` (201 si la version a été installée).
async fn definition_publish(
    State(context): State<AppContext>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let object = body(&bytes)?;
        let Some(Value::Object(listed)) = object.get("files") else {
            return Err(invalid("paquet de connecteur : files attendu"));
        };
        let mut files = std::collections::BTreeMap::new();
        for (path, text) in listed {
            let text = text
                .as_str()
                .ok_or_else(|| invalid("paquet de connecteur : textes attendus"))?;
            files.insert(path.clone(), text.to_string());
        }
        if files.is_empty() {
            return Err(invalid("paquet de connecteur absent"));
        }
        let outcome = host.installer.publish(&user, files).await?;
        let status = match outcome.action {
            InstallAction::Install => StatusCode::CREATED,
            InstallAction::Unchanged | InstallAction::KeepNewer => StatusCode::OK,
        };
        ok(
            status,
            json!({
                "connector": outcome.connector,
                "version": outcome.version,
                "major": outcome.major,
                "fingerprint": outcome.fingerprint,
                "action": match outcome.action {
                    InstallAction::Install => "install",
                    InstallAction::Unchanged => "unchanged",
                    InstallAction::KeepNewer => "keep_newer",
                },
                "previous_version": outcome.previous_version,
            }),
        )
    })
    .await
}

/// `POST /connect/connections/{id}/revoke`.
async fn connection_revoke(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let revoked = host.connections.revoke(&user, &record(&id)).await?;
        ok(StatusCode::OK, connection_json(revoked))
    })
    .await
}

/// `DELETE /connect/connections/{id}`.
async fn connection_delete(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let deleted = host.connections.delete(&user, &record(&id)).await?;
        ok(StatusCode::OK, connection_json(deleted))
    })
    .await
}

/// `PUT /connect/apps/{id}/signing-key` : `{ private_key }` (PEM PKCS#8 ou PKCS#1) → clé de
/// signature des requêtes de l'application importée et rangée dans `lyxal_secrets` ; rend
/// l'application (`signing_key_configured` vrai), jamais la clé. Clé illisible :
/// `CONNECT_SIGNING_KEY_INVALID`.
async fn app_signing_key(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let object = body(&bytes)?;
        let private_key = secret(required(&object, "private_key")?)?;
        let view = host
            .connections
            .store_app_signing_key(&user, &record_of("connect_app", &id), &private_key)
            .await?;
        ok(StatusCode::OK, view.into_value().into_json_value())
    })
    .await
}

/// `DELETE /connect/apps/{id}` : application supprimée au nom de l'appelant ; sa clé de
/// signature des requêtes puis son secret client sont détruits d'abord dans `lyxal_secrets`
/// (`CONNECT_APP_IN_USE` tant qu'une connexion non supprimée s'en sert ;
/// `CONNECT_SECRET_UNAVAILABLE` si le coffre-fort refuse : l'application reste, la suppression
/// se rejoue) → `{ app }`. Aucun chemin de secret n'est rendu.
async fn app_delete(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let deleted = host
            .connections
            .delete_app(&user, &record_of("connect_app", &id))
            .await?;
        ok(StatusCode::OK, deleted.into_value().into_json_value())
    })
    .await
}

/// Identifiant de connexion : `connect_connection:<clé>` ou la clé seule.
fn record(id: &str) -> String {
    record_of("connect_connection", id)
}

/// Identifiant `table:<clé>`, ou la clé seule.
fn record_of(table: &str, id: &str) -> String {
    if id.contains(':') {
        id.to_string()
    } else {
        format!("{table}:{id}")
    }
}

/// Abonné d'un point d'arrivée : `{ module, ref }`.
fn subscriber(object: &Map<String, Value>) -> Result<Option<Subscriber>, ApiError> {
    match object.get("subscriber") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(fields)) => Ok(Some(Subscriber {
            module: required(fields, "module")?,
            reference: text(fields, "ref")?,
        })),
        Some(_) => Err(invalid("subscriber : objet { module, ref } attendu")),
    }
}

/// `POST /connect/endpoints` : `{ tenant, connection | app | connector, trigger, config,
/// subscriber, signing_secret }` → point d'arrivée créé (201) avec son adresse
/// (`url`) et, pour un point manuel dont le secret est tiré par Lyxal, ce secret
/// (`signing_secret`), rendus **une seule fois** ; abonnement créé chez le fournisseur s'il y a
/// lieu. Organisation : celle du corps, sinon celle de la session (sauf webhook d'une
/// application de l'installation : aucune).
async fn endpoint_create(
    State(context): State<AppContext>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, caller, user| async move {
        if !host.webhooks.addressable() {
            return Err(ApiError::Server(ServerError::Configuration {
                message: "connect.public_base_url absent : aucun point d'arrivée de webhook"
                    .to_string(),
            }));
        }
        let object = body(&bytes)?;
        let app = text(&object, "app")?;
        if let Some(connector) = text(&object, "connector")? {
            activate(&host, &connector, None).await?;
        }
        let tenant = match (text(&object, "tenant")?, &app) {
            (Some(tenant), _) => Some(tenant),
            (None, Some(_)) => None,
            (None, None) => Some(tenant(&object, &caller)?),
        };
        let created = host
            .webhooks
            .create(
                &user,
                WebhookRequest {
                    tenant,
                    connection: text(&object, "connection")?.map(|id| record(&id)),
                    app: app.map(|id| record_of("connect_app", &id)),
                    connector: text(&object, "connector")?,
                    trigger: required(&object, "trigger")?,
                    config: object.get("config").cloned(),
                    subscriber: subscriber(&object)?,
                    signing_secret: text(&object, "signing_secret")?.map(secret).transpose()?,
                    language: None,
                },
            )
            .await?;
        let mut response = json!({
            "webhook": created.webhook.into_value().into_json_value(),
            "url": created.url.expose_secret(),
        });
        if let Some(signing_secret) = &created.signing_secret {
            response["signing_secret"] = json!(signing_secret.expose_secret());
        }
        if let Some(verify_token) = &created.verify_token {
            response["verify_token"] = json!(verify_token.expose_secret());
        }
        ok(StatusCode::CREATED, response)
    })
    .await
}

/// `DELETE /connect/endpoints/{id}` : point d'arrivée retiré (son adresse répond `404`),
/// abonnement supprimé au mieux chez le fournisseur, secret de signature détruit aussitôt.
async fn endpoint_delete(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let deleted = host
            .webhooks
            .delete(&user, &record_of("connect_webhook", &id))
            .await?;
        ok(StatusCode::OK, deleted.into_value().into_json_value())
    })
    .await
}

/// `GET /connect/endpoints/{id}/url` : adresse du point d'arrivée réaffichée au nom de
/// l'appelant (`connect.webhook.manage`, réaffichage compté et journalisé) → `{ webhook, url,
/// verify_token?, verification_token? }`.
async fn endpoint_url(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let revealed = host
            .webhooks
            .reveal_url(&user, &record_of("connect_webhook", &id))
            .await?;
        let mut response = json!({
            "webhook": revealed.webhook,
            "url": revealed.url.expose_secret(),
        });
        if let Some(token) = &revealed.verify_token {
            response["verify_token"] = json!(token.expose_secret());
        }
        if let Some(token) = &revealed.verification_token {
            response["verification_token"] = json!(token.expose_secret());
        }
        ok(StatusCode::OK, response)
    })
    .await
}

/// `POST /connect/endpoints/{id}/rotate` : `{ overlap_seconds, signing_secret }` → rotation
/// sans coupure du secret de signature : `{ webhook, signing_secret? }` (nouveau secret tiré par
/// Lyxal d'un point manuel, rendu une seule fois) ; l'ancien secret reste accepté jusqu'à
/// `webhook.previous_valid_until`.
async fn endpoint_rotate(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let object = if bytes.is_empty() {
            Map::new()
        } else {
            body(&bytes)?
        };
        let overlap_seconds = match object.get("overlap_seconds") {
            None | Some(Value::Null) => None,
            Some(value) => Some(
                value
                    .as_i64()
                    .ok_or_else(|| invalid("overlap_seconds : entier attendu"))?,
            ),
        };
        let rotated = host
            .webhooks
            .rotate(
                &user,
                WebhookRotateRequest {
                    webhook: record_of("connect_webhook", &id),
                    overlap_seconds,
                    signing_secret: text(&object, "signing_secret")?.map(secret).transpose()?,
                    language: None,
                },
            )
            .await?;
        let mut response = json!({ "webhook": rotated.webhook.into_value().into_json_value() });
        if let Some(signing_secret) = &rotated.signing_secret {
            response["signing_secret"] = json!(signing_secret.expose_secret());
        }
        ok(StatusCode::OK, response)
    })
    .await
}

/// `POST /connect/triggers` : `{ tenant, connection, trigger, config, interval_seconds,
/// subscriber }` → abonnement d'interrogation créé (201), première passe lancée tout de suite.
/// Organisation : celle du corps, sinon celle de la session.
async fn trigger_subscribe(
    State(context): State<AppContext>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, caller, user| async move {
        let object = body(&bytes)?;
        let interval_seconds = match object.get("interval_seconds") {
            None | Some(Value::Null) => None,
            Some(value) => Some(
                value
                    .as_i64()
                    .ok_or_else(|| invalid("interval_seconds : entier attendu"))?,
            ),
        };
        let created = host
            .triggers
            .subscribe(
                &user,
                TriggerSubscribeParams {
                    tenant: tenant(&object, &caller)?,
                    connection: record(&required(&object, "connection")?),
                    trigger: required(&object, "trigger")?,
                    config: object.get("config").cloned().map(SurrealValue::into_value),
                    interval_seconds,
                    subscriber: subscriber(&object)?,
                    language: None,
                },
            )
            .await?;
        ok(StatusCode::CREATED, created.into_value().into_json_value())
    })
    .await
}

/// `GET /connect/triggers?tenant&connection&limit&start` : abonnements d'interrogation de
/// l'organisation (celle de la session sans `tenant`) → `{ items, total }`.
async fn trigger_list(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    handle(context, headers, |host, caller, user| async move {
        let mut object = Map::new();
        if let Some(tenant) = query.get("tenant") {
            object.insert("tenant".into(), Value::String(tenant.clone()));
        }
        let number = |name: &str| -> Result<Option<i64>, ApiError> {
            query
                .get(name)
                .map(|value| {
                    value
                        .parse::<i64>()
                        .map_err(|_| invalid("limit, start : entiers attendus"))
                })
                .transpose()
        };
        let listed = host
            .triggers
            .list(
                &user,
                TriggerListParams {
                    tenant: tenant(&object, &caller)?,
                    connection: query.get("connection").map(|id| record(id)),
                    limit: number("limit")?,
                    start: number("start")?,
                    language: None,
                },
            )
            .await?;
        ok(StatusCode::OK, listed.into_value().into_json_value())
    })
    .await
}

/// `PATCH /connect/triggers/{id}` : `{ interval_seconds }` → abonnement d'interrogation à
/// l'intervalle modifié (prochaine passe recalculée depuis la dernière passe réussie).
async fn trigger_update(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let object = body(&bytes)?;
        let interval_seconds = object
            .get("interval_seconds")
            .and_then(Value::as_i64)
            .ok_or_else(|| invalid("interval_seconds : entier attendu"))?;
        let updated = host
            .triggers
            .update(
                &user,
                &record_of("connect_poll_state", &id),
                interval_seconds,
            )
            .await?;
        ok(StatusCode::OK, updated.into_value().into_json_value())
    })
    .await
}

/// `DELETE /connect/triggers/{id}` : désabonnement (les éléments déjà rangés restent dans la
/// boîte d'arrivée jusqu'à leur purge).
async fn trigger_unsubscribe(
    State(context): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let deleted = host
            .triggers
            .unsubscribe(&user, &record_of("connect_poll_state", &id))
            .await?;
        ok(StatusCode::OK, deleted.into_value().into_json_value())
    })
    .await
}

/// Réponse de la réception : statut, et défi d'une poignée de main seulement.
fn webhook_reply(reply: Reply) -> Response {
    let status = StatusCode::from_u16(reply.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut response = (status, reply.body).into_response();
    if let Some(content_type) = reply.content_type {
        response
            .headers_mut()
            .insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    }
    for (name, value) in reply.headers {
        // Valeur d'un en-tête de poignée de main (défi borné, sans caractère de contrôle)
        if let Ok(value) = HeaderValue::from_str(&value) {
            response
                .headers_mut()
                .insert(HeaderName::from_static(name), value);
        }
    }
    response
}

/// `POST`, `GET` et `HEAD /connect/webhooks/{clé}` (sans session) : webhook reçu d'un service. Débit
/// par adresse IP et par point d'arrivée, `404` identique pour une adresse inconnue, retirée ou
/// expirée, corps borné à la taille réglée (`413`) avant d'être lu en entier, poignée de main
/// (`GET` et `HEAD` : poignée de main déclarée seulement), signature vérifiée (`401` sans détail), message
/// rangé une fois (`200`, doublon compris) ; aucun traitement métier pendant la requête. Le
/// journal ne porte que le réseau masqué de l'expéditeur.
#[allow(clippy::too_many_arguments)]
async fn webhook_receive(
    State(context): State<AppContext>,
    method: Method,
    Path(key): Path<String>,
    address: Option<ConnectInfo<SocketAddr>>,
    Query(query): Query<Vec<(String, String)>>,
    RawQuery(raw_query): RawQuery,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let Some(host) = context.connect.as_ref() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let forwarded_for = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok());
    let ip = address.map(|ConnectInfo(address)| {
        lyxal_host::net::client_ip(
            address.ip(),
            forwarded_for,
            &context.config.server.trusted_proxies,
        )
    });
    let ip_key = ip.map(|ip| ip.to_string()).unwrap_or_default();
    let network = ip.map(lyxal_host::net::log_network).unwrap_or_default();
    let length = headers
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    let reply = match host.receiver.open(&key, &ip_key, length).await {
        Err(reply) => reply,
        Ok(opened) => match axum::body::to_bytes(body, opened.max_bytes).await {
            Err(_) => host.receiver.too_large(),
            Ok(bytes) => {
                // Adresse publique telle que l'expéditeur l'a appelée (contenu signé de Twilio,
                // HubSpot, Trello)
                let url = context
                    .config
                    .connect
                    .public_base_url
                    .as_deref()
                    .map(|base| {
                        let mut url = format!("{}{WEBHOOK_PATH}{key}", base.trim_end_matches('/'));
                        if let Some(raw) = raw_query.as_deref().filter(|raw| !raw.is_empty()) {
                            url.push('?');
                            url.push_str(raw);
                        }
                        url
                    });
                let incoming = Incoming {
                    method: method.as_str().to_string(),
                    url,
                    headers: headers
                        .iter()
                        .filter_map(|(name, value)| {
                            value
                                .to_str()
                                .ok()
                                .map(|value| (name.as_str().to_string(), value.to_string()))
                        })
                        .collect(),
                    query,
                    body: bytes.to_vec(),
                };
                host.receiver.handle(&opened, &incoming).await
            }
        },
    };
    if reply.status >= 400 {
        tracing::info!(status = reply.status, network = %network, "webhook reçu refusé");
    }
    webhook_reply(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_console_location_keeps_a_relative_path() {
        assert_eq!(
            console_location(
                "https://console.lyxal.fr/",
                "/connexions",
                &[("connect", "ok")]
            ),
            "https://console.lyxal.fr/connexions?connect=ok"
        );
        assert_eq!(
            console_location(
                "https://console.lyxal.fr",
                "//ailleurs.fr",
                &[("connect_error", "CONNECT_OAUTH_DENIED")]
            ),
            "https://console.lyxal.fr/?connect_error=CONNECT%5FOAUTH%5FDENIED"
        );
        assert_eq!(
            console_location("https://console.lyxal.fr", "/a?b=1", &[("connect", "ok")]),
            "https://console.lyxal.fr/a?b=1&connect=ok"
        );
    }
}
