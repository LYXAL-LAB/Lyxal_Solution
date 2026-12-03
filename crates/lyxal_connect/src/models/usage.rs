//! Compteurs d'utilisation (`fn::connect_usage_flush`, `fn::connect_usage_list`, PR A6).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectDatetime, ConnectRecordId, ConnectUuid};

/// Cumul d'un nœud pour un jour, une organisation, une connexion et un service.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct UsageFlushItem {
    /// Organisation (`auth_organization:<clé>`).
    pub tenant: String,
    /// Connexion (`connect_connection:<clé>`).
    pub connection: String,
    /// Service du paquet ; `None` : appel refusé avant la préparation.
    pub service: Option<String>,
    /// Jour (minuit UTC).
    pub day: ConnectDatetime,
    /// Appels réussis.
    pub succeeded: i64,
    /// Appels refusés avant tout envoi.
    pub refused: i64,
    /// Appels en échec après un envoi.
    pub failed: i64,
    /// Octets des corps de requête envoyés.
    pub bytes_sent: i64,
    /// Octets des corps de réponse reçus.
    pub bytes_received: i64,
}

/// Paramètres de `fn::connect_usage_flush` (session système).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct UsageFlushParams {
    /// Identifiant du lot, tiré par le nœud et gardé jusqu'à la confirmation : un lot renvoyé
    /// après une réponse perdue n'est pas ajouté deux fois.
    pub batch: ConnectUuid,
    /// Cumuls (1 à 500).
    pub items: Vec<UsageFlushItem>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_usage_flush`.
#[derive(Debug, Clone, Copy, SurrealValue)]
pub struct UsageFlushed {
    /// Cumuls ajoutés à leur ligne.
    pub written: i64,
    /// Cumuls écartés (connexion inconnue ou d'une autre organisation).
    pub skipped: i64,
    /// Lot déjà ajouté (renvoyé après une réponse perdue) : rien n'a été ajouté.
    pub replayed: bool,
}

/// Paramètres de `fn::connect_usage_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct UsageListParams {
    /// Organisation.
    pub tenant: String,
    /// Premier jour (UTC, inclus) ; 30 derniers jours par défaut.
    pub from: Option<ConnectDatetime>,
    /// Dernier jour (UTC, inclus) ; aujourd'hui par défaut.
    pub to: Option<ConnectDatetime>,
    /// Connexion.
    pub connection: Option<String>,
    /// Connecteur.
    pub connector: Option<String>,
    /// Taille de la page (1 000 au plus).
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Ligne de compteurs : un jour, une connexion, un service.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct UsageRow {
    /// Jour (minuit UTC).
    pub day: ConnectDatetime,
    /// Connexion.
    pub connection: ConnectRecordId,
    /// Connecteur.
    pub connector: String,
    /// Service (texte vide : appels refusés avant la préparation).
    pub service: String,
    /// Appels réussis.
    pub succeeded: i64,
    /// Appels refusés avant tout envoi.
    pub refused: i64,
    /// Appels en échec après un envoi.
    pub failed: i64,
    /// Octets envoyés.
    pub bytes_sent: i64,
    /// Octets reçus.
    pub bytes_received: i64,
}

/// Sommes d'une période.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, SurrealValue)]
pub struct UsageTotals {
    /// Appels réussis.
    pub succeeded: i64,
    /// Appels refusés.
    pub refused: i64,
    /// Appels en échec.
    pub failed: i64,
    /// Octets envoyés.
    pub bytes_sent: i64,
    /// Octets reçus.
    pub bytes_received: i64,
}

/// Résultat de `fn::connect_usage_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct UsageListResult {
    /// Premier jour de la période.
    pub from: ConnectDatetime,
    /// Dernier jour de la période.
    pub to: ConnectDatetime,
    /// Page, les jours les plus récents d'abord.
    pub items: Vec<UsageRow>,
    /// Lignes de la période filtrée.
    pub total: i64,
    /// Sommes de la période filtrée.
    pub totals: UsageTotals,
}
