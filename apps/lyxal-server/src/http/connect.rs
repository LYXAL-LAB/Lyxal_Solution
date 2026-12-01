//! Routes des connecteurs `/connect/*` (`lyxal_connect`, plan §11) :
//!
//! * `POST /oauth/start` (session) : début d'un parcours d'autorisation ; rend l'adresse du
//!   fournisseur et pose le témoin du navigateur dans un cookie `__Host-` (`HttpOnly`, `Secure`,
//!   `SameSite=Lax`, 10 minutes) ;
//! * `GET /oauth/callback` (sans session : le témoin du cookie fait foi) : retour du fournisseur,
//!   échange du code, jetons rangés dans `lyxal_secrets` ; redirection `303` vers la console
//!   (`connect.public_base_url` + adresse de retour du parcours) avec `connect=ok` et la
//!   connexion, ou `connect_error=<CODE>` ; jamais de jeton ;
//! * `POST /connections` (session) : connexion par clé, Basic ou Bearer (valeur saisie dans le
//!   corps, rangée dans `lyxal_secrets`) ou sans authentification, puis opération d'essai : la
//!   connexion est rendue `active` si l'essai réussit (compte extérieur lu par « qui suis-je »),
//!   sinon `pending` avec le code de l'échec (`last_test_ok`, `last_error_code`) ;
//! * `POST /connections/{id}/test` (session) : opération d'essai (et « qui suis-je ») ; résultat
//!   `{ ok, code, connection }` sans détail sensible ; active une connexion par clé en attente ;
//! * `POST /connections/{id}/revoke` et `DELETE /connections/{id}` (session) : révocation au
//!   mieux chez le fournisseur ; suppression et destruction du secret ;
//! * `POST /definitions` (session : `connect.definition.publish` et assurance la plus haute et
//!   récente) : publication à chaud d'un fichier de connecteur (texte dans le corps, 256 Kio au
//!   plus) ; rend la version, l'empreinte et l'action, ou la règle refusée et sa ligne.
//!
//! Les droits sont ceux des fonctions `fn::connect_*` appelées au nom de l'appelant ; le reste
//! (listes, réglages, partage, catalogue) passe par les fonctions SurrealQL, que la console
//! appelle directement (charte §15.2). Réponses `Cache-Control: no-store`, au contrat
//! `{ ok, data, error }`, sans détail interne.

use super::auth::{self, ok, ApiError, ApiResult};
use crate::context::AppContext;
use crate::error::ServerError;
use crate::modules::connect::ConnectHost;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::header::{LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::Router;
use lyxal_connect::models::{ConnectionCreateParams, ConnectionView, InstallAction, Visibility};
use lyxal_connect::{CallbackRequest, ConnectError, ConnectStore, StartRequest, StaticCredentials};
use lyxal_crypto::SecretString;
use lyxal_surreal::{SurrealValue, ToSql};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// Cookie du témoin du navigateur d'un parcours d'autorisation (préfixe `__Host-` : `Secure`,
/// `Path=/`, sans domaine).
pub const OAUTH_COOKIE: &str = "__Host-lyxal_connect_oauth";
/// Durée de vie du témoin (celle du parcours).
const OAUTH_COOKIE_SECONDS: u32 = 600;
/// Taille maximale d'un fichier de connecteur publié (celle du contrôle, plan §7.5).
const DEFINITION_BODY_LIMIT: usize = 256 * 1024;

/// Routes `/connect/*`.
pub fn routes() -> Router<AppContext> {
    Router::new()
        .route("/oauth/start", post(oauth_start))
        .route("/oauth/callback", get(oauth_callback))
        .route("/connections", post(connection_create))
        .route("/connections/:id", delete(connection_delete))
        .route("/connections/:id/revoke", post(connection_revoke))
        .route("/connections/:id/test", post(connection_test))
        .route(
            "/definitions",
            post(definition_publish).layer(DefaultBodyLimit::max(DEFINITION_BODY_LIMIT)),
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
/// connection }` → `{ authorize_url, session, expires_at }` et le cookie du témoin.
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
        let started = flow
            .start(
                &user,
                StartRequest {
                    tenant: tenant(&object, &caller)?,
                    connector: required(&object, "connector")?,
                    major: object.get("major").and_then(Value::as_i64),
                    scopes: texts(&object, "scopes")?.unwrap_or_default(),
                    return_to: text(&object, "return_to")?,
                    label: text(&object, "label")?,
                    connection: text(&object, "connection")?,
                    language: None,
                },
            )
            .await?;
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

/// Identifiants saisis : `{ api_key }`, `{ username, password }` ou `{ token }`.
fn credentials(object: &Map<String, Value>) -> Result<StaticCredentials, ApiError> {
    let Some(Value::Object(fields)) = object.get("credentials") else {
        return Err(invalid("credentials : objet attendu"));
    };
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

/// `POST /connect/connections` : `{ tenant, connector, major, auth_mode, label, visibility, roles,
/// config, credentials }` (sans `credentials` pour `auth_mode: none`) → connexion après
/// l'opération d'essai (201) : `active` si l'essai a réussi, sinon `pending` avec le code de
/// l'échec. Sans exécutant (`connect.runner_key` absent) : `pending`, sans essai.
async fn connection_create(
    State(context): State<AppContext>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, caller, user| async move {
        let object = body(&bytes)?;
        let params = ConnectionCreateParams {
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
            language: None,
        };
        let created = if params.auth_mode == "none" {
            user.connection_create(params)
                .await
                .map_err(ConnectError::from)?
        } else {
            host.connections
                .create_with_credentials(&user, params, credentials(&object)?)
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

/// `POST /connect/definitions` : texte d'un fichier de connecteur (UTF-8, 256 Kio au plus) →
/// `{ connector, version, major, fingerprint, action, previous_version }` (201 si la version a
/// été installée).
async fn definition_publish(
    State(context): State<AppContext>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    handle(context, headers, |host, _, user| async move {
        let source = std::str::from_utf8(&bytes)
            .map_err(|_| invalid("fichier de connecteur : texte UTF-8 attendu"))?;
        if source.trim().is_empty() {
            return Err(invalid("fichier de connecteur absent"));
        }
        let outcome = host.installer.publish(&user, source).await?;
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

/// Identifiant de connexion : `connect_connection:<clé>` ou la clé seule.
fn record(id: &str) -> String {
    if id.contains(':') {
        id.to_string()
    } else {
        format!("connect_connection:{id}")
    }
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
