//! OAuth 2.0 sans état (§5.5 du plan) : l'appelant remet et garde `state`, vérificateur PKCE et
//! jetons ; ce module fabrique les requêtes et lit les réponses.
//!
//! * `client_credentials` (RFC 6749 §4.4) : [`client_credentials`], avec les champs de
//!   formulaire non secrets qu'un fournisseur exige en plus ([`token_param_name`],
//!   [`TOKEN_PARAMS_MAX`] : Fintecture attend `app_id`, égal à l'identifiant du client) ;
//! * assertion JWT d'un compte de service (RFC 7523), signée RS256 par `lyxal_crypto` :
//!   [`jwt_bearer_assertion`] puis [`jwt_bearer`] ;
//! * code d'autorisation avec PKCE S256 (RFC 7636) : [`Pkce`], [`random_state`],
//!   [`authorization_url`], [`exchange_code`] ;
//! * renouvellement ([`refresh_token`]) et révocation (RFC 7009, [`revoke`]) ;
//! * jetons d'accès gardés en mémoire jusqu'à leur échéance ([`TokenCache`], horloge de
//!   l'appelant).
//!
//! Les points de jeton et de révocation sont des [`Destination`] comme toute requête : adresse
//! fixe du code ([`Destination::Fixed`]), déclarée par la définition d'un connecteur
//! ([`Destination::Declared`]) ou saisie par une personne ([`Destination::UserChosen`] : contrôle
//! SSRF complet, résolution vérifiée et épinglée, réseaux internes refusés) ; un seul chemin
//! (`token_request`), aucune redirection suivie. L'adresse d'autorisation n'est pas appelée ici
//! (le navigateur y est envoyé) : [`authorization_url`] la complète, quel que soit le régime. Un
//! refus du serveur rend son code d'erreur OAuth (`invalid_grant`…) réduit aux lettres minuscules
//! et `_`, jamais sa description.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_crypto::{sha256, RsaSigningKey, SecretString};
use rand_core::{OsRng, RngCore};
use reqwest::header::{HeaderName, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use reqwest::{Method, Url};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Mutex, PoisonError};
use zeroize::Zeroizing;

use super::{basic_header, jws_compact, sensitive_header};
use crate::client::{Body, BodyRead, OutboundClient, OutboundRequest};
use crate::destination::Destination;
use crate::error::{ErrorClass, OutboundError};

/// Type de subvention d'une assertion JWT (RFC 7523 §2.1).
pub const JWT_BEARER_GRANT: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";

/// Authentification du client au point de jeton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientAuth {
    /// `client_secret_basic` : en-tête `Basic` (identifiant et secret encodés, RFC 6749 §2.3.1).
    Basic,
    /// `client_secret_post` : identifiant et secret dans le formulaire.
    Post,
}

/// Client OAuth (application inscrite chez le fournisseur).
#[derive(Clone, Copy)]
pub struct OAuthClient<'a> {
    /// Identifiant du client.
    pub client_id: &'a str,
    /// Secret du client (absent : client public, PKCE seul).
    pub client_secret: Option<&'a SecretString>,
    /// Façon d'envoyer le secret.
    pub auth: ClientAuth,
    /// En-têtes secrets que le fournisseur exige en plus sur chaque demande faite au nom du client
    /// (échange, renouvellement, révocation), marqués sensibles ; aucun d'ordinaire. Jamais
    /// `authorization`, `accept` ni `content-type` (refusés avant l'envoi).
    pub headers: &'a [(HeaderName, SecretString)],
}

impl fmt::Debug for OAuthClient<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OAuthClient")
            .field("client_id", &self.client_id)
            .field("client_secret", &self.client_secret.map(|_| "[REDACTED]"))
            .field("auth", &self.auth)
            .field(
                "headers",
                &self
                    .headers
                    .iter()
                    .map(|(name, _)| name)
                    .collect::<Vec<_>>(),
            )
            .finish()
    }
}

