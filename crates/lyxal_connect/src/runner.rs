//! Appel des fonctions d'un connecteur sous une identité sans droits (décision L29) : fonctions
//! propres d'un paquet (`fn::connect_op_*`) et fonctions déclarées du module
//! (`fn::connect_declared_request`, `fn::connect_declared_response`, décision L33), qui reçoivent
//! en plus la déclaration de l'opération.
//!
//! Constat sur SurrealDB 3.3.4 (PR 1) : un utilisateur de base au rôle VIEWER lit toutes les
//! tables sans leurs permissions, peut écrire dans une table dont les permissions le laissent
//! faire, et `fn::auth_session_valid` le prend pour la session système (ni méthode d'accès ni
//! `$auth`). Retenu à la place, comme le plan le prévoyait en alternative : un **accès
//! d'enregistrement** `lyxal_connect_runner` (`DEFINE ACCESS … TYPE RECORD WITH JWT`), dont
//! l'utilisateur `connect_runner:runner` n'a aucun droit de table : les permissions par ligne et
//! par champ s'appliquent à ses lectures et à ses écritures, et il n'est jamais la session système.
//! Seule exception, la ligne en service de `connect_definition` (lecture de l'empreinte dans
//! l'instruction qui appelle la fonction).
//!
//! La clé de l'accès (HS256) est remise par l'hôte (`RunnerKey`, configuration, la même sur
//! tous les nœuds) ; le jeton est signé par `lyxal_crypto` et renouvelé avant son expiration.
//! Chaque appel est une instruction `SELECT VALUE { result, fingerprint } FROM ONLY {} TIMEOUT …`
//! : la fonction et l'empreinte en service sont lues du même état de la base.
//!
//! Limite constatée sur 3.3.4 (PR 1) : le `TIMEOUT` d'instruction rend bien l'erreur au client
//! d'un serveur distant, mais le serveur continue le calcul d'une boucle pure jusqu'à son terme ;
//! le moteur embarqué (`mem://`) ne l'interrompt pas du tout, et le délai posé ici par `tokio` ne
//! peut pas préempter un calcul qui ne rend jamais la main. D'où la décision L32 : le contrôle
//! ([`crate::ConnectorChecker`]) refuse toute boucle, et le calcul d'une fonction de connecteur
//! reste borné par la taille de ses entrées.

use std::fmt;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_crypto::{sign_hmac_sha256, HmacKey, SecretBytes, SecretString};
use rand_core::{OsRng, RngCore};
use serde_json::{Map, Value};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;
use tokio::sync::Mutex;

use crate::error::{ConnectError, ConnectResult, CONNECTOR_FAILED};
use crate::request::{RequestDescription, RequestRules};

/// Nom de l'accès SurrealDB des fonctions de connecteurs.
pub const RUNNER_ACCESS: &str = "lyxal_connect_runner";
/// Enregistrement (inexistant, sans droit) qui représente l'exécutant.
pub const RUNNER_RECORD: &str = "connect_runner:runner";
/// Délai d'instruction par défaut d'un appel de fonction de connecteur.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(2);
/// Durée de la session de l'exécutant (jeton et `DURATION FOR SESSION`).
const SESSION_SECONDS: u64 = 900;
/// Ancienneté au-delà de laquelle la session est rouverte.
const RENEW_AFTER: Duration = Duration::from_secs(600);
/// Longueur de la clé de l'accès (caractères `A-Z a-z 0-9 _ -`, 192 bits).
const KEY_LEN: usize = 32;
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
/// Fonctions déclarées du module (opérations déclarées, décision L33).
pub const DECLARED_FUNCTIONS: &[&str] = &["connect_declared_request", "connect_declared_response"];
/// Codes que la fonction de réponse d'un connecteur peut rendre (liste fermée, CONNECTORS.md).
pub const RESPONSE_CODES: &[&str] = &[
    "CONNECT_REMOTE_REJECTED",
    "CONNECT_REMOTE_RATE_LIMITED",
    "CONNECT_REMOTE_UNAVAILABLE",
    "CONNECT_REMOTE_AUTH_FAILED",
    "CONNECT_SCOPE_MISSING",
    "CONNECT_RESPONSE_INVALID",
    "CONNECT_INPUT_INVALID",
    // Liste trop longue pour être lue en entier (« qui suis-je » de SumUp)
    "CONNECT_RESPONSE_TOO_LARGE",
    // Curseur d'un déclencheur par interrogation refusé par le fournisseur
    "CONNECT_POLL_CURSOR_INVALID",
];

