// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche : comparée à une lecture entière de tous les textes, bornes, droits et vie privée.

use crate::{
    events::{self, hand},
    sharing::share,
    support::{bench, cpu_ms, event, Bench, Person},
};
use jiff::{civil::DateTime, tz::TimeZone, Timestamp};
use lyxal_calendar::{
    event::Change,
    models::{AccessLevel, CalendarRecordId},
    search::{
        CalendarSearch,
        EventCondition::{self, *},
        EventField, EventFilter, EventHit, EventOrder, EventSearch, EventSort, Room, SearchCounts,
        SearchError, SearchLimit, SearchLimits, Words, FIXED_BYTES,
    },
    CalendarStore,
};
use lyxal_dav::{
    ical::{parse_calendar, Property},
    recur::{expand, Window},
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};
use lyxal_jmap::{
    memory::{MemoryBudget, MemoryClass},
    service::Meter,
};
use serde_json::json;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::{
    runtime::{Builder, Runtime},
    sync::mpsc::{self, UnboundedSender},
};

const ZONES: [&str; 8] = [
    "UTC",
    "Europe/Paris",
    "America/New_York",
    "America/Los_Angeles",
    "Asia/Kolkata",
    "Asia/Tokyo",
    "Pacific/Auckland",
    "Pacific/Honolulu",
];

/// `VEVENT` de chaque texte : lignes, une exception par morceau suivant.
const EVENTS: [(&str, &[&str]); 14] = [
    ("simple", &["DTSTART:20270110T090000Z\nDTEND:20270110T100000Z\nSUMMARY:Visite chantier"]),
    ("paris", &["DTSTART;TZID=Europe/Paris:20270328T013000\nDURATION:PT2H\nSUMMARY:Nuit du chantier"]),
    ("flottant", &["DTSTART:20270115T083000\nDTEND:20270115T093000\nSUMMARY:Café"]),
    ("journee", &["DTSTART;VALUE=DATE:20270201\nDTEND;VALUE=DATE:20270203\nSUMMARY:Salon"]),
    ("point", &["DTSTART:20270210T120000Z\nSUMMARY:Rappel chantier"]),
    ("semaine", &[
        "DTSTART;TZID=Europe/Paris:20250106T090000\nDURATION:PT1H\nRRULE:FREQ=WEEKLY\nSUMMARY:Point chantier",
        "RECURRENCE-ID;TZID=Europe/Paris:20270118T090000\nDTSTART;TZID=Europe/Paris:20270119T140000\nDURATION:PT1H\nSUMMARY:Point exceptionnel",
        "RECURRENCE-ID;TZID=Europe/Paris:20270329T090000\nDTSTART;TZID=Europe/Paris:20270329T090000\nDURATION:PT3H\nSUMMARY:Point chantier long",
    ]),
    ("jours", &["DTSTART;VALUE=DATE:20270101\nRRULE:FREQ=MONTHLY;COUNT=20\nEXDATE;VALUE=DATE:20270301\nSUMMARY:Loyer"]),
    ("libre", &["DTSTART:20261201T220000\nDURATION:PT4H\nRRULE:FREQ=DAILY;UNTIL=20270220T220000\nSUMMARY:Garde"]),
    ("finie", &["DTSTART:20200101T090000Z\nDURATION:PT1H\nRRULE:FREQ=DAILY;COUNT=400\nSUMMARY:Chantier fini"]),
    ("annuelle", &["DTSTART;TZID=America/New_York:19990704T200000\nDURATION:PT5H\nRRULE:FREQ=YEARLY\nSUMMARY:Fête"]),
    ("ajout", &["DTSTART:20270305T100000Z\nDURATION:PT30M\nRDATE:20270405T100000Z,20270505T100000Z\nSUMMARY:Relevé"]),
    ("deux", &[
        "RECURRENCE-ID:20270111T090000Z\nDTSTART:20270111T093000Z\nDURATION:PT1H\nSUMMARY:Équipe chantier",
        "RECURRENCE-ID:20270322T090000Z\nDTSTART:20270322T090000Z\nDURATION:PT1H\nSUMMARY:Équipe",
    ]),
    ("suite", &[
        "DTSTART:20270104T090000Z\nDURATION:PT1H\nRRULE:FREQ=WEEKLY;COUNT=12\nSUMMARY:Cours",
        "RECURRENCE-ID;RANGE=THISANDFUTURE:20270201T090000Z\nDTSTART:20270201T110000Z\nDURATION:PT1H\nSUMMARY:Cours avancé",
    ]),
    ("lointain", &["DTSTART:20290101T090000Z\nDURATION:PT1H\nSUMMARY:Bilan chantier"]),
];

fn text(uid: &str, parts: &[&str]) -> String {
    let parts = parts.iter().map(|lines| {
        format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20270101T000000Z\n{lines}\nEND:VEVENT\n")
    });
    let text = format!(
        "BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:-//Essai//FR\n{}END:VCALENDAR\n",
        parts.collect::<String>()
    );
    text.replace('\n', "\r\n")
}

