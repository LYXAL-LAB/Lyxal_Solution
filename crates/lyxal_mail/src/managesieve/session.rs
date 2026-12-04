// SPDX-License-Identifier: AGPL-3.0-only

//! Session ManageSieve (plan du lot 10, §4.6 ; RFC 5804) : états non authentifié et
//! authentifié, une commande à la fois (les commandes enchaînées attendent dans le tampon
//! d'entrée), délai d'inactivité de l'écoute, budget mémoire (littéraux réservés avant d'être
//! lus, texte d'un script de `GETSCRIPT` réservé avant d'être lu et écrit sans passer par le
//! tampon des réponses, réponses envoyées entre les commandes au-delà d'un seuil),
//! authentification par mot de passe d'application sous TLS, scripts compilés avant leur
//! écriture, opérations au nom de l'utilisateur par les fonctions `fn::mail_sieve_*`.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`managesieve/src/{core,op}`) et de la session
//! POP3 du sous-lot 9e, sans code repris hors de la syntaxe portée.

use lyxal_mail_proto::managesieve::{
    response, Argument, ArgumentKind, Capabilities, Command, ReceiveError, ReceiveFailure,
    Received, Receiver, Request, ResponseCode, Status,
};
use lyxal_mail_proto::sasl::{read_plain, Credentials, SaslData, SaslError};
use lyxal_mail_proto::sieve::{CompileError, CompileLimits, Compiler, ScriptSummary};
use lyxal_surreal::ToSql;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use unicode_normalization::UnicodeNormalization;

use super::config::MAX_AUTH_FAILURES;
use super::errors::response_for;
use super::Shared;
use crate::error::MailError;
use crate::imap::AccountGuard;
use crate::login::{LoginAttempt, LoginRefusal, MailUser};
use crate::models::{
    AccountGetParams, SettingsGetParams, SieveActivateParams, SieveRenameParams,
    SieveScriptGetParams, SieveScriptListParams, SieveScriptPutParams, SieveScriptRefParams,
    SieveSpaceParams, SieveSummary,
};
use crate::net::{MailProtocol, NetError, Session, SessionEnd};
use crate::smtp::Network;
use crate::store::MailStore;

/// Octets lus au plus par lecture sur la connexion.
const READ_CHUNK: usize = 16 * 1024;
/// Réponses accumulées au-delà desquelles elles sont envoyées, entre deux commandes enchaînées
/// comme pendant `LISTSCRIPTS` (comme IMAP et POP3) ; capacité du tampon gardée au plus après
/// un envoi.
const FLUSH_THRESHOLD: usize = 64 * 1024;
/// Scripts lus par `LISTSCRIPTS` (borne haute de `sieve_max_scripts`, plan §6).
const LIST_LIMIT: i64 = 256;
/// Lignes refusées d'affilée avant l'authentification, puis après.
const MAX_ERRORS_UNAUTHENTICATED: u32 = 3;
const MAX_ERRORS_AUTHENTICATED: u32 = 10;
/// Commande au-delà de laquelle une ligne « commande lente » est journalisée.
const SLOW_COMMAND: Duration = Duration::from_secs(5);
/// Nom du serveur annoncé par `IMPLEMENTATION` (aucun numéro de version, comme l'accueil SMTP).
const IMPLEMENTATION: &str = "Lyxal";
/// Mécanisme SASL offert sous TLS.
const PLAIN: &str = "PLAIN";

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

/// Élément suivant reçu (jamais un littéral annoncé : la session en décide dans
/// [`ManageSieveSession::next`]), ou fin de la session.
enum Next {
    Item(Result<Received, ReceiveError>),
    End(Flow),
}

/// Utilisateur authentifié de la session.
struct User {
    user: Box<dyn MailUser>,
    /// Compte (`mail_account:<clé>`), clé de la cadence des commandes.
    account: String,
    /// Identifiant authentifié (`OWNER`).
    owner: String,
    /// Taille d'un script, en octets (`sieve_max_script_bytes` de l'organisation).
    max_script_bytes: u32,
    /// Redirections par message (`sieve_max_redirects`, capacité `MAXREDIRECTS`).
    max_redirects: u32,
    /// Redirection hors de l'installation permise (`sieve_redirect_external`).
    redirect_external: bool,
    _guard: AccountGuard,
}

/// Une session ManageSieve.
pub(crate) struct ManageSieveSession {
    shared: Arc<Shared>,
    session: Session,
    receiver: Receiver,
    input: Vec<u8>,
    pos: usize,
    out: Vec<u8>,
    received: u64,
    sent: u64,
    user: Option<User>,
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
    /// Octets des littéraux gardés de la commande en cours (réservés au-delà de la base ; un
    /// texte de `GETSCRIPT` est réservé au-delà d'eux).
    literal_bytes: u64,
    /// Littéral de la commande en cours refusé faute de mémoire (et non pour sa taille).
    literal_memory_refused: bool,
}

