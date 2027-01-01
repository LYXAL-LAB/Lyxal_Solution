// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture : éditions d'un agenda, et événements neufs.

use super::*;
use lyxal_dav::{
    jscalendar::write_event,
    json::{ConvertError, WriteOptions},
    Limits,
};

/// Classe et propriété d'un refus.
fn why(error: &ConvertError) -> String {
    match error {
        ConvertError::Invalid(name) => format!("invalid {}", name.property()),
        ConvertError::Unwritable(name) => format!("unwritable {}", name.property()),
        ConvertError::UnknownBlob(name) => format!("blob {}", name.property()),
        other => format!("{other:?}"),
    }
}

/// Lignes logiques d'un texte.
fn unfolded(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let text = text.replace("\n ", "").replace("\n\t", "");
    text.lines().map(str::to_string).collect()
}

/// Lignes parties et lignes venues.
fn difference(before: &str, after: &str) -> (Vec<String>, Vec<String>) {
    let (mut gone, mut come) = (unfolded(before), Vec::new());
    for line in unfolded(after) {
        match gone.iter().position(|one| *one == line) {
            Some(place) => {
                gone.remove(place);
            }
            None => come.push(line),
        }
    }
    (gone, come)
}

fn edited(calendar: &Calendar, view: &EventView<'_>, rank: usize, wanted: &Object) -> Calendar {
    let edits = view.edits(rank, wanted, &mut Budget::default());
    let edits = edits.unwrap_or_else(|error| {
        panic!(
            "{}\n{}\n{:#?}",
            why(&error),
            calendar.source().as_str(),
            Value::from(wanted.clone())
        )
    });
    calendar.apply(edits, &Limits::default()).unwrap().value
}

/// Changer le seul titre réussit toujours, et ne touche que lui.
pub fn titles(calendar: &Calendar, view: &EventView<'_>) {
    let before = calendar.source().as_str();
    for (rank, one) in view.objects().iter().enumerate().take(20) {
        let same = view.edits(rank, one.object(), &mut Budget::default());
        assert!(same.unwrap().is_empty());
        for mut wanted in [one.object().clone(), one.public_object()] {
            wanted.insert("title".into(), "Titre neuf".into());
            let after = edited(calendar, view, rank, &wanted);
            let (gone, come) = difference(before, after.source().as_str());
            for line in gone.iter().chain(&come) {
                let name = line.split([';', ':']).next().unwrap().to_uppercase();
                assert!(
                    ["SUMMARY", "JSPROP"].contains(&name.as_str()),
                    "{gone:?} {come:?}\n{before}"
                );
            }
        }
    }
}

/// Caractère de contrôle, année ou durée hors de toute raison : ce qui peut ne pas s'écrire.
pub fn is_extreme(calendar: &Calendar) -> bool {
    let text = unfolded(calendar.source().as_str()).join("\n");
    let is_control = |one: char| one.is_control() && !['\n', '\t'].contains(&one);
    let mut numbers = text.split(|one: char| !one.is_ascii_digit());
    text.contains(is_control)
        || numbers.any(|number| match number.len() {
            0..=7 => false,
            8 => !("1600".."2400").contains(&number),
            _ => true,
        })
}

/// Série qui finit à une heure sautée au printemps : elle a deux sens en UTC.
fn ends_in_a_gap(object: &Object) -> bool {
    let until = &object
        .get("recurrenceRule")
        .map_or(&Value::Null, |rule| &rule["until"]);
    until.as_str().is_some_and(|until| until.contains("T02:"))
}

/// Deux occurrences voulues au même instant, l'une à une heure sautée au printemps : l'iCalendar ne
/// sait pas retirer l'une et garder l'autre.
fn meets_in_a_gap(object: &Object) -> bool {
    let all = object.get("recurrenceOverrides").and_then(Value::as_object);
    all.is_some_and(|all| {
        let mut keys = all.keys().filter(|key| key.contains("T02:"));
        keys.any(|key| all.contains_key(&key.replace("T02:", "T03:")))
    })
}

