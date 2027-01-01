// SPDX-License-Identifier: AGPL-3.0-only

//! Exemples de `draft-ietf-calext-jscalendar-icalendar-33` (numéros de figure). Les clés que le
//! brouillon tire d'un UUID version 5 sont tirées ici d'une autre empreinte.

use super::*;

const START: &str = "DTSTART:20260101T100000Z";

/// Ce que disent ces lignes en plus d'un début.
fn also(lines: &str) -> Value {
    let mut said = said(&format!("{START}\n{lines}"));
    let object = said.as_object_mut().unwrap();
    assert_eq!(object.remove("start"), Some(json!("2026-01-01T10:00:00")));
    assert_eq!(object.remove("timeZone"), Some(json!("Etc/UTC")));
    said
}

/// Éléments d'une collection, dans l'ordre de leurs clés.
fn elements(value: &Value) -> Vec<Value> {
    value.as_object().unwrap().values().cloned().collect()
}

/// Participant de cette adresse.
fn participant(said: &Value, address: &str) -> Value {
    let all = elements(&said["participants"]);
    let mut found = all
        .into_iter()
        .filter(|one| one["calendarAddress"] == address);
    let one = found.next().unwrap();
    assert!(found.next().is_none());
    one
}

#[test]
fn people() {
    // 26.
    let one = also(
        "ATTENDEE;RSVP=TRUE:mailto:foo@example.com\n\
         ATTENDEE;OWNER=TRUE;ROLE=CHAIR;RSVP=TRUE:mailto:bar@example.com\n\
         ORGANIZER:mailto:organizer@example.com",
    );
    assert_eq!(elements(&one["participants"]).len(), 2);
    assert_eq!(
        participant(&one, "mailto:foo@example.com"),
        json!({"@type": "Participant", "calendarAddress": "mailto:foo@example.com", "expectReply": true})
    );
    assert_eq!(
        participant(&one, "mailto:bar@example.com"),
        json!({"@type": "Participant", "calendarAddress": "mailto:bar@example.com",
            "expectReply": true, "isOwner": true, "role": "chair"})
    );
    assert_eq!(
        one["organizerCalendarAddress"],
        "mailto:organizer@example.com"
    );
    assert_eq!(one.get("iCalendar"), None);
    // 27.
    let one = also(
        "ATTENDEE;EMAIL=jürgen@example.com;SENT-BY=\"mailto:sekret%C3%A4r@example.com\":mailto:juergen@example.com\n\
         ORGANIZER:mailto:organizer@example.com",
    );
    assert_eq!(
        participant(&one, "mailto:juergen@example.com"),
        json!({"@type": "Participant", "calendarAddress": "mailto:juergen@example.com",
            "email": "jürgen@example.com", "sentBy": "sekretär@example.com"})
    );
    // 61 : une adresse, un participant.
    let one = also(
        "ORGANIZER;CN=Jane Doe:mailto:organizer@example.com\n\
         ATTENDEE;PARTSTAT=ACCEPTED;CN=Jane Doe:mailto:organizer@example.com\n\
         ATTENDEE;RSVP=TRUE;PARTSTAT=TENTATIVE:mailto:foo@example.com",
    );
    assert_eq!(elements(&one["participants"]).len(), 2);
    assert_eq!(
        participant(&one, "mailto:organizer@example.com"),
        json!({"@type": "Participant", "calendarAddress": "mailto:organizer@example.com",
            "name": "Jane Doe", "participationStatus": "accepted", "isOwner": true})
    );
    // 62 et 63 : un autre participant est propriétaire.
    let owner = "ATTENDEE;OWNER=TRUE;RSVP=TRUE:mailto:foo@example.com";
    let one = also(&format!(
        "ORGANIZER;CN=Jane Doe:mailto:organizer@example.com\n{owner}"
    ));
    assert_eq!(
        participant(&one, "mailto:organizer@example.com")["isOwner"],
        true
    );
    let one = also(&format!("ORGANIZER:mailto:organizer@example.com\n{owner}"));
    assert_eq!(elements(&one["participants"]).len(), 1);
}

