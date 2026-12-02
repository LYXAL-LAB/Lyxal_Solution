//! Identifiants d'une connexion, tels qu'ils sont rangés dans `lyxal_secrets` :
//! jetons OAuth (`managed_token`) `{ access_token, refresh_token, token_type, expires_at, scope }`,
//! clé d'API `{ api_key }`, Basic `{ username, password }`, jeton fixe `{ token }`, clé de compte de
//! service `{ client_email, private_key_id, private_key }`. Interne au
//! crate : pas de `Serialize`, `Debug` masqué ; la valeur rangée est une [`SecretBytes`]
//! (effacée à la libération) et chaque jeton lu une [`SecretString`].

use lyxal_crypto::{RsaSigningKey, SecretBytes, SecretString};
use serde_json::{json, Value};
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
}

impl fmt::Debug for StaticCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ApiKey(_) => "StaticCredentials::ApiKey([REDACTED])",
            Self::Basic { .. } => "StaticCredentials::Basic([REDACTED])",
            Self::Bearer(_) => "StaticCredentials::Bearer([REDACTED])",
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
        )
    }

    /// Sorte de la fiche dans `lyxal_secrets` (secret saisi par une personne : journal complet).
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::ApiKey(_) => "api_key",
            Self::Basic { .. } => "password",
            Self::Bearer(_) => "token",
        }
    }

    /// Identifiants lus dans la valeur rangée (`{ api_key }`, `{ username, password }`,
    /// `{ token }`).
    pub(crate) fn from_secret(bytes: &SecretBytes) -> ConnectResult<Self> {
        let value = parse(bytes)?;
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
        })
    }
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
        })
    }

    /// Valeur à ranger dans `lyxal_secrets`.
    pub fn to_secret(&self) -> ConnectResult<SecretBytes> {
        encode(json!({
            "client_email": self.client_email,
            "private_key_id": self.key_id,
            "private_key": self.private_key.expose_secret(),
        }))
    }

    /// Clé de signature RS256 (`lyxal_crypto`, PKCS#8 PEM ou DER, 2048 à 4096 bits).
    pub fn signing_key(&self) -> ConnectResult<RsaSigningKey> {
        let bytes = SecretBytes::new(self.private_key.expose_secret().as_bytes().to_vec())
            .map_err(|_| unavailable("clé privée trop longue"))?;
        RsaSigningKey::import_pkcs8(bytes).map_err(|_| unavailable("clé privée illisible"))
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
