//! Heure UTC des mécanismes d'authentification : secondes Unix du système, date civile
//! (calendrier grégorien proleptique, algorithme de H. Hinnant) pour la date d'une signature AWS,
//! l'en-tête `Date` d'une signature HTTP et l'échéance d'un jeton d'installation GitHub, sans
//! dépendance de date.

use std::time::{SystemTime, UNIX_EPOCH};

/// Secondes Unix de l'horloge du système (0 si l'horloge est avant 1970).
pub(crate) fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Date civile `(année, mois, jour)` du jour `days` compté depuis le 1970-01-01.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    // Bornés par construction : mois 1 à 12, jour 1 à 31
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

/// Jour compté depuis le 1970-01-01 de la date civile `(année, mois, jour)`.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Horodatage compact `AAAAMMJJTHHMMSSZ` (signature AWS) de `unix` secondes.
pub(crate) fn compact_utc(unix: i64) -> String {
    let (year, month, day) = civil_from_days(unix.div_euclid(86_400));
    let seconds = unix.rem_euclid(86_400);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    )
}

/// Date HTTP (`IMF-fixdate` de la RFC 9110 : `Sun, 06 Nov 1994 08:49:37 GMT`) de `unix`
/// secondes, pour l'en-tête `Date` d'une requête signée.
pub(crate) fn http_date(unix: i64) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let days = unix.div_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let seconds = unix.rem_euclid(86_400);
    // Le 1970-01-01 est un jeudi ; indices bornés par construction (0 à 6, 0 à 11)
    let weekday = DAYS[usize::try_from(days.rem_euclid(7)).unwrap_or(0)];
    let month = MONTHS[usize::try_from(month.saturating_sub(1)).unwrap_or(0) % 12];
    format!(
        "{weekday}, {day:02} {month} {year:04} {:02}:{:02}:{:02} GMT",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    )
}

/// Secondes Unix d'un horodatage RFC 3339 en UTC `AAAA-MM-JJTHH:MM:SSZ` (fraction de seconde
/// permise, ignorée) ; toute autre forme : `None`.
pub(crate) fn parse_utc(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let digits = |range: std::ops::Range<usize>| -> Option<i64> {
        let part = text.get(range)?;
        part.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    };
    let shape = bytes.len() >= 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && matches!(bytes[10], b'T' | b't')
        && bytes[13] == b':'
        && bytes[16] == b':'
        && matches!(bytes.last(), Some(b'Z' | b'z'));
    if !shape {
        return None;
    }
    // Tranche vérifiée : un caractère multi-octet peut chevaucher l'octet 19
    let fraction = text.get(19..text.len() - 1)?;
    if !(fraction.is_empty()
        || (fraction.len() > 1
            && fraction.starts_with('.')
            && fraction[1..].bytes().all(|b| b.is_ascii_digit())))
    {
        return None;
    }
    let (year, month, day) = (digits(0..4)?, digits(5..7)?, digits(8..10)?);
    let (hour, minute, second) = (digits(11..13)?, digits(14..16)?, digits(17..19)?);
    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second < 61;
    valid.then(|| days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip() {
        assert_eq!(compact_utc(0), "19700101T000000Z");
        // Vecteur de la suite d'essais SigV4 d'AWS
        assert_eq!(compact_utc(1_440_938_160), "20150830T123600Z");
        assert_eq!(compact_utc(951_825_600), "20000229T120000Z");
        // Exemples de la RFC 9110 §5.6.7 et du brouillon « HTTP Signatures » (annexe C)
        assert_eq!(http_date(784_111_777), "Sun, 06 Nov 1994 08:49:37 GMT");
        assert_eq!(http_date(1_388_957_500), "Sun, 05 Jan 2014 21:31:40 GMT");
        assert_eq!(http_date(0), "Thu, 01 Jan 1970 00:00:00 GMT");
        assert_eq!(http_date(951_825_600), "Tue, 29 Feb 2000 12:00:00 GMT");
        assert_eq!(parse_utc("2015-08-30T12:36:00Z"), Some(1_440_938_160));
        assert_eq!(parse_utc("2000-02-29T12:00:00.250Z"), Some(951_825_600));
        for refused in [
            "",
            "2015-08-30 12:36:00Z",
            "2015-08-30T12:36:00+02:00",
            "2026-12-05T12:34:5éZ",
            "2015-13-30T12:36:00Z",
            "2015-08-30T12:36:00.Z",
            "2015-08-3aT12:36:00Z",
        ] {
            assert_eq!(parse_utc(refused), None, "{refused}");
        }
        for unix in [0, 86_399, 1_700_000_000, 4_102_444_800] {
            let text = compact_utc(unix);
            let rfc = format!(
                "{}-{}-{}T{}:{}:{}Z",
                &text[0..4],
                &text[4..6],
                &text[6..8],
                &text[9..11],
                &text[11..13],
                &text[13..15]
            );
            assert_eq!(parse_utc(&rfc), Some(unix));
        }
    }
}
