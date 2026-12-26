// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés vérifiées sur des cartes tirées au sort (sous-lot 14c).

use lyxal_dav::{
    vcard::{parse_vcards, parse_vcards_import, Entry, Vcard, VcardVersion},
    Limits,
};
use proptest::prelude::*;

fn read(text: &str) -> Vec<Vcard> {
    parse_vcards(text.as_bytes(), &Limits::default())
        .unwrap()
        .value
}

fn converted(card: &Vcard, to: VcardVersion) -> Vcard {
    let mut cards = read(&card.render(to));
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].version(), Some(to));
    cards.remove(0)
}

/// Ligne qui a un équivalent exact dans l'autre version.
fn common_line() -> impl Strategy<Value = String> {
    let text = "[a-zé ;,^\"]{0,12}".prop_map(|text| text.replace(';', "\\;").replace(',', "\\,"));
    let types = prop::sample::select(vec!["", ";TYPE=HOME", ";TYPE=work,VOICE", ";TYPE=PREF"]);
    let name = prop::sample::select(vec![
        "NOTE",
        "TEL",
        "EMAIL",
        "TITLE",
        "NICKNAME",
        "X-A",
        "item7.URL",
        "item7.X-ABLABEL",
    ]);
    prop_oneof![
        (name, types, text.clone()).prop_map(|(name, types, text)| format!("{name}{types}:{text}")),
        (1000i32..9999, 1u8..13, 1u8..29).prop_map(|(y, m, d)| format!("BDAY:{y:04}-{m:02}-{d:02}")),
        (1u8..13, 1u8..29).prop_map(|(m, d)| format!("BDAY;X-APPLE-OMIT-YEAR=1604:1604-{m:02}-{d:02}")),
        (text.clone(), text).prop_map(|(a, b)| format!("ADR;TYPE=HOME:;;{a};{b},x;;;\r\nLABEL;TYPE=HOME:{a}")),
        "[A-Za-z0-9+/]{4}{1,30}".prop_map(|data| format!("PHOTO;ENCODING=b;TYPE=JPEG:{data}")),
        prop::sample::select(vec![
            "TZ:+02:00", "GEO:1.5;-2", "UID:abc", "UID:urn:uuid:1", "X-ADDRESSBOOKSERVER-KIND:group",
            "X-ADDRESSBOOKSERVER-MEMBER:urn:uuid:2", "X-GENDER:F", "REV:2026-01-02T03:04:05Z",
            "item3.X-ABRELATEDNAMES:Lou\r\nitem3.X-ABLabel:_$!<Child>!$_",
            "X-ANNIVERSARY:2001-02-03\r\nitem1.X-ABDATE:2001-02-03\r\nitem1.X-ABLabel:_$!<Anniversary>!$_",
        ]).prop_map(str::to_string),
    ]
}

/// Ligne quelconque, souvent mal formée.
fn any_line() -> impl Strategy<Value = String> {
    let name = prop::sample::select(vec![
        "N",
        "FN",
        "TEL",
        "ADR",
        "LABEL",
        "PHOTO",
        "BDAY",
        "ANNIVERSARY",
        "X-ANNIVERSARY",
        "KIND",
        "MEMBER",
        "RELATED",
        "GENDER",
        "GEO",
        "TZ",
        "REV",
        "UID",
        "item1.X-ABDATE",
        "item1.X-ABLABEL",
        "item2.X-ABRELATEDNAMES",
        "item2.X-ABLABEL",
        "X-ABSHOWAS",
        "AGENT",
        "XX",
    ]);
    let param = prop::sample::select(vec![
        "",
        ";ENCODING=QUOTED-PRINTABLE",
        ";ENCODING=b",
        ";BASE64",
        ";VALUE=text",
        ";VALUE=uri",
        ";VALUE=x",
        ";TYPE=PREF,spouse",
        ";TYPE=JPEG",
        ";PREF=1",
        ";CHARSET=latin1",
        ";;=",
        ";X-APPLE-OMIT-YEAR=1604",
        ";LABEL=\"a:b\"",
        ";MEDIATYPE=image/png",
        ";HOME",
    ]);
    let value = prop_oneof![
        "[ -~é]{0,20}",
        prop::sample::select(vec![
            "1604-04-12",
            "--0412",
            "20010203",
            "_$!<Anniversary>!$_",
            "_$!<Friend>!$_",
            "geo:1,2",
            "1;2",
            "tel:+33",
            "urn:uuid:1",
            "data:image/png;base64,AAAA",
            "AAAA",
            "group",
            "org",
            "COMPANY",
            "M",
            "=C3=A9=",
            "a=\r\nb=",
            "",
            "+0200",
            "\r\nAAAA",
        ])
        .prop_map(str::to_string),
    ];
    (name, param, param_twice(), value).prop_map(|(n, p, q, v)| format!("{n}{p}{q}:{v}"))
}