#[test]
fn detailed_people() {
    // 25.
    let one = also(
        "ATTENDEE;RSVP=TRUE:mailto:foo@example.com\n\
         ORGANIZER:mailto:organizer@example.com\n\
         BEGIN:PARTICIPANT\nUID:6CF544E4\nCALENDAR-ADDRESS:mailto:foo@example.com\n\
         DESCRIPTION:some description\nEND:PARTICIPANT",
    );
    assert_eq!(
        participant(&one, "mailto:foo@example.com"),
        json!({"@type": "Participant", "calendarAddress": "mailto:foo@example.com",
            "expectReply": true, "description": "some description",
            "iCalendar": kept("participant", json!({"properties": [["uid", {}, "text", "6CF544E4"]]}))})
    );
    // 28.
    let one = also(
        "ORGANIZER:mailto:organizer@example.com\n\
         BEGIN:PARTICIPANT\nCALENDAR-ADDRESS:mailto:foo@example.com\nUID:47AD2E1C\nEND:PARTICIPANT",
    );
    assert_eq!(
        one["participants"]["47AD2E1C"],
        json!({"@type": "Participant", "calendarAddress": "mailto:foo@example.com",
            "iCalendar": kept("participant", json!({
                "convertedProperties": {"calendarAddress": from("calendar-address")},
                "properties": [["uid", {}, "text", "47AD2E1C"]]}))})
    );
}

#[test]
fn simple_properties() {
    for (lines, expected) in [
        (
            "CATEGORIES:Favorites\nCATEGORIES:Meeting",
            json!({"keywords": {"Favorites": true, "Meeting": true}}),
        ),
        ("CLASS:PRIVATE", json!({"privacy": "private"})),
        ("CLASS:CONFIDENTIAL", json!({"privacy": "secret"})),
        (
            "CLASS:X-Y",
            json!({"privacy": "private",
            "iCalendar": kept("vevent", json!({"properties": [["class", {}, "text", "X-Y"]]}))}),
        ),
        ("COLOR:maroon", json!({"color": "maroon"})),
        ("COLOR:#ffa07a", json!({"color": "#ffa07a"})),
        (
            "CONCEPT:https://example.com/music\nCONCEPT:https://example.com/literature",
            json!({"categories": {"https://example.com/music": true, "https://example.com/literature": true}}),
        ),
        (
            "CREATED:20240329T133000Z",
            json!({"created": "2024-03-29T13:30:00Z"}),
        ),
        (
            "DESCRIPTION:Pancakes are delicious\\; they are fluffy and sweet.",
            json!({"description": "Pancakes are delicious; they are fluffy and sweet."}),
        ),
        ("DURATION:PT1H", json!({"duration": "PT1H"})),
        ("PRIORITY:3", json!({"priority": 3})),
        (
            "RELATED-TO;RELTYPE=CHILD:4E05861C\nRELATED-TO:4120A9B1",
            json!({"relatedTo": {
            "4E05861C": {"@type": "Relation", "relation": {"child": true}},
            "4120A9B1": {"@type": "Relation"}}}),
        ),
        ("SEQUENCE:2", json!({"sequence": 2})),
        ("STATUS:CONFIRMED", json!({"status": "confirmed"})),
        (
            "SUMMARY;LANGUAGE=en:Meeting",
            json!({"title": "Meeting", "locale": "en"}),
        ),
        ("TRANSP:TRANSPARENT", json!({"freeBusyStatus": "free"})),
        ("TRANSP:OPAQUE", json!({"freeBusyStatus": "busy"})),
    ] {
        assert_eq!(also(lines), expected, "{lines}");
    }
}

#[test]
fn links() {
    // 34, 51, 53.
    let one = also(
        "CONFERENCE;VALUE=URI;FEATURE=AUDIO,VIDEO;LABEL=\"Web video chat, access code=76543\":https://chat.example.com/audio?id=123456",
    );
    assert_eq!(
        elements(&one["virtualLocations"]),
        [
            json!({"@type": "VirtualLocation", "name": "Web video chat, access code=76543",
            "uri": "https://chat.example.com/audio?id=123456",
            "features": {"audio": true, "video": true}})
        ]
    );
    let one = also(
        "IMAGE;VALUE=URI;DISPLAY=BADGE,THUMBNAIL;FILENAME=An image;FMTTYPE=image/png:https://example.com/images/party.png",
    );
    assert_eq!(
        elements(&one["links"]),
        [
            json!({"@type": "Link", "href": "https://example.com/images/party.png", "rel": "icon",
            "display": {"badge": true, "thumbnail": true}, "contentType": "image/png",
            "title": "An image"})
        ]
    );
    let one = also(
        "LINK;LINKREL=\"https://example.com/linkrel/source\";LABEL=Venue;VALUE=URI:https://example.com/events",
    );
    assert_eq!(
        elements(&one["links"]),
        [
            json!({"@type": "Link", "href": "https://example.com/events", "title": "Venue",
            "rel": "https://example.com/linkrel/source"})
        ]
    );
    assert_eq!(one.get("iCalendar"), None);
}

