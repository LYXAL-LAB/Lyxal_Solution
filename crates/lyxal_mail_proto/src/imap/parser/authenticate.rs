/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/authenticate.rs`,
// commit 3adead9) ; une seule réponse initiale admise (Stalwart garde tous les arguments) ;
// mécanisme inconnu rendu comme tel (refus par la session) au lieu d'une erreur de syntaxe.

//! `AUTHENTICATE mechanism [initial-response]`.

use super::{end, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::authenticate::{Arguments, Mechanism};
use crate::sasl::{SaslData, MAX_MECHANISM_BYTES};

/// Lit `AUTHENTICATE`.
pub fn parse(tokens: Vec<Token>) -> Result<Arguments> {
    let mut tokens = tokens.into_iter();
    let mechanism = match tokens.next() {
        Some(Token::Atom(name)) if name.len() <= MAX_MECHANISM_BYTES => Mechanism::parse(&name),
        _ => return Err(syntax("Missing authentication mechanism.")),
    };
    let initial_response = match tokens.next() {
        None => None,
        Some(Token::Atom(value)) => Some(SaslData::new(value)),
        Some(_) => return Err(syntax("Invalid initial response.")),
    };
    end(tokens)?;
    Ok(Arguments {
        mechanism,
        initial_response,
    })
}