/// Jetons rendus par le point de jeton.
pub struct TokenResponse {
    /// Jeton d'accès.
    pub access_token: SecretString,
    /// Jeton de renouvellement.
    pub refresh_token: Option<SecretString>,
    /// Type (`Bearer`).
    pub token_type: Option<String>,
    /// Durée de vie en secondes.
    pub expires_in: Option<i64>,
    /// Portées accordées (séparées par des espaces).
    pub scope: Option<String>,
    /// Autres champs de la réponse (compte extérieur : `team`, `account`…), sans les jetons
    /// (`access_token`, `refresh_token`, `id_token` retirés) ; objet vide si la réponse n'en a
    /// pas. Lus par l'appelant aux pointeurs JSON que déclare la définition d'un connecteur.
    pub extra: Value,
}

impl fmt::Debug for TokenResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenResponse")
            .field("access_token", &"[REDACTED]")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("token_type", &self.token_type)
            .field("expires_in", &self.expires_in)
            .field("scope", &self.scope)
            .field(
                "extra",
                &self
                    .extra
                    .as_object()
                    .map(|object| object.keys().cloned().collect::<Vec<_>>()),
            )
            .finish()
    }
}

/// Échec d'une demande de jeton.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TokenError {
    /// Transport (réseau, destination, délai…).
    #[error("{0}")]
    Transport(OutboundError),
    /// Refus du serveur.
    #[error("jeton refusé (HTTP {status})")]
    Refused {
        /// Statut HTTP.
        status: u16,
        /// Classe du statut.
        class: ErrorClass,
        /// Code d'erreur OAuth (`invalid_grant`, `invalid_client`…), réduit.
        error: Option<String>,
    },
    /// Réponse acceptée mais illisible (jeton d'accès absent).
    #[error("{0}")]
    InvalidResponse(&'static str),
}

impl From<OutboundError> for TokenError {
    fn from(error: OutboundError) -> Self {
        Self::Transport(error)
    }
}

/// Codes d'erreur d'un point de jeton qui disent que l'autorisation est à refaire :
/// `invalid_grant` (RFC 6749 §5.2) et ses équivalents documentés, `bad_refresh_token` (GitHub),
/// `invalid_refresh_token` et `token_revoked` (Slack), `invalid_code` (Zoho, jeton de
/// renouvellement compris).
pub const INVALID_GRANTS: &[&str] = &[
    "invalid_grant",
    "bad_refresh_token",
    "invalid_refresh_token",
    "token_revoked",
    "invalid_code",
];

impl TokenError {
    /// Autorisation à refaire : jeton de renouvellement ou code refusé ([`INVALID_GRANTS`]).
    pub fn is_invalid_grant(&self) -> bool {
        matches!(self, Self::Refused { error: Some(error), .. } if INVALID_GRANTS.contains(&error.as_str()))
    }
}

/// Code d'erreur OAuth d'une réponse refusée, réduit aux lettres minuscules et `_`.
fn oauth_error(body: Option<&[u8]>) -> Option<String> {
    let value: Value = serde_json::from_slice(body?).ok()?;
    let code: String = value
        .get("error")?
        .as_str()?
        .chars()
        .filter(|c| c.is_ascii_lowercase() || *c == '_')
        .take(48)
        .collect();
    (!code.is_empty()).then_some(code)
}

/// Demande au point de jeton ou de révocation (`destination`, régime quelconque) : formulaire,
/// authentification du client, réponse lue.
async fn token_request(
    http: &OutboundClient,
    operation: &'static str,
    destination: Destination<'_>,
    client: Option<&OAuthClient<'_>>,
    mut form: Vec<(&str, &str)>,
) -> Result<Option<Vec<u8>>, TokenError> {
    let mut request = OutboundRequest::new(operation, Method::POST, destination)
        .header(ACCEPT, HeaderValue::from_static("application/json"))
        .read(BodyRead::Lenient);
    if let Some(client) = client {
        for (name, value) in client.headers {
            if [ACCEPT, AUTHORIZATION, CONTENT_TYPE].contains(name) {
                return Err(
                    OutboundError::invalid("en-tête réservé d'une demande de jeton").into(),
                );
            }
            request = request.header(name.clone(), sensitive_header(value.expose_secret())?);
        }
        match (client.auth, client.client_secret) {
            (ClientAuth::Basic, Some(secret)) => {
                let encode = |text: &str| {
                    Zeroizing::new(
                        form_urlencoded::byte_serialize(text.as_bytes()).collect::<String>(),
                    )
                };
                let id = encode(client.client_id);
                let secret = encode(secret.expose_secret());
                request = request.header(AUTHORIZATION, basic_header(&id, &secret)?);
            }
            (ClientAuth::Post, Some(secret)) => {
                form.push(("client_id", client.client_id));
                form.push(("client_secret", secret.expose_secret()));
            }
            (_, None) => form.push(("client_id", client.client_id)),
        }
    }
    let response = http.send(request.body(Body::form(&form))).await?;
    if !response.is_success() {
        return Err(TokenError::Refused {
            status: response.status,
            class: response
                .class
                .unwrap_or_else(|| ErrorClass::of_status(response.status)),
            error: oauth_error(response.body.as_deref()),
        });
    }
    Ok(response.body)
}

