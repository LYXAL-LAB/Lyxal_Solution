//! Identifiants d'une connexion, tels qu'ils sont rangés dans `lyxal_secrets` :
//! jetons OAuth (`managed_token`) `{ access_token, refresh_token, token_type, expires_at, scope }`,
//! clé d'API `{ api_key }`, Basic `{ username, password }`, jeton fixe `{ token }`, clé composée,
//! parties d'un moyen `session` ou parties jointes au jeton d'une connexion d'application
//! `{ parts: { <partie>: <valeur> } }`, clé d'accès AWS `{ access_key_id, secret_access_key,
//! session_token }`, clé de compte de service `{ client_email, private_key_id, private_key }`, clé
//! d'application GitHub `{ app_id, private_key }`. Interne au
//! crate : pas de `Serialize`, `Debug` masqué ; la valeur rangée est une [`SecretBytes`]
//! (effacée à la libération) et chaque jeton lu une [`SecretString`].

use lyxal_crypto::{RsaSigningKey, SecretBytes, SecretString};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fmt;

use crate::error::{ConnectError, ConnectResult};

/// Code d'un secret de connexion illisible ou hors format.
pub(crate) use crate::error::SECRET_UNAVAILABLE;

/// Jetons OAuth d'une connexion.
pub(crate) struct OAuthTokens {
    pub access_token: SecretString,
    pub refresh_token: Option<SecretString>,
    pub token_type: Option<String>,
    /// Échéance du jeton d'accès (secondes Unix).
    pub expires_at: Option<i64>,
    pub scope: Option<String>,
}

impl fmt::Debug for OAuthTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OAuthTokens")
            .field("access_token", &"[REDACTED]")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("token_type", &self.token_type)
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

/// Copie d'un secret (une nouvelle `SecretString`, effacée à son tour à la libération).
pub(crate) fn copy(secret: &SecretString) -> ConnectResult<SecretString> {
    SecretString::new(secret.expose_secret().to_string())
        .map_err(|_| unavailable("valeur trop longue"))
}

fn unavailable(detail: &'static str) -> ConnectError {
    ConnectError::refused(SECRET_UNAVAILABLE, detail)
}

fn secret(value: &Value, name: &str) -> ConnectResult<Option<SecretString>> {
    match value.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if !text.is_empty() => SecretString::new(text.clone())
            .map(Some)
            .map_err(|_| unavailable("valeur trop longue")),
        Some(_) => Err(unavailable("champ hors format")),
    }
}

/// Valeur JSON d'un secret lu (gardée le temps d'en extraire les champs en `SecretString`).
fn parse(bytes: &SecretBytes) -> ConnectResult<Value> {
    serde_json::from_slice::<Value>(bytes.expose_secret())
        .map_err(|_| unavailable("secret illisible"))
}

/// Encode une valeur JSON de secret en [`SecretBytes`].
fn encode(value: Value) -> ConnectResult<SecretBytes> {
    let bytes =
        serde_json::to_vec(&value).map_err(|_| unavailable("secret impossible à encoder"))?;
    SecretBytes::new(bytes).map_err(|_| unavailable("secret trop long"))
}

impl OAuthTokens {
    /// Jetons lus dans la valeur d'un `managed_token`.
    pub fn from_secret(bytes: &SecretBytes) -> ConnectResult<Self> {
        let value = parse(bytes)?;
        let access_token =
            secret(&value, "access_token")?.ok_or_else(|| unavailable("jeton d'accès absent"))?;
        Ok(Self {
            access_token,
            refresh_token: secret(&value, "refresh_token")?,
            token_type: value
                .get("token_type")
                .and_then(Value::as_str)
                .map(str::to_string),
            expires_at: value.get("expires_at").and_then(Value::as_i64),
            scope: value
                .get("scope")
                .and_then(Value::as_str)
                .map(str::to_string),
        })
    }

    /// Valeur à ranger dans `lyxal_secrets`.
    pub fn to_secret(&self) -> ConnectResult<SecretBytes> {
        encode(json!({
            "access_token": self.access_token.expose_secret(),
            "refresh_token": self.refresh_token.as_ref().map(|token| token.expose_secret()),
            "token_type": self.token_type,
            "expires_at": self.expires_at,
            "scope": self.scope,
        }))
    }
}

/// Identifiants saisis par une personne pour une connexion par clé, Basic ou Bearer.
pub enum StaticCredentials {
    /// Clé d'API (`api_key_header`, `api_key_query`).
    ApiKey(SecretString),
    /// Identifiant et mot de passe (`basic`).
    Basic {
        /// Identifiant (pas un secret, mais rangé avec le mot de passe).
        username: String,
        /// Mot de passe ou jeton.
        password: SecretString,
    },
    /// Jeton fixe (`bearer`).
    Bearer(SecretString),
    /// Parties d'une clé composée (`composite_key`), des champs du corps (`body_key`), d'un moyen
    /// `session`, ou jointes au jeton
    /// d'une connexion d'application (`oauth2_client_credentials`, décision L49), par nom
    /// déclaré.
    Composite(BTreeMap<String, SecretString>),
    /// Clé d'accès AWS (`aws_sigv4`).
    Aws {
        /// Identifiant de la clé d'accès (non secret, rangé avec la clé secrète).
        access_key_id: String,
        /// Clé secrète.
        secret_access_key: SecretString,
        /// Jeton de session d'identifiants temporaires.
        session_token: Option<SecretString>,
    },
}

