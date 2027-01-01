// SPDX-License-Identifier: AGPL-3.0-only

//! Une date d'une série quelconque renommée et une autre retirée. Ce qui est accepté se relit : la
//! première a son titre, la seconde n'existe plus.
#![no_main]

use jiff::{ToSpan, Timestamp};
use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    ical::parse_calendar,
    json::ReadOptions,
    jscalendar::{EventView, RecurrenceKey},
    recur::Window,
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};

const TITLE: &str = "Titre propre";

/// Un dixième de celui d'une requête, qui prend plusieurs secondes sous ASan.
fn tenth() -> Budget {
    Budget::new(200_000, 50_000)
}

fuzz_target!(|data: &[u8]| {
    let Ok(parsed) = parse_calendar(data, &Limits::default()) else {
        return;
    };
    let zones = ZoneResolver::for_calendar(&parsed.value, &Zone::Utc);
    let options = ReadOptions::default();
    let Ok(read) = EventView::read(&parsed.value, &zones, &mut tenth(), &options) else {
        return;
    };
    let view = read.value;
    let mut budget = tenth();
    let first = view.start(0, &zones, &mut budget).map(|at| at.timestamp);
    let Ok(end) = first.unwrap_or(Timestamp::UNIX_EPOCH).checked_add((24 * 400).hours()) else {
        return;
    };
    let window = Window { start: None, end };
    let found = view.occurrences(&window, &zones, &mut budget).found;
    let keys: Vec<RecurrenceKey> = found
        .iter()
        .filter(|one| one.object == 0)
        .filter_map(|one| one.key)
        .collect();
    let [renamed, .., removed] = keys[..] else {
        return;
    };
    assert_eq!(renamed.to_string().parse().ok(), Some(renamed));
    assert_eq!(RecurrenceKey::from_local(&renamed.local()), Some(renamed));

    let mut budget = match data.len() % 4 {
        0 => Budget::new(data.len() as u64, 10),
        _ => tenth(),
    };
    let Ok(dates) = view.occurrences_at(0, &[renamed], &zones, &mut budget) else {
        return;
    };
    let Some(Some(mut date)) = dates.into_iter().next() else {
        return;
    };
    date.insert("title".into(), TITLE.into());
    let changes = [(renamed, Some(&date)), (removed, None)];
    let Ok(wanted) = view.with_occurrences(0, &changes, &zones, &mut budget) else {
        return;
    };
    let Ok(edits) = view.edits(0, &wanted, &mut budget) else {
        return;
    };
    let Ok(after) = parsed.value.apply(edits, &Limits::default()) else {
        return;
    };
    let zones = ZoneResolver::for_calendar(&after.value, &Zone::Utc);
    let Ok(read) = EventView::read(&after.value, &zones, &mut tenth(), &options) else {
        return;
    };
    let both = [renamed, removed];
    let dates = read.value.occurrences_at(0, &both, &zones, &mut tenth());
    if let Ok(dates) = dates {
        let title = dates[0].as_ref().and_then(|one| one.get("title"));
        assert_eq!(title, Some(&TITLE.into()), "titre perdu");
        assert!(dates[1].is_none(), "date encore là");
    }
});
