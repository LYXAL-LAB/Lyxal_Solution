//! Description de requête rendue par la fonction de requête d'un connecteur (plan §7.2) et son
//! contrôle champ par champ avant tout envoi : méthode sur liste fermée, chemin en segments
//! (jamais un hôte), paramètres et en-têtes bornés, en-têtes réservés refusés, un seul genre de
//! corps, moyen d'authentification désigné par son nom. Toute autre clé, ou une valeur hors
//! forme, donne `CONNECT_REQUEST_INVALID` : rien n'est envoyé.

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD_NO_PAD;
use base64::Engine;
use serde_json::Value;

use crate::error::{ConnectError, ConnectResult, REQUEST_INVALID};
use crate::schemes;

/// Méthodes permises.
pub const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];
/// En-têtes refusés (le transport ou le moyen d'authentification les pose).
pub const RESERVED_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "te",
    "upgrade",
];
/// Segments de chemin au plus.
pub const MAX_PATH_SEGMENTS: usize = 32;
/// Octets au plus d'un segment de chemin.
pub const MAX_SEGMENT_BYTES: usize = 1024;
/// Paramètres de requête au plus.
pub const MAX_QUERY_PARAMS: usize = 64;
/// En-têtes au plus.
pub const MAX_HEADERS: usize = 32;
/// Octets au plus des paramètres, et des en-têtes.
pub const MAX_QUERY_OR_HEADER_BYTES: usize = 8 * 1024;
/// Octets au plus d'un corps.
pub const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

/// Corps d'une requête (un seul genre).
#[derive(Debug, Clone, PartialEq)]
pub enum RequestBody {
    /// Corps JSON.
    Json(Value),
    /// Formulaire `application/x-www-form-urlencoded`.
    Form(BTreeMap<String, String>),
    /// Texte, avec son type de contenu.
    Text {
        /// Texte.
        text: String,
        /// Type de contenu.
        content_type: String,
    },
    /// Octets (décodés du base64), avec leur type de contenu.
    Bytes {
        /// Octets.
        bytes: Vec<u8>,
        /// Type de contenu.
        content_type: String,
    },
    /// Valeur à encoder par un encodeur nommé de la liste fermée (`mime_base64url`).
    Encoded {
        /// Encodeur.
        encoder: String,
        /// Valeur.
        value: Value,
    },
}

/// Ce que Rust sait de la connexion pour contrôler une description.
#[derive(Debug, Clone, Copy)]
pub struct RequestRules<'a> {
    /// Façon d'appliquer le secret de la connexion (`apply` de ses données : `bearer`…).
    pub apply: &'a str,
    /// En-tête où le moyen d'authentification met le secret (`api_key_header`), refusé à la
    /// fonction de requête.
    pub secret_header: Option<&'a str>,
}

/// Description de requête contrôlée.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestDescription {
    /// Méthode HTTP.
    pub method: String,
    /// Segments du chemin, relatifs à l'adresse de base déclarée (encodés par le transport).
    pub path: Vec<String>,
    /// Paramètres de requête (un nom peut revenir pour une liste).
    pub query: Vec<(String, String)>,
    /// En-têtes, noms en minuscules.
    pub headers: Vec<(String, String)>,
    /// Corps.
    pub body: Option<RequestBody>,
    /// Vrai si le secret de la connexion doit être appliqué ; faux pour `auth: "none"`.
    pub authenticated: bool,
}

fn invalid(detail: impl Into<String>) -> ConnectError {
    ConnectError::refused(REQUEST_INVALID, detail)
}

fn string<'a>(value: &'a Value, field: &str) -> ConnectResult<&'a str> {
    value
        .as_str()
        .ok_or_else(|| invalid(format!("{field} : chaîne attendue")))
}

fn header_name_valid(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || b"!#$%&'*+-.^_`|~".contains(&b)
        })
}

fn header_value_valid(value: &str) -> bool {
    value
        .bytes()
        .all(|b| b == b'\t' || (0x20..0x7f).contains(&b))
}

impl RequestDescription {
    /// Contrôle la valeur rendue par une fonction de requête (JSON de la base).
    pub fn parse(value: &Value, rules: &RequestRules<'_>) -> ConnectResult<Self> {
        let object = value.as_object().ok_or_else(|| invalid("objet attendu"))?;
        if let Some(key) = object.keys().find(|k| {
            !matches!(
                k.as_str(),
                "method" | "path" | "query" | "headers" | "body" | "auth"
            )
        }) {
            return Err(invalid(format!("clé inconnue : {key}")));
        }
        let method = string(object.get("method").unwrap_or(&Value::Null), "method")?;
        if !METHODS.contains(&method) {
            return Err(invalid("method hors liste"));
        }
        let path = Self::path(object.get("path"))?;
        let query = Self::query(object.get("query"))?;
        let headers = Self::headers(object.get("headers"), rules)?;
        let body = match object.get("body") {
            None | Some(Value::Null) => None,
            Some(body) => Some(Self::body(body)?),
        };
        let auth = string(object.get("auth").unwrap_or(&Value::Null), "auth")?;
        let authenticated = match auth {
            "none" => false,
            "default" => true,
            named if named == rules.apply => true,
            _ => return Err(invalid("auth : default, none ou le moyen de la connexion")),
        };
        Ok(Self {
            method: method.to_string(),
            path,
            query,
            headers,
            body,
            authenticated,
        })
    }

