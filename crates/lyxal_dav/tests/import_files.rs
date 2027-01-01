// SPDX-License-Identifier: AGPL-3.0-only

//! Fichiers d'import : découpés sans être interprétés, puis lus un élément à la fois. Fichiers
//! écrits pour Lyxal, sans donnée réelle.

use lyxal_dav::{
    ical::{parse_calendar_import, split_by_uid, CalendarFile},
    vcard::{parse_vcards_import, CardFile},
    DavFormatError, Limits,
};
use proptest::prelude::*;

const ICAL: [&[u8]; 12] = [
    include_bytes!("fixtures/ical/apple_birthday_1604.ics"),
    include_bytes!("fixtures/ical/apple_event.ics"),
    include_bytes!("fixtures/ical/evolution_override_first.ics"),
    include_bytes!("fixtures/ical/exchange_email_param.ics"),
    include_bytes!("fixtures/ical/extensions.ics"),
    include_bytes!("fixtures/ical/extreme_numbers.ics"),
    include_bytes!("fixtures/ical/google_until_date.ics"),
    include_bytes!("fixtures/ical/outlook_custom_zone.ics"),
    include_bytes!("fixtures/ical/outlook_windows_zone.ics"),
    include_bytes!("fixtures/ical/sloppy.ics"),
    include_bytes!("fixtures/ical/todo_due_only.ics"),
    include_bytes!("fixtures/ical/todo_undated.ics"),
];

const VCARD: [&[u8]; 5] = [
    include_bytes!("fixtures/vcard/android_21.vcf"),
    include_bytes!("fixtures/vcard/apple_contact.vcf"),
    include_bytes!("fixtures/vcard/apple_group.vcf"),
    include_bytes!("fixtures/vcard/outlook_21_windows1252.vcf"),
    include_bytes!("fixtures/vcard/v4_contact.vcf"),
];

fn scan(input: &[u8]) -> Result<CalendarFile, DavFormatError> {
    CalendarFile::scan(input.to_vec(), &Limits::import(), 10_000)
}

fn cards(input: &[u8], max: usize) -> Result<Vec<Vec<u8>>, DavFormatError> {
    let file = CardFile::scan(input.to_vec(), &Limits::import(), max)?;
    assert!(file.card(file.len()).is_none());
    let cards = (0..file.len()).filter_map(|index| file.card(index));
    Ok(cards.map(<[u8]>::to_vec).collect())
}

/// Textes des objets, l'un après l'autre.
fn objects(input: &[u8]) -> Vec<Option<String>> {
    let file = scan(input).unwrap();
    (0..file.len())
        .map(|index| file.object(index, &Limits::default()).ok())
        .collect()
}

/// Ce que rend la lecture du fichier entier.
fn whole(input: &[u8]) -> Vec<Option<String>> {
    let parsed = parse_calendar_import(input, &Limits::import()).unwrap();
    split_by_uid(&parsed.value)
        .iter()
        .map(|group| group.render(&Limits::default()).ok())
        .collect()
}

#[test]
fn each_object_is_the_one_a_full_reading_gives() {
    for input in ICAL {
        assert_eq!(objects(input), whole(input));
    }
}

const FILE: &str = "\u{feff}BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//T//T//FR\r\n\
METHOD:publish\r\n\
BEGIN:VTIMEZONE\r\nTZID:Chez\\, moi\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\n\
TZOFFSETFROM:+0100\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n\
BEGIN:VTIMEZONE\r\nTZID:Inutile\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\n\
TZOFFSETFROM:+0100\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n\
begin:vevent\r\nUID;X-A=\"b:c\":se\r\n rie\r\nDTSTART;TZ\r\n ID=\"Chez, moi\":20260101T090000\r\n\
BEGIN:VALARM\r\nUID:alarme\r\nEND:VALARM\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:sans-fin\r\nDTSTART:20260102T090000Z\r\n\
BEGIN:VEVENT\r\nDTSTART:20260103T090000Z\r\nSUMMARY:Sans identifiant\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:serie\r\nRECURRENCE-ID:20260102T080000Z\r\nDTSTART:20260102T100000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\nBEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:PUBLISH\r\n\
BEGIN:VTODO\r\nUID:autre\r\nEND:VTODO\r\nEND:VCALENDAR";

