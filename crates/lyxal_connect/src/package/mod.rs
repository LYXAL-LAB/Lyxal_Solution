//! Paquet d'un connecteur (décisions L33 à L36, L40, L46 ; plan §4.1 à §4.3, §4.7, §4.13) : un
//! répertoire `connectors/<id>/` de plusieurs fichiers.
//!
//! * `connector.json` : en-tête (identifiant, version, libellés, hôtes, adresse de base, moyens
//!   d'authentification, débit, essai, « qui suis-je », services, déclencheurs) ;
//! * `services/<service>.json` : opérations déclarées d'un service (`{ "operations": [ … ] }`) ;
//! * `functions/<nom>.surql` : fonctions propres (cas particuliers et aides), sous la liste
//!   blanche de [`ConnectorChecker`].
//!
//! [`ConnectorPackage::check`] est le contrôle Rust d'un paquet, seul endroit de ces règles
//! (CI, enregistrement à la release, installation, publication à chaud) : disposition des
//! fichiers et tailles (règles `layout`, `size`), JSON fermé ([`format`], règle `json`),
//! déclarations cohérentes (liaisons, styles de pagination et d'erreur, corps, fonctions
//! propres présentes et utilisées, identifiants uniques ; règle `declaration`), fichiers
//! SurrealQL ([`ConnectorChecker::check_functions`]). Les règles de valeur (en-tête, schémas
//! d'entrée) sont ensuite celles de `lyxal_core`, à l'installation.
//!
//! Le paquet voyage en **liasse** : objet JSON `{ <chemin>: <texte> }` compressé (deflate,
//! `miniz_oxide`), embarqué ainsi dans le binaire (`build.rs`) et gardé ainsi en base
//! (`connect_package.bundle`, `connect_definition.bundle`, en Base64).
//!
//! **Empreinte** du paquet : SHA-256 (`lyxal_crypto`) de la liste triée des lignes
//! `<chemin>:<SHA-256 du fichier>` (une par fichier, terminée par un saut de ligne).
//!
//! Le répertoire d'un connecteur généré porte aussi les fichiers de la chaîne de génération
//! ([`GENERATION_FILES`] : `generate.toml`, `coverage.md`), qui ne font pas partie du paquet.

pub mod format;
mod generation;

pub use generation::GENERATION_FILES;

use std::collections::{BTreeMap, BTreeSet};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_crypto::sha256_hex;
use serde_json::{json, Value};

use crate::checker::{prefix, ConnectorChecker, Violation};
use crate::error::{ConnectError, ConnectResult, PACKAGE_INVALID};
use crate::models::HostList;
use crate::redirect;
use crate::request::{METHODS, RESERVED_HEADERS};
use crate::schemes;
use format::{
    AddressLabel, GraphqlBody, Header, Hosts, Http, Operation, ServiceFile, ADDRESS_SOURCES,
    ERROR_STYLES, PAGINATION_STYLES,
};

/// Opérations au plus par connecteur (décision L40).
pub const MAX_OPERATIONS: usize = 3000;
/// Services au plus par connecteur.
pub const MAX_SERVICES: usize = 64;
/// Déclencheurs au plus par connecteur.
pub const MAX_TRIGGERS: usize = 200;
/// Taille au plus d'un paquet (tous fichiers).
pub const MAX_PACKAGE_BYTES: usize = 16 * 1024 * 1024;
/// Taille au plus d'une liasse décompressée (textes et échappements JSON).
const MAX_BUNDLE_JSON_BYTES: usize = 2 * MAX_PACKAGE_BYTES;
/// Fichiers au plus d'un paquet.
pub const MAX_FILES: usize = 512;
/// Profondeur au plus d'un gabarit de corps ou d'en-tête JSON.
pub const MAX_TEMPLATE_DEPTH: usize = 8;
/// Taille au plus d'un document GraphQL déclaré.
pub const MAX_GRAPHQL_BYTES: usize = 64 * 1024;
/// Nombre maximal de types de succès d'un résultat en union (`errors.rejection.success`).
pub const MAX_UNION_SUCCESS: usize = 16;

/// Valeurs au plus d'un choix fermé d'hôtes (régions, centres de données).
pub const MAX_HOST_CHOICES: usize = 32;
/// Textes d'hôte au plus par valeur d'un choix fermé.
pub const MAX_HOST_TEXTS: usize = 8;

/// Paquet contrôlé.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectorPackage {
    /// Identifiant (nom du répertoire).
    pub id: String,
    /// Version `MAJEURE.MINEURE.CORRECTIF`.
    pub version: String,
    /// Version majeure (préfixe `v<majeure>` des fonctions propres).
    pub major: u32,
    /// Empreinte du paquet (hexadécimal).
    pub fingerprint: String,
    /// Fichiers (chemin relatif → texte).
    pub files: BTreeMap<String, String>,
    /// En-tête (`connector.json`, tel quel).
    pub header: Value,
    /// Opérations déclarées (JSON d'origine, `service` ajouté), dans l'ordre des services.
    pub operations: Vec<Value>,
    /// Services, dans l'ordre de l'en-tête.
    pub services: Vec<String>,
    /// Fonctions propres définies (noms sans `fn::`, triés).
    pub functions: Vec<String>,
    /// Liasse d'origine d'un paquet embarqué ou gardé en base : rendue telle quelle, jamais
    /// recompressée.
    bundle: Option<Vec<u8>>,
}

fn rule(rule: &'static str, file: &str, detail: impl Into<String>) -> Violation {
    Violation {
        rule,
        file: file.to_string(),
        line: 1,
        detail: detail.into(),
    }
}