/// Clé HS256 de l'accès `lyxal_connect_runner` : 32 caractères `A-Z a-z 0-9 _ -`. `Debug`
/// masqué ; jamais journalisée.
pub struct RunnerKey {
    key: SecretString,
}

impl fmt::Debug for RunnerKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RunnerKey([REDACTED])")
    }
}

impl RunnerKey {
    /// Clé tirée par `OsRng` (essais ; une installation la reçoit de sa configuration).
    pub fn generate() -> ConnectResult<Self> {
        let mut bytes = [0u8; KEY_LEN];
        OsRng.fill_bytes(&mut bytes);
        let text: String = bytes
            .iter()
            .map(|b| ALPHABET[usize::from(*b) % ALPHABET.len()] as char)
            .collect();
        Self::from_secret(SecretString::new(text).map_err(crypto)?)
    }

    /// Clé de la configuration de l'hôte ; refusée si elle n'a pas 32 caractères de l'alphabet
    /// (elle est écrite telle quelle dans `DEFINE ACCESS`).
    pub fn from_secret(key: SecretString) -> ConnectResult<Self> {
        let text = key.expose_secret();
        if text.len() != KEY_LEN || !text.bytes().all(|b| ALPHABET.contains(&b)) {
            return Err(ConnectError::refused(
                CONNECTOR_FAILED,
                "clé de l'accès des connecteurs : 32 caractères A-Z a-z 0-9 _ - attendus",
            ));
        }
        Ok(Self { key })
    }

    /// Copie de la clé (une nouvelle `SecretString`, effacée à son tour à la libération).
    pub fn duplicate(&self) -> ConnectResult<Self> {
        Ok(Self {
            key: SecretString::new(self.key.expose_secret().to_string()).map_err(crypto)?,
        })
    }

    fn hmac(&self) -> ConnectResult<HmacKey> {
        let bytes =
            SecretBytes::new(self.key.expose_secret().as_bytes().to_vec()).map_err(crypto)?;
        HmacKey::import(bytes).map_err(crypto)
    }
}

fn crypto(_: lyxal_crypto::CryptoError) -> ConnectError {
    ConnectError::refused(CONNECTOR_FAILED, "clé de l'accès des connecteurs illisible")
}

fn failed(function: &str, reason: &str) -> ConnectError {
    ConnectError::refused(CONNECTOR_FAILED, format!("{function} : {reason}"))
}

/// Nom d'une fonction de connecteur : `connect_op_` puis minuscules, chiffres, `_` ; ou une
/// fonction déclarée du module.
fn function_name_valid(name: &str) -> bool {
    DECLARED_FUNCTIONS.contains(&name)
        || name.len() <= 200
            && name.strip_prefix("connect_op_").is_some_and(|rest| {
                !rest.is_empty()
                    && rest
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            })
}

/// Résultat d'une fonction de connecteur et empreinte de la version en service lue dans la
/// même instruction (`None` si aucune version n'est en service).
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionOutput {
    /// Valeur rendue (JSON).
    pub value: Value,
    /// Empreinte de la version en service.
    pub fingerprint: Option<String>,
}