/// Jetons lus d'une réponse acceptée. Certains services (GitHub, Slack, Zoho) rendent un refus
/// dans un `200` : sans jeton d'accès, un code `error` y est lu comme un refus.
fn token_response(body: Option<Vec<u8>>) -> Result<TokenResponse, TokenError> {
    let body = Zeroizing::new(body.unwrap_or_default());
    let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let text = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    };
    let secret = |text: &str| {
        SecretString::new(text.to_string())
            .map_err(|_| TokenError::InvalidResponse("jeton trop long"))
    };
    let access_token =
        secret(
            text("access_token").ok_or_else(|| match oauth_error(Some(body.as_slice())) {
                Some(error) => TokenError::Refused {
                    status: 200,
                    class: ErrorClass::Auth,
                    error: Some(error),
                },
                None => TokenError::InvalidResponse("jeton d'accès absent"),
            })?,
        )?;
    let refresh_token = text("refresh_token").map(secret).transpose()?;
    let extra = match &value {
        Value::Object(object) => Value::Object(
            object
                .iter()
                .filter(|(name, _)| {
                    !matches!(name.as_str(), "access_token" | "refresh_token" | "id_token")
                })
                .map(|(name, field)| (name.clone(), field.clone()))
                .collect(),
        ),
        _ => Value::Object(serde_json::Map::new()),
    };
    Ok(TokenResponse {
        access_token,
        refresh_token,
        token_type: text("token_type").map(str::to_string),
        expires_in: value.get("expires_in").and_then(Value::as_i64),
        scope: text("scope").map(str::to_string),
        extra,
    })
}

/// Nombre de champs de formulaire qu'une demande de jeton porte au plus en sus des
/// siens.
pub const TOKEN_PARAMS_MAX: usize = 4;

/// Champs du formulaire d'une demande de jeton posés par ce module ou réservés par OAuth 2.0 :
/// jamais redéfinis par un champ supplémentaire.
const RESERVED_TOKEN_PARAMS: &[&str] = &[
    "grant_type",
    "scope",
    "client_id",
    "client_secret",
    "assertion",
    "client_assertion",
    "client_assertion_type",
    "code",
    "code_verifier",
    "redirect_uri",
    "refresh_token",
    "token",
    "token_type_hint",
];

/// Vrai si `name` peut nommer un champ supplémentaire d'une demande de jeton :
/// 1 à 64 minuscules ASCII, chiffres ou `_`, commençant par une lettre, hors des champs que la
/// demande pose elle-même ou qu'OAuth 2.0 réserve (`grant_type`, `scope`, `client_id`,
/// `client_secret`, `assertion`…).
pub fn token_param_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && !RESERVED_TOKEN_PARAMS.contains(&name)
}

