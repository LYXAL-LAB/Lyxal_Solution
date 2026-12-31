// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas tirés au sort : lignes quelconques, puis séries plausibles dont les dates se comparent.

use super::*;
use proptest::prelude::*;

const NAMES: &[&str] = &[
    "UID",
    "DTSTART",
    "DTSTART",
    "DTEND",
    "DURATION",
    "RECURRENCE-ID",
    "RRULE",
    "RRULE",
    "EXRULE",
    "RDATE",
    "EXDATE",
    "SUMMARY",
    "DESCRIPTION",
    "STYLED-DESCRIPTION",
    "LOCATION",
    "GEO",
    "CLASS",
    "STATUS",
    "TRANSP",
    "PRIORITY",
    "SEQUENCE",
    "CREATED",
    "DTSTAMP",
    "LAST-MODIFIED",
    "COLOR",
    "CATEGORIES",
    "CONCEPT",
    "RELATED-TO",
    "ATTENDEE",
    "ATTENDEE",
    "ORGANIZER",
    "ATTACH",
    "IMAGE",
    "URL",
    "LINK",
    "CONFERENCE",
    "JSPROP",
    "JSPROP",
    "JSID",
    "SHOW-WITHOUT-TIME",
    "X-A",
    "X_B",
    "COMMENT",
    "NAME",
    "LOCATION-TYPE",
    "COORDINATES",
    "CALENDAR-ADDRESS",
    "TRIGGER",
    "TRIGGER",
    "ACTION",
    "ACKNOWLEDGED",
    "REPEAT",
    "REQUEST-STATUS",
];

const PARAMS: &[&str] = &[
    "",
    "",
    "",
    "",
    ";TZID=Europe/Paris",
    ";TZID=America/New_York",
    ";TZID=Maison",
    ";TZID=Inconnu",
    ";TZID=Romance Standard Time",
    ";VALUE=DATE",
    ";VALUE=DATE-TIME",
    ";VALUE=PERIOD",
    ";VALUE=TEXT",
    ";VALUE=URI",
    ";VALUE=BINARY;ENCODING=BASE64",
    ";VALUE=a b",
    ";RANGE=THISANDFUTURE",
    ";RELATED=END",
    ";LANGUAGE=fr",
    ";LANGUAGE=a\u{7}b",
    ";FMTTYPE=text/html",
    ";FMTTYPE=image/png",
    ";DERIVED=TRUE",
    ";JSID=k",
    ";JSID=k",
    ";JSID=a b",
    ";JSID=iCalendar",
    ";JSID=uid",
    ";JSPTR=\"x:a\"",
    ";JSPTR=\"links/k/x:a\"",
    ";JSPTR=\"locations/k/x:a\"",
    ";JSPTR=\"participants/k/x:a\"",
    ";JSPTR=\"x:a~1b\"",
    ";JSPTR=\"x:a~0~1c/d\"",
    ";JSPTR=\"links/k/x:~01\"",
    ";JSPTR=\"x:~2\"",
    ";JSPTR=title",
    ";JSPTR=start",
    ";JSPTR=\"keywords/x\"",
    ";CN=Zoé",
    ";PARTSTAT=ACCEPTED",
    ";PARTSTAT=X",
    ";ROLE=CHAIR",
    ";CUTYPE=ROOM",
    ";RSVP=TRUE",
    ";RSVP=peut-être",
    ";OWNER=TRUE",
    ";EMAIL=a@example.org",
    ";SENT-BY=\"mailto:s%C3%A9@example.org\"",
    ";DELEGATED-TO=\"mailto:b@example.org\"",
    ";MEMBER=\"mailto:g@example.org\",x",
    ";RELTYPE=CHILD,X-Y",
    ";LINKREL=icon",
    ";LABEL=l",
    ";FILENAME=f",
    ";SIZE=3",
    ";DISPLAY=BADGE",
    ";FEATURE=AUDIO,PHONE",
    ";X-A=1,2",
    ";X_B=1",
    ";X-A=a\u{7}b",
    ";CN=a\u{7}b",
    ";;=",
];