impl fmt::Debug for StaticCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ApiKey(_) => "StaticCredentials::ApiKey([REDACTED])",
            Self::Basic { .. } => "StaticCredentials::Basic([REDACTED])",
            Self::Bearer(_) => "StaticCredentials::Bearer([REDACTED])",
            Self::Composite(_) => "StaticCredentials::Composite([REDACTED])",
            Self::Aws { .. } => "StaticCredentials::Aws([REDACTED])",
        })
    }
}

impl StaticCredentials {
    /// Moyen d'authentification de la connexion qui reçoit ces identifiants.
    pub fn accepts(&self, auth_mode: &str) -> bool {
        matches!(
            (self, auth_mode),
            (Self::ApiKey(_), "api_key_header" | "api_key_query")
                | (Self::Basic { .. }, "basic")
                | (Self::Bearer(_), "bearer")
                | (
                    Self::Composite(_),
                    "composite_key" | "body_key" | "session" | "oauth2_client_credentials"
                )
                | (Self::Aws { .. }, "aws_sigv4")
        )
    }

    /// Noms des parties saisies (remis à `fn::connect_connection_create`, qui les compare aux
    /// parties déclarées par le moyen) ; aucun pour les autres identifiants.
    pub fn part_names(&self) -> Option<Vec<String>> {
        match self {
            Self::Composite(parts) => Some(parts.keys().cloned().collect()),
            _ => None,
        }
    }

    /// Valeurs saisies utilisables par le moyen `auth_mode` : clé composée et clé AWS, dans un
    /// en-tête HTTP (non vides, caractères visibles ou espace, 4 Kio au plus) ; parties d'un
    /// moyen `body_key` ou `session`, ou jointes au jeton d'une connexion d'application, dans un corps ou un
    /// en-tête encodé (non vides, sans caractère de contrôle, 4 Kio au plus : une valeur hors
    /// ASCII posée dans un en-tête sans encodage est refusée à l'appel par `lyxal_outbound`) ;
    /// sinon `CONNECT_INVALID_PARAMETERS`, sans la valeur.
    pub(crate) fn check_values(&self, auth_mode: &str) -> ConnectResult<()> {
        let sized = |text: &str| !text.is_empty() && text.len() <= 4096;
        let header = |text: &str| {
            sized(text)
                && text
                    .bytes()
                    .all(|b| b == b'\t' || (0x20..0x7f).contains(&b))
        };
        let body = |text: &str| sized(text) && !text.chars().any(char::is_control);
        let values: Vec<&str> = match self {
            Self::Composite(parts) => parts.values().map(SecretString::expose_secret).collect(),
            Self::Aws {
                access_key_id,
                secret_access_key,
                session_token,
            } => {
                let mut values = vec![access_key_id.as_str(), secret_access_key.expose_secret()];
                values.extend(session_token.as_ref().map(SecretString::expose_secret));
                values
            }
            _ => Vec::new(),
        };
        let usable = if matches!(
            auth_mode,
            "body_key" | "session" | "oauth2_client_credentials"
        ) {
            values.into_iter().all(body)
        } else {
            values.into_iter().all(header)
        };
        if usable {
            Ok(())
        } else {
            Err(ConnectError::refused(
                crate::connections::AUTH_MODE_MISMATCH,
                "valeur saisie inutilisable par le moyen d'authentification",
            ))
        }
    }