/// Résumé de la compilation au format de la base.
fn stored_summary(summary: ScriptSummary) -> SieveSummary {
    SieveSummary {
        requires: summary.requires,
        redirect: summary.redirect,
        redirect_dynamic: summary.redirect_dynamic,
        vacation: summary.vacation,
        reject: summary.reject,
        editheader: summary.editheader,
        include: summary.include,
    }
}

/// Nom de script reçu : chaîne UTF-8 mise en forme NFC (plan §4.6, comme `CREATE` d'IMAP) ;
/// les autres règles (longueur, caractères de contrôle, `vacation`) sont celles de la base.
fn script_name(argument: &Argument) -> Option<String> {
    if !argument.is_string() {
        return None;
    }
    std::str::from_utf8(argument.as_bytes())
        .ok()
        .map(|name| name.nfc().collect())
}

/// Nombre de `HAVESPACE` (`number`, RFC 5804 §4 : 0 à 4 294 967 295).
fn number(argument: &Argument) -> Option<u32> {
    let bytes = argument.as_bytes();
    if argument.kind() != ArgumentKind::Atom
        || bytes.is_empty()
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

impl ManageSieveSession {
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
            user: None,
            auth_failures: 0,
            errors: 0,
            ok: true,
            ip,
            started: Instant::now(),
            commands: 0,
            memory_base,
            literal_bytes: 0,
            literal_memory_refused: false,
        }
    }

    fn is_tls(&self) -> bool {
        self.session.info.tls.is_tls()
    }

    fn session_label(&self) -> String {
        format!("{:x}", self.session.info.session_id)
    }

    fn reply(&mut self, status: Status, code: Option<ResponseCode>, text: &str) {
        self.ok = status == Status::Ok;
        response::status(&mut self.out, status, code.as_ref(), text);
    }

    fn reply_ok(&mut self, text: &str) {
        self.reply(Status::Ok, None, text);
    }

    fn reply_no(&mut self, code: Option<ResponseCode>, text: &str) {
        self.reply(Status::No, code, text);
    }

    /// `BYE` puis fermeture.
    fn bye(&mut self, code: Option<ResponseCode>, text: &str) -> Flow {
        self.reply(Status::Bye, code, text);
        Flow::Close
    }

    /// Réponse `NO` d'une erreur d'un service, comptée si son code est inattendu.
    fn reply_error(&mut self, error: &MailError) {
        let translated = response_for(error);
        if translated.unexpected {
            self.shared.metrics.unexpected();
            tracing::warn!(code = %error.code(), "code d'erreur sans réponse ManageSieve");
        }
        self.reply_no(translated.code, translated.text);
    }

    /// Capacités (RFC 5804 §1.7) : `SASL "PLAIN"` sous TLS seulement, `STARTTLS` tant que la
    /// connexion peut y passer, `MAXREDIRECTS` et `OWNER` après l'authentification.
    fn capabilities(&mut self) {
        let sasl: &[&str] = if self.is_tls() { &[PLAIN] } else { &[] };
        let starttls = !self.is_tls() && self.session.can_start_tls();
        Capabilities {
            implementation: IMPLEMENTATION,
            sasl,
            sieve: &self.shared.extensions,
            starttls,
            max_redirects: self.user.as_ref().map(|user| user.max_redirects),
            owner: self.user.as_ref().map(|user| user.owner.as_str()),
        }
        .write(&mut self.out);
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
        self.out.shrink_to(FLUSH_THRESHOLD);
        Ok(())
    }

    /// Envoie les réponses accumulées si elles dépassent le seuil.
    async fn flush_if_large(&mut self) -> Result<(), NetError> {
        if self.out.len() >= FLUSH_THRESHOLD {
            self.flush().await?;
        }
        Ok(())
    }

    /// Écrit des octets tels quels (texte d'un script), après les réponses en attente.
    async fn write_raw(&mut self, bytes: &[u8]) -> Result<(), NetError> {
        self.flush().await?;
        let stream = self.session.stream();
        stream.write_all(bytes).await?;
        self.sent += bytes.len() as u64;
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

    /// Littéral annoncé dans une session authentifiée : gardé s'il tient dans la taille d'un
    /// script de l'organisation et si sa mémoire est réservée sur le budget, sinon lu sans être
    /// gardé (la commande est alors refusée par le récepteur).
    fn decide_literal(&mut self, size: u32) {
        let limit = self.user.as_ref().map_or(0, |user| user.max_script_bytes);
        if size > limit {
            self.shared.metrics.literal_refused();
            self.receiver.discard_literal();
            return;
        }
        let wanted = self.literal_bytes.saturating_add(u64::from(size));
        if self
            .session
            .memory
            .try_reserve_within_limit(self.memory_base.saturating_add(wanted))
            .is_ok()
        {
            self.literal_bytes = wanted;
            self.receiver.accept_literal();
        } else {
            self.literal_memory_refused = true;
            self.receiver.discard_literal();
        }
    }

    /// Réserve `extra` octets au-delà des littéraux de la commande en cours.
    fn reserve_response(&mut self, extra: u64) -> bool {
        self.session
            .memory
            .try_reserve_within_limit(
                self.memory_base
                    .saturating_add(self.literal_bytes)
                    .saturating_add(extra),
            )
            .is_ok()
    }

    /// Mémoire de la commande rendue (littéraux, texte d'un script).
    fn release_command_memory(&mut self) {
        self.session.memory.shrink_to(self.memory_base);
        self.literal_bytes = 0;
        self.literal_memory_refused = false;
    }

    /// Élément suivant du client : commande ou réponse SASL attendue. Délai dépassé ou arrêt
    /// du nœud : `BYE` puis fermeture.
    async fn next(&mut self) -> Next {
        loop {
            let ingested = self.receiver.ingest(&self.input[self.pos..]);
            self.consume(ingested.consumed);
            match ingested.item {
                Some(Ok(Received::Literal { size })) => {
                    self.decide_literal(size);
                    continue;
                }
                Some(item) => return Next::Item(item),
                None => {}
            }
            if ingested.consumed > 0 {
                continue;
            }
            match self.fill().await {
                Ok(Fill::Data) => {}
                Ok(Fill::Eof) => return Next::End(Flow::Close),
                Ok(Fill::Timeout) => {
                    return Next::End(self.bye(None, "Disconnecting, idle for too long."));
                }
                Ok(Fill::Shutdown) => {
                    return Next::End(
                        self.bye(Some(ResponseCode::TryLater), "Server shutting down."),
                    );
                }
                Err(error) => return Next::End(Flow::Fail(error)),
            }
        }
    }

    /// Sert la connexion jusqu'à sa fin.
    pub(crate) async fn run(mut self) -> SessionEnd {
        self.shared.metrics.session_opened();
        self.capabilities();
        self.reply_ok("Lyxal ManageSieve ready.");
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
            "session ManageSieve terminée"
        );
        self.release_command_memory();
        self.shared.metrics.bytes(self.received, self.sent);
        self.shared.metrics.session_closed(self.user.is_some());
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
                Next::Item(Ok(Received::Request(request))) => {
                    // Compteur remis à zéro par une commande acceptée seulement : une commande
                    // reconnue aux arguments refusés (`invalid_arguments`) compte comme une erreur.
                    let errors = self.errors;
                    let flow = self.command(request).await;
                    if self.errors == errors {
                        self.errors = 0;
                    }
                    flow
                }
                Next::Item(Ok(Received::SaslResponse(_))) => {
                    // Aucune réponse SASL n'est attendue hors d'un échange (récepteur cohérent)
                    self.reply_no(None, "Unexpected SASL response.");
                    self.refused_line()
                }
                Next::Item(Ok(Received::Literal { .. })) => {
                    // Décidé dans `next` ; jamais rendu ici
                    Flow::Continue
                }
                Next::Item(Err(error)) => self.refused(error),
            };
            self.release_command_memory();
            if !matches!(flow, Flow::Continue) {
                return flow;
            }
            if self.session.shutdown.is_cancelled() {
                return self.bye(Some(ResponseCode::TryLater), "Server shutting down.");
            }
            // Commandes enchaînées : les réponses partent avant la suivante au-delà du seuil
            // (une lecture de 16 Kio ne fait jamais attendre toutes leurs réponses en mémoire)
            if let Err(error) = self.flush_if_large().await {
                return Flow::Fail(error);
            }
        }
    }

    /// Commande refusée par le récepteur : `BYE` si elle ferme la connexion, sinon `NO` compté.
    fn refused(&mut self, error: ReceiveError) -> Flow {
        if error.is_fatal() {
            return self.bye(error.reason.code(), error.reason.text());
        }
        if error.reason == ReceiveFailure::LiteralTooBig {
            // Script trop grand pour l'organisation, ou mémoire du nœud épuisée : refus
            // ordinaire, pas une erreur du protocole
            if self.literal_memory_refused {
                self.memory_exhausted();
            } else {
                self.reply_no(error.reason.code(), error.reason.text());
            }
            return Flow::Continue;
        }
        self.reply_no(error.reason.code(), error.reason.text());
        self.refused_line()
    }

    /// Ligne refusée comptée : au-delà de la limite, fermeture.
    fn refused_line(&mut self) -> Flow {
        self.errors = self.errors.saturating_add(1);
        let limit = if self.user.is_some() {
            MAX_ERRORS_AUTHENTICATED
        } else {
            MAX_ERRORS_UNAUTHENTICATED
        };
        if self.errors >= limit {
            return self.bye(None, "Too many protocol errors.");
        }
        Flow::Continue
    }

    async fn command(&mut self, request: Request) -> Flow {
        let name = request.command.name();
        let started = Instant::now();
        self.commands += 1;
        tracing::debug!(session = %self.session_label(), command = name, "commande ManageSieve");
        self.pace().await;
        let flow = self.dispatch(request).await;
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
                "commande ManageSieve lente"
            );
        }
        flow
    }

    /// Cadence du compte dépassée : la commande attend la fin de la fenêtre (aucun refus).
    async fn pace(&mut self) {
        let Some(user) = &self.user else {
            return;
        };
        if let Some(delay) = self.shared.accounts.command(&user.account) {
            self.shared.metrics.delayed();
            let cancel = self.session.shutdown.clone();
            tokio::select! {
                () = cancel.cancelled() => {}
                () = tokio::time::sleep(delay) => {}
            }
        }
    }

    /// Commande dans l'état de la session (RFC 5804 §2).
    async fn dispatch(&mut self, request: Request) -> Flow {
        let Request { command, arguments } = request;
        let authenticated = self.user.is_some();
        match command {
            Command::Capability if arguments.is_empty() => {
                self.capabilities();
                self.reply_ok("");
                Flow::Continue
            }
            Command::Logout if arguments.is_empty() => {
                self.reply_ok("Logout complete.");
                Flow::Close
            }
            Command::Noop => {
                self.noop(arguments);
                Flow::Continue
            }
            Command::StartTls if arguments.is_empty() && !authenticated => self.starttls().await,
            Command::Authenticate if !authenticated => self.authenticate(arguments).await,
            Command::StartTls | Command::Authenticate if authenticated => {
                self.reply_no(None, "Already authenticated.");
                Flow::Continue
            }
            Command::Capability | Command::Logout | Command::StartTls | Command::Authenticate => {
                self.invalid_arguments()
            }
            _ if !authenticated => {
                self.reply_no(None, "Authenticate first.");
                Flow::Continue
            }
            Command::Unauthenticate if arguments.is_empty() => {
                self.unauthenticate();
                Flow::Continue
            }
            Command::ListScripts if arguments.is_empty() => self.list_scripts().await,
            Command::HaveSpace => match arguments.as_slice() {
                [name, size] => match (script_name(name), number(size)) {
                    (Some(name), Some(size)) => self.have_space(name, size).await,
                    _ => self.invalid_arguments(),
                },
                _ => self.invalid_arguments(),
            },
            Command::PutScript => match <[Argument; 2]>::try_from(arguments) {
                Ok([name, script]) if script.is_string() => match script_name(&name) {
                    Some(name) => self.put_script(name, script.into_bytes()).await,
                    None => self.invalid_arguments(),
                },
                _ => self.invalid_arguments(),
            },
            Command::CheckScript => match <[Argument; 1]>::try_from(arguments) {
                Ok([script]) if script.is_string() => {
                    self.check_script(script.into_bytes()).await;
                    Flow::Continue
                }
                _ => self.invalid_arguments(),
            },
            Command::SetActive => match arguments.as_slice() {
                [name] => match script_name(name) {
                    Some(name) => self.set_active(name).await,
                    None => self.invalid_arguments(),
                },
                _ => self.invalid_arguments(),
            },
            Command::GetScript => match arguments.as_slice() {
                [name] => match script_name(name) {
                    Some(name) => self.get_script(name).await,
                    None => self.invalid_arguments(),
                },
                _ => self.invalid_arguments(),
            },
            Command::DeleteScript => match arguments.as_slice() {
                [name] => match script_name(name) {
                    Some(name) => self.delete_script(name).await,
                    None => self.invalid_arguments(),
                },
                _ => self.invalid_arguments(),
            },
            Command::RenameScript => match arguments.as_slice() {
                [old, new] => match (script_name(old), script_name(new)) {
                    (Some(old), Some(new)) => self.rename_script(old, new).await,
                    _ => self.invalid_arguments(),
                },
                _ => self.invalid_arguments(),
            },
            Command::Unauthenticate | Command::ListScripts => self.invalid_arguments(),
        }
    }

    /// Arguments en nombre ou de forme inattendus : `NO`, compté comme une ligne refusée.
    fn invalid_arguments(&mut self) -> Flow {
        self.reply_no(None, "Invalid arguments.");
        self.refused_line()
    }

    /// `NOOP [tag]` (RFC 5804 §2.13) : étiquette rendue par `OK (TAG …)`.
    fn noop(&mut self, arguments: Vec<Argument>) {
        match <[Argument; 1]>::try_from(arguments) {
            Ok([tag]) if tag.is_string() => self.reply(
                Status::Ok,
                Some(ResponseCode::Tag(tag.into_bytes())),
                "Done",
            ),
            Ok(_) => self.reply_no(None, "Invalid arguments."),
            Err(arguments) if arguments.is_empty() => self.reply_ok("Done"),
            Err(_) => self.reply_no(None, "Invalid arguments."),
        }
    }

    // ------------------------------------------------------------- authentification

    /// `STARTTLS` (RFC 5804 §2.2) : `OK`, poignée de main, puis capacités renvoyées d'office ;
    /// une entrée lue d'avance ferme la connexion (injection de commandes en clair).
    async fn starttls(&mut self) -> Flow {
        if self.is_tls() || !self.session.can_start_tls() {
            self.reply_no(None, "STARTTLS not available.");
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
                self.capabilities();
                self.reply_ok("TLS negotiation successful.");
                Flow::Continue
            }
            Err(error) => Flow::Fail(error),
        }
    }

    /// `AUTHENTICATE "PLAIN" [initial-response]` (RFC 5804 §2.1) : TLS exigé
    /// (`NO (ENCRYPT-NEEDED)`), réponse initiale ou défi vide puis une chaîne.
    async fn authenticate(&mut self, arguments: Vec<Argument>) -> Flow {
        if arguments.is_empty() || arguments.len() > 2 || !arguments.iter().all(Argument::is_string)
        {
            return self.invalid_arguments();
        }
        if !self.is_tls() {
            self.shared.metrics.encrypt_needed();
            self.reply_no(
                Some(ResponseCode::EncryptNeeded),
                "Authentication requires TLS.",
            );
            return Flow::Continue;
        }
        let mut arguments = arguments.into_iter();
        let plain = arguments
            .next()
            .is_some_and(|mechanism| mechanism.as_bytes().eq_ignore_ascii_case(PLAIN.as_bytes()));
        if !plain {
            self.shared.metrics.auth_malformed();
            self.reply_no(None, "Unsupported authentication mechanism.");
            return Flow::Continue;
        }
        let element = match arguments.next() {
            Some(initial) => initial.into_secret(),
            None => {
                response::sasl_challenge(&mut self.out, b"");
                self.receiver.expect_sasl_response();
                match self.next().await {
                    Next::Item(Ok(Received::SaslResponse(data))) => data,
                    Next::Item(Ok(_)) => {
                        self.reply_no(None, "Expected a SASL response.");
                        return Flow::Continue;
                    }
                    Next::Item(Err(error)) if error.is_fatal() => {
                        return self.bye(error.reason.code(), error.reason.text());
                    }
                    Next::Item(Err(error)) => {
                        self.shared.metrics.auth_malformed();
                        self.reply_no(None, error.reason.text());
                        return Flow::Continue;
                    }
                    Next::End(flow) => return flow,
                }
            }
        };
        self.plain(&element).await
    }

    async fn plain(&mut self, element: &SaslData) -> Flow {
        match read_plain(element) {
            Ok(credentials) => self.login(credentials).await,
            Err(SaslError::Cancelled) => {
                self.reply_no(None, "Authentication cancelled.");
                Flow::Continue
            }
            Err(_) => {
                self.shared.metrics.auth_malformed();
                self.auth_failures = self.auth_failures.saturating_add(1);
                self.auth_log("malformed");
                self.auth_failed("Invalid SASL response.")
            }
        }
    }

    /// Échec compté : `NO`, puis `BYE` au dernier échec permis.
    fn auth_failed(&mut self, text: &str) -> Flow {
        if self.auth_failures >= MAX_AUTH_FAILURES {
            return self.bye(None, "Too many authentication failures.");
        }
        self.reply_no(None, text);
        Flow::Continue
    }

    /// Mot de passe d'application vérifié par l'hôte (protocole `managesieve`, permission
    /// `mail.mailbox.access`), puis compte (état, plafond des connexions par compte) et
    /// réglages Sieve de son organisation.
    async fn login(&mut self, credentials: Credentials) -> Flow {
        let owner = credentials.authcid().to_string();
        let attempt = LoginAttempt {
            credentials,
            client: self.ip,
            protocol: MailProtocol::ManageSieve,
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
                self.reply_no(None, "Account unavailable.");
                return Flow::Continue;
            }
            Err(error) => {
                self.auth_log("account_unavailable");
                self.reply_error(&MailError::from(error));
                return Flow::Continue;
            }
        };
        let settings = match store
            .settings_get(SettingsGetParams {
                tenant: Some(account.tenant.to_sql()),
            })
            .await
        {
            Ok(settings) => settings.effective,
            Err(error) => {
                self.auth_log("settings_unavailable");
                self.reply_error(&MailError::from(error));
                return Flow::Continue;
            }
        };
        let (Ok(max_script_bytes), Ok(max_redirects)) = (
            u32::try_from(settings.sieve_max_script_bytes),
            u32::try_from(settings.sieve_max_redirects),
        ) else {
            self.shared.metrics.unexpected();
            self.auth_log("settings_unavailable");
            tracing::warn!(
                session = %self.session_label(),
                "réglages Sieve de l'organisation hors bornes"
            );
            self.reply_no(Some(ResponseCode::TryLater), "Temporarily unavailable.");
            return Flow::Continue;
        };
        let account_id = account.id.to_sql();
        let Some(guard) = self.shared.accounts.acquire(&account_id) else {
            self.shared.metrics.account_limit();
            self.auth_log("account_limit");
            return self.bye(
                Some(ResponseCode::TryLater),
                "Too many connections for this account.",
            );
        };
        self.user = Some(User {
            user,
            account: account_id,
            owner,
            max_script_bytes,
            max_redirects,
            redirect_external: settings.sieve_redirect_external,
            _guard: guard,
        });
        self.receiver.set_authenticated(true);
        self.shared.metrics.auth_succeeded();
        self.auth_log("success");
        self.reply_ok("Authenticated.");
        Flow::Continue
    }

    /// Échec d'authentification : `NO`, `BYE` au dernier échec permis ; adresse bloquée par
    /// `lyxal_auth` : `BYE (TRYLATER)` ; panne : `NO (TRYLATER)`.
    fn login_failed(&mut self, refusal: LoginRefusal) -> Flow {
        self.shared.metrics.auth_refused(refusal);
        match refusal {
            LoginRefusal::Invalid | LoginRefusal::Forbidden => {
                self.auth_failures = self.auth_failures.saturating_add(1);
                self.auth_log(refusal.as_str());
                self.auth_failed("Authentication failed.")
            }
            LoginRefusal::Locked => {
                self.auth_log(refusal.as_str());
                self.bye(
                    Some(ResponseCode::TryLater),
                    "Too many authentication failures, try again later.",
                )
            }
            LoginRefusal::Unavailable => {
                self.auth_log(refusal.as_str());
                self.reply_no(
                    Some(ResponseCode::TryLater),
                    "Temporary authentication failure.",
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
            "authentification ManageSieve"
        );
    }

    /// `UNAUTHENTICATE` (RFC 5804 §2.14) : retour à l'état non authentifié, bornes d'avant
    /// l'authentification ; la connexion du compte est rendue.
    fn unauthenticate(&mut self) {
        if self.user.take().is_some() {
            self.shared.metrics.unauthenticated();
        }
        self.receiver.set_authenticated(false);
        self.auth_failures = 0;
        self.reply_ok("");
    }

    // -------------------------------------------------------------------- scripts

    /// Store au nom de l'utilisateur (jeton renouvelé au besoin). Session révoquée ou
    /// expirée, permission retirée : `BYE` ; panne : `NO (TRYLATER)`.
    async fn user_store(&mut self) -> Result<MailStore, Flow> {
        let Some(user) = self.user.as_mut() else {
            self.reply_no(None, "Authenticate first.");
            return Err(Flow::Continue);
        };
        match user.user.store().await {
            Ok(store) => Ok(store),
            Err(LoginRefusal::Unavailable) => {
                self.reply_no(Some(ResponseCode::TryLater), "Temporarily unavailable.");
                Err(Flow::Continue)
            }
            Err(refusal) => {
                self.auth_log(refusal.as_str());
                Err(self.bye(None, "Authentication no longer valid."))
            }
        }
    }

    /// Script de ce nom du compte (`fn::mail_sieve_script_get`, sans la casse), ou la réponse
    /// d'erreur déjà écrite.
    async fn script_id(&mut self, store: &MailStore, name: String) -> Option<String> {
        match store
            .sieve_script_get(SieveScriptGetParams {
                script: None,
                account: None,
                name: Some(name),
            })
            .await
        {
            Ok(script) => Some(script.script.to_sql()),
            Err(error) => {
                self.reply_error(&MailError::from(error));
                None
            }
        }
    }

    /// `LISTSCRIPTS` (RFC 5804 §2.7) : noms, script actif marqué `ACTIVE`.
    async fn list_scripts(&mut self) -> Flow {
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let page = match store
            .sieve_script_list(SieveScriptListParams {
                account: None,
                limit: Some(LIST_LIMIT),
            })
            .await
        {
            Ok(page) => page,
            Err(error) => {
                self.reply_error(&MailError::from(error));
                return Flow::Continue;
            }
        };
        if page.has_more {
            // `sieve_max_scripts` est borné à 256 : une page incomplète est une anomalie
            self.shared.metrics.unexpected();
            tracing::warn!(
                session = %self.session_label(),
                "LISTSCRIPTS : plus de scripts que la borne de sieve_max_scripts"
            );
        }
        for item in &page.items {
            response::script_entry(&mut self.out, &item.name, item.active);
            if let Err(error) = self.flush_if_large().await {
                return Flow::Fail(error);
            }
        }
        self.reply_ok("");
        Flow::Continue
    }

    /// `HAVESPACE name size` (RFC 5804 §2.5) : place pour le script, celui de même nom remplacé
    /// compris.
    async fn have_space(&mut self, name: String, size: u32) -> Flow {
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        match store
            .sieve_script_space(SieveSpaceParams {
                account: None,
                name,
                size: i64::from(size),
            })
            .await
        {
            Ok(space) if space.allowed => self.reply_ok(""),
            Ok(space) => match space.code {
                Some(code) => {
                    let translated = super::errors::response_for_code(&code);
                    if translated.unexpected {
                        self.shared.metrics.unexpected();
                        tracing::warn!(code = %code, "code d'erreur sans réponse ManageSieve");
                    }
                    self.reply_no(translated.code, translated.text);
                }
                None => {
                    self.shared.metrics.unexpected();
                    self.reply_no(Some(ResponseCode::Quota), "Not enough space.");
                }
            },
            Err(error) => self.reply_error(&MailError::from(error)),
        }
        Flow::Continue
    }

    /// Compile un script (UTF-8 exigé) hors de la boucle asynchrone, sous la taille d'un script
    /// de l'organisation ; rend le texte (le littéral reçu, sans copie) et son résumé, ou la
    /// réponse `NO` déjà écrite (erreur de compilation avec sa ligne).
    async fn compile(&mut self, script: Vec<u8>) -> Option<(String, ScriptSummary)> {
        let limit = self
            .user
            .as_ref()
            .map_or(0, |user| user.max_script_bytes as usize);
        let Ok(text) = String::from_utf8(script) else {
            self.shared.metrics.invalid();
            self.reply_no(None, "Script is not valid UTF-8.");
            return None;
        };
        let profile = self.shared.profile.clone();
        let compiled = tokio::task::spawn_blocking(move || {
            let compiler = Compiler::new(
                &profile,
                CompileLimits {
                    max_script_bytes: limit,
                    ..CompileLimits::default()
                },
            );
            let summary = compiler
                .compile(text.as_bytes())
                .map(|compiled| compiled.summary());
            summary.map(|summary| (text, summary))
        })
        .await;
        match compiled {
            Ok(Ok(compiled)) => Some(compiled),
            Ok(Err(error)) => {
                self.shared.metrics.invalid();
                self.compile_failed(&error);
                None
            }
            Err(_) => {
                self.shared.metrics.unexpected();
                tracing::warn!(
                    session = %self.session_label(),
                    "compilation ManageSieve interrompue"
                );
                self.reply_no(Some(ResponseCode::TryLater), "Internal server error.");
                None
            }
        }
    }

    /// Erreur de compilation rendue au client (`NO "line N: …"`) ; jamais journalisée (elle
    /// peut reprendre une partie du script).
    fn compile_failed(&mut self, error: &CompileError) {
        self.reply_no(None, &error.to_string());
    }

    /// Avertissement d'un script accepté : redirection présente alors que l'organisation
    /// refuse les redirections hors de l'installation (sautées à la réception, question Q1).
    fn accepted(&mut self, summary: &ScriptSummary, text: &str) {
        let external_refused = self
            .user
            .as_ref()
            .is_some_and(|user| !user.redirect_external);
        if summary.redirect && external_refused {
            self.reply(
                Status::Ok,
                Some(ResponseCode::Warnings),
                "Redirects to addresses outside this server are not allowed and will be skipped.",
            );
        } else {
            self.reply_ok(text);
        }
    }

    /// `CHECKSCRIPT script` (RFC 5804 §2.12) : compilé, rien n'est écrit.
    async fn check_script(&mut self, script: Vec<u8>) {
        if let Some((_, summary)) = self.compile(script).await {
            self.shared.metrics.checked();
            self.accepted(&summary, "");
        }
    }

    /// `PUTSCRIPT name script` (RFC 5804 §2.6) : compilé, puis écrit avec son résumé (créé, ou
    /// texte du script de même nom remplacé ; un script actif le reste).
    async fn put_script(&mut self, name: String, script: Vec<u8>) -> Flow {
        let Some((content, summary)) = self.compile(script).await else {
            return Flow::Continue;
        };
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        match store
            .sieve_script_put(SieveScriptPutParams {
                account: None,
                name,
                content,
                summary: stored_summary(summary.clone()),
                version: None,
            })
            .await
        {
            Ok(_) => {
                self.shared.metrics.put();
                self.accepted(&summary, "");
            }
            Err(error) => self.reply_error(&MailError::from(error)),
        }
        Flow::Continue
    }

    /// `SETACTIVE name` (RFC 5804 §2.8) : script actif remplacé ; `""` désactive.
    async fn set_active(&mut self, name: String) -> Flow {
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let script = if name.is_empty() {
            None
        } else {
            match self.script_id(&store, name).await {
                Some(script) => Some(script),
                None => return Flow::Continue,
            }
        };
        match store
            .sieve_script_activate(SieveActivateParams {
                account: None,
                script,
            })
            .await
        {
            Ok(_) => {
                self.shared.metrics.activated();
                self.reply_ok("");
            }
            Err(error) => self.reply_error(&MailError::from(error)),
        }
        Flow::Continue
    }

    /// `GETSCRIPT name` (RFC 5804 §2.9) : texte en littéral. La mémoire du texte (taille d'un
    /// script de l'organisation) est réservée avant sa lecture ; le texte est écrit sur la
    /// connexion sans être recopié dans le tampon des réponses. Mémoire épuisée :
    /// `NO (TRYLATER)`.
    async fn get_script(&mut self, name: String) -> Flow {
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let limit = self
            .user
            .as_ref()
            .map_or(0, |user| u64::from(user.max_script_bytes));
        if !self.reserve_response(limit) {
            self.memory_exhausted();
            return Flow::Continue;
        }
        let content = match store
            .sieve_script_get(SieveScriptGetParams {
                script: None,
                account: None,
                name: Some(name),
            })
            .await
        {
            Ok(script) => script.content,
            Err(error) => {
                self.reply_error(&MailError::from(error));
                return Flow::Continue;
            }
        };
        // Script écrit sous une taille d'organisation plus grande, abaissée depuis
        if content.len() as u64 > limit && !self.reserve_response(content.len() as u64) {
            self.memory_exhausted();
            return Flow::Continue;
        }
        response::script_start(&mut self.out, content.len());
        if let Err(error) = self.write_raw(content.as_bytes()).await {
            return Flow::Fail(error);
        }
        drop(content);
        response::script_end(&mut self.out);
        self.reply_ok("");
        Flow::Continue
    }

    /// Mémoire du nœud épuisée pour la réponse : `NO (TRYLATER)`.
    fn memory_exhausted(&mut self) {
        self.reply_no(
            Some(ResponseCode::TryLater),
            "Server memory exhausted, try again later.",
        );
    }

    /// `DELETESCRIPT name` (RFC 5804 §2.10) : le script actif ne se supprime pas (`ACTIVE`).
    async fn delete_script(&mut self, name: String) -> Flow {
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let Some(script) = self.script_id(&store, name).await else {
            return Flow::Continue;
        };
        match store
            .sieve_script_delete(SieveScriptRefParams { script })
            .await
        {
            Ok(_) => {
                self.shared.metrics.deleted();
                self.reply_ok("");
            }
            Err(error) => self.reply_error(&MailError::from(error)),
        }
        Flow::Continue
    }

    /// `RENAMESCRIPT old new` (RFC 5804 §2.11) : nom pris par un autre script :
    /// `ALREADYEXISTS`.
    async fn rename_script(&mut self, old: String, new: String) -> Flow {
        let store = match self.user_store().await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let Some(script) = self.script_id(&store, old).await else {
            return Flow::Continue;
        };
        match store
            .sieve_script_rename(SieveRenameParams { script, name: new })
            .await
        {
            Ok(_) => self.reply_ok(""),
            Err(error) => self.reply_error(&MailError::from(error)),
        }
        Flow::Continue
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;

    fn argument(bytes: &[u8]) -> Argument {
        let mut receiver = Receiver::new();
        let mut line = b"NOOP ".to_vec();
        line.extend_from_slice(bytes);
        line.extend_from_slice(b"\r\n");
        match receiver.ingest(&line).item {
            Some(Ok(Received::Request(mut request))) => request.arguments.remove(0),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn names_are_nfc_strings_and_numbers_are_atoms() {
        // « é » décomposé (e + accent) mis en forme composée
        assert_eq!(
            script_name(&argument("\"e\u{301}t\u{e9}\"".as_bytes())).as_deref(),
            Some("\u{e9}t\u{e9}")
        );
        assert_eq!(script_name(&argument(b"atom")), None);
        assert_eq!(number(&argument(b"1000")), Some(1000));
        assert_eq!(number(&argument(b"\"1000\"")), None);
        assert_eq!(number(&argument(b"4294967296")), None);
        assert_eq!(number(&argument(b"-1")), None);
    }
}
