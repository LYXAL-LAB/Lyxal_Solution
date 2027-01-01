//! Connexions de l'hôte à SurrealDB : pool de connexions de `lyxal_surreal` sous la session
//! système, chaque connexion sondée (`SurrealPool::probe`), et connexions sans compte des
//! sessions des personnes ([`PersonSessions`]), qui refusent une base ouverte aux invités.

use crate::persons::PersonSessions;
use crate::{config::DatabaseConfig, HostError};
use lyxal_surreal::{is_embedded_endpoint, RootCredentials, SurrealConnectOptions, SurrealPool};
use std::ops::Deref;
use std::time::Duration;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

/// Connexions de l'hôte. Se lit comme le pool de sa **session système** : `[database]
/// connections` connexions ouvertes sous les mêmes identifiants (une seule pour une base
/// embarquée). Les stores de la session système reçoivent le pool ; ce qui tient à une connexion
/// (requête `LIVE`, installation, moteur du runtime) prend sa connexion fixe
/// (`SurrealPool::fixed`). La session d'une personne vient de [`Database::persons`], jamais du
/// pool.
#[derive(Clone, Debug)]
pub struct Database {
    system: SurrealPool,
    persons: PersonSessions,
}

impl Database {
    #[cfg(test)]
    pub(crate) fn of(system: SurrealPool, persons: PersonSessions) -> Self {
        Self { system, persons }
    }

    /// Sessions des personnes.
    pub fn persons(&self) -> &PersonSessions {
        &self.persons
    }
}

impl Deref for Database {
    type Target = SurrealPool;

    fn deref(&self) -> &SurrealPool {
        &self.system
    }
}

impl From<Database> for SurrealPool {
    fn from(database: Database) -> Self {
        database.system
    }
}

/// Client unique d'une base **embarquée** (essais). Une base distante s'ouvre par
/// [`connect_database`], qui donne aux personnes leurs propres connexions.
impl From<Surreal<Any>> for Database {
    fn from(client: Surreal<Any>) -> Self {
        Self {
            persons: PersonSessions::embedded(client.clone()),
            system: client.into(),
        }
    }
}

/// Ouvre les connexions de la session système par `lyxal_surreal` (schémas d'URL, identifiants
/// Root, délai, namespace et base), vérifie que chacune répond à la sonde (une connexion muette
/// au démarrage arrête l'hôte), puis ouvre la première connexion sans compte des personnes.
pub async fn connect_database(config: &DatabaseConfig) -> Result<Database, HostError> {
    let credentials = match (&config.username, &config.password) {
        (Some(username), Some(password)) => Some(RootCredentials::new(
            username.clone(),
            password.to_secret()?,
        )),
        _ => None,
    };
    let within = Duration::from_secs(config.connect_timeout_seconds);
    let system = SurrealPool::connect(
        &SurrealConnectOptions {
            endpoint: config.endpoint.clone(),
            credentials,
            namespace: config.namespace.clone(),
            database: config.database.clone(),
            connect_timeout: within,
        },
        config.connections,
    )
    .await
    .map_err(|error| HostError::Database {
        message: error.to_string(),
    })?;

    let state = system.probe(within).await;
    if !state.complete() {
        return Err(HostError::Database {
            message: format!(
                "{} connexion(s) sur {} répondent à la sonde SurrealDB : {}",
                state.responding,
                state.clients,
                state.error.as_deref().unwrap_or("aucun détail")
            ),
        });
    }
    let persons = if is_embedded_endpoint(&config.endpoint) {
        PersonSessions::embedded(system.fixed().clone())
    } else {
        PersonSessions::connect(config).await?
    };
    Ok(Database { system, persons })
}