/// `snake_case` de 1 à 64 caractères : segments `[a-z][a-z0-9]*` séparés par `_` (règle de
/// `fn::validation_snake_case_name` de `lyxal_core`, appliquée ensuite à l'installation).
pub fn snake_case(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text.split('_').all(|segment| {
            segment.starts_with(|c: char| c.is_ascii_lowercase())
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Nom d'en-tête HTTP en minuscules (1 à 64 caractères).
fn header_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// En-tête de réponse qui n'est jamais un résultat ni un curseur : transport, témoin,
/// authentification.
fn secret_header(name: &str) -> bool {
    RESERVED_HEADERS.contains(&name) || name == "set-cookie" || name.contains("token")
}

/// Pointeur JSON (RFC 6901) : vide, ou segments précédés de `/` (512 caractères au plus).
fn pointer(text: &str) -> bool {
    text.len() <= 512 && (text.is_empty() || text.starts_with('/'))
}

/// Liaison déclarée : chemin dans les paramètres de la fonction déclarée
/// (`input.limit`, `config.region`, `account.id`, `page.cursor`).
pub fn is_binding(text: &str) -> bool {
    let mut parts = text.split('.');
    let root = parts.next().unwrap_or_default();
    let rest: Vec<&str> = parts.collect();
    matches!(root, "input" | "config" | "account" | "page")
        && !rest.is_empty()
        && rest.iter().all(|part| {
            !part.is_empty()
                && part.len() <= 64
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
}

/// Fichiers d'une liasse (objet JSON `{ <chemin>: <texte> }` compressé).
pub fn files_from_bundle(bundle: &[u8]) -> ConnectResult<BTreeMap<String, String>> {
    let json = miniz_oxide::inflate::decompress_to_vec_with_limit(bundle, MAX_BUNDLE_JSON_BYTES)
        .map_err(|_| ConnectError::refused(PACKAGE_INVALID, "liasse illisible ou trop grande"))?;
    serde_json::from_slice(&json)
        .map_err(|_| ConnectError::refused(PACKAGE_INVALID, "liasse : objet de textes attendu"))
}

/// Fichiers d'une liasse en Base64 (forme gardée en base).
pub fn files_from_bundle_base64(bundle: &str) -> ConnectResult<BTreeMap<String, String>> {
    files_from_bundle(&bundle_bytes(bundle)?)
}

fn bundle_bytes(bundle: &str) -> ConnectResult<Vec<u8>> {
    STANDARD
        .decode(bundle)
        .map_err(|_| ConnectError::refused(PACKAGE_INVALID, "liasse : Base64 invalide"))
}

/// Liasse des fichiers (même forme que celle de `build.rs`).
pub fn bundle_of(files: &BTreeMap<String, String>) -> Vec<u8> {
    // Une table triée se sérialise toujours
    let json = serde_json::to_vec(files).unwrap_or_default();
    miniz_oxide::deflate::compress_to_vec(&json, 9)
}

/// Empreinte d'un paquet.
pub fn fingerprint(files: &BTreeMap<String, String>) -> String {
    let listing: String = files
        .iter()
        .map(|(path, text)| format!("{path}:{}\n", sha256_hex(text.as_bytes())))
        .collect();
    sha256_hex(listing.as_bytes())
}

impl ConnectorPackage {
    /// Contrôle les fichiers d'un paquet. `expected_id` : nom du répertoire (release, CI), ou
    /// `None` pour une publication à chaud. Rend le paquet, ou toutes les règles enfreintes.
    pub fn check(
        files: BTreeMap<String, String>,
        expected_id: Option<&str>,
    ) -> Result<Self, Vec<Violation>> {
        let mut violations = Vec::new();
        Self::layout(&files, &mut violations);
        if !violations.is_empty() {
            return Err(violations);
        }
        let header_text = &files["connector.json"];
        let (header, header_value) = match (
            serde_json::from_str::<Header>(header_text),
            serde_json::from_str::<Value>(header_text),
        ) {
            (Ok(header), Ok(value)) => (header, value),
            (Err(error), _) | (_, Err(error)) => {
                return Err(vec![Violation {
                    rule: "json",
                    file: "connector.json".to_string(),
                    line: error.line().max(1),
                    detail: json_detail(&error),
                }])
            }
        };
        let major = version_major(&header.version);
        if !snake_case(&header.id) || major.is_none() {
            return Err(vec![rule(
                "declaration",
                "connector.json",
                "id (snake_case) ou version (MAJEURE.MINEURE.CORRECTIF) invalide",
            )]);
        }
        let major = major.unwrap_or_default();
        if expected_id.is_some_and(|expected| expected != header.id) {
            violations.push(rule(
                "declaration",
                "connector.json",
                format!("identifiant {} différent du répertoire", header.id),
            ));
        }
        // Services : un fichier par service déclaré, rien d'autre
        let declared: Vec<&str> = header.services.iter().map(|s| s.id.as_str()).collect();
        let mut seen = BTreeSet::new();
        for service in &header.services {
            if !snake_case(&service.id) || !seen.insert(service.id.as_str()) {
                violations.push(rule(
                    "declaration",
                    "connector.json",
                    format!("service invalide ou répété : {}", service.id),
                ));
            }
            labels_check(&service.labels, "connector.json", &mut violations);
        }
        if header.services.len() > MAX_SERVICES || header.triggers.len() > MAX_TRIGGERS {
            violations.push(rule(
                "size",
                "connector.json",
                format!("{MAX_SERVICES} services et {MAX_TRIGGERS} déclencheurs au plus"),
            ));
        }
        for path in files.keys() {
            if let Some(name) = service_file(path) {
                if !declared.contains(&name) {
                    violations.push(rule("layout", path, "service absent de connector.json"));
                }
            }
        }
        for service in &declared {
            if !files.contains_key(&format!("services/{service}.json")) {
                violations.push(rule(
                    "layout",
                    "connector.json",
                    format!("fichier services/{service}.json absent"),
                ));
            }
        }
        // Fonctions propres : règles de chaque fichier et graphe des appels du paquet entier
        let checker = ConnectorChecker::new();
        let mut functions = BTreeSet::new();
        let sources = files
            .iter()
            .filter(|(p, _)| p.starts_with("functions/"))
            .map(|(p, t)| (p.as_str(), t.as_str()));
        match checker.check_files(sources, &header.id, major) {
            Ok(defined) => {
                for (path, name) in defined {
                    if !functions.insert(name.clone()) {
                        violations.push(rule(
                            "statement",
                            &path,
                            format!("fonction définie deux fois : {name}"),
                        ));
                    }
                }
            }
            Err(found) => violations.extend(found),
        }
        // Opérations
        let mut operations = Vec::new();
        let mut parsed: Vec<(String, String, Operation)> = Vec::new();
        for service in &declared {
            let path = format!("services/{service}.json");
            let Some(text) = files.get(&path) else {
                continue;
            };
            let (file, values) = match (
                serde_json::from_str::<ServiceFile>(text),
                serde_json::from_str::<Value>(text),
            ) {
                (Ok(file), Ok(value)) => (file, value),
                (Err(error), _) | (_, Err(error)) => {
                    violations.push(Violation {
                        rule: "json",
                        file: path.clone(),
                        line: error.line().max(1),
                        detail: json_detail(&error),
                    });
                    continue;
                }
            };
            let values = values
                .get("operations")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for (operation, mut value) in file.operations.into_iter().zip(values) {
                if let Some(object) = value.as_object_mut() {
                    object.insert("service".into(), json!(service));
                }
                operations.push(value);
                parsed.push((path.clone(), (*service).to_string(), operation));
            }
        }
        if parsed.len() > MAX_OPERATIONS {
            violations.push(rule(
                "size",
                "connector.json",
                format!("{MAX_OPERATIONS} opérations au plus"),
            ));
        }
        let ids: BTreeSet<&str> = parsed.iter().map(|(_, _, o)| o.id.as_str()).collect();
        if ids.len() != parsed.len() {
            violations.push(rule(
                "declaration",
                "connector.json",
                "identifiant d'opération répété",
            ));
        }
        let own = prefix(&header.id, major);
        let mut used = BTreeSet::new();
        let chosen_base = header
            .base_url
            .as_deref()
            .and_then(crate::address::chosen)
            .map(|(name, _)| name);
        // Textes d'hôte pris par l'adresse propre d'une opération
        let mut own_texts = BTreeSet::new();
        for ((path, _, operation), value) in parsed.iter().zip(&operations) {
            for name in unused_inputs(operation, value) {
                violations.push(rule(
                    "declaration",
                    path,
                    format!(
                        "{} : entrée {name} jamais employée par la requête",
                        operation.id
                    ),
                ));
            }
            operation_check(
                operation,
                path,
                &own,
                &functions,
                &parsed,
                header.hosts.as_ref(),
                &mut used,
                &mut violations,
            );
            for detail in crate::body_key::operation_problems(operation, &header.auth) {
                violations.push(rule(
                    "declaration",
                    path,
                    format!("{} : {detail}", operation.id),
                ));
            }
            // Hôte de base pris dans un choix fermé : les appels d'une connexion restent sur les
            // hôtes de sa valeur, une adresse propre à l'opération en prend donc un autre texte
            let own_base = operation.http.as_ref().and_then(|h| h.base_url.as_deref());
            if let Some(url) = own_base {
                let choice = crate::address::chosen(url);
                let declared = match (&chosen_base, &choice) {
                    (None, None) => true,
                    (Some(base), Some((name, text))) => {
                        base == name
                            && header
                                .address_labels
                                .get(name)
                                .and_then(|label| label.hosts.as_ref())
                                .is_some_and(|values| {
                                    values.values().all(|texts| texts.contains_key(text))
                                })
                    }
                    _ => false,
                };
                if !declared {
                    violations.push(rule(
                        "declaration",
                        path,
                        format!(
                            "{} : http.base_url : un texte du choix fermé d'hôtes de l'adresse de base ({{nom.texte}}), ou une adresse écrite quand elle n'en prend pas",
                            operation.id
                        ),
                    ));
                }
                own_texts.extend(choice);
            }
        }
        // Fonctions propres d'opération non déclarées : refusées (code mort)
        for name in &functions {
            let Some(rest) = name.strip_prefix(&own) else {
                continue;
            };
            let side = rest
                .strip_suffix("_request")
                .or_else(|| rest.strip_suffix("_response"));
            if side.is_some_and(|op| ids.contains(op)) && !used.contains(name) {
                violations.push(rule(
                    "declaration",
                    "functions",
                    format!("fonction propre non déclarée par son opération : {name}"),
                ));
            }
        }
        // Opérations désignées par l'en-tête
        let named = header
            .test
            .iter()
            .chain(header.whoami.iter())
            .chain(
                header
                    .auth
                    .iter()
                    .flat_map(|a| a.test.iter().chain(a.whoami.iter())),
            )
            .map(|r| r.operation.as_str())
            .chain(
                header
                    .triggers
                    .iter()
                    .filter_map(|t| t.operation.as_deref()),
            );
        for operation in named {
            if !ids.contains(operation) {
                violations.push(rule(
                    "declaration",
                    "connector.json",
                    format!("opération inconnue : {operation}"),
                ));
            }
        }
        for auth in &header.auth {
            if !schemes::AUTH.contains(&auth.kind.as_str()) {
                violations.push(rule(
                    "declaration",
                    "connector.json",
                    format!(
                        "moyen d'authentification inconnu du binaire : {}",
                        auth.kind
                    ),
                ));
            }
            if auth.header_config.is_some()
                && (auth.kind != "api_key_header"
                    || !auth.header_config.as_deref().is_some_and(snake_case))
            {
                violations.push(rule(
                    "declaration",
                    "connector.json",
                    "header_config : champ snake_case d'un moyen api_key_header",
                ));
            }
        }
        for (index, auth) in header.auth.iter().enumerate() {
            for detail in crate::composite::auth_problems(index, auth, &header.address_labels)
                .into_iter()
                .chain(crate::session::auth_problems(index, auth))
                .chain(crate::body_key::auth_problems(index, auth))
                .chain(crate::signing::auth_problems(
                    index,
                    auth,
                    header.destination.as_deref(),
                ))
                .chain(crate::token_params::auth_problems(
                    index,
                    auth,
                    header.destination.as_deref(),
                ))
                .chain(crate::oauth::auth_problems(
                    index,
                    auth,
                    header.whoami.is_some(),
                    header.destination.as_deref(),
                ))
            {
                violations.push(rule("declaration", "connector.json", detail));
            }
        }
        if let Some(wait) = header
            .rate_limit
            .as_ref()
            .and_then(|rate| rate.wait.as_ref())
        {
            if !header_name(&wait.header) || crate::catalog::wait_unit(&wait.unit).is_none() {
                violations.push(rule(
                    "declaration",
                    "connector.json",
                    "rate_limit.wait : en-tête en minuscules et unité de la liste".to_string(),
                ));
            }
        }
        address_check(&header, own_texts, &mut violations);
        if !violations.is_empty() {
            return Err(violations);
        }
        Ok(Self {
            id: header.id.clone(),
            version: header.version.clone(),
            major,
            fingerprint: fingerprint(&files),
            files,
            header: header_value,
            operations,
            services: declared.iter().map(|s| (*s).to_string()).collect(),
            functions: functions.into_iter().collect(),
            bundle: None,
        })
    }

    /// Paquet d'une liasse compressée (embarquée ou gardée en base).
    pub fn from_bundle(bundle: &[u8], expected_id: Option<&str>) -> ConnectResult<Self> {
        let files = files_from_bundle(bundle)?;
        let checked = Self::check(files, expected_id).map_err(|violations| {
            ConnectError::Forbidden(violations.into_iter().next().unwrap_or(Violation {
                rule: "layout",
                file: String::new(),
                line: 1,
                detail: String::new(),
            }))
        })?;
        Ok(Self {
            bundle: Some(bundle.to_vec()),
            ..checked
        })
    }

    /// Paquet d'une liasse en Base64 (forme gardée en base).
    pub fn from_bundle_base64(bundle: &str, expected_id: Option<&str>) -> ConnectResult<Self> {
        Self::from_bundle(&bundle_bytes(bundle)?, expected_id)
    }

    /// Liasse compressée du paquet : celle d'origine, ou compressée ici (publication à chaud).
    pub fn bundle(&self) -> Vec<u8> {
        self.bundle
            .clone()
            .unwrap_or_else(|| bundle_of(&self.files))
    }

    /// Liasse en Base64 (forme gardée en base).
    pub fn bundle_base64(&self) -> String {
        STANDARD.encode(self.bundle())
    }

    /// Texte des fichiers SurrealQL du paquet, dans l'ordre des chemins (installation).
    pub fn surql(&self) -> String {
        self.files
            .iter()
            .filter(|(path, _)| path.starts_with("functions/"))
            .map(|(_, text)| format!("{text}\n;\n"))
            .collect()
    }

    /// Résumés des opérations pour le catalogue (`fn::connect_package_register`) :
    /// `{ id, service, effect, scopes, labels }`.
    pub fn summaries(&self) -> Vec<Value> {
        self.operations
            .iter()
            .map(|op| {
                json!({
                    "id": op["id"],
                    "service": op["service"],
                    "effect": op["effect"],
                    "scopes": op.get("scopes").cloned().unwrap_or_else(|| json!([])),
                    "labels": op["labels"],
                })
            })
            .collect()
    }

    /// Profils des opérations pour le contrôle de l'en-tête (`fn::connect_definition_register`) :
    /// `{ id, service, effect, scopes, inputs }` (noms des champs d'entrée).
    pub fn profiles(&self) -> Vec<Value> {
        self.operations
            .iter()
            .map(|op| {
                let inputs: Vec<&String> = op
                    .pointer("/input/fields")
                    .and_then(Value::as_object)
                    .map(|fields| fields.keys().collect())
                    .unwrap_or_default();
                json!({
                    "id": op["id"],
                    "service": op["service"],
                    "effect": op["effect"],
                    "scopes": op.get("scopes").cloned().unwrap_or_else(|| json!([])),
                    "inputs": inputs,
                })
            })
            .collect()
    }

    /// Disposition des fichiers et tailles.
    fn layout(files: &BTreeMap<String, String>, violations: &mut Vec<Violation>) {
        if !files.contains_key("connector.json") {
            violations.push(rule("layout", "connector.json", "fichier absent"));
        }
        if files.len() > MAX_FILES {
            violations.push(rule("size", "", format!("{MAX_FILES} fichiers au plus")));
        }
        let total: usize = files.iter().map(|(p, t)| p.len() + t.len()).sum();
        if total > MAX_PACKAGE_BYTES {
            violations.push(rule(
                "size",
                "",
                format!("paquet de plus de {MAX_PACKAGE_BYTES} octets"),
            ));
        }
        for path in files.keys() {
            let known = path == "connector.json"
                || service_file(path).is_some_and(snake_case)
                || path
                    .strip_prefix("functions/")
                    .and_then(|f| f.strip_suffix(".surql"))
                    .is_some_and(snake_case);
            if !known {
                violations.push(rule("layout", path, "fichier hors de la disposition"));
            }
        }
    }
}

/// Nom du service d'un chemin `services/<id>.json`.
fn service_file(path: &str) -> Option<&str> {
    path.strip_prefix("services/")
        .and_then(|f| f.strip_suffix(".json"))
}

/// Version majeure d'un numéro `MAJEURE.MINEURE.CORRECTIF` (chiffres seulement).
pub fn version_major(version: &str) -> Option<u32> {
    let parts: Vec<&str> = version.split('.').collect();
    let numeric = |part: &&str| {
        !part.is_empty() && part.len() <= 6 && part.bytes().all(|b| b.is_ascii_digit())
    };
    match parts.as_slice() {
        [major, _, _] if parts.iter().all(numeric) => major.parse().ok(),
        _ => None,
    }
}

/// Détail d'une erreur JSON, sans extrait du fichier.
fn json_detail(error: &serde_json::Error) -> String {
    // Le message de serde nomme la clé ou le type en cause, jamais une valeur
    let text = error.to_string();
    text.split(" at line ")
        .next()
        .unwrap_or("JSON invalide")
        .to_string()
}

/// Choix fermé d'hôtes d'une étiquette (lot M4) : source `config`, sans pointeur ni règle (les
/// valeurs admises sont les clés), 1 à 32 valeurs courtes, les mêmes 1 à 8 textes pour chacune,
/// chaque texte étant un nom d'hôte complet déclaré par l'en-tête ; valeur par défaut connue.
fn choice_problems(
    label: &AddressLabel,
    choices: &BTreeMap<String, BTreeMap<String, String>>,
    hosts: Option<&Hosts>,
) -> Vec<String> {
    let mut problems = Vec::new();
    if label.source != "config" || label.pointer.is_some() || !label.pipeline.is_empty() {
        problems.push("hosts : source config, sans pointer ni pipeline".to_string());
    }
    if choices.is_empty() || choices.len() > MAX_HOST_CHOICES {
        problems.push(format!("hosts : 1 à {MAX_HOST_CHOICES} valeurs attendues"));
    }
    if label
        .default
        .as_ref()
        .is_some_and(|value| !choices.contains_key(value))
    {
        problems.push("default : valeur absente de hosts".to_string());
    }
    let declared = HostList {
        exact: hosts.map(|h| h.exact.clone()).unwrap_or_default(),
        suffixes: hosts.map(|h| h.suffixes.clone()).unwrap_or_default(),
    };
    let names: Option<Vec<&String>> = choices.values().next().map(|texts| texts.keys().collect());
    for (value, texts) in choices {
        if !snake_case(value) {
            problems.push(format!("hosts : valeur snake_case attendue ({value})"));
        }
        if texts.is_empty()
            || texts.len() > MAX_HOST_TEXTS
            || Some(texts.keys().collect()) != names
            || texts.keys().any(|text| !snake_case(text))
        {
            problems.push(format!(
                "hosts.{value} : les mêmes textes d'hôte (1 à {MAX_HOST_TEXTS}, snake_case) pour chaque valeur"
            ));
        }
        for (text, host) in texts {
            if !crate::address::host_name(host) {
                problems.push(format!("hosts.{value}.{text} : nom d'hôte complet attendu"));
            } else if !crate::address::declared(host, &declared) {
                problems.push(format!("hosts.{value}.{text} : hôte non déclaré"));
            }
        }
    }
    problems
}

/// Gabarits d'adresses et étiquettes déclarées (décision L42) : forme de chaque gabarit
/// ([`crate::address::template_labels`]), étiquettes déclarées et toutes utilisées, source
/// connue, pointeur pour la seule source `token`, règles du Core présentes ; une étiquette
/// `token` n'est connue qu'après l'échange du code, donc jamais dans les adresses
/// d'autorisation ni de jeton. `used_texts` : textes d'hôte déjà pris par l'adresse propre d'une
/// opération.
fn address_check(
    header: &Header,
    mut used_texts: BTreeSet<(String, String)>,
    violations: &mut Vec<Violation>,
) {
    let mut refuse = |detail: String| {
        violations.push(rule("declaration", "connector.json", detail));
    };
    let labels = &header.address_labels;
    for (name, label) in labels {
        if !snake_case(name) {
            refuse(format!("address_labels : nom snake_case attendu ({name})"));
        }
        if !ADDRESS_SOURCES.contains(&label.source.as_str()) {
            refuse(format!(
                "address_labels.{name}.source : config, app ou token"
            ));
        }
        if (label.source == "token")
            != label
                .pointer
                .as_deref()
                .is_some_and(|p| !p.is_empty() && pointer(p))
        {
            refuse(format!(
                "address_labels.{name}.pointer : exigé par la source token seulement"
            ));
        }
        if let Some(choices) = &label.hosts {
            for detail in choice_problems(label, choices, header.hosts.as_ref()) {
                refuse(format!("address_labels.{name}.{detail}"));
            }
            continue;
        }
        if label.default.is_some() {
            refuse(format!(
                "address_labels.{name}.default : choix fermé d'hôtes (hosts) seulement"
            ));
        }
        if label.pipeline.is_empty() || label.pipeline.iter().any(|step| !step.is_object()) {
            refuse(format!(
                "address_labels.{name}.pipeline : règles du Core attendues"
            ));
        }
    }
    let mut addresses: Vec<(&str, &str)> = header
        .base_url
        .iter()
        .map(|url| ("base_url", url.as_str()))
        .collect();
    for auth in &header.auth {
        for (field, url) in [
            ("authorize_url", &auth.authorize_url),
            ("token_url", &auth.token_url),
            ("revoke_url", &auth.revoke_url),
        ] {
            if let Some(url) = url {
                addresses.push((field, url.as_str()));
            }
        }
        // Moyen `session` : adresses de connexion et de déconnexion
        if let Some(login) = &auth.login {
            addresses.push(("login.url", login.url.as_str()));
        }
        if let Some(logout) = &auth.logout {
            addresses.push(("logout.url", logout.url.as_str()));
        }
    }
    let mut used = BTreeSet::new();
    // Région d'une signature AWS prise dans une étiquette (`{region}`)
    for auth in &header.auth {
        if let Some(name) = auth
            .region
            .as_deref()
            .and_then(crate::composite::single_label)
        {
            used.insert(name.to_string());
        }
    }
    for (field, url) in addresses {
        let found = match crate::address::template_labels(url) {
            Ok(found) => found,
            Err(detail) => {
                // Adresse sans étiquette : sa forme est contrôlée par le Core à l'installation
                if url.contains(['{', '}']) {
                    refuse(format!("{field} : {detail}"));
                }
                continue;
            }
        };
        for (name, position) in found {
            let choices = labels.get(&name).and_then(|label| label.hosts.as_ref());
            match (&position, choices) {
                (crate::address::Position::Choice(text), Some(choices)) => {
                    if !choices.values().all(|texts| texts.contains_key(text)) {
                        refuse(format!("{field} : texte d'hôte non déclaré {name}.{text}"));
                    }
                    used_texts.insert((name.clone(), text.clone()));
                }
                (crate::address::Position::Choice(_), None) if labels.contains_key(&name) => {
                    refuse(format!("{field} : {name} n'est pas un choix fermé d'hôtes"));
                }
                (_, Some(_)) if !matches!(position, crate::address::Position::Choice(_)) => {
                    refuse(format!(
                        "{field} : choix fermé d'hôtes {name} : {{{name}.<texte>}} attendu, à la place de l'hôte"
                    ));
                }
                _ => {}
            }
            if position == crate::address::Position::Leading
                && labels.get(&name).is_some_and(|l| l.source != "token")
            {
                refuse(format!(
                    "{field} : début d'hôte {{{name}.*}} réservé à la source token"
                ));
            }
            match labels.get(&name) {
                None => refuse(format!("{field} : étiquette non déclarée {name}")),
                Some(label)
                    if label.source == "token"
                        && matches!(field, "authorize_url" | "token_url") =>
                {
                    refuse(format!(
                        "{field} : étiquette token {name} inconnue avant l'échange du code"
                    ));
                }
                Some(label)
                    if label.source != "config" && matches!(field, "login.url" | "logout.url") =>
                {
                    // Ni application ni réponse d'un point de jeton pour un moyen session
                    refuse(format!(
                        "{field} : étiquette {} {name} refusée à un moyen session",
                        label.source
                    ));
                }
                Some(_) => {}
            }
            used.insert(name);
        }
    }
    for name in labels.keys() {
        if !used.contains(name) {
            refuse(format!("address_labels.{name} : étiquette inutilisée"));
        }
    }
    for (name, label) in labels {
        let texts: BTreeSet<&String> = label
            .hosts
            .iter()
            .flat_map(|choices| choices.values().flat_map(BTreeMap::keys))
            .collect();
        for text in texts {
            if used.contains(name) && !used_texts.contains(&(name.clone(), text.clone())) {
                refuse(format!(
                    "address_labels.{name}.hosts : texte d'hôte inutilisé {text}"
                ));
            }
        }
    }
}

/// Contrôle d'un corps GraphQL déclaré (décision L44) : document littéral d'une seule opération,
/// `query` (ou forme abrégée `{ … }`) pour une lecture, `mutation` pour une écriture, jamais
/// `subscription` ; variables en gabarit d'objet ; nom d'opération GraphQL.
fn graphql_check(graphql: &GraphqlBody, effect: &str, refuse: &mut impl FnMut(String)) {
    if graphql.query.trim().is_empty() || graphql.query.len() > MAX_GRAPHQL_BYTES {
        refuse(format!(
            "http.body.graphql.query : 1 à {MAX_GRAPHQL_BYTES} octets"
        ));
    }
    let definitions = graphql_definitions(&graphql.query).unwrap_or_default();
    let operations: Vec<&str> = definitions
        .iter()
        .map(String::as_str)
        .filter(|kind| *kind != "fragment")
        .collect();
    let expected = if effect == "write" {
        "mutation"
    } else {
        "query"
    };
    let kind = match operations.as_slice() {
        ["{"] => "query",
        [kind] => kind,
        _ => "",
    };
    if kind != expected {
        refuse(format!(
            "http.body.graphql.query : une seule opération, {expected} pour l'effet {effect}"
        ));
    }
    if graphql
        .variables
        .as_ref()
        .is_some_and(|v| !v.is_object() || !template(v, 0))
    {
        refuse("http.body.graphql.variables : gabarit d'objet".into());
    }
    if graphql
        .operation_name
        .as_deref()
        .is_some_and(|name| !graphql_name(name))
    {
        refuse("http.body.graphql.operation_name : nom GraphQL".into());
    }
}

/// Nom GraphQL (opération, type) : lettres ASCII, chiffres et `_`, sans chiffre en tête, 128
/// caractères au plus.
fn graphql_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Genre de chaque définition de premier niveau d'un document GraphQL (`query`, `mutation`,
/// `subscription`, `fragment`, ou `{` pour la forme abrégée d'une requête), chaînes et
/// commentaires écartés ; `None` si les accolades ne s'équilibrent pas.
fn graphql_definitions(document: &str) -> Option<Vec<String>> {
    let bytes = document.as_bytes();
    let mut kinds = Vec::new();
    let mut depth = 0usize;
    // Parenthèses ouvertes hors d'un ensemble de sélection : définitions de variables et
    // arguments de directives, dont les valeurs par défaut peuvent être des objets `{ ... }`
    let mut parens = 0usize;
    let mut expecting = true;
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        match byte {
            b'#' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'"' => {
                let block = bytes[i..].starts_with(b"\"\"\"");
                let close: &[u8] = if block { b"\"\"\"" } else { b"\"" };
                i += close.len();
                loop {
                    if i >= bytes.len() {
                        return None;
                    }
                    if bytes[i] == b'\\' {
                        i += 2;
                        continue;
                    }
                    if bytes[i..].starts_with(close) {
                        i += close.len() - 1;
                        break;
                    }
                    i += 1;
                }
            }
            b'(' if depth == 0 => parens += 1,
            b')' if depth == 0 => parens = parens.checked_sub(1)?,
            b'{' | b'}' if depth == 0 && parens > 0 => {}
            b'{' => {
                if depth == 0 && expecting {
                    kinds.push("{".to_string());
                    expecting = false;
                }
                depth += 1;
            }
            b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    expecting = true;
                }
            }
            _ if depth == 0 && parens == 0 && expecting && byte.is_ascii_alphabetic() => {
                let end = document[i..]
                    .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .map_or(bytes.len(), |n| i + n);
                kinds.push(document[i..end].to_string());
                expecting = false;
                i = end;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    (depth == 0 && parens == 0).then_some(kinds)
}

fn labels_check(labels: &format::Labels, file: &str, violations: &mut Vec<Violation>) {
    let ok = |text: &str| !text.trim().is_empty() && text.chars().count() <= 200;
    if !ok(&labels.fr) || !ok(&labels.en) {
        violations.push(rule(
            "declaration",
            file,
            "libellés fr et en de 1 à 200 caractères",
        ));
    }
}

/// Contrôle d'une opération déclarée.
// Aide privée : chaque argument est une partie distincte du paquet lu
#[allow(clippy::too_many_arguments)]
fn operation_check(
    op: &Operation,
    file: &str,
    own: &str,
    functions: &BTreeSet<String>,
    all: &[(String, String, Operation)],
    hosts: Option<&Hosts>,
    used: &mut BTreeSet<String>,
    violations: &mut Vec<Violation>,
) {
    let mut refuse = |detail: String| {
        violations.push(rule("declaration", file, format!("{} : {detail}", op.id)));
    };
    if !snake_case(&op.id) {
        refuse("identifiant snake_case attendu".into());
    }
    if op.effect != "read" && op.effect != "write" {
        refuse("effect : read ou write".into());
    }
    if op.scopes.len() > 50 || op.scopes.iter().any(|s| s.is_empty() || s.len() > 256) {
        refuse("scopes : 50 portées de 1 à 256 caractères au plus".into());
    }
    if let Some(alternatives) = &op.scopes_any {
        let valid = (1..=50).contains(&alternatives.len())
            && !op.scopes.is_empty()
            && alternatives.iter().enumerate().all(|(at, one)| {
                (1..=10).contains(&one.len())
                    && one.iter().all(|s| !s.is_empty() && s.len() <= 256)
                    && !alternatives[..at].contains(one)
            });
        if !valid {
            refuse("scopes_any : avec scopes, 1 à 50 ensembles distincts de 1 à 10 portées".into());
        }
    }
    let label_ok = |text: &str| !text.trim().is_empty() && text.chars().count() <= 200;
    if !label_ok(&op.labels.fr) || !label_ok(&op.labels.en) {
        refuse("libellés fr et en de 1 à 200 caractères".into());
    }
    if op.input.as_ref().is_some_and(|input| !input.is_object()) {
        refuse("input : objet attendu".into());
    }
    if let Some(detail) = op.input.as_ref().and_then(cross_field_problem) {
        refuse(detail.into());
    }
    if let Some(header) = &op.idempotency_header {
        if op.effect != "write" || !header_name(header) {
            refuse("idempotency_header : en-tête en minuscules d'une écriture".into());
        }
    }
    if op.max_pages.is_some_and(|m| !(1..=100).contains(&m)) {
        refuse("max_pages : 1 à 100".into());
    }
    // Fonctions propres : présentes, et seule forme de leur côté
    for (own_side, suffix) in [
        (op.functions.request, "_request"),
        (op.functions.response, "_response"),
    ] {
        let name = format!("{own}{}{suffix}", op.id);
        if own_side {
            if functions.contains(&name) {
                used.insert(name);
            } else {
                refuse(format!("fonction propre {name} absente"));
            }
        }
    }
    match (&op.http, op.functions.request) {
        (None, false) => refuse("http attendu (ou fonction de requête propre)".into()),
        (Some(_), true) => refuse("http et fonction de requête propre exclusifs".into()),
        (Some(http), false) => http_check(http, &op.effect, hosts, &mut refuse),
        (None, true) => {}
    }
    // Une fonction de réponse propre lit elle-même la réponse : seuls le retrait des secrets, fait
    // par Rust avant elle,
    // et la forme attendue du corps, contrôlée par lui aussi, se déclarent
    let shaped = op.output.as_ref().is_some_and(|o| {
        o.pointer.is_some()
            || o.key.is_some()
            || o.empty.is_some()
            || o.keep.is_some()
            || o.headers.is_some()
            || (o.redact.is_none() && o.format.is_none())
    });
    if op.functions.response && (shaped || op.errors.is_some()) {
        refuse(
            "output (hors output.redact et output.format) et errors inutiles avec une fonction de réponse propre"
                .into(),
        );
    }
    for problem in crate::redact::problems(op) {
        refuse(problem);
    }
    if let Some(output) = &op.output {
        if output.pointer.as_deref().is_some_and(|p| !pointer(p))
            || output.key.as_deref().is_some_and(|k| !snake_case(k))
        {
            refuse("output : pointeur JSON et clé snake_case".into());
        }
        output_extras_check(output, &mut refuse);
        if let Some(format) = &output.format {
            if !crate::response::FORMATS.contains(&format.as_str()) {
                refuse(format!("output.format hors liste : {format}"));
            }
            // Texte et fichier : ni propriété à désigner, ni secret que l'on sache retirer ; plusieurs
            // parties : les deux, dans leurs parties JSON
            if (output.redact.is_some() && format != "multipart")
                || (output.pointer.is_some() && matches!(format.as_str(), "text" | "binary"))
            {
                refuse(
                    "output.format : sans output.redact (hors multipart), ni output.pointer pour text et binary"
                        .into(),
                );
            }
            // Réponse brute : connecteur à adresse choisie (HTTP générique) seulement
            if format == "raw" && hosts.is_some() {
                refuse("output.format raw : connecteur à adresse choisie seulement".into());
            }
        }
    }
    // Redirection suivie pour un fichier seulement : son adresse remplace la réponse
    let binary = op.output.as_ref().and_then(|o| o.format.as_deref()) == Some("binary");
    if op.http.as_ref().is_some_and(|h| h.redirect.is_some())
        && (!binary || op.pagination.is_some())
    {
        refuse("http.redirect : output.format binary, sans pagination".into());
    }
    if let Some(errors) = &op.errors {
        if !ERROR_STYLES.contains(&errors.style.as_str()) {
            refuse(format!("errors.style hors liste : {}", errors.style));
        }
        let wants_code = matches!(errors.style.as_str(), "json_pointer" | "success_code");
        if wants_code != errors.code.as_deref().is_some_and(pointer) {
            refuse(
                "errors.code : pointeur des styles json_pointer et success_code seulement".into(),
            );
        }
        // Code rendu dans un succès : valeur de réussite littérale ; pointeur vide (la réponse
        // entière) pour une réponse qui n'est qu'un booléen (faux : refus)
        let success = errors.success.as_ref().is_some_and(|v| match v {
            Value::String(text) => !text.is_empty() && text.len() <= 128,
            Value::Number(_) | Value::Bool(_) => true,
            _ => false,
        });
        if errors.style == "success_code" {
            let whole = errors.code.as_deref().is_some_and(str::is_empty);
            if !success || (whole && errors.success != Some(Value::Bool(true))) {
                refuse(
                    "errors success_code : pointeur code (vide : la réponse entière, avec success true seulement) et valeur success (texte, nombre ou booléen)"
                        .into(),
                );
            }
        } else if errors.success.is_some() {
            refuse("errors.success : style success_code seulement".into());
        }
        if errors
            .user_errors
            .as_deref()
            .is_some_and(|p| errors.style != "graphql_errors" || p.is_empty() || !pointer(p))
        {
            refuse("errors.user_errors : pointeur du style graphql_errors seulement".into());
        }
        if errors
            .partial
            .as_deref()
            .is_some_and(|p| op.effect != "write" || p.is_empty() || !pointer(p))
        {
            refuse("errors.partial : pointeur non vide d'une écriture seulement".into());
        }
        if let Some(rejection) = &errors.rejection {
            // Membre rendu d'une union : `__typename` sélectionné par le document de la mutation
            let selected = op
                .http
                .as_ref()
                .and_then(|http| http.body.as_ref())
                .and_then(|body| body.graphql.as_ref())
                .is_some_and(|graphql| graphql.query.contains("__typename"));
            let names = !rejection.success.is_empty()
                && rejection.success.len() <= MAX_UNION_SUCCESS
                && rejection.success.iter().all(|name| graphql_name(name))
                && rejection
                    .success
                    .iter()
                    .enumerate()
                    .all(|(at, name)| !rejection.success[..at].contains(name));
            if errors.style != "graphql_errors"
                || op.effect != "write"
                || !selected
                || !rejection.pointer.starts_with("/data/")
                || !pointer(&rejection.pointer)
                || !names
            {
                refuse(format!(
                    "errors.rejection : style graphql_errors d'une mutation qui sélectionne __typename, pointeur /data/… du résultat et 1 à {MAX_UNION_SUCCESS} noms de types de succès distincts"
                ));
            }
        }
    }
    if let Some(pagination) = &op.pagination {
        if op.functions.request && op.functions.response {
            refuse("pagination inutile avec deux fonctions propres".into());
        }
        if !PAGINATION_STYLES.contains(&pagination.style.as_str()) {
            refuse(format!(
                "pagination.style hors liste : {}",
                pagination.style
            ));
            return;
        }
        let style = pagination.style.as_str();
        let needs_param = matches!(
            style,
            "cursor_param" | "page_token" | "offset_limit" | "page_number"
        );
        let needs_next = matches!(
            style,
            "cursor_param"
                | "page_token"
                | "next_url"
                | "body_cursor"
                | "continue_operation"
                | "graphql_cursor"
        );
        let needs_size = matches!(style, "offset_limit" | "page_number");
        // Numéro ou rang posé dans le corps (field) à la place d'un paramètre de requête (param)
        let in_body = needs_size && pagination.field.is_some();
        if (needs_param && !in_body)
            != pagination
                .param
                .as_deref()
                .is_some_and(|p| !p.is_empty() && p.len() <= 64)
        {
            refuse(format!(
                "pagination.param : exigé par {style} seulement, jamais avec field"
            ));
        }
        if let Some(tie) = &pagination.tie {
            if style != "cursor_param" || pagination.next.is_none() || pagination.increasing {
                refuse(
                    "pagination.tie : cursor_param avec next, sans increasing, seulement".into(),
                );
            }
            if tie.param.is_empty()
                || tie.param.len() > 64
                || pagination.param.as_deref() == Some(tie.param.as_str())
                || tie.next.is_empty()
                || !pointer(&tie.next)
            {
                refuse("pagination.tie : { param (autre que pagination.param), next (pointeur) } attendu".into());
            }
        }
        if let Some(header) = &pagination.next_header {
            if style != "cursor_param" || pagination.next.is_some() {
                refuse(
                    "pagination.next_header : cursor_param seulement, à la place de next".into(),
                );
            }
            if !header_name(header) || secret_header(header) {
                refuse(format!("pagination.next_header : en-tête refusé {header}"));
            }
        }
        if needs_next
            != (pagination.next.as_deref().is_some_and(pointer) || pagination.next_header.is_some())
        {
            refuse(format!(
                "pagination.next : pointeur exigé par {style} seulement"
            ));
        }
        if pagination.size.as_ref().is_some_and(|s| {
            !needs_size
                || !(s.as_u64().is_some_and(|n| n > 0) || s.as_str().is_some_and(is_binding))
        }) {
            refuse(
                "pagination.size : liaison ou nombre, offset_limit et page_number seulement".into(),
            );
        }
        if pagination
            .max_rank
            .is_some_and(|rank| !needs_size || rank == 0 || pagination.size.is_none())
        {
            refuse(
                "pagination.max_rank : nombre positif, offset_limit et page_number à taille déclarée seulement"
                    .into(),
            );
        }
        if pagination.has_more.as_deref().is_some_and(|p| !pointer(p))
            || pagination.items.as_deref().is_some_and(|p| !pointer(p))
        {
            refuse("pagination : pointeurs JSON attendus".into());
        }
        if (matches!(style, "body_cursor" | "graphql_cursor") || in_body)
            != pagination
                .field
                .as_deref()
                .is_some_and(|f| !f.is_empty() && f.len() <= 64)
        {
            refuse(
                "pagination.field : exigé par body_cursor et graphql_cursor, permis à page_number et offset_limit seulement"
                    .into(),
            );
        }
        if in_body {
            // Champ du corps JSON ou variable du document, que l'appelant peut aussi donner : un
            // nom mal écrit ferait relire la première page sans fin
            let field = pagination.field.as_deref().unwrap_or_default();
            let body = op.http.as_ref().and_then(|h| h.body.as_ref());
            let place = body.and_then(|b| match &b.graphql {
                Some(graphql) => declares_variable(&graphql.query, field)
                    .then_some(graphql.variables.as_ref())
                    .flatten(),
                None => b.json.as_ref(),
            });
            let bound = place
                .and_then(|values| values.get(field))
                .and_then(Value::as_str)
                .is_some_and(|binding| binding.starts_with("input.") && is_binding(binding));
            if !bound {
                refuse(format!(
                    "pagination.field : champ du corps JSON ou variable GraphQL lié à une entrée attendu ({field})"
                ));
            }
        }
        if style == "graphql_cursor"
            && !op
                .http
                .as_ref()
                .and_then(|h| h.body.as_ref())
                .is_some_and(|b| b.graphql.is_some())
        {
            refuse("pagination graphql_cursor : corps graphql attendu".into());
        }
        if style == "body_cursor"
            && !op
                .http
                .as_ref()
                .and_then(|h| h.body.as_ref())
                .is_some_and(|b| b.json.as_ref().is_some_and(Value::is_object))
        {
            refuse("pagination body_cursor : corps JSON objet attendu".into());
        }
        if pagination
            .total
            .as_deref()
            .is_some_and(|p| !needs_size || p.is_empty() || !pointer(p))
        {
            refuse("pagination.total : pointeur de offset_limit et page_number seulement".into());
        }
        if pagination.step_by_size && (style != "offset_limit" || pagination.total.is_none()) {
            refuse("pagination.step_by_size : offset_limit avec total seulement".into());
        }
        // Total d'une liste par numéro de page, ou décalage qui avance de la taille demandée : la
        // taille d'une page doit être connue à chaque appel (nombre, ou entrée obligatoire ou à
        // valeur par défaut)
        if (style == "page_number" && pagination.total.is_some()) || pagination.step_by_size {
            let known = pagination.size.as_ref().is_some_and(|size| {
                size.is_u64()
                    || size
                        .as_str()
                        .and_then(|binding| binding.strip_prefix("input."))
                        .and_then(|name| op.input.as_ref()?.get("fields")?.get(name))
                        .is_some_and(|field| {
                            field.get("default").is_some_and(Value::is_u64)
                                || field.get("required") == Some(&Value::Bool(true))
                        })
            });
            if !known {
                refuse(
                    "pagination.total : taille connue attendue (nombre, ou entrée obligatoire ou à valeur par défaut)"
                        .into(),
                );
            }
        }
        if let Some(resume) = &pagination.resume {
            let field = resume
                .strip_prefix("input.")
                .and_then(|name| op.input.as_ref()?.get("fields")?.get(name));
            let optional = field.is_some_and(|f| f.get("required") != Some(&Value::Bool(true)));
            if style != "next_url" || !optional {
                refuse(
                    "pagination.resume : entrée facultative déclarée, style next_url seulement"
                        .into(),
                );
            }
            // Adresse remise par l'appelant et appelée avec le jeton : liée par un motif entier à
            // ce que l'opération lit
            let bound = field
                .and_then(|f| f.get("pipeline")?.as_array())
                .is_some_and(|steps| {
                    steps.iter().any(|step| {
                        step["rule"] == "regex"
                            && step["options"]["pattern"]
                                .as_str()
                                .is_some_and(anchored_https)
                    })
                });
            if !bound {
                refuse(
                    "pagination.resume : règle regex ancrée attendue sur l'entrée (^https://…$, sans alternative hors d'un groupe)"
                        .into(),
                );
            }
        }
        if pagination.stop_on_empty && !matches!(style, "cursor_param" | "page_token" | "next_url")
        {
            refuse(
                "pagination.stop_on_empty : cursor_param, page_token et next_url seulement".into(),
            );
        }
        if pagination.increasing
            && (!matches!(style, "cursor_param" | "body_cursor")
                || pagination.next.is_none()
                || pagination.stop_on_empty)
        {
            refuse(
                "pagination.increasing : cursor_param avec next ou body_cursor, sans stop_on_empty, seulement"
                    .into(),
            );
        }
        if style == "continue_operation" {
            let next = pagination.operation.as_deref().and_then(|name| {
                all.iter()
                    .map(|(_, _, o)| o)
                    .find(|o| o.id == name && o.effect == "read" && !o.functions.request)
            });
            if next.is_none() {
                refuse("pagination.operation : opération de suite déclarée, en lecture".into());
            }
        } else if pagination.operation.is_some() {
            refuse("pagination.operation : continue_operation seulement".into());
        }
    }
}

/// Vrai si le document GraphQL emploie la variable `$<name>` (nom entier).
fn declares_variable(query: &str, name: &str) -> bool {
    query.split('$').skip(1).any(|rest| {
        rest.strip_prefix(name)
            .is_some_and(|end| !end.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
    })
}

/// Règles entre champs d'un schéma d'entrée (lot F6) : `requires` (`{ <champ> = [champs exigés
/// avec lui] }`) et `zoned` (`{ fields, zone }` : date et heure sans décalage admise
/// avec le fuseau seulement) ne nomment que des champs déclarés.
fn cross_field_problem(input: &Value) -> Option<&'static str> {
    let fields = input.get("fields").and_then(Value::as_object);
    let known = |names: &Value| {
        names.as_array().is_some_and(|names| {
            (1..=8).contains(&names.len())
                && names.iter().enumerate().all(|(at, name)| {
                    !names[..at].contains(name)
                        && name
                            .as_str()
                            .is_some_and(|name| fields.is_some_and(|f| f.contains_key(name)))
                })
        })
    };
    if let Some(requires) = input.get("requires") {
        let valid = requires.as_object().is_some_and(|entries| {
            (1..=8).contains(&entries.len())
                && entries.iter().all(|(name, needed)| {
                    fields.is_some_and(|f| f.contains_key(name)) && known(needed)
                })
        });
        if !valid {
            return Some("input.requires : 1 à 8 { <champ> = [champs exigés] } déclarés attendus");
        }
    }
    if let Some(zoned) = input.get("zoned") {
        let valid = zoned.as_object().is_some_and(|object| {
            object.len() == 2
                && object.get("fields").is_some_and(known)
                && object
                    .get("zone")
                    .and_then(Value::as_str)
                    .is_some_and(|zone| fields.is_some_and(|f| f.contains_key(zone)))
        });
        if !valid {
            return Some("input.zoned : { fields, zone } de champs déclarés attendu");
        }
    }
    None
}

/// Contrôle de ce que la sortie rend à côté ou à la place de sa valeur : liste vide, champs
/// gardés, en-têtes de réponse (lot F6).
fn output_extras_check(output: &format::Output, refuse: &mut impl FnMut(String)) {
    if let Some(empty) = &output.empty {
        let list = empty.as_array().is_some_and(Vec::is_empty);
        if !list || output.pointer.as_deref().is_none_or(str::is_empty) {
            refuse("output.empty : [] avec un pointeur non vide seulement".into());
        }
    }
    let mut keys: BTreeSet<&str> = output.key.as_deref().into_iter().collect();
    for (field, entries, valid) in [
        ("keep", &output.keep, pointer as fn(&str) -> bool),
        ("headers", &output.headers, header_name as fn(&str) -> bool),
    ] {
        let Some(entries) = entries else { continue };
        if !(1..=8).contains(&entries.len()) {
            refuse(format!("output.{field} : 1 à 8 entrées"));
        }
        for (key, value) in entries {
            if !snake_case(key) || !valid(value) || value.is_empty() || !keys.insert(key) {
                refuse(format!(
                    "output.{field}.{key} : clé snake_case distincte et valeur attendues"
                ));
            }
            // Un en-tête du transport, d'un témoin ou d'une authentification n'est pas un résultat
            if field == "headers" && secret_header(value) {
                refuse(format!("output.headers.{key} : en-tête refusé {value}"));
            }
        }
    }
    // Une liste rendue seule n'a pas de place pour un champ de plus
    let alone = output.key.is_none() && output.pointer.as_deref().is_some_and(|p| !p.is_empty());
    if (output.keep.is_some() && output.key.is_none()) || (output.headers.is_some() && alone) {
        refuse("output.keep et output.headers : output.key attendue".into());
    }
    if (output.keep.is_some() || output.headers.is_some())
        && output
            .format
            .as_deref()
            .is_some_and(|format| format != "any")
    {
        refuse("output.keep et output.headers : réponse JSON seulement".into());
    }
}

/// Entrées déclarées que ni la requête ni la pagination n'emploient : l'appelant les donnerait
/// pour rien (paramètre oublié dans le chemin, ou à retirer). Une opération à fonction propre lit
/// ses entrées elle-même : non contrôlée.
fn unused_inputs(op: &Operation, declared: &Value) -> Vec<String> {
    fn bound<'a>(value: &'a Value, names: &mut BTreeSet<&'a str>) {
        match value {
            Value::String(text) => {
                if let Some(path) = text.strip_prefix("input.") {
                    names.insert(path.split('.').next().unwrap_or(path));
                }
            }
            Value::Array(items) => items.iter().for_each(|item| bound(item, names)),
            // Un littéral échappé n'est jamais une liaison
            Value::Object(_) if literal(value).is_some() => {}
            Value::Object(object) => object.values().for_each(|item| bound(item, names)),
            _ => {}
        }
    }
    if op.functions.request || op.functions.response {
        return Vec::new();
    }
    let mut names = BTreeSet::new();
    for part in ["http", "pagination"] {
        if let Some(value) = declared.get(part) {
            bound(value, &mut names);
        }
    }
    op.input
        .as_ref()
        .and_then(|input| input.get("fields")?.as_object())
        .into_iter()
        .flat_map(|fields| fields.keys())
        .filter(|name| !names.contains(name.as_str()))
        .cloned()
        .collect()
}

/// Accolade dans un texte du chemin : étiquette de la description prise pour un texte
/// (`{contentType}-ids`), qui serait envoyée telle quelle au service.
fn braced(segment: &Value) -> bool {
    match segment {
        Value::String(text) => text.contains(['{', '}']),
        Value::Object(object) => match object.get("join").or_else(|| object.get("$value")) {
            Some(Value::Array(parts)) => parts.iter().any(braced),
            Some(text) => braced(text),
            None => false,
        },
        _ => false,
    }
}

/// Contrôle de la forme HTTP déclarée.
fn http_check(http: &Http, effect: &str, hosts: Option<&Hosts>, refuse: &mut impl FnMut(String)) {
    if !METHODS.contains(&http.method.as_str()) {
        refuse(format!("http.method hors liste : {}", http.method));
    }
    if let Some(base_url) = &http.base_url {
        if !base_url_declared(base_url, hosts) {
            refuse(
                "http.base_url : adresse HTTPS sans étiquette, paramètre ni identifiants, d'un hôte déclaré (ou {nom.texte} d'un choix fermé d'hôtes)"
                    .into(),
            );
        }
    }
    if http.path.len() > crate::request::MAX_PATH_SEGMENTS {
        refuse("http.path : trop de segments".into());
    }
    for segment in &http.path {
        if braced(segment) {
            refuse("http.path : accolade dans un texte (liaison input.<champ> ou segment { \"join\": [parties] } attendu)".into());
        }
        let ok = match segment {
            Value::String(text) => !text.is_empty() && text != "." && text != "..",
            Value::Object(object) => match object.get("join") {
                // Valeur encodée deux fois quand un `/` l'exige (UUID de réunion de Zoom)
                None if object.len() == 1 && object.contains_key("double_encode") => object
                    .get("double_encode")
                    .and_then(Value::as_str)
                    .is_some_and(is_binding),
                // Segment composé : 2 à 4 parties, liaisons ou textes (identifiant suivi d'une
                // action, {name}:batchUpdate de Google)
                Some(Value::Array(parts)) if object.len() == 1 => {
                    (2..=4).contains(&parts.len())
                        && parts.iter().all(|part| match part {
                            Value::String(text) => !text.is_empty() && !text.contains('/'),
                            Value::Object(_) => literal(part).is_some_and(Value::is_string),
                            _ => false,
                        })
                }
                _ => literal(segment).is_some_and(Value::is_string),
            },
            _ => false,
        };
        if !ok {
            refuse(
                "http.path : segments textes, liaisons, { \"$value\": texte }, { \"join\": [parties] } ou { \"double_encode\": liaison }"
                    .into(),
            );
        }
    }
    if http.trailing_slash && http.path.is_empty() {
        refuse("http.trailing_slash : chemin non vide attendu".into());
    }
    if http.query.len() > crate::request::MAX_QUERY_PARAMS {
        refuse("http.query : trop de paramètres".into());
    }
    for (name, value) in &http.query {
        if name.is_empty() || name.len() > 256 || !scalar_binding(value) {
            refuse(format!("http.query.{name} : liaison ou littéral"));
        }
    }
    let headers = http.headers.keys().chain(http.json_headers.keys());
    let mut names = BTreeSet::new();
    for name in headers {
        if !header_name(name) || RESERVED_HEADERS.contains(&name.as_str()) || !names.insert(name) {
            refuse(format!("en-tête refusé : {name}"));
        }
    }
    for (name, value) in &http.headers {
        if !scalar_binding(value) {
            refuse(format!("http.headers.{name} : liaison ou littéral"));
        }
    }
    for (name, value) in &http.json_headers {
        if !value.is_object() || !template(value, 0) {
            refuse(format!("http.json_headers.{name} : gabarit d'objet"));
        }
    }
    if let Some(redirect) = &http.redirect {
        if http.method != "GET" || hosts.is_none() || !redirect::suffixes_valid(redirect) {
            refuse(
                "http.redirect : GET d'un connecteur à hôtes déclarés, 1 à 8 suffixes d'hôtes en minuscules à deux étiquettes au moins"
                    .into(),
            );
        }
    }
    if let Some(auth) = &http.auth {
        if !(auth == "default" || auth == "none" || schemes::AUTH.contains(&auth.as_str())) {
            refuse("http.auth : default, none ou un moyen".into());
        }
    }
    if let Some(body) = &http.body {
        let kinds = [
            body.json.is_some(),
            body.form.is_some(),
            body.encoder.is_some(),
            body.graphql.is_some(),
        ]
        .iter()
        .filter(|k| **k)
        .count();
        if kinds != 1 || body.value.is_some() != body.encoder.is_some() {
            refuse("http.body : json, form, graphql ou encoder avec value".into());
        }
        if let Some(graphql) = &body.graphql {
            graphql_check(graphql, effect, refuse);
            if http.method != "POST" {
                refuse("http.body.graphql : méthode POST".into());
            }
        }
        if body.json.as_ref().is_some_and(|j| !template(j, 0))
            || body.value.as_ref().is_some_and(|v| !template(v, 0))
        {
            refuse(format!(
                "http.body : gabarit de {MAX_TEMPLATE_DEPTH} niveaux au plus"
            ));
        }
        if let Some(form) = &body.form {
            if form.values().any(|v| !scalar_binding(v)) {
                refuse("http.body.form : liaison ou littéral par champ".into());
            }
        }
        if let Some(encoder) = &body.encoder {
            if !schemes::ENCODER.contains(&encoder.as_str()) {
                refuse(format!("http.body.encoder inconnu du binaire : {encoder}"));
            }
        }
        if http.method == "GET" {
            refuse("http.body : pas de corps pour GET".into());
        }
    }
}

/// Adresse de base propre à une opération : HTTPS, sans étiquette (`{…}`), paramètre, fragment,
/// port ni identifiants, dont l'hôte est un nom exact ou sous un suffixe déclaré par l'en-tête
/// (même règle que `fn::connect_host_declared` et le transport) ; ou hôte pris dans un choix
/// fermé (`https://{environment.compte}/v1`), sans autre étiquette : le choix est contrôlé avec
/// celui de l'adresse de base.
fn base_url_declared(url: &str, hosts: Option<&Hosts>) -> bool {
    let Some(hosts) = hosts else {
        return false;
    };
    if url.len() > crate::request::MAX_URL_BYTES {
        return false;
    }
    if url.contains(['{', '}']) {
        return !url.contains(['?', '#'])
            && crate::address::chosen(url).is_some()
            && crate::address::template_labels(url).is_ok_and(|labels| labels.len() == 1);
    }
    let Ok(parsed) = lyxal_outbound::Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str().map(str::to_ascii_lowercase) else {
        return false;
    };
    if parsed.scheme() != "https"
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
    {
        return false;
    }
    hosts.exact.iter().any(|h| h.eq_ignore_ascii_case(&host))
        || hosts.suffixes.iter().any(|s| {
            let s = s.to_ascii_lowercase();
            host == s || host.ends_with(&format!(".{s}"))
        })
}

/// Valeur littérale échappée `{ "$value": … }`.
fn literal(value: &Value) -> Option<&Value> {
    let object = value.as_object()?;
    (object.len() == 1).then(|| object.get("$value")).flatten()
}

/// Valeur d'un paramètre, d'un en-tête ou d'un champ de formulaire : liaison, texte, nombre,
/// booléen, ou littéral échappé d'une de ces formes.
fn scalar_binding(value: &Value) -> bool {
    match value {
        Value::String(_) | Value::Number(_) | Value::Bool(_) => true,
        Value::Object(_) => literal(value)
            .is_some_and(|v| matches!(v, Value::String(_) | Value::Number(_) | Value::Bool(_))),
        _ => false,
    }
}

/// Gabarit de corps : profondeur bornée.
fn template(value: &Value, depth: usize) -> bool {
    if depth > MAX_TEMPLATE_DEPTH {
        return false;
    }
    if literal(value).is_some() {
        return true;
    }
    match value {
        Value::Object(map) => map.values().all(|v| template(v, depth + 1)),
        Value::Array(items) => items.iter().all(|v| template(v, depth + 1)),
        _ => true,
    }
}

/// Motif d'une adresse HTTPS entière : `^https://…$`, sans alternative au premier niveau (elle
/// échapperait à l'une des deux ancres).
fn anchored_https(pattern: &str) -> bool {
    if !pattern.starts_with("^https://") || !pattern.ends_with('$') {
        return false;
    }
    let (mut depth, mut class, mut escaped) = (0_i32, false, false);
    for character in pattern.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' => escaped = true,
            '[' => class = true,
            ']' => class = false,
            '(' if !class => depth += 1,
            ')' if !class => depth -= 1,
            '|' if !class && depth == 0 => return false,
            _ => {}
        }
    }
    // Le `$` final doit être l'ancre, jamais un caractère échappé
    depth == 0 && !class && !pattern.ends_with("\\$")
}

#[cfg(test)]
mod tests;
