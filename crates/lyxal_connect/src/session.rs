//! Moyens d'authentification du lot M1, côté données du connecteur (`auth` de `connector.json`) :
//!
//! * **gabarit de l'en-tête du jeton** (décision L47) : `token_template` d'un moyen appliqué en
//!   `bearer` (`bearer`, `oauth2_*`, `github_app_installation`, `session`) remplace
//!   `Bearer {token}` dans l'en-tête `authorization` (`Alma-Auth {token}`) ; exactement une
//!   étiquette `{token}` ;
//! * **jeton de session** (`session`, décision L48) : `parts` nomme 1 à 4 valeurs saisies à la
//!   connexion (toutes rangées dans `lyxal_secrets`) ; `login` décrit l'appel de connexion
//!   (`POST`, corps JSON ou formulaire dont les feuilles sont un littéral, `secret.<partie>` ou
//!   `config.<champ>`, en-têtes composés, pointeurs JSON du jeton et de sa durée, durée
//!   supposée et plafond `ttl_seconds`) ; `logout` l'appel de déconnexion fait au mieux à la
//!   suppression de la connexion. Le jeton obtenu s'applique en `bearer` (avec son gabarit) ou
//!   en `api_key_header`.
//!
//! Contrôle de la forme ([`auth_problems`], appelé par `ConnectorPackage::check`) et lecture à
//! l'appel ([`authorization`], [`compose_login`], [`Declared`]). Aucune valeur saisie
//! n'apparaît dans une erreur.

use std::collections::{BTreeMap, BTreeSet};

use lyxal_crypto::{SecretBytes, SecretString};
use serde_json::{Map, Value};

use crate::composite::{self, template_parts};
use crate::error::{
    ConnectError, ConnectResult, DEFINITION_INVALID, REQUEST_INVALID, SECRET_UNAVAILABLE,
};
use crate::package::format::{AuthEntry, SessionLoginEntry};
use crate::package::snake_case;
use crate::request::RESERVED_HEADERS;

/// Parties d'un moyen `session` : au moins, au plus.
pub const PARTS: (usize, usize) = (1, 4);
/// En-têtes composés d'un appel de connexion, au plus.
pub const MAX_LOGIN_HEADERS: usize = 4;
/// Durée supposée d'un jeton de session, en secondes : au moins, au plus.
pub const TTL_SECONDS: (u32, u32) = (60, 86_400);
/// Feuilles au plus du corps d'un appel de connexion.
pub const MAX_BODY_LEAVES: usize = 32;
/// Profondeur au plus du gabarit JSON d'un corps de connexion.
pub const MAX_BODY_DEPTH: usize = 6;
/// Octets au plus d'un pointeur JSON.
const MAX_POINTER_BYTES: usize = 256;

/// Moyens dont le jeton peut s'appliquer en `bearer`.
fn bearer_kind(kind: &str) -> bool {
    matches!(kind, "bearer" | "github_app_installation" | "session") || kind.starts_with("oauth2_")
}

/// Gabarit de l'en-tête du jeton : `None` s'il porte exactement une étiquette `{token}`.
pub fn token_template_problem(template: &str) -> Option<&'static str> {
    match template_parts(template) {
        Ok(found) if found == ["token"] => None,
        Ok(_) => Some("exactement une étiquette {token} attendue"),
        Err(detail) => Some(detail),
    }
}

/// Pointeur JSON non vide (`/access_token`).
fn pointer(text: &str) -> bool {
    text.len() <= MAX_POINTER_BYTES && text.len() > 1 && text.starts_with('/')
}

/// Feuille d'un corps de connexion.
enum Leaf<'a> {
    /// Valeur saisie `secret.<partie>`.
    Secret(&'a str),
    /// Champ `config.<champ>` de la configuration de la connexion.
    Config(&'a str),
    /// Valeur littérale.
    Literal(&'a Value),
}

/// Feuille lue d'une valeur du gabarit ; `Err` : forme refusée. Un objet `{ "$value": x }` est
/// le littéral `x` (texte qui commence par `secret.` ou `config.`).
fn leaf(value: &Value) -> Result<Leaf<'_>, &'static str> {
    match value {
        Value::String(text) => {
            if let Some(name) = text.strip_prefix("secret.") {
                return snake_case(name)
                    .then_some(Leaf::Secret(name))
                    .ok_or("secret.<partie> : nom snake_case attendu");
            }
            if let Some(name) = text.strip_prefix("config.") {
                return snake_case(name)
                    .then_some(Leaf::Config(name))
                    .ok_or("config.<champ> : nom snake_case attendu");
            }
            Ok(Leaf::Literal(value))
        }
        Value::Object(object) => match object.get("$value") {
            Some(literal) if object.len() == 1 && !literal.is_object() && !literal.is_array() => {
                Ok(Leaf::Literal(literal))
            }
            _ => Err("objet { \"$value\": littéral } attendu"),
        },
        Value::Array(_) => Err("liste refusée"),
        _ => Ok(Leaf::Literal(value)),
    }
}

/// Vrai si l'objet est un littéral `{ "$value": x }`.
fn literal_object(object: &Map<String, Value>) -> bool {
    object.contains_key("$value")
}

/// Parties nommées par le gabarit JSON d'un corps (`used`), nombre de feuilles ; `Err` : forme
/// refusée.
fn json_leaves<'a>(
    value: &'a Value,
    depth: usize,
    used: &mut BTreeSet<&'a str>,
    leaves: &mut usize,
) -> Result<(), &'static str> {
    if depth > MAX_BODY_DEPTH {
        return Err("gabarit trop profond");
    }
    match value {
        Value::Object(object) if !literal_object(object) => {
            for (name, inner) in object {
                if name.is_empty() || name.len() > 128 {
                    return Err("nom de champ refusé");
                }
                json_leaves(inner, depth + 1, used, leaves)?;
            }
            Ok(())
        }
        Value::Array(list) => {
            for inner in list {
                json_leaves(inner, depth + 1, used, leaves)?;
            }
            Ok(())
        }
        _ => {
            *leaves += 1;
            if *leaves > MAX_BODY_LEAVES {
                return Err("trop de feuilles");
            }
            if let Leaf::Secret(name) = leaf(value)? {
                used.insert(name);
            }
            Ok(())
        }
    }
}

