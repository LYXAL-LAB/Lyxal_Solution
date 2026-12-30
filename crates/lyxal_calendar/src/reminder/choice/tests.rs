// SPDX-License-Identifier: AGPL-3.0-only

use super::{Examination, Examined, Reminder};
use crate::{object::timestamp, schedule};
use jiff::{SignedDuration, Timestamp};
use lyxal_dav::{ical::parse_calendar, tz::Zone, Limits};

const ALARM: &str = "BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-PT15M\nEND:VALARM\n";

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// Événement de 9 h à 10 h UTC le 10 janvier 2027.
fn meeting(lines: &str) -> String {
    format!("BEGIN:VEVENT\nUID:a\nDTSTAMP:20260101T000000Z\nDTSTART:20270110T090000Z\nDTEND:20270110T100000Z\nSUMMARY:Chantier\n{lines}END:VEVENT\n")
}

/// Série tous les jours à 9 h, heure de Paris.
fn daily(first: &str, lines: &str) -> String {
    format!("BEGIN:VEVENT\nUID:a\nDTSTAMP:20260101T000000Z\nDTSTART;TZID=Europe/Paris:{first}T090000\nDURATION:PT1H\nRRULE:FREQ=DAILY\n{lines}END:VEVENT\n")
}

fn examined(components: &str, since: &str, now: &str) -> Examined {
    let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n{components}END:VCALENDAR\n");
    let text = text.replace('\n', "\r\n");
    let calendar = parse_calendar(text.as_bytes(), &Limits::default());
    let owner = schedule::addresses(&["jean@lyxal.test".to_string()]);
    let examination = Examination {
        object: "calendar_object:a",
        calendar: &calendar.unwrap().value,
        zone: Zone::iana("Europe/Paris").unwrap(),
        owner: &owner,
        since: at(since),
        now: at(now),
    };
    examination.run()
}

fn rung(examined: &Examined) -> Vec<String> {
    let trigger = |one: &Reminder| timestamp(&one.trigger_at).unwrap().to_string();
    examined.reminders.iter().map(trigger).collect()
}

fn next(examined: &Examined) -> String {
    examined.next.map(|at| at.to_string()).unwrap_or_default()
}

#[test]
fn an_alarm_rings_once_with_what_it_reminds() {
    let text = meeting(&format!("LOCATION: \nCLASS:PRIVATE\n{ALARM}"));
    let early = examined(&text, "2027-01-01T00:00:00Z", "2027-01-01T00:00:00Z");
    assert!(early.reminders.is_empty() && early.private);
    assert_eq!(next(&early), "2027-01-10T08:45:00Z");

    let due = examined(&text, "2027-01-10T08:45:00Z", "2027-01-10T08:45:01Z");
    let one = &due.reminders[0];
    assert_eq!(rung(&due), ["2027-01-10T08:45:00Z"]);
    assert_eq!(
        (one.title.as_deref(), one.place.as_deref(), one.all_day),
        (Some("Chantier"), None, false)
    );
    // « Z » dit un instant : l'heure se lit dans le fuseau de l'agenda
    assert_eq!(one.timezone.as_deref(), Some("Europe/Paris"));
    assert_eq!(
        timestamp(&one.starts_at.unwrap()),
        Some(at("2027-01-10T09:00:00Z"))
    );
    assert_eq!(timestamp(&one.expires_at), Some(at("2027-01-10T10:00:00Z")));
    // Plus rien ne sonnera
    assert_eq!(due.next, None);

    // La seconde suivante, après une panne avant la conclusion : le même rappel
    let again = examined(&text, "2027-01-10T08:45:00Z", "2027-01-10T08:46:00Z");
    assert_eq!(again.reminders[0].alarm_id, one.alarm_id);
}

#[test]
fn a_series_keeps_its_hour_through_summer_time() {
    // Passage à l'heure d'été : 28 mars 2027
    let text = daily("20270320", ALARM);
    for (since, expected) in [
        ("2027-03-26T12:00:00Z", "2027-03-27T07:45:00Z"),
        ("2027-03-27T12:00:00Z", "2027-03-28T06:45:00Z"),
        ("2027-10-30T12:00:00Z", "2027-10-31T07:45:00Z"),
    ] {
        assert_eq!(next(&examined(&text, since, since)), expected);
    }
    let one = &examined(&text, "2027-03-28T06:45:00Z", "2027-03-28T06:45:00Z").reminders[0];
    assert_eq!(one.timezone.as_deref(), Some("Europe/Paris"));
    assert_eq!(
        timestamp(&one.occurrence.unwrap()),
        Some(at("2027-03-28T07:00:00Z"))
    );
}

