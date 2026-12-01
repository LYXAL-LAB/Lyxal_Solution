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
    /// Configuration non secrète du déclencheur.
    pub config: ConnectValue,
    /// Abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Ressource de l'abonnement chez le fournisseur (`resourceId` d'un canal Google).
    pub subscription_resource: Option<String>,
    /// Expiration de l'abonnement.
    pub expires_at: Option<ConnectDatetime>,
    /// Dernier renouvellement (ou création chez le fournisseur).
    pub renewed_at: Option<ConnectDatetime>,
    /// Renouvellement demandé par le fournisseur (cycle de vie Microsoft).
    pub renew_requested_at: Option<ConnectDatetime>,
    /// Destruction du secret de signature.
    pub secret_destroyed_at: Option<ConnectDatetime>,
    /// Abonné.
    pub subscriber: Option<Subscriber>,
    /// État.
    pub state: WebhookState,
    /// Auteur (identité au nom de qui l'abonnement est tenu chez le fournisseur).
    pub created_by: String,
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
    /// Connecteur de réception seule (webhook générique), sans connexion ni application.
    pub connector: Option<String>,
    /// Déclencheur des données du connecteur.
    pub trigger: String,
    /// SHA-256 (hexadécimal) de la clé de l'adresse, tirée par l'hôte.
    pub key_hash: String,
    /// Configuration du déclencheur (schéma `config` de ses données).
    pub config: Option<ConnectValue>,
    /// Abonné.
    pub subscriber: Option<Subscriber>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_webhook_create` : le point d'arrivée, l'origine de son secret de
/// signature et le cycle de vie de son abonnement chez le fournisseur.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookCreated {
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
    /// Déclencheur.
    pub trigger: String,
    /// Sorte du déclencheur.
    pub kind: String,
    /// Chemin du secret de signature.
    pub secret_path: String,
    /// Origine du secret : `generated` (tiré par Lyxal), `supplied` (saisi), `provider` (rendu
    /// par le fournisseur à la création de l'abonnement, sinon saisi).
    pub secret: String,
    /// Cycle de vie de l'abonnement chez le fournisseur (schéma spécial), s'il y en a un.
    pub subscription: Option<String>,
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
    /// Configuration du déclencheur.
    pub config: ConnectValue,
    /// Abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Ressource de l'abonnement chez le fournisseur.
    pub subscription_resource: Option<String>,
    /// Taille maximale du corps, en octets.
    pub max_bytes: i64,
}

/// Paramètres de `fn::connect_inbox_record` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct InboxRecordParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Webhook d'application : compte extérieur lu au champ de routage (`team_id` de Slack).
    pub route_key: Option<String>,
    /// Identifiant de l'événement chez le fournisseur.
    pub provider_event_id: String,
    /// Type d'événement chez le fournisseur.
    pub event_type: Option<String>,
    /// SHA-256 (hexadécimal) du corps reçu.
    pub body_hash: String,
    /// Corps (objet JSON).
    pub body: ConnectValue,
    /// En-têtes gardés (déclarés par le déclencheur).
    pub headers: Option<ConnectValue>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_webhook_call_prepare` et `fn::connect_webhook_secret_destroy`
/// (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookSystemParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_webhook_call_prepare` pour supprimer chez le fournisseur
/// l'abonnement d'un point d'arrivée d'une connexion supprimée (session système, décision du
/// CTO : avant la révocation du jeton et la destruction des secrets).
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookTeardownParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Toujours vrai : connexion supprimée, secrets pas encore détruits.
    pub teardown: bool,
}

/// Paramètres de `fn::connect_webhook_teardown_list` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct TeardownListParams {
    /// Connexion supprimée.
    pub connection: String,
}

/// Point d'arrivée dont l'abonnement chez le fournisseur est à supprimer.
#[derive(Debug, Clone, SurrealValue)]
pub struct TeardownItem {
    /// Point d'arrivée.
    pub webhook: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Déclencheur.
    pub trigger: String,
}

