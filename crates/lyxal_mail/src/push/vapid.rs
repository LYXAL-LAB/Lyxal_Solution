// SPDX-License-Identifier: AGPL-3.0-only

//! Clé VAPID de l'installation (RFC 8292, RFC 9749) : une paire P-256 dans le coffre-fort, créée
//! par le premier nœud, relue quand sa version change. Remplacée, les abonnements faits avec
//! l'ancienne sont détruits : les services push ne les accepteraient plus.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use lyxal_crypto::{CryptoError, EcdsaP256SigningKey};
use lyxal_outbound::auth::vapid;
use lyxal_secrets::models::{SecretCreateParams, SecretGetParams, Stage};
use lyxal_secrets::{ClientRead, ClientWrite, SecretsClient, SecretsError, SecretsStore};

use crate::error::{MailError, MailResult};
use crate::MODULE_ID;

/// Chemin du secret, à la portée de l'installation.
pub const VAPID_PATH: &str = "mail/jmap/vapid";
/// Attentes de la valeur écrite par le nœud qui a créé la fiche.
const WAITS: usize = 5;
const WAIT: Duration = Duration::from_secs(1);

fn unusable(_: CryptoError) -> MailError {
    MailError::Unavailable("clé VAPID inutilisable".into())
}

/// Clé en service.
pub(crate) struct VapidKey {
    pub(crate) signing: EcdsaP256SigningKey,
    /// Clé publique donnée aux logiciels.
    pub(crate) public: String,
    /// Version dans le coffre-fort.
    pub(crate) version: i64,
}

/// Clé tenue par le nœud.
pub(crate) struct VapidKeys {
    secrets: SecretsClient,
    fiches: SecretsStore,
    held: Mutex<Option<Arc<VapidKey>>>,
}

impl VapidKeys {
    pub(crate) fn new(secrets: SecretsClient, fiches: SecretsStore) -> Self {
        Self {
            secrets,
            fiches,
            held: Mutex::default(),
        }
    }

    /// Clé tenue, sans lecture ; `None` tant qu'aucune n'a pu être lue.
    pub(crate) fn held(&self) -> Option<Arc<VapidKey>> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.clone()
    }

    /// Clé en service. La valeur n'est relue (lecture tracée) que si sa version a changé ; sans
    /// fiche, la clé est créée.
    pub(crate) async fn refresh(&self) -> MailResult<Arc<VapidKey>> {
        let fiche = SecretGetParams::by_path(None, VAPID_PATH);
        let current = match self.fiches.secret_get(fiche).await {
            Ok(fiche) => fiche.labels.get("current").copied(),
            Err(error) if error.is_business_code("SECRETS_SECRET_NOT_FOUND") => None,
            Err(error) => return Err(error.into()),
        };
        if let Some(held) = self.held().filter(|held| Some(held.version) == current) {
            return Ok(held);
        }
        let revealed = match current {
            Some(_) => self.read().await?,
            None => self.create().await?,
        };
        let signing = EcdsaP256SigningKey::import_pkcs8(revealed.value).map_err(unusable)?;
        let key = Arc::new(VapidKey {
            public: vapid::public_key(&signing),
            signing,
            version: revealed.number,
        });
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = Some(key.clone());
        Ok(key)
    }

    async fn read(&self) -> Result<lyxal_secrets::RevealedValue, SecretsError> {
        let request = ClientRead {
            tenant: None,
            path: VAPID_PATH.to_owned(),
            label: None,
        };
        self.secrets.read(request).await
    }

    /// Le nœud qui crée la fiche écrit la clé ; les autres l'attendent, et ne l'écrivent que s'il
    /// s'est arrêté entre les deux. Relue après l'écriture : la dernière version fait foi.
    async fn create(&self) -> MailResult<lyxal_secrets::RevealedValue> {
        let mut fiche = SecretCreateParams::new(None, VAPID_PATH, "signing_key");
        fiche.description = Some("Clé VAPID des notifications JMAP".to_owned());
        fiche.consumers = vec![MODULE_ID.to_owned()];
        fiche.visibility = Some("restricted".to_owned());
        let ours = match self.fiches.secret_create(fiche).await {
            Ok(_) => true,
            Err(error)
                if error.is_business_code("SECRETS_SECRET_EXISTS")
                    || error.is_transient_conflict() =>
            {
                false
            }
            Err(error) => return Err(error.into()),
        };
        if !ours {
            for _ in 0..WAITS {
                match self.read().await {
                    Ok(revealed) => return Ok(revealed),
                    Err(error)
                        if error.is_code("SECRETS_VERSION_NOT_FOUND")
                            || error.is_code("SECRETS_SECRET_NOT_FOUND") =>
                    {
                        tokio::time::sleep(WAIT).await;
                    }
                    Err(error) => return Err(error.into()),
                }
            }
        }
        let write = ClientWrite {
            tenant: None,
            path: VAPID_PATH.to_owned(),
            value: EcdsaP256SigningKey::generate()
                .map_err(unusable)?
                .export_pkcs8(),
            stage: Stage::Current,
        };
        match self.secrets.write(write).await {
            Ok(_) => {}
            // Un autre nœud vient d'écrire la sienne
            Err(error) if error.is_conflict("SECRETS_VERSION_CONFLICT") => {}
            Err(error) => return Err(error.into()),
        }
        Ok(self.read().await?)
    }
}
