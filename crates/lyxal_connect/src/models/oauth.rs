//! Parcours d'autorisation OAuth (`fn::connect_oauth_*`).

use lyxal_surreal::SurrealValue;

use super::connection::ConnectionView;
use super::settings::HostList;
use super::types::{ConnectDatetime, ConnectRecordId, ConnectValue};

/// Paramètres de `fn::connect_oauth_begin` (session de l'utilisateur).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OauthBeginParams {
    /// Organisation (active dans la session).
    pub tenant: String,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: Option<i64>,
    /// SHA-256 (hexadécimal) du `state` tiré par l'hôte.
    pub state_hash: String,
    /// SHA-256 (hexadécimal) du témoin de navigateur.
    pub browser_hash: String,
    /// Vérificateur PKCE (43 à 128 caractères), sauf `pkce = none`.
    pub code_verifier: Option<String>,
    /// Portées demandées en plus de celles par défaut.
    pub scopes: Option<Vec<String>>,
    /// Chemin relatif de la console où revenir.
    pub return_to: Option<String>,
    /// Libellé de la nouvelle connexion.
    pub label: Option<String>,
    /// Connexion à réautoriser.
    pub connection: Option<String>,
    /// Valeurs des étiquettes d'adresse `config` (décision L42 ; `{ shop: "boutique" }`).
    pub config: Option<ConnectValue>,
    /// Application propre à la nouvelle connexion (connecteur à adresse choisie seulement).
    pub app: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Données pour fabriquer l'adresse d'autorisation chez le fournisseur.
#[derive(Debug, Clone, SurrealValue)]
pub struct AuthorizeData {
    /// Adresse d'autorisation déclarée (gabarit, décision L42).
    pub authorize_url: String,
    /// Identifiant du client de l'application.
    pub client_id: String,
    /// Portées demandées.
    pub scopes: Vec<String>,
    /// Séparateur des portées.
    pub scope_separator: String,
    /// `S256` ou `none`.
    pub pkce: String,
    /// Paramètres supplémentaires déclarés.
    pub extra: ConnectValue,
    /// `declared` (gabarit déclaré) ou `user_chosen` (adresse saisie de l'application propre).
    pub destination: String,
    /// Hôtes déclarés (`{ exact, suffixes }`).
    #[surreal(default)]
    pub hosts: HostList,
    /// Valeurs des étiquettes d'adresse.
    pub address: Option<ConnectValue>,
}

/// Résultat de `fn::connect_oauth_begin`.
#[derive(Debug, Clone, SurrealValue)]
pub struct OauthBegun {
    /// Session d'autorisation.
    pub session: ConnectRecordId,
    /// Échéance (10 min).
    pub expires_at: ConnectDatetime,
    /// Données de l'adresse d'autorisation.
    pub authorize: AuthorizeData,
}

/// Paramètres de `fn::connect_oauth_consume` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OauthConsumeParams {
    /// SHA-256 du `state` reçu.
    pub state_hash: String,
    /// SHA-256 du témoin du cookie.
    pub browser_hash: Option<String>,
    /// Erreur rendue par le fournisseur (`access_denied`…).
    pub error: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_oauth_consume` : contexte de l'échange du code.
#[derive(Debug, Clone, SurrealValue)]
pub struct OauthConsumed {
    /// Session d'autorisation.
    pub session: ConnectRecordId,
    /// Organisation.
    pub tenant: ConnectRecordId,
    /// Identité qui autorise.
    pub identity: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// `declared` ou `user_chosen` (adresses saisies de l'application propre).
    pub destination: String,
    /// Application.
    pub app: ConnectRecordId,
    /// Identifiant du client.
    pub app_client_id: String,
    /// Chemin du secret client.
    pub app_secret_path: String,
    /// Portée du secret client (`None` : installation).
    pub app_secret_tenant: Option<ConnectRecordId>,
    /// Paramètres non secrets de l'application.
    pub app_settings: ConnectValue,
    /// Connexion à réautoriser.
    pub connection: Option<ConnectRecordId>,
    /// Chemin des identifiants de la connexion.
    pub secret_path: String,
    /// Portées demandées.
    pub scopes: Vec<String>,
    /// Adresse de retour de la console.
    pub return_to: String,
    /// Vérificateur PKCE.
    pub code_verifier: Option<String>,
    /// Hôtes déclarés (`{ exact, suffixes }`).
    #[surreal(default)]
    pub hosts: HostList,
    /// Valeurs connues des étiquettes d'adresse (`config`, `app`).
    pub address: Option<ConnectValue>,
    /// Étiquettes `token` à lire dans la réponse du point de jeton.
    #[surreal(default)]
    pub token_labels: Vec<TokenLabel>,
}

/// Étiquette d'adresse lue dans la réponse du point de jeton (décision L42).
#[derive(Debug, Clone, SurrealValue)]
pub struct TokenLabel {
    /// Nom de l'étiquette.
    pub name: String,
    /// Pointeur JSON dans la réponse.
    pub pointer: String,
}

/// Paramètres de `fn::connect_oauth_address_check` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OauthAddressCheckParams {
    /// Session d'autorisation.
    pub session: String,
    /// Valeurs des étiquettes `token` lues dans la réponse du point de jeton.
    pub address: Option<ConnectValue>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_oauth_address_check`.
#[derive(Debug, Clone, SurrealValue)]
pub struct OauthAddressChecked {
    /// Valeurs acceptées par les règles du connecteur.
    pub address: ConnectValue,
}

/// Paramètres de `fn::connect_oauth_complete` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OauthCompleteParams {
    /// Session d'autorisation.
    pub session: String,
    /// Identifiant du compte extérieur.
    pub account_id: String,
    /// Libellé du compte extérieur.
    pub account_label: Option<String>,
    /// Portées réellement accordées.
    pub scopes: Option<Vec<String>>,
    /// Expiration du jeton d'accès.
    pub token_expires_at: Option<ConnectDatetime>,
    /// Valeurs des étiquettes `token` lues dans la réponse du point de jeton.
    pub address: Option<ConnectValue>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_oauth_complete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct OauthCompleted {
    /// Connexion créée ou réautorisée.
    pub connection: ConnectionView,
    /// Adresse de retour de la console.
    pub return_to: String,
}

/// Paramètres de `fn::connect_oauth_fail` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OauthFailParams {
    /// Session d'autorisation.
    pub session: String,
    /// Code de l'échec.
    pub code: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_oauth_fail`.
#[derive(Debug, Clone, SurrealValue)]
pub struct OauthFailed {
    /// Session d'autorisation.
    pub session: ConnectRecordId,
    /// Adresse de retour de la console.
    pub return_to: String,
    /// Rang de l'entrée du journal.
    pub seq: i64,
}
