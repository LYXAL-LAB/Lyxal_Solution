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
//!   `bearer`.
//!
//! Contrôle de la forme ([`auth_problems`], appelé par `ConnectorPackage::check`) et lecture à
//! l'appel ([`compose_headers`], [`aws_region`], [`secret_headers`]). Aucune valeur saisie
//! n'apparaît dans une erreur.

use std::collections::{BTreeMap, BTreeSet};

use lyxal_crypto::SecretString;
use serde_json::{Map, Value};

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID, SECRET_UNAVAILABLE};
use crate::package::format::{AddressLabel, AuthEntry};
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
    if kind != "composite_key" && auth.headers.is_some() {
        refuse("headers : moyen composite_key seulement".to_string());
    }
    if !matches!(kind, "composite_key" | "session") && auth.parts.is_some() {
        refuse("parts : moyens composite_key et session seulement".to_string());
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
            let mut names = BTreeSet::new();
            let mut used = BTreeSet::new();
            for header in &headers {
                let reserved = RESERVED_HEADERS.contains(&header.name.as_str())
                    && header.name != "authorization";
                if !header_name(&header.name)
                    || reserved
                    || AWS_HEADERS.contains(&header.name.as_str())
                    || !names.insert(header.name.as_str())
                {
                    refuse(format!("headers : nom refusé ou répété {}", header.name));
                }
                match template_parts(&header.template) {
                    Ok(found) => {
                        for name in found {
                            if !unique.contains(&name) {
                                refuse(format!("headers : partie non déclarée {name}"));
                            }
                            used.insert(name);
                        }
                    }
                    Err(detail) => refuse(format!("headers.{} : {detail}", header.name)),
                }
            }
            for part in &parts {
                if !used.contains(part) {
                    refuse(format!("parts : partie inutilisée {part}"));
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
                    Some(label) if matches!(label.source.as_str(), "config" | "app") => {}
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

/// En-têtes que le moyen d'authentification pose, refusés aux fonctions de requête (`auth` :
/// moyen effectif de l'appel).
pub fn secret_headers(apply: &str, auth: &Value) -> Vec<String> {
    match apply {
        "api_key_header" => auth
            .get("header")
            .and_then(Value::as_str)
            .map(|name| vec![name.to_ascii_lowercase()])
            .unwrap_or_default(),
        "composite_key" => auth
            .get("headers")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|h| h.get("name").and_then(Value::as_str))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        "aws_sigv4" => AWS_HEADERS.iter().map(|h| (*h).to_string()).collect(),
        _ => Vec::new(),
    }
}

/// En-têtes d'une clé composée : chaque gabarit déclaré rempli par les parties saisies.
/// Gabarit ou partie absente : `CONNECT_DEFINITION_INVALID` ou `CONNECT_SECRET_UNAVAILABLE`.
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
        let too_long = |_| ConnectError::refused(SECRET_UNAVAILABLE, "clé composée trop longue");
        // Expansion en une passe sur le gabarit d'origine : une valeur insérée est du texte
        // littéral, jamais relue comme une étiquette
        let mut expanded = String::with_capacity(template.len());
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
        // Rangée dans un SecretString (effacé à sa libération)
        let value = SecretString::new(expanded).map_err(too_long)?;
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
