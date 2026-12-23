//! Champs supplémentaires de la demande de jeton d'une connexion d'application (lot CM3), côté
//! données du connecteur (`token_params` d'un moyen `oauth2_client_credentials` de
//! `connector.json`) :
//!
//! ```json
//! { "token_params": [{ "name": "app_id", "source": "client_id" }] }
//! ```
//!
//! Un fournisseur peut exiger, dans le formulaire de la demande `client_credentials`, un champ
//! de plus que ceux de la RFC 6749 (Fintecture : `app_id`, égal à l'identifiant du client déjà
//! envoyé en `Basic`). La valeur vient d'une **liste fermée de sources** ([`SOURCES`] :
//! `client_id`, l'identifiant du client de l'application) : jamais le secret, jamais une valeur
//! libre ni une entrée d'une personne. Le nom est contrôlé par
//! [`lyxal_outbound::auth::oauth2::token_param_name`] (minuscules, chiffres, `_` ; ni
//! `grant_type`, `scope`, `client_id`, `client_secret`, `assertion` ni un autre champ de la
//! demande). L'authentification du client (`client_auth`) est inchangée.
//!
//! Contrôle de la forme ([`auth_problems`], appelé par `ConnectorPackage::check`) et lecture à
//! l'appel ([`fields`]).

use lyxal_outbound::auth::oauth2::{token_param_name, TOKEN_PARAMS_MAX};
use serde_json::Value;

use crate::package::format::AuthEntry;

/// Sources de la valeur d'un champ supplémentaire : l'identifiant du client de l'application.
pub const SOURCES: &[&str] = &["client_id"];
/// Moyen qui peut déclarer des champs supplémentaires.
pub const KIND: &str = "oauth2_client_credentials";

/// Problèmes des champs supplémentaires de la demande de jeton du moyen `auth` (position
/// `index`) d'un connecteur de destination `destination` (`declared` par défaut) : moyen
/// `oauth2_client_credentials` à hôtes déclarés, 1 à [`TOKEN_PARAMS_MAX`] champs, noms distincts
/// acceptés par `lyxal_outbound`, source de la liste fermée.
pub fn auth_problems(index: usize, auth: &AuthEntry, destination: Option<&str>) -> Vec<String> {
    let Some(params) = &auth.token_params else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    let mut refuse =
        |detail: String| problems.push(format!("auth[{index}] : token_params : {detail}"));
    if auth.kind != KIND {
        refuse("moyen oauth2_client_credentials seulement".to_string());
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
        if !SOURCES.contains(&param.source.as_str()) {
            refuse(format!("{} : source client_id attendue", param.name));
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
            match param.get("source")?.as_str()? {
                "client_id" => Some((name.to_string(), client_id.to_string())),
                _ => None,
            }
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
        for kind in ["oauth2_code", "session", "bearer", "oauth2_jwt_bearer"] {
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
        // Clé inconnue d'un champ (valeur libre) : refusée à la lecture du paquet
        assert!(serde_json::from_value::<AuthEntry>(json!({
            "kind": "oauth2_client_credentials",
            "token_params": [{ "name": "app_id", "source": "client_id", "value": "x" }]
        }))
        .is_err());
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
        for refused in [
            json!({ "token_params": [{ "name": "app_id", "source": "client_secret" }] }),
            json!({ "token_params": [{ "name": "app_id" }] }),
            json!({ "token_params": "app_id" }),
        ] {
            assert_eq!(fields(&refused, "app-1"), None, "{refused}");
        }
    }
}