#[test]
fn cancelled_moved_and_removed_dates() {
    let text = daily("20270110", &format!("EXDATE;TZID=Europe/Paris:20270111T090000\n{ALARM}"))
        + "BEGIN:VEVENT\nUID:a\nDTSTAMP:20260101T000000Z\nRECURRENCE-ID;TZID=Europe/Paris:20270112T090000\n\
           DTSTART;TZID=Europe/Paris:20270112T090000\nSTATUS:CANCELLED\n" + ALARM + "END:VEVENT\n"
        + "BEGIN:VEVENT\nUID:a\nDTSTAMP:20260101T000000Z\nRECURRENCE-ID;TZID=Europe/Paris:20270113T090000\n\
           DTSTART;TZID=Europe/Paris:20270113T150000\nSUMMARY:Déplacé\n" + ALARM + "END:VEVENT\n";
    let first = examined(&text, "2027-01-10T07:45:00Z", "2027-01-10T07:45:00Z");
    assert_eq!(rung(&first), ["2027-01-10T07:45:00Z"]);
    // Le 11 est ôté, le 12 annulé, le 13 déplacé à 15 h
    assert_eq!(next(&first), "2027-01-13T13:45:00Z");
    let moved = examined(&text, "2027-01-13T13:45:00Z", "2027-01-13T13:45:00Z");
    assert_eq!(moved.reminders[0].title.as_deref(), Some("Déplacé"));
    assert_eq!(next(&moved), "2027-01-14T07:45:00Z");
}

#[test]
fn after_two_hours_down_one_reminder_per_occurrence_and_none_for_the_past() {
    let alarms = "BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-PT90M\nEND:VALARM\n".to_string() + ALARM;
    let text = meeting(&alarms);
    // Arrêt de 7 h 20 à 9 h 20 : la réunion est en cours, un seul rappel, le dernier
    let running = examined(&text, "2027-01-10T07:30:00Z", "2027-01-10T09:20:00Z");
    assert_eq!(rung(&running), ["2027-01-10T08:45:00Z"]);
    // Finie : rien
    let over = examined(&text, "2027-01-10T07:30:00Z", "2027-01-10T10:20:00Z");
    assert!(over.reminders.is_empty() && over.next.is_none());
    // Un arrêt de deux jours ne rappelle pas plus d'un jour en arrière
    let late = examined(
        &meeting("BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:PT2H\nEND:VALARM\n"),
        "2027-01-10T07:30:00Z",
        "2027-01-12T10:20:00Z",
    );
    assert!(late.reminders.is_empty());
}

#[test]
fn what_never_rings() {
    let deed = |lines: &str| {
        format!("BEGIN:VTODO\nUID:a\nDTSTAMP:20260101T000000Z\nDTSTART:20270110T090000Z\nDUE:20270110T100000Z\n{lines}{ALARM}END:VTODO\n")
    };
    for text in [
        meeting(&format!("STATUS:CANCELLED\n{ALARM}")),
        meeting(&format!("ORGANIZER:mailto:paul@lyxal.test\nATTENDEE;PARTSTAT=DECLINED:mailto:Jean@lyxal.test\n{ALARM}")),
        meeting("BEGIN:VALARM\nACTION:X-FUSEE\nTRIGGER:-PT15M\nEND:VALARM\n"),
        meeting("BEGIN:VALARM\nTRIGGER:-PT15M\nEND:VALARM\n"),
        meeting("BEGIN:VALARM\nACTION:DISPLAY\nEND:VALARM\n"),
        meeting("BEGIN:VALARM\nACTION:DISPLAY\nPROXIMITY:DEPART\nTRIGGER;VALUE=DATE-TIME:20270110T084500Z\nEND:VALARM\n"),
        deed("STATUS:COMPLETED\n"),
        deed("COMPLETED:20270109T000000Z\n"),
    ] {
        let found = examined(&text, "2027-01-10T08:45:00Z", "2027-01-10T08:45:00Z");
        assert!(found.reminders.is_empty() && found.next.is_none(), "{text}");
    }
    let alive = deed("");
    assert_eq!(
        rung(&examined(
            &alive,
            "2027-01-10T08:45:00Z",
            "2027-01-10T08:45:00Z"
        ))
        .len(),
        1
    );
}

