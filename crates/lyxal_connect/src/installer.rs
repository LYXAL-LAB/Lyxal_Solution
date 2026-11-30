//! Installation et publication à chaud d'un connecteur (décision L28, plan §7.4) : un seul
//! chemin pour la release (hook `install`, session système, origine `release`) et pour la
//! publication (session de l'appelant pour l'ouverture, session système pour l'installation).
//!
//! 1. contrôle du texte par [`ConnectorChecker`] et empreinte SHA-256 (`lyxal_crypto`) ;
//! 2. `fn::connect_definition_publish_begin` : jeton de 60 s et action (`install`,
//!    `unchanged`, `keep_newer`) ;
//! 3. une seule transaction de la session système : les `DEFINE FUNCTION OVERWRITE` du fichier,
//!    les `REMOVE FUNCTION` des fonctions de la version précédente absentes de la nouvelle, la
//!    fonction de données (qui vient d'être définie), puis `fn::connect_definition_register` ;
//!    tout refus lève une erreur et annule la transaction : les fonctions précédentes restent en
//!    place (constaté sur 3.3.4, serveur et moteur embarqué) ;
//! 4. un échec est journalisé par `fn::connect_definition_publish_fail`, sans le texte.

use lyxal_crypto::sha256_hex;
use lyxal_surreal::thrown_code;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::checker::{CheckedConnector, ConnectorChecker, Violation};
use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID, FORBIDDEN_STATEMENT};
use crate::models::{
    InstallAction, PublishBeginParams, PublishBegun, PublishFailParams, PublishOrigin,
    RegisterResult,
};
use crate::schemes::Schemes;
use crate::store::ConnectStore;

/// Issue d'une installation ou d'une publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallOutcome {
    /// Connecteur.
    pub connector: String,
    /// Version du fichier.
    pub version: String,
    /// Version majeure.
    pub major: u32,
    /// Empreinte SHA-256 du texte (hexadécimal).
    pub fingerprint: String,
    /// Ce qui a été fait.
    pub action: InstallAction,
    /// Version en service avant l'installation (ou gardée, pour `KeepNewer`).
    pub previous_version: Option<String>,
}

/// Installation des connecteurs, sur la session système de l'hôte.
#[derive(Clone)]
pub struct DefinitionInstaller {
    system: Surreal<Any>,
    store: ConnectStore,
    checker: ConnectorChecker,
}

impl DefinitionInstaller {
    /// Installateur sur la session système (connexion fixe de l'hôte).
    pub fn new(system: Surreal<Any>) -> Self {
        Self {
            store: ConnectStore::new(system.clone()),
            system,
            checker: ConnectorChecker::new(),
        }
    }

    /// Installe un connecteur embarqué (release) : `expected_id` est le nom de son fichier.
    /// Rejouable : même version et même empreinte, rien ne change ; version plus récente
    /// publiée à chaud, gardée.
    pub async fn install_release(
        &self,
        expected_id: &str,
        source: &str,
    ) -> ConnectResult<InstallOutcome> {
        let checked = self.check(source, Some(expected_id), None).await?;
        let fingerprint = sha256_hex(source.as_bytes());
        let begun = self
            .store
            .definition_publish_begin(PublishBeginParams {
                connector: checked.id.clone(),
                version: checked.version.clone(),
                fingerprint: fingerprint.clone(),
                origin: Some(PublishOrigin::Release),
                language: None,
            })
            .await?;
        self.apply(checked, fingerprint, source, begun).await
    }

    /// Publie un connecteur à chaud. `caller` : la session de l'appelant (droit
    /// `connect.definition.publish`, assurance la plus haute et récente, contrôlés par
    /// `fn::connect_definition_publish_begin`) ; l'installation se fait par la session système.
    pub async fn publish(
        &self,
        caller: &ConnectStore,
        source: &str,
    ) -> ConnectResult<InstallOutcome> {
        let checked = self.check(source, None, Some(caller)).await?;
        let fingerprint = sha256_hex(source.as_bytes());
        let begun = caller
            .definition_publish_begin(PublishBeginParams {
                connector: checked.id.clone(),
                version: checked.version.clone(),
                fingerprint: fingerprint.clone(),
                origin: Some(PublishOrigin::Publication),
                language: None,
            })
            .await?;
        self.apply(checked, fingerprint, source, begun).await
    }

