//! Catalogue publié et installation des paquets de connecteurs (décisions L28, L36, L37).
//!
//! * [`PackageRegistry`] **enregistre** un paquet (release : hook `install` ; publication à
//!   chaud) : contrôle Rust ([`ConnectorPackage::check`]), puis `fn::connect_package_register`
//!   (session système) — une écriture par paquet, opérations cherchables, **rien d'installé**.
//! * [`DefinitionInstaller`] **installe** un paquet enregistré à son activation
//!   ([`DefinitionInstaller::ensure_installed`] : connexion créée, connecteur réactivé ;
//!   [`DefinitionInstaller::reinstall_stale`] : tâche `connect.catalog_install`), et publie un
//!   paquet à chaud ([`DefinitionInstaller::publish`]) par le même chemin :
//!
//! 1. contrôle du paquet et empreinte (`lyxal_crypto`) ;
//! 2. `fn::connect_definition_publish_begin` : jeton de 60 s et action (`install`, `unchanged`,
//!    `keep_newer`) ;
//! 3. une seule transaction de la session système : les `DEFINE FUNCTION OVERWRITE` des
//!    fonctions propres, les `REMOVE FUNCTION` des fonctions de la version précédente absentes
//!    de la nouvelle, `fn::connect_operation_register` pour chaque opération (déclaration
//!    contrôlée par le moteur de `lyxal_core`), puis `fn::connect_definition_register` (en-tête,
//!    état en service écrit en dernier) ; tout refus lève une erreur et annule la transaction :
//!    les fonctions et la version précédentes restent en place (constaté sur 3.3.4, serveur et
//!    moteur embarqué) ;
//! 4. un échec est journalisé par `fn::connect_definition_publish_fail`, sans le paquet.
//!
//! Une empreinte déjà installée n'est jamais recontrôlée : rejeu `unchanged`.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use lyxal_surreal::{thrown_code, SurrealValue};
use serde_json::Value;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::checker::Violation;
use crate::error::{
    forbidden_code, ConnectError, ConnectResult, DEFINITION_INVALID, PACKAGE_INVALID,
};
use crate::models::{
    InstallAction, PackageAction, PackageGetParams, PackageListParams, PackageRegisterParams,
    PackageView, PublishBeginParams, PublishBegun, PublishFailParams, PublishOrigin,
    RegisterResult,
};
use crate::module::EmbeddedPackage;
use crate::package::{files_from_bundle_base64, ConnectorPackage};
use crate::schemes::Schemes;
use crate::store::ConnectStore;

/// Issue d'une installation ou d'une publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallOutcome {
    /// Connecteur.
    pub connector: String,
    /// Version du paquet.
    pub version: String,
    /// Version majeure.
    pub major: u32,
    /// Empreinte du paquet (hexadécimal).
    pub fingerprint: String,
    /// Ce qui a été fait.
    pub action: InstallAction,
    /// Version en service avant l'installation (ou gardée, pour `KeepNewer`).
    pub previous_version: Option<String>,
}

/// Issue d'un enregistrement au catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageOutcome {
    /// Connecteur.
    pub connector: String,
    /// Version majeure.
    pub major: u32,
    /// Version enregistrée (ou gardée).
    pub version: String,
    /// Empreinte enregistrée (ou gardée).
    pub fingerprint: String,
    /// Ce qui a été fait.
    pub action: PackageAction,
    /// Vrai si une version de ce connecteur est installée avec une autre empreinte que le
    /// paquet enregistré : la tâche `connect.catalog_install` la réinstalle.
    pub reinstall_needed: bool,
}

/// Enregistrement des paquets au catalogue, sur la session système de l'hôte.
#[derive(Clone)]
pub struct PackageRegistry {
    store: ConnectStore,
}

impl PackageRegistry {
    /// Registre sur la session système (connexion fixe de l'hôte).
    pub fn new(system: Surreal<Any>) -> Self {
        Self {
            store: ConnectStore::new(system),
        }
    }

    /// Enregistre un paquet embarqué (release) : contrôlé, puis `fn::connect_package_register`.
    pub async fn register_embedded(
        &self,
        package: &EmbeddedPackage,
    ) -> ConnectResult<PackageOutcome> {
        let checked = ConnectorPackage::from_bundle(package.bundle, Some(package.id))?;
        self.register(&checked, PublishOrigin::Release, None).await
    }

