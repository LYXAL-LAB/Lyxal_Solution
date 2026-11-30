/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/fetch.rs`,
// commit 3adead9). Changements : `PREVIEW` retiré (décision M8) ; `OBJECTID` de Stalwart
// remplacé par `EMAILID` et `THREADID` (RFC 8474) ; macros `ALL`, `FAST`, `FULL` refusées
// dans une liste ; noms de champs entre guillemets acceptés ; `UID` ajouté d'office à
// `UID FETCH` (RFC 9051 §6.4.9) ; `VANISHED` réservé à `UID FETCH` et exigeant
// `CHANGEDSINCE` (RFC 7162 §3.2.6), `CHANGEDSINCE 0` refusé (cas de Mox, `condstore_test.go`) ;
// argument de trop refusé ; erreurs à texte fixe.

//! `FETCH sequence-set (ALL | FAST | FULL | fetch-att | (fetch-att…)) [(modifiers)]`.

use std::iter::Peekable;
use std::vec::IntoIter;

use super::{end, mod_sequence, number, push_unique, sequence_set, Result};
use crate::imap::error::{syntax, ImapParseError};
use crate::imap::receiver::Token;
use crate::imap::response::fetch::{Arguments, Attribute, Section};

type Tokens = Peekable<IntoIter<Token>>;

/// Lit `FETCH` et `UID FETCH`.
pub fn parse(tokens: Vec<Token>, is_uid: bool) -> Result<Arguments> {
    if tokens.len() < 2 {
        return Err(syntax("Missing arguments."));
    }
    let mut tokens = tokens.into_iter().peekable();
    let sequence_set = sequence_set(tokens.next())?;
    let mut attributes = Vec::new();
    if tokens.next_if(Token::is_parenthesis_open).is_some() {
        loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(Token::Atom(name)) => {
                    if is_macro(&name) {
                        return Err(syntax("Macros are not allowed in a list."));
                    }
                    push_unique(&mut attributes, parse_attribute(&name, &mut tokens)?);
                }
                _ => return Err(syntax("Invalid fetch attribute.")),
            }
        }
        if attributes.is_empty() {
            return Err(syntax("No data items to fetch."));
        }
    } else {
        let Some(Token::Atom(name)) = tokens.next() else {
            return Err(syntax("Invalid fetch attribute."));
        };
        attributes = match macro_attributes(&name) {
            Some(attributes) => attributes,
            None => vec![parse_attribute(&name, &mut tokens)?],
        };
    }
    if is_uid {
        push_unique(&mut attributes, Attribute::Uid);
    }
    let mut changed_since = None;
    let mut include_vanished = false;
    if tokens.next_if(Token::is_parenthesis_open).is_some() {
        loop {
            match tokens.next() {
                Some(Token::ParenthesisClose) => break,
                Some(token) if token.is_atom(b"CHANGEDSINCE") => {
                    changed_since = Some(mod_sequence(tokens.next(), false)?);
                }
                Some(token) if token.is_atom(b"VANISHED") && is_uid => include_vanished = true,
                _ => return Err(syntax("Unsupported FETCH modifier.")),
            }
        }
    }
    if include_vanished && changed_since.is_none() {
        return Err(syntax("VANISHED requires CHANGEDSINCE."));
    }
    end(tokens)?;
    Ok(Arguments {
        sequence_set,
        attributes,
        changed_since,
        include_vanished,
        is_uid,
    })
}

fn is_macro(name: &[u8]) -> bool {
    name.eq_ignore_ascii_case(b"ALL")
        || name.eq_ignore_ascii_case(b"FAST")
        || name.eq_ignore_ascii_case(b"FULL")
}

fn macro_attributes(name: &[u8]) -> Option<Vec<Attribute>> {
    let mut attributes = vec![
        Attribute::Flags,
        Attribute::InternalDate,
        Attribute::Rfc822Size,
    ];
    if name.eq_ignore_ascii_case(b"FAST") {
        Some(attributes)
    } else if name.eq_ignore_ascii_case(b"ALL") {
        attributes.push(Attribute::Envelope);
        Some(attributes)
    } else if name.eq_ignore_ascii_case(b"FULL") {
        attributes.push(Attribute::Envelope);
        attributes.push(Attribute::Body);
        Some(attributes)
    } else {
        None
    }
}

fn parse_attribute(name: &[u8], tokens: &mut Tokens) -> Result<Attribute> {
    let simple = [
        (&b"ENVELOPE"[..], Attribute::Envelope),
        (b"FLAGS", Attribute::Flags),
        (b"INTERNALDATE", Attribute::InternalDate),
        (b"BODYSTRUCTURE", Attribute::BodyStructure),
        (b"UID", Attribute::Uid),
        (b"MODSEQ", Attribute::ModSeq),
        (b"EMAILID", Attribute::EmailId),
        (b"THREADID", Attribute::ThreadId),
    ]
    .into_iter()
    .find_map(|(candidate, attribute)| name.eq_ignore_ascii_case(candidate).then_some(attribute));
    if let Some(attribute) = simple {
        return Ok(attribute);
    }
    if name.eq_ignore_ascii_case(b"RFC822") {
        if tokens.next_if(Token::is_dot).is_none() {
            return Ok(Attribute::Rfc822);
        }
        return match tokens.next() {
            Some(token) if token.is_atom(b"HEADER") => Ok(Attribute::Rfc822Header),
            Some(token) if token.is_atom(b"SIZE") => Ok(Attribute::Rfc822Size),
            Some(token) if token.is_atom(b"TEXT") => Ok(Attribute::Rfc822Text),
            _ => Err(syntax("Invalid RFC822 attribute.")),
        };
    }
    if name.eq_ignore_ascii_case(b"BODY") {
        let peek = match tokens.peek() {
            Some(Token::BracketOpen) => {
                tokens.next();
                false
            }
            Some(Token::Dot) => {
                tokens.next();
                if !tokens.next().is_some_and(|token| token.is_atom(b"PEEK")) {
                    return Err(syntax("Expected 'PEEK' after 'BODY.'."));
                }
                if !tokens.next().is_some_and(|token| token.is_bracket_open()) {
                    return Err(syntax("Expected '[' after 'BODY.PEEK'."));
                }
                true
            }
            _ => return Ok(Attribute::Body),
        };
        let sections = parse_section_spec(tokens)?;
        let partial = parse_partial(tokens)?;
        return Ok(Attribute::BodySection {
            peek,
            sections,
            partial,
        });
    }
    if name.eq_ignore_ascii_case(b"BINARY") {
        let (peek, size) = if tokens.next_if(Token::is_dot).is_some() {
            match tokens.next() {
                Some(token) if token.is_atom(b"PEEK") => (true, false),
                Some(token) if token.is_atom(b"SIZE") => (false, true),
                _ => return Err(syntax("Expected 'PEEK' or 'SIZE' after 'BINARY.'.")),
            }
        } else {
            (false, false)
        };
        if !tokens.next().is_some_and(|token| token.is_bracket_open()) {
            return Err(syntax("Expected '[' after 'BINARY'."));
        }
        let sections = parse_section_part(tokens)?;
        return Ok(if size {
            Attribute::BinarySize { sections }
        } else {
            Attribute::Binary {
                peek,
                sections,
                partial: parse_partial(tokens)?,
            }
        });
    }
    Err(syntax("Invalid fetch attribute."))
}

/// `"<" number64 "." nz-number64 ">"`.
fn parse_partial(tokens: &mut Tokens) -> Result<Option<(u32, u32)>> {
    if tokens.next_if(Token::is_lt).is_none() {
        return Ok(None);
    }
    let start = number::<u32>(tokens.next())?;
    if !tokens.next().is_some_and(|token| token.is_dot()) {
        return Err(syntax("Expected '.' in partial."));
    }
    let length = number::<u32>(tokens.next())?;
    if length == 0 {
        return Err(syntax("Invalid partial length."));
    }
    if !tokens.next().is_some_and(|token| token.is_gt()) {
        return Err(syntax("Expected '>' after partial."));
    }
    Ok(Some((start, length)))
}

#[derive(Debug, Clone, Copy)]
enum SectionPosition {
    Start,
    AfterPart,
    AfterDot,
    AfterText,
}

/// `section-spec` puis `]`.
fn parse_section_spec(tokens: &mut Tokens) -> Result<Vec<Section>> {
    const UNEXPECTED: ImapParseError = syntax("Invalid section.");
    let mut sections = Vec::new();
    let mut position = SectionPosition::Start;
    loop {
        let token = tokens.next().ok_or(syntax("Expected ']' after section."))?;
        position = match (position, token) {
            (
                SectionPosition::Start | SectionPosition::AfterPart | SectionPosition::AfterText,
                Token::BracketClose,
            ) => return Ok(sections),
            (SectionPosition::AfterPart, Token::Dot) => SectionPosition::AfterDot,
            (SectionPosition::Start | SectionPosition::AfterDot, Token::Atom(value)) => {
                if let Some(num) = part_number(&value) {
                    sections.push(Section::Part { num });
                    SectionPosition::AfterPart
                } else if value.eq_ignore_ascii_case(b"MIME") {
                    if matches!(position, SectionPosition::Start) {
                        return Err(syntax("Expected a part number before 'MIME'."));
                    }
                    sections.push(Section::Mime);
                    SectionPosition::AfterText
                } else {
                    sections.push(parse_section_msgtext(&value, tokens)?);
                    SectionPosition::AfterText
                }
            }
            _ => return Err(UNEXPECTED),
        };
    }
}

/// `"HEADER" / "HEADER.FIELDS" [".NOT"] SP header-list / "TEXT"`.
fn parse_section_msgtext(value: &[u8], tokens: &mut Tokens) -> Result<Section> {
    if value.eq_ignore_ascii_case(b"TEXT") {
        return Ok(Section::Text);
    }
    if !value.eq_ignore_ascii_case(b"HEADER") {
        return Err(syntax(
            "Expected a part number, 'HEADER', 'TEXT' or 'MIME'.",
        ));
    }
    if tokens.next_if(Token::is_dot).is_none() {
        return Ok(Section::Header);
    }
    if !tokens.next().is_some_and(|token| token.is_atom(b"FIELDS")) {
        return Err(syntax("Expected 'FIELDS' after 'HEADER.'."));
    }
    let not = tokens.next_if(Token::is_dot).is_some();
    if not && !tokens.next().is_some_and(|token| token.is_atom(b"NOT")) {
        return Err(syntax("Expected 'NOT' after 'HEADER.FIELDS.'."));
    }
    if !tokens
        .next()
        .is_some_and(|token| token.is_parenthesis_open())
    {
        return Err(syntax("Expected '(' after 'HEADER.FIELDS'."));
    }
    let mut fields = Vec::new();
    loop {
        match tokens.next() {
            Some(Token::ParenthesisClose) if !fields.is_empty() => {
                return Ok(Section::HeaderFields { not, fields });
            }
            Some(Token::Atom(value) | Token::Quoted(value) | Token::Literal(value))
                if is_field_name(&value) =>
            {
                // `is_field_name` garantit de l'ASCII.
                fields.push(value.iter().map(|&b| char::from(b)).collect());
            }
            _ => return Err(syntax("Invalid header field name.")),
        }
    }
}

/// `section-part` puis `]`.
fn parse_section_part(tokens: &mut Tokens) -> Result<Vec<u32>> {
    let mut sections = Vec::new();
    let mut position = SectionPosition::Start;
    loop {
        let token = tokens.next().ok_or(syntax("Expected ']' after section."))?;
        position = match (position, token) {
            (SectionPosition::Start | SectionPosition::AfterPart, Token::BracketClose) => {
                return Ok(sections);
            }
            (SectionPosition::AfterPart, Token::Dot) => SectionPosition::AfterDot,
            (SectionPosition::Start | SectionPosition::AfterDot, Token::Atom(value)) => {
                sections.push(part_number(&value).ok_or(syntax("Expected a part number."))?);
                SectionPosition::AfterPart
            }
            _ => return Err(syntax("Invalid section.")),
        };
    }
}

/// `field-name` de la RFC 5322 : ASCII visible sauf `:`.
fn is_field_name(value: &[u8]) -> bool {
    !value.is_empty() && value.iter().all(|ch| matches!(ch, 33..=57 | 59..=126))
}

/// `nz-number`.
fn part_number(value: &[u8]) -> Option<u32> {
    match value {
        [b'1'..=b'9', rest @ ..] if rest.iter().all(u8::is_ascii_digit) => {
            std::str::from_utf8(value).ok()?.parse().ok()
        }
        _ => None,
    }
}
