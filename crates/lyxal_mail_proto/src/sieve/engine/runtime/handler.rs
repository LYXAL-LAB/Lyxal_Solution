/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/handler.rs`, commit 3adead9, option AGPL de la double licence). Changements :
// script inclus remis comme `Arc` gardé par l'arène (aucun `unsafe`) ; identifiant vu qualifié
// (`duplicate` ou `vacation`) ; listes extérieures, fonctions, notifications, changement
// d'enveloppe et paramètres DSN non portés ; commande d'essai sous la fonctionnalité
// `sieve-testsuite`.

#[cfg(feature = "sieve-testsuite")]
use crate::sieve::engine::runtime::Variable;
use crate::sieve::engine::{Context, Sieve};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Reply<T> {
    Ready(T),
    Pending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    Finished,
    Pending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Mailbox<'a> {
    Name(&'a str),
    Id(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum MessageSource {
    Redirect,
    Vacation,
}

/// Nature d'un identifiant vu : test `duplicate` (RFC 7352) ou réponse d'absence (RFC 5230).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SeenKind {
    Duplicate,
    Vacation,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Action<'a> {
    Keep {
        flags: &'a [&'a str],
        message_id: usize,
        /// Garde demandée par le script (`keep`), et non la garde implicite.
        explicit: bool,
    },
    Discard,
    Reject {
        extended: bool,
        reason: &'a str,
    },
    FileInto {
        folder: &'a str,
        flags: &'a [&'a str],
        mailbox_id: Option<&'a str>,
        special_use: Option<&'a str>,
        create: bool,
        message_id: usize,
    },
    SendMessage {
        source: MessageSource,
        recipient: &'a str,
        message_id: usize,
    },
    CreatedMessage {
        message_id: usize,
        message: Vec<u8>,
    },
}

#[derive(Debug, Clone)]
pub(crate) enum Input {
    Bool(bool),
    Script(Option<Arc<Sieve<'static>>>),
}

impl From<bool> for Input {
    fn from(value: bool) -> Self {
        Input::Bool(value)
    }
}

#[allow(unused_variables)]
pub(crate) trait Handler<'x> {
    fn include_script(&mut self, ctx: &Context<'x>, name: &str) -> Reply<Option<&'x Sieve<'x>>> {
        Reply::Ready(None)
    }

    fn mailbox_exists(
        &mut self,
        ctx: &Context<'x>,
        mailboxes: &[Mailbox<'_>],
        special_use: &[&str],
    ) -> Reply<bool> {
        Reply::Ready(false)
    }

    fn duplicate_id(
        &mut self,
        ctx: &Context<'x>,
        kind: SeenKind,
        id: &str,
        expiry: u64,
        last: bool,
    ) -> Reply<bool> {
        Reply::Ready(false)
    }

    fn action(&mut self, ctx: &Context<'x>, action: Action<'x>) -> Reply<()> {
        Reply::Ready(())
    }

    #[cfg(feature = "sieve-testsuite")]
    fn test_command(&mut self, ctx: &Context<'x>, arguments: &[Variable<'x>]) -> Reply<bool> {
        Reply::Ready(false)
    }
}
