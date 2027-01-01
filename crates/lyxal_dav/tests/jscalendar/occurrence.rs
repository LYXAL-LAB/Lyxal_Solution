// SPDX-License-Identifier: AGPL-3.0-only

//! Occurrences une par une : celles de la fenêtre, leur objet, et la série dont une seule change.

use super::*;
use lyxal_dav::{
    jscalendar::{
        exceptions, has_icalendar, is_valid, restrict, write_event, EventOccurrence, RecurrenceKey,
    },
    json::{JsonLimits, WriteOptions},
    Limits,
};

fn key(text: &str) -> RecurrenceKey {
    text.parse().unwrap()
}

fn budget() -> Budget {
    Budget::new(200_000, 3_000)
}

type Dates = (String, String);

fn dates(one: &EventOccurrence) -> Dates {
    let [start, end] = [&one.start, &one.end].map(|date| date.timestamp.to_string());
    (start, end)
}

/// Occurrences de l'objet `rank`.
fn of(calendar: &Calendar, view: &EventView, rank: usize, window: &Window) -> Vec<EventOccurrence> {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let found = view.occurrences(window, &zones, &mut budget()).found;
    found.into_iter().filter(|one| one.object == rank).collect()
}

fn at(
    calendar: &Calendar,
    view: &EventView,
    rank: usize,
    keys: &[RecurrenceKey],
) -> Vec<Option<Object>> {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let found = view.occurrences_at(rank, keys, &zones, &mut Budget::default());
    found.unwrap()
}

/// Agenda où les occurrences disent ce qui est voulu.
fn with(
    calendar: &Calendar,
    changes: &[(RecurrenceKey, Option<&Object>)],
    rank: usize,
) -> Result<Calendar, ConvertError> {
    let view = view(calendar);
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let wanted = view.with_occurrences(rank, changes, &zones, &mut Budget::default())?;
    let edits = view.edits(rank, &wanted, &mut Budget::default())?;
    Ok(calendar.apply(edits, &Limits::default())?.value)
}

/// Tout agenda : mêmes dates que le développement du texte, chaque objet à sa date, et une date
/// dont le titre change ne change qu'elle.
pub fn all(calendar: &Calendar, view: &EventView<'_>, window: &Window) {
    let text = calendar.source().as_str();
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let ours = view.occurrences(window, &zones, &mut budget());
    let Some(theirs) = occurrences(calendar, window) else {
        return;
    };
    let said: BTreeSet<Dates> = ours.found.iter().map(dates).collect();
    assert!(said.is_subset(&theirs), "{text}");
    // Deux heures de même nom : seule la première a une clé.
    let shifted = view.objects().iter().any(EventObject::is_series);
    let missing = theirs.difference(&said).count();
    assert!(
        missing == 0 || shifted && missing <= 45,
        "{missing}\n{text}"
    );

    for rank in 0..view.objects().len().min(3) {
        let object = &view.objects()[rank];
        let found = of(calendar, view, rank, window);
        assert!(object.is_series() || found.iter().all(|one| one.key.is_none()));
        if !object.is_series() {
            continue;
        }
        let some: Vec<_> = found.iter().take(6).collect();
        let keys: Vec<_> = some.iter().map(|one| one.key.unwrap()).collect();
        for (one, said) in some.iter().zip(at(calendar, view, rank, &keys)) {
            // Au bout de l'an 9999, une date est ramenée à la dernière qui s'écrit
            if !write::is_extreme(calendar) {
                let said = said.unwrap_or_else(|| panic!("{:?} absente\n{text}", one.key));
                alone(&said, one, text);
            }
        }
        if let Some(first) = keys.first() {
            renamed(calendar, view, rank, *first, window);
        }
    }
}

/// L'objet d'une occurrence, écrit seul, a ses dates.
fn alone(said: &Object, one: &EventOccurrence, text: &str) {
    let mut said = said.clone();
    said.remove("prodId");
    let Ok(written) = write_event(&said, &WriteOptions::default(), &mut Budget::default()) else {
        return;
    };
    let copy = ical::parse_calendar(written.as_bytes(), &Limits::default());
    let copy = copy.unwrap().value;
    let window = common::window("1900-01-01T00:00:00Z", "2100-01-01T00:00:00Z");
    let found = occurrences(&copy, &window).unwrap();
    // JSCalendar n'écrit que l'heure locale : deux heures de même nom ne se distinguent pas
    if !is_repeated(&said) {
        assert_eq!(found.first(), Some(&dates(one)), "{text}\n{written}");
    }
}

