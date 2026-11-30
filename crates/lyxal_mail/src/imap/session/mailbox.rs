// SPDX-License-Identifier: AGPL-3.0-only

//! Dossiers et sélection (plan du lot 8, §7 et §8 ; décisions I8, I10 à I12, I18, I21) :
//! `LIST` (et LIST-EXTENDED, LIST-STATUS, SPECIAL-USE), `LSUB`, `STATUS`, `CREATE` (parents
//! créés, CREATE-SPECIAL-USE), `DELETE` (parent refusé, dossier vidé par lots), `RENAME`
//! (`INBOX` refusé), `SUBSCRIBE`, `UNSUBSCRIBE`, `GETQUOTA`, `GETQUOTAROOT`, `SELECT`, `EXAMINE`,
//! et la relecture des changements du dossier sélectionné.
//!
//! Les noms reçus sont mis en forme NFC avant tout appel (§4.4 ; `lyxal_core` n'a pas de
//! primitive NFC, `ROADMAP.md`) ; un nom avec un caractère de contrôle est refusé ici (la base
//! les retirerait sans le dire). Les autres règles des noms (jokers, segments vides, longueurs,
//! `INBOX`) sont celles de `fn::mail_mailbox_path_parse`.

use lyxal_mail_proto::imap::response::list::{
    Arguments as ListArguments, Attribute, ListItem, Response as ListResponse, ReturnOption,
    SelectionOption,
};
use lyxal_mail_proto::imap::response::quota::{
    Arguments as QuotaArguments, QuotaItem, Response as QuotaResponse,
};
use lyxal_mail_proto::imap::response::select::{
    Arguments as SelectArguments, Response as SelectResponse,
};
use lyxal_mail_proto::imap::response::status::{
    Arguments as StatusArguments, Status, StatusItem, StatusValue,
};
use lyxal_mail_proto::imap::response::{
    create::Arguments as CreateArguments, delete::Arguments as DeleteArguments,
    rename::Arguments as RenameArguments, subscribe::Arguments as SubscribeArguments, ImapResponse,
    ObjectId,
};
use lyxal_mail_proto::imap::{Command, Flag, ResponseCode, StatusResponse};
use lyxal_surreal::ToSql;
use roaring::RoaringBitmap;
use std::collections::BTreeSet;
use surrealdb::types::RecordIdKey;
use unicode_normalization::UnicodeNormalization;

use super::write::retry_writes;
use super::{ErrorContext, Flow, ImapSession};
use crate::error::MailError;
use crate::imap::selected::{keyword_flags, uid_of, SelectedMailbox, UpdateMode};
use crate::models::{
    AccountGetParams, ExpungeParams, Mailbox, MailboxCreateParams, MailboxDeleteParams,
    MailboxListParams, MailboxRefParams, MailboxUpdateParams, MessageChangesParams,
    MessageListParams, SubscriptionListParams, SubscriptionSetParams,
};
use crate::store::MailStore;

/// UID lus par page à la sélection (projection `uid`).
const UID_PAGE: i64 = 50_000;
/// Changements lus par page à la relecture.
const CHANGES_PAGE: i64 = 5_000;
/// Abonnements lus par page.
const SUBSCRIPTION_PAGE: i64 = 2_000;

/// Nom reçu mis en forme NFC (§4.4).
pub(super) fn normalize(name: &str) -> String {
    name.nfc().collect()
}

/// Nom de dossier acceptable par la session : aucun caractère de contrôle.
fn acceptable(name: &str) -> bool {
    !name.chars().any(char::is_control)
}

/// Correspondance d'un nom avec un motif de `LIST` (`*` : tout ; `%` : tout sauf `/`).
pub(super) fn matches(pattern: &str, name: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let name: Vec<char> = name.chars().collect();
    // reached[j] : le préfixe du motif lu jusqu'ici reconnaît name[..j]
    let mut reached = vec![false; name.len() + 1];
    reached[0] = true;
    for &symbol in &pattern {
        let mut next = vec![false; name.len() + 1];
        match symbol {
            '*' | '%' => {
                let mut open = false;
                for index in 0..=name.len() {
                    if reached[index] {
                        open = true;
                    }
                    next[index] = open;
                    if symbol == '%' && name.get(index) == Some(&'/') {
                        open = false;
                    }
                }
            }
            literal => {
                for index in 0..name.len() {
                    if reached[index] && name[index] == literal {
                        next[index + 1] = true;
                    }
                }
            }
        }
        reached = next;
    }
    reached[name.len()]
}

