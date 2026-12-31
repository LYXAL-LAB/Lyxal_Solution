// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture de cartes telles que les écrivent les carnets d'adresses : fichiers écrits pour Lyxal,
//! sans aucune donnée réelle (sous-lot 14c).

use lyxal_dav::{
    text::{Edit, Param},
    vcard::{
        parse_vcards, parse_vcards_import, write_vcard, Binary, CardKind, Entry, MemberRef,
        Property, Value, Vcard, VcardVersion,
    },
    DavFormatError, Diagnostic, DiagnosticKind, Limit, Limits, MalformedReason, Parsed,
};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("fixtures/vcard/", $name)).as_slice()
    };
}

fn read(input: &[u8]) -> Parsed<Vec<Vcard>> {
    parse_vcards(input, &Limits::default()).unwrap()
}

/// Carte 3.0 ou 4.0 faite de ces lignes, et les anomalies relevées.
fn card(version: &str, lines: &str) -> Parsed<Vcard> {
    let text = format!(
        "BEGIN:VCARD\nVERSION:{version}\n{}\nEND:VCARD\n",
        lines.trim()
    );
    let mut parsed = read(text.replace('\n', "\r\n").as_bytes());
    assert_eq!(parsed.value.len(), 1);
    Parsed {
        value: parsed.value.remove(0),
        diagnostics: parsed.diagnostics,
    }
}

fn kinds(diagnostics: &[Diagnostic]) -> Vec<DiagnosticKind> {
    diagnostics.iter().map(|d| d.kind).collect()
}

fn text<'c>(card: &'c Vcard, name: &Property) -> Option<&'c str> {
    card.entry(name).and_then(|entry| entry.value().as_str())
}

fn emails(card: &Vcard) -> Vec<String> {
    let emails = card.projection().emails;
    emails
        .iter()
        .map(|address| address.as_str().into())
        .collect()
}

#[test]
fn an_apple_contact_is_read_with_its_groups() {
    let input = fixture!("apple_contact.vcf");
    let parsed = read(input);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let card = &parsed.value[0];
    assert_eq!(card.source().as_str().as_bytes(), input);
    assert_eq!(card.version(), Some(VcardVersion::V3));
    let second = card.entries_named(&Property::Email).nth(1).unwrap();
    assert_eq!(second.group(), Some("item1"));
    assert_eq!(card.label(second), Some("Association"));
    let phone = card.entry(&Property::Tel).unwrap();
    assert_eq!(phone.types().collect::<Vec<_>>(), ["CELL", "VOICE", "pref"]);
    assert!(phone.is_preferred() && !second.is_preferred());
    let Value::Binary(photo) = card.entry(&Property::Photo).unwrap().value() else {
        panic!("photo attendue");
    };
    assert_eq!(
        (photo.media_type(), photo.byte_len()),
        (Some("image/jpeg"), 63)
    );

    let projection = card.projection();
    assert_eq!(
        projection.uid.as_deref(),
        Some("0F4C9B1E-0000-4000-8000-000000000001")
    );
    assert_eq!(projection.kind, CardKind::Individual);
    assert_eq!(projection.display_name, "Camille Exemple");
    assert_eq!(
        projection.organization.as_deref(),
        Some("Atelier des Lilas")
    );
    assert!(projection.has_photo && projection.members.is_empty());
    assert_eq!(emails(card), ["camille@example.org", "camille@example.com"]);
}

#[test]
fn an_apple_group_lists_its_members() {
    let parsed = read(fixture!("apple_group.vcf"));
    let projection = parsed.value[0].projection();
    assert_eq!(projection.kind, CardKind::Group);
    assert_eq!(
        projection.members,
        ["1", "2"].map(|last| MemberRef::Uid(format!("0F4C9B1E-0000-4000-8000-00000000000{last}")))
    );
}

