// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés vérifiées sur des cartes et des objets tirés au sort.

use super::*;
use lyxal_dav::jscontact::apply_patch;
use proptest::prelude::*;
use std::collections::BTreeMap;

const NAMES: &[&str] = &[
    "N",
    "N",
    "FN",
    "FN",
    "TEL",
    "item1.TEL",
    "EMAIL",
    "item1.EMAIL",
    "ADR",
    "item1.ADR",
    "LABEL",
    "GEO",
    "item1.GEO",
    "TZ",
    "PHOTO",
    "KEY",
    "BDAY",
    "BIRTHPLACE",
    "DEATHDATE",
    "DEATHPLACE",
    "ANNIVERSARY",
    "X-ANNIVERSARY",
    "item2.X-ABDATE",
    "item2.X-ABLABEL",
    "item1.X-ABLABEL",
    "X-ABRELATEDNAMES",
    "KIND",
    "MEMBER",
    "RELATED",
    "GENDER",
    "REV",
    "CREATED",
    "UID",
    "ORG",
    "item3.ORG",
    "TITLE",
    "item3.TITLE",
    "ROLE",
    "NICKNAME",
    "CATEGORIES",
    "NOTE",
    "URL",
    "CONTACT-URI",
    "IMPP",
    "SOCIALPROFILE",
    "LANG",
    "LANGUAGE",
    "PRONOUNS",
    "GRAMGENDER",
    "EXPERTISE",
    "HOBBY",
    "CALURI",
    "FBURL",
    "CALADRURI",
    "SOURCE",
    "ORG-DIRECTORY",
    "PRODID",
    "JSPROP",
    "JSPROP",
    "XX",
    "X_A",
    "a_b.TEL",
    "AGENT",
    "X-ABSHOWAS",
    "CLIENTPIDMAP",
    "XML",
];

const PARAMS: &[&str] = &[
    "",
    "",
    "",
    "",
    ";TYPE=home",
    ";TYPE=WORK,voice,x",
    ";TYPE=PREF",
    ";PREF=1",
    ";PREF=500",
    ";ALTID=1",
    ";ALTID=1;LANGUAGE=fr",
    ";ALTID=1;LANGUAGE=de",
    ";LANGUAGE=fr",
    ";LANGUAGE=a b",
    ";ALTID=1;PHONETIC=ipa",
    ";ALTID=1;PHONETIC=script;SCRIPT=Latn;LANGUAGE=fr",
    ";PROP-ID=a",
    ";PROP-ID=a b",
    ";PROP-ID=vCardName",
    ";PROP-ID=uid",
    ";VALUE=text",
    ";VALUE=uri",
    ";VALUE=x-y",
    ";VALUE=date",
    ";DERIVED=TRUE",
    ";JSCOMPS=\";1;0\"",
    ";JSCOMPS=\"s,\\, ;0;s,-;1;3\"",
    ";JSCOMPS=x",
    ";SORT-AS=\"a,b\"",
    ";SORT-AS=\",,\"",
    ";LABEL=\"a^nb\"",
    ";GEO=\"geo:1,2\"",
    ";TZ=Europe/Paris",
    ";TZ=\"+0100\"",
    ";CC=FR",
    ";X_B=1",
    ";X-A=\"1,2\",3",
    ";MEDIATYPE=image/png",
    ";CALSCALE=gregorian",
    ";CALSCALE=hebrew",
    ";LEVEL=expert",
    ";LEVEL=high",
    ";INDEX=2",
    ";CREATED=20200101T000000Z",
    ";AUTHOR=\"http://a\"",
    ";USERNAME=u",
    ";SERVICE-TYPE=S",
    ";JSPTR=a",
    ";JSPTR=\"name/x\"",
    ";JSPTR=\"name/full\"",
    ";JSPTR=\"/b\"",
    ";JSPTR=\"a~1b\"",
    ";JSPTR=\"a~1b/~0\"",
    ";JSPTR=\"localizations/fr/a~01b\"",
    ";PREF=4294967296",
    ";INDEX=18446744073709551615",
    ";JSPTR=\"a/b\"",
    ";JSPTR=\"localizations/fr/a\"",
    ";ENCODING=b",
    ";ENCODING=QUOTED-PRINTABLE",
    ";CHARSET=latin1",
    ";HOME",
    ";;=",
    ";X-APPLE-OMIT-YEAR=1604",
    ";PHONETIC=x",
];

