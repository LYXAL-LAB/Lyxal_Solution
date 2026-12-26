// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/calcard/src/common/parser.rs et
// crates/calcard/src/icalendar/parser.rs, writer.rs. Lecture réécrite : plus stricte, valeurs
// contrôlées par `jiff`, écart à la norme signalé.
// SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
// Licence d'origine : AGPL-3.0-only OR LicenseRef-SEL (option AGPL retenue).

//! Valeurs typées (RFC 5545 §3.3).

use super::names::ValueType;
use crate::{
    text::{escape_text, unescape_text},
    DavFormatError, DiagnosticKind,
};
use jiff::civil;
use std::fmt::{self, Write as _};

/// Valeur d'une propriété. `Debug` n'écrit que le type et la longueur des textes.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// Texte, échappement retiré.
    Text(String),
    /// Adresse web, `mailto:` ou identifiant ; jamais suivie, jamais décodée.
    Uri(String),
    /// Date seule.
    Date(civil::Date),
    /// Date et heure.
    DateTime(DateTime),
    /// Durée.
    Duration(Duration),
    /// Période.
    Period(Box<Period>),
    /// Décalage par rapport à UTC, en secondes.
    UtcOffset(i32),
    /// Règle de récurrence, telle qu'écrite.
    Recur(String),
    /// Nombre entier.
    Integer(i64),
    /// Nombre à virgule, toujours fini.
    Float(f64),
    /// Booléen.
    Boolean(bool),
    /// Contenu binaire, laissé en base64.
    Base64(String),
    /// Valeur illisible ou de type inconnu, telle qu'écrite.
    Raw(String),
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, bytes) = match self {
            Self::Text(text) => ("Text", text.len()),
            Self::Uri(text) => ("Uri", text.len()),
            Self::Recur(text) => ("Recur", text.len()),
            Self::Base64(text) => ("Base64", text.len()),
            Self::Raw(text) => ("Raw", text.len()),
            Self::Date(_) => return f.write_str("Date"),
            Self::DateTime(_) => return f.write_str("DateTime"),
            Self::Duration(_) => return f.write_str("Duration"),
            Self::Period(_) => return f.write_str("Period"),
            Self::UtcOffset(_) => return f.write_str("UtcOffset"),
            Self::Integer(_) => return f.write_str("Integer"),
            Self::Float(_) => return f.write_str("Float"),
            Self::Boolean(_) => return f.write_str("Boolean"),
        };
        write!(f, "{name}({bytes} octets)")
    }
}

/// Date et heure d'un agenda : en UTC, ou locale (son fuseau est dans le paramètre `TZID` ; sans
/// lui, l'heure est flottante).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    /// Date et heure telles qu'écrites.
    pub local: civil::DateTime,
    /// Écrite avec `Z`.
    pub utc: bool,
}

/// Durée (RFC 5545 §3.3.6). Semaines et jours sont des jours civils ; le reste, un temps exact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Duration {
    /// Durée négative.
    pub negative: bool,
    /// Semaines.
    pub weeks: u32,
    /// Jours.
    pub days: u32,
    /// Heures.
    pub hours: u32,
    /// Minutes.
    pub minutes: u32,
    /// Secondes.
    pub seconds: u32,
}

/// Période (RFC 5545 §3.3.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Period {
    /// Du début à la fin.
    Range(DateTime, DateTime),
    /// Un début et une durée.
    Lasting(DateTime, Duration),
}

/// Valeur lue ; `strict` est faux si l'écriture s'écarte de la norme sans être ambiguë.
struct Read<T> {
    value: T,
    strict: bool,
}

impl<T> Read<T> {
    fn map<U>(self, map: impl FnOnce(T) -> U) -> Read<U> {
        Read {
            value: map(self.value),
            strict: self.strict,
        }
    }
}

