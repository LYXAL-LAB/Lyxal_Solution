// SPDX-License-Identifier: AGPL-3.0-only

//! Participants, lieux, liens, alarmes, et ce qui n'a pas d'équivalent.

use super::*;
use lyxal_dav::json::{Blob, Blobs};

const START: &str = "DTSTART:20260101T100000Z\n";

fn also(lines: &str) -> Value {
    said(&format!("{START}{lines}"))
}

#[test]
fn unknown_lines_and_components_are_kept() {
    let one = also(
        "X-A;X-B=1:a\\,b\nCOMMENT:c\nSUMMARY:un\nSUMMARY:deux\nPRIORITY:haute\nSEQUENCE:-1\nTRANSP:X\n\
         SUMMARY;X-P=1:\nBEGIN:VRESOURCE\nUID:r\nNAME:Vidéo\nBEGIN:X-Y\nEND:X-Y\nEND:VRESOURCE",
    );
    assert_eq!(one["title"], "un");
    assert_eq!(
        one["iCalendar"],
        kept(
            "vevent",
            json!({
                "properties": [
                    ["x-a", {"x-b": "1"}, "unknown", "a\\,b"], ["comment", {}, "text", "c"],
                    ["summary", {}, "text", "deux"], ["priority", {}, "integer", "haute"],
                    ["sequence", {}, "integer", -1], ["transp", {}, "text", "X"],
                    ["summary", {"x-p": "1"}, "text", ""]
                ],
                "components": [["vresource",
                    [["uid", {}, "text", "r"], ["name", {}, "text", "Vidéo"]],
                    [["x-y", [], []]]]]
            })
        )
    );
}

#[test]
fn unknown_parameters_are_kept_with_their_property() {
    let one = also("SUMMARY;X-P=1;LANGUAGE=fr:un\nATTENDEE;JSID=a;PARTSTAT=X-PEUT-ETRE;CUTYPE=UNKNOWN;RSVP=FALSE:mailto:a@example.org");
    assert_eq!(
        one["participants"]["a"],
        json!({"@type": "Participant", "calendarAddress": "mailto:a@example.org"})
    );
    let converted = &one["iCalendar"]["convertedProperties"];
    assert_eq!(converted["title"]["parameters"], json!({"x-p": "1"}));
    assert_eq!(
        converted["participants/a/calendarAddress"]["parameters"],
        json!({"partstat": "X-PEUT-ETRE", "cutype": "UNKNOWN"})
    );
}

#[test]
fn one_participant_per_address() {
    let one = also(
        "ATTENDEE;CN=A:mailto:A@example.org\nATTENDEE;CN=B:mailto:a@EXAMPLE.org\n\
         ORGANIZER;CN=C;SENT-BY=\"mailto:s@example.org\":MAILTO:a@example.org\n\
         BEGIN:PARTICIPANT\nCALENDAR-ADDRESS:mailto:a@example.org\nSUMMARY:D\nEND:PARTICIPANT\n\
         BEGIN:PARTICIPANT\nCALENDAR-ADDRESS:mailto:a@example.org\nEND:PARTICIPANT",
    );
    let people = one["participants"].as_object().unwrap();
    assert_eq!(people.len(), 1);
    let person = people.values().next().unwrap();
    assert_eq!(
        (&person["name"], &person["isOwner"], &person["sentBy"]),
        (&json!("A"), &json!(true), &json!("s@example.org"))
    );
    assert_eq!(one["sentBy"], "s@example.org");
    // Le nom qu'une autre ligne donne n'est pas perdu.
    let kept = one["iCalendar"].to_string();
    assert!(kept.contains("\"B\"") && kept.contains("\"C\""), "{kept}");
    assert!(person["iCalendar"].to_string().contains("\"D\""));
    assert_eq!(one["iCalendar"]["components"].as_array().unwrap().len(), 1);
}