/// URI sur plusieurs lignes : aucune propriété de ce type ne la porte.
fn has_broken_uri(value: &Value) -> bool {
    const TEXTS: [&str; 4] = ["title", "description", "name", "keywords"];
    let broken = |text: &str| text.contains('\n');
    let has = |(name, value): (&String, &Value)| {
        !TEXTS.contains(&name.as_str())
            && (broken(name) || value.as_str().is_some_and(broken) || has_broken_uri(value))
    };
    value.as_object().is_some_and(|one| one.iter().any(has))
}

/// Un événement neuf fait des mêmes propriétés a les mêmes dates.
pub fn copies(calendar: &Calendar, view: &EventView<'_>, window: &Window) {
    for one in view.objects().iter().take(20) {
        let mut public = one.public_object();
        public.remove("prodId");
        if !public.contains_key("start") {
            continue;
        }
        let written = write_event(&public, &WriteOptions::default(), &mut Budget::default());
        let text = match written {
            Ok(text) => text,
            Err(_)
                if is_extreme(calendar)
                    || ends_in_a_gap(&public)
                    || has_broken_uri(&public.clone().into()) =>
            {
                continue
            }
            Err(error) => {
                panic!(
                    "{}\n{}\n{:#?}",
                    why(&error),
                    calendar.source().as_str(),
                    Value::from(public)
                );
            }
        };
        let copy = ical::parse_calendar(text.as_bytes(), &Limits::default());
        let copy = copy.unwrap().value;
        let read = super::view(&copy);
        assert_eq!(read.objects().len(), 1);
        // Les mêmes dates que l'écriture naïve de ces essais.
        let expected = super::write(&public);
        let expected = common::calendar(&expected.join("\n"));
        if let (Some(before), Some(after)) =
            (occurrences(&expected, window), occurrences(&copy, window))
        {
            assert_eq!(before, after, "{text}\n{}", expected.source().as_str());
        }
    }
}

const PARIS: &str = "BEGIN:VTIMEZONE\nTZID:Europe/Paris\nBEGIN:STANDARD\nDTSTART:19961027T030000\n\
    TZOFFSETFROM:+0200\nTZOFFSETTO:+0100\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\nEND:STANDARD\n\
    BEGIN:DAYLIGHT\nDTSTART:19810329T020000\nTZOFFSETFROM:+0100\nTZOFFSETTO:+0200\n\
    RRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\nEND:DAYLIGHT\nEND:VTIMEZONE\n";

/// Série du lundi, avec ces lignes et ces exceptions.
fn weekly(lines: &str, exceptions: &str) -> Calendar {
    calendar(&format!(
        "{PARIS}BEGIN:VEVENT\nUID:1\nDTSTAMP:20260101T000000Z\nDTSTART;TZID=Europe/Paris:20260302T100000\n\
        DTEND;TZID=Europe/Paris:20260302T110000\nRRULE:FREQ=WEEKLY;COUNT=6\nSUMMARY:Point\nX-A:1\n\
        {lines}END:VEVENT{exceptions}"
    ))
}

const MOVED: &str = "\nBEGIN:VEVENT\nUID:1\nDTSTAMP:20260101T000000Z\n\
    RECURRENCE-ID;TZID=Europe/Paris:20260309T100000\nDTSTART;TZID=Europe/Paris:20260309T150000\n\
    DTEND;TZID=Europe/Paris:20260309T160000\nSUMMARY:Point\nX-A:1\nEND:VEVENT";
const RENAMED: &str = "\nBEGIN:VEVENT\nUID:1\nDTSTAMP:20260101T000000Z\n\
    RECURRENCE-ID;TZID=Europe/Paris:20260316T100000\nDTSTART;TZID=Europe/Paris:20260316T100000\n\
    DTEND;TZID=Europe/Paris:20260316T110000\nSUMMARY:Bilan\nX-A:1\nEND:VEVENT";

