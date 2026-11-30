/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/append.rs`,
// commit 3adead9). Changements : un seul message (`MULTIAPPEND` écarté, décision I3) ; message
// exigé sous forme de littéral (Stalwart prenait tout argument) ; date lue par `date` ; forme
// `UTF8 (…)` notée ; erreurs à texte fixe.

//! `APPEND mailbox [(flags)] [date-time] (literal | UTF8 (literal8))`.

use super::{end, mailbox_name, push_unique, ParseContext, Result};
use crate::imap::date::parse_date_time;
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::append::Arguments;
use crate::imap::Flag;

/// Lit `APPEND`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    let mut tokens = tokens.into_iter().peekable();
    let name = mailbox_name(tokens.next(), ctx)?;
    let mut flags = Vec::new();
    if tokens.next_if(Token::is_parenthesis_open).is_some() {
        loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(Token::Atom(value)) => push_unique(&mut flags, Flag::parse_imap(&value)?),
                _ => return Err(syntax("Invalid flag list.")),
            }
        }
    }
    let received_at = match tokens.peek() {
        Some(Token::Quoted(value)) => {
            let date = parse_date_time(value)?;
            tokens.next();
            Some(date)
        }
        _ => None,
    };
    let (message, utf8) = match tokens.next() {
        Some(Token::Literal(message)) => (message, false),
        Some(token) if token.is_atom(b"UTF8") => {
            if !tokens
                .next()
                .is_some_and(|token| token.is_parenthesis_open())
            {
                return Err(syntax("Expected '(' after UTF8."));
            }
            let Some(Token::Literal(message)) = tokens.next() else {
                return Err(syntax("Expected a literal after UTF8."));
            };
            if !tokens
                .next()
                .is_some_and(|token| token.is_parenthesis_close())
            {
                return Err(syntax("Expected ')' after UTF8 literal."));
            }
            (message, true)
        }
        _ => return Err(syntax("Expected a message literal.")),
    };
    end(tokens).map_err(|_| syntax("Only one message per APPEND."))?;
    Ok(Arguments {
        mailbox_name: name,
        flags,
        received_at,
        message,
        utf8,
    })
}
