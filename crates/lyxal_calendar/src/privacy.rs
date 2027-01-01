// SPDX-License-Identifier: AGPL-3.0-only

//! Événements privés d'un agenda partagé : « Occupé », dates seules, pour qui n'y écrit pas.

use lyxal_dav::{
    ical::{parse_calendar, write_calendar, Component, ComponentDraft, ComponentKind},
    ical::{Calendar, ComponentId, Entry, Property, Value},
    text::Param,
    webdav::{occupies, Occupied},
    Address, DavFormatError, Limits,
};

/// Au-delà, la lecture quitte la boucle asynchrone (règle de `lyxal_dav`).
const INLINE_BYTES: usize = 64 * 1024;
pub(crate) const PRODID: &str = "-//Lyxal//Lyxal OS//FR";
pub(crate) const BUSY: &str = "Occupé";
/// Ce qui reste d'un fuseau.
const ZONE: [&str; 8] = [
    "TZID",
    "DTSTART",
    "TZOFFSETFROM",
    "TZOFFSETTO",
    "TZNAME",
    "RRULE",
    "RDATE",
    "EXDATE",
];
/// Ce qui reste d'un événement, d'une tâche ou d'une note.
pub(crate) const DATES: [&str; 12] = [
    "UID",
    "DTSTAMP",
    "DTSTART",
    "DTEND",
    "DUE",
    "DURATION",
    "RRULE",
    "RDATE",
    "EXDATE",
    "RECURRENCE-ID",
    "SEQUENCE",
    "TRANSP",
];

/// Texte que voit un lecteur seul : celui reçu, ou sa version masquée. `owner` : adresses du
/// propriétaire de l'agenda. `None` : lecture interrompue.
pub(crate) async fn for_reader(
    text: Vec<u8>,
    owner: Vec<Address>,
) -> Option<Result<Vec<u8>, DavFormatError>> {
    if text.len() <= INLINE_BYTES {
        return Some(mask(text, &owner));
    }
    let masked = tokio::task::spawn_blocking(move || mask(text, &owner));
    masked.await.ok()
}

/// Une seule date privée masque toute la série : une exception sans `CLASS` la décrirait.
fn mask(text: Vec<u8>, owner: &[Address]) -> Result<Vec<u8>, DavFormatError> {
    let limits = Limits::default();
    let calendar = parse_calendar(&text, &limits)?.value;
    if !calendar
        .top_level()
        .any(|(_, component)| private(component))
    {
        return Ok(text);
    }
    let mut masked = ComponentDraft::calendar(PRODID);
    masked.children = calendar
        .top_level()
        .map(|(id, component)| match component.kind() {
            ComponentKind::VTimeZone => zone(&calendar, id, component),
            _ => {
                let mut draft = busy(component);
                show_time(&mut draft, component, owner);
                draft
            }
        })
        .collect();
    write_calendar(&masked, &limits).map(String::into_bytes)
}

/// Seule `PUBLIC`, valeur par défaut, laisse lire : une classe inconnue vaut `PRIVATE` (RFC 5545
/// §3.8.1.3).
pub(crate) fn private(component: &Component) -> bool {
    component.entries_named(&Property::Class).any(|class| {
        !class
            .text()
            .is_some_and(|text| text.trim().eq_ignore_ascii_case("PUBLIC"))
    })
}

pub(crate) fn zone(calendar: &Calendar, id: ComponentId, component: &Component) -> ComponentDraft {
    let mut draft = ComponentDraft::new(component.kind().clone());
    draft.entries = kept(component, &ZONE);
    draft.children = calendar
        .children(id)
        .map(|(id, child)| zone(calendar, id, child))
        .collect();
    draft
}

pub(crate) fn busy(component: &Component) -> ComponentDraft {
    let mut draft = ComponentDraft::new(component.kind().clone());
    draft.entries = kept(component, &DATES);
    // Un événement annulé n'occupe personne ; l'état d'une tâche, lui, est privé
    if *component.kind() == ComponentKind::VEvent {
        draft.entries.extend(kept(component, &["STATUS"]));
    }
    draft.entries.extend([
        Entry::new(Property::Class, Value::Text("PRIVATE".into())),
        Entry::new(Property::Summary, Value::Text(BUSY.into())),
    ]);
    draft
}

/// Dit libre ce que le propriétaire a refusé, et provisoire ce qu'il n'a pas confirmé, puisque sa
/// réponse n'est plus montrée.
pub(crate) fn show_time(draft: &mut ComponentDraft, component: &Component, owner: &[Address]) {
    if *component.kind() != ComponentKind::VEvent {
        return;
    }
    let (name, value) = match occupies(component, owner) {
        Some(Occupied::Surely) => return,
        Some(Occupied::Maybe) => (Property::Status, "TENTATIVE"),
        None => (Property::Transp, "TRANSPARENT"),
    };
    draft.entries.retain(|entry| *entry.name() != name);
    draft
        .entries
        .push(Entry::new(name, Value::Text(value.into())));
}

/// Propriétés nommées, sans leurs paramètres libres ; une valeur illisible peut dire n'importe quoi.
pub(crate) fn kept(component: &Component, names: &[&str]) -> Vec<Entry> {
    let named = |entry: &&Entry| {
        let name = entry.name().as_str();
        names.iter().any(|kept| name.eq_ignore_ascii_case(kept))
    };
    let entries = component.entries().iter().filter(named);
    entries.filter_map(bare).collect()
}

