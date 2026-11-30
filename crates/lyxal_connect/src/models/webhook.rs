//! Points d'arrivée, boîte d'arrivée et purge (`fn::connect_webhook_*`, `fn::connect_inbox_*`,
//! `fn::connect_purge_due`).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectDatetime, ConnectRecordId, ConnectValue, InboxState, WebhookState};

/// Abonné d'un point d'arrivée.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct Subscriber {
    /// Module abonné.
    pub module: String,
    /// Référence propre à l'abonné.
    #[surreal(rename = "ref")]
    pub reference: Option<String>,
}

/// Point d'arrivée, sans clé ni secret.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookView {
    /// Identifiant.
    pub id: ConnectRecordId,
    /// Organisation (`None` : application de l'installation).
    pub tenant: Option<ConnectRecordId>,
    /// Connexion.
    pub connection: Option<ConnectRecordId>,
    /// Application.
    pub app: Option<ConnectRecordId>,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Déclencheur.
    pub trigger: String,
    /// Sorte du déclencheur.
    pub kind: String,
    /// Schéma de vérification.
    pub verification: String,
    /// Chemin du secret de signature.
    pub secret_path: String,
    /// Abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Expiration de l'abonnement.
    pub expires_at: Option<ConnectDatetime>,
    /// Dernier renouvellement.
    pub renewed_at: Option<ConnectDatetime>,
    /// Abonné.
    pub subscriber: Option<Subscriber>,
    /// État.
    pub state: WebhookState,
    /// Création.
    pub created_at: ConnectDatetime,
    /// Dernière modification.
    pub updated_at: ConnectDatetime,
}

/// Paramètres de `fn::connect_webhook_create`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookCreateParams {
    /// Organisation (`None` : application de l'installation).
    pub tenant: Option<String>,
    /// Connexion (abonnement, manuel).
    pub connection: Option<String>,
    /// Application (webhook d'application).
    pub app: Option<String>,
    /// Déclencheur des données du connecteur.
    pub trigger: String,
    /// SHA-256 (hexadécimal) de la clé de l'adresse, tirée par l'hôte.
    pub key_hash: String,
    /// Abonné.
    pub subscriber: Option<Subscriber>,
    /// Abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Expiration de l'abonnement.
    pub expires_at: Option<ConnectDatetime>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_webhook_get` et `_delete`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookRefParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_webhook_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookListParams {
    /// Organisation.
    pub tenant: Option<String>,
    /// Connexion.
    pub connection: Option<String>,
    /// État (sans état : tous sauf retirés).
    pub state: Option<WebhookState>,
    /// Taille de la page.
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_webhook_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookListResult {
    /// Page.
    pub items: Vec<WebhookView>,
    /// Total.
    pub total: i64,
}

/// Paramètres de `fn::connect_webhook_resolve` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookResolveParams {
    /// SHA-256 (hexadécimal) de la clé de l'adresse reçue.
    pub key_hash: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_webhook_resolve`.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookResolved {
    /// Point d'arrivée.
    pub webhook: ConnectRecordId,
    /// Organisation.
    pub tenant: Option<ConnectRecordId>,
    /// Connexion.
    pub connection: Option<ConnectRecordId>,
    /// Application.
    pub app: Option<ConnectRecordId>,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Sorte du déclencheur.
    pub kind: String,
    /// Données du déclencheur (poignée de main, pointeurs, routage).
    pub trigger: ConnectValue,
    /// Schéma de vérification.
    pub verification: String,
    /// Chemin du secret de signature.
    pub secret_path: String,
    /// Taille maximale du corps, en octets.
    pub max_bytes: i64,
}