/// Problèmes de forme de l'appel de connexion d'un moyen `session`.
/// `joined` : parties que nomment les en-têtes joints au jeton (`headers` du moyen), qui
/// comptent comme utilisées.
fn login_problems(
    login: &SessionLoginEntry,
    parts: &[String],
    joined: &BTreeSet<String>,
    refuse: &mut impl FnMut(String),
) {
    let declared: BTreeSet<&str> = parts.iter().map(String::as_str).collect();
    let mut used: BTreeSet<&str> = joined
        .iter()
        .filter_map(|name| declared.get(name.as_str()).copied())
        .collect();
    let get = login.method.as_deref() == Some("GET");
    if !matches!(login.method.as_deref(), None | Some("POST" | "GET")) {
        refuse("login.method : POST ou GET".to_string());
    }
    if get {
        // Valeurs saisies dans les en-têtes seulement : jamais dans l'adresse, qui finit dans
        // les journaux d'accès
        if login.body.is_some() {
            refuse("login.body : refusé en GET".to_string());
        }
        if login.url.contains(['?', '#'])
            || parts
                .iter()
                .any(|part| login.url.contains(&format!("{{{part}}}")))
        {
            refuse("login.url : ni paramètre ni partie saisie en GET".to_string());
        }
    }
    let body = login.body.as_ref();
    match (
        body.and_then(|body| body.json.as_ref()),
        body.and_then(|body| body.form.as_ref()),
    ) {
        (None, None) if get => {}
        (Some(template), None) => {
            if !template.is_object() {
                refuse("login.body.json : objet attendu".to_string());
            }
            let mut leaves = 0;
            if let Err(detail) = json_leaves(template, 0, &mut used, &mut leaves) {
                refuse(format!("login.body.json : {detail}"));
            }
        }
        (None, Some(fields)) => {
            if fields.is_empty() || fields.len() > MAX_BODY_LEAVES {
                refuse(format!("login.body.form : 1 à {MAX_BODY_LEAVES} champs"));
            }
            for (name, value) in fields {
                if name.is_empty() || name.len() > 128 {
                    refuse("login.body.form : nom de champ refusé".to_string());
                }
                match leaf(value) {
                    Ok(Leaf::Secret(part)) => {
                        used.insert(part);
                    }
                    Ok(Leaf::Config(_)) => {}
                    Ok(Leaf::Literal(Value::Null)) => {
                        refuse(format!("login.body.form.{name} : valeur attendue"));
                    }
                    Ok(Leaf::Literal(_)) => {}
                    Err(detail) => refuse(format!("login.body.form.{name} : {detail}")),
                }
            }
        }
        _ => refuse("login.body : un seul genre, json ou form".to_string()),
    }
    let headers = login.headers.as_deref().unwrap_or_default();
    if login.headers.is_some() && !(1..=MAX_LOGIN_HEADERS).contains(&headers.len()) {
        refuse(format!("login.headers : 1 à {MAX_LOGIN_HEADERS} en-têtes"));
    }
    let mut names = BTreeSet::new();
    for header in headers {
        // Le corps fixe son type de contenu ; `authorization` reste permis (Basic du client)
        let reserved =
            RESERVED_HEADERS.contains(&header.name.as_str()) && header.name != "authorization";
        if !composite::header_name(&header.name)
            || reserved
            || matches!(header.name.as_str(), "content-type" | "accept")
            || !names.insert(header.name.as_str())
        {
            refuse(format!(
                "login.headers : nom refusé ou répété {}",
                header.name
            ));
        }
        if header.hosts.is_some() || header.token_request.is_some() {
            refuse(format!(
                "login.headers.{} : hosts et token_request réservés aux en-têtes joints",
                header.name
            ));
        }
        if let Some(detail) = composite::encoding_problem(header) {
            refuse(format!("login.{detail}"));
        }
        match template_parts(&header.template) {
            Ok(found) => {
                for name in found {
                    if let Some(part) = declared.get(name.as_str()) {
                        used.insert(part);
                    } else {
                        refuse(format!("login.headers : partie non déclarée {name}"));
                    }
                }
            }
            Err(detail) => refuse(format!("login.headers.{} : {detail}", header.name)),
        }
    }
    for name in &used {
        if !declared.contains(name) {
            refuse(format!("login.body : partie non déclarée {name}"));
        }
    }
    for part in parts {
        if !used.contains(part.as_str()) {
            refuse(format!("parts : partie inutilisée {part}"));
        }
    }
    if !pointer(&login.token) {
        refuse("login.token : pointeur JSON attendu".to_string());
    }
    for (field, value) in [
        ("expires_in", &login.expires_in),
        ("expires_at", &login.expires_at),
    ] {
        if value.as_deref().is_some_and(|text| !pointer(text)) {
            refuse(format!("login.{field} : pointeur JSON attendu"));
        }
    }
    if login.expires_in.is_some() && login.expires_at.is_some() {
        refuse("login : expires_in ou expires_at, l'un des deux au plus".to_string());
    }
    if !(TTL_SECONDS.0..=TTL_SECONDS.1).contains(&login.ttl_seconds) {
        refuse(format!(
            "login.ttl_seconds : {} à {}",
            TTL_SECONDS.0, TTL_SECONDS.1
        ));
    }
}

