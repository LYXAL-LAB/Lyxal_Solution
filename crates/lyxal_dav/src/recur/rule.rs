// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'une règle (RFC 5545 §3.3.10, RFC 7529), écrite pour Lyxal.

use crate::{
    civil::{self, DAY},
    ical::{Value, ValueType},
};

/// Valeurs d'un `BYxxx`.
const MAX_VALUES: usize = 366;

/// Fréquence, de la plus longue à la plus courte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Frequency {
    Yearly,
    Monthly,
    Weekly,
    Daily,
    Hourly,
    Minutely,
    Secondly,
}

/// Que faire d'un jour qui n'existe pas dans le mois (RFC 7529 §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Skip {
    Omit,
    Backward,
    Forward,
}

/// Fin écrite dans la règle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Until {
    /// Instant, en secondes (écrit avec `Z`).
    Instant(i64),
    /// Heure locale, en secondes ; une date vaut la dernière seconde de son jour.
    Local(i64),
}

/// Règle lue. Les listes sont triées et sans doublon ; vides si la partie est absente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rule {
    pub(super) frequency: Frequency,
    pub(super) interval: i64,
    pub(super) count: Option<u32>,
    pub(super) until: Option<Until>,
    pub(super) skip: Skip,
    pub(super) week_start: i64,
    pub(super) by_month: Vec<i64>,
    pub(super) by_week: Vec<i64>,
    pub(super) by_year_day: Vec<i64>,
    pub(super) by_month_day: Vec<i64>,
    /// Rang (0 : tous) et jour de la semaine.
    pub(super) by_day: Vec<(i64, i64)>,
    pub(super) by_hour: Vec<i64>,
    pub(super) by_minute: Vec<i64>,
    pub(super) by_second: Vec<i64>,
    pub(super) by_position: Vec<i64>,
}

/// Raison pour laquelle une règle n'est pas développée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuleError {
    /// Partie absente, répétée ou hors limites.
    Invalid,
    /// Calendrier autre que grégorien.
    UnsupportedScale,
}

impl Rule {
    /// Lit une règle. Le booléen est vrai si elle ne s'écarte pas de la norme ; une combinaison
    /// interdite mais claire est lue comme un filtre, ainsi que le font les agendas répandus.
    pub(crate) fn parse(text: &str) -> Result<(Self, bool), RuleError> {
        use RuleError::Invalid;
        let mut rule = Self {
            frequency: Frequency::Yearly,
            interval: 1,
            count: None,
            until: None,
            skip: Skip::Omit,
            week_start: 0,
            by_month: Vec::new(),
            by_week: Vec::new(),
            by_year_day: Vec::new(),
            by_month_day: Vec::new(),
            by_day: Vec::new(),
            by_hour: Vec::new(),
            by_minute: Vec::new(),
            by_second: Vec::new(),
            by_position: Vec::new(),
        };
        // Cherché d'abord : les autres parties se lisent selon ce calendrier (`BYMONTH=5L`).
        let scale = text.split(';').find_map(|part| {
            let (name, value) = part.split_once('=')?;
            name.trim_ascii()
                .eq_ignore_ascii_case("RSCALE")
                .then_some(value.trim_ascii())
        });
        if scale.is_some_and(|scale| !scale.eq_ignore_ascii_case("GREGORIAN")) {
            return Err(RuleError::UnsupportedScale);
        }
        let mut strict = true;
        let mut seen: Vec<String> = Vec::new();
        for part in text.trim_ascii().split(';') {
            if part.trim_ascii().is_empty() {
                continue;
            }
            let (name, value) = part.split_once('=').ok_or(Invalid)?;
            let name = name.trim_ascii().to_ascii_uppercase();
            let value = value.trim_ascii();
            // Assez pour toutes les parties connues : une règle n'en fait pas une longue liste.
            if seen.contains(&name) || seen.len() > 32 {
                return Err(Invalid);
            }
            match name.as_str() {
                "FREQ" => rule.frequency = frequency(value).ok_or(Invalid)?,
                "INTERVAL" => rule.interval = positive(value)?.into(),
                "COUNT" => rule.count = Some(positive(value)?),
                "UNTIL" => rule.until = Some(until(value).ok_or(Invalid)?),
                "WKST" => rule.week_start = weekday(value).ok_or(Invalid)?,
                "BYMONTH" => rule.by_month = numbers(value, 1, 12, false)?,
                "BYWEEKNO" => rule.by_week = numbers(value, 1, 53, true)?,
                "BYYEARDAY" => rule.by_year_day = numbers(value, 1, 366, true)?,
                "BYMONTHDAY" => rule.by_month_day = numbers(value, 1, 31, true)?,
                "BYDAY" => rule.by_day = list(value, numbered_weekday)?,
                "BYHOUR" => rule.by_hour = numbers(value, 0, 23, false)?,
                "BYMINUTE" => rule.by_minute = numbers(value, 0, 59, false)?,
                "BYSECOND" => {
                    // La seconde 60 ne se place pas dans le temps UTC : lue 59, comme une date.
                    rule.by_second = list(value, |text| {
                        number(text, 0, 60, false).map(|second| second.min(59))
                    })?;
                }
                "BYSETPOS" => rule.by_position = numbers(value, 1, 366, true)?,
                "RSCALE" => {}
                "SKIP" => {
                    rule.skip = match value.to_ascii_uppercase().as_str() {
                        "OMIT" => Skip::Omit,
                        "BACKWARD" => Skip::Backward,
                        "FORWARD" => Skip::Forward,
                        _ => return Err(Invalid),
                    }
                }
                _ => strict = false,
            }
            seen.push(name);
        }
        let has = |name: &str| seen.iter().any(|other| other == name);
        if !has("FREQ") {
            return Err(Invalid);
        }
        strict &= !(has("COUNT") && has("UNTIL")) && (scale.is_some() || !has("SKIP"));
        strict &= rule.drop_ranks_outside_months_and_years();
        let yearly = rule.frequency == Frequency::Yearly;
        let sub_daily = rule.frequency >= Frequency::Hourly;
        strict &= yearly || rule.by_week.is_empty();
        strict &= yearly || sub_daily || rule.by_year_day.is_empty();
        strict &= rule.frequency != Frequency::Weekly || rule.by_month_day.is_empty();
        Ok((rule, strict))
    }