/// Résultat de `fn::connect_webhook_teardown_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct TeardownList {
    /// Points d'arrivée à abonnement de la connexion supprimée.
    pub items: Vec<TeardownItem>,
}

/// Issue de la suppression d'un abonnement chez le fournisseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum RemoteDeleteOutcome {
    /// Supprimé (ou déjà absent chez le fournisseur).
    Removed,
    /// En échec (au mieux : rien n'est bloqué).
    Failed,
}

/// Paramètres de `fn::connect_webhook_remote_delete_record` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteDeleteParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Issue.
    pub outcome: RemoteDeleteOutcome,
    /// Code de l'échec, sans détail sensible.
    pub code: Option<String>,
}

/// Résultat de `fn::connect_webhook_remote_delete_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteDeleteRecorded {
    /// Point d'arrivée.
    pub webhook: ConnectRecordId,
    /// Numéro de l'entrée du journal.
    pub seq: i64,
}

/// Point d'arrivée vu par le cycle de vie de son abonnement.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookCallTarget {
    /// Point d'arrivée.
    pub id: ConnectRecordId,
    /// État.
    pub state: WebhookState,
    /// Données du déclencheur (schéma d'abonnement et ses options).
    pub trigger: ConnectValue,
    /// Configuration du déclencheur.
    pub config: ConnectValue,
    /// Abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Ressource de l'abonnement chez le fournisseur.
    pub subscription_resource: Option<String>,
    /// Expiration de l'abonnement.
    pub expires_at: Option<ConnectDatetime>,
    /// Chemin du secret de signature.
    pub secret_path: String,
}

/// Résultat de `fn::connect_webhook_call_prepare` : contexte de l'appel (même forme qu'une
/// préparation d'opération) et point d'arrivée.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookCallPrepared {
    /// Contexte de l'appel au nom de l'auteur du point d'arrivée.
    pub call: crate::models::OperationPrepared,
    /// Point d'arrivée.
    pub webhook: WebhookCallTarget,
}

/// Notification de cycle de vie d'un abonnement (Microsoft Graph).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum LifecycleEvent {
    /// `reauthorizationRequired` : renouveler l'abonnement.
    ReauthorizationRequired,
    /// `subscriptionRemoved` : recréer l'abonnement.
    SubscriptionRemoved,
}

/// Paramètres de `fn::connect_webhook_lifecycle` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookLifecycleParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Notification.
    pub event: LifecycleEvent,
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
    /// Point d'arrivée (message reçu par webhook).
    pub webhook: Option<ConnectRecordId>,
    /// Abonnement d'interrogation (élément trouvé par interrogation).
    pub poll: Option<ConnectRecordId>,
    /// Connexion.
    pub connection: Option<ConnectRecordId>,
    /// Identifiant chez le fournisseur (clé de l'élément pour une interrogation).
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
    /// En-têtes gardés (lecture d'un message seulement).
    pub headers: Option<ConnectValue>,
}

/// Paramètres de `fn::connect_inbox_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct InboxListParams {
    /// Organisation.
    pub tenant: Option<String>,
    /// Point d'arrivée.
    pub webhook: Option<String>,
    /// Abonnement d'interrogation.
    pub poll: Option<String>,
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
    /// Ressource de l'abonnement chez le fournisseur.
    pub subscription_resource: Option<String>,
    /// Expiration.
    pub expires_at: Option<ConnectDatetime>,
    /// Renouvellement demandé par le fournisseur.
    pub renew_requested_at: Option<ConnectDatetime>,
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
    /// Nouvelle expiration (sans : inchangée).
    pub expires_at: Option<ConnectDatetime>,
    /// Nouvel identifiant de l'abonnement.
    pub subscription_id: Option<String>,
    /// Nouvelle ressource de l'abonnement.
    pub subscription_resource: Option<String>,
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