/// Problèmes de forme du gabarit de l'en-tête du jeton et d'un moyen `session` (et refus de
/// leurs champs sur les autres moyens).
pub fn auth_problems(index: usize, auth: &AuthEntry) -> Vec<String> {
    let mut problems = Vec::new();
    let mut refuse = |detail: String| problems.push(format!("auth[{index}] : {detail}"));
    let kind = auth.kind.as_str();
    // Sans `apply`, un moyen qui obtient un jeton l'applique en `bearer`
    let bearer = match auth.apply.as_deref() {
        Some(apply) => apply == "bearer",
        None => bearer_kind(kind),
    };
    if let Some(template) = auth.token_template.as_deref() {
        if !bearer_kind(kind) || !bearer {
            refuse("token_template : moyen appliqué en bearer seulement".to_string());
        }
        if let Some(detail) = token_template_problem(template) {
            refuse(format!("token_template : {detail}"));
        }
    }
    if kind != "session" {
        if auth.login.is_some() || auth.logout.is_some() {
            refuse("login et logout : moyen session seulement".to_string());
        }
        return problems;
    }
    match auth.apply.as_deref() {
        None | Some("bearer") => {}
        Some("api_key_header") => {
            if !auth.header.as_deref().is_some_and(composite::header_name) {
                refuse("header : en-tête du jeton attendu".to_string());
            }
        }
        Some(_) => refuse("apply : bearer ou api_key_header attendu".to_string()),
    }
    let parts = auth.parts.clone().unwrap_or_default();
    let unique: BTreeSet<&String> = parts.iter().collect();
    if !(PARTS.0..=PARTS.1).contains(&parts.len())
        || unique.len() != parts.len()
        || !parts.iter().all(|part| snake_case(part))
    {
        refuse("parts : 1 à 4 noms snake_case distincts".to_string());
    }
    match &auth.login {
        Some(login) => {
            // Les en-têtes joints au jeton (décision L49) emploient aussi les parties
            let joined = composite::header_parts(auth.headers.as_deref().unwrap_or_default());
            login_problems(login, &parts, &joined, &mut refuse);
        }
        None => refuse("login : exigé".to_string()),
    }
    if let Some(logout) = &auth.logout {
        if !matches!(logout.method.as_str(), "POST" | "DELETE") {
            refuse("logout.method : POST ou DELETE".to_string());
        }
    }
    problems
}

/// Valeur de l'en-tête `authorization` d'un jeton : gabarit déclaré (`token_template` du moyen
/// `auth`), sinon `None` (`Bearer <jeton>` posé par `lyxal_outbound`). Gabarit refusé :
/// `CONNECT_DEFINITION_INVALID`.
pub fn authorization(auth: &Value, token: &SecretString) -> ConnectResult<Option<SecretString>> {
    let Some(template) = auth.get("token_template").and_then(Value::as_str) else {
        return Ok(None);
    };
    if let Some(detail) = token_template_problem(template) {
        return Err(ConnectError::refused(DEFINITION_INVALID, detail));
    }
    // Une seule étiquette, contrôlée : le jeton inséré n'est jamais relu comme une étiquette
    let (before, after) = template
        .split_once("{token}")
        .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "gabarit du jeton"))?;
    // Réserve à la taille exacte de la valeur, jamais plus
    let size = before.len() + token.len() + after.len();
    if size > lyxal_crypto::MAX_SECRET_BYTES {
        return Err(ConnectError::refused(SECRET_UNAVAILABLE, "jeton trop long"));
    }
    let mut value = String::with_capacity(size);
    value.push_str(before);
    value.push_str(token.expose_secret());
    value.push_str(after);
    SecretString::new(value)
        .map(Some)
        .map_err(|_| ConnectError::refused(SECRET_UNAVAILABLE, "jeton trop long"))
}

/// Valeur `Bearer <jeton>` de l'en-tête `authorization`, pour un jeton posé avec d'autres
/// en-têtes secrets (décision L49) ; tampon réservé à la taille exacte.
pub fn bearer(token: &SecretString) -> ConnectResult<SecretString> {
    const PREFIX: &str = "Bearer ";
    let too_long = || ConnectError::refused(SECRET_UNAVAILABLE, "jeton trop long");
    if PREFIX.len() + token.len() > lyxal_crypto::MAX_SECRET_BYTES {
        return Err(too_long());
    }
    let mut value = String::with_capacity(PREFIX.len() + token.len());
    value.push_str(PREFIX);
    value.push_str(token.expose_secret());
    SecretString::new(value).map_err(|_| too_long())
}

/// Corps composé d'un appel de connexion.
pub enum LoginBody {
    /// Document JSON encodé.
    Json(SecretBytes),
    /// Champs d'un formulaire.
    Form(Vec<(String, SecretString)>),
    /// Aucun corps : appel en `GET`, valeurs saisies dans les en-têtes.
    Get,
}

/// Appel de connexion composé : corps et en-têtes remplis par les valeurs saisies.
pub struct ComposedLogin {
    /// Corps.
    pub body: LoginBody,
    /// En-têtes (nom en minuscules, valeur).
    pub headers: Vec<(String, SecretString)>,
}

/// Ce qu'un moyen `session` déclare de la lecture de la réponse et de la déconnexion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared<'a> {
    /// Gabarit de l'adresse de connexion.
    pub url: &'a str,
    /// Pointeur JSON du jeton.
    pub token: &'a str,
    /// Pointeur JSON de la durée en secondes.
    pub expires_in: Option<&'a str>,
    /// Pointeur JSON de l'échéance.
    pub expires_at: Option<&'a str>,
    /// Durée supposée et plafond, en secondes.
    pub ttl_seconds: i64,
}

impl<'a> Declared<'a> {
    /// Lecture de l'entrée `auth` d'un moyen `session` ; forme refusée :
    /// `CONNECT_DEFINITION_INVALID`.
    pub fn read(auth: &'a Value) -> ConnectResult<Self> {
        let invalid = |detail: &'static str| ConnectError::refused(DEFINITION_INVALID, detail);
        let login = auth
            .get("login")
            .filter(|login| login.is_object())
            .ok_or_else(|| invalid("appel de connexion non déclaré"))?;
        let text = |name: &str| login.get(name).and_then(Value::as_str);
        let ttl_seconds = login
            .get("ttl_seconds")
            .and_then(Value::as_i64)
            .filter(|ttl| (i64::from(TTL_SECONDS.0)..=i64::from(TTL_SECONDS.1)).contains(ttl))
            .ok_or_else(|| invalid("durée du jeton de session"))?;
        Ok(Self {
            url: text("url").ok_or_else(|| invalid("adresse de connexion"))?,
            token: text("token")
                .filter(|token| pointer(token))
                .ok_or_else(|| invalid("pointeur du jeton de session"))?,
            expires_in: text("expires_in"),
            expires_at: text("expires_at"),
            ttl_seconds,
        })
    }