#[test]
fn members_are_cards_addresses_or_links() {
    let card = card(
        "4.0",
        "FN:x\nUID:1\nKIND:group\nMEMBER:URN:UUID:03a0e51f\nMEMBER:mailto:Alix@example.org\n\
         MEMBER:https://example.org/a.vcf\nMEMBER:sans-schema",
    );
    let members = card.value.projection().members;
    assert_eq!(members[0], MemberRef::Uid("03a0e51f".into()));
    assert!(
        matches!(&members[1], MemberRef::Email(address) if address.as_str() == "alix@example.org")
    );
    assert_eq!(
        members[2],
        MemberRef::Uri("https://example.org/a.vcf".into())
    );
    assert_eq!(members[3], MemberRef::Uid("sans-schema".into()));
}

#[test]
fn an_old_card_is_read_with_its_encodings() {
    use DiagnosticKind::*;
    let parsed = read(fixture!("android_21.vcf"));
    // Un relevé par texte pour la ligne vide, puis par carte.
    assert_eq!(
        kinds(&parsed.diagnostics),
        [
            LegacyVcard,
            MissingUid,
            GuessedCharset,
            EmptyLine,
            LegacyVcard,
            MissingUid,
            MissingDisplayName
        ]
    );
    let [first, second] = &parsed.value[..] else {
        panic!("deux cartes attendues");
    };
    assert_eq!(first.version(), None);
    assert_eq!(text(first, &Property::Fn), Some("Zoé Exémple"));
    assert_eq!(
        text(first, &Property::Note),
        Some("Première ligne\nseconde, avec une suite; et la fin")
    );
    let phone = first.entry(&Property::Tel).unwrap();
    assert_eq!(phone.types().collect::<Vec<_>>(), ["CELL", "PREF"]);
    let Value::Binary(photo) = first.entry(&Property::Photo).unwrap().value() else {
        panic!("photo attendue");
    };
    assert_eq!(
        (photo.media_type(), photo.byte_len()),
        (Some("image/jpeg"), 63)
    );
    assert_eq!(second.projection().display_name, "Sans-Nom");
    assert!(second
        .source()
        .as_str()
        .starts_with("BEGIN:VCARD\r\nVERSION:2.1\r\nN:Sans-Nom"));
    // Le numéro de ligne reste celui du fichier.
    assert_eq!(parsed.diagnostics.last().unwrap().line, 15);
}

#[test]
fn an_import_uses_the_character_set_of_each_line() {
    let input = fixture!("outlook_21_windows1252.vcf");
    assert_eq!(
        parse_vcards(input, &Limits::default()).unwrap_err(),
        DavFormatError::Malformed {
            reason: MalformedReason::InvalidUtf8,
            line: 3
        }
    );
    let parsed = parse_vcards_import(input, &Limits::import()).unwrap();
    let card = &parsed.value[0];
    assert_eq!(text(card, &Property::Fn), Some("Renée Exemple"));
    assert_eq!(text(card, &Property::Label), Some("12 rue\nécole"));
    assert_eq!(
        card.projection().organization.unwrap(),
        "Atelier d\u{2019}écriture"
    );
    let converted = kinds(&parsed.diagnostics);
    let count = |kind| converted.iter().filter(|other| **other == kind).count();
    assert_eq!(count(DiagnosticKind::CharsetConverted), 3);
    assert_eq!(count(DiagnosticKind::InvalidUtf8Replaced), 0);

    let parsed = parse_vcards_import(
        b"BEGIN:VCARD\r\nVERSION:3.0\r\nFN:\xe9\r\nEND:VCARD\r\n",
        &Limits::import(),
    );
    let parsed = parsed.unwrap();
    assert_eq!(text(&parsed.value[0], &Property::Fn), Some("\u{fffd}"));
    assert!(kinds(&parsed.diagnostics).contains(&DiagnosticKind::InvalidUtf8Replaced));
}

