// SPDX-License-Identifier: AGPL-3.0-only

//! `THREAD algorithme charset critères…` (RFC 5256 §3) et `UID THREAD`.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart `imap-proto` (`parser/thread.rs`), sans code
//! repris : le jeu de caractères et les critères de recherche sont lus par l'analyseur de
//! `SEARCH` ([`super::search`], porté au lot 8), avec ses bornes.

use super::search::{charset_decoder_for, parse_criteria, Tokens};
use super::{ParseContext, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::thread::Arguments;
use crate::imap::thread::Algorithm;

/// Lit `THREAD` et `UID THREAD`.
pub fn parse(tokens: Vec<Token>, _ctx: ParseContext, is_uid: bool) -> Result<Arguments> {
    let mut tokens: Tokens = tokens.into_iter().peekable();
    let algorithm = match tokens.next() {
        Some(Token::Atom(name)) => {
            Algorithm::parse(&name).ok_or(syntax("Unsupported threading algorithm."))?
        }
        _ => return Err(syntax("Missing threading algorithm.")),
    };
    let charset = tokens
        .next()
        .and_then(Token::into_argument)
        .ok_or(syntax("Missing charset."))?;
    let decoder = charset_decoder_for(&charset)?;
    let criteria = parse_criteria(&mut tokens, decoder)?;
    Ok(Arguments {
        algorithm,
        criteria,
        is_uid,
    })
}
