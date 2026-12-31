// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures de JSCalendar (objectifs et relevés au `README.md`), lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test jscalendar_measures -- --ignored --nocapture
//! ```

use lyxal_dav::{
    ical::parse_calendar,
    jscalendar::{write_event, EventView},
    json::{ReadOptions, WriteOptions},
    recur::Window,
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};
use serde_json::{Map, Value};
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
    let zones = ZoneResolver::for_calendar(&calendar, &paris);
    let options = ReadOptions::default();
    let mut objects = String::new();
    let reading = median(runs, || {
        let read = EventView::read(&calendar, &zones, &mut Budget::default(), &options);
        objects = match read {
            Ok(read) => format!("{} objets", read.value.objects().len()),
            Err(error) => format!("refusé ({error:?})"),
        };
    });
    let mut line = format!("{name}, {} octets, {objects} : lu en {reading}", text.len());
    if let Ok(read) = EventView::read(&calendar, &zones, &mut Budget::default(), &options) {
        let view = read.value;
        let mut change = |what: &str, change: &dyn Fn(&mut Map<String, Value>)| {
            let mut wanted = view.objects()[0].object().clone();
            change(&mut wanted);
            let mut found = String::new();
            let time = median(runs, || {
                found = match view.edits(0, &wanted, &mut Budget::default()) {
                    Ok(edits) => format!("{} éditions", edits.len()),
                    Err(error) => format!("refusé ({error:?})"),
                };
            });
            line += &format!("\n    {what} : {time}, {found}");
        };
        change("titre", &|one| {
            one.insert("title".into(), "Titre neuf".into());
        });
        change("fuseau", &|one| {
            one.insert("timeZone".into(), "America/New_York".into());
        });
        line += &dates(runs, &view, &zones);
        let public = view.objects()[0].public_object();
        let mut found = 0;
        let time = median(runs, || {
            let text = write_event(&public, &WriteOptions::default(), &mut Budget::default());
            found = text.map_or(0, |text| text.len());
        });
        line += &format!("\n    écrit neuf : {time}, {found} octets");
    }
    println!("{line}");
}

/// Un mois de la série, une date entière, et cette date renommée.
fn dates(runs: usize, view: &EventView<'_>, zones: &ZoneResolver<'_>) -> String {
    let window = Window {
        start: "2026-03-01T00:00:00Z".parse().ok(),
        end: "2026-04-01T00:00:00Z".parse().unwrap(),
    };
    let mut keys = Vec::new();
    let month = median(runs, || {
        let found = view.occurrences(&window, zones, &mut Budget::default());
        keys = found.found.iter().filter_map(|one| one.key).collect();
    });
    let Some(key) = keys.first() else {
        return String::new();
    };
    let mut one = None;
    let whole = median(runs, || {
        let found = view.occurrences_at(0, &[*key], zones, &mut Budget::default());
        one = found.unwrap().remove(0);
    });
    let mut wanted = one.unwrap();
    wanted.insert("title".into(), "Titre neuf".into());
    let mut edits = 0;
    let changed = median(runs, || {
        let budget = &mut Budget::default();
        let series = view.with_occurrences(0, &[(*key, Some(&wanted))], zones, budget);
        edits = view.edits(0, &series.unwrap(), budget).unwrap().len();
    });
    let count = keys.len();
    format!("\n    un mois : {month}, {count} dates\n    une date : {whole}\n    une date renommée : {changed}, {edits} éditions")
}

/// Médiane et 95e centile.
fn median(runs: usize, mut run: impl FnMut()) -> String {
    let mut times: Vec<_> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed()
        })
        .collect();
    times.sort();
    format!("{:?} / {:?}", times[runs / 2], times[runs * 95 / 100])
}

fn event(lines: &str) -> String {
    format!("BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260105T100000\nDTEND;TZID=Europe/Paris:20260105T110000\n{lines}END:VEVENT\n")
}

fn many(count: usize, line: impl Fn(usize) -> String) -> String {
    (0..count).map(line).collect()
}

#[test]
#[ignore = "mesure, en version optimisée"]
fn reading_and_writing() {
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