/// Paramètres de `fn::connect_inbox_record` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct InboxRecordParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Connexion routée (webhook d'application).
    pub connection: Option<String>,
    /// Identifiant de l'événement chez le fournisseur.
    pub provider_event_id: String,
    /// Type d'événement chez le fournisseur.
    pub event_type: Option<String>,
    /// SHA-256 (hexadécimal) du corps reçu.
    pub body_hash: String,
    /// Corps (objet JSON).
    pub body: ConnectValue,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_inbox_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InboxRecorded {
    /// Message.
    pub inbox: ConnectRecordId,
    /// Doublon (aucun nouvel événement).
    pub duplicate: bool,
}

/// Message de la boîte d'arrivée.
#[derive(Debug, Clone, SurrealValue)]
pub struct InboxView {
    /// Identifiant.
    pub id: ConnectRecordId,
    /// Organisation.
    pub tenant: Option<ConnectRecordId>,
    /// Point d'arrivée.
    pub webhook: ConnectRecordId,
    /// Connexion.
    pub connection: Option<ConnectRecordId>,
    /// Identifiant chez le fournisseur.
    pub provider_event_id: String,
    /// Type d'événement chez le fournisseur.
    pub event_type: Option<String>,
    /// Empreinte du corps.
    pub body_hash: String,
    /// État.
    pub state: InboxState,
    /// Réception.
    pub received_at: ConnectDatetime,
    /// Prise en compte par l'abonné.
    pub acknowledged_at: Option<ConnectDatetime>,
    /// Corps (lecture d'un message seulement).
    pub body: Option<ConnectValue>,
}

/// Paramètres de `fn::connect_inbox_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct InboxListParams {
    /// Organisation.
    pub tenant: Option<String>,
    /// Point d'arrivée.
    pub webhook: Option<String>,
    /// État.
    pub state: Option<InboxState>,
    /// Taille de la page.
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_inbox_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InboxListResult {
    /// Page, sans corps.
    pub items: Vec<InboxView>,
    /// Total.
    pub total: i64,
}

/// Paramètres de `fn::connect_inbox_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct InboxGetParams {
    /// Message.
    pub inbox: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_inbox_ack`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct InboxAckParams {
    /// Message.
    pub inbox: String,
    /// `dispatched` (défaut) ou `failed`.
    pub state: Option<InboxState>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_webhook_renew_due`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RenewDueParams {
    /// Fenêtre (24 h par défaut).
    pub within: Option<surrealdb::types::Duration>,
    /// Taille du lot.
    pub limit: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Abonnement à renouveler.
#[derive(Debug, Clone, SurrealValue)]
pub struct RenewDueItem {
    /// Point d'arrivée.
    pub webhook: ConnectRecordId,
    /// Organisation.
    pub tenant: Option<ConnectRecordId>,
    /// Connexion.
    pub connection: Option<ConnectRecordId>,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Déclencheur.
    pub trigger: String,
    /// Abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Expiration.
    pub expires_at: Option<ConnectDatetime>,
}

/// Résultat de `fn::connect_webhook_renew_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RenewDueList {
    /// Abonnements à renouveler.
    pub items: Vec<RenewDueItem>,
    /// Abonnements passés en `expired`.
    pub expired: i64,
}

/// Paramètres de `fn::connect_webhook_renewed`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RenewedParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Nouvelle expiration.
    pub expires_at: Option<ConnectDatetime>,
    /// Nouvel identifiant de l'abonnement.
    pub subscription_id: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_purge_due`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PurgeParams {
    /// Lignes au plus par sorte.
    pub limit: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_purge_due`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct PurgeResult {
    /// Sessions d'autorisation purgées.
    pub oauth_sessions: i64,
    /// Jetons de publication purgés.
    pub publications: i64,
    /// Messages de la boîte d'arrivée purgés.
    pub inbox: i64,
    /// Secrets de connexions supprimées détruits (nettoyage resté en échec chez l'hôte).
    pub secrets_destroyed: i64,
    /// Secrets de connexions supprimées toujours à détruire (refus du coffre-fort, ou purge
    /// hors session système).
    pub secrets_failed: i64,
}
