//! Connexions (`fn::connect_connection_*`).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectDatetime, ConnectRecordId, ConnectValue, ConnectionState, Visibility};

/// Santé du renouvellement d'une connexion.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshHealth {
    /// Dernier renouvellement réussi.
    pub last_success: Option<ConnectDatetime>,
    /// Dernier renouvellement en échec.
    pub last_failure: Option<ConnectDatetime>,
    /// Échecs depuis le dernier succès.
    pub attempts: i64,
    /// Renouvellement abandonné.
    pub exhausted: bool,
}

/// Compte de service d'une connexion `oauth2_jwt_bearer` (plan §5.3), non secret : la clé
/// privée est dans `lyxal_secrets`, jamais ici.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct ServiceAccountRef {
    /// Adresse du compte de service (émetteur de l'assertion).
    pub client_email: String,
    /// Identifiant de la clé (`kid` de l'assertion).
    pub key_id: Option<String>,
    /// Utilisateur incarné (`sub`, délégation à l'échelle du domaine) ; absent : le compte de
    /// service lui-même.
    pub subject: Option<String>,
}

/// Compte de service lu par l'hôte dans la clé JSON, remis à `fn::connect_connection_create`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ServiceAccountParams {
    /// Adresse du compte de service.
    pub client_email: String,
    /// Identifiant de la clé.
    pub key_id: Option<String>,
}

/// Application GitHub d'une connexion `github_app_installation` (PR A7), non secrète : la clé
/// privée est dans `lyxal_secrets`, l'installation dans les étiquettes d'adresse (`address`).
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct AppInstallationRef {
    /// Identifiant de l'application (numéro ou identifiant client : émetteur du jeton de
    /// l'application).
    pub app_id: String,
}

/// Application GitHub remise à `fn::connect_connection_create` (identifiant vérifié par le Core).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AppInstallationParams {
    /// Identifiant de l'application.
    pub app_id: String,
}

/// Connexion, sans secret (chemin des identifiants dans `lyxal_secrets`).
#[derive(Debug, Clone, SurrealValue)]
pub struct ConnectionView {
    /// Identifiant.
    pub id: ConnectRecordId,
    /// Organisation.
    pub tenant: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Version majeure liée.
    pub major: i64,
    /// Moyen d'authentification.
    pub auth_mode: String,
    /// Application OAuth.
    pub app: Option<ConnectRecordId>,
    /// Propriétaire.
    pub owner: Option<ConnectRecordId>,
    /// Visibilité.
    pub visibility: Visibility,
    /// Rôles (visibilité `roles`).
    pub roles: Vec<String>,
    /// Libellé.
    pub label: String,
    /// Identifiant du compte extérieur.
    pub account_id: Option<String>,
    /// Libellé du compte extérieur.
    pub account_label: Option<String>,
    /// Configuration non secrète.
    pub config: ConnectValue,
    /// Valeurs des étiquettes d'adresse (décision L42), fixées à la création.
    pub address: Option<ConnectValue>,
    /// Compte de service (`oauth2_jwt_bearer`), fixé à la création.
    pub service_account: Option<ServiceAccountRef>,
    /// Application GitHub (`github_app_installation`), fixée à la création.
    pub app_installation: Option<AppInstallationRef>,
    /// Portées accordées (compte de service : portées demandées à la création).
    pub scopes: Vec<String>,
    /// Chemin des identifiants dans `lyxal_secrets`.
    pub secret_path: String,
    /// État.
    pub state: ConnectionState,
    /// Expiration du jeton d'accès.
    pub token_expires_at: Option<ConnectDatetime>,
    /// Santé du renouvellement.
    pub refresh: RefreshHealth,
    /// Dernier code d'erreur.
    pub last_error_code: Option<String>,
    /// Dernier essai.
    pub last_test_at: Option<ConnectDatetime>,
    /// Résultat du dernier essai.
    pub last_test_ok: Option<bool>,
    /// Dernier usage.
    pub last_used_at: Option<ConnectDatetime>,
    /// Création.
    pub created_at: ConnectDatetime,
    /// Dernière modification.
    pub updated_at: ConnectDatetime,
    /// Révocation.
    pub revoked_at: Option<ConnectDatetime>,
    /// Suppression.
    pub deleted_at: Option<ConnectDatetime>,
    /// Connexion supprimée dont des suppressions chez le fournisseur restent à reprendre : jeton
    /// gardé (ni révoqué ni détruit) jusqu'à la fin des reprises, au plus jusqu'à cette date.
    pub cleanup_until: Option<ConnectDatetime>,
    /// Destruction du secret d'une connexion supprimée (absente : nettoyage restant).
    pub secret_destroyed_at: Option<ConnectDatetime>,
}

