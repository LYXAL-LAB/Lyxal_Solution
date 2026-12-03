//! Réglages (`fn::connect_settings_get`, `fn::connect_settings_set`).

use lyxal_surreal::SurrealValue;

use super::types::ConnectValue;

/// Liste d'hôtes : noms exacts et suffixes de domaine.
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub struct HostList {
    /// Noms exacts.
    #[surreal(default)]
    pub exact: Vec<String>,
    /// Suffixes de domaine (le nom lui-même et ses sous-noms).
    #[surreal(default)]
    pub suffixes: Vec<String>,
}

/// Paramètres de `fn::connect_settings_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsGetParams {
    /// Organisation (`auth_organization:…`) ; `None` : installation.
    pub tenant: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_settings_set` : un champ absent est conservé.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsSetParams {
    /// Organisation ; `None` : installation.
    pub tenant: Option<String>,
    /// Installation seulement : connecteurs permis.
    pub allowed_connectors: Option<Vec<String>>,
    /// Installation seulement : hôtes permis au connecteur HTTP générique.
    pub http_allowed_hosts: Option<HostList>,
    /// Hôtes refusés au connecteur HTTP générique.
    pub http_denied_hosts: Option<HostList>,
    /// Taille maximale d'un webhook reçu, en octets (1 024 à 1 048 576).
    pub webhook_max_bytes: Option<i64>,
    /// Conservation de la boîte d'arrivée, en jours (1 à 30).
    pub inbox_retention_days: Option<i64>,
    /// Installation seulement : marge de renouvellement, en secondes (30 à 3 600).
    pub refresh_margin_seconds: Option<i64>,
    /// Jours d'échecs continus avant abandon (1 à 30).
    pub refresh_failure_days: Option<i64>,
    /// Installation seulement : conservation des compteurs d'utilisation, en jours (30 à 3 650).
    pub usage_retention_days: Option<i64>,
    /// Qui crée une connexion : `members` ou `admins`.
    pub connection_creation: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Réglages effectifs d'une portée.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct SettingsEffective {
    /// Connecteurs permis (`None` : tous).
    pub allowed_connectors: Option<Vec<String>>,
    /// Connecteurs désactivés (installation et organisation).
    pub disabled_connectors: Vec<String>,
    /// Hôtes permis au connecteur HTTP générique.
    pub http_allowed_hosts: HostList,
    /// Hôtes refusés au connecteur HTTP générique.
    pub http_denied_hosts: HostList,
    /// Taille maximale d'un webhook reçu, en octets.
    pub webhook_max_bytes: i64,
    /// Conservation de la boîte d'arrivée, en jours.
    pub inbox_retention_days: i64,
    /// Marge de renouvellement, en secondes.
    pub refresh_margin_seconds: i64,
    /// Jours d'échecs continus avant abandon.
    pub refresh_failure_days: i64,
    /// Conservation des compteurs d'utilisation, en jours.
    pub usage_retention_days: i64,
    /// Qui crée une connexion.
    pub connection_creation: String,
}

/// Résultat de `fn::connect_settings_get` et `fn::connect_settings_set`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SettingsResult {
    /// Valeurs appliquées.
    pub effective: SettingsEffective,
    /// Valeurs propres à la portée.
    pub own: ConnectValue,
}
