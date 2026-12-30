//! Annonce et avancement du catalogue de la release (`fn::connect_catalog_announce`,
//! `_status`, `_refuse`).

use lyxal_surreal::SurrealValue;

use super::types::ConnectDatetime;

/// Paquet annoncé.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct CatalogPackage {
    /// Connecteur.
    pub connector: String,
    /// Empreinte SHA-256 de la liasse embarquée (hexadécimal).
    pub digest: String,
}

/// Paramètres de `fn::connect_catalog_announce` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct CatalogAnnounceParams {
    /// Paquets de la release.
    pub packages: Vec<CatalogPackage>,
    /// Catalogue réduit par le réglage `connect.packages` de l'hôte (essais).
    pub reduced: bool,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// État de l'enregistrement du catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum CatalogState {
    /// Paquets en attente.
    Registering,
    /// Tous enregistrés.
    Ready,
    /// Aucun en attente, un refusé au moins.
    Failed,
}

/// Avancement de l'enregistrement du catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct CatalogProgress {
    /// État.
    pub state: CatalogState,
    /// Paquets enregistrés.
    pub registered: i64,
    /// Paquets refusés.
    pub refused: i64,
    /// Paquets de la release.
    pub total: i64,
}

/// Paramètres de `fn::connect_catalog_status`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct CatalogStatusParams {
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paquet refusé à l'enregistrement.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct CatalogRefusal {
    /// Connecteur.
    pub connector: String,
    /// Code du refus.
    pub code: Option<String>,
}

/// Résultat de `fn::connect_catalog_status`.
#[derive(Debug, Clone, SurrealValue)]
pub struct CatalogStatus {
    /// Avancement (`None` : aucune release annoncée).
    pub progress: Option<CatalogProgress>,
    /// Catalogue réduit par le réglage `connect.packages` de l'hôte (essais).
    pub reduced: bool,
    /// Annonce de la release.
    pub announced_at: Option<ConnectDatetime>,
    /// Paquets à enregistrer, par connecteur.
    pub pending: Vec<CatalogPackage>,
    /// Paquets refusés, par connecteur.
    pub refused: Vec<CatalogRefusal>,
}

/// Paramètres de `fn::connect_catalog_refuse` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct CatalogRefuseParams {
    /// Connecteur.
    pub connector: String,
    /// Empreinte de la liasse refusée.
    pub digest: String,
    /// Code du refus.
    pub code: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_catalog_refuse`.
#[derive(Debug, Clone, SurrealValue)]
pub struct CatalogRefused {
    /// Connecteur.
    pub connector: String,
    /// Refus noté (faux : l'annonce n'attendait plus cette liasse).
    pub noted: bool,
}

/// Catalogue dans le résumé de la sonde (`fn::connect_health`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
pub struct CatalogHealth {
    /// État.
    pub state: CatalogState,
    /// Paquets enregistrés.
    pub registered: i64,
    /// Paquets refusés.
    pub refused: i64,
    /// Paquets de la release.
    pub total: i64,
    /// Catalogue réduit par le réglage `connect.packages` de l'hôte (essais).
    pub reduced: bool,
    /// Enregistrement en cours depuis plus de 30 minutes.
    pub overdue: bool,
}
