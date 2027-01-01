// SPDX-License-Identifier: AGPL-3.0-only

//! Veille (`IDLE`, RFC 2177 ; plan du lot 8, §12.3 et §12.4 ; sous-lot 8d) et annonces des
//! changements signalés par le hub des notifications à la fin des autres commandes.
//!
//! Pendant une veille, la session attend à la fois la ligne `DONE` du logiciel, le réveil du hub
//! (changement du compte sur n'importe quel nœud), le signe de vie (`* OK Still here`, toutes les
//! `imap.idle_keepalive_seconds`), le contrôle périodique (toutes les 30 s : jeton renouvelé au
//! besoin, session révoquée → `* BYE` ; requête `LIVE` du nœud inactive → `HIGHESTMODSEQ` du
//! dossier relu) et la fin de la veille (`imap.idle_timeout_seconds`, puis `* BYE`). Un réveil
//! relit la vue par `fn::mail_message_changes`, sous la session de l'utilisateur ; deux relectures
//! sont séparées d'au moins `imap.notify_coalesce_ms` (une rafale de changements donne une
//! relecture). Une relecture en échec (base indisponible, lecture refusée) laisse la
//! notification due : elle est reprise après un délai borné (250 ms doublés jusqu'à 8 s) jusqu'à
//! ce que la vue soit à jour, même si la requête `LIVE` du nœud reste active. Toute autre ligne
//! que `DONE` termine la veille par `BAD`.

use lyxal_mail_proto::imap::response::continuation;
use lyxal_mail_proto::imap::{Command, Received, StatusResponse};
use std::time::Duration;
use tokio::time::Instant;

use super::{Fill, Flow, ImapSession};
use crate::changes::ChangeSubscription;
use crate::error::MailError;
use crate::login::LoginRefusal;
use crate::models::MailboxRefParams;

/// Vrai si une réponse non sollicitée `EXPUNGE` / `VANISHED` peut suivre la commande
/// (RFC 9051 §7.5.1 : jamais pendant `FETCH`, `STORE` ou `SEARCH` non UID ; `COPY`, `SORT` et
/// `THREAD` non UID, qui rendent des numéros de séquence, traités de même, comme à la fin de la
/// commande).
fn allows_expunge(command: Command) -> bool {
    !matches!(
        command,
        Command::Fetch(false)
            | Command::Store(false)
            | Command::Search(false)
            | Command::Sort(false)
            | Command::Thread(false)
            | Command::Copy(false)
    )
}

/// Premier délai avant de reprendre une relecture de veille en échec.
const RETRY_FIRST: Duration = Duration::from_millis(250);

/// Plus long délai entre deux reprises d'une relecture de veille en échec.
const RETRY_MAX: Duration = Duration::from_secs(8);

/// Délai avant la reprise suivante : `RETRY_FIRST`, puis doublé jusqu'à `RETRY_MAX`.
fn next_retry(previous: Option<Duration>) -> Duration {
    previous.map_or(RETRY_FIRST, |delay| delay.saturating_mul(2).min(RETRY_MAX))
}

/// Issue d'une relecture de veille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refresh {
    /// Vue à jour (ou rien à relire) : la notification est soldée.
    Done,
    /// Échec passager (base indisponible, lecture refusée) : la notification reste due.
    Failed,
}

/// Attend un changement du compte (jamais sans abonnement).
async fn changed(changes: Option<&mut ChangeSubscription>) {
    match changes {
        Some(changes) => changes.changed().await,
        None => std::future::pending().await,
    }
}

/// Ce qui réveille une veille.
enum Wake {
    Input(Result<Fill, crate::net::NetError>),
    Changed,
    Timer,
}