impl Value {
    /// Lit une valeur du type `kind`. Une valeur illisible est gardée telle quelle et signalée.
    pub(crate) fn read(kind: ValueType, raw: &str) -> (Self, Option<DiagnosticKind>) {
        let number = |value: Option<Self>| match value {
            Some(value) => (value, None),
            None => (Self::Raw(raw.into()), Some(DiagnosticKind::InvalidValue)),
        };
        let text = raw.trim_ascii();
        let read = match kind {
            ValueType::Text | ValueType::Uid => return (Self::Text(unescape_text(raw)), None),
            ValueType::Uri | ValueType::CalAddress | ValueType::XmlReference => {
                return (Self::Uri(raw.into()), None)
            }
            ValueType::Recur => return (Self::Recur(raw.into()), None),
            ValueType::Binary => return (Self::Base64(raw.into()), None),
            // Aucune propriété n'emploie une heure sans date : gardée sans être comprise.
            ValueType::Time => return (Self::Raw(raw.into()), None),
            ValueType::Integer => return number(text.parse().ok().map(Self::Integer)),
            ValueType::Float => {
                let float = text.parse().ok().filter(|value: &f64| value.is_finite());
                return number(float.map(Self::Float));
            }
            ValueType::Boolean => {
                let boolean = [("TRUE", true), ("FALSE", false)]
                    .into_iter()
                    .find(|(name, _)| text.eq_ignore_ascii_case(name));
                return number(boolean.map(|(_, value)| Self::Boolean(value)));
            }
            ValueType::Date => read_date_only(text).map(|read| read.map(Self::Date)),
            ValueType::DateTime => read_date_time(text)
                .map(|read| read.map(Self::DateTime))
                .or_else(|| {
                    // Date seule sans `VALUE=DATE` : fréquent, sans ambiguïté.
                    read_date(text).map(|date| Read {
                        value: Self::Date(date),
                        strict: false,
                    })
                }),
            ValueType::Duration => read_duration(text).map(|read| read.map(Self::Duration)),
            ValueType::Period => {
                read_period(text).map(|read| read.map(|value| Self::Period(Box::new(value))))
            }
            ValueType::UtcOffset => read_offset(text).map(|value| Read {
                value: Self::UtcOffset(value),
                strict: true,
            }),
        };
        match read {
            Some(Read { value, strict }) => {
                let anomaly = !strict || text.len() != raw.len();
                (value, anomaly.then_some(DiagnosticKind::InvalidDateValue))
            }
            None => (
                Self::Raw(raw.into()),
                Some(DiagnosticKind::InvalidDateValue),
            ),
        }
    }

    /// Type à déclarer pour cette valeur ; `None` si elle est de type inconnu.
    pub(crate) fn value_type(&self) -> Option<ValueType> {
        Some(match self {
            Self::Text(_) => ValueType::Text,
            Self::Uri(_) => ValueType::Uri,
            Self::Date(_) => ValueType::Date,
            Self::DateTime(_) => ValueType::DateTime,
            Self::Duration(_) => ValueType::Duration,
            Self::Period(_) => ValueType::Period,
            Self::UtcOffset(_) => ValueType::UtcOffset,
            Self::Recur(_) => ValueType::Recur,
            Self::Integer(_) => ValueType::Integer,
            Self::Float(_) => ValueType::Float,
            Self::Boolean(_) => ValueType::Boolean,
            Self::Base64(_) => ValueType::Binary,
            Self::Raw(_) => return None,
        })
    }

    /// Ajoute la forme écrite. `separator` sépare les valeurs de la propriété : une valeur qui ne
    /// s'échappe pas et qui le contient est refusée.
    pub(crate) fn write(
        &self,
        out: &mut String,
        separator: Option<char>,
    ) -> Result<(), DavFormatError> {
        let written = match self {
            Self::Text(text) => {
                escape_text(out, text);
                Ok(())
            }
            Self::Uri(text) | Self::Recur(text) | Self::Base64(text) | Self::Raw(text) => {
                if separator.is_some_and(|separator| text.contains(separator)) {
                    return Err(DavFormatError::Unwritable);
                }
                out.push_str(text);
                Ok(())
            }
            Self::Date(date) => write_date(out, *date),
            Self::DateTime(value) => write_date_time(out, value),
            Self::Duration(value) => write_duration(out, value),
            Self::Period(period) => write_period(out, period),
            Self::UtcOffset(seconds) => write_offset(out, *seconds),
            Self::Integer(value) => write!(out, "{value}"),
            Self::Float(value) if value.is_finite() => write!(out, "{value}"),
            Self::Float(_) => Err(fmt::Error),
            Self::Boolean(value) => out.write_str(if *value { "TRUE" } else { "FALSE" }),
        };
        written.map_err(|_| DavFormatError::Unwritable)
    }
}

