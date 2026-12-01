//! Catalogue des connecteurs côté Rust (plan §10) : [`Catalog`].
//!
//! * **Profils** : ce que l'exécution retient des données de la version en service (débit
//!   déclaré, moyen d'authentification connu du binaire), lus dans le résultat de
//!   `fn::connect_operation_prepare` (aucun aller-retour de plus) et gardés en mémoire sous la
//!   clé `<connecteur>@<majeure>` **et** l'empreinte : une publication à chaud change l'empreinte,
//!   le profil est alors relu (le cache n'a pas besoin d'être vidé par un événement). Une version
//!   qui désigne un moyen d'authentification inconnu du binaire est refusée
//!   (`CONNECT_DEFINITION_INVALID`).
//! * **Liste et recherche** : `fn::connect_definition_list` (recherche plein texte dans les
//!   libellés traduits, `query`) au nom de l'appelant ; la console l'appelle aussi directement.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID};
use crate::models::{DefinitionListParams, DefinitionListResult, OperationPrepared};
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
        let rate = prepared
            .rate_limit
            .clone()
            .map(lyxal_surreal::Value::into_json_value)
            .and_then(|rate| rate_spec(&rate));
        Ok(Self {
            connector: prepared.connector.clone(),
            version: prepared.version.clone(),
            fingerprint: prepared.fingerprint.clone(),
            rate,
        })
    }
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
