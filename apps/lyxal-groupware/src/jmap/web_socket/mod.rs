// SPDX-License-Identifier: AGPL-3.0-only

//! JMAP sur WebSocket (RFC 8887) : requêtes et changements sur une même connexion.
//!
//! La connexion est servie dans la tâche de l'écoute (`crate::net::https`), jamais à part : places,
//! mémoire et arrêt restent les siens. Une boucle attend tout à la fois : droits et changements,
//! trames reçues, requêtes en cours et écriture. Un client lent ne retarde donc jamais la fermeture
//! d'une connexion dont les droits sont perdus.
//!
//! Un navigateur n'est pas servi (`Origin` refusé) : il enverrait le mot de passe gardé pour ce nom
//! depuis la page de n'importe quel site.

mod frame;

use super::error::JmapError;
use super::push::{Cause, Opened, Place};
use super::JmapSite;
use crate::web::metrics::Record;
use crate::web::Link;
use axum::body::Bytes;
use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Version};
use axum::response::Response;
use frame::{Broken, CloseCode, Incoming, Reader, Writer};
use futures::future::BoxFuture;
use futures::stream::{FuturesOrdered, FuturesUnordered};
use futures::StreamExt;
use hyper_util::rt::TokioIo;
use lyxal_jmap::push::{PushTypes, StateChange};
use lyxal_jmap::request::Request as JmapRequest;
use lyxal_jmap::service::Login;
use lyxal_jmap::service::Meter;
use lyxal_jmap::websocket::{ClientMessage, MessageError, SUBPROTOCOL};
use lyxal_mail::jmap::push::{Follower, Person, PushEvent};
use lyxal_mail::login::LoginRefusal;
use lyxal_mail::net::{AccountGuard, MemoryClass, MemoryReservation};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

/// Messages pas encore répondus d'une connexion ; au-delà, elle n'est plus lue.
const MAX_PENDING: usize = 8;
/// Un message arrive en entier dans ce délai.
const MESSAGE_TIMEOUT: Duration = Duration::from_secs(30);
/// Intervalle des signes de vie…
const PING_EVERY: Duration = Duration::from_secs(60);
/// … et silence au-delà duquel le client est tenu pour parti.
const SILENCE: Duration = Duration::from_secs(150);
/// Temps laissé à la fermeture.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// Réponse `101` à une demande acceptable, à envoyer une fois la personne admise.
pub(super) fn handshake(request: &Request) -> Result<Response, JmapError> {
    let headers = request.headers();
    // `Origin` d'abord : un navigateur l'envoie toujours
    if headers.contains_key(header::ORIGIN) {
        return Err(JmapError::Origin);
    }
    let upgrades = request.version() == Version::HTTP_11
        && has_token(headers, header::CONNECTION, "upgrade")
        && has_token(headers, header::UPGRADE, "websocket");
    if !upgrades || headers.get(header::SEC_WEBSOCKET_VERSION) != Some(&HeaderValue::from(13)) {
        return Err(JmapError::Upgrade);
    }
    let key = headers.get(header::SEC_WEBSOCKET_KEY);
    // 16 octets en base64
    let key = key.filter(|key| key.len() == 24).ok_or(JmapError::Broken)?;
    if !has_token(headers, header::SEC_WEBSOCKET_PROTOCOL, SUBPROTOCOL) {
        return Err(JmapError::Broken);
    }
    let accept = tungstenite::handshake::derive_accept_key(key.as_bytes());
    let mut response = Response::default();
    *response.status_mut() = StatusCode::SWITCHING_PROTOCOLS;
    let answers = response.headers_mut();
    answers.insert(header::CONNECTION, HeaderValue::from_static("Upgrade"));
    answers.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
    answers.insert(
        header::SEC_WEBSOCKET_PROTOCOL,
        HeaderValue::from_static(SUBPROTOCOL),
    );
    let accept = HeaderValue::from_str(&accept).map_err(|_| JmapError::Failed)?;
    answers.insert(header::SEC_WEBSOCKET_ACCEPT, accept);
    Ok(response)
}

fn has_token(headers: &HeaderMap, name: header::HeaderName, wanted: &str) -> bool {
    let values = headers.get_all(name).iter();
    values
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|token| token.trim().eq_ignore_ascii_case(wanted))
}

