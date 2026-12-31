// SPDX-License-Identifier: AGPL-3.0-only

//! Modifications ciblées : les lignes écrites, et celles qui ne bougent pas.

use super::*;
use lyxal_dav::{
    jscontact::apply_patch,
    json::{Blob, Blobs, JsonLimit, JsonLimits},
};

/// Applique un patch au JSON de la carte et rend ses lignes, sans `BEGIN`, `VERSION` ni `END`.
fn patched(card: &Vcard, patch: Value) -> Result<Vec<String>, ConvertError> {
    let view = view(card);
    let mut wanted = view.object().clone();
    apply_patch(&mut wanted, &object(patch))?;
    let card = edited(&view, &wanted)?;
    let text = card.source().as_str().replace("\r\n ", "");
    let kept = |line: &&str| {
        !["BEGIN", "VERSION", "END"]
            .iter()
            .any(|name| line.starts_with(name))
    };
    Ok(text.lines().filter(kept).map(str::to_string).collect())
}

fn v3(lines: &str) -> Vcard {
    card(&format!(
        "BEGIN:VCARD\r\nVERSION:3.0\r\n{}\r\nEND:VCARD\r\n",
        crlf(lines)
    ))
}

/// Clé du seul élément d'une collection.
fn key(card: &Vcard, collection: &str) -> String {
    let view = view(card);
    let elements = view.object()[collection].as_object().unwrap();
    assert_eq!(elements.len(), 1);
    elements.keys().next().unwrap().clone()
}

#[test]
fn only_the_aimed_line_changes() {
    let card = v4("UID:u\nFN;X-A=1:Léa\ntel;type=HOME;X-B=2:01\nEMAIL:lea@example.com\nX-C:d");
    let phone = key(&card, "phones");
    assert_eq!(
        patched(&card, json!({ (format!("phones/{phone}/number")): "02" })).unwrap(),
        [
            "UID:u",
            "FN;X-A=1:Léa",
            &format!("TEL;TYPE=home;X-B=2;PROP-ID={phone}:02"),
            "EMAIL:lea@example.com",
            "X-C:d"
        ]
    );
    let lines = patched(
        &card,
        json!({
            "name/full": "Zoé",
            "emails": null,
            "phones/new": { "number": "tel:+33", "features": { "mobile": true }, "label": "Mer" },
            "keywords": { "ami": true }
        }),
    );
    assert_eq!(
        lines.unwrap(),
        [
            "UID:u",
            "FN;X-A=1:Zoé",
            "tel;type=HOME;X-B=2:01",
            "X-C:d",
            "item1.TEL;TYPE=cell;PROP-ID=new;VALUE=uri:tel:+33",
            "item1.X-ABLABEL:Mer",
            "CATEGORIES:ami",
        ]
    );
}

#[test]
fn a_missing_uid_is_stable_then_written() {
    let card = v4("FN:x");
    let uid = view(&card).object()["uid"].as_str().unwrap().to_string();
    assert!(uid.starts_with("urn:uuid:") && uid.len() == 45, "{uid}");
    assert_eq!(uid, view(&card).object()["uid"]);
    let lines = patched(&card, json!({ "language": "fr" })).unwrap();
    assert_eq!(lines, ["FN:x", &format!("UID:{uid}"), "LANGUAGE:fr"]);
}

#[test]
fn keys_are_stable() {
    let two = v4("UID:u\nTEL:1\nTEL:1\nTEL:2\nBDAY:20000101");
    let view_ = view(&two);
    let phones = view_.object()["phones"].as_object().unwrap();
    assert_eq!(phones.len(), 3);
    let base = phones
        .keys()
        .find(|key| phones.contains_key(&format!("{key}-2")))
        .unwrap();
    // Le premier des deux numéros égaux part : le second garde sa clé.
    let lines = patched(&two, json!({ (format!("phones/{base}")): null })).unwrap();
    assert_eq!(lines[1], format!("TEL;PROP-ID={base}-2:1"));
    // Un anniversaire corrigé ailleurs garde la sienne.
    let corrected = v4("UID:u\nBDAY:20000102");
    assert_eq!(
        key(&corrected, "anniversaries"),
        key(&v4("BDAY:20000101"), "anniversaries")
    );
}

#[test]
fn several_names_on_a_line_become_several_lines() {
    let card = v4("UID:u\nNICKNAME;TYPE=work:Léo,Lou");
    let view = view(&card);
    let names = view.object()["nicknames"].as_object().unwrap();
    let (key, _) = names
        .iter()
        .find(|(_, nickname)| nickname["name"] == "Lou")
        .unwrap();
    assert_eq!(
        patched(&card, json!({ (format!("nicknames/{key}/name")): "Lulu" })).unwrap(),
        [
            "UID:u",
            "NICKNAME;TYPE=work:Léo",
            &format!("NICKNAME;TYPE=work;PROP-ID={key}:Lulu")
        ]
    );
}

