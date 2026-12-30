//! Moyens d'authentification du catalogue ajoutés en PR A7, côté données du connecteur
//! (`auth` de `connector.json`) :
//!
//! * **clé composée** (`composite_key`, Qonto `Authorization: <identifiant>:<clé>`, services à
//!   deux en-têtes secrets) : `parts` nomme 2 à 4 parties saisies à la connexion (toutes
//!   rangées dans `lyxal_secrets`) ; `headers` déclare 1 à 4 en-têtes `{ name, template }` dont
//!   le gabarit assemble ces parties (`"{login}:{secret_key}"`) ; chaque partie sert au moins
//!   une fois. Les en-têtes déclarés sont refusés aux fonctions de requête ;
//! * **AWS SigV4** (`aws_sigv4`) : `service` (`s3`, `ses`…) et `region`, littérale (`eu-west-3`)
//!   ou une étiquette d'adresse `{region}` (source `config` ou `app`) ; signature par
//!   `lyxal_outbound` (HMAC-SHA256 et SHA-256 de `lyxal_crypto`) ;
//! * **application GitHub** (`github_app_installation`) : `token_url` déclaré (point
//!   `…/app/installations/{installation_id}/access_tokens`), jeton d'installation appliqué en
//!   `bearer` ;
//! * **en-têtes secrets joints à un jeton** (lot M2, décision L49 ; `oauth2_code` et
//!   `oauth2_jwt_bearer` au lot F6) : un moyen à jeton ([`JOINING`]) peut déclarer des `parts` saisies et des `headers`
//!   à gabarit posés **en plus** de son jeton (Chorus Pro : jeton OAuth et en-tête
//!   `cpro-account` ; Bridge : identifiants du client et jeton d'utilisateur). Le nom
//!   `authorization` (ou l'en-tête du jeton) y est refusé. `hosts` borne un en-tête aux
//!   requêtes vers certains hôtes du connecteur (`developer-token` de Google Ads) ;
//!   `token_request` le pose aussi sur les demandes au point de jeton et de révocation d'un moyen
//!   `oauth2_code` ([`token_headers`], bac à sable de Qonto) ;
//! * **en-tête d'une clé composée réservé à certains hôtes** (`hosts` d'un en-tête de
//!   `composite_key`) : posé, et ses parties exigées, vers ces hôtes seulement ; un en-tête au
//!   moins vaut pour tous les hôtes ;
//! * **encodage d'un en-tête composé** (lot M2) : `"encoding": "base64"` encode la valeur
//!   composée en Base64 standard avec remplissage (un encodage, pas une primitive
//!   cryptographique), pour tout en-tête composé (clé composée, en-têtes joints, en-têtes d'un
//!   appel de connexion).
//!
//! Contrôle de la forme ([`auth_problems`], appelé par `ConnectorPackage::check`) et lecture à
//! l'appel ([`compose_headers`], [`aws_region`], [`secret_headers`]). Aucune valeur saisie
//! n'apparaît dans une erreur.

use std::collections::{BTreeMap, BTreeSet};

use lyxal_crypto::SecretString;
use lyxal_outbound::header::HeaderName;
use serde_json::{Map, Value};

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID, SECRET_UNAVAILABLE};
use crate::package::format::{AddressLabel, AuthEntry, ComposedHeader};
use crate::package::snake_case;
use crate::request::RESERVED_HEADERS;

/// En-têtes posés par la signature AWS, refusés aux fonctions de requête.
pub const AWS_HEADERS: &[&str] = &["x-amz-date", "x-amz-content-sha256", "x-amz-security-token"];
/// Parties d'une clé composée : au moins, au plus.
pub const PARTS: (usize, usize) = (2, 4);
/// En-têtes d'une clé composée : au moins, au plus.
pub const HEADERS: (usize, usize) = (1, 4);
/// Octets au plus d'un gabarit d'en-tête.
pub const MAX_TEMPLATE_BYTES: usize = 256;
/// Parties d'un moyen à jeton qui joint des en-têtes secrets : au moins, au plus.
pub const JOINED_PARTS: (usize, usize) = (1, 4);
/// Encodages d'un en-tête composé (liste fermée).
pub const ENCODINGS: &[&str] = &["base64"];

/// Moyens à jeton qui peuvent joindre des en-têtes secrets à leur jeton (décision L49 ; lot F6
/// pour les deux derniers).
pub const JOINING: &[&str] = &[
    "oauth2_client_credentials",
    "session",
    "oauth2_code",
    "oauth2_jwt_bearer",
];

