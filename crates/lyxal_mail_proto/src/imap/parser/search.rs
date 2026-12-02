/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/search.rs`,
// commit 3adead9). Changements : critères rendus en arbre ([`SearchKey`]) par une pile
// explicite (aucune récursion), bornée à 64 niveaux et 1 000 nœuds (plan §4.3 ; Stalwart :
// 32 niveaux, nœuds non bornés) ; jeu de caractères inconnu refusé (`NO [BADCHARSET]`,
// RFC 9051 §6.4.4 ; Stalwart l'ignorait) ; `CONTEXT`, `UIDAFTER`, `UIDBEFORE` retirés ;
// `LARGER`/`SMALLER` sur 64 bits ; `EMAILID`/`THREADID` contrôlés ; erreurs à texte fixe.

//! `SEARCH [RETURN (options)] [CHARSET charset] criteria…`.

use std::iter::Peekable;
use std::vec::IntoIter;

use mail_parser::decoders::charsets::{charset_decoder, DecoderFnc};

use super::{number, push_unique, sequence_set, ParseContext, Result};
use crate::imap::date::parse_date;
use crate::imap::error::{syntax, ImapParseError};
use crate::imap::limits::{MAX_SEARCH_DEPTH, MAX_SEARCH_KEYS};
use crate::imap::receiver::Token;
use crate::imap::response::search::{Arguments, EntryType, ResultOption, SearchKey};
use crate::imap::response::ObjectId;
use crate::imap::sequence::parse_sequence_set;
use crate::imap::Flag;

pub(super) type Tokens = Peekable<IntoIter<Token>>;

/// Lit `SEARCH` et `UID SEARCH`.
pub fn parse(tokens: Vec<Token>, ctx: ParseContext, is_uid: bool) -> Result<Arguments> {
    if tokens.is_empty() {
        return Err(syntax("Missing search criteria."));
    }
    let mut tokens = tokens.into_iter().peekable();
    let mut result_options = Vec::new();
    let mut is_esearch = ctx.version.is_rev2();
    let mut decoder = None;
    loop {
        match tokens.peek() {
            Some(token) if token.is_atom(b"RETURN") => {
                tokens.next();
                is_esearch = true;
                result_options = parse_result_options(&mut tokens)?;
            }
            Some(token) if token.is_atom(b"CHARSET") => {
                tokens.next();
                let charset = tokens
                    .next()
                    .and_then(Token::into_argument)
                    .ok_or(syntax("Missing charset."))?;
                decoder = charset_decoder_for(&charset)?;
            }
            _ => break,
        }
    }
    let criteria = parse_criteria(&mut tokens, decoder)?;
    Ok(Arguments {
        result_options,
        criteria,
        is_esearch,
        is_uid,
    })
}

/// `UTF-8` et `US-ASCII` : aucun décodage ; sinon un jeu connu de `mail-parser`.
pub(super) fn charset_decoder_for(charset: &[u8]) -> Result<Option<DecoderFnc>> {
    if charset.eq_ignore_ascii_case(b"UTF-8") || charset.eq_ignore_ascii_case(b"US-ASCII") {
        return Ok(None);
    }
    charset_decoder(charset)
        .map(Some)
        .ok_or(ImapParseError::BadCharset)
}

/// `"(" [option *(SP option)] ")"`.
pub(super) fn parse_result_options(tokens: &mut Tokens) -> Result<Vec<ResultOption>> {
    if !tokens
        .next()
        .is_some_and(|token| token.is_parenthesis_open())
    {
        return Err(syntax("Expected '(' after RETURN."));
    }
    let mut options = Vec::new();
    loop {
        let option = match tokens.next() {
            Some(Token::ParenthesisClose) => return Ok(options),
            Some(token) if token.is_atom(b"MIN") => ResultOption::Min,
            Some(token) if token.is_atom(b"MAX") => ResultOption::Max,
            Some(token) if token.is_atom(b"ALL") => ResultOption::All,
            Some(token) if token.is_atom(b"COUNT") => ResultOption::Count,
            Some(token) if token.is_atom(b"SAVE") => ResultOption::Save,
            _ => return Err(syntax("Invalid result option.")),
        };
        push_unique(&mut options, option);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operator {
    And,
    Parenthesis,
    Or,
    Not,
}

struct Frame {
    operator: Operator,
    keys: Vec<SearchKey>,
}

/// Lit les critères jusqu'à la fin des jetons ; pile explicite, aucune récursion.
pub(super) fn parse_criteria(
    tokens: &mut Tokens,
    decoder: Option<DecoderFnc>,
) -> Result<SearchKey> {
    let mut stack = vec![Frame {
        operator: Operator::And,
        keys: Vec::new(),
    }];
    let mut nodes = 0usize;
    while let Some(token) = tokens.next() {
        let key = match token {
            Token::ParenthesisOpen => {
                open(&mut stack, Operator::Parenthesis)?;
                continue;
            }
            Token::ParenthesisClose => {
                let frame = match stack.pop() {
                    Some(frame) if frame.operator == Operator::Parenthesis => frame,
                    _ => return Err(syntax("Unexpected ')'.")),
                };
                into_key(frame.keys)?
            }
            Token::Atom(name) if name.eq_ignore_ascii_case(b"OR") => {
                open(&mut stack, Operator::Or)?;
                continue;
            }
            Token::Atom(name) if name.eq_ignore_ascii_case(b"NOT") => {
                open(&mut stack, Operator::Not)?;
                continue;
            }
            Token::Atom(name) => parse_key(&name, tokens, decoder)?,
            _ => return Err(syntax("Invalid search key.")),
        };
        nodes += 1;
        if nodes > MAX_SEARCH_KEYS {
            return Err(ImapParseError::Limit("Too many search keys."));
        }
        push_key(&mut stack, key)?;
    }
    match stack.pop() {
        Some(frame) if frame.operator == Operator::And && stack.is_empty() => into_key(frame.keys),
        _ => Err(syntax("Incomplete search criteria.")),
    }
}

fn open(stack: &mut Vec<Frame>, operator: Operator) -> Result<()> {
    if stack.len() > MAX_SEARCH_DEPTH {
        return Err(ImapParseError::Limit("Search criteria nested too deeply."));
    }
    stack.push(Frame {
        operator,
        keys: Vec::with_capacity(2),
    });
    Ok(())
}

/// Range un critère complet, puis ferme les `OR` et `NOT` qu'il achève.
fn push_key(stack: &mut Vec<Frame>, key: SearchKey) -> Result<()> {
    let mut key = key;
    loop {
        let frame = stack.last_mut().ok_or(syntax("Invalid search criteria."))?;
        frame.keys.push(key);
        let complete = match frame.operator {
            Operator::Or => frame.keys.len() == 2,
            Operator::Not => frame.keys.len() == 1,
            Operator::And | Operator::Parenthesis => false,
        };
        if !complete {
            return Ok(());
        }
        let frame = stack.pop().ok_or(syntax("Invalid search criteria."))?;
        let mut keys = frame.keys.into_iter();
        key = match (frame.operator, keys.next(), keys.next()) {
            (Operator::Or, Some(first), Some(second)) => {
                SearchKey::Or(Box::new(first), Box::new(second))
            }
            (Operator::Not, Some(first), None) => SearchKey::Not(Box::new(first)),
            _ => return Err(syntax("Invalid search criteria.")),
        };
    }
}

/// Critères d'un niveau : un seul, ou leur `And` ; aucun : refus.
fn into_key(mut keys: Vec<SearchKey>) -> Result<SearchKey> {
    match keys.len() {
        0 => Err(syntax("Empty search criteria.")),
        1 => keys.pop().ok_or(syntax("Empty search criteria.")),
        _ => Ok(SearchKey::And(keys)),
    }
}

fn text(tokens: &mut Tokens, decoder: Option<DecoderFnc>) -> Result<String> {
    let value = tokens
        .next()
        .and_then(Token::into_argument)
        .ok_or(syntax("Expected a string."))?;
    match decoder {
        Some(decoder) => Ok(decoder(&value)),
        None => String::from_utf8(value).map_err(|_| syntax("Invalid UTF-8 in search string.")),
    }
}

fn date(tokens: &mut Tokens) -> Result<time::Date> {
    let value = tokens
        .next()
        .and_then(Token::into_argument)
        .ok_or(syntax("Expected a date."))?;
    parse_date(&value)
}

fn flag(tokens: &mut Tokens) -> Result<Flag> {
    match tokens.next() {
        Some(Token::Atom(value)) => Flag::parse_imap(&value),
        _ => Err(syntax("Expected a keyword.")),
    }
}

fn object_id(tokens: &mut Tokens) -> Result<ObjectId> {
    let value = tokens
        .next()
        .and_then(Token::into_argument)
        .ok_or(syntax("Expected an object identifier."))?;
    std::str::from_utf8(&value)
        .ok()
        .and_then(ObjectId::new)
        .ok_or(syntax("Invalid object identifier."))
}

fn parse_key(name: &[u8], tokens: &mut Tokens, decoder: Option<DecoderFnc>) -> Result<SearchKey> {
    let simple = [
        (&b"ALL"[..], SearchKey::All),
        (b"ANSWERED", SearchKey::Answered),
        (b"DELETED", SearchKey::Deleted),
        (b"DRAFT", SearchKey::Draft),
        (b"FLAGGED", SearchKey::Flagged),
        (b"SEEN", SearchKey::Seen),
        (b"UNANSWERED", SearchKey::Unanswered),
        (b"UNDELETED", SearchKey::Undeleted),
        (b"UNDRAFT", SearchKey::Undraft),
        (b"UNFLAGGED", SearchKey::Unflagged),
        (b"UNSEEN", SearchKey::Unseen),
        (b"RECENT", SearchKey::Recent),
        (b"NEW", SearchKey::New),
        (b"OLD", SearchKey::Old),
    ]
    .into_iter()
    .find_map(|(candidate, key)| name.eq_ignore_ascii_case(candidate).then_some(key));
    if let Some(key) = simple {
        return Ok(key);
    }
    let is = |candidate: &[u8]| name.eq_ignore_ascii_case(candidate);
    Ok(if is(b"BCC") {
        SearchKey::Bcc(text(tokens, decoder)?)
    } else if is(b"BODY") {
        SearchKey::Body(text(tokens, decoder)?)
    } else if is(b"CC") {
        SearchKey::Cc(text(tokens, decoder)?)
    } else if is(b"FROM") {
        SearchKey::From(text(tokens, decoder)?)
    } else if is(b"SUBJECT") {
        SearchKey::Subject(text(tokens, decoder)?)
    } else if is(b"TEXT") {
        SearchKey::Text(text(tokens, decoder)?)
    } else if is(b"TO") {
        SearchKey::To(text(tokens, decoder)?)
    } else if is(b"HEADER") {
        let field = text(tokens, decoder)?;
        SearchKey::Header(field, text(tokens, decoder)?)
    } else if is(b"KEYWORD") {
        SearchKey::Keyword(flag(tokens)?)
    } else if is(b"UNKEYWORD") {
        SearchKey::Unkeyword(flag(tokens)?)
    } else if is(b"BEFORE") {
        SearchKey::Before(date(tokens)?)
    } else if is(b"ON") {
        SearchKey::On(date(tokens)?)
    } else if is(b"SINCE") {
        SearchKey::Since(date(tokens)?)
    } else if is(b"SENTBEFORE") {
        SearchKey::SentBefore(date(tokens)?)
    } else if is(b"SENTON") {
        SearchKey::SentOn(date(tokens)?)
    } else if is(b"SENTSINCE") {
        SearchKey::SentSince(date(tokens)?)
    } else if is(b"LARGER") {
        SearchKey::Larger(number(tokens.next())?)
    } else if is(b"SMALLER") {
        SearchKey::Smaller(number(tokens.next())?)
    } else if is(b"OLDER") {
        SearchKey::Older(number(tokens.next())?)
    } else if is(b"YOUNGER") {
        SearchKey::Younger(number(tokens.next())?)
    } else if is(b"UID") {
        SearchKey::Uid(sequence_set(tokens.next())?)
    } else if is(b"MODSEQ") {
        parse_modseq(tokens)?
    } else if is(b"EMAILID") {
        SearchKey::EmailId(object_id(tokens)?)
    } else if is(b"THREADID") {
        SearchKey::ThreadId(object_id(tokens)?)
    } else {
        SearchKey::SequenceSet(parse_sequence_set(name).map_err(|_| syntax("Unknown search key."))?)
    })
}

/// `MODSEQ [search-modsequence-ext] mod-sequence-valzer` (RFC 7162 §3.1.5) ; l'entrée est un
/// `"/flags/<drapeau>"` entre guillemets.
fn parse_modseq(tokens: &mut Tokens) -> Result<SearchKey> {
    let entry = match tokens.peek() {
        Some(Token::Quoted(_) | Token::Literal(_)) => {
            let name = tokens
                .next()
                .and_then(Token::into_argument)
                .ok_or(syntax("Invalid MODSEQ entry."))?;
            let flag_name = name
                .strip_prefix(b"/flags/")
                .ok_or(syntax("Unsupported MODSEQ entry."))?;
            let flag = Flag::parse_imap(flag_name)?;
            let entry_type = match tokens.next() {
                Some(token) if token.is_atom(b"priv") => EntryType::Private,
                Some(token) if token.is_atom(b"shared") => EntryType::Shared,
                Some(token) if token.is_atom(b"all") => EntryType::All,
                _ => return Err(syntax("Invalid MODSEQ entry type.")),
            };
            Some((flag, entry_type))
        }
        _ => None,
    };
    Ok(SearchKey::ModSeq {
        modseq: number(tokens.next())?,
        entry,
    })
}
