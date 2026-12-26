// SPDX-License-Identifier: AGPL-3.0-only

//! Mesures (objectifs et relevés au `README.md`), lancées à la demande :
//!
//! ```text
//! cargo test -p lyxal_dav --release --test ical_measures -- --ignored --nocapture
//! ```

use lyxal_dav::{
    ical::{
        parse_calendar, parse_calendar_import, split_by_uid, Calendar, CalendarProjection,
        Property, ResourceError,
    },
    text::{Edit, Param},
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};
use std::time::{Duration, Instant};

const EVENT: &str = include_str!("fixtures/ical/apple_event.ics");

/// Fichier de `count` événements, chacun avec son `UID` et une description de `filler` octets.
fn file(count: usize, filler: usize) -> String {
    let (head, rest) = EVENT.split_once("BEGIN:VEVENT\r\n").unwrap();
    let (body, _) = rest.split_once("END:VCALENDAR").unwrap();
    let mut text = head.to_string();
    for index in 0..count {
        text.push_str("BEGIN:VEVENT\r\n");
        text.push_str(&body.replace("A001", &index.to_string()));
        let end = text.len() - "END:VEVENT\r\n".len();
        let line = format!("COMMENT:{}\r\n", "x".repeat(filler));
        text.insert_str(end, &line);
    }
    text + "END:VCALENDAR\r\n"
}

/// 95ᵉ centile de `runs` essais.
fn p95(runs: usize, mut work: impl FnMut()) -> Duration {
    let mut times: Vec<_> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .collect();
    times.sort();
    times[runs * 95 / 100]
}

#[test]
#[ignore = "mesure, en version optimisée"]
fn reading_and_splitting() {
    let limits = Limits::default();
    let one = p95(2_000, || {
        let parsed = parse_calendar(EVENT.as_bytes(), &limits).unwrap();
        project(&parsed.value).unwrap();
    });
    println!("objet de {} octets, lu et projeté : {one:?}", EVENT.len());

    let text = file(500, 900);
    let large = p95(100, || {
        parse_calendar(text.as_bytes(), &limits).unwrap();
    });
    println!("fichier de {} octets : {large:?}", text.len());

    let text = file(6, 700);
    let calendar = parse_calendar(text.as_bytes(), &limits).unwrap().value;
    let (_, event) = calendar.top_level().last().unwrap();
    let line = event.entry(&Property::Sequence).unwrap().line().unwrap();
    let edit = p95(2_000, || {
        let edit = Edit::set_param(line, Param::new("X-A", "b"));
        calendar.apply(vec![edit], &limits).unwrap();
    });
    println!("ligne éditée dans {} octets, relus : {edit:?}", text.len());

    let text = file(10_000, 900);
    let import = p95(20, || {
        let parsed = parse_calendar_import(text.as_bytes(), &Limits::import()).unwrap();
        let groups = split_by_uid(&parsed.value);
        assert_eq!(groups.len(), 10_000);
        for group in groups {
            group.render(&limits).unwrap();
        }
    });
    println!(
        "import de 10 000 événements, {} octets, lu et découpé : {import:?}",
        text.len()
    );
}

/// Mémoire résidente la plus haute du processus, en kibioctets (Linux).
fn peak_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("VmHWM:"));
    let number = line.unwrap().split_whitespace().nth(1).unwrap();
    number.parse().unwrap()
}

/// À lancer seul : la mémoire est celle du processus.
#[test]
#[ignore = "mesure, en version optimisée"]
fn memory_of_the_tree() {
    let show = |name: &str, text: &str, limits: &Limits| {
        let parsed = parse_calendar_import(text.as_bytes(), limits).unwrap();
        println!(
            "{name} : {} Kio de texte, sommet du processus {} Kio",
            text.len() / 1024,
            peak_kib()
        );
        drop(parsed);
    };
    let component = format!("BEGIN:VEVENT\r\n{}END:VEVENT\r\n", "A:\r\n".repeat(4_990));
    let hostile = |count| {
        let body = component.repeat(count);
        format!("BEGIN:VCALENDAR\r\n{body}END:VCALENDAR\r\n")
    };
    // Du plus petit au plus gros : le sommet ne redescend jamais.
    show("fichier courant", &file(500, 900), &Limits::default());
    show("objet hostile", &hostile(10), &Limits::default());
    show("import courant", &file(10_000, 900), &Limits::import());
    show("import hostile", &hostile(400), &Limits::import());
}

fn project(calendar: &Calendar) -> Result<CalendarProjection, ResourceError> {
    let zones = ZoneResolver::for_calendar(calendar, &Zone::Utc);
    CalendarProjection::of(calendar, &zones, &mut Budget::default())
}
