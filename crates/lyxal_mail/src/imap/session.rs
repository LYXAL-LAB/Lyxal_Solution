// SPDX-License-Identifier: AGPL-3.0-only

//! Session IMAP (plan du lot 8, §5, §8, §15) : machine d'états (non authentifié, authentifié,
//! sélectionné, fin), une commande à la fois (comme Mox), délais, limites, budget mémoire,
//! authentification par mot de passe d'application sous TLS, renouvellement du jeton ;
//! changements des autres sessions et des remises annoncés à la fin de chaque commande dès que
//! le hub des notifications les signale (sous-lot 8d).
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`imap/src/core/session.rs`,
//! `core/client.rs`) et de Mox (`imapserver/server.go`), sans code repris. Aucune réponse ne
//! reprend une donnée du client hors de son étiquette ; le journal ne porte ni adresse, ni nom de
//! dossier, ni étiquette (décision I26).

use lyxal_mail_proto::imap::response::capability::{Capability, Response as CapabilityResponse};
use lyxal_mail_proto::imap::response::{continuation, ImapResponse};
use lyxal_mail_proto::imap::{
    Command, ParseContext, ParsedCommand, ProtocolVersion, ReceiveError, Received, Receiver,
    ResponseCode, StatusResponse,
};
use lyxal_mail_proto::sasl::{read_plain, Credentials, SaslData, SaslError};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::errors::{response_for, ErrorContext};
use super::metrics::{Gauge, Outcome};
use super::selected::SelectedMailbox;
use super::Shared;
use crate::changes::ChangeSubscription;
use crate::error::MailError;
use crate::login::{LoginAttempt, LoginRefusal, MailUser, TOO_MANY_SESSIONS};
use crate::models::{AccountGetParams, SettingsGetParams};
use crate::net::{AccountGuard, MailProtocol, MemoryReservation, NetError, Session, SessionEnd};
use crate::smtp::Network;
use crate::store::MailStore;
use lyxal_surreal::ToSql;

mod fetch;
mod idle;
mod mailbox;
mod search;
mod sort;
mod sync;
mod write;

/// Octets lus au plus par lecture sur la connexion.
const READ_CHUNK: usize = 16 * 1024;
/// Réponses accumulées au-delà desquelles elles sont envoyées sans attendre la fin de la
/// commande (aucune réponse entière en mémoire, décision I30).
const FLUSH_THRESHOLD: usize = 64 * 1024;
/// `BAD` consécutifs tolérés avant l'authentification (plan §4.3).
const MAX_BAD_UNAUTHENTICATED: u32 = 3;
/// `BAD` consécutifs tolérés après l'authentification.
const MAX_BAD_AUTHENTICATED: u32 = 10;
/// Commande au-delà de laquelle une ligne « commande lente » est journalisée.
const SLOW_COMMAND: std::time::Duration = std::time::Duration::from_secs(5);

/// Suite de la session après une commande.
pub(super) enum Flow {
    Continue,
    Close,
    Fail(NetError),
}

/// Issue d'une attente de données du client.
enum Fill {
    Data,
    Eof,
    Timeout,
    Shutdown,
}

/// Élément suivant reçu, ou fin de la session.
enum Next {
    Item(Result<Received, ReceiveError>),
    End(Flow),
}

/// Connexion : flux, entrée lue non consommée, réponses en attente.
pub(super) struct Io {
    pub(super) session: Session,
    input: Vec<u8>,
    pos: usize,
    pub(super) out: Vec<u8>,
    received: u64,
    sent: u64,
}

impl Io {
    fn pending(&self) -> &[u8] {
        &self.input[self.pos..]
    }

    fn consume(&mut self, count: usize) {
        self.pos = (self.pos + count).min(self.input.len());
        if self.pos == self.input.len() {
            self.input.clear();
            self.pos = 0;
        }
    }

    pub(super) fn push(&mut self, response: &StatusResponse) {
        response.serialize_into(&mut self.out);
    }

    pub(super) async fn flush(&mut self) -> Result<(), NetError> {
        if self.out.is_empty() {
            return Ok(());
        }
        let stream = self.session.stream();
        stream.write_all(&self.out).await?;
        stream.flush().await?;
        self.sent += self.out.len() as u64;
        self.out.clear();
        Ok(())
    }

