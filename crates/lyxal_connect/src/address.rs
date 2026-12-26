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
//! * étiquette à **choix fermé d'hôtes** (lot M4) : `{nom.texte}` occupe tout l'hôte
//!   (`https://{region.api}/v1`), ou tout ce qui suit des étiquettes ordinaires
//!   (`https://{account}.{environment.domaine}`, Lucca) ; la personne ne choisit qu'une valeur
//!   courte (`eu`), les hôtes complets de chaque valeur sont écrits dans le paquet et remis par
//!   SurrealQL ; les adresses suivies par un appel restent alors sur l'hôte de la connexion
//!   ([`call_hosts`]), adresse de base propre à une opération comprise ([`own_base`]) ;
//! * étiquette à **début d'hôte** (lot P2) : `{nom.*}` en tête de l'hôte
//!   (`https://{instance.*}.my.salesforce.com`), source `token` seulement ; le point de jeton
//!   rend l'adresse complète du compte (`https://acme--dev.sandbox.my.salesforce.com`), dont
//!   [`leading_labels`] garde les 1 à 3 labels qui précèdent le nom fixe : l'adresse rendue n'est
//!   jamais appelée telle quelle ;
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Position {
    /// Label entier de l'hôte.
    Host,
    /// Segment entier du chemin.
    Path,
    /// Début de l'hôte, un à trois labels, lu dans l'adresse rendue par le point de jeton.
    Leading,
    /// Hôte (entier, ou après des étiquettes ordinaires) pris dans un choix fermé : nom du texte
    /// d'hôte (`api` de `{region.api}`).
    Choice(String),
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
    if let Some((name, _)) = leading(authority) {
        found.push((name, Position::Leading));
    } else if let Some((before, name, text)) = choice(authority) {
        // Choix fermé d'hôtes : `{nom.texte}` termine l'hôte, après des étiquettes ordinaires
        for label in before {
            let name = placeholder(label)?
                .ok_or("choix fermé d'hôtes : seules des étiquettes {nom} peuvent le précéder")?;
            found.push((name, Position::Host));
        }
        found.push((name, Position::Choice(text)));
    } else {
        let labels: Vec<&str> = authority.split('.').collect();
        for (index, label) in labels.iter().enumerate() {
            if let Some(name) = placeholder(label)? {
                if index + 1 == labels.len() {
                    return Err("étiquette en fin d'hôte : un nom fixe doit la suivre".into());
                }
                found.push((name, Position::Host));
            }
        }
    }
    for segment in path.split('/') {
        if let Some(name) = placeholder(segment)? {
            found.push((name, Position::Path));
        }
    }
    Ok(found)
}

/// Début d'hôte `{nom.*}` : nom de l'étiquette et nom fixe qui la suit.
fn leading(authority: &str) -> Option<(String, &str)> {
    let (name, fixed) = authority.strip_prefix('{')?.split_once(".*}.")?;
    (snake_case(name) && host_name(fixed)).then(|| (name.to_string(), fixed))
}

/// Valeur de l'étiquette de début d'hôte `name` du gabarit `template`, lue dans l'adresse `url`
/// rendue par le point de jeton : labels qui précèdent le nom fixe du gabarit. `None` si le
/// gabarit n'a pas cette étiquette ; `Err` si l'adresse n'est pas une adresse HTTPS nue (ni
/// chemin, ni port, ni identifiant) sous ce nom fixe.
pub fn leading_labels(template: &str, name: &str, url: &str) -> ConnectResult<Option<String>> {
    let authority = template
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default();
    let Some((_, fixed)) = leading(authority).filter(|(found, _)| found == name) else {
        return Ok(None);
    };
    url.strip_prefix("https://")
        .map(|host| host.strip_suffix('/').unwrap_or(host).to_ascii_lowercase())
        .and_then(|host| host.strip_suffix(&format!(".{fixed}")).map(str::to_string))
        .filter(|labels| leading_value(labels))
        .map(Some)
        .ok_or_else(|| {
            ConnectError::refused(
                ADDRESS_LABEL_INVALID,
                format!("étiquette {name} : adresse rendue par le point de jeton refusée"),
            )
        })
}

