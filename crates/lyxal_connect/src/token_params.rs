//! Champs supplémentaires d'une demande de jeton (lots CM3 et F5), côté données du connecteur
//! (`token_params` d'un moyen `oauth2_client_credentials` ou `oauth2_code` de `connector.json`) :
//!
//! ```json
//! { "token_params": [{ "name": "app_id", "source": "client_id" }] }
//! { "token_params": [{ "name": "expiring", "value": "1" }] }
//! ```
//!
//! Un fournisseur peut exiger, dans le formulaire de la demande `client_credentials` ou de
//! l'échange du code, un champ de plus que ceux de la RFC 6749 (Fintecture : `app_id`, égal à
//! l'identifiant du client déjà envoyé en `Basic` ; Shopify : `expiring=1`). La valeur est soit
//! prise dans une **liste fermée de sources** ([`SOURCES`] : `client_id`, l'identifiant du client
//! de l'application), soit un **texte fixe** du connecteur, adresse HTTPS comprise ([`literal`] :
//! `audience` de TheFork, simple champ du formulaire, jamais une destination) : jamais le secret,
//! jamais une valeur venue d'une personne. Un renouvellement n'envoie aucun champ de plus. Le nom
//! est contrôlé par
//! [`lyxal_outbound::auth::oauth2::token_param_name`] (minuscules, chiffres, `_` ; ni
//! `grant_type`, `scope`, `client_id`, `client_secret`, `assertion` ni un autre champ de la
//! demande). L'authentification du client (`client_auth`) est inchangée.
//!
//! Contrôle de la forme ([`auth_problems`], appelé par `ConnectorPackage::check`) et lecture à
//! l'appel ([`fields`]).

use lyxal_outbound::auth::oauth2::{token_param_name, token_param_url, TOKEN_PARAMS_MAX};
use serde_json::Value;

use crate::package::format::AuthEntry;

/// Sources de la valeur d'un champ supplémentaire : l'identifiant du client de l'application.
pub const SOURCES: &[&str] = &["client_id"];
/// Moyens qui peuvent déclarer des champs supplémentaires.
pub const KINDS: &[&str] = &["oauth2_client_credentials", "oauth2_code"];

