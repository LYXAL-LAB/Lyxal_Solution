//! Description de requête rendue par une fonction de requête (déclarée du module ou propre du
//! connecteur, CONNECTORS.md) et son contrôle champ par champ avant tout envoi : méthode sur
//! liste fermée, chemin en segments (jamais un hôte) ou adresse d'une page suivante (`url` :
//! complète en HTTPS, son hôte contrôlé comme celui de l'adresse de base, ou chemin absolu
//! « /… » rendu complet par le transport sur l'adresse de base), adresse de base propre à
//! l'opération (`base_url`, HTTPS, autre hôte déclaré du connecteur : API Google servies chacune
//! par son hôte, PR V1-3), paramètres et en-têtes
//! bornés, en-têtes réservés refusés, en-têtes JSON sérialisés ici (`json_headers`, décision
//! L45), un seul genre de corps, moyen d'authentification désigné par son nom. Toute autre clé,
//! ou une valeur hors forme, donne `CONNECT_REQUEST_INVALID` : rien n'est envoyé.

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD_NO_PAD;
use base64::Engine;
use serde_json::Value;

use crate::body_key::BodyKey;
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
/// Octets au plus d'une adresse complète de page suivante.
pub const MAX_URL_BYTES: usize = 8 * 1024;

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
    /// En-têtes où le moyen d'authentification met le secret (`api_key_header`,
    /// `composite_key`, `aws_sigv4`), refusés à la fonction de requête.
    pub secret_headers: &'a [&'a str],
    /// Champs du corps où Rust pose les parties saisies (`body_key`) : la requête authentifiée a
    /// un corps de la forme déclarée, et aucune ne porte ces noms dans son adresse ni son corps.
    pub body_key: Option<&'a BodyKey>,
}

