//! Catalogue des connecteurs (`fn::connect_definition_*`).

use lyxal_surreal::SurrealValue;

use super::types::{ConnectDatetime, ConnectValue};

/// Paramètres de `fn::connect_definition_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct DefinitionListParams {
    /// Organisation (catalogue permis pour elle) ; `None` : installation.
    pub tenant: Option<String>,
    /// Catégorie.
    pub category: Option<String>,
    /// Connecteur.
    pub connector: Option<String>,
    /// Recherche plein texte (identifiants et libellés traduits en français et en anglais).
    pub query: Option<String>,
    /// Montrer aussi les connecteurs désactivés (administration).
    pub include_disabled: Option<bool>,
    /// Taille de la page (500 au plus).
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Service d'une version ou d'un paquet.
#[derive(Debug, Clone, SurrealValue)]
pub struct ServiceSummary {
    /// Identifiant.
    pub id: String,
    /// Libellés du paquet (`{ fr, en }`).
    pub labels: ConnectValue,
    /// Nombre d'opérations.
    pub operations: i64,
}

/// Déclencheur résumé.
#[derive(Debug, Clone, SurrealValue)]
pub struct TriggerSummary {
    /// Identifiant du déclencheur.
    pub id: String,
    /// Sorte (`webhook_app`, `webhook_subscription`, `webhook_manual`, `polling`).
    pub kind: String,
}

/// Version en service résumée.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionSummary {
    /// Connecteur.
    pub connector: String,
    /// Version.
    pub version: String,
    /// Version majeure.
    pub major: i64,
    /// Empreinte SHA-256 du paquet.
    pub fingerprint: String,
    /// Origine : `release` ou `publication`.
    pub origin: String,
    /// Installation de la version.
    pub published_at: ConnectDatetime,
    /// Clés de libellés.
    pub labels: ConnectValue,
    /// Catégories.
    pub categories: Vec<String>,
    /// `beta` ou `stable`.
    pub stability: Option<String>,
    /// Moyens d'authentification.
    pub auth: Vec<String>,
    /// Services.
    pub services: Vec<ServiceSummary>,
    /// Nombre d'opérations.
    pub operation_count: i64,
    /// Déclencheurs.
    pub triggers: Vec<TriggerSummary>,
    /// Permis pour la portée (liste seulement).
    pub enabled: Option<bool>,
}

/// Résultat de `fn::connect_definition_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionListResult {
    /// Page.
    pub items: Vec<DefinitionSummary>,
    /// Total.
    pub total: i64,
}

/// Paramètres de `fn::connect_definition_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct DefinitionGetParams {
    /// Organisation.
    pub tenant: Option<String>,
    /// Connecteur.
    pub connector: String,
    /// Version majeure (la plus haute en service si absente).
    pub major: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_definition_get` : résumé et en-tête complet.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionResult {
    /// Connecteur.
    pub connector: String,
    /// Version.
    pub version: String,
    /// Version majeure.
    pub major: i64,
    /// Empreinte.
    pub fingerprint: String,
    /// Origine.
    pub origin: String,
    /// Publication.
    pub published_at: ConnectDatetime,
    /// Clés de libellés.
    pub labels: ConnectValue,
    /// Catégories.
    pub categories: Vec<String>,
    /// `beta` ou `stable`.
    pub stability: Option<String>,
    /// Moyens d'authentification.
    pub auth: Vec<String>,
    /// Services.
    pub services: Vec<ServiceSummary>,
    /// Nombre d'opérations.
    pub operation_count: i64,
    /// Déclencheurs.
    pub triggers: Vec<TriggerSummary>,
    /// En-tête du paquet (`connector.json`).
    pub data: ConnectValue,
}

/// Paramètres de `fn::connect_definition_operation_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct OperationGetParams {
    /// Organisation.
    pub tenant: Option<String>,
    /// Désignation `<connecteur>@<majeure>/<opération>`.
    pub operation: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_definition_operation_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct OperationResult {
    /// Désignation.
    pub operation: String,
    /// Connecteur.
    pub connector: String,
    /// Version en service.
    pub version: String,
    /// Version majeure.
    pub major: i64,
    /// Empreinte.
    pub fingerprint: String,
    /// Opération : `{ id, service, effect, scopes, labels, input, declaration }`.
    pub definition: ConnectValue,
}

/// Paramètres de `fn::connect_definition_enable` et `_disable`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct DefinitionToggleParams {
    /// Organisation ; `None` : installation.
    pub tenant: Option<String>,
    /// Connecteur.
    pub connector: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_definition_enable` et `_disable`.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct DefinitionToggleResult {
    /// Connecteur.
    pub connector: String,
    /// Permis pour la portée (installation comprise).
    pub enabled: bool,
    /// Réactivation : le paquet enregistré le plus récent n'est pas la version en service
    /// (installation à faire, `DefinitionInstaller::ensure_installed`).
    pub install_required: Option<bool>,
    /// Réactivation : majeure de ce paquet.
    pub major: Option<i64>,
}

/// Paramètres de `fn::connect_definition_versions`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct DefinitionVersionsParams {
    /// Connecteur.
    pub connector: String,
    /// Taille de la page.
    pub limit: Option<i64>,
    /// Début de la page.
    pub start: Option<i64>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Version publiée.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionVersion {
    /// Connecteur.
    pub connector: String,
    /// Version.
    pub version: String,
    /// Version majeure.
    pub major: i64,
    /// Empreinte.
    pub fingerprint: String,
    /// Origine.
    pub origin: String,
    /// Auteur (`system` ou identité).
    pub author: String,
    /// `in_service` ou `superseded`.
    pub state: String,
    /// Publication.
    pub created_at: ConnectDatetime,
    /// Remplacement.
    pub superseded_at: Option<ConnectDatetime>,
}

/// Résultat de `fn::connect_definition_versions`.
#[derive(Debug, Clone, SurrealValue)]
pub struct DefinitionVersionsResult {
    /// Page.
    pub items: Vec<DefinitionVersion>,
    /// Total.
    pub total: i64,
}

/// Paramètres de `fn::connect_definition_source_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SourceGetParams {
    /// Connecteur.
    pub connector: String,
    /// Version.
    pub version: String,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_definition_source_get`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SourceResult {
    /// Connecteur.
    pub connector: String,
    /// Version.
    pub version: String,
    /// Empreinte.
    pub fingerprint: String,
    /// Origine.
    pub origin: String,
    /// Liasse du paquet (fichiers compressés, Base64 ; `crate::package::files_from_bundle_base64`).
    pub bundle: String,
}