/// Début, ou date d'origine, à une heure qui a lieu deux fois ce jour-là : les deux ont la même clé.
fn is_repeated(event: &Object) -> bool {
    let names = [
        ("start", "timeZone"),
        ("recurrenceId", "recurrenceIdTimeZone"),
    ];
    names.iter().any(|(date, zone)| {
        let text = |name: &str| event.get(name).and_then(Value::as_str);
        let zone = text(zone).unwrap_or("Europe/Paris");
        let zone = jiff::tz::TimeZone::get(zone).ok();
        let date: Option<jiff::civil::DateTime> = text(date).map(|date| date.parse().unwrap());
        zone.zip(date).is_some_and(|(zone, date)| {
            let offset = zone.to_ambiguous_timestamp(date).offset();
            matches!(offset, jiff::tz::AmbiguousOffset::Fold { .. })
        })
    })
}

fn renamed(
    calendar: &Calendar,
    view: &EventView<'_>,
    rank: usize,
    first: RecurrenceKey,
    window: &Window,
) {
    let text = calendar.source().as_str();
    let Some(mut wanted) = at(calendar, view, rank, &[first]).remove(0) else {
        assert!(write::is_extreme(calendar), "{first:?} absente\n{text}");
        return;
    };
    wanted.insert("title".into(), "Titre neuf".into());
    let after = match with(calendar, &[(first, Some(&wanted))], rank) {
        Ok(after) => after,
        // Une date figée qui n'est pas une exception, ou une date que le texte ne sait pas dire.
        Err(ConvertError::Unwritable(_) | ConvertError::Invalid(_)) => return,
        Err(error) => panic!("{error:?}\n{text}"),
    };
    let new = super::view(&after);
    let said = at(&after, &new, rank, &[first]).remove(0).unwrap();
    assert_eq!(said["title"], "Titre neuf", "{text}");
    let series = &view.objects()[rank].public_object();
    let changed = new.objects()[rank].public_object();
    assert_eq!(series.get("title"), changed.get("title"), "{text}");
    assert_eq!(
        occurrences(calendar, window),
        occurrences(&after, window),
        "{text}"
    );
}

const WEEKLY: &str =
    "BEGIN:VEVENT\nUID:1\nDTSTAMP:20260101T000000Z\nDTSTART;TZID=Europe/Paris:20260302T100000\n\
    DURATION:PT1H\nRRULE:FREQ=WEEKLY;COUNT=6\nEXDATE;TZID=Europe/Paris:20260323T100000\n\
    RDATE;TZID=Europe/Paris:20260304T080000\nSUMMARY:Point\nX-A:1\n\
    ATTENDEE;X-B=2;CN=Ali:mailto:ali@example.org\nEND:VEVENT";
const MOVED: &str = "\nBEGIN:VEVENT\nUID:1\nDTSTAMP:20260101T000000Z\n\
    RECURRENCE-ID;TZID=Europe/Paris:20260309T100000\nDTSTART;TZID=Europe/Paris:20260310T150000\n\
    DURATION:PT2H\nSUMMARY:Point\nX-A:1\nATTENDEE;X-B=2;CN=Ali:mailto:ali@example.org\nEND:VEVENT";

fn year() -> Window {
    common::window("2026-01-01T00:00:00Z", "2027-01-01T00:00:00Z")
}

#[test]
fn keys_have_one_form() {
    for wrong in [
        "",
        "20260302",
        "20260302T1000",
        "20260302T100000Z",
        "20260230T100000",
        "2026-03-02T10:00:00",
        " 20260302T100000",
    ] {
        assert!(wrong.parse::<RecurrenceKey>().is_err(), "{wrong}");
    }
    assert_eq!(key("20260302T100000").to_string(), "20260302T100000");
}