/// Vrai si `value` est une adresse HTTPS fixe permise comme **valeur** d'un champ supplémentaire
/// (`audience` : `https://api.exemple.test`) : 256 caractères au plus, hôte DNS en minuscules (ni
/// adresse IP, ni port, ni identifiant), segments de caractères non réservés, ni paramètre ni
/// fragment. Ce n'est qu'un texte du formulaire, jamais une destination.
pub fn token_param_url(value: &str) -> bool {
    let Some(rest) = value
        .strip_prefix("https://")
        .filter(|_| value.len() <= 256)
    else {
        return false;
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let label = |label: &str| {
        (1..=63).contains(&label.len())
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let named = host.contains('.')
        && host.split('.').all(label)
        && host
            .rsplit('.')
            .next()
            .is_some_and(|last| last.starts_with(|c: char| c.is_ascii_lowercase()));
    let path = path.strip_suffix('/').unwrap_or(path);
    let segment = |segment: &str| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'))
    };
    named && (path.is_empty() || path.split('/').all(segment))
}

/// Contrôle des champs supplémentaires d'une demande de jeton, avant tout envoi : noms, et
/// valeurs sans caractère de contrôle, une adresse étant fixe et en HTTPS ([`token_param_url`]).
fn extra_params(extra: &[(&str, &str)]) -> Result<(), TokenError> {
    let distinct = extra
        .iter()
        .enumerate()
        .all(|(index, (name, _))| extra[..index].iter().all(|(other, _)| other != name));
    if extra.len() > TOKEN_PARAMS_MAX
        || !distinct
        || !extra.iter().all(|(name, _)| token_param_name(name))
        || !extra.iter().all(|(_, value)| {
            !value.chars().any(char::is_control)
                && (!value.contains("://") || token_param_url(value))
        })
    {
        return Err(
            OutboundError::invalid("champ supplémentaire de la demande de jeton refusé").into(),
        );
    }
    Ok(())
}

/// Jeton d'une application (`grant_type=client_credentials`). `extra` : champs de formulaire
/// **non secrets** qu'un fournisseur exige en plus (nom, valeur), [`TOKEN_PARAMS_MAX`] au plus,
/// noms distincts acceptés par [`token_param_name`] ; sinon la demande est refusée avant tout
/// envoi (requête invalide). L'authentification du client (`Basic` ou formulaire) est inchangée.
pub async fn client_credentials(
    http: &OutboundClient,
    token_url: Destination<'_>,
    client: &OAuthClient<'_>,
    scopes: &[&str],
    extra: &[(&str, &str)],
) -> Result<TokenResponse, TokenError> {
    extra_params(extra)?;
    let scope = scopes.join(" ");
    let mut form = vec![("grant_type", "client_credentials")];
    if !scope.is_empty() {
        form.push(("scope", &scope));
    }
    form.extend_from_slice(extra);
    token_response(
        token_request(
            http,
            "oauth2_client_credentials",
            token_url,
            Some(client),
            form,
        )
        .await?,
    )
}

/// Revendications d'une assertion JWT de compte de service (RFC 7523).
#[derive(Debug, Clone, Copy)]
pub struct JwtClaims<'a> {
    /// Identifiant de la clé (`kid`).
    pub key_id: Option<&'a str>,
    /// Émetteur (`iss` : adresse du compte de service).
    pub issuer: &'a str,
    /// Utilisateur incarné (`sub`, délégation à l'échelle du domaine).
    pub subject: Option<&'a str>,
    /// Portées (`scope`, séparées par des espaces).
    pub scope: &'a str,
    /// Audience (`aud` : adresse du point de jeton).
    pub audience: &'a str,
    /// Heure d'émission (`iat`, secondes Unix).
    pub issued_at: i64,
    /// Durée de vie demandée (`exp = iat + lifetime`).
    pub lifetime_seconds: i64,
}

/// Assertion JWT RS256 signée par `lyxal_crypto` (en-tête `alg`, `typ`, `kid` ; revendications
/// `iss`, `scope`, `aud`, `iat`, `exp`, `sub`).
pub fn jwt_bearer_assertion(
    key: &RsaSigningKey,
    claims: &JwtClaims<'_>,
) -> Result<SecretString, OutboundError> {
    let mut header = json!({ "alg": "RS256", "typ": "JWT" });
    if let Some(kid) = claims.key_id {
        header["kid"] = json!(kid);
    }
    let mut body = json!({
        "iss": claims.issuer,
        "scope": claims.scope,
        "aud": claims.audience,
        "iat": claims.issued_at,
        "exp": claims.issued_at + claims.lifetime_seconds,
    });
    if let Some(subject) = claims.subject {
        body["sub"] = json!(subject);
    }
    jws_compact(&header, &body, |data| {
        key.sign_rs256(data)
            .map_err(|_| OutboundError::credentials("signature RS256 impossible"))
    })
}

/// Échange d'une assertion JWT contre un jeton d'accès (`grant_type` RFC 7523).
pub async fn jwt_bearer(
    http: &OutboundClient,
    token_url: Destination<'_>,
    assertion: &SecretString,
) -> Result<TokenResponse, TokenError> {
    let form = vec![
        ("grant_type", JWT_BEARER_GRANT),
        ("assertion", assertion.expose_secret()),
    ];
    token_response(token_request(http, "oauth2_jwt_bearer", token_url, None, form).await?)
}