/// Lit exactement `N` chiffres en tête et rend le reste.
fn digits<const N: usize>(text: &str) -> Option<(i16, &str)> {
    let (head, tail) = text.split_at_checked(N)?;
    if !head.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some((head.parse().ok()?, tail))
}

fn two_digits(text: &str) -> Option<(i8, &str)> {
    let (value, rest) = digits::<2>(text)?;
    Some((i8::try_from(value).ok()?, rest))
}

fn read_date_prefix(text: &str) -> Option<(civil::Date, &str)> {
    let (year, rest) = digits::<4>(text)?;
    let (month, rest) = two_digits(rest)?;
    let (day, rest) = two_digits(rest)?;
    let date = civil::Date::new(year, month, day).ok()?;
    (year >= 1).then_some((date, rest))
}

fn read_date(text: &str) -> Option<civil::Date> {
    read_date_prefix(text)
        .filter(|(_, rest)| rest.is_empty())
        .map(|(date, _)| date)
}

/// Date annoncée par `VALUE=DATE` ; une heure écrite derrière est ignorée et signalée.
fn read_date_only(text: &str) -> Option<Read<civil::Date>> {
    let (value, rest) = read_date_prefix(text)?;
    let strict = rest.is_empty();
    (strict || read_date_time(text).is_some()).then_some(Read { value, strict })
}

/// `AAAAMMJJTHHMMSS`, avec ou sans `Z` ; secondes absentes ou à 60 tolérées.
fn read_date_time(text: &str) -> Option<Read<DateTime>> {
    let (date, rest) = read_date_prefix(text)?;
    let rest = rest.strip_prefix(['T', 't'])?;
    let (hour, rest) = two_digits(rest)?;
    let (minute, rest) = two_digits(rest)?;
    let (second, rest) = two_digits(rest).map_or((None, rest), |(s, rest)| (Some(s), rest));
    let utc = match rest {
        "" => false,
        "Z" | "z" => true,
        _ => return None,
    };
    let leap = second == Some(60);
    let clock =
        civil::Time::new(hour, minute, if leap { 59 } else { second.unwrap_or(0) }, 0).ok()?;
    Some(Read {
        value: DateTime {
            local: date.to_datetime(clock),
            utc,
        },
        strict: second.is_some() && !leap,
    })
}

/// Unités dans l'ordre, chacune une fois au plus ; un `T` final sans heure (`P1DT`) est toléré.
fn read_duration(text: &str) -> Option<Read<Duration>> {
    let (negative, rest) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let mut rest = rest.strip_prefix(['P', 'p'])?;
    let mut value = Duration {
        negative,
        ..Duration::default()
    };
    let mut in_time = false;
    let mut last_rank = 0;
    // Outlook écrit `P` pour une durée nulle.
    let mut dangling = rest.is_empty();
    while !rest.is_empty() {
        if let Some(time) = rest.strip_prefix(['T', 't']).filter(|_| !in_time) {
            in_time = true;
            dangling = true;
            rest = time;
            continue;
        }
        let length = rest.bytes().take_while(u8::is_ascii_digit).count();
        let (number, tail) = rest.split_at_checked(length)?;
        let mut tail = tail.chars();
        let (rank, field) = match (tail.next()?.to_ascii_uppercase(), in_time) {
            ('W', false) => (1, &mut value.weeks),
            ('D', false) => (2, &mut value.days),
            ('H', true) => (3, &mut value.hours),
            ('M', true) => (4, &mut value.minutes),
            ('S', true) => (5, &mut value.seconds),
            _ => return None,
        };
        if rank <= last_rank {
            return None;
        }
        *field = number.parse().ok()?;
        last_rank = rank;
        dangling = false;
        rest = tail.as_str();
    }
    Some(Read {
        value,
        strict: !dangling,
    })
}

