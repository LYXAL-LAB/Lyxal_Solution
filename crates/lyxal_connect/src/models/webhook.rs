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
    /// Rotation : chemin de l'ancien secret, encore accepté jusqu'à `previous_valid_until`.
    pub previous_secret_path: Option<String>,
    /// Rotation : fin du chevauchement.
    pub previous_valid_until: Option<ConnectDatetime>,
    /// Rotation qui a recréé l'abonnement : ancien abonnement chez le fournisseur, gardé jusqu'à
    /// la fin du chevauchement puis supprimé au mieux par la tâche `connect.purge`.
    pub previous_subscription_id: Option<String>,
    /// Ressource de l'ancien abonnement (canal Google).
    pub previous_subscription_resource: Option<String>,
    /// Échéance de l'ancien abonnement chez le fournisseur.
    pub previous_subscription_expires_at: Option<ConnectDatetime>,
    /// Essais de suppression de l'ancien abonnement en échec.
    pub previous_subscription_attempts: Option<i64>,
    /// Anciens abonnements dont la suppression a été abandonnée (trois échecs).
    pub previous_subscriptions_abandoned: i64,
    /// Rotation en attente : date de la demande.
    pub rotation_requested_at: Option<ConnectDatetime>,
    /// Rotations commencées.
    pub rotations: i64,
    /// Bascule dont l'écriture en place chez le fournisseur n'est pas confirmée : ancien et
    /// nouveau secrets acceptés jusqu'à la confirmation.
    pub rotation_unsettled_at: Option<ConnectDatetime>,
    /// Bascules à issue inconnue chez le fournisseur.
    pub rotations_unsettled: i64,
    /// Dernier réaffichage de l'adresse.
    pub url_revealed_at: Option<ConnectDatetime>,
    /// Secret de signature reçu à la poignée de main (rangé et confirmé).
    pub secret_learned_at: Option<ConnectDatetime>,
    /// Rangement en cours du secret reçu à la poignée de main : échéance de la réservation.
    pub secret_learning_until: Option<ConnectDatetime>,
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
    /// Poignée de main (schéma spécial), s'il y en a une.
    pub handshake: Option<String>,
    /// Schéma de vérification.
    pub verification: String,
    /// Encodage déclaré d'un secret saisi (`base64` : Svix), contrôlé à la saisie.
    pub secret_encoding: Option<String>,
    /// Préfixe déclaré d'un secret saisi encodé (`whsec_`).
    pub secret_prefix: Option<String>,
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
    /// Chemin du secret de signature en service.
    pub secret_path: String,
    /// Rotation : ancien secret, encore accepté (fin du chevauchement pas atteinte).
    pub previous_secret_path: Option<String>,
    /// Rotation en attente : nouveau secret, accepté dès son rangement.
    pub pending_secret_path: Option<String>,
    /// Ancien abonnement recréé, gardé jusqu'à la fin du chevauchement : ses messages sont
    /// reçus, ses notifications de cycle de vie ignorées.
    pub previous_subscription_id: Option<String>,
    /// Secret attendu de la poignée de main (Asana, Notion), pas encore reçu.
    pub awaiting_secret: bool,
    /// Configuration du déclencheur.
    pub config: ConnectValue,
    /// Abonnement chez le fournisseur.
    pub subscription_id: Option<String>,
    /// Ressource de l'abonnement chez le fournisseur.
    pub subscription_resource: Option<String>,
    /// Taille maximale du corps, en octets.
    pub max_bytes: i64,
}

/// Point d'arrivée réaffiché (`fn::connect_webhook_url_reveal`) : la clé de l'adresse est lue
/// par l'hôte dans `lyxal_secrets`, au chemin du secret en service.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookRevealed {
    /// Point d'arrivée.
    pub id: ConnectRecordId,
    /// Organisation.
    pub tenant: Option<ConnectRecordId>,
    /// Chemin du secret en service (fiche `{ secret, key, verify_token }`).
    pub secret_path: String,
    /// Poignée de main du déclencheur.
    pub handshake: Option<String>,
    /// Origine du secret.
    pub secret: String,
    /// Dernier réaffichage.
    pub url_revealed_at: Option<ConnectDatetime>,
}