fn id(table: &str, key: &str) -> CalendarRecordId {
    CalendarRecordId::new(table, key)
}

fn words(field: EventField, text: &str) -> EventCondition {
    Matches(field, Words::parse(text))
}

fn search(bench: &Bench) -> CalendarSearch {
    CalendarSearch::new(
        CalendarStore::new(bench.client.clone()),
        bench.bodies.clone(),
    )
}

/// Cherche, sans compter la mémoire.
async fn searched(
    search: &CalendarSearch,
    asked: EventSearch,
) -> Result<Vec<EventHit>, SearchError> {
    search.run(asked, &mut Counted::free()).await
}

/// Compte ce qui est pris, dans une borne.
struct Counted {
    taken: u64,
    most: u64,
}

impl Counted {
    fn free() -> Self {
        Self {
            taken: 0,
            most: u64::MAX,
        }
    }
}

impl Room for Counted {
    fn take(&mut self, bytes: u64) -> Result<(), SearchError> {
        self.taken += bytes;
        let is_held = self.taken <= self.most;
        is_held.then_some(()).ok_or(SearchError::NoRoom)
    }

    fn hand_over(&mut self) -> Self {
        let taken = std::mem::take(&mut self.taken);
        Self { taken, ..*self }
    }

    fn take_back(&mut self, held: Self) {
        self.taken += held.taken;
    }
}

fn asked(name: &str, calendars: &[CalendarRecordId], filter: EventFilter) -> EventSearch {
    EventSearch {
        identity: id("auth_identity", name),
        tenant: id("auth_organization", "alpha"),
        calendars: calendars.to_vec(),
        filter,
        sort: Vec::new(),
        expand: false,
        zone: Zone::Utc,
    }
}

/// Base, Jean, et ses agendas.
async fn filled() -> (Bench, Person, Vec<CalendarRecordId>) {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.send("MKCALENDAR", "pro/", &[], "").await;
    for (rank, (uid, parts)) in EVENTS.into_iter().enumerate() {
        let calendar = ["agenda", "pro"][rank % 2];
        let reply = jean
            .put(&format!("{calendar}/{uid}.ics"), &text(uid, parts))
            .await;
        assert_eq!(reply.status, 201, "{uid} {}", reply.body);
    }
    let places = [place(&bench, "simple").await, place(&bench, "paris").await];
    (bench, jean, places.to_vec())
}

async fn place(bench: &Bench, uid: &str) -> CalendarRecordId {
    let query = format!("SELECT VALUE collection FROM calendar_object WHERE uid = '{uid}'");
    bench.values(&query).await.remove(0)
}

/// Fiches, par `uid`.
async fn uids(bench: &Bench, hits: Vec<EventHit>) -> Vec<String> {
    let mut found = Vec::new();
    for hit in hits {
        let mut answer = bench.client.query("SELECT VALUE uid FROM $id");
        answer = answer.bind(("id", hit.object));
        let uid: Vec<String> = answer.await.unwrap().take(0).unwrap();
        let instance = hit.instance.map(|at| format!("_{at}"));
        found.push(format!("{}{}", uid[0], instance.unwrap_or_default()));
    }
    found
}

async fn found(bench: &Bench, asked: EventSearch) -> (Vec<String>, u64) {
    let search = search(bench);
    let hits = searched(&search, asked).await.unwrap();
    let counts = search.counts();
    assert_eq!((counts.done, counts.unreadable), (1, 0));
    (uids(bench, hits).await, counts.opened)
}

/// Date d'un événement, lue par le moteur de répétition seul.
struct Known {
    uid: &'static str,
    calendar: usize,
    instance: Option<String>,
    /// Seule date de son événement.
    alone: bool,
    start: Timestamp,
    end: Timestamp,
    title: String,
}

fn known(zone: &Zone) -> Vec<Known> {
    let mut all = Vec::new();
    for (rank, (uid, parts)) in EVENTS.into_iter().enumerate() {
        let calendar = parse_calendar(text(uid, parts).as_bytes(), &Limits::default());
        let calendar = calendar.unwrap().value;
        let window = Window {
            start: None,
            end: "2031-01-01T00:00:00Z".parse().unwrap(),
        };
        let zones = ZoneResolver::for_calendar(&calendar, zone);
        let dates = expand(&calendar, &window, &zones, &mut Budget::default());
        assert!(dates.complete);
        for one in dates.occurrences {
            let title = calendar.component(one.component).unwrap();
            let title = title.text(&Property::Summary).unwrap().to_lowercase();
            let local = |at: DateTime| at.strftime("%Y%m%dT%H%M%S").to_string();
            all.push(Known {
                uid,
                calendar: rank % 2,
                instance: one.recurrence_id.map(|at| local(at.local)),
                alone: uid == "deux",
                start: one.start.timestamp,
                end: one.end.timestamp,
                title,
            });
        }
    }
    all
}

