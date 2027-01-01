//! Moyen `body_key` : 1 à 4 valeurs saisies posées par Rust dans des champs de premier niveau du
//! corps, pour un service qui lit ses identifiants dans le corps et jamais dans un en-tête (Mews,
//! `ClientToken` et `AccessToken` d'un corps JSON ; Moodle, `wstoken` d'un formulaire).
//!
//! ```json
//! { "kind": "body_key", "apply": "body_key", "parts": ["client_token", "access_token"],
//!   "body_key": { "format": "json",
//!                 "fields": { "ClientToken": "client_token", "AccessToken": "access_token" } } }
//! ```
//!
//! Les valeurs ne sont jamais dans l'adresse, donc absentes des journaux d'accès du service et de
//! ses mandataires, ne sont jamais vues des fonctions de requête, et sont retirées de toute
//! réponse qui les répéterait ([`crate::redact::hide`]).
//!
//! Contrôles du paquet, ici : les champs sont réservés (refusés dans les entrées, les paramètres,
//! le corps et la pagination de l'opération), et une opération appelée avec ce moyen a un corps
//! de la forme déclarée (`form` : `form` ou encodeur `form_brackets` ; `json` : objet). Une
//! opération est appelée avec lui quand `http.auth` le nomme, ou quand elle ne nomme aucun moyen
//! et qu'il est le seul du connecteur ; dans un connecteur à plusieurs moyens, les autres
//! opérations sont refusées avant l'envoi à une connexion `body_key`. Contrôle de chaque requête,
//! y compris celles des fonctions propres : [`crate::RequestDescription::parse`]
//! (`RequestRules::body_key`) ; ajout au corps : `lyxal_outbound::Auth::BodyFields`.

use std::collections::{BTreeMap, BTreeSet};

use lyxal_crypto::SecretString;
use serde_json::Value;

use crate::package::format::{AuthEntry, Operation};
use crate::package::snake_case;

/// Nom du moyen, et de sa façon de s'appliquer.
pub const KIND: &str = "body_key";

/// Champs secrets du corps d'un appel, sans leurs valeurs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyKey {
    /// Vrai : objet JSON ; faux : formulaire.
    pub json: bool,
    /// Champ de premier niveau → partie saisie.
    pub fields: BTreeMap<String, String>,
}

impl BodyKey {
    /// Champs déclarés par le moyen `auth`, appliqué en `apply` ; `None` : autre moyen, ou
    /// déclaration illisible (refusée alors avant l'envoi par [`BodyKey::values`]).
    pub fn of(apply: &str, auth: &Value) -> Option<Self> {
        if apply != KIND {
            return None;
        }
        let declared = auth.get("body_key")?;
        let json = match declared.get("format").and_then(Value::as_str)? {
            "json" => true,
            "form" => false,
            _ => return None,
        };
        let fields = declared
            .get("fields")?
            .as_object()?
            .iter()
            .map(|(name, part)| Some((name.clone(), part.as_str()?.to_string())))
            .collect::<Option<BTreeMap<_, _>>>()
            .filter(|fields| !fields.is_empty())?;
        Some(Self { json, fields })
    }

    /// Vrai si `field` est un champ réservé, ou un de ses membres (`nom[...]`).
    pub fn reserves(&self, field: &str) -> bool {
        field
            .split('[')
            .next()
            .is_some_and(|name| self.fields.contains_key(name))
    }
}

/// Champs (nom, valeur) à poser dans le corps, lus du moyen `auth` et des parties saisies ;
/// `None` : déclaration illisible ou partie absente.
pub fn values<'a>(
    auth: &'a Value,
    parts: &'a BTreeMap<String, SecretString>,
) -> Option<Vec<(&'a str, &'a SecretString)>> {
    auth.get("body_key")?
        .get("fields")?
        .as_object()
        .filter(|fields| !fields.is_empty())?
        .iter()
        .map(|(name, part)| Some((name.as_str(), parts.get(part.as_str()?)?)))
        .collect()
}

fn field_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

