//! Catalogue publié et installation des paquets de connecteurs (décisions L28, L36, L37).
//!
//! * [`PackageRegistry`] **enregistre** un paquet (release : tâche `connect.catalog_install`, ou
//!   activation d'un connecteur pas encore enregistré, [`PackageRegistry::register_pending`] ;
//!   publication à chaud) : contrôle Rust ([`ConnectorPackage::check`]), puis `fn::connect_package_register`
//!   (session système) — une écriture par paquet, opérations cherchables, **rien d'installé**.
//! * [`DefinitionInstaller`] **installe** un paquet enregistré à son activation
//!   ([`DefinitionInstaller::ensure_installed`] : connexion créée, connecteur réactivé ;
//!   [`DefinitionInstaller::reinstall_stale`] : tâche `connect.catalog_install`), et publie un
//!   paquet à chaud ([`DefinitionInstaller::publish`]) par le même chemin :
//!
//! 1. contrôle du paquet et empreinte (`lyxal_crypto`) ;
//! 2. `fn::connect_definition_publish_begin` : jeton (60 s, 5 minutes pour une release) et action (`install`, `unchanged`,
//!    `keep_newer`) ;
//! 3. une seule transaction de la session système : les `DEFINE FUNCTION OVERWRITE` des
//!    fonctions propres, les `REMOVE FUNCTION` des fonctions de la version précédente absentes
//!    de la nouvelle, `fn::connect_operations_register` pour toutes les opérations (contrôle par
//!    le moteur de `lyxal_core` une fois pour le paquet, une instruction `INSERT`), puis
//!    `fn::connect_definition_register` (en-tête, état en service écrit en dernier) ; tout refus
//!    lève une erreur et annule la transaction : les fonctions et la version précédentes restent
//!    en place (constaté sur 3.3.4, serveur et moteur embarqué) ;
//! 4. un échec est journalisé par `fn::connect_definition_publish_fail`, sans le paquet.
//!
//! Deux installations simultanées du même paquet (tâche et activation) : la seconde relit l'état
//! laissé par la première et n'a plus rien à faire ; aucun conflit n'est rendu.
//!
//! Une empreinte déjà installée n'est jamais recontrôlée : rejeu `unchanged`.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use lyxal_outbound::CancellationToken;
use lyxal_surreal::{thrown_code, ConflictReplay, LyxalSurrealError, SurrealValue};
use serde_json::Value;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::checker::Violation;
use crate::error::{
    forbidden_code, ConnectError, ConnectResult, CATALOG_REGISTERING, DEFINITION_INVALID,
    PACKAGE_INVALID, VERSION_NOT_NEWER,
};
use crate::models::{
    CatalogRefuseParams, CatalogStatus, CatalogStatusParams, InstallAction, PackageAction,
    PackageGetParams, PackageListParams, PackageRegisterParams, PackageView, PublishBeginParams,
    PublishBegun, PublishFailParams, PublishOrigin, RegisterResult,
};
use crate::module::EmbeddedPackage;
use crate::package::ConnectorPackage;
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
}

/// Comptes d'une passe de [`PackageRegistry::register_pending`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegisterCounts {
    /// Paquets soldés (enregistrés, ou déjà au catalogue).
    pub registered: u32,
    /// Paquets refusés (notés dans l'annonce et au journal).
    pub refused: u32,
    /// Paquets annoncés que ce binaire ne porte pas (annonce d'une autre release).
    pub foreign: u32,
    /// Paquets laissés par l'arrêt demandé.
    pub left: u32,
}

/// Rejeux d'une installation en concurrence avec une autre du même connecteur.
const INSTALL_REPLAY: ConflictReplay = ConflictReplay::new(8);

/// Enregistrement des paquets au catalogue, sur la session système de l'hôte.
#[derive(Clone)]
pub struct PackageRegistry {
    store: ConnectStore,
    embedded: Vec<EmbeddedPackage>,
}

impl PackageRegistry {
    /// Registre sur la session système (connexion fixe de l'hôte), sans paquet embarqué.
    pub fn new(system: Surreal<Any>) -> Self {
        Self {
            store: ConnectStore::new(system),
            embedded: Vec::new(),
        }
    }

    /// Paquets embarqués du binaire, que [`Self::register_pending`] enregistre quand la release
    /// les annonce.
    pub fn with_embedded(mut self, packages: &[EmbeddedPackage]) -> Self {
        self.embedded = packages.to_vec();
        self
    }

    /// Avancement de l'enregistrement du catalogue.
    pub async fn status(&self) -> ConnectResult<CatalogStatus> {
        Ok(self
            .store
            .catalog_status(CatalogStatusParams::default())
            .await?)
    }