impl ImapSession {
    /// Après une commande : si le hub a signalé un changement du compte (ou si une relecture
    /// précédente a échoué, `view_behind`), relit la vue et insère les annonces dues avant la
    /// réponse étiquetée (aucune relecture sinon). Le signal reste dû tant que la vue n'a pas
    /// été relue avec succès : la commande suivante, ou la veille, reprend la relecture.
    pub(super) async fn announce_notified(&mut self, command: Command) {
        if command == Command::Idle || self.selected.is_none() {
            return;
        }
        let covered = self.selected.as_ref().map_or(0, |view| view.modseq);
        let signalled = self
            .user
            .as_mut()
            .is_some_and(|user| user.changes.has_changed() && user.changes.take(covered));
        if !signalled && !self.view_behind {
            return;
        }
        self.view_behind = true;
        let Some(at) = self.tagged_at.filter(|at| *at <= self.io.out.len()) else {
            return;
        };
        let store = match self.user.as_mut() {
            Some(user) => match user.user.store().await {
                Ok(store) => store,
                // Session refusée ou base indisponible : la commande suivante le dira (ou
                // reprendra la relecture)
                Err(_) => {
                    self.shared.metrics.refresh_failed();
                    tracing::warn!("annonce de fin de commande reportée : base indisponible");
                    return;
                }
            },
            None => return,
        };
        self.shared.metrics.notified_read();
        if !self.refresh_quietly(&store).await {
            self.shared.metrics.refresh_failed();
        }
        let tagged = self.io.out.split_off(at);
        self.write_updates(allows_expunge(command));
        self.tagged_at = Some(self.io.out.len());
        self.io.out.extend_from_slice(&tagged);
    }

    /// `IDLE`.
    pub(super) async fn idle(&mut self, tag: &str) -> Flow {
        // Changements en attente annoncés avant la continuation
        if self.selected.is_some() {
            if let Err(flow) = self.refresh(tag).await {
                return flow;
            }
            self.write_updates(true);
        } else if let Some(user) = self.user.as_mut() {
            user.changes.mark_seen();
        }
        continuation(&mut self.io.out, "idling");
        self.receiver.expect_line();
        self.shared.metrics.idle_started();
        let flow = self.idle_loop(tag).await;
        self.shared.metrics.idle_ended();
        flow
    }

    async fn idle_loop(&mut self, tag: &str) -> Flow {
        let config = &self.shared.config;
        let coalesce = config.notify_coalesce;
        let keepalive = (!config.idle_keepalive.is_zero()).then_some(config.idle_keepalive);
        let fallback = self.shared.changes.settings().fallback_interval;
        let started = Instant::now();
        let ends_at = started + config.idle_timeout;
        let mut next_keepalive = keepalive.map(|period| started + period);
        let mut next_check = started + fallback;
        let mut refresh_at: Option<Instant> = None;
        let mut last_refresh: Option<Instant> = None;
        // Relecture due après un échec : délai de la dernière reprise
        let mut retry: Option<Duration> = None;
        loop {
            // Entrée déjà reçue : `DONE` (ou toute autre ligne)
            let ingested = self.receiver.ingest(self.io.pending());
            self.io.consume(ingested.consumed);
            if let Some(item) = ingested.item {
                return self.idle_input(tag, item);
            }
            if let Err(error) = self.io.flush().await {
                return Flow::Fail(error);
            }
            let mut deadline = next_check.min(ends_at);
            if let Some(at) = next_keepalive {
                deadline = deadline.min(at);
            }
            if let Some(at) = refresh_at {
                deadline = deadline.min(at);
            }
            // Réponses envoyées : la lecture ne réécrit rien (une lecture interrompue ne perd
            // aucun octet)
            let wake = {
                let changes = self.user.as_mut().map(|user| &mut user.changes);
                tokio::select! {
                    fill = self.io.fill(ends_at) => Wake::Input(fill),
                    () = changed(changes), if refresh_at.is_none() => Wake::Changed,
                    () = tokio::time::sleep_until(deadline) => Wake::Timer,
                }
            };
            match wake {
                Wake::Input(Ok(Fill::Data)) => continue,
                Wake::Input(Ok(Fill::Eof)) => return Flow::Close,
                Wake::Input(Ok(Fill::Timeout)) => {
                    self.shared.metrics.idle_timeout();
                    self.io
                        .push(&StatusResponse::bye("IDLE timed out, reconnect."));
                    return Flow::Close;
                }
                Wake::Input(Ok(Fill::Shutdown)) => {
                    self.io.push(&StatusResponse::bye("Server shutting down."));
                    return Flow::Close;
                }
                Wake::Input(Err(error)) => return Flow::Fail(error),
                Wake::Changed => {
                    let earliest = last_refresh.map_or(Instant::now(), |at| at + coalesce);
                    refresh_at = Some(earliest.max(Instant::now()));
                }
                Wake::Timer => {}
            }
            let now = Instant::now();
            if refresh_at.is_some_and(|at| at <= now) {
                refresh_at = None;
                last_refresh = Some(now);
                match self.idle_notified(retry.is_some()).await {
                    Ok(Refresh::Done) => retry = None,
                    Ok(Refresh::Failed) => {
                        let delay = next_retry(retry);
                        retry = Some(delay);
                        refresh_at = Some(now + delay);
                    }
                    Err(flow) => return flow,
                }
            }
            if now >= next_check {
                next_check = now + fallback;
                // Jeton renouvelé au besoin ; requête LIVE inactive : relecture de repli
                let fallback_read = !self.shared.changes.is_live();
                if let Err(flow) = self.idle_check(fallback_read).await {
                    return flow;
                }
            }
            if let Some(at) = next_keepalive.filter(|at| *at <= now) {
                self.io.out.extend_from_slice(b"* OK Still here\r\n");
                next_keepalive = keepalive.map(|period| at.max(now) + period);
            }
        }
    }