/// Vrai si `value` est fait d'un à trois labels DNS.
fn leading_value(value: &str) -> bool {
    value.split('.').count() <= 3 && value.split('.').all(host_label)
}

/// Choix fermé d'hôtes `{nom.texte}` qui termine l'hôte : labels qui le précèdent, nom de
/// l'étiquette et du texte.
fn choice(authority: &str) -> Option<(Vec<&str>, String, String)> {
    let (before, last) = authority.split_at(authority.rfind('{')?);
    let (name, text) = last.strip_prefix('{')?.strip_suffix('}')?.split_once('.')?;
    let before = match before {
        "" => Vec::new(),
        labels => labels.strip_suffix('.')?.split('.').collect(),
    };
    (snake_case(name) && snake_case(text)).then(|| (before, name.to_string(), text.to_string()))
}

/// Choix fermé d'hôtes (étiquette, texte) pris par le gabarit `template` ; `None` sans choix.
pub fn chosen(template: &str) -> Option<(String, String)> {
    template_labels(template)
        .unwrap_or_default()
        .into_iter()
        .find_map(|(name, position)| match position {
            Position::Choice(text) => Some((name, text)),
            Position::Host | Position::Leading | Position::Path => None,
        })
}

/// Hôte en minuscules d'une adresse (vide si elle est illisible).
pub fn host_of(url: &str) -> String {
    lyxal_outbound::Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_default()
}

/// Adresse de base propre à une opération (`http.base_url` de sa déclaration) prise dans un choix
/// fermé d'hôtes (`https://{environment.compte}/v1`) : remplacée dans `declaration` par l'adresse
/// de la connexion, dont l'hôte est ajouté à `call` (hôtes permis à l'appel). Déclaration absente,
/// sans adresse propre ou à adresse écrite : inchangée.
pub fn own_base(
    declaration: Option<&mut Value>,
    values: &Map<String, Value>,
    hosts: &HostList,
    call: &mut HostList,
) -> ConnectResult<()> {
    let Some(base) = declaration.and_then(|d| d.pointer_mut("/http/base_url")) else {
        return Ok(());
    };
    let Some(template) = base.as_str().filter(|url| url.contains('{')) else {
        return Ok(());
    };
    let url = resolve(template, values, hosts)?;
    let host = host_of(&url);
    if !call.exact.contains(&host) {
        call.exact.push(host);
    }
    *base = Value::String(url);
    Ok(())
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

/// Vrai si `value` est un nom d'hôte complet écrit dans un paquet : deux labels DNS au moins,
/// minuscules, 253 caractères au plus, ni adresse IP ni port.
pub fn host_name(value: &str) -> bool {
    value.len() <= 253
        && value.contains('.')
        && value.split('.').all(host_label)
        && value
            .rsplit('.')
            .next()
            .is_some_and(|last| last.bytes().any(|b| b.is_ascii_lowercase()))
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
        let given = values.get(&name);
        let (value, placeholder) = match &position {
            Position::Choice(text) => (
                given.and_then(|hosts| hosts.get(text)),
                format!("{{{name}.{text}}}"),
            ),
            Position::Leading => (given, format!("{{{name}.*}}")),
            Position::Host | Position::Path => (given, format!("{{{name}}}")),
        };
        let value = value
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("étiquette {name} sans valeur")))?;
        let accepted = match position {
            Position::Host => host_label(value),
            Position::Leading => leading_value(value),
            Position::Path => path_segment(value),
            Position::Choice(_) => host_name(value),
        };
        if !accepted {
            return Err(invalid(format!("étiquette {name} refusée")));
        }
        url = url.replacen(&placeholder, value, 1);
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

