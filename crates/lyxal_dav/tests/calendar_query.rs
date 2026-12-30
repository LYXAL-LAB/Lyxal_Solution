// SPDX-License-Identifier: AGPL-3.0-only

//! `calendar-query`, `calendar-data` et `MKCALENDAR` (RFC 4791 §5.3.1, §7.8 et §9.6), demandés au
//! moteur. Les agendas de `rfc` sont ceux de l'annexe B, exemples du §7.8.

mod support;

use std::sync::Arc;
use support::{
    client::{ask, send, Budget, Reply},
    memory_store::{MemoryStore, Node, NodeKind},
};

const CAL: &str = "/dav/alpha/calendars/jean/pro/";
const EST: &str = "BEGIN:VTIMEZONE\nTZID:US/Eastern\nBEGIN:STANDARD\nDTSTART:20001029T020000\n\
    RRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10\nTZOFFSETFROM:-0400\nTZOFFSETTO:-0500\nEND:STANDARD\n\
    BEGIN:DAYLIGHT\nDTSTART:20000402T020000\nRRULE:FREQ=YEARLY;BYDAY=1SU;BYMONTH=4\n\
    TZOFFSETFROM:-0500\nTZOFFSETTO:-0400\nEND:DAYLIGHT\nEND:VTIMEZONE\n";

fn object(content: &str) -> String {
    let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n{content}END:VCALENDAR\n");
    text.replace('\n', "\r\n")
}

fn store(page: Option<usize>, objects: &[(&str, String)]) -> Arc<MemoryStore> {
    let store = page.map_or_else(MemoryStore::new, MemoryStore::paged);
    store.add(CAL, Node::new(NodeKind::Calendar { id: 7 }));
    for (name, text) in objects {
        store.add_object(&format!("{CAL}{name}.ics"), text);
    }
    Arc::new(store)
}

fn rfc(page: Option<usize>) -> Arc<MemoryStore> {
    let event = |uid: &str, rest: &str| {
        format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20060206T001102Z\n{rest}END:VEVENT\n")
    };
    let todo = |uid: &str, rest: &str| {
        object(&format!(
            "BEGIN:VTODO\nUID:{uid}\nDTSTAMP:20060205T235335Z\n{rest}END:VTODO\n"
        ))
    };
    let first = event(
        "1",
        "DTSTART;TZID=US/Eastern:20060102T100000\nDURATION:PT1H\nSUMMARY:Event #1\nDESCRIPTION:Go Steelers!\n",
    );
    let series = event(
        "2",
        "DTSTART;TZID=US/Eastern:20060102T120000\nDURATION:PT1H\nRRULE:FREQ=DAILY;COUNT=5\nSUMMARY:Event #2\n",
    );
    let bis = event(
        "2",
        "DTSTART;TZID=US/Eastern:20060104T140000\nDURATION:PT1H\nRECURRENCE-ID;TZID=US/Eastern:20060104T120000\nSUMMARY:Event #2 bis\n",
    );
    let third = event(
        "3",
        "ATTENDEE;PARTSTAT=ACCEPTED;ROLE=CHAIR:mailto:cyrus@example.com\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:lisa@example.com\nDTSTART;TZID=US/Eastern:20060104T100000\nDURATION:PT1H\nORGANIZER:mailto:cyrus@example.com\nSTATUS:TENTATIVE\nSUMMARY:Event #3\n",
    );
    let objects = [
        ("abcd1", object(&format!("{EST}{first}"))),
        ("abcd2", object(&format!("{EST}{series}{bis}"))),
        ("abcd3", object(&format!("{EST}{third}"))),
        (
            "abcd4",
            todo("4", "DUE;VALUE=DATE:20060106\nSTATUS:NEEDS-ACTION\nSUMMARY:Task #1\nBEGIN:VALARM\nACTION:AUDIO\nTRIGGER;RELATED=START:-PT10M\nEND:VALARM\n"),
        ),
        (
            "abcd5",
            todo("5", "DTSTART:20060106T100000Z\nDUE:20060106T120000Z\nSTATUS:NEEDS-ACTION\nSUMMARY:Task #2\nBEGIN:VALARM\nACTION:AUDIO\nTRIGGER;RELATED=START:-PT10M\nEND:VALARM\n"),
        ),
        ("abcd6", todo("6", "COMPLETED:20051223T122322Z\nDUE;VALUE=DATE:20051222\nSTATUS:COMPLETED\nSUMMARY:Task #3\n")),
        ("abcd7", todo("7", "DUE;VALUE=DATE:20060101\nSTATUS:CANCELLED\nSUMMARY:Task #4\n")),
    ];
    store(page, &objects)
}

