// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

const ZONE: &str =
    "BEGIN:VTIMEZONE\nTZID:Chantier\nCOMMENT:secret\nBEGIN:STANDARD\nDTSTART:19701025T030000\n\
    TZOFFSETFROM:+0200\nTZOFFSETTO:+0100\nEND:STANDARD\nEND:VTIMEZONE\n";

fn event(uid: &str, rest: &str) -> String {
    format!("BEGIN:VEVENT\nUID:{uid}\nDTSTAMP:20270101T000000Z\nDTSTART;TZID=Chantier:20270110T090000\n{rest}END:VEVENT\n")
}

fn text(components: &str) -> Vec<u8> {
    format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n{ZONE}{components}END:VCALENDAR\n")
        .replace('\n', "\r\n")
        .into_bytes()
}

fn written(busy: bool, texts: &[String]) -> (String, u64) {
    let owner = vec![Address::new("jean@essai.fr").unwrap()];
    let name = (!busy).then_some("Chantier Dupont");
    let mut writer = Writer::new(name, busy, owner, "empreinte").unwrap();
    let texts = texts.iter().map(|one| text(one)).collect();
    let page = writer.page(texts, MAX_TEXT).unwrap();
    assert!(!page.full);
    let unreadable = writer.unreadable;
    let whole = page.text + &*writer.finish();
    (whole.replace("\r\n ", ""), unreadable)
}

#[test]
fn details_keep_five_things_and_hide_the_real_uid() {
    let (whole, _) = written(
        false,
        &[
            event("vrai-uid", "SUMMARY:Dalle\nLOCATION:Lyon\nDESCRIPTION:Béton\nSTATUS:CONFIRMED\nCLASS:PUBLIC\n\
                ORGANIZER;CN=secret:mailto:a@b.fr\nATTENDEE:mailto:secret@b.fr\nATTACH:https://secret.fr\nCOMMENT:secret\n\
                BEGIN:VALARM\nACTION:DISPLAY\nDESCRIPTION:secret\nTRIGGER:-PT5M\nEND:VALARM\n"),
            event("deux", "SUMMARY:Murs\n"),
        ],
    );
    for one in [
        "X-WR-CALNAME:Chantier Dupont",
        "REFRESH-INTERVAL;VALUE=DURATION:PT1H",
        "X-PUBLISHED-TTL:PT1H",
        "SUMMARY:Dalle",
        "LOCATION:Lyon",
        "DESCRIPTION:Béton",
        "STATUS:CONFIRMED",
        "DTSTART;TZID=Chantier:20270110T090000",
    ] {
        assert!(whole.contains(one), "{one} : {whole}");
    }
    assert!(!whole.contains("secret") && !whole.contains("vrai-uid") && !whole.contains("CLASS"));
    assert_eq!(whole.matches("BEGIN:VTIMEZONE").count(), 1, "{whole}");
    parse_calendar(whole.as_bytes(), &Limits::default()).unwrap();
}

#[test]
fn a_private_event_shows_only_its_dates_at_both_levels() {
    let one = [event(
        "a",
        "SUMMARY:secret\nLOCATION:secret\nCLASS:CONFIDENTIAL\n",
    )];
    for busy in [false, true] {
        let (whole, _) = written(busy, &one);
        assert!(whole.contains("SUMMARY:Occupé"), "{whole}");
        assert!(
            !whole.contains("secret") && !whole.contains("CLASS"),
            "{whole}"
        );
    }
    assert!(!written(true, &one).0.contains("Dupont"));
}

#[test]
fn free_cancelled_and_declined_events_do_not_show_as_busy() {
    let gone = [
        event("a", "TRANSP:TRANSPARENT\n"),
        event("b", "STATUS:CANCELLED\n"),
        event(
            "c",
            "ORGANIZER:mailto:a@b.fr\nATTENDEE;PARTSTAT=DECLINED:mailto:jean@essai.fr\n",
        ),
    ];
    assert!(!written(true, &gone).0.contains("VEVENT"));
    let (whole, _) = written(
        true,
        &[event(
            "d",
            "ATTENDEE;PARTSTAT=DECLINED:mailto:x@essai.fr\nSUMMARY:secret\n",
        )],
    );
    assert!(whole.contains("VEVENT") && !whole.contains("secret") && !whole.contains("essai.fr"));
}

