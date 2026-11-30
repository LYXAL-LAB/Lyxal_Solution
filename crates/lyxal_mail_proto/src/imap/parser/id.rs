/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/id.rs`, commit
// 3adead9) ; nom du logiciel gardé, borné et nettoyé (plan §5.1) ; forme mal construite
// refusée au lieu d'être ignorée.

//! `ID (field value …)` ou `ID NIL`.

use super::{end, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::id::{Arguments, MAX_CLIENT_NAME_CHARS};

/// Paires gardées au plus (RFC 2971 §3.3 : 30).
const MAX_ID_PAIRS: usize = 30;

/// Lit `ID`.
pub fn parse(tokens: Vec<Token>) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let mut client_name = None;
    match tokens.next() {
        Some(token) if token.is_nil() => {}
        Some(Token::ParenthesisOpen) => {
            let mut fields: Vec<Vec<u8>> = Vec::new();
            loop {
                let field = match tokens.next() {
                    Some(Token::ParenthesisClose) => break,
                    Some(Token::Quoted(field) | Token::Literal(field)) => field,
                    _ => return Err(syntax("Invalid ID field.")),
                };
                let value = match tokens.next() {
                    Some(token) if token.is_nil() => None,
                    Some(Token::Quoted(value) | Token::Literal(value)) => Some(value),
                    _ => return Err(syntax("Invalid ID value.")),
                };
                if fields.len() >= MAX_ID_PAIRS {
                    return Err(syntax("Too many ID fields."));
                }
                // Un champ ne paraît qu'une fois (RFC 2971 §3.3 ; cas de Mox,
                // `server_test.go`).
                if fields.iter().any(|seen| seen.eq_ignore_ascii_case(&field)) {
                    return Err(syntax("Duplicate ID field."));
                }
                let is_name = field.eq_ignore_ascii_case(b"name");
                fields.push(field);
                if is_name {
                    client_name = value
                        .map(|value| clean_name(&value))
                        .filter(|name| !name.is_empty());
                }
            }
        }
        _ => return Err(syntax("Expected NIL or a parameter list.")),
    }
    end(tokens)?;
    Ok(Arguments { client_name })
}

/// UTF-8 avec remplacement, caractères de commande retirés, 64 caractères au plus.
fn clean_name(value: &[u8]) -> String {
    String::from_utf8_lossy(value)
        .chars()
        .filter(|ch| !ch.is_control())
        .take(MAX_CLIENT_NAME_CHARS)
        .collect::<String>()
        .trim()
        .to_owned()
}