/// Paramètres de `fn::connect_connection_create`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ConnectionCreateParams {
    /// Organisation.
    pub tenant: String,
    /// Connecteur.
    pub connector: String,
    /// Version majeure (la plus haute en service si absente).
    pub major: Option<i64>,
    /// Moyen : `none`, `api_key_header`, `api_key_query`, `basic`, `bearer`,
    /// `oauth2_client_credentials`, `oauth2_jwt_bearer`, `github_app_installation`,
    /// `composite_key`, `body_key`, `aws_sigv4`.
    pub auth_mode: String,
    /// Libellé.
    pub label: String,
    /// Visibilité (`private` par défaut).
    pub visibility: Option<Visibility>,
    /// Rôles (visibilité `roles`).
    pub roles: Option<Vec<String>>,
    /// Configuration non secrète.
    pub config: Option<ConnectValue>,
    /// Application (`client_credentials`).
    pub app: Option<String>,
    /// Compte de service (`oauth2_jwt_bearer` : lu par l'hôte dans la clé JSON).
    pub service_account: Option<ServiceAccountParams>,
    /// Utilisateur incarné (`oauth2_jwt_bearer`, délégation à l'échelle du domaine).
    pub subject: Option<String>,
    /// Portées demandées (`oauth2_jwt_bearer`), parmi celles du connecteur.
    pub scopes: Option<Vec<String>>,
    /// Application GitHub (`github_app_installation` : identifiant saisi avec la clé).
    pub app_installation: Option<AppInstallationParams>,
    /// Noms des parties saisies d'une clé composée (`composite_key`) ou de champs du corps
    /// (`body_key`), comparés aux parties
    /// déclarées ; les valeurs restent en Rust puis dans `lyxal_secrets`.
    pub credential_parts: Option<Vec<String>>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_connection_activate` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ConnectionActivateParams {
    /// Connexion.
    pub connection: String,
    /// Identifiant du compte extérieur.
    pub account_id: Option<String>,
    /// Libellé du compte extérieur.
    pub account_label: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_connection_get`, `_revoke`, `_delete`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ConnectionRefParams {
    /// Connexion.
    pub connection: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_connection_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ConnectionListParams {
    /// Organisation.
    pub tenant: String,
    /// Connecteur.
    pub connector: Option<String>,
    /// État (sans état : toutes sauf supprimées).
    pub state: Option<ConnectionState>,
    /// Taille de la page.
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_connection_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct ConnectionListResult {
    /// Page.
    pub items: Vec<ConnectionView>,
    /// Total.
    pub total: i64,
}

/// Paramètres de `fn::connect_connection_update` : un champ absent est conservé.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ConnectionUpdateParams {
    /// Connexion.
    pub connection: String,
    /// Libellé.
    pub label: Option<String>,
    /// Visibilité.
    pub visibility: Option<Visibility>,
    /// Rôles.
    pub roles: Option<Vec<String>>,
    /// Configuration non secrète.
    pub config: Option<ConnectValue>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_connection_test_record` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ConnectionTestParams {
    /// Connexion.
    pub connection: String,
    /// Essai réussi.
    pub ok: bool,
    /// Code d'erreur (sans détail sensible).
    pub code: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_connection_usable_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct UsableListParams {
    /// Organisation.
    pub tenant: String,
    /// Connecteur.
    pub connector: Option<String>,
    /// Version majeure.
    pub major: Option<i64>,
    /// Acteur (session système : obligatoire).
    pub actor: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_connection_usable_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct UsableListResult {
    /// Connexions utilisables.
    pub items: Vec<ConnectionView>,
}