#[test]
fn a_phone_card_stays_in_its_version() {
    let card = v3(
        "N:Doe;Jo;;;\nFN:Jo Doe\nUID:u\nitem1.TEL;type=CELL:06\nitem1.X-ABLabel:_$!<Mobile>!$_\n\
         ADR;TYPE=HOME:;;1 rue A;Lyon;;;\nLABEL;TYPE=HOME:1 rue A\\nLyon",
    );
    let view = view(&card);
    let phone = key(&card, "phones");
    let address = key(&card, "addresses");
    assert_eq!(view.object()["phones"][&phone]["label"], "Mobile");
    assert_eq!(
        view.object()["addresses"][&address]["full"],
        "1 rue A\nLyon"
    );
    assert_eq!(
        patched(
            &card,
            json!({
                (format!("phones/{phone}/label")): "Bateau",
                (format!("addresses/{address}/full")): "Chez Jo",
                "anniversaries": { "w": { "kind": "wedding", "date": { "month": 2, "day": 3 } } },
                "relatedTo": { "urn:uuid:7": { "relation": { "child": true } } }
            })
        )
        .unwrap(),
        [
            "N:Doe;Jo;;;",
            "FN:Jo Doe",
            "UID:u",
            &format!("item1.TEL;type=CELL;PROP-ID={phone}:06"),
            "item1.X-ABLABEL:Bateau",
            &format!("ADR;TYPE=home;PROP-ID={address}:;;1 rue A;Lyon;;;"),
            "LABEL;TYPE=home:Chez Jo",
            "X-ANNIVERSARY;PROP-ID=w;X-APPLE-OMIT-YEAR=1604:1604-02-03",
            "item2.X-ABDATE;PROP-ID=w;X-APPLE-OMIT-YEAR=1604:1604-02-03",
            "item2.X-ABLabel:_$!<Anniversary>!$_",
            "RELATED;TYPE=child:urn:uuid:7",
        ]
    );
}

#[test]
fn an_old_card_is_converted_first() {
    let card = card("BEGIN:VCARD\r\nVERSION:2.1\r\nN:Doe;Jo\r\nTEL;HOME:1\r\nEND:VCARD\r\n");
    let lines = patched(&card, json!({ "language": "fr" })).unwrap();
    assert!(
        lines.contains(&"TEL;TYPE=home:1".to_string())
            || lines.contains(&"TEL;TYPE=HOME:1".to_string()),
        "{lines:?}"
    );
    assert!(lines.contains(&"LANGUAGE:fr".to_string()));
}

#[test]
fn a_computed_name_follows_its_components() {
    let card = v4("UID:u\nN:Doe;Jo;;;\nFN;DERIVED=TRUE:Jo Doe");
    assert!(view(&card).object()["name"].get("full").is_none());
    assert_eq!(
        patched(&card, json!({ "name/components/1/value": "Lou" })).unwrap(),
        ["UID:u", "N:Doe;Lou;;;", "FN;DERIVED=TRUE:Lou Doe"]
    );
    // Écrit par une personne, il ne bouge pas.
    let written = v4("UID:u\nN:Doe;Jo;;;\nFN:Tonton Jo");
    assert_eq!(
        patched(&written, json!({ "name/components/1/value": "Lou" })).unwrap(),
        ["UID:u", "N:Doe;Lou;;;", "FN:Tonton Jo"]
    );
    assert_eq!(
        patched(&written, json!({ "name/full": null })).unwrap(),
        ["UID:u", "N:Doe;Jo;;;", "FN;DERIVED=TRUE:Jo Doe"]
    );
}

#[test]
fn groups_follow_what_they_link() {
    let card = v4("UID:u\nORG;PROP-ID=o:ACME\nTITLE;PROP-ID=t:Chef");
    let linked = [
        "UID:u",
        "item1.ORG;PROP-ID=o:ACME",
        "item1.TITLE;PROP-ID=t:Chef",
    ];
    assert_eq!(
        patched(&card, json!({ "titles/t/organizationId": "o" })).unwrap(),
        linked
    );
    let grouped = v4(&linked.join("\n"));
    assert_eq!(
        view(&grouped).object()["titles"]["t"]["organizationId"],
        "o"
    );
    assert_eq!(
        patched(&grouped, json!({ "titles/t/organizationId": null })).unwrap(),
        ["UID:u", "item1.ORG;PROP-ID=o:ACME", "TITLE;PROP-ID=t:Chef"]
    );
    // Retirer un membre d'un groupe ne bloque pas, même si le libellé passe à l'autre.
    let shared = v4("UID:u\ng.TEL;PROP-ID=a:1\ng.EMAIL;PROP-ID=b:x@y.fr\ng.X-ABLABEL:Mer");
    assert_eq!(
        patched(&shared, json!({ "phones": null })).unwrap(),
        ["UID:u", "g.EMAIL;PROP-ID=b:x@y.fr", "g.X-ABLABEL:Mer"]
    );
}

