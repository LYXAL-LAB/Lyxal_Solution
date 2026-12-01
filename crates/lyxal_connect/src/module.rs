//! Module `lyxal_connect` pour `lyxal_runtime`.
//!
//! Ses ressources SurrealQL sont installées par le runtime depuis le manifeste. Les fichiers de
//! connecteurs n'y figurent pas (le runtime les installerait à chaque release, avant tout
//! contrôle, par-dessus une version publiée à chaud plus récente) : ils sont embarqués ici et
//! installés par le hook `install`, à travers le même chemin que la publication
//! ([`DefinitionInstaller`]). Le même hook crée les planifications des tâches de fond
//! ([`crate::tasks::ensure_schedules`]). Hébergé par `lyxal-server`.

use async_trait::async_trait;
use lyxal_runtime::descriptor::{ModuleDescriptor, ModuleDescriptorBuilder};
use lyxal_runtime::types::ModuleId;
use lyxal_runtime::{LyxalModule, ModuleContext, RuntimeError};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use lyxal_scheduler::{SchedulerClient, SchedulerStore};

use crate::installer::DefinitionInstaller;
use crate::MODULE_ID;

/// Fichier de connecteur embarqué dans le binaire.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedConnector {
    /// Identifiant (nom du fichier `connectors/<id>.surql`).
    pub id: &'static str,
    /// Texte du fichier.
    pub source: &'static str,
}

/// Connecteur d'essai (fonctions pures, jamais appelé chez un vrai service) : installé par les
/// essais seulement.
pub const TEST_ECHO: EmbeddedConnector = EmbeddedConnector {
    id: "test_echo",
    source: include_str!("../connectors/test_echo.surql"),
};

/// Connecteur HTTP générique (adresse choisie par une personne, contrôle SSRF complet).
pub const HTTP: EmbeddedConnector = EmbeddedConnector {
    id: "http",
    source: include_str!("../connectors/http.surql"),
};

/// Connecteur Google (Agenda, Drive, Gmail).
pub const GOOGLE: EmbeddedConnector = EmbeddedConnector {
    id: "google",
    source: include_str!("../connectors/google.surql"),
};

/// Connecteur Microsoft Graph (Outlook, agenda, OneDrive).
pub const MICROSOFT: EmbeddedConnector = EmbeddedConnector {
    id: "microsoft",
    source: include_str!("../connectors/microsoft.surql"),
};

/// Connecteur Slack.
pub const SLACK: EmbeddedConnector = EmbeddedConnector {
    id: "slack",
    source: include_str!("../connectors/slack.surql"),
};

/// Connecteur Stripe.
pub const STRIPE: EmbeddedConnector = EmbeddedConnector {
    id: "stripe",
    source: include_str!("../connectors/stripe.surql"),
};

/// Webhook entrant générique (réception seule).
pub const WEBHOOK: EmbeddedConnector = EmbeddedConnector {
    id: "webhook",
    source: include_str!("../connectors/webhook.surql"),
};

/// Connecteurs installés par la release : ceux de la V1 (plan §13). Le connecteur d'essai
/// [`TEST_ECHO`] n'en fait pas partie.
pub const RELEASE_CONNECTORS: &[EmbeddedConnector] =
    &[HTTP, WEBHOOK, GOOGLE, MICROSOFT, SLACK, STRIPE];

/// Module `lyxal_connect`.
pub struct ConnectModule {
    descriptor: ModuleDescriptor,
    client: Surreal<Any>,
    connectors: Vec<EmbeddedConnector>,
}

impl ConnectModule {
    /// Descripteur conforme au manifeste ; `client` : session système de l'hôte (connexion
    /// fixe), qui installe les connecteurs embarqués ([`RELEASE_CONNECTORS`]).
    pub fn new(client: Surreal<Any>) -> Self {
        let descriptor = ModuleDescriptorBuilder::new(ModuleId::new(MODULE_ID), "0.1.0")
            .name("Lyxal Connect")
            .description(
                "Connecteurs vers les services extérieurs : catalogue, connexions par organisation, autorisation, webhooks entrants, déclencheurs par interrogation",
            )
            .capability("database")
            .capability("events")
            .dependency(ModuleId::new("lyxal_core"))
            .dependency(ModuleId::new("lyxal_error"))
            .dependency(ModuleId::new("lyxal_event"))
            .dependency(ModuleId::new("lyxal_auth"))
            .dependency(ModuleId::new("lyxal_i18n"))
            .dependency(ModuleId::new("lyxal_secrets"))
            .dependency(ModuleId::new("lyxal_scheduler"))
            .build();
        Self {
            descriptor,
            client,
            connectors: RELEASE_CONNECTORS.to_vec(),
        }
    }

    /// Remplace les connecteurs embarqués installés par le hook (essais : [`TEST_ECHO`]).
    pub fn with_connectors(mut self, connectors: &[EmbeddedConnector]) -> Self {
        self.connectors = connectors.to_vec();
        self
    }
}

#[async_trait]
impl LyxalModule for ConnectModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    /// Planifications de `connect.poll`, `connect.refresh`, `connect.webhook_renew` et
    /// `connect.purge` créées si elles manquent, puis
    /// connecteurs embarqués installés (rejouable : même version et même empreinte, rien ne
    /// change ; version plus récente publiée à chaud, gardée).
    async fn install(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        let scheduler = SchedulerClient::new(SchedulerStore::new(self.client.clone()));
        crate::tasks::ensure_schedules(&scheduler)
            .await
            .map_err(|error| RuntimeError::InstallFailure {
                module: ModuleId::new(MODULE_ID),
                message: format!("planifications : {}", error.code()),
            })?;
        let installer = DefinitionInstaller::new(self.client.clone());
        for connector in &self.connectors {
            installer
                .install_release(connector.id, connector.source)
                .await
                .map_err(|error| RuntimeError::InstallFailure {
                    module: ModuleId::new(MODULE_ID),
                    message: format!("connecteur {} : {}", connector.id, error.code()),
                })?;
        }
        Ok(())
    }

    async fn start(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn stop(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }
}
