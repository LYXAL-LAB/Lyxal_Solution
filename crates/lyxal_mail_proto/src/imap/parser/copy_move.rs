/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/copy_move.rs`,
// commit 3adead9) ; argument de trop refusé.

//! `COPY` / `MOVE sequence-set mailbox`.

use super::{end, mailbox_name, sequence_set, ParseContext, Result};
use crate::imap::receiver::Token;
use crate::imap::response::copy_move::Arguments;

/// Lit `COPY`, `MOVE` et leur forme `UID`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext, is_uid: bool) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let sequence_set = sequence_set(tokens.next())?;
    let name = mailbox_name(tokens.next(), ctx)?;
    end(tokens)?;
    Ok(Arguments {
        sequence_set,
        mailbox_name: name,
        is_uid,
    })
}