/// Sert la connexion qu'HTTP a rendue après la réponse `101`.
pub(super) async fn run(
    site: Arc<JmapSite>,
    opened: Opened,
    upgrade: hyper::upgrade::OnUpgrade,
    link: Link,
    mut record: Record,
) {
    record.interrupted = true;
    let Ok(io) = upgrade.await else {
        // Client parti avant la réponse
        return;
    };
    let (read, write) = tokio::io::split(TokioIo::new(io));
    let cause = serve(site, opened, read, write, link.close).await;
    record.interrupted = matches!(cause, Cause::Silent | Cause::Fault);
}

/// Sert un client jusqu'à la fin de sa connexion.
async fn serve<R, W>(
    site: Arc<JmapSite>,
    opened: Opened,
    read: R,
    write: W,
    stop: CancellationToken,
) -> Cause
where
    R: AsyncRead + Send + Unpin,
    W: AsyncWrite + Send + Unpin,
{
    let Opened {
        follower,
        mut place,
        guard: _guard,
        identity,
    } = opened;
    let max = site.server.limits().max_size_request;
    let memory = {
        let (budget, limit) = (site.budget.clone(), site.max_response_bytes);
        move || budget.reservation(MemoryClass::Read, limit)
    };
    let mut reader = Reader::new(read, max, memory, MESSAGE_TIMEOUT);
    let mut writer = Writer::new(write);
    let socket = Socket {
        desk: Desk {
            site,
            identity,
            person: follower.person(),
        },
        follower,
        received: FuturesOrdered::new(),
        running: FuturesUnordered::new(),
        waiting: Vec::new(),
        outbox: VecDeque::new(),
        change: None,
    };
    let (code, cause) = socket.run(&mut reader, &mut writer, stop).await;
    place.end(cause);
    if let Some(code) = code {
        let close = async {
            // Le client ferme à son tour, sauf s'il a commencé
            if writer.close(code).await.is_ok() {
                match cause {
                    Cause::Client => {}
                    Cause::Fault => reader.drain().await,
                    _ => reader.closed().await,
                }
            }
        };
        let _ = tokio::time::timeout(CLOSE_TIMEOUT, close).await;
    }
    drop::<Place>(place);
    cause
}

/// Requête lue, avec sa place et sa mémoire.
struct Asked {
    request: JmapRequest,
    id: Option<String>,
    meter: Meter,
    guard: AccountGuard,
    record: Record,
    /// Droits confirmés depuis un premier essai : reprise avec un jeton neuf, une seule fois.
    again: bool,
}

/// Message lu.
enum Received {
    /// Requête à exécuter, en même temps que d'autres.
    Asked(Asked),
    Done(Done),
}

/// Suite d'un message reçu.
enum Done {
    Answer(Answer),
    /// La session de la personne ne donne plus de compte : ses droits sont à contrôler d'abord.
    Rights(Box<Asked>),
    Enable(PushTypes, Option<String>),
    Disable,
}

/// Réponse prête, avec tout ce qu'elle tient jusqu'à son envoi.
struct Answer {
    text: Bytes,
    record: Record,
    held: Option<(MemoryReservation, AccountGuard)>,
}

/// Ce que partagent les requêtes d'une connexion.
#[derive(Clone)]
struct Desk {
    site: Arc<JmapSite>,
    identity: String,
    person: Arc<dyn Person>,
}

struct Socket {
    desk: Desk,
    follower: Follower,
    /// Messages en cours de lecture, rendus dans l'ordre reçu : le dernier réglage des notifications
    /// l'emporte, même lu plus vite que le précédent.
    received: FuturesOrdered<BoxFuture<'static, Received>>,
    running: FuturesUnordered<BoxFuture<'static, Done>>,
    /// Requêtes qui attendent un contrôle des droits.
    waiting: Vec<Asked>,
    outbox: VecDeque<Answer>,
    /// Changement pas encore écrit. Un suivant s'y ajoute : il n'y en a jamais deux.
    change: Option<StateChange>,
}