    /// Sorte de la fiche dans `lyxal_secrets` (secret saisi par une personne : journal complet).
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::ApiKey(_) => "api_key",
            Self::Basic { .. } => "password",
            Self::Bearer(_) => "token",
            Self::Composite(_) | Self::Aws { .. } => "api_key",
        }
    }

    /// Identifiants lus dans la valeur rangée (`{ api_key }`, `{ username, password }`,
    /// `{ token }`, `{ parts }`, `{ access_key_id, secret_access_key, session_token }`).
    pub(crate) fn from_secret(bytes: &SecretBytes) -> ConnectResult<Self> {
        let value = parse(bytes)?;
        if let Some(parts) = value.get("parts") {
            if !parts.is_object() {
                return Err(unavailable("parties hors format"));
            }
            let mut read = BTreeMap::new();
            for name in parts.as_object().into_iter().flat_map(Map::keys) {
                let part = secret(parts, name)?.ok_or_else(|| unavailable("partie vide"))?;
                read.insert(name.clone(), part);
            }
            return Ok(Self::Composite(read));
        }
        if let Some(id) = value.get("access_key_id").and_then(Value::as_str) {
            return Ok(Self::Aws {
                access_key_id: id.to_string(),
                secret_access_key: secret(&value, "secret_access_key")?
                    .ok_or_else(|| unavailable("clé secrète AWS absente"))?,
                session_token: secret(&value, "session_token")?,
            });
        }
        if let Some(key) = secret(&value, "api_key")? {
            return Ok(Self::ApiKey(key));
        }
        if let Some(token) = secret(&value, "token")? {
            return Ok(Self::Bearer(token));
        }
        match (
            value.get("username").and_then(Value::as_str),
            secret(&value, "password")?,
        ) {
            (Some(username), Some(password)) => Ok(Self::Basic {
                username: username.to_string(),
                password,
            }),
            _ => Err(unavailable("identifiants hors format")),
        }
    }

    /// Valeur à ranger dans `lyxal_secrets`.
    pub(crate) fn to_secret(&self) -> ConnectResult<SecretBytes> {
        encode(match self {
            Self::ApiKey(key) => json!({ "api_key": key.expose_secret() }),
            Self::Basic { username, password } => {
                json!({ "username": username, "password": password.expose_secret() })
            }
            Self::Bearer(token) => json!({ "token": token.expose_secret() }),
            Self::Composite(parts) => json!({
                "parts": parts
                    .iter()
                    .map(|(name, part)| (name.clone(), json!(part.expose_secret())))
                    .collect::<Map<String, Value>>()
            }),
            Self::Aws {
                access_key_id,
                secret_access_key,
                session_token,
            } => json!({
                "access_key_id": access_key_id,
                "secret_access_key": secret_access_key.expose_secret(),
                "session_token": session_token.as_ref().map(SecretString::expose_secret),
            }),
        })
    }
}

/// Clé privée RSA d'une application GitHub (moyen `github_app_installation`, PR A7) et
/// identifiant de l'application (émetteur du jeton de l'application). Rangée dans
/// `lyxal_secrets` `{ app_id, private_key }`, jamais lue par SurrealQL ; `Debug` masqué.
pub(crate) struct GithubAppKey {
    /// Identifiant de l'application (numéro ou identifiant client), vérifié par le Core.
    pub app_id: String,
    private_key: SecretString,
}

impl fmt::Debug for GithubAppKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GithubAppKey")
            .field("private_key", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

impl GithubAppKey {
    /// Clé saisie (texte PEM, 2048 à 4096 bits) importée par `lyxal_crypto` : PKCS#8
    /// (`-----BEGIN PRIVATE KEY-----`) ou PKCS#1 (`-----BEGIN RSA PRIVATE KEY-----`, la clé que
    /// GitHub fait télécharger). Elle est toujours gardée, puis rangée, en PEM PKCS#8 (forme
    /// remise par `RsaSigningKey::export_pkcs8`), jamais sous la forme saisie. Toute autre forme :
    /// `CONNECT_APP_KEY_INVALID`, sans rien en dire. L'identifiant de l'application est remis tel
    /// quel au Core (`fn::connect_connection_create`) avant tout rangement.
    pub fn parse(app_id: String, private_key: &SecretString) -> ConnectResult<Self> {
        Ok(Self {
            app_id,
            private_key: import_rsa_pem(private_key, crate::error::APP_KEY_INVALID)?,
        })
    }

    /// Clé relue dans `lyxal_secrets` ; hors format : `CONNECT_SECRET_UNAVAILABLE`.
    pub fn from_secret(bytes: &SecretBytes) -> ConnectResult<Self> {
        let value = parse(bytes)?;
        Ok(Self {
            app_id: value
                .get("app_id")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| unavailable("identifiant de l'application absent"))?,
            private_key: secret(&value, "private_key")?
                .ok_or_else(|| unavailable("clé privée absente"))?,
        })
    }

    /// Valeur à ranger dans `lyxal_secrets`.
    pub fn to_secret(&self) -> ConnectResult<SecretBytes> {
        encode(json!({
            "app_id": self.app_id,
            "private_key": self.private_key.expose_secret(),
        }))
    }

    /// Clé de signature RS256 (`lyxal_crypto`).
    pub fn signing_key(&self) -> ConnectResult<RsaSigningKey> {
        rsa_key(&self.private_key)
    }
}

/// Clé privée RSA saisie (texte PEM PKCS#8 ou PKCS#1, 2048 à 4096 bits, 16 Kio au plus) importée
/// par `lyxal_crypto` et rendue en PEM PKCS#8 (forme remise par `RsaSigningKey::export_pkcs8`),
/// seule forme rangée. Toute autre forme : `code`, sans rien en dire.
fn import_rsa_pem(private_key: &SecretString, code: &'static str) -> ConnectResult<SecretString> {
    let invalid = |detail: &'static str| ConnectError::refused(code, detail);
    if private_key.len() > SERVICE_ACCOUNT_MAX_BYTES {
        return Err(invalid("clé trop grande"));
    }
    let input = || {
        SecretBytes::new(private_key.expose_secret().as_bytes().to_vec())
            .map_err(|_| invalid("clé trop longue"))
    };
    let key = match RsaSigningKey::import_pkcs8(input()?) {
        Ok(key) => key,
        Err(_) => RsaSigningKey::import_pkcs1(input()?)
            .map_err(|_| invalid("clé privée RSA PKCS#8 ou PKCS#1 illisible"))?,
    };
    pkcs8_pem(&key.export_pkcs8()).map_err(|_| invalid("clé trop longue"))
}

