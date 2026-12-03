// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur POP3 (plan du lot 9, §6 ; sous-lot 9e) : session des écoutes `pop3` de
//! `lyxal-groupware`, ports 110 (`STLS`) et 995 (TLS implicite).
//!
//! * syntaxe de `lyxal_mail_proto::pop3` (portée de Stalwart `pop3`) ;
//! * `USER` / `PASS` et `AUTH PLAIN` après TLS seulement (`-ERR [SYS/PERM]` avant ; `CAPA` sans
//!   `USER` ni `SASL`), mots de passe d'application vérifiés par l'hôte ([`crate::login`],
//!   permission `mail.mailbox.access`, protocole `pop3` du journal de `lyxal_auth`), trois
//!   échecs puis fermeture ; `APOP` non offert (décision R8) ;
//! * boîte = dossier `INBOX` du compte, photographiée à l'ouverture (UID et tailles par la
//!   projection `size` de `fn::mail_message_keys`, pages de 50 000 ; `pop3.max_messages`
//!   au plus, les plus anciens) ; `UIDL` en `<UIDVALIDITY>.<UID>`, stable d'une session à
//!   l'autre ;
//! * `RETR` et `TOP` : contenu chiffré lu en flux, points bourrés à la volée, mémoire bornée ;
//!   `RETR` pose `\Seen` (`pop3.mark_seen`) ;
//! * `DELE` marque en mémoire, `RSET` rend ; `QUIT` en état de transaction efface les marqués
//!   (`\Deleted` posé puis `fn::mail_message_expunge` par UID, lots de 500 rejoués sur conflit),
//!   les messages effacés ailleurs entre-temps sont ignorés ; aucune autre fin de session
//!   n'efface rien ;
//! * aucun verrou exclusif de la boîte (écart voulu à la RFC 1939 §3, comme Stalwart et
//!   Dovecot) : IMAP et POP3 cohabitent ;
//! * toutes les lectures et écritures au nom de l'utilisateur (`fn::mail_*`, décision I7).
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`pop3/src/{client,session,op}`), sans code
//! repris hors de la syntaxe portée (voir `SOURCES.md`). Aucune réponse ne reprend une donnée
//! du client ; le journal ne porte ni adresse, ni identifiant, ni compte.

mod config;
mod errors;
mod metrics;
mod session;

pub use config::{
    Pop3Config, Pop3ConfigError, DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT, DEFAULT_MAX_MESSAGES,
    MAX_AUTH_FAILURES, WRITE_ATTEMPTS,
};
pub use metrics::Pop3Metrics;

use async_trait::async_trait;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::content::MailContent;
use crate::imap::AccountLimits;
use crate::login::MailAuthenticator;
use crate::net::{MailProtocol, Session, SessionEnd, SessionHandler};
use crate::store::MailStore;
use session::Pop3Session;

/// Services remis par l'hôte à POP3.
pub struct Pop3Services {
    /// Lecture des messages (stockage chiffré de l'hôte), toujours au nom de l'utilisateur.
    pub content: MailContent,
    /// Vérification des mots de passe d'application (celle du nœud, partagée avec le dépôt et
    /// IMAP).
    pub authenticator: Arc<dyn MailAuthenticator>,
    /// Session système de l'hôte : photographie de la boîte lue après le contrôle du titulaire
    /// ([`crate::MailboxGrant`], décision du CTO du 2026-12-03).
    pub system: MailStore,
}

/// Ce que partagent les sessions POP3 d'un nœud.
pub(crate) struct Shared {
    pub(crate) config: Pop3Config,
    pub(crate) content: MailContent,
    pub(crate) authenticator: Arc<dyn MailAuthenticator>,
    pub(crate) system: MailStore,
    pub(crate) accounts: Arc<AccountLimits>,
    pub(crate) metrics: Arc<Pop3Metrics>,
}

/// POP3 (écoutes `protocol = "pop3"`). Clonable : les clones partagent les mesures et les
/// limites par compte.
#[derive(Clone)]
pub struct Pop3Handler {
    shared: Arc<Shared>,
}

impl Pop3Handler {
    /// POP3 sous les réglages `config` (contrôlés ici).
    pub fn new(config: Pop3Config, services: Pop3Services) -> Result<Self, Pop3ConfigError> {
        config.validate()?;
        Ok(Self {
            shared: Arc::new(Shared {
                // Aucune cadence des commandes en POP3 : seul le plafond des connexions compte
                accounts: Arc::new(AccountLimits::new(
                    config.max_connections_per_account,
                    u32::MAX,
                )),
                config,
                content: services.content,
                authenticator: services.authenticator,
                system: services.system,
                metrics: Arc::new(Pop3Metrics::default()),
            }),
        })
    }

    /// Réglages en vigueur.
    pub fn config(&self) -> &Pop3Config {
        &self.shared.config
    }

    /// Mesures de POP3 (aucune adresse, aucun compte, aucun message).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        self.shared.metrics.snapshot()
    }
}

#[async_trait]
impl SessionHandler for Pop3Handler {
    fn protocol(&self) -> MailProtocol {
        MailProtocol::Pop3
    }

    async fn handle(&self, session: Session) -> SessionEnd {
        Pop3Session::new(self.shared.clone(), session).run().await
    }
}