    /// Un rang (`2MO`) n'a de sens que dans un mois ou une année sans `BYWEEKNO` ; ailleurs, le
    /// jour seul compte. Rend faux si un rang a été écarté.
    fn drop_ranks_outside_months_and_years(&mut self) -> bool {
        let ranked = match self.frequency {
            Frequency::Yearly => self.by_week.is_empty(),
            Frequency::Monthly => true,
            _ => false,
        };
        if ranked || self.by_day.iter().all(|(rank, _)| *rank == 0) {
            return true;
        }
        for (rank, _) in &mut self.by_day {
            *rank = 0;
        }
        self.by_day.sort_unstable();
        self.by_day.dedup();
        false
    }

    /// Règle sans `COUNT` ni `UNTIL`.
    pub(crate) fn is_endless(&self) -> bool {
        self.count.is_none() && self.until.is_none()
    }

    /// Règle d'une série dont le début est sans heure (`date_only`) ou sans fuseau (`floating`).
    ///
    /// Sans heure, `BYHOUR`, `BYMINUTE` et `BYSECOND` sont ignorés (RFC 5545 §3.3.10) ; `None` si
    /// la règle se répète plus souvent que chaque jour. Sans fuseau, un `UNTIL` en UTC se compare
    /// à l'heure d'horloge, `doubt` secondes plus tard : la série ne dépend pas de qui la lit.
    pub(super) fn for_start(mut self, date_only: bool, floating: bool, doubt: i64) -> Option<Self> {
        if date_only {
            if self.frequency >= Frequency::Hourly {
                return None;
            }
            self.by_hour.clear();
            self.by_minute.clear();
            self.by_second.clear();
        }
        if let (true, Some(Until::Instant(at))) = (floating, self.until) {
            self.until = Some(Until::Local(at + doubt));
        }
        Some(self)
    }
}

fn frequency(text: &str) -> Option<Frequency> {
    Some(match text.to_ascii_uppercase().as_str() {
        "YEARLY" => Frequency::Yearly,
        "MONTHLY" => Frequency::Monthly,
        "WEEKLY" => Frequency::Weekly,
        "DAILY" => Frequency::Daily,
        "HOURLY" => Frequency::Hourly,
        "MINUTELY" => Frequency::Minutely,
        "SECONDLY" => Frequency::Secondly,
        _ => return None,
    })
}

fn positive(text: &str) -> Result<u32, RuleError> {
    text.parse()
        .ok()
        .filter(|number| *number > 0)
        .ok_or(RuleError::Invalid)
}