/// Suite tirée d'une graine (xorshift).
struct Dice(u64);

impl Dice {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }

    fn date(&mut self, zone: &str) -> Timestamp {
        let days = self.below(500) as i64;
        let quarter = self.below(96) as i64;
        let start: DateTime = "2026-12-01T00:00:00".parse().unwrap();
        let at = start + jiff::Span::new().days(days).minutes(quarter * 15);
        let zone = TimeZone::get(zone).unwrap();
        at.to_zoned(zone).unwrap().timestamp()
    }

    fn condition(&mut self, zone: &str, places: &[CalendarRecordId]) -> EventCondition {
        const TITLES: [&str; 5] = [
            "chantier",
            "point",
            "point chantier",
            "cours avance",
            "equipe",
        ];
        match self.below(6) {
            0 => After(self.date(zone)),
            1 => Before(self.date(zone)),
            2 => Calendar(places[self.below(2)].clone()),
            3 => Uid(EVENTS[self.below(EVENTS.len())].0.into()),
            _ => words(EventField::Title, TITLES[self.below(TITLES.len())]),
        }
    }

    fn filter(&mut self, zone: &str, places: &[CalendarRecordId], depth: usize) -> EventFilter {
        if depth == 0 || self.below(3) == 0 {
            return EventFilter::Is(self.condition(zone, places));
        }
        let all = (0..self.below(4)).map(|_| self.filter(zone, places, depth - 1));
        let all = all.collect();
        match self.below(3) {
            0 => EventFilter::Any(all),
            1 => EventFilter::None(all),
            _ => EventFilter::All(all),
        }
    }
}

/// Une date répond-elle à une condition, lue sans rien partager avec la recherche ?
fn holds(one: &Known, condition: &EventCondition, places: &[CalendarRecordId]) -> bool {
    match condition {
        After(at) => one.end > *at,
        Before(at) => one.start < *at,
        Calendar(calendar) => places[one.calendar] == *calendar,
        Uid(uid) => one.uid == uid,
        Matches(_, words) => {
            let plain = one.title.replace(['é', 'ê'], "e");
            words.are_in(&[plain])
        }
    }
}

fn naive(all: &[Known], places: &[CalendarRecordId], asked: &EventSearch) -> Vec<String> {
    let mut found = Vec::new();
    for (uid, _) in EVENTS {
        let dates: Vec<&Known> = all.iter().filter(|one| one.uid == uid).collect();
        let groups: Vec<Vec<&Known>> = if asked.expand || uid == "deux" {
            dates.into_iter().map(|one| vec![one]).collect()
        } else {
            vec![dates]
        };
        for dates in groups {
            let judge = &mut |condition: &EventCondition| {
                Some(dates.iter().any(|one| holds(one, condition, places)))
            };
            if asked.filter.judge(judge) == Some(true) {
                let one = dates[0];
                let named = asked.expand || one.alone;
                let instance = one.instance.as_ref().filter(|_| named);
                let instance = instance.map(|at| format!("_{at}"));
                found.push(format!("{uid}{}", instance.unwrap_or_default()));
            }
        }
    }
    found.sort();
    found
}

#[tokio::test]
async fn a_search_finds_what_a_whole_reading_finds() {
    let (bench, _, places) = filled().await;
    let clock = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let seed = clock.as_nanos() as u64 | 1;
    let mut dice = Dice(seed);
    let search = search(&bench);
    let mut total = 0;
    for turn in 0..240 {
        let name = ZONES[turn % ZONES.len()];
        let zone = Zone::iana(name).unwrap();
        let all = known(&zone);
        let mut asked = asked("jean", &places, dice.filter(name, &places, 2));
        asked.zone = zone;
        asked.expand = turn % 2 == 1;
        if asked.expand {
            let after = dice.date(name);
            let before = after + jiff::SignedDuration::from_hours(24 * dice.below(300) as i64);
            asked.filter = EventFilter::All(vec![
                EventFilter::Is(After(after)),
                EventFilter::Is(Before(before)),
                EventFilter::Is(dice.condition(name, &places)),
            ]);
        }
        let expected = naive(&all, &places, &asked);
        let shown = format!("graine {seed}, tour {turn}, {name}, {:?}", asked.filter);
        let hits = searched(&search, asked)
            .await
            .unwrap_or_else(|error| panic!("{error} : {shown}"));
        let mut hits = uids(&bench, hits).await;
        hits.sort();
        assert_eq!(hits, expected, "{shown}");
        total += hits.len();
    }
    assert!(total > 100, "{total}");
}