    /// Secondes pendant lesquelles garder un jeton dont la réponse annonce `read` secondes
    /// (durée absente : `ttl_seconds`), plafonnées à `ttl_seconds`.
    pub fn lifetime(&self, read: Option<i64>) -> i64 {
        read.unwrap_or(self.ttl_seconds).min(self.ttl_seconds)
    }
}

/// Appel de déconnexion déclaré par un moyen `session` : méthode et gabarit de l'adresse.
pub fn logout_of(auth: &Value) -> Option<(&str, &str)> {
    let logout = auth.get("logout")?;
    Some((
        logout.get("method").and_then(Value::as_str)?,
        logout.get("url").and_then(Value::as_str)?,
    ))
}

/// Texte d'un champ de la configuration d'une connexion (`config.<champ>`) : texte, nombre ou
/// booléen ; absent ou d'une autre forme : `CONNECT_REQUEST_INVALID`, sans la valeur.
fn config_value<'a>(config: &'a Value, name: &str) -> ConnectResult<&'a Value> {
    match config.get(name) {
        Some(value @ (Value::String(_) | Value::Number(_) | Value::Bool(_))) => Ok(value),
        _ => Err(ConnectError::refused(
            REQUEST_INVALID,
            "champ de configuration absent de la connexion",
        )),
    }
}

/// Valeur saisie de la partie `name`.
fn part<'a>(
    parts: &'a BTreeMap<String, SecretString>,
    name: &str,
) -> ConnectResult<&'a SecretString> {
    parts
        .get(name)
        .ok_or_else(|| ConnectError::refused(SECRET_UNAVAILABLE, "partie saisie absente"))
}

/// Écrit dans `out` le document JSON du gabarit `value`, feuilles remplies. Une valeur saisie
/// est encodée directement dans `out` (effacé par l'appelant), jamais copiée ailleurs.
fn write_json(
    out: &mut Vec<u8>,
    value: &Value,
    parts: &BTreeMap<String, SecretString>,
    config: &Value,
) -> ConnectResult<()> {
    let invalid = |detail: &'static str| ConnectError::refused(DEFINITION_INVALID, detail);
    let encode = |out: &mut Vec<u8>, value: &Value| {
        serde_json::to_writer(&mut *out, value).map_err(|_| invalid("corps de connexion"))
    };
    match value {
        Value::Object(object) if !literal_object(object) => {
            out.push(b'{');
            for (index, (name, inner)) in object.iter().enumerate() {
                if index > 0 {
                    out.push(b',');
                }
                encode(out, &Value::String(name.clone()))?;
                out.push(b':');
                write_json(out, inner, parts, config)?;
            }
            out.push(b'}');
        }
        Value::Array(list) => {
            out.push(b'[');
            for (index, inner) in list.iter().enumerate() {
                if index > 0 {
                    out.push(b',');
                }
                write_json(out, inner, parts, config)?;
            }
            out.push(b']');
        }
        _ => match leaf(value).map_err(invalid)? {
            Leaf::Secret(name) => {
                serde_json::to_writer(&mut *out, part(parts, name)?.expose_secret())
                    .map_err(|_| invalid("corps de connexion"))?;
            }
            Leaf::Config(name) => encode(out, config_value(config, name)?)?,
            Leaf::Literal(literal) => encode(out, literal)?,
        },
    }
    Ok(())
}

/// Taille en octets d'un texte écrit en JSON par `serde_json` (guillemets compris) : `"` et `\`
/// sur deux octets, caractères de contrôle sur deux (`\b`, `\t`, `\n`, `\f`, `\r`) ou six
/// (`\u00XX`), le reste tel quel.
fn json_text_size(text: &str) -> usize {
    2 + text
        .bytes()
        .map(|byte| match byte {
            b'"' | b'\\' | 0x08 | 0x09 | 0x0a | 0x0c | 0x0d => 2,
            0x00..=0x1f => 6,
            _ => 1,
        })
        .sum::<usize>()
}

/// Taille exacte du document que [`write_json`] écrit pour le gabarit `value` : chaque valeur
/// saisie compte pour sa taille échappée, à chacune de ses occurrences. Sans écrire aucune
/// valeur saisie.
fn json_size(
    value: &Value,
    parts: &BTreeMap<String, SecretString>,
    config: &Value,
) -> ConnectResult<usize> {
    let invalid = |detail: &'static str| ConnectError::refused(DEFINITION_INVALID, detail);
    let encoded = |value: &Value| {
        serde_json::to_vec(value)
            .map(|bytes| bytes.len())
            .map_err(|_| invalid("corps de connexion"))
    };
    Ok(match value {
        Value::Object(object) if !literal_object(object) => {
            let mut size = 2 + object.len().saturating_sub(1);
            for (name, inner) in object {
                size += json_text_size(name) + 1 + json_size(inner, parts, config)?;
            }
            size
        }
        Value::Array(list) => {
            let mut size = 2 + list.len().saturating_sub(1);
            for inner in list {
                size += json_size(inner, parts, config)?;
            }
            size
        }
        _ => match leaf(value).map_err(invalid)? {
            Leaf::Secret(name) => json_text_size(part(parts, name)?.expose_secret()),
            Leaf::Config(name) => encoded(config_value(config, name)?)?,
            Leaf::Literal(literal) => encoded(literal)?,
        },
    })
}

