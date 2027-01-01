//! Sessions SurrealDB des personnes : des connexions à part, **sans compte**, sur lesquelles
//! l'hôte ouvre la session de chaque personne par son jeton d'accès.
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
//! 2. sur une base distante, une connexion d'origine n'a aucun droit (vérifié à son ouverture et
//!    par `/ready`) : une session dont le rejeu échoue après une coupure n'a pas de droits de
//!    repli.
//!
//! SurrealDB accepte 256 sessions par connexion. L'hôte ouvre donc plusieurs connexions, au
//! besoin, et tient lui-même le compte : chaque [`PersonSession`] porte sa place, rendue quand sa
//! dernière copie est libérée. Sans place libre, l'ouverture est refusée tout de suite
//! ([`PersonSessionError::Full`]).
//!
//! Une connexion coupée est rouverte par le SDK, qui y rejoue ses sessions. Une connexion muette
//! ne reçoit plus de session neuve, puis est remplacée ([`PersonSessionsWorker`]).
//!
//! Une base embarquée (`mem://`) n'a pas de connexions : un second client y ouvrirait une autre
//! base. La session y est clonée de celle de l'hôte, sans plafond, et seule la première barrière
//! la protège.

use crate::{config::DatabaseConfig, HostError};
use async_trait::async_trait;
use lyxal_runtime::types::ModuleId;
use lyxal_runtime::worker::{
    LyxalWorker, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
};
use lyxal_runtime::RuntimeError;
use lyxal_surreal::{normalize_endpoint, SurrealPool};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;
use tokio::task::JoinSet;
use tokio::time::Instant;

/// Délai d'ouverture d'une session sur une base embarquée, sans réseau à attendre.
const EMBEDDED_OPEN: Duration = Duration::from_secs(5);
/// Intervalle entre deux sondes des connexions, et délai de leur réponse.
const UPKEEP: Duration = Duration::from_secs(10);
const UPKEEP_ANSWER: Duration = Duration::from_secs(5);
/// Sondes de suite sans réponse avant de remplacer une connexion.
const MUTE_PROBES: u32 = 3;
/// Part des places prises à partir de laquelle la santé est « dégradée », en pour cent : il reste
/// un cinquième des places pour agir avant le premier refus.
const CROWDED_PERCENT: usize = 80;
/// Durée pendant laquelle un refus garde la santé « dégradée ».
const REFUSAL_REMEMBERED: Duration = Duration::from_secs(5 * 60);

/// Refus d'ouvrir la session d'une personne : aucun détail du jeton.
#[derive(Debug, thiserror::Error)]
pub enum PersonSessionError {
    /// Jeton refusé par la base.
    #[error("session de la personne refusée : {0}")]
    Refused(surrealdb::Error),
    /// Base injoignable, ou connexion coupée pendant l'ouverture.
    #[error("connexion des sessions des personnes indisponible : {0}")]
    Unavailable(String),
    #[error("la base n'a pas ouvert la session de la personne dans le délai")]
    Timeout,
    /// Toutes les places sont prises sur toutes les connexions permises.
    #[error("toutes les places des sessions des personnes sont prises")]
    Full,
}

/// Connexion sans compte d'où sortent des sessions.
struct Link {
    origin: Surreal<Any>,
    /// Places prises. Augmenté sous le verrou des connexions seulement.
    used: AtomicUsize,
    /// Dernière réponse en échec : pas de session neuve tant qu'une autre connexion peut servir.
    suspect: AtomicBool,
    /// Sondes de suite sans réponse.
    mute: AtomicU32,
    /// Remplacée : ses sessions sont à rouvrir.
    lost: AtomicBool,
}

impl Link {
    fn new(origin: Surreal<Any>) -> Arc<Self> {
        Arc::new(Self {
            origin,
            used: AtomicUsize::new(0),
            suspect: AtomicBool::new(false),
            mute: AtomicU32::new(0),
            lost: AtomicBool::new(false),
        })
    }

    fn used(&self) -> usize {
        self.used.load(Ordering::Acquire)
    }

