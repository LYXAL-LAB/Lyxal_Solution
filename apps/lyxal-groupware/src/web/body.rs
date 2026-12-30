// SPDX-License-Identifier: AGPL-3.0-only

//! Corps des requêtes et des réponses, dans le budget mémoire du nœud.
//!
//! Une requête est réservée **avant** d'être lue. Une réponse qui tient dans un morceau part
//! entière, avec sa longueur ; une plus grande est remise au fur et à mesure que la connexion la
//! demande.
//!
//! Un client peut garder sa connexion ouverte sans plus lire **une** réponse (HTTP/2) : la
//! connexion ne demande alors plus rien, et aucun délai d'écriture ne court. [`Answers`] connaît
//! les réponses longues de la connexion et abandonne celles dont la suite n'est plus demandée.

use super::metrics::Record;
use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::Request;
use axum::http::header;
use futures::stream::BoxStream;
use futures::{Stream, StreamExt};
use lyxal_mail::net::{AccountGuard, MemoryReservation};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::time::Instant;

/// Morceau d'une réponse, et taille au-delà de laquelle un corps est lu hors de la boucle
/// asynchrone.
pub(crate) const CHUNK: usize = 64 * 1024;
/// Délai de lecture du corps entier d'une requête ordinaire.
pub(crate) const BODY_TIMEOUT: Duration = Duration::from_secs(30);

/// Corps de requête non lu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BodyError {
    /// Plus grand que la borne.
    TooLarge,
    /// Budget mémoire épuisé.
    Memory,
    /// Client parti ou corps mal découpé.
    Broken,
    /// Non reçu dans le délai.
    Timeout,
}

/// Lit le corps de `request`, `max` octets au plus, en moins de `delay`. `needed` : mémoire que
/// demande un corps de cette longueur, son traitement compris ; elle est réservée avant la
/// lecture quand la longueur est annoncée.
pub(crate) async fn receive(
    request: Request,
    max: usize,
    delay: Duration,
    needed: impl Fn(usize) -> usize,
    reservation: &mut MemoryReservation,
) -> Result<Vec<u8>, BodyError> {
    let announced = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok()?.parse::<usize>().ok());
    if announced.is_some_and(|length| length > max) {
        return Err(BodyError::TooLarge);
    }
    // Sans longueur annoncée : le corps d'abord, au fur et à mesure, puis son traitement
    let first = announced.map_or(1, |length| needed(length).max(1));
    if !reservation.reserve_to(first as u64) {
        return Err(BodyError::Memory);
    }
    let body = request.into_body().into_data_stream();
    let read = read_all(body, announced, max, reservation);
    let bytes = tokio::time::timeout(delay, read)
        .await
        .map_err(|_| BodyError::Timeout)??;
    // Lu sans longueur annoncée, le corps peut occuper plus de place que sa taille
    let spare = bytes.capacity() - bytes.len();
    if !reservation.reserve_to((needed(bytes.len()) + spare) as u64) {
        return Err(BodyError::Memory);
    }
    Ok(bytes)
}

