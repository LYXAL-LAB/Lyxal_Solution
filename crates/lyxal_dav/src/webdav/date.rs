// SPDX-License-Identifier: AGPL-3.0-only

//! Dates des en-têtes HTTP (RFC 9110 §5.6.7 ; écrit pour Lyxal).

use jiff::{
    civil::DateTime,
    fmt::{rfc2822::DateTimePrinter, strtime},
    tz::TimeZone,
    Timestamp,
};

/// Lit l'une des trois formes admises, toujours en temps universel ; `None` pour toute autre.
pub(super) fn parse(text: &str) -> Option<Timestamp> {
    const FORMS: [&str; 3] = [
        "%a, %d %b %Y %H:%M:%S GMT",
        // Anciennes : RFC 850, puis `asctime`.
        "%A, %d-%b-%y %H:%M:%S GMT",
        "%a %b %e %H:%M:%S %Y",
    ];
    let text = text.trim();
    let read = |form| strtime::parse(form, text).and_then(|date| date.to_datetime());
    let date: DateTime = FORMS.iter().find_map(|form| read(form).ok())?;
    Some(date.to_zoned(TimeZone::UTC).ok()?.timestamp())
}

/// Écrit la forme préférée ; `None` hors des années qu'elle admet.
pub(super) fn format(date: Timestamp) -> Option<String> {
    DateTimePrinter::new()
        .timestamp_to_rfc9110_string(&date)
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_forms_are_read_and_the_first_is_written() {
        let date = Timestamp::from_second(784_111_777).unwrap();
        for text in [
            "Sun, 06 Nov 1994 08:49:37 GMT",
            "Sunday, 06-Nov-94 08:49:37 GMT",
            "Sun Nov  6 08:49:37 1994",
        ] {
            assert_eq!(parse(text), Some(date), "{text}");
        }
        assert_eq!(format(date).unwrap(), "Sun, 06 Nov 1994 08:49:37 GMT");
        // Cas de sabre/dav (`ServerPreconditionsTest`).
        for text in [
            "Sun, 06 Nov 1994 08:49:37 EST",
            "Sun, 06 Nov 1994 08:49:37 CET",
            "your mom",
            "",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
    }
}