/// Prend à un autre événement les propriétés que `mask` désigne. Accepté, le texte a les dates
/// voulues ; vrai s'il l'est.
pub fn mix(calendar: &Calendar, other: &Calendar, mask: u32) -> bool {
    let (Ok((view, _)), Ok((from, _))) = (super::read(calendar), super::read(other)) else {
        return false;
    };
    let (Some(one), Some(from)) = (view.objects().first(), from.objects().first()) else {
        return false;
    };
    let mut wanted = one.object().clone();
    let from = from.public_object();
    let names: BTreeSet<String> = wanted.keys().chain(from.keys()).cloned().collect();
    const FIXED: [&str; 7] = [
        "@type",
        "version",
        "uid",
        "prodId",
        "method",
        "recurrenceId",
        "recurrenceIdTimeZone",
    ];
    let names = names.iter().filter(|name| !FIXED.contains(&name.as_str()));
    for (rank, name) in names.enumerate() {
        if mask >> (rank % 32) & 1 == 1 {
            match from.get(name) {
                Some(value) => wanted.insert(name.clone(), value.clone()),
                None => wanted.remove(name),
            };
        }
    }
    let Ok(edits) = view.edits(0, &wanted, &mut Budget::default()) else {
        return false;
    };
    let after = calendar.apply(edits, &Limits::default()).unwrap().value;
    let alone = view.objects().len() == 1 && !wanted.contains_key("recurrenceId");
    if one.fixed_dates().is_some()
        || !alone
        || has_lost_exception(calendar)
        || meets_in_a_gap(&wanted)
    {
        return true;
    }
    let expected = super::write(&wanted);
    if expected.is_empty() {
        return true;
    }
    let expected = common::calendar(&expected.join("\n"));
    let window = common::window("1990-01-01T00:00:00Z", "2032-01-01T00:00:00Z");
    if let (Some(wanted), Some(found)) = (
        occurrences(&expected, &window),
        occurrences(&after, &window),
    ) {
        let texts = [calendar, &expected, &after].map(|one| one.source().as_str());
        assert_eq!(wanted, found, "{}", texts.join("\n--\n"));
    }
    true
}

/// Applique un changement à l'objet complet ; rend l'agenda et les lignes parties et venues.
fn change(
    calendar: &Calendar,
    change: impl FnOnce(&mut Value),
) -> (Calendar, Vec<String>, Vec<String>) {
    let view = super::view(calendar);
    let mut wanted = Value::from(view.objects()[0].object().clone());
    change(&mut wanted);
    let after = edited(calendar, &view, 0, wanted.as_object().unwrap());
    let (gone, come) = difference(calendar.source().as_str(), after.source().as_str());
    (after, gone, come)
}

fn refusal(calendar: &Calendar, change: impl FnOnce(&mut Value)) -> String {
    let view = super::view(calendar);
    let mut wanted = Value::from(view.objects()[0].object().clone());
    change(&mut wanted);
    let wanted = wanted.as_object().unwrap();
    let refused = view.edits(0, wanted, &mut Budget::default());
    why(&refused.unwrap_err())
}

fn starts(calendar: &Calendar) -> Vec<String> {
    let window = common::window("2026-01-01T00:00:00Z", "2027-01-01T00:00:00Z");
    let all = occurrences(calendar, &window).unwrap();
    all.into_iter().map(|(start, _)| start).collect()
}

#[test]
fn the_title_of_a_series_reaches_the_exceptions_that_share_it() {
    let before = weekly("", &format!("{MOVED}{RENAMED}"));
    let (after, gone, come) = change(&before, |one| one["title"] = json!("Revue"));
    assert_eq!(gone, ["SUMMARY:Point", "SUMMARY:Point"]);
    assert_eq!(come, ["SUMMARY:Revue", "SUMMARY:Revue"]);
    assert_eq!(starts(&before), starts(&after));
}

#[test]
fn an_unwritable_parameter_does_not_lock_the_title() {
    let calendar = common::event("SUMMARY;LANGUAGE=\u{7};X-A=\u{7};X-B=1:Avant\n");
    let (after, ..) = change(&calendar, |one| one["title"] = json!("Après"));
    let text = unfolded(after.source().as_str());
    assert!(
        text.contains(&"SUMMARY;X-B=1:Après".to_string()),
        "{text:?}"
    );
    let refused = refusal(&calendar, |one| {
        one["iCalendar"]["convertedProperties"]["title"]["parameters"]["x-b"] = json!("\u{7}");
        one["title"] = json!("Après");
    });
    assert_eq!(refused, "unwritable title");
}