#[test]
fn acknowledged_then_snoozed() {
    // Ce qu'écrit un logiciel qui « répète dans 10 minutes » : l'alarme acquittée, une autre à date fixe
    let text = meeting(
        "BEGIN:VALARM\nUID:v1\nACTION:DISPLAY\nTRIGGER:-PT15M\nACKNOWLEDGED:20270110T084600Z\nEND:VALARM\n\
         BEGIN:VALARM\nUID:v2\nACTION:DISPLAY\nTRIGGER;VALUE=DATE-TIME:20270110T085600Z\nRELATED-TO;RELTYPE=SNOOZE:v1\nEND:VALARM\n",
    );
    let read = examined(&text, "2027-01-10T08:45:00Z", "2027-01-10T08:46:30Z");
    assert!(read.reminders.is_empty());
    assert_eq!(next(&read), "2027-01-10T08:56:00Z");
    let again = examined(&text, "2027-01-10T08:56:00Z", "2027-01-10T08:56:00Z");
    assert_eq!(rung(&again), ["2027-01-10T08:56:00Z"]);
    assert_eq!(again.reminders[0].title.as_deref(), Some("Chantier"));
    // Acquittée avant de sonner : elle sonne quand même (RFC 9074 §6.1)
    let before = text.replace(
        "ACKNOWLEDGED:20270110T084600Z",
        "ACKNOWLEDGED:20270109T084600Z",
    );
    let before = examined(&before, "2027-01-10T08:45:00Z", "2027-01-10T08:45:00Z");
    assert_eq!(rung(&before), ["2027-01-10T08:45:00Z"]);
}

#[test]
fn a_day_rings_in_the_calendar_time_zone() {
    let text = format!("BEGIN:VEVENT\nUID:a\nDTSTAMP:20260101T000000Z\nDTSTART;VALUE=DATE:20270710\n{ALARM}END:VEVENT\n");
    let found = examined(&text, "2027-07-09T00:00:00Z", "2027-07-09T00:00:00Z");
    assert_eq!(next(&found), "2027-07-09T21:45:00Z");
    let due = examined(&text, "2027-07-09T21:45:00Z", "2027-07-09T21:45:00Z");
    assert!(due.reminders[0].all_day);
    assert_eq!(due.reminders[0].timezone.as_deref(), Some("Europe/Paris"));
}

#[test]
fn repetitions_are_spaced_and_counted() {
    let text = meeting(
        "BEGIN:VALARM\nACTION:AUDIO\nTRIGGER:-PT1H\nREPEAT:1000000\nDURATION:PT1M\nEND:VALARM\n",
    );
    let first = examined(&text, "2027-01-10T08:00:00Z", "2027-01-10T08:00:00Z");
    assert_eq!(rung(&first), ["2027-01-10T08:00:00Z"]);
    // Moins de cinq minutes après la précédente, une répétition est sautée ; cinq suivies au plus
    let mut since = at("2027-01-10T08:01:00Z");
    let mut rings = 0;
    for _ in 0..20 {
        let found = examined(&text, &since.to_string(), &since.to_string());
        rings += found.reminders.len();
        let Some(next) = found.next else { break };
        since = next;
    }
    assert_eq!(rings, 0);
    // Un million de répétitions : calcul borné, l'objet n'est plus relu qu'une fois par jour
    let late = examined(&text, "2027-01-10T08:06:00Z", "2027-01-10T08:06:00Z");
    assert_eq!(next(&late), "2027-01-11T08:06:30Z");
}

#[test]
fn spaced_repetitions_ring_five_times() {
    let text =
        meeting("BEGIN:VALARM\nACTION:AUDIO\nTRIGGER:-PT1H\nREPEAT:9\nDURATION:PT5M\nEND:VALARM\n");
    let mut since = at("2027-01-10T08:00:00Z");
    let mut rings = 0;
    loop {
        let found = examined(&text, &since.to_string(), &since.to_string());
        rings += found.reminders.len();
        let Some(next) = found.next else { break };
        since = next;
    }
    assert_eq!(rings, 6);
}

#[test]
fn hostile_alarms_stay_cheap() {
    let many: String = (0..1_000)
        .map(|minute| format!("BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-PT{minute}M\nREPEAT:2147483647\nDURATION:PT1S\nEND:VALARM\n"))
        .collect();
    let endless = "BEGIN:VEVENT\nUID:a\nDTSTAMP:20260101T000000Z\nDTSTART:20200101T000000Z\nRRULE:FREQ=SECONDLY\n".to_string()
        + "BEGIN:VALARM\nACTION:DISPLAY\nTRIGGER:-P10000D\nEND:VALARM\nEND:VEVENT\n";
    let never = "BEGIN:VEVENT\nUID:a\nDTSTAMP:20260101T000000Z\nDTSTART:20200101T000000Z\nRRULE:FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=30\n"
        .to_string() + ALARM + "END:VEVENT\n";
    for text in [meeting(&many), endless, never] {
        let start = std::time::Instant::now();
        let found = examined(&text, "2027-01-10T08:00:00Z", "2027-01-10T08:00:00Z");
        assert!(found.reminders.len() <= 5);
        let next = found.next;
        assert!(next.is_none_or(|next| next > at("2027-01-10T08:00:00Z")));
        println!("{:?}, {next:?}", start.elapsed());
        assert!(SignedDuration::try_from(start.elapsed()).unwrap() < SignedDuration::from_secs(10));
    }
}