fn bare(entry: &Entry) -> Option<Entry> {
    let (first, rest) = entry.values().split_first()?;
    if entry
        .values()
        .iter()
        .any(|value| matches!(value, Value::Raw(_)))
    {
        return None;
    }
    let mut bare = Entry::new(entry.name().clone(), first.clone());
    for value in rest {
        bare = bare.with_value(value.clone());
    }
    for name in ["TZID", "RANGE"] {
        if let Some(value) = entry.param(name) {
            bare = bare.with_param(Param::new(name, value));
        }
    }
    bare.to_line().is_ok().then_some(bare)
}

#[cfg(test)]
mod tests {
    use super::mask;
    use lyxal_dav::Address;

    fn masked(components: &str) -> String {
        let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:x\n{components}END:VCALENDAR\n");
        String::from_utf8(
            mask(
                text.replace('\n', "\r\n").into_bytes(),
                &[Address::new("jean@essai.fr").unwrap()],
            )
            .unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn a_series_with_one_private_date_is_masked_whole() {
        let text = masked(
            "BEGIN:VTIMEZONE\nTZID:Paris\nCOMMENT:secret\nBEGIN:STANDARD\nDTSTART:19701025T030000\n\
             TZOFFSETFROM:+0200\nTZOFFSETTO:+0100\nEND:STANDARD\nEND:VTIMEZONE\n\
             BEGIN:VEVENT\nUID:a\nDTSTAMP:20270101T000000Z\nDTSTART;TZID=Paris;X-L=secret:20270110T090000\n\
             RRULE:FREQ=DAILY;COUNT=3\nSUMMARY:secret\nSTATUS:CANCELLED\nEND:VEVENT\n\
             BEGIN:VEVENT\nUID:a\nDTSTAMP:20270101T000000Z\nRECURRENCE-ID;TZID=Paris:20270111T090000\n\
             DTSTART;TZID=Paris:20270111T100000\nCLASS:X-DIRECTION\nLOCATION:secret\nRDATE:secret\nEND:VEVENT\n",
        );
        assert!(
            !text.contains("secret") && !text.contains("RDATE"),
            "{text}"
        );
        for kept in [
            "TZOFFSETTO:+0100",
            "DTSTART;TZID=Paris:20270110T090000",
            "RECURRENCE-ID;TZID=Paris:20270111T090000",
            "STATUS:CANCELLED",
        ] {
            assert!(text.contains(kept), "{kept} : {text}");
        }
        assert_eq!(text.matches("SUMMARY:Occupé").count(), 2);
    }

    #[test]
    fn a_date_the_owner_declined_shows_as_free() {
        let event = |own: &str, answer: &str| {
            format!(
                "BEGIN:VEVENT\nUID:a\nDTSTAMP:20270101T000000Z\n{own}TRANSP:OPAQUE\nCLASS:PRIVATE\n\
                 ORGANIZER:mailto:a@b.fr\nATTENDEE;PARTSTAT={answer}:mailto:Jean@Essai.fr\nEND:VEVENT\n"
            )
        };
        let series = event(
            "DTSTART:20270110T090000Z\nRRULE:FREQ=DAILY;COUNT=3\n",
            "ACCEPTED",
        );
        let date = "RECURRENCE-ID:20270111T090000Z\nDTSTART:20270111T090000Z\n";
        let text = masked(&format!("{series}{}", event(date, "DECLINED")));
        let mut events = text.split("BEGIN:VEVENT").skip(1);
        assert!(events.next().unwrap().contains("TRANSP:OPAQUE"), "{text}");
        let date = events.next().unwrap();
        assert!(date.contains("TRANSP:TRANSPARENT"), "{text}");
        assert!(
            !date.contains("OPAQUE") && !text.contains("PARTSTAT"),
            "{text}"
        );
    }

    #[test]
    fn an_answer_not_confirmed_shows_as_tentative() {
        for (answer, status) in [
            ("TENTATIVE", 1),
            ("NEEDS-ACTION", 1),
            ("ACCEPTED", 0),
            ("DECLINED", 0),
        ] {
            let text = masked(&format!(
                "BEGIN:VEVENT\nUID:a\nDTSTAMP:20270101T000000Z\nDTSTART:20270110T090000Z\n\
                 STATUS:CONFIRMED\nCLASS:PRIVATE\nORGANIZER:mailto:a@b.fr\n\
                 ATTENDEE;PARTSTAT={answer}:mailto:jean@essai.fr\nEND:VEVENT\n"
            ));
            assert_eq!(text.matches("STATUS:TENTATIVE").count(), status, "{text}");
            assert_eq!(text.matches("STATUS:").count(), 1, "{text}");
            assert!(!text.contains("ATTENDEE"), "{text}");
        }
    }

    #[test]
    fn a_public_event_is_left_untouched() {
        let text = "BEGIN:VTODO\nUID:a\nDTSTAMP:20270101T000000Z\nCLASS:public\nSTATUS:COMPLETED\nEND:VTODO\n";
        assert!(masked(text).contains("PRODID:x"));
        let private = masked(&text.replace("public", "PRIVATE"));
        assert!(!private.contains("COMPLETED"), "{private}");
    }
}
