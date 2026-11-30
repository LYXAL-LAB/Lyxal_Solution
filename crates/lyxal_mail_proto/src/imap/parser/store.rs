/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/store.rs`,
// commit 3adead9) ; `hashify` remplacé par une table ; argument de trop refusé ; erreurs à
// texte fixe.

//! `STORE sequence-set [(UNCHANGEDSINCE n)] [+|-]FLAGS[.SILENT] (flags | flag…)`.

use super::{end, mod_sequence, push_unique, sequence_set, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::store::{Arguments, Operation};
use crate::imap::Flag;

/// Lit `STORE` et `UID STORE`.
pub fn parse(tokens: Vec<Token>, is_uid: bool) -> Result<Arguments> {
    let mut tokens = tokens.into_iter().peekable();
    let sequence_set = sequence_set(tokens.next())?;
    let mut unchanged_since = None;
    if tokens.next_if(Token::is_parenthesis_open).is_some() {
        loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(token) if token.is_atom(b"UNCHANGEDSINCE") => {
                    unchanged_since = Some(mod_sequence(tokens.next(), true)?);
                }
                _ => return Err(syntax("Unsupported STORE modifier.")),
            }
        }
    }
    let Some(Token::Atom(item)) = tokens.next() else {
        return Err(syntax("Missing message data item name."));
    };
    let (is_silent, operation) = [
        (&b"FLAGS"[..], (false, Operation::Set)),
        (b"FLAGS.SILENT", (true, Operation::Set)),
        (b"+FLAGS", (false, Operation::Add)),
        (b"+FLAGS.SILENT", (true, Operation::Add)),
        (b"-FLAGS", (false, Operation::Clear)),
        (b"-FLAGS.SILENT", (true, Operation::Clear)),
    ]
    .into_iter()
    .find_map(|(name, value)| item.eq_ignore_ascii_case(name).then_some(value))
    .ok_or(syntax("Unsupported message data item name."))?;
    let mut flags = Vec::new();
    match tokens.next() {
        Some(Token::ParenthesisOpen) => loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(Token::Atom(flag)) => push_unique(&mut flags, Flag::parse_imap(&flag)?),
                _ => return Err(syntax("Invalid flag list.")),
            }
        },
        Some(Token::Atom(flag)) => {
            push_unique(&mut flags, Flag::parse_imap(&flag)?);
            while let Some(Token::Atom(flag)) =
                tokens.next_if(|token| matches!(token, Token::Atom(_)))
            {
                push_unique(&mut flags, Flag::parse_imap(&flag)?);
            }
        }
        _ => return Err(syntax("Missing flags.")),
    }
    end(tokens)?;
    Ok(Arguments {
        sequence_set,
        operation,
        is_silent,
        flags,
        unchanged_since,
        is_uid,
    })
}
