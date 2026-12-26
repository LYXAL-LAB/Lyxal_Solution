// SPDX-License-Identifier: AGPL-3.0-only

//! Corps des requêtes et des réponses DAV, dans le budget mémoire du nœud.
//!
//! Une requête est réservée **avant** d'être lue : son corps, et l'arbre que sa lecture peut
//! construire ([`DavLimits::memory_for`]). Une réponse qui tient dans un morceau part entière,
//! avec sa longueur ; une plus grande part par morceaux dans un canal de deux places : un client
//! lent arrête la production, et la mémoire ne dépasse pas ces morceaux.

use super::error::DavError;
use super::metrics::Record;
use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::Request;
use axum::http::header;
use futures::{Stream, StreamExt};
use lyxal_dav::webdav::DavLimits;
use lyxal_mail::net::{MemoryBudget, MemoryClass, MemoryReservation};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::sync::mpsc;

/// Morceau d'une réponse, et taille au-delà de laquelle un corps est lu hors de la boucle
/// asynchrone.
pub(super) const CHUNK: usize = 64 * 1024;
/// Morceaux prêts, en attente du client.
const PENDING_CHUNKS: usize = 2;
/// Mémoire d'une réponse par morceaux : ceux en attente, celui en cours d'écriture et celui remis
/// à la connexion.
const STREAMED_RESPONSE: u64 = (CHUNK * (PENDING_CHUNKS + 2)) as u64;
/// Délai de lecture d'un corps entier.
const BODY_TIMEOUT: Duration = Duration::from_secs(30);

/// Corps lu, avec la mémoire réservée pour le lire et pour y répondre.
pub(super) struct Received {
    pub(super) bytes: Vec<u8>,
    pub(super) memory: MemoryReservation,
}

/// Lit le corps de `request`, réservé sur `budget` avant la lecture.
pub(super) async fn receive(
    request: Request,
    budget: &MemoryBudget,
    limits: &DavLimits,
) -> Result<Received, DavError> {
    let max = limits.xml.max_input_bytes;
    let announced = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok()?.parse::<usize>().ok());
    if announced.is_some_and(|length| length > max) {
        return Err(DavError::TooLarge);
    }
    let mut memory = budget.reservation(MemoryClass::Read, budget.limit());
    let whole = |length: usize| (length + limits.memory_for(length)) as u64;
    // Sans longueur annoncée : le corps d'abord, au fur et à mesure, puis l'arbre
    let first = announced.map_or(1, |length| whole(length).max(1));
    if !memory.reserve_to(first) {
        return Err(DavError::Unavailable);
    }
    let body = request.into_body().into_data_stream();
    let read = read_all(body, announced, max, &mut memory);
    let bytes = tokio::time::timeout(BODY_TIMEOUT, read)
        .await
        .map_err(|_| DavError::Timeout)??;
    if !memory.reserve_to(whole(bytes.len())) {
        return Err(DavError::Unavailable);
    }
    Ok(Received { bytes, memory })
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

/// Où une réponse s'écrit.
pub(super) struct Output(mpsc::Sender<Bytes>);

/// Client parti : la réponse n'a plus de lecteur.
#[derive(Debug)]
pub(super) struct Gone;

impl Output {
    /// Envoie `text` par morceaux, au rythme du client.
    pub(super) async fn send(&self, text: String) -> Result<(), Gone> {
        let mut rest = Bytes::from(text);
        while !rest.is_empty() {
            let chunk = rest.split_to(rest.len().min(CHUNK));
            self.0.send(chunk).await.map_err(|_| Gone)?;
        }
        Ok(())
    }
}

/// Corps de la réponse qu'écrit `write`. `held` reste réservé jusqu'à la fin d'une réponse par
/// morceaux ; une réponse courte le rend tout de suite. `write` rend une erreur : le statut si
/// rien n'est encore parti, sinon la connexion est coupée, jamais une réponse finie à tort.
pub(super) async fn respond<F>(
    write: impl FnOnce(Output) -> F,
    mut memory: MemoryReservation,
    held: impl Send + 'static,
    mut record: Record,
) -> Result<(Body, Option<Record>), (DavError, Record)>
where
    F: Future<Output = Result<(), DavError>> + Send + 'static,
{
    let (sender, mut chunks) = mpsc::channel(PENDING_CHUNKS);
    let mut producer: Producer = Box::pin(write(Output(sender)));
    // Terminé avant d'avoir rempli le canal : réponse entière
    let first = tokio::select! {
        biased;
        written = &mut producer => {
            if let Err(error) = written {
                return Err((error, record));
            }
            let mut whole = Vec::new();
            while let Ok(chunk) = chunks.try_recv() {
                whole.push(chunk);
            }
            let whole = match <[Bytes; 1]>::try_from(whole) {
                Ok([only]) => only,
                Err(several) => several.concat().into(),
            };
            record.sent = whole.len() as u64;
            return Ok((Body::from(whole), Some(record)));
        }
        first = chunks.recv() => first,
    };
    if !memory.reserve_to(memory.reserved() + STREAMED_RESPONSE) {
        return Err((DavError::Unavailable, record));
    }
    record.interrupted = true;
    let body = Streamed {
        first,
        producer: Some(producer),
        chunks,
        record,
        _memory: memory,
        _held: held,
    };
    Ok((Body::from_stream(body), None))
}

type Producer = Pin<Box<dyn Future<Output = Result<(), DavError>> + Send>>;

/// Réponse par morceaux : le producteur avance quand la connexion demande la suite, dans la même
/// tâche ; client parti, il est abandonné avec elle.
struct Streamed<H> {
    first: Option<Bytes>,
    producer: Option<Producer>,
    chunks: mpsc::Receiver<Bytes>,
    record: Record,
    _memory: MemoryReservation,
    _held: H,
}

// Aucun champ n'est épinglé sur place : le producteur l'est dans sa boîte
impl<H> Unpin for Streamed<H> {}

impl<H> Stream for Streamed<H> {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = &mut *self;
        if let Some(first) = this.first.take() {
            this.record.sent += first.len() as u64;
            return Poll::Ready(Some(Ok(first)));
        }
        if let Some(producer) = &mut this.producer {
            match producer.as_mut().poll(cx) {
                Poll::Ready(Ok(())) => this.producer = None,
                Poll::Ready(Err(error)) => {
                    this.producer = None;
                    this.record.code = error.info().map(|info| info.code);
                    return Poll::Ready(Some(Err(std::io::Error::other("réponse interrompue"))));
                }
                Poll::Pending => {}
            }
        }
        match this.chunks.poll_recv(cx) {
            Poll::Ready(Some(chunk)) => {
                this.record.sent += chunk.len() as u64;
                Poll::Ready(Some(Ok(chunk)))
            }
            Poll::Ready(None) => {
                this.record.interrupted = false;
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }
}