fn query(store: &Arc<MemoryStore>, data: &str, filter: &str) -> Reply {
    let filter =
        format!("<C:filter><C:comp-filter name=\"VCALENDAR\">{filter}</C:comp-filter></C:filter>");
    raw_query(store, data, &filter)
}

fn raw_query(store: &Arc<MemoryStore>, data: &str, filter: &str) -> Reply {
    let body = format!(
        "<C:calendar-query xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><D:prop><D:getetag/>{data}</D:prop>{filter}</C:calendar-query>"
    );
    send(store, "REPORT", CAL, &[("Depth", "1")], &body)
}

/// Noms trouvés, sans extension.
fn names(reply: &Reply) -> Vec<&str> {
    assert_eq!(reply.status, 207, "{}", reply.body);
    let parts = reply.body.split("<d:href>").skip(1);
    parts
        .map(|part| part[CAL.len()..].split('.').next().unwrap())
        .collect()
}

fn found(filter: &str) -> Vec<String> {
    let all = |page| {
        let reply = query(&rfc(page), "", filter);
        names(&reply)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    let whole = all(None);
    // Les pages ne changent pas la réponse
    assert_eq!(whole, all(Some(1)), "{filter}");
    whole
}

/// Texte du seul objet rendu.
fn data(reply: &Reply) -> String {
    let (_, rest) = reply.body.split_once("<cal:calendar-data>").unwrap();
    let text = rest.split_once("</cal:calendar-data>").unwrap().0;
    text.replace("&#13;\n", "\n")
}

#[test]
fn the_searches_of_the_standard_find_what_it_says() {
    let event = |rest: &str| format!("<C:comp-filter name=\"VEVENT\">{rest}</C:comp-filter>");
    let todo = |rest: &str| format!("<C:comp-filter name=\"VTODO\">{rest}</C:comp-filter>");
    let day = "<C:time-range start=\"20060104T000000Z\" end=\"20060105T000000Z\"/>";
    for (filter, expected) in [
        (String::new(), &["abcd1", "abcd2", "abcd3", "abcd4", "abcd5", "abcd6", "abcd7"][..]),
        ("<C:comp-filter name=\"VEVENT\"/>".to_string(), &["abcd1", "abcd2", "abcd3"]),
        // §7.8.1
        (event(day), &["abcd2", "abcd3"]),
        // §7.8.5
        (
            todo("<C:comp-filter name=\"VALARM\"><C:time-range start=\"20060106T094900Z\" end=\"20060106T100000Z\"/></C:comp-filter>"),
            &["abcd5"],
        ),
        // §7.8.6
        (
            event("<C:prop-filter name=\"UID\"><C:text-match collation=\"i;octet\">3</C:text-match></C:prop-filter>"),
            &["abcd3"],
        ),
        // §7.8.7 : les deux critères portent sur le même participant
        (
            event("<C:prop-filter name=\"ATTENDEE\"><C:text-match>mailto:LISA@example.com</C:text-match><C:param-filter name=\"PARTSTAT\"><C:text-match>needs-action</C:text-match></C:param-filter></C:prop-filter>"),
            &["abcd3"],
        ),
        (
            event("<C:prop-filter name=\"ATTENDEE\"><C:text-match>mailto:cyrus@example.com</C:text-match><C:param-filter name=\"PARTSTAT\"><C:text-match>NEEDS-ACTION</C:text-match></C:param-filter></C:prop-filter>"),
            &[],
        ),
        // §7.8.9
        (
            todo("<C:prop-filter name=\"COMPLETED\"><C:is-not-defined/></C:prop-filter><C:prop-filter name=\"STATUS\"><C:text-match negate-condition=\"yes\">CANCELLED</C:text-match></C:prop-filter>"),
            &["abcd4", "abcd5"],
        ),
        (
            event("<C:prop-filter name=\"ATTENDEE\"><C:param-filter name=\"ROLE\"/></C:prop-filter>"),
            &["abcd3"],
        ),
        (
            event("<C:prop-filter name=\"SUMMARY\"><C:text-match collation=\"i;octet\">event</C:text-match></C:prop-filter>"),
            &[],
        ),
        (
            todo("<C:prop-filter name=\"COMPLETED\"><C:time-range start=\"20051223T000000Z\" end=\"20051224T000000Z\"/></C:prop-filter>"),
            &["abcd6"],
        ),
        ("<C:comp-filter name=\"VTODO\"><C:is-not-defined/></C:comp-filter>".to_string(), &["abcd1", "abcd2", "abcd3"]),
        // R12 : période ouverte d'un côté
        (event("<C:time-range start=\"20060106T000000Z\"/>"), &["abcd2"]),
        (event("<C:time-range end=\"20060102T160000Z\"/>"), &["abcd1"]),
        // R11 : rien n'est une réponse
        (event("<C:time-range start=\"20300101T000000Z\"/>"), &[]),
        ("<C:comp-filter name=\"VJOURNAL\"/>".to_string(), &[]),
    ] {
        assert_eq!(found(&filter), expected, "{filter}");
    }
}

#[test]
fn r13_an_undated_task_is_in_every_period() {
    let text = object("BEGIN:VTODO\nUID:u\nDTSTAMP:20260101T000000Z\nSUMMARY:Un jour\nEND:VTODO\n");
    let store = store(None, &[("u", text)]);
    let filter = "<C:comp-filter name=\"VTODO\"><C:time-range start=\"20300101T000000Z\" end=\"20300201T000000Z\"/></C:comp-filter>";
    assert_eq!(names(&query(&store, "", filter)), ["u"]);
    // Développée, elle reste telle quelle
    let expand = "<C:calendar-data><C:expand start=\"20300101T000000Z\" end=\"20300201T000000Z\"/></C:calendar-data>";
    assert!(data(&query(&store, expand, filter)).contains("SUMMARY:Un jour"));
}

/// Boîte d'arrivée : une annulation ou une réponse sans date (RFC 6638 §2.3).
#[test]
fn an_undated_message_is_in_every_period() {
    let message = "METHOD:REPLY\nBEGIN:VEVENT\nUID:u\nDTSTAMP:20270101T000000Z\nORGANIZER:mailto:a@x.fr\nATTENDEE;PARTSTAT=ACCEPTED:mailto:b@x.fr\nEND:VEVENT\n";
    let store = store(None, &[("message", object(message))]);
    let filter = |name: &str| {
        format!("<C:comp-filter name=\"{name}\"><C:time-range start=\"20300101T000000Z\" end=\"20300201T000000Z\"/></C:comp-filter>")
    };
    assert_eq!(names(&query(&store, "", &filter("VEVENT"))).len(), 1);
    assert!(names(&query(&store, "", &filter("VTODO"))).is_empty());
}

#[test]
fn an_expansion_gives_each_occurrence_in_utc() {
    // §7.8.3
    let expand = "<C:calendar-data><C:expand start=\"20060103T000000Z\" end=\"20060105T000000Z\"/></C:calendar-data>";
    let filter = "<C:comp-filter name=\"VEVENT\"><C:prop-filter name=\"UID\"><C:text-match>2</C:text-match></C:prop-filter></C:comp-filter>";
    let text = data(&query(&rfc(None), expand, filter));
    assert_eq!(
        text,
        "BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n\
         BEGIN:VEVENT\nDTSTART:20060103T170000Z\nDTEND:20060103T180000Z\nRECURRENCE-ID:20060103T170000Z\nUID:2\nDTSTAMP:20060206T001102Z\nSUMMARY:Event #2\nEND:VEVENT\n\
         BEGIN:VEVENT\nDTSTART:20060104T190000Z\nDTEND:20060104T200000Z\nRECURRENCE-ID:20060104T170000Z\nUID:2\nDTSTAMP:20060206T001102Z\nSUMMARY:Event #2 bis\nEND:VEVENT\n\
         END:VCALENDAR\n"
    );
}

#[test]
fn a_part_of_the_text_keeps_its_lines() {
    // §7.8.1 ; R18 : le fuseau nommé est rendu entier
    let part = "<C:calendar-data><C:comp name=\"VCALENDAR\"><C:prop name=\"VERSION\"/><C:comp name=\"VEVENT\"><C:prop name=\"SUMMARY\" novalue=\"yes\"/><C:prop name=\"UID\"/></C:comp><C:comp name=\"VTIMEZONE\"/></C:comp></C:calendar-data>";
    let filter = "<C:comp-filter name=\"VEVENT\"><C:prop-filter name=\"UID\"><C:text-match>1</C:text-match></C:prop-filter></C:comp-filter>";
    let text = data(&query(&rfc(None), part, filter));
    assert_eq!(
        text,
        format!("BEGIN:VCALENDAR\nVERSION:2.0\n{EST}BEGIN:VEVENT\nUID:1\nSUMMARY:\nEND:VEVENT\nEND:VCALENDAR\n")
    );
}

#[test]
fn exceptions_out_of_the_period_are_left_out() {
    // §7.8.2 : la série entière, et la seule exception qui touche la période
    let limited = |start: &str, end: &str| {
        let part = format!("<C:calendar-data><C:limit-recurrence-set start=\"{start}\" end=\"{end}\"/></C:calendar-data>");
        let filter = "<C:comp-filter name=\"VEVENT\"><C:prop-filter name=\"UID\"><C:text-match>2</C:text-match></C:prop-filter></C:comp-filter>";
        data(&query(&rfc(None), &part, filter))
    };
    let with = limited("20060103T000000Z", "20060105T000000Z");
    assert!(with.contains("Event #2 bis") && with.contains("RRULE"));
    let without = limited("20060105T000000Z", "20060106T000000Z");
    assert!(!without.contains("Event #2 bis") && without.contains("RRULE"));
    // L'heure remplacée compte aussi : 17 h UTC, l'exception est à 19 h
    let replaced = limited("20060104T170000Z", "20060104T173000Z");
    assert!(replaced.contains("Event #2 bis"));
}

#[test]
fn floating_times_follow_the_zone_of_the_request() {
    let text = object("BEGIN:VEVENT\nUID:f\nDTSTAMP:20260101T000000Z\nDTSTART:20270105T090000\nDTEND:20270105T100000\nEND:VEVENT\n");
    let store = store(None, &[("f", text)]);
    let ask = |zone: &str| {
        let body = format!("<C:calendar-query xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><D:prop><D:getetag/></D:prop><C:filter><C:comp-filter name=\"VCALENDAR\"><C:comp-filter name=\"VEVENT\"><C:time-range start=\"20270105T140000Z\" end=\"20270105T150000Z\"/></C:comp-filter></C:comp-filter></C:filter>{zone}</C:calendar-query>");
        send(&store, "REPORT", CAL, &[("Depth", "1")], &body)
    };
    assert_eq!(names(&ask("")), [""; 0]);
    let zone = format!("<C:timezone>{}</C:timezone>", object(EST));
    assert_eq!(names(&ask(&zone)), ["f"]);
    assert_eq!(ask("<C:timezone>rien</C:timezone>").status, 403);
}

#[test]
fn a_refused_search_is_never_a_partial_answer() {
    let refused = |data: &str, filter: &str| query(&rfc(None), data, filter).status;
    let event = |rest: &str| format!("<C:comp-filter name=\"VEVENT\">{rest}</C:comp-filter>");
    for filter in [
        event("<C:inconnu/>"),
        event("<C:time-range/>"),
        event("<C:time-range start=\"20270101T000000\"/>"),
        event("<C:time-range start=\"20270102T000000Z\" end=\"20270101T000000Z\"/>"),
        event("<C:is-not-defined/><C:prop-filter name=\"UID\"/>"),
        event("<C:prop-filter/>"),
        event("<C:prop-filter name=\"UID\"><C:text-match collation=\"i;autre\">1</C:text-match></C:prop-filter>"),
        event(&"<C:prop-filter name=\"UID\"/>".repeat(300)),
        "<C:time-range start=\"20270101T000000Z\"/>".to_string(),
    ] {
        assert_eq!(refused("", &filter), 403, "{filter}");
    }
    for data in [
        "<C:calendar-data><C:expand start=\"20270101T000000Z\"/></C:calendar-data>",
        "<C:calendar-data><C:expand start=\"20270101T000000Z\" end=\"20290101T000000Z\"/></C:calendar-data>",
        "<C:calendar-data content-type=\"application/calendar+json\"/>",
    ] {
        assert_eq!(refused(data, ""), 403, "{data}");
    }
}

#[test]
fn too_many_occurrences_are_said_on_the_object() {
    let text = object("BEGIN:VEVENT\nUID:m\nDTSTAMP:20260101T000000Z\nDTSTART:20270101T000000Z\nRRULE:FREQ=MINUTELY\nEND:VEVENT\n");
    let store = store(None, &[("m", text)]);
    let expand = "<C:calendar-data><C:expand start=\"20270101T000000Z\" end=\"20270201T000000Z\"/></C:calendar-data>";
    let reply = query(&store, expand, "");
    assert_eq!(names(&reply), ["m"]);
    assert!(
        reply.body.contains("507 Insufficient Storage"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("number-of-matches-within-limits"));
    assert!(!reply.body.contains("BEGIN:VCALENDAR"));
}

#[test]
fn a_calendar_is_made_with_its_properties() {
    let store = rfc(None);
    let target = "/dav/alpha/calendars/jean/neuf/";
    let body = |properties: &str| {
        format!("<C:mkcalendar xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><D:set><D:prop>{properties}</D:prop></D:set></C:mkcalendar>")
    };
    let xml = [("Content-Type", "text/xml")];
    let refused = send(
        &store,
        "MKCALENDAR",
        target,
        &xml,
        &body("<D:displayname>Neuf</D:displayname><D:getetag>x</D:getetag>"),
    );
    assert_eq!(refused.status, 403);
    assert!(
        refused.body.contains("mkcalendar-response"),
        "{}",
        refused.body
    );
    // Des logiciels n'annoncent pas le type du corps
    let made = send(
        &store,
        "MKCALENDAR",
        target,
        &[],
        &body("<D:displayname>Neuf</D:displayname>"),
    );
    assert_eq!(made.status, 201, "{}", made.body);
    let taken = send(&store, "MKCALENDAR", target, &[], "");
    assert_eq!(taken.status, 403);
    assert!(
        taken.body.contains("<d:resource-must-be-null/>"),
        "{}",
        taken.body
    );
    let read = send(&store, "PROPFIND", target, &[("Depth", "0")], "");
    assert!(read.body.contains("<cal:calendar/>") && read.body.contains("Neuf"));
    let budget = &mut Budget::unlimited();
    let wrong = ask(
        &store,
        "MKCALENDAR",
        target,
        &[],
        "<D:mkcol xmlns:D=\"DAV:\"/>",
        budget,
    );
    assert_eq!(wrong.unwrap().err(), Some(400));
}

/// Trouvé par Codex : la période et les propriétés demandées portent sur la même alarme.
#[test]
fn an_alarm_meets_the_period_and_the_properties_together() {
    let alarm = |action: &str, before: u8| {
        format!("BEGIN:VALARM\nACTION:{action}\nTRIGGER:-PT{before}M\nEND:VALARM\n")
    };
    let text = object(&format!(
        "BEGIN:VEVENT\nUID:a\nDTSTAMP:20270101T000000Z\nDTSTART:20270110T120000Z\n{}{}END:VEVENT\n",
        alarm("AUDIO", 10),
        alarm("DISPLAY", 60)
    ));
    let store = store(None, &[("a", text)]);
    for (action, expected) in [("AUDIO", 1), ("DISPLAY", 0)] {
        let filter = format!("<C:comp-filter name=\"VEVENT\"><C:comp-filter name=\"VALARM\"><C:time-range start=\"20270110T114900Z\" end=\"20270110T115100Z\"/><C:prop-filter name=\"ACTION\"><C:text-match>{action}</C:text-match></C:prop-filter></C:comp-filter></C:comp-filter>");
        assert_eq!(
            names(&query(&store, "", &filter)).len(),
            expected,
            "{action}"
        );
    }
}

/// Trouvé par Codex : un jour de changement d'heure dure 23 ou 25 heures.
#[test]
fn a_day_ends_at_the_local_midnight() {
    let day = |uid: &str, date: &str| {
        object(&format!(
            "BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20270101T000000Z\nDTSTART;VALUE=DATE:{date}\nEND:VEVENT\n"
        ))
    };
    let store = store(
        None,
        &[
            ("court", day("c", "20060402")),
            ("long", day("l", "20061029")),
        ],
    );
    let zone = object(EST).replace('\n', "&#10;").replace('\r', "&#13;");
    let zone = format!("<C:timezone>{zone}</C:timezone>");
    // Minuit local : 04:00 UTC le 3 avril, 05:00 UTC le 30 octobre
    for (range, expected) in [
        ("start=\"20060403T035959Z\" end=\"20060403T060000Z\"", 1),
        ("start=\"20060403T040000Z\" end=\"20060403T060000Z\"", 0),
        ("start=\"20061030T045959Z\" end=\"20061030T060000Z\"", 1),
        ("start=\"20061030T050000Z\" end=\"20061030T060000Z\"", 0),
    ] {
        let filter = format!("<C:filter><C:comp-filter name=\"VCALENDAR\"><C:comp-filter name=\"VEVENT\"><C:prop-filter name=\"DTSTART\"><C:time-range {range}/></C:prop-filter></C:comp-filter></C:comp-filter></C:filter>{zone}");
        assert_eq!(
            names(&raw_query(&store, "", &filter)).len(),
            expected,
            "{range}"
        );
    }
}

/// Trouvé par Codex : des objets qui grandissent entre la liste et la lecture de leur texte.
#[test]
fn objects_that_grow_meanwhile_are_read_by_pages() {
    let small = object("BEGIN:VTODO\nUID:a\nDTSTAMP:20270101T000000Z\nEND:VTODO\n");
    let large = small.replace("UID:a", &format!("UID:a\r\nX-A:{}", "a".repeat(100_000)));
    let names: Vec<_> = (0..40).map(|n| format!("o{n:02}")).collect();
    let objects: Vec<_> = names
        .iter()
        .map(|name| (name.as_str(), small.clone()))
        .collect();
    let store = store(None, &objects);
    for name in &names {
        store.before_contents(&format!("{CAL}{name}.ics"), &large);
    }
    let reply = query(&store, "<C:calendar-data/>", "");
    let texts = reply.body.matches("X-A:aaa").count();
    assert_eq!((reply.status, texts), (207, names.len()));
}

fn busy(store: &Arc<MemoryStore>, range: &str) -> Reply {
    let body = format!("<C:free-busy-query xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><C:time-range {range}/></C:free-busy-query>");
    send(store, "REPORT", CAL, &[("Depth", "1")], &body)
}

/// Périodes rendues.
fn periods(reply: &Reply) -> Vec<&str> {
    assert_eq!(reply.status, 200, "{}", reply.body);
    let lines = reply.body.split("\r\n");
    lines
        .filter_map(|line| line.strip_prefix("FREEBUSY;FBTYPE="))
        .collect()
}

/// Agendas de l'annexe B, période de l'exemple du §7.10.
#[test]
fn free_busy_names_no_event() {
    for page in [None, Some(1)] {
        let reply = busy(
            &rfc(page),
            "start=\"20060104T140000Z\" end=\"20060105T220000Z\"",
        );
        let found = periods(&reply);
        assert_eq!(
            found,
            [
                "BUSY-TENTATIVE:20060104T150000Z/20060104T160000Z",
                "BUSY:20060104T190000Z/20060104T200000Z",
                "BUSY:20060105T170000Z/20060105T180000Z",
            ]
        );
        assert!(!reply.body.contains("Event #"));
        assert!(reply.body.contains("DTSTART:20060104T140000Z\r\n"));
        let kind = reply.header("content-type").unwrap();
        assert!(kind.starts_with("text/calendar"));
    }
}

#[test]
fn free_busy_joins_and_cuts() {
    let event = |uid: &str, rest: &str| {
        let text = format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20270101T000000Z\n{rest}END:VEVENT\n");
        object(&text)
    };
    let store = store(
        None,
        &[
            ("a", event("a", "DTSTART:20270110T070000Z\nDTEND:20270110T090000Z\n")),
            ("b", event("b", "DTSTART:20270110T090000Z\nDTEND:20270110T100000Z\n")),
            ("c", event("c", "DTSTART:20270110T093000Z\nDTEND:20270110T094500Z\n")),
            ("libre", event("d", "DTSTART:20270110T120000Z\nDTEND:20270110T130000Z\nTRANSP:TRANSPARENT\n")),
            ("annule", event("e", "DTSTART:20270110T140000Z\nDTEND:20270110T150000Z\nSTATUS:CANCELLED\n")),
            ("instant", event("f", "DTSTART:20270110T160000Z\n")),
            ("tache", object("BEGIN:VTODO\nUID:g\nDTSTAMP:20270101T000000Z\nDTSTART:20270110T170000Z\nDUE:20270110T180000Z\nEND:VTODO\n")),
        ],
    );
    let day = "start=\"20270110T080000Z\" end=\"20270111T000000Z\"";
    let found = busy(&store, day);
    assert_eq!(
        periods(&found),
        ["BUSY:20270110T080000Z/20270110T100000Z"],
        "coupé au début de la période, deux rendez-vous qui se suivent réunis"
    );
    let free = "start=\"20270201T000000Z\" end=\"20270202T000000Z\"";
    assert!(periods(&busy(&store, free)).is_empty());
    // Un an au plus, bornes exigées et dans l'ordre
    for refused in [
        "start=\"20270101T000000Z\" end=\"20280301T000000Z\"",
        "start=\"20270101T000000Z\"",
        "start=\"20270102T000000Z\" end=\"20270101T000000Z\"",
    ] {
        assert_eq!(busy(&store, refused).status, 403, "{refused}");
    }
}

/// Un événement sans date lisible n'est pas tu.
#[test]
fn free_busy_tells_what_it_cannot_place() {
    let text = |uid: &str, start: &str| {
        object(&format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20270101T000000Z\nDTSTART:{start}\nDURATION:PT1H\nEND:VEVENT\n"))
    };
    let objects = [
        ("a", text("a", "illisible")),
        ("b", text("b", "20270110T090000Z")),
    ];
    let day = "start=\"20270110T000000Z\" end=\"20270111T000000Z\"";
    let reply = busy(&store(None, &objects), day);
    assert_eq!(periods(&reply), ["BUSY:20270110T090000Z/20270110T100000Z"]);
    assert!(reply.body.contains("non comptés : 1"), "{}", reply.body);
    let whole = busy(&store(None, &objects[1..]), day);
    assert!(!whole.body.contains("COMMENT"));
}

/// Une série trop longue à calculer est refusée, jamais donnée pour libre.
#[test]
fn free_busy_is_whole_or_refused() {
    let text = object("BEGIN:VEVENT\nUID:a\nDTSTAMP:20270101T000000Z\nDTSTART:20270101T000000Z\nDURATION:PT1M\nRRULE:FREQ=MINUTELY;INTERVAL=2\nEND:VEVENT\n");
    let store = store(None, &[("a", text)]);
    let long = busy(
        &store,
        "start=\"20270101T000000Z\" end=\"20270601T000000Z\"",
    );
    assert_eq!(long.status, 403);
    assert!(long.body.contains("number-of-matches-within-limits"));
}