/// Tirage de `bytes` octets du générateur du système, en Base64url.
fn random_base64url(bytes: usize) -> Result<SecretString, OutboundError> {
    let mut buffer = Zeroizing::new(vec![0u8; bytes]);
    OsRng
        .try_fill_bytes(&mut buffer)
        .map_err(|_| OutboundError::invalid("générateur aléatoire indisponible"))?;
    SecretString::new(URL_SAFE_NO_PAD.encode(buffer.as_slice()))
        .map_err(|_| OutboundError::invalid("tirage trop long"))
}

/// Valeur `state` d'un parcours d'autorisation : 256 bits du générateur du système.
pub fn random_state() -> Result<SecretString, OutboundError> {
    random_base64url(32)
}

/// Vérificateur PKCE (RFC 7636) et son défi S256.
pub struct Pkce {
    verifier: SecretString,
}

impl fmt::Debug for Pkce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Pkce([REDACTED])")
    }
}

impl Pkce {
    /// Vérificateur tiré du générateur du système : 32 octets, 43 caractères Base64url.
    pub fn generate() -> Result<Self, OutboundError> {
        Ok(Self {
            verifier: random_base64url(32)?,
        })
    }

    /// Vérificateur gardé par l'appelant : 43 à 128 caractères non réservés (RFC 7636 §4.1).
    pub fn from_verifier(verifier: SecretString) -> Result<Self, OutboundError> {
        let text = verifier.expose_secret();
        let valid = (43..=128).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'));
        if !valid {
            return Err(OutboundError::invalid("vérificateur PKCE mal formé"));
        }
        Ok(Self { verifier })
    }

    /// Vérificateur (`code_verifier`).
    pub fn verifier(&self) -> &SecretString {
        &self.verifier
    }

    /// Défi `S256` : Base64url sans remplissage de SHA-256 du vérificateur.
    pub fn challenge(&self) -> String {
        URL_SAFE_NO_PAD.encode(sha256(self.verifier.expose_secret().as_bytes()))
    }
}

/// Demande d'autorisation (navigateur envoyé chez le fournisseur).
#[derive(Clone, Copy)]
pub struct AuthorizationRequest<'a> {
    /// Identifiant du client.
    pub client_id: &'a str,
    /// Adresse de retour inscrite.
    pub redirect_uri: &'a str,
    /// Portées demandées.
    pub scopes: &'a [&'a str],
    /// Séparateur des portées dans `scope` (une espace selon la RFC 6749 §3.3 ; une virgule chez
    /// Slack).
    pub scope_separator: &'a str,
    /// `state` (gardé haché par l'appelant).
    pub state: &'a SecretString,
    /// PKCE S256 (absent seulement si le fournisseur ne le connaît pas).
    pub pkce: Option<&'a Pkce>,
    /// Paramètres propres au fournisseur (`access_type=offline`, `prompt=consent`…).
    pub extra: &'a [(&'a str, &'a str)],
}

impl fmt::Debug for AuthorizationRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthorizationRequest")
            .field("client_id", &self.client_id)
            .field("scopes", &self.scopes)
            .finish_non_exhaustive()
    }
}

/// Adresse d'autorisation (`response_type=code`) sur le point d'autorisation `endpoint` (adresse
/// fixe, déclarée ou saisie, contrôlée par l'appelant : elle n'est pas appelée ici, le navigateur
/// y est envoyé) ; paramètres ajoutés encodés, jamais l'hôte.
pub fn authorization_url(endpoint: &Url, request: &AuthorizationRequest<'_>) -> Url {
    let scope = request.scopes.join(request.scope_separator);
    let challenge = request.pkce.map(Pkce::challenge);
    let mut pairs = vec![
        ("response_type", "code"),
        ("client_id", request.client_id),
        ("redirect_uri", request.redirect_uri),
    ];
    if !scope.is_empty() {
        pairs.push(("scope", &scope));
    }
    pairs.push(("state", request.state.expose_secret()));
    if let Some(challenge) = &challenge {
        pairs.push(("code_challenge", challenge));
        pairs.push(("code_challenge_method", "S256"));
    }
    pairs.extend_from_slice(request.extra);
    let mut url = endpoint.clone();
    url.query_pairs_mut().extend_pairs(pairs);
    url
}