    /// Enregistre un à un les paquets que la release annonce et qui attendent encore, tels que ce
    /// binaire les porte (même empreinte de liasse, comparée avant toute décompression). Un
    /// paquet refusé est noté et n'arrête pas les autres ; une panne de la base arrête la passe
    /// (rejouable : un paquet soldé n'est jamais repris). `stop` est lu entre deux paquets.
    pub async fn register_pending(
        &self,
        stop: &CancellationToken,
    ) -> ConnectResult<RegisterCounts> {
        let mut counts = RegisterCounts::default();
        for announced in self.status().await?.pending {
            if stop.is_cancelled() {
                counts.left += 1;
                continue;
            }
            match self.embedded(&announced.connector) {
                Some(package) if package.digest() == announced.digest => {
                    match self.settle(package).await? {
                        Settled::Registered => counts.registered += 1,
                        Settled::Refused => counts.refused += 1,
                        Settled::Foreign => counts.foreign += 1,
                    }
                }
                _ => counts.foreign += 1,
            }
        }
        Ok(counts)
    }

    fn embedded(&self, connector: &str) -> Option<&EmbeddedPackage> {
        self.embedded.iter().find(|p| p.id == connector)
    }

    /// Enregistre un paquet embarqué annoncé, ou note son refus.
    async fn settle(&self, package: &EmbeddedPackage) -> ConnectResult<Settled> {
        match self.register_embedded(package).await {
            Ok(outcome) if outcome.action == PackageAction::NotAnnounced => Ok(Settled::Foreign),
            Ok(_) => Ok(Settled::Registered),
            Err(error) if error.is_retryable() => Err(error),
            Err(error) => {
                let code = error.code();
                tracing::error!(connector = package.id, code = %code, "paquet de la release refusé");
                self.store
                    .catalog_refuse(CatalogRefuseParams {
                        connector: package.id.to_string(),
                        digest: package.digest(),
                        code,
                        language: None,
                    })
                    .await?;
                Ok(Settled::Refused)
            }
        }
    }

    /// Enregistre un paquet embarqué (release) : contrôlé, puis `fn::connect_package_register`,
    /// qui solde l'annonce de la release dans la même transaction.
    pub async fn register_embedded(
        &self,
        package: &EmbeddedPackage,
    ) -> ConnectResult<PackageOutcome> {
        let checked = ConnectorPackage::from_bundle(package.bundle, Some(package.id))?;
        self.write(
            &checked,
            PublishOrigin::Release,
            None,
            Some(package.digest()),
        )
        .await
    }

    /// Enregistre un paquet contrôlé (`actor` : auteur d'une publication).
    pub async fn register(
        &self,
        package: &ConnectorPackage,
        origin: PublishOrigin,
        actor: Option<String>,
    ) -> ConnectResult<PackageOutcome> {
        self.write(package, origin, actor, None).await
    }

