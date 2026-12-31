// SPDX-License-Identifier: AGPL-3.0-only

//! Dates d'une carte, éventuellement incomplètes : forme courte de la 4.0 (RFC 6350 §4.3) et forme
//! à tirets de la 3.0 (RFC 2426 §4, ISO 8601). Écrit pour Lyxal.

/// Date, éventuellement sans année, sans mois ou sans jour, et heure éventuelle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PartialDate {
    pub(crate) year: Option<i16>,
    pub(crate) month: Option<i8>,
    pub(crate) day: Option<i8>,
    time: Option<Time>,
}

/// Heure éventuellement tronquée.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Time {
    /// Parties absentes en tête : `-2200` en a une, `--00` deux.
    missing: usize,
    /// Parties écrites, deux chiffres chacune.
    parts: Vec<String>,
    /// `Z`, `+hh`, `-hhmm`…, ou rien.
    zone: String,
}

/// Lit `length` chiffres en tête.
fn digits(text: &str, length: usize) -> Option<(&str, &str)> {
    let (head, rest) = text.split_at_checked(length)?;
    head.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then_some((head, rest))
}

impl PartialDate {
    /// `None` si le texte n'a aucune des formes permises, ou nomme un jour qui n'existe pas.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let (date, time) = match text.find(['T', 't', ' ']) {
            Some(at) => (text.get(..at)?, Some(text.get(at + 1..)?)),
            None => (text, None),
        };
        let (year, month, day) = match date.strip_prefix("--") {
            Some(rest) => match rest.strip_prefix('-') {
                Some(day) => (None, None, Some(day)),
                None => {
                    let (month, day) = digits(rest, 2)?;
                    let day = day.strip_prefix('-').unwrap_or(day);
                    (None, Some(month), (!day.is_empty()).then_some(day))
                }
            },
            None if date.is_empty() => (None, None, None),
            None => {
                let (year, rest) = digits(date, 4)?;
                match rest.strip_prefix('-') {
                    Some(rest) => match rest.split_once('-') {
                        Some((month, day)) => (Some(year), Some(month), Some(day)),
                        None => (Some(year), Some(rest), None),
                    },
                    None if rest.is_empty() => (Some(year), None, None),
                    None => {
                        let (month, day) = digits(rest, 2)?;
                        (Some(year), Some(month), Some(day))
                    }
                }
            }
        };
        let two = |text: &str| {
            let (number, rest) = digits(text, 2)?;
            rest.is_empty().then(|| number.parse::<i8>().ok())?
        };
        let date = Self {
            year: year.map(str::parse).transpose().ok()?,
            month: optional(month, two)?,
            day: optional(day, two)?,
            time: optional(time, Time::parse)?,
        };
        // Une année absente laisse passer le 29 février.
        let exists = jiff::civil::Date::new(
            date.year.unwrap_or(2000),
            date.month.unwrap_or(1),
            date.day.unwrap_or(1),
        );
        let empty = date.year.or(date.month.map(i16::from)).is_none()
            && date.day.is_none()
            && date.time.is_none();
        (exists.is_ok() && !empty).then_some(date)
    }

    /// Jour et mois connus, sans année.
    pub(super) fn is_yearless(&self) -> bool {
        self.year.is_none() && self.month.is_some() && self.day.is_some()
    }

    pub(crate) fn has_time(&self) -> bool {
        self.time.is_some()
    }

    /// Date sans heure.
    pub(crate) fn from_parts(year: Option<i16>, month: Option<i8>, day: Option<i8>) -> Self {
        Self {
            year,
            month,
            day,
            time: None,
        }
    }

    /// Instant en UTC (`1995-10-31T22:27:10Z`) d'une date et d'une heure complètes, décalage
    /// compris ; `None` pour toute autre.
    pub(crate) fn utc(&self) -> Option<String> {
        let time = self.time.as_ref()?;
        let [hour, minute, second] = time.parts.as_slice() else {
            return None;
        };
        let number = |text: &str| text.parse::<i8>().ok();
        let date = jiff::civil::Date::new(self.year?, self.month?, self.day?).ok()?;
        let at = jiff::civil::Time::new(number(hour)?, number(minute)?, number(second)?, 0).ok()?;
        let offset = if time.zone == "Z" {
            0
        } else {
            let sign = if time.zone.starts_with('-') { -1 } else { 1 };
            let (hours, minutes) = time.zone.get(1..)?.split_at_checked(2)?;
            let minutes = if minutes.is_empty() { "0" } else { minutes };
            sign * (i32::from(number(hours)?) * 3600 + i32::from(number(minutes)?) * 60)
        };
        let offset = jiff::tz::Offset::from_seconds(offset).ok()?;
        let instant = offset.to_timestamp(date.to_datetime(at)).ok()?;
        let utc = jiff::tz::Offset::UTC.to_datetime(instant);
        // Hors de quatre chiffres, l'année n'a pas d'écriture commune aux deux formats.
        (0..=9999)
            .contains(&utc.year())
            .then(|| format!("{}Z", utc.strftime("%Y-%m-%dT%H:%M:%S")))
    }

    /// Forme courte, seule permise en 4.0.
    pub(crate) fn basic(&self) -> String {
        let two = |number: Option<i8>| number.map_or(String::new(), |n| format!("{n:02}"));
        let mut text = match (self.year, self.month, self.day) {
            (Some(year), Some(month), None) if self.time.is_none() => {
                format!("{year:04}-{month:02}")
            }
            (Some(year), month, day) => format!("{year:04}{}{}", two(month), two(day)),
            (None, Some(month), day) => format!("--{month:02}{}", two(day)),
            (None, None, Some(day)) => format!("---{day:02}"),
            (None, None, None) => String::new(),
        };
        if let Some(time) = &self.time {
            text.push('T');
            text.push_str(&"-".repeat(time.missing));
            text.push_str(&time.parts.concat());
            text.push_str(&time.zone);
        }
        text
    }

    /// Forme à tirets de la 3.0. `None` pour une date ou une heure incomplète : la 3.0 n'en a pas.
    pub(crate) fn extended(&self) -> Option<String> {
        let mut text = format!("{:04}-{:02}-{:02}", self.year?, self.month?, self.day?);
        if let Some(time) = &self.time {
            if time.missing > 0 {
                return None;
            }
            text.push('T');
            text.push_str(&time.parts.join(":"));
            text.push_str(&extended_offset(&time.zone));
        }
        Some(text)
    }
}