#[test]
fn a_place_stays_with_its_address() {
    let card = v4("UID:u\nADR;PROP-ID=a:;;A;Lyon;;;\nGEO:geo:1,2");
    assert_eq!(
        view(&card).object()["addresses"]["a"]["coordinates"],
        "geo:1,2"
    );
    let lines = patched(
        &card,
        json!({ "addresses/b": { "components": [{ "kind": "locality", "value": "Metz" }] } }),
    );
    assert_eq!(
        lines.unwrap(),
        [
            "UID:u",
            "item1.ADR;PROP-ID=a:;;A;Lyon;;;",
            "item1.GEO:geo:1,2",
            "ADR;PROP-ID=b:;;;Metz;;;"
        ]
    );
    let two = v4("UID:u\nADR;PROP-ID=a:;;A;Lyon;;;\nADR;PROP-ID=b:;;;Metz;;;\nGEO:geo:1,2");
    assert_eq!(
        patched(&two, json!({ "addresses/b": null })).unwrap()[..2],
        ["UID:u", "ADR;PROP-ID=a:;;A;Lyon;;;"]
    );
    assert_eq!(
        view(&v4("TZ;VALUE=utc-offset:-0500")).object()["addresses"]
            .as_object()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn what_a_line_cannot_say_goes_beside_it() {
    let card = v4("UID:u\nTEL;PROP-ID=p:1\nN:Doe;Jo;;;\nFN:Jo");
    let lines = patched(
        &card,
        json!({
            "example.com:x": { "a": [1, "b,c;\\ \n"] },
            "phones/p/example.com:y": "z",
            "phones/p/contexts": { "example.com:boat": true },
            "titles": { "t": { "name": "Chef" } },
            "localizations": { "de": {
                "titles/t/name": "Chefin", "titles/t/example.com:z": 1, "name/full": "Jo D."
            } },
            "links": { "l": { "kind": "example.com:k", "uri": "https://a.example/" } }
        }),
    );
    let lines = lines.unwrap();
    let beside: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("JSPROP"))
        .collect();
    assert_eq!(beside.len(), 6, "{lines:#?}");
    assert!(lines.contains(&"FN;LANGUAGE=de:Jo D.".to_string()));
    // Retirée, une telle propriété ne laisse rien.
    let again = v4(&lines.join("\n"));
    let lines = patched(&again, json!({ "example.com:x": null, "links": null })).unwrap();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.starts_with("JSPROP"))
            .count(),
        4
    );
}

#[test]
fn a_broken_extension_never_blocks() {
    let card = v4("UID:u\nFN:x\nJSPROP;JSPTR=\"a/b\":1\nJSPROP;JSPTR=\"c\":2");
    assert!(view(&card).object().get("c").is_none());
    let kinds: Vec<DiagnosticKind> = diagnostics(&card).iter().map(|d| d.kind).collect();
    assert_eq!(kinds, [DiagnosticKind::InvalidExtensions]);
    let lines = patched(&card, json!({ "name/full": "y" })).unwrap();
    assert_eq!(lines.len(), 4);
    // Une propriété neuve demande un ensemble juste.
    let lines = patched(&card, json!({ "d": 3 })).unwrap();
    assert_eq!(lines, ["UID:u", "FN:x", "JSPROP;JSPTR=d:3"]);
}

#[test]
fn text_only_lines_are_said_and_edited() {
    let card = v4("UID:u\nGENDER:F\nX-A;X-P=1:a\\,b\nBDAY:--04\nX_B:c");
    let view_ = view(&card);
    assert_eq!(
        view_.object()["vCardProps"],
        json!([
            ["gender", {}, "text", "F"],
            ["x-a", { "x-p": "1" }, "unknown", "a\\,b"],
            ["bday", {}, "date-and-or-time", "--04"]
        ])
    );
    assert!(!view_.public_object().contains_key("vCardProps"));
    let kinds: Vec<DiagnosticKind> = diagnostics(&card).iter().map(|d| d.kind).collect();
    assert_eq!(kinds, [DiagnosticKind::UnconvertedProperty]);
    let lines = patched(
        &card,
        json!({ "vCardProps": [["x-z", {}, "unknown", "1"]] }),
    )
    .unwrap();
    assert_eq!(lines, ["UID:u", "X_B:c", "X-Z:1"]);
    // Une ligne qui a un équivalent ne se dit pas ainsi.
    let twice = patched(&card, json!({ "vCardProps": [["tel", {}, "text", "1"]] }));
    assert!(
        matches!(twice, Err(ConvertError::Unwritable(_))),
        "{twice:?}"
    );
}

