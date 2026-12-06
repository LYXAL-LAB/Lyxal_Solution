// SPDX-License-Identifier: AGPL-3.0-only

//! DNSSEC par le résolveur local qui valide (sous-lot 7e, décision W2) : réglage
//! ([`DnssecMode`]), état de la sonde ([`DnssecState`]) et worker de la sonde
//! ([`DnssecProbeWorker`], `lyxal_mail:mail.dnssec_probe`).

use async_trait::async_trait;
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

use super::MailResolver;
use crate::MODULE_ID;

/// Intervalle de la sonde DNSSEC (plan du lot 7, §9.2).
pub const DNSSEC_PROBE_EVERY: Duration = Duration::from_secs(600);

/// Réglage `[dns] dnssec` de l'hôte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DnssecMode {
    /// Aucune lecture validée : DANE jamais appliqué (défaut).
    #[default]
    Off,
    /// Bit `AD` cru d'un résolveur en boucle locale (ou de la liste `trusted_ad_servers`).
    TrustAd,
}

/// État de la validation DNSSEC d'un résolveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DnssecState {
    /// DNSSEC non demandé.
    Off,
    /// Demandé, sonde pas encore faite : DANE suspendu.
    Unknown,
    /// La dernière sonde a reçu une réponse validée (`AD`) : DANE appliqué.
    Validating,
    /// La dernière sonde n'a reçu aucune réponse validée (bit `AD` absent, panne) : DANE
    /// suspendu jusqu'à la sonde suivante réussie, sonde du module « dégradé ».
    NotValidating,
}

impl DnssecState {
    /// Nom court (journal, mesures).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Unknown => "unknown",
            Self::Validating => "validating",
            Self::NotValidating => "not_validating",
        }
    }

    /// Les lectures validées peuvent servir à DANE.
    pub fn ready(self) -> bool {
        self == Self::Validating
    }

    fn code(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Unknown => 1,
            Self::Validating => 2,
            Self::NotValidating => 3,
        }
    }

    fn from_code(code: u8) -> Self {
        match code {
            0 => Self::Off,
            2 => Self::Validating,
            3 => Self::NotValidating,
            _ => Self::Unknown,
        }
    }
}

/// État partagé d'un résolveur (copies d'un même résolveur : même état).
#[derive(Clone, Debug)]
pub(crate) struct SharedDnssecState(Arc<AtomicU8>);

impl SharedDnssecState {
    pub(crate) fn new(state: DnssecState) -> Self {
        Self(Arc::new(AtomicU8::new(state.code())))
    }

    pub(crate) fn get(&self) -> DnssecState {
        DnssecState::from_code(self.0.load(Ordering::Relaxed))
    }

    pub(crate) fn set(&self, state: DnssecState) {
        self.0.store(state.code(), Ordering::Relaxed);
    }
}

/// Worker de la sonde DNSSEC du nœud : sonde au démarrage puis toutes les 10 minutes
/// ([`MailResolver::dnssec_probe`]) ; un changement d'état est journalisé.
pub struct DnssecProbeWorker {
    descriptor: WorkerDescriptor,
    resolver: Arc<dyn MailResolver>,
    interval: Duration,
}

impl DnssecProbeWorker {
    /// Worker sur le résolveur du nœud.
    pub fn new(resolver: Arc<dyn MailResolver>) -> Result<Self, RuntimeError> {
        Self::with_interval(resolver, DNSSEC_PROBE_EVERY)
    }

    /// Worker à intervalle choisi (essais).
    pub fn with_interval(
        resolver: Arc<dyn MailResolver>,
        interval: Duration,
    ) -> Result<Self, RuntimeError> {
        let module = ModuleId::new(MODULE_ID);
        let name = "mail.dnssec_probe";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Sonde DNSSEC du résolveur local (DANE ; toutes les 10 minutes)")
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            });
        Ok(Self {
            descriptor,
            resolver,
            interval,
        })
    }
}

#[async_trait]
impl LyxalWorker for DnssecProbeWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let mut previous = self.resolver.dnssec_state();
        while !ctx.is_cancelled() {
            let state = tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                state = self.resolver.dnssec_probe() => state,
            };
            if state != previous {
                match state {
                    DnssecState::NotValidating => tracing::warn!(
                        state = state.as_str(),
                        "le résolveur DNS ne valide pas DNSSEC (bit AD absent) : DANE suspendu"
                    ),
                    _ => tracing::info!(state = state.as_str(), "sonde DNSSEC du résolveur"),
                }
                previous = state;
            }
            tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                () = tokio::time::sleep(self.interval) => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etats() {
        for state in [
            DnssecState::Off,
            DnssecState::Unknown,
            DnssecState::Validating,
            DnssecState::NotValidating,
        ] {
            assert_eq!(DnssecState::from_code(state.code()), state);
        }
        assert!(DnssecState::Validating.ready());
        assert!(!DnssecState::Unknown.ready());
        let shared = SharedDnssecState::new(DnssecState::Unknown);
        shared.clone().set(DnssecState::Validating);
        assert_eq!(shared.get(), DnssecState::Validating);
    }
}
