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
    /// Désignation `<connecteur>@<majeure>/<opération>` (facultative pour un essai : opération
    /// d'essai, sinon « qui suis-je », des données).
    pub operation: Option<String>,
    /// Entrées de l'opération.
    pub input: Option<ConnectValue>,
    /// Acteur (session système : obligatoire).
    pub actor: Option<String>,
    /// Essai d'une connexion : seulement l'opération d'essai ou « qui suis-je » ; connexion
    /// `pending` ou `error` permise ; son propriétaire aussi.
    pub test: Option<bool>,
    /// Clé d'idempotence de l'appelant (écriture à en-tête d'idempotence).
    pub idempotency_key: Option<String>,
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
    /// État de la connexion (`active`, ou `pending` et `error` pour un essai).
    pub state: ConnectionState,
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
    /// Service du paquet (`services/<service>.json`).
    pub service: Option<String>,
    /// Effet : `read` ou `write`.
    pub effect: String,
    /// Portées exigées.
    pub scopes: Vec<String>,
    /// Fonction de requête (sans `fn::`) : `connect_declared_request` ou propre du connecteur.
    pub request_function: String,
    /// Fonction de réponse (sans `fn::`) : `connect_declared_response` ou propre du connecteur.
    pub response_function: String,
    /// Déclaration de l'opération (remise aux fonctions déclarées).
    pub declaration: Option<ConnectValue>,
    /// Opération de suite d'une pagination `continue_operation`.
    pub continuation: Option<OperationCall>,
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
    /// Compte de service (`oauth2_jwt_bearer`) : adresse, clé, utilisateur incarné.
    pub service_account: Option<super::ServiceAccountRef>,
    /// Application GitHub (`github_app_installation`) : identifiant de l'application.
    pub app_installation: Option<super::AppInstallationRef>,
    /// Portées de la connexion (demandées par l'assertion d'un compte de service).
    pub granted_scopes: Vec<String>,
    /// Entrées validées par le schéma de l'opération.
    pub input: ConnectValue,
    /// En-tête d'idempotence déclaré.
    pub idempotency_header: Option<String>,
    /// Clé d'idempotence de l'appelant, contrôlée par `lyxal_core`.
    pub idempotency_key: Option<String>,
    /// Plafond de pages.
    pub max_pages: i64,
    /// `declared` ou `user_chosen`.
    pub destination: String,
    /// Adresse de base : déclarée, ou choisie (`config.base_url` du connecteur HTTP générique,
    /// contrôlée par les réglages).
    pub base_url: Option<String>,
    /// Hôtes permis : déclarés, ou le seul hôte de l'adresse choisie.
    pub hosts: HostList,
    /// Valeurs des étiquettes d'adresse (décision L42), remplacées par Rust dans les gabarits.
    pub address: Option<ConnectValue>,
    /// Débit déclaré.
    pub rate_limit: Option<ConnectValue>,
    /// Opération d'essai du moyen de la connexion, sinon des données.
    pub test_operation: Option<String>,
    /// Opération « qui suis-je » du moyen de la connexion, sinon des données (compte extérieur).
    pub whoami_operation: Option<String>,
}

/// Opération de suite (pagination `continue_operation`) : ses fonctions et sa déclaration.
#[derive(Debug, Clone, SurrealValue)]
pub struct OperationCall {
    /// Opération.
    pub operation: String,
    /// Fonction de requête (sans `fn::`).
    pub request_function: String,
    /// Fonction de réponse (sans `fn::`).
    pub response_function: String,
    /// Déclaration de l'opération.
    pub declaration: ConnectValue,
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

/// Paramètres de `fn::connect_refresh_release` : réservation libérée sans issue (jeton remplacé
/// entre-temps par une valeur plus récente).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RefreshReleaseParams {
    /// Connexion.
    pub connection: String,
    /// Nœud.
    pub node: String,
    /// Génération de la réservation.
    pub generation: i64,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_refresh_release`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RefreshReleased {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Génération de la réservation libérée.
    pub generation: i64,
    /// Toujours vrai (sinon `CONNECT_REFRESH_FENCED`).
    pub released: bool,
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