/// Clé privée RSA de signature des requêtes d'une application (lot M3, décision L50) : rangée
/// dans `lyxal_secrets` `{ private_key }` au chemin `signing_key_path` de l'application, jamais
/// lue par SurrealQL ni gardée en mémoire ; `Debug` masqué.
pub(crate) struct AppSigningKey {
    private_key: SecretString,
}

impl fmt::Debug for AppSigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppSigningKey([REDACTED])")
    }
}

impl AppSigningKey {
    /// Clé saisie (texte PEM PKCS#8 ou PKCS#1, 2048 à 4096 bits) importée par `lyxal_crypto` et
    /// gardée en PEM PKCS#8. Toute autre forme : `CONNECT_SIGNING_KEY_INVALID`, sans rien en dire.
    pub fn parse(private_key: &SecretString) -> ConnectResult<Self> {
        Ok(Self {
            private_key: import_rsa_pem(private_key, crate::error::SIGNING_KEY_INVALID)?,
        })
    }

    /// Clé relue dans `lyxal_secrets` ; hors format : `CONNECT_SECRET_UNAVAILABLE`.
    pub fn from_secret(bytes: &SecretBytes) -> ConnectResult<Self> {
        Ok(Self {
            private_key: secret(&parse(bytes)?, "private_key")?
                .ok_or_else(|| unavailable("clé privée absente"))?,
        })
    }

    /// Valeur à ranger dans `lyxal_secrets`.
    pub fn to_secret(&self) -> ConnectResult<SecretBytes> {
        encode(json!({ "private_key": self.private_key.expose_secret() }))
    }

    /// Clé de signature RS256 (`lyxal_crypto`).
    pub fn signing_key(&self) -> ConnectResult<RsaSigningKey> {
        rsa_key(&self.private_key)
    }
}

/// PEM `PRIVATE KEY` (lignes de 64 caractères) d'une clé PKCS#8 DER, écrit directement dans
/// sa place définitive (capacité réservée d'abord : aucune copie intermédiaire ni réallocation
/// ne laisse de trace non effacée) ; la valeur est effacée avec la `SecretString`.
fn pkcs8_pem(der: &SecretBytes) -> ConnectResult<SecretString> {
    use base64::Engine;
    const BEGIN: &str = "-----BEGIN PRIVATE KEY-----\n";
    const END: &str = "-----END PRIVATE KEY-----\n";
    // 48 octets par ligne de 64 caractères
    let bytes = der.expose_secret();
    let lines = bytes.len().div_ceil(48);
    let mut pem = String::with_capacity(BEGIN.len() + END.len() + lines * 65);
    pem.push_str(BEGIN);
    for line in bytes.chunks(48) {
        base64::engine::general_purpose::STANDARD.encode_string(line, &mut pem);
        pem.push('\n');
    }
    pem.push_str(END);
    SecretString::new(pem).map_err(|_| unavailable("clé trop longue"))
}

/// Clé RSA PKCS#8 (PEM ou DER) importée par `lyxal_crypto` ; illisible :
/// `CONNECT_SECRET_UNAVAILABLE`.
fn rsa_key(private_key: &SecretString) -> ConnectResult<RsaSigningKey> {
    let bytes = SecretBytes::new(private_key.expose_secret().as_bytes().to_vec())
        .map_err(|_| unavailable("clé privée trop longue"))?;
    RsaSigningKey::import_pkcs8(bytes).map_err(|_| unavailable("clé privée illisible"))
}

/// Taille maximale d'un fichier de clé de compte de service (un fichier Google en fait ≈ 2,4 Kio).
const SERVICE_ACCOUNT_MAX_BYTES: usize = 16 * 1024;

/// Fichier de clé JSON d'un compte de service : seuls ces champs sont lus ; `token_uri` et les
/// autres adresses du fichier ne le sont jamais (le point de jeton est celui que déclare le
/// connecteur).
#[derive(serde::Deserialize)]
struct ServiceAccountFile {
    #[serde(rename = "type")]
    kind: String,
    client_email: String,
    private_key: String,
    #[serde(default)]
    private_key_id: Option<String>,
}

/// Clé d'un compte de service (moyen `oauth2_jwt_bearer`, plan §5.3) : adresse du compte,
/// identifiant de la clé et clé privée RSA en PKCS#8 PEM. Rangée dans `lyxal_secrets`
/// `{ client_email, private_key_id, private_key }`, jamais lue par SurrealQL ; `Debug` masqué.
pub(crate) struct ServiceAccountKey {
    /// Adresse du compte de service (émetteur de l'assertion).
    pub client_email: String,
    /// Identifiant de la clé (`kid`).
    pub key_id: Option<String>,
    private_key: SecretString,
    /// Parties saisies d'en-têtes joints au jeton (`developer_token` de Google Ads), rangées
    /// avec la clé (`parts`).
    pub parts: BTreeMap<String, SecretString>,
}