    /// Ligne reçue pendant la veille : `DONE` la termine (`OK`), toute autre ligne aussi
    /// (`BAD`).
    fn idle_input(
        &mut self,
        tag: &str,
        item: Result<Received, lyxal_mail_proto::imap::ReceiveError>,
    ) -> Flow {
        match item {
            Ok(Received::Line(line)) if line.as_bytes().eq_ignore_ascii_case(b"DONE") => {
                self.finish(tag, StatusResponse::completed(Command::Idle));
                Flow::Continue
            }
            Ok(_) => {
                self.finish(tag, StatusResponse::bad("Expected DONE."));
                Flow::Continue
            }
            Err(error) => {
                self.io.push(&error.response());
                if error.is_fatal() {
                    self.io.push(&StatusResponse::bye("Connection closing."));
                    return Flow::Close;
                }
                self.finish(tag, StatusResponse::bad("Expected DONE."));
                Flow::Continue
            }
        }
    }

    /// Store de l'utilisateur pendant la veille (jeton renouvelé au besoin) ; `Ok(None)` : base
    /// indisponible (ou session sans utilisateur), la veille continue ; session révoquée ou
    /// expirée : `* BYE`.
    async fn idle_store(&mut self) -> Result<Option<crate::store::MailStore>, Flow> {
        let Some(user) = self.user.as_mut() else {
            return Ok(None);
        };
        match user.user.store().await {
            Ok(store) => Ok(Some(store)),
            Err(LoginRefusal::Unavailable | LoginRefusal::Full) => Ok(None),
            Err(refusal) => {
                self.auth_log(refusal.as_str());
                self.user = None;
                self.io
                    .push(&StatusResponse::bye("Authentication no longer valid."));
                Err(Flow::Close)
            }
        }
    }

    /// Réveil du hub (ou reprise d'une relecture en échec, `pending`) : relecture si le numéro
    /// du compte dépasse celui de la vue, si la requête a été rouverte ou si une relecture
    /// précédente a échoué ; sinon le signal est seulement pris. `Refresh::Failed` : la
    /// notification reste due, l'appelant reprend la relecture après un délai.
    async fn idle_notified(&mut self, pending: bool) -> Result<Refresh, Flow> {
        let covered = self.selected.as_ref().map(|view| view.modseq);
        let Some(user) = self.user.as_mut() else {
            return Ok(Refresh::Done);
        };
        match covered {
            Some(covered) => {
                // Signal pris dans tous les cas (il ne réveille plus la boucle) ; dû tant que la
                // relecture n'a pas réussi
                let needed = user.changes.take(covered);
                if !needed && !pending && !self.view_behind {
                    return Ok(Refresh::Done);
                }
                // Dû jusqu'à une relecture réussie, même si la veille se termine avant
                self.view_behind = true;
                self.shared.metrics.notified_read();
                self.idle_refresh().await
            }
            None => {
                user.changes.mark_seen();
                Ok(Refresh::Done)
            }
        }
    }