/// Échange du code d'autorisation contre des jetons ; `extra` : champs non secrets de plus, comme
/// pour [`client_credentials`] (Shopify : `expiring=1`).
pub async fn exchange_code(
    http: &OutboundClient,
    token_url: Destination<'_>,
    client: &OAuthClient<'_>,
    code: &SecretString,
    redirect_uri: &str,
    pkce: Option<&Pkce>,
    extra: &[(&str, &str)],
) -> Result<TokenResponse, TokenError> {
    extra_params(extra)?;
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", code.expose_secret()),
        ("redirect_uri", redirect_uri),
    ];
    if let Some(pkce) = pkce {
        form.push(("code_verifier", pkce.verifier().expose_secret()));
    }
    form.extend_from_slice(extra);
    token_response(token_request(http, "oauth2_code", token_url, Some(client), form).await?)
}

/// Renouvellement d'un jeton d'accès ; le fournisseur peut rendre un nouveau jeton de
/// renouvellement (rotation) : l'appelant le range avant tout autre usage.
pub async fn refresh_token(
    http: &OutboundClient,
    token_url: Destination<'_>,
    client: &OAuthClient<'_>,
    refresh_token: &SecretString,
    scopes: &[&str],
) -> Result<TokenResponse, TokenError> {
    let scope = scopes.join(" ");
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token.expose_secret()),
    ];
    if !scope.is_empty() {
        form.push(("scope", &scope));
    }
    token_response(token_request(http, "oauth2_refresh", token_url, Some(client), form).await?)
}

/// Révocation d'un jeton (RFC 7009) ; `hint` : `access_token` ou `refresh_token`.
pub async fn revoke(
    http: &OutboundClient,
    revoke_url: Destination<'_>,
    client: &OAuthClient<'_>,
    token: &SecretString,
    hint: Option<&str>,
) -> Result<(), TokenError> {
    let mut form = vec![("token", token.expose_secret())];
    if let Some(hint) = hint {
        form.push(("token_type_hint", hint));
    }
    token_request(http, "oauth2_revoke", revoke_url, Some(client), form).await?;
    Ok(())
}

/// Jeton gardé avec son échéance (secondes Unix).
struct CachedToken {
    value: SecretString,
    until: i64,
}

/// Jetons d'accès gardés en mémoire, par clé de l'appelant (compte, connexion, version du
/// secret), jusqu'à leur échéance ; l'heure vient de l'appelant (horloge injectée des essais).
#[derive(Default)]
pub struct TokenCache {
    tokens: Mutex<HashMap<String, CachedToken>>,
}

impl fmt::Debug for TokenCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenCache").finish_non_exhaustive()
    }
}