#[test]
fn a_nested_card_survives_an_edit() {
    let card = v3(
        "N:x;;;;\nFN:x\nUID:u\nAGENT:\nBEGIN:VCARD\nVERSION:3.0\nN:y;;;;\nFN:Adjoint\nEND:VCARD",
    );
    let lines = patched(&card, json!({ "language": "fr" }))
        .unwrap()
        .join("\n");
    assert!(lines.contains("Adjoint"), "{lines}");
}

/// Deux lignes liées dont une seule a un paramètre propre restent deux éléments, dans tout ordre.
#[test]
fn a_parameter_of_its_own_prevents_a_translation() {
    let (first, second) = (
        "EXPERTISE;PROP-ID=a;ALTID=1;LANGUAGE=de:x",
        "EXPERTISE;PROP-ID=b;ALTID=1;LANGUAGE=fr;X-P=1:y",
    );
    for lines in [format!("{first}\n{second}"), format!("{second}\n{first}")] {
        let card = v4(&format!("FN:x\nUID:u\n{lines}"));
        let view = view(&card);
        assert_eq!(view.object()["personalInfo"].as_object().unwrap().len(), 2);
        assert!(!view.object().contains_key("localizations"));
        check(&card);
    }
    // De même avec un groupe, que la ligne sans groupe précède.
    check(&v4(
        "FN:x\nUID:u\na_b.TEL;ALTID=1;LANGUAGE=fr:1\nitem1.TEL;ALTID=1;LANGUAGE=de:2",
    ));
}

/// Un nom affiché vide, puis rempli, ne fait pas une traduction d'un autre qui en était séparé.
#[test]
fn an_empty_display_name_can_be_filled() {
    check(&v4(
        "FN:\nUID:u\nFN;ALTID=1;PHONETIC=script;SCRIPT=Latn;LANGUAGE=fr:y",
    ));
}

/// Une ligne encodée qui reçoit une clé est réécrite : repliée, elle perdrait des codes.
#[test]
fn an_encoded_line_that_gets_a_key_keeps_its_text() {
    let text = "=C3=A9".repeat(12);
    let card = card(&format!(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:u\r\nN:x\r\nFN:x\r\n\
         item1.TITLE;ENCODING=QUOTED-PRINTABLE:{text}\r\n\
         item1.ORG:Doe\r\nitem1.ORG:\r\nEND:VCARD\r\n"
    ));
    let view = view(&card);
    let mut wanted = view.object().clone();
    wanted.remove("organizations");
    let again = self::view(&edited(&view, &wanted).unwrap());
    let titles = again.object()["titles"].as_object().unwrap();
    let title = titles.values().next().unwrap();
    assert_eq!(title["name"], "é".repeat(12));
}

/// Un lien retiré emporte la ligne qui le redisait avec d'autres paramètres.
#[test]
fn a_removed_link_takes_its_other_lines() {
    let card = v4("FN:x\nUID:u\nRELATED:urn:a\nRELATED;X-P=1:urn:a\nRELATED:urn:b");
    let view = view(&card);
    let mut wanted = view.object().clone();
    wanted["relatedTo"].as_object_mut().unwrap().remove("urn:a");
    let edits = view.edits(&wanted).unwrap();
    let again = view.card().apply(edits, &Limits::default()).unwrap();
    let text = again.value.source().as_str();
    assert!(!text.contains("urn:a") && text.contains("urn:b"), "{text}");
}

/// Des espaces autour d'un `UID` n'en font pas partie.
#[test]
fn spaces_around_a_uid_do_not_block_an_edit() {
    let spaced = v4("FN:x\nUID: A: ");
    assert_eq!(view(&spaced).object()["uid"], "A:");
    check(&spaced);
}

