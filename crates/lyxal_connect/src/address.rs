//! Gabarits d'adresses (décision L42, plan §4.9) : une adresse de base, d'autorisation, de jeton
//! ou de révocation déclarée par un connecteur peut porter des **étiquettes nommées** `{nom}`
//! (`https://{shop}.myshopify.com/admin/api/2026-10`,
//! `https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token`). La valeur de chaque
//! étiquette vient de sa source déclarée (`config` : saisie à la connexion ; `app` : réglage de
//! l'application OAuth ; `token` : réponse du point de jeton, gardée avec la connexion) et a déjà
//! été vérifiée par les règles du Core déclarées, en SurrealQL. Rust remplace les étiquettes ici,
//! en un seul endroit, puis contrôle l'hôte obtenu contre les hôtes déclarés :
//!
//! * forme d'un gabarit (contrôle du paquet, [`template_labels`]) : HTTPS ; une étiquette est un
//!   label entier de l'hôte (suivi d'un nom fixe : `{shop}.myshopify.com`) ou un segment entier
//!   du chemin (`/{tenant}/`) ; jamais dans les paramètres ni le fragment ;
//! * valeur dans l'hôte : un label DNS (`[a-z0-9-]`, 63 caractères, tiret jamais au bord) ; elle
//!   ne peut donc ni changer de domaine ni porter `.`, `/`, `@`, `:` ;
//! * valeur dans le chemin : caractères non réservés (`[A-Za-z0-9._~-]`), 255 au plus, jamais
//!   `.` ni `..` (un domaine de locataire Microsoft `contoso.onmicrosoft.com` y est permis) ;
//! * étiquette sans valeur, ou valeur refusée : `CONNECT_ADDRESS_LABEL_INVALID` (le nom de
//!   l'étiquette, jamais sa valeur) ; hôte obtenu hors des hôtes déclarés :
//!   `CONNECT_DESTINATION_FORBIDDEN`.

use serde_json::{Map, Value};

use crate::error::{ConnectError, ConnectResult, DESTINATION_FORBIDDEN};
use crate::models::HostList;
use crate::package::snake_case;

/// Étiquette d'adresse absente ou refusée.
pub const ADDRESS_LABEL_INVALID: &str = "CONNECT_ADDRESS_LABEL_INVALID";
/// Locataire (étiquette `app`) absent des réglages de l'application OAuth.
pub const TENANT_REQUIRED: &str = "CONNECT_TENANT_REQUIRED";

/// Place d'une étiquette dans un gabarit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// Label entier de l'hôte.
    Host,
    /// Segment entier du chemin.
    Path,
}

/// Étiquettes d'un gabarit, dans l'ordre, avec leur place ; `Err` : forme refusée (détail court).
/// Une adresse sans accolade rend une liste vide.
pub fn template_labels(template: &str) -> Result<Vec<(String, Position)>, String> {
    let rest = template
        .strip_prefix("https://")
        .ok_or_else(|| "adresse HTTPS attendue".to_string())?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(authority_end);
    let path_end = tail.find(['?', '#']).unwrap_or(tail.len());
    let (path, after) = tail.split_at(path_end);
    if after.contains(['{', '}']) {
        return Err("étiquette hors de l'hôte et du chemin".into());
    }
    let mut found = Vec::new();
    let labels: Vec<&str> = authority.split('.').collect();
    for (index, label) in labels.iter().enumerate() {
        if let Some(name) = placeholder(label)? {
            if index + 1 == labels.len() {
                return Err("étiquette en fin d'hôte : un nom fixe doit la suivre".into());
            }
            found.push((name, Position::Host));
        }
    }
    for segment in path.split('/') {
        if let Some(name) = placeholder(segment)? {
            found.push((name, Position::Path));
        }
    }
    Ok(found)
}

/// Nom d'une étiquette `{nom}` occupant tout `part` ; `None` sans accolade ; `Err` si une
/// accolade est mal placée.
fn placeholder(part: &str) -> Result<Option<String>, String> {
    if !part.contains(['{', '}']) {
        return Ok(None);
    }
    let name = part
        .strip_prefix('{')
        .and_then(|p| p.strip_suffix('}'))
        .filter(|name| snake_case(name))
        .ok_or("étiquette : {nom} (snake_case) occupant tout le label ou le segment")?;
    Ok(Some(name.to_string()))
}

/// Vrai si `value` est un label DNS (minuscules, chiffres, tiret jamais au bord, 63 au plus).
fn host_label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 63
        && !value.starts_with('-')
        && !value.ends_with('-')
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Vrai si `value` est un segment de chemin sûr (caractères non réservés, ni `.` ni `..`).
fn path_segment(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && value != "."
        && value != ".."
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'))
}

