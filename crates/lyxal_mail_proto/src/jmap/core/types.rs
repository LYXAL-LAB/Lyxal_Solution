// SPDX-License-Identifier: AGPL-3.0-only

//! Types de données de RFC 8620 §1.2 à §1.4 : identifiants, entiers, dates.

use std::fmt;

use serde::{Serialize, Serializer};
use time::{Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

/// Longueur maximale d'un identifiant.
pub const MAX_ID_BYTES: usize = 255;
/// Plus grand entier exact en JSON : 2^53 − 1.
pub const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// Identifiant (`Id`) : 1 à 255 caractères parmi `A-Z a-z 0-9 - _`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct Id(String);

impl Id {
    /// Identifiant contrôlé ; `None` hors de l'alphabet ou de la longueur permise.
    pub fn new(value: impl Into<String>) -> Option<Self> {
        let value = value.into();
        let valid = (1..=MAX_ID_BYTES).contains(&value.len())
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
        valid.then_some(Self(value))
    }

    /// Texte de l'identifiant.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Texte de l'identifiant, rendu.
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Identifiant d'un objet, ou de celui qu'une création de la même requête a produit (`#k1`,
/// RFC 8620 §5.3).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum IdRef {
    /// Objet existant.
    Id(Id),
    /// Identifiant de création, sans son `#`.
    Created(Id),
}

impl IdRef {
    /// Référence contrôlée ; `None` si l'identifiant est mal formé.
    pub fn new(value: &str) -> Option<Self> {
        match value.strip_prefix('#') {
            Some(creation) => Id::new(creation).map(Self::Created),
            None => Id::new(value).map(Self::Id),
        }
    }
}

impl fmt::Display for IdRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(id) => write!(f, "{id}"),
            Self::Created(id) => write!(f, "#{id}"),
        }
    }
}

/// Date avec son décalage horaire (`Date`, RFC 8620 §1.4) : RFC 3339 en majuscules, fraction de
/// seconde absente quand elle est nulle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Date(OffsetDateTime);

impl Date {
    /// Date à écrire ; `None` hors des années 0 à 9999. Un décalage qui n'est pas un nombre
    /// entier de minutes est ramené à UTC.
    pub fn new(date: OffsetDateTime) -> Option<Self> {
        let date = if date.offset().seconds_past_minute() == 0 {
            date
        } else {
            date.checked_to_offset(UtcOffset::UTC)?
        };
        (0..=9_999).contains(&date.year()).then_some(Self(date))
    }

    /// Lit une date.
    pub fn parse(text: &str) -> Option<Self> {
        parse_date(text).and_then(Self::new)
    }