#[tokio::test]
async fn a_text_is_opened_only_when_it_decides() {
    let (bench, _, places) = filled().await;
    let at = |date: &str| date.parse::<Timestamp>().unwrap();
    let is = EventFilter::Is;
    let month = || {
        vec![
            is(After(at("2027-01-01T00:00:00Z"))),
            is(Before(at("2027-02-01T00:00:00Z"))),
        ]
    };
    for (filter, count, opened) in [
        (EventFilter::All(vec![]), 15, 0),
        (is(Calendar(places[0].clone())), 7, 0),
        (is(Calendar(id("calendar_collection", "autre"))), 0, 0),
        (is(Uid("simple".into())), 1, 0),
        (is(Uid(String::new())), 0, 0),
        (is(Uid("x".repeat(2_000))), 0, 0),
        // Les séries, les heures sans fuseau et les deux dates reçues seules
        (EventFilter::All(month()), 8, 8),
        (is(After(at("2028-12-31T00:00:00Z"))), 3, 2),
        (is(words(EventField::Title, "bilan")), 1, 14),
        (
            EventFilter::All([month(), vec![is(words(EventField::Any, "visite"))]].concat()),
            1,
            9,
        ),
    ] {
        let name = format!("{filter:?}");
        let (uids, texts) = found(&bench, asked("jean", &places, filter)).await;
        assert_eq!((uids.len(), texts), (count, opened), "{name} {uids:?}");
    }
}

#[tokio::test]
async fn events_are_sorted_by_the_instant_they_start() {
    let (bench, _, places) = filled().await;
    let sort = |by, descending| EventSort { by, descending };
    let run = |sort: Vec<EventSort>, zone: &str| {
        let mut asked = asked("jean", &places, EventFilter::All(vec![]));
        asked.sort = sort;
        asked.zone = Zone::iana(zone).unwrap();
        found(&bench, asked)
    };
    let (uids, _) = run(vec![sort(EventOrder::Start, false)], "Europe/Paris").await;
    let expected = [
        "annuelle",
        "finie",
        "semaine",
        "libre",
        "jours",
        "suite",
        "simple",
        "deux_20270111T090000",
        "flottant",
        "journee",
        "point",
        "ajout",
        "deux_20270322T090000",
        "paris",
        "lointain",
    ];
    assert_eq!(uids, expected);
    let (uids, _) = run(vec![sort(EventOrder::Start, true)], "Europe/Paris").await;
    assert_eq!(uids, expected.iter().rev().copied().collect::<Vec<_>>());
    let (uids, opened) = run(vec![sort(EventOrder::Uid, true)], "UTC").await;
    assert_eq!(
        (uids[0].as_str(), uids[14].as_str(), opened),
        ("suite", "ajout", 0)
    );
}

#[tokio::test]
async fn an_expanded_search_needs_a_bounded_window() {
    let (bench, _, places) = filled().await;
    let search = search(&bench);
    let at = |date: &str| {
        EventFilter::Is(match date.split_once('<') {
            Some((_, date)) => Before(date.parse().unwrap()),
            None => After(date.parse().unwrap()),
        })
    };
    let run = |all: Vec<EventFilter>| {
        let mut asked = asked("jean", &places, EventFilter::All(all));
        asked.expand = true;
        searched(&search, asked)
    };
    let after = || at("2027-01-01T00:00:00Z");
    for all in [vec![], vec![after()], vec![at("<2027-01-01T00:00:00Z")]] {
        assert!(matches!(run(all).await, Err(SearchError::Unbounded)));
    }
    let long = vec![after(), at("<2028-01-03T00:00:00Z")];
    assert!(matches!(run(long).await, Err(SearchError::TooLong)));
    let backwards = vec![after(), at("<2026-01-01T00:00:00Z")];
    assert!(run(backwards).await.unwrap().is_empty());
    let year = vec![after(), at("<2028-01-02T00:00:00Z")];
    assert!(run(year).await.unwrap().len() > 100);
}