#[test]
fn keys_do_not_move_and_never_collide() {
    let one = also("LOCATION:A\nLOCATION:B\nATTACH;JSID=k:https://a\nATTACH;JSID=k:https://b\nATTACH;JSID=pas un id:https://b");
    assert_eq!(one["locations"].as_object().unwrap().len(), 2);
    let links = one["links"].as_object().unwrap();
    assert_eq!(links.len(), 3);
    assert_eq!(links["k"]["href"], "https://a");
    // La clé d'un lieu ne dépend pas de son nom.
    let key = |lines: &str| {
        also(lines)["locations"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone()
    };
    assert_eq!(key("LOCATION:A"), key("LOCATION:B"));
}

#[test]
fn the_best_description_is_said() {
    let html = "STYLED-DESCRIPTION;VALUE=TEXT;FMTTYPE=text/html:<b>x</b>";
    let one = also(&format!("DESCRIPTION;DERIVED=TRUE:x\n{html}"));
    assert_eq!(
        (&one["description"], &one["descriptionContentType"]),
        (&json!("<b>x</b>"), &json!("text/html"))
    );
    assert_eq!(one.get("iCalendar"), None);
    let one = also(&format!("DESCRIPTION:autre\n{html}"));
    assert_eq!(
        one["iCalendar"]["properties"],
        json!([["description", {}, "text", "autre"]])
    );
    // Une mise en forme tirée du texte ne le remplace pas.
    let one = also(
        "STYLED-DESCRIPTION;VALUE=TEXT;FMTTYPE=text/html;DERIVED=TRUE:<b>x</b>\nDESCRIPTION:x",
    );
    assert_eq!(
        (&one["description"], one.get("descriptionContentType")),
        (&json!("x"), None)
    );
}

struct Store;

impl Blobs for Store {
    fn id(&self, _: &[u8], _: Option<&str>) -> Option<String> {
        Some("b1".into())
    }
    fn content(&self, _: &str) -> Option<Blob> {
        None
    }
}

#[test]
fn attached_contents_go_to_the_store() {
    let text = event(&format!("{START}ATTACH;JSID=a;VALUE=BINARY;ENCODING=BASE64;FMTTYPE=text/plain;FILENAME=a.txt:SGk=\nATTACH;JSID=b;X-A=1:data:image/png;base64,SGk="));
    let one = single(&text);
    assert_eq!(
        one.object()["links"],
        json!({
            "a": {"@type": "Link", "href": "data:text/plain;base64,SGk=", "rel": "enclosure",
                "contentType": "text/plain", "title": "a.txt"},
            "b": {"@type": "Link", "href": "data:image/png;base64,SGk=", "rel": "enclosure",
                "contentType": "image/png"}
        })
    );
    let zones = ZoneResolver::for_calendar(&text, &paris());
    let options = ReadOptions {
        blobs: &Store,
        ..ReadOptions::default()
    };
    let view = EventView::read(&text, &zones, &mut Budget::default(), &options)
        .unwrap()
        .value;
    assert_eq!(view.objects()[0].object()["links"]["a"]["blobId"], "b1");
    assert_eq!(view.objects()[0].object()["links"]["b"].get("href"), None);
}

#[test]
fn odd_alarms_are_not_lost() {
    let one = also(
        "BEGIN:VALARM\nACTION:AUDIO\nTRIGGER;RELATED=END:PT5M\nREPEAT:2\nEND:VALARM\n\
         BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:bientôt\nEND:VALARM\n\
         BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER;VALUE=DATE-TIME:20260101T000000\nEND:VALARM",
    );
    let alarms = one["alerts"].as_object().unwrap();
    assert_eq!(alarms.len(), 1);
    let alarm = alarms.values().next().unwrap();
    assert_eq!(
        alarm["trigger"],
        json!({"@type": "OffsetTrigger", "offset": "PT5M", "relativeTo": "end"})
    );
    assert_eq!(alarm.get("action"), None);
    assert_eq!(
        alarm["iCalendar"]["properties"],
        json!([
            ["action", {}, "text", "AUDIO"],
            ["repeat", {}, "integer", 2]
        ])
    );
    assert_eq!(one["iCalendar"]["components"].as_array().unwrap().len(), 2);
}

#[test]
fn the_public_object_has_no_ical_property_and_keeps_that_word() {
    let text = calendar(
        "BEGIN:VEVENT\nUID:1\nDTSTART:20260101T100000Z\nRRULE:FREQ=DAILY\nCATEGORIES:iCalendar\nX-A:1\n\
         BEGIN:VLOCATION\nJSID:l\nNAME:un nom assez long pour que son lieu ne soit pas remplacé\nX-A:1\nEND:VLOCATION\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\nRECURRENCE-ID:20260102T100000Z\nX-A:2\n\
         BEGIN:VLOCATION\nJSID:l\nNAME:un nom assez long pour que son lieu ne soit pas remplacé\nX-A:2\nEND:VLOCATION\nEND:VEVENT",
    );
    let one = single(&text);
    assert!(Value::from(one.object().clone())
        .to_string()
        .contains("locations/l/iCalendar"));
    let public = Value::from(one.public_object());
    assert!(!public.to_string().contains("ICalComponent"), "{public:#}");
    assert_eq!(public["keywords"], json!({"iCalendar": true}));
    assert_eq!(
        public["recurrenceOverrides"]["2026-01-02T10:00:00"],
        json!({"keywords": null})
    );
    assert_eq!(
        format!("{one:?}"),
        format!(
            "EventObject {{ properties: {}, fixed: None }}",
            one.object().len()
        )
    );
}

/// Durées dont la somme des parties dépasse 32 bits : lues, relues et écrites sans rien perdre.
#[test]
fn durations_of_huge_parts_are_whole() {
    let most = u32::MAX;
    for (text, json) in [
        (format!("P1DT{most}H1M"), format!("P1DT{most}H1M")),
        (
            format!("P{most}DT{most}H{most}M{most}S"),
            format!("P{most}DT{most}H{most}M{most}S"),
        ),
        (format!("P{most}DT1H"), format!("P{most}DT1H")),
        (format!("P1DT0H{most}M1S"), format!("P1DT{most}M1S")),
    ] {
        let alarm = |text: &str| {
            format!("BEGIN:VALARM\nUID:a\nACTION:DISPLAY\nTRIGGER:{text}\nEND:VALARM\n")
        };
        let calendar = event(&alarm(&text));
        let one = single(&calendar);
        let mut wanted = one.object().clone();
        assert_eq!(wanted["alerts"]["a"]["trigger"]["offset"], *json, "{text}");

        let calendar = event(&alarm("-PT5M"));
        wanted["alerts"]["a"]["trigger"]["offset"] = json.as_str().into();
        let edits = view(&calendar).edits(0, &wanted, &mut Budget::default());
        let edited = calendar
            .apply(edits.unwrap(), &lyxal_dav::Limits::default())
            .unwrap();
        let read = single(&edited.value);
        let offset = &read.object()["alerts"]["a"]["trigger"]["offset"];
        assert_eq!(offset, &json, "{text}");
    }
}