#[test]
fn a_date_is_a_whole_event() {
    let calendar = calendar(&format!("{WEEKLY}{MOVED}"));
    let view = view(&calendar);
    let found = of(&calendar, &view, 0, &year());
    let keys: Vec<String> = found
        .iter()
        .map(|one| one.key.unwrap().to_string())
        .collect();
    // Triées par début : la date déplacée au 10 vient après le 9.
    let expected = [
        "20260302T100000",
        "20260304T080000",
        "20260309T100000",
        "20260316T100000",
        "20260330T100000",
        "20260406T100000",
    ];
    assert_eq!(keys, expected);
    let asked = [
        "20260309T100000",
        "20260316T100000",
        "20260323T100000",
        "20260317T100000",
    ];
    let found = at(&calendar, &view, 0, &asked.map(key));
    let [Some(moved), Some(plain), None, None] = &found[..] else {
        panic!("{found:#?}");
    };
    assert_eq!(moved["start"], "2026-03-10T15:00:00");
    assert_eq!(moved["duration"], "PT2H");
    assert_eq!(moved["recurrenceId"], "2026-03-09T10:00:00");
    assert_eq!(plain["start"], plain["recurrenceId"]);
    assert_eq!(plain["recurrenceIdTimeZone"], "Europe/Paris");
    for one in [moved, plain] {
        for absent in ["recurrenceRule", "recurrenceOverrides", "iCalendar"] {
            assert!(!one.contains_key(absent), "{absent}");
        }
    }
}

#[test]
fn a_change_of_one_date_changes_only_it() {
    let calendar = calendar(&format!("{WEEKLY}{MOVED}"));
    let view = view(&calendar);
    let [third, moved] = ["20260316T100000", "20260309T100000"].map(key);
    let mut wanted = at(&calendar, &view, 0, &[third]).remove(0).unwrap();
    wanted.insert("title".into(), "Bilan".into());
    wanted.insert("start".into(), "2026-03-17T09:00:00".into());
    let after = with(&calendar, &[(third, Some(&wanted)), (moved, None)], 0).unwrap();
    let text = after.source().as_str();
    // Les lignes gardées suivent, participant compris
    assert_eq!(text.matches("X-A:1").count(), 2, "{text}");
    assert_eq!(text.matches("X-B=2").count(), 2, "{text}");
    assert!(text.contains("SUMMARY:Bilan"));
    let new = super::view(&after);
    let found = at(&after, &new, 0, &[third, moved]);
    assert_eq!(found[0].as_ref().unwrap(), &wanted);
    assert!(found[1].is_none());
    assert_eq!(of(&after, &new, 0, &year()).len(), 5);

    // Rendue à la série : plus d'exception
    let plain = at(&calendar, &view, 0, &[third]).remove(0).unwrap();
    let back = with(&after, &[(third, Some(&plain))], 0).unwrap();
    assert!(!back.source().as_str().contains("SUMMARY:Bilan"));
    // Rien de changé : la même série
    let zones = ZoneResolver::for_calendar(&calendar, &paris());
    let same = view.with_occurrences(0, &[(third, Some(&plain))], &zones, &mut budget());
    assert_eq!(&same.unwrap(), view.objects()[0].object());
}

#[test]
fn what_a_date_cannot_change_is_refused() {
    let calendar = calendar(WEEKLY);
    let view = view(&calendar);
    let third = key("20260316T100000");
    let known = at(&calendar, &view, 0, &[third]).remove(0).unwrap();
    for (name, value) in [
        ("uid", json!("2")),
        ("privacy", json!("secret")),
        ("recurrenceRule", json!({"frequency": "daily"})),
        ("recurrenceOverrides", json!({})),
        ("recurrenceId", json!("2026-03-17T10:00:00")),
        ("excluded", json!(true)),
    ] {
        let mut wanted = known.clone();
        wanted.insert(name.into(), value);
        let refused = with(&calendar, &[(third, Some(&wanted))], 0).unwrap_err();
        let ConvertError::Invalid(why) = refused else {
            panic!("{name} : {refused:?}");
        };
        assert_eq!(why.property(), name);
    }
    let other = key("20260317T100000");
    for wanted in [None, Some(&known)] {
        assert!(with(&calendar, &[(other, wanted)], 0).is_err());
    }
}

