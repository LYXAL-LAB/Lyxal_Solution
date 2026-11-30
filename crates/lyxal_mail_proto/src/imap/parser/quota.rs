/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/quota.rs`,
// commit 3adead9).

//! `GETQUOTA root`, `GETQUOTAROOT mailbox`.

use super::{end, mailbox_name, string, ParseContext, Result};
use crate::imap::receiver::Token;
use crate::imap::response::quota::Arguments;

/// Lit `GETQUOTAROOT`.
pub fn parse_get_quota_root(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let name = mailbox_name(tokens.next(), ctx)?;
    end(tokens)?;
    Ok(Arguments { name })
}

/// Lit `GETQUOTA`.
pub fn parse_get_quota(tokens: Vec<Token>) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let name = string(tokens.next())?;
    end(tokens)?;
    Ok(Arguments { name })
}