impl fmt::Debug for ServiceAccountKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServiceAccountKey")
            .field("private_key", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

impl ServiceAccountKey {
    /// Clé lue dans le fichier JSON saisi par une personne : type `service_account`, adresse,
    /// identifiant de clé facultatif, clé privée RSA importée par `lyxal_crypto` pour en
    /// vérifier la forme. Tout autre contenu : `CONNECT_SERVICE_ACCOUNT_INVALID`, sans rien en
    /// dire (ni valeur ni position). L'adresse et l'identifiant sont remis tels quels au Core
    /// (`fn::connect_service_account_check`), avant tout rangement : aucun nettoyage local.
    pub fn parse(file: &SecretString) -> ConnectResult<Self> {
        let invalid = |detail: &'static str| {
            ConnectError::refused(crate::error::SERVICE_ACCOUNT_INVALID, detail)
        };
        let text = file.expose_secret();
        if text.len() > SERVICE_ACCOUNT_MAX_BYTES {
            return Err(invalid("fichier de clé trop grand"));
        }
        let parsed: ServiceAccountFile =
            serde_json::from_str(text).map_err(|_| invalid("fichier de clé illisible"))?;
        if parsed.kind != "service_account" {
            return Err(invalid("type de clé autre que service_account"));
        }
        let key = Self {
            client_email: parsed.client_email,
            key_id: parsed.private_key_id,
            private_key: SecretString::new(parsed.private_key)
                .map_err(|_| invalid("clé privée trop longue"))?,
            parts: BTreeMap::new(),
        };
        key.signing_key()
            .map_err(|_| invalid("clé privée RSA illisible"))?;
        Ok(key)
    }

    /// Clé relue dans `lyxal_secrets` ; hors format : `CONNECT_SECRET_UNAVAILABLE`.
    pub fn from_secret(bytes: &SecretBytes) -> ConnectResult<Self> {
        let value = parse(bytes)?;
        let text = |name: &str| value.get(name).and_then(Value::as_str).map(str::to_string);
        Ok(Self {
            client_email: text("client_email").ok_or_else(|| unavailable("adresse absente"))?,
            key_id: text("private_key_id"),
            private_key: secret(&value, "private_key")?
                .ok_or_else(|| unavailable("clé privée absente"))?,
            parts: BTreeMap::new(),
        })
    }

    /// Valeur à ranger dans `lyxal_secrets`.
    pub fn to_secret(&self) -> ConnectResult<SecretBytes> {
        let mut value = json!({
            "client_email": self.client_email,
            "private_key_id": self.key_id,
            "private_key": self.private_key.expose_secret(),
        });
        if !self.parts.is_empty() {
            let parts: serde_json::Map<String, Value> = self
                .parts
                .iter()
                .map(|(name, part)| (name.clone(), json!(part.expose_secret())))
                .collect();
            value["parts"] = Value::Object(parts);
        }
        encode(value)
    }

    /// Clé de signature RS256 (`lyxal_crypto`, PKCS#8 PEM ou DER, 2048 à 4096 bits).
    pub fn signing_key(&self) -> ConnectResult<RsaSigningKey> {
        rsa_key(&self.private_key)
    }
}

/// Fiche d'un point d'arrivée de webhook : `{ secret, key, verify_token }`.
///
/// * `secret` : secret de signature (Slack, `whsec_…` de Stripe, `clientState` Microsoft, jeton de
///   canal Google, clé publique Ed25519 ou RSA d'une signature asymétrique) ; absent tant qu'un
///   secret reçu à la poignée de main (Asana, Notion) n'est pas arrivé ;
/// * `key` : clé de l'adresse, gardée ici seulement (la table n'en a que l'empreinte) pour la
///   réafficher et la redonner au fournisseur quand un abonnement est recréé ;
/// * `verify_token` : jeton de vérification d'une poignée de main `GET` (Meta), tiré par Lyxal.
pub(crate) struct SigningRecord {
    /// Secret de signature.
    pub secret: Option<SecretString>,
    /// Clé de l'adresse.
    pub key: SecretString,
    /// Jeton de vérification de la poignée de main.
    pub verify_token: Option<SecretString>,
}

impl SigningRecord {
    /// Fiche lue dans la valeur rangée.
    pub fn read(bytes: &SecretBytes) -> ConnectResult<Self> {
        let value = parse(bytes)?;
        Ok(Self {
            secret: secret(&value, "secret")?,
            key: secret(&value, "key")?.ok_or_else(|| unavailable("clé de l'adresse absente"))?,
            verify_token: secret(&value, "verify_token")?,
        })
    }

