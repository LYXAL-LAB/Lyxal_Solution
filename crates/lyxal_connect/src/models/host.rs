//! Appui de l'hôte (`fn::connect_definition_auth`, `fn::connect_connection_remote_revoke_record`,
//! `fn::connect_health`).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectRecordId, ConnectValue};

/// Paramètres de `fn::connect_definition_auth`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionAuthParams {
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Moyen : `oauth2_code`, `oauth2_client_credentials`, `oauth2_jwt_bearer`.
    pub kind: String,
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
    /// Hôtes déclarés (`{ exact, suffixes }`).
    pub hosts: ConnectValue,
    /// Entrée du moyen dans les données du connecteur.
    pub auth: ConnectValue,
}

/// Issue d'une révocation chez le fournisseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum RemoteRevokeOutcome {
    /// Jeton révoqué chez le fournisseur.
    Revoked,
    /// Révocation en échec (au mieux : n'empêche rien ici).
    Failed,
    /// Aucun point de révocation déclaré, ou rien à révoquer.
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
}
