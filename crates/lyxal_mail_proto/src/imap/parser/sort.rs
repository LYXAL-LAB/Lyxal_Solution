// SPDX-License-Identifier: AGPL-3.0-only

//! `SORT [RETURN (options)] (critères de tri) charset critères…` (RFC 5256 §3, RFC 5267 §3,
//! RFC 5957) et `UID SORT`.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart `imap-proto` (`parser/sort.rs`), sans code
//! repris : les options de `RETURN`, le jeu de caractères et les critères de recherche sont lus
//! par l'analyseur de `SEARCH` ([`super::search`], porté au lot 8), avec ses bornes.

use super::search::{charset_decoder_for, parse_criteria, parse_result_options, Tokens};
use super::{ParseContext, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::sort::{Arguments, Comparator, SortCriterion};

/// Critères de tri au plus (aucun intérêt au-delà des neuf critères, chacun dans un sens).
const MAX_SORT_CRITERIA: usize = 18;

/// Lit `SORT` et `UID SORT`.
pub fn parse(tokens: Vec<Token>, _ctx: ParseContext, is_uid: bool) -> Result<Arguments> {
    if tokens.is_empty() {
        return Err(syntax("Missing sort criteria."));
    }
    let mut tokens: Tokens = tokens.into_iter().peekable();
    let (result_options, is_esearch) = match tokens.peek() {
        Some(token) if token.is_atom(b"RETURN") => {
            tokens.next();
            (parse_result_options(&mut tokens)?, true)
        }
        _ => (Vec::new(), false),
    };
    let comparators = parse_comparators(&mut tokens)?;
    let charset = tokens
        .next()
        .and_then(Token::into_argument)
        .ok_or(syntax("Missing charset."))?;
    let decoder = charset_decoder_for(&charset)?;
    let criteria = parse_criteria(&mut tokens, decoder)?;
    Ok(Arguments {
        comparators,
        result_options,
        criteria,
        is_esearch,
        is_uid,
    })
}

/// `"(" sort-criterion *(SP sort-criterion) ")"`, `sort-criterion = ["REVERSE" SP] sort-key`.
fn parse_comparators(tokens: &mut Tokens) -> Result<Vec<Comparator>> {
    if !tokens
        .next()
        .is_some_and(|token| token.is_parenthesis_open())
    {
        return Err(syntax("Expected sort criteria between parentheses."));
    }
    let mut comparators = Vec::new();
    let mut reverse = false;
    loop {
        match tokens.next() {
            Some(Token::ParenthesisClose) if !reverse && !comparators.is_empty() => {
                return Ok(comparators);
            }
            Some(Token::Atom(name)) if !reverse && name.eq_ignore_ascii_case(b"REVERSE") => {
                reverse = true;
            }
            Some(Token::Atom(name)) => {
                let criterion =
                    SortCriterion::parse(&name).ok_or(syntax("Invalid sort criterion."))?;
                if comparators.len() == MAX_SORT_CRITERIA {
                    return Err(syntax("Too many sort criteria."));
                }
                comparators.push(Comparator { criterion, reverse });
                reverse = false;
            }
            _ => return Err(syntax("Invalid sort criteria.")),
        }
    }
}