    /// Envoie les réponses accumulées si elles dépassent le seuil.
    pub(super) async fn flush_if_large(&mut self) -> Result<(), NetError> {
        if self.out.len() >= FLUSH_THRESHOLD {
            self.flush().await?;
        }
        Ok(())
    }

    /// Écrit des octets tels quels (contenu d'un littéral), après les réponses en attente.
    pub(super) async fn write_raw(&mut self, bytes: &[u8]) -> Result<(), NetError> {
        self.flush().await?;
        self.session.stream().write_all(bytes).await?;
        self.sent += bytes.len() as u64;
        Ok(())
    }

    /// Lit la suite de l'entrée (réponses en attente envoyées d'abord).
    async fn fill(&mut self, deadline: tokio::time::Instant) -> Result<Fill, NetError> {
        self.flush().await?;
        let cancel = self.session.shutdown.clone();
        let mut buffer = [0u8; READ_CHUNK];
        let stream = self.session.stream();
        tokio::select! {
            biased;
            () = cancel.cancelled() => Ok(Fill::Shutdown),
            read = tokio::time::timeout_at(deadline, stream.read(&mut buffer)) => match read {
                Err(_) => Ok(Fill::Timeout),
                Ok(Ok(0)) => Ok(Fill::Eof),
                Ok(Ok(count)) => {
                    self.input.extend_from_slice(&buffer[..count]);
                    self.received += count as u64;
                    Ok(Fill::Data)
                }
                Ok(Err(error)) => Err(error.into()),
            },
        }
    }
}

/// Utilisateur authentifié de la session.
pub(super) struct User {
    user: Box<dyn MailUser>,
    /// Compte (`mail_account:<clé>`).
    pub(super) account: String,
    /// `APPENDLIMIT` : plus petite de `imap.max_append_bytes` et de la taille maximale d'un
    /// message de l'organisation.
    pub(super) append_limit: u32,
    /// Changements du compte signalés par le hub du nœud.
    pub(super) changes: ChangeSubscription,
    _guard: AccountGuard,
}

/// Une session IMAP.
pub(crate) struct ImapSession {
    pub(super) shared: Arc<Shared>,
    pub(super) io: Io,
    receiver: Receiver,
    pub(super) ctx: ParseContext,
    pub(super) user: Option<User>,
    pub(super) selected: Option<SelectedMailbox>,
    /// `CONDSTORE` activé (RFC 7162 §3.1) : `MODSEQ` joint aux drapeaux annoncés.
    pub(super) condstore: bool,
    /// `QRESYNC` activé (`ENABLE QRESYNC`, RFC 7162 §3.2) : `VANISHED` au lieu d'`EXPUNGE`.
    pub(super) qresync: bool,
    /// Position, dans les réponses en attente, de la réponse étiquetée de la commande en
    /// cours : les annonces dues à une notification y sont insérées avant elle.
    tagged_at: Option<usize>,
    /// Notification du hub prise mais vue pas encore relue avec succès : la relecture est
    /// reprise à la fin de la commande suivante (ou par la veille).
    pub(super) view_behind: bool,
    bad: u32,
    auth_failures: u32,
    client_name: Option<String>,
    ip: IpAddr,
    started: Instant,
    commands: u64,
    /// Mémoire de la connexion réservée à l'acceptation (la vue s'y ajoute).
    memory_base: u64,
    /// Mémoire réservée pour le message d'un `APPEND` accepté avant sa lecture.
    pub(super) append_memory: Option<MemoryReservation>,
    gauge: Gauge,
    /// Issue de la dernière réponse étiquetée (mesures).
    outcome: Outcome,
}

impl ImapSession {
    pub(crate) fn new(shared: Arc<Shared>, session: Session) -> Self {
        let ip = session.info.remote.ip();
        let memory_base = session.memory.reserved();
        let receiver = Receiver::new(&shared.limits);
        Self {
            shared,
            io: Io {
                session,
                input: Vec::new(),
                pos: 0,
                out: Vec::new(),
                received: 0,
                sent: 0,
            },
            receiver,
            ctx: ParseContext::default(),
            user: None,
            selected: None,
            condstore: false,
            qresync: false,
            tagged_at: None,
            view_behind: false,
            bad: 0,
            auth_failures: 0,
            client_name: None,
            ip,
            started: Instant::now(),
            commands: 0,
            memory_base,
            append_memory: None,
            gauge: Gauge::NotAuthenticated,
            outcome: Outcome::Ok,
        }
    }

