// SPDX-License-Identifier: AGPL-3.0-only

//! Session POP3 (plan du lot 9, §6.2) : états d'autorisation et de transaction (RFC 1939 §3),
//! une commande à la fois (les commandes enchaînées attendent dans le tampon d'entrée),
//! délai d'inactivité de l'écoute, budget mémoire, authentification par mot de passe
//! d'application sous TLS, photographie de la boîte, envoi des messages en flux, effacements
//! à `QUIT`.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`pop3/src/{client,session,op}`) et de la
//! session IMAP du lot 8, sans code repris.

use futures::StreamExt;
use lyxal_mail_proto::pop3::{
    response, Capabilities, Command, DotStuffer, Mechanism, MessageEnd, Password, Received,
    Receiver, RequestError, ResponseCode, TopFilter,
};
use lyxal_mail_proto::sasl::{read_plain, Credentials, SaslData, SaslError};
use lyxal_surreal::{ConflictReplay, LyxalSurrealError, ToSql};
use roaring::RoaringBitmap;
use std::future::Future;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::config::{MAX_AUTH_FAILURES, WRITE_ATTEMPTS};
use super::errors::response_for;
use super::metrics::Pop3Metrics;
use super::Shared;
use crate::error::MailError;
use crate::grant::MailboxGrant;
use crate::login::{LoginAttempt, LoginRefusal, MailUser, TOO_MANY_SESSIONS};
use crate::models::{
    AccountGetParams, ExpungeParams, FlagsSetParams, MailboxListParams, MessageKeysParams,
    MessageListParams, MessageTarget,
};
use crate::net::{AccountGuard, MailProtocol, NetError, Session, SessionEnd};
use crate::smtp::Network;
use crate::store::MailStore;

/// Octets lus au plus par lecture sur la connexion.
const READ_CHUNK: usize = 16 * 1024;
/// Réponses accumulées au-delà desquelles elles sont envoyées (listes et messages écrits par
/// morceaux, jamais entiers en mémoire).
const FLUSH_THRESHOLD: usize = 64 * 1024;
/// Mémoire réservée pendant l'envoi d'un message : réponses en attente, morceau déchiffré et
/// sa copie bourrée (au plus le double).
const MESSAGE_BUFFER: u64 = 4 * FLUSH_THRESHOLD as u64;
/// UID et tailles lus par appel de `fn::mail_message_keys` (projection `size`).
const UID_PAGE: u32 = 50_000;
/// Octets comptés par message de la photographie : UID (4), taille (8), marque de `DELE`
/// (un bit, compté un octet).
const SNAPSHOT_ENTRY_BYTES: u64 = 13;
/// UID par appel d'écriture (lots des fonctions `fn::mail_message_*`).
const WRITE_BATCH: usize = 500;
/// Lignes refusées d'affilée avant l'authentification, puis après.
const MAX_ERRORS_UNAUTHENTICATED: u32 = 3;
const MAX_ERRORS_AUTHENTICATED: u32 = 10;
/// Commande au-delà de laquelle une ligne « commande lente » est journalisée.
const SLOW_COMMAND: Duration = Duration::from_secs(5);

/// Suite de la session après une commande.
enum Flow {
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
    Item(Result<Received, RequestError>),
    End(Flow),
}

/// Boîte ouverte (état de transaction) : photographie de `INBOX` à l'authentification.
struct Maildrop {
    user: Box<dyn MailUser>,
    /// Dossier `INBOX` (`mail_mailbox:<clé>`).
    mailbox: String,
    uid_validity: u32,
    /// UID croissants ; le message `n` est à l'indice `n - 1`.
    uids: Vec<u32>,
    /// Tailles rangées, en octets.
    sizes: Vec<u64>,
    /// Indices marqués par `DELE`.
    deleted: RoaringBitmap,
    _guard: AccountGuard,
}

impl Maildrop {
    /// Indice d'un message non marqué, ou le texte du refus.
    fn live(&self, msg: u32) -> Result<usize, &'static str> {
        let number = msg.checked_sub(1).ok_or("No such message.")?;
        let index = usize::try_from(number).map_err(|_| "No such message.")?;
        if index >= self.uids.len() {
            return Err("No such message.");
        }
        if self.deleted.contains(number) {
            return Err("Message is marked as deleted.");
        }
        Ok(index)
    }

    /// Messages non marqués et leur volume.
    fn totals(&self) -> (u64, u64) {
        self.sizes
            .iter()
            .zip(0u32..)
            .filter(|(_, index)| !self.deleted.contains(*index))
            .fold((0u64, 0u64), |(count, size), (bytes, _)| {
                (count + 1, size.saturating_add(*bytes))
            })
    }
}