#[test]
fn a_bad_extension_neither_hides_the_others_nor_locks_the_title() {
    let calendar = common::event("JSPROP;JSPTR=\"x:a\":1\nJSPROP;JSPTR=title:{}\n");
    let (after, ..) = change(&calendar, |one| {
        assert_eq!(one["x:a"], 1);
        one["title"] = json!("Après");
    });
    let one = &super::view(&after).objects()[0].public_object();
    assert_eq!((&one["x:a"], &one["title"]), (&json!(1), &json!("Après")));
}

#[test]
fn what_the_caller_changes_is_all_that_changes() {
    let before = weekly("SEQUENCE:1\nLAST-MODIFIED:20260101T000000Z\n", "");
    let (_, gone, come) = change(&before, |one| {
        one["title"] = json!("Revue");
        one["sequence"] = json!(2);
        one["updated"] = json!("2026-02-01T08:00:00Z");
    });
    assert_eq!(gone.len(), 4);
    assert_eq!(
        come,
        [
            "DTSTAMP:20260201T080000Z",
            "SUMMARY:Revue",
            "SEQUENCE:2",
            "LAST-MODIFIED:20260201T080000Z"
        ]
    );
}

#[test]
fn an_exception_is_created_changed_excluded_and_given_back() {
    let key = "2026-03-23T10:00:00";
    let alarm = "BEGIN:VALARM\nUID:a\nACTION:DISPLAY\nTRIGGER:-PT5M\nDESCRIPTION:x\nEND:VALARM\n";
    let before = weekly(alarm, "");
    let (created, gone, come) = change(&before, |one| {
        one["recurrenceOverrides"] = json!({ key: {"start": "2026-03-23T14:00:00"} });
    });
    assert_eq!(gone, [""; 0]);
    // Lignes inconnues et alarmes de la série comprises.
    for line in [
        "RECURRENCE-ID;TZID=Europe/Paris:20260323T100000",
        "DTSTART;TZID=Europe/Paris:20260323T140000",
        "DTEND;TZID=Europe/Paris:20260323T150000",
        "SUMMARY:Point",
        "X-A:1",
        "TRIGGER:-PT5M",
    ] {
        assert!(come.iter().any(|one| one == line), "{line} {come:?}");
    }
    assert_eq!(starts(&created).len(), 6);
    assert!(starts(&created).contains(&"2026-03-23T13:00:00Z".to_string()));

    let (changed, gone, come) = change(&created, |one| {
        one["recurrenceOverrides"][key]["title"] = json!("Autre");
    });
    assert_eq!(
        (gone, come),
        (vec!["SUMMARY:Point".into()], vec!["SUMMARY:Autre".into()])
    );

    let (excluded, _, come) = change(&changed, |one| {
        one["recurrenceOverrides"] = json!({ key: {"excluded": true} });
    });
    assert_eq!(come, ["EXDATE;TZID=Europe/Paris:20260323T100000"]);
    assert_eq!(starts(&excluded).len(), 5);

    let (back, gone, come) = change(&excluded, |one| {
        one.as_object_mut().unwrap().remove("recurrenceOverrides");
    });
    assert_eq!(gone, ["EXDATE;TZID=Europe/Paris:20260323T100000"]);
    assert_eq!(come, [""; 0]);
    assert_eq!(back.source().as_str(), before.source().as_str());
}

