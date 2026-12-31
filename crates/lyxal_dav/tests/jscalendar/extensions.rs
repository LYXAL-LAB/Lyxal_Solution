// SPDX-License-Identifier: AGPL-3.0-only

//! `JSPROP` : propriétés JSCalendar sans ligne iCalendar.

use super::*;

const START: &str = "DTSTART:20260101T100000Z\nSUMMARY:x\n";

/// Objet, et vrai si une ligne a été écartée.
fn extended(lines: &str) -> (Object, bool) {
    let calendar = event(&format!("{START}{lines}"));
    let (view, kinds) = read(&calendar).unwrap();
    let broken = kinds.contains(&DiagnosticKind::InvalidExtensions);
    (view.objects()[0].object().clone(), broken)
}

#[test]
fn properties_go_to_their_place() {
    let (one, broken) = extended(
        "JSPROP;JSPTR=\"example.com:a\":{\"b\":[1\\,2]}\n\
         ATTACH;JSID=k:https://a\nJSPROP;JSPTR=\"links/k/example.com:c\":\"d\"\n\
         ATTENDEE;JSID=p:mailto:a@example.org\nJSPROP;JSPTR=\"participants/p/example.com:e\":true\n\
         BEGIN:VLOCATION\nJSID:l\nJSPROP;JSPTR=\"example.com:f\":1\nEND:VLOCATION\n\
         BEGIN:VALARM\nJSID:v\nTRIGGER:PT0S\nJSPROP;JSPTR=\"example.com:g\":2\nEND:VALARM",
    );
    assert!(!broken);
    assert_eq!(one["example.com:a"], json!({"b": [1, 2]}));
    assert_eq!(one["links"]["k"]["example.com:c"], "d");
    assert_eq!(one["participants"]["p"]["example.com:e"], true);
    assert_eq!(one["locations"]["l"]["example.com:f"], 1);
    assert_eq!(one["alerts"]["v"]["example.com:g"], 2);
}

/// `~0` et `~1` disent `~` et `/` ; un nom échappé n'écarte pas les autres lignes.
#[test]
fn escaped_names_are_read_and_written() {
    let calendar = event(&format!(
        "{START}JSPROP;JSPTR=\"example.com:a~1b~0c\":{{\"x/y\":1}}\nJSPROP;JSPTR=\"example.com:d\":2\n\
         ATTACH;JSID=k:https://a\nJSPROP;JSPTR=\"links/k/example.com:e~01\":3"
    ));
    let (view, kinds) = read(&calendar).unwrap();
    assert!(!kinds.contains(&DiagnosticKind::InvalidExtensions));
    let mut one = view.objects()[0].object().clone();
    assert_eq!(one["example.com:a/b~c"], json!({ "x/y": 1 }));
    assert_eq!(one["example.com:d"], 2);
    assert_eq!(one["links"]["k"]["example.com:e~1"], 3);

    one["example.com:a/b~c"]["x/y"] = json!([5]);
    one["links"]["k"]["example.com:f/"] = json!("~");
    let edits = view.edits(0, &one, &mut Budget::default()).unwrap();
    let edited = calendar
        .apply(edits, &lyxal_dav::Limits::default())
        .unwrap()
        .value;
    let same = single(&edited);
    for name in ["example.com:a/b~c", "example.com:d", "links"] {
        assert_eq!(same.object()[name], one[name], "{name}");
    }
}