fn joining_kind(kind: &str) -> bool {
    JOINING.contains(&kind)
}

/// Vrai si l'en-tête composé `header` est joint aux requêtes vers l'hôte `host` (`hosts`
/// absent : tous les hôtes déclarés du connecteur).
fn header_for(header: &Value, host: &str) -> bool {
    match header.get("hosts") {
        None | Some(Value::Null) => true,
        Some(hosts) => hosts
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|name| name.eq_ignore_ascii_case(host)),
    }
}

/// Moyen `auth` réduit aux en-têtes joints aux requêtes vers `host` ; `None` : aucun, le jeton
/// part seul et les parties ne sont pas lues.
pub fn joined_for(auth: &Value, host: &str) -> Option<Value> {
    if !joined(auth) {
        return None;
    }
    headers_for(auth, |header| header_for(header, host))
}

/// Moyen `composite_key` réduit aux en-têtes de sa clé posés vers `host` ; `None` : aucun, aucune
/// requête ne part sans clé.
pub fn key_for(auth: &Value, host: &str) -> Option<Value> {
    headers_for(auth, |header| header_for(header, host))
}

/// Moyen `auth` (`oauth2_code`) réduit aux en-têtes joints posés sur une demande au point de
/// jeton ou de révocation servi par `host` (`token_request`) ; `None` : aucun.
fn token_request_for(auth: &Value, host: &str) -> Option<Value> {
    if auth.get("kind").and_then(Value::as_str) != Some("oauth2_code") {
        return None;
    }
    headers_for(auth, |header| {
        header.get("token_request").and_then(Value::as_bool) == Some(true)
            && header_for(header, host)
    })
}

/// En-têtes secrets d'une demande au point de jeton ou de révocation `point` (gabarit déclaré,
/// rempli par les étiquettes `values`, hôte contrôlé contre `hosts`) d'un moyen `oauth2_code`,
/// composés des parties rangées avec le secret client de l'application (`app_secret`) ; aucun
/// pour cet hôte : liste vide, les parties ne sont pas lues. Partie jamais saisie :
/// `CONNECT_SECRET_UNAVAILABLE`, rien n'est envoyé.
pub(crate) fn token_headers(
    auth: &Value,
    point: &str,
    values: &Map<String, Value>,
    hosts: &crate::models::HostList,
    app_secret: &lyxal_crypto::SecretBytes,
) -> ConnectResult<Vec<(HeaderName, SecretString)>> {
    if !joined(auth) {
        return Ok(Vec::new());
    }
    let url = crate::address::resolve(point, values, hosts)?;
    let Some(reduced) = token_request_for(auth, &crate::address::host_of(&url)) else {
        return Ok(Vec::new());
    };
    let parts = crate::credentials::joined_parts(app_secret, auth)?;
    compose_headers(&reduced, &parts)?
        .into_iter()
        .map(|(name, value)| {
            HeaderName::from_bytes(name.as_bytes())
                .map(|name| (name, value))
                .map_err(|_| ConnectError::refused(DEFINITION_INVALID, "en-tête joint"))
        })
        .collect()
}

/// Moyen `auth` réduit aux en-têtes composés que retient `keep` ; `None` : aucun.
fn headers_for(auth: &Value, keep: impl Fn(&Value) -> bool) -> Option<Value> {
    let headers: Vec<Value> = auth
        .get("headers")
        .and_then(Value::as_array)?
        .iter()
        .filter(|header| keep(header))
        .cloned()
        .collect();
    if headers.is_empty() {
        return None;
    }
    let mut reduced = auth.clone();
    reduced
        .as_object_mut()?
        .insert("headers".to_string(), Value::Array(headers));
    Some(reduced)
}

/// Vrai si le moyen `auth` joint des en-têtes secrets à son jeton : `headers` déclarés hors
/// d'une clé composée.
pub fn joined(auth: &Value) -> bool {
    auth.get("headers").is_some_and(Value::is_array)
        && auth
            .get("kind")
            .and_then(Value::as_str)
            .is_some_and(joining_kind)
}

/// Encodage inconnu d'un en-tête composé.
pub(crate) fn encoding_problem(header: &ComposedHeader) -> Option<String> {
    header
        .encoding
        .as_deref()
        .filter(|encoding| !ENCODINGS.contains(encoding))
        .map(|encoding| format!("headers.{} : encodage inconnu {encoding}", header.name))
}

/// Parties nommées par les gabarits des en-têtes `headers` d'un moyen (pour le contrôle des
/// parties inutilisées quand elles servent aussi ailleurs : appel de connexion).
pub(crate) fn header_parts(headers: &[ComposedHeader]) -> BTreeSet<String> {
    headers
        .iter()
        .filter_map(|header| template_parts(&header.template).ok())
        .flatten()
        .collect()
}