#[test]
fn dates_share_their_line() {
    let before = weekly(
        "EXDATE;TZID=Europe/Paris:20260309T100000,20260316T100000,20260323T100000\n\
        RDATE;TZID=Europe/Paris:20260501T100000,20260502T100000\n",
        "",
    );
    let (after, gone, come) = change(&before, |one| {
        let dates = one["recurrenceOverrides"].as_object_mut().unwrap();
        dates.remove("2026-03-16T10:00:00");
        dates.remove("2026-05-01T10:00:00");
    });
    assert_eq!(gone.len(), 2);
    assert_eq!(
        come,
        [
            "EXDATE;TZID=Europe/Paris:20260309T100000,20260323T100000",
            "RDATE;TZID=Europe/Paris:20260502T100000"
        ]
    );
    assert_eq!(starts(&after).len(), 5);

    // Une date hors de la règle demande un `RDATE`, une date de la règle n'en veut pas.
    let (after, gone, come) = change(&weekly("", ""), |one| {
        one["recurrenceOverrides"] = json!({
            "2026-03-09T10:00:00": {"title": "a"},
            "2026-03-10T10:00:00": {},
            "2026-03-11T10:00:00": {"title": "b"},
        });
    });
    assert_eq!(gone, [""; 0]);
    let added = "RDATE;TZID=Europe/Paris:20260310T100000,20260311T100000";
    assert!(come.iter().any(|line| line == added), "{come:?}");
    assert_eq!(starts(&after).len(), 8);
}

#[test]
fn a_series_moves_with_its_exceptions() {
    // Le changement d'heure tombe pendant la série.
    let before = weekly("EXDATE;TZID=Europe/Paris:20260330T100000\n", RENAMED);
    let (after, _, _) = change(&before, |one| {
        one["start"] = json!("2026-03-02T11:00:00");
        one["recurrenceOverrides"] = json!({
            "2026-03-16T11:00:00": {"title": "Bilan"},
            "2026-03-30T11:00:00": {"excluded": true},
        });
    });
    let moved = starts(&after);
    assert_eq!(moved.len(), 5);
    assert!(moved.contains(&"2026-03-16T10:00:00Z".into()));
    assert!(moved.contains(&"2026-04-06T09:00:00Z".into()));

    let (after, _, come) = change(&before, |one| one["timeZone"] = json!("America/New_York"));
    assert!(come.contains(&"TZID:America/New_York".to_string()));
    let text = after.source().as_str();
    assert!(!text.contains("Europe/Paris"), "{text}");
    assert_eq!(starts(&after).len(), 5);
    assert!(starts(&after).contains(&"2026-03-16T14:00:00Z".to_string()));
}

#[test]
fn frozen_dates_refuse_dates_only() {
    let causes = [
        weekly("RRULE:FREQ=DAILY;COUNT=3\n", ""),
        weekly("EXRULE:FREQ=DAILY;COUNT=1\n", ""),
        weekly("", &MOVED.replace("RECURRENCE-ID;", "RECURRENCE-ID;RANGE=THISANDFUTURE;")),
        calendar(
            "BEGIN:VTIMEZONE\nTZID:Maison\nBEGIN:STANDARD\nDTSTART:19700101T000000\n\
            TZOFFSETFROM:+0530\nTZOFFSETTO:+0530\nEND:STANDARD\nEND:VTIMEZONE\nBEGIN:VEVENT\nUID:1\n\
            DTSTART;TZID=Maison:20260302T100000\nRRULE:FREQ=DAILY;COUNT=4\nSUMMARY:Point\nEND:VEVENT",
        ),
    ];
    for one in causes {
        assert!(single(&one).fixed_dates().is_some());
        let (after, _, come) = change(&one, |one| {
            one["title"] = json!("Revue");
            one["locations"] = json!({"a": {"@type": "Location", "name": "Salle"}});
        });
        assert!(come.contains(&"SUMMARY:Revue".to_string()));
        assert_eq!(starts(&one), starts(&after));
        let start = refusal(&one, |one| one["start"] = json!("2026-03-03T10:00:00"));
        assert_eq!(start, "unwritable start");
        let rule = refusal(&one, |one| one["recurrenceRule"]["count"] = json!(2));
        assert_eq!(rule, "unwritable recurrenceRule");
        let patch = refusal(&one, |one| {
            one["recurrenceOverrides"]["2026-03-03T10:00:00"] = json!({"excluded": true});
        });
        assert_eq!(patch, "unwritable recurrenceOverrides");
    }
}

