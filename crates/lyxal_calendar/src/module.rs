// SPDX-License-Identifier: AGPL-3.0-only

//! Module pour `lyxal_runtime`. L'hôte inscrit le service DAV et la tâche de maintenance.

use crate::MODULE_ID;
use async_trait::async_trait;
use lyxal_runtime::{
    descriptor::{ModuleDescriptor, ModuleDescriptorBuilder},
    types::ModuleId,
    LyxalModule, ModuleContext, RuntimeError,
};

/// Module `lyxal_calendar`.
pub struct CalendarModule {
    descriptor: ModuleDescriptor,
}

impl Default for CalendarModule {
    fn default() -> Self {
        Self::new()
    }
}

impl CalendarModule {
    /// Descripteur conforme au manifeste.
    pub fn new() -> Self {
        let mut builder = ModuleDescriptorBuilder::new(ModuleId::new(MODULE_ID), "0.1.0")
            .name("Lyxal Calendar")
            .description("Agendas de Lyxal OS : événements et tâches chiffrés au repos, synchronisation, limites et droits par organisation");
        for name in ["database", "events", "calendar"] {
            builder = builder.capability(name);
        }
        for name in [
            "lyxal_core",
            "lyxal_error",
            "lyxal_event",
            "lyxal_auth",
            "lyxal_secrets",
            "lyxal_mail",
            "lyxal_contacts",
            "lyxal_i18n",
        ] {
            builder = builder.dependency(ModuleId::new(name));
        }
        Self {
            descriptor: builder.build(),
        }
    }
}

#[async_trait]
impl LyxalModule for CalendarModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    async fn install(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn start(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn stop(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyxal_runtime::manifest::ManifestParser;

    #[test]
    fn descriptor_matches_manifest() {
        let manifest = ManifestParser::parse_to_descriptor(include_str!("../manifest.toml"));
        assert_eq!(CalendarModule::new().descriptor(), &manifest.unwrap());
    }
}