/// Motif complet (référence + motif), `INBOX` sans égard à la casse en tête.
fn full_pattern(reference: &str, pattern: &str) -> String {
    let joined = normalize(&format!("{reference}{pattern}"));
    let head = joined.get(..5).unwrap_or_default();
    if head.eq_ignore_ascii_case("INBOX") && matches!(joined.as_bytes().get(5), None | Some(b'/')) {
        format!("INBOX{}", &joined[5..])
    } else {
        joined
    }
}

/// Attribut SPECIAL-USE d'un rôle.
fn role_attribute(role: Option<&str>) -> Option<Attribute> {
    Some(match role? {
        "drafts" => Attribute::Drafts,
        "sent" => Attribute::Sent,
        "junk" => Attribute::Junk,
        "trash" => Attribute::Trash,
        "archive" => Attribute::Archive,
        _ => return None,
    })
}

/// `MAILBOXID` d'un dossier : la clé de sa fiche, si elle est un `objectid` valide.
pub(super) fn mailbox_object_id(mailbox: &Mailbox) -> Option<ObjectId> {
    match &mailbox.id.key {
        RecordIdKey::String(key) => ObjectId::new(key),
        _ => None,
    }
}

fn has_children(boxes: &[Mailbox], path: &str) -> bool {
    let prefix = format!("{path}/");
    boxes.iter().any(|other| other.path.starts_with(&prefix))
}

/// Dossier nommé (`INBOX` : la boîte de réception).
fn find<'a>(boxes: &'a [Mailbox], name: &str) -> Option<&'a Mailbox> {
    let name = name.strip_suffix('/').unwrap_or(name);
    if name.eq_ignore_ascii_case("INBOX") {
        boxes
            .iter()
            .find(|mailbox| mailbox.role.as_deref() == Some("inbox"))
    } else {
        boxes.iter().find(|mailbox| mailbox.path == name)
    }
}

fn status_value(mailbox: &Mailbox, item: Status) -> Option<StatusValue> {
    let number = |value: i64| Some(StatusValue::Number(u64::try_from(value).unwrap_or(0)));
    match item {
        Status::Messages => number(mailbox.total),
        Status::UidNext => number(mailbox.uid_next),
        Status::UidValidity => number(mailbox.uid_validity),
        Status::Unseen => number(mailbox.unseen),
        Status::Deleted => number(mailbox.deleted_count),
        Status::Size => number(mailbox.size),
        Status::Recent => number(0),
        Status::HighestModSeq => number(mailbox.highest_modseq),
        Status::MailboxId => mailbox_object_id(mailbox).map(StatusValue::ObjectId),
        Status::DeletedStorage => None,
    }
}

fn status_item(mailbox: &Mailbox, name: &str, items: &[Status]) -> StatusItem {
    StatusItem {
        mailbox_name: name.to_string(),
        items: items
            .iter()
            .filter_map(|item| status_value(mailbox, *item).map(|value| (*item, value)))
            .collect(),
    }
}

/// Nom d'un dossier tel qu'il est montré (`INBOX` pour la boîte de réception).
fn shown_name(mailbox: &Mailbox) -> String {
    if mailbox.role.as_deref() == Some("inbox") {
        "INBOX".to_string()
    } else {
        mailbox.path.clone()
    }
}