    fn path(value: Option<&Value>) -> ConnectResult<Vec<String>> {
        let segments = value
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("path : liste de segments attendue"))?;
        if segments.len() > MAX_PATH_SEGMENTS {
            return Err(invalid("path : trop de segments"));
        }
        segments
            .iter()
            .map(|segment| {
                let text = string(segment, "path")?;
                if text.is_empty()
                    || text == "."
                    || text == ".."
                    || text.len() > MAX_SEGMENT_BYTES
                    || text.chars().any(char::is_control)
                {
                    return Err(invalid("path : segment refusé"));
                }
                Ok(text.to_string())
            })
            .collect()
    }

    fn query(value: Option<&Value>) -> ConnectResult<Vec<(String, String)>> {
        let Some(value) = value.filter(|v| !v.is_null()) else {
            return Ok(Vec::new());
        };
        let object = value
            .as_object()
            .ok_or_else(|| invalid("query : objet attendu"))?;
        let mut pairs = Vec::new();
        for (name, item) in object {
            match item {
                Value::String(text) => pairs.push((name.clone(), text.clone())),
                Value::Array(items) => {
                    for item in items {
                        pairs.push((name.clone(), string(item, "query")?.to_string()));
                    }
                }
                _ => return Err(invalid("query : chaîne ou liste de chaînes attendue")),
            }
        }
        let bytes: usize = pairs.iter().map(|(n, v)| n.len() + v.len()).sum();
        if pairs.len() > MAX_QUERY_PARAMS || bytes > MAX_QUERY_OR_HEADER_BYTES {
            return Err(invalid("query : trop de paramètres"));
        }
        Ok(pairs)
    }

    fn headers(
        value: Option<&Value>,
        rules: &RequestRules<'_>,
    ) -> ConnectResult<Vec<(String, String)>> {
        let Some(value) = value.filter(|v| !v.is_null()) else {
            return Ok(Vec::new());
        };
        let object = value
            .as_object()
            .ok_or_else(|| invalid("headers : objet attendu"))?;
        if object.len() > MAX_HEADERS {
            return Err(invalid("headers : trop d'en-têtes"));
        }
        let mut headers = Vec::new();
        let mut bytes = 0;
        for (name, item) in object {
            let text = string(item, "headers")?;
            if !header_name_valid(name) || !header_value_valid(text) {
                return Err(invalid("headers : nom ou valeur refusé"));
            }
            if RESERVED_HEADERS.contains(&name.as_str())
                || rules
                    .secret_header
                    .is_some_and(|secret| secret.eq_ignore_ascii_case(name))
            {
                return Err(invalid(format!("headers : en-tête réservé {name}")));
            }
            bytes += name.len() + text.len();
            headers.push((name.clone(), text.to_string()));
        }
        if bytes > MAX_QUERY_OR_HEADER_BYTES {
            return Err(invalid("headers : trop volumineux"));
        }
        Ok(headers)
    }

    fn body(value: &Value) -> ConnectResult<RequestBody> {
        let object = value
            .as_object()
            .ok_or_else(|| invalid("body : objet attendu"))?;
        let keys: Vec<&str> = object.keys().map(String::as_str).collect();
        let content_type = || {
            object
                .get("content_type")
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty() && header_value_valid(t))
                .map(str::to_string)
                .ok_or_else(|| invalid("body : content_type attendu"))
        };
        let body = match keys.as_slice() {
            ["json"] => RequestBody::Json(object["json"].clone()),
            ["form"] => {
                let form = object["form"]
                    .as_object()
                    .ok_or_else(|| invalid("body.form : objet attendu"))?;
                let mut fields = BTreeMap::new();
                for (name, item) in form {
                    fields.insert(name.clone(), string(item, "body.form")?.to_string());
                }
                RequestBody::Form(fields)
            }
            ["content_type", "text"] | ["text", "content_type"] => RequestBody::Text {
                text: string(&object["text"], "body.text")?.to_string(),
                content_type: content_type()?,
            },
            ["base64", "content_type"] | ["content_type", "base64"] => RequestBody::Bytes {
                // Remplissage facultatif, comme la règle base64 du Core des données d'entrée
                bytes: STANDARD_NO_PAD
                    .decode(string(&object["base64"], "body.base64")?.trim_end_matches('='))
                    .map_err(|_| invalid("body.base64 : base64 invalide"))?,
                content_type: content_type()?,
            },
            ["encoder", "value"] | ["value", "encoder"] => {
                let encoder = string(&object["encoder"], "body.encoder")?;
                if !schemes::ENCODER.contains(&encoder) {
                    return Err(invalid("body.encoder : encodeur inconnu du binaire"));
                }
                RequestBody::Encoded {
                    encoder: encoder.to_string(),
                    value: object["value"].clone(),
                }
            }
            _ => return Err(invalid("body : un seul genre de corps")),
        };
        let size = match &body {
            RequestBody::Json(json) | RequestBody::Encoded { value: json, .. } => {
                serde_json::to_vec(json)
                    .map_err(|_| invalid("body : JSON illisible"))?
                    .len()
            }
            RequestBody::Form(fields) => fields.iter().map(|(k, v)| k.len() + v.len()).sum(),
            RequestBody::Text { text, .. } => text.len(),
            RequestBody::Bytes { bytes, .. } => bytes.len(),
        };
        if size > MAX_BODY_BYTES {
            return Err(invalid("body : trop volumineux"));
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const RULES: RequestRules<'static> = RequestRules {
        apply: "api_key_header",
        secret_header: Some("x-echo-key"),
    };

    fn refused(value: Value) -> String {
        match RequestDescription::parse(&value, &RULES) {
            Err(ConnectError::Refused { code, detail }) => {
                assert_eq!(code, REQUEST_INVALID);
                detail
            }
            other => panic!("refus attendu : {other:?}"),
        }
    }

    #[test]
    fn accepts_the_contract() {
        let parsed = RequestDescription::parse(
            &json!({
                "method": "POST",
                "path": ["channels", "général", "messages"],
                "query": { "limit": "20", "tag": ["a", "b"] },
                "headers": { "content-type": "application/json" },
                "body": { "json": { "text": "Bonjour" } },
                "auth": "default"
            }),
            &RULES,
        )
        .expect("description acceptée");
        assert_eq!(parsed.path, vec!["channels", "général", "messages"]);
        assert_eq!(parsed.query.len(), 3);
        assert!(parsed.authenticated);
        assert_eq!(
            parsed.body,
            Some(RequestBody::Json(json!({ "text": "Bonjour" })))
        );
        let none = RequestDescription::parse(
            &json!({ "method": "GET", "path": [], "auth": "none" }),
            &RULES,
        )
        .expect("sans authentification");
        assert!(!none.authenticated && none.body.is_none());
        let named = RequestDescription::parse(
            &json!({ "method": "GET", "path": ["x"], "auth": "api_key_header",
                     "body": { "base64": "AQID", "content_type": "application/octet-stream" } }),
            &RULES,
        )
        .expect("moyen nommé");
        assert_eq!(
            named.body,
            Some(RequestBody::Bytes {
                bytes: vec![1, 2, 3],
                content_type: "application/octet-stream".into()
            })
        );
    }

    #[test]
    fn refuses_out_of_contract() {
        refused(json!({ "method": "TRACE", "path": [], "auth": "default" }));
        refused(json!({ "method": "GET", "path": ["..", "admin"], "auth": "default" }));
        refused(json!({ "method": "GET", "path": "/admin", "auth": "default" }));
        refused(json!({ "method": "GET", "path": [], "auth": "default", "host": "evil.test" }));
        assert!(
            refused(json!({ "method": "GET", "path": [], "auth": "default",
                                "headers": { "authorization": "Bearer x" } }))
            .contains("authorization")
        );
        refused(json!({ "method": "GET", "path": [], "auth": "default",
                        "headers": { "x-echo-key": "vol" } }));
        refused(json!({ "method": "GET", "path": [], "auth": "default",
                        "headers": { "X-Upper": "x" } }));
        refused(json!({ "method": "GET", "path": [], "auth": "default",
                        "headers": { "x-a": "ligne\r\nInjectée: 1" } }));
        refused(json!({ "method": "POST", "path": [], "auth": "default",
                        "body": { "json": {}, "text": "x" } }));
        refused(json!({ "method": "POST", "path": [], "auth": "default",
                        "body": { "encoder": "inconnu", "value": {} } }));
        refused(json!({ "method": "GET", "path": [], "auth": "bearer" }));
        refused(json!({ "method": "GET", "path": [], "auth": "default", "query": { "a": 1 } }));
        let many: serde_json::Map<String, Value> =
            (0..65).map(|i| (format!("p{i}"), json!("x"))).collect();
        refused(json!({ "method": "GET", "path": [], "auth": "default", "query": many }));
        let big = "x".repeat(MAX_BODY_BYTES + 1);
        refused(json!({ "method": "POST", "path": [], "auth": "default",
                        "body": { "text": big, "content_type": "text/plain" } }));
    }
}
