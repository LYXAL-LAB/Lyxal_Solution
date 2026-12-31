// SPDX-License-Identifier: AGPL-3.0-only

//! Corps des requêtes DAV et réponses `207` longues, dans le budget mémoire du nœud
//! (`crate::web::body`). La mémoire d'une requête compte aussi l'arbre que sa lecture peut
//! construire ([`DavLimits::memory_for`]).

use super::error::DavError;
use crate::web::body::{self, Answers, Cut, BODY_TIMEOUT};
use crate::web::metrics::Record;
use axum::body::{Body, Bytes};
use axum::extract::Request;
use futures::stream;
use futures::StreamExt;
use lyxal_dav::webdav::{DavFailure, DavLimits, DavListing, DavMemory, DavMethod};
use lyxal_mail::net::{AccountGuard, MemoryBudget, MemoryClass, MemoryReservation};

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
    let needed = |length: usize| {
        let tree = if method.has_document() {
            limits.memory_for(length)
        } else {
            0
        };
        length + tree
    };
    let max = limits.xml.max_input_bytes;
    let bytes = body::receive(request, max, BODY_TIMEOUT, needed, &mut reservation).await?;
    let body = reservation.reserved();
    Ok((bytes, RequestMemory { reservation, body }))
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
    let rest = stream::try_unfold((listing, memory), |(mut listing, mut memory)| async move {
        match listing.next(&mut memory).await {
            Ok(text) => Ok(text.map(|text| (Bytes::from(text), (listing, memory)))),
            Err(DavFailure::Memory) => Err(Cut::Memory),
            Err(_) => Err(Cut::Failed),
        }
    });
    let body = body::stream(first, rest.boxed(), None, guard, record, answers);
    Ok((body, None))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::super::memory_store::{dav, path, MemoryStore, Node, NodeKind};
    use super::*;
    use crate::net::https::serve;
    use crate::web::body::whole;
    use crate::web::metrics::WebMetrics;
    use crate::web::Link;
    use axum::http::{header, Method, StatusCode};
    use axum::response::{IntoResponse, Response};
    use axum::Router;
    use hyper::client::conn::http2::{Builder, SendRequest};
    use hyper_util::rt::{TokioExecutor, TokioIo};
    use lyxal_dav::webdav::{
        DavBody, DavCall, DavContext, DavEngine, DavHeaders, DavStore, PropertyQuery,
        RequestedProperty,
    };
    use lyxal_mail::net::AccountLimits;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::time::Instant;
    use tokio_util::sync::CancellationToken;

    /// Taille de l'objet d'essai : plus que ce que la connexion garde d'avance.
    const OBJECT: usize = 1024 * 1024;

    /// Longue réponse sur une connexion HTTP/2 en mémoire, sous une horloge simulée.
    struct Long {
        budget: MemoryBudget,
        accounts: Arc<AccountLimits>,
        metrics: Arc<WebMetrics>,
        sender: SendRequest<Body>,
        served: tokio::task::JoinHandle<()>,
    }

    fn list(budget: &MemoryBudget) -> (DavEngine, RequestMemory) {
        let store = MemoryStore::new();
        store.add("/dav/a/", Node::new(NodeKind::Calendar { id: 1 }));
        for index in 0..4_000 {
            store.add_object(&format!("/dav/a/{index}.ics"), "x\n");
        }
        let context = DavContext {
            principal: path("/dav/moi/"),
            principals: path("/dav/"),
            authority: "a.test".to_string(),
            sync_prefix: "https://a.test/".to_string(),
        };
        let store: Arc<dyn DavStore> = Arc::new(store);
        let memory = RequestMemory {
            reservation: budget.reservation(MemoryClass::Read, budget.limit()),
            body: 0,
        };
        (DavEngine::new(store, context), memory)
    }

    async fn long(
        budget: &MemoryBudget,
        guard: AccountGuard,
        metrics: Arc<WebMetrics>,
        answers: &Answers,
    ) -> Result<Body, DavFailure> {
        let (engine, mut memory) = list(budget);
        let headers = DavHeaders::read([("depth", b"1".as_slice())], "a.test").unwrap();
        let query = PropertyQuery::Named(vec![RequestedProperty {
            name: dav("getetag"),
            detail: None,
        }]);
        let call = DavCall::Propfind(query);
        let address = path("/dav/a/");
        let reply = engine.answer(&address, &headers, call, &mut memory).await?;
        let DavBody::Listing(listing) = reply.body else {
            panic!("réponse 207");
        };
        let record = Record::new(metrics, &Method::GET);
        let answered = respond(*listing, memory, guard, record, answers).await;
        answered
            .map(|(body, _)| body)
            .map_err(|(failure, _)| failure)
    }

    impl Long {
        async fn start() -> Self {
            let budget = MemoryBudget::new(64 << 20);
            let accounts = Arc::new(AccountLimits::new(1, 600));
            let metrics = Arc::new(WebMetrics::new("DAV", "X"));
            let link = Link {
                remote: std::net::Ipv4Addr::LOCALHOST.into(),
                close: CancellationToken::new(),
                answers: Answers::default(),
                upgraded: crate::web::Upgraded::default(),
            };
            let answers = link.answers.clone();
            let (kept, limits, counted) = (budget.clone(), accounts.clone(), metrics.clone());
            let router = Router::new().fallback(move |request: Request| async move {
                if request.uri().path() == "/court" {
                    return "court".into_response();
                }
                let guard = limits.acquire("jean").unwrap();
                if request.uri().path() == "/objet" {
                    let mut memory = RequestMemory {
                        reservation: kept.reservation(MemoryClass::Read, kept.limit()),
                        body: 0,
                    };
                    assert!(memory.hold(OBJECT));
                    let record = Record::new(counted, &Method::GET);
                    let bytes = Bytes::from(vec![b'x'; OBJECT]);
                    return Response::new(whole(bytes, memory, guard, record, &answers));
                }
                Response::new(long(&kept, guard, counted, &answers).await.unwrap())
            });
            let (client, server) = tokio::io::duplex(1 << 20);
            let remote = (link.remote, 1).into();
            let served = tokio::spawn(serve(server, remote, router, link));
            let (sender, connection) = Builder::new(TokioExecutor::new())
                .initial_stream_window_size(65_535)
                .initial_connection_window_size(1 << 20)
                .handshake(TokioIo::new(client))
                .await
                .unwrap();
            tokio::spawn(connection);
            Self {
                budget,
                accounts,
                metrics,
                sender,
                served,
            }
        }

        async fn get(&mut self, uri: &str) -> hyper::body::Incoming {
            let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
            let response = self.sender.send_request(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            response.into_body()
        }

        fn interrupted(&self) -> Option<u64> {
            self.metrics.snapshot().get("interrupted").copied()
        }
    }

    #[tokio::test(start_paused = true)]
    async fn an_answer_nobody_reads_is_abandoned_after_a_minute() {
        let mut long = Long::start().await;
        let unread = long.get("https://a.test/long").await;
        tokio::time::sleep(Duration::from_secs(55)).await;
        // Le client est vivant : ses autres requêtes passent, la mémoire reste comptée
        let short = Body::new(long.get("https://a.test/court").await);
        assert_eq!(&axum::body::to_bytes(short, 9).await.unwrap()[..], b"court");
        assert!(long.budget.used() > 1 << 20);
        assert!(long.accounts.acquire("jean").is_none());
        tokio::time::sleep(Duration::from_secs(12)).await;
        assert_eq!(long.budget.used(), 0);
        assert!(long.accounts.acquire("jean").is_some());
        assert_eq!(long.interrupted(), Some(1));
        // Puis la connexion se ferme, sans attendre ce client
        assert!(!long.served.is_finished());
        tokio::time::sleep(Duration::from_secs(31)).await;
        assert!(long.served.is_finished());
        // Jamais une réponse finie à tort
        assert!(axum::body::to_bytes(Body::new(unread), 8 << 20)
            .await
            .is_err());
    }

    /// Un objet lu entier garde lui aussi sa mémoire et la place du compte jusqu'au bout.
    #[tokio::test(start_paused = true)]
    async fn a_large_object_stays_counted_until_it_is_read_or_abandoned() {
        let mut long = Long::start().await;
        let read = Body::new(long.get("https://a.test/objet").await);
        assert!(long.budget.used() >= OBJECT as u64);
        assert!(long.accounts.acquire("jean").is_none());
        let bytes = axum::body::to_bytes(read, 2 * OBJECT).await.unwrap();
        assert_eq!(bytes.len(), OBJECT);
        assert_eq!((long.budget.used(), long.interrupted()), (0, None));
        let unread = long.get("https://a.test/objet").await;
        tokio::time::sleep(Duration::from_secs(55)).await;
        assert!(long.budget.used() >= OBJECT as u64);
        assert!(long.accounts.acquire("jean").is_none());
        tokio::time::sleep(Duration::from_secs(12)).await;
        assert_eq!((long.budget.used(), long.interrupted()), (0, Some(1)));
        assert!(long.accounts.acquire("jean").is_some());
        let unread = axum::body::to_bytes(Body::new(unread), 2 * OBJECT).await;
        assert!(unread.is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn a_slow_reader_receives_the_whole_answer() {
        let mut long = Long::start().await;
        let mut slow = Body::new(long.get("https://a.test/long").await).into_data_stream();
        let mut text = Vec::new();
        while let Some(chunk) = slow.next().await {
            let chunk = chunk.unwrap();
            text.extend_from_slice(&chunk);
            // 2 Kio par seconde
            tokio::time::sleep(Duration::from_secs(1) * chunk.len() as u32 / 2_048).await;
        }
        assert!(text.len() > 600_000 && text.ends_with(b"</d:multistatus>"));
        assert_eq!((long.budget.used(), long.interrupted()), (0, None));
    }

    fn request(length: Option<usize>, body: Body) -> Request {
        let mut request = Request::builder();
        if let Some(length) = length {
            request = request.header(header::CONTENT_LENGTH, length);
        }
        request.body(body).unwrap()
    }

    #[tokio::test(start_paused = true)]
    async fn a_body_that_never_ends_is_refused_after_the_delay() {
        let budget = MemoryBudget::new(64 << 20);
        let started = Instant::now();
        let first = futures::stream::iter([Ok::<_, std::io::Error>("<a")]);
        let body = Body::from_stream(first.chain(futures::stream::pending()));
        let method = DavMethod::Propfind;
        let limits = DavLimits::default();
        let read = receive(request(Some(100), body), method, &budget, &limits).await;
        let status = read.err().unwrap().into_response().status();
        assert_eq!(status, StatusCode::REQUEST_TIMEOUT);
        assert_eq!(started.elapsed(), BODY_TIMEOUT);
        assert_eq!(budget.used(), 0);
    }

    #[tokio::test]
    async fn without_memory_the_answer_is_503_before_reading() {
        let limits = DavLimits::default();
        let budget = MemoryBudget::new(1 << 20);
        for length in [Some(100_000), None] {
            let body = Body::from("a".repeat(100_000));
            let read = receive(request(length, body), DavMethod::Report, &budget, &limits).await;
            let response = read.err().unwrap().into_response();
            assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(response.headers()[header::RETRY_AFTER], "5");
            assert_eq!(budget.used(), 0);
        }
        // Corps d'un `PUT` : aucun arbre à construire
        let body = Body::from("a".repeat(100_000));
        let read = receive(request(None, body), DavMethod::Put, &budget, &limits).await;
        assert_eq!(read.ok().unwrap().0.len(), 100_000);
        // Le moteur aussi demande avant de lire le magasin
        let accounts = Arc::new(AccountLimits::new(1, 600));
        let guard = accounts.acquire("jean").unwrap();
        let answers = Answers::default();
        let failure = long(
            &budget,
            guard,
            Arc::new(WebMetrics::new("DAV", "X")),
            &answers,
        )
        .await;
        assert_eq!(failure.err(), Some(DavFailure::Memory));
        assert_eq!(budget.used(), 0);
    }
}