/// Vrai si `value` peut être le texte fixe d'un champ : 1 à 64 lettres ASCII, chiffres, `_`, `-`
/// ou `.`, ou une adresse HTTPS fixe ([`token_param_url`]).
pub fn literal(value: &str) -> bool {
    let text = (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    text || token_param_url(value)
}

/// Problèmes des champs supplémentaires de la demande de jeton du moyen `auth` (position
/// `index`) d'un connecteur de destination `destination` (`declared` par défaut) : moyen
/// de [`KINDS`] à hôtes déclarés, 1 à [`TOKEN_PARAMS_MAX`] champs, noms distincts acceptés par
/// `lyxal_outbound`, source de la liste fermée ou texte fixe.
pub fn auth_problems(index: usize, auth: &AuthEntry, destination: Option<&str>) -> Vec<String> {
    let Some(params) = &auth.token_params else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    let mut refuse =
        |detail: String| problems.push(format!("auth[{index}] : token_params : {detail}"));
    if !KINDS.contains(&auth.kind.as_str()) {
        refuse("moyens oauth2_client_credentials et oauth2_code seulement".to_string());
    }
    if destination.is_some_and(|destination| destination != "declared") {
        refuse("connecteur à hôtes déclarés seulement".to_string());
    }
    if !(1..=TOKEN_PARAMS_MAX).contains(&params.len()) {
        refuse(format!("1 à {TOKEN_PARAMS_MAX} champs"));
    }
    for (position, param) in params.iter().enumerate() {
        if !token_param_name(&param.name) {
            refuse(format!("nom refusé {}", param.name));
        }
        if params[..position]
            .iter()
            .any(|other| other.name == param.name)
        {
            refuse(format!("nom répété {}", param.name));
        }
        let valued = match (&param.source, &param.value) {
            (Some(source), None) => SOURCES.contains(&source.as_str()),
            (None, Some(value)) => literal(value),
            _ => false,
        };
        if !valued {
            refuse(format!(
                "{} : source client_id ou texte fixe attendu",
                param.name
            ));
        }
    }
    problems
}

/// Champs supplémentaires (nom, valeur) de la demande de jeton du moyen effectif `auth` pour
/// l'application d'identifiant de client `client_id` ; vide : le moyen n'en déclare pas. Une
/// déclaration que le contrôle du paquet aurait refusée (source inconnue, forme inattendue) rend
/// `None` : la demande n'est pas envoyée.
pub fn fields(auth: &Value, client_id: &str) -> Option<Vec<(String, String)>> {
    let Some(params) = auth.get("token_params") else {
        return Some(Vec::new());
    };
    params
        .as_array()?
        .iter()
        .map(|param| {
            let name = param.get("name")?.as_str()?;
            let value = match (param.get("source"), param.get("value")) {
                (Some(source), None) if source.as_str() == Some("client_id") => client_id,
                (None, Some(value)) => value.as_str().filter(|value| literal(value))?,
                _ => return None,
            };
            Some((name.to_string(), value.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(value: Value) -> AuthEntry {
        serde_json::from_value(value).expect("moyen")
    }

    fn app_id() -> Value {
        json!([{ "name": "app_id", "source": "client_id" }])
    }

    #[test]
    fn a_declared_field_takes_the_client_identifier_only() {
        let auth = entry(json!({ "kind": "oauth2_client_credentials", "token_params": app_id() }));
        assert!(auth_problems(0, &auth, None).is_empty());
        assert!(auth_problems(0, &auth, Some("declared")).is_empty());
        assert!(auth_problems(0, &entry(json!({ "kind": "bearer" })), None).is_empty());
        // Autre moyen, adresse choisie
        for kind in ["session", "bearer", "oauth2_jwt_bearer"] {
            let auth = entry(json!({ "kind": kind, "token_params": app_id() }));
            assert_eq!(auth_problems(1, &auth, None).len(), 1, "{kind}");
        }
        assert_eq!(auth_problems(0, &auth, Some("user_chosen")).len(), 1);
        // Nom réservé ou mal formé, source hors de la liste, répétition, liste vide ou trop longue
        for params in [
            json!([{ "name": "grant_type", "source": "client_id" }]),
            json!([{ "name": "scope", "source": "client_id" }]),
            json!([{ "name": "client_id", "source": "client_id" }]),
            json!([{ "name": "client_secret", "source": "client_id" }]),
            json!([{ "name": "assertion", "source": "client_id" }]),
            json!([{ "name": "App-Id", "source": "client_id" }]),
            json!([{ "name": "app_id", "source": "client_secret" }]),
            json!([{ "name": "app_id", "source": "config.app_id" }]),
            json!([{ "name": "app_id", "source": "client_id" }, { "name": "app_id", "source": "client_id" }]),
            json!([]),
            json!([
                { "name": "a", "source": "client_id" }, { "name": "b", "source": "client_id" },
                { "name": "c", "source": "client_id" }, { "name": "d", "source": "client_id" },
                { "name": "e", "source": "client_id" }
            ]),
        ] {
            let auth = entry(
                json!({ "kind": "oauth2_client_credentials", "token_params": params.clone() }),
            );
            let problems = auth_problems(2, &auth, None);
            assert_eq!(problems.len(), 1, "{params} : {problems:?}");
            assert!(problems[0].starts_with("auth[2] : token_params : "));
        }
        // Clé inconnue d'un champ : refusée à la lecture du paquet
        assert!(serde_json::from_value::<AuthEntry>(json!({
            "kind": "oauth2_client_credentials",
            "token_params": [{ "name": "app_id", "source": "client_id", "from": "x" }]
        }))
        .is_err());
        // Texte fixe, d'une connexion d'application ou d'un parcours ; jamais avec une source
        for kind in KINDS {
            let auth = entry(
                json!({ "kind": kind, "token_params": [{ "name": "expiring", "value": "1" }] }),
            );
            assert!(auth_problems(0, &auth, None).is_empty(), "{kind}");
        }
        // Adresse HTTPS fixe du paquet (audience de TheFork)
        for value in ["https://api.exemple.test", "https://api.exemple.test/v1/"] {
            let auth = entry(json!({
                "kind": "oauth2_client_credentials",
                "token_params": [{ "name": "audience", "value": value }]
            }));
            assert!(auth_problems(0, &auth, None).is_empty(), "{value}");
        }
        for param in [
            json!({ "name": "audience", "value": "http://api.exemple.test" }),
            json!({ "name": "audience", "value": "https://192.0.2.1/v1" }),
            json!({ "name": "audience", "value": "https://{region}.exemple.test" }),
            json!({ "name": "expiring", "value": "" }),
            json!({ "name": "expiring", "value": "{shop}" }),
            json!({ "name": "expiring", "value": "a b" }),
            json!({ "name": "expiring", "value": "x".repeat(65) }),
            json!({ "name": "expiring", "value": "1", "source": "client_id" }),
            json!({ "name": "expiring" }),
        ] {
            let auth = entry(json!({ "kind": "oauth2_code", "token_params": [param.clone()] }));
            assert_eq!(auth_problems(0, &auth, None).len(), 1, "{param}");
        }
    }

    #[test]
    fn fields_are_read_from_the_effective_means() {
        let auth = json!({ "kind": "oauth2_client_credentials", "token_params": app_id() });
        assert_eq!(
            fields(&auth, "app-1"),
            Some(vec![("app_id".to_string(), "app-1".to_string())])
        );
        assert_eq!(
            fields(&json!({ "kind": "bearer" }), "app-1"),
            Some(Vec::new())
        );
        assert_eq!(
            fields(
                &json!({ "token_params": [{ "name": "expiring", "value": "1" }] }),
                "app-1"
            ),
            Some(vec![("expiring".to_string(), "1".to_string())])
        );
        for refused in [
            json!({ "token_params": [{ "name": "expiring", "value": "a b" }] }),
            json!({ "token_params": [{ "name": "expiring", "value": "1", "source": "client_id" }] }),
            json!({ "token_params": [{ "name": "app_id", "source": "client_secret" }] }),
            json!({ "token_params": [{ "name": "app_id" }] }),
            json!({ "token_params": "app_id" }),
        ] {
            assert_eq!(fields(&refused, "app-1"), None, "{refused}");
        }
    }
}