impl ImapSession {
    /// Dossiers du compte (compteurs tenus, 1 000 au plus, M18).
    async fn mailboxes(&mut self, tag: &str, store: &MailStore) -> Result<Vec<Mailbox>, Flow> {
        match store.mailbox_list(MailboxListParams::default()).await {
            Ok(boxes) => Ok(boxes),
            Err(error) => {
                self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox);
                Err(Flow::Continue)
            }
        }
    }

    /// Dossier nommé ; absent : `NO [NONEXISTENT]` (ou `[TRYCREATE]` pour une cible).
    pub(super) async fn find_mailbox(
        &mut self,
        tag: &str,
        store: &MailStore,
        name: &str,
        context: ErrorContext,
    ) -> Result<Mailbox, Flow> {
        let boxes = self.mailboxes(tag, store).await?;
        match find(&boxes, name) {
            Some(mailbox) => Ok(mailbox.clone()),
            None => {
                let (code, text) = if context == ErrorContext::Target {
                    (ResponseCode::TryCreate, "Target mailbox does not exist.")
                } else {
                    (ResponseCode::NonExistent, "Mailbox does not exist.")
                };
                self.finish(tag, StatusResponse::no(text).with_code(code));
                Err(Flow::Continue)
            }
        }
    }

    /// Tous les abonnements du compte (pages suivies jusqu'à la fin).
    async fn subscriptions(
        &mut self,
        tag: &str,
        store: &MailStore,
    ) -> Result<Vec<(String, bool)>, Flow> {
        let mut all = Vec::new();
        let mut after = None;
        loop {
            match store
                .subscription_list(SubscriptionListParams {
                    account: None,
                    after: after.take(),
                    limit: Some(SUBSCRIPTION_PAGE),
                })
                .await
            {
                Ok(page) => {
                    all.extend(page.items.into_iter().map(|item| (item.path, item.exists)));
                    match page.next {
                        Some(next) => after = Some(next),
                        None => return Ok(all),
                    }
                }
                Err(error) => {
                    self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox);
                    return Err(Flow::Continue);
                }
            }
        }
    }

    /// `LIST` et `LSUB` (§7.1).
    pub(super) async fn list(&mut self, tag: &str, arguments: ListArguments, lsub: bool) -> Flow {
        let command = if lsub { Command::Lsub } else { Command::List };
        let is_utf8 = self.ctx.is_utf8();
        if arguments.is_separator_query() {
            let mut item = ListItem::new("");
            item.attributes.push(Attribute::NoSelect);
            ListResponse {
                is_utf8,
                is_lsub: lsub,
                list_items: vec![item],
                status_items: Vec::new(),
            }
            .serialize_into(&mut self.io.out);
            self.finish(tag, StatusResponse::completed(command));
            return Flow::Continue;
        }
        let (reference, patterns, selection, returns) = match arguments {
            ListArguments::Basic {
                reference_name,
                mailbox_name,
            } => (reference_name, vec![mailbox_name], Vec::new(), Vec::new()),
            ListArguments::Extended {
                reference_name,
                mailbox_name,
                selection_options,
                return_options,
            } => (
                reference_name,
                mailbox_name,
                selection_options,
                return_options,
            ),
        };
        let patterns: Vec<String> = patterns
            .iter()
            .map(|pattern| full_pattern(&reference, pattern))
            .collect();
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let boxes = match self.mailboxes(tag, &store).await {
            Ok(boxes) => boxes,
            Err(flow) => return flow,
        };
        let subscribed_selection = lsub || selection.contains(&SelectionOption::Subscribed);
        let wants_subscribed = subscribed_selection || returns.contains(&ReturnOption::Subscribed);
        let subscriptions = if wants_subscribed {
            match self.subscriptions(tag, &store).await {
                Ok(subscriptions) => subscriptions,
                Err(flow) => return flow,
            }
        } else {
            Vec::new()
        };
        let subscribed: BTreeSet<&str> = subscriptions
            .iter()
            .map(|(path, _)| path.as_str())
            .collect();
        let pattern_match = |name: &str| patterns.iter().any(|pattern| matches(pattern, name));
        let status = returns.iter().find_map(|option| match option {
            ReturnOption::Status(items) => Some(items.clone()),
            _ => None,
        });
        let mut items: Vec<(ListItem, Option<&Mailbox>)> = Vec::new();
        if subscribed_selection {
            let recursive = selection.contains(&SelectionOption::RecursiveMatch);
            let mut seen = BTreeSet::new();
            for (path, exists) in &subscriptions {
                let mailbox = find(&boxes, path);
                if pattern_match(path) && seen.insert(path.clone()) {
                    let mut item = ListItem::new(path.clone());
                    if lsub {
                        // LSUB (rev1) : aucun attribut d'abonnement
                    } else {
                        item.attributes.push(Attribute::Subscribed);
                        if !exists {
                            item.attributes.push(Attribute::NonExistent);
                        }
                    }
                    items.push((item, mailbox));
                }
                // Parents non abonnés d'un abonnement : `\Noselect` en LSUB (RFC 3501 §6.3.9),
                // CHILDINFO avec RECURSIVEMATCH (RFC 5258 §3.5)
                if lsub || recursive {
                    let mut end = 0;
                    while let Some(offset) = path[end..].find('/') {
                        end += offset;
                        let parent = &path[..end];
                        end += 1;
                        if pattern_match(parent)
                            && !subscribed.contains(parent)
                            && seen.insert(parent.to_string())
                        {
                            let mut item = ListItem::new(parent.to_string());
                            if lsub {
                                item.attributes.push(Attribute::NoSelect);
                            } else {
                                item.child_info_subscribed = true;
                            }
                            items.push((item, find(&boxes, parent)));
                        }
                    }
                }
            }
        } else {
            let special_only = selection.contains(&SelectionOption::SpecialUse);
            for mailbox in &boxes {
                let name = shown_name(mailbox);
                if !pattern_match(&name) {
                    continue;
                }
                if special_only && role_attribute(mailbox.role.as_deref()).is_none() {
                    continue;
                }
                let mut item = ListItem::new(name);
                if returns.contains(&ReturnOption::Subscribed)
                    && subscribed.contains(mailbox.path.as_str())
                {
                    item.attributes.push(Attribute::Subscribed);
                }
                items.push((item, Some(mailbox)));
            }
        }
        if !lsub {
            for (item, mailbox) in &mut items {
                let Some(mailbox) = mailbox else {
                    continue;
                };
                item.attributes
                    .push(if has_children(&boxes, &mailbox.path) {
                        Attribute::HasChildren
                    } else {
                        Attribute::HasNoChildren
                    });
                if let Some(role) = role_attribute(mailbox.role.as_deref()) {
                    item.attributes.push(role);
                }
            }
        }
        // INBOX d'abord, puis par nom
        items.sort_by(|(a, _), (b, _)| {
            (a.mailbox_name != "INBOX", &a.mailbox_name)
                .cmp(&(b.mailbox_name != "INBOX", &b.mailbox_name))
        });
        let mut status_items = Vec::new();
        let mut list_items = Vec::with_capacity(items.len());
        for (item, mailbox) in items {
            if let (Some(status), Some(mailbox)) = (&status, mailbox) {
                status_items.push(status_item(mailbox, &item.mailbox_name, status));
            }
            list_items.push(item);
        }
        ListResponse {
            is_utf8,
            is_lsub: lsub,
            list_items,
            status_items,
        }
        .serialize_into(&mut self.io.out);
        self.finish(tag, StatusResponse::completed(command));
        Flow::Continue
    }

    /// `STATUS` (§7.1) : compteurs tenus, lus tels quels.
    pub(super) async fn status(&mut self, tag: &str, arguments: StatusArguments) -> Flow {
        if arguments.items.contains(&Status::DeletedStorage) {
            self.finish(tag, StatusResponse::bad("Unsupported status item."));
            return Flow::Continue;
        }
        // `STATUS … (HIGHESTMODSEQ)` active CONDSTORE (RFC 7162 §3.1)
        if arguments.items.contains(&Status::HighestModSeq) {
            self.enable_condstore();
        }
        let name = normalize(&arguments.mailbox_name);
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let mailbox = match self
            .find_mailbox(tag, &store, &name, ErrorContext::Mailbox)
            .await
        {
            Ok(mailbox) => mailbox,
            Err(flow) => return flow,
        };
        status_item(&mailbox, &shown_name(&mailbox), &arguments.items)
            .serialize(&mut self.io.out, self.ctx.is_utf8());
        self.finish(tag, StatusResponse::completed(Command::Status));
        Flow::Continue
    }

    /// Nom refusé avant tout appel : `NO [CANNOT]`.
    fn refuse_name(&mut self, tag: &str) -> Flow {
        self.finish(
            tag,
            StatusResponse::no("Invalid mailbox name.").with_code(ResponseCode::Cannot),
        );
        Flow::Continue
    }

    /// `CREATE` (parents créés, CREATE-SPECIAL-USE).
    pub(super) async fn create(&mut self, tag: &str, arguments: CreateArguments) -> Flow {
        let name = normalize(&arguments.mailbox_name);
        if !acceptable(&name) {
            return self.refuse_name(tag);
        }
        let role = match arguments.special_use.as_slice() {
            [] => None,
            [attribute] => match attribute {
                Attribute::Archive => Some("archive"),
                Attribute::Drafts => Some("drafts"),
                Attribute::Junk => Some("junk"),
                Attribute::Sent => Some("sent"),
                Attribute::Trash => Some("trash"),
                _ => None,
            }
            .map(str::to_string)
            .or_else(|| Some(String::new())),
            _ => Some(String::new()),
        };
        if role.as_deref() == Some("") {
            self.finish(
                tag,
                StatusResponse::no("Unsupported special-use attribute.")
                    .with_code(ResponseCode::UseAttr),
            );
            return Flow::Continue;
        }
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let (metrics, attempts) = (
            self.shared.metrics.clone(),
            self.shared.config.write_attempts,
        );
        let params = MailboxCreateParams {
            path: Some(name),
            role,
            ..MailboxCreateParams::default()
        };
        match retry_writes(&metrics, attempts, || store.mailbox_create(params.clone())).await {
            Ok(_) => self.finish(tag, StatusResponse::completed(Command::Create)),
            Err(error) => self.finish_error(tag, &MailError::from(error), ErrorContext::Name),
        }
        Flow::Continue
    }

    /// `DELETE` : boîte de réception refusée, parent refusé (`HASCHILDREN`), dossier vidé par lots
    /// de 500 puis supprimé (non atomique : la commande suivante finit un vidage interrompu).
    pub(super) async fn delete(&mut self, tag: &str, arguments: DeleteArguments) -> Flow {
        let name = normalize(&arguments.mailbox_name);
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let boxes = match self.mailboxes(tag, &store).await {
            Ok(boxes) => boxes,
            Err(flow) => return flow,
        };
        let Some(mailbox) = find(&boxes, &name) else {
            self.finish(
                tag,
                StatusResponse::no("Mailbox does not exist.").with_code(ResponseCode::NonExistent),
            );
            return Flow::Continue;
        };
        if mailbox.role.as_deref() == Some("inbox") {
            self.finish(
                tag,
                StatusResponse::no("INBOX cannot be deleted.").with_code(ResponseCode::Cannot),
            );
            return Flow::Continue;
        }
        if has_children(&boxes, &mailbox.path) {
            self.finish(
                tag,
                StatusResponse::no("Mailbox has children.").with_code(ResponseCode::HasChildren),
            );
            return Flow::Continue;
        }
        let id = mailbox.id.to_sql();
        let (metrics, attempts) = (
            self.shared.metrics.clone(),
            self.shared.config.write_attempts,
        );
        loop {
            let params = ExpungeParams {
                mailbox: id.clone(),
                all: Some(true),
                ..ExpungeParams::default()
            };
            match retry_writes(&metrics, attempts, || store.message_expunge(params.clone())).await {
                Ok(result) => {
                    self.shared.metrics.expunged(result.expunged.len() as u64);
                    if !result.more {
                        break;
                    }
                }
                Err(error) => {
                    self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox);
                    return Flow::Continue;
                }
            }
        }
        let params = MailboxDeleteParams {
            mailbox: id.clone(),
            remove_messages: false,
        };
        match retry_writes(&metrics, attempts, || store.mailbox_delete(params.clone())).await {
            Ok(_) => {
                if self.selected.as_ref().is_some_and(|view| view.id == id) {
                    self.deselect();
                }
                self.finish(tag, StatusResponse::completed(Command::Delete));
            }
            Err(error) => self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox),
        }
        Flow::Continue
    }

    /// `RENAME` (parents créés, sous-dossiers et abonnements déplacés ; `RENAME INBOX` refusé,
    /// X4).
    pub(super) async fn rename(&mut self, tag: &str, arguments: RenameArguments) -> Flow {
        let from = normalize(&arguments.mailbox_name);
        let to = normalize(&arguments.new_mailbox_name);
        if !acceptable(&to) {
            return self.refuse_name(tag);
        }
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let mailbox = match self
            .find_mailbox(tag, &store, &from, ErrorContext::Mailbox)
            .await
        {
            Ok(mailbox) => mailbox,
            Err(flow) => return flow,
        };
        if mailbox.role.as_deref() == Some("inbox") {
            self.finish(
                tag,
                StatusResponse::no("Renaming INBOX is not supported.")
                    .with_code(ResponseCode::Cannot),
            );
            return Flow::Continue;
        }
        let (metrics, attempts) = (
            self.shared.metrics.clone(),
            self.shared.config.write_attempts,
        );
        let params = MailboxUpdateParams {
            mailbox: mailbox.id.to_sql(),
            path: Some(to),
            ..MailboxUpdateParams::default()
        };
        match retry_writes(&metrics, attempts, || store.mailbox_update(params.clone())).await {
            Ok(_) => self.finish(tag, StatusResponse::completed(Command::Rename)),
            Err(error) => self.finish_error(tag, &MailError::from(error), ErrorContext::Name),
        }
        Flow::Continue
    }

    /// `SUBSCRIBE` / `UNSUBSCRIBE` (abonnement d'un nom, existant ou non, I10).
    pub(super) async fn subscribe(
        &mut self,
        tag: &str,
        arguments: SubscribeArguments,
        subscribed: bool,
    ) -> Flow {
        let path = normalize(&arguments.mailbox_name);
        if !acceptable(&path) {
            return self.refuse_name(tag);
        }
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let (metrics, attempts) = (
            self.shared.metrics.clone(),
            self.shared.config.write_attempts,
        );
        let params = SubscriptionSetParams {
            path,
            subscribed,
            account: None,
        };
        let command = if subscribed {
            Command::Subscribe
        } else {
            Command::Unsubscribe
        };
        match retry_writes(&metrics, attempts, || {
            store.subscription_set(params.clone())
        })
        .await
        {
            Ok(_) => self.finish(tag, StatusResponse::completed(command)),
            Err(error) => self.finish_error(tag, &MailError::from(error), ErrorContext::Name),
        }
        Flow::Continue
    }

    /// `GETQUOTA ""` et `GETQUOTAROOT <dossier>` (RFC 9208 ; une racine par compte, `STORAGE`
    /// seule, I18).
    pub(super) async fn quota(&mut self, tag: &str, arguments: QuotaArguments, root: bool) -> Flow {
        let command = if root {
            Command::GetQuotaRoot
        } else {
            Command::GetQuota
        };
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let quota_root = if root {
            let name = normalize(&arguments.name);
            match self
                .find_mailbox(tag, &store, &name, ErrorContext::Mailbox)
                .await
            {
                Ok(mailbox) => Some((shown_name(&mailbox), vec![String::new()])),
                Err(flow) => return flow,
            }
        } else {
            if !arguments.name.is_empty() {
                self.finish(
                    tag,
                    StatusResponse::no("No such quota root.").with_code(ResponseCode::NonExistent),
                );
                return Flow::Continue;
            }
            None
        };
        let quota = match store.quota_get(AccountGetParams { account: None }).await {
            Ok(quota) => quota,
            Err(error) => {
                self.finish_error(tag, &MailError::from(error), ErrorContext::Mailbox);
                return Flow::Continue;
            }
        };
        let quotas = quota
            .quota_bytes
            .map(|limit| QuotaItem {
                root: String::new(),
                used_bytes: u64::try_from(quota.used_bytes).unwrap_or(0),
                limit_bytes: u64::try_from(limit).unwrap_or(0),
            })
            .into_iter()
            .collect();
        QuotaResponse {
            quota_root,
            quotas,
            is_utf8: self.ctx.is_utf8(),
        }
        .serialize_into(&mut self.io.out);
        self.finish(tag, StatusResponse::completed(command));
        Flow::Continue
    }

    /// UID d'un dossier, par pages de la projection `uid`.
    pub(super) async fn load_uids(
        store: &MailStore,
        mailbox: &str,
    ) -> Result<RoaringBitmap, MailError> {
        let mut uids = RoaringBitmap::new();
        let mut next = Some(1);
        while let Some(uid_min) = next {
            let page = store
                .message_list_uids(MessageListParams {
                    mailbox: mailbox.to_string(),
                    uid_min: Some(uid_min),
                    limit: Some(UID_PAGE),
                    fields: Some("uid".to_string()),
                    ..MessageListParams::default()
                })
                .await?;
            uids.extend(page.items.iter().copied().filter_map(uid_of));
            next = page.next.and_then(|next| next.uid_min);
        }
        Ok(uids)
    }

    /// `SELECT` / `EXAMINE` (§8.1) : dossier, liste des UID dans un ensemble compressé
    /// (mémoire réservée), changements survenus pendant le chargement, réponses rev1 ou rev2.
    pub(super) async fn select(
        &mut self,
        tag: &str,
        arguments: SelectArguments,
        read_only: bool,
    ) -> Flow {
        let command = if read_only {
            Command::Examine
        } else {
            Command::Select
        };
        // RFC 7162 §3.2.5 : paramètre QRESYNC sans `ENABLE QRESYNC` refusé
        if arguments.qresync.is_some() && !self.qresync {
            self.finish(tag, StatusResponse::bad("QRESYNC must be enabled first."));
            return Flow::Continue;
        }
        let closed_previous = self.selected.is_some();
        self.deselect();
        if arguments.condstore {
            self.enable_condstore();
        }
        let name = normalize(&arguments.mailbox_name);
        let store = match self.user_store(tag).await {
            Ok(store) => store,
            Err(flow) => return flow,
        };
        let mailbox = match self
            .find_mailbox(tag, &store, &name, ErrorContext::Mailbox)
            .await
        {
            Ok(mailbox) => mailbox,
            Err(flow) => return flow,
        };
        if mailbox.total > i64::from(self.shared.config.max_selected_messages) {
            self.finish(
                tag,
                StatusResponse::no("Mailbox too large to select.").with_code(ResponseCode::Limit),
            );
            return Flow::Continue;
        }
        let id = mailbox.id.to_sql();
        let uids = match Self::load_uids(&store, &id).await {
            Ok(uids) => uids,
            Err(error) => {
                self.finish_error(tag, &error, ErrorContext::Mailbox);
                return Flow::Continue;
            }
        };
        let mut view = SelectedMailbox::new(
            id,
            mailbox_object_id(&mailbox),
            read_only,
            u32::try_from(mailbox.uid_validity).unwrap_or(0),
            uids,
            mailbox.highest_modseq,
        );
        // Changements survenus pendant le chargement : absorbés sans annonce
        match self.read_changes(&store, &mut view).await {
            Ok(false) => view.absorb(),
            Ok(true) => {
                self.finish(
                    tag,
                    StatusResponse::no("Mailbox does not exist.")
                        .with_code(ResponseCode::NonExistent),
                );
                return Flow::Continue;
            }
            Err(error) => {
                self.finish_error(tag, &error, ErrorContext::Mailbox);
                return Flow::Continue;
            }
        }
        if !self.reserve_view(view.memory_bytes()) {
            self.finish(
                tag,
                StatusResponse::no("Server memory exhausted, try again later.")
                    .with_code(ResponseCode::Limit),
            );
            return Flow::Continue;
        }
        view.set_keywords(
            &mailbox.keywords,
            !read_only && mailbox.keywords_full != Some(true),
        );
        let mut flags = vec![
            Flag::Seen,
            Flag::Answered,
            Flag::Flagged,
            Flag::Deleted,
            Flag::Draft,
        ];
        flags.extend(keyword_flags(&mailbox.keywords));
        let is_rev2 = self.ctx.version.is_rev2();
        let list_item = is_rev2.then(|| {
            let mut item = ListItem::new(shown_name(&mailbox));
            if let Some(role) = role_attribute(mailbox.role.as_deref()) {
                item.attributes.push(role);
            }
            item
        });
        let uid_next = u32::try_from(mailbox.uid_next)
            .unwrap_or(u32::MAX)
            .max(view.max_uid().saturating_add(1));
        SelectResponse {
            total_messages: view.exists(),
            permanent_flags: if read_only { Vec::new() } else { flags.clone() },
            flags,
            allow_new_keywords: !read_only && mailbox.keywords_full != Some(true),
            uid_validity: view.uid_validity,
            uid_next,
            highest_modseq: self
                .condstore
                .then(|| u64::try_from(view.modseq).unwrap_or(0)),
            condstore: self.condstore,
            mailbox_id: view.object_id.clone(),
            list_item,
            is_rev2,
            is_utf8: self.ctx.is_utf8(),
            // `OK [CLOSED]` : IMAP4rev2, ou QRESYNC (RFC 7162 §3.2.11)
            closed_previous: closed_previous && (is_rev2 || self.qresync),
        }
        .serialize_into(&mut self.io.out);
        let resync = arguments
            .qresync
            .filter(|qresync| qresync.uid_validity == view.uid_validity);
        self.enter_selected(view);
        // QRESYNC (RFC 7162 §3.2.5) : effacements et changements depuis le numéro du logiciel
        if let Some(qresync) = resync {
            if let Err(error) = self.qresync_select(tag, &store, &qresync, uid_next).await {
                self.deselect();
                return match error {
                    Ok(error) => {
                        self.finish_error(tag, &error, ErrorContext::Mailbox);
                        Flow::Continue
                    }
                    Err(flow) => flow,
                };
            }
        }
        let code = if read_only {
            ResponseCode::ReadOnly
        } else {
            ResponseCode::ReadWrite
        };
        self.finish(
            tag,
            StatusResponse::ok(command.completed_message()).with_code(code),
        );
        Flow::Continue
    }

    /// Changements du dossier depuis la référence de la vue ; vrai si le dossier a disparu.
    /// Effacements purgés (`MAIL_CHANGES_TOO_OLD`) : relecture complète des UID. Les
    /// notifications prises restent dues (`view_behind`) tant que la lecture n'a pas réussi.
    pub(super) async fn read_changes(
        &mut self,
        store: &MailStore,
        view: &mut SelectedMailbox,
    ) -> Result<bool, MailError> {
        // Notifications reçues jusqu'ici couvertes par cette lecture (une notification arrivée
        // pendant la lecture réveillera la session de nouveau)
        if let Some(user) = self.user.as_mut() {
            user.changes.mark_seen();
        }
        self.view_behind = true;
        let result = Self::read_change_pages(store, view).await;
        if result.is_ok() {
            self.view_behind = false;
        }
        result
    }

    async fn read_change_pages(
        store: &MailStore,
        view: &mut SelectedMailbox,
    ) -> Result<bool, MailError> {
        loop {
            let params = MessageChangesParams {
                mailbox: Some(view.id.clone()),
                since: view.modseq,
                limit: Some(CHANGES_PAGE),
                ..MessageChangesParams::default()
            };
            match store.message_changes(params).await.map_err(MailError::from) {
                Ok(changes) => {
                    view.apply(&changes);
                    if !changes.more {
                        view.settle();
                        return Ok(false);
                    }
                }
                Err(error) if error.code() == "MAIL_MAILBOX_NOT_FOUND" => return Ok(true),
                Err(error) if error.code() == "MAIL_CHANGES_TOO_OLD" => {
                    let mailbox = match store
                        .mailbox_get(MailboxRefParams {
                            mailbox: view.id.clone(),
                        })
                        .await
                        .map_err(MailError::from)
                    {
                        Ok(mailbox) => mailbox,
                        Err(error) if error.code() == "MAIL_MAILBOX_NOT_FOUND" => return Ok(true),
                        Err(error) => return Err(error),
                    };
                    let uids = Self::load_uids(store, &view.id).await?;
                    view.replace(uids, mailbox.highest_modseq);
                    view.settle();
                    return Ok(false);
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Relecture des changements du dossier sélectionné (`NOOP`, `CHECK`) ; erreur : réponse
    /// étiquetée écrite ; dossier supprimé par une autre session : `* BYE`.
    pub(super) async fn refresh(&mut self, tag: &str) -> Result<(), Flow> {
        let store = self.user_store(tag).await?;
        let Some(mut view) = self.selected.take() else {
            return Ok(());
        };
        let result = self.read_changes(&store, &mut view).await;
        self.selected = Some(view);
        match result {
            Ok(false) => {
                self.keep_view_memory();
                Ok(())
            }
            Ok(true) => {
                self.io
                    .push(&StatusResponse::bye("Selected mailbox was deleted."));
                Err(Flow::Close)
            }
            Err(error) => {
                self.finish_error(tag, &error, ErrorContext::Mailbox);
                Err(Flow::Continue)
            }
        }
    }

    /// Relecture après une écriture de la session : une panne est journalisée, la vue sera
    /// rattrapée à la relecture suivante (la commande, faite, reste réussie). Faux : la lecture
    /// a échoué.
    pub(super) async fn refresh_quietly(&mut self, store: &MailStore) -> bool {
        let Some(mut view) = self.selected.take() else {
            return true;
        };
        let result = self.read_changes(store, &mut view).await;
        self.selected = Some(view);
        match result {
            Ok(_) => {
                self.keep_view_memory();
                true
            }
            Err(error) => {
                tracing::warn!(code = %error.code(), "relecture du dossier sélectionné en échec");
                false
            }
        }
    }

    /// Réservation de la vue ajustée à sa taille (un dépassement est toléré : la vue existe
    /// déjà ; il est rattrapé quand de la mémoire se libère).
    pub(super) fn keep_view_memory(&mut self) {
        if let Some(bytes) = self.selected.as_ref().map(SelectedMailbox::memory_bytes) {
            let _ = self.reserve_view(bytes);
        }
    }

    /// Réponses non sollicitées dues (effacements si `allow_expunge` ; `MODSEQ` en
    /// `CONDSTORE`, `VANISHED` en `QRESYNC`).
    pub(super) fn write_updates(&mut self, allow_expunge: bool) {
        let mode = UpdateMode {
            allow_expunge,
            condstore: self.condstore,
            qresync: self.qresync,
        };
        if let Some(view) = self.selected.as_mut() {
            view.write_updates(&mut self.io.out, mode);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_patterns_follow_rfc_9051() {
        assert!(matches("*", "a/b/c"));
        assert!(matches("%", "Archives"));
        assert!(!matches("%", "a/b"));
        assert!(matches("a/%", "a/b"));
        assert!(!matches("a/%", "a/b/c"));
        assert!(matches("a/*", "a/b/c"));
        assert!(matches("*b*", "a/b/c"));
        assert!(!matches("x*", "a"));
        assert!(matches("", ""));
        assert_eq!(full_pattern("", "inbox/%"), "INBOX/%");
        assert_eq!(full_pattern("Projets/", "%"), "Projets/%");
        assert_eq!(full_pattern("", "Inboxes"), "Inboxes");
    }

    #[test]
    fn names_are_normalized_and_controls_refused() {
        // « é » décomposé (e + accent combinant) → forme composée
        assert_eq!(normalize("Re\u{0301}sume\u{0301}"), "Résumé");
        assert!(!acceptable("a\u{7}b"));
        assert!(acceptable("Été/2026"));
    }
}