/// Écriture rejouée tant qu'elle échoue sur un conflit de transaction (annulée par la base,
/// sans effet), [`WRITE_ATTEMPTS`] essais au plus ; chaque rejeu et chaque refus final sont
/// comptés.
async fn replayed<T, F, Fut>(metrics: &Pop3Metrics, call: F) -> Result<T, LyxalSurrealError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, LyxalSurrealError>>,
{
    let result = ConflictReplay::new(WRITE_ATTEMPTS.saturating_sub(1))
        .run_with(|error| Some(error), || metrics.conflict_replayed(), call)
        .await;
    if result
        .as_ref()
        .is_err_and(LyxalSurrealError::is_transient_conflict)
    {
        metrics.conflict_refused();
    }
    result
}

/// UID d'un entier rangé (1 à 4 294 967 295).
fn uid_of(value: i64) -> Option<u32> {
    u32::try_from(value).ok().filter(|uid| *uid > 0)
}

/// Une session POP3.
pub(crate) struct Pop3Session {
    shared: Arc<Shared>,
    session: Session,
    receiver: Receiver,
    input: Vec<u8>,
    pos: usize,
    out: Vec<u8>,
    received: u64,
    sent: u64,
    /// Boîte ouverte : état de transaction.
    maildrop: Option<Maildrop>,
    /// Identifiant reçu par `USER`, en attente de `PASS`.
    user_name: Option<String>,
    auth_failures: u32,
    /// Lignes refusées d'affilée.
    errors: u32,
    /// Issue de la dernière réponse (mesures).
    ok: bool,
    ip: IpAddr,
    started: Instant,
    commands: u64,
    /// Mémoire de la connexion réservée à l'acceptation.
    memory_base: u64,
    /// Mémoire demandée pour la photographie de la boîte (tenue à part : la réservation est
    /// arrondie au pas de 64 Kio).
    snapshot_bytes: u64,
}

impl Pop3Session {
    pub(crate) fn new(shared: Arc<Shared>, session: Session) -> Self {
        let ip = session.info.remote.ip();
        let memory_base = session.memory.reserved();
        Self {
            shared,
            session,
            receiver: Receiver::new(),
            input: Vec::new(),
            pos: 0,
            out: Vec::new(),
            received: 0,
            sent: 0,
            maildrop: None,
            user_name: None,
            auth_failures: 0,
            errors: 0,
            ok: true,
            ip,
            started: Instant::now(),
            commands: 0,
            memory_base,
            snapshot_bytes: 0,
        }
    }

    fn is_tls(&self) -> bool {
        self.session.info.tls.is_tls()
    }

    fn session_label(&self) -> String {
        format!("{:x}", self.session.info.session_id)
    }

    fn reply_ok(&mut self, text: &str) {
        self.ok = true;
        response::ok(&mut self.out, text);
    }

    fn reply_err(&mut self, code: Option<ResponseCode>, text: &str) {
        self.ok = false;
        response::err(&mut self.out, code, text);
    }

    /// Réponse `-ERR` d'une erreur d'un service, comptée si son code est inattendu.
    fn reply_error(&mut self, error: &MailError) {
        let translated = response_for(error);
        if translated.unexpected {
            self.shared.metrics.unexpected();
            tracing::warn!(code = %error.code(), "code d'erreur sans réponse POP3");
        }
        self.reply_err(translated.code, translated.text);
    }

    // ------------------------------------------------------------------ connexion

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