    /// Enregistre un paquet contrôlé (`actor` : auteur d'une publication).
    pub async fn register(
        &self,
        package: &ConnectorPackage,
        origin: PublishOrigin,
        actor: Option<String>,
    ) -> ConnectResult<PackageOutcome> {
        let registered = self
            .store
            .package_register(PackageRegisterParams {
                connector: package.id.clone(),
                version: package.version.clone(),
                fingerprint: package.fingerprint.clone(),
                header: package.header.clone().into_value(),
                operations: package
                    .summaries()
                    .into_iter()
                    .map(SurrealValue::into_value)
                    .collect(),
                bundle: package.bundle_base64(),
                origin,
                actor,
                language: None,
            })
            .await?;
        let reinstall_needed = if registered.action == PackageAction::Registered {
            let view = self.view(&package.id, Some(package.major)).await?;
            view.installed
                .is_some_and(|installed| installed.fingerprint != view.fingerprint)
        } else {
            false
        };
        Ok(PackageOutcome {
            connector: registered.connector,
            major: package.major,
            version: registered.version,
            fingerprint: registered.fingerprint,
            action: registered.action,
            reinstall_needed,
        })
    }

    async fn view(&self, connector: &str, major: Option<u32>) -> ConnectResult<PackageView> {
        Ok(self
            .store
            .package_get(PackageGetParams {
                connector: connector.to_string(),
                major: major.map(i64::from),
                language: None,
            })
            .await?)
    }
}

/// Installation des connecteurs, sur la session système de l'hôte.
#[derive(Clone)]
pub struct DefinitionInstaller {
    system: Surreal<Any>,
    store: ConnectStore,
    registry: PackageRegistry,
}

impl DefinitionInstaller {
    /// Installateur sur la session système (connexion fixe de l'hôte).
    pub fn new(system: Surreal<Any>) -> Self {
        Self {
            store: ConnectStore::new(system.clone()),
            registry: PackageRegistry::new(system.clone()),
            system,
        }
    }

    /// Registre des paquets de cet installateur.
    pub fn registry(&self) -> &PackageRegistry {
        &self.registry
    }

    /// Enregistre puis installe un paquet embarqué (essais, et connecteurs qu'un hôte veut
    /// disponibles d'emblée). Rejouable : même version et même empreinte, rien ne change.
    pub async fn install_release(
        &self,
        package: &EmbeddedPackage,
    ) -> ConnectResult<InstallOutcome> {
        let checked = ConnectorPackage::from_bundle(package.bundle, Some(package.id))?;
        self.registry
            .register(&checked, PublishOrigin::Release, None)
            .await?;
        let begun = self
            .store
            .definition_publish_begin(PublishBeginParams {
                connector: checked.id.clone(),
                version: checked.version.clone(),
                fingerprint: checked.fingerprint.clone(),
                origin: Some(PublishOrigin::Release),
                language: None,
            })
            .await?;
        self.apply(&checked, begun).await
    }

    /// Installe le paquet enregistré d'un connecteur (majeure la plus haute si `None`) :
    /// contrôlé de nouveau depuis sa liasse, puis installé (rejeu : `unchanged`).
    pub async fn install_package(
        &self,
        connector: &str,
        major: Option<u32>,
    ) -> ConnectResult<InstallOutcome> {
        let view = self.registry.view(connector, major).await?;
        self.install_view(view).await
    }

    /// Installe le paquet enregistré d'un connecteur s'il n'est pas la version en service
    /// (aucune version installée, ou paquet plus récent d'une autre empreinte) : installation à
    /// l'activation (décision L36). `None` : rien à faire.
    pub async fn ensure_installed(
        &self,
        connector: &str,
        major: Option<u32>,
    ) -> ConnectResult<Option<InstallOutcome>> {
        let view = self.registry.view(connector, major).await?;
        if !install_due(&view) {
            return Ok(None);
        }
        self.install_view(view).await.map(Some)
    }