const VALUES: &[&str] = &[
    "",
    ";",
    ";;;;",
    "Doe;Jo;;;",
    "Doe;Jo;A,B;Dr.;Jr.,MD;;Jr.",
    "García,García;Jo;;;;García;",
    "a;b;c;d;e;f;g;h;i;j;k;l;m;n;o;p;q;r",
    "a;b;c;d;e;f;g;h;i;j;k;l;m;n;o;p;q;r;s",
    ";;1 rue A;Lyon;;69000;France",
    ";;;;;;;;;;1;rue A;;;;;;",
    "1604-04-12",
    "--0412",
    "--04",
    "2001",
    "2001-02",
    "20010203",
    "20010203T040506Z",
    "20010203T040506+0130",
    "T10",
    "2001-02-03T04:05:06.7Z",
    "_$!<Anniversary>!$_",
    "_$!<Friend>!$_",
    "Mer",
    "geo:1,2",
    "1;2",
    "tel:+33",
    "tel:\\a",
    "urn:uuid:1",
    "http://a/",
    "data:image/png;base64,AAAA",
    "data:image/png;base64,iVBORw0KGgpB",
    "iVBORw0KGgpB",
    "data:a/b;c=d;base64,AAAA",
    "AAAA",
    "group",
    "ORG",
    "COMPANY",
    "neuter",
    "+0200",
    "-0530",
    "Europe/Paris",
    "fr",
    "a,b",
    "@type,vCardProps",
    "vCardParams",
    "a\\,b\\;c\\nd",
    "true",
    "{\"a\":[1\\,2]}",
    "{\"a/b\":{\"~\":1}\\,\"~1\":2}",
    "9223372036854775807",
    "null",
    "\"x\"",
    "=C3=A9=",
    "a\r\n b",
    "\r\nAAAA",
    "é^n\"",
    "\u{1}",
];

fn line() -> impl Strategy<Value = String> {
    let choose = |list: &'static [&'static str]| prop::sample::select(list.to_vec());
    let value = prop_oneof![4 => choose(VALUES).prop_map(str::to_string), 1 => "[ -~é]{0,16}"];
    (choose(NAMES), choose(PARAMS), choose(PARAMS), value)
        .prop_map(|(name, one, other, value)| format!("{name}{one}{other}:{value}\r\n"))
}

fn any_card() -> impl Strategy<Value = String> {
    let version = prop::sample::select(vec!["2.1", "3.0", "4.0", "4.0"]);
    let start = prop::sample::select(vec!["", "FN:x\r\nN:x;;;;\r\n"]);
    (version, start, prop::collection::vec(line(), 0..9)).prop_map(|(version, start, lines)| {
        format!(
            "BEGIN:VCARD\r\nVERSION:{version}\r\n{start}{}END:VCARD\r\n",
            lines.concat()
        )
    })
}

fn text() -> impl Strategy<Value = String> {
    prop_oneof!["[a-zé]{1,6}", "[ -~éA\n]{1,12}", Just("García".to_string())]
}

fn maybe(
    fields: Vec<(&'static str, BoxedStrategy<Value>)>,
    more: Vec<(&'static str, BoxedStrategy<Value>)>,
) -> BoxedStrategy<Value> {
    let fixed = fields
        .into_iter()
        .map(|(name, value)| value.prop_map(move |v| (name, Some(v))).boxed());
    let more: Vec<_> = more
        .into_iter()
        .map(|(name, value)| prop::option::of(value).prop_map(move |v| (name, v)).boxed())
        .collect();
    let all: Vec<_> = fixed.into_iter().chain(more).collect();
    all.prop_map(|fields| {
        let fields = fields
            .into_iter()
            .filter_map(|(name, value)| Some((name.to_string(), value?)));
        Value::Object(fields.collect())
    })
    .boxed()
}

fn one_of(values: &'static [&'static str]) -> BoxedStrategy<Value> {
    prop::sample::select(values.to_vec())
        .prop_map(Value::from)
        .boxed()
}

fn some_text() -> BoxedStrategy<Value> {
    text().prop_map(Value::from).boxed()
}

fn some_uri() -> BoxedStrategy<Value> {
    one_of(&[
        "http://a/?b=c,d;e",
        "tel:+33",
        "urn:uuid:1",
        "data:image/png;base64,AAAA",
        "data:image/png;base64,iVBORw0KGgpB",
    ])
}

fn some_id() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "a",
        "b",
        "A-1",
        "x_y",
        "vCardProps",
        "vCardParams",
        "vCardName",
        "uid",
        "version",
        "kind",
    ])
    .prop_map(str::to_string)
}