/// Paramètres de `fn::connect_webhook_rotate_begin`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookRotateBeginParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Chevauchement, en secondes (1 h à 7 jours, 24 h par défaut).
    pub overlap_seconds: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Rotation commencée (`fn::connect_webhook_rotate_begin`).
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookRotateBegun {
    /// Point d'arrivée.
    pub id: ConnectRecordId,
    /// Organisation.
    pub tenant: Option<ConnectRecordId>,
    /// Connecteur.
    pub connector: String,
    /// Déclencheur.
    pub trigger: String,
    /// Schéma de vérification.
    pub verification: String,
    /// Chemin du secret en service (clé de l'adresse lue ici).
    pub secret_path: String,
    /// Chemin réservé du nouveau secret.
    pub pending_secret_path: String,
    /// Chevauchement, en secondes.
    pub overlap_seconds: i64,
    /// Origine du secret : `generated`, `supplied`, `provider`.
    pub secret: String,
    /// Encodage déclaré d'un secret saisi (`base64` : Svix), contrôlé à la saisie.
    pub secret_encoding: Option<String>,
    /// Préfixe déclaré d'un secret saisi encodé (`whsec_`).
    pub secret_prefix: Option<String>,
    /// Cycle de vie de l'abonnement chez le fournisseur.
    pub subscription: Option<String>,
}

/// Paramètres de `fn::connect_webhook_rotate_commit` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookRotateCommitParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Échéance de l'abonnement recréé.
    pub expires_at: Option<ConnectDatetime>,
    /// Identifiant de l'abonnement recréé (sans : abonnement inchangé).
    pub subscription_id: Option<String>,
    /// Ressource de l'abonnement recréé.
    pub subscription_resource: Option<String>,
    /// Faux si l'écriture du nouveau secret chez le fournisseur (abonnement modifié en place)
    /// n'est pas confirmée : ancien et nouveau secrets restent acceptés (défaut : vrai).
    pub settled: Option<bool>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_webhook_rotate_abort` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct WebhookRotateAbortParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Vrai si le fournisseur garde à coup sûr l'ancien secret (nouveau jamais envoyé, refusé,
    /// ou ancien rendu et confirmé) : exigé pour détruire un nouveau secret déjà envoyé.
    pub provider_unchanged: bool,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_webhook_rotate_finish`.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookRotateFinished {
    /// Point d'arrivée.
    pub id: ConnectRecordId,
    /// Vrai si l'ancien secret a été détruit (ou une rotation abandonnée).
    pub finished: bool,
    /// Ancien secret encore accepté (rien de dû).
    pub previous_secret_path: Option<String>,
}

/// Temps de `fn::connect_webhook_secret_learn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebhookLearnStep {
    /// Rangement réservé (5 minutes), jeton rendu.
    Reserve,
    /// Secret rangé : marqué reçu.
    Confirm,
    /// Rangement en échec avant l'envoi au coffre-fort : réservation levée.
    Release,
}

impl WebhookLearnStep {
    fn as_str(self) -> &'static str {
        match self {
            Self::Reserve => "reserve",
            Self::Confirm => "confirm",
            Self::Release => "release",
        }
    }
}

/// Paramètres de `fn::connect_webhook_secret_learn` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookLearnParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// `reserve`, `confirm` ou `release`.
    pub step: String,
    /// Jeton de la réservation (`confirm`, `release`).
    pub token: Option<String>,
}

impl WebhookLearnParams {
    /// Paramètres d'un temps du rangement.
    pub fn new(webhook: impl Into<String>, step: WebhookLearnStep, token: Option<String>) -> Self {
        Self {
            webhook: webhook.into(),
            step: step.as_str().to_string(),
            token,
        }
    }
}

/// Résultat de `fn::connect_webhook_secret_learn`.
#[derive(Debug, Clone, SurrealValue)]
pub struct WebhookLearned {
    /// Point d'arrivée.
    pub id: ConnectRecordId,
    /// Jeton de la réservation (`reserve` seulement).
    pub token: Option<String>,
    /// Secret reçu et confirmé.
    pub secret_learned_at: Option<ConnectDatetime>,
    /// Échéance de la réservation en cours.
    pub secret_learning_until: Option<ConnectDatetime>,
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
    /// Ancien abonnement d'une rotation encore gardé (chevauchement), à supprimer aussi.
    pub previous_subscription_id: Option<String>,
    /// Ressource de l'ancien abonnement.
    pub previous_subscription_resource: Option<String>,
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
    /// Retrait du point ou suppression de la connexion : un échec ouvre une reprise par la tâche
    /// `connect.purge` (`connect_remote_cleanup`), avant la destruction des secrets.
    pub retry: bool,
    /// Abonnement supprimé, s'il n'est pas celui noté sur le point.
    pub subscription_id: Option<String>,
    /// Ressource de cet abonnement.
    pub subscription_resource: Option<String>,
}