    fn is_tls(&self) -> bool {
        self.io.session.info.tls.is_tls()
    }

    fn session_label(&self) -> String {
        format!("{:x}", self.io.session.info.session_id)
    }

    /// Capacités annoncées dans l'état courant (plan §3.2).
    pub(super) fn capabilities(&self) -> Vec<Capability> {
        match &self.user {
            Some(user) => Capability::authenticated(user.append_limit),
            None if !self.is_tls() => Capability::before_tls()
                .into_iter()
                .filter(|capability| {
                    *capability != Capability::StartTls || self.io.session.can_start_tls()
                })
                .collect(),
            None => Capability::before_authentication(),
        }
    }

    fn set_gauge(&mut self, gauge: Gauge) {
        self.shared.metrics.transition(self.gauge, gauge);
        self.gauge = gauge;
    }

    /// Sert la connexion jusqu'à sa fin.
    pub(crate) async fn run(mut self) -> SessionEnd {
        self.shared.metrics.session_opened();
        let greeting = StatusResponse::ok("IMAP4rev2 server ready.")
            .with_code(ResponseCode::Capability(self.capabilities()));
        self.io.push(&greeting);
        let flow = self.serve().await;
        let flushed = self.io.flush().await;
        let _ = self.io.session.stream().shutdown().await;
        let outcome = match (&flow, &flushed) {
            (Flow::Fail(_), _) | (_, Err(_)) => "failed",
            _ if self.io.session.shutdown.is_cancelled() => "shutdown",
            _ => "closed",
        };
        tracing::info!(
            session = %self.session_label(),
            network = %Network::masked(self.ip),
            duration_ms = u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX),
            commands = self.commands,
            bytes_received = self.io.received,
            bytes_sent = self.io.sent,
            outcome,
            "session IMAP terminée"
        );
        self.shared.metrics.bytes(self.io.received, self.io.sent);
        self.shared.metrics.session_closed(self.gauge);
        match (flow, flushed) {
            (Flow::Fail(error), _) => SessionEnd::Failed(error),
            (_, Err(error)) => SessionEnd::Failed(error),
            _ if self.io.session.shutdown.is_cancelled() => SessionEnd::ClosedOnShutdown,
            _ => SessionEnd::Closed,
        }
    }

    fn read_deadline(&self) -> tokio::time::Instant {
        let timeout = if self.user.is_some() {
            self.shared.config.authenticated_timeout
        } else {
            self.shared.config.unauthenticated_timeout
        };
        tokio::time::Instant::now() + timeout
    }

    /// Élément suivant du client : commande, littéral annoncé ou ligne attendue.
    async fn next(&mut self) -> Next {
        loop {
            let ingested = self.receiver.ingest(self.io.pending());
            self.io.consume(ingested.consumed);
            if let Some(item) = ingested.item {
                return Next::Item(item);
            }
            let deadline = self.read_deadline();
            match self.io.fill(deadline).await {
                Ok(Fill::Data) => {}
                Ok(Fill::Eof) => return Next::End(Flow::Close),
                Ok(Fill::Timeout) => {
                    self.io
                        .push(&StatusResponse::bye("Autologout; idle for too long."));
                    return Next::End(Flow::Close);
                }
                Ok(Fill::Shutdown) => {
                    self.io.push(&StatusResponse::bye("Server shutting down."));
                    return Next::End(Flow::Close);
                }
                Err(error) => return Next::End(Flow::Fail(error)),
            }
        }
    }

    async fn serve(&mut self) -> Flow {
        loop {
            let item = match self.next().await {
                Next::Item(item) => item,
                Next::End(flow) => return flow,
            };
            let flow = match item {
                Err(error) => {
                    self.io.push(&error.response());
                    if error.is_fatal() {
                        self.io.push(&StatusResponse::bye("Connection closing."));
                        return Flow::Close;
                    }
                    self.bad_counted()
                }
                Ok(Received::LiteralWanted { size, kind }) => self.literal_wanted(size, kind).await,
                Ok(Received::Line(_)) => {
                    // Aucune ligne brute n'est attendue hors d'un échange (récepteur cohérent)
                    self.io.push(&StatusResponse::bad("Unexpected line."));
                    self.bad_counted()
                }
                Ok(Received::Request(request)) => self.request(request).await,
            };
            if !matches!(flow, Flow::Continue) {
                return flow;
            }
            if self.io.session.shutdown.is_cancelled() {
                self.io.push(&StatusResponse::bye("Server shutting down."));
                return Flow::Close;
            }
        }
    }

    /// `BAD` compté : au-delà de la limite, `* BYE` et fermeture.
    fn bad_counted(&mut self) -> Flow {
        self.bad = self.bad.saturating_add(1);
        let limit = if self.user.is_some() {
            MAX_BAD_AUTHENTICATED
        } else {
            MAX_BAD_UNAUTHENTICATED
        };
        if self.bad >= limit {
            self.io
                .push(&StatusResponse::bye("Too many protocol errors."));
            return Flow::Close;
        }
        Flow::Continue
    }

    /// Littéral synchronisé annoncé : accepté (`+`), ou refusé avant lecture (message
    /// d'`APPEND` au-delà de `APPENDLIMIT`, du quota ou du budget, décisions I4 et I25).
    async fn literal_wanted(
        &mut self,
        size: u32,
        kind: lyxal_mail_proto::imap::LiteralKind,
    ) -> Flow {
        let refusal = match kind {
            lyxal_mail_proto::imap::LiteralKind::Argument => None,
            lyxal_mail_proto::imap::LiteralKind::AppendMessage => self.append_admission(size).await,
        };
        match refusal {
            None => {
                continuation(&mut self.io.out, "Ready for literal data.");
                self.receiver.accept_literal();
                Flow::Continue
            }
            Some(response) => {
                let tag = self.receiver.refuse_literal().unwrap_or_default();
                self.finish(&tag, response);
                Flow::Continue
            }
        }
    }

    /// Écrit la réponse étiquetée et note son issue (et sa position, pour y insérer avant elle
    /// les annonces dues à une notification).
    pub(super) fn finish(&mut self, tag: &str, response: StatusResponse) {
        self.outcome = match response.rtype {
            lyxal_mail_proto::imap::ResponseType::Bad => Outcome::Bad,
            lyxal_mail_proto::imap::ResponseType::No => Outcome::No,
            _ => Outcome::Ok,
        };
        self.tagged_at = Some(self.io.out.len());
        self.io.push(&response.with_tag(tag));
    }

    /// Réponse étiquetée d'une erreur d'un service, comptée si son code est inattendu.
    pub(super) fn finish_error(&mut self, tag: &str, error: &MailError, context: ErrorContext) {
        let translated = response_for(error, context);
        if translated.unexpected {
            self.shared.metrics.unexpected();
            tracing::warn!(code = %error.code(), "code d'erreur sans réponse IMAP");
        }
        self.finish(tag, translated.response);
    }

    async fn request(&mut self, request: lyxal_mail_proto::imap::Request) -> Flow {
        let command = request.command;
        let started = Instant::now();
        self.commands += 1;
        self.tagged_at = None;
        tracing::debug!(session = %self.session_label(), command = command.as_str(), "commande IMAP");
        let (tag, parsed) = match request.parse(self.ctx) {
            Ok(parsed) => parsed,
            Err(failure) => {
                // Message d'APPEND réservé pour une commande illisible : rendu
                self.append_memory = None;
                self.finish(&failure.tag, failure.error.response());
                self.record(command, started);
                return if matches!(self.outcome, Outcome::Bad) {
                    self.bad_counted()
                } else {
                    Flow::Continue
                };
            }
        };
        let flow = match self.allowed(command) {
            Err(response) => {
                self.append_memory = None;
                self.finish(&tag, response);
                Flow::Continue
            }
            Ok(()) => {
                self.pace().await;
                let flow = self.dispatch(&tag, parsed).await;
                if matches!(flow, Flow::Continue) {
                    self.announce_notified(command).await;
                }
                flow
            }
        };
        self.append_memory = None;
        self.record(command, started);
        if !matches!(flow, Flow::Continue) {
            return flow;
        }
        if matches!(self.outcome, Outcome::Bad) {
            self.bad_counted()
        } else {
            self.bad = 0;
            Flow::Continue
        }
    }

    fn record(&self, command: Command, started: Instant) {
        let elapsed = started.elapsed();
        self.shared.metrics.command(
            command.as_str(),
            self.outcome,
            u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX),
        );
        if elapsed >= SLOW_COMMAND {
            tracing::info!(
                session = %self.session_label(),
                command = command.as_str(),
                duration_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
                "commande IMAP lente"
            );
        }
    }

    /// Cadence du compte dépassée : la commande attend la fin de la fenêtre (aucun refus).
    async fn pace(&mut self) {
        let Some(user) = &self.user else {
            return;
        };
        if let Some(delay) = self.shared.accounts.command(&user.account) {
            self.shared.metrics.delayed();
            let cancel = self.io.session.shutdown.clone();
            tokio::select! {
                () = cancel.cancelled() => {}
                () = tokio::time::sleep(delay) => {}
            }
        }
    }

    /// Commande permise dans l'état de la session (RFC 9051 §3).
    fn allowed(&self, command: Command) -> Result<(), StatusResponse> {
        match command {
            Command::Capability | Command::Noop | Command::Logout | Command::Id => Ok(()),
            Command::StartTls | Command::Login | Command::Authenticate => {
                if self.user.is_some() {
                    Err(StatusResponse::bad("Already authenticated."))
                } else {
                    Ok(())
                }
            }
            _ if self.user.is_none() => Err(StatusResponse::bad("Not authenticated.")),
            Command::Close
            | Command::Unselect
            | Command::Expunge(_)
            | Command::Search(_)
            | Command::Sort(_)
            | Command::Thread(_)
            | Command::Fetch(_)
            | Command::Store(_)
            | Command::Copy(_)
            | Command::Move(_)
            | Command::Check
                if self.selected.is_none() =>
            {
                Err(StatusResponse::bad("No mailbox selected."))
            }
            _ => Ok(()),
        }
    }

    async fn dispatch(&mut self, tag: &str, command: ParsedCommand) -> Flow {
        match command {
            ParsedCommand::Capability => {
                CapabilityResponse {
                    capabilities: self.capabilities(),
                }
                .serialize_into(&mut self.io.out);
                self.finish(tag, StatusResponse::completed(Command::Capability));
                Flow::Continue
            }
            ParsedCommand::Noop => self.noop(tag, Command::Noop).await,
            ParsedCommand::Check => self.noop(tag, Command::Check).await,
            ParsedCommand::Logout => {
                self.io.push(&StatusResponse::bye("Logging out."));
                self.finish(tag, StatusResponse::completed(Command::Logout));
                Flow::Close
            }
            ParsedCommand::Id(arguments) => {
                if self.user.is_none() {
                    self.client_name = arguments.client_name;
                }
                lyxal_mail_proto::imap::response::id::Response.serialize_into(&mut self.io.out);
                self.finish(tag, StatusResponse::completed(Command::Id));
                Flow::Continue
            }
            ParsedCommand::StartTls => self.start_tls(tag).await,
            ParsedCommand::Login(arguments) => {
                self.login(tag, arguments.credentials, Command::Login).await
            }
            ParsedCommand::Authenticate(arguments) => self.authenticate(tag, arguments).await,
            ParsedCommand::Enable(arguments) => {
                self.enable(tag, arguments);
                Flow::Continue
            }
            ParsedCommand::Idle => self.idle(tag).await,
            ParsedCommand::Search(arguments) => self.search(tag, arguments).await,
            ParsedCommand::Sort(arguments) => self.sort(tag, arguments).await,
            ParsedCommand::Thread(arguments) => self.thread(tag, arguments).await,
            ParsedCommand::Namespace => {
                lyxal_mail_proto::imap::response::namespace::Response
                    .serialize_into(&mut self.io.out);
                self.finish(tag, StatusResponse::completed(Command::Namespace));
                Flow::Continue
            }
            ParsedCommand::SetQuota => {
                self.finish(
                    tag,
                    StatusResponse::no("Quotas are set by the administration.")
                        .with_code(ResponseCode::NoPerm),
                );
                Flow::Continue
            }
            ParsedCommand::Select(arguments) => self.select(tag, arguments, false).await,
            ParsedCommand::Examine(arguments) => self.select(tag, arguments, true).await,
            ParsedCommand::Create(arguments) => self.create(tag, arguments).await,
            ParsedCommand::Delete(arguments) => self.delete(tag, arguments).await,
            ParsedCommand::Rename(arguments) => self.rename(tag, arguments).await,
            ParsedCommand::Subscribe(arguments) => self.subscribe(tag, arguments, true).await,
            ParsedCommand::Unsubscribe(arguments) => self.subscribe(tag, arguments, false).await,
            ParsedCommand::List(arguments) => self.list(tag, arguments, false).await,
            ParsedCommand::Lsub(arguments) => self.list(tag, arguments, true).await,
            ParsedCommand::Status(arguments) => self.status(tag, arguments).await,
            ParsedCommand::GetQuota(arguments) => self.quota(tag, arguments, false).await,
            ParsedCommand::GetQuotaRoot(arguments) => self.quota(tag, arguments, true).await,
            ParsedCommand::Append(arguments) => self.append(tag, arguments).await,
            ParsedCommand::Close => self.close(tag, true).await,
            ParsedCommand::Unselect => self.close(tag, false).await,
            ParsedCommand::Expunge => self.expunge(tag, None).await,
            ParsedCommand::UidExpunge(set) => self.expunge(tag, Some(set)).await,
            ParsedCommand::Fetch(arguments) => self.fetch(tag, arguments).await,
            ParsedCommand::Store(arguments) => self.store(tag, arguments).await,
            ParsedCommand::Copy(arguments) => self.copy_move(tag, arguments, false).await,
            ParsedCommand::Move(arguments) => self.copy_move(tag, arguments, true).await,
        }
    }

    /// `NOOP` et `CHECK` : dans l'état sélectionné, relecture des changements du dossier et
    /// annonces (effacements compris).
    async fn noop(&mut self, tag: &str, command: Command) -> Flow {
        if self.selected.is_some() {
            if let Err(flow) = self.refresh(tag).await {
                return flow;
            }
            self.write_updates(true);
        }
        self.finish(tag, StatusResponse::completed(command));
        Flow::Continue
    }

    /// `ENABLE` (RFC 5161) : `IMAP4rev2`, `UTF8=ACCEPT`, `CONDSTORE` et `QRESYNC` (qui active
    /// aussi `CONDSTORE`, RFC 7162 §3.2.3).
    fn enable(
        &mut self,
        tag: &str,
        arguments: lyxal_mail_proto::imap::response::enable::Arguments,
    ) {
        use lyxal_mail_proto::imap::response::enable::{Enableable, Response};
        let mut enabled = Vec::new();
        for capability in arguments.capabilities {
            match capability {
                Enableable::Imap4rev2 => {
                    self.ctx.version = ProtocolVersion::Rev2;
                    enabled.push(capability);
                }
                Enableable::Utf8Accept => {
                    self.ctx.utf8_accept = true;
                    enabled.push(capability);
                }
                Enableable::CondStore => {
                    self.enable_condstore();
                    enabled.push(capability);
                }
                Enableable::QResync => {
                    self.qresync = true;
                    self.enable_condstore();
                    enabled.push(capability);
                }
            }
        }
        Response { enabled }.serialize_into(&mut self.io.out);
        self.finish(tag, StatusResponse::completed(Command::Enable));
    }

    /// `STARTTLS` : `OK`, puis poignée de main ; une entrée lue d'avance ferme la connexion
    /// (injection de commandes en clair, lot 3).
    async fn start_tls(&mut self, tag: &str) -> Flow {
        if !self.io.session.can_start_tls() {
            self.finish(tag, StatusResponse::bad("STARTTLS not available."));
            return Flow::Continue;
        }
        self.finish(tag, StatusResponse::ok("Begin TLS negotiation now."));
        if let Err(error) = self.io.flush().await {
            return Flow::Fail(error);
        }
        let mut pending = self.io.pending().to_vec();
        if self.receiver.has_partial_input() && pending.is_empty() {
            pending.push(0);
        }
        match self.io.session.start_tls(&pending).await {
            Ok(()) => {
                self.io.consume(usize::MAX);
                Flow::Continue
            }
            Err(error) => Flow::Fail(error),
        }
    }

    /// `AUTHENTICATE PLAIN` (réponse initiale de SASL-IR, ou continuation `+`).
    async fn authenticate(
        &mut self,
        tag: &str,
        arguments: lyxal_mail_proto::imap::response::authenticate::Arguments,
    ) -> Flow {
        use lyxal_mail_proto::imap::response::authenticate::Mechanism;
        if !self.is_tls() {
            return self.privacy_required(tag);
        }
        if arguments.mechanism != Mechanism::Plain {
            self.shared.metrics.auth_malformed();
            self.finish(
                tag,
                StatusResponse::no("Unsupported authentication mechanism.")
                    .with_code(ResponseCode::Cannot),
            );
            return Flow::Continue;
        }
        let element: SaslData = match arguments.initial_response {
            Some(element) => element,
            None => {
                continuation(&mut self.io.out, "");
                self.receiver.expect_line();
                match self.next().await {
                    Next::Item(Ok(Received::Line(line))) => line,
                    Next::Item(Ok(_)) => {
                        self.finish(tag, StatusResponse::bad("Expected a SASL response."));
                        return Flow::Continue;
                    }
                    Next::Item(Err(error)) => {
                        self.io.push(&error.response());
                        return if error.is_fatal() {
                            Flow::Close
                        } else {
                            Flow::Continue
                        };
                    }
                    Next::End(flow) => return flow,
                }
            }
        };
        match read_plain(&element) {
            Ok(credentials) => self.login(tag, credentials, Command::Authenticate).await,
            Err(SaslError::Cancelled) => {
                self.finish(tag, StatusResponse::bad("Authentication cancelled."));
                Flow::Continue
            }
            Err(SaslError::AuthzidRefused) => {
                self.shared.metrics.auth_malformed();
                self.login_failed(tag, LoginRefusal::Invalid)
            }
            Err(_) => {
                self.shared.metrics.auth_malformed();
                self.finish(tag, StatusResponse::bad("Invalid SASL response."));
                Flow::Continue
            }
        }
    }

    fn privacy_required(&mut self, tag: &str) -> Flow {
        self.finish(
            tag,
            StatusResponse::no("Authentication requires TLS.")
                .with_code(ResponseCode::PrivacyRequired),
        );
        Flow::Continue
    }

    /// Mot de passe d'application vérifié par l'hôte, puis compte de la session (état,
    /// plafond des connexions par compte, `APPENDLIMIT`).
    async fn login(&mut self, tag: &str, credentials: Credentials, command: Command) -> Flow {
        if !self.is_tls() {
            return self.privacy_required(tag);
        }
        let attempt = LoginAttempt {
            credentials,
            client: self.ip,
            protocol: MailProtocol::Imap,
            client_name: self.client_name.clone(),
        };
        let mut user = match self.shared.authenticator.authenticate(attempt).await {
            Ok(user) => user,
            Err(refusal) => return self.login_failed(tag, refusal),
        };
        let store = match user.store().await {
            Ok(store) => store,
            Err(refusal) => return self.login_failed(tag, refusal),
        };
        let account = match store.account_get(AccountGetParams { account: None }).await {
            Ok(account) if account.state == "active" => account,
            Ok(_) => {
                self.auth_log("account_unavailable");
                self.finish(
                    tag,
                    StatusResponse::no("Mailbox unavailable.").with_code(ResponseCode::Unavailable),
                );
                return Flow::Continue;
            }
            Err(error) => {
                self.auth_log("account_unavailable");
                self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox);
                if self.outcome == Outcome::Bad {
                    self.outcome = Outcome::No;
                }
                return Flow::Continue;
            }
        };
        let account_key = account.id.to_sql();
        let Some(guard) = self.shared.accounts.acquire(&account_key) else {
            self.shared.metrics.account_limit();
            self.auth_log("account_limit");
            self.io.push(&StatusResponse::bye(
                "Too many connections for this account.",
            ));
            self.finish(
                tag,
                StatusResponse::no("Too many connections for this account.")
                    .with_code(ResponseCode::Limit),
            );
            return Flow::Close;
        };
        let organization_limit = store
            .settings_get(SettingsGetParams {
                tenant: Some(account.tenant.to_sql()),
            })
            .await
            .ok()
            .and_then(|settings| u32::try_from(settings.effective.max_message_bytes).ok());
        let append_limit = organization_limit
            .unwrap_or(u32::MAX)
            .min(self.shared.config.max_append_bytes);
        self.user = Some(User {
            user,
            account: guard.account().to_string(),
            append_limit,
            changes: self.shared.changes.subscribe(guard.account()),
            _guard: guard,
        });
        self.receiver.set_authenticated(true);
        self.set_gauge(Gauge::Authenticated);
        self.shared.metrics.auth_succeeded();
        self.auth_log("success");
        self.finish(
            tag,
            StatusResponse::completed(command)
                .with_code(ResponseCode::Capability(self.capabilities())),
        );
        Flow::Continue
    }

    /// Échec d'authentification : `NO [AUTHENTICATIONFAILED]`, `* BYE` au dernier échec permis ;
    /// adresse bloquée par `lyxal_auth` : `NO [UNAVAILABLE]` et `* BYE` ; panne :
    /// `NO [UNAVAILABLE]` ; nœud plein : `NO [LIMIT]`. Aucun bannissement réseau (décision E14).
    fn login_failed(&mut self, tag: &str, refusal: LoginRefusal) -> Flow {
        self.shared.metrics.auth_refused(refusal);
        match refusal {
            LoginRefusal::Invalid | LoginRefusal::Forbidden => {
                self.auth_failures = self.auth_failures.saturating_add(1);
                self.auth_log(refusal.as_str());
                let closing = self.auth_failures >= self.shared.config.max_auth_failures;
                if closing {
                    self.io
                        .push(&StatusResponse::bye("Too many authentication failures."));
                }
                self.finish(
                    tag,
                    StatusResponse::no("Authentication failed.")
                        .with_code(ResponseCode::AuthenticationFailed),
                );
                if closing {
                    Flow::Close
                } else {
                    Flow::Continue
                }
            }
            LoginRefusal::Locked => {
                self.auth_log(refusal.as_str());
                self.io
                    .push(&StatusResponse::bye("Too many authentication failures."));
                self.finish(
                    tag,
                    StatusResponse::no("Too many authentication failures, try again later.")
                        .with_code(ResponseCode::Unavailable),
                );
                Flow::Close
            }
            LoginRefusal::Unavailable => {
                self.auth_log(refusal.as_str());
                self.finish(
                    tag,
                    StatusResponse::no("Temporary authentication failure.")
                        .with_code(ResponseCode::Unavailable),
                );
                Flow::Continue
            }
            LoginRefusal::Full => {
                self.auth_log(refusal.as_str());
                self.finish(
                    tag,
                    StatusResponse::no(TOO_MANY_SESSIONS).with_code(ResponseCode::Limit),
                );
                Flow::Continue
            }
        }
    }

    /// Ligne du journal d'une authentification : session, réseau masqué, issue ; ni identifiant
    /// ni mot de passe.
    fn auth_log(&self, outcome: &str) {
        tracing::info!(
            session = %self.session_label(),
            network = %Network::masked(self.ip),
            outcome,
            failures = self.auth_failures,
            "authentification IMAP"
        );
    }

    /// Store au nom de l'utilisateur (jeton renouvelé au besoin). Session révoquée ou
    /// expirée, permission retirée : `* BYE` et fermeture ; panne : `NO [UNAVAILABLE]`.
    pub(super) async fn user_store(&mut self, tag: &str) -> Result<MailStore, Flow> {
        let Some(user) = self.user.as_mut() else {
            self.finish(tag, StatusResponse::bad("Not authenticated."));
            return Err(Flow::Continue);
        };
        match user.user.store().await {
            Ok(store) => Ok(store),
            Err(LoginRefusal::Unavailable) => {
                self.finish(
                    tag,
                    StatusResponse::no("Temporarily unavailable.")
                        .with_code(ResponseCode::Unavailable),
                );
                Err(Flow::Continue)
            }
            Err(refusal @ LoginRefusal::Full) => Err(self.login_failed(tag, refusal)),
            Err(refusal) => {
                self.auth_log(refusal.as_str());
                self.user = None;
                self.io
                    .push(&StatusResponse::bye("Authentication no longer valid."));
                Err(Flow::Close)
            }
        }
    }

    /// Réserve la mémoire de la vue sélectionnée (au-delà de la base de la connexion).
    pub(super) fn reserve_view(&mut self, bytes: u64) -> bool {
        let wanted = self.memory_base.saturating_add(bytes);
        let memory = &mut self.io.session.memory;
        if memory.reserved() > wanted {
            memory.shrink_to(wanted);
            return true;
        }
        memory.try_reserve_within_limit(wanted).is_ok()
    }

    /// Quitte le dossier sélectionné (mémoire de la vue rendue).
    pub(super) fn deselect(&mut self) {
        if self.selected.take().is_some() {
            let base = self.memory_base;
            self.io.session.memory.shrink_to(base);
            self.set_gauge(Gauge::Authenticated);
        }
    }

    /// Entre dans l'état sélectionné.
    pub(super) fn enter_selected(&mut self, view: SelectedMailbox) {
        self.selected = Some(view);
        self.set_gauge(Gauge::Selected);
    }
}