impl Socket {
    /// Rend le code de fermeture à envoyer, s'il y a encore quelqu'un, et la cause.
    async fn run<R, W>(
        mut self,
        reader: &mut Reader<R>,
        writer: &mut Writer<W>,
        stop: CancellationToken,
    ) -> (Option<CloseCode>, Cause)
    where
        R: AsyncRead + Unpin,
        W: AsyncWrite + Unpin,
    {
        let mut stopping = false;
        let mut heard = Instant::now();
        let mut beat = heard + PING_EVERY;
        loop {
            if writer.is_ready() {
                self.send(writer);
            }
            let pending =
                self.received.len() + self.running.len() + self.waiting.len() + self.outbox.len();
            if stopping && pending == 0 && writer.is_idle() {
                return (Some(CloseCode::Away), Cause::Stopped);
            }
            let reading = !stopping && pending < MAX_PENDING;
            tokio::select! {
                () = stop.cancelled(), if !stopping => stopping = true,
                event = self.follower.next() => {
                    if let Some(end) = self.followed(event) {
                        return end;
                    }
                }
                incoming = reader.next(), if reading => {
                    heard = Instant::now();
                    match incoming {
                        Ok(Incoming::Text(text, memory)) => {
                            let desk = self.desk.clone();
                            let received = desk.receive(text, memory);
                            self.received.push_back(Box::pin(received));
                        }
                        Ok(Incoming::Ping(content)) => writer.pong(content),
                        Ok(Incoming::Pong) => {}
                        Ok(Incoming::Close) => return (Some(CloseCode::Normal), Cause::Client),
                        Err(Broken::Gone) => return (None, Cause::Client),
                        Err(Broken::Close(code)) => return (Some(code), Cause::Fault),
                    }
                }
                Some(received) = self.received.next() => match received {
                    Received::Asked(asked) => {
                        let answered = self.desk.clone().answer(asked);
                        self.running.push(Box::pin(answered));
                    }
                    Received::Done(done) => if let Some(end) = self.done(done) {
                        return end;
                    },
                },
                Some(done) = self.running.next() => {
                    if let Some(end) = self.done(done) {
                        return end;
                    }
                }
                // Parti : la suite est remise au prochain tour
                written = writer.run() => if written.is_err() {
                    return (None, Cause::Silent);
                },
                () = tokio::time::sleep_until(beat) => {
                    if !reading {
                        // Non lu : son silence ne dit rien
                        heard = Instant::now();
                    }
                    if heard.elapsed() >= SILENCE {
                        return (None, Cause::Silent);
                    }
                    writer.ping();
                    beat = Instant::now() + PING_EVERY;
                }
            }
        }
    }

    /// Remet ce qui attend : un changement d'abord, il est court.
    fn send<W: AsyncWrite + Unpin>(&mut self, writer: &mut Writer<W>) {
        if let Some(change) = self.change.take() {
            match serde_json::to_vec(&change) {
                Ok(text) => writer.text(text.into(), ()),
                Err(error) => tracing::error!(%error, "JMAP : changement non écrit"),
            }
            return;
        }
        if let Some(answer) = self.outbox.pop_front() {
            writer.text(answer.text, (answer.record, answer.held));
        }
    }

    fn followed(&mut self, event: PushEvent) -> Option<(Option<CloseCode>, Cause)> {
        match event {
            PushEvent::Changed { change, id, waited } => {
                JmapSite::told(&self.desk.site.metrics, waited);
                let pending = self.change.get_or_insert_with(StateChange::default);
                for (account, states) in change.changed {
                    pending.changed.entry(account).or_default().extend(states);
                }
                pending.push_state = Some(id);
            }
            PushEvent::Confirmed => {
                for asked in self.waiting.drain(..) {
                    let asked = Asked {
                        again: true,
                        ..asked
                    };
                    let answered = self.desk.clone().answer(asked);
                    self.running.push(Box::pin(answered));
                }
            }
            PushEvent::Unconfirmed => {
                for asked in self.waiting.drain(..) {
                    let answer = refused(asked.id, JmapError::Unavailable, asked.record);
                    self.outbox.push_back(answer);
                }
            }
            PushEvent::End(end) => {
                let code = match end.into() {
                    Cause::Denied => CloseCode::Policy,
                    _ => CloseCode::Again,
                };
                return Some((Some(code), end.into()));
            }
        }
        None
    }