#[test]
fn a_broken_element_is_refused_alone() {
    let file = scan(FILE.as_bytes()).unwrap();
    assert_eq!(file.methods().collect::<Vec<_>>(), ["PUBLISH"]);
    let objects = objects(FILE.as_bytes());
    let [Some(series), None, Some(anonymous), Some(todo)] = objects.as_slice() else {
        panic!("{objects:?}");
    };
    // La série et son exception, avec le seul fuseau qu'elle nomme, sans `METHOD`
    assert_eq!(series.to_uppercase().matches("BEGIN:VEVENT").count(), 2);
    assert!(series.contains("TZID:Chez\\, moi"));
    assert!(!series.contains("Inutile") && !series.contains("METHOD"));
    assert!(anonymous.contains("Sans identifiant") && !anonymous.contains("VTIMEZONE"));
    assert!(todo.contains("UID:autre"));
    let raw: Vec<_> = file.members(2).collect();
    assert_eq!(raw.len(), 1);
    assert!(raw[0].starts_with(b"BEGIN:VEVENT\r\nDTSTART:20260103"));
    assert_eq!(file.members(4).count(), 0);
    assert!(file.object(4, &Limits::default()).is_err());
}

/// RFC 5545 §3.4 et §3.6 : ni un `VCALENDAR`, ni un événement, ni un fuseau n'est dans un autre
/// composant ; les deux lectures le refusent.
#[test]
fn a_component_in_the_wrong_place_has_no_other_meaning() {
    let event = "BEGIN:VEVENT\r\nUID:a\r\nEND:VEVENT\r\n";
    let zone = "BEGIN:VTIMEZONE\r\nTZID:Z\r\nEND:VTIMEZONE\r\n";
    let inside = |name: &str, inner: &str| format!("BEGIN:{name}\r\n{inner}END:{name}\r\n");
    let empty = inside("VCALENDAR", "");
    for (body, read) in [
        (empty.clone(), vec![]),
        (inside("VCALENDAR", event), vec![true]),
        (inside("VEVENT", &empty), vec![false]),
        (inside("VEVENT", event), vec![false, true]),
        (inside("VTIMEZONE", zone), vec![]),
    ] {
        let file = inside("VCALENDAR", &body);
        let objects = objects(file.as_bytes());
        let objects: Vec<_> = objects.iter().map(Option::is_some).collect();
        assert_eq!(objects, read, "{file}");
        let whole = parse_calendar_import(file.as_bytes(), &Limits::import());
        assert!(
            matches!(whole, Err(DavFormatError::Malformed { .. })),
            "{whole:?}"
        );
    }
}

/// Un composant inconnu peut contenir son semblable.
#[test]
fn an_unknown_component_ends_with_its_own_end() {
    let inner = "BEGIN:X-A\r\nEND:X-A\r\n";
    let file = format!("BEGIN:VCALENDAR\r\nBEGIN:X-A\r\n{inner}END:X-A\r\nEND:VCALENDAR\r\n");
    let objects = objects(file.as_bytes());
    assert_eq!(objects, whole(file.as_bytes()));
    assert!(objects[0].as_deref().unwrap().contains(inner));
}

/// RFC 6868 : un nom de fuseau s'écrit autrement dans un paramètre et dans un texte.
#[test]
fn a_zone_is_found_however_its_name_is_written() {
    for (text, param) in [
        ("mon\"fuseau", "mon^'fuseau"),
        ("a^b", "a^^b"),
        ("a\\nb", "a^nb"),
        ("a\\;b", "\"a;b\""),
        ("a\\\\b", "a\\b"),
        ("été", "été"),
    ] {
        let file = format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//T//T//FR\r\nBEGIN:VTIMEZONE\r\n\
             TZID:{text}\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0500\r\n\
             TZOFFSETTO:+0500\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:a\r\n\
             DTSTART;TZID={param}:20260101T090000\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        );
        let objects = objects(file.as_bytes());
        assert_eq!(objects, whole(file.as_bytes()), "{text}");
        let object = objects[0].as_deref().unwrap();
        assert!(object.contains("BEGIN:VTIMEZONE"), "{text}");
    }
}