/// Deux règles : le JSON ne dit pas toutes les dates, les occurrences si.
#[test]
fn a_series_with_fixed_dates_is_expanded_right() {
    let two = WEEKLY.replace("SUMMARY", "RRULE:FREQ=MONTHLY;COUNT=2\nSUMMARY");
    let calendar = calendar(&format!("{two}{MOVED}"));
    let view = view(&calendar);
    assert!(view.objects()[0].fixed_dates().is_some());
    let monthly = key("20260402T100000");
    let found = at(&calendar, &view, 0, &[monthly]).remove(0);
    assert_eq!(found.as_ref().unwrap()["start"], "2026-04-02T10:00:00");
    // Une date nouvelle ne s'écrit pas ; le titre d'une exception, si
    let titled = |mut one: Object| {
        one.insert("title".into(), "Bilan".into());
        one
    };
    let wanted = titled(found.unwrap());
    assert!(with(&calendar, &[(monthly, Some(&wanted))], 0).is_err());
    assert!(with(&calendar, &[(monthly, None)], 0).is_err());
    let moved = key("20260309T100000");
    let wanted = titled(at(&calendar, &view, 0, &[moved]).remove(0).unwrap());
    let after = with(&calendar, &[(moved, Some(&wanted))], 0).unwrap();
    assert!(after.source().as_str().contains("SUMMARY:Bilan"));
}

#[test]
fn an_exception_for_the_dates_that_follow_describes_them() {
    let after = MOVED.replace("RECURRENCE-ID", "RECURRENCE-ID;RANGE=THISANDFUTURE");
    let after = after.replace("SUMMARY:Point", "SUMMARY:Nouveau");
    let calendar = calendar(&format!("{WEEKLY}{after}"));
    let view = view(&calendar);
    let keys = ["20260302T100000", "20260316T100000"].map(key);
    let found = at(&calendar, &view, 0, &keys);
    let [first, third] = [0, 1].map(|rank| found[rank].as_ref().unwrap());
    assert_eq!(
        (&first["title"], &first["start"]),
        (&json!("Point"), &json!("2026-03-02T10:00:00"))
    );
    // Un jour et cinq heures plus tard, comme le 9
    assert_eq!(
        (&third["title"], &third["start"]),
        (&json!("Nouveau"), &json!("2026-03-17T15:00:00"))
    );
    assert_eq!(third["duration"], "PT2H");
}

#[test]
fn dates_without_their_series_are_events_of_their_own() {
    let calendar = calendar(MOVED.trim_start());
    let view = view(&calendar);
    assert!(!view.objects()[0].is_series());
    let found = of(&calendar, &view, 0, &year());
    assert_eq!(found.len(), 1);
    assert!(found[0].key.is_none());
    assert!(at(&calendar, &view, 0, &[key("20260309T100000")])[0].is_none());
}

#[test]
fn a_zone_without_a_name_gives_its_dates_in_utc() {
    let calendar = calendar(
        &WEEKLY
            .replace("Europe/Paris", "Maison")
            .replace("RDATE;", "X-R;"),
    );
    let view = view(&calendar);
    let found = of(&calendar, &view, 0, &year());
    // Lu à l'heure de Paris, dit en UTC ; le 30 mars est à l'heure d'été
    let keys: Vec<String> = found
        .iter()
        .map(|one| one.key.unwrap().to_string())
        .collect();
    assert!(
        keys.contains(&"20260302T090000".into()) && keys.contains(&"20260330T080000".into()),
        "{keys:?}"
    );
    let one = at(&calendar, &view, 0, &[key("20260330T080000")])
        .remove(0)
        .unwrap();
    assert_eq!(one["start"], "2026-03-30T08:00:00");
    assert_eq!(one["timeZone"], "Etc/UTC");
}

/// Le 25 octobre, 2 h 30 a lieu deux fois ; le 29 mars, jamais.
#[test]
fn a_zoned_date_of_a_floating_series_is_replaced() {
    let calendar = calendar(
        "BEGIN:VEVENT\nUID:1\nDTSTART:20260101T023000\nDURATION:PT1H\nRDATE;TZID=Europe/Paris:20261027T023000\nEND:VEVENT\n\
BEGIN:VEVENT\nUID:1\nRECURRENCE-ID;TZID=Europe/Paris:20261027T023000\nDTSTART:20261027T050000\nEND:VEVENT",
    );
    let found = of(&calendar, &view(&calendar), 0, &year());
    let starts: Vec<_> = found
        .iter()
        .map(|one| one.start.local.to_string())
        .collect();
    assert_eq!(starts, ["2026-01-01T02:30:00", "2026-10-27T05:00:00"]);
}