/// Description de requête contrôlée.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestDescription {
    /// Méthode HTTP.
    pub method: String,
    /// Segments du chemin, relatifs à l'adresse de base déclarée (encodés par le transport).
    pub path: Vec<String>,
    /// Barre oblique finale après le dernier segment (chemin non vide, jamais avec `url`) :
    /// chemins de Django REST Framework (RNB), qui redirigent sans elle.
    pub trailing_slash: bool,
    /// Adresse d'une page suivante (`next_url`, `link_header`) à la place du chemin et des
    /// paramètres : complète (HTTPS, hôte contrôlé par le transport comme celui de l'adresse de
    /// base), ou chemin absolu « /… » (Bridge) que le transport rend complet sur l'hôte de
    /// l'adresse de base ([`RequestDescription::relative_url`]).
    pub url: Option<String>,
    /// Adresse de base propre à l'opération (HTTPS, hôte déclaré du connecteur, contrôlé par le
    /// transport comme celui de l'adresse de base) à la place de celle du connecteur : les
    /// segments et les paramètres s'y ajoutent. Jamais avec une adresse `url` complète.
    pub base_url: Option<String>,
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
                "method"
                    | "path"
                    | "trailing_slash"
                    | "url"
                    | "base_url"
                    | "query"
                    | "headers"
                    | "json_headers"
                    | "body"
                    | "auth"
            )
        }) {
            return Err(invalid(format!("clé inconnue : {key}")));
        }
        let method = string(object.get("method").unwrap_or(&Value::Null), "method")?;
        if !METHODS.contains(&method) {
            return Err(invalid("method hors liste"));
        }
        let url = match object.get("url") {
            None | Some(Value::Null) => None,
            Some(url) => Some(Self::next_url(url)?),
        };
        let base_url = match object.get("base_url") {
            None | Some(Value::Null) => None,
            Some(base) => Some(Self::url(base, "base_url")?),
        };
        if url.as_deref().is_some_and(|url| !url.starts_with('/')) && base_url.is_some() {
            return Err(invalid("url : pas de base_url avec une adresse complète"));
        }
        let (path, query) = if url.is_some() {
            let empty = |value: Option<&Value>| match value {
                None | Some(Value::Null) => true,
                Some(Value::Array(items)) => items.is_empty(),
                Some(Value::Object(fields)) => fields.is_empty(),
                Some(_) => false,
            };
            if !empty(object.get("path")) || !empty(object.get("query")) {
                return Err(invalid("url : ni path ni query avec une adresse complète"));
            }
            (Vec::new(), Vec::new())
        } else {
            (
                Self::path(object.get("path"))?,
                Self::query(object.get("query"))?,
            )
        };
        let trailing_slash = match object.get("trailing_slash") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(flag)) => *flag,
            Some(_) => return Err(invalid("trailing_slash : booléen attendu")),
        };
        if trailing_slash && (url.is_some() || path.is_empty()) {
            return Err(invalid(
                "trailing_slash : chemin non vide, jamais avec une adresse complète",
            ));
        }
        let mut headers = Self::headers(object.get("headers"), rules)?;
        Self::json_headers(object.get("json_headers"), rules, &mut headers)?;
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
        if let Some(key) = rules.body_key {
            Self::body_key(key, authenticated, url.as_deref(), &query, body.as_ref())?;
        }
        Ok(Self {
            method: method.to_string(),
            path,
            trailing_slash,
            url,
            base_url,
            query,
            headers,
            body,
            authenticated,
        })
    }

    /// Requête d'un moyen `body_key` : corps de la forme déclarée, sans les noms réservés aux
    /// parties saisies (membres à crochets compris). Une requête sans authentification n'est tenue
    /// qu'aux noms réservés.
    fn body_key(
        key: &BodyKey,
        authenticated: bool,
        url: Option<&str>,
        query: &[(String, String)],
        body: Option<&RequestBody>,
    ) -> ConnectResult<()> {
        let taken = |field: &str| key.reserves(field);
        let members = |value: &Value| {
            value
                .as_object()
                .map(|m| m.keys().any(|field| taken(field)))
        };
        // Corps de la forme attendue ; nom réservé porté par le corps
        let (shaped, named) = match body {
            Some(RequestBody::Form(fields)) => (!key.json, fields.keys().any(|field| taken(field))),
            Some(RequestBody::Encoded { encoder, value }) => (
                !key.json && encoder == "form_brackets",
                members(value).unwrap_or(false),
            ),
            Some(RequestBody::Json(value)) => {
                let found = members(value);
                (key.json && found.is_some(), found.unwrap_or(false))
            }
            _ => (false, false),
        };
        let in_url = url
            .and_then(|url| url.split_once('?'))
            .is_some_and(|(_, pairs)| {
                form_urlencoded::parse(pairs.as_bytes()).any(|(field, _)| taken(&field))
            });
        if named || in_url || query.iter().any(|(field, _)| taken(field)) {
            return Err(invalid("champ réservé à la clé de la connexion"));
        }
        if authenticated && !shaped {
            return Err(invalid(
                "body : formulaire ou objet JSON attendu par le moyen body_key",
            ));
        }
        Ok(())
    }

    /// Vrai si l'adresse de la page suivante est un chemin absolu, à rendre complet sur
    /// l'adresse de base.
    pub fn relative_url(&self) -> bool {
        self.url.as_deref().is_some_and(|url| url.starts_with('/'))
    }

    /// Adresse d'une page suivante : complète, ou chemin absolu « /… ». Un chemin absolu ne
    /// désigne jamais un hôte : ni « // », ni barre oblique inversée (lue comme une barre
    /// oblique par l'analyse d'une adresse HTTPS).
    fn next_url(value: &Value) -> ConnectResult<String> {
        let text = string(value, "url")?;
        if !text.starts_with('/') {
            return Self::url(value, "url");
        }
        let ok = text.len() <= MAX_URL_BYTES
            && !text.starts_with("//")
            && !text.contains('\\')
            && !text.chars().any(|c| c.is_control() || c.is_whitespace());
        if !ok {
            return Err(invalid("url : chemin absolu refusé"));
        }
        Ok(text.to_string())
    }

    fn url(value: &Value, field: &str) -> ConnectResult<String> {
        let text = string(value, field)?;
        let ok = text.len() <= MAX_URL_BYTES
            && text
                .get(..8)
                .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
            && !text.chars().any(|c| c.is_control() || c.is_whitespace());
        if !ok {
            return Err(invalid(format!("{field} : adresse HTTPS attendue")));
        }
        Ok(text.to_string())
    }

    /// En-têtes JSON (décision L45) : chaque objet sérialisé en JSON compact, caractères hors
    /// ASCII échappés (`\uXXXX`), puis contrôlé comme un en-tête ordinaire.
    fn json_headers(
        value: Option<&Value>,
        rules: &RequestRules<'_>,
        headers: &mut Vec<(String, String)>,
    ) -> ConnectResult<()> {
        let Some(value) = value.filter(|v| !v.is_null()) else {
            return Ok(());
        };
        let object = value
            .as_object()
            .ok_or_else(|| invalid("json_headers : objet attendu"))?;
        let mut serialized = serde_json::Map::new();
        for (name, item) in object {
            if !item.is_object() {
                return Err(invalid("json_headers : objets attendus"));
            }
            let json = serde_json::to_string(item)
                .map_err(|_| invalid("json_headers : JSON illisible"))?;
            serialized.insert(name.clone(), Value::String(ascii_json(&json)));
        }
        let mut extra = Self::headers(Some(&Value::Object(serialized)), rules)?;
        if extra
            .iter()
            .any(|(name, _)| headers.iter().any(|(other, _)| other == name))
        {
            return Err(invalid("json_headers : en-tête déjà donné"));
        }
        headers.append(&mut extra);
        let bytes: usize = headers.iter().map(|(n, v)| n.len() + v.len()).sum();
        if headers.len() > MAX_HEADERS || bytes > MAX_QUERY_OR_HEADER_BYTES {
            return Err(invalid("headers : trop volumineux"));
        }
        Ok(())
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
                    .secret_headers
                    .iter()
                    .any(|secret| secret.eq_ignore_ascii_case(name))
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

/// JSON aux caractères hors ASCII échappés en `\uXXXX` (paires de substitution UTF-16) :
/// valeur d'en-tête HTTP (Dropbox-API-Arg…) toujours ASCII, toujours JSON valide.
fn ascii_json(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const RULES: RequestRules<'static> = RequestRules {
        apply: "api_key_header",
        secret_headers: &["x-echo-key"],
        body_key: None,
    };

    #[test]
    fn body_keys_need_their_body_and_reserve_their_names() {
        let key = |json: bool| BodyKey {
            json,
            fields: BTreeMap::from([("AccessToken".to_string(), "access_token".to_string())]),
        };
        let (form, json) = (key(false), key(true));
        let parse = |value: Value, key: &BodyKey| {
            RequestDescription::parse(
                &value,
                &RequestRules {
                    apply: "body_key",
                    secret_headers: &[],
                    body_key: Some(key),
                },
            )
        };
        let post = |body: Value| json!({ "method": "POST", "path": ["x"], "auth": "default", "body": body });
        for (body, key) in [
            (json!({ "form": {} }), &form),
            (json!({ "form": { "cours": "1" } }), &form),
            (
                json!({ "encoder": "form_brackets", "value": { "cours": [1] } }),
                &form,
            ),
            (json!({ "json": {} }), &json),
            (json!({ "json": { "Page": { "AccessToken": 1 } } }), &json),
        ] {
            assert!(parse(post(body), key).is_ok());
        }
        assert!(parse(
            json!({ "method": "GET", "path": ["x"], "auth": "none" }),
            &json
        )
        .is_ok());
        for (refused, key) in [
            (
                json!({ "method": "GET", "path": ["x"], "auth": "default" }),
                &form,
            ),
            (
                json!({ "method": "POST", "path": ["x"], "auth": "body_key" }),
                &json,
            ),
            (post(json!({ "json": { "cours": 1 } })), &form),
            (post(json!({ "form": { "cours": "1" } })), &json),
            (post(json!({ "json": [1] })), &json),
            (post(json!({ "json": { "AccessToken": "x" } })), &json),
            (post(json!({ "form": { "AccessToken": "x" } })), &form),
            (
                post(json!({ "encoder": "form_brackets", "value": { "AccessToken": ["x"] } })),
                &form,
            ),
            (
                json!({ "method": "POST", "path": ["x"], "auth": "default",
                        "query": { "AccessToken": "x" }, "body": { "json": {} } }),
                &json,
            ),
            (
                json!({ "method": "POST", "url": "https://api.test/x?a=1&Access%54oken=x",
                        "auth": "default", "body": { "json": {} } }),
                &json,
            ),
            (
                json!({ "method": "GET", "path": ["x"], "auth": "none", "query": { "AccessToken": "x" } }),
                &form,
            ),
        ] {
            assert!(parse(refused.clone(), key).is_err(), "{refused}");
        }
    }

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
        let next = RequestDescription::parse(
            &json!({ "method": "GET", "url": "https://api.test/v1/items?page=2", "headers": {}, "auth": "default" }),
            &RULES,
        )
        .expect("adresse complète");
        assert_eq!(
            next.url.as_deref(),
            Some("https://api.test/v1/items?page=2")
        );
        assert!(next.path.is_empty() && next.query.is_empty() && !next.trailing_slash);
        assert!(!next.relative_url());
        // Chemin absolu d'une page suivante (Bridge), avec ou sans adresse de base propre
        let relative = RequestDescription::parse(
            &json!({ "method": "GET", "url": "/v3/items?after=abc&limit=2", "auth": "default" }),
            &RULES,
        )
        .expect("chemin absolu");
        assert!(relative.relative_url() && relative.base_url.is_none());
        let relative = RequestDescription::parse(
            &json!({ "method": "GET", "url": "/v4/items?page=2", "base_url": "https://sheets.api.test/v4", "auth": "default" }),
            &RULES,
        )
        .expect("chemin absolu sur une adresse de base propre");
        assert!(relative.relative_url() && relative.base_url.is_some());
        let slash = RequestDescription::parse(
            &json!({ "method": "GET", "path": ["api", "alpha", "buildings"], "trailing_slash": true, "auth": "default" }),
            &RULES,
        )
        .expect("barre oblique finale");
        assert!(slash.trailing_slash && slash.path == vec!["api", "alpha", "buildings"]);
        let other = RequestDescription::parse(
            &json!({ "method": "GET", "base_url": "https://sheets.api.test/v4", "path": ["spreadsheets", "s 1"],
                     "query": { "ranges": "A1" }, "auth": "default" }),
            &RULES,
        )
        .expect("adresse de base propre");
        assert_eq!(
            other.base_url.as_deref(),
            Some("https://sheets.api.test/v4")
        );
        assert_eq!(
            other.path,
            vec!["spreadsheets".to_string(), "s 1".to_string()]
        );
        assert!(other.url.is_none());
        let arg = RequestDescription::parse(
            &json!({ "method": "POST", "path": ["files", "download"], "auth": "default",
                     "json_headers": { "dropbox-api-arg": { "path": "/Devis été.pdf" } } }),
            &RULES,
        )
        .expect("en-tête JSON");
        assert_eq!(
            arg.headers,
            vec![(
                "dropbox-api-arg".to_string(),
                r#"{"path":"/Devis \u00e9t\u00e9.pdf"}"#.to_string()
            )]
        );
    }

    #[test]
    fn refuses_out_of_contract() {
        refused(json!({ "method": "TRACE", "path": [], "auth": "default" }));
        refused(json!({ "method": "GET", "path": ["..", "admin"], "auth": "default" }));
        // Barre oblique finale : jamais un segment vide, ni sans chemin, ni avec une adresse
        // complète, ni autre chose qu'un booléen
        refused(json!({ "method": "GET", "path": ["a", ""], "auth": "default" }));
        refused(json!({ "method": "GET", "path": [], "trailing_slash": true, "auth": "default" }));
        refused(
            json!({ "method": "GET", "url": "https://api.test/a", "trailing_slash": true, "auth": "default" }),
        );
        refused(
            json!({ "method": "GET", "path": ["a"], "trailing_slash": "oui", "auth": "default" }),
        );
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
        refused(json!({ "method": "GET", "url": "http://api.test/x", "auth": "default" }));
        // Un chemin absolu ne désigne jamais un hôte, et exclut lui aussi path et query
        for url in [
            "//evil.test/x",
            "/\\evil.test/x",
            "/a b",
            "items?page=2",
            "/a\tb",
        ] {
            refused(json!({ "method": "GET", "url": url, "auth": "default" }));
        }
        refused(json!({ "method": "GET", "url": "/v3/items", "path": ["a"], "auth": "default" }));
        refused(
            json!({ "method": "GET", "url": "https://api.test/x", "path": ["a"], "auth": "default" }),
        );
        refused(
            json!({ "method": "GET", "base_url": "http://api.test/v4", "path": [], "auth": "default" }),
        );
        refused(
            json!({ "method": "GET", "base_url": "https://api.test/v4", "url": "https://api.test/x",
                        "auth": "default" }),
        );
        refused(
            json!({ "method": "GET", "base_url": "https://api.test/ v4", "path": [], "auth": "default" }),
        );
        refused(json!({ "method": "GET", "path": [], "auth": "default",
                        "json_headers": { "authorization": { "a": 1 } } }));
        refused(json!({ "method": "GET", "path": [], "auth": "default",
                        "json_headers": { "x-arg": "texte" } }));
        let many: serde_json::Map<String, Value> =
            (0..65).map(|i| (format!("p{i}"), json!("x"))).collect();
        refused(json!({ "method": "GET", "path": [], "auth": "default", "query": many }));
        let big = "x".repeat(MAX_BODY_BYTES + 1);
        refused(json!({ "method": "POST", "path": [], "auth": "default",
                        "body": { "text": big, "content_type": "text/plain" } }));
    }
}
