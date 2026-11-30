/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/status.rs`,
// commit 3adead9) ; éléments sans doublon, argument de trop refusé, liste partagée avec
// `LIST … RETURN (STATUS (…))`.

//! `STATUS mailbox (item…)`.

use std::iter::Peekable;
use std::vec::IntoIter;

use super::{end, mailbox_name, push_unique, ParseContext, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::status::{Arguments, Status};

/// Lit `STATUS`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    let mut tokens = tokens.into_iter().peekable();
    let name = mailbox_name(tokens.next(), ctx)?;
    let items = parse_items(&mut tokens)?;
    if items.is_empty() {
        return Err(syntax("At least one status item is required."));
    }
    end(tokens)?;
    Ok(Arguments {
        mailbox_name: name,
        items,
    })
}

/// `"(" status-att *(SP status-att) ")"`, parenthèse ouvrante comprise.
pub(crate) fn parse_items(tokens: &mut Peekable<IntoIter<Token>>) -> Result<Vec<Status>> {
    if !tokens
        .next()
        .is_some_and(|token| token.is_parenthesis_open())
    {
        return Err(syntax("Expected '(' before status items."));
    }
    let mut items = Vec::new();
    loop {
        match tokens.next() {
            Some(Token::ParenthesisClose) => return Ok(items),
            Some(Token::Atom(value)) => match Status::parse(&value) {
                Some(status) => push_unique(&mut items, status),
                None => return Err(syntax("Invalid status item.")),
            },
            _ => return Err(syntax("Invalid status item.")),
        }
    }
}
