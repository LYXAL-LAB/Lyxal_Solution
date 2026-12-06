// SPDX-License-Identifier: AGPL-3.0-only

//! Dépôt authentifié des ports 587 et 465 (plan du lot 6, §8 et §16, décisions E14 et E30) :
//! l'hôte remet à la session de dépôt de `lyxal_mail` (`SubmissionHandler`) l'authentificateur
//! commun aux protocoles ([`crate::login`] : mots de passe d'application de `lyxal_auth`,
//! permission `mail.send`).

use crate::config::GroupwareConfig;
use crate::error::GroupwareError;
use lyxal_host::database::Database;
use lyxal_mail::login::MailAuthenticator;
use lyxal_mail::net::MemoryBudget;
use lyxal_mail::smtp::BlockList;
use lyxal_mail::submission::{SubmissionHandler, SubmissionServices};
use lyxal_mail::{MailIngest, MailStore};
use lyxal_storage::ContentScanner;
use std::sync::Arc;

/// Dépôt authentifié du nœud si une écoute `submission` est déclarée. `authenticator` : celui
/// du nœud ([`crate::login::authenticator`]), toujours présent dans ce cas.
pub fn submission_handler(
    config: &GroupwareConfig,
    database: &Database,
    ingest: &MailIngest,
    scanner: Option<Arc<dyn ContentScanner>>,
    budget: &MemoryBudget,
    blocks: &BlockList,
    authenticator: Option<&Arc<dyn MailAuthenticator>>,
) -> Result<Option<SubmissionHandler>, GroupwareError> {
    if !config.has_submission_listener() {
        return Ok(None);
    }
    let authenticator = authenticator
        .cloned()
        .ok_or(GroupwareError::ApplicationKeyMissing)?;
    let smtp = config
        .smtp
        .smtp_config()
        .ok_or_else(|| GroupwareError::Configuration {
            message:
                "smtp.hostname et smtp.authserv_id sont obligatoires avec une écoute submission"
                    .into(),
        })?;
    let handler = SubmissionHandler::new(
        smtp,
        SubmissionServices {
            store: MailStore::new(database.clone()),
            ingest: ingest.clone(),
            budget: budget.clone(),
            blocks: blocks.clone(),
            authenticator,
            scanner,
        },
    )
    .map_err(|error| GroupwareError::Configuration {
        message: error.to_string(),
    })?;
    tracing::info!("dépôt authentifié actif (permission mail.send)");
    Ok(Some(handler))
}
