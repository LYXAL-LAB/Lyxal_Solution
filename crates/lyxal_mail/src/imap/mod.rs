// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur IMAP (plan du lot 8 ; sous-lot 8c) : session des écoutes `imap` de
//! `lyxal-groupware`, ports 143 (STARTTLS) et 993 (TLS implicite).
//!
//! * syntaxe de `lyxal_mail_proto::imap` (portée de Stalwart `imap-proto`, sous-lot 8a) ;
//! * IMAP4rev2 et IMAP4rev1 (décisions I2, I20) ;
//! * `LOGIN` et `AUTHENTICATE PLAIN` après TLS seulement (`LOGINDISABLED` avant), mots de passe
//!   d'application vérifiés par l'hôte ([`crate::login`], permission `mail.mailbox.access`),
//!   trois échecs puis `* BYE` (décision I5) ;
//! * toutes les lectures et écritures de la boîte par les fonctions `fn::mail_*` **au nom de
//!   l'utilisateur** (décision I7) : la règle de lecture par fiche, `fn::mail_can` et le niveau
//!   d'assurance s'appliquent dans la base, aucune table n'est lue directement ;
//! * numéros de séquence dans un ensemble compressé par session ([`selected`], décision I8) ;
//! * dossiers, `SELECT`/`EXAMINE`, `FETCH` (métadonnées en base, octets par plage du fichier
//!   chiffré, `ENVELOPE` et `BODYSTRUCTURE` sans lire le fichier), `STORE`, `COPY`, `MOVE`,
//!   `EXPUNGE`, `APPEND` (sans antivirus, décision I25), quota, `ID`, `ENABLE` ; limites, délais
//!   et mémoire de la section `[imap]` ([`ImapConfig`]) ;
//! * synchronisation rapide (`CONDSTORE`, `QRESYNC`, RFC 7162 ; sous-lot 8d) : `MODSEQ`,
//!   `CHANGEDSINCE`, `UNCHANGEDSINCE` et `MODIFIED`, `VANISHED`, `SELECT … (QRESYNC …)`, repli
//!   quand les pierres tombales sont purgées ;
//! * veille (`IDLE`, RFC 2177 ; sous-lot 8d) et notifications des changements faits par les
//!   autres sessions et les remises, sur n'importe quel nœud ([`idle`] : une requête `LIVE
//!   SELECT` par nœud, répartie en mémoire, repli par relecture toutes les 30 s).
//!
//! Hors du sous-lot 8d : `SEARCH` (8e) ; sa capacité étendue n'est pas annoncée.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`imap/src/{core,op}`) et de Mox
//! (`imapserver/server.go`), sans code repris hors de la lecture des sections (voir
//! `SOURCES.md`).

mod config;
pub(crate) mod errors;
pub mod idle;
mod metrics;
mod selected;
mod session;
pub(crate) mod structure;

pub use config::{
    ImapConfig, ImapConfigError, DEFAULT_AUTHENTICATED_TIMEOUT,
    DEFAULT_COMMANDS_PER_MINUTE_PER_ACCOUNT, DEFAULT_FETCH_BATCH, DEFAULT_IDLE_KEEPALIVE,
    DEFAULT_IDLE_TIMEOUT, DEFAULT_MAX_AUTH_FAILURES, DEFAULT_MAX_BINARY_BYTES,
    DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT, DEFAULT_MAX_COPY_MESSAGES, DEFAULT_MAX_SELECTED_MESSAGES,
    DEFAULT_NOTIFY_COALESCE, DEFAULT_UNAUTHENTICATED_TIMEOUT, DEFAULT_WRITE_ATTEMPTS,
};
pub use idle::{ChangeHub, ChangeHubSettings, ChangeSubscription, ImapChangesWorker};
pub use metrics::ImapMetrics;

use async_trait::async_trait;
use lyxal_mail_proto::imap::ImapLimits;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::content::MailContent;
use crate::ingest::MailIngest;
use crate::login::MailAuthenticator;
use crate::net::{MailProtocol, MemoryBudget, Session, SessionEnd, SessionHandler};
use crate::search::SearchIndex;
use session::ImapSession;

/// Services remis par l'hôte à IMAP.
pub struct ImapServices {
    /// Lecture des messages (stockage chiffré de l'hôte), toujours au nom de l'utilisateur.
    pub content: MailContent,
    /// Dépôt des messages (`APPEND`), au nom de l'utilisateur.
    pub ingest: MailIngest,
    /// Budget mémoire des connexions du nœud (classe « lecture » pour les vues et les réponses,
    /// « messages reçus » pour `APPEND`).
    pub budget: MemoryBudget,
    /// Vérification des mots de passe d'application (celle du nœud, partagée avec le dépôt).
    pub authenticator: Arc<dyn MailAuthenticator>,
    /// Notifications des changements des comptes (hub du nœud, alimenté par
    /// [`ImapChangesWorker`] ; sans worker, les sessions en veille relisent toutes les 30 s).
    pub changes: ChangeHub,
    /// Index plein texte du nœud (lot 9) : `BODY`, `TEXT`, `HEADER`, `SUBJECT`, `FROM`, `TO`,
    /// `CC`, `BCC` cherchés par l'index, contenus pas encore indexés vérifiés par la session.
    /// Absent : lecture bornée du texte des messages (lot 8).
    pub search: Option<SearchIndex>,
}