#[test]
fn a_busy_series_keeps_its_cancelled_date_and_a_free_one_only_its_busy_dates() {
    let moved = |uid: &str, rest: &str| {
        event(
            uid,
            &format!("RECURRENCE-ID;TZID=Chantier:20270111T090000\n{rest}"),
        )
    };
    let busy = event("s", "RRULE:FREQ=DAILY;COUNT=3\n") + &*moved("s", "STATUS:CANCELLED\n");
    let (whole, _) = written(true, &[busy]);
    assert_eq!(whole.matches("BEGIN:VEVENT").count(), 2, "{whole}");
    assert!(whole.contains("STATUS:CANCELLED"));
    let uids: Vec<_> = whole
        .lines()
        .filter(|line| line.starts_with("UID:"))
        .collect();
    assert_eq!(uids[0], uids[1]);
    let free = event("s", "RRULE:FREQ=DAILY;COUNT=3\nTRANSP:TRANSPARENT\n") + &*moved("s", "");
    let (whole, _) = written(true, &[free]);
    assert_eq!(whole.matches("BEGIN:VEVENT").count(), 1, "{whole}");
    assert!(whole.contains("RECURRENCE-ID") && !whole.contains("RRULE"));
}

#[test]
fn a_date_declined_in_a_busy_series_shows_as_free() {
    let guest = |answer: &str| {
        format!("ORGANIZER:mailto:a@b.fr\nATTENDEE;PARTSTAT={answer}:mailto:jean@essai.fr\n")
    };
    let series = event(
        "s",
        &format!("RRULE:FREQ=DAILY;COUNT=3\n{}", guest("ACCEPTED")),
    );
    let declined = format!(
        "RECURRENCE-ID;TZID=Chantier:20270111T090000\nTRANSP:OPAQUE\n{}",
        guest("DECLINED")
    );
    let texts = [series + &*event("s", &declined)];
    for busy in [false, true] {
        let (whole, _) = written(busy, &texts);
        let mut events = whole.split("BEGIN:VEVENT").skip(1);
        assert!(!events.next().unwrap().contains("TRANSP:TRANSPARENT"));
        let date = events.next().unwrap();
        assert!(date.contains("TRANSP:TRANSPARENT"), "{whole}");
        assert!(!date.contains("OPAQUE") && !whole.contains("PARTSTAT"));
    }
}

#[test]
fn an_unreadable_event_is_counted_and_the_text_never_exceeds_its_room() {
    let mut writer = Writer::new(None, true, Vec::new(), "e").unwrap();
    let page = writer
        .page(vec![b"rien".to_vec(), text(&event("a", ""))], MAX_TEXT)
        .unwrap();
    assert!(page.text.contains("BEGIN:VEVENT") && writer.unreadable == 1);
    let mut writer = Writer::new(None, true, Vec::new(), "e").unwrap();
    let texts = (0..50).map(|n| text(&event(&n.to_string(), ""))).collect();
    let page = writer.page(texts, 2_000).unwrap();
    assert!(page.full && page.text.len() <= 2_000);
    let whole = page.text + &*writer.finish();
    parse_calendar(whole.as_bytes(), &Limits::default()).unwrap();
}

#[test]
fn two_addresses_of_one_calendar_do_not_share_their_uids() {
    let uid = |digest: &str| {
        let mut writer = Writer::new(None, true, Vec::new(), digest).unwrap();
        let page = writer.page(vec![text(&event("a", ""))], MAX_TEXT).unwrap();
        page.text
            .lines()
            .find(|line| line.starts_with("UID:"))
            .unwrap()
            .to_string()
    };
    assert!(uid("un") == uid("un") && uid("un") != uid("deux"));
}

#[test]
fn only_a_written_token_has_a_digest() {
    let token = URL_SAFE_NO_PAD.encode([7; TOKEN]);
    assert_eq!(
        CalendarFeeds::digest(&token).unwrap(),
        blake3_hex(token.as_bytes())
    );
    for bad in [
        "",
        "abc",
        &token[1..],
        &format!("{}+", &token[1..]),
        &format!("{token}A"),
    ] {
        assert!(CalendarFeeds::digest(bad).is_none(), "{bad}");
    }
}