    async fn flush(&mut self) -> Result<(), NetError> {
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

    async fn flush_if_large(&mut self) -> Result<(), NetError> {
        if self.out.len() >= FLUSH_THRESHOLD {
            self.flush().await?;
        }
        Ok(())
    }

    /// Lit la suite de l'entrée (réponses en attente envoyées d'abord).
    async fn fill(&mut self) -> Result<Fill, NetError> {
        self.flush().await?;
        let deadline = tokio::time::Instant::now() + self.session.limits.idle;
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

    /// Élément suivant du client : commande ou ligne SASL attendue. Délai dépassé ou arrêt
    /// du nœud : `-ERR` puis fermeture, sans rien effacer (RFC 1939 §3).
    async fn next(&mut self) -> Next {
        loop {
            let ingested = self.receiver.ingest(&self.input[self.pos..]);
            self.consume(ingested.consumed);
            if let Some(item) = ingested.item {
                return Next::Item(item);
            }
            if ingested.consumed > 0 {
                continue;
            }
            match self.fill().await {
                Ok(Fill::Data) => {}
                Ok(Fill::Eof) => return Next::End(Flow::Close),
                Ok(Fill::Timeout) => {
                    self.reply_err(None, "Autologout; idle for too long.");
                    return Next::End(Flow::Close);
                }
                Ok(Fill::Shutdown) => {
                    self.reply_err(Some(ResponseCode::SysTemp), "Server shutting down.");
                    return Next::End(Flow::Close);
                }
                Err(error) => return Next::End(Flow::Fail(error)),
            }
        }
    }

    /// Sert la connexion jusqu'à sa fin.
    pub(crate) async fn run(mut self) -> SessionEnd {
        self.shared.metrics.session_opened();
        self.reply_ok("POP3 server ready.");
        let flow = self.serve().await;
        let flushed = self.flush().await;
        let _ = self.session.stream().shutdown().await;
        let outcome = match (&flow, &flushed) {
            (Flow::Fail(_), _) | (_, Err(_)) => "failed",
            _ if self.session.shutdown.is_cancelled() => "shutdown",
            _ => "closed",
        };
        tracing::info!(
            session = %self.session_label(),
            network = %Network::masked(self.ip),
            duration_ms = u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX),
            commands = self.commands,
            bytes_received = self.received,
            bytes_sent = self.sent,
            outcome,
            "session POP3 terminée"
        );
        self.shared.metrics.bytes(self.received, self.sent);
        self.shared.metrics.session_closed(self.maildrop.is_some());
        match (flow, flushed) {
            (Flow::Fail(error), _) => SessionEnd::Failed(error),
            (_, Err(error)) => SessionEnd::Failed(error),
            _ if self.session.shutdown.is_cancelled() => SessionEnd::ClosedOnShutdown,
            _ => SessionEnd::Closed,
        }
    }

    async fn serve(&mut self) -> Flow {
        loop {
            let flow = match self.next().await {
                Next::End(flow) => return flow,
                Next::Item(Ok(Received::Command(command))) => {
                    self.errors = 0;
                    self.command(command).await
                }
                Next::Item(Ok(Received::SaslLine(_))) => {
                    // Aucune ligne SASL n'est attendue hors d'un échange (récepteur cohérent)
                    self.reply_err(None, "Unexpected line.");
                    self.refused_line()
                }
                Next::Item(Err(error)) => {
                    self.reply_err(None, error.message());
                    self.refused_line()
                }
            };
            if !matches!(flow, Flow::Continue) {
                return flow;
            }
            if self.session.shutdown.is_cancelled() {
                self.reply_err(Some(ResponseCode::SysTemp), "Server shutting down.");
                return Flow::Close;
            }
        }
    }

    /// Ligne refusée comptée : au-delà de la limite, fermeture.
    fn refused_line(&mut self) -> Flow {
        self.errors = self.errors.saturating_add(1);
        let limit = if self.maildrop.is_some() {
            MAX_ERRORS_AUTHENTICATED
        } else {
            MAX_ERRORS_UNAUTHENTICATED
        };
        if self.errors >= limit {
            self.reply_err(None, "Too many protocol errors.");
            return Flow::Close;
        }
        Flow::Continue
    }

    async fn command(&mut self, command: Command) -> Flow {
        let name = command.name();
        let started = Instant::now();
        self.commands += 1;
        tracing::debug!(session = %self.session_label(), command = name, "commande POP3");
        let flow = self.dispatch(command).await;
        let elapsed = started.elapsed();
        self.shared.metrics.command(
            name,
            self.ok,
            u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX),
        );
        if elapsed >= SLOW_COMMAND {
            tracing::info!(
                session = %self.session_label(),
                command = name,
                duration_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
                "commande POP3 lente"
            );
        }
        flow
    }

    /// Commande dans l'état de la session (RFC 1939 §4 à §6, RFC 2449, 2595, 5034, 6856).
    async fn dispatch(&mut self, command: Command) -> Flow {
        let authenticated = self.maildrop.is_some();
        match command {
            Command::Capa => {
                Capabilities {
                    stls: !authenticated && self.session.can_start_tls(),
                    authentication: !authenticated && self.is_tls(),
                }
                .write(&mut self.out);
                self.ok = true;
                Flow::Continue
            }
            Command::Quit if authenticated => self.quit().await,
            Command::Quit => {
                self.reply_ok("Goodbye.");
                Flow::Close
            }
            Command::User { .. }
            | Command::Pass { .. }
            | Command::Auth { .. }
            | Command::Stls
            | Command::Utf8
                if authenticated =>
            {
                self.reply_err(None, "Already authenticated.");
                Flow::Continue
            }
            Command::User { name } => {
                self.user(name);
                Flow::Continue
            }
            Command::Pass { password } => self.pass(password).await,
            Command::Auth {
                mechanism,
                initial_response,
            } => self.auth(mechanism, initial_response).await,
            Command::Stls => self.stls().await,
            Command::Utf8 => {
                // RFC 6856 §2 : état d'autorisation seulement ; les messages sont servis tels
                // qu'ils sont rangés, avec ou sans `UTF8`
                self.reply_ok("UTF8 enabled.");
                Flow::Continue
            }
            _ if !authenticated => {
                self.reply_err(None, "Not authenticated.");
                Flow::Continue
            }
            Command::Stat => {
                self.stat();
                Flow::Continue
            }
            Command::List { msg } => self.list(msg, false).await,
            Command::Uidl { msg } => self.list(msg, true).await,
            Command::Retr { msg } => self.retr(msg, None).await,
            Command::Top { msg, lines } => self.retr(msg, Some(lines)).await,
            Command::Dele { msg } => {
                self.dele(msg);
                Flow::Continue
            }
            Command::Rset => {
                self.rset();
                Flow::Continue
            }
            Command::Noop => {
                self.reply_ok("");
                Flow::Continue
            }
        }
    }