async fn read_all(
    mut body: BodyDataStream,
    announced: Option<usize>,
    max: usize,
    memory: &mut MemoryReservation,
) -> Result<Vec<u8>, BodyError> {
    let mut bytes = Vec::with_capacity(announced.unwrap_or_default());
    while let Some(chunk) = body.next().await {
        // Client parti ou corps mal découpé
        let chunk = chunk.map_err(|_| BodyError::Broken)?;
        let length = bytes.len() + chunk.len();
        if length > max {
            return Err(BodyError::TooLarge);
        }
        if length > bytes.capacity() {
            // `Vec` peut doubler sa place : elle est choisie, donc comptée, ici
            let capacity = length.next_power_of_two();
            if !memory.reserve_to(capacity as u64) {
                return Err(BodyError::Memory);
            }
            bytes.reserve_exact(capacity - bytes.len());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Suivi d'un corps reçu au fur et à mesure, sans le garder en mémoire.
#[derive(Default)]
pub(crate) struct Reception {
    received: AtomicU64,
    failure: OnceLock<BodyError>,
}

impl Reception {
    /// Octets reçus.
    pub(crate) fn received(&self) -> u64 {
        self.received.load(Ordering::Relaxed)
    }

    /// Ce qui a coupé le corps ; `None` s'il est entier, ou si son lecteur s'est arrêté.
    pub(crate) fn failure(&self) -> Option<BodyError> {
        self.failure.get().copied()
    }

    /// Morceaux du corps. Il est coupé après `idle` sans octet, et à `until`.
    pub(crate) fn stream(
        self: &Arc<Self>,
        body: Body,
        idle: Duration,
        until: Instant,
    ) -> impl Stream<Item = Result<Bytes, &'static str>> + Send {
        let reception = self.clone();
        futures::stream::unfold(Some(body.into_data_stream()), move |body| {
            let reception = reception.clone();
            async move {
                let mut body = body?;
                let limit = until.min(Instant::now() + idle);
                let failure = match tokio::time::timeout_at(limit, body.next()).await {
                    Ok(None) => return None,
                    Ok(Some(Ok(chunk))) => {
                        let length = chunk.len() as u64;
                        reception.received.fetch_add(length, Ordering::Relaxed);
                        return Some((Ok(chunk), Some(body)));
                    }
                    Ok(Some(Err(_))) => BodyError::Broken,
                    Err(_) => BodyError::Timeout,
                };
                let _ = reception.failure.set(failure);
                Some((Err("corps coupé"), None))
            }
        })
    }
}

/// Réponse coupée avant sa fin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    /// Budget mémoire épuisé.
    Memory,
    /// Toute autre raison, déjà écrite au journal par son auteur.
    Failed,
}

/// Suite d'une réponse longue ; elle tient la mémoire de ce qu'elle écrit.
pub(crate) type Rest = BoxStream<'static, Result<Bytes, Cut>>;

/// Corps d'une réponse longue : `first`, déjà écrit, puis `rest`. Une erreur coupe la réponse,
/// jamais ne la finit à tort. `length` : longueur annoncée ; un contenu plus court est coupé.
pub(crate) fn stream(
    first: Bytes,
    rest: Rest,
    length: Option<u64>,
    guard: AccountGuard,
    record: Record,
    answers: &Answers,
) -> Body {
    start(first, Step::Rest(rest), length, guard, record, answers)
}

/// Corps d'une réponse déjà entière en mémoire, au-delà d'un morceau : comptée et suivie comme
/// une autre jusqu'à ce que la connexion ait tout pris. `memory` : ce qui réserve sa place.
pub(crate) fn whole(
    bytes: Bytes,
    memory: impl Send + 'static,
    guard: AccountGuard,
    record: Record,
    answers: &Answers,
) -> Body {
    let length = Some(bytes.len() as u64);
    let step = Step::Whole(Box::new(memory));
    start(bytes, step, length, guard, record, answers)
}

fn start(
    ready: Bytes,
    step: Step,
    length: Option<u64>,
    guard: AccountGuard,
    mut record: Record,
    answers: &Answers,
) -> Body {
    record.interrupted = true;
    let answer = Arc::new(Mutex::new(Some(Answer {
        ready,
        step,
        length,
        unasked: Some(Instant::now()),
        record,
        _guard: guard,
    })));
    answers.add(&answer);
    Body::from_stream(Streamed(answer))
}

type Shared = Mutex<Option<Answer>>;

enum Step {
    /// Rien de plus que le texte prêt, compté par cette réserve.
    Whole(#[allow(dead_code)] Box<dyn Send>),
    Rest(Rest),
    Finished,
}

/// Réponse longue en cours, avec tout ce qu'elle tient : mémoire et place du compte.
struct Answer {
    /// Octets écrits et pas encore remis à la connexion.
    ready: Bytes,
    step: Step,
    /// Longueur annoncée au client.
    length: Option<u64>,
    /// Depuis quand la suite n'est pas demandée ; `None` quand la connexion l'attend.
    unasked: Option<Instant>,
    record: Record,
    _guard: AccountGuard,
}

impl Answer {
    /// Morceau suivant ; la suite s'écrit dans la tâche de la connexion.
    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<Bytes>, Cut>> {
        loop {
            if !self.ready.is_empty() {
                let length = self.ready.len().min(CHUNK);
                let chunk = self.ready.split_to(length);
                self.record.sent += chunk.len() as u64;
                if self.length == Some(self.record.sent) {
                    // HTTP/1.1 connaît la longueur : il ne demandera pas la fin
                    self.step = Step::Finished;
                    self.record.interrupted = false;
                }
                return Poll::Ready(Ok(Some(chunk)));
            }
            let Step::Rest(rest) = &mut self.step else {
                return Poll::Ready(Ok(None));
            };
            match rest.as_mut().poll_next(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Some(chunk)) => self.ready = chunk?,
                Poll::Ready(None) => {
                    self.step = Step::Finished;
                    if self.length.is_some_and(|length| length != self.record.sent) {
                        return Poll::Ready(Err(Cut::Failed));
                    }
                }
            }
        }
    }
}

/// Corps remis à la connexion. Vide, la réponse a été abandonnée.
struct Streamed(Arc<Shared>);

impl Stream for Streamed {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let cut = || Poll::Ready(Some(Err(std::io::Error::other("réponse interrompue"))));
        let mut shared = lock(&self.0);
        let Some(answer) = shared.as_mut() else {
            return cut();
        };
        answer.unasked = None;
        match answer.poll(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Ok(Some(chunk))) => {
                answer.unasked = Some(Instant::now());
                Poll::Ready(Some(Ok(chunk)))
            }
            Poll::Ready(Ok(None)) => {
                answer.record.interrupted = false;
                Poll::Ready(None)
            }
            Poll::Ready(Err(failure)) => {
                answer.record.fail(failure);
                *shared = None;
                cut()
            }
        }
    }
}

fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Réponses longues d'une connexion.
#[derive(Clone, Default)]
pub(crate) struct Answers(Arc<Mutex<Vec<Weak<Shared>>>>);

impl Answers {
    fn add(&self, answer: &Arc<Shared>) {
        let mut answers = lock(&self.0);
        answers.retain(|answer| answer.strong_count() > 0);
        answers.push(Arc::downgrade(answer));
    }

    /// Abandonne les réponses dont la suite n'est pas demandée depuis `limit` : mémoire et place
    /// du compte rendues aussitôt. Vrai s'il y en avait une.
    pub(crate) fn abandon(&self, limit: Duration) -> bool {
        let mut found = false;
        lock(&self.0).retain(|answer| {
            let Some(answer) = answer.upgrade() else {
                return false;
            };
            let mut answer = lock(&answer);
            let unasked = answer.as_ref().and_then(|answer| answer.unasked);
            let stalled = unasked.is_some_and(|since| since.elapsed() >= limit);
            if stalled {
                if let Some(answer) = answer.as_mut() {
                    answer.record.interrupted = true;
                }
                *answer = None;
                found = true;
            }
            !stalled
        });
        found
    }
}