    /// Contrôle périodique : jeton, puis, si `fallback_read`, `HIGHESTMODSEQ` du dossier relu et
    /// vue relue s'il a avancé.
    async fn idle_check(&mut self, fallback_read: bool) -> Result<(), Flow> {
        let Some(store) = self.idle_store().await? else {
            return Ok(());
        };
        if !fallback_read {
            return Ok(());
        }
        let Some((id, modseq)) = self
            .selected
            .as_ref()
            .map(|view| (view.id.clone(), view.modseq))
        else {
            return Ok(());
        };
        self.shared.metrics.fallback_read();
        match store
            .mailbox_get(MailboxRefParams { mailbox: id })
            .await
            .map_err(MailError::from)
        {
            Ok(mailbox) if mailbox.highest_modseq <= modseq => Ok(()),
            // Échec de la relecture : le contrôle suivant la reprend (numéro toujours en avance)
            Ok(_) => self.idle_refresh().await.map(|_| ()),
            Err(error) if error.code() == "MAIL_MAILBOX_NOT_FOUND" => {
                self.io
                    .push(&StatusResponse::bye("Selected mailbox was deleted."));
                Err(Flow::Close)
            }
            Err(error) => {
                tracing::warn!(code = %error.code(), "relecture de repli d'une veille en échec");
                Ok(())
            }
        }
    }

    /// Relit la vue du dossier sélectionné et écrit les annonces dues (effacements compris) ;
    /// sans dossier sélectionné, la notification est seulement marquée vue. Échec passager
    /// (base indisponible, lecture en erreur) : compté, journalisé sans donnée personnelle, et
    /// rendu `Refresh::Failed`.
    async fn idle_refresh(&mut self) -> Result<Refresh, Flow> {
        if self.user.is_none() {
            return Ok(Refresh::Done);
        }
        let Some(store) = self.idle_store().await? else {
            self.shared.metrics.refresh_failed();
            tracing::warn!("relecture d'une veille reportée : base indisponible");
            return Ok(Refresh::Failed);
        };
        let Some(mut view) = self.selected.take() else {
            if let Some(user) = self.user.as_mut() {
                user.changes.mark_seen();
            }
            return Ok(Refresh::Done);
        };
        let result = self.read_changes(&store, &mut view).await;
        self.selected = Some(view);
        match result {
            Ok(false) => {
                self.keep_view_memory();
                self.write_updates(true);
                Ok(Refresh::Done)
            }
            Ok(true) => {
                self.io
                    .push(&StatusResponse::bye("Selected mailbox was deleted."));
                Err(Flow::Close)
            }
            Err(error) => {
                self.shared.metrics.refresh_failed();
                tracing::warn!(code = %error.code(), "relecture d'une veille en échec");
                Ok(Refresh::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expunges_wait_for_commands_that_allow_them() {
        assert!(!allows_expunge(Command::Fetch(false)));
        assert!(!allows_expunge(Command::Store(false)));
        assert!(allows_expunge(Command::Fetch(true)));
        assert!(allows_expunge(Command::Noop));
        assert!(allows_expunge(Command::Status));
    }

    #[test]
    fn failed_refreshes_are_retried_with_a_bounded_backoff() {
        assert_eq!(next_retry(None), RETRY_FIRST);
        assert_eq!(next_retry(Some(RETRY_FIRST)), RETRY_FIRST * 2);
        let mut delay = None;
        for _ in 0..20 {
            delay = Some(next_retry(delay));
        }
        assert_eq!(delay, Some(RETRY_MAX));
    }
}