    /// Instant et décalage.
    pub fn get(self) -> OffsetDateTime {
        self.0
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let date = self.0;
        write_instant(f, date)?;
        let minutes = date.offset().whole_minutes();
        if minutes == 0 {
            return f.write_str("Z");
        }
        let sign = if minutes < 0 { '-' } else { '+' };
        let minutes = minutes.unsigned_abs();
        write!(f, "{sign}{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

/// Instant en UTC (`UTCDate`, RFC 8620 §1.4) : même forme que [`Date`], terminée par `Z`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UtcDate(OffsetDateTime);

impl UtcDate {
    /// Instant à écrire ; `None` hors des années 0 à 9999.
    pub fn new(date: OffsetDateTime) -> Option<Self> {
        let date = date.checked_to_offset(UtcOffset::UTC)?;
        (0..=9_999).contains(&date.year()).then_some(Self(date))
    }

    /// Lit un instant : le décalage doit être écrit `Z`.
    pub fn parse(text: &str) -> Option<Self> {
        text.ends_with('Z')
            .then(|| parse_date(text))?
            .and_then(Self::new)
    }

    /// Instant, en UTC.
    pub fn get(self) -> OffsetDateTime {
        self.0
    }
}

impl fmt::Display for UtcDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_instant(f, self.0)?;
        f.write_str("Z")
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl Serialize for UtcDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

fn write_instant(f: &mut fmt::Formatter<'_>, date: OffsetDateTime) -> fmt::Result {
    write!(
        f,
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        date.year(),
        u8::from(date.month()),
        date.day(),
        date.hour(),
        date.minute(),
        date.second()
    )?;
    let nanosecond = date.nanosecond();
    if nanosecond == 0 {
        return Ok(());
    }
    let digits = format!("{nanosecond:09}");
    write!(f, ".{}", digits.trim_end_matches('0'))
}

/// Lecture stricte de `AAAA-MM-JJTHH:MM:SS[.fraction](Z|±HH:MM)`. Une fraction au-delà de la
/// nanoseconde est tronquée.
fn parse_date(text: &str) -> Option<OffsetDateTime> {
    let (day, rest) = text.split_once('T')?;
    let [year, month, day] = numbers(day, '-', [4, 2, 2])?;
    let (clock, offset) = match rest.strip_suffix('Z') {
        Some(clock) => (clock, UtcOffset::UTC),
        None => {
            let at = rest.rfind(['+', '-'])?;
            let (clock, offset) = rest.split_at_checked(at)?;
            let sign = if offset.starts_with('-') { -1 } else { 1 };
            let [hours, minutes] = numbers(offset.get(1..)?, ':', [2, 2])?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            let seconds = sign * i32::try_from(hours * 3_600 + minutes * 60).ok()?;
            (clock, UtcOffset::from_whole_seconds(seconds).ok()?)
        }
    };
    let (clock, nanosecond) = match clock.split_once('.') {
        None => (clock, 0),
        Some((clock, fraction)) => {
            let digits = !fraction.is_empty() && fraction.bytes().all(|byte| byte.is_ascii_digit());
            if !digits || fraction.bytes().all(|byte| byte == b'0') {
                return None;
            }
            let nanosecond = fraction
                .bytes()
                .chain(std::iter::repeat(b'0'))
                .take(9)
                .fold(0, |value, digit| value * 10 + u32::from(digit - b'0'));
            (clock, nanosecond)
        }
    };
    let [hour, minute, second] = numbers(clock, ':', [2, 2, 2])?;
    let small = |value: u32| u8::try_from(value).ok();
    let date = time::Date::from_calendar_date(
        i32::try_from(year).ok()?,
        Month::try_from(small(month)?).ok()?,
        small(day)?,
    )
    .ok()?;
    let time =
        Time::from_hms_nano(small(hour)?, small(minute)?, small(second)?, nanosecond).ok()?;
    Some(PrimitiveDateTime::new(date, time).assume_offset(offset))
}

/// `N` nombres décimaux de largeur fixe séparés par `separator`.
fn numbers<const N: usize>(text: &str, separator: char, widths: [usize; N]) -> Option<[u32; N]> {
    let mut values = [0; N];
    let mut parts = text.split(separator);
    for (value, width) in values.iter_mut().zip(widths) {
        let part = parts.next()?;
        if part.len() != width || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        *value = part.parse().ok()?;
    }
    parts.next().is_none().then_some(values)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn controle_les_identifiants() {
        assert!(Id::new("aZ0-_").is_some());
        assert!(Id::new("a".repeat(255)).is_some());
        for bad in ["", "a b", "é", "a.b", "#a", &"a".repeat(256)] {
            assert!(Id::new(bad).is_none(), "{bad}");
        }
        assert_eq!(
            IdRef::new("#k1"),
            Some(IdRef::Created(Id::new("k1").unwrap()))
        );
        assert_eq!(IdRef::new("k1"), Some(IdRef::Id(Id::new("k1").unwrap())));
        assert_eq!(IdRef::new("#"), None);
        assert_eq!(IdRef::new("##a"), None);
        assert_eq!(IdRef::new("#k1").unwrap().to_string(), "#k1");
    }

    #[test]
    fn lit_et_ecrit_les_dates_de_la_rfc() {
        // RFC 8620 §1.4
        let date = Date::parse("2014-10-30T14:12:00+08:00").unwrap();
        assert_eq!(date.get(), datetime!(2014-10-30 14:12 +8));
        assert_eq!(date.to_string(), "2014-10-30T14:12:00+08:00");
        let utc = UtcDate::parse("2014-10-30T06:12:00Z").unwrap();
        assert_eq!(utc.get(), date.get());
        assert_eq!(utc.to_string(), "2014-10-30T06:12:00Z");
        assert_eq!(
            UtcDate::new(date.get()).unwrap().to_string(),
            "2014-10-30T06:12:00Z"
        );
        assert_eq!(
            Date::parse("2014-10-30T14:12:00-00:30")
                .unwrap()
                .to_string(),
            "2014-10-30T14:12:00-00:30"
        );
        assert_eq!(
            UtcDate::parse("2014-10-30T06:12:00.120Z")
                .unwrap()
                .to_string(),
            "2014-10-30T06:12:00.12Z"
        );
    }

    #[test]
    fn refuse_les_dates_mal_ecrites() {
        for bad in [
            "",
            "2014-10-30",
            "2014-10-30t14:12:00Z",
            "2014-10-30T14:12:00z",
            "2014-10-30T14:12:00.000Z",
            "2014-10-30T14:12:00.Z",
            "2014-10-30T14:12Z",
            "2014-02-30T14:12:00Z",
            "2014-10-30T24:00:00Z",
            "2014-10-30T14:12:00",
            "2014-10-30T14:12:00+0800",
            "2014-10-30T14:12:00+24:00",
            "+2014-10-30T14:12:00Z",
            "2014-1-030T14:12:00Z",
            "2014-10-30T14:12:00é",
        ] {
            assert!(Date::parse(bad).is_none(), "{bad}");
        }
        assert!(UtcDate::parse("2014-10-30T14:12:00+00:00").is_none());
    }

    #[test]
    fn ne_sort_pas_des_annees_ecrites() {
        assert!(UtcDate::new(datetime!(9999-12-31 23:00 -5)).is_none());
        assert!(UtcDate::new(datetime!(-0001-01-01 0:00 UTC)).is_none());
        assert!(Date::parse("0000-01-01T00:00:00+23:59").is_some());
    }
}
