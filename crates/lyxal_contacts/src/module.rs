// SPDX-License-Identifier: AGPL-3.0-only

//! Module pour `lyxal_runtime`. L'hôte inscrit le service DAV et la tâche de maintenance.

use crate::MODULE_ID;
use async_trait::async_trait;
use lyxal_runtime::{
    descriptor::{ModuleDescriptor, ModuleDescriptorBuilder},
    types::ModuleId,
    LyxalModule, ModuleContext, RuntimeError,
};

/// Module `lyxal_contacts`.
pub struct ContactsModule {
    descriptor: ModuleDescriptor,
}

impl Default for ContactsModule {
    fn default() -> Self {
        Self::new()
    }
}

impl ContactsModule {
    /// Descripteur conforme au manifeste.
    pub fn new() -> Self {
        let mut builder = ModuleDescriptorBuilder::new(ModuleId::new(MODULE_ID), "0.1.0")
            .name("Lyxal Contacts")
            .description("Contacts de Lyxal OS : carnets d'adresses, fiches chiffrées au repos, synchronisation, limites et droits par organisation");
        for name in ["database", "events", "contacts"] {
            builder = builder.capability(name);
        }
        for name in [
            "lyxal_core",
            "lyxal_error",
            "lyxal_event",
            "lyxal_auth",
            "lyxal_secrets",
        ] {
            builder = builder.dependency(ModuleId::new(name));
        }
        Self {
            descriptor: builder.build(),
        }
    }
}

#[async_trait]
impl LyxalModule for ContactsModule {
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
        assert_eq!(ContactsModule::new().descriptor(), &manifest.unwrap());
    }
}