fn elements(element: BoxedStrategy<Value>) -> BoxedStrategy<Value> {
    prop::collection::btree_map(some_id(), element, 1..4)
        .prop_map(|map: BTreeMap<String, Value>| Value::Object(map.into_iter().collect()))
        .boxed()
}

fn set(values: &'static [&'static str]) -> BoxedStrategy<Value> {
    prop::collection::btree_set(prop::sample::select(values.to_vec()), 1..3)
        .prop_map(|names| {
            Value::Object(
                names
                    .into_iter()
                    .map(|name| (name.to_string(), true.into()))
                    .collect(),
            )
        })
        .boxed()
}

fn listed(items: BoxedStrategy<Value>) -> BoxedStrategy<Value> {
    prop::collection::vec(items, 1..4)
        .prop_map(Value::from)
        .boxed()
}

fn pref() -> BoxedStrategy<Value> {
    (1u8..=100).prop_map(Value::from).boxed()
}

/// Propriétés communes à presque tous les éléments, et une inconnue.
fn common() -> Vec<(&'static str, BoxedStrategy<Value>)> {
    vec![
        ("contexts", set(&["work", "private"])),
        ("pref", pref()),
        ("label", some_text()),
        ("example.com:x", listed(some_text())),
        (
            "example.com:o",
            maybe(vec![("@type", some_text())], vec![("uid", some_text())]),
        ),
    ]
}

fn parts(kinds: &'static [&'static str]) -> BoxedStrategy<Value> {
    listed(maybe(
        vec![("kind", one_of(kinds)), ("value", some_text())],
        vec![],
    ))
}

fn date() -> BoxedStrategy<Value> {
    prop_oneof![
        Just(json!({ "year": 1980, "month": 2, "day": 3 })),
        Just(json!({ "month": 2, "day": 29 })),
        Just(json!({ "year": 1980 })),
        Just(json!({ "year": 1980, "month": 2 })),
        Just(json!({ "utc": "1980-02-03T04:05:06Z" })),
    ]
    .boxed()
}

