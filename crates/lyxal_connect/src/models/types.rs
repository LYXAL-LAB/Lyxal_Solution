//! Alias des types natifs SurrealDB et états partagés par les modèles de `lyxal_connect`.

use lyxal_surreal::SurrealValue;

/// Identifiant d'enregistrement SurrealDB.
pub type ConnectRecordId = lyxal_surreal::RecordId;
/// Horodatage SurrealDB.
pub type ConnectDatetime = lyxal_surreal::Datetime;
/// UUID SurrealDB (identifiant d'un lot de compteurs).
pub type ConnectUuid = surrealdb::types::Uuid;
/// Valeur SurrealDB libre (données d'un connecteur, configuration, corps reçu).
pub type ConnectValue = lyxal_surreal::Value;

/// État d'une connexion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum ConnectionState {
    /// Créée, en attente d'un essai réussi.
    Pending,
    /// Utilisable.
    Active,
    /// Jeton refusé par le fournisseur : nouvelle autorisation nécessaire.
    ReauthRequired,
    /// Échecs répétés (renouvellement abandonné).
    Error,
    /// Révoquée.
    Revoked,
    /// Supprimée (secret détruit par l'hôte).
    Deleted,
}

/// Visibilité d'une connexion dans son organisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum Visibility {
    /// Le propriétaire seul.
    Private,
    /// Tout titulaire de `connect.connection.use`.
    Organization,
    /// Les titulaires de l'un des rôles listés.
    Roles,
}

/// État d'un point d'arrivée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum WebhookState {
    /// Adresse servie.
    Active,
    /// Abonnement échu chez le fournisseur.
    Expired,
    /// Retiré.
    Deleted,
}

/// État d'un message de la boîte d'arrivée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum InboxState {
    /// Reçu.
    Received,
    /// Traité par l'abonné.
    Dispatched,
    /// En échec chez l'abonné.
    Failed,
}
