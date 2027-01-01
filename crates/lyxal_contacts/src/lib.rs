// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts de Lyxal OS (README du module).
//!
//! Les règles (droits, numéros, limites, suppressions) sont en SurrealQL ; ce crate appelle ses
//! fonctions et chiffre les fiches.

// Erreurs du SDK dans les signatures : même choix que les autres stores (Clippy 1.98).
#![allow(clippy::result_large_err)]

mod dav;
mod error;
mod import;
pub mod jmap;
mod maintenance;
pub mod models;
mod module;
pub mod search;
mod store;
mod text;

use lyxal_secrets::{FileKeys, SealedTexts};

pub use dav::{ContactsDav, ContactsPerson};
pub use error::ContactsError;
pub use import::{ContactsImports, ImportJob, ImportReport, MAX_IMPORT_BYTES};
pub use maintenance::{ContactsMaintenance, MaintenanceReport};
pub use module::ContactsModule;
pub use store::ContactsStore;

/// Identifiant du module.
pub const MODULE_ID: &str = "lyxal_contacts";

/// Textes chiffrés des fiches, sur les clés « fichiers » du coffre-fort.
pub fn sealed_texts(keys: &FileKeys) -> SealedTexts {
    SealedTexts::new(keys, MODULE_ID, "card")
}