    // ------------------------------------------------------------- autorisation

    fn privacy_required(&mut self) {
        self.reply_err(Some(ResponseCode::SysPerm), "Authentication requires TLS.");
    }

    /// `USER name` : gardé jusqu'au `PASS` suivant (jamais recopié dans la réponse).
    fn user(&mut self, name: String) {
        if !self.is_tls() {
            self.user_name = None;
            self.privacy_required();
            return;
        }
        self.user_name = Some(name);
        self.reply_ok("Send your password.");
    }

    /// `PASS string` après `USER`.
    async fn pass(&mut self, password: Password) -> Flow {
        let name = self.user_name.take();
        if !self.is_tls() {
            self.privacy_required();
            return Flow::Continue;
        }
        let Some(name) = name else {
            self.reply_err(None, "Send USER first.");
            return Flow::Continue;
        };
        match Credentials::new(name.as_bytes(), password.into_bytes()) {
            Ok(credentials) => self.login(credentials).await,
            Err(_) => {
                self.shared.metrics.auth_malformed();
                self.auth_rejected("Authentication failed.")
            }
        }
    }

    /// `AUTH PLAIN [initial-response]` (RFC 5034) : réponse initiale, ou continuation `+ `
    /// puis une ligne.
    async fn auth(&mut self, mechanism: Mechanism, initial: Option<SaslData>) -> Flow {
        self.user_name = None;
        if !self.is_tls() {
            self.privacy_required();
            return Flow::Continue;
        }
        if mechanism != Mechanism::Plain {
            self.shared.metrics.auth_malformed();
            self.reply_err(None, "Unsupported authentication mechanism.");
            return Flow::Continue;
        }
        let element = match initial {
            Some(element) => element,
            None => {
                self.out.extend_from_slice(b"+ \r\n");
                self.receiver.expect_sasl_line();
                match self.next().await {
                    Next::Item(Ok(Received::SaslLine(line))) => line,
                    Next::Item(Ok(Received::Command(_))) => {
                        self.reply_err(None, "Expected a SASL response.");
                        return Flow::Continue;
                    }
                    Next::Item(Err(error)) => {
                        self.shared.metrics.auth_malformed();
                        self.reply_err(None, error.message());
                        return Flow::Continue;
                    }
                    Next::End(flow) => return flow,
                }
            }
        };
        match read_plain(&element) {
            Ok(credentials) => self.login(credentials).await,
            Err(SaslError::Cancelled) => {
                self.reply_err(None, "Authentication cancelled.");
                Flow::Continue
            }
            Err(_) => {
                self.shared.metrics.auth_malformed();
                self.auth_rejected("Invalid SASL response.")
            }
        }
    }

    /// Échange illisible compté comme un échec d'authentification (`-ERR [AUTH]`) ; fermeture
    /// au dernier échec permis.
    fn auth_rejected(&mut self, text: &str) -> Flow {
        self.auth_failures = self.auth_failures.saturating_add(1);
        self.auth_log("malformed");
        self.reply_err(Some(ResponseCode::Auth), text);
        if self.auth_failures >= MAX_AUTH_FAILURES {
            Flow::Close
        } else {
            Flow::Continue
        }
    }

    /// `STLS` (RFC 2595 §4) : `+OK`, puis poignée de main ; une entrée lue d'avance ferme la
    /// connexion (injection de commandes en clair). L'identifiant d'un `USER` antérieur est
    /// oublié.
    async fn stls(&mut self) -> Flow {
        if !self.session.can_start_tls() {
            self.reply_err(None, "STLS not available.");
            return Flow::Continue;
        }
        self.reply_ok("Begin TLS negotiation now.");
        if let Err(error) = self.flush().await {
            return Flow::Fail(error);
        }
        let mut pending = self.pending().to_vec();
        if self.receiver.has_partial_input() && pending.is_empty() {
            pending.push(0);
        }
        match self.session.start_tls(&pending).await {
            Ok(()) => {
                self.consume(usize::MAX);
                self.receiver = Receiver::new();
                self.user_name = None;
                Flow::Continue
            }
            Err(error) => Flow::Fail(error),
        }
    }

