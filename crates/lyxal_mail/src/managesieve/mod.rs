// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur ManageSieve (plan du lot 10, §4.6 ; sous-lot 10d ; RFC 5804) : session des écoutes
//! `managesieve` de `lyxal-groupware`, port 4190 en `STARTTLS` seulement (décision V11).
//!
//! * syntaxe de `lyxal_mail_proto::managesieve` (portée de Stalwart `managesieve`), littéraux
//!   `{n+}` seulement ;
//! * avant TLS : `CAPABILITY` avec `STARTTLS` et `SASL ""`, `AUTHENTICATE` refusé
//!   `NO (ENCRYPT-NEEDED)` ; après `STARTTLS`, capacités renvoyées d'office ;
//! * `AUTHENTICATE "PLAIN"` (réponse initiale ou défi vide), mots de passe d'application
//!   vérifiés par l'hôte ([`crate::login`], permission `mail.mailbox.access`, protocole
//!   `managesieve` du journal de `lyxal_auth`), trois échecs puis `BYE` ;
//! * `PUTSCRIPT` et `CHECKSCRIPT` : nom mis en forme NFC, script compilé par l'interprète
//!   (`lyxal_mail_proto::sieve`, profil de Lyxal) hors de la boucle asynchrone **avant** toute
//!   écriture (`NO "line N: …"`), puis `fn::mail_sieve_script_put` avec le résumé ;
//!   `OK (WARNINGS)` pour un script qui redirige quand l'organisation refuse les redirections
//!   hors de l'installation ;
//! * littéraux jusqu'à `sieve_max_script_bytes` de l'organisation, mémoire réservée sur le
//!   budget avant lecture ; au-delà : `NO (QUOTA/MAXSIZE)`, littéral lu sans être gardé ;
//! * `HAVESPACE`, `LISTSCRIPTS`, `SETACTIVE` (`""` désactive), `GETSCRIPT`, `DELETESCRIPT`,
//!   `RENAMESCRIPT`, `NOOP`, `UNAUTHENTICATE`, `LOGOUT` ;
//! * toutes les opérations au nom de l'utilisateur, par les fonctions `fn::mail_sieve_*`
//!   (codes `MAIL_*` traduits un par un, plan §9.4) ; 5 connexions par compte et par nœud,
//!   120 commandes par minute et par compte (retard, aucun refus).
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`managesieve/src/{core,op}`), sans code
//! repris hors de la syntaxe portée (voir `SOURCES.md`). Le journal ne porte ni adresse, ni
//! identifiant, ni compte, ni nom ou texte de script.

mod config;
mod errors;
mod metrics;
mod session;

pub use config::{
    ManageSieveConfig, ManageSieveConfigError, DEFAULT_COMMANDS_PER_MINUTE_PER_ACCOUNT,
    DEFAULT_MAX_CONNECTIONS_PER_ACCOUNT, MAX_AUTH_FAILURES,
};
pub use metrics::ManageSieveMetrics;

use async_trait::async_trait;
use lyxal_mail_proto::sieve::Profile;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::imap::AccountLimits;
use crate::login::MailAuthenticator;
use crate::net::{MailProtocol, Session, SessionEnd, SessionHandler};
use session::ManageSieveSession;

/// Services remis par l'hôte à ManageSieve.
pub struct ManageSieveServices {
    /// Vérification des mots de passe d'application (celle du nœud, partagée avec le dépôt,
    /// IMAP et POP3).
    pub authenticator: Arc<dyn MailAuthenticator>,
}

/// Ce que partagent les sessions ManageSieve d'un nœud.
pub(crate) struct Shared {
    pub(crate) authenticator: Arc<dyn MailAuthenticator>,
    pub(crate) accounts: Arc<AccountLimits>,
    pub(crate) metrics: Arc<ManageSieveMetrics>,
    /// Extensions permises (compilation et capacité `SIEVE`).
    pub(crate) profile: Profile,
    pub(crate) extensions: Vec<String>,
}

/// ManageSieve (écoutes `protocol = "managesieve"`). Clonable : les clones partagent les
/// mesures et les limites par compte.
#[derive(Clone)]
pub struct ManageSieveHandler {
    config: ManageSieveConfig,
    shared: Arc<Shared>,
}

impl ManageSieveHandler {
    /// ManageSieve sous les réglages `config` (contrôlés ici).
    pub fn new(
        config: ManageSieveConfig,
        services: ManageSieveServices,
    ) -> Result<Self, ManageSieveConfigError> {
        config.validate()?;
        let profile = Profile::lyxal();
        let extensions = profile.extensions();
        Ok(Self {
            shared: Arc::new(Shared {
                authenticator: services.authenticator,
                accounts: Arc::new(AccountLimits::new(
                    config.max_connections_per_account,
                    config.commands_per_minute_per_account,
                )),
                metrics: Arc::new(ManageSieveMetrics::default()),
                profile,
                extensions,
            }),
            config,
        })
    }

    /// Réglages en vigueur.
    pub fn config(&self) -> &ManageSieveConfig {
        &self.config
    }

    /// Mesures de ManageSieve (aucune adresse, aucun compte, aucun script).
    pub fn snapshot(&self) -> BTreeMap<String, u64> {
        self.shared.metrics.snapshot()
    }
}

#[async_trait]
impl SessionHandler for ManageSieveHandler {
    fn protocol(&self) -> MailProtocol {
        MailProtocol::ManageSieve
    }

    async fn handle(&self, session: Session) -> SessionEnd {
        ManageSieveSession::new(self.shared.clone(), session)
            .run()
            .await
    }
}