const VALUES: &[&str] = &[
    "",
    " ",
    "x",
    "a\u{7}b",
    "a\\,b\\nc,d",
    "@type,iCalendar",
    "calendarAddress",
    "TRUE",
    "PUBLIC",
    "PRIVATE",
    "CONFIRMED",
    "TRANSPARENT",
    "DISPLAY",
    "AUDIO",
    "0",
    "-3",
    "7",
    "1.5;-2",
    "20260105",
    "20260105T100000",
    "20260105T100000Z",
    "20260106T100000",
    "20260107T100000Z",
    "20260112T100000,20260119T100000",
    "20260329T023000",
    "20261025T023000",
    "20260105T100000/PT2H",
    "20260106T100000Z/20260106T110000Z",
    "PT1H",
    "P1D",
    "-PT15M",
    "P1W",
    "P1DT4294967295H1M",
    "-P4294967295DT4294967295H4294967295M4294967295S",
    "P4294967295W",
    "PT4294967296S",
    "4294967295",
    "9223372036854775807",
    "-9223372036854775808",
    "99991231",
    "FREQ=SECONDLY;INTERVAL=4294967295;COUNT=4294967295",
    "FREQ=YEARLY;INTERVAL=4294967295",
    "FREQ=YEARLY;BYMONTHDAY=-31;BYSETPOS=-366;BYYEARDAY=-366",
    "FREQ=MONTHLY;BYDAY=-53SU,53MO;UNTIL=99991231T235959Z",
    "FREQ=DAILY",
    "FREQ=DAILY;COUNT=5",
    "FREQ=WEEKLY;UNTIL=20260301T000000Z",
    "FREQ=HOURLY;INTERVAL=5",
    "FREQ=MONTHLY;BYDAY=2TU;BYSETPOS=1",
    "RSCALE=HEBREW;FREQ=YEARLY",
    "mailto:a@example.org",
    "MAILTO:A@example.org",
    "mailto:b@example.org",
    "https://example.org/a",
    "geo:1,2",
    "data:image/png;base64,SGk=",
    "SGk=",
    "null",
    "{\"@type\":\"Link\"}",
    "{\"a/b\":1\\,\"~\":{\"/\":null}}",
    "[1,{\"a\":null}]",
    "true",
    "\"t\"",
    "99991231T235959Z",
    "00000101",
];

fn lines(from: usize, to: usize) -> impl Strategy<Value = String> {
    let line = (
        prop::sample::select(NAMES),
        prop::collection::vec(prop::sample::select(PARAMS), 0..3),
        prop::sample::select(VALUES),
    );
    let line =
        line.prop_map(|(name, params, value)| format!("{name}{}:{value}\n", params.concat()));
    prop::collection::vec(line, from..to).prop_map(|lines| lines.concat())
}

fn child() -> impl Strategy<Value = String> {
    let name =
        prop::sample::select(&["VALARM", "VALARM", "VLOCATION", "PARTICIPANT", "VRESOURCE"][..]);
    let known = prop::sample::select(
        &[
            "",
            "TRIGGER:-PT5M\n",
            "JSID:k\n",
            "CALENDAR-ADDRESS:mailto:a@example.org\n",
        ][..],
    );
    (name, known, lines(0, 5))
        .prop_map(|(name, known, lines)| format!("BEGIN:{name}\n{known}{lines}END:{name}\n"))
}

fn any_event() -> impl Strategy<Value = String> {
    let known = prop::sample::select(
        &[
            "",
            "UID:1\nDTSTART;TZID=Europe/Paris:20260105T100000\n",
            "UID:1\nDTSTART;VALUE=DATE:20260105\n",
            "UID:1\nDTSTART;TZID=Maison:20260105T100000\n",
            "UID:1\nRECURRENCE-ID;TZID=Europe/Paris:20260112T100000\n",
        ][..],
    );
    (known, lines(0, 12), prop::collection::vec(child(), 0..3)).prop_map(
        |(known, lines, children)| {
            format!(
                "BEGIN:VEVENT\n{known}{lines}{}END:VEVENT\n",
                children.concat()
            )
        },
    )
}

const MAISON: &str = "BEGIN:VTIMEZONE\nTZID:Maison\nBEGIN:STANDARD\nDTSTART:19700101T000000\n\
    TZOFFSETFROM:+0530\nTZOFFSETTO:+0530\nEND:STANDARD\nEND:VTIMEZONE\n";

/// Date d'une série, dans une forme quelconque.
fn date(all_day: bool) -> impl Strategy<Value = (String, String)> {
    let zone = prop::sample::select(
        &[
            ";TZID=Europe/Paris",
            ";TZID=Europe/Paris",
            ";TZID=America/New_York",
            "Z",
            "",
        ][..],
    );
    let day = prop_oneof![0i32..40, 80i32..90, 295i32..302];
    (zone, day, 0i32..3, any::<bool>()).prop_map(move |(zone, day, hour, date)| {
        let day = (jiff::civil::date(2026, 1, 1) + jiff::Span::new().days(day)).strftime("%Y%m%d");
        if all_day || (date && hour == 0) {
            (";VALUE=DATE".into(), day.to_string())
        } else {
            let utc = if zone == "Z" { "Z" } else { "" };
            (
                if utc.is_empty() { zone } else { "" }.into(),
                format!("{day}T0{}3000{utc}", hour + 1),
            )
        }
    })
}