/// Empreinte de ce que l'appel de connexion du moyen `auth` lit de la configuration `config`
/// de la connexion (champs `config.<champ>` de son corps, valeurs des étiquettes d'adresse
/// comprises) : identité du jeton gardé, qui change avec l'un de ces champs. Sans secret.
pub fn login_identity(auth: &Value, config: &Value) -> String {
    fn fields<'a>(value: &'a Value, depth: usize, found: &mut BTreeSet<&'a str>) {
        match value {
            Value::Object(object) if !literal_object(object) && depth <= MAX_BODY_DEPTH => {
                object
                    .values()
                    .for_each(|inner| fields(inner, depth + 1, found));
            }
            Value::Array(list) if depth <= MAX_BODY_DEPTH => {
                list.iter()
                    .for_each(|inner| fields(inner, depth + 1, found));
            }
            _ => {
                if let Ok(Leaf::Config(name)) = leaf(value) {
                    found.insert(name);
                }
            }
        }
    }
    let mut found = BTreeSet::new();
    if let Some(body) = auth.get("login").and_then(|login| login.get("body")) {
        for kind in ["json", "form"] {
            if let Some(template) = body.get(kind) {
                fields(template, 0, &mut found);
            }
        }
    }
    let mut hasher = lyxal_crypto::Blake3Hasher::new();
    for name in found {
        hasher.update(name.as_bytes());
        hasher.update(&[0]);
        // Champ absent : marque propre, distincte de toute valeur JSON
        let text = config
            .get(name)
            .map_or_else(|| "absent".to_string(), Value::to_string);
        hasher.update(text.as_bytes());
        hasher.update(&[0]);
    }
    hasher.finalize_hex()
}

/// Texte d'un champ de formulaire.
fn form_text(value: &Value) -> ConnectResult<String> {
    match value {
        Value::String(text) => Ok(text.clone()),
        Value::Number(number) => Ok(number.to_string()),
        Value::Bool(flag) => Ok(flag.to_string()),
        _ => Err(ConnectError::refused(
            DEFINITION_INVALID,
            "champ du formulaire de connexion",
        )),
    }
}