#[tokio::test]
async fn a_search_too_wide_is_refused_and_counted() {
    let (bench, jean, places) = filled().await;
    let limits = SearchLimits {
        scanned: 14,
        opened: 9,
        bytes: 32 * 1024,
        occurrences: 60,
        ..SearchLimits::default()
    };
    let search = search(&bench).with_limits(limits);
    let run = |filter: Vec<EventCondition>, expand: bool| {
        let filter = filter.into_iter().map(EventFilter::Is).collect();
        let mut asked = asked("jean", &places, EventFilter::All(filter));
        asked.expand = expand;
        searched(&search, asked)
    };
    let limit = |found: Result<Vec<_>, SearchError>| match found {
        Err(SearchError::TooWide(limit)) => Some(limit),
        found => found.map(|_| None).unwrap(),
    };
    let month = |days: i64| {
        let start: Timestamp = "2027-01-01T00:00:00Z".parse().unwrap();
        vec![
            After(start),
            Before(start + jiff::SignedDuration::from_hours(24 * days)),
        ]
    };
    let title = || vec![words(EventField::Title, "bilan")];
    assert_eq!(limit(run(title(), false).await), Some(SearchLimit::Opened));
    assert_eq!(limit(run(month(31), true).await), None);
    // Cinquante gardes en cinquante jours, et le reste
    let occurrences = Some(SearchLimit::Occurrences);
    assert_eq!(limit(run(month(51), true).await), occurrences);
    // La même période, sans développer
    assert_eq!(limit(run(month(51), false).await), None);
    let long = event("point", "Rappel")
        .replace("20270110", "20270110T090000Z\r\nRRULE:FREQ=DAILY\r\nX-A:");
    let long = long.replace(
        "SUMMARY",
        &format!("DESCRIPTION:{}\r\nSUMMARY", "x".repeat(33_000)),
    );
    let written = jean.put("agenda/point.ics", &long).await;
    assert_eq!(written.status, 204, "{}", written.body);
    assert_eq!(limit(run(month(31), false).await), Some(SearchLimit::Bytes));
    assert_eq!(
        jean.put("agenda/six.ics", &event("six", "Six"))
            .await
            .status,
        201
    );
    assert_eq!(limit(run(vec![], false).await), Some(SearchLimit::Scanned));
    let counts = search.counts();
    let refused = [
        counts.refused_scanned,
        counts.refused_opened,
        counts.refused_bytes,
        counts.refused_occurrences,
    ];
    assert_eq!((refused, counts.done), ([1; 4], 2));
    let filter = EventFilter::Is(words(EventField::Any, "visite"));
    let shown = format!("{:?}", asked("jean", &places, filter));
    assert!(!shown.contains("visite"), "{shown}");
}

/// Tout ce qui est gardé est demandé avant de l'être : une clé de tri par réponse, les événements à
/// ouvrir, la lecture du plus gros texte.
#[tokio::test]
async fn what_is_kept_is_asked_for_first() {
    let (bench, jean, places) = filled().await;
    let long = event("gros", "Note").replace(
        "SUMMARY",
        &format!(
            "{0}{0}{0}{0}SUMMARY",
            format!("X-NOTE:{}\r\n", "x".repeat(50_000))
        ),
    );
    assert_eq!(jean.put("agenda/gros.ics", &long).await.status, 201);
    let by = |by, descending| EventSort { by, descending };
    let run = |sort: Vec<EventSort>, filter, most: u64| {
        let mut asked = asked("jean", &places, filter);
        asked.sort = sort;
        let search = search(&bench);
        async move {
            let mut room = Counted { taken: 0, most };
            let found = search.run(asked, &mut room).await;
            let taken = room.taken;
            (found.map(|hits| hits.len()), taken, search.counts())
        }
    };
    let all = || EventFilter::All(Vec::new());
    let uid = [by(EventOrder::Uid, false), by(EventOrder::Uid, true)];
    let (none, unsorted, _) = run(Vec::new(), all(), u64::MAX).await;
    let (one, sorted, _) = run(uid[..1].to_vec(), all(), u64::MAX).await;
    let (same, repeated, _) = run(uid.repeat(8), all(), u64::MAX).await;
    let counts = [none, one, same].map(|found| found.unwrap());
    assert_eq!((counts, repeated), ([16; 3], sorted));
    assert!(sorted > unsorted && unsorted < FIXED_BYTES + 16 * 1_024);
    let (found, _, counts) = run(uid[..1].to_vec(), all(), sorted - 1).await;
    assert!(matches!(found, Err(SearchError::NoRoom)));
    assert_eq!((counts.done, counts.refused_memory), (0, 1));
    // Le texte de 200 000 octets est lu, puis rendu : sa place est demandée une fois
    let note = || EventFilter::Is(words(EventField::Any, "absent"));
    let (found, taken, _) = run(Vec::new(), note(), u64::MAX).await;
    assert_eq!(found.unwrap(), 0);
    let reading = taken - FIXED_BYTES;
    assert!((1_600_000..2_400_000).contains(&reading), "{reading}");
    let (found, _, counts) = run(Vec::new(), note(), FIXED_BYTES + 1_000_000).await;
    assert!(matches!(found, Err(SearchError::NoRoom)));
    assert_eq!(counts.opened, 0);
}

