// SPDX-License-Identifier: AGPL-3.0-only

//! Écritures (plan du lot 8, §10 ; décisions I13, I14, I24, I25) : `STORE`, `COPY`, `MOVE`,
//! `EXPUNGE`, `UID EXPUNGE`, `CLOSE`, `APPEND`. Toutes par les fonctions `fn::mail_*` au nom de
//! l'utilisateur, par lots de 500 UID (`{ mailbox, uids }`, décision I32 : la session ne calcule
//! jamais une clé de fiche).
//!
//! Les écritures d'une session ne passent pas par l'ordre par compte des remises : elles sont
//! rejouées sur conflit de transaction (`imap.write_attempts`, 5 essais ; attente croissante de
//! 15 ms tirée au hasard de ± 50 %).

use bytes::Bytes;
use lyxal_mail_proto::imap::response::append::Arguments as AppendArguments;
use lyxal_mail_proto::imap::response::copy_move::Arguments as CopyArguments;
use lyxal_mail_proto::imap::response::push_int;
use lyxal_mail_proto::imap::response::store::{Arguments as StoreArguments, Operation};
use lyxal_mail_proto::imap::{Command, Flag, ResponseCode, Sequence, StatusResponse};
use lyxal_surreal::{LyxalSurrealError, ToSql};
use roaring::RoaringBitmap;
use std::future::Future;
use std::time::Duration;

use super::{ErrorContext, Flow, ImapSession};
use crate::error::MailError;
use crate::imap::metrics::ImapMetrics;
use crate::imap::selected::{uid_of, write_flags_fetch, FlagState};
use crate::ingest::Delivery;
use crate::mime::DeliveryFlags;
use crate::models::{
    AccountGetParams, ExpungeParams, ExpungeResult, FlagsSetParams, MailDatetime, MessageTarget,
    TransferParams,
};
use crate::net::MemoryClass;
use crate::store::MailStore;

/// UID par appel d'écriture (lots des fonctions `fn::mail_message_*`).
pub(super) const WRITE_BATCH: usize = 500;

/// UID en entiers de la base.
pub(super) fn uid_list(uids: &[u32]) -> Vec<i64> {
    uids.iter().copied().map(i64::from).collect()
}

/// Écriture rejouée tant qu'elle échoue sur un conflit de transaction (annulée par la base,
/// sans effet), `attempts` essais au plus ; chaque rejeu et chaque refus final sont comptés.
pub(super) async fn retry_writes<T, F, Fut>(
    metrics: &ImapMetrics,
    attempts: u32,
    mut call: F,
) -> Result<T, LyxalSurrealError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, LyxalSurrealError>>,
{
    let mut attempt = 1;
    loop {
        match call().await {
            Err(error) if error.is_transient_conflict() => {
                if attempt >= attempts {
                    metrics.conflict_refused();
                    return Err(error);
                }
                metrics.conflict_replayed();
                // 15 ms × essai, ± 50 % (aucun usage cryptographique du tirage)
                let base = 15 * u64::from(attempt);
                let jitter = fastrand::u64(0..=base);
                tokio::time::sleep(Duration::from_millis(base / 2 + jitter)).await;
                attempt += 1;
            }
            other => return other,
        }
    }
}

/// Drapeau d'IMAP → nom de la base (`$seen`… ; mots-clés tels quels, mis en minuscules par la
/// base) ; `\Recent` n'est jamais rangé.
fn flag_name(flag: &Flag) -> Option<String> {
    Some(match flag {
        Flag::Seen => "$seen".to_string(),
        Flag::Answered => "$answered".to_string(),
        Flag::Flagged => "$flagged".to_string(),
        Flag::Deleted => "$deleted".to_string(),
        Flag::Draft => "$draft".to_string(),
        Flag::Recent => return None,
        Flag::Keyword(keyword) => keyword.as_str().to_string(),
    })
}

impl ImapSession {
    fn write_settings(&self) -> (std::sync::Arc<ImapMetrics>, u32) {
        (
            self.shared.metrics.clone(),
            self.shared.config.write_attempts,
        )
    }