    fn done(&mut self, done: Done) -> Option<(Option<CloseCode>, Cause)> {
        match done {
            Done::Answer(answer) => self.outbox.push_back(answer),
            Done::Rights(asked) if asked.again => {
                return Some((Some(CloseCode::Policy), Cause::Denied));
            }
            Done::Rights(asked) => {
                self.waiting.push(*asked);
                self.follower.check_now();
            }
            Done::Enable(types, push_state) => {
                // Sans identifiant, le client vient de lire ses états : rien à lui redire
                self.follower.enable(types, push_state.as_deref());
                self.change = None;
            }
            Done::Disable => {
                self.follower.disable();
                self.change = None;
            }
        }
        None
    }
}

impl Desk {
    /// Lit un message, dans les limites communes avec `POST`.
    async fn receive(self, text: Vec<u8>, memory: MemoryReservation) -> Received {
        let mut record = Record::new(self.site.metrics.clone(), &Method::POST);
        record.route = "websocket";
        record.received = text.len() as u64;
        // Tout message compte dans la cadence de la personne, même illisible. Au-delà, il n'est pas
        // lu : son identifiant reste inconnu.
        let guard = match self.site.door.place(&self.identity) {
            Ok(guard) => guard,
            Err(refusal) => {
                return Received::Done(Done::Answer(refused(None, refusal.into(), record)))
            }
        };
        let parsed = self
            .site
            .parse(text, memory, |server, text| Ok(server.parse_message(text)));
        let (message, meter) = match parsed.await {
            Ok((Ok(message), meter)) => (message, meter),
            Ok((Err(MessageError { request_id, error }), _)) => {
                return Received::Done(Done::Answer(refused(request_id, error.into(), record)));
            }
            Err(error) => return Received::Done(Done::Answer(refused(None, error, record))),
        };
        let done = match message {
            ClientMessage::Request { id, request } => {
                return Received::Asked(Asked {
                    request,
                    id,
                    meter,
                    guard,
                    record,
                    again: false,
                });
            }
            ClientMessage::PushEnable { types, push_state } => Done::Enable(types, push_state),
            _ => Done::Disable,
        };
        record.status = StatusCode::OK.as_u16();
        Received::Done(done)
    }

    /// Répond au nom de la personne, dont les droits sont relus par la requête elle-même.
    async fn answer(self, asked: Asked) -> Done {
        let server = &self.site.server;
        let user = match self.person.client(asked.again).await {
            Ok(user) => user,
            Err(LoginRefusal::Unavailable) => {
                return Done::Answer(refused(asked.id, JmapError::Unavailable, asked.record));
            }
            Err(LoginRefusal::Full) => {
                let error = self.site.door.full().into();
                return Done::Answer(refused(asked.id, error, asked.record));
            }
            Err(_) => return Done::Rights(Box::new(asked)),
        };
        let login = Login {
            client: user,
            credential: self.person.credential(),
        };
        let opened = match server.open(login).await {
            Ok(opened) => opened,
            Err(error) => {
                return Done::Answer(refused(asked.id, error.into(), asked.record));
            }
        };
        if opened.is_empty() {
            return Done::Rights(Box::new(asked));
        }
        let Asked {
            request,
            id,
            mut meter,
            guard,
            mut record,
            ..
        } = asked;
        let text = server
            .run_message(&opened, request, id.as_deref(), &mut meter)
            .await;
        Done::Answer(match text {
            Ok(text) => {
                record.status = StatusCode::OK.as_u16();
                record.sent = text.len() as u64;
                Answer {
                    text: text.into(),
                    record,
                    held: Some((meter.into_reservation(), guard)),
                }
            }
            Err(error) => refused(id, error.into(), record),
        })
    }
}

/// Refus d'un message, sans fermer la connexion.
fn refused(request_id: Option<String>, error: JmapError, mut record: Record) -> Answer {
    record.code = error.info().map(|info| info.code);
    record.status = error.status().as_u16();
    let error = error.refusal();
    let text = serde_json::to_vec(&MessageError { request_id, error });
    let text = text.unwrap_or_else(|error| {
        tracing::error!(%error, "JMAP : refus non écrit");
        br#"{"@type":"RequestError","type":"about:blank","status":500}"#.to_vec()
    });
    Answer {
        text: text.into(),
        record,
        held: None,
    }
}