/// Hôtes permis à un appel dont l'adresse de base obtenue est `base_url` : ceux du connecteur
/// (`hosts`), ou le seul hôte de cette adresse quand son gabarit prend un choix fermé d'hôtes
/// (`{region.api}`) : une page suivante ne mène jamais le jeton d'une région vers une autre.
pub fn call_hosts(template: &str, base_url: &str, hosts: &HostList) -> HostList {
    if chosen(template).is_none() {
        return hosts.clone();
    }
    HostList {
        exact: vec![host_of(base_url)],
        suffixes: Vec::new(),
    }
}

/// Vrai si `host` est un nom exact de `hosts`, ou un suffixe déclaré ou l'un de ses sous-noms.
pub fn declared(host: &str, hosts: &HostList) -> bool {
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
    fn a_leading_label_is_read_in_the_address_of_the_token_answer() {
        let template = "https://{instance.*}.my.exemple.com/services";
        assert_eq!(
            template_labels(template).expect("forme"),
            vec![("instance".to_string(), Position::Leading)]
        );
        for refused in [
            "https://{instance.*}",
            "https://{instance.*}.com",
            "https://x.{instance.*}.my.exemple.com",
            "https://{instance.*}.{autre}.exemple.com",
            "https://exemple.com/{instance.*}",
        ] {
            assert!(template_labels(refused).is_err(), "{refused}");
        }
        let hosts = hosts(&[], &["my.exemple.com"]);
        for (url, value) in [
            ("https://acme.my.exemple.com", "acme"),
            (
                "https://Acme--Dev.sandbox.my.exemple.com/",
                "acme--dev.sandbox",
            ),
        ] {
            let read = leading_labels(template, "instance", url).expect("adresse");
            assert_eq!(read.as_deref(), Some(value));
            assert_eq!(
                resolve(template, &values(json!({ "instance": value })), &hosts).expect("adresse"),
                format!("https://{value}.my.exemple.com/services")
            );
        }
        for url in [
            "http://acme.my.exemple.com",
            "https://acme.my.exemple.com/chemin",
            "https://acme.my.exemple.com:8443",
            "https://a@acme.my.exemple.com",
            "https://pirate.test/.my.exemple.com",
            "https://pirate.test",
            "https://my.exemple.com",
            "https://.my.exemple.com",
            "https://a.b.c.d.my.exemple.com",
            "",
        ] {
            assert_eq!(
                leading_labels(template, "instance", url)
                    .expect_err(url)
                    .code(),
                ADDRESS_LABEL_INVALID
            );
        }
        // Une étiquette d'une autre forme garde le texte rendu
        assert_eq!(
            leading_labels("https://{shop}.exemple.com", "shop", "a").expect("texte"),
            None
        );
        assert!(resolve(
            template,
            &values(json!({ "instance": "a.pirate.test/" })),
            &hosts
        )
        .is_err());
    }

    #[test]
    fn a_closed_choice_gives_whole_hosts_and_binds_the_call_to_them() {
        let template = "https://{region.api}/v1/{account}";
        assert_eq!(
            template_labels(template).expect("forme"),
            vec![
                ("region".to_string(), Position::Choice("api".to_string())),
                ("account".to_string(), Position::Path)
            ]
        );
        for refused in [
            "https://{region.api}.exemple.test",
            "https://www.{region.api}",
            "https://{compte}{region.api}",
            "https://{autre.api}.{region.api}",
            "https://{region.}/v1",
            "https://{region.api.eu}",
            "https://x.test/{region.api}",
            "https://{region.api}:8443/v1",
        ] {
            assert!(template_labels(refused).is_err(), "{refused}");
        }
        let all = hosts(&["api.exemple.test", "api.exemple.com.au"], &[]);
        let given = |host: &str| values(json!({ "region": { "api": host }, "account": "c1" }));
        let base = resolve(template, &given("api.exemple.com.au"), &all).expect("adresse");
        assert_eq!(base, "https://api.exemple.com.au/v1/c1");
        assert_eq!(
            call_hosts(template, &base, &all).exact,
            vec!["api.exemple.com.au"]
        );
        assert_eq!(
            call_hosts("https://api.exemple.test", &base, &all).exact,
            all.exact
        );
        // Hôte non déclaré ; textes qui ne sont pas un nom d'hôte ; valeur courte seule
        assert_eq!(
            resolve(template, &given("pirate.test"), &all)
                .expect_err("hôte non déclaré")
                .code(),
            DESTINATION_FORBIDDEN
        );
        for host in [
            "api.exemple.test/a",
            "api",
            "10.0.0.1",
            "a@api.exemple.test",
            "",
        ] {
            assert_eq!(
                resolve(template, &given(host), &all)
                    .expect_err(host)
                    .code(),
                ADDRESS_LABEL_INVALID
            );
        }
        for value in [
            json!({ "region": "eu", "account": "c1" }),
            json!({ "account": "c1" }),
        ] {
            assert_eq!(
                resolve(template, &values(value), &all)
                    .expect_err("texte absent")
                    .code(),
                ADDRESS_LABEL_INVALID
            );
        }
        // Choix fermé après une étiquette ordinaire (Lucca) : l'hôte de la connexion seul
        let tail = "https://{account}.{environment.domaine}/api";
        assert_eq!(
            template_labels(tail).expect("forme"),
            vec![
                ("account".to_string(), Position::Host),
                (
                    "environment".to_string(),
                    Position::Choice("domaine".to_string())
                )
            ]
        );
        let tenants = hosts(&[], &["exemple.net", "exemple-test.net"]);
        let test =
            values(json!({ "account": "lyxal", "environment": { "domaine": "exemple-test.net" } }));
        let base = resolve(tail, &test, &tenants).expect("adresse");
        assert_eq!(base, "https://lyxal.exemple-test.net/api");
        let call = call_hosts(tail, &base, &tenants);
        assert_eq!(call.exact, vec!["lyxal.exemple-test.net"]);
        assert!(call.suffixes.is_empty());
        // Une étiquette ordinaire ne lit jamais un objet
        assert!(resolve(
            "https://{region}.exemple.test",
            &given("api.exemple.test"),
            &all
        )
        .is_err());
    }

    #[test]
    fn an_operation_base_follows_the_choice_of_the_connection() {
        let all = hosts(&["api.exemple.test", "compte.exemple.test"], &[]);
        let environment = values(json!({ "environment": {
            "api": "api.exemple.test", "compte": "compte.exemple.test"
        } }));
        let mut call = hosts(&["api.exemple.test"], &[]);
        let mut declaration =
            json!({ "http": { "method": "GET", "base_url": "https://{environment.compte}/v1" } });
        own_base(Some(&mut declaration), &environment, &all, &mut call).expect("adresse propre");
        assert_eq!(
            declaration["http"]["base_url"],
            "https://compte.exemple.test/v1"
        );
        assert_eq!(call.exact, vec!["api.exemple.test", "compte.exemple.test"]);
        // Sans adresse propre, ou à adresse écrite : rien ne change
        for unchanged in [
            json!({ "http": { "method": "GET" } }),
            json!({ "http": { "base_url": "https://autre.exemple.test" } }),
        ] {
            let mut declaration = unchanged.clone();
            own_base(Some(&mut declaration), &environment, &all, &mut call).expect("inchangée");
            assert_eq!(declaration, unchanged);
        }
        own_base(None, &environment, &all, &mut call).expect("sans déclaration");
        assert_eq!(call.exact.len(), 2);
        // Valeur absente ou hôte non déclaré : refusés
        let mut declaration = json!({ "http": { "base_url": "https://{environment.compte}" } });
        assert!(own_base(Some(&mut declaration), &Map::new(), &all, &mut call).is_err());
        let few = hosts(&["api.exemple.test"], &[]);
        assert!(own_base(Some(&mut declaration), &environment, &few, &mut call).is_err());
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