/// Jean partage son agenda avec Marie : trois classes, et une réunion aux invités cachés.
#[tokio::test]
async fn others_find_only_what_they_see() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    let marie = bench.colleague("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let with = |uid: &str, class: &str| {
        let class = format!("CLASS:{class}\r\nSUMMARY");
        event(uid, "Entretien").replace("SUMMARY", &class)
    };
    let hidden = event("cache", "Réunion").replace(
        "SUMMARY",
        "ORGANIZER;CN=Anne:mailto:anne@ailleurs.test\r\n\
         ATTENDEE;CN=Paul;PARTSTAT=ACCEPTED:mailto:paul@ailleurs.test\r\n\
         ATTENDEE;PARTSTAT=ACCEPTED:mailto:marie@lyxal.test\r\n\
         JSPROP;JSPTR=hideAttendees:true\r\nSUMMARY",
    );
    for (name, text) in [
        ("ouvert", with("ouvert", "PUBLIC")),
        ("prive", with("prive", "PRIVATE")),
        ("inconnu", with("inconnu", "X-DIRECTION")),
        ("secret", with("secret", "CONFIDENTIAL")),
        ("cache", hidden),
    ] {
        let made = jean.put(&format!("agenda/{name}.ics"), &text).await;
        assert_eq!(made.status, 201, "{name} {}", made.body);
    }
    let places = [place(&bench, "ouvert").await];
    let all = || EventFilter::All(vec![]);
    let is = |field, text: &str| EventFilter::Is(words(field, text));
    let refused = searched(&search(&bench), asked("marie", &places, all())).await;
    let refused = refused.unwrap_err();
    assert!(
        refused.to_string().contains("CALENDAR_NOT_FOUND"),
        "{refused}"
    );
    // Le propriétaire lui-même, dans une autre organisation
    bench
        .run("CREATE auth_organization:beta CONTENT { slug: 'beta', name: 'Beta' }; RELATE auth_identity:jean->auth_member_of->auth_organization:beta;")
        .await;
    let mut elsewhere = asked("jean", &places, all());
    elsewhere.tenant = id("auth_organization", "beta");
    let strange = search(&bench);
    let refused = searched(&strange, elsewhere).await.unwrap_err();
    assert!(
        refused.to_string().contains("CALENDAR_NOT_FOUND"),
        "{refused}"
    );
    assert_eq!(strange.counts(), SearchCounts::default());

    use EventField::*;
    for (level, guests) in [(AccessLevel::Read, 0), (AccessLevel::Write, 1)] {
        share(&jean, level).await;
        for (name, filter, count) in [
            ("jean", all(), 5),
            ("marie", all(), 4),
            ("jean", is(Title, "entretien"), 4),
            ("marie", is(Title, "entretien"), 1),
            ("marie", is(Any, "entretien"), 1),
            ("marie", EventFilter::None(vec![is(Title, "entretien")]), 3),
            ("marie", EventFilter::Is(Uid("secret".into())), 0),
            ("marie", EventFilter::Is(Uid("prive".into())), 1),
            ("jean", is(Participant, "paul"), 1),
            ("marie", is(Participant, "paul"), guests),
            ("marie", is(Any, "paul@ailleurs"), guests),
            ("marie", is(Participant, "marie"), 1),
            ("marie", is(Owner, "anne"), 1),
            ("jean", is(Owner, "paul"), 0),
        ] {
            let shown = format!("{level:?} {name} {filter:?}");
            let (uids, _) = found(&bench, asked(name, &places, filter)).await;
            assert_eq!(uids.len(), count, "{shown} {uids:?}");
        }
    }
    drop(marie);
}

