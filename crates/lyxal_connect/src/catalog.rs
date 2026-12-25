//! Catalogue des connecteurs côté Rust : [`Catalog`].
//!
//! * **Profils** : ce que l'exécution retient de l'en-tête de la version en service (débit
//!   déclaré, moyen d'authentification connu du binaire), lus dans le résultat de
//!   `fn::connect_operation_prepare` (aucun aller-retour de plus) et gardés en mémoire sous la
//!   clé `<connecteur>@<majeure>` **et** l'empreinte : une nouvelle installation change
//!   l'empreinte, le profil est alors relu (le cache n'a pas besoin d'être vidé par un
//!   événement). Le profil vaut pour tous les services du connecteur (un compte, une connexion,
//!   un débit, décision L34). Une version qui désigne un moyen d'authentification inconnu du
//!   binaire est refusée (`CONNECT_DEFINITION_INVALID`).
//! * **Liste et recherche** : connecteurs installés (`fn::connect_definition_list`), catalogue
//!   publié (`fn::connect_package_list`) et recherche par opération
//!   (`fn::connect_operation_search`, décision L38), au nom de l'appelant ; la console les
//!   appelle aussi directement.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use lyxal_outbound::{header::HeaderName, WaitHeader, WaitUnit};
use serde_json::Value;

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID};
use crate::models::{
    DefinitionListParams, DefinitionListResult, OperationPrepared, OperationSearchParams,
    OperationSearchResult, PackageListParams, PackageListResult,
};
use crate::schemes;
use crate::store::ConnectStore;

/// Portée d'un seau de débit (`rate_limit.level` des données).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLevel {
    /// Un seau par connexion (défaut).
    Connection,
    /// Un seau par application OAuth (quotas d'une application), sinon par connexion.
    App,
    /// Un seau par connecteur pour toute l'installation.
    Provider,
}

/// Débit déclaré par un connecteur (`rate_limit: { per_second, level }`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateSpec {
    /// Requêtes par seconde pour l'ensemble des nœuds (divisées entre les nœuds vivants).
    pub per_second: u32,
    /// Portée du seau.
    pub level: RateLevel,
}

/// Profil d'exécution d'une version en service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// Connecteur.
    pub connector: String,
    /// Version.
    pub version: String,
    /// Empreinte du texte de la version.
    pub fingerprint: String,
    /// Débit déclaré.
    pub rate: Option<RateSpec>,
    /// En-tête d'attente propre au service (`rate_limit.wait`).
    pub wait: Option<WaitHeader>,
}

impl Profile {
    /// Profil lu dans le résultat de la préparation d'un appel.
    pub fn from_prepared(prepared: &OperationPrepared) -> ConnectResult<Self> {
        if !schemes::AUTH.contains(&prepared.apply.as_str()) {
            return Err(ConnectError::refused(
                DEFINITION_INVALID,
                format!(
                    "{} : moyen d'authentification inconnu du binaire",
                    prepared.connector
                ),
            ));
        }
        let limit = prepared
            .rate_limit
            .clone()
            .map(lyxal_surreal::Value::into_json_value);
        let rate = limit.as_ref().and_then(rate_spec);
        let wait = limit
            .as_ref()
            .and_then(|limit| limit.get("wait"))
            .and_then(wait_header);
        Ok(Self {
            connector: prepared.connector.clone(),
            version: prepared.version.clone(),
            fingerprint: prepared.fingerprint.clone(),
            rate,
            wait,
        })
    }
}

/// Unités d'un en-tête d'attente (`rate_limit.wait.unit`).
pub const WAIT_UNITS: &[(&str, WaitUnit)] = &[
    ("seconds", WaitUnit::Seconds),
    ("milliseconds", WaitUnit::Milliseconds),
    ("unix_seconds", WaitUnit::UnixSeconds),
    ("unix_milliseconds", WaitUnit::UnixMilliseconds),
];

/// Unité de nom `name`.
pub(crate) fn wait_unit(name: &str) -> Option<WaitUnit> {
    WAIT_UNITS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, unit)| *unit)
}

/// En-tête d'attente d'un objet `rate_limit.wait` : `{ header, unit }`.
fn wait_header(value: &Value) -> Option<WaitHeader> {
    let text = |name: &str| value.get(name).and_then(Value::as_str);
    Some(WaitHeader {
        name: HeaderName::from_bytes(text("header")?.as_bytes()).ok()?,
        unit: wait_unit(text("unit")?)?,
    })
}

/// Débit d'un objet `rate_limit` : `per_second` (nombre positif, arrondi au-dessus), `level`
/// (`connection` par défaut, `app`, `provider`). Absent ou nul : aucun seau.
fn rate_spec(value: &Value) -> Option<RateSpec> {
    let per_second = value.get("per_second").and_then(Value::as_f64)?;
    if !per_second.is_finite() || per_second <= 0.0 {
        return None;
    }
    let level = match value.get("level").and_then(Value::as_str) {
        Some("app") => RateLevel::App,
        Some("provider") => RateLevel::Provider,
        _ => RateLevel::Connection,
    };
    Some(RateSpec {
        // Borné : un débit déclaré absurde ne fait pas déborder le seau
        per_second: per_second.ceil().min(10_000.0) as u32,
        level,
    })
}

/// Catalogue des connecteurs : profils d'exécution gardés par version en service.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    profiles: Arc<Mutex<HashMap<String, Arc<Profile>>>>,
}

impl Catalog {
    /// Catalogue vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Profil de la version préparée : gardé, ou relu si l'empreinte a changé (publication).
    pub fn profile(&self, prepared: &OperationPrepared) -> ConnectResult<Arc<Profile>> {
        let key = format!("{}@{}", prepared.connector, prepared.major);
        let mut profiles = self.profiles.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(profile) = profiles.get(&key) {
            if profile.fingerprint == prepared.fingerprint {
                return Ok(profile.clone());
            }
        }
        let profile = Arc::new(Profile::from_prepared(prepared)?);
        profiles.insert(key, profile.clone());
        Ok(profile)
    }

    /// Connecteurs en service permis pour la portée, avec recherche plein texte (`query`), au nom
    /// de l'appelant (`fn::connect_definition_list`).
    pub async fn list(
        &self,
        caller: &ConnectStore,
        params: DefinitionListParams,
    ) -> ConnectResult<DefinitionListResult> {
        Ok(caller.definition_list(params).await?)
    }

    /// Catalogue publié (paquets enregistrés, installés ou non), au nom de l'appelant
    /// (`fn::connect_package_list`).
    pub async fn packages(
        &self,
        caller: &ConnectStore,
        params: PackageListParams,
    ) -> ConnectResult<PackageListResult> {
        Ok(caller.package_list(params).await?)
    }

    /// Recherche par opération dans les paquets enregistrés, au nom de l'appelant
    /// (`fn::connect_operation_search`, décision L38).
    pub async fn search(
        &self,
        caller: &ConnectStore,
        params: OperationSearchParams,
    ) -> ConnectResult<OperationSearchResult> {
        Ok(caller.operation_search(params).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rate_limits_are_read() {
        assert_eq!(
            rate_spec(&json!({ "per_second": 1.5, "level": "app" })),
            Some(RateSpec {
                per_second: 2,
                level: RateLevel::App
            })
        );
        assert_eq!(
            rate_spec(&json!({ "per_second": 25 })).map(|r| r.level),
            Some(RateLevel::Connection)
        );
        assert_eq!(rate_spec(&json!({ "per_second": 0 })), None);
        assert_eq!(rate_spec(&json!({ "burst": 3 })), None);
    }
}