/// Région AWS littérale.
fn region_literal(text: &str) -> bool {
    (1..=32).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Service AWS.
fn service_name(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Nom d'en-tête en minuscules.
pub(crate) fn header_name(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text.bytes().enumerate().all(|(index, b)| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || (index > 0 && b == b'-')
        })
}

/// Étiquette seule `{nom}` (région prise dans une étiquette d'adresse).
pub fn single_label(text: &str) -> Option<&str> {
    text.strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'))
        .filter(|name| snake_case(name))
}

/// Parties nommées d'un gabarit d'en-tête, dans l'ordre ; `Err` : forme refusée. Hors des
/// étiquettes `{nom}`, seuls les caractères ASCII visibles et l'espace sont permis.
pub fn template_parts(template: &str) -> Result<Vec<String>, &'static str> {
    if template.is_empty() || template.len() > MAX_TEMPLATE_BYTES {
        return Err("gabarit vide ou trop long");
    }
    let mut found = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find(['{', '}']) {
        let (before, tail) = rest.split_at(start);
        if !before.bytes().all(|b| (0x20..0x7f).contains(&b)) {
            return Err("caractère refusé dans le gabarit");
        }
        if tail.starts_with('}') {
            return Err("accolade fermante seule");
        }
        let end = tail.find('}').ok_or("accolade ouvrante seule")?;
        let name = &tail[1..end];
        if !snake_case(name) {
            return Err("étiquette snake_case attendue");
        }
        found.push(name.to_string());
        rest = &tail[end + 1..];
    }
    if !rest.bytes().all(|b| (0x20..0x7f).contains(&b)) {
        return Err("caractère refusé dans le gabarit");
    }
    Ok(found)
}