#[test]
fn an_unknown_zone_gives_way_to_a_known_one() {
    let before = calendar(
        "BEGIN:VTIMEZONE\nTZID:Maison\nBEGIN:STANDARD\nDTSTART:19700101T000000\n\
        TZOFFSETFROM:+0530\nTZOFFSETTO:+0530\nEND:STANDARD\nEND:VTIMEZONE\nBEGIN:VEVENT\nUID:1\n\
        DTSTART;TZID=Maison:20260302T100000\nDTEND;TZID=Maison:20260302T110000\nSUMMARY:Point\nEND:VEVENT",
    );
    let object = single(&before);
    assert_eq!(object.object()["start"], "2026-03-02T04:30:00");
    let (_, gone, _) = change(&before, |one| one["title"] = json!("Revue"));
    assert_eq!(gone, ["SUMMARY:Point"]);
    for (zone, start, instant) in [
        (
            "Europe/Paris",
            "2026-03-02T09:00:00",
            "2026-03-02T08:00:00Z",
        ),
        ("Etc/UTC", "2026-03-02T09:00:00", "2026-03-02T09:00:00Z"),
    ] {
        let (after, _, _) = change(&before, |one| {
            one["start"] = json!(start);
            one["timeZone"] = json!(zone);
        });
        assert!(!after.source().as_str().contains("Maison"));
        assert_eq!(starts(&after), [instant]);
        assert_eq!(single(&after).object()["duration"], "PT1H");
    }
}

#[test]
fn an_invitation_cannot_be_smuggled() {
    let one = event("DTSTART:20260302T100000Z\nSUMMARY:x\nX-A:1");
    for line in [
        json!(["attendee", {}, "cal-address", "mailto:a@example.org"]),
        json!(["ORGANIZER", {}, "cal-address", "mailto:a@example.org"]),
        json!(["rrule", {}, "recur", {"freq": "DAILY"}]),
        json!(["recurrence-id", {}, "date-time", "2026-03-02T10:00:00Z"]),
        json!(["jsprop", {"jsptr": "participants"}, "text", "{}"]),
        json!(["x-a", {}, "text"]),
    ] {
        let refused = refusal(&one, |one| {
            let lines = one["iCalendar"]["properties"].as_array_mut();
            lines.unwrap().push(line.clone());
        });
        assert_eq!(refused, "unwritable iCalendar", "{line}");
    }
    let line = json!(["attendee", {}, "cal-address", "mailto:a@example.org"]);
    let hidden = json!({"@type": "ICalComponent", "name": "vevent", "properties": [line]});
    let refused = refusal(&weekly("", ""), |one| {
        one["recurrenceOverrides"] = json!({"2026-03-09T10:00:00": {"iCalendar": hidden}});
    });
    assert_eq!(refused, "unwritable iCalendar");
    let mut person = hidden.clone();
    person["name"] = json!("participant");
    person["properties"] = json!([[
        "calendar-address",
        {},
        "cal-address",
        "mailto:b@example.org"
    ]]);
    let refused = refusal(&one, |one| {
        one["participants"] = json!({
            "a": {"@type": "Participant", "calendarAddress": "mailto:a@example.org", "iCalendar": person}
        });
    });
    assert_eq!(refused, "unwritable iCalendar");
    let component = refusal(&one, |one| {
        one["iCalendar"]["components"] = json!([["valarm", [], []]]);
    });
    assert_eq!(component, "unwritable iCalendar");
}

#[test]
fn who_shares_the_address_of_the_organizer_is_kept() {
    for organizer in ["ORGANIZER", "ORGANIZER;CN=O"] {
        for owner in [
            ";EMAIL=a@example.org",
            ";EMAIL=a@example.org;OWNER=TRUE",
            ";SENT-BY=\"mailto:s@example.org\"",
        ] {
            let calendar = common::event(&format!(
                "DTSTART:20260105T090000Z\n{organizer}:urn:x\nATTENDEE{owner}:urn:x\n"
            ));
            let read = super::view(&calendar).objects()[0].public_object();
            let written = write_event(&read, &WriteOptions::default(), &mut Budget::default());
            let written = written.unwrap();
            let copy = ical::parse_calendar(written.as_bytes(), &Limits::default());
            let copy = copy.unwrap().value;
            let copy = super::view(&copy).objects()[0].public_object();
            for name in ["participants", "sentBy", "organizerCalendarAddress"] {
                assert_eq!(copy.get(name), read.get(name));
            }
        }
    }
}

