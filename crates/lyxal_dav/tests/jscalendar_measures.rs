// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de JSCalendar (objectifs et relevés au `README.md`), lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test jscalendar_measures -- --ignored --nocapture
//! ```

use lyxal_dav::{
    ical::parse_calendar,
    jscalendar::EventView,
    json::ReadOptions,
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};
use std::time::Instant;

fn show(name: &str, runs: usize, events: &str) {
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Lyxal//Essai//FR\r\n{}END:VCALENDAR\r\n",
        events.replace('\n', "\r\n")
    );
    let calendar = parse_calendar(text.as_bytes(), &Limits::default())
        .unwrap()
        .value;
    let paris = Zone::iana("Europe/Paris").unwrap();
    let mut objects = String::new();
    let mut times: Vec<_> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            let zones = ZoneResolver::for_calendar(&calendar, &paris);
            let mut budget = Budget::default();
            let read = EventView::read(&calendar, &zones, &mut budget, &ReadOptions::default());
            let time = start.elapsed();
            objects = match read {
                Ok(read) => format!("{} objets", read.value.objects().len()),
                Err(error) => format!("refusé ({error:?})"),
            };
            time
        })
        .collect();
    times.sort();
    let (half, most) = (times[runs / 2], times[runs * 95 / 100]);
    println!(
        "{name}, {} octets : {half:?} / {most:?}, {objects}",
        text.len()
    );
}

fn event(lines: &str) -> String {
    format!("BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260105T100000\nDTEND;TZID=Europe/Paris:20260105T110000\n{lines}END:VEVENT\n")
}

fn many(count: usize, line: impl Fn(usize) -> String) -> String {
    (0..count).map(line).collect()
}

#[test]
#[ignore = "mesure, en version optimisée"]
fn reading() {
    let usual = "DTSTAMP:20260101T000000Z\nCREATED:20260101T000000Z\nSUMMARY:Réunion de chantier\n\
        LOCATION:Bureau\nDESCRIPTION:Ordre du jour\\nCompte rendu\nSTATUS:CONFIRMED\nSEQUENCE:2\n\
        ORGANIZER;CN=Zoé:mailto:zoe@example.org\nATTENDEE;CN=Zoé;PARTSTAT=ACCEPTED:mailto:zoe@example.org\n\
        ATTENDEE;CN=Ali;RSVP=TRUE:mailto:ali@example.org\nBEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-PT15M\n\
        DESCRIPTION:x\nEND:VALARM\n";
    show("événement courant", 2_000, &event(usual));
    let rule = "RRULE:FREQ=DAILY\n";
    let exception = |n: usize, lines: &str| {
        let day = jiff::civil::date(2026, 1, 5) + jiff::Span::new().days(n as i64 + 1);
        let day = day.strftime("%Y%m%d");
        let origin = format!("RECURRENCE-ID;TZID=Europe/Paris:{day}T100000\n");
        event(&format!("{origin}{lines}"))
            .replace("20260105T100000", &format!("{day}T140000"))
            .replace("20260105T110000", &format!("{day}T150000"))
    };
    let series = event(&format!("{rule}{usual}"));
    let exceptions = many(500, |n| exception(n, usual));
    show(
        "série de 500 exceptions",
        50,
        &format!("{series}{exceptions}"),
    );

    // Pires textes que les bornes permettent.
    let pad = "x".repeat(100);
    let guests = many(2_000, |n| {
        format!("ATTENDEE;CN={pad}:mailto:{n}@example.org\n")
    });
    show("2 000 participants", 20, &event(&guests));
    let guests = many(100, |n| {
        format!("ATTENDEE;CN={pad}:mailto:{n}@example.org\n")
    });
    let series = event(&format!("{rule}{guests}"));
    let exceptions = many(40, |n| exception(n, &guests));
    show(
        "100 participants, 40 exceptions",
        20,
        &format!("{series}{exceptions}"),
    );
    let bare = many(40, |n| exception(n, ""));
    show(
        "100 participants retirés 40 fois",
        20,
        &format!("{series}{bare}"),
    );
    let dates = many(4_000, |n| {
        let day = jiff::civil::date(2000, 1, 1) + jiff::Span::new().days(n as i64);
        format!("RDATE:{}T100000Z\n", day.strftime("%Y%m%d"))
    });
    show("4 000 dates ajoutées", 20, &event(&dates));
    show(
        "4 000 dates retirées",
        20,
        &event(&format!("{rule}{}", dates.replace("RDATE", "EXDATE"))),
    );
    show(
        "4 000 lignes inconnues",
        20,
        &event(&many(4_000, |n| format!("X-P{n}:{pad}\n"))),
    );
    show(
        "1 900 événements",
        20,
        &many(1_900, |n| {
            event("SUMMARY:x\n").replace("UID:1", &format!("UID:{n}"))
        }),
    );
    show(
        "1 900 événements d'un même UID",
        20,
        &many(1_900, |_| event("SUMMARY:x\n")),
    );
    show(
        "description",
        20,
        &event(&format!("DESCRIPTION:{}\n", "x".repeat(60_000))),
    );
}
