//! Sessions SurrealDB des personnes : une connexion à part, **sans compte**, sur laquelle l'hôte
//! ouvre la session de chaque personne par son jeton d'accès.
//!
//! Le SDK rejoue sur chaque session clonée tout ce qu'a reçu la session d'origine. Clonée d'une
//! connexion système, la session d'une personne passerait d'abord par le compte Root : lent
//! (mot de passe Root vérifié à chaque fois) et dangereux si la connexion de la personne échoue
//! ensuite. Clonée d'une connexion sans compte, elle n'a aucun droit tant que son jeton n'est
//! pas accepté.
//!
//! Deux barrières :
//! 1. [`PersonSessions::open`] ne rend une session **qu'une fois** son jeton accepté par la
//!    base ; en échec, la session est fermée et rien n'en sort ;
//! 2. sur une base distante, la connexion d'origine n'a aucun droit (vérifié au démarrage et par
//!    `/ready`) : une session dont le rejeu échoue après une coupure n'a pas de droits de repli.
//!
//! Une base embarquée (`mem://`) n'a pas de connexions : un second client y ouvrirait une autre
//! base. La session y est clonée de celle de l'hôte et seule la première barrière la protège.

use crate::{config::DatabaseConfig, HostError};
use lyxal_surreal::normalize_endpoint;
use std::sync::Arc;
use std::time::Duration;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

/// Délai d'ouverture d'une session sur une base embarquée, sans réseau à attendre.
const EMBEDDED_OPEN: Duration = Duration::from_secs(5);

/// Refus d'ouvrir la session d'une personne : aucun détail du jeton.
#[derive(Debug, thiserror::Error)]
pub enum PersonSessionError {
    /// Jeton refusé par la base, ou base injoignable.
    #[error("session de la personne refusée : {0}")]
    Refused(#[from] surrealdb::Error),
    #[error("la base n'a pas ouvert la session de la personne dans le délai")]
    Timeout,
}

/// Connexion sans compte d'où sortent les sessions des personnes. Ne rend jamais cette
/// connexion elle-même ; ses copies la partagent.
#[derive(Clone)]
pub struct PersonSessions {
    origin: Arc<Surreal<Any>>,
    /// Base distante : la connexion d'origine doit rester sans droits.
    remote: bool,
    within: Duration,
}

impl PersonSessions {
    /// Ouvre la connexion sans compte d'une base distante et prouve qu'elle n'a aucun droit :
    /// une base qui sert les invités (`surreal start --allow-guests`) est refusée. SurrealDB n'y
    /// distingue pas un invité de la session système de l'hôte (`$session` et `$auth`
    /// identiques), et `lyxal_auth` accorderait à l'invité tous les droits.
    pub(crate) async fn connect(config: &DatabaseConfig) -> Result<Self, HostError> {
        let within = Duration::from_secs(config.connect_timeout_seconds);
        let opening = async {
            let origin =
                surrealdb::engine::any::connect(normalize_endpoint(&config.endpoint)).await?;
            origin
                .use_ns(config.namespace.as_str())
                .use_db(config.database.as_str())
                .await?;
            Ok::<_, surrealdb::Error>(origin)
        };
        let unproven = |detail: String| HostError::Configuration {
            message: format!(
                "impossible de vérifier que SurrealDB refuse les connexions anonymes : {detail}"
            ),
        };
        let origin = match tokio::time::timeout(within, opening).await {
            Ok(Ok(origin)) => origin,
            Ok(Err(error)) => return Err(unproven(error.to_string())),
            Err(_) => return Err(unproven("délai dépassé".into())),
        };
        let sessions = Self {
            origin: Arc::new(origin),
            remote: true,
            within,
        };
        match sessions.powerless(within).await {
            Ok(true) => Ok(sessions),
            Ok(false) => Err(HostError::Configuration {
                message: "SurrealDB accepte les connexions anonymes (--allow-guests) : interdit, \
                          un invité y aurait les droits de la session système"
                    .into(),
            }),
            // Réseau, coupure, erreur inattendue : rien n'est prouvé, on ne démarre pas
            Err(detail) => Err(unproven(detail)),
        }
    }

    /// Sessions des personnes d'une base **embarquée**, sur le client de l'hôte.
    pub(crate) fn embedded(client: Surreal<Any>) -> Self {
        Self {
            origin: Arc::new(client),
            remote: false,
            within: EMBEDDED_OPEN,
        }
    }

    /// Session neuve au nom du porteur de `token`. Une session qui change de jeton n'existe
    /// pas : un jeton renouvelé ouvre une autre session, sans rien garder de la précédente.
    pub async fn open(&self, token: &str) -> Result<Surreal<Any>, PersonSessionError> {
        let session = Surreal::clone(&self.origin);
        match tokio::time::timeout(self.within, session.authenticate(token.to_string())).await {
            Ok(Ok(_)) => Ok(session),
            Ok(Err(error)) => Err(error.into()),
            Err(_) => Err(PersonSessionError::Timeout),
        }
    }

    /// La connexion répond en moins de `within` et n'a toujours aucun droit. Sans objet pour
    /// une base embarquée.
    pub async fn probe(&self, within: Duration) -> Result<(), String> {
        if !self.remote {
            return Ok(());
        }
        match self.powerless(within).await? {
            true => Ok(()),
            false => Err("la base sert maintenant les connexions anonymes".into()),
        }
    }

    /// `true` : la connexion d'origine se voit refuser toute requête.
    async fn powerless(&self, within: Duration) -> Result<bool, String> {
        let attempt = async { self.origin.query("RETURN 1;").await?.check() };
        match tokio::time::timeout(within, attempt).await {
            Ok(Ok(_)) => Ok(false),
            Ok(Err(error)) if error.is_not_allowed() => Ok(true),
            Ok(Err(error)) => Err(error.to_string()),
            Err(_) => Err("délai dépassé".into()),
        }
    }
}

impl std::fmt::Debug for PersonSessions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersonSessions")
            .field("remote", &self.remote)
            .finish()
    }
}

#[cfg(test)]
#[path = "persons_tests.rs"]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