#[test]
fn hours_that_repeat_or_are_skipped() {
    // Une seule date, à la seconde des deux heures nommées 2 h 30 : sa place reste la vraie
    let only = calendar(
        "BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Europe/Paris:20260125T033000\nRDATE:20261025T013000Z\nEND:VEVENT",
    );
    let found = of(&only, &view(&only), 0, &year());
    let last = found.last().unwrap();
    assert_eq!(dates(last).0, "2026-10-25T01:30:00Z");
    assert_eq!(last.key, Some(key("20261025T023000")));

    let hours = |start: &str, rule: &str| {
        let start = format!("DTSTART;TZID=Europe/Paris:{start}\nRRULE:FREQ={rule}\n");
        calendar(&format!("BEGIN:VEVENT\nUID:1\n{start}END:VEVENT"))
    };
    let calendar_one = hours("20261025T013000", "HOURLY;COUNT=5");
    let view_one = view(&calendar_one);
    let found = of(&calendar_one, &view_one, 0, &year());
    let keys: BTreeSet<_> = found.iter().map(|one| one.key.unwrap()).collect();
    assert_eq!(keys.len(), found.len());

    let calendar = hours("20260328T023000", "DAILY;COUNT=3");
    let view = view(&calendar);
    for one in of(&calendar, &view, 0, &year()) {
        assert!(at(&calendar, &view, 0, &[one.key.unwrap()])[0].is_some());
    }
}

#[test]
fn an_exhausted_budget_never_hides_a_date() {
    let calendar = calendar(WEEKLY);
    let view = view(&calendar);
    let zones = ZoneResolver::for_calendar(&calendar, &paris());
    let short = &mut Budget::new(3, 10);
    assert!(!view.occurrences(&year(), &zones, short).complete);
    let refused = view.occurrences_at(
        0,
        &[key("20260316T100000")],
        &zones,
        &mut Budget::new(3, 10),
    );
    assert!(matches!(
        refused,
        Err(ConvertError::TooLarge {
            limit: JsonLimit::Work
        })
    ));
}

#[test]
fn dates_without_their_series_come_and_go() {
    let first = json!({
        "@type": "Event", "uid": "a", "title": "Point", "start": "2027-01-11T09:00:00",
        "timeZone": "Europe/Paris", "duration": "PT1H",
        "recurrenceId": "2027-01-11T09:00:00", "recurrenceIdTimeZone": "Europe/Paris"
    });
    let first = first.as_object().unwrap().clone();
    let text = write_event(&first, &WriteOptions::default(), &mut Budget::default()).unwrap();
    let calendar = ical::parse_calendar(text.as_bytes(), &Limits::default());
    let calendar = calendar.unwrap().value;
    let mut second = first.clone();
    second.insert("recurrenceId".into(), "2027-01-18T09:00:00".into());
    second.insert("start".into(), "2027-01-19T14:00:00".into());
    second.insert("timeZone".into(), "Asia/Tokyo".into());

    let both = view(&calendar).add_instance(&second, &mut Budget::default());
    let both = both.unwrap();
    let seen = view(&both);
    let keys: Vec<_> = seen.objects().iter().map(EventObject::instance).collect();
    let expected = ["20270111T090000", "20270118T090000"].map(|text| Some(key(text)));
    assert_eq!(keys, expected);
    assert_eq!(
        seen.objects()[1].public_object()["start"],
        "2027-01-19T14:00:00"
    );
    assert!(both.source().as_str().contains("TZID:Asia/Tokyo"));
    // La même date deux fois, ou un autre UID
    for (name, other) in [("recurrenceId", "2027-01-11T09:00:00"), ("uid", "b")] {
        let mut wanted = second.clone();
        wanted.insert(name.into(), other.into());
        let refused = view(&calendar).add_instance(&wanted, &mut Budget::default());
        assert!(refused.is_err(), "{name}");
    }

    let edits = seen.remove_instance(1).unwrap();
    let left = both.apply(edits, &Limits::default()).unwrap().value;
    assert_eq!(left.source().as_str(), calendar.source().as_str());
}