    async fn write(
        &self,
        package: &ConnectorPackage,
        origin: PublishOrigin,
        actor: Option<String>,
        digest: Option<String>,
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
                digest,
                language: None,
            })
            .await?;
        Ok(PackageOutcome {
            connector: registered.connector,
            major: package.major,
            version: registered.version,
            fingerprint: registered.fingerprint,
            action: registered.action,
        })
    }

    /// Paquet enregistré d'un connecteur ; s'il est annoncé par la release et pas encore
    /// enregistré, il l'est ici depuis le binaire (activation sans attendre la tâche
    /// `connect.catalog_install`). Un nœud qui ne porte pas la liasse annoncée rend le paquet
    /// déjà enregistré, sinon `CONNECT_CATALOG_REGISTERING`.
    async fn current(&self, connector: &str, major: Option<u32>) -> ConnectResult<PackageView> {
        let found = self.view(connector, major).await;
        let pending = match &found {
            Ok(view) => view.pending,
            Err(error) => error.is_code(CATALOG_REGISTERING),
        };
        match self.embedded(connector) {
            Some(package) if pending => {
                self.settle(package).await?;
                self.view(connector, major).await
            }
            _ => found,
        }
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

/// Issue de l'enregistrement d'un paquet annoncé.
enum Settled {
    Registered,
    Refused,
    Foreign,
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

    /// Paquets embarqués du binaire ([`PackageRegistry::with_embedded`]).
    pub fn with_embedded(mut self, packages: &[EmbeddedPackage]) -> Self {
        self.registry = self.registry.with_embedded(packages);
        self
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
        self.install_checked(&checked, PublishOrigin::Release).await
    }

    /// Installe le paquet enregistré d'un connecteur (majeure la plus haute si `None`) :
    /// contrôlé de nouveau depuis sa liasse, puis installé (rejeu : `unchanged`).
    pub async fn install_package(
        &self,
        connector: &str,
        major: Option<u32>,
    ) -> ConnectResult<InstallOutcome> {
        let view = self.registry.current(connector, major).await?;
        self.install_view(view).await
    }

    /// Installe le paquet enregistré d'un connecteur s'il n'est pas la version en service
    /// (aucune version installée, ou paquet plus récent d'une autre empreinte) : installation à
    /// l'activation (décision L36). Un paquet de la release pas encore enregistré l'est
    /// d'abord, sans attendre la fin du catalogue. `None` : rien à faire.
    pub async fn ensure_installed(
        &self,
        connector: &str,
        major: Option<u32>,
    ) -> ConnectResult<Option<InstallOutcome>> {
        let view = self.registry.current(connector, major).await?;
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
        let installed = self.apply(&package, begun, false).await?;
        // Paquet enregistré au catalogue une fois installé : un paquet refusé n'y entre jamais
        if installed.action == InstallAction::Install {
            self.registry
                .register(&package, PublishOrigin::Publication, actor)
                .await?;
        }
        Ok(installed)
    }

    async fn install_view(&self, view: PackageView) -> ConnectResult<InstallOutcome> {
        let package = ConnectorPackage::from_bundle_base64(&view.bundle, Some(&view.connector))?;
        if package.fingerprint != view.fingerprint {
            return Err(ConnectError::refused(
                PACKAGE_INVALID,
                "empreinte de la liasse différente de celle du paquet enregistré",
            ));
        }
        self.install_checked(&package, view.origin).await
    }

    /// Installe un paquet enregistré par la session système. Une autre installation simultanée du
    /// même connecteur l'emporte (conflit de transaction, ou version passée en service entre
    /// l'ouverture et l'enregistrement) : l'état est relu, et il ne reste d'ordinaire rien à faire.
    async fn install_checked(
        &self,
        package: &ConnectorPackage,
        origin: PublishOrigin,
    ) -> ConnectResult<InstallOutcome> {
        let installed = INSTALL_REPLAY
            .run_with(
                |error| match error {
                    ConnectError::Surreal(error) => Some(error),
                    _ => None,
                },
                || {},
                || async {
                    let begun = self
                        .store
                        .definition_publish_begin(PublishBeginParams {
                            connector: package.id.clone(),
                            version: package.version.clone(),
                            fingerprint: package.fingerprint.clone(),
                            origin: Some(origin),
                            language: None,
                        })
                        .await?;
                    self.apply(package, begun, true).await
                },
            )
            .await;
        let Err(error) = installed else {
            return installed;
        };
        if !error.is_code(VERSION_NOT_NEWER) {
            return Err(error);
        }
        // Passé en service entre l'ouverture et l'enregistrement : rien ne reste à faire
        let view = self.registry.view(&package.id, Some(package.major)).await?;
        match (&view.installed, install_due(&view)) {
            (Some(current), false) => Ok(InstallOutcome {
                connector: package.id.clone(),
                version: current.version.clone(),
                major: package.major,
                fingerprint: current.fingerprint.clone(),
                action: if current.fingerprint == package.fingerprint {
                    InstallAction::Unchanged
                } else {
                    InstallAction::KeepNewer
                },
                previous_version: Some(current.version.clone()),
            }),
            _ => Err(error),
        }
    }

    /// Mène l'action ouverte. `system` : installation d'un paquet enregistré, dont l'échec dû à
    /// une installation simultanée est traité par l'appelant ([`Self::install_checked`]) et n'est
    /// pas journalisé.
    async fn apply(
        &self,
        package: &ConnectorPackage,
        begun: PublishBegun,
        system: bool,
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
            Err(error) if system && is_superseded(&error) => Err(error),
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
             LET $connect_done = fn::connect_operations_register({{ token: $publication, connector: $connector, version: $version, fingerprint: $fingerprint, operations: $operations }});\n\
             IF !$connect_done.ok {{ THROW $connect_done.error.code; }};\n\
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
            // Conflit d'abord, puis le code levé par l'enregistrement ; sinon la première erreur
            errors.sort_by_key(|(index, _)| *index);
            if let Some(at) = errors.iter().position(|(_, e)| is_conflict(e)) {
                return Err(Self::refusal(errors.swap_remove(at).1));
            }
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
    /// la base (syntaxe, schéma d'entrée invalide) traduit en `CONNECT_DEFINITION_INVALID`. Un
    /// conflit de transaction reste l'erreur de la base (rejouée par `install_checked`).
    fn refusal(error: surrealdb::Error) -> ConnectError {
        if is_conflict(&error) {
            return ConnectError::Surreal(LyxalSurrealError::from(error));
        }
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

/// Vrai si une installation simultanée du même connecteur explique l'échec.
fn is_superseded(error: &ConnectError) -> bool {
    match error {
        ConnectError::Surreal(error) if error.is_transient_conflict() => true,
        _ => error.is_code(VERSION_NOT_NEWER),
    }
}

/// Conflit de transaction de SurrealDB ([`LyxalSurrealError::is_transient_conflict`]).
fn is_conflict(error: &surrealdb::Error) -> bool {
    LyxalSurrealError::from(error.clone()).is_transient_conflict()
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
        VERSION_NOT_NEWER,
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