/// Une traduction que la modification prive de son objet part avec lui ; écrite par le client, elle
/// est refusée.
#[test]
fn an_orphan_translation_leaves_with_what_it_translates() {
    let card = v4("FN:x\nUID:u\nN;ALTID=1;LANGUAGE=fr:Dupont;Zoé;;;\n\
         N;ALTID=1;LANGUAGE=ja;PHONETIC=script;SCRIPT=Kana:du;zo;;;\n\
         TITLE;PROP-ID=t;ALTID=2;LANGUAGE=fr:Chef\nTITLE;ALTID=2;LANGUAGE=en:Boss");
    let view = view(&card);
    let read = view.object();
    assert_eq!(
        read["localizations"]["en"],
        json!({ "titles/t/name": "Boss" })
    );
    let spoken = read["localizations"]["ja"].as_object().unwrap();
    assert!(
        spoken.contains_key("name/components/0/phonetic"),
        "{spoken:?}"
    );
    let after = |change: &dyn Fn(&mut Object)| {
        let mut wanted = read.clone();
        change(&mut wanted);
        let edits = view.edits(&wanted)?;
        let again = view.card().apply(edits, &Limits::default()).unwrap().value;
        Ok::<_, ConvertError>(self::view(&again).object().clone())
    };

    let untitled = after(&|card| drop(card.remove("titles"))).unwrap();
    assert!(untitled["localizations"].get("en").is_none());
    assert_eq!(untitled["localizations"]["ja"], read["localizations"]["ja"]);

    let renamed =
        after(&|card| drop(card.insert("name".into(), json!({ "full": "Léa" })))).unwrap();
    assert!(renamed["localizations"].get("ja").is_none(), "{renamed:?}");
    assert_eq!(renamed["localizations"]["en"], read["localizations"]["en"]);

    // Un autre nom de famille : sa prononciation part, celle du prénom reste.
    let married = after(&|card| card["name"]["components"][0]["value"] = json!("Martin")).unwrap();
    let spoken = married["localizations"]["ja"].as_object().unwrap();
    assert!(
        !spoken.contains_key("name/components/0/phonetic"),
        "{spoken:?}"
    );
    assert_eq!(spoken["name/components/1/phonetic"], "zo");

    for path in ["titles/absent/name", "titles/t/x/y"] {
        let refused = after(&|card| card["localizations"]["en"][path] = json!("x"));
        assert!(
            matches!(refused, Err(ConvertError::Invalid(_))),
            "{path} {refused:?}"
        );
    }
    let refused = after(&|card| {
        card.remove("titles");
        card["localizations"]["en"]["titles/t/name"] = json!("Head");
    });
    assert!(
        matches!(refused, Err(ConvertError::Invalid(_))),
        "{refused:?}"
    );
}

/// Un mot clé blanc ne se dirait pas une fois retiré.
#[test]
fn a_blank_keyword_is_not_one() {
    let blank = v4("FN:x\nUID:u\nCATEGORIES: ");
    assert!(!view(&blank).object().contains_key("keywords"));
    check(&blank);
}

/// Trouvé par le fuzz : sans son caractère de contrôle, `ENCODING` ferait avaler la ligne suivante.
#[test]
fn a_control_character_in_a_parameter_does_not_block_an_edit() {
    let card = v3("N:x;;;;\nFN:x\nUID:u\nE;ENC\0ODING=QUOTED-PRINTABLE:=");
    let view = view(&card);
    let mut wanted = view.object().clone();
    wanted.insert("name".into(), json!({ "full": "Zoé Neuve" }));
    let card = edited(&view, &wanted).unwrap();
    assert!(card.source().as_str().contains("\r\nFN:Zoé Neuve\r\n"));
}

struct Store;

impl Blobs for Store {
    fn id(&self, content: &[u8], _media_type: Option<&str>) -> Option<String> {
        Some(format!("B{}", content.len()))
    }

    fn content(&self, id: &str) -> Option<Blob> {
        (id == "B3").then(|| Blob {
            content: b"foo".to_vec(),
            media_type: Some("image/png".into()),
        })
    }
}

#[test]
fn photos_are_named_by_the_store() {
    let options = ReadOptions {
        blobs: &Store,
        ..ReadOptions::default()
    };
    let card = v4("UID:u\nFN:x\nPHOTO;PROP-ID=p:data:image/gif;base64,Zm9vYmE=");
    let view = CardView::read(&card, &options).unwrap().value;
    let photo =
        json!({ "@type": "Media", "kind": "photo", "blobId": "B5", "mediaType": "image/gif" });
    assert_eq!(view.object()["media"]["p"], photo);
    let mut wanted = view.object().clone();
    wanted["media"]["p"] = json!({ "kind": "photo", "blobId": "B3", "mediaType": "image/png" });
    let edits = view.edits(&wanted).unwrap();
    let text = card.apply(edits, &Limits::default()).unwrap().value;
    assert!(text
        .source()
        .as_str()
        .contains("PHOTO;PROP-ID=p:data:image/png;base64,Zm9v\r\n"));
    // Une photo inchangée n'est jamais redemandée au magasin.
    let mut renamed = view.object().clone();
    renamed["name"]["full"] = json!("y");
    assert!(view.edits(&renamed).is_ok());
    wanted["media"]["p"]["blobId"] = json!("inconnu");
    assert!(matches!(
        view.edits(&wanted),
        Err(ConvertError::UnknownBlob(_))
    ));
}