fn rule() -> impl Strategy<Value = String> {
    let frequency =
        prop::sample::select(&["DAILY", "DAILY", "WEEKLY", "MONTHLY", "YEARLY", "HOURLY"][..]);
    let end = prop::sample::select(
        &[
            "",
            ";COUNT=6",
            ";UNTIL=20260402",
            ";UNTIL=20261101T013000Z",
            ";UNTIL=20260329T023000",
        ][..],
    );
    let filter = prop::sample::select(
        &[
            "",
            "",
            ";BYDAY=MO,TH",
            ";BYMONTHDAY=-1,29",
            ";BYMONTH=1,3",
            ";BYHOUR=2,3",
            ";BYDAY=SU;WKST=SU",
            ";BYSETPOS=-1;BYDAY=MO,TU,WE",
        ][..],
    );
    (frequency, 1u8..4, end, filter).prop_map(|(frequency, interval, end, filter)| {
        format!("RRULE:FREQ={frequency};INTERVAL={interval}{end}{filter}\n")
    })
}

fn a_series() -> impl Strategy<Value = String> {
    any::<bool>().prop_flat_map(|all_day| {
        let length = prop::sample::select(&["", "DURATION:PT1H\n", "DURATION:P1D\n"][..]);
        let dates = |name: &'static str| {
            prop::collection::vec(date(all_day), 0..4).prop_map(move |dates| {
                let lines = dates.into_iter().map(|(params, value)| format!("{name}{params}:{value}\n"));
                lines.collect::<String>()
            })
        };
        let exception = (date(all_day), prop::option::of(date(all_day)), length.clone()).prop_map(
            |((params, id), start, length)| {
                let start = start.map(|(params, value)| format!("DTSTART{params}:{value}\n"));
                format!("BEGIN:VEVENT\nUID:1\nRECURRENCE-ID{params}:{id}\n{}{length}SUMMARY:e\nEND:VEVENT\n",
                    start.unwrap_or_default())
            },
        );
        (
            date(all_day), length, prop::option::weighted(0.9, rule()), dates("RDATE"), dates("EXDATE"),
            prop::collection::vec(exception, 0..4),
        )
            .prop_map(|((params, start), length, rule, added, removed, exceptions)| {
                format!("BEGIN:VEVENT\nUID:1\nDTSTART{params}:{start}\n{length}{}{added}{removed}SUMMARY:s\nEND:VEVENT\n{}",
                    rule.unwrap_or_default(), exceptions.concat())
            })
    })
}

proptest! {
    #[test]
    fn any_calendar_is_read(events in prop::collection::vec(any_event(), 1..4)) {
        check(&calendar(&format!("{MAISON}{}", events.concat())));
    }

    /// Une propriété sans ligne garde son nom, `/` et `~` compris.
    #[test]
    fn a_property_keeps_any_name(series in a_series(), name in "[a-z/~:0-9]{1,8}") {
        let calendar = calendar(&series);
        let Ok((view, _)) = read(&calendar) else { return Ok(()) };
        let Some(one) = view.objects().first() else { return Ok(()) };
        let mut wanted = one.object().clone();
        let name = format!("example.org:{name}");
        wanted.insert(name.clone(), json!({ "/~": 1 }));
        let edits = view.edits(0, &wanted, &mut Budget::default()).unwrap();
        let after = calendar.apply(edits, &lyxal_dav::Limits::default()).unwrap().value;
        let after = super::view(&after);
        prop_assert_eq!(&after.objects()[0].object()[&name], &json!({ "/~": 1 }));
    }

    #[test]
    fn json_and_text_have_the_same_dates(series in a_series()) {
        check(&calendar(&series));
    }

    #[test]
    fn a_series_takes_the_properties_of_another(one in a_series(), other in a_series(), mask: u32) {
        write::mix(&calendar(&one), &calendar(&other), mask);
    }

    #[test]
    fn an_event_takes_the_properties_of_another(one in any_event(), other in any_event(), mask: u32) {
        let [one, other] = [one, other].map(|one| calendar(&format!("{MAISON}{one}")));
        write::mix(&one, &other, mask);
    }
}

/// Le modèle écrit vraiment des changements.
#[test]
fn most_changes_are_accepted() {
    use proptest::{strategy::ValueTree, test_runner::TestRunner};
    let mut runner = TestRunner::deterministic();
    let model = (a_series(), a_series(), any::<u32>());
    let accepted = (0..200).filter(|_| {
        let (one, other, mask) = model.new_tree(&mut runner).unwrap().current();
        write::mix(&calendar(&one), &calendar(&other), mask)
    });
    let accepted = accepted.count();
    assert!(accepted > 100, "{accepted}");
}

/// Le modèle compare vraiment des dates.
#[test]
fn most_series_are_compared() {
    use proptest::{strategy::ValueTree, test_runner::TestRunner};
    let mut runner = TestRunner::deterministic();
    let model = a_series();
    let compared = (0..200).filter(|_| {
        let series = model.new_tree(&mut runner).unwrap().current();
        check(&calendar(&series))
    });
    let compared = compared.count();
    assert!(compared > 100, "{compared}");
}