    /// Valeur rangée de la fiche.
    pub fn value(&self) -> ConnectResult<SecretBytes> {
        let mut value = json!({ "key": self.key.expose_secret() });
        if let Some(secret) = &self.secret {
            value["secret"] = json!(secret.expose_secret());
        }
        if let Some(token) = &self.verify_token {
            value["verify_token"] = json!(token.expose_secret());
        }
        encode(value)
    }

    /// Secret de signature (exigé).
    pub fn signing_secret(&self) -> ConnectResult<SecretString> {
        self.secret
            .as_ref()
            .map(copy)
            .transpose()?
            .ok_or_else(|| unavailable("secret de signature absent"))
    }
}

/// Valeur rangée du secret client d'une application OAuth : `{ client_secret }`.
pub(crate) fn client_secret_value(secret: &SecretString) -> ConnectResult<SecretBytes> {
    encode(json!({ "client_secret": secret.expose_secret() }))
}

/// Parties `parts` déclarées par le moyen `auth` (en-têtes secrets joints à un jeton, lot F6),
/// lues dans un secret rangé à côté d'autre chose : objet `parts` de la valeur (clé d'un compte de
/// service), sinon propriétés du même nom (secret client d'une application, saisi par une
/// personne : `{ "client_secret": …, "developer_token": … }`). Partie absente :
/// `CONNECT_SECRET_UNAVAILABLE`, avec son nom.
pub(crate) fn joined_parts(
    bytes: &SecretBytes,
    auth: &Value,
) -> ConnectResult<BTreeMap<String, SecretString>> {
    let value: Value = serde_json::from_slice(bytes.expose_secret()).unwrap_or(Value::Null);
    let holder = value.get("parts").unwrap_or(&value);
    let mut parts = BTreeMap::new();
    for name in auth
        .get("parts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let part = match holder.is_object() {
            true => secret(holder, name)?,
            false => None,
        }
        .ok_or_else(|| {
            ConnectError::refused(SECRET_UNAVAILABLE, format!("partie absente : {name}"))
        })?;
        parts.insert(name.to_string(), part);
    }
    Ok(parts)
}