#[test]
fn a_recent_card_is_read_with_its_types() {
    let parsed = read(fixture!("v4_contact.vcf"));
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let card = &parsed.value[0];
    let value = |name| card.entry(&name).unwrap().value().clone();
    let one = |text: &str| vec![text.to_string()];
    assert_eq!(
        value(Property::Gender),
        Value::Fields(vec![one("O"), one("non binaire")])
    );
    assert_eq!(
        value(Property::Org),
        Value::Fields(vec![one("Atelier, Lilas & Cie")])
    );
    assert_eq!(
        value(Property::Categories),
        Value::List(vec!["amis".into(), "travail,projets".into()])
    );
    assert_eq!(value(Property::Bday), Value::Raw("--0203".into()));
    assert_eq!(
        card.entry(&Property::Adr).unwrap().param("label"),
        Some("Alix Exemple\nAtelier \"A\"")
    );
    let phone = card.entry(&Property::Tel).unwrap();
    assert_eq!(phone.types().collect::<Vec<_>>(), ["voice", "home"]);
    assert_eq!(
        value(Property::Photo),
        Value::Binary(Binary::new(Some("image/png"), "iVBORw0KGgo=").unwrap())
    );
}

/// L'accent circonflexe est un caractère ordinaire avant la 4.0.
#[test]
fn a_caret_is_decoded_in_the_recent_version_only() {
    let label = |version| {
        let card = card(version, "FN:x\nUID:1\nADR;LABEL=a^nb:;;;;;;").value;
        card.entries()[3].param("LABEL").unwrap().to_string()
    };
    assert_eq!(label("4.0"), "a\nb");
    assert_eq!(label("3.0"), "a^nb");
}

#[test]
fn the_displayed_name_never_lies_about_its_absence() {
    let name = |lines: &str| {
        let parsed = card("3.0", &format!("UID:1\n{lines}"));
        assert!(kinds(&parsed.diagnostics).contains(&DiagnosticKind::MissingDisplayName));
        parsed.value.projection().display_name
    };
    assert_eq!(
        name("N:Exemple;Alix;Lou,Max;Dr;Jr"),
        "Dr Alix Lou Max Exemple Jr"
    );
    assert_eq!(name("FN: \nN:;;;;\nORG:;Atelier"), "Atelier");
    assert_eq!(name("TEL:0600000001\nEMAIL:a@example.org"), "a@example.org");
    assert_eq!(name("TEL:0600000001"), "0600000001");
    assert_eq!(name("NOTE:rien"), "");
}

#[test]
fn the_projection_gives_names_and_dates_to_sort_by() {
    let of = |version: &str, lines: &str| {
        let card = card(version, &format!("FN:x\nUID:1\n{lines}"));
        let found = card.value.projection();
        let dates = [found.created, found.updated].map(|at| at.map(|at| at.to_string()));
        (found.given, found.surname, dates)
    };
    let text = |text: &str| Some(text.to_string());
    let (given, surname, dates) = of(
        "4.0",
        "N:Garcia,Lopez;Ana, Maria ;;;;Lopez;\nCREATED:20200102T030405Z\nREV:20210102T030405Z",
    );
    assert_eq!((given, surname), (text("Ana Maria"), text("Garcia")));
    let expected = [text("2020-01-02T03:04:05Z"), text("2021-01-02T03:04:05Z")];
    assert_eq!(dates, expected);
    // Sans `N`, ou sans l'heure entière : rien n'est deviné
    assert_eq!(of("3.0", "REV:2021-01"), (None, None, [None, None]));
    assert_eq!(of("3.0", "N:;;;;"), (None, None, [None, None]));
}

#[test]
fn a_kind_the_server_does_not_know_is_a_person() {
    let kind = |lines: &str| {
        card("3.0", &format!("FN:x\nUID:1\n{lines}"))
            .value
            .projection()
            .kind
    };
    assert_eq!(kind("X-ABShowAs:COMPANY"), CardKind::Org);
    assert_eq!(kind("KIND:Location"), CardKind::Location);
    assert_eq!(kind("KIND:application"), CardKind::Application);
    assert_eq!(kind("KIND:device").as_str(), "device");
    assert_eq!(kind("KIND:robot").as_str(), "individual");
    assert_eq!(
        kind("KIND:org\nX-ADDRESSBOOKSERVER-KIND:group"),
        CardKind::Org
    );
}