#[test]
fn what_is_not_an_event_is_refused() {
    let one = event("DTSTART:20260302T100000Z\nSUMMARY:x");
    let refused = |name: &str, value: Value| refusal(&one, |one| one[name] = value);
    assert_eq!(refused("title", json!(3)), "invalid title");
    assert_eq!(refused("start", json!("demain")), "invalid start");
    assert_eq!(refused("uid", json!("autre")), "unwritable uid");
    assert_eq!(refused("version", json!("1.0")), "unwritable version");
    assert_eq!(refused("@type", json!("Task")), "invalid @type");
    let view = super::view(&one);
    let object = view.objects()[0].object();
    assert!(view.edits(1, object, &mut Budget::default()).is_err());
    let mut wanted = object.clone();
    wanted.insert("title".into(), "y".into());
    let refused = view.edits(0, &wanted, &mut Budget::new(1, 1)).unwrap_err();
    assert_eq!(
        refused,
        ConvertError::TooLarge {
            limit: JsonLimit::Work
        }
    );
}

#[test]
fn a_new_event_says_all_it_is_given() {
    let wanted = json!({
        "@type": "Event",
        "version": "2.0",
        "uid": "neuf",
        "updated": "2026-01-01T00:00:00Z",
        "title": "Atelier; suite",
        "locale": "fr",
        "description": "<p>Bonjour</p>",
        "descriptionContentType": "text/html",
        "start": "2026-03-02T10:00:00",
        "timeZone": "Europe/Paris",
        "duration": "PT1H30M",
        "status": "tentative",
        "freeBusyStatus": "free",
        "privacy": "private",
        "priority": 5,
        "color": "teal",
        "keywords": {"a": true, "b": true},
        "categories": {"https://example.org/c": true},
        "recurrenceRule": {"@type": "RecurrenceRule", "frequency": "weekly", "byDay": [{"@type": "NDay", "day": "mo"}]},
        "recurrenceOverrides": {
            "2026-03-09T10:00:00": {"excluded": true},
            "2026-03-16T10:00:00": {"title": "Bilan", "participants/b/participationStatus": "declined"},
        },
        "locations": {"l": {"@type": "Location", "name": "Salle"}},
        "virtualLocations": {"v": {"@type": "VirtualLocation", "uri": "https://example.org/v", "name": "Visio"}},
        "links": {"p": {"@type": "Link", "href": "https://example.org/a.pdf", "rel": "enclosure", "contentType": "application/pdf"}},
        "organizerCalendarAddress": "mailto:a@example.org",
        "participants": {
            "a": {"@type": "Participant", "calendarAddress": "mailto:a@example.org", "isOwner": true, "name": "A"},
            "b": {"@type": "Participant", "calendarAddress": "mailto:b@example.org", "participationStatus": "needs-action", "expectReply": true},
        },
        "alerts": {"r": {"@type": "Alert", "trigger": {"@type": "OffsetTrigger", "offset": "-PT15M"}, "action": "display"}},
        "relatedTo": {"autre": {"@type": "Relation", "relation": {"parent": true}}},
        "example.org:x": {"n": [1, 2]},
    });
    let wanted = wanted.as_object().unwrap();
    let text = write_event(wanted, &WriteOptions::default(), &mut Budget::default());
    let text = text.unwrap_or_else(|error| panic!("{}", why(&error)));
    let copy = ical::parse_calendar(text.as_bytes(), &Limits::default());
    let copy = copy.unwrap().value;
    let mut read = single(&copy).public_object();
    read.remove("prodId");
    assert_eq!(Value::from(read), Value::from(wanted.clone()), "{text}");
}