/// Ce que d'autres lignes disent, et ce que lisent les invitations, ne vient jamais d'ici.
#[test]
fn reserved_properties_are_refused() {
    for pointer in [
        "@type",
        "version",
        "uid",
        "method",
        "prodId",
        "sentBy",
        "organizerCalendarAddress",
        "recurrenceRule",
        "recurrenceOverrides",
        "recurrenceId",
        "start",
        "timeZone",
        "duration",
        "endTimeZone",
        "showWithoutTime",
        "freeBusyStatus",
        "privacy",
        "status",
        "sequence",
        "iCalendar",
        "iCalendar/properties",
        "participants",
        "participants/x",
        "participants/p/calendarAddress",
        "participants/p/participationStatus",
        "links/k/iCalendar",
        "excluded",
    ] {
        let lines = "ATTENDEE;JSID=p:mailto:a@example.org\nATTACH;JSID=k:https://a\n";
        let (plain, _) = extended(lines);
        let (one, broken) = extended(&format!("{lines}JSPROP;JSPTR=\"{pointer}\":\"x\""));
        assert!(broken, "{pointer}");
        assert_eq!(one, plain, "{pointer}");
    }
}

#[test]
fn broken_lines_are_ignored() {
    let deep = format!("{}1{}", "[".repeat(40), "]".repeat(40));
    for line in [
        "JSPROP:1",
        "JSPROP;JSPTR=a:pas du json",
        "JSPROP;JSPTR=a:null",
        "JSPROP;JSPTR=\"/a\":1",
        "JSPROP;JSPTR=\"a/b\":1",
        "JSPROP;JSPTR=description:1",
        "JSPROP;JSPTR=a:1\nJSPROP;JSPTR=a:2",
        &format!("JSPROP;JSPTR=a:{deep}"),
    ] {
        let (one, broken) = extended(line);
        assert!(broken, "{line}");
        assert!(
            line.contains('\n') || one.get("a").is_none() && one.get("description").is_none(),
            "{line}"
        );
    }
    // Une propriété déjà dite l'emporte, sans anomalie.
    let (one, broken) = extended("JSPROP;JSPTR=title:\"y\"");
    assert!(one["title"] == "x" && !broken);
}

/// Un mot-clé ou un élément peut porter le nom d'une propriété technique.
#[test]
fn data_named_like_a_property_stays_public() {
    let object = single(&event(
        "CATEGORIES:@type,iCalendar,uid\nCONCEPT:iCalendar\nATTACH;JSID=iCalendar:https://a/\n\
         ATTENDEE;JSID=iCalendar;X-A=1:mailto:a@example.org\nLOCATION;JSID=iCalendar:x\n\
         JSPROP;JSPTR=\"example.org:x\":{\"iCalendar\":1}\n\
         BEGIN:VALARM\nTRIGGER:-PT5M\nJSID:iCalendar\nX-A:1\nEND:VALARM",
    ));
    let public = object.public_object();
    for name in [
        "keywords",
        "categories",
        "links",
        "participants",
        "locations",
        "example.org:x",
    ] {
        assert_eq!(public[name], object.object()[name], "{name}");
    }
    assert!(object.object()["alerts"]["iCalendar"]["iCalendar"].is_object());
    assert_eq!(public["alerts"]["iCalendar"].get("iCalendar"), None);
    assert!(public["alerts"]["iCalendar"].is_object());
    // Même règle dans le patch d'une occurrence.
    let object = single(&calendar(
        "BEGIN:VEVENT\nUID:1\nDTSTART:20260105T100000Z\nRRULE:FREQ=DAILY\nEND:VEVENT\n\
         BEGIN:VEVENT\nUID:1\nRECURRENCE-ID:20260106T100000Z\nDTSTART:20260106T100000Z\n\
         CATEGORIES:iCalendar\nLOCATION;JSID=iCalendar:x\nX-A:1\nEND:VEVENT",
    ));
    let day = "2026-01-06T10:00:00";
    let full = &object.object()["recurrenceOverrides"][day];
    let public = &object.public_object()["recurrenceOverrides"][day];
    assert!(full.get("iCalendar").is_some() && public.get("iCalendar").is_none());
    assert_eq!(public["keywords"], json!({"iCalendar": true}));
    assert_eq!(public["locations"], full["locations"]);
    assert!(public["locations"]["iCalendar"].is_object());
}
