//! Redirection d'un téléchargement déclarée par une opération (`http.redirect`, lot F6).
//!
//! `lyxal_outbound` ne suit aucune redirection. Certains services rendent pourtant le contenu
//! d'un fichier par une redirection vers une adresse signée d'un autre hôte (OneDrive et
//! SharePoint : `302` vers `<locataire>.sharepoint.com`). Une opération qui le déclare est suivie
//! **une seule fois** par [`crate::client`] : seconde requête `GET` en HTTPS, vers un hôte sous un
//! des suffixes déclarés, sans le jeton d'accès, ni en-tête, ni paramètre de la première. Une
//! réponse qui redirige encore est refusée. L'adresse donne accès au fichier : elle n'entre ni
//! dans la base, ni dans une erreur, ni dans un journal.

use lyxal_outbound::{OutboundResponse, Url};
use serde_json::Value;

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID};
use crate::package::format::Redirect;

/// Suffixes au plus.
const MAX_SUFFIXES: usize = 8;

/// Nom d'hôte en minuscules, à deux étiquettes au moins, qui n'est pas une adresse IP.
pub(crate) fn host_name(text: &str) -> bool {
    text.len() <= 253
        && text.split('.').count() >= 2
        && text.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
        && text
            .rsplit('.')
            .next()
            .is_some_and(|top| top.bytes().any(|b| b.is_ascii_lowercase()))
}

/// Suffixes déclarés bien formés et distincts.
pub(crate) fn suffixes_valid(redirect: &Redirect) -> bool {
    let suffixes = &redirect.suffixes;
    (1..=MAX_SUFFIXES).contains(&suffixes.len())
        && suffixes
            .iter()
            .enumerate()
            .all(|(at, suffix)| host_name(suffix) && !suffixes[..at].contains(suffix))
}

/// Suffixes de la déclaration d'une opération installée ; aucun : redirection jamais suivie.
/// Une déclaration illisible est refusée, jamais ignorée.
pub(crate) fn of_declaration(declaration: Option<&Value>) -> ConnectResult<Vec<String>> {
    match declaration.and_then(|d| d.pointer("/http/redirect")) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(value) => serde_json::from_value::<Redirect>(value.clone())
            .ok()
            .filter(suffixes_valid)
            .map(|redirect| redirect.suffixes)
            .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "http.redirect illisible")),
    }
}

/// Adresse d'une réponse de redirection : `Some(Err)` si elle manque, n'est pas une adresse
/// HTTPS complète, ou porte des identifiants ; `None` : la réponse ne redirige pas.
pub(crate) fn location(response: &OutboundResponse) -> Option<Result<Url, &'static str>> {
    if !matches!(response.status, 301 | 302 | 303 | 307 | 308) {
        return None;
    }
    let text = response.headers.get("location").map(|v| v.to_str());
    Some(match text {
        Some(Ok(text)) => match Url::parse(text) {
            Ok(url)
                if url.scheme() == "https"
                    && url.username().is_empty()
                    && url.password().is_none() =>
            {
                Ok(url)
            }
            _ => Err("adresse de redirection refusée"),
        },
        _ => Err("redirection sans adresse"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyxal_outbound::header::{HeaderMap, HeaderValue};
    use serde_json::json;

    #[test]
    fn suffixes_are_host_names() {
        let declared = |suffixes: Value| {
            of_declaration(Some(
                &json!({ "http": { "redirect": { "suffixes": suffixes } } }),
            ))
        };
        assert_eq!(
            declared(json!(["sharepoint.com"])).ok(),
            Some(vec!["sharepoint.com".to_string()])
        );
        for wrong in [
            json!([]),
            json!(["com"]),
            json!(["Sharepoint.com"]),
            json!([".sharepoint.com"]),
            json!(["127.0.0.1"]),
            json!(["a.fr", "a.fr"]),
            json!("a.fr"),
        ] {
            assert!(declared(wrong).is_err());
        }
        assert_eq!(of_declaration(None).ok(), Some(Vec::new()));
    }

    #[test]
    fn only_a_complete_https_address_is_followed() {
        let response = |status: u16, location: Option<&'static str>| {
            let mut headers = HeaderMap::new();
            if let Some(location) = location {
                headers.insert("location", HeaderValue::from_static(location));
            }
            OutboundResponse {
                status,
                headers,
                body: None,
                retry_after: None,
                class: None,
                outcome_unknown: false,
                attempts: 1,
            }
        };
        assert!(location(&response(200, Some("https://a.fr/x"))).is_none());
        assert!(location(&response(404, None)).is_none());
        assert!(matches!(
            location(&response(302, Some("https://a.fr/x"))),
            Some(Ok(_))
        ));
        for wrong in [
            None,
            Some("/x"),
            Some("http://a.fr/x"),
            Some("https://u:p@a.fr/x"),
        ] {
            assert!(matches!(location(&response(302, wrong)), Some(Err(_))));
        }
    }
}