#[test]
fn invalid_objects_are_refused_by_name() {
    let card = v4("UID:u\nFN:x\nTEL;PROP-ID=p:1");
    let refused = |patch: Value| match patched(&card, patch.clone()) {
        Err(ConvertError::Invalid(rejected)) => rejected.property().to_string(),
        other => panic!("{patch} : {other:?}"),
    };
    for (patch, name) in [
        (json!({ "uid": null }), "uid"),
        (json!({ "uid": "" }), "uid"),
        (json!({ "version": "2.0" }), "version"),
        (json!({ "@type": "Event" }), "@type"),
        (json!({ "phones/p/number": 1 }), "phones"),
        (json!({ "phones/p/number": null }), "phones"),
        (json!({ "phones/p/pref": 101 }), "phones"),
        (json!({ "phones/p/contexts": { "work": false } }), "phones"),
        (json!({ "phones/p/@type": "Email" }), "phones"),
        (json!({ "phones/a b": { "number": "1" } }), "phones"),
        (json!({ "updated": "2020-01-01T00:00:00+01:00" }), "updated"),
        (json!({ "updated": "2020-02-30T00:00:00Z" }), "updated"),
        (json!({ "keywords": { "a": 1 } }), "keywords"),
        (json!({ "name/components": [{ "kind": "given" }] }), "name"),
        (
            json!({ "name": { "components": [{ "kind": "separator", "value": " " }] } }),
            "name",
        ),
        (
            json!({ "name": { "defaultSeparator": " ", "components": [] } }),
            "name",
        ),
        (
            json!({ "localizations": { "fr": { "name/a/b": 1 } } }),
            "localizations",
        ),
        (json!({ "localizations": { "f r": {} } }), "localizations"),
        (
            json!({ "localizations": { "fr": { "phones/p/number": 2 } } }),
            "localizations",
        ),
        (json!({ "links": { "l": { "uri": 1 } } }), "links"),
        (json!({ "a": {}, "phones/q/r": 1 }), "phones"),
    ] {
        assert_eq!(refused(patch.clone()), name, "{patch}");
    }
}

#[test]
fn impossible_values_are_refused_by_name() {
    let card = v4("UID:u\nFN:x\nORG;PROP-ID=o:A;B");
    for (patch, name) in [
        (
            json!({ "name": { "components": [
            { "kind": "given", "value": "a", "x": 1 }] } }),
            "name",
        ),
        (
            json!({ "name": { "components": [{ "kind": "clan", "value": "a" }] } }),
            "name",
        ),
        (json!({ "organizations/o/units/0/x": 1 }), "organizations"),
        (json!({ "language": "a\u{1}" }), "language"),
        (
            json!({ "organizations/o/vCardParams": { "a b": "1" } }),
            "organizations",
        ),
    ] {
        match patched(&card, patch.clone()) {
            Err(error @ ConvertError::Unwritable(_)) => assert_eq!(property(&error), name),
            other => panic!("{patch} : {other:?}"),
        }
    }
    let card3 = v3("N:x;;;;\nFN:x\nUID:u\nTEL;PROP-ID=p:1");
    let error = patched(&card3, json!({ "phones/p/vCardParams": { "x-a": "\"" } })).unwrap_err();
    assert_eq!(property(&error), "phones");
    // Ni l'erreur ni la vue n'écrivent ce que le client a mis.
    assert!(!format!("{error:?} {error}").contains("phones"));
}

#[test]
fn every_bound_is_an_error() {
    let card = v4("UID:u\nFN:x");
    let view = view(&card);
    let too_large = |name: &str, value: Value| {
        let mut wanted = view.object().clone();
        wanted.insert(name.into(), value);
        match view.edits(&wanted) {
            Err(ConvertError::TooLarge { limit }) => limit,
            other => panic!("{other:?}"),
        }
    };
    let mut deep = json!(1);
    for _ in 0..200 {
        deep = json!([deep]);
    }
    assert_eq!(too_large("a", deep), JsonLimit::Depth);
    assert_eq!(too_large("a", json!(vec![0; 200_001])), JsonLimit::Nodes);
    assert_eq!(too_large("a", json!("x".repeat(2 << 20))), JsonLimit::Bytes);
    let limits = JsonLimits {
        max_rendered_bytes: 10,
        ..JsonLimits::default()
    };
    let options = ReadOptions {
        limits: &limits,
        ..ReadOptions::default()
    };
    let read = CardView::read(&card, &options);
    assert!(matches!(
        read,
        Err(ConvertError::TooLarge {
            limit: JsonLimit::Bytes
        })
    ));
    // Un long texte ne se multiplie pas par ses paramètres.
    let names = vec!["a"; 1_500].join(",");
    let heavy = v4(&format!("NICKNAME;X-A={}:{names}", "p".repeat(8_000)));
    let read = CardView::read(&heavy, &ReadOptions::default());
    assert!(matches!(
        read,
        Err(ConvertError::TooLarge {
            limit: JsonLimit::Bytes
        })
    ));
}

