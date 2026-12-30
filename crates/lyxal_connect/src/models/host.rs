//! Appui de l'hôte (`fn::connect_definition_auth`, `fn::connect_connection_remote_revoke_record`,
//! `fn::connect_health`).

use lyxal_surreal::SurrealValue;

use super::catalog::CatalogHealth;
use super::types::{ConnectRecordId, ConnectValue};

/// Paramètres de `fn::connect_definition_auth`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionAuthParams {
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Moyen : `oauth2_code`, `oauth2_client_credentials`, `oauth2_jwt_bearer`, `session`.
    pub kind: String,
    /// Lire aussi l'opération « qui suis-je » (`false` par défaut : renouvellement, révocation).
    pub whoami: Option<bool>,
    /// Connexion dont les valeurs des étiquettes d'adresse sont rendues (`address`).
    pub connection: Option<String>,
    /// Application d'une connexion pas encore créée (échange du code) : ses réglages donnent les
    /// étiquettes `app` et les adresses saisies d'un connecteur à adresse choisie.
    pub app: Option<String>,
}

/// Résultat de `fn::connect_definition_auth` : moyen d'authentification déclaré par la version
/// en service (adresses, PKCE, séparateur des portées…), sans secret.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionAuth {
    /// Connecteur.
    pub connector: String,
    /// Version en service.
    pub version: String,
    /// Version majeure.
    pub major: i64,
    /// Empreinte SHA-256 du texte de la version.
    pub fingerprint: String,
    /// `declared` ou `user_chosen` : adresses de `auth` saisies dans l'application propre de la
    /// connexion, appelées en destination choisie.
    pub destination: String,
    /// Hôtes déclarés (`{ exact, suffixes }`).
    pub hosts: ConnectValue,
    /// Adresse de base déclarée.
    pub base_url: Option<String>,
    /// Entrée du moyen dans les données du connecteur.
    pub auth: ConnectValue,
    /// Opération « qui suis-je » : lit le compte extérieur quand la réponse du point de jeton ne
    /// le porte pas.
    pub whoami: Option<WhoamiFunctions>,
    /// Valeurs des étiquettes d'adresse de la connexion demandée (décision L42).
    pub address: Option<ConnectValue>,
}

/// Opération « qui suis-je » d'un connecteur : ses deux fonctions et sa déclaration.
#[derive(Debug, Clone, SurrealValue)]
pub struct WhoamiFunctions {
    /// Opération.
    pub operation: String,
    /// Fonction de requête (sans `fn::`) : déclarée du module ou propre du connecteur.
    pub request_function: String,
    /// Fonction de réponse (sans `fn::`).
    pub response_function: String,
    /// Déclaration de l'opération (remise aux fonctions déclarées).
    pub declaration: ConnectValue,
}

/// Issue d'une révocation chez le fournisseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum RemoteRevokeOutcome {
    /// Jeton révoqué chez le fournisseur.
    Revoked,
    /// Révocation en échec (au mieux : n'empêche rien ici).
    Failed,
    /// Aucun point de révocation ni de déconnexion déclaré, ou rien à révoquer.
    Unsupported,
}

/// Paramètres de `fn::connect_connection_remote_revoke_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteRevokeParams {
    /// Connexion (`connect_connection:<clé>`).
    pub connection: String,
    /// Issue.
    pub outcome: RemoteRevokeOutcome,
    /// Code d'erreur, sans détail sensible.
    pub code: Option<String>,
}

/// Résultat de `fn::connect_connection_remote_revoke_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteRevokeRecorded {
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Rang de l'entrée au journal.
    pub seq: i64,
}

/// Paramètres de `fn::connect_health`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct HealthParams {}

/// Résultat de `fn::connect_health` : des nombres seulement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct HealthSummary {
    /// Catalogue de la release (`None` : aucune annoncée).
    pub catalog: Option<CatalogHealth>,
    /// Connexions actives.
    pub connections_active: i64,
    /// Connexions abandonnées après des jours d'échecs de renouvellement.
    pub refresh_exhausted: i64,
    /// Connexions à réautoriser.
    pub reauth_required: i64,
    /// Connexions en erreur.
    pub in_error: i64,
    /// Connexions dont le renouvellement échoue plus d'une heure après l'échéance du jeton.
    pub refresh_overdue: i64,
    /// Versions en service publiées à chaud (absentes du binaire).
    pub published_versions: i64,
    /// Messages reçus non pris en compte depuis plus d'une heure.
    pub inbox_pending: i64,
    /// Abonnements de webhooks en retard de renouvellement.
    pub webhooks_overdue: i64,
    /// Abonnements d'interrogation d'une connexion active.
    pub polls_active: i64,
    /// Abonnements d'interrogation dus depuis plus de 15 minutes, sans réservation en cours.
    pub polls_overdue: i64,
    /// Abonnements d'interrogation en échec 5 passes de suite au moins.
    pub polls_failing: i64,
    /// Suppressions chez le fournisseur à reprendre (plan §5.5).
    pub remote_cleanups_pending: i64,
    /// Suppressions à reprendre dues depuis plus de 2 heures (tâche `connect.purge` arrêtée).
    pub remote_cleanups_overdue: i64,
}
