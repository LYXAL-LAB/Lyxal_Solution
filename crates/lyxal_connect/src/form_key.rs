//! Moyen `api_key_form` : clé posée par Rust dans un champ (`param`) du corps
//! `application/x-www-form-urlencoded`, pour un service qui la lit dans l'adresse ou dans le
//! corps, jamais dans un en-tête (Moodle, `wstoken`). La clé n'est jamais dans l'adresse, donc
//! absente des journaux d'accès du service et de ses mandataires, et n'est jamais vue des
//! fonctions de requête.
//!
//! Contrôles du paquet, ici : le champ est réservé (refusé dans les entrées, les paramètres, le
//! corps et la pagination de l'opération), et une opération appelée avec ce moyen a un corps de
//! formulaire (`form`, ou encodeur `form_brackets`). Une opération est appelée avec lui quand
//! `http.auth` le nomme, ou quand elle ne nomme aucun moyen et qu'il est le seul du connecteur ;
//! dans un connecteur à plusieurs moyens, les autres opérations sont refusées avant l'envoi à une
//! connexion `api_key_form`. Contrôle de chaque requête, y compris celles des fonctions propres :
//! [`crate::RequestDescription::parse`] (`RequestRules::form_key`) ; ajout au corps :
//! `lyxal_outbound::Auth::ApiKeyForm`.

use serde_json::Value;

use crate::package::format::{AuthEntry, Operation};

/// Nom du moyen, et de sa façon de s'appliquer.
pub const KIND: &str = "api_key_form";

/// Vrai si le nom de champ `field` est celui de la clé, ou un de ses membres (`nom[...]`).
pub fn reserved(field: &str, name: &str) -> bool {
    field.split('[').next() == Some(name)
}

/// Champ du formulaire où Rust pose la clé d'un moyen appliqué en `api_key_form`.
pub fn param<'a>(apply: &str, auth: &'a Value) -> Option<&'a str> {
    (apply == KIND)
        .then(|| auth.get("param").and_then(Value::as_str))
        .flatten()
}

/// Problèmes de forme du moyen : application propre, champ déclaré.
pub fn auth_problems(index: usize, auth: &AuthEntry) -> Vec<String> {
    let mut problems = Vec::new();
    let applied = auth.apply.as_deref();
    if (auth.kind == KIND) != (applied == Some(KIND)) {
        problems.push(format!(
            "auth[{index}] : apply {KIND} réservé au moyen du même nom, et exigé par lui"
        ));
    }
    let name_ok = auth.param.as_deref().is_some_and(|name| {
        (1..=64).contains(&name.len())
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
    });
    if auth.kind == KIND && !name_ok {
        problems.push(format!(
            "auth[{index}] : param : nom du champ de la clé (1 à 64 lettres, chiffres, _, - ou .)"
        ));
    }
    problems
}

/// Problèmes de l'opération `op` d'un connecteur aux moyens `modes`.
pub fn operation_problems(op: &Operation, modes: &[AuthEntry]) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(name) = modes
        .iter()
        .find(|auth| auth.kind == KIND)
        .and_then(|auth| auth.param.as_deref())
    else {
        return problems;
    };
    let Some(http) = &op.http else {
        // Requête d'une fonction propre : contrôlée à chaque appel
        return problems;
    };
    let mut fields: Vec<&str> = http.query.keys().map(String::as_str).collect();
    fields.extend(
        op.input
            .as_ref()
            .and_then(|input| input.get("fields"))
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|inputs| inputs.keys().map(String::as_str)),
    );
    if let Some(body) = &http.body {
        fields.extend(body.form.iter().flat_map(|f| f.keys().map(String::as_str)));
        fields.extend(
            body.value
                .as_ref()
                .and_then(Value::as_object)
                .into_iter()
                .flat_map(|members| members.keys().map(String::as_str)),
        );
    }
    if let Some(pagination) = &op.pagination {
        fields.extend(pagination.param.as_deref());
        fields.extend(pagination.field.as_deref());
    }
    if fields.into_iter().any(|field| reserved(field, name)) {
        problems.push(format!("{name} : champ réservé à la clé de la connexion"));
    }
    let used = match http.auth.as_deref() {
        Some(KIND) => true,
        None | Some("default") => modes.iter().all(|auth| auth.kind == KIND),
        Some(_) => false,
    };
    let form = http.method != "GET"
        && http.body.as_ref().is_some_and(|body| {
            body.form.is_some() || body.encoder.as_deref() == Some("form_brackets")
        });
    if used && !form {
        problems.push(format!(
            "http.body : formulaire (form ou form_brackets) attendu par le moyen {KIND}"
        ));
    }
    problems
}