#[test]
fn a_file_is_bounded_before_it_is_read() {
    let limits = Limits::import();
    assert!(CalendarFile::scan(FILE.into(), &limits, 4).is_ok());
    let refused = |limits: &Limits, max| {
        let result = CalendarFile::scan(FILE.into(), limits, max);
        assert!(
            matches!(result, Err(DavFormatError::TooLarge { .. })),
            "{result:?}"
        );
    };
    refused(&limits, 3);
    refused(
        &Limits {
            max_components: 5,
            ..Limits::import()
        },
        10,
    );
    refused(
        &Limits {
            max_input_bytes: 100,
            ..Limits::import()
        },
        10,
    );
    // Un objet trop gros est refusé seul
    let small = Limits {
        max_input_bytes: 300,
        ..Limits::default()
    };
    let file = scan(FILE.as_bytes()).unwrap();
    assert!(file.object(0, &small).is_err());
    assert!(file.object(3, &small).is_ok());
    for input in [
        "",
        "bonjour",
        "BEGIN:VEVENT\r\nEND:VEVENT\r\n",
        "BEGIN:VCARD\r\nEND:VCARD\r\n",
    ] {
        assert!(
            matches!(scan(input.as_bytes()), Err(DavFormatError::NotCalendar)),
            "{input}"
        );
    }
    assert!(scan(b"BEGIN:VCALENDAR\r\nEND:VCALENDAR")
        .unwrap()
        .is_empty());
}

#[test]
fn each_card_is_the_one_a_full_reading_gives() {
    let file = VCARD.concat();
    let cards = cards(&file, 100).unwrap();
    let read = parse_vcards_import(&file, &Limits::import()).unwrap().value;
    assert_eq!(cards.len(), read.len());
    for (card, expected) in cards.iter().zip(&read) {
        let alone = parse_vcards_import(card, &Limits::default()).unwrap().value;
        assert_eq!(alone.len(), 1);
        assert_eq!(alone[0].source().as_str(), expected.source().as_str());
    }
}

#[test]
fn a_broken_card_is_refused_alone() {
    let file = b"\xef\xbb\xbfBEGIN:VCARD\r\nVERSION:3.0\r\nFN:A\r\nbegin:vcard \r\nVERSION:3.0\r\n\
FN:B\r\nN:B;;;;\r\nend:VCARD\r\nBEGIN:VCARD\r\nVERSION:4.0\r\nFN:C\r\nEND:VCARD";
    let read_cards = cards(file, 3).unwrap();
    let read: Vec<_> = read_cards
        .iter()
        .map(|card| parse_vcards_import(card, &Limits::default()).is_ok())
        .collect();
    assert_eq!(read, [false, true, true]);
    assert!(cards(file, 2).is_err());
    let limits = Limits {
        max_input_bytes: 10,
        ..Limits::import()
    };
    assert!(CardFile::scan(file.to_vec(), &limits, 3).is_err());
    assert!(cards(b"BEGIN:VCALENDAR\r\n", 3).is_err());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn arbitrary_files_never_panic(
        lines in proptest::collection::vec(proptest::sample::select(vec![
            "BEGIN:VCALENDAR", "END:VCALENDAR", "BEGIN:VEVENT", "END:VEVENT", "BEGIN:VTIMEZONE",
            "END:VTIMEZONE", "TZID:Z", "DTSTART;TZID=Z:20260101T000000", "UID:a", "UID:b", " x",
            "BEGIN:VALARM", "END:VALARM", "METHOD:REPLY", "BEGIN:VCARD", "END:VCARD", "FN:a", "",
        ]), 0..40),
        newline in proptest::sample::select(vec!["\r\n", "\n"]),
    ) {
        let text = lines.join(newline);
        let _ = cards(text.as_bytes(), 100);
        let Ok(file) = scan(text.as_bytes()) else { return Ok(()) };
        let mut read = Vec::new();
        for index in 0..file.len() {
            read.extend(file.object(index, &Limits::default()).ok());
        }
        // Un fichier lisible en entier donne les mêmes objets
        if let Ok(parsed) = parse_calendar_import(text.as_bytes(), &Limits::import()) {
            let whole: Vec<_> = split_by_uid(&parsed.value)
                .iter()
                .filter_map(|group| group.render(&Limits::default()).ok())
                .collect();
            prop_assert_eq!(read.len(), whole.len());
        }
    }
}