#[test]
fn what_others_see_is_reduced_in_every_date() {
    let series = json!({
        "@type": "Event", "uid": "a", "title": "Point", "color": "red", "start": "2027-01-11T09:00:00",
        "timeZone": "Europe/Paris", "duration": "PT1H",
        "recurrenceRule": {"@type": "RecurrenceRule", "frequency": "weekly"},
        "recurrenceOverrides": {
            "2027-01-18T09:00:00": {"title": "Relevé"},
            "2027-01-25T09:00:00": {"start": "2027-01-26T10:00:00", "title": "Relevé", "color": null},
            "2027-02-01T09:00:00": {"excluded": true},
            "2027-02-02T09:00:00": {}
        }
    });
    let series = series.as_object().unwrap();
    let limits = &JsonLimits::default();
    let mut read = Vec::new();
    let each = |key: &str, one: Object, _: &mut Budget| {
        read.push((
            key.to_string(),
            one["start"].clone(),
            one.get("color").cloned(),
        ));
        Ok(())
    };
    exceptions(series, limits, &mut budget(), each).unwrap();
    let expected = [
        (
            "2027-01-18T09:00:00",
            "2027-01-18T09:00:00",
            Some(json!("red")),
        ),
        ("2027-01-25T09:00:00", "2027-01-26T10:00:00", None),
        (
            "2027-02-02T09:00:00",
            "2027-02-02T09:00:00",
            Some(json!("red")),
        ),
    ];
    let expected = expected.map(|(key, start, color)| (key.to_string(), json!(start), color));
    assert_eq!(read, expected);

    let hide = |one: &mut Object| one.retain(|name, _| name != "title" && name != "color");
    let seen = restrict(series, hide, limits, &mut budget()).unwrap();
    assert!(!seen.contains_key("title"));
    let dates = json!({
        "2027-01-18T09:00:00": {},
        "2027-01-25T09:00:00": {"start": "2027-01-26T10:00:00"},
        "2027-02-01T09:00:00": {"excluded": true},
        "2027-02-02T09:00:00": {}
    });
    assert_eq!(seen["recurrenceOverrides"], dates);
    let tired = restrict(series, hide, limits, &mut Budget::new(1, 1));
    assert!(matches!(tired, Err(ConvertError::TooLarge { .. })));
}

#[test]
fn the_start_of_an_event_is_the_one_written() {
    let start = |calendar: &Calendar| {
        let zones = ZoneResolver::for_calendar(calendar, &paris());
        let start = view(calendar).start(0, &zones, &mut budget());
        start.unwrap().timestamp.to_string()
    };
    // L'exception déplacée ne compte pas
    let moved = calendar(&format!("{WEEKLY}{MOVED}"));
    assert_eq!(start(&moved), "2026-03-02T09:00:00Z");
    // Sans fuseau, celui de l'agenda
    let floating = calendar("BEGIN:VEVENT\nUID:1\nDTSTART:20260702T100000\nEND:VEVENT\n");
    assert_eq!(start(&floating), "2026-07-02T08:00:00Z");
}

#[test]
fn one_property_is_judged_alone() {
    for (name, value, right) in [
        ("color", json!("red"), true),
        ("color", json!(5), false),
        ("keywords", json!({"toit": true}), true),
        ("keywords", json!({"toit": false}), false),
        ("freeBusyStatus", json!("free"), true),
        ("freeBusyStatus", json!([]), false),
    ] {
        assert_eq!(is_valid(name, &value), right, "{name} {value}");
    }
    let kept = json!({"@type": "ICalComponent", "name": "vevent"});
    for (event, found) in [
        (json!({"title": "iCalendar"}), false),
        (json!({"iCalendar": kept}), true),
        (json!({"locations": {"l": {"iCalendar": kept}}}), true),
        (
            json!({"recurrenceOverrides": {"2027-01-18T09:00:00": {"iCalendar/properties": []}}}),
            true,
        ),
    ] {
        assert_eq!(has_icalendar(event.as_object().unwrap()), found, "{event}");
    }
}
