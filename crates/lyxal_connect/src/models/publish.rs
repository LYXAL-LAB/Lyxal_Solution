//! Installation et publication (`fn::connect_definition_publish_begin`, `_register`,
//! `_publish_fail`).

use lyxal_surreal::SurrealValue;

use super::types::ConnectDatetime;

/// Origine d'une installation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum PublishOrigin {
    /// Publication à chaud (session de l'appelant).
    Publication,
    /// Paquet embarqué (enregistré par `connect.catalog_install`, installé à l'activation).
    Release,
}

/// Ce qu'une installation fait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "snake_case")]
pub enum InstallAction {
    /// Nouvelle version à installer, puis installée et mise en service.
    Install,
    /// Même version, même empreinte : rien à faire (rejeu).
    Unchanged,
    /// Version en service plus récente (publiée à chaud) : gardée.
    KeepNewer,
}

/// Paramètres de `fn::connect_definition_publish_begin`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PublishBeginParams {
    /// Connecteur.
    pub connector: String,
    /// Version du paquet.
    pub version: String,
    /// Empreinte SHA-256 du paquet (hexadécimal).
    pub fingerprint: String,
    /// Origine (`publication` par défaut).
    pub origin: Option<PublishOrigin>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Version en service avant l'installation.
#[derive(Debug, Clone, SurrealValue)]
pub struct CurrentVersion {
    /// Version.
    pub version: String,
    /// Empreinte.
    pub fingerprint: String,
    /// Fonctions propres définies par cette version.
    pub functions: Vec<String>,
}

/// Résultat de `fn::connect_definition_publish_begin`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PublishBegun {
    /// Jeton de publication (`connect_publication:…`, 60 s) ; `None` sans installation.
    pub token: Option<String>,
    /// Action à mener.
    pub action: InstallAction,
    /// Échéance du jeton.
    pub expires_at: Option<ConnectDatetime>,
    /// Version majeure.
    pub major: i64,
    /// Version en service.
    pub current: Option<CurrentVersion>,
    /// Auteur de l'installation (`system` ou identité de l'appelant).
    pub actor: Option<String>,
}

/// Résultat de `fn::connect_definition_register`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RegisterResult {
    /// Connecteur.
    pub connector: String,
    /// Version mise en service.
    pub version: String,
    /// Version majeure.
    pub major: i64,
    /// Empreinte.
    pub fingerprint: String,
    /// Origine.
    pub origin: PublishOrigin,
    /// Nombre d'opérations installées.
    pub operations: i64,
    /// Version remplacée.
    pub previous_version: Option<String>,
}

/// Paramètres de `fn::connect_definition_publish_fail`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PublishFailParams {
    /// Jeton de publication (consommé).
    pub token: Option<String>,
    /// Connecteur.
    pub connector: String,
    /// Version.
    pub version: Option<String>,
    /// Empreinte.
    pub fingerprint: Option<String>,
    /// Code du refus.
    pub code: String,
    /// Règle du contrôle du paquet.
    pub rule: Option<String>,
    /// Fichier du paquet en cause.
    pub file: Option<String>,
    /// Ligne en cause.
    pub line: Option<i64>,
    /// Auteur (sans jeton).
    pub actor: Option<String>,
    /// Langue des messages d'erreur.
    pub language: Option<String>,
}

/// Résultat de `fn::connect_definition_publish_fail`.
#[derive(Debug, Clone, SurrealValue)]
pub struct PublishFailed {
    /// Entrée écrite au journal.
    pub recorded: bool,
    /// Rang de l'entrée.
    pub seq: i64,
}
