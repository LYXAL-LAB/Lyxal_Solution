// SPDX-License-Identifier: AGPL-3.0-only

//! Scelleurs ARC de confiance du nœud (sous-lot 7d, décision Q12) : réglage
//! `arc_trusted_sealers` de l'installation (`mail_settings`), relu au plus une fois par minute et
//! seulement quand une dérogation est en jeu (échec DMARC et chaîne ARC valide). Liste vide au
//! départ (dérogation fermée) ; lecture en échec : liste précédente gardée, panne journalisée
//! sans donnée du message.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::models::SettingsGetParams;
use crate::store::MailStore;

/// Durée de vie de la liste lue.
const TRUST_TTL: Duration = Duration::from_secs(60);

/// Liste des scelleurs de confiance, gardée par nœud.
pub(crate) struct ArcTrust {
    store: MailStore,
    cached: Mutex<Option<(Instant, Arc<Vec<String>>)>>,
}

impl ArcTrust {
    pub(crate) fn new(store: MailStore) -> Self {
        Self {
            store,
            cached: Mutex::new(None),
        }
    }

    /// Domaines des scelleurs de confiance (en minuscules).
    pub(crate) async fn sealers(&self) -> Arc<Vec<String>> {
        let previous = {
            let cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
            match cached.as_ref() {
                Some((read_at, sealers)) if read_at.elapsed() < TRUST_TTL => {
                    return sealers.clone();
                }
                Some((_, sealers)) => sealers.clone(),
                None => Arc::new(Vec::new()),
            }
        };
        let sealers = match self.store.settings_get(SettingsGetParams::default()).await {
            Ok(view) => Arc::new(view.effective.arc_trusted_sealers),
            Err(error) => {
                tracing::warn!(error = %error, "scelleurs ARC de confiance illisibles : liste précédente gardée");
                previous
            }
        };
        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((Instant::now(), sealers.clone()));
        sealers
    }
}