/// Une ligne qui répète une propriété retirée ne prend pas sa place.
#[test]
fn a_removed_property_is_not_replaced_by_its_repetition() {
    for (name, lines) in [
        ("kind", "KIND:org\nKIND:group"),
        ("kind", "KIND:location\nX-ABSHOWAS:COMPANY"),
        ("kind", "KIND:location\nX-ADDRESSBOOKSERVER-KIND:group"),
        ("prodId", "PRODID:a\nPRODID:b"),
        ("language", "LANGUAGE:fr\nLANGUAGE:de"),
        ("speakToAs", "GRAMGENDER:feminine\nGRAMGENDER:neuter"),
        ("anniversaries", "BDAY:20010203\nBDAY:20010204"),
        (
            "anniversaries",
            "ANNIVERSARY:20010203\nX-ANNIVERSARY:20010204",
        ),
        (
            "anniversaries",
            "X-ANNIVERSARY:20010203\nX-ANNIVERSARY:20010204",
        ),
        (
            "anniversaries",
            "ANNIVERSARY:20010203\nitem1.X-ABDATE:2001-02-04\nitem1.X-ABLabel:_$!<Anniversary>!$_",
        ),
    ] {
        for version in ["2.1", "3.0", "4.0"] {
            let lines = crlf(lines);
            let text =
                format!("BEGIN:VCARD\r\nVERSION:{version}\r\nFN:x\r\n{lines}\r\nEND:VCARD\r\n");
            let view = view(&card(&text));
            let mut wanted = view.object().clone();
            assert!(
                wanted.remove(name).is_some(),
                "{text}\n{:#?}",
                view.object()
            );
            let edits = view
                .edits(&wanted)
                .unwrap_or_else(|e| panic!("{text}\n{e:?}"));
            let again = view.card().apply(edits, &Limits::default()).unwrap().value;
            assert!(!self::view(&again).object().contains_key(name), "{text}");
        }
    }
}

/// Ni une carte lue, ni un refus, n'écrivent de contenu dans un journal.
#[test]
fn nothing_personal_is_printed() {
    let card = v4("FN:Camille Secret\nEMAIL:secret@example.org\nNOTE:secret");
    let view = view(&card);
    let mut wanted = view.object().clone();
    wanted.insert("emails".into(), json!({ "secret": { "address": 3 } }));
    let error = view.edits(&wanted).unwrap_err();
    for text in [format!("{view:?}"), format!("{error:?}"), error.to_string()] {
        assert!(!text.to_lowercase().contains("secret"), "{text}");
    }
}

/// Une traduction que Lyxal ne saurait pas écrire se retire quand même.
#[test]
fn an_unwritable_translation_can_be_removed() {
    let card = v4("KEY;ALTID=1:http://a\nKEY;ALTID=1;LANGUAGE=fr:\\");
    let view = view(&card);
    let mut wanted = view.object().clone();
    assert!(wanted.remove("localizations").is_some());
    let text = edited(&view, &wanted)
        .unwrap()
        .source()
        .as_str()
        .to_string();
    assert!(!text.contains("LANGUAGE=fr"), "{text}");
}

/// Une ligne `FN` à deux langues ne cache pas la langue des autres.
#[test]
fn a_name_line_with_two_languages_is_created_again() {
    check(&v4(
        "FN;LANGUAGE=\"a b\";ALTID=1;PHONETIC=script;SCRIPT=Latn;LANGUAGE=fr:a\n\
         FN;ALTID=1;PHONETIC=script;SCRIPT=Latn;LANGUAGE=fr:a\n\
         FN;ALTID=1;LANGUAGE=fr:a",
    ));
}

/// Un nom remplacé par un autre plus court emporte les prononciations des composants disparus.
#[test]
fn a_shorter_name_takes_its_pronunciations_away() {
    check(&v4(
        "N;ALTID=1:Doe;Jo;;;\nN;ALTID=1;PHONETIC=script;SCRIPT=Latn;LANGUAGE=fr:dou;;;;",
    ));
}

/// Un nom vide n'a pas de traduction : la ligne de l'autre langue est gardée telle quelle.
#[test]
fn an_empty_name_has_no_translation() {
    let card = v4("N;ALTID=1;LANGUAGE=fr:Doe;Jo;;;\nN;ALTID=1:;;;;\nTEL:1");
    let object = view(&card).object().clone();
    assert!(!object.contains_key("localizations"), "{object:#?}");
    assert_eq!(object["vCardProps"][0][0], "n");
    check(&card);
}

/// Une clé tirée des données peut porter le nom d'une propriété.
const TECHNICAL: [&str; 6] = [
    "@type",
    "vCardProps",
    "vCardParams",
    "vCardName",
    "uid",
    "version",
];

#[test]
fn a_keyword_named_like_a_property_is_a_keyword() {
    let card = v4("CATEGORIES:@type,vCardProps,vCardParams,vCardName,uid,version,a");
    let view = view(&card);
    assert_eq!(view.public_object()["keywords"], view.object()["keywords"]);
    for name in TECHNICAL {
        let mut wanted = view.object().clone();
        wanted["keywords"]
            .as_object_mut()
            .unwrap()
            .remove(name)
            .unwrap();
        let text = edited(&view, &wanted)
            .unwrap()
            .source()
            .as_str()
            .to_string();
        let mut lines = text.lines();
        let line = lines.find(|line| line.starts_with("CATEGORIES")).unwrap();
        assert!(!line.contains(name) && line.ends_with(",a"), "{line}");
        // L'ajout, dans une carte sans mot-clé.
        let empty = v4("FN:x");
        let mut wanted = self::view(&empty).object().clone();
        wanted.insert("keywords".into(), json!({ name: true }));
        let text = edited(&self::view(&empty), &wanted)
            .unwrap()
            .source()
            .as_str()
            .to_string();
        assert!(
            text.contains(&format!("CATEGORIES:{name}")),
            "{name} : {text}"
        );
    }
}