#[test]
fn anomalies_are_reported_and_the_text_is_kept() {
    use DiagnosticKind::*;
    let parsed = card(
        "3.0",
        "FN:x\nUID:1\nUID:2\nBDAY:vers 1980\nPHOTO;ENCODING=b:pas du base64 !\nREV:20260230\n\
         TZ:Europe/Paris\nNOTE;ENCODING=x-inconnu:a\nsans deux points",
    );
    let found: Vec<_> = parsed
        .diagnostics
        .iter()
        .map(|d| (d.kind, d.line))
        .collect();
    assert_eq!(
        found,
        [
            (DuplicateSingleProperty, 5),
            (InvalidDateValue, 6),
            (InvalidValue, 7),
            (InvalidDateValue, 8),
            (InvalidValue, 9),
            (InvalidValue, 10),
            (InvalidLine, 11),
        ]
    );
    let card = parsed.value;
    assert_eq!(text(&card, &Property::Bday), Some("vers 1980"));
    assert_eq!(text(&card, &Property::Photo), Some("pas du base64 !"));
    assert_eq!(card.projection().uid.as_deref(), Some("1"));
    assert!(!card.projection().has_photo);
    // Une même propriété en deux langues n'est pas un doublon.
    let parsed = self::card(
        "4.0",
        "FN:x\nUID:1\nN;ALTID=1:a;;;;\nN;ALTID=1;LANGUAGE=jp:b;;;;",
    );
    assert!(parsed.diagnostics.is_empty());
}

#[test]
fn an_unknown_version_is_read_as_the_common_one() {
    let text = "BEGIN:VCARD\r\nFN:x\r\nUID:1\r\nEND:VCARD\r\n";
    let parsed = read(text.as_bytes());
    assert_eq!(kinds(&parsed.diagnostics), [DiagnosticKind::UnknownVersion]);
    assert_eq!(parsed.value[0].version(), Some(VcardVersion::V3));
}

#[test]
fn an_agent_of_the_old_version_is_kept_as_a_text() {
    let text =
        "BEGIN:VCARD\r\nVERSION:2.1\r\nFN:x\r\nAGENT:\r\nBEGIN:VCARD\r\nVERSION:2.1\r\nFN:y\r\n\
                AGENT:\r\nBEGIN:VCARD\r\nEND:VCARD\r\nEND:VCARD\r\nUID:1\r\nEND:VCARD\r\n";
    let parsed = read(text.as_bytes());
    assert_eq!(parsed.value.len(), 1);
    let card = &parsed.value[0];
    let agent = self::text(card, &Property::Agent).unwrap();
    assert!(agent.starts_with("BEGIN:VCARD\nVERSION:2.1\nFN:y\n") && agent.ends_with("END:VCARD"));
    assert_eq!(card.projection().display_name, "x");
    let rendered = card.render(VcardVersion::V3).into_owned();
    let again = read(rendered.as_bytes());
    assert_eq!(self::text(&again.value[0], &Property::Agent), Some(agent));
}