/// Adresse obtenue en remplaçant les étiquettes de `template` par `values` (objet
/// `{ nom: texte }`), puis contrôle de l'hôte obtenu contre `hosts` (noms exacts, ou suffixes :
/// le nom lui-même et ses sous-noms). Une adresse sans étiquette est rendue telle quelle après le
/// même contrôle d'hôte.
pub fn resolve(
    template: &str,
    values: &Map<String, Value>,
    hosts: &HostList,
) -> ConnectResult<String> {
    let invalid = |detail: String| ConnectError::refused(ADDRESS_LABEL_INVALID, detail);
    let labels = template_labels(template).map_err(invalid)?;
    let mut url = template.to_string();
    for (name, position) in labels {
        let value = values
            .get(&name)
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("étiquette {name} sans valeur")))?;
        let accepted = match position {
            Position::Host => host_label(value),
            Position::Path => path_segment(value),
        };
        if !accepted {
            return Err(invalid(format!("étiquette {name} refusée")));
        }
        url = url.replacen(&format!("{{{name}}}"), value, 1);
    }
    let parsed = lyxal_outbound::Url::parse(&url)
        .map_err(|_| invalid("adresse obtenue illisible".to_string()))?;
    let host = parsed
        .host_str()
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| invalid("adresse obtenue sans hôte".to_string()))?;
    if !declared(&host, hosts) {
        return Err(ConnectError::refused(
            DESTINATION_FORBIDDEN,
            "hôte obtenu hors des hôtes déclarés",
        ));
    }
    Ok(url)
}

/// Vrai si `host` est un nom exact de `hosts`, ou un suffixe déclaré ou l'un de ses sous-noms.
fn declared(host: &str, hosts: &HostList) -> bool {
    hosts
        .exact
        .iter()
        .any(|exact| exact.eq_ignore_ascii_case(host))
        || hosts.suffixes.iter().any(|suffix| {
            let suffix = suffix.to_ascii_lowercase();
            host == suffix || host.ends_with(&format!(".{suffix}"))
        })
}

/// Hôtes `{ exact, suffixes }` d'une valeur JSON (hôtes déclarés d'une version en service).
pub fn host_list(value: &Value) -> HostList {
    let list = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    HostList {
        exact: list("exact"),
        suffixes: list("suffixes"),
    }
}

/// Valeurs des étiquettes rendues par SurrealQL (`address`), en objet JSON.
pub fn values_of(address: Option<&lyxal_surreal::Value>) -> Map<String, Value> {
    match address.cloned().map(lyxal_surreal::Value::into_json_value) {
        Some(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn hosts(exact: &[&str], suffixes: &[&str]) -> HostList {
        HostList {
            exact: exact.iter().map(|s| (*s).to_string()).collect(),
            suffixes: suffixes.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    fn values(value: Value) -> Map<String, Value> {
        value.as_object().cloned().expect("objet")
    }

    #[test]
    fn templates_name_whole_host_labels_and_path_segments() {
        assert_eq!(
            template_labels("https://{shop}.myshopify.com/admin/{version}/x?a=1").expect("forme"),
            vec![
                ("shop".to_string(), Position::Host),
                ("version".to_string(), Position::Path)
            ]
        );
        assert!(template_labels("https://graph.microsoft.com/v1.0")
            .expect("forme")
            .is_empty());
        for refused in [
            "http://{shop}.myshopify.com",
            "https://shop-{shop}.myshopify.com",
            "https://myshopify.{tld}",
            "https://{shop}.myshopify.com/a?b={c}",
            "https://{Shop}.myshopify.com",
            "https://x.test/{a}{b}",
            "https://x.test/{a",
        ] {
            assert!(template_labels(refused).is_err(), "{refused}");
        }
    }

    #[test]
    fn values_are_replaced_then_the_host_is_checked() {
        let shop = hosts(&[], &["myshopify.com"]);
        assert_eq!(
            resolve(
                "https://{shop}.myshopify.com/admin",
                &values(json!({ "shop": "boutique-1" })),
                &shop
            )
            .expect("adresse"),
            "https://boutique-1.myshopify.com/admin"
        );
        let microsoft = hosts(&["login.microsoftonline.com"], &[]);
        assert_eq!(
            resolve(
                "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token",
                &values(json!({ "tenant": "contoso.onmicrosoft.com" })),
                &microsoft
            )
            .expect("adresse"),
            "https://login.microsoftonline.com/contoso.onmicrosoft.com/oauth2/v2.0/token"
        );
        // Un label d'hôte ne peut ni changer de domaine ni porter un séparateur
        for value in ["pirate.test#", "a.b", "a/b", "a@b", "a:1", "-a", "A", ""] {
            let error = resolve(
                "https://{shop}.myshopify.com",
                &values(json!({ "shop": value })),
                &shop,
            )
            .expect_err(value);
            assert_eq!(error.code(), ADDRESS_LABEL_INVALID, "{value}");
        }
        for value in ["..", ".", "a/b", "a?b", "a%2F", "é"] {
            assert!(
                resolve(
                    "https://login.microsoftonline.com/{tenant}/token",
                    &values(json!({ "tenant": value })),
                    &microsoft
                )
                .is_err(),
                "{value}"
            );
        }
        let missing = resolve("https://{shop}.myshopify.com", &Map::new(), &shop)
            .expect_err("valeur absente");
        assert_eq!(missing.code(), ADDRESS_LABEL_INVALID);
        assert!(!missing.to_string().contains("boutique"));
        let outside = resolve(
            "https://{shop}.myshopify.com",
            &values(json!({ "shop": "a" })),
            &hosts(&["autre.test"], &[]),
        )
        .expect_err("hôte non déclaré");
        assert_eq!(outside.code(), DESTINATION_FORBIDDEN);
        assert_eq!(
            resolve(
                "https://graph.microsoft.com/v1.0",
                &Map::new(),
                &hosts(&["graph.microsoft.com"], &[])
            )
            .expect("sans étiquette"),
            "https://graph.microsoft.com/v1.0"
        );
    }
}