/// Carte JSContact correcte.
fn any_object() -> impl Strategy<Value = Object> {
    let name_kinds: &[&str] = &[
        "title",
        "given",
        "given2",
        "surname",
        "surname2",
        "credential",
        "generation",
    ];
    let place_kinds: &[&str] = &[
        "room",
        "apartment",
        "floor",
        "building",
        "number",
        "name",
        "block",
        "subdistrict",
        "district",
        "locality",
        "region",
        "postcode",
        "country",
        "direction",
        "landmark",
        "postOfficeBox",
    ];
    let with = |mut more: Vec<(&'static str, BoxedStrategy<Value>)>| {
        more.extend(common());
        more
    };
    let place = maybe(
        vec![],
        vec![
            ("components", parts(place_kinds)),
            ("full", some_text()),
            ("coordinates", one_of(&["geo:1,2"])),
            ("timeZone", one_of(&["Europe/Paris", "Etc/GMT+5"])),
            ("countryCode", one_of(&["FR"])),
        ],
    );
    maybe(
        vec![("uid", one_of(&["u", "urn:uuid:9"]))],
        vec![
            ("kind", one_of(&["individual", "org", "group"])),
            ("language", one_of(&["fr"])),
            ("prodId", some_text()),
            ("created", one_of(&["2020-01-02T03:04:05Z"])),
            ("updated", one_of(&["2020-01-02T03:04:05Z"])),
            (
                "keywords",
                set(&[
                    "a",
                    "b,c",
                    "d;e",
                    "@type",
                    "vCardProps",
                    "vCardParams",
                    "uid",
                    "localizations",
                ]),
            ),
            (
                "members",
                set(&["urn:uuid:1", "mailto:a@b.fr", "@type", "uid"]),
            ),
            (
                "name",
                maybe(
                    vec![],
                    vec![
                        ("full", some_text()),
                        ("components", parts(name_kinds)),
                        ("example.com:n", some_text()),
                    ],
                ),
            ),
            (
                "nicknames",
                elements(maybe(vec![("name", some_text())], common())),
            ),
            (
                "organizations",
                elements(maybe(
                    vec![("name", some_text())],
                    vec![
                        ("units", listed(maybe(vec![("name", some_text())], vec![]))),
                        ("contexts", set(&["work"])),
                        ("sortAs", some_text()),
                    ],
                )),
            ),
            (
                "titles",
                elements(maybe(
                    vec![("name", some_text())],
                    vec![
                        ("kind", one_of(&["title", "role"])),
                        ("organizationId", one_of(&["a", "b"])),
                        ("label", some_text()),
                    ],
                )),
            ),
            (
                "emails",
                elements(maybe(vec![("address", some_text())], common())),
            ),
            (
                "phones",
                elements(maybe(
                    vec![("number", some_text())],
                    with(vec![(
                        "features",
                        set(&["voice", "mobile", "example.com:f"]),
                    )]),
                )),
            ),
            (
                "onlineServices",
                elements(maybe(
                    vec![("uri", some_uri())],
                    with(vec![("service", some_text()), ("user", some_text())]),
                )),
            ),
            (
                "addresses",
                elements(
                    maybe(vec![], with(vec![("full", some_text())]))
                        .prop_flat_map(move |base| {
                            place.clone().prop_map(move |mut place| {
                                let more = place.as_object_mut().unwrap();
                                more.extend(base.as_object().unwrap().clone());
                                place
                            })
                        })
                        .boxed(),
                ),
            ),
            (
                "anniversaries",
                elements(maybe(
                    vec![
                        ("kind", one_of(&["birth", "death", "wedding"])),
                        ("date", date()),
                    ],
                    vec![("place", maybe(vec![("full", some_text())], vec![]))],
                )),
            ),
            (
                "media",
                elements(maybe(
                    vec![
                        ("kind", one_of(&["photo", "logo", "sound"])),
                        ("uri", some_uri()),
                    ],
                    with(vec![("mediaType", one_of(&["image/png"]))]),
                )),
            ),
            (
                "links",
                elements(maybe(vec![("uri", some_uri())], common())),
            ),
            (
                "notes",
                elements(maybe(
                    vec![("note", some_text())],
                    vec![
                        ("created", one_of(&["2020-01-02T03:04:05Z"])),
                        (
                            "author",
                            maybe(vec![], vec![("name", some_text()), ("uri", some_uri())]),
                        ),
                    ],
                )),
            ),
            (
                "personalInfo",
                elements(maybe(
                    vec![
                        ("kind", one_of(&["hobby", "interest", "expertise"])),
                        ("value", some_text()),
                    ],
                    vec![
                        ("level", one_of(&["high", "medium", "low"])),
                        ("listAs", pref()),
                    ],
                )),
            ),
            (
                "relatedTo",
                Just(json!({ "urn:uuid:4": { "relation": { "friend": true } }, "Léa": {} }))
                    .boxed(),
            ),
            (
                "example.com:z/~1",
                maybe(vec![("a~/b", some_text())], vec![]),
            ),
        ],
    )
    .prop_map(object)
}

/// Tout JSON, sans rapport avec une carte.
fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        text().prop_map(Value::from),
    ];
    leaf.prop_recursive(4, 24, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            prop::collection::btree_map(
                prop::sample::select(vec![
                    "@type",
                    "kind",
                    "value",
                    "components",
                    "full",
                    "a",
                    "number",
                    "uri",
                    "name",
                    "vCardParams",
                    "isOrdered",
                    "contexts",
                    "",
                ])
                .prop_map(str::to_string),
                inner,
                0..4
            )
            .prop_map(|map| Value::Object(map.into_iter().collect())),
        ]
    })
}