#[test]
fn an_element_named_like_a_property_is_an_element() {
    for name in ["vCardProps", "vCardParams", "vCardName", "uid", "version"] {
        let card = v4(&format!("EMAIL;PROP-ID={name};X-A=1:a@b.fr"));
        let view = view(&card);
        assert_eq!(
            view.public_object()["emails"],
            json!({ name: { "@type": "EmailAddress", "address": "a@b.fr" } })
        );
        let mut wanted = view.object().clone();
        wanted["emails"][name]["address"] = json!("c@d.fr");
        let text = edited(&view, &wanted)
            .unwrap()
            .source()
            .as_str()
            .to_string();
        assert!(text.contains("X-A=1") && text.contains(":c@d.fr"), "{text}");
        // Une propriété que seul `JSPROP` sait dire se range sous cet élément.
        let mut wanted = view.object().clone();
        wanted["emails"][name]["example.com:x"] = json!({ "@type": "T", "vCardParams": {} });
        let text = edited(&view, &wanted)
            .unwrap()
            .source()
            .as_str()
            .to_string();
        assert!(
            text.contains(&format!("JSPTR=\"emails/{name}/example.com:x\"")),
            "{text}"
        );
        let mut wanted = view.object().clone();
        wanted.remove("emails");
        let text = edited(&view, &wanted)
            .unwrap()
            .source()
            .as_str()
            .to_string();
        assert!(!text.contains("EMAIL"), "{text}");
    }
}

/// Dans une propriété inconnue, `@type` est une donnée : la changer change la carte.
#[test]
fn an_unknown_value_is_compared_whole() {
    let card = v4("JSPROP;JSPTR=\"example.com:x\":{\"@type\":\"A\"\\,\"vCardParams\":{}}");
    let view = view(&card);
    assert_eq!(
        view.public_object()["example.com:x"],
        view.object()["example.com:x"]
    );
    let mut wanted = view.object().clone();
    wanted["example.com:x"]["@type"] = json!("B");
    let text = edited(&view, &wanted)
        .unwrap()
        .source()
        .as_str()
        .to_string();
    assert!(text.contains("\"B\""), "{text}");
}

/// Un chemin de traduction traverse la clé d'un élément.
#[test]
fn a_translation_of_an_element_named_like_a_property_stays() {
    let card = v4("TITLE;ALTID=1;PROP-ID=vCardProps:a\nTITLE;ALTID=1;LANGUAGE=fr:b");
    let view = view(&card);
    assert_eq!(
        view.public_object()["localizations"],
        json!({ "fr": { "titles/vCardProps/name": "b" } })
    );
    let mut wanted = view.object().clone();
    wanted["localizations"]["fr"]["titles/vCardProps/name"] = json!("c");
    let text = edited(&view, &wanted)
        .unwrap()
        .source()
        .as_str()
        .to_string();
    assert!(text.contains(";LANGUAGE=fr;ALTID=1:c"), "{text}");
}

/// Une propriété sans ligne garde son nom, `/` et `~` compris : carte neuve ou modifiée.
#[test]
fn a_property_keeps_an_escaped_name() {
    let card = v4("UID:u\nFN:x");
    let mut wanted = view(&card).object().clone();
    wanted.insert("example.com:a/b~1".into(), json!({ "c/d~": 1 }));
    let edited = card.apply(view(&card).edits(&wanted).unwrap(), &Limits::default());
    assert_eq!(view(&edited.unwrap().value).object(), &wanted);
    let new = super::card(&created(&wanted).unwrap());
    assert_eq!(view(&new).object(), &wanted);
}

/// Un chemin de traduction échappe `/` et `~` : la propriété qu'il nomme est bien trouvée.
#[test]
fn a_translation_reaches_an_escaped_name() {
    let card = v4("UID:u\nFN:x\nJSPROP;JSPTR=\"example.com:a~1b~0\":{\"c\":1}");
    let view = view(&card);
    let mut wanted = view.object().clone();
    assert_eq!(wanted["example.com:a/b~"], json!({ "c": 1 }));
    wanted.insert(
        "localizations".into(),
        json!({ "fr": { "example.com:a~1b~0/c": 2 } }),
    );
    let edited = card.apply(view.edits(&wanted).unwrap(), &Limits::default());
    let edited = edited.unwrap().value;
    assert_eq!(super::view(&edited).object(), &wanted);
}
