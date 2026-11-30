/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/enable.rs`,
// commit 3adead9) ; extensions activables du lot 8, sans doublon.

//! `ENABLE capability…`.

use super::{push_unique, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::enable::{Arguments, Enableable};

/// Lit `ENABLE` ; les extensions inconnues sont ignorées (RFC 5161 §3.1).
pub fn parse(tokens: Vec<Token>) -> Result<Arguments> {
    if tokens.is_empty() {
        return Err(syntax("Missing arguments."));
    }
    let mut capabilities = Vec::with_capacity(tokens.len().min(4));
    for token in tokens {
        match token {
            Token::Atom(name) => {
                if let Some(capability) = Enableable::parse(&name) {
                    push_unique(&mut capabilities, capability);
                }
            }
            _ => return Err(syntax("Invalid capability name.")),
        }
    }
    Ok(Arguments { capabilities })
}