/// Problèmes de forme du moyen : application propre, parties et champs déclarés.
pub fn auth_problems(index: usize, auth: &AuthEntry) -> Vec<String> {
    let mut problems = Vec::new();
    let mut refuse = |detail: String| problems.push(format!("auth[{index}] : {detail}"));
    if (auth.kind == KIND) != (auth.apply.as_deref() == Some(KIND)) {
        refuse(format!(
            "apply {KIND} réservé au moyen du même nom, et exigé par lui"
        ));
    }
    if auth.kind != KIND {
        if auth.body_key.is_some() {
            refuse(format!("body_key : moyen {KIND} seulement"));
        }
        return problems;
    }
    let parts = auth.parts.clone().unwrap_or_default();
    let unique: BTreeSet<&String> = parts.iter().collect();
    if !(1..=4).contains(&parts.len())
        || unique.len() != parts.len()
        || !parts.iter().all(|part| snake_case(part))
    {
        refuse("parts : 1 à 4 noms snake_case distincts".to_string());
    }
    if auth.headers.is_some() || auth.header.is_some() || auth.param.is_some() {
        refuse(format!(
            "headers, header et param : refusés au moyen {KIND}"
        ));
    }
    let Some(declared) = &auth.body_key else {
        refuse("body_key : exigé".to_string());
        return problems;
    };
    if !matches!(declared.format.as_str(), "form" | "json") {
        refuse("body_key.format : form ou json".to_string());
    }
    if !declared.fields.keys().all(|name| field_name(name)) {
        refuse("body_key.fields : noms de 1 à 64 lettres, chiffres, _, - ou .".to_string());
    }
    let used: BTreeSet<&String> = declared.fields.values().collect();
    if used != unique || declared.fields.len() != parts.len() {
        refuse("body_key.fields : chaque partie saisie, une fois".to_string());
    }
    problems
}

/// Problèmes de l'opération `op` d'un connecteur aux moyens `modes`.
pub fn operation_problems(op: &Operation, modes: &[AuthEntry]) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(key) = modes
        .iter()
        .find(|auth| auth.kind == KIND)
        .and_then(|auth| auth.body_key.as_ref())
        .map(|declared| BodyKey {
            json: declared.format == "json",
            fields: declared.fields.clone(),
        })
    else {
        return problems;
    };
    let Some(http) = &op.http else {
        // Requête d'une fonction propre : contrôlée à chaque appel
        return problems;
    };
    fn members(value: Option<&Value>) -> impl Iterator<Item = &str> {
        value
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|members| members.keys().map(String::as_str))
    }
    let mut fields: Vec<&str> = http.query.keys().map(String::as_str).collect();
    fields.extend(members(
        op.input.as_ref().and_then(|input| input.get("fields")),
    ));
    if let Some(body) = &http.body {
        fields.extend(body.form.iter().flat_map(|f| f.keys().map(String::as_str)));
        fields.extend(members(body.json.as_ref()));
        fields.extend(members(body.value.as_ref()));
    }
    if let Some(pagination) = &op.pagination {
        fields.extend(pagination.param.as_deref());
        fields.extend(pagination.field.as_deref());
    }
    let taken: BTreeSet<&str> = fields
        .into_iter()
        .filter(|field| key.reserves(field))
        .collect();
    for name in taken {
        problems.push(format!("{name} : champ réservé à la clé de la connexion"));
    }
    let used = match http.auth.as_deref() {
        Some(KIND) => true,
        None | Some("default") => modes.iter().all(|auth| auth.kind == KIND),
        Some(_) => false,
    };
    let shaped = http.method != "GET"
        && http.body.as_ref().is_some_and(|body| {
            if key.json {
                body.graphql.is_some()
                    || body
                        .json
                        .as_ref()
                        .and_then(Value::as_object)
                        .is_some_and(|members| !members.contains_key("$value"))
            } else {
                body.form.is_some() || body.encoder.as_deref() == Some("form_brackets")
            }
        });
    if used && !shaped {
        problems.push(format!(
            "http.body : {} attendu par le moyen {KIND}",
            if key.json {
                "objet JSON (json)"
            } else {
                "formulaire (form ou form_brackets)"
            }
        ));
    }
    problems
}