/// Résultat contrôlé d'une fonction de réponse.
#[derive(Debug, Clone, PartialEq)]
pub enum ResponseOutcome {
    /// `fn::result_ok({ output, next })`.
    Ok {
        /// Sortie rendue à l'appelant.
        output: Value,
        /// Page suivante, remise telle quelle à la fonction de requête.
        next: Option<Value>,
        /// Liste arrêtée avant sa fin : le service refuse de lire plus loin (`max_rank`).
        truncated: bool,
    },
    /// `fn::error_result(code, …)` avec un code de la liste fermée.
    Err {
        /// Code `CONNECT_*` de la liste fermée.
        code: String,
        /// Détail (`provider_code`, `status`, `retry_after`).
        details: Value,
    },
}

impl ResponseOutcome {
    /// Contrôle le résultat d'une fonction de réponse : `fn::result_ok({ output, next })` ou
    /// `fn::error_result` d'un code de la liste fermée ; sinon `CONNECT_CONNECTOR_FAILED`.
    pub fn parse(function: &str, value: &Value) -> ConnectResult<Self> {
        let ok = value.get("ok").and_then(Value::as_bool);
        match ok {
            Some(true) => {
                let data = value
                    .get("data")
                    .and_then(Value::as_object)
                    .ok_or_else(|| failed(function, "résultat sans données"))?;
                if data
                    .keys()
                    .any(|k| !matches!(k.as_str(), "output" | "next" | "truncated"))
                {
                    return Err(failed(function, "résultat hors contrat"));
                }
                Ok(Self::Ok {
                    output: data.get("output").cloned().unwrap_or(Value::Null),
                    next: data.get("next").filter(|n| !n.is_null()).cloned(),
                    truncated: data.get("truncated") == Some(&Value::Bool(true)),
                })
            }
            Some(false) => {
                let error = value.get("error");
                let code = error
                    .and_then(|e| e.get("code"))
                    .and_then(Value::as_str)
                    .filter(|code| RESPONSE_CODES.contains(code))
                    .ok_or_else(|| failed(function, "code d'erreur hors liste"))?;
                Ok(Self::Err {
                    code: code.to_string(),
                    details: error
                        .and_then(|e| e.get("details"))
                        .cloned()
                        .unwrap_or(Value::Null),
                })
            }
            None => Err(failed(function, "ni fn::result_ok ni fn::error_result")),
        }
    }
}

/// Session de l'exécutant : client authentifié et date d'ouverture.
struct RunnerSession {
    client: Surreal<Any>,
    opened: Instant,
}

/// Exécutant des fonctions de connecteurs.
pub struct ConnectorRunner {
    session: Mutex<RunnerSession>,
    key: RunnerKey,
    namespace: String,
    database: String,
    timeout: Duration,
}

