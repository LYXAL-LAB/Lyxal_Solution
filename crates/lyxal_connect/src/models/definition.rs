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

/// Opération résumée.
#[derive(Debug, Clone, SurrealValue)]
pub struct OperationSummary {
    /// Identifiant de l'opération.
    pub id: String,
    /// Effet : `read` ou `write`.
    pub effect: String,
    /// Portées exigées.
    pub scopes: Vec<String>,
    /// Clés de libellés.
    pub labels: Option<ConnectValue>,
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
    /// Empreinte SHA-256 du texte.
    pub fingerprint: String,
    /// Origine : `release` ou `publication`.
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
    /// Opérations.
    pub operations: Vec<OperationSummary>,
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

/// Résultat de `fn::connect_definition_get` : résumé et données complètes.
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
    /// Opérations.
    pub operations: Vec<OperationSummary>,
    /// Déclencheurs.
    pub triggers: Vec<TriggerSummary>,
    /// Données complètes rendues par la fonction de données.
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
    /// Données de l'opération (effet, portées, schéma d'entrée…).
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
    /// Texte du fichier.
    pub source: String,
}