/// Appel de connexion du moyen `auth`, rempli par les parties saisies `parts` et la
/// configuration `config` de la connexion (objet). Déclaration refusée :
/// `CONNECT_DEFINITION_INVALID` ; partie absente : `CONNECT_SECRET_UNAVAILABLE` ; champ de
/// configuration absent : `CONNECT_REQUEST_INVALID`.
pub fn compose_login(
    auth: &Value,
    parts: &BTreeMap<String, SecretString>,
    config: &Value,
) -> ConnectResult<ComposedLogin> {
    let invalid = |detail: &'static str| ConnectError::refused(DEFINITION_INVALID, detail);
    let too_long = |_| ConnectError::refused(SECRET_UNAVAILABLE, "valeur saisie trop longue");
    let login = auth
        .get("login")
        .ok_or_else(|| invalid("appel de connexion non déclaré"))?;
    let get = login.get("method").and_then(Value::as_str) == Some("GET");
    let declared = |kind: &str| login.get("body").and_then(|body| body.get(kind));
    let body = match (declared("json"), declared("form")) {
        (None, None) if get => LoginBody::Get,
        _ if get => return Err(invalid("corps de connexion refusé en GET")),
        (Some(template), None) => {
            json_leaves(template, 0, &mut BTreeSet::new(), &mut 0).map_err(invalid)?;
            // Capacité prise d'avance, à la taille exacte du corps : pas de recopie des valeurs
            // saisies à l'agrandissement, et jamais plus que le corps (la limite d'un secret
            // porte aussi sur la capacité)
            let reserve = json_size(template, parts, config)?;
            if reserve > lyxal_crypto::MAX_SECRET_BYTES {
                return Err(ConnectError::refused(
                    SECRET_UNAVAILABLE,
                    "corps de connexion trop long",
                ));
            }
            let mut out = Vec::with_capacity(reserve);
            // Échec en cours d'écriture : les valeurs déjà écrites sont effacées
            if let Err(error) = write_json(&mut out, template, parts, config) {
                out.fill(0);
                return Err(error);
            }
            debug_assert_eq!(out.len(), reserve, "taille du corps de connexion");
            LoginBody::Json(SecretBytes::new(out).map_err(too_long)?)
        }
        (None, Some(Value::Object(fields))) => {
            let mut pairs = Vec::with_capacity(fields.len());
            for (name, value) in fields {
                let text = match leaf(value).map_err(invalid)? {
                    Leaf::Secret(part_name) => crate::credentials::copy(part(parts, part_name)?)?,
                    Leaf::Config(field) => {
                        SecretString::new(form_text(config_value(config, field)?)?)
                            .map_err(too_long)?
                    }
                    Leaf::Literal(literal) => {
                        SecretString::new(form_text(literal)?).map_err(too_long)?
                    }
                };
                pairs.push((name.clone(), text));
            }
            LoginBody::Form(pairs)
        }
        _ => return Err(invalid("corps de connexion : json ou form")),
    };
    let headers = match login.get("headers") {
        Some(_) => composite::compose_headers(login, parts)?,
        None => Vec::new(),
    };
    Ok(ComposedLogin { body, headers })
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn secret(text: &str) -> SecretString {
        SecretString::new(text.to_string()).expect("secret")
    }

    fn entry(value: Value) -> AuthEntry {
        serde_json::from_value(value).expect("moyen")
    }

    fn session(change: impl FnOnce(&mut Value)) -> AuthEntry {
        let mut value = json!({
            "kind": "session",
            "apply": "bearer",
            "parts": ["public_key", "secret_key"],
            "login": {
                "url": "https://api.auth.lyxal.test/login",
                "body": { "json": { "public_key": "secret.public_key", "secret_key": "secret.secret_key" } },
                "token": "/access_token",
                "expires_at": "/expires_at",
                "ttl_seconds": 1200
            },
            "logout": { "method": "DELETE", "url": "https://api.auth.lyxal.test/token" }
        });
        change(&mut value);
        entry(value)
    }

    #[test]
    fn token_templates_carry_exactly_one_token_label() {
        for accepted in [
            "Bearer {token}",
            "Alma-Auth {token}",
            "{token}",
            "DSNLogin jeton={token}",
        ] {
            assert_eq!(token_template_problem(accepted), None, "{accepted}");
        }
        for refused in [
            "",
            "Alma-Auth",
            "{token} {token}",
            "{token}:{key}",
            "{key}",
            "Alma-Auth {token}\n",
            "Alma-Auth\t{token}",
            "Clé {token}",
            "{token",
        ] {
            assert!(token_template_problem(refused).is_some(), "{refused:?}");
        }
        assert!(token_template_problem(&format!("{} {{token}}", "a".repeat(256))).is_some());
        // Moyens appliqués en bearer seulement
        let on = |value: Value| auth_problems(0, &entry(value));
        assert!(on(json!({ "kind": "bearer", "token_template": "Alma-Auth {token}" })).is_empty());
        assert!(on(
            json!({ "kind": "oauth2_code", "apply": "bearer", "token_template": "Zoho-oauthtoken {token}" })
        )
        .is_empty());
        for refused in [
            json!({ "kind": "api_key_header", "header": "x-key", "token_template": "A {token}" }),
            json!({ "kind": "basic", "token_template": "A {token}" }),
            json!({ "kind": "oauth2_code", "apply": "api_key_header", "header": "x-key", "token_template": "A {token}" }),
            json!({ "kind": "bearer", "token_template": "A {token} {token}" }),
            json!({ "kind": "bearer", "token_template": "A" }),
        ] {
            assert_eq!(on(refused.clone()).len(), 1, "{refused}");
        }
    }

    #[test]
    fn tokens_are_composed_once() {
        let token = secret("jeton-exemple");
        assert!(authorization(&json!({ "kind": "bearer" }), &token)
            .expect("sans gabarit")
            .is_none());
        let composed = authorization(&json!({ "token_template": "Alma-Auth {token}" }), &token)
            .expect("gabarit")
            .expect("valeur");
        assert_eq!(composed.expose_secret(), "Alma-Auth jeton-exemple");
        // Un jeton qui porte une étiquette n'est jamais relu
        let tricky = authorization(
            &json!({ "token_template": "A {token};v=1" }),
            &secret("x{token}y"),
        )
        .expect("gabarit")
        .expect("valeur");
        assert_eq!(tricky.expose_secret(), "A x{token}y;v=1");
        let error = authorization(&json!({ "token_template": "A {key}" }), &token)
            .expect_err("gabarit refusé");
        assert_eq!(error.code(), DEFINITION_INVALID);
    }

    #[test]
    fn session_declarations_are_checked() {
        assert!(auth_problems(0, &session(|_| {})).is_empty());
        assert!(auth_problems(
            0,
            &session(|v| {
                v["apply"] = json!("api_key_header");
                v["header"] = json!("x-session");
                v["parts"] = json!(["login"]);
                v["login"]["body"] = json!({ "form": { "username": "secret.login", "grant": "session", "account": "config.account" } });
            })
        )
        .is_empty());
        assert!(auth_problems(
            0,
            &session(|v| {
                v["login"]["headers"] =
                    json!([{ "name": "authorization", "template": "Client {public_key}" }]);
                v["login"]["body"] = json!({ "json": { "secret": "secret.secret_key", "kind": { "$value": "secret.literal" }, "deep": [{ "n": 1 }] } });
                v["token_template"] = json!("Session {token}");
            })
        )
        .is_empty());
        type Change = fn(&mut Value);
        let refused: &[(&str, Change)] = &[
            ("apply", |v| v["apply"] = json!("basic")),
            ("header", |v| v["apply"] = json!("api_key_header")),
            ("aucune partie", |v| v["parts"] = json!([])),
            ("cinq parties", |v| {
                v["parts"] = json!(["a", "b", "c", "d", "e"])
            }),
            ("partie répétée", |v| {
                v["parts"] = json!(["public_key", "public_key"])
            }),
            ("partie inutilisée", |v| {
                v["parts"] = json!(["public_key", "secret_key", "autre"])
            }),
            ("partie non déclarée", |v| {
                v["login"]["body"]["json"]["x"] = json!("secret.autre")
            }),
            ("login absent", |v| {
                v.as_object_mut().expect("objet").remove("login");
            }),
            ("deux genres", |v| {
                v["login"]["body"]["form"] = json!({ "a": "b" })
            }),
            ("aucun genre", |v| v["login"]["body"] = json!({})),
            ("corps liste", |v| v["login"]["body"]["json"] = json!([])),
            ("nom de partie", |v| {
                v["login"]["body"]["json"]["x"] = json!("secret.Public-Key")
            }),
            ("champ de configuration", |v| {
                v["login"]["body"]["json"]["x"] = json!("config.")
            }),
            ("$value", |v| {
                v["login"]["body"]["json"]["x"] = json!({ "$value": { "a": 1 } })
            }),
            ("pointeur du jeton", |v| {
                v["login"]["token"] = json!("access_token")
            }),
            ("pointeur vide", |v| v["login"]["token"] = json!("")),
            ("deux durées", |v| {
                v["login"]["expires_in"] = json!("/expires_in")
            }),
            ("pointeur de durée", |v| {
                v["login"]["expires_at"] = json!("expires_at")
            }),
            ("ttl court", |v| v["login"]["ttl_seconds"] = json!(59)),
            ("ttl long", |v| v["login"]["ttl_seconds"] = json!(86_401)),
            ("en-tête réservé", |v| {
                v["login"]["headers"] = json!([{ "name": "host", "template": "{public_key}" }])
            }),
            (
                "type de contenu",
                |v| {
                    v["login"]["headers"] =
                        json!([{ "name": "content-type", "template": "{public_key}" }])
                },
            ),
            ("partie d'en-tête", |v| {
                v["login"]["headers"] = json!([{ "name": "x-a", "template": "{autre}" }])
            }),
            ("gabarit d'en-tête", |v| {
                v["login"]["headers"] = json!([{ "name": "x-a", "template": "{public_key" }])
            }),
            ("méthode de déconnexion", |v| {
                v["logout"]["method"] = json!("GET")
            }),
            ("gabarit du jeton", |v| {
                v["token_template"] = json!("Session")
            }),
        ];
        for (name, change) in refused {
            assert!(
                !auth_problems(0, &session(*change)).is_empty(),
                "{name} accepté"
            );
        }
        // Champs du moyen session refusés aux autres moyens
        let other = entry(
            json!({ "kind": "bearer", "logout": { "method": "POST", "url": "https://api.auth.lyxal.test/out" } }),
        );
        assert_eq!(auth_problems(3, &other).len(), 1);
        assert!(auth_problems(3, &other)[0].starts_with("auth[3] : "));
        // Formulaire : valeur nulle ou liste refusée
        for value in [json!(null), json!([1]), json!({ "a": 1 })] {
            let problems = auth_problems(
                0,
                &session(|v| {
                    v["login"]["body"] = json!({ "form": { "a": "secret.public_key", "b": "secret.secret_key", "c": value } });
                }),
            );
            assert!(!problems.is_empty());
        }
    }

    #[test]
    fn logins_are_composed_from_the_entered_parts() {
        let parts = BTreeMap::from([
            ("public_key".to_string(), secret("cle-exemple")),
            ("secret_key".to_string(), secret("secret \"exemple\" é")),
        ]);
        let auth = json!({
            "login": {
                "url": "https://api.auth.lyxal.test/login",
                "body": { "json": {
                    "public_key": "secret.public_key",
                    "nested": { "secret_key": "secret.secret_key", "list": ["config.account", 3, true, null] },
                    "grant": "session",
                    "literal": { "$value": "secret.public_key" }
                } },
                "headers": [{ "name": "x-client", "template": "Client {public_key}" }],
                "token": "/access_token",
                "expires_in": "/expires_in",
                "ttl_seconds": 1200
            }
        });
        let config = json!({ "account": "compte-1" });
        let composed = compose_login(&auth, &parts, &config).expect("connexion");
        let LoginBody::Json(body) = &composed.body else {
            panic!("corps JSON attendu");
        };
        let sent: Value = serde_json::from_slice(body.expose_secret()).expect("json");
        assert_eq!(
            sent,
            json!({
                "public_key": "cle-exemple",
                "nested": { "secret_key": "secret \"exemple\" é", "list": ["compte-1", 3, true, null] },
                "grant": "session",
                "literal": "secret.public_key"
            })
        );
        assert_eq!(composed.headers.len(), 1);
        assert_eq!(composed.headers[0].0, "x-client");
        assert_eq!(composed.headers[0].1.expose_secret(), "Client cle-exemple");
        let declared = Declared::read(&auth).expect("déclaration");
        assert_eq!(declared.token, "/access_token");
        assert_eq!(declared.expires_in, Some("/expires_in"));
        assert_eq!(declared.expires_at, None);
        // Durée lue plafonnée, durée absente supposée
        assert_eq!(declared.lifetime(Some(600)), 600);
        assert_eq!(declared.lifetime(Some(86_400)), 1200);
        assert_eq!(declared.lifetime(None), 1200);
        assert_eq!(logout_of(&auth), None);
        // Formulaire
        let form = json!({ "login": { "body": { "form": {
            "username": "secret.public_key", "password": "secret.secret_key",
            "grant_type": "password", "account": "config.account", "remember": true
        } } } });
        let composed = compose_login(&form, &parts, &config).expect("formulaire");
        let LoginBody::Form(pairs) = &composed.body else {
            panic!("formulaire attendu");
        };
        let pairs: BTreeMap<&str, &str> = pairs
            .iter()
            .map(|(name, value)| (name.as_str(), value.expose_secret()))
            .collect();
        assert_eq!(pairs["username"], "cle-exemple");
        assert_eq!(pairs["password"], "secret \"exemple\" é");
        assert_eq!(pairs["grant_type"], "password");
        assert_eq!(pairs["account"], "compte-1");
        assert_eq!(pairs["remember"], "true");
        assert!(composed.headers.is_empty());
        // Partie ou champ de configuration absent : jamais la valeur dans l'erreur
        let missing = BTreeMap::from([("public_key".to_string(), secret("cle-exemple"))]);
        let error = compose_login(&auth, &missing, &config)
            .err()
            .expect("partie absente");
        assert_eq!(error.code(), SECRET_UNAVAILABLE);
        assert!(!error.to_string().contains("cle-exemple"));
        let error = compose_login(&auth, &parts, &json!({}))
            .err()
            .expect("configuration absente");
        assert_eq!(error.code(), REQUEST_INVALID);
        let error = compose_login(&json!({}), &parts, &config)
            .err()
            .expect("déclaration absente");
        assert_eq!(error.code(), DEFINITION_INVALID);
        assert_eq!(
            logout_of(&json!({ "logout": { "method": "DELETE", "url": "https://x.test/t" } })),
            Some(("DELETE", "https://x.test/t"))
        );
    }

    #[test]
    fn joined_headers_use_the_parts_of_a_session() {
        // Partie employée par un en-tête joint au jeton seulement (Bridge : identifiants du
        // client à chaque appel) : utilisée
        let joined = session(|v| {
            v["parts"] = json!(["public_key", "secret_key", "client_id"]);
            v["headers"] = json!([{ "name": "x-client-id", "template": "{client_id}" }]);
        });
        assert!(auth_problems(0, &joined).is_empty());
        assert!(crate::composite::auth_problems(0, &joined, &BTreeMap::new()).is_empty());
        let unused = session(|v| v["parts"] = json!(["public_key", "secret_key", "client_id"]));
        assert!(auth_problems(0, &unused)
            .iter()
            .any(|problem| problem.contains("partie inutilisée client_id")));
        // L'en-tête du jeton est refusé aux en-têtes joints ; encodage d'un en-tête de connexion
        let clash = session(|v| {
            v["headers"] = json!([{ "name": "authorization", "template": "{public_key}" }]);
        });
        assert!(crate::composite::auth_problems(0, &clash, &BTreeMap::new())
            .iter()
            .any(|problem| problem.contains("nom refusé ou répété authorization")));
        let encoded = session(|v| {
            v["login"]["headers"] = json!([
                { "name": "authorization", "template": "{public_key}:{secret_key}", "encoding": "base64" }
            ]);
        });
        assert!(auth_problems(0, &encoded).is_empty());
        let unknown = session(|v| {
            v["login"]["headers"] = json!([
                { "name": "x-a", "template": "{public_key}", "encoding": "hex" }
            ]);
        });
        assert!(auth_problems(0, &unknown)
            .iter()
            .any(|problem| problem.contains("login.headers.x-a : encodage inconnu hex")));
        // En-tête de connexion encodé à l'appel
        let auth = json!({ "login": {
            "body": { "form": { "grant": "session" } },
            "headers": [{ "name": "authorization", "template": "{a}:{b}", "encoding": "base64" }]
        } });
        let parts = BTreeMap::from([
            ("a".to_string(), secret("ab")),
            ("b".to_string(), secret("c")),
        ]);
        let composed = compose_login(&auth, &parts, &json!({})).expect("appel composé");
        assert_eq!(composed.headers[0].1.expose_secret(), "YWI6Yw==");
    }

    #[test]
    fn bearer_values_are_reserved_at_their_exact_size() {
        assert_eq!(
            bearer(&secret("jeton-exemple"))
                .expect("valeur")
                .expose_secret(),
            "Bearer jeton-exemple"
        );
        // Jeton à la limite d'un secret : la réserve ne dépasse pas la valeur
        let max = lyxal_crypto::MAX_SECRET_BYTES;
        assert!(bearer(&secret(&"x".repeat(max - 7))).is_ok());
        assert!(bearer(&secret(&"x".repeat(max - 6))).is_err());
        let template = json!({ "token_template": "A {token}" });
        assert!(authorization(&template, &secret(&"x".repeat(max - 2))).is_ok());
        assert!(authorization(&template, &secret(&"x".repeat(max - 1))).is_err());
    }

    #[test]
    fn login_bodies_reserve_their_exact_size() {
        // Quatre parties de 4 096 octets, onze feuilles : l'ancienne réserve (feuilles × somme
        // des parties × 6) dépassait la limite d'un secret, le corps réel tient largement
        let parts: BTreeMap<String, SecretString> = ["a", "b", "c", "d"]
            .into_iter()
            .map(|name| (name.to_string(), secret(&"x".repeat(4096))))
            .collect();
        let auth = json!({ "login": { "body": { "json": {
            "a": "secret.a", "b": "secret.b", "c": "secret.c", "d": "secret.d",
            "l1": 1, "l2": true, "l3": "texte", "l4": null, "l5": "config.account",
            "l6": { "$value": "secret.a" }, "l7": ["fin"]
        } } } });
        let config = json!({ "account": "compte-1" });
        let composed = compose_login(&auth, &parts, &config).expect("corps composé");
        let LoginBody::Json(body) = &composed.body else {
            panic!("corps JSON attendu");
        };
        let sent: Value = serde_json::from_slice(body.expose_secret()).expect("json");
        assert_eq!(sent["a"].as_str().map(str::len), Some(4096));
        assert_eq!(sent["l5"], "compte-1");
        // Taille exacte, échappements compris : une partie répétée compte à chaque occurrence
        let parts = BTreeMap::from([(
            "a".to_string(),
            secret("guillemet \" barre \\ ligne \n nul \u{1} é \u{7f}"),
        )]);
        let template =
            json!({ "x": "secret.a", "é\"": ["secret.a", { "y": "secret.a" }], "n": 12.5 });
        let size = json_size(&template, &parts, &config).expect("taille");
        let mut out = Vec::new();
        write_json(&mut out, &template, &parts, &config).expect("écriture");
        assert_eq!(size, out.len());
        // Corps réel au-delà de la limite : refusé sans rien écrire
        let large = BTreeMap::from([("a".to_string(), secret(&"x".repeat(600_000)))]);
        let twice =
            json!({ "login": { "body": { "json": { "x": "secret.a", "y": "secret.a" } } } });
        let error = compose_login(&twice, &large, &config)
            .err()
            .expect("corps trop long");
        assert_eq!(error.code(), SECRET_UNAVAILABLE);
        // Une seule occurrence : le même secret compose
        let once = json!({ "login": { "body": { "json": { "x": "secret.a" } } } });
        assert!(compose_login(&once, &large, &config).is_ok());
    }

    #[test]
    fn login_identities_follow_the_configuration_read() {
        let auth = json!({ "login": { "body": { "json": {
            "user": "secret.user", "tenant": "config.account", "nested": { "env": "config.environment" },
            "literal": { "$value": "config.other" }
        } } } });
        let first = login_identity(
            &auth,
            &json!({ "account": "a", "environment": "prod", "other": 1 }),
        );
        // Champ non lu par l'appel de connexion : même identité
        assert_eq!(
            first,
            login_identity(
                &auth,
                &json!({ "account": "a", "environment": "prod", "other": 2, "page": 3 })
            )
        );
        // Champ lu changé, retiré, ou valeurs échangées : identité différente
        for config in [
            json!({ "account": "b", "environment": "prod" }),
            json!({ "environment": "prod" }),
            json!({ "account": "prod", "environment": "a" }),
            json!({ "account": "absent", "environment": "prod" }),
        ] {
            assert_ne!(first, login_identity(&auth, &config));
        }
        assert_eq!(first.len(), 64);
        // Formulaire
        let form = json!({ "login": { "body": { "form": { "account": "config.account" } } } });
        assert_ne!(
            login_identity(&form, &json!({ "account": "a" })),
            login_identity(&form, &json!({ "account": "b" }))
        );
        // Aucun champ lu : identité constante
        let none = json!({ "login": { "body": { "json": { "user": "secret.user" } } } });
        assert_eq!(
            login_identity(&none, &json!({ "a": 1 })),
            login_identity(&none, &json!({}))
        );
    }
}