/// Marie cherche dans l'agenda de Jean ce qu'elle y voit : ses mots-clés, jamais ceux de Jean.
#[tokio::test]
async fn a_search_reads_the_values_of_each_person() {
    let (bench, owner, jean) = events::jean().await;
    bench.colleague("marie").await;
    share(&owner, AccessLevel::Read).await;
    let marie = hand(&bench, "marie", "jean").await;
    let mut ids = Vec::new();
    for uid in ["simple", "serie", "prive", "autre"] {
        let mut event = match uid {
            "serie" => events::series(uid),
            _ => events::visit(uid),
        };
        event["keywords"] = json!({ "atelier": true });
        ids.push(jean.create(event, false).await.unwrap().object);
    }
    let mut pair = Vec::new();
    for day in ["2027-01-11T09:00:00", "2027-01-18T09:00:00"] {
        let mut event = events::visit("dates");
        event["start"] = json!(day);
        event["recurrenceId"] = json!(day);
        event["recurrenceIdTimeZone"] = json!("Europe/Paris");
        pair.push(jean.create(event, false).await.unwrap());
    }
    let own = |word: &str| json!({ "keywords": { word: true } });
    marie.patch(&ids[0], own("toiture"), false).await.unwrap();
    let at = |day: &str, word: &str| {
        let patch = Change::Patch(events::object(own(word)));
        vec![(events::key(day), patch)]
    };
    let (second, third) = ("2027-01-18T09:00:00", "2027-01-25T09:00:00");
    marie
        .change(&ids[1], at(second, "toiture"), false)
        .await
        .unwrap();
    marie.patch(&ids[2], own("toiture"), false).await.unwrap();
    marie
        .change(&pair[1].object, at(second, "toiture"), false)
        .await
        .unwrap();
    jean.patch(&ids[2], json!({ "privacy": "private" }), false)
        .await
        .unwrap();
    // Le titre d'une exception de la série se lit toujours, sa valeur à elle aussi
    let moved = Change::Patch(events::object(json!({ "title": "Relevé" })));
    jean.change(&ids[1], vec![(events::key(third), moved)], false)
        .await
        .unwrap();

    let places = [jean.calendar.clone()];
    let is = |text: &str| EventFilter::Is(words(EventField::Any, text));
    let not = |text: &str| EventFilter::None(vec![is(text)]);
    let all = [
        "autre",
        "dates_20270111T090000",
        "dates_20270118T090000",
        "prive",
        "serie",
        "simple",
    ];
    let with = ["dates_20270118T090000", "prive", "serie", "simple"];
    let without = ["autre", "dates_20270111T090000"];
    let jeans = ["autre", "prive", "serie", "simple"];
    for (name, filter, expected) in [
        ("marie", is("toiture"), &with[..]),
        ("marie", not("toiture"), &without),
        ("marie", is("atelier"), &[]),
        ("marie", not("atelier"), &all),
        ("marie", is("releve"), &["serie"]),
        ("jean", is("toiture"), &[]),
        ("jean", not("toiture"), &all),
        ("jean", is("atelier"), &jeans),
    ] {
        let shown = format!("{name} {filter:?}");
        let (mut uids, _) = found(&bench, asked(name, &places, filter)).await;
        uids.sort();
        assert_eq!(uids, expected, "{shown}");
    }
    // Chaque occurrence dit ce qu'elle y a posé, et elle seule
    let window = ["2027-01-11T00:00:00Z", "2027-01-26T00:00:00Z"].map(|at| at.parse().unwrap());
    for (filter, expected) in [
        (
            is("toiture"),
            vec![
                "dates_20270118T090000",
                "prive",
                "serie_20270118T090000",
                "simple",
            ],
        ),
        (
            not("toiture"),
            vec![
                "autre",
                "dates_20270111T090000",
                "serie_20270111T090000",
                "serie_20270125T090000",
            ],
        ),
    ] {
        let dates = [After(window[0]), Before(window[1])].map(EventFilter::Is);
        let filter = EventFilter::All(dates.into_iter().chain([filter]).collect());
        let mut asked = asked("marie", &places, filter);
        asked.expand = true;
        let (mut uids, _) = found(&bench, asked).await;
        uids.sort();
        assert_eq!(uids, expected);
    }
    // Ses valeurs comptent dans les octets ouverts
    let size: Vec<i64> = bench
        .values("SELECT VALUE size FROM calendar_object WHERE uid = 'simple'")
        .await;
    let limits = SearchLimits {
        bytes: size[0],
        ..SearchLimits::default()
    };
    let one = || vec![EventFilter::Is(Uid("simple".into())), is("toiture")];
    let search = search(&bench).with_limits(limits);
    let wide = searched(&search, asked("marie", &places, EventFilter::All(one()))).await;
    assert!(matches!(
        wide,
        Err(SearchError::TooWide(SearchLimit::Bytes))
    ));
    let none = searched(&search, asked("jean", &places, EventFilter::All(one()))).await;
    assert!(none.unwrap().is_empty());
}