    /// Mot de passe d'application vérifié par l'hôte, puis compte (état, plafond des
    /// connexions par compte) et photographie de la boîte.
    async fn login(&mut self, credentials: Credentials) -> Flow {
        let attempt = LoginAttempt {
            credentials,
            client: self.ip,
            protocol: MailProtocol::Pop3,
            client_name: None,
        };
        let mut user = match self.shared.authenticator.authenticate(attempt).await {
            Ok(user) => user,
            Err(refusal) => return self.login_failed(refusal),
        };
        let store = match user.store().await {
            Ok(store) => store,
            Err(refusal) => return self.login_failed(refusal),
        };
        let account = match store.account_get(AccountGetParams { account: None }).await {
            Ok(account) if account.state == "active" => account,
            Ok(_) => {
                self.auth_log("account_unavailable");
                self.reply_err(Some(ResponseCode::SysPerm), "Mailbox unavailable.");
                return Flow::Continue;
            }
            Err(error) => {
                self.auth_log("account_unavailable");
                self.reply_error(&MailError::from(error));
                return Flow::Continue;
            }
        };
        let Some(guard) = self.shared.accounts.acquire(&account.id.to_sql()) else {
            self.shared.metrics.account_limit();
            self.auth_log("account_limit");
            self.reply_err(
                Some(ResponseCode::InUse),
                "Too many connections for this account.",
            );
            return Flow::Close;
        };
        match self.open_maildrop(&store, user, guard).await {
            Ok(maildrop) => {
                let (count, size) = maildrop.totals();
                self.maildrop = Some(maildrop);
                self.shared.metrics.auth_succeeded();
                self.auth_log("success");
                self.reply_ok(&format!("Mailbox ready, {count} messages ({size} octets)."));
            }
            Err(failure) => {
                self.session.memory.shrink_to(self.memory_base);
                self.snapshot_bytes = 0;
                self.auth_log("mailbox_unavailable");
                match failure {
                    Ok(error) => self.reply_error(&error),
                    Err(text) => self.reply_err(Some(ResponseCode::SysTemp), text),
                }
            }
        }
        Flow::Continue
    }

