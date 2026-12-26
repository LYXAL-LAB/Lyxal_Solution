// SPDX-License-Identifier: AGPL-3.0-only

//! Corps des requêtes et des réponses DAV, dans le budget mémoire du nœud.
//!
//! Une requête est réservée **avant** d'être lue : son corps, et l'arbre que sa lecture peut
//! construire ([`DavLimits::memory_for`]). Une réponse qui tient dans un morceau part entière,
//! avec sa longueur ; une plus grande est écrite au fur et à mesure que la connexion la demande.
//!
//! Un client peut garder sa connexion ouverte sans plus lire **une** réponse (HTTP/2) : la
//! connexion ne demande alors plus rien, et aucun délai d'écriture ne court. [`Answers`] connaît
//! les réponses longues de la connexion et abandonne celles dont la suite n'est plus demandée.

use super::error::DavError;
use super::metrics::Record;
use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::Request;
use axum::http::header;
use futures::{Stream, StreamExt};
use lyxal_dav::webdav::{DavFailure, DavLimits, DavListing, DavMemory, DavMethod};
use lyxal_mail::net::{AccountGuard, MemoryBudget, MemoryClass, MemoryReservation};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::time::Instant;

/// Morceau d'une réponse, et taille au-delà de laquelle un corps est lu hors de la boucle
/// asynchrone.
pub(super) const CHUNK: usize = 64 * 1024;
/// Délai de lecture d'un corps entier.
const BODY_TIMEOUT: Duration = Duration::from_secs(30);

/// Mémoire d'une requête : son corps lu, puis ce que le moteur demande en plus.
pub(super) struct RequestMemory {
    reservation: MemoryReservation,
    body: u64,
}

impl DavMemory for RequestMemory {
    fn hold(&mut self, bytes: usize) -> bool {
        self.reservation.reserve_to(self.body + bytes as u64)
    }
}

/// Lit le corps de `request`, réservé sur `budget` avant la lecture. Celui d'une méthode qui n'en
/// a pas n'est pas lu.
pub(super) async fn receive(
    request: Request,
    method: DavMethod,
    budget: &MemoryBudget,
    limits: &DavLimits,
) -> Result<(Vec<u8>, RequestMemory), DavError> {
    let mut reservation = budget.reservation(MemoryClass::Read, budget.limit());
    if !method.has_body() {
        let memory = RequestMemory {
            reservation,
            body: 0,
        };
        return Ok((Vec::new(), memory));
    }
    let max = limits.xml.max_input_bytes;
    let announced = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok()?.parse::<usize>().ok());
    if announced.is_some_and(|length| length > max) {
        return Err(DavError::TooLarge);
    }
    let whole = |length: usize| {
        let tree = if method.has_document() {
            limits.memory_for(length)
        } else {
            0
        };
        (length + tree) as u64
    };
    // Sans longueur annoncée : le corps d'abord, au fur et à mesure, puis l'arbre
    let first = announced.map_or(1, |length| whole(length).max(1));
    if !reservation.reserve_to(first) {
        return Err(DavError::Unavailable);
    }
    let body = request.into_body().into_data_stream();
    let read = read_all(body, announced, max, &mut reservation);
    let bytes = tokio::time::timeout(BODY_TIMEOUT, read)
        .await
        .map_err(|_| DavError::Timeout)??;
    if !reservation.reserve_to(whole(bytes.len())) {
        return Err(DavError::Unavailable);
    }
    let body = reservation.reserved();
    Ok((bytes, RequestMemory { reservation, body }))
}

async fn read_all(
    mut body: BodyDataStream,
    announced: Option<usize>,
    max: usize,
    memory: &mut MemoryReservation,
) -> Result<Vec<u8>, DavError> {
    let mut bytes = Vec::with_capacity(announced.unwrap_or_default());
    while let Some(chunk) = body.next().await {
        // Client parti ou corps mal découpé
        let chunk = chunk.map_err(|_| DavError::BadRequest)?;
        let length = bytes.len() + chunk.len();
        if length > max {
            return Err(DavError::TooLarge);
        }
        if length > bytes.capacity() {
            // `Vec` peut doubler sa place : elle est choisie, donc comptée, ici
            let capacity = length.next_power_of_two();
            if !memory.reserve_to(capacity as u64) {
                return Err(DavError::Unavailable);
            }
            bytes.reserve_exact(capacity - bytes.len());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Corps d'une réponse écrite au fur et à mesure. Un échec avant le premier morceau rend une
/// erreur, donc un statut ; ensuite, la réponse est coupée, jamais finie à tort.
pub(super) async fn respond(
    mut listing: DavListing,
    mut memory: RequestMemory,
    guard: AccountGuard,
    mut record: Record,
    answers: &Answers,
) -> Result<(Body, Option<Record>), (DavFailure, Record)> {
    let first = match listing.next(&mut memory).await {
        Ok(first) => Bytes::from(first.unwrap_or_default()),
        Err(failure) => return Err((failure, record)),
    };
    if listing.is_finished() {
        record.sent = first.len() as u64;
        return Ok((Body::from(first), Some(record)));
    }
    record.interrupted = true;
    let answer = Arc::new(Mutex::new(Some(Answer {
        ready: first,
        step: Step::Idle(Box::new((listing, memory))),
        unasked: Some(Instant::now()),
        record,
        _guard: guard,
    })));
    answers.add(&answer);
    Ok((Body::from_stream(Streamed(answer)), None))
}

type Written = Box<(DavListing, RequestMemory)>;
type Shared = Mutex<Option<Answer>>;
type Writing = dyn Future<Output = (Result<Option<String>, DavFailure>, Written)> + Send;

enum Step {
    Idle(Written),
    Writing(Pin<Box<Writing>>),
    Finished,
}

/// Réponse longue en cours, avec tout ce qu'elle tient : mémoire et place du compte.
struct Answer {
    /// Texte écrit et pas encore remis à la connexion.
    ready: Bytes,
    step: Step,
    /// Depuis quand la suite n'est pas demandée ; `None` quand la connexion l'attend.
    unasked: Option<Instant>,
    record: Record,
    _guard: AccountGuard,
}

impl Answer {
    /// Morceau suivant ; la suite s'écrit dans la tâche de la connexion.
    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<Bytes>, DavFailure>> {
        loop {
            if !self.ready.is_empty() {
                let length = self.ready.len().min(CHUNK);
                return Poll::Ready(Ok(Some(self.ready.split_to(length))));
            }
            self.step = match std::mem::replace(&mut self.step, Step::Finished) {
                Step::Finished => return Poll::Ready(Ok(None)),
                Step::Idle(mut written) => Step::Writing(Box::pin(async move {
                    let (listing, memory) = &mut *written;
                    (listing.next(memory).await, written)
                })),
                Step::Writing(mut writing) => match writing.as_mut().poll(cx) {
                    Poll::Pending => {
                        self.step = Step::Writing(writing);
                        return Poll::Pending;
                    }
                    Poll::Ready((text, written)) => match text? {
                        Some(text) => {
                            self.ready = text.into();
                            Step::Idle(written)
                        }
                        None => Step::Finished,
                    },
                },
            };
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
                answer.record.sent += chunk.len() as u64;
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
                *answer = None;
                found = true;
            }
            !stalled
        });
        found
    }
}