    /// Contrôle du texte ; un refus d'une publication est journalisé (règle et ligne).
    async fn check(
        &self,
        source: &str,
        expected_id: Option<&str>,
        caller: Option<&ConnectStore>,
    ) -> ConnectResult<CheckedConnector> {
        match self.checker.check(source, expected_id) {
            Ok(checked) => Ok(checked),
            Err(violations) => {
                let first = violations.first().cloned().unwrap_or(Violation {
                    rule: "statement",
                    line: 1,
                    detail: String::new(),
                });
                if caller.is_some() {
                    self.fail(
                        None,
                        expected_id.unwrap_or("inconnu"),
                        None,
                        None,
                        FORBIDDEN_STATEMENT,
                        Some(&first),
                    )
                    .await?;
                }
                Err(ConnectError::refused(
                    FORBIDDEN_STATEMENT,
                    format!(
                        "règle {} ligne {} : {}",
                        first.rule, first.line, first.detail
                    ),
                ))
            }
        }
    }

    async fn apply(
        &self,
        checked: CheckedConnector,
        fingerprint: String,
        source: &str,
        begun: PublishBegun,
    ) -> ConnectResult<InstallOutcome> {
        let previous_version = begun.current.as_ref().map(|c| c.version.clone());
        let outcome = |action, previous_version| InstallOutcome {
            connector: checked.id.clone(),
            version: checked.version.clone(),
            major: checked.major,
            fingerprint: fingerprint.clone(),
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
        // Fonctions de la version précédente absentes de la nouvelle : retirées
        let removed: Vec<String> = begun
            .current
            .as_ref()
            .map(|current| {
                current
                    .functions
                    .iter()
                    .filter(|name| !checked.functions.contains(name))
                    .filter(|name| name.starts_with("connect_op_"))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        match self
            .transaction(&checked, &fingerprint, source, &token, &removed)
            .await
        {
            Ok(registered) => Ok(InstallOutcome {
                connector: registered.connector,
                version: registered.version,
                major: checked.major,
                fingerprint,
                action: InstallAction::Install,
                previous_version: registered.previous_version,
            }),
            Err(error) => {
                let code = error.code();
                self.fail(
                    Some(&token),
                    &checked.id,
                    Some(&checked.version),
                    Some(&fingerprint),
                    &code,
                    None,
                )
                .await?;
                Err(error)
            }
        }
    }

    /// Transaction d'installation : fonctions du fichier, retraits, données, enregistrement.
    async fn transaction(
        &self,
        checked: &CheckedConnector,
        fingerprint: &str,
        source: &str,
        token: &str,
        removed: &[String],
    ) -> ConnectResult<RegisterResult> {
        // Noms contrôlés (préfixe fn::connect_op_<id>_v<majeure>_, minuscules, chiffres, _)
        let removals: String = removed
            .iter()
            .map(|name| format!("REMOVE FUNCTION IF EXISTS fn::{name};\n"))
            .collect();
        let query = format!(
            "BEGIN TRANSACTION;\n{source}\n;\n{removals}\
             LET $connect_data = fn::{definition}();\n\
             LET $connect_registered = fn::connect_definition_register({{ token: $publication, connector: $connector, version: $version, fingerprint: $fingerprint, source: $source, functions: $functions, data: $connect_data, schemes: $schemes }});\n\
             IF !$connect_registered.ok {{ THROW $connect_registered.error.code; }};\n\
             RETURN $connect_registered.data;\n\
             COMMIT TRANSACTION;",
            definition = checked.definition_function(),
        );
        let executed = self
            .system
            .query(query)
            .bind(("publication", token.to_string()))
            .bind(("connector", checked.id.clone()))
            .bind(("version", checked.version.clone()))
            .bind(("fingerprint", fingerprint.to_string()))
            .bind(("source", source.to_string()))
            .bind(("functions", checked.functions.clone()))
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
            Some(code) if code.starts_with("CONNECT_") => ConnectError::refused(
                static_code(code),
                "installation refusée par fn::connect_definition_register",
            ),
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
                line: violation.map(|v| v.line as i64),
                actor: None,
                language: None,
            })
            .await?;
        Ok(())
    }
}

/// Code `CONNECT_*` connu de ce crate pour un refus levé par l'enregistrement.
fn static_code(code: &str) -> &'static str {
    const CODES: &[&str] = &[
        "CONNECT_DEFINITION_INVALID",
        "CONNECT_DEFINITION_CHECKSUM_MISMATCH",
        "CONNECT_DEFINITION_VERSION_NOT_NEWER",
        "CONNECT_DEFINITION_PUBLISH_EXPIRED",
        "CONNECT_DEFINITION_FINGERPRINT_MISMATCH",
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