/// Mesures : `cargo test --release … -- --ignored --nocapture mesure_search`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "mesure"]
async fn mesure_search() {
    let bench = bench().await;
    let jean = bench.colleague("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let start: DateTime = "2026-01-01T08:00:00".parse().unwrap();
    // 3 400 événements d'une année, dont une série sur vingt
    for rank in 0..3_400_i64 {
        let at = start + jiff::Span::new().hours(rank * 24 * 365 / 3_400);
        let at = at.strftime("%Y%m%dT%H%M%S");
        let rule = if rank % 20 == 0 {
            "RRULE:FREQ=WEEKLY\n"
        } else {
            ""
        };
        let uid = format!("e{rank}");
        let lines = format!("DTSTART;TZID=Europe/Paris:{at}\nDURATION:PT1H\n{rule}SUMMARY:Rendez-vous {rank}\nDESCRIPTION:Point sur le lot {rank}\\, avec les plans");
        let made = jean
            .put(&format!("agenda/{uid}.ics"), &text(&uid, &[&lines]))
            .await;
        assert_eq!(made.status, 201);
    }
    let places = [place(&bench, "e0").await];
    bench.colleague("marie").await;
    share(&jean, AccessLevel::Read).await;
    let marie = hand(&bench, "marie", "jean").await;
    let ids: Vec<CalendarRecordId> = bench
        .values("SELECT VALUE id FROM calendar_object ORDER BY id")
        .await;
    let search = search(&bench);
    let window = |from: &str, until: &str| {
        let (from, until) = (from.parse().unwrap(), until.parse().unwrap());
        EventFilter::All(vec![
            EventFilter::Is(After(from)),
            EventFilter::Is(Before(until)),
        ])
    };
    let plans = || EventFilter::Is(words(EventField::Any, "plans 1234"));
    for (who, name, filter, expand) in [
        (
            "jean",
            "mois développé",
            window("2026-06-01T00:00:00Z", "2026-07-01T00:00:00Z"),
            true,
        ),
        (
            "jean",
            "année développée",
            window("2026-01-01T00:00:00Z", "2027-01-01T00:00:00Z"),
            true,
        ),
        (
            "jean",
            "mois",
            window("2026-06-01T00:00:00Z", "2026-07-01T00:00:00Z"),
            false,
        ),
        ("jean", "mot", plans(), false),
        ("marie", "mot, agenda d'un autre", plans(), false),
        ("marie", "mot, un mot-clé à soi sur dix", plans(), false),
        ("marie", "mot, un mot-clé à soi sur trois", plans(), false),
    ] {
        let posed = match name.rsplit(' ').next() {
            Some("dix") => 340,
            Some("trois") => 1_133,
            _ => 0,
        };
        let start = std::time::Instant::now();
        for id in &ids[..posed] {
            let own = json!({ "keywords": { "toiture": true } });
            marie.patch(id, own, false).await.unwrap();
        }
        if posed > 0 {
            println!(
                "{posed} mots-clés posés : {} ms",
                start.elapsed().as_millis()
            );
        }
        let mut times = Vec::new();
        let mut count = 0;
        let cpu = cpu_ms();
        for _ in 0..20 {
            let mut asked = asked(who, &places, filter.clone());
            asked.expand = expand;
            asked.sort = vec![EventSort {
                by: EventOrder::Start,
                descending: false,
            }];
            let start = std::time::Instant::now();
            count = searched(&search, asked).await.unwrap().len();
            times.push(start.elapsed().as_millis());
        }
        times.sort_unstable();
        println!(
            "{name} : {count} réponses, médiane {} ms, p95 {} ms, processeur {} ms",
            times[10],
            times[18],
            (cpu_ms() - cpu) / 20
        );
    }
}

/// Place d'une requête JMAP, qui dit quand elle est confiée à un calcul.
struct Watched {
    meter: Meter,
    handed: UnboundedSender<()>,
}

impl Room for Watched {
    fn take(&mut self, bytes: u64) -> Result<(), SearchError> {
        Room::take(&mut self.meter, bytes)
    }

    fn hand_over(&mut self) -> Self {
        self.handed.send(()).unwrap();
        Self {
            meter: self.meter.hand_over(),
            handed: self.handed.clone(),
        }
    }

    fn take_back(&mut self, held: Self) {
        self.meter.take_back(held.meter);
    }
}

/// Ce qui est en clair, les textes puis le tri : abandonnée pendant chacun de ces calculs, une recherche
/// garde sa mémoire comptée jusqu'à la fin du calcul. Un seul calcul à la fois pour la recherche, que
/// l'essai retient.
#[test]
fn an_abandoned_search_keeps_its_memory_until_its_work_ends() {
    let base = Runtime::new().unwrap();
    let node = Builder::new_multi_thread()
        .enable_all()
        .worker_threads(1)
        .max_blocking_threads(1)
        .build()
        .unwrap();
    let tried = async {
        let (bench, _owner, places) = filled().await;
        // Du seul fil du nœud : après que la recherche a lancé son calcul
        let occupied = || {
            node.spawn(async {
                let (free, wait) = std::sync::mpsc::channel::<()>();
                tokio::task::spawn_blocking(move || wait.recv());
                free
            })
        };
        let filter = EventFilter::Is(words(EventField::Any, "a"));
        let asked = asked("jean", &places, filter);
        let search = search(&bench);
        // La clé des textes est alors en mémoire : la base trie pour la lire, hors de sa boucle aussi
        let mut room = Counted::free();
        let found = search.run(asked.clone(), &mut room).await;
        assert!(!found.unwrap().is_empty());
        for step in 1..=3 {
            let (search, asked) = (search.clone(), asked.clone());
            let budget = MemoryBudget::new(64 << 20);
            let (handed, mut given) = mpsc::unbounded_channel();
            let meter = Meter::new(budget.reservation(MemoryClass::Read, 64 << 20));
            let mut room = Watched { meter, handed };
            let mut free = occupied().await.unwrap();
            let task = node.spawn(async move {
                let found = search.run(asked, &mut room).await;
                found.map(|found| found.len())
            });
            for _ in 1..step {
                given.recv().await.unwrap();
                let next = occupied().await.unwrap();
                free.send(()).unwrap();
                free = next;
            }
            given.recv().await.unwrap();
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled(), "{step}");
            let used = budget.used();
            assert!(used >= FIXED_BYTES, "{step} {used}");
            free.send(()).unwrap();
            // Le calcul fini, tout est rendu
            while budget.used() > 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }
    };
    base.block_on(async { tokio::time::timeout(Duration::from_secs(120), tried).await })
        .unwrap();
}