impl fmt::Debug for ConnectorRunner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectorRunner")
            .field("namespace", &self.namespace)
            .field("database", &self.database)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl ConnectorRunner {
    /// Définit (ou redéfinit, rejouable) l'accès `lyxal_connect_runner` avec la clé, par la
    /// session système de l'hôte. La même clé doit servir à tous les nœuds.
    pub async fn install_access(system: &Surreal<Any>, key: &RunnerKey) -> ConnectResult<()> {
        // Clé contrôlée par RunnerKey::from_secret (A-Z a-z 0-9 _ -) : aucun caractère à échapper
        let statement = format!(
            "DEFINE ACCESS OVERWRITE {RUNNER_ACCESS} ON DATABASE TYPE RECORD WITH JWT ALGORITHM HS256 KEY '{}' DURATION FOR SESSION {SESSION_SECONDS}s;",
            key.key.expose_secret()
        );
        system
            .query(statement)
            .await
            .and_then(|response| response.check())
            .map(|_| ())
            .map_err(|error| ConnectError::Surreal(error.into()))
    }

    /// Ouvre la session de l'exécutant sur une copie du client (session à part sur la même
    /// connexion : la connexion fixe d'un pool, jamais un client distribué). `timeout` : délai
    /// d'instruction de chaque appel (`DEFAULT_TIMEOUT`).
    pub async fn connect(
        base: &Surreal<Any>,
        key: RunnerKey,
        timeout: Duration,
    ) -> ConnectResult<Self> {
        let mut response = base
            .query("RETURN [session::ns(), session::db()];")
            .await
            .map_err(|error| ConnectError::Surreal(error.into()))?;
        let names: Vec<String> = response
            .take(0)
            .map_err(|error| ConnectError::Surreal(error.into()))?;
        let [namespace, database] = <[String; 2]>::try_from(names)
            .map_err(|_| failed("session", "espace de noms et base introuvables"))?;
        let client = base.clone();
        let runner = Self {
            session: Mutex::new(RunnerSession {
                client,
                opened: Instant::now(),
            }),
            key,
            namespace,
            database,
            timeout,
        };
        {
            let session = runner.session.lock().await;
            runner.authenticate(&session.client).await?;
        }
        Ok(runner)
    }

    fn token(&self) -> ConnectResult<String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| failed("session", "horloge"))?
            .as_secs();
        let claims = serde_json::json!({
            "ns": self.namespace,
            "db": self.database,
            "ac": RUNNER_ACCESS,
            "id": RUNNER_RECORD,
            "iat": now,
            "nbf": now,
            "exp": now + SESSION_SECONDS,
        });
        let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","typ":"JWT"}"#);
        let payload = URL_SAFE_NO_PAD.encode(claims.to_string().as_bytes());
        let signing_input = format!("{header}.{payload}");
        let signature =
            sign_hmac_sha256(&self.key.hmac()?, signing_input.as_bytes()).map_err(crypto)?;
        Ok(format!(
            "{signing_input}.{}",
            URL_SAFE_NO_PAD.encode(signature)
        ))
    }

    async fn authenticate(&self, client: &Surreal<Any>) -> ConnectResult<()> {
        client
            .authenticate(self.token()?)
            .await
            .map(|_| ())
            .map_err(|_| failed("session", "accès lyxal_connect_runner refusé"))
    }

    /// Appelle `fn::<function>($p)` (fonction propre) ou `fn::<function>($op, $p)` (fonction
    /// déclarée du module, `declaration` remise en `$op`) sous l'exécutant, avec le délai
    /// d'instruction, et lit l'empreinte en service de `service` (`<connecteur>@<majeure>`) dans
    /// la même instruction.
    pub async fn call(
        &self,
        function: &str,
        declaration: Option<&Value>,
        argument: Value,
        service: &str,
    ) -> ConnectResult<FunctionOutput> {
        if !function_name_valid(function) {
            return Err(failed(function, "nom de fonction refusé"));
        }
        let declared = DECLARED_FUNCTIONS.contains(&function);
        if declared != declaration.is_some() {
            return Err(failed(
                function,
                "déclaration attendue des seules fonctions déclarées",
            ));
        }
        let call = if declared {
            format!("fn::{function}($op, $p)")
        } else {
            format!("fn::{function}($p)")
        };
        let query = format!(
            "SELECT VALUE {{ result: {call}, fingerprint: (SELECT VALUE fingerprint FROM ONLY connect_definition WHERE service_key = $service LIMIT 1) }} FROM ONLY {{}} TIMEOUT {}ms;",
            self.timeout.as_millis()
        );
        let mut session = self.session.lock().await;
        if session.opened.elapsed() >= RENEW_AFTER {
            self.authenticate(&session.client).await?;
            session.opened = Instant::now();
        }
        let request = session
            .client
            .query(query)
            .bind(("p", argument))
            .bind(("op", declaration.cloned().unwrap_or(Value::Null)))
            .bind(("service", service.to_string()));
        // Garde de ce côté aussi : le délai d'instruction de la base, plus une seconde
        let mut response = tokio::time::timeout(self.timeout + Duration::from_secs(1), request)
            .await
            .map_err(|_| failed(function, "délai dépassé"))?
            .map_err(|_| failed(function, "appel refusé par la base"))?;
        let value: Option<surrealdb::types::Value> = response
            .take(0)
            .map_err(|_| failed(function, "erreur ou délai dépassé dans la fonction"))?;
        let mut object = value
            .map(surrealdb::types::Value::into_json_value)
            .and_then(|v| v.as_object().cloned())
            .ok_or_else(|| failed(function, "aucun résultat"))?;
        Ok(FunctionOutput {
            value: object.remove("result").unwrap_or(Value::Null),
            fingerprint: object
                .remove("fingerprint")
                .and_then(|f| f.as_str().map(str::to_string)),
        })
    }

    /// Fonction de requête d'une opération (déclarée, avec sa `declaration`, ou propre) :
    /// paramètres `{ input, config, account, page, language }` (sans secret ni organisation) ;
    /// rend la description contrôlée et l'empreinte.
    pub async fn request(
        &self,
        function: &str,
        declaration: Option<&Value>,
        service: &str,
        params: Map<String, Value>,
        rules: &RequestRules<'_>,
    ) -> ConnectResult<(RequestDescription, Option<String>)> {
        let output = self
            .call(function, declaration, Value::Object(params), service)
            .await?;
        let description = RequestDescription::parse(&output.value, rules)?;
        Ok((description, output.fingerprint))
    }

    /// Fonction de réponse d'une opération (déclarée, avec sa `declaration`, ou propre) :
    /// paramètres `{ response: { status, headers, body }, input, page, language }` ; rend le
    /// résultat contrôlé et l'empreinte.
    pub async fn response(
        &self,
        function: &str,
        declaration: Option<&Value>,
        service: &str,
        params: Map<String, Value>,
    ) -> ConnectResult<(ResponseOutcome, Option<String>)> {
        let output = self
            .call(function, declaration, Value::Object(params), service)
            .await?;
        Ok((
            ResponseOutcome::parse(function, &output.value)?,
            output.fingerprint,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keys_are_checked_and_redacted() {
        let key = RunnerKey::generate().expect("clé");
        assert_eq!(format!("{key:?}"), "RunnerKey([REDACTED])");
        assert!(RunnerKey::from_secret(SecretString::new("court".into()).expect("s")).is_err());
        assert!(RunnerKey::from_secret(SecretString::new("a'".repeat(16)).expect("s")).is_err());
        assert!(RunnerKey::from_secret(SecretString::new("A".repeat(32)).expect("s")).is_ok());
    }

    #[test]
    fn function_names() {
        assert!(function_name_valid("connect_op_test_echo_v0_ping_response"));
        assert!(function_name_valid("connect_declared_request"));
        assert!(!function_name_valid("connect_declared_other"));
        assert!(!function_name_valid("connect_settings_get"));
        assert!(!function_name_valid("connect_op_x(); DELETE"));
        assert!(!function_name_valid("connect_op_"));
    }

    #[test]
    fn response_outcomes() {
        let ok = ResponseOutcome::parse(
            "f",
            &json!({ "ok": true, "data": { "output": { "id": 1 }, "next": { "cursor": "c" } }, "error": null }),
        )
        .expect("succès");
        assert_eq!(
            ok,
            ResponseOutcome::Ok {
                output: json!({ "id": 1 }),
                next: Some(json!({ "cursor": "c" })),
                truncated: false,
            }
        );
        let err = ResponseOutcome::parse(
            "f",
            &json!({ "ok": false, "data": null, "error": { "code": "CONNECT_REMOTE_RATE_LIMITED", "details": { "retry_after": "3" } } }),
        )
        .expect("erreur de la liste");
        assert!(
            matches!(err, ResponseOutcome::Err { ref code, .. } if code == "CONNECT_REMOTE_RATE_LIMITED")
        );
        for bad in [
            json!({ "ok": false, "error": { "code": "AUTH_PERMISSION_DENIED" } }),
            json!({ "ok": true, "data": { "output": 1, "secret": 2 } }),
            json!({ "output": 1 }),
            json!("texte"),
        ] {
            let error = ResponseOutcome::parse("f", &bad).expect_err("hors contrat");
            assert!(error.is_code(CONNECTOR_FAILED), "{bad}");
        }
    }
}
