/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/parser/mod.rs`,
// `parse_datetime`, `parse_date`, `parse_civil_date` ; `src/protocol/mod.rs`,
// `quoted_timestamp`, commit 3adead9). Le chemin lent par `jiff` est retiré : seules les formes
// de la grammaire sont lues ; les valeurs sont construites et écrites par `time` (plan §4.2),
// avec le décalage horaire reçu au lieu d'une heure UTC.

//! `date-time` (`"01-Jan-2026 10:00:00 +0100"`) et `date` (`1-Jan-2026`) d'IMAP (RFC 9051
//! §9).

use time::{Date, Month, OffsetDateTime, Time, UtcOffset};

use super::error::{syntax, ImapParseError};
use super::response::push_int;

const MONTHS: [&[u8; 3]; 12] = [
    b"Jan", b"Feb", b"Mar", b"Apr", b"May", b"Jun", b"Jul", b"Aug", b"Sep", b"Oct", b"Nov", b"Dec",
];

fn short_month(m0: u8, m1: u8, m2: u8) -> Option<Month> {
    Some(match (m0 | 32, m1 | 32, m2 | 32) {
        (b'j', b'a', b'n') => Month::January,
        (b'f', b'e', b'b') => Month::February,
        (b'm', b'a', b'r') => Month::March,
        (b'a', b'p', b'r') => Month::April,
        (b'm', b'a', b'y') => Month::May,
        (b'j', b'u', b'n') => Month::June,
        (b'j', b'u', b'l') => Month::July,
        (b'a', b'u', b'g') => Month::August,
        (b's', b'e', b'p') => Month::September,
        (b'o', b'c', b't') => Month::October,
        (b'n', b'o', b'v') => Month::November,
        (b'd', b'e', b'c') => Month::December,
        _ => return None,
    })
}

fn two_digits(d0: u8, d1: u8) -> Option<u8> {
    (d0.is_ascii_digit() && d1.is_ascii_digit()).then(|| (d0 - b'0') * 10 + (d1 - b'0'))
}

/// `date-day "-" date-month "-" date-year`, jour sur un ou deux chiffres.
fn parse_civil_date(value: &[u8]) -> Option<(Date, &[u8])> {
    let (day, rest) = match value {
        [d0, d1, b'-', rest @ ..] if d0.is_ascii_digit() && d1.is_ascii_digit() => {
            (two_digits(*d0, *d1)?, rest)
        }
        [d0, b'-', rest @ ..] if d0.is_ascii_digit() => (*d0 - b'0', rest),
        _ => return None,
    };
    let [m0, m1, m2, b'-', rest @ ..] = rest else {
        return None;
    };
    let month = short_month(*m0, *m1, *m2)?;
    let [y0, y1, y2, y3, rest @ ..] = rest else {
        return None;
    };
    let year = i32::from(two_digits(*y0, *y1)?) * 100 + i32::from(two_digits(*y2, *y3)?);
    let date = Date::from_calendar_date(year, month, day).ok()?;
    Some((date, rest))
}

/// Lit un `date-time` (sans guillemets, blancs extérieurs tolérés).
pub fn parse_date_time(value: &[u8]) -> Result<OffsetDateTime, ImapParseError> {
    const INVALID: ImapParseError = syntax("Invalid date-time.");
    let (date, rest) = parse_civil_date(value.trim_ascii()).ok_or(INVALID)?;
    let [b' ', h0, h1, b':', m0, m1, b':', s0, s1, b' ', sign, z0, z1, z2, z3] = rest else {
        return Err(INVALID);
    };
    let hour = two_digits(*h0, *h1).ok_or(INVALID)?;
    let minute = two_digits(*m0, *m1).ok_or(INVALID)?;
    let second = two_digits(*s0, *s1).ok_or(INVALID)?;
    let zone_hour = two_digits(*z0, *z1).ok_or(INVALID)?;
    let zone_minute = two_digits(*z2, *z3).ok_or(INVALID)?;
    if zone_hour > 23 || zone_minute > 59 {
        return Err(INVALID);
    }
    // Heures et minutes du décalage : au plus 23 et 59, sans dépassement de `i8`.
    let (zone_hour, zone_minute) = (zone_hour as i8, zone_minute as i8);
    let offset = match sign {
        b'+' => UtcOffset::from_hms(zone_hour, zone_minute, 0),
        b'-' => UtcOffset::from_hms(-zone_hour, -zone_minute, 0),
        _ => return Err(INVALID),
    }
    .map_err(|_| INVALID)?;
    let time = Time::from_hms(hour, minute, second).map_err(|_| INVALID)?;
    Ok(date.with_time(time).assume_offset(offset))
}

/// Lit une `date` de `SEARCH` (sans guillemets, blancs extérieurs tolérés).
pub fn parse_date(value: &[u8]) -> Result<Date, ImapParseError> {
    match parse_civil_date(value.trim_ascii()) {
        Some((date, [])) => Ok(date),
        _ => Err(syntax("Invalid date.")),
    }
}

fn push_two(buf: &mut Vec<u8>, value: u8) {
    buf.push(b'0' + value / 10 % 10);
    buf.push(b'0' + value % 10);
}

/// Écrit un `date-time` entre guillemets (`INTERNALDATE`), avec le décalage de la valeur.
/// Année ramenée à 0000–9999 (quatre chiffres exigés par la grammaire).
pub fn write_date_time(buf: &mut Vec<u8>, value: OffsetDateTime) {
    let year = value.year().clamp(0, 9999);
    buf.push(b'"');
    push_two(buf, value.day());
    buf.push(b'-');
    buf.extend_from_slice(MONTHS[usize::from(u8::from(value.month()) - 1)]);
    buf.push(b'-');
    // Année entre 0 et 9999 : quatre chiffres.
    let year = year as u32;
    push_two(buf, (year / 100) as u8);
    push_two(buf, (year % 100) as u8);
    buf.push(b' ');
    push_two(buf, value.hour());
    buf.push(b':');
    push_two(buf, value.minute());
    buf.push(b':');
    push_two(buf, value.second());
    buf.push(b' ');
    let offset = value.offset();
    buf.push(if offset.is_negative() { b'-' } else { b'+' });
    push_two(buf, offset.whole_hours().unsigned_abs());
    push_two(buf, (offset.minutes_past_hour()).unsigned_abs());
    buf.push(b'"');
}

/// Écrit une date `d-Mon-yyyy` (sans guillemets).
pub fn write_date(buf: &mut Vec<u8>, value: Date) {
    push_int(buf, value.day());
    buf.push(b'-');
    buf.extend_from_slice(MONTHS[usize::from(u8::from(value.month()) - 1)]);
    buf.push(b'-');
    // Année ramenée à 0000–9999 : quatre chiffres.
    let year = value.year().clamp(0, 9999).unsigned_abs();
    push_two(buf, (year / 100) as u8);
    push_two(buf, (year % 100) as u8);
}