fn param_twice() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["", "", ";TYPE=HOME", ";ENCODING=b", ";ALTID=1"])
}

fn text(version: &str, lines: &[String]) -> String {
    let body: String = lines.iter().map(|line| format!("{line}\r\n")).collect();
    format!("BEGIN:VCARD\r\nVERSION:{version}\r\nFN:x\r\nN:x;;;;\r\n{body}END:VCARD\r\n")
}

/// Propriétés comparables : `VERSION` mise à part, sans tenir compte de l'ordre.
fn shown(card: &Vcard) -> Vec<String> {
    let show = |entry: &Entry| {
        let mut params: Vec<String> = entry
            .params()
            .iter()
            .map(|p| format!("{}={:?}", p.name(), p.values()))
            .collect();
        params.sort();
        format!(
            "{:?}|{}|{params:?}|{}",
            entry.group(),
            entry.name().as_str(),
            value_text(entry)
        )
    };
    let mut all: Vec<String> = card.entries().iter().skip(1).map(show).collect();
    all.sort();
    all
}

fn value_text(entry: &Entry) -> String {
    use lyxal_dav::vcard::Value;
    match entry.value() {
        Value::Binary(binary) => format!("{:?} {}", binary.media_type(), binary.base64()),
        Value::List(items) => format!("{items:?}"),
        Value::Fields(fields) => format!("{fields:?}"),
        other => other.as_str().unwrap_or_default().to_string(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Ce qui a un équivalent revient à l'identique.
    #[test]
    fn a_round_trip_loses_nothing(lines in prop::collection::vec(common_line(), 0..12)) {
        let first = &read(&text("3.0", &lines))[0];
        let four = converted(first, VcardVersion::V4);
        let again = converted(&converted(&four, VcardVersion::V3), VcardVersion::V4);
        prop_assert_eq!(shown(&four), shown(&again));
    }

    /// Une carte quelconque se convertit en une carte lisible, qui garde toutes ses propriétés
    /// sauf celles que la norme réunit en une.
    #[test]
    fn any_card_converts_to_a_readable_one(
        version in prop::sample::select(vec!["2.1", "3.0", "4.0", "5"]),
        lines in prop::collection::vec(any_line(), 0..12),
    ) {
        let input = text(version, &lines);
        let Ok(parsed) = parse_vcards(input.as_bytes(), &Limits::default()) else { return Ok(()) };
        for card in &parsed.value {
            for to in [VcardVersion::V3, VcardVersion::V4] {
                let rendered = converted(card, to);
                // `LABEL` rejoint `ADR`, un libellé et une date en double rejoignent leur propriété.
                let absorbed = ["LABEL", "X-ABLABEL", "X-ABDATE", "X-ANNIVERSARY", "ANNIVERSARY"];
                let count = |card: &Vcard| {
                    card.entries().iter().filter(|e| !absorbed.contains(&e.name().as_str())).count()
                };
                prop_assert!(count(&rendered) >= count(card), "{input}\n{}", card.render(to));
                // Convertir deux fois ne change plus rien.
                let text = card.render(to);
                prop_assert_eq!(rendered.render(to), text);
            }
        }
    }

    #[test]
    fn any_bytes_are_read_or_refused(input in prop::collection::vec(any::<u8>(), 0..300)) {
        let mut text = b"BEGIN:VCARD\r\nVERSION:2.1\r\n".to_vec();
        text.extend(&input);
        text.extend(b"\r\nEND:VCARD\r\n");
        for card in parse_vcards_import(&text, &Limits::import()).into_iter().flat_map(|p| p.value) {
            let _ = (card.projection(), card.render(VcardVersion::V3), card.render(VcardVersion::V4));
        }
    }
}