    /// Dossier sélectionné modifiable ; `EXAMINE` : `NO`.
    fn writable(&mut self, tag: &str) -> Option<String> {
        match &self.selected {
            Some(view) if !view.read_only => Some(view.id.clone()),
            Some(_) => {
                self.finish(
                    tag,
                    StatusResponse::no("Mailbox is read-only.").with_code(ResponseCode::Cannot),
                );
                None
            }
            None => {
                self.finish(tag, StatusResponse::bad("No mailbox selected."));
                None
            }
        }
    }

    /// UID désignés par un ensemble (`$` compris) ; aucun dossier sélectionné : `BAD`.
    fn resolve(&mut self, tag: &str, set: &Sequence, is_uid: bool) -> Option<RoaringBitmap> {
        let resolved = self.selected.as_ref().map(|view| view.resolve(set, is_uid));
        if resolved.is_none() {
            self.finish(tag, StatusResponse::bad("No mailbox selected."));
        }
        resolved
    }

    /// `STORE` / `UID STORE` (§10.1) ; `UNCHANGEDSINCE` (RFC 7162 §3.1.3) : les messages
    /// modifiés depuis sont laissés tels quels et rendus dans `OK [MODIFIED …]` (UID pour
    /// `UID STORE`, numéros de séquence sinon). En `CONDSTORE`, chaque réponse `FETCH` porte le
    /// `MODSEQ` du message, et un message modifié est annoncé (`UID`, `MODSEQ`) même en
    /// `.SILENT`.
    pub(super) async fn store(&mut self, tag: &str, arguments: StoreArguments) -> Flow {
        if arguments.unchanged_since.is_some() {
            self.enable_condstore();
        }
        let Some(mailbox) = self.writable(tag) else {
            return Flow::Continue;
        };
        let Some(targets) = self.resolve(tag, &arguments.sequence_set, arguments.is_uid) else {
            return Flow::Continue;
        };
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let names: Vec<String> = arguments.flags.iter().filter_map(flag_name).collect();
        let (metrics, attempts) = self.write_settings();
        let uids: Vec<u32> = targets.iter().collect();
        let unchanged_since = arguments
            .unchanged_since
            .map(|modseq| i64::try_from(modseq).unwrap_or(i64::MAX));
        let mut expunge_issued = false;
        let mut modified = RoaringBitmap::new();
        for chunk in uids.chunks(WRITE_BATCH) {
            if names.is_empty() && arguments.operation != Operation::Set {
                break;
            }
            let mut params = FlagsSetParams {
                selection: MessageTarget::Uids {
                    mailbox: mailbox.clone(),
                    uids: uid_list(chunk),
                },
                unchanged_since,
                ..FlagsSetParams::default()
            };
            match arguments.operation {
                Operation::Set => params.replace = Some(names.clone()),
                Operation::Add => params.add = Some(names.clone()),
                Operation::Clear => params.remove = Some(names.clone()),
            }
            let result = match retry_writes(&metrics, attempts, || {
                store.message_flags_set(params.clone())
            })
            .await
            {
                Ok(result) => result,
                Err(error) => {
                    self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox);
                    return Flow::Continue;
                }
            };
            let mut answered = RoaringBitmap::new();
            for conflict in &result.conflicts {
                if let Some(uid) = uid_of(conflict.uid) {
                    answered.insert(uid);
                    modified.insert(uid);
                }
            }
            let condstore = self.condstore;
            if !arguments.is_silent {
                if let Some(view) = self.selected.as_mut() {
                    let keywords: Vec<String> = result
                        .updated
                        .iter()
                        .chain(result.unchanged.iter())
                        .flat_map(|row| row.keywords.iter().cloned())
                        .collect();
                    view.announce_keywords(&mut self.io.out, &keywords);
                }
            }
            for (row, changed) in result
                .updated
                .iter()
                .map(|row| (row, true))
                .chain(result.unchanged.iter().map(|row| (row, false)))
            {
                let Some(uid) = uid_of(row.uid) else {
                    continue;
                };
                answered.insert(uid);
                let Some(view) = self.selected.as_mut() else {
                    continue;
                };
                if changed {
                    view.note_reported(uid, row.modseq);
                }
                let Some(sequence) = view.sequence_of(uid) else {
                    continue;
                };
                let out = &mut self.io.out;
                if !arguments.is_silent {
                    write_flags_fetch(
                        out,
                        sequence,
                        uid,
                        &FlagState::from(row),
                        condstore.then_some(row.modseq),
                    );
                } else if condstore && changed {
                    // RFC 7162 §3.2 : le nouveau MODSEQ est annoncé même en `.SILENT`
                    out.extend_from_slice(b"* ");
                    push_int(out, sequence);
                    out.extend_from_slice(b" FETCH (UID ");
                    push_int(out, uid);
                    out.extend_from_slice(b" MODSEQ (");
                    push_int(out, u64::try_from(row.modseq).unwrap_or(0));
                    out.extend_from_slice(b"))\r\n");
                }
            }
            if chunk.iter().any(|uid| !answered.contains(*uid)) {
                expunge_issued = true;
            }
            if let Err(error) = self.io.flush_if_large().await {
                return Flow::Fail(error);
            }
        }
        self.refresh_quietly(&store).await;
        self.write_updates(arguments.is_uid);
        let response = if !modified.is_empty() {
            let ids: Vec<u32> = if arguments.is_uid {
                modified.iter().collect()
            } else {
                let view = self.selected.as_ref();
                modified
                    .iter()
                    .filter_map(|uid| view.and_then(|view| view.sequence_of(uid)))
                    .collect()
            };
            StatusResponse::ok("Conditional STORE failed for some messages.")
                .with_code(ResponseCode::Modified(ids))
        } else if expunge_issued && !arguments.is_uid {
            StatusResponse::ok("Some messages were expunged.")
                .with_code(ResponseCode::ExpungeIssued)
        } else {
            StatusResponse::completed(Command::Store(arguments.is_uid))
        };
        self.finish(tag, response);
        Flow::Continue
    }

    /// `COPY` / `MOVE` et leurs formes `UID` (§10.2).
    pub(super) async fn copy_move(
        &mut self,
        tag: &str,
        arguments: CopyArguments,
        is_move: bool,
    ) -> Flow {
        let source = if is_move {
            match self.writable(tag) {
                Some(source) => source,
                None => return Flow::Continue,
            }
        } else {
            match &self.selected {
                Some(view) => view.id.clone(),
                None => return Flow::Continue,
            }
        };
        let Some(targets) = self.resolve(tag, &arguments.sequence_set, arguments.is_uid) else {
            return Flow::Continue;
        };
        let command = if is_move {
            Command::Move(arguments.is_uid)
        } else {
            Command::Copy(arguments.is_uid)
        };
        if targets.len() > u64::from(self.shared.config.max_copy_messages) {
            self.finish(
                tag,
                StatusResponse::no("Too many messages.").with_code(ResponseCode::Limit),
            );
            return Flow::Continue;
        }
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let name = super::mailbox::normalize(&arguments.mailbox_name);
        let target = match self
            .find_mailbox(tag, &store, &name, ErrorContext::Target)
            .await
        {
            Ok(target) => target,
            Err(flow) => return flow,
        };
        let target_id = target.id.to_sql();
        if is_move && target_id == source {
            self.finish(
                tag,
                StatusResponse::no("Source and target are the same mailbox.")
                    .with_code(ResponseCode::Cannot),
            );
            return Flow::Continue;
        }
        if targets.is_empty() {
            self.finish(tag, StatusResponse::completed(command));
            return Flow::Continue;
        }
        let uids: Vec<u32> = targets.iter().collect();
        let flow = if is_move {
            self.move_batches(tag, &store, &source, &target_id, &uids)
                .await
        } else {
            self.copy_batches(tag, &store, &source, &target_id, &uids)
                .await
        };
        if !matches!(flow, Some(Flow::Continue)) {
            return flow.unwrap_or(Flow::Continue);
        }
        if self
            .selected
            .as_ref()
            .is_some_and(|view| view.id == target_id)
        {
            self.refresh_quietly(&store).await;
        }
        self.write_updates(arguments.is_uid || is_move);
        Flow::Continue
    }

    /// `COPY` par lots ; un échec après un premier lot efface les copies faites (compensation par
    /// leurs identifiants, décision I13) avant `NO`. `None` : refus écrit.
    async fn copy_batches(
        &mut self,
        tag: &str,
        store: &MailStore,
        source: &str,
        target: &str,
        uids: &[u32],
    ) -> Option<Flow> {
        let (metrics, attempts) = self.write_settings();
        let mut pairs: Vec<(u32, u32)> = Vec::with_capacity(uids.len());
        let mut copies: Vec<String> = Vec::new();
        let mut uid_validity = 0;
        for chunk in uids.chunks(WRITE_BATCH) {
            let params = TransferParams {
                selection: MessageTarget::Uids {
                    mailbox: source.to_string(),
                    uids: uid_list(chunk),
                },
                target: target.to_string(),
            };
            match retry_writes(&metrics, attempts, || store.message_copy(params.clone())).await {
                Ok(result) => {
                    uid_validity = u32::try_from(result.uid_validity).unwrap_or(0);
                    for copied in result.copied {
                        copies.push(copied.id.to_sql());
                        if let (Some(from), Some(to)) =
                            (uid_of(copied.source_uid), uid_of(copied.uid))
                        {
                            pairs.push((from, to));
                        }
                    }
                }
                Err(error) => {
                    self.compensate(store, target, &copies).await;
                    self.finish_error(tag, &MailError::from(error), ErrorContext::Target);
                    return None;
                }
            }
        }
        self.shared.metrics.copied(pairs.len() as u64);
        pairs.sort_unstable();
        let response = if pairs.is_empty() {
            StatusResponse::completed(Command::Copy(false))
        } else {
            StatusResponse::ok("COPY completed").with_code(ResponseCode::CopyUid {
                uid_validity,
                src_uids: pairs.iter().map(|pair| pair.0).collect(),
                dest_uids: pairs.iter().map(|pair| pair.1).collect(),
            })
        };
        self.finish(tag, response);
        Some(Flow::Continue)
    }

    /// Efface les copies d'un `COPY` en échec (aucune perte : une panne ici laisse des copies en
    /// trop dans la cible, journalisée).
    async fn compensate(&mut self, store: &MailStore, target: &str, copies: &[String]) {
        let (metrics, attempts) = self.write_settings();
        for chunk in copies.chunks(WRITE_BATCH) {
            let params = ExpungeParams {
                mailbox: target.to_string(),
                messages: Some(chunk.to_vec()),
                ..ExpungeParams::default()
            };
            if let Err(error) =
                retry_writes(&metrics, attempts, || store.message_expunge(params.clone())).await
            {
                tracing::warn!(
                    code = %MailError::from(error).code(),
                    copies = chunk.len(),
                    "copies d'un COPY en échec non effacées"
                );
            }
        }
    }

    /// `MOVE` par lots : chaque lot est une transaction, annoncé (`COPYUID` puis `EXPUNGE`) dès
    /// qu'il est fait ; un échec au milieu garde les lots faits et rend `NO` (décision I14).
    async fn move_batches(
        &mut self,
        tag: &str,
        store: &MailStore,
        source: &str,
        target: &str,
        uids: &[u32],
    ) -> Option<Flow> {
        let (metrics, attempts) = self.write_settings();
        for chunk in uids.chunks(WRITE_BATCH) {
            let params = TransferParams {
                selection: MessageTarget::Uids {
                    mailbox: source.to_string(),
                    uids: uid_list(chunk),
                },
                target: target.to_string(),
            };
            let result =
                match retry_writes(&metrics, attempts, || store.message_move(params.clone())).await
                {
                    Ok(result) => result,
                    Err(error) => {
                        self.finish_error(tag, &MailError::from(error), ErrorContext::Target);
                        return None;
                    }
                };
            let mut pairs: Vec<(u32, u32)> = result
                .moved
                .iter()
                .filter_map(|moved| Some((uid_of(moved.from_uid)?, uid_of(moved.uid)?)))
                .collect();
            pairs.sort_unstable();
            if !pairs.is_empty() {
                let uid_validity = u32::try_from(result.uid_validity).unwrap_or(0);
                self.io.push(
                    &StatusResponse::ok("Moved.").with_code(ResponseCode::CopyUid {
                        uid_validity,
                        src_uids: pairs.iter().map(|pair| pair.0).collect(),
                        dest_uids: pairs.iter().map(|pair| pair.1).collect(),
                    }),
                );
            }
            if let Some(view) = self.selected.as_mut() {
                for (from, _) in &pairs {
                    view.note_expunged(*from);
                }
            }
            self.shared.metrics.moved(pairs.len() as u64);
            self.write_updates(true);
            if let Err(error) = self.io.flush_if_large().await {
                return Some(Flow::Fail(error));
            }
        }
        self.finish(tag, StatusResponse::completed(Command::Move(false)));
        Some(Flow::Continue)
    }

    /// Effacements d'un appel annoncés aussitôt.
    fn announce_expunged(&mut self, result: &ExpungeResult) {
        if let Some(view) = self.selected.as_mut() {
            for version in &result.expunged {
                if let Some(uid) = uid_of(version.uid) {
                    view.note_expunged(uid);
                }
            }
        }
        self.shared.metrics.expunged(result.expunged.len() as u64);
    }

    /// Efface les `\Deleted` du dossier (500 par appel) ou ceux d'un ensemble d'UID ;
    /// `announce` : réponses `EXPUNGE` écrites lot par lot.
    async fn expunge_deleted(
        &mut self,
        store: &MailStore,
        mailbox: &str,
        uids: Option<Vec<u32>>,
        announce: bool,
    ) -> Result<(), Result<MailError, Flow>> {
        let (metrics, attempts) = self.write_settings();
        let mut calls: Vec<ExpungeParams> = match &uids {
            Some(uids) => uids
                .chunks(WRITE_BATCH)
                .map(|chunk| ExpungeParams {
                    mailbox: mailbox.to_string(),
                    uids: Some(uid_list(chunk)),
                    ..ExpungeParams::default()
                })
                .collect(),
            None => Vec::new(),
        };
        let all_deleted = uids.is_none();
        loop {
            let params = if all_deleted {
                ExpungeParams {
                    mailbox: mailbox.to_string(),
                    ..ExpungeParams::default()
                }
            } else {
                match calls.pop() {
                    Some(params) => params,
                    None => return Ok(()),
                }
            };
            let result = retry_writes(&metrics, attempts, || store.message_expunge(params.clone()))
                .await
                .map_err(|error| Ok(MailError::from(error)))?;
            if announce {
                self.announce_expunged(&result);
                self.write_updates(true);
                self.io
                    .flush_if_large()
                    .await
                    .map_err(|error| Err(Flow::Fail(error)))?;
            } else {
                self.shared.metrics.expunged(result.expunged.len() as u64);
            }
            if all_deleted && !result.more {
                return Ok(());
            }
        }
    }

    /// `EXPUNGE` / `UID EXPUNGE` (UIDPLUS) (§10.3).
    pub(super) async fn expunge(&mut self, tag: &str, set: Option<Sequence>) -> Flow {
        let Some(mailbox) = self.writable(tag) else {
            return Flow::Continue;
        };
        let uids = match &set {
            Some(set) => match self.resolve(tag, set, true) {
                Some(targets) => Some(targets.iter().collect::<Vec<u32>>()),
                None => return Flow::Continue,
            },
            None => None,
        };
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        match self.expunge_deleted(&store, &mailbox, uids, true).await {
            Ok(()) => {}
            Err(Ok(error)) => {
                self.finish_error(tag, &error, ErrorContext::Mailbox);
                return Flow::Continue;
            }
            Err(Err(flow)) => return flow,
        }
        self.refresh_quietly(&store).await;
        self.write_updates(true);
        self.finish(
            tag,
            StatusResponse::completed(Command::Expunge(set.is_some())),
        );
        Flow::Continue
    }

    /// `CLOSE` (efface les `\Deleted` sans réponse, sauf en lecture seule) et `UNSELECT`.
    pub(super) async fn close(&mut self, tag: &str, expunge: bool) -> Flow {
        let writable = self
            .selected
            .as_ref()
            .filter(|view| !view.read_only)
            .map(|view| view.id.clone());
        if let (true, Some(mailbox)) = (expunge, writable) {
            let store = match self.user_store(tag).await {
                Ok(store) => store,
                Err(flow) => return flow,
            };
            match self.expunge_deleted(&store, &mailbox, None, false).await {
                Ok(()) => {}
                Err(Ok(error)) => {
                    self.deselect();
                    self.finish_error(tag, &error, ErrorContext::Mailbox);
                    return Flow::Continue;
                }
                Err(Err(flow)) => return flow,
            }
        }
        self.deselect();
        let command = if expunge {
            Command::Close
        } else {
            Command::Unselect
        };
        self.finish(tag, StatusResponse::completed(command));
        Flow::Continue
    }

    /// Contrôles d'un message d'`APPEND` annoncé, **avant** la continuation `+` : `APPENDLIMIT`,
    /// quota restant du compte, budget mémoire (classe « messages reçus ») ; `Some` : refus, le
    /// littéral n'est pas reçu.
    pub(super) async fn append_admission(&mut self, size: u32) -> Option<StatusResponse> {
        let Some(user) = &mut self.user else {
            return Some(StatusResponse::bad("Not authenticated."));
        };
        if size > user.append_limit {
            return Some(StatusResponse::no("Message too large.").with_code(ResponseCode::TooBig));
        }
        let unavailable =
            || StatusResponse::no("Temporarily unavailable.").with_code(ResponseCode::Unavailable);
        let Ok(store) = user.user.store().await else {
            return Some(unavailable());
        };
        match store.quota_get(AccountGetParams { account: None }).await {
            Ok(quota) => {
                if let Some(limit) = quota.quota_bytes {
                    if quota.used_bytes.saturating_add(i64::from(size)) > limit {
                        return Some(
                            StatusResponse::no("Quota exceeded.")
                                .with_code(ResponseCode::OverQuota),
                        );
                    }
                }
            }
            Err(_) => return Some(unavailable()),
        }
        let mut reservation = self
            .shared
            .budget
            .reservation(MemoryClass::Inbound, u64::from(size));
        if reservation
            .try_reserve_within_limit(u64::from(size))
            .is_err()
        {
            return Some(
                StatusResponse::no("Server memory exhausted, try again later.")
                    .with_code(ResponseCode::Limit),
            );
        }
        self.append_memory = Some(reservation);
        None
    }

    /// `APPEND` (§10.4) : `MailIngest::deliver` au nom de l'utilisateur (lecture MIME, écriture
    /// chiffrée, inscription d'origine `append`), sans antivirus (décision I25).
    pub(super) async fn append(&mut self, tag: &str, arguments: AppendArguments) -> Flow {
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let name = super::mailbox::normalize(&arguments.mailbox_name);
        let target = match self
            .find_mailbox(tag, &store, &name, ErrorContext::Target)
            .await
        {
            Ok(target) => target,
            Err(flow) => return flow,
        };
        let Some(account) = self.user.as_ref().map(|user| user.account.clone()) else {
            return Flow::Continue;
        };
        let mut flags = DeliveryFlags::default();
        for flag in &arguments.flags {
            match flag {
                Flag::Seen => flags.seen = true,
                Flag::Answered => flags.answered = true,
                Flag::Flagged => flags.flagged = true,
                Flag::Deleted => flags.deleted = true,
                Flag::Draft => flags.draft = true,
                Flag::Recent => {}
                Flag::Keyword(keyword) => flags.keywords.push(keyword.as_str().to_string()),
            }
        }
        let received_at = arguments.received_at.and_then(|date| {
            MailDatetime::from_timestamp(date.unix_timestamp(), date.nanosecond())
        });
        let target_id = target.id.to_sql();
        let delivery = Delivery {
            account,
            mailbox: target_id.clone(),
            raw: Bytes::from(arguments.message),
            received_at,
            flags,
        };
        // Dépôt rejoué sur conflit de transaction (décision I24), comme les autres écritures :
        // la transaction annulée n'a rien inscrit
        let (metrics, attempts) = self.write_settings();
        let mut attempt = 1;
        let delivered = loop {
            match self.shared.ingest.deliver(&store, delivery.clone()).await {
                Err(MailError::Surreal(error)) if error.is_transient_conflict() => {
                    if attempt >= attempts {
                        metrics.conflict_refused();
                        break Err(MailError::Surreal(error));
                    }
                    metrics.conflict_replayed();
                    let base = 15 * u64::from(attempt);
                    let jitter = fastrand::u64(0..=base);
                    tokio::time::sleep(Duration::from_millis(base / 2 + jitter)).await;
                    attempt += 1;
                }
                other => break other,
            }
        };
        match delivered {
            Ok(message) => {
                self.shared.metrics.appended();
                if self
                    .selected
                    .as_ref()
                    .is_some_and(|view| view.id == target_id)
                {
                    self.refresh_quietly(&store).await;
                    self.write_updates(false);
                }
                let response = match uid_of(message.uid) {
                    Some(uid) => {
                        StatusResponse::ok("APPEND completed").with_code(ResponseCode::AppendUid {
                            uid_validity: u32::try_from(target.uid_validity).unwrap_or(0),
                            uids: vec![uid],
                        })
                    }
                    None => StatusResponse::completed(Command::Append),
                };
                self.finish(tag, response);
            }
            Err(error) => {
                if !error.is_business() {
                    tracing::warn!(code = %error.code(), "dépôt IMAP en échec");
                }
                self.finish_error(tag, &error, ErrorContext::Target);
            }
        }
        Flow::Continue
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use lyxal_mail_proto::imap::response::serialize_sequence;
    use lyxal_mail_proto::imap::Keyword;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn flags_are_named_as_in_the_database() {
        assert_eq!(flag_name(&Flag::Seen).as_deref(), Some("$seen"));
        assert_eq!(flag_name(&Flag::Recent), None);
        let keyword = Flag::Keyword(Keyword::new("$Label1").expect("mot-clé"));
        assert_eq!(flag_name(&keyword).as_deref(), Some("$Label1"));
        let mut out = Vec::new();
        serialize_sequence(&mut out, &[1, 2, 3, 7]);
        assert_eq!(out, b"1:3,7");
    }

    #[tokio::test]
    async fn conflicts_are_replayed_then_counted_as_refused() {
        let metrics = ImapMetrics::default();
        let calls = AtomicU32::new(0);
        // Erreur dont le texte est celui d'un conflit de transaction (seul critère du rejeu)
        let conflict = || LyxalSurrealError::InvalidFunctionName {
            function: "Transaction conflict".to_string(),
        };
        let result: Result<(), _> = retry_writes(&metrics, 3, || async {
            calls.fetch_add(1, Ordering::Relaxed);
            Err(conflict())
        })
        .await;
        assert!(result.is_err());
        assert_eq!(calls.load(Ordering::Relaxed), 3);
        let values = metrics.snapshot();
        assert_eq!(values["conflicts_replayed"], 2);
        assert_eq!(values["conflicts_refused"], 1);
    }
}
