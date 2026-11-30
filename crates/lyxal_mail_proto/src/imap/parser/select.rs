/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/select.rs`,
// commit 3adead9) ; paramètre `OBJECTID` propre à Stalwart retiré ; paramètre inconnu refusé
// sans être recopié ; contrôles de `QRESYNC` repris des cas de Mox (`condstore_test.go`) :
// `uidvalidity` et `modseq` non nuls, `*` refusé dans les ensembles connus, `QRESYNC` répété
// refusé ; ensembles de `seq-match-data` de même nombre d'éléments (sous-lot 8d).

//! `SELECT` / `EXAMINE mailbox [(CONDSTORE | QRESYNC (…))]`.

use std::iter::Peekable;
use std::vec::IntoIter;

use super::{mailbox_name, mod_sequence, number, sequence_set, ParseContext, Result};
use crate::imap::error::syntax;
use crate::imap::receiver::Token;
use crate::imap::response::select::{Arguments, QResync};
use crate::imap::Sequence;

/// Lit `SELECT` ou `EXAMINE`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext) -> Result<Arguments> {
    let mut tokens = tokens.into_iter().peekable();
    let mailbox_name = mailbox_name(tokens.next(), ctx)?;
    let mut condstore = false;
    let mut qresync = None;
    match tokens.next() {
        None => {}
        Some(Token::ParenthesisOpen) => loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(token) if token.is_atom(b"CONDSTORE") => condstore = true,
                Some(token) if token.is_atom(b"QRESYNC") && qresync.is_none() => {
                    qresync = Some(parse_qresync(&mut tokens)?);
                }
                _ => return Err(syntax("Unsupported SELECT parameter.")),
            }
        },
        Some(_) => return Err(syntax("Unexpected argument.")),
    }
    super::end(tokens)?;
    Ok(Arguments {
        mailbox_name,
        condstore,
        qresync,
    })
}

/// `"(" uidvalidity SP mod-sequence-value [SP known-uids] [SP seq-match-data] ")"`.
fn parse_qresync(tokens: &mut Peekable<IntoIter<Token>>) -> Result<QResync> {
    if !tokens
        .next()
        .is_some_and(|token| token.is_parenthesis_open())
    {
        return Err(syntax("Expected '(' after QRESYNC."));
    }
    let uid_validity = number::<u32>(tokens.next())?;
    if uid_validity == 0 {
        return Err(syntax("Invalid QRESYNC uidvalidity."));
    }
    let modseq = mod_sequence(tokens.next(), false)?;
    let mut known_uids = None;
    let has_seq_match = match tokens.peek() {
        Some(Token::Atom(_)) => {
            known_uids = Some(explicit_set(tokens.next())?);
            tokens.next_if(Token::is_parenthesis_open).is_some()
        }
        Some(Token::ParenthesisOpen) => {
            tokens.next();
            true
        }
        _ => false,
    };
    let seq_match = if has_seq_match {
        let known_sequences = explicit_set(tokens.next())?;
        let known_uids = explicit_set(tokens.next())?;
        // RFC 7162 §3.2.5 : chaque numéro de séquence a son UID
        if element_count(&known_sequences) != element_count(&known_uids) {
            return Err(syntax("seq-match-data sets differ in length."));
        }
        if !tokens
            .next()
            .is_some_and(|token| token.is_parenthesis_close())
        {
            return Err(syntax("Missing ')' after seq-match-data."));
        }
        Some((known_sequences, known_uids))
    } else {
        None
    };
    if !tokens
        .next()
        .is_some_and(|token| token.is_parenthesis_close())
    {
        return Err(syntax("Missing ')' after QRESYNC."));
    }
    Ok(QResync {
        uid_validity,
        modseq,
        known_uids,
        seq_match,
    })
}

/// Nombre d'éléments d'un ensemble explicite, sans fusion des doublons (chaque élément de
/// `known-sequence-set` répond à un élément de `known-uid-set`).
fn element_count(set: &Sequence) -> u64 {
    match set {
        Sequence::Number { .. } => 1,
        Sequence::Range {
            start: Some(start),
            end: Some(end),
        } => u64::from(start.abs_diff(*end)) + 1,
        Sequence::Range { .. } | Sequence::SavedSearch => 0,
        Sequence::List { items } => items.iter().map(element_count).sum(),
    }
}

/// Ensemble sans `*` ni `$` (`known-uids`, `seq-match-data`, RFC 7162 §3.2.5 : `sequence-set`
/// réduit aux numéros explicites).
fn explicit_set(token: Option<Token>) -> Result<Sequence> {
    fn explicit(set: &Sequence) -> bool {
        match set {
            Sequence::Number { .. } => true,
            Sequence::Range { start, end } => start.is_some() && end.is_some(),
            Sequence::SavedSearch => false,
            Sequence::List { items } => items.iter().all(explicit),
        }
    }
    let set = sequence_set(token)?;
    if explicit(&set) {
        Ok(set)
    } else {
        Err(syntax("'*' and '$' are not allowed in QRESYNC sets."))
    }
}