    /// Photographie de `INBOX` : UID et tailles par pages, `pop3.max_messages` au plus (les plus
    /// anciens), mémoire réservée sur le budget du nœud. Un UID hors bornes ou désordonné, une
    /// taille négative : refus (jamais de photographie partielle).
    async fn open_maildrop(
        &mut self,
        store: &MailStore,
        user: Box<dyn MailUser>,
        guard: AccountGuard,
    ) -> Result<Maildrop, Result<MailError, &'static str>> {
        let boxes = store
            .mailbox_list(MailboxListParams::default())
            .await
            .map_err(|error| Ok(MailError::from(error)))?;
        let inbox = boxes
            .into_iter()
            .find(|mailbox| mailbox.role.as_deref() == Some("inbox"))
            .ok_or(Err("Mailbox unavailable."))?;
        let uid_validity = uid_of(inbox.uid_validity).ok_or_else(|| {
            self.unexpected_row();
            Err("Mailbox unavailable.")
        })?;
        let mailbox = inbox.id.to_sql();
        // Un seul contrôle du titulaire, puis tailles lues sous la session système de l'hôte
        let grant = MailboxGrant::check(store, &mailbox).await.map_err(Ok)?;
        let max = self.shared.config.max_messages;
        let mut uids: Vec<u32> = Vec::new();
        let mut sizes: Vec<u64> = Vec::new();
        let mut next = Some(1i64);
        while let Some(uid_min) = next {
            let loaded = u32::try_from(uids.len()).unwrap_or(u32::MAX);
            let wanted = UID_PAGE.min(max.saturating_sub(loaded));
            if wanted == 0 {
                self.shared.metrics.truncated();
                tracing::info!(
                    session = %self.session_label(),
                    max_messages = max,
                    "boîte POP3 coupée à pop3.max_messages (les plus anciens servis)"
                );
                break;
            }
            let page = self
                .shared
                .system
                .message_keys_sizes(MessageKeysParams {
                    uid_min: Some(uid_min),
                    limit: Some(i64::from(wanted)),
                    ..grant.keys()
                })
                .await
                .map_err(|error| Ok(MailError::from(error)))?;
            let total = (uids.len() + page.items.len()) as u64;
            if !self.reserve_snapshot(total.saturating_mul(SNAPSHOT_ENTRY_BYTES)) {
                return Err(Err("Server memory exhausted, try again later."));
            }
            uids.reserve(page.items.len());
            sizes.reserve(page.items.len());
            for row in &page.items {
                let uid = uid_of(row.uid).filter(|uid| uids.last().is_none_or(|last| uid > last));
                let (Some(uid), Ok(size)) = (uid, u64::try_from(row.size)) else {
                    self.unexpected_row();
                    return Err(Err("Mailbox unavailable."));
                };
                uids.push(uid);
                sizes.push(size);
            }
            next = page.next.and_then(|next| next.uid_min);
        }
        Ok(Maildrop {
            user,
            mailbox,
            uid_validity,
            uids,
            sizes,
            deleted: RoaringBitmap::new(),
            _guard: guard,
        })
    }

    /// Fiche illisible (UID hors bornes ou désordonné, taille négative) : comptée et
    /// journalisée, jamais ignorée.
    fn unexpected_row(&self) {
        self.shared.metrics.unexpected();
        tracing::warn!(
            session = %self.session_label(),
            "photographie POP3 refusée : UID ou taille hors bornes"
        );
    }

    /// Porte la mémoire de la photographie à `bytes` (au-delà de la base de la connexion).
    fn reserve_snapshot(&mut self, bytes: u64) -> bool {
        self.snapshot_bytes = bytes;
        self.session
            .memory
            .try_reserve_within_limit(self.memory_base.saturating_add(bytes))
            .is_ok()
    }

    /// Échec d'authentification : `-ERR [AUTH]`, fermeture au dernier échec permis ; adresse
    /// bloquée par `lyxal_auth` : `-ERR [SYS/TEMP]` et fermeture ; panne : `-ERR [SYS/TEMP]`.
    fn login_failed(&mut self, refusal: LoginRefusal) -> Flow {
        self.shared.metrics.auth_refused(refusal);
        self.auth_log(refusal.as_str());
        match refusal {
            LoginRefusal::Invalid | LoginRefusal::Forbidden => {
                self.auth_failures = self.auth_failures.saturating_add(1);
                self.reply_err(Some(ResponseCode::Auth), "Authentication failed.");
                if self.auth_failures >= MAX_AUTH_FAILURES {
                    Flow::Close
                } else {
                    Flow::Continue
                }
            }
            LoginRefusal::Locked => {
                self.reply_err(
                    Some(ResponseCode::SysTemp),
                    "Too many authentication failures, try again later.",
                );
                Flow::Close
            }
            LoginRefusal::Unavailable => {
                self.reply_err(
                    Some(ResponseCode::SysTemp),
                    "Temporary authentication failure.",
                );
                Flow::Continue
            }
            LoginRefusal::Full => {
                self.reply_err(Some(ResponseCode::SysTemp), TOO_MANY_SESSIONS);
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
            "authentification POP3"
        );
    }

    // -------------------------------------------------------------- transaction

    /// Store au nom de l'utilisateur (jeton renouvelé au besoin). Session révoquée ou
    /// expirée, permission retirée : `-ERR [AUTH]` et fermeture (rien n'est effacé) ; panne :
    /// `-ERR [SYS/TEMP]`.
    async fn user_store(&mut self) -> Result<MailStore, Flow> {
        let Some(maildrop) = self.maildrop.as_mut() else {
            self.reply_err(None, "Not authenticated.");
            return Err(Flow::Continue);
        };
        match maildrop.user.store().await {
            Ok(store) => Ok(store),
            Err(LoginRefusal::Unavailable) => {
                self.reply_err(Some(ResponseCode::SysTemp), "Temporarily unavailable.");
                Err(Flow::Continue)
            }
            Err(refusal @ LoginRefusal::Full) => Err(self.login_failed(refusal)),
            Err(refusal) => {
                self.auth_log(refusal.as_str());
                self.reply_err(Some(ResponseCode::Auth), "Authentication no longer valid.");
                Err(Flow::Close)
            }
        }
    }

    /// `STAT` : messages non marqués et leur volume.
    fn stat(&mut self) {
        let Some(maildrop) = &self.maildrop else {
            return;
        };
        let (count, size) = maildrop.totals();
        self.ok = true;
        response::stat(&mut self.out, count, size);
    }

    /// `LIST [msg]` (tailles) et `UIDL [msg]` (`<UIDVALIDITY>.<UID>`) ; une liste entière est
    /// écrite par morceaux.
    async fn list(&mut self, msg: Option<u32>, unique_ids: bool) -> Flow {
        let Some(maildrop) = self.maildrop.as_ref() else {
            return Flow::Continue;
        };
        let uid_validity = maildrop.uid_validity;
        if let Some(msg) = msg {
            match maildrop.live(msg) {
                Ok(index) => {
                    let (uid, size) = (maildrop.uids[index], maildrop.sizes[index]);
                    self.ok = true;
                    if unique_ids {
                        response::unique_id(&mut self.out, msg, uid_validity, uid);
                    } else {
                        response::scan_listing(&mut self.out, msg, size);
                    }
                }
                Err(text) => self.reply_err(None, text),
            }
            return Flow::Continue;
        }
        let (count, _) = maildrop.totals();
        response::list_start(&mut self.out, count);
        let mut index = 0usize;
        loop {
            let Some(maildrop) = self.maildrop.as_ref() else {
                return Flow::Continue;
            };
            while index < maildrop.uids.len() && self.out.len() < FLUSH_THRESHOLD {
                let number = u32::try_from(index).map_or(u32::MAX, |n| n.saturating_add(1));
                if !maildrop.deleted.contains(number - 1) {
                    if unique_ids {
                        response::unique_id_line(
                            &mut self.out,
                            number,
                            uid_validity,
                            maildrop.uids[index],
                        );
                    } else {
                        response::scan_line(&mut self.out, number, maildrop.sizes[index]);
                    }
                }
                index += 1;
            }
            if index >= maildrop.uids.len() {
                break;
            }
            if let Err(error) = self.flush().await {
                return Flow::Fail(error);
            }
        }
        response::end(&mut self.out);
        self.ok = true;
        Flow::Continue
    }

    /// `DELE msg` : marqué en mémoire, effacé à `QUIT`.
    fn dele(&mut self, msg: u32) {
        let Some(maildrop) = self.maildrop.as_mut() else {
            return;
        };
        match maildrop.live(msg) {
            Ok(index) => {
                maildrop
                    .deleted
                    .insert(u32::try_from(index).unwrap_or(u32::MAX));
                self.reply_ok("Message marked as deleted.");
            }
            Err(text) => self.reply_err(None, text),
        }
    }

    /// `RSET` : marques retirées.
    fn rset(&mut self) {
        let Some(maildrop) = self.maildrop.as_mut() else {
            return;
        };
        maildrop.deleted.clear();
        let (count, size) = maildrop.totals();
        self.reply_ok(&format!("{count} messages ({size} octets)."));
    }

    /// `RETR msg` (`lines` absent) et `TOP msg lines` : fiche lue au nom de l'utilisateur,
    /// contenu ouvert, `\Seen` posé par `RETR` (`pop3.mark_seen`), puis message écrit en flux.
    async fn retr(&mut self, msg: u32, lines: Option<u32>) -> Flow {
        let Some(maildrop) = self.maildrop.as_ref() else {
            return Flow::Continue;
        };
        let index = match maildrop.live(msg) {
            Ok(index) => index,
            Err(text) => {
                self.reply_err(None, text);
                return Flow::Continue;
            }
        };
        let (uid, size, mailbox) = (
            maildrop.uids[index],
            maildrop.sizes[index],
            maildrop.mailbox.clone(),
        );
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        // Fiche du message (identifiant, `\Seen`) : absente, il a été effacé ailleurs
        let row = match store
            .message_list_flags(MessageListParams {
                mailbox: mailbox.clone(),
                uids: Some(vec![i64::from(uid)]),
                limit: Some(1),
                fields: Some("flags".to_string()),
                ..MessageListParams::default()
            })
            .await
        {
            Ok(page) => page.items.into_iter().next(),
            Err(error) => {
                self.reply_error(&MailError::from(error));
                return Flow::Continue;
            }
        };
        let Some(row) = row else {
            self.reply_err(None, "Message no longer exists.");
            return Flow::Continue;
        };
        if !self.reserve_snapshot_and(MESSAGE_BUFFER) {
            self.reply_err(
                Some(ResponseCode::SysTemp),
                "Server memory exhausted, try again later.",
            );
            return Flow::Continue;
        }
        let flow = self
            .send(
                &store,
                &mailbox,
                &row.id.to_sql(),
                uid,
                size,
                row.seen,
                lines,
            )
            .await;
        self.session
            .memory
            .shrink_to(self.memory_base.saturating_add(self.snapshot_bytes));
        flow
    }

    /// Réserve `extra` octets au-delà de la photographie, le temps d'un envoi.
    fn reserve_snapshot_and(&mut self, extra: u64) -> bool {
        self.session
            .memory
            .try_reserve_within_limit(
                self.memory_base
                    .saturating_add(self.snapshot_bytes)
                    .saturating_add(extra),
            )
            .is_ok()
    }

    /// Contenu ouvert, `\Seen` posé (`RETR`), puis envoi en flux. Un segment altéré ou un flux
    /// interrompu ferme la connexion au milieu de la réponse : une réponse tronquée n'est
    /// jamais terminée par `.` (règle 11 de `lyxal_crypto`).
    #[allow(clippy::too_many_arguments)]
    async fn send(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        message: &str,
        uid: u32,
        size: u64,
        seen: bool,
        lines: Option<u32>,
    ) -> Flow {
        let mut opened = match self.shared.content.open(store, message, None).await {
            Ok(opened) => opened,
            Err(error) => {
                self.reply_error(&error);
                return Flow::Continue;
            }
        };
        if lines.is_none() && self.shared.config.mark_seen && !seen {
            let params = FlagsSetParams {
                selection: MessageTarget::Uids {
                    mailbox: mailbox.to_string(),
                    uids: vec![i64::from(uid)],
                },
                add: Some(vec!["$seen".to_string()]),
                ..FlagsSetParams::default()
            };
            let metrics = self.shared.metrics.clone();
            if let Err(error) = replayed(&metrics, || store.message_flags_set(params.clone())).await
            {
                self.reply_error(&MailError::from(error));
                return Flow::Continue;
            }
        }
        let expected = opened.range.end.saturating_sub(opened.range.start);
        match lines {
            None => response::message_start(&mut self.out, size),
            Some(_) => response::ok(&mut self.out, "Top of message follows."),
        }
        let mut stuffer = DotStuffer::default();
        let mut filter = lines.map(TopFilter::new);
        let mut read = 0u64;
        while let Some(chunk) = opened.content.next().await {
            let chunk = match chunk {
                Ok(chunk) => chunk,
                Err(error) => {
                    tracing::warn!(code = %error.code(), "lecture d'un message interrompue : connexion fermée");
                    return Flow::Close;
                }
            };
            read += chunk.len() as u64;
            if read > expected {
                tracing::warn!("contenu plus long que sa taille : connexion fermée");
                return Flow::Close;
            }
            let part = match filter.as_mut() {
                Some(filter) => filter.take(&chunk),
                None => &chunk,
            };
            stuffer.push(&mut self.out, part);
            if let Err(error) = self.flush_if_large().await {
                return Flow::Fail(error);
            }
            if filter.as_ref().is_some_and(TopFilter::is_done) {
                break;
            }
        }
        let complete = filter.as_ref().is_some_and(TopFilter::is_done) || read == expected;
        if !complete {
            tracing::warn!("contenu plus court que sa taille : connexion fermée");
            return Flow::Close;
        }
        stuffer.finish(
            &mut self.out,
            filter.as_ref().map_or(MessageEnd::AsIs, TopFilter::end),
        );
        self.ok = true;
        if lines.is_some() {
            self.shared.metrics.top();
        } else {
            self.shared.metrics.read();
        }
        Flow::Continue
    }

    /// `QUIT` en état de transaction (RFC 1939 §6) : les marqués sont effacés (`\Deleted` posé,
    /// puis `fn::mail_message_expunge` par UID, lots de 500 rejoués sur conflit) ; un message
    /// effacé ailleurs est ignoré. Échec : `-ERR [SYS/TEMP]`, les messages non effacés restent.
    async fn quit(&mut self) -> Flow {
        let Some(maildrop) = self.maildrop.as_ref() else {
            return Flow::Close;
        };
        let mailbox = maildrop.mailbox.clone();
        let marked: Vec<i64> = maildrop
            .deleted
            .iter()
            .filter_map(|index| usize::try_from(index).ok())
            .filter_map(|index| maildrop.uids.get(index))
            .map(|uid| i64::from(*uid))
            .collect();
        if marked.is_empty() {
            self.reply_ok("Goodbye.");
            return Flow::Close;
        }
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(_) => return Flow::Close,
        };
        let metrics = self.shared.metrics.clone();
        let mut deleted = 0u64;
        for chunk in marked.chunks(WRITE_BATCH) {
            let flags = FlagsSetParams {
                selection: MessageTarget::Uids {
                    mailbox: mailbox.clone(),
                    uids: chunk.to_vec(),
                },
                add: Some(vec!["$deleted".to_string()]),
                ..FlagsSetParams::default()
            };
            let expunge = ExpungeParams {
                mailbox: mailbox.clone(),
                uids: Some(chunk.to_vec()),
                ..ExpungeParams::default()
            };
            let result = match replayed(&metrics, || store.message_flags_set(flags.clone())).await {
                Ok(_) => replayed(&metrics, || store.message_expunge(expunge.clone())).await,
                Err(error) => Err(error),
            };
            match result {
                Ok(result) => deleted += result.expunged.len() as u64,
                Err(error) => {
                    metrics.deleted(deleted);
                    let error = MailError::from(error);
                    let translated = response_for(&error);
                    if translated.unexpected {
                        metrics.unexpected();
                    }
                    tracing::warn!(code = %error.code(), deleted, "effacements POP3 interrompus");
                    self.reply_err(
                        Some(ResponseCode::SysTemp),
                        "Some messages could not be deleted.",
                    );
                    return Flow::Close;
                }
            }
        }
        metrics.deleted(deleted);
        self.reply_ok(&format!("Goodbye, {deleted} messages deleted."));
        Flow::Close
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uids_are_bounded() {
        assert_eq!(uid_of(0), None);
        assert_eq!(uid_of(-1), None);
        assert_eq!(uid_of(1), Some(1));
        assert_eq!(uid_of(i64::from(u32::MAX)), Some(u32::MAX));
        assert_eq!(uid_of(i64::from(u32::MAX) + 1), None);
    }
}