fn read_period(text: &str) -> Option<Read<Period>> {
    let (start, end) = text.split_once('/')?;
    let start = read_date_time(start)?;
    if let Some(duration) = read_duration(end) {
        return Some(Read {
            value: Period::Lasting(start.value, duration.value),
            strict: start.strict && duration.strict,
        });
    }
    let end = read_date_time(end)?;
    Some(Read {
        value: Period::Range(start.value, end.value),
        strict: start.strict && end.strict,
    })
}

/// `+HHMM` ou `-HHMMSS`, moins de 24 heures.
fn read_offset(text: &str) -> Option<i32> {
    let (sign, rest) = match text.split_at_checked(1)? {
        ("+", rest) => (1, rest),
        ("-", rest) => (-1, rest),
        _ => return None,
    };
    let (hours, rest) = digits::<2>(rest)?;
    let (minutes, rest) = digits::<2>(rest)?;
    let (seconds, rest) = if rest.is_empty() {
        (0, rest)
    } else {
        digits::<2>(rest)?
    };
    if !rest.is_empty() || hours > 23 || minutes > 59 || seconds > 59 {
        return None;
    }
    Some(sign * (i32::from(hours) * 3600 + i32::from(minutes) * 60 + i32::from(seconds)))
}

fn write_date(out: &mut String, date: civil::Date) -> fmt::Result {
    if date.year() < 1 {
        return Err(fmt::Error);
    }
    write!(
        out,
        "{:04}{:02}{:02}",
        date.year(),
        date.month(),
        date.day()
    )
}

fn write_date_time(out: &mut String, value: &DateTime) -> fmt::Result {
    write_date(out, value.local.date())?;
    let time = value.local.time();
    write!(
        out,
        "T{:02}{:02}{:02}{}",
        time.hour(),
        time.minute(),
        time.second(),
        if value.utc { "Z" } else { "" }
    )
}

fn write_duration(out: &mut String, value: &Duration) -> fmt::Result {
    out.write_str(if value.negative { "-P" } else { "P" })?;
    let mut empty = true;
    let mut fields = |out: &mut String, fields: &[(u32, char)]| {
        for (number, unit) in fields.iter().filter(|(number, _)| *number != 0) {
            empty = false;
            write!(out, "{number}{unit}")?;
        }
        Ok(())
    };
    fields(out, &[(value.weeks, 'W'), (value.days, 'D')])?;
    if (value.hours, value.minutes, value.seconds) != (0, 0, 0) {
        out.write_char('T')?;
        fields(
            out,
            &[
                (value.hours, 'H'),
                (value.minutes, 'M'),
                (value.seconds, 'S'),
            ],
        )?;
    }
    if empty {
        out.write_str("T0S")?;
    }
    Ok(())
}

fn write_period(out: &mut String, period: &Period) -> fmt::Result {
    match period {
        Period::Range(start, end) => {
            write_date_time(out, start)?;
            out.write_char('/')?;
            write_date_time(out, end)
        }
        Period::Lasting(start, duration) => {
            write_date_time(out, start)?;
            out.write_char('/')?;
            write_duration(out, duration)
        }
    }
}