/// Secret client d'une application OAuth : `{ client_secret }` (ou la valeur brute).
pub(crate) fn client_secret(bytes: &SecretBytes) -> ConnectResult<SecretString> {
    match serde_json::from_slice::<Value>(bytes.expose_secret()) {
        Ok(value) if value.is_object() => {
            secret(&value, "client_secret")?.ok_or_else(|| unavailable("secret client absent"))
        }
        _ => {
            let text = std::str::from_utf8(bytes.expose_secret())
                .map_err(|_| unavailable("secret client illisible"))?;
            SecretString::new(text.trim().to_string()).map_err(|_| unavailable("secret trop long"))
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn bytes(text: &str) -> SecretBytes {
        SecretBytes::new(text.as_bytes().to_vec()).expect("valeur")
    }

    #[test]
    fn oauth_tokens_round_trip_and_stay_hidden() {
        let tokens = OAuthTokens::from_secret(&bytes(
            r#"{"access_token":"a1","refresh_token":"r1","token_type":"Bearer","expires_at":1700000000,"scope":"x y"}"#,
        ))
        .expect("jetons");
        assert_eq!(tokens.access_token.expose_secret(), "a1");
        assert_eq!(tokens.expires_at, Some(1_700_000_000));
        let shown = format!("{tokens:?}");
        assert!(!shown.contains("a1") && !shown.contains("r1"), "{shown}");
        let again = OAuthTokens::from_secret(&tokens.to_secret().expect("valeur")).expect("relu");
        assert_eq!(
            again
                .refresh_token
                .as_ref()
                .map(|t| t.expose_secret().to_string()),
            Some("r1".to_string())
        );
        assert!(OAuthTokens::from_secret(&bytes("{}")).is_err());
        assert!(OAuthTokens::from_secret(&bytes("pas du JSON")).is_err());
    }

    #[test]
    fn static_credentials_match_their_mode() {
        let key = StaticCredentials::ApiKey(SecretString::new("k".into()).expect("clé"));
        assert!(key.accepts("api_key_header") && !key.accepts("bearer"));
        assert_eq!(key.kind(), "api_key");
        assert_eq!(format!("{key:?}"), "StaticCredentials::ApiKey([REDACTED])");
        assert_eq!(
            client_secret(&bytes(r#"{"client_secret":"s"}"#))
                .expect("secret")
                .expose_secret(),
            "s"
        );
        assert_eq!(
            client_secret(&bytes("brut\n"))
                .expect("secret")
                .expose_secret(),
            "brut"
        );
    }

    #[test]
    fn composite_and_aws_credentials_round_trip() {
        let composite = StaticCredentials::Composite(BTreeMap::from([
            (
                "login".to_string(),
                SecretString::new("org".into()).expect("partie"),
            ),
            (
                "secret_key".to_string(),
                SecretString::new("cle".into()).expect("partie"),
            ),
        ]));
        assert!(composite.accepts("body_key"));
        assert!(composite.accepts("composite_key") && !composite.accepts("api_key_header"));
        assert_eq!(
            composite.part_names(),
            Some(vec!["login".to_string(), "secret_key".to_string()])
        );
        assert!(composite.check_values("composite_key").is_ok());
        assert!(composite.accepts("session") && composite.check_values("session").is_ok());
        assert_eq!(composite.kind(), "api_key");
        assert_eq!(
            format!("{composite:?}"),
            "StaticCredentials::Composite([REDACTED])"
        );
        match StaticCredentials::from_secret(&composite.to_secret().expect("valeur")) {
            Ok(StaticCredentials::Composite(parts)) => {
                assert_eq!(parts["secret_key"].expose_secret(), "cle");
            }
            other => panic!("clé composée attendue : {other:?}"),
        }
        let aws = StaticCredentials::Aws {
            access_key_id: "AKIDEXAMPLE".into(),
            secret_access_key: SecretString::new("s/k+".into()).expect("clé"),
            session_token: None,
        };
        assert!(aws.accepts("aws_sigv4"));
        match StaticCredentials::from_secret(&aws.to_secret().expect("valeur")) {
            Ok(StaticCredentials::Aws {
                access_key_id,
                secret_access_key,
                session_token,
            }) => {
                assert_eq!(access_key_id, "AKIDEXAMPLE");
                assert_eq!(secret_access_key.expose_secret(), "s/k+");
                assert!(session_token.is_none());
            }
            other => panic!("clé AWS attendue : {other:?}"),
        }
        let broken = StaticCredentials::Composite(BTreeMap::from([(
            "login".to_string(),
            SecretString::new("a\nb".into()).expect("partie"),
        )]));
        assert_eq!(
            broken
                .check_values("composite_key")
                .expect_err("refusée")
                .code(),
            "CONNECT_INVALID_PARAMETERS"
        );
        // Parties d'un moyen session : dans le corps de l'appel de connexion (texte libre sans
        // caractère de contrôle), jamais vides
        assert!(broken.check_values("session").is_err());
        let accented = |text: &str| {
            StaticCredentials::Composite(BTreeMap::from([(
                "password".to_string(),
                SecretString::new(text.into()).expect("partie"),
            )]))
        };
        assert!(accented("mot de passe é").check_values("session").is_ok());
        assert!(accented("mot de passe é")
            .check_values("composite_key")
            .is_err());
        assert!(accented("").check_values("session").is_err());
        assert!(StaticCredentials::from_secret(&bytes(r#"{"parts":"x"}"#)).is_err());
    }

    /// `RSAPrivateKey` (PKCS#1) contenu dans une clé PKCS#8 : la chaîne d'octets de sa séquence
    /// (RFC 5208).
    fn pkcs1_of(pkcs8: &[u8]) -> Vec<u8> {
        fn header(der: &[u8]) -> (usize, usize) {
            let first = der[1];
            if first < 0x80 {
                return (2, usize::from(first));
            }
            let count = usize::from(first & 0x7f);
            let len = der[2..2 + count]
                .iter()
                .fold(0, |len, byte| len << 8 | usize::from(*byte));
            (2 + count, len)
        }
        let (outer, _) = header(pkcs8);
        let mut rest = &pkcs8[outer..];
        loop {
            let (head, len) = header(rest);
            if rest[0] == 0x04 {
                return rest[head..head + len].to_vec();
            }
            rest = &rest[head + len..];
        }
    }

    /// PEM en lignes de 64 caractères.
    fn pem(label: &str, der: &[u8]) -> String {
        use base64::Engine;
        let body = base64::engine::general_purpose::STANDARD.encode(der);
        let lines: Vec<&str> = body
            .as_bytes()
            .chunks(64)
            .map(|chunk| std::str::from_utf8(chunk).expect("base64"))
            .collect();
        format!(
            "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
            lines.join("\n")
        )
    }

    #[test]
    fn github_app_keys_are_read_in_pkcs8_or_pkcs1_and_kept_in_pkcs8() {
        let generated =
            RsaSigningKey::generate(lyxal_crypto::RsaModulusBits::Rsa2048).expect("clé");
        let der = generated.export_pkcs8();
        let pkcs1 = pkcs1_of(der.expose_secret());
        for given in [
            pem("PRIVATE KEY", der.expose_secret()),
            pem("RSA PRIVATE KEY", &pkcs1),
        ] {
            let key = GithubAppKey::parse("123456".into(), &SecretString::new(given).expect("clé"))
                .expect("clé lue");
            assert!(!format!("{key:?}").contains("PRIVATE"));
            let stored = key.to_secret().expect("valeur");
            let value = parse(&stored).expect("JSON");
            // Toujours rangée en PEM PKCS#8, jamais sous la forme saisie
            assert_eq!(
                value["private_key"].as_str(),
                Some(pem("PRIVATE KEY", der.expose_secret()).as_str())
            );
            let again = GithubAppKey::from_secret(&stored).expect("relue");
            assert_eq!(again.app_id, "123456");
            assert_eq!(
                again
                    .signing_key()
                    .expect("clé de signature")
                    .sign_rs256(b"lyxal")
                    .expect("signature"),
                generated.sign_rs256(b"lyxal").expect("signature")
            );
        }
        let mut corrupted = pkcs1.clone();
        let middle = corrupted.len() / 2;
        corrupted[middle] ^= 0xff;
        for refused in [
            "-----BEGIN RSA PRIVATE KEY-----\nMIIB\n-----END RSA PRIVATE KEY-----\n".to_string(),
            pem("RSA PRIVATE KEY", &corrupted),
            "pas une clé".to_string(),
            "x".repeat(SERVICE_ACCOUNT_MAX_BYTES + 1),
        ] {
            let error =
                GithubAppKey::parse("1".into(), &SecretString::new(refused).expect("texte"))
                    .expect_err("refusée");
            assert_eq!(error.code(), "CONNECT_APP_KEY_INVALID");
        }
    }

    #[test]
    fn app_signing_keys_are_imported_kept_in_pkcs8_and_hidden() {
        use base64::Engine;
        let generated =
            RsaSigningKey::generate(lyxal_crypto::RsaModulusBits::Rsa2048).expect("clé");
        let der = generated.export_pkcs8();
        let pem = format!(
            "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
            base64::engine::general_purpose::STANDARD.encode(der.expose_secret())
        );
        let key = AppSigningKey::parse(&SecretString::new(pem).expect("clé")).expect("clé lue");
        assert_eq!(format!("{key:?}"), "AppSigningKey([REDACTED])");
        let stored = key.to_secret().expect("valeur");
        let again = AppSigningKey::from_secret(&stored).expect("relue");
        // La clé relue signe comme la clé d'origine, et sa clé publique vérifie
        let signature = again
            .signing_key()
            .expect("clé de signature")
            .sign_rs256(b"lyxal")
            .expect("signature");
        assert!(generated
            .public_key()
            .verify_rs256(b"lyxal", &signature)
            .expect("vérification"));
        for refused in [
            "pas une clé".to_string(),
            "-----BEGIN RSA PRIVATE KEY-----\nMIIB\n-----END RSA PRIVATE KEY-----\n".to_string(),
            "x".repeat(SERVICE_ACCOUNT_MAX_BYTES + 1),
        ] {
            let error = AppSigningKey::parse(&SecretString::new(refused).expect("texte"))
                .expect_err("refusée");
            assert_eq!(error.code(), "CONNECT_SIGNING_KEY_INVALID");
        }
        let error = AppSigningKey::from_secret(
            &SecretBytes::new(br#"{"autre":1}"#.to_vec()).expect("valeur"),
        )
        .expect_err("hors format");
        assert_eq!(error.code(), "CONNECT_SECRET_UNAVAILABLE");
    }

    #[test]
    fn service_account_keys_are_checked_kept_and_hidden() {
        use base64::Engine;
        let der = RsaSigningKey::generate(lyxal_crypto::RsaModulusBits::Rsa2048)
            .expect("clé")
            .export_pkcs8();
        let pem = format!(
            "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
            base64::engine::general_purpose::STANDARD.encode(der.expose_secret())
        );
        let file = json!({
            "type": "service_account",
            "client_email": " robot@projet.iam.gserviceaccount.com ",
            "private_key_id": "k1",
            "private_key": pem,
            "token_uri": "https://ailleurs.test/token"
        })
        .to_string();
        let key =
            ServiceAccountKey::parse(&SecretString::new(file).expect("fichier")).expect("clé lue");
        // Lue telle quelle : la validation et le nettoyage appartiennent au Core
        assert_eq!(key.client_email, " robot@projet.iam.gserviceaccount.com ");
        assert_eq!(key.key_id.as_deref(), Some("k1"));
        let shown = format!("{key:?}");
        assert!(
            shown.contains("[REDACTED]") && !shown.contains("PRIVATE"),
            "{shown}"
        );
        let stored = key.to_secret().expect("valeur");
        let text = std::str::from_utf8(stored.expose_secret()).expect("texte");
        assert!(!text.contains("token_uri"));
        let again = ServiceAccountKey::from_secret(&stored).expect("relue");
        assert_eq!(again.client_email, key.client_email);
        assert!(again.signing_key().is_ok());
        for refused in [
            "{}".to_string(),
            "pas du JSON".to_string(),
            json!({ "type": "authorized_user", "client_email": "a@b.c", "private_key": "x" })
                .to_string(),
            json!({ "type": "service_account", "client_email": "a@b.c", "private_key": "x" })
                .to_string(),
            "x".repeat(SERVICE_ACCOUNT_MAX_BYTES + 1),
        ] {
            let error = ServiceAccountKey::parse(&SecretString::new(refused).expect("texte"))
                .expect_err("refusée");
            assert_eq!(error.code(), "CONNECT_SERVICE_ACCOUNT_INVALID");
        }
        assert!(ServiceAccountKey::from_secret(&bytes(r#"{"client_email":"a@b.c"}"#)).is_err());
    }
}
