// SPDX-License-Identifier: AGPL-3.0-only

//! Calendrier grégorien en nombres entiers (écrit pour Lyxal).
//!
//! Le calcul des répétitions compare et ajoute des dates par milliers : une date y est un nombre
//! de jours, et une date avec heure un nombre de secondes, comptés depuis le 1ᵉʳ janvier 1970 de
//! la même horloge locale. Conversions de Howard Hinnant (« chrono-Compatible Low-Level Date
//! Algorithms », domaine public).

use jiff::{civil, Timestamp};

pub(crate) const DAY: i64 = 86_400;
pub(crate) const HOUR: i64 = 3_600;

/// Jours de 1970-01-01 à cette date.
pub(crate) fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}

/// Année, mois et jour d'un nombre de jours.
pub(crate) fn date(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day_of_year - (153 * shifted + 2) / 5 + 1)
}

/// Jour de la semaine : 0 pour lundi, 6 pour dimanche.
pub(crate) fn weekday(days: i64) -> i64 {
    (days + 3).rem_euclid(7)
}

/// Nombre de jours d'un mois.
pub(crate) fn month_length(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Secondes d'une date et heure locale.
pub(crate) fn seconds(value: civil::DateTime) -> i64 {
    let days = days(
        value.year().into(),
        value.month().into(),
        value.day().into(),
    );
    days * DAY
        + i64::from(value.hour()) * HOUR
        + i64::from(value.minute()) * 60
        + i64::from(value.second())
}

/// Date et heure locale d'un nombre de secondes, ramenée aux années que `jiff` sait écrire.
pub(crate) fn date_time(seconds: i64) -> civil::DateTime {
    let (year, month, day) = date(seconds.div_euclid(DAY));
    let rest = seconds.rem_euclid(DAY);
    let small = |value: i64| i8::try_from(value).unwrap_or_default();
    i16::try_from(year)
        .ok()
        .and_then(|year| {
            let date = civil::Date::new(year, small(month), small(day)).ok()?;
            let time = civil::Time::new(
                small(rest / HOUR),
                small(rest / 60 % 60),
                small(rest % 60),
                0,
            );
            Some(date.to_datetime(time.ok()?))
        })
        .unwrap_or(if seconds < 0 {
            civil::DateTime::MIN
        } else {
            civil::DateTime::MAX
        })
}

/// Instant d'un nombre de secondes, ramené aux instants que `jiff` sait écrire.
pub(crate) fn timestamp(seconds: i64) -> Timestamp {
    Timestamp::from_second(seconds).unwrap_or(if seconds < 0 {
        Timestamp::MIN
    } else {
        Timestamp::MAX
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agrees_with_jiff_over_five_centuries() {
        let mut expected = civil::date(1750, 1, 1);
        let first = days(1750, 1, 1);
        for day in first..first + 200_000 {
            let (year, month, number) = date(day);
            assert_eq!(days(year, month, number), day);
            assert_eq!(date_time(day * DAY).date(), expected);
            let offset = expected.weekday().to_monday_zero_offset();
            assert_eq!(weekday(day), i64::from(offset));
            assert_eq!(
                month_length(year, month),
                i64::from(expected.days_in_month())
            );
            expected = expected.tomorrow().unwrap();
        }
        let evening = civil::date(1604, 2, 29).at(23, 59, 58, 0);
        assert_eq!(date_time(seconds(evening)), evening);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        assert_eq!(date_time(i64::MAX / 2), civil::DateTime::MAX);
        assert_eq!(date_time(i64::MIN / 2), civil::DateTime::MIN);
        assert_eq!(timestamp(i64::MIN / 2), Timestamp::MIN);
        assert_eq!(timestamp(i64::MAX / 2), Timestamp::MAX);
    }
}
