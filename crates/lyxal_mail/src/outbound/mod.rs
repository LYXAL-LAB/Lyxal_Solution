// SPDX-License-Identifier: AGPL-3.0-only

//! Envoi du courrier (lot 6, sous-lot 6d ; plan §5 à §7, §10, §16) : worker d'envoi supervisé
//! ([`OutboundDispatcher`]), résolution des MX ([`MxPlan`]), client SMTP ([`SmtpConnection`] :
//! STARTTLS opportuniste, `PIPELINING`, délais), connexions gardées et limites
//! ([`ConnectionPool`], [`DestinationLimiter`]), relais sortant facultatif, route locale
//! ([`LocalRoute`]), préparation des envois ([`Preparer`] : DKIM, jeton de retour, préfixe),
//! mesures ([`OutboundMetrics`]).
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`smtp/queue`, `smtp/outbound`), Mox (`queue`,
//! `smtpclient`) et KumoMTA (limites par destination) : voir `SOURCES.md`. Le TLS est négocié
//! par l'hôte ([`TlsConnectorProvider`]) : `lyxal_mail` ne dépend jamais de `rustls` ni de
//! `tokio-rustls`.

mod client;
mod config;
pub(crate) mod content;
mod dispatcher;
mod local;
mod metrics;
mod mx;
mod pool;
mod prepare;

use lyxal_surreal::ToSql as _;

use crate::models::MailRecordId;

/// Écritures de la file rejouées sur conflit une vingtaine de secondes, sous le bail le plus
/// court. Plusieurs envois JMAP d'un compte avancent le même état en même temps, et un résultat
/// perdu ferait partir le message une seconde fois.
const WRITE_REPLAY: lyxal_surreal::ConflictReplay = lyxal_surreal::ConflictReplay::new(120);

/// Écritures d'un même compte faites une à une par le nœud : ses envois simultanés n'entrent
/// pas en conflit entre eux. Deux comptes peuvent partager un tour, sans autre effet qu'une
/// attente.
struct AccountTurns {
    hasher: std::hash::RandomState,
    turns: [tokio::sync::Mutex<()>; 64],
}

impl AccountTurns {
    fn new() -> Self {
        Self {
            hasher: std::hash::RandomState::new(),
            turns: std::array::from_fn(|_| tokio::sync::Mutex::const_new(())),
        }
    }

    /// Tour du compte, rendu à la fin de l'écriture ; sans compte (module, transfert) : aucun.
    async fn take(
        &self,
        account: Option<&MailRecordId>,
    ) -> Option<tokio::sync::MutexGuard<'_, ()>> {
        use std::hash::BuildHasher as _;
        let hash = self.hasher.hash_one(account?.to_sql());
        let turn = self.turns.get(usize::try_from(hash % 64).ok()?)?;
        Some(turn.lock().await)
    }
}

pub use client::{
    ConnectTarget, Envelope, OpenFailure, RcptPlan, RecipientOutcome, RelayCredentials,
    SmtpConnection, TargetTls, TlsConnectorProvider, TransactionResult,
};
pub use config::{
    DestinationOverride, IpFamily, OutboundConfig, OutboundConfigError, OutboundTls, RelayConfig,
    RelayTls, Timeouts,
};
pub use dispatcher::{OutboundDispatcher, OutboundServices};
pub use local::{LocalMessage, LocalOutcome, LocalRoute};
pub use metrics::{stage_name, ConnectionPolicy, OutboundMetrics};
pub use mx::{is_public, MxHost, MxPlan, ResolveFailure, ResolveReason};
pub use pool::{ConnectionPool, DestinationLimiter, PoolKey, Slot};
pub use prepare::{ArcSealing, Preparation, Preparer, MAX_HEADER_BYTES};
