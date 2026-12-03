//! Reprise des suppressions chez le fournisseur restées en échec (plan §5.5 :
//! `fn::connect_remote_cleanup_due`, `fn::connect_remote_cleanup_claim`,
//! `fn::connect_remote_cleanup_record`, session système).

use lyxal_surreal::SurrealValue;

use super::operation::OperationPrepared;
use super::types::{ConnectDatetime, ConnectRecordId, ConnectValue};
use super::webhook::RemoteDeleteOutcome;

/// Paramètres de `fn::connect_remote_cleanup_due`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RemoteCleanupDueParams {
    /// Reprises échues abandonnées et connexions rendues au plus (100 au plus).
    pub limit: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paramètres de `fn::connect_remote_cleanup_claim`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct RemoteCleanupClaimParams {
    /// Nœud qui réserve.
    pub node: String,
    /// Durée de la réservation (30 s à 30 min).
    pub lease: Option<surrealdb::types::Duration>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_remote_cleanup_claim`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteCleanupClaimed {
    /// Instant de la réservation (horloge de la base).
    pub at: ConnectDatetime,
    /// Reprise réservée (`None` : rien de dû, ou prise par un autre nœud).
    pub item: Option<RemoteCleanupItem>,
}

/// Reprise réservée : abonnement à supprimer chez le fournisseur et contexte de l'appel.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteCleanupItem {
    /// Reprise.
    pub cleanup: ConnectRecordId,
    /// Génération de la réservation (garde de `fn::connect_remote_cleanup_record`).
    pub generation: i64,
    /// Point d'arrivée retiré.
    pub webhook: ConnectRecordId,
    /// Connexion dont le jeton sert à la suppression.
    pub connection: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Données gardées du déclencheur (schéma et options d'abonnement).
    pub trigger: ConnectValue,
    /// Configuration non secrète du point d'arrivée.
    pub config: ConnectValue,
    /// Identifiant de l'abonnement chez le fournisseur.
    pub subscription_id: String,
    /// Ressource de l'abonnement.
    pub subscription_resource: Option<String>,
    /// Ancien abonnement d'une rotation.
    pub previous: bool,
    /// Essais en échec.
    pub attempts: i64,
    /// Appel impossible (connexion ou version introuvable, destination refusée).
    pub code: Option<String>,
    /// Contexte de l'appel avec la connexion (`None` si `code`).
    pub call: Option<OperationPrepared>,
}

/// Résultat de `fn::connect_remote_cleanup_due`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteCleanupDue {
    /// Instant du passage (horloge de la base).
    pub at: ConnectDatetime,
    /// Connexions supprimées au jeton gardé dont les reprises sont finies (ou la garde échue) : à
    /// révoquer puis détruire.
    pub released: Vec<ConnectRecordId>,
    /// Reprises abandonnées à l'échéance.
    pub abandoned: i64,
}

/// Paramètres de `fn::connect_remote_cleanup_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteCleanupRecordParams {
    /// Reprise.
    pub cleanup: String,
    /// Génération de la réservation.
    pub generation: i64,
    /// Issue de l'essai.
    pub outcome: RemoteDeleteOutcome,
    /// Code de l'échec, sans détail sensible.
    pub code: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_remote_cleanup_record`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemoteCleanupRecorded {
    /// Reprise.
    pub cleanup: ConnectRecordId,
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Issue notée : `removed`, `failed`, `abandoned`.
    pub outcome: String,
    /// Essais en échec.
    pub attempts: i64,
    /// Prochain essai (`failed`).
    pub next_attempt_at: Option<ConnectDatetime>,
    /// Connexion supprimée au jeton gardé sans autre reprise : à révoquer puis détruire.
    pub released: bool,
}