fn until(text: &str) -> Option<Until> {
    Some(match Value::read(ValueType::DateTime, text).0 {
        Value::Date(date) => {
            let midnight = date.to_datetime(jiff::civil::Time::midnight());
            Until::Local(civil::seconds(midnight) + DAY - 1)
        }
        Value::DateTime(value) if value.utc => Until::Instant(civil::seconds(value.local)),
        Value::DateTime(value) => Until::Local(civil::seconds(value.local)),
        _ => return None,
    })
}

fn weekday(text: &str) -> Option<i64> {
    ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
        .iter()
        .position(|name| text.eq_ignore_ascii_case(name))
        .and_then(|index| i64::try_from(index).ok())
}

fn numbered_weekday(text: &str) -> Option<(i64, i64)> {
    let (rank, day) = text.split_at_checked(text.len().checked_sub(2)?)?;
    let rank = if rank.is_empty() {
        0
    } else {
        number(rank, 1, 53, true)?
    };
    Some((rank, weekday(day)?))
}

fn number(text: &str, min: i64, max: i64, negative: bool) -> Option<i64> {
    let value: i64 = text.parse().ok()?;
    let size = if negative {
        value.checked_abs()?
    } else {
        value
    };
    (min..=max).contains(&size).then_some(value)
}

fn numbers(text: &str, min: i64, max: i64, negative: bool) -> Result<Vec<i64>, RuleError> {
    list(text, |item| number(item, min, max, negative))
}

fn list<T: Ord>(text: &str, read: impl Fn(&str) -> Option<T>) -> Result<Vec<T>, RuleError> {
    let mut values = Vec::new();
    for item in text.split(',') {
        if values.len() == MAX_VALUES {
            return Err(RuleError::Invalid);
        }
        values.push(read(item.trim_ascii()).ok_or(RuleError::Invalid)?);
    }
    values.sort_unstable();
    values.dedup();
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_out_of_range_refuse_the_rule() {
        for text in [
            "",
            "INTERVAL=2",
            "FREQ=DAILY;INTERVAL=0",
            "FREQ=DAILY;COUNT=0",
            "FREQ=DAILY;COUNT=-1",
            "FREQ=DAILY;UNTIL=demain",
            "FREQ=DAILY;BYHOUR=24",
            "FREQ=DAILY;BYSECOND=61",
            "FREQ=YEARLY;BYMONTH=13",
            "FREQ=YEARLY;BYMONTH=5L",
            "FREQ=YEARLY;BYDAY=0MO",
            "FREQ=YEARLY;BYDAY=54MO",
            "FREQ=YEARLY;BYDAY=é",
            "FREQ=YEARLY;BYSETPOS=0",
            "FREQ=YEARLY;BYDAY=",
            "FREQ=FORTNIGHTLY",
            "FREQ=DAILY;FREQ=DAILY",
            "FREQ=DAILY;DAILY",
            "FREQ=DAILY;INTERVAL=99999999999",
            "FREQ=YEARLY;BYSETPOS=-9223372036854775808",
            "FREQ=YEARLY;BYDAY=-9223372036854775808MO",
        ] {
            assert_eq!(Rule::parse(text), Err(RuleError::Invalid), "{text}");
        }
        let long = format!("FREQ=DAILY;BYHOUR={}", vec!["1"; 367].join(","));
        assert_eq!(Rule::parse(&long), Err(RuleError::Invalid));
        assert_eq!(
            Rule::parse("FREQ=YEARLY;BYMONTH=5L;RSCALE=HEBREW"),
            Err(RuleError::UnsupportedScale)
        );
    }

    #[test]
    fn unusual_but_clear_rules_are_read_and_noticed() {
        for (text, strict) in [
            ("freq=weekly;byday=mo,+1tu;", false),
            ("FREQ=WEEKLY;BYDAY=TU,MO", true),
            ("FREQ=DAILY;COUNT=2;UNTIL=20260101", false),
            ("FREQ=MONTHLY;BYYEARDAY=3", false),
            ("FREQ=HOURLY;BYYEARDAY=3", true),
            ("FREQ=WEEKLY;BYMONTHDAY=3", false),
            ("FREQ=DAILY;X-TRUC=1", false),
            ("FREQ=MONTHLY;SKIP=BACKWARD", false),
            ("RSCALE=GREGORIAN;FREQ=MONTHLY;SKIP=BACKWARD", true),
            ("FREQ=YEARLY;BYWEEKNO=2;BYDAY=1MO", false),
        ] {
            assert_eq!(Rule::parse(text).unwrap().1, strict, "{text}");
        }
        let rule = Rule::parse("FREQ=WEEKLY;BYDAY=1TU,MO,TU").unwrap().0;
        assert_eq!(rule.by_day, [(0, 0), (0, 1)]);
    }
}