#[test]
fn what_is_not_a_card_is_refused() {
    let error = |text: &str| parse_vcards(text.as_bytes(), &Limits::default()).unwrap_err();
    let malformed = |reason, line| DavFormatError::Malformed { reason, line };
    for text in ["", "FN:x\r\n", "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n"] {
        assert_eq!(error(text), DavFormatError::NotVcard);
    }
    assert_eq!(
        error("BEGIN:VCARD\nFN:x\n"),
        malformed(MalformedReason::UnterminatedComponent, 1)
    );
    assert_eq!(
        error("BEGIN:VCARD\nBEGIN:VCARD\nEND:VCARD\nEND:VCARD\n"),
        malformed(MalformedReason::UnterminatedComponent, 1)
    );
    assert_eq!(
        error("BEGIN:VCARD\nEND:VCALENDAR\n"),
        malformed(MalformedReason::UnexpectedEnd, 2)
    );
    assert_eq!(
        error("END:VCARD\n"),
        malformed(MalformedReason::UnexpectedEnd, 1)
    );
    assert_eq!(
        error("BEGIN:VCARD\nVERSION:2.1\nAGENT:\nBEGIN:VCARD\nEND:VCARD\n"),
        malformed(MalformedReason::UnterminatedComponent, 1)
    );
}

#[test]
fn every_limit_stops_the_reading() {
    let limit = |lines: &str, limits: Limits| {
        let text = format!("BEGIN:VCARD\nVERSION:3.0\n{lines}\nEND:VCARD\n");
        match parse_vcards(text.as_bytes(), &limits) {
            Err(DavFormatError::TooLarge { limit }) => limit,
            other => panic!("borne attendue, {other:?}"),
        }
    };
    let limits = Limits::default;
    let long = "a".repeat(65 * 1024);
    assert_eq!(limit(&format!("NOTE:{long}"), limits()), Limit::LineBytes);
    let parts = format!(
        "NOTE;ENCODING=QUOTED-PRINTABLE:{}",
        "abcdefgh=\n".repeat(9000)
    );
    assert_eq!(limit(&parts, limits()), Limit::LineBytes);
    let small = Limits {
        max_line_bytes: 1000,
        ..limits()
    };
    let photo = format!("PHOTO;ENCODING=b:{}", "AAAA\n".repeat(400));
    assert_eq!(limit(&photo, small), Limit::LineBytes);
    let few = Limits {
        max_values_per_entry: 5,
        ..limits()
    };
    assert_eq!(limit("N:;;;;;", few.clone()), Limit::ValuesPerEntry);
    assert_eq!(limit("CATEGORIES:a,b,c,d,e,f", few), Limit::ValuesPerEntry);
    let few = Limits {
        max_total_values: 5,
        ..limits()
    };
    assert_eq!(limit("NOTE:a\n".repeat(6).trim(), few), Limit::TotalValues);
    let few = Limits {
        max_entries_per_component: 3,
        ..limits()
    };
    assert_eq!(
        limit("NOTE:a\nNOTE:a\nNOTE:a", few),
        Limit::EntriesPerComponent
    );
    let few = Limits {
        max_components: 1,
        ..limits()
    };
    let cards = "BEGIN:VCARD\nEND:VCARD\n".repeat(2);
    assert_eq!(
        parse_vcards(cards.as_bytes(), &few).unwrap_err(),
        DavFormatError::TooLarge {
            limit: Limit::Components
        }
    );
    // Une photo peut dépasser la borne d'une ligne de texte.
    let photo = format!(
        "BEGIN:VCARD\nVERSION:4.0\nPHOTO:data:image/png;base64,{}\nEND:VCARD\n",
        "A".repeat(200_000)
    );
    assert!(read(photo.as_bytes()).value[0].projection().has_photo);
}

