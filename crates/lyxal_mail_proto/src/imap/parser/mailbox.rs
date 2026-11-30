/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/delete.rs` et
// `src/parser/subscribe.rs`, commit 3adead9), réunis : même forme (un nom de dossier).

//! `DELETE mailbox`, `SUBSCRIBE mailbox`, `UNSUBSCRIBE mailbox`.

use super::{end, mailbox_name, ParseContext, Result};
use crate::imap::receiver::Token;
use crate::imap::response::{delete, subscribe};

/// Lit `DELETE`.
pub fn parse_delete(tokens: Vec<Token>, ctx: ParseContext) -> Result<delete::Arguments> {
    let mut tokens = tokens.into_iter();
    let mailbox_name = mailbox_name(tokens.next(), ctx)?;
    end(tokens)?;
    Ok(delete::Arguments { mailbox_name })
}

/// Lit `SUBSCRIBE` ou `UNSUBSCRIBE`.
pub fn parse_subscribe(tokens: Vec<Token>, ctx: ParseContext) -> Result<subscribe::Arguments> {
    let mut tokens = tokens.into_iter();
    let mailbox_name = mailbox_name(tokens.next(), ctx)?;
    end(tokens)?;
    Ok(subscribe::Arguments { mailbox_name })
}
