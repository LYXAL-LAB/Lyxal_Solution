//! Applications OAuth (`fn::connect_app_*`).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectDatetime, ConnectRecordId, ConnectValue};

/// Application OAuth, sans secret (chemin du secret client dans `lyxal_secrets`).
#[derive(Debug, Clone, SurrealValue)]
pub struct AppView {
    /// Identifiant.
    pub id: ConnectRecordId,
    /// Organisation (`None` : installation).
    pub tenant: Option<ConnectRecordId>,
    /// Connecteur.
    pub connector: String,
    /// Libellé.
    pub label: String,
    /// Identifiant du client chez le fournisseur.
    pub client_id: String,
    /// Paramètres non secrets.
    pub settings: ConnectValue,
    /// Application propre à une connexion (connecteur à adresse choisie) : réglages fixés à la
    /// création, une seule connexion, supprimée avec elle.
    #[surreal(default)]
    pub dedicated: bool,
    /// Chemin du secret client.
    pub secret_path: String,
    /// Chemin de la clé de signature des requêtes dans `lyxal_secrets`, quand un moyen du
    /// connecteur déclare `request_signature` (lot M3) ; `None` : le connecteur ne signe pas.
    pub signing_key_path: Option<String>,
    /// La clé de signature est rangée (jamais la clé).
    #[surreal(default)]
    pub signing_key_configured: bool,
    /// `active` ou `disabled`.
    pub state: String,
    /// Création.
    pub created_at: ConnectDatetime,
    /// Dernière modification.
    pub updated_at: ConnectDatetime,
}

/// Paramètres de `fn::connect_app_create`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AppCreateParams {
    /// Organisation ; `None` : installation.
    pub tenant: Option<String>,
    /// Connecteur à moyen OAuth.
    pub connector: String,
    /// Libellé.
    pub label: String,
    /// Identifiant du client.
    pub client_id: String,
    /// Paramètres non secrets.
    pub settings: Option<ConnectValue>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_app_update` : un champ absent est conservé.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AppUpdateParams {
    /// Application (`connect_app:…`).
    pub app: String,
    /// Libellé.
    pub label: Option<String>,
    /// Identifiant du client.
    pub client_id: Option<String>,
    /// Paramètres non secrets.
    pub settings: Option<ConnectValue>,
    /// `active` pour réactiver.
    pub state: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_app_get`, `_disable`, `_delete`, `_discard`,
/// `_signing_key_stored`, `_signing_key_destroy`, `_secret_destroy`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AppRefParams {
    /// Application.
    pub app: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_app_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AppListParams {
    /// Organisation ; `None` : installation.
    pub tenant: Option<String>,
    /// Connecteur.
    pub connector: Option<String>,
    /// Taille de la page.
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_app_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AppListResult {
    /// Page.
    pub items: Vec<AppView>,
    /// Total.
    pub total: i64,
}

/// Résultat de `fn::connect_app_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AppDeleted {
    /// Application supprimée.
    pub app: ConnectRecordId,
}

/// Résultat de `fn::connect_app_secret_destroy` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct AppSecretDestroyed {
    /// Application.
    pub app: ConnectRecordId,
    /// Vrai : la fiche du secret client a été détruite ; faux : aucune fiche à son chemin, ou
    /// fiche que `lyxal_connect` ne possède pas seul (jamais détruite).
    pub destroyed: bool,
}

/// Résultat de `fn::connect_app_discard` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct AppDiscarded {
    /// Application retirée (secret client détruit).
    pub app: ConnectRecordId,
}

/// Paramètres de `fn::connect_app_resolve` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AppResolveParams {
    /// Organisation.
    pub tenant: String,
    /// Connecteur.
    pub connector: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_app_resolve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AppResolved {
    /// Application choisie.
    pub app: AppView,
    /// `organization` ou `installation`.
    pub scope: String,
}