    fn suspect(&self) -> bool {
        self.suspect.load(Ordering::Relaxed)
    }

    fn answered(&self) {
        self.suspect.store(false, Ordering::Relaxed);
        self.mute.store(0, Ordering::Relaxed);
    }

    /// `true` : la connexion se voit refuser toute requête.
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

/// Place d'une session sur sa connexion, rendue à la libération.
struct Place(Arc<Link>);

impl Drop for Place {
    fn drop(&mut self) {
        self.0.used.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Session d'une personne et sa place. Ses copies, et les stores qui la reçoivent, partagent la
/// même session de la base : la place est rendue avec la dernière.
///
/// Ne pas cloner le client lui-même (`Surreal::clone`) : ce serait une session de plus, hors du
/// compte.
#[derive(Clone)]
pub struct PersonSession {
    client: SurrealPool,
    place: Arc<Place>,
}

impl PersonSession {
    /// Client au nom de la personne.
    pub fn client(&self) -> &Surreal<Any> {
        self.client.fixed()
    }

    /// Vrai si la connexion de cette session a été remplacée : en ouvrir une autre.
    pub fn is_lost(&self) -> bool {
        self.place.0.lost.load(Ordering::Relaxed)
    }
}

impl From<PersonSession> for SurrealPool {
    fn from(session: PersonSession) -> Self {
        session.client
    }
}

impl std::fmt::Debug for PersonSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PersonSession")
    }
}

/// D'où viennent les connexions.
enum Source {
    Embedded,
    Remote(DatabaseConfig),
}

struct Shared {
    source: Source,
    /// Délai d'une ouverture, connexion neuve comprise.
    within: Duration,
    per_link: usize,
    max_links: usize,
    links: Mutex<Vec<Arc<Link>>>,
    /// Une connexion neuve à la fois.
    opening: tokio::sync::Mutex<()>,
    opened: AtomicU64,
    refused: AtomicU64,
    replaced: AtomicU64,
    last_refusal: Mutex<Option<Instant>>,
}

/// Connexions sans compte d'où sortent les sessions des personnes. Ne rend jamais une de ces
/// connexions elle-même ; ses copies les partagent.
#[derive(Clone)]
pub struct PersonSessions {
    shared: Arc<Shared>,
}

/// Sessions des personnes de ce nœud, pour `/metrics`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PersonSessionsSnapshot {
    /// Connexions ouvertes, et leur nombre permis.
    pub connections: usize,
    pub connections_max: usize,
    /// Places prises, et leur nombre sur toutes les connexions permises (absent : sans plafond,
    /// base embarquée).
    pub sessions: usize,
    pub sessions_max: Option<usize>,
    /// Depuis le démarrage : sessions ouvertes, refus faute de place, connexions remplacées.
    pub opened: u64,
    pub refused: u64,
    pub connections_replaced: u64,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl PersonSessions {
    /// Ouvre la première connexion sans compte d'une base distante et prouve qu'elle n'a aucun
    /// droit : une base qui sert les invités (`surreal start --allow-guests`) est refusée.
    /// SurrealDB n'y distingue pas un invité de la session système de l'hôte (`$session` et
    /// `$auth` identiques), et `lyxal_auth` accorderait à l'invité tous les droits.
    pub(crate) async fn connect(config: &DatabaseConfig) -> Result<Self, HostError> {
        let sessions = Self::new(
            Source::Remote(config.clone()),
            Duration::from_secs(config.connect_timeout_seconds),
            config.person_sessions.get(),
            config.person_connections.get(),
        );
        // Réseau, coupure, erreur inattendue : rien n'est prouvé, on ne démarre pas
        let link = sessions.link(config).await;
        let link = link.map_err(|message| HostError::Configuration { message })?;
        locked(&sessions.shared.links).push(link);
        Ok(sessions)
    }

    /// Sessions des personnes d'une base **embarquée**, sur le client de l'hôte.
    pub(crate) fn embedded(client: Surreal<Any>) -> Self {
        let sessions = Self::new(Source::Embedded, EMBEDDED_OPEN, usize::MAX, 1);
        locked(&sessions.shared.links).push(Link::new(client));
        sessions
    }

    fn new(source: Source, within: Duration, per_link: usize, max_links: usize) -> Self {
        Self {
            shared: Arc::new(Shared {
                source,
                within,
                per_link,
                max_links,
                links: Mutex::default(),
                opening: tokio::sync::Mutex::default(),
                opened: AtomicU64::new(0),
                refused: AtomicU64::new(0),
                replaced: AtomicU64::new(0),
                last_refusal: Mutex::default(),
            }),
        }
    }

    /// Connexion neuve, prouvée sans droits.
    async fn link(&self, config: &DatabaseConfig) -> Result<Arc<Link>, String> {
        let unproven = |detail: String| {
            format!(
                "impossible de vérifier que SurrealDB refuse les connexions anonymes : {detail}"
            )
        };
        let opening = async {
            let origin =
                surrealdb::engine::any::connect(normalize_endpoint(&config.endpoint)).await?;
            origin
                .use_ns(config.namespace.as_str())
                .use_db(config.database.as_str())
                .await?;
            Ok::<_, surrealdb::Error>(Link::new(origin))
        };
        let within = self.shared.within;
        let link = match tokio::time::timeout(within, opening).await {
            Ok(Ok(link)) => link,
            Ok(Err(error)) => return Err(unproven(error.to_string())),
            Err(_) => return Err(unproven("délai dépassé".into())),
        };
        match link.powerless(within).await {
            Ok(true) => Ok(link),
            Ok(false) => Err(
                "SurrealDB accepte les connexions anonymes (--allow-guests) : interdit, un \
                 invité y aurait les droits de la session système"
                    .into(),
            ),
            Err(detail) => Err(unproven(detail)),
        }
    }

    /// Session neuve au nom du porteur de `token`. Une session qui change de jeton n'existe
    /// pas : un jeton renouvelé ouvre une autre session, sans rien garder de la précédente.
    ///
    /// Une connexion qui échoue est écartée et une autre essayée une fois, dans le même délai.
    pub async fn open(&self, token: &str) -> Result<PersonSession, PersonSessionError> {
        let end = Instant::now() + self.shared.within;
        let mut failure = PersonSessionError::Timeout;
        for last in [false, true] {
            // Tout le délai restant : abandonner, c'est perdre la connexion qui s'ouvre
            let Ok(place) = tokio::time::timeout_at(end, self.place()).await else {
                break;
            };
            let place = place?;
            // Le premier jeton présenté laisse la moitié du reste à un second essai
            let now = Instant::now();
            let left = end.saturating_duration_since(now);
            let deadline = if last { end } else { now + left / 2 };
            // Libéré avant sa place en cas d'échec ou d'abandon
            let client = Surreal::clone(&place.0.origin);
            let attempt = client.authenticate(token.to_string());
            match tokio::time::timeout_at(deadline, attempt).await {
                Ok(Ok(_)) => {
                    place.0.answered();
                    self.shared.opened.fetch_add(1, Ordering::Relaxed);
                    let place = Arc::new(place);
                    let client = SurrealPool::holding(client, place.clone());
                    return Ok(PersonSession { client, place });
                }
                Ok(Err(error)) if !error.is_connection() => {
                    return Err(PersonSessionError::Refused(error));
                }
                Ok(Err(error)) => failure = PersonSessionError::Unavailable(error.to_string()),
                Err(_) => failure = PersonSessionError::Timeout,
            }
            place.0.suspect.store(true, Ordering::Relaxed);
        }
        Err(failure)
    }

    /// Place sur la connexion la moins chargée, ou sur une connexion neuve.
    async fn place(&self) -> Result<Place, PersonSessionError> {
        if let Some(place) = self.free(false) {
            return Ok(place);
        }
        // Dans sa propre tâche : un client qui cesse d'avancer ne retient pas le verrou de tous
        let mut opening = JoinSet::new();
        let persons = self.clone();
        opening.spawn(async move { persons.place_on_new_link().await });
        match opening.join_next().await {
            Some(Ok(place)) => place,
            Some(Err(error)) => Err(PersonSessionError::Unavailable(error.to_string())),
            None => Err(PersonSessionError::Timeout),
        }
    }

    async fn place_on_new_link(&self) -> Result<Place, PersonSessionError> {
        let _opening = self.shared.opening.lock().await;
        if let Some(place) = self.free(false) {
            return Ok(place);
        }
        if let Source::Remote(config) = &self.shared.source {
            if locked(&self.shared.links).len() < self.shared.max_links {
                match self.link(config).await {
                    Ok(link) => {
                        let place = self.take(&link);
                        let mut links = locked(&self.shared.links);
                        links.push(link);
                        tracing::info!(
                            connections = links.len(),
                            "connexion de plus pour les sessions des personnes"
                        );
                        return Ok(place);
                    }
                    Err(error) => {
                        tracing::warn!(%error, "connexion des sessions des personnes non ouverte");
                        return self
                            .free(true)
                            .ok_or(PersonSessionError::Unavailable(error));
                    }
                }
            }
        }
        self.free(true).ok_or_else(|| {
            self.shared.refused.fetch_add(1, Ordering::Relaxed);
            *locked(&self.shared.last_refusal) = Some(Instant::now());
            PersonSessionError::Full
        })
    }

    /// Place sur la connexion ouverte la moins chargée ; `suspect` : même si elle ne répondait
    /// plus.
    fn free(&self, suspect: bool) -> Option<Place> {
        let links = locked(&self.shared.links);
        let usable = links
            .iter()
            .filter(|link| link.used() < self.shared.per_link && (suspect || !link.suspect()));
        let link = usable.min_by_key(|link| (link.suspect(), link.used()))?;
        Some(self.take(link))
    }

    /// Prend une place : sous le verrou des connexions, ou sur une connexion pas encore partagée.
    fn take(&self, link: &Arc<Link>) -> Place {
        link.used.fetch_add(1, Ordering::AcqRel);
        Place(link.clone())
    }

    /// Une connexion au moins répond en moins de `within`, et aucune n'a de droits. Sans objet
    /// pour une base embarquée.
    pub async fn probe(&self, within: Duration) -> Result<(), String> {
        let mut failure = None;
        let mut answered = false;
        for (_, answer) in self.answers(within).await {
            match answer {
                Ok(true) => answered = true,
                Ok(false) => return Err("la base sert maintenant les connexions anonymes".into()),
                Err(error) => failure = failure.or(Some(error)),
            }
        }
        match failure {
            Some(error) if !answered => Err(error),
            _ => Ok(()),
        }
    }

    /// Réponse de chaque connexion d'une base distante, toutes sondées en même temps.
    async fn answers(&self, within: Duration) -> Vec<(Arc<Link>, Result<bool, String>)> {
        if matches!(self.shared.source, Source::Embedded) {
            return Vec::new();
        }
        let mut probes = JoinSet::new();
        for link in locked(&self.shared.links).iter().cloned() {
            probes.spawn(async move {
                let answer = link.powerless(within).await;
                (link, answer)
            });
        }
        probes.join_all().await
    }

    /// Sonde chaque connexion : remplace celles qui ne répondent plus, ferme une connexion vide
    /// devenue inutile.
    async fn upkeep(&self, within: Duration) {
        for (link, answer) in self.answers(within).await {
            if answer == Ok(true) {
                link.answered();
                continue;
            }
            link.suspect.store(true, Ordering::Relaxed);
            let mute = link.mute.fetch_add(1, Ordering::Relaxed) + 1;
            tracing::warn!(
                mute,
                sessions = link.used(),
                "connexion des sessions des personnes muette"
            );
            if mute >= MUTE_PROBES {
                self.replace(&link).await;
            }
        }
        self.shrink();
    }

    /// Remplace `lost` par une connexion neuve. Si la base entière est en panne, la neuve ne
    /// s'ouvre pas et `lost` reste : le SDK la rouvrira, ses sessions avec elle.
    async fn replace(&self, lost: &Arc<Link>) {
        let Source::Remote(config) = &self.shared.source else {
            return;
        };
        let link = match self.link(config).await {
            Ok(link) => link,
            Err(error) => {
                tracing::warn!(%error, "connexion des sessions des personnes non remplacée");
                return;
            }
        };
        let mut links = locked(&self.shared.links);
        if let Some(slot) = links.iter_mut().find(|link| Arc::ptr_eq(link, lost)) {
            *slot = link;
            lost.lost.store(true, Ordering::Relaxed);
            self.shared.replaced.fetch_add(1, Ordering::Relaxed);
            tracing::warn!(
                sessions = lost.used(),
                "connexion des sessions des personnes remplacée"
            );
        }
    }

    /// Ferme une connexion vide si les autres gardent la moitié de leurs places libres.
    fn shrink(&self) {
        let mut links = locked(&self.shared.links);
        let used: usize = links.iter().map(|link| link.used()).sum();
        let left = (links.len().saturating_sub(1)).saturating_mul(self.shared.per_link);
        if left > 0 && used.saturating_mul(2) <= left {
            if let Some(empty) = links.iter().rposition(|link| link.used() == 0) {
                links.remove(empty);
            }
        }
    }

    pub fn snapshot(&self) -> PersonSessionsSnapshot {
        let shared = &self.shared;
        let links = locked(&shared.links);
        PersonSessionsSnapshot {
            connections: links.len(),
            connections_max: shared.max_links,
            sessions: links.iter().map(|link| link.used()).sum(),
            sessions_max: match shared.source {
                Source::Embedded => None,
                Source::Remote(_) => Some(shared.per_link.saturating_mul(shared.max_links)),
            },
            opened: shared.opened.load(Ordering::Relaxed),
            refused: shared.refused.load(Ordering::Relaxed),
            connections_replaced: shared.replaced.load(Ordering::Relaxed),
        }
    }

    /// Places bientôt toutes prises, ou refus récent : la raison, pour la santé de l'hôte.
    pub fn crowded(&self) -> Option<String> {
        let now = self.snapshot();
        let max = now.sessions_max?;
        let refused = locked(&self.shared.last_refusal)
            .is_some_and(|refusal| refusal.elapsed() < REFUSAL_REMEMBERED);
        let near = now.sessions.saturating_mul(100) >= max.saturating_mul(CROWDED_PERCENT);
        (near || refused).then(|| {
            format!(
                "sessions des personnes : {} places prises sur {max}, {} refus",
                now.sessions, now.refused
            )
        })
    }
}

impl std::fmt::Debug for PersonSessions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersonSessions")
            .field("snapshot", &self.snapshot())
            .finish()
    }
}

/// Worker `<module>:person_sessions` : sonde les connexions des personnes toutes les 10 secondes
/// et remplace celles qui ne répondent plus.
pub struct PersonSessionsWorker {
    descriptor: WorkerDescriptor,
    persons: PersonSessions,
}

impl PersonSessionsWorker {
    /// `module` : module installé par l'hôte, avec lequel le worker démarre et s'arrête.
    pub fn new(module: ModuleId, persons: PersonSessions) -> Result<Self, RuntimeError> {
        let name = "person_sessions";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Connexions à la base des sessions des personnes")
            // Arrêté, les connexions en place servent toujours
            .with_criticality(WorkerCriticality::Optional);
        Ok(Self {
            descriptor,
            persons,
        })
    }
}

#[async_trait]
impl LyxalWorker for PersonSessionsWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        loop {
            tokio::select! {
                () = ctx.cancellation.cancelled() => return Ok(()),
                () = tokio::time::sleep(UPKEEP) => {}
            }
            tokio::select! {
                () = ctx.cancellation.cancelled() => return Ok(()),
                () = self.persons.upkeep(UPKEEP_ANSWER) => {}
            }
        }
    }
}

#[cfg(test)]
#[path = "persons_tests.rs"]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
