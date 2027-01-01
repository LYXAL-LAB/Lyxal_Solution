// SPDX-License-Identifier: AGPL-3.0-only

//! Mot de passe d'application révoqué : ses abonnements sont détruits aussitôt, adresses
//! comprises. Le contrôle fait avant chaque envoi suffit à ne plus rien envoyer ; ceci efface.

use async_trait::async_trait;
use lyxal_event::{Event, Handler, HandlerContext, HandlerRegistry, LyxalEventError};
use lyxal_runtime::{EventConsumerModule, RuntimeError};
use serde::{Deserialize, Serialize};

use crate::ingest::CONFLICT_REPLAY;
use crate::models::PushRevokeParams;
use crate::store::MailStore;

/// Nom du handler (abonnement persistant).
pub const APP_PASSWORD_REVOKED_HANDLER: &str = "mail.app_password_revoked";
/// Abonnement persistant : (nom, type d'événement).
pub const APP_PASSWORD_REVOKED_SUBSCRIPTION: (&str, &str) =
    ("mail_app_password_revoked", AppPasswordRevoked::EVENT_TYPE);

/// Ce que nous lisons de `auth.app_password.revoked`.
#[derive(Serialize, Deserialize)]
struct AppPasswordRevoked {
    app_password_id: String,
}

impl Event for AppPasswordRevoked {
    const EVENT_TYPE: &'static str = "auth.app_password.revoked";
}

/// Détruit les abonnements d'un mot de passe révoqué. Rejouable.
#[derive(Clone)]
pub struct AppPasswordRevokedConsumer {
    store: MailStore,
}

impl AppPasswordRevokedConsumer {
    /// Sur la session système de l'hôte.
    pub fn new(store: MailStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl Handler<AppPasswordRevoked> for AppPasswordRevokedConsumer {
    async fn handle(
        &self,
        event: AppPasswordRevoked,
        ctx: &HandlerContext,
    ) -> Result<(), LyxalEventError> {
        let params = PushRevokeParams {
            app_password: event.app_password_id,
        };
        let revoked = CONFLICT_REPLAY.run(|| self.store.push_revoke(params.clone()));
        match revoked.await.map_err(crate::MailError::from) {
            Ok(done) => {
                if done.removed > 0 {
                    tracing::info!(
                        removed = done.removed,
                        "abonnements aux notifications d'un mot de passe révoqué détruits"
                    );
                }
                Ok(())
            }
            Err(error) => Err(LyxalEventError::HandlerFailed {
                event_id: ctx.event_id.0,
                event_type: AppPasswordRevoked::EVENT_TYPE.to_owned(),
                error: error.code(),
                // Un identifiant illisible le restera
                terminal: error.code() == "MAIL_INVALID_PARAMETERS",
            }),
        }
    }
}

impl EventConsumerModule for AppPasswordRevokedConsumer {
    fn register_event_handlers(&self, registry: &mut HandlerRegistry) -> Result<(), RuntimeError> {
        let registered = registry.register::<AppPasswordRevoked, _>(self.clone());
        registered.map_err(|error| RuntimeError::EventEngineError {
            message: error.to_string(),
        })?;
        Ok(())
    }
}