#[test]
fn places() {
    // 48, 49.
    let geo = kept(
        "vevent",
        json!({"convertedProperties": {"locations/loc1/coordinates": from("geo")}}),
    );
    assert_eq!(
        also("GEO;JSID=loc1:45.5;-93.3"),
        json!({"locations": {"loc1": {"@type": "Location", "coordinates": "geo:45.5,-93.3"}},
            "iCalendar": geo})
    );
    assert_eq!(
        also("LOCATION;JSID=loc1:Taj Mahal\nGEO;JSID=loc1:27.175;78.041944"),
        json!({"locations": {"loc1": {"@type": "Location", "name": "Taj Mahal",
            "coordinates": "geo:27.175,78.041944"}}, "iCalendar": geo})
    );
    // 35, 50, 56, 59.
    assert_eq!(
        also("BEGIN:VLOCATION\nUID:B995\nCOORDINATES;VALUE=URI:geo:48.198634,16.371648;crs=wgs84;u=40\nEND:VLOCATION"),
        json!({"locations": {"B995": {"@type": "Location",
            "coordinates": "geo:48.198634,16.371648;crs=wgs84;u=40",
            "iCalendar": kept("vlocation", json!({"properties": [["uid", {}, "text", "B995"]]}))}}})
    );
    assert_eq!(
        also("BEGIN:VLOCATION\nJSID:a\nNAME:Eiffel Tower\nGEO:48.858222;2.2945\nLOCATION-TYPE:hotel,restaurant\nEND:VLOCATION"),
        json!({"locations": {"a": {"@type": "Location", "name": "Eiffel Tower",
            "coordinates": "geo:48.858222,2.2945", "locationTypes": {"hotel": true, "restaurant": true},
            "iCalendar": kept("vlocation", json!({"convertedProperties": {"coordinates": from("geo")}}))}}})
    );
    // 55.
    let one = also(
        "LOCATION;DERIVED=TRUE:Fred's Bar\n\
         BEGIN:VLOCATION\nJSID:loc1\nNAME:Fred's Bar\nLOCATION-TYPE:bar\nEND:VLOCATION\n\
         BEGIN:VLOCATION\nUID:6B1C\nNAME:XYZ Parking\nEND:VLOCATION",
    );
    assert_eq!(one["mainLocationId"], "loc1");
    assert_eq!(one["locations"].as_object().unwrap().len(), 2);
    assert_eq!(one["locations"]["6B1C"]["name"], "XYZ Parking");
}

#[test]
fn dates() {
    // 38 à 40, 42 à 45.
    let end = kept(
        "vevent",
        json!({"convertedProperties": {"duration": from("dtend")}}),
    );
    for (lines, expected) in [
        ("DTSTART;TZID=Europe/Berlin:20241017T130000\nDTEND;TZID=Asia/Bangkok:20241018T040000",
            json!({"start": "2024-10-17T13:00:00", "timeZone": "Europe/Berlin", "duration": "PT10H",
                "endTimeZone": "Asia/Bangkok"})),
        ("DTSTART;TZID=Australia/Melbourne:20241002T130000\nDTEND;TZID=Australia/Melbourne:20241002T140000",
            json!({"start": "2024-10-02T13:00:00", "timeZone": "Australia/Melbourne",
                "duration": "PT1H", "iCalendar": end})),
        ("DTSTART;VALUE=DATE:20240102\nDTEND;VALUE=DATE:20240107",
            json!({"start": "2024-01-02T00:00:00", "duration": "P5D", "showWithoutTime": true,
                "iCalendar": end})),
        ("DTSTART;TZID=Europe/Berlin:20240921T105302",
            json!({"start": "2024-09-21T10:53:02", "timeZone": "Europe/Berlin"})),
        ("DTSTART:20240921T105302Z", json!({"start": "2024-09-21T10:53:02", "timeZone": "Etc/UTC"})),
        ("DTSTART:20240921T105302", json!({"start": "2024-09-21T10:53:02"})),
        ("DTSTART;VALUE=DATE:20240921",
            json!({"start": "2024-09-21T00:00:00", "duration": "P1D", "showWithoutTime": true})),
    ] {
        assert_eq!(said(lines), expected, "{lines}");
    }
}