/// Résultat de `fn::connect_webhook_remote_delete_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteDeleteRecorded {
    /// Point d'arrivée.
    pub webhook: ConnectRecordId,
    /// Numéro de l'entrée du journal.
    pub seq: i64,
    /// Reprise ouverte (échec à reprendre par la tâche `connect.purge`).
    pub cleanup: Option<ConnectRecordId>,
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
    /// Bascule à issue inconnue chez le fournisseur : nouveau secret à réécrire.
    pub unsettled: bool,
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

/// Paramètres de `fn::connect_webhook_previous_due` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PreviousDueParams {
    /// Taille du lot (1 000 par défaut, 5 000 au plus).
    pub limit: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Ancien abonnement recréé par une rotation, à supprimer chez le fournisseur.
#[derive(Debug, Clone, SurrealValue)]
pub struct PreviousDueItem {
    /// Point d'arrivée.
    pub webhook: ConnectRecordId,
    /// Organisation.
    pub tenant: Option<ConnectRecordId>,
    /// Connecteur.
    pub connector: String,
    /// Déclencheur.
    pub trigger: String,
    /// Identifiant de l'ancien abonnement.
    pub subscription_id: String,
    /// Ressource de l'ancien abonnement (canal Google).
    pub subscription_resource: Option<String>,
    /// Échéance passée : rien à supprimer chez le fournisseur.
    pub expired: bool,
    /// Essais en échec.
    pub attempts: i64,
}

/// Résultat de `fn::connect_webhook_previous_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PreviousDueList {
    /// Anciens abonnements dus.
    pub items: Vec<PreviousDueItem>,
}

/// Issue de la suppression d'un ancien abonnement chez le fournisseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum PreviousOutcome {
    /// Supprimé (ou déjà absent chez le fournisseur).
    Removed,
    /// En échec : sur un point actif, repris à la purge suivante, abandonné au troisième échec ;
    /// sur un point retiré ou expiré, confié aux reprises de `connect_remote_cleanup`.
    Failed,
    /// Échéance passée : rien à supprimer.
    Expired,
}

/// Paramètres de `fn::connect_webhook_previous_removed` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct PreviousRemovedParams {
    /// Point d'arrivée.
    pub webhook: String,
    /// Issue.
    pub outcome: PreviousOutcome,
    /// Code de l'échec, sans détail sensible.
    pub code: Option<String>,
}

/// Résultat de `fn::connect_webhook_previous_removed`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PreviousRemoved {
    /// Point d'arrivée.
    pub id: ConnectRecordId,
    /// Issue notée : `removed`, `failed`, `expired`, `deferred` (confié aux reprises de
    /// `connect_remote_cleanup`), `abandoned` (`None` : rien de gardé).
    pub outcome: Option<String>,
    /// Reprise ouverte (`deferred`).
    pub cleanup: Option<ConnectRecordId>,
    /// Ancien abonnement encore gardé (échec repris à la purge suivante).
    pub previous_subscription_id: Option<String>,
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
    /// Lignes de compteurs d'utilisation purgées (au-delà de la conservation).
    pub usage: i64,
    /// Lots de compteurs inscrits depuis plus de 7 jours purgés (`connect_usage_batch`).
    pub usage_batches: i64,
    /// Éléments déjà vus par l'interrogation purgés (`connect_poll_seen` : plus rendus pendant
    /// 7 jours de passes réussies, ou abonnement supprimé).
    pub poll_seen: i64,
    /// Secrets de connexions supprimées détruits (nettoyage resté en échec chez l'hôte).
    pub secrets_destroyed: i64,
    /// Connexions supprimées dont le jeton est gardé pour des reprises de suppression chez le
    /// fournisseur (rien de détruit).
    pub secrets_held: i64,
    /// Secrets de connexions supprimées toujours à détruire (refus du coffre-fort, ou purge
    /// hors session système).
    pub secrets_failed: i64,
    /// Rotations terminées (ancien secret détruit) ou abandonnées (en attente depuis 15 minutes).
    pub rotations_finished: i64,
    /// Rotations dont la fin a échoué (refus du coffre-fort, ou purge hors session système).
    pub rotations_failed: i64,
}