/// Problèmes de forme d'un moyen d'authentification ajouté en PR A7 (et refus de leurs champs
/// sur les autres moyens) ; `labels` : étiquettes d'adresse de l'en-tête.
pub fn auth_problems(
    index: usize,
    auth: &AuthEntry,
    labels: &BTreeMap<String, AddressLabel>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut refuse = |detail: String| problems.push(format!("auth[{index}] : {detail}"));
    let kind = auth.kind.as_str();
    let own_apply = matches!(kind, "composite_key" | "aws_sigv4");
    match (auth.apply.as_deref(), kind) {
        (Some(apply), _) if own_apply && apply != kind => {
            refuse(format!("apply : {kind} attendu"));
        }
        (Some(apply @ ("composite_key" | "aws_sigv4")), _) if apply != kind => {
            refuse(format!("apply {apply} réservé au moyen du même nom"));
        }
        (Some(apply), "github_app_installation") if apply != "bearer" => {
            refuse("apply : bearer attendu".to_string());
        }
        _ => {}
    }
    if kind != "composite_key" && !joining_kind(kind) && auth.headers.is_some() {
        refuse("headers : moyens composite_key, session et OAuth 2.0 seulement".to_string());
    }
    if !matches!(kind, "composite_key" | "body_key") && !joining_kind(kind) && auth.parts.is_some()
    {
        refuse(
            "parts : moyens composite_key, body_key, session et OAuth 2.0 seulement".to_string(),
        );
    }
    if kind != "aws_sigv4" && (auth.service.is_some() || auth.region.is_some()) {
        refuse("service et region : moyen aws_sigv4 seulement".to_string());
    }
    match kind {
        "composite_key" => {
            let parts = auth.parts.clone().unwrap_or_default();
            let unique: BTreeSet<&String> = parts.iter().collect();
            if !(PARTS.0..=PARTS.1).contains(&parts.len())
                || unique.len() != parts.len()
                || !parts.iter().all(|part| snake_case(part))
            {
                refuse("parts : 2 à 4 noms snake_case distincts".to_string());
            }
            let headers = auth.headers.clone().unwrap_or_default();
            if !(HEADERS.0..=HEADERS.1).contains(&headers.len()) {
                refuse("headers : 1 à 4 en-têtes".to_string());
            }
            if !headers.is_empty() && headers.iter().all(|header| header.hosts.is_some()) {
                refuse("headers : un en-tête au moins sans hosts".to_string());
            }
            let used = headers_problems(&headers, &parts, None, &mut refuse);
            for part in &parts {
                if !used.contains(part) {
                    refuse(format!("parts : partie inutilisée {part}"));
                }
            }
        }
        // En-têtes secrets joints à un jeton (décision L49)
        _ if joining_kind(kind) && auth.headers.is_none() => {
            // Parties d'un moyen `session` sans en-tête joint : contrôlées avec son appel de
            // connexion
            if kind != "session" && auth.parts.is_some() {
                refuse("parts et headers : déclarés ensemble".to_string());
            }
        }
        _ if joining_kind(kind) => {
            let parts = auth.parts.clone().unwrap_or_default();
            let headers = auth.headers.clone().unwrap_or_default();
            if auth.parts.is_none() {
                refuse("parts et headers : déclarés ensemble".to_string());
            }
            // Jeton posé dans `authorization` (bearer) ou dans son en-tête déclaré
            let token_header = match auth.apply.as_deref() {
                None | Some("bearer") => "authorization",
                Some("api_key_header") => auth.header.as_deref().unwrap_or(""),
                Some(_) => {
                    refuse(
                        "headers : jeton appliqué en bearer ou api_key_header attendu".to_string(),
                    );
                    "authorization"
                }
            };
            if !(HEADERS.0..=HEADERS.1).contains(&headers.len()) {
                refuse("headers : 1 à 4 en-têtes".to_string());
            }
            if kind != "oauth2_code" && headers.iter().any(|h| h.token_request.is_some()) {
                refuse("headers : token_request réservé au moyen oauth2_code".to_string());
            }
            let used = headers_problems(&headers, &parts, Some(token_header), &mut refuse);
            // Parties d'un moyen `session` : forme et usage contrôlés avec son appel de
            // connexion (`session::auth_problems`), qui compte aussi ces en-têtes
            if kind != "session" {
                let unique: BTreeSet<&String> = parts.iter().collect();
                if !(JOINED_PARTS.0..=JOINED_PARTS.1).contains(&parts.len())
                    || unique.len() != parts.len()
                    || !parts.iter().all(|part| snake_case(part))
                {
                    refuse("parts : 1 à 4 noms snake_case distincts".to_string());
                }
                for part in &parts {
                    if !used.contains(part) {
                        refuse(format!("parts : partie inutilisée {part}"));
                    }
                }
            }
        }
        "aws_sigv4" => {
            if !auth.service.as_deref().is_some_and(service_name) {
                refuse("service : nom de service AWS attendu".to_string());
            }
            match auth.region.as_deref() {
                Some(region) if region_literal(region) => {}
                Some(region) => match single_label(region).and_then(|name| labels.get(name)) {
                    Some(label)
                        if label.hosts.is_none()
                            && matches!(label.source.as_str(), "config" | "app") => {}
                    _ => refuse(
                        "region : région ou étiquette d'adresse config ou app attendue".to_string(),
                    ),
                },
                None => refuse("region : exigée".to_string()),
            }
        }
        _ => {}
    }
    problems
}

/// Problèmes des en-têtes composés `headers` d'un moyen aux parties `parts` ; rend les parties
/// que leurs gabarits nomment. `token_header` : en-tête du jeton d'un moyen qui joint ces
/// en-têtes à son jeton (refusé, comme `authorization`) ; absent : clé composée, où
/// `authorization` est permis.
fn headers_problems(
    headers: &[ComposedHeader],
    parts: &[String],
    token_header: Option<&str>,
    refuse: &mut impl FnMut(String),
) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut used = BTreeSet::new();
    for header in headers {
        let reserved = RESERVED_HEADERS.contains(&header.name.as_str())
            && (header.name != "authorization" || token_header.is_some());
        if !header_name(&header.name)
            || reserved
            || token_header == Some(header.name.as_str())
            || AWS_HEADERS.contains(&header.name.as_str())
            || !names.insert(header.name.as_str())
        {
            refuse(format!("headers : nom refusé ou répété {}", header.name));
        }
        if let Some(detail) = encoding_problem(header) {
            refuse(detail);
        }
        if let Some(hosts) = &header.hosts {
            let valid = (1..=8).contains(&hosts.len())
                && hosts.iter().all(|host| crate::redirect::host_name(host));
            if !valid {
                refuse(format!(
                    "headers.{} : hosts, 1 à 8 noms d'hôtes en minuscules",
                    header.name
                ));
            }
        }
        if token_header.is_none() && header.token_request.is_some() {
            refuse(format!(
                "headers.{} : token_request réservé au moyen oauth2_code",
                header.name
            ));
        }
        match template_parts(&header.template) {
            Ok(found) => {
                for name in found {
                    if !parts.contains(&name) {
                        refuse(format!("headers : partie non déclarée {name}"));
                    }
                    used.insert(name);
                }
            }
            Err(detail) => refuse(format!("headers.{} : {detail}", header.name)),
        }
    }
    used
}