/// Applique une lecture à une partie présente ; `None` si elle échoue.
fn optional<T, U>(part: Option<T>, read: impl FnOnce(T) -> Option<U>) -> Option<Option<U>> {
    match part {
        Some(part) => read(part).map(Some),
        None => Some(None),
    }
}

impl Time {
    fn parse(text: &str) -> Option<Self> {
        let rest = text.trim_start_matches('-');
        let missing = text.len() - rest.len();
        let clock = rest.find(['Z', 'z', '+', '-']).unwrap_or(rest.len());
        let (clock, zone) = rest.split_at_checked(clock)?;
        // Les fractions de seconde de la 3.0 n'existent plus en 4.0.
        let clock = clock.split(['.', ',']).next()?.replace(':', "");
        let mut parts = Vec::new();
        let mut rest = clock.as_str();
        while !rest.is_empty() {
            let (part, tail) = digits(rest, 2)?;
            // 24 h existe dans l'ISO 8601, 60 s pour une seconde intercalaire.
            let limit = if missing + parts.len() == 0 { 24 } else { 60 };
            if part.parse::<u8>().ok()? > limit {
                return None;
            }
            parts.push(part.to_string());
            rest = tail;
        }
        ((1..=3).contains(&(missing + parts.len())) && !parts.is_empty()).then_some(())?;
        Some(Self {
            missing,
            parts,
            zone: if zone.is_empty() {
                String::new()
            } else {
                basic_offset(zone)?
            },
        })
    }
}

/// Décalage en forme courte : `Z`, `+hh`, `+hhmm`. `None` s'il est illisible.
pub(crate) fn basic_offset(text: &str) -> Option<String> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("Z") {
        return Some("Z".into());
    }
    let numbers = text.strip_prefix(['+', '-'])?;
    let compact = numbers.replace(':', "");
    let valid = matches!(compact.len(), 2 | 4)
        && compact.bytes().all(|byte| byte.is_ascii_digit())
        && (numbers.len() == compact.len() || numbers.get(2..).is_some_and(is_minutes));
    let sign = if text.starts_with('-') { '-' } else { '+' };
    valid.then(|| format!("{sign}{compact}"))
}

/// `:mm`
fn is_minutes(text: &str) -> bool {
    text.len() == 3 && text.starts_with(':')
}

/// Décalage en forme longue (`+hh:mm`), depuis sa forme courte.
pub(super) fn extended_offset(basic: &str) -> String {
    match basic.split_at_checked(3) {
        Some((hours, minutes)) if minutes.len() == 2 => format!("{hours}:{minutes}"),
        _ => basic.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exemples de la RFC 6350 §4.3.1 à §4.3.5.
    #[test]
    fn every_form_of_the_standard_is_read_and_written_back() {
        for text in [
            "19850412",
            "1985-04",
            "1985",
            "--0412",
            "---12",
            "19961022T140000",
            "--1022T1400",
            "---22T14",
            "T102200",
            "T1022",
            "T10",
            "T-2200",
            "T--00",
            "T102200Z",
            "T102200-0800",
            "19961022T140000Z",
            "19961022T140000-05",
            "19961022T140000-0500",
            "--0229",
        ] {
            assert_eq!(PartialDate::parse(text).unwrap().basic(), text);
        }
    }

    #[test]
    fn the_long_form_is_read_and_written_for_complete_dates_only() {
        for (long, short) in [
            ("1996-04-15", "19960415"),
            ("1953-10-15T23:10:00Z", "19531015T231000Z"),
            ("1987-09-27T08:30:00-06:00", "19870927T083000-0600"),
        ] {
            let date = PartialDate::parse(long).unwrap();
            assert_eq!(date.basic(), short);
            assert_eq!(date.extended().unwrap(), long);
        }
        let date = PartialDate::parse("1995-10-31T22:27:10.123Z").unwrap();
        assert_eq!(date.basic(), "19951031T222710Z");
        assert_eq!(PartialDate::parse("--04-12").unwrap().basic(), "--0412");
        for text in ["--0412", "1985", "1985-04", "19850412T-2200"] {
            assert_eq!(PartialDate::parse(text).unwrap().extended(), None);
        }
    }

    #[test]
    fn other_texts_are_not_dates() {
        for text in [
            "",
            "circa 1800",
            "19850231",
            "1985-13-01",
            "19851",
            "--13",
            "19850412T25",
            "19850412T",
            "T",
            "198504120",
            "1985-04-12-01",
            "é985",
            "19850412T10+1",
        ] {
            assert_eq!(PartialDate::parse(text), None, "{text}");
        }
    }

    #[test]
    fn offsets_have_two_forms() {
        assert_eq!(basic_offset("-05:00").unwrap(), "-0500");
        assert_eq!(basic_offset("+05").unwrap(), "+05");
        assert_eq!(extended_offset("-0500"), "-05:00");
        assert_eq!(extended_offset("+05"), "+05");
        for text in ["0500", "-5", "-05:0", "Europe/Paris", "-0:500"] {
            assert_eq!(basic_offset(text), None, "{text}");
        }
    }
}