/// Ce que partagent les sessions IMAP d'un nœud.
pub(crate) struct Shared {
    pub(crate) config: ImapConfig,
    pub(crate) limits: ImapLimits,
    pub(crate) content: MailContent,
    pub(crate) ingest: MailIngest,
    pub(crate) budget: MemoryBudget,
    pub(crate) authenticator: Arc<dyn MailAuthenticator>,
    pub(crate) accounts: Arc<AccountLimits>,
    pub(crate) metrics: Arc<ImapMetrics>,
    pub(crate) changes: ChangeHub,
    pub(crate) search: Option<SearchIndex>,
}

/// IMAP (écoutes `protocol = "imap"`). Clonable : les clones partagent les mesures et les
/// limites par compte.
#[derive(Clone)]
pub struct ImapHandler {
    shared: Arc<Shared>,
}

impl ImapHandler {
    /// IMAP sous les réglages `config` (contrôlés ici).
    pub fn new(config: ImapConfig, services: ImapServices) -> Result<Self, ImapConfigError> {
        config.validate()?;
        let limits = config.syntax_limits()?;
        Ok(Self {
            shared: Arc::new(Shared {
                accounts: Arc::new(AccountLimits::new(
                    config.max_connections_per_account,
                    config.commands_per_minute_per_account,
                )),
                config,
                limits,
                content: services.content,
                ingest: services.ingest,
                budget: services.budget,
                authenticator: services.authenticator,
                changes: services.changes,
                search: services.search,
                metrics: Arc::new(ImapMetrics::default()),
            }),
        })
    }

    /// Réglages en vigueur.
    pub fn config(&self) -> &ImapConfig {
        &self.shared.config
    }

    /// Hub des notifications du nœud.
    pub fn changes(&self) -> &ChangeHub {
        &self.shared.changes
    }

    /// Mesures d'IMAP et du hub des notifications (aucune adresse, aucun compte, aucun
    /// dossier).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        let mut values = self.shared.metrics.snapshot();
        values.extend(self.shared.changes.snapshot());
        values
    }
}

#[async_trait]
impl SessionHandler for ImapHandler {
    fn protocol(&self) -> MailProtocol {
        MailProtocol::Imap
    }

    async fn handle(&self, session: Session) -> SessionEnd {
        ImapSession::new(self.shared.clone(), session).run().await
    }
}

/// Fenêtre de la cadence des commandes par compte.
const COMMAND_WINDOW: Duration = Duration::from_secs(60);

#[derive(Debug)]
struct AccountEntry {
    connections: u32,
    window_start: Instant,
    commands: u32,
}

/// Connexions et cadence des commandes par compte, sur ce nœud (décision I31 ; sur plusieurs
/// nœuds, les limites s'additionnent).
pub(crate) struct AccountLimits {
    max_connections: u32,
    commands_per_window: u32,
    entries: Mutex<HashMap<String, AccountEntry>>,
}

impl AccountLimits {
    pub(crate) fn new(max_connections: u32, commands_per_window: u32) -> Self {
        Self {
            max_connections,
            commands_per_window,
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// Réserve une connexion du compte ; `None` au plafond.
    pub(crate) fn acquire(self: &Arc<Self>, account: &str) -> Option<AccountGuard> {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = entries
            .entry(account.to_string())
            .or_insert_with(|| AccountEntry {
                connections: 0,
                window_start: Instant::now(),
                commands: 0,
            });
        if entry.connections >= self.max_connections {
            if entry.connections == 0 {
                entries.remove(account);
            }
            return None;
        }
        entry.connections += 1;
        Some(AccountGuard {
            limits: self.clone(),
            account: account.to_string(),
        })
    }

    /// Compte une commande du compte ; rend le retard à appliquer au-delà de la cadence.
    pub(crate) fn command(&self, account: &str) -> Option<Duration> {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = entries.get_mut(account)?;
        let now = Instant::now();
        if now.duration_since(entry.window_start) >= COMMAND_WINDOW {
            entry.window_start = now;
            entry.commands = 0;
        }
        entry.commands = entry.commands.saturating_add(1);
        (entry.commands > self.commands_per_window)
            .then(|| (entry.window_start + COMMAND_WINDOW).saturating_duration_since(now))
    }

    fn release(&self, account: &str) {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = entries.get_mut(account) {
            entry.connections = entry.connections.saturating_sub(1);
            if entry.connections == 0 {
                entries.remove(account);
            }
        }
    }
}

/// Connexion réservée d'un compte, rendue à la libération.
pub(crate) struct AccountGuard {
    limits: Arc<AccountLimits>,
    account: String,
}

impl AccountGuard {
    /// Compte réservé.
    pub(crate) fn account(&self) -> &str {
        &self.account
    }
}

impl Drop for AccountGuard {
    fn drop(&mut self) {
        self.limits.release(&self.account);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn account_connections_are_capped_and_released() {
        let limits = Arc::new(AccountLimits::new(2, 3));
        let first = limits.acquire("a").expect("première");
        let second = limits.acquire("a").expect("deuxième");
        assert!(limits.acquire("a").is_none());
        assert!(limits.acquire("b").is_some());
        drop(first);
        let third = limits.acquire("a").expect("place rendue");
        assert_eq!(third.account(), "a");
        // Cadence : la quatrième commande de la fenêtre est retardée
        for _ in 0..3 {
            assert!(limits.command("a").is_none());
        }
        assert!(limits.command("a").is_some());
        drop((second, third));
        assert!(limits
            .entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty());
    }
}