/// En-têtes que le moyen d'authentification pose, refusés aux fonctions de requête (`auth` :
/// moyen effectif de l'appel) : en-tête de la clé ou du jeton, en-têtes d'une clé composée,
/// en-têtes joints à un jeton (décision L49), en-têtes de la signature AWS.
pub fn secret_headers(apply: &str, auth: &Value) -> Vec<String> {
    let declared = || {
        auth.get("headers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|h| h.get("name").and_then(Value::as_str))
            .map(str::to_ascii_lowercase)
    };
    let mut names: Vec<String> = match apply {
        "api_key_header" => auth
            .get("header")
            .and_then(Value::as_str)
            .map(|name| vec![name.to_ascii_lowercase()])
            .unwrap_or_default(),
        "composite_key" => declared().collect(),
        "aws_sigv4" => AWS_HEADERS.iter().map(|h| (*h).to_string()).collect(),
        _ => Vec::new(),
    };
    if joined(auth) {
        names.extend(declared());
    }
    names
}

/// Taille en octets de la valeur du gabarit `template` rempli par `parts`, sans rien écrire.
fn expanded_size(template: &str, parts: &BTreeMap<String, SecretString>) -> ConnectResult<usize> {
    let mut size = 0usize;
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        size += start;
        let tail = &rest[start + 1..];
        let end = tail
            .find('}')
            .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "accolade ouvrante seule"))?;
        size += parts
            .get(&tail[..end])
            .ok_or_else(|| ConnectError::refused(SECRET_UNAVAILABLE, "partie de la clé absente"))?
            .len();
        rest = &tail[end + 1..];
    }
    Ok(size + rest.len())
}

/// Valeur `plain` encodée en Base64 standard avec remplissage, écrite directement dans sa
/// place définitive (taille exacte, aucun tampon intermédiaire).
fn base64_value(plain: &SecretString) -> ConnectResult<SecretString> {
    use base64::Engine;
    let too_long = || ConnectError::refused(SECRET_UNAVAILABLE, "clé composée trop longue");
    let size = plain.len().div_ceil(3) * 4;
    if size > lyxal_crypto::MAX_SECRET_BYTES {
        return Err(too_long());
    }
    let mut encoded = vec![0u8; size];
    let text = base64::engine::general_purpose::STANDARD
        .encode_slice(plain.expose_secret().as_bytes(), &mut encoded)
        .ok()
        .filter(|written| *written == size)
        .and_then(|_| String::from_utf8(std::mem::take(&mut encoded)).ok());
    match text {
        Some(text) => SecretString::new(text).map_err(|_| too_long()),
        None => {
            encoded.fill(0);
            Err(too_long())
        }
    }
}

/// En-têtes composés d'un moyen (clé composée, en-têtes joints à un jeton, en-têtes d'un appel
/// de connexion) : chaque gabarit déclaré rempli par les parties saisies, puis encodé si
/// l'en-tête déclare `encoding` (`base64`). Gabarit, encodage ou partie absente :
/// `CONNECT_DEFINITION_INVALID` ou `CONNECT_SECRET_UNAVAILABLE`. Chaque valeur est écrite dans
/// un tampon réservé à sa taille exacte : aucune valeur saisie n'est recopiée par un
/// agrandissement, et la réserve ne dépasse jamais la valeur.
pub fn compose_headers(
    auth: &Value,
    parts: &BTreeMap<String, SecretString>,
) -> ConnectResult<Vec<(String, SecretString)>> {
    let declared = auth
        .get("headers")
        .and_then(Value::as_array)
        .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "en-têtes non déclarés"))?;
    let mut headers = Vec::with_capacity(declared.len());
    for header in declared {
        let (Some(name), Some(template)) = (
            header.get("name").and_then(Value::as_str),
            header.get("template").and_then(Value::as_str),
        ) else {
            return Err(ConnectError::refused(DEFINITION_INVALID, "en-tête déclaré"));
        };
        // Forme contrôlée (étiquettes snake_case, accolades appariées) avant l'expansion
        template_parts(template)
            .map_err(|detail| ConnectError::refused(DEFINITION_INVALID, detail))?;
        let encoding = match header.get("encoding") {
            None | Some(Value::Null) => None,
            Some(Value::String(name)) if ENCODINGS.contains(&name.as_str()) => Some(name.as_str()),
            Some(_) => {
                return Err(ConnectError::refused(
                    DEFINITION_INVALID,
                    "encodage d'en-tête",
                ))
            }
        };
        let too_long = |_| ConnectError::refused(SECRET_UNAVAILABLE, "clé composée trop longue");
        let size = expanded_size(template, parts)?;
        if size > lyxal_crypto::MAX_SECRET_BYTES {
            return Err(ConnectError::refused(
                SECRET_UNAVAILABLE,
                "clé composée trop longue",
            ));
        }
        // Expansion en une passe sur le gabarit d'origine : une valeur insérée est du texte
        // littéral, jamais relue comme une étiquette
        let mut expanded = String::with_capacity(size);
        let mut rest = template;
        while let Some(start) = rest.find('{') {
            expanded.push_str(&rest[..start]);
            let tail = &rest[start + 1..];
            let end = tail.find('}').ok_or_else(|| {
                ConnectError::refused(DEFINITION_INVALID, "accolade ouvrante seule")
            })?;
            let part = parts.get(&tail[..end]).ok_or_else(|| {
                ConnectError::refused(SECRET_UNAVAILABLE, "partie de la clé absente")
            })?;
            expanded.push_str(part.expose_secret());
            rest = &tail[end + 1..];
        }
        expanded.push_str(rest);
        debug_assert_eq!(expanded.len(), size, "taille de l'en-tête composé");
        // Rangée dans un SecretString (effacé à sa libération)
        let value = SecretString::new(expanded).map_err(too_long)?;
        let value = match encoding {
            Some(_) => base64_value(&value)?,
            None => value,
        };
        headers.push((name.to_string(), value));
    }
    Ok(headers)
}

