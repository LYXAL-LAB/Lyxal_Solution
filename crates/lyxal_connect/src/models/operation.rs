//! Préparation d'un appel, dernier usage et renouvellement réservé
//! (`fn::connect_operation_prepare`, `fn::connect_usage_touch`, `fn::connect_refresh_*`).

use lyxal_secrets::models::SealedVersion;
use lyxal_surreal::SurrealValue;

use super::settings::HostList;
use super::types::{ConnectDatetime, ConnectRecordId, ConnectValue, ConnectionState};

/// Paramètres de `fn::connect_operation_prepare`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OperationPrepareParams {
    /// Organisation.
    pub tenant: String,
    /// Connexion.
    pub connection: String,
    /// Désignation `<connecteur>@<majeure>/<opération>`.
    pub operation: String,
    /// Entrées de l'opération.
    pub input: Option<ConnectValue>,
    /// Acteur (session système : obligatoire).
    pub actor: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Compte extérieur d'une connexion.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountRef {
    /// Identifiant.
    pub id: Option<String>,
    /// Libellé.
    pub label: Option<String>,
}

/// Résultat de `fn::connect_operation_prepare`.
#[derive(Debug, Clone, SurrealValue)]
pub struct OperationPrepared {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Organisation.
    pub tenant: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Version en service.
    pub version: String,
    /// Empreinte de la version en service.
    pub fingerprint: String,
    /// Opération.
    pub operation: String,
    /// Effet : `read` ou `write`.
    pub effect: String,
    /// Portées exigées.
    pub scopes: Vec<String>,
    /// Fonction de requête (sans `fn::`).
    pub request_function: String,
    /// Fonction de réponse (sans `fn::`).
    pub response_function: String,
    /// Moyen d'authentification de la connexion.
    pub auth_mode: String,
    /// Façon d'appliquer le secret.
    pub apply: String,
    /// Données non secrètes du moyen (adresses OAuth, en-tête de la clé…).
    pub auth: Option<ConnectValue>,
    /// Application OAuth.
    pub app: Option<ConnectRecordId>,
    /// Chemin des identifiants.
    pub secret_path: String,
    /// Expiration du jeton d'accès.
    pub token_expires_at: Option<ConnectDatetime>,
    /// Configuration non secrète.
    pub config: ConnectValue,
    /// Compte extérieur.
    pub account: AccountRef,
    /// Entrées validées par le schéma de l'opération.
    pub input: ConnectValue,
    /// En-tête d'idempotence déclaré.
    pub idempotency_header: Option<String>,
    /// Plafond de pages.
    pub max_pages: i64,
    /// `declared` ou `user_chosen`.
    pub destination: String,
    /// Adresse de base déclarée.
    pub base_url: Option<String>,
    /// Hôtes déclarés.
    pub hosts: HostList,
    /// Débit déclaré.
    pub rate_limit: Option<ConnectValue>,
}

/// Paramètres de `fn::connect_usage_touch`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct UsageTouchParams {
    /// Connexion.
    pub connection: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_usage_touch`.
#[derive(Debug, Clone, Copy, SurrealValue)]
pub struct UsageTouched {
    /// Vrai si le dernier usage a été écrit (au plus une fois par minute).
    pub touched: bool,
}

/// Paramètres de `fn::connect_refresh_claim`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RefreshClaimParams {
    /// Connexion.
    pub connection: String,
    /// Nœud qui réserve.
    pub node: String,
    /// Durée de la réservation en secondes (1 à 300 ; 30 par défaut).
    pub seconds: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_refresh_extend`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RefreshExtendParams {
    /// Connexion.
    pub connection: String,
    /// Nœud qui tient la réservation.
    pub node: String,
    /// Génération de la réservation.
    pub generation: i64,
    /// Nouvelle durée de la réservation en secondes, comptée de maintenant (1 à 300 ; 30 par
    /// défaut).
    pub seconds: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_refresh_extend`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshExtended {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Génération de la réservation.
    pub generation: i64,
    /// Nouvelle fin de la réservation.
    pub until: ConnectDatetime,
}

/// Résultat de `fn::connect_refresh_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshClaim {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Génération de la réservation.
    pub generation: i64,
    /// Fin de la réservation.
    pub until: ConnectDatetime,
    /// Organisation.
    pub tenant: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Application OAuth.
    pub app: Option<ConnectRecordId>,
    /// Chemin des identifiants.
    pub secret_path: String,
    /// Expiration du jeton d'accès.
    pub token_expires_at: Option<ConnectDatetime>,
}

/// Paramètres de `fn::connect_refresh_complete` (session système) : la nouvelle valeur du
/// jeton, scellée par `lyxal_secrets`, est écrite dans la transaction qui vérifie la réservation.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshCompleteParams {
    /// Connexion.
    pub connection: String,
    /// Nœud.
    pub node: String,
    /// Génération de la réservation.
    pub generation: i64,
    /// Nouvelle version du secret de la connexion
    /// ([`lyxal_secrets::SecretsClient::seal_managed_token`]).
    pub version: SealedVersion,
    /// Nouvelle expiration du jeton d'accès.
    pub token_expires_at: Option<ConnectDatetime>,
    /// Portées accordées.
    pub scopes: Option<Vec<String>>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_refresh_complete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshCompleted {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// État.
    pub state: ConnectionState,
    /// Expiration du jeton d'accès.
    pub token_expires_at: Option<ConnectDatetime>,
    /// Numéro de la version du secret écrite.
    pub version: i64,
}

/// Paramètres de `fn::connect_refresh_fail`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RefreshFailParams {
    /// Connexion.
    pub connection: String,
    /// Nœud.
    pub node: String,
    /// Génération de la réservation.
    pub generation: i64,
    /// Code de l'échec.
    pub code: String,
    /// Jeton refusé (`invalid_grant`, 401 répété) : nouvelle autorisation nécessaire.
    pub reauth: Option<bool>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_refresh_fail`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshFailed {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// État.
    pub state: ConnectionState,
    /// Échecs depuis le dernier succès.
    pub attempts: i64,
    /// Renouvellement abandonné.
    pub exhausted: bool,
}

/// Paramètres de `fn::connect_refresh_due`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RefreshDueParams {
    /// Taille du lot (500 au plus).
    pub limit: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Connexion à renouveler.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshDueItem {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Organisation.
    pub tenant: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
}

/// Résultat de `fn::connect_refresh_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshDueList {
    /// Connexions à renouveler.
    pub items: Vec<RefreshDueItem>,
}
