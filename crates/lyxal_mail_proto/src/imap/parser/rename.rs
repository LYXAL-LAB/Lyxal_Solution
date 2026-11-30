/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/rename.rs`,
// commit 3adead9).

//! `RENAME existing-mailbox new-mailbox`.

use super::{end, mailbox_name, ParseContext, Result};
use crate::imap::receiver::Token;
use crate::imap::response::rename::Arguments;

/// Lit `RENAME`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let current = mailbox_name(tokens.next(), ctx)?;
    let new_mailbox_name = super::new_mailbox_name(tokens.next(), ctx)?;
    end(tokens)?;
    Ok(Arguments {
        mailbox_name: current,
        new_mailbox_name,
    })
}