/// Région d'une signature AWS : littérale, ou valeur de l'étiquette d'adresse désignée
/// (`values` : valeurs des étiquettes de la connexion), contrôlée comme une région littérale.
pub fn aws_region(auth: &Value, values: &Map<String, Value>) -> ConnectResult<String> {
    let declared = auth
        .get("region")
        .and_then(Value::as_str)
        .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "région non déclarée"))?;
    let region = match single_label(declared) {
        Some(name) => values.get(name).and_then(Value::as_str).ok_or_else(|| {
            ConnectError::refused(crate::address::ADDRESS_LABEL_INVALID, "région absente")
        })?,
        None => declared,
    };
    if !region_literal(region) {
        return Err(ConnectError::refused(
            crate::address::ADDRESS_LABEL_INVALID,
            "région refusée",
        ));
    }
    Ok(region.to_string())
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn secret(text: &str) -> SecretString {
        SecretString::new(text.to_string()).expect("secret")
    }

    #[test]
    fn joined_headers_follow_their_hosts() {
        let auth = json!({ "kind": "oauth2_code", "parts": ["cle", "autre"], "headers": [
            { "name": "x-cle", "template": "{cle}", "hosts": ["a.lyxal.test"] },
            { "name": "x-autre", "template": "{autre}", "hosts": ["b.lyxal.test"] }
        ] });
        let names = |host: &str| {
            joined_for(&auth, host).map(|kept| kept["headers"].as_array().map_or(0, Vec::len))
        };
        assert_eq!(names("a.lyxal.test"), Some(1));
        assert_eq!(names("A.lyxal.test"), Some(1));
        assert_eq!(names("c.lyxal.test"), None);
        assert_eq!(names(""), None);
        // Sans `hosts` : tous les hôtes ; un moyen sans jeton n'en joint aucun
        let all = json!({ "kind": "session", "headers": [{ "name": "x", "template": "{a}" }] });
        assert!(joined_for(&all, "c.lyxal.test").is_some());
        let none = json!({ "kind": "bearer", "headers": [{ "name": "x", "template": "{a}" }] });
        assert!(joined_for(&none, "c.lyxal.test").is_none());
    }

    #[test]
    fn templates_are_read_and_composed() {
        assert_eq!(
            template_parts("{login}:{secret_key}").expect("gabarit"),
            ["login", "secret_key"]
        );
        assert_eq!(template_parts("Token {key}").expect("gabarit"), ["key"]);
        for refused in ["", "{Login}", "{a", "a}", "{a}\n", "é{a}"] {
            assert!(template_parts(refused).is_err(), "{refused}");
        }
        let auth = json!({ "headers": [
            { "name": "authorization", "template": "{login}:{secret_key}" },
            { "name": "x-login", "template": "{login}" }
        ] });
        let parts = BTreeMap::from([
            ("login".to_string(), secret("org-1")),
            ("secret_key".to_string(), secret("s3cr3t")),
        ]);
        let headers = compose_headers(&auth, &parts).expect("en-têtes");
        assert_eq!(headers[0].0, "authorization");
        assert_eq!(headers[0].1.expose_secret(), "org-1:s3cr3t");
        assert_eq!(headers[1].1.expose_secret(), "org-1");
        // Une valeur insérée n'est jamais relue comme une étiquette
        let tricky = BTreeMap::from([
            ("login".to_string(), secret("org{secret_key}")),
            ("secret_key".to_string(), secret("abc")),
        ]);
        let headers = compose_headers(&auth, &tricky).expect("en-têtes");
        assert_eq!(headers[0].1.expose_secret(), "org{secret_key}:abc");
        let missing = BTreeMap::from([("login".to_string(), secret("org-1"))]);
        let error = compose_headers(&auth, &missing).expect_err("partie absente");
        assert_eq!(error.code(), SECRET_UNAVAILABLE);
        assert_eq!(
            secret_headers("composite_key", &auth),
            ["authorization", "x-login"]
        );
        assert_eq!(secret_headers("aws_sigv4", &auth).len(), 3);
    }

    #[test]
    fn composed_headers_are_encoded_and_reserved_at_their_exact_size() {
        // Encodage Base64 standard, avec remplissage, de la valeur composée (UTF-8)
        let auth = json!({ "headers": [
            { "name": "x-account", "template": "{login}:{password}", "encoding": "base64" },
            { "name": "x-login", "template": "{login}" }
        ] });
        let parts = BTreeMap::from([
            ("login".to_string(), secret("compte")),
            ("password".to_string(), secret("mot de passé")),
        ]);
        let headers = compose_headers(&auth, &parts).expect("en-têtes");
        assert_eq!(headers[0].1.expose_secret(), "Y29tcHRlOm1vdCBkZSBwYXNzw6k=");
        assert_eq!(headers[1].1.expose_secret(), "compte");
        for (plain, encoded) in [("a", "YQ=="), ("ab", "YWI="), ("abc", "YWJj")] {
            assert_eq!(
                base64_value(&secret(plain))
                    .expect("base64")
                    .expose_secret(),
                encoded
            );
        }
        // Encodage inconnu : déclaration refusée, sans valeur
        let unknown = json!({ "headers": [
            { "name": "x-account", "template": "{login}", "encoding": "hex" }
        ] });
        let error = compose_headers(&unknown, &parts).expect_err("encodage");
        assert_eq!(error.code(), DEFINITION_INVALID);
        // Taille exacte : une valeur qui tient juste dans un secret compose, répétée non
        let max = lyxal_crypto::MAX_SECRET_BYTES;
        let large = BTreeMap::from([("a".to_string(), secret(&"x".repeat(max - 2)))]);
        let once = json!({ "headers": [{ "name": "x-a", "template": "k={a}" }] });
        assert_eq!(expanded_size("k={a}", &large).expect("taille"), max);
        let composed = compose_headers(&once, &large).expect("valeur à la limite");
        assert_eq!(composed[0].1.len(), max);
        let twice = json!({ "headers": [{ "name": "x-a", "template": "{a}{a}" }] });
        let error = compose_headers(&twice, &large).expect_err("trop long");
        assert_eq!(error.code(), SECRET_UNAVAILABLE);
        // Encodée, la même valeur dépasse la limite : refusée
        let encoded =
            json!({ "headers": [{ "name": "x-a", "template": "{a}", "encoding": "base64" }] });
        let error = compose_headers(&encoded, &large).expect_err("trop long");
        assert_eq!(error.code(), SECRET_UNAVAILABLE);
    }

    #[test]
    fn joined_headers_are_declared_on_token_modes_only() {
        let entry = |value: Value| serde_json::from_value::<AuthEntry>(value).expect("moyen");
        let on = |value: Value| auth_problems(0, &entry(value), &BTreeMap::new());
        let chorus = json!({
            "kind": "oauth2_client_credentials", "apply": "bearer",
            "token_url": "https://api.auth.lyxal.test/oauth/token",
            "parts": ["login", "password"],
            "headers": [{ "name": "x-account", "template": "{login}:{password}", "encoding": "base64" }]
        });
        assert!(on(chorus.clone()).is_empty());
        assert!(joined(&chorus));
        assert_eq!(secret_headers("bearer", &chorus), ["x-account"]);
        // Sans en-tête joint : rien de plus à refuser aux requêtes ; clé composée : pas « joint »
        assert!(!joined(&json!({ "kind": "oauth2_client_credentials" })));
        assert!(!joined(&json!({ "kind": "composite_key", "headers": [] })));
        assert!(
            secret_headers("bearer", &json!({ "kind": "oauth2_client_credentials" })).is_empty()
        );
        // Jeton dans son propre en-tête : refusé aux requêtes avec les en-têtes joints
        let own = json!({
            "kind": "session", "apply": "api_key_header", "header": "X-Token",
            "headers": [{ "name": "x-client-id", "template": "{login}" }]
        });
        assert_eq!(
            secret_headers("api_key_header", &own),
            ["x-token", "x-client-id"]
        );
        let with = |change: &dyn Fn(&mut Value)| {
            let mut value = chorus.clone();
            change(&mut value);
            on(value)
        };
        let refused = |detail: &str, change: &dyn Fn(&mut Value)| {
            let problems = with(change);
            assert!(
                problems.iter().any(|problem| problem.contains(detail)),
                "{detail} : {problems:?}"
            );
        };
        // L'en-tête du jeton, un en-tête réservé, un nom répété
        refused("nom refusé ou répété authorization", &|v| {
            v["headers"][0]["name"] = json!("authorization")
        });
        refused("nom refusé ou répété cookie", &|v| {
            v["headers"][0]["name"] = json!("cookie")
        });
        refused("nom refusé ou répété x-token", &|v| {
            v["apply"] = json!("api_key_header");
            v["header"] = json!("x-token");
            v["headers"][0]["name"] = json!("x-token");
        });
        refused("nom refusé ou répété x-account", &|v| {
            v["headers"] = json!([
                { "name": "x-account", "template": "{login}" },
                { "name": "x-account", "template": "{password}" }
            ])
        });
        refused("partie inutilisée password", &|v| {
            v["headers"][0]["template"] = json!("{login}")
        });
        refused("partie non déclarée autre", &|v| {
            v["headers"][0]["template"] = json!("{login}:{password}:{autre}")
        });
        refused("encodage inconnu hex", &|v| {
            v["headers"][0]["encoding"] = json!("hex")
        });
        refused("parts et headers : déclarés ensemble", &|v| {
            v.as_object_mut().expect("objet").remove("headers");
        });
        refused("parts et headers : déclarés ensemble", &|v| {
            v.as_object_mut().expect("objet").remove("parts");
        });
        refused("parts : 1 à 4 noms snake_case distincts", &|v| {
            v["parts"] = json!(["login", "login"])
        });
        refused("jeton appliqué en bearer ou api_key_header", &|v| {
            v["apply"] = json!("api_key_query")
        });
        // Jeton d'une personne ou d'un compte de service (lot F6) : acceptés, en-tête borné à
        // des hôtes
        for kind in ["oauth2_code", "oauth2_jwt_bearer"] {
            let problems = with(&|v| {
                v["kind"] = json!(kind);
                v["headers"][0]["hosts"] = json!(["api.lyxal.test"]);
            });
            assert!(problems.is_empty(), "{kind} : {problems:?}");
        }
        refused("hosts, 1 à 8 noms", &|v| {
            v["headers"][0]["hosts"] = json!([])
        });
        refused("hosts, 1 à 8 noms", &|v| {
            v["headers"][0]["hosts"] = json!(["*.lyxal.test"])
        });
        // Moyens à valeur saisie seule : refusés
        for kind in ["bearer", "api_key_header"] {
            let problems = with(&|v| v["kind"] = json!(kind));
            assert!(
                problems.iter().any(|p| p.contains("headers : moyens"))
                    && problems.iter().any(|p| p.contains("parts : moyens")),
                "{kind} : {problems:?}"
            );
        }
        // Clé composée : `authorization` reste permis, encodage accepté
        assert!(on(json!({
            "kind": "composite_key", "apply": "composite_key", "parts": ["login", "password"],
            "headers": [{ "name": "authorization", "template": "Basic {login}:{password}", "encoding": "base64" }]
        }))
        .is_empty());
    }

    #[test]
    fn regions_come_from_the_declaration_or_a_label() {
        let values = Map::from_iter([("region".to_string(), json!("eu-west-3"))]);
        assert_eq!(
            aws_region(&json!({ "region": "us-east-1" }), &values).expect("région"),
            "us-east-1"
        );
        assert_eq!(
            aws_region(&json!({ "region": "{region}" }), &values).expect("région"),
            "eu-west-3"
        );
        let refused = Map::from_iter([("region".to_string(), json!("eu west"))]);
        assert!(aws_region(&json!({ "region": "{region}" }), &refused).is_err());
        assert!(aws_region(&json!({ "region": "{autre}" }), &values).is_err());
    }
}