#[test]
fn series() {
    // 47, 66, 67.
    let series = "DTSTART:20230101T130000Z\nDURATION:PT1H\nRRULE:FREQ=MONTHLY";
    let monthly = json!({"@type": "RecurrenceRule", "frequency": "monthly"});
    for (line, id, patch) in [
        (
            "EXDATE:20230801T130000Z",
            "2023-08-01T13:00:00",
            json!({"excluded": true}),
        ),
        ("RDATE:20230805T170000Z", "2023-08-05T17:00:00", json!({})),
        (
            "RDATE;VALUE=PERIOD:20231223T150000Z/PT2H",
            "2023-12-23T15:00:00",
            json!({"duration": "PT2H"}),
        ),
    ] {
        let mut expected = json!({"start": "2023-01-01T13:00:00", "timeZone": "Etc/UTC",
            "duration": "PT1H", "recurrenceRule": monthly, "recurrenceOverrides": {id: patch}});
        if line.contains("PERIOD") {
            let mut origin = from("rdate");
            origin["valueType"] = json!("period");
            expected["iCalendar"] = kept(
                "vevent",
                json!({"convertedProperties": {format!("recurrenceOverrides/{id}"): origin}}),
            );
        }
        assert_eq!(said(&format!("{series}\n{line}")), expected, "{line}");
    }
}

#[test]
fn alarms() {
    // 69.
    let one = also(
        "BEGIN:VALARM\nUID:8297C37D\nJSID:alert1\nTRIGGER:-PT15M\nDESCRIPTION:Event reminder\n\
         ACTION:DISPLAY\nACKNOWLEDGED:20210302T151514Z\nEND:VALARM\n\
         BEGIN:VALARM\nUID:DE7B5C34\nJSID:alert2\nTRIGGER;VALUE=DATE-TIME:20210302T152000Z\n\
         RELATED-TO;RELTYPE=SNOOZE:8297C37D\nDESCRIPTION:Event reminder\nACTION:DISPLAY\nEND:VALARM",
    );
    let rest = |uid: &str| {
        kept(
            "valarm",
            json!({"properties": [["uid", {}, "text", uid],
            ["description", {}, "text", "Event reminder"]]}),
        )
    };
    let mut second = rest("DE7B5C34");
    second["properties"]
        .as_array_mut()
        .unwrap()
        .sort_by_key(|line| line[0] == "description");
    assert_eq!(
        one,
        json!({"alerts": {
            "alert1": {"@type": "Alert", "action": "display",
                "trigger": {"@type": "OffsetTrigger", "offset": "-PT15M"},
                "acknowledged": "2021-03-02T15:15:14Z", "iCalendar": rest("8297C37D")},
            "alert2": {"@type": "Alert", "action": "display",
                "trigger": {"@type": "AbsoluteTrigger", "when": "2021-03-02T15:20:00Z"},
                "relatedTo": {"alert1": {"@type": "Relation", "relation": {"snooze": true}}},
                "iCalendar": second}}})
    );
}

#[test]
fn an_invitation() {
    // 41, 57, 65.
    let text = "BEGIN:VCALENDAR\r\nPRODID:-//BAZ//bam//EN\r\nMETHOD:REPLY\r\nBEGIN:VEVENT\r\nUID:1\r\n\
                DTSTAMP:20240304T132000Z\r\nLAST-MODIFIED:20240303T000000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let calendar = lyxal_dav::ical::parse_calendar(text.as_bytes(), &lyxal_dav::Limits::default());
    let one = single(&calendar.unwrap().value);
    assert_eq!(
        Value::from(one.object().clone()),
        json!({"@type": "Event", "version": "2.0", "uid": "1", "method": "reply",
            "prodId": "-//BAZ//bam//EN", "updated": "2024-03-04T13:20:00Z",
            "iCalendar": kept("vevent", json!({"properties": [
                ["last-modified", {}, "date-time", "2024-03-03T00:00:00Z"]]}))})
    );
}
