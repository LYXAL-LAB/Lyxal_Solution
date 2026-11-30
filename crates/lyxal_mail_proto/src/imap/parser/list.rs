/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/list.rs` et
// `src/parser/lsub.rs`, commit 3adead9). Changements : options `METADATA` et `OBJECTID`
// retirées ; nom de référence décodé comme un nom de dossier (UTF-7 modifié en rev1) ; motifs
// d'une liste décodés comme le motif seul ; argument de trop refusé.

//! `LIST [(selection)] reference (pattern | (patterns)) [RETURN (options)]` et
//! `LSUB reference pattern`.

use std::mem::discriminant;

use super::status::parse_items;
use super::{end, ParseContext, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::list::{Arguments, ReturnOption, SelectionOption};
use crate::imap::utf7;

/// Nom de référence ou motif : UTF-8 ou UTF-7 modifié selon la session.
fn pattern(token: Option<Token>, ctx: ParseContext) -> Result<String> {
    let raw = token
        .and_then(Token::into_argument)
        .ok_or(syntax("Missing mailbox pattern."))?;
    if ctx.is_utf8() {
        utf7::decode_utf8(&raw)
    } else {
        utf7::decode_lenient(&raw)
    }
}

/// Lit `LIST`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    if tokens.len() < 2 {
        return Err(syntax("Missing arguments."));
    }
    if tokens.len() == 2 {
        let mut tokens = tokens.into_iter();
        let reference_name = pattern(tokens.next(), ctx)?;
        let mailbox_name = pattern(tokens.next(), ctx)?;
        return Ok(Arguments::Basic {
            reference_name,
            mailbox_name,
        });
    }
    let mut tokens = tokens.into_iter().peekable();
    let mut selection_options = Vec::new();
    if tokens.next_if(Token::is_parenthesis_open).is_some() {
        loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(Token::Atom(value)) => {
                    let option = SelectionOption::parse(&value)
                        .ok_or(syntax("Unsupported selection option."))?;
                    super::push_unique(&mut selection_options, option);
                }
                _ => return Err(syntax("Invalid selection option.")),
            }
        }
        // `RECURSIVEMATCH` exige une option de base (RFC 5258 §3.1 ; cas de Mox,
        // `list_test.go`) : `REMOTE` n'en est pas une.
        if selection_options.contains(&SelectionOption::RecursiveMatch)
            && !selection_options.iter().any(|option| {
                matches!(
                    option,
                    SelectionOption::Subscribed | SelectionOption::SpecialUse
                )
            })
        {
            return Err(syntax("RECURSIVEMATCH requires a base selection option."));
        }
    }
    let reference_name = pattern(tokens.next(), ctx)?;
    let mut mailbox_name = Vec::new();
    if tokens.next_if(Token::is_parenthesis_open).is_some() {
        loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(token) => mailbox_name.push(pattern(Some(token), ctx)?),
                None => return Err(syntax("Missing ')' after patterns.")),
            }
        }
        if mailbox_name.is_empty() {
            return Err(syntax("Missing mailbox pattern."));
        }
    } else {
        mailbox_name.push(pattern(tokens.next(), ctx)?);
    }
    let mut return_options: Vec<ReturnOption> = Vec::new();
    if let Some(token) = tokens.next() {
        if !token.is_atom(b"RETURN") {
            return Err(syntax("Expected RETURN."));
        }
        if !tokens
            .next()
            .is_some_and(|token| token.is_parenthesis_open())
        {
            return Err(syntax("Expected '(' after RETURN."));
        }
        loop {
            let option = match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(token) if token.is_atom(b"SUBSCRIBED") => ReturnOption::Subscribed,
                Some(token) if token.is_atom(b"CHILDREN") => ReturnOption::Children,
                Some(token) if token.is_atom(b"SPECIAL-USE") => ReturnOption::SpecialUse,
                Some(token) if token.is_atom(b"STATUS") => {
                    ReturnOption::Status(parse_items(&mut tokens)?)
                }
                _ => return Err(syntax("Unsupported return option.")),
            };
            return_options.retain(|existing| discriminant(existing) != discriminant(&option));
            return_options.push(option);
        }
    }
    end(tokens)?;
    Ok(Arguments::Extended {
        reference_name,
        mailbox_name,
        selection_options,
        return_options,
    })
}

/// Lit `LSUB`, rendu comme `LIST (SUBSCRIBED) reference pattern`.
pub fn parse_lsub(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let reference_name = pattern(tokens.next(), ctx)?;
    let mailbox_name = pattern(tokens.next(), ctx)?;
    end(tokens)?;
    Ok(Arguments::Extended {
        reference_name,
        mailbox_name: vec![mailbox_name],
        selection_options: vec![SelectionOption::Subscribed],
        return_options: Vec::new(),
    })
}

impl SelectionOption {
    /// Option nommée, sans égard à la casse.
    pub fn parse(value: &[u8]) -> Option<Self> {
        [
            (&b"SUBSCRIBED"[..], SelectionOption::Subscribed),
            (b"REMOTE", SelectionOption::Remote),
            (b"RECURSIVEMATCH", SelectionOption::RecursiveMatch),
            (b"SPECIAL-USE", SelectionOption::SpecialUse),
        ]
        .into_iter()
        .find_map(|(name, option)| value.eq_ignore_ascii_case(name).then_some(option))
    }
}