    /// Réinstalle les connecteurs installés dont un paquet plus récent d'une autre empreinte est
    /// enregistré (tâche `connect.catalog_install`), un à la fois ; un refus est journalisé par
    /// l'installation et compté, sans arrêter les suivants.
    pub async fn reinstall_stale(&self) -> ConnectResult<ReinstallCounts> {
        let mut counts = ReinstallCounts::default();
        let mut cursor = 1;
        loop {
            let page = self
                .store
                .package_list(PackageListParams {
                    installed: Some(true),
                    cursor: Some(cursor),
                    limit: Some(500),
                    ..Default::default()
                })
                .await?;
            for item in page.items.iter().filter(|i| i.install_state == "stale") {
                let major = u32::try_from(item.major).unwrap_or_default();
                match self.ensure_installed(&item.connector, Some(major)).await {
                    Ok(Some(_)) => counts.installed += 1,
                    Ok(None) => {}
                    Err(error) if is_package_refusal(&error) => counts.failed += 1,
                    Err(error) => return Err(error),
                }
            }
            match page.next {
                Some(next) => cursor = next,
                None => return Ok(counts),
            }
        }
    }

    /// Publie un paquet à chaud (fichiers du répertoire). `caller` : la session de l'appelant
    /// (droit `connect.definition.publish`, assurance la plus haute et récente, contrôlés par
    /// `fn::connect_definition_publish_begin`) ; l'enregistrement et l'installation se font par
    /// la session système.
    pub async fn publish(
        &self,
        caller: &ConnectStore,
        files: BTreeMap<String, String>,
    ) -> ConnectResult<InstallOutcome> {
        let connector = files
            .get("connector.json")
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
            .and_then(|header| header.get("id").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(|| "inconnu".to_string());
        let package = match ConnectorPackage::check(files, None) {
            Ok(package) => package,
            Err(violations) => {
                let first = first_violation(violations);
                self.fail(
                    None,
                    &connector,
                    None,
                    None,
                    forbidden_code(&first),
                    Some(&first),
                )
                .await?;
                return Err(ConnectError::Forbidden(first));
            }
        };
        let begun = caller
            .definition_publish_begin(PublishBeginParams {
                connector: package.id.clone(),
                version: package.version.clone(),
                fingerprint: package.fingerprint.clone(),
                origin: Some(PublishOrigin::Publication),
                language: None,
            })
            .await?;
        let actor = begun.actor.clone();
        let installed = self.apply(&package, begun).await?;
        // Paquet enregistré au catalogue une fois installé : un paquet refusé n'y entre jamais
        if installed.action == InstallAction::Install {
            self.registry
                .register(&package, PublishOrigin::Publication, actor)
                .await?;
        }
        Ok(installed)
    }

    async fn install_view(&self, view: PackageView) -> ConnectResult<InstallOutcome> {
        let files = files_from_bundle_base64(&view.bundle)?;
        let package = ConnectorPackage::check(files, Some(&view.connector))
            .map_err(|violations| ConnectError::Forbidden(first_violation(violations)))?;
        if package.fingerprint != view.fingerprint {
            return Err(ConnectError::refused(
                PACKAGE_INVALID,
                "empreinte de la liasse différente de celle du paquet enregistré",
            ));
        }
        let begun = self
            .store
            .definition_publish_begin(PublishBeginParams {
                connector: package.id.clone(),
                version: package.version.clone(),
                fingerprint: package.fingerprint.clone(),
                origin: Some(view.origin),
                language: None,
            })
            .await?;
        self.apply(&package, begun).await
    }

    async fn apply(
        &self,
        package: &ConnectorPackage,
        begun: PublishBegun,
    ) -> ConnectResult<InstallOutcome> {
        let previous_version = begun.current.as_ref().map(|c| c.version.clone());
        let outcome = |action, previous_version| InstallOutcome {
            connector: package.id.clone(),
            version: package.version.clone(),
            major: package.major,
            fingerprint: package.fingerprint.clone(),
            action,
            previous_version,
        };
        match begun.action {
            InstallAction::Unchanged => {
                return Ok(outcome(InstallAction::Unchanged, previous_version))
            }
            InstallAction::KeepNewer => {
                return Ok(outcome(InstallAction::KeepNewer, previous_version))
            }
            InstallAction::Install => {}
        }
        let Some(token) = begun.token.clone() else {
            return Err(ConnectError::refused(
                DEFINITION_INVALID,
                "jeton de publication absent",
            ));
        };
        // Fonctions propres de la version précédente absentes de la nouvelle : retirées
        let removed: Vec<String> = begun
            .current
            .as_ref()
            .map(|current| {
                current
                    .functions
                    .iter()
                    .filter(|name| !package.functions.contains(name))
                    .filter(|name| name.starts_with("connect_op_"))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        match self.transaction(package, &token, &removed).await {
            Ok(registered) => Ok(InstallOutcome {
                connector: registered.connector,
                version: registered.version,
                major: package.major,
                fingerprint: package.fingerprint.clone(),
                action: InstallAction::Install,
                previous_version: registered.previous_version,
            }),
            Err(error) => {
                let code = error.code();
                self.fail(
                    Some(&token),
                    &package.id,
                    Some(&package.version),
                    Some(&package.fingerprint),
                    &code,
                    None,
                )
                .await?;
                Err(error)
            }
        }
    }

    /// Transaction d'installation : fonctions propres, retraits, opérations, en-tête.
    async fn transaction(
        &self,
        package: &ConnectorPackage,
        token: &str,
        removed: &[String],
    ) -> ConnectResult<RegisterResult> {
        // Noms contrôlés (préfixe fn::connect_op_<id>_v<majeure>_, minuscules, chiffres, _)
        let removals: String = removed
            .iter()
            .map(|name| format!("REMOVE FUNCTION IF EXISTS fn::{name};\n"))
            .collect();
        let query = format!(
            "BEGIN TRANSACTION;\n{functions}\n;\n{removals}\
             FOR $connect_operation IN $operations {{\n\
                 LET $connect_done = fn::connect_operation_register({{ token: $publication, connector: $connector, version: $version, fingerprint: $fingerprint, operation: $connect_operation }});\n\
                 IF !$connect_done.ok {{ THROW $connect_done.error.code; }};\n\
             }};\n\
             LET $connect_registered = fn::connect_definition_register({{ token: $publication, connector: $connector, version: $version, fingerprint: $fingerprint, bundle: $bundle, functions: $functions, data: $header, operations: $profiles, schemes: $schemes }});\n\
             IF !$connect_registered.ok {{ THROW $connect_registered.error.code; }};\n\
             RETURN $connect_registered.data;\n\
             COMMIT TRANSACTION;",
            functions = package.surql(),
        );
        let executed = self
            .system
            .query(query)
            .bind(("publication", token.to_string()))
            .bind(("connector", package.id.clone()))
            .bind(("version", package.version.clone()))
            .bind(("fingerprint", package.fingerprint.clone()))
            .bind(("bundle", package.bundle_base64()))
            .bind(("functions", package.functions.clone()))
            .bind(("header", package.header.clone()))
            .bind(("operations", Value::Array(package.operations.clone())))
            .bind(("profiles", Value::Array(package.profiles())))
            .bind(("schemes", Schemes::binary()))
            .await;
        let mut response = match executed {
            Ok(response) => response,
            Err(error) => return Err(Self::refusal(error)),
        };
        let mut errors: Vec<(usize, surrealdb::Error)> =
            response.take_errors().into_iter().collect();
        if !errors.is_empty() {
            // Le code levé par l'enregistrement d'abord ; sinon la première erreur
            errors.sort_by_key(|(index, _)| *index);
            let at = errors
                .iter()
                .position(|(_, e)| thrown_code(e.is_thrown(), e.message()).is_some())
                .unwrap_or(0);
            return Err(Self::refusal(errors.swap_remove(at).1));
        }
        // Résultat du RETURN : l'avant-dernière instruction (la dernière est COMMIT)
        let index = response.num_statements().saturating_sub(2);
        let registered: Option<RegisterResult> = response.take(index).map_err(|_| {
            ConnectError::refused(DEFINITION_INVALID, "résultat de l'installation illisible")
        })?;
        registered
            .ok_or_else(|| ConnectError::refused(DEFINITION_INVALID, "installation sans résultat"))
    }

    /// Erreur de la transaction : code levé par l'enregistrement (`CONNECT_*`), sinon refus de
    /// la base (syntaxe, schéma d'entrée invalide) traduit en `CONNECT_DEFINITION_INVALID`.
    fn refusal(error: surrealdb::Error) -> ConnectError {
        match thrown_code(error.is_thrown(), error.message()) {
            Some(code) if code.starts_with("CONNECT_") => {
                ConnectError::refused(static_code(code), "installation refusée par lyxal_connect")
            }
            Some(code) => {
                ConnectError::refused(DEFINITION_INVALID, format!("installation refusée ({code})"))
            }
            None => ConnectError::refused(DEFINITION_INVALID, "installation refusée par la base"),
        }
    }

    async fn fail(
        &self,
        token: Option<&str>,
        connector: &str,
        version: Option<&str>,
        fingerprint: Option<&str>,
        code: &str,
        violation: Option<&Violation>,
    ) -> ConnectResult<()> {
        self.store
            .definition_publish_fail(PublishFailParams {
                token: token.map(str::to_string),
                connector: connector.chars().take(64).collect(),
                version: version.map(str::to_string),
                fingerprint: fingerprint.map(str::to_string),
                code: code.to_string(),
                rule: violation.map(|v| v.rule.to_string()),
                file: violation
                    .map(|v| v.file.chars().take(256).collect::<String>())
                    .filter(|f| !f.is_empty()),
                line: violation.map(|v| v.line as i64),
                actor: None,
                language: None,
            })
            .await?;
        Ok(())
    }
}

/// Comptes d'une passe de `connect.catalog_install`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReinstallCounts {
    /// Connecteurs réinstallés.
    pub installed: u32,
    /// Paquets refusés (journalisés).
    pub failed: u32,
}

/// Vrai si le paquet enregistré doit être installé : aucune version en service, ou paquet plus
/// récent d'une autre empreinte (une version publiée à chaud plus récente est gardée).
fn install_due(view: &PackageView) -> bool {
    match &view.installed {
        None => true,
        Some(installed) => {
            installed.fingerprint != view.fingerprint
                && compare_versions(&view.version, &installed.version) == Ordering::Greater
        }
    }
}

/// Ordre de deux versions `MAJEURE.MINEURE.CORRECTIF` (chiffres seulement).
fn compare_versions(left: &str, right: &str) -> Ordering {
    let parts = |text: &str| -> Vec<u64> {
        text.split('.')
            .map(|part| part.parse::<u64>().unwrap_or_default())
            .collect()
    };
    parts(left).cmp(&parts(right))
}

/// Refus propre au paquet ou à son installation (rien à reprendre de suite).
fn is_package_refusal(error: &ConnectError) -> bool {
    matches!(error, ConnectError::Forbidden(_))
        || [
            PACKAGE_INVALID,
            DEFINITION_INVALID,
            "CONNECT_OPERATION_DECLARATION_INVALID",
            "CONNECT_DEFINITION_CHECKSUM_MISMATCH",
        ]
        .iter()
        .any(|code| error.is_code(code))
}

fn first_violation(violations: Vec<Violation>) -> Violation {
    violations.into_iter().next().unwrap_or(Violation {
        rule: "layout",
        file: String::new(),
        line: 1,
        detail: String::new(),
    })
}

/// Code `CONNECT_*` connu de ce crate pour un refus levé par l'installation.
fn static_code(code: &str) -> &'static str {
    const CODES: &[&str] = &[
        "CONNECT_DEFINITION_INVALID",
        "CONNECT_DEFINITION_CHECKSUM_MISMATCH",
        "CONNECT_DEFINITION_VERSION_NOT_NEWER",
        "CONNECT_DEFINITION_PUBLISH_EXPIRED",
        "CONNECT_DEFINITION_FINGERPRINT_MISMATCH",
        "CONNECT_OPERATION_DECLARATION_INVALID",
        "CONNECT_PERMISSION_DENIED",
        "CONNECT_WRITE_FORBIDDEN",
        "CONNECT_INVALID_PARAMETERS",
    ];
    CODES
        .iter()
        .find(|c| **c == code)
        .copied()
        .unwrap_or(DEFINITION_INVALID)
}