#[test]
fn an_edition_changes_its_lines_only() {
    let input = fixture!("apple_contact.vcf");
    let card = read(input).value.remove(0);
    let note = Entry::new(Property::Note, Value::Text("a, b; c\nd".into()));
    let phone = card.entry(&Property::Tel).unwrap();
    let mail = card.entry(&Property::Email).unwrap();
    let new_phone = Entry::new(Property::Tel, Value::Text("0600000009".into()))
        .with_param(Param::new("TYPE", "CELL"))
        .with_group("item9");
    let edits = vec![
        Edit::insert_after(card.begin(), note.to_line(VcardVersion::V3).unwrap()),
        Edit::replace(
            phone.line().unwrap(),
            new_phone.to_line(VcardVersion::V3).unwrap(),
        ),
        Edit::remove(mail.line().unwrap()),
    ];
    let edited = card.apply(edits, &Limits::default()).unwrap().value;
    let expected = String::from_utf8(input.to_vec())
        .unwrap()
        .replace("BEGIN:VCARD\r\n", "BEGIN:VCARD\r\nNOTE:a\\, b\\; c\\nd\r\n")
        .replace(
            "TEL;type=CELL;type=VOICE;type=pref:06 00 00 00 01",
            "item9.TEL;TYPE=CELL:0600000009",
        )
        .replace(
            "EMAIL;type=INTERNET;type=HOME;type=pref:Camille@example.org\r\n",
            "",
        );
    assert_eq!(edited.source().as_str(), expected);

    // Une carte ancienne se convertit avant de se modifier.
    let old = &read(fixture!("android_21.vcf")).value[0];
    assert_eq!(
        old.apply(vec![], &Limits::default()).unwrap_err(),
        DavFormatError::Unwritable
    );
}

#[test]
fn a_new_card_is_written_in_both_versions() {
    let one = |text: &str| vec![text.to_string()];
    let entries = [
        Entry::new(Property::Uid, Value::Uri("urn:uuid:1".into())),
        Entry::new(Property::Fn, Value::Text("Alix; Exemple".into())),
        Entry::new(
            Property::N,
            Value::Fields(vec![one("Exemple"), vec!["Alix".into(), "Lou".into()]]),
        ),
        Entry::new(Property::Tel, Value::Uri("tel:+33600000001".into())),
        Entry::new(
            Property::Photo,
            Value::Binary(Binary::new(Some("image/png"), "iVBORw0KGgo=").unwrap()),
        ),
    ];
    let write = |version, entries: &[Entry]| write_vcard(version, entries, &Limits::default());
    assert_eq!(
        write(VcardVersion::V3, &entries).unwrap(),
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:urn:uuid:1\r\nFN:Alix\\; Exemple\r\nN:Exemple;Alix,Lou\r\n\
         TEL;VALUE=uri:tel:+33600000001\r\nPHOTO;ENCODING=b;TYPE=PNG:iVBORw0KGgo=\r\nEND:VCARD\r\n"
    );
    assert_eq!(
        write(VcardVersion::V4, &entries).unwrap(),
        "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:urn:uuid:1\r\nFN:Alix\\; Exemple\r\nN:Exemple;Alix,Lou\r\n\
         TEL;VALUE=uri:tel:+33600000001\r\nPHOTO:data:image/png;base64,iVBORw0KGgo=\r\nEND:VCARD\r\n"
    );
    // Sans nom, avec une version en trop, ou avec une forme que la propriété n'a pas : refusé.
    let refused = |version, entries: &[Entry]| {
        assert_eq!(write(version, entries), Err(DavFormatError::Unwritable));
    };
    refused(VcardVersion::V4, &entries[..1]);
    refused(VcardVersion::V3, &entries[..2]);
    let name = entries[1].clone();
    for extra in [
        Entry::new(Property::Version, Value::Text("4.0".into())),
        Entry::new(Property::Note, Value::List(vec!["a".into()])),
        Entry::new(
            Property::Org,
            Value::Fields(vec![vec!["a".into(), "b".into()]]),
        ),
        Entry::new(Property::Url, Value::Uri("https://a\r\nFN:b".into())),
        Entry::new(Property::Note, Value::Text("a".into())).with_group("a:b"),
    ] {
        refused(VcardVersion::V4, &[name.clone(), extra]);
    }
}

#[test]
fn nothing_of_the_card_is_shown_by_debug() {
    let parsed = read(fixture!("apple_contact.vcf"));
    let shown = format!("{parsed:?} {:?}", parsed.value[0].projection());
    for secret in [
        "Exemple", "Camille", "example", "0600", "06 00", "item", "4AAQ", "0F4C",
    ] {
        assert!(!shown.contains(secret), "{secret}");
    }
}