impl TokenCache {
    /// Mémoire vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// En-tête `prefix` + jeton (marqué sensible) du jeton gardé sous `key` encore valable à
    /// `now`.
    pub fn header(
        &self,
        key: &str,
        now: i64,
        prefix: &str,
    ) -> Result<Option<HeaderValue>, OutboundError> {
        let tokens = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
        match tokens.get(key) {
            Some(token) if token.until > now => {
                let value = Zeroizing::new(format!("{prefix}{}", token.value.expose_secret()));
                sensitive_header(&value).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// Garde `value` sous `key` jusqu'à `until` (exclu).
    pub fn insert(&self, key: &str, value: SecretString, until: i64) {
        self.tokens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_string(), CachedToken { value, until });
    }

    /// Oublie le jeton gardé sous `key` (refusé par le service).
    pub fn forget(&self, key: &str) {
        self.tokens
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> SecretString {
        SecretString::new(text.to_string()).expect("secret")
    }

    #[test]
    fn pkce_follows_the_rfc_7636_vector() {
        // RFC 7636, annexe B
        let pkce = Pkce::from_verifier(secret("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"))
            .expect("vérificateur");
        assert_eq!(
            pkce.challenge(),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let drawn = Pkce::generate().expect("tirage");
        assert_eq!(drawn.verifier().expose_secret().len(), 43);
        assert!(Pkce::from_verifier(secret("court")).is_err());
        assert!(Pkce::from_verifier(secret(&"a b".repeat(20))).is_err());
        assert_eq!(random_state().expect("state").expose_secret().len(), 43);
        assert_ne!(
            random_state().expect("a").expose_secret(),
            random_state().expect("b").expose_secret()
        );
        assert_eq!(format!("{drawn:?}"), "Pkce([REDACTED])");
    }

    #[test]
    fn the_authorization_url_carries_state_and_challenge() {
        let endpoint =
            crate::FixedUrl::production("https://accounts.exemple.fr/o/oauth2/auth").expect("a");
        let state = secret("etat-tire");
        let pkce = Pkce::from_verifier(secret("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"))
            .expect("vérificateur");
        let url = authorization_url(
            &endpoint,
            &AuthorizationRequest {
                client_id: "client-1",
                redirect_uri: "https://console.exemple.fr/api/v1/connect/oauth/callback",
                scopes: &["openid", "email"],
                scope_separator: " ",
                state: &state,
                pkce: Some(&pkce),
                extra: &[("access_type", "offline")],
            },
        );
        let pairs: HashMap<String, String> = url.query_pairs().into_owned().collect();
        assert_eq!(url.host_str(), Some("accounts.exemple.fr"));
        assert_eq!(pairs["response_type"], "code");
        assert_eq!(pairs["scope"], "openid email");
        assert_eq!(pairs["state"], "etat-tire");
        assert_eq!(
            pairs["code_challenge"],
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert_eq!(pairs["code_challenge_method"], "S256");
        assert_eq!(pairs["access_type"], "offline");
        assert!(!pairs.contains_key("code_verifier"));
    }

    #[test]
    fn token_responses_are_read_and_never_shown() {
        let tokens = token_response(Some(
            br#"{"access_token":"acces-1","refresh_token":"renouv-1","expires_in":3599,"token_type":"Bearer","scope":"a b"}"#.to_vec(),
        ))
        .expect("jetons");
        assert_eq!(tokens.access_token.expose_secret(), "acces-1");
        assert_eq!(tokens.expires_in, Some(3599));
        assert_eq!(
            tokens.extra,
            serde_json::json!({ "expires_in": 3599, "token_type": "Bearer", "scope": "a b" })
        );
        let shown = format!("{tokens:?}");
        assert!(
            !shown.contains("acces-1") && !shown.contains("renouv-1"),
            "{shown}"
        );
        assert_eq!(
            token_response(Some(b"{}".to_vec())).err(),
            Some(TokenError::InvalidResponse("jeton d'accès absent"))
        );
        assert_eq!(
            oauth_error(Some(
                br#"{"error":"invalid_grant","error_description":"secret"}"#
            )),
            Some("invalid_grant".to_string())
        );
        // Refus rendu dans un 200 (Slack, Zoho, GitHub) : autorisation à refaire, ou non
        for (body, reauth) in [
            (r#"{"ok":false,"error":"invalid_refresh_token"}"#, true),
            (r#"{"error":"invalid_code"}"#, true),
            (r#"{"error":"bad_refresh_token"}"#, true),
            (r#"{"error":"invalid_client"}"#, false),
            (r#"{"error":"internal_error"}"#, false),
        ] {
            let error = token_response(Some(body.as_bytes().to_vec())).expect_err("refus");
            assert!(matches!(error, TokenError::Refused { status: 200, .. }));
            assert_eq!(error.is_invalid_grant(), reauth, "{body}");
        }
        assert!(TokenError::Refused {
            status: 400,
            class: ErrorClass::Permanent,
            error: Some("invalid_grant".into())
        }
        .is_invalid_grant());
    }

    #[test]
    fn the_cache_serves_until_the_deadline() {
        let cache = TokenCache::new();
        cache.insert("compte", secret("jeton-1"), 100);
        let header = cache
            .header("compte", 99, "Bearer ")
            .expect("ok")
            .expect("gardé");
        assert_eq!(header.to_str().expect("texte"), "Bearer jeton-1");
        assert!(header.is_sensitive());
        assert!(cache
            .header("compte", 100, "Bearer ")
            .expect("ok")
            .is_none());
        cache.forget("compte");
        assert!(cache.header("compte", 0, "Bearer ").expect("ok").is_none());
    }
}