const TOP: &[&str] = &[
    "name",
    "phones",
    "emails",
    "addresses",
    "localizations",
    "vCardProps",
    "anniversaries",
    "relatedTo",
    "members",
    "titles",
    "organizations",
    "keywords",
    "speakToAs",
    "media",
    "kind",
    "language",
    "x:y",
    "",
];

proptest! {
    #![proptest_config(ProptestConfig {
        cases: std::env::var("PROPTEST_CASES").ok().and_then(|n| n.parse().ok()).unwrap_or(256),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn any_text_is_read_written_and_renamed(text in any_card()) {
        let Ok(parsed) = parse_vcards(text.as_bytes(), &Limits::default()) else { return Ok(()) };
        for card in &parsed.value {
            check(card);
        }
    }

    #[test]
    fn a_correct_object_is_written_and_read_back(wanted in any_object()) {
        let text = created(&wanted).unwrap_or_else(|error| {
            panic!("{error:?} : {}\n{wanted:#?}", property(&error))
        });
        check(&card(&text));
        // Les mêmes choix valent pour une carte 3.0.
        let card = card("BEGIN:VCARD\r\nVERSION:3.0\r\nN:x;;;;\r\nFN:x\r\nTEL:1\r\nEND:VCARD\r\n");
        let result = edited(&view(&card), &wanted);
        prop_assert!(result.is_ok(), "{:?}\n{:#?}", result.map_err(|e| property(&e)), wanted);
    }

    /// Retirer une propriété entière réussit toujours et la fait disparaître.
    #[test]
    fn any_property_can_be_removed(text in any_card(), index in 0usize..20) {
        let Ok(parsed) = parse_vcards(text.as_bytes(), &Limits::default()) else { return Ok(()) };
        for card in &parsed.value {
            let view = view(card);
            let names: Vec<&String> =
                view.object().keys().filter(|name| !["@type", "version", "uid"].contains(&name.as_str())).collect();
            let Some(name) = names.get(index % names.len().max(1)) else { continue };
            let mut wanted = view.object().clone();
            wanted.remove(name.as_str());
            let edits = view.edits(&wanted).unwrap_or_else(|error| {
                panic!("{name} : {error:?} {}\n{text}", property(&error))
            });
            let again = view.card().apply(edits, &Limits::default()).unwrap().value;
            let again = self::view(&again);
            let languages = again.object().get("localizations").and_then(Value::as_object);
            for patch in languages.into_iter().flat_map(Object::values) {
                let of_name = |path: &String| path.split_once('/').is_some_and(|(top, _)| top == name.as_str());
                prop_assert!(!patch.as_object().unwrap().keys().any(of_name), "{name}\n{text}");
            }
            // La même traduction écrite par le client est refusée.
            if again.object().get(name.as_str()).is_none() {
                let mut wanted = again.object().clone();
                wanted.insert("localizations".into(), json!({ "zz": { format!("{name}/a/b"): "x" } }));
                prop_assert!(again.edits(&wanted).is_err(), "{name}\n{text}");
            }
            // Un nom affiché redevient celui que la vCard exige.
            prop_assert!(*name == "name" || !again.object().contains_key(*name), "{name}\n{text}");
        }
    }

    /// Un objet quelconque est accepté ou refusé par une erreur, jamais autrement.
    #[test]
    fn any_json_is_accepted_or_refused(
        text in any_card(), name in prop::sample::select(TOP.to_vec()), value in any_json(),
        element in any::<bool>(),
    ) {
        let Ok(parsed) = parse_vcards(text.as_bytes(), &Limits::default()) else { return Ok(()) };
        for card in &parsed.value {
            let view = view(card);
            let mut wanted = view.object().clone();
            let value = if element { json!({ "a": value }) } else { value.clone() };
            wanted.insert(name.into(), value);
            let _ = edited(&view, &wanted);
            let _ = created(&wanted);
        }
    }

    #[test]
    fn any_patch_is_applied_or_refused(object_ in any_json(), pointer in "[a/~01]{0,6}", value in any_json()) {
        let Value::Object(mut object_) = object_ else { return Ok(()) };
        let mut patch = Object::new();
        patch.insert(pointer, value);
        let _ = apply_patch(&mut object_, &patch);
    }
}
