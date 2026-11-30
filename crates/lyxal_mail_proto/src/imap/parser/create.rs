/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/create.rs`,
// commit 3adead9) ; liste `USE` complète (Stalwart n'en lit qu'un) ; attributs d'usage du
// lot 8 (`\Important`, `\Memos`, `\Scheduled`, `\Snoozed` de Stalwart retirés) ; `\All` et
// `\Flagged` refusés (dossiers virtuels écartés, plan §1).

//! `CREATE mailbox [(USE (attr…))]`.

use super::{end, new_mailbox_name, push_unique, ParseContext, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::create::Arguments;
use crate::imap::response::list::Attribute;

/// Lit `CREATE`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let name = new_mailbox_name(tokens.next(), ctx)?;
    let mut special_use = Vec::new();
    if let Some(token) = tokens.next() {
        if !token.is_parenthesis_open() {
            return Err(syntax("Expected '(' after mailbox name."));
        }
        if !tokens.next().is_some_and(|token| token.is_atom(b"USE")) {
            return Err(syntax("Expected 'USE'."));
        }
        if !tokens
            .next()
            .is_some_and(|token| token.is_parenthesis_open())
        {
            return Err(syntax("Expected '(' after 'USE'."));
        }
        loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(Token::Atom(value)) => match Attribute::parse_special_use(&value) {
                    Some(attribute) => push_unique(&mut special_use, attribute),
                    None => return Err(syntax("Unsupported special-use attribute.")),
                },
                _ => return Err(syntax("Invalid special-use attribute.")),
            }
        }
        if special_use.is_empty() {
            return Err(syntax("Empty special-use list."));
        }
        if !tokens
            .next()
            .is_some_and(|token| token.is_parenthesis_close())
        {
            return Err(syntax("Expected ')' after 'USE' list."));
        }
    }
    end(tokens)?;
    Ok(Arguments {
        mailbox_name: name,
        special_use,
    })
}
