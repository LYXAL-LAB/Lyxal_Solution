//! Catalogue publié et opérations (`fn::connect_package_register`, `_get`, `_list`,
//! `fn::connect_operations_register`, `fn::connect_operation_search`).

use lyxal_surreal::SurrealValue;

use super::catalog::CatalogProgress;
use super::definition::ServiceSummary;
use super::publish::PublishOrigin;
use super::types::ConnectValue;

/// Paramètres de `fn::connect_package_register` (session système).
#[derive(Debug, Clone, SurrealValue)]
pub struct PackageRegisterParams {
    /// Connecteur.
    pub connector: String,
    /// Version du paquet.
    pub version: String,
    /// Empreinte du paquet.
    pub fingerprint: String,
    /// En-tête (`connector.json`).
    pub header: ConnectValue,
    /// Résumés des opérations (`{ id, service, effect, scopes, labels }`).
    pub operations: Vec<ConnectValue>,
    /// Liasse du paquet (Base64).
    pub bundle: String,
    /// Origine.
    pub origin: PublishOrigin,
    /// Auteur d'une publication.
    pub actor: Option<String>,
    /// Empreinte de la liasse d'un paquet embarqué ([`crate::EmbeddedPackage::digest`]) :
    /// l'annonce de la release est soldée dans la même transaction.
    pub digest: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Ce que fait un enregistrement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum PackageAction {
    /// Paquet enregistré (nouvelle version).
    Registered,
    /// Même version, même empreinte : rien.
    Unchanged,
    /// Paquet plus récent déjà enregistré : gardé.
    KeepNewer,
    /// La release annoncée porte une autre liasse de ce connecteur (nœud d'un autre binaire) :
    /// rien n'est écrit.
    NotAnnounced,
}

/// Résultat de `fn::connect_package_register`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PackageRegistered {
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Version enregistrée (ou gardée).
    pub version: String,
    /// Empreinte enregistrée (ou gardée).
    pub fingerprint: String,
    /// Ce qui a été fait.
    pub action: PackageAction,
    /// Version enregistrée avant.
    pub previous_version: Option<String>,
}

/// Paramètres de `fn::connect_package_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PackageGetParams {
    /// Connecteur.
    pub connector: String,
    /// Version majeure (la plus haute si absente).
    pub major: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Version en service d'un paquet.
#[derive(Debug, Clone, SurrealValue)]
pub struct InstalledVersion {
    /// Version.
    pub version: String,
    /// Empreinte.
    pub fingerprint: String,
}

/// Résultat de `fn::connect_package_get` : paquet enregistré et sa liasse.
#[derive(Debug, Clone, SurrealValue)]
pub struct PackageView {
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Version.
    pub version: String,
    /// Empreinte.
    pub fingerprint: String,
    /// Origine.
    pub origin: PublishOrigin,
    /// Auteur.
    pub author: String,
    /// Liasse (Base64).
    pub bundle: String,
    /// La release annonce une nouvelle liasse de ce connecteur, pas encore enregistrée.
    pub pending: bool,
    /// Version en service de la même majeure.
    pub installed: Option<InstalledVersion>,
}

/// Paramètres de `fn::connect_package_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PackageListParams {
    /// Organisation.
    pub tenant: Option<String>,
    /// Catégorie.
    pub category: Option<String>,
    /// Recherche plein texte.
    pub query: Option<String>,
    /// Vrai : paquets installés ; faux : jamais installés.
    pub installed: Option<bool>,
    /// Page (1 par défaut).
    pub cursor: Option<i64>,
    /// Taille de la page (500 au plus).
    pub limit: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Paquet résumé pour le catalogue.
#[derive(Debug, Clone, SurrealValue)]
pub struct PackageSummary {
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Version enregistrée.
    pub version: String,
    /// Empreinte.
    pub fingerprint: String,
    /// Origine.
    pub origin: PublishOrigin,
    /// Clés de libellés.
    pub labels: ConnectValue,
    /// Catégories.
    pub categories: Vec<String>,
    /// `beta` ou `stable`.
    pub stability: String,
    /// Services.
    pub services: Vec<ServiceSummary>,
    /// Nombre d'opérations.
    pub operation_count: i64,
    /// `none`, `current` ou `stale`.
    pub install_state: String,
    /// Version en service.
    pub installed_version: Option<String>,
}

/// Résultat de `fn::connect_package_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PackageListResult {
    /// Page.
    pub items: Vec<PackageSummary>,
    /// Total.
    pub total: i64,
    /// Page suivante.
    pub next: Option<i64>,
    /// Avancement du catalogue de la release (`None` : aucune annoncée).
    pub catalog: Option<CatalogProgress>,
}

/// Paramètres de `fn::connect_operation_search`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OperationSearchParams {
    /// Organisation.
    pub tenant: Option<String>,
    /// Recherche plein texte.
    pub query: String,
    /// Catégorie.
    pub category: Option<String>,
    /// Connecteur.
    pub connector: Option<String>,
    /// Service.
    pub service: Option<String>,
    /// Résultats au plus (50).
    pub limit: Option<i64>,
    /// Langue des libellés et des messages d'erreur.
    pub language: Option<String>,
}

/// Opération trouvée.
#[derive(Debug, Clone, SurrealValue)]
pub struct OperationHit {
    /// Désignation `<connecteur>@<majeure>/<opération>`.
    pub operation: String,
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: i64,
    /// Version du paquet.
    pub version: String,
    /// Service.
    pub service: String,
    /// Effet.
    pub effect: String,
    /// Portées.
    pub scopes: Vec<String>,
    /// Libellé dans la langue demandée.
    pub label: Option<String>,
    /// Installée dans la base.
    pub installed: bool,
}

/// Résultat de `fn::connect_operation_search`.
#[derive(Debug, Clone, SurrealValue)]
pub struct OperationSearchResult {
    /// Opérations trouvées, par pertinence (BM25) puis connecteur et opération.
    pub items: Vec<OperationHit>,
    /// Plus de 500 opérations trouvées : seules les 500 premières lues dans l'index ont été
    /// classées (affiner la requête ou préfiltrer par connecteur, service ou catégorie).
    pub partial: bool,
    /// Avancement du catalogue : recherche incomplète tant que `state` vaut `registering`.
    pub catalog: Option<CatalogProgress>,
}