fn write_offset(out: &mut String, seconds: i32) -> fmt::Result {
    let total = seconds.unsigned_abs();
    if total >= 24 * 3600 {
        return Err(fmt::Error);
    }
    let sign = if seconds < 0 { '-' } else { '+' };
    write!(out, "{sign}{:02}{:02}", total / 3600, total / 60 % 60)?;
    match total % 60 {
        0 => Ok(()),
        rest => write!(out, "{rest:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATE: Option<DiagnosticKind> = Some(DiagnosticKind::InvalidDateValue);

    fn written(value: &Value) -> String {
        let mut out = String::new();
        value.write(&mut out, None).unwrap();
        out
    }

    fn check(kind: ValueType, raw: &str, expected: &str, diagnostic: Option<DiagnosticKind>) {
        let (value, found) = Value::read(kind, raw);
        assert_eq!(written(&value), expected, "{raw}");
        assert_eq!(found, diagnostic, "{raw}");
    }

    fn unreadable(kind: ValueType, raw: &str, diagnostic: DiagnosticKind) {
        let read = Value::read(kind, raw);
        assert_eq!(read, (Value::Raw(raw.into()), Some(diagnostic)), "{raw}");
    }

    #[test]
    fn dates_and_times() {
        check(ValueType::Date, "20240229", "20240229", None);
        check(
            ValueType::DateTime,
            "19980118T230000",
            "19980118T230000",
            None,
        );
        check(
            ValueType::DateTime,
            "19980119T070000Z",
            "19980119T070000Z",
            None,
        );
        check(ValueType::DateTime, "20260101", "20260101", DATE);
        check(
            ValueType::DateTime,
            "20260101T0830",
            "20260101T083000",
            DATE,
        );
        check(
            ValueType::DateTime,
            " 19970630T235960Z",
            "19970630T235959Z",
            DATE,
        );
        check(ValueType::Date, "20260101T000000", "20260101", DATE);
        for raw in [
            "20260229T000000",
            "00000101T000000",
            "20260101T240000",
            "2026-01-01",
            "",
            "20260101T000000+0100",
            "é0260101",
        ] {
            unreadable(ValueType::DateTime, raw, DiagnosticKind::InvalidDateValue);
        }
    }

    #[test]
    fn durations_periods_and_offsets() {
        for raw in ["P15DT5H0M20S", "P7W", "-PT15M", "PT0S", "+P1D"] {
            let (value, diagnostic) = Value::read(ValueType::Duration, raw);
            assert!(matches!(value, Value::Duration(_)) && diagnostic.is_none());
            assert_eq!(Value::read(ValueType::Duration, &written(&value)).0, value);
        }
        for raw in [
            "P15M",
            "15M",
            "PT5",
            "PT5D",
            "P99999999999D",
            "P1D1D",
            "P1D1W",
            "",
        ] {
            unreadable(ValueType::Duration, raw, DiagnosticKind::InvalidDateValue);
        }
        check(ValueType::Duration, "P1DT", "P1D", DATE);
        check(ValueType::Duration, "P", "PT0S", DATE);
        check(ValueType::Duration, "-PT", "-PT0S", DATE);
        for raw in [
            "19970101T180000Z/19970102T070000Z",
            "19970101T180000Z/PT5H30M",
        ] {
            check(ValueType::Period, raw, raw, None);
        }
        unreadable(
            ValueType::Period,
            "19970101T180000Z",
            DiagnosticKind::InvalidDateValue,
        );
        for (raw, seconds) in [("-0500", -18_000), ("+0100", 3_600), ("+005136", 3_096)] {
            assert_eq!(
                Value::read(ValueType::UtcOffset, raw),
                (Value::UtcOffset(seconds), None)
            );
            check(ValueType::UtcOffset, raw, raw, None);
        }
        for raw in ["0100", "+1", "+2400", "+01000", "+0160"] {
            unreadable(ValueType::UtcOffset, raw, DiagnosticKind::InvalidDateValue);
        }
    }

    #[test]
    fn numbers_and_booleans() {
        check(ValueType::Integer, "+5", "5", None);
        check(ValueType::Float, "48.8566", "48.8566", None);
        check(ValueType::Boolean, "true", "TRUE", None);
        for (kind, raw) in [
            (ValueType::Integer, "5.0"),
            (ValueType::Float, "NaN"),
            (ValueType::Boolean, "1"),
        ] {
            unreadable(kind, raw, DiagnosticKind::InvalidValue);
        }
        assert!(Value::Float(f64::INFINITY)
            .write(&mut String::new(), None)
            .is_err());
    }

    #[test]
    fn debug_never_shows_the_text() {
        let value = Value::Text("rendez-vous secret".into());
        assert_eq!(format!("{value:?}"), "Text(18 octets)");
    }
}
