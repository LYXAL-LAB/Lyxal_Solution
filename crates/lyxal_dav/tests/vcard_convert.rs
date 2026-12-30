// SPDX-License-Identifier: AGPL-3.0-only

//! Conversion d'une carte d'une version à l'autre (sous-lot 14c). Équivalences d'Apple comparées
//! aux essais de sabre/vobject (`VCardConverterTest.php`), sans copie ; les écarts sont notés.

use lyxal_dav::{
    vcard::{parse_vcards, Vcard, VcardVersion},
    Limits,
};
use std::borrow::Cow;

fn card(text: &str) -> Vcard {
    let mut parsed = parse_vcards(text.as_bytes(), &Limits::default()).unwrap();
    assert_eq!(parsed.value.len(), 1);
    parsed.value.remove(0)
}

/// Lignes d'une carte convertie, sans `BEGIN`, `VERSION`, `FN:x`, `N:;;;;` ni `END`.
fn converted(from: &str, to: VcardVersion, lines: &str) -> Vec<String> {
    let text = format!(
        "BEGIN:VCARD\r\nVERSION:{from}\r\nFN:x\r\nN:;;;;\r\n{}\r\nEND:VCARD\r\n",
        lines.replace('\n', "\r\n")
    );
    let card = card(&text);
    let rendered = card.render(to);
    let version = if to == VcardVersion::V3 { "3.0" } else { "4.0" };
    let body = rendered
        .strip_prefix(&format!(
            "BEGIN:VCARD\r\nVERSION:{version}\r\nFN:x\r\nN:;;;;\r\n"
        ))
        .and_then(|text| text.strip_suffix("END:VCARD\r\n"))
        .unwrap_or_else(|| panic!("{rendered}"));
    body.replace("\r\n ", "")
        .lines()
        .map(str::to_string)
        .collect()
}

/// Deux écritures équivalentes, chacune convertie en l'autre.
fn equivalent(three: &str, four: &str) {
    let lines = |text: &str| -> Vec<String> { text.lines().map(str::to_string).collect() };
    assert_eq!(
        converted("3.0", VcardVersion::V4, three),
        lines(four),
        "3 → 4"
    );
    assert_eq!(
        converted("4.0", VcardVersion::V3, four),
        lines(three),
        "4 → 3"
    );
}

fn to4(three: &str, four: &str) {
    assert_eq!(converted("3.0", VcardVersion::V4, three).join("\n"), four);
}

fn to3(four: &str, three: &str) {
    assert_eq!(converted("4.0", VcardVersion::V3, four).join("\n"), three);
}

fn old(two: &str, three: &str) {
    assert_eq!(converted("2.1", VcardVersion::V3, two).join("\n"), three);
}

#[test]
fn the_version_of_the_card_gives_the_received_text() {
    for (version, to) in [("3.0", VcardVersion::V3), ("4.0", VcardVersion::V4)] {
        let text = format!("BEGIN:VCARD\nVERSION:{version}\n\nFN: x\nX;;=:\nsans rien\nEND:VCARD");
        let card = card(&text);
        assert!(matches!(card.render(to), Cow::Borrowed(same) if same == text));
    }
}

#[test]
fn preferences_become_a_type_and_back() {
    equivalent(
        "TEL;TYPE=HOME;TYPE=PREF:0600000001",
        "TEL;TYPE=HOME;PREF=1:0600000001",
    );
    to4("TEL;TYPE=HOME,pref:1", "TEL;TYPE=HOME;PREF=1:1");
    to4("TEL;TYPE=PREF;PREF=3:1", "TEL;PREF=3:1");
}

#[test]
fn values_that_change_type() {
    equivalent("UID:urn:uuid:1", "UID:urn:uuid:1");
    equivalent("UID:abc", "UID;VALUE=text:abc");
    equivalent("TZ:-05:00", "TZ;VALUE=utc-offset:-0500");
    equivalent("TZ;VALUE=text:Europe/Paris", "TZ:Europe/Paris");
    equivalent("GEO:46.77;-71.28", "GEO:geo:46.77,-71.28");
    equivalent("TEL:+33600000001", "TEL:+33600000001");
    equivalent(
        "URL:https://example.org/a;b,c",
        "URL:https://example.org/a;b,c",
    );
    to4("TZ:Europe/Paris", "TZ:Europe/Paris");
    to4("GEO:ici", "GEO;VALUE=float:ici");
    to3("TEL;VALUE=uri:tel:+33-6-00", "TEL:+33-6-00");
    to3(
        "TEL;VALUE=uri:tel:+331;ext=2",
        "TEL;VALUE=uri:tel:+331;ext=2",
    );
    to3("GEO:geo:1,2;u=10", "GEO;VALUE=uri:geo:1,2;u=10");
    to3("X-A;VALUE=x-inconnu:a\\b", "X-A;VALUE=x-inconnu:a\\b");
}

#[test]
fn dates() {
    equivalent("BDAY:1985-04-12", "BDAY:19850412");
    equivalent(
        "BDAY;VALUE=date-time:1953-10-15T23:10:00Z",
        "BDAY:19531015T231000Z",
    );
    equivalent("BDAY;VALUE=text:vers 1800", "BDAY;VALUE=text:vers 1800");
    equivalent("REV:1995-10-31T22:27:10Z", "REV:19951031T222710Z");
    equivalent("BDAY;X-APPLE-OMIT-YEAR=1604:1604-04-12", "BDAY:--0412");
    // Une autre année que celle à ignorer est une vraie année.
    to4("BDAY;X-APPLE-OMIT-YEAR=1604:1985-04-12", "BDAY:19850412");
    to4("BDAY;VALUE=date:1985-04-12", "BDAY:19850412");
    to4("BDAY:--04-12", "BDAY:--0412");
    // Dates incomplètes, que la 3.0 n'a pas : telles quelles.
    to3("BDAY:1985", "BDAY:1985");
    to3("BDAY:T102200", "BDAY:T102200");
    to4("BDAY:illisible", "BDAY:illisible");
}

#[test]
fn photos_logos_sounds_and_keys() {
    equivalent(
        "PHOTO;ENCODING=b;TYPE=JPEG:AAAA",
        "PHOTO:data:image/jpeg;base64,AAAA",
    );
    equivalent(
        "LOGO;TYPE=HOME;ENCODING=b;TYPE=PNG:AAAA",
        "LOGO;TYPE=HOME:data:image/png;base64,AAAA",
    );
    equivalent(
        "SOUND;ENCODING=b;TYPE=BASIC:AAAA",
        "SOUND:data:audio/basic;base64,AAAA",
    );
    equivalent(
        "KEY;ENCODING=b;TYPE=PGP:AAAA",
        "KEY:data:application/pgp-keys;base64,AAAA",
    );
    equivalent(
        "PHOTO;ENCODING=b:AAAA",
        "PHOTO:data:application/octet-stream;base64,AAAA",
    );
    equivalent(
        "PHOTO;ENCODING=b;TYPE=image/x-truc:AAAA",
        "PHOTO:data:image/x-truc;base64,AAAA",
    );
    equivalent(
        "PHOTO;TYPE=GIF;VALUE=uri:https://example.org/a",
        "PHOTO;MEDIATYPE=image/gif:https://example.org/a",
    );
    // Hors d'un fichier, `MEDIATYPE` reste.
    equivalent(
        "URL;MEDIATYPE=text/html:https://example.org/",
        "URL;MEDIATYPE=text/html:https://example.org/",
    );
    // Une photo en `data:` dans une 3.0, et du base64 dans une 4.0.
    to4(
        "PHOTO:data:image/png;base64,AAAA",
        "PHOTO:data:image/png;base64,AAAA",
    );
    to3(
        "PHOTO;ENCODING=b;TYPE=PNG:AAAA",
        "PHOTO;ENCODING=b;TYPE=PNG:AAAA",
    );
    to3(
        "PHOTO:data:image/svg+xml,%3Csvg/%3E",
        "PHOTO;VALUE=uri:data:image/svg+xml,%3Csvg/%3E",
    );
}

#[test]
fn kinds_and_members() {
    equivalent("X-ADDRESSBOOKSERVER-KIND:group", "KIND:group");
    equivalent("X-ADDRESSBOOKSERVER-KIND:individual", "KIND:individual");
    equivalent("X-ABShowAs:COMPANY", "KIND:org");
    equivalent("X-ADDRESSBOOKSERVER-MEMBER:urn:uuid:1", "MEMBER:urn:uuid:1");
    // Les deux formes à la fois : rien n'est remplacé.
    to4(
        "KIND:org\nX-ABShowAs:COMPANY",
        "KIND:org\nX-ABSHOWAS:COMPANY",
    );
}

#[test]
fn anniversaries() {
    let three =
        "X-ANNIVERSARY:2009-08-08\nitem1.X-ABDATE:2009-08-08\nitem1.X-ABLabel:_$!<Anniversary>!$_";
    equivalent(three, "ANNIVERSARY:20090808");
    to3(
        "ANNIVERSARY:--0808\nitem1.TEL:1",
        "X-ANNIVERSARY;X-APPLE-OMIT-YEAR=1604:1604-08-08\n\
         item2.X-ABDATE;X-APPLE-OMIT-YEAR=1604:1604-08-08\n\
         item2.X-ABLabel:_$!<Anniversary>!$_\nitem1.TEL:1",
    );
    to4(
        "item1.X-ABDATE;type=pref:2011-06-18\nitem1.X-ABLabel:_$!<Anniversary>!$_",
        "ANNIVERSARY;PREF=1:20110618",
    );
    // Une seconde date, un autre libellé, une date illisible : gardés.
    to4(
        "X-ANNIVERSARY:2009-08-08\nitem1.X-ABDATE:2010-01-01\nitem1.X-ABLabel:_$!<Anniversary>!$_",
        "ANNIVERSARY:20090808\nitem1.X-ABDATE:20100101\nitem1.X-ABLABEL:_$!<Anniversary>!$_",
    );
    to4(
        "item1.X-ABDATE:2010-01-01\nitem1.X-ABLabel:Embauche",
        "item1.X-ABDATE:20100101\nitem1.X-ABLABEL:Embauche",
    );
    to4("X-ANNIVERSARY:un jour", "X-ANNIVERSARY:un jour");
    to3(
        "ANNIVERSARY;VALUE=text:un jour",
        "ANNIVERSARY;VALUE=text:un jour",
    );
}

#[test]
fn relations() {
    equivalent(
        "item1.X-ABRELATEDNAMES:Alix\nitem1.X-ABLabel:_$!<Spouse>!$_\n\
         item2.X-ABRELATEDNAMES;TYPE=PREF:Lou\nitem2.X-ABLabel:_$!<Friend>!$_",
        "RELATED;TYPE=spouse;VALUE=text:Alix\nRELATED;TYPE=friend;PREF=1;VALUE=text:Lou",
    );
    to4(
        "item1.X-ABRELATEDNAMES:Alix\nitem1.X-ABLabel:_$!<Assistant>!$_",
        "item1.X-ABRELATEDNAMES:Alix\nitem1.X-ABLABEL:_$!<Assistant>!$_",
    );
    // Un groupe qui porte autre chose garde son libellé.
    to4(
        "item1.X-ABRELATEDNAMES:Alix\nitem1.X-ABLabel:_$!<Friend>!$_\nitem1.NOTE:a",
        "item1.X-ABRELATEDNAMES:Alix\nitem1.X-ABLABEL:_$!<Friend>!$_\nitem1.NOTE:a",
    );
    let uri = "RELATED;TYPE=friend:urn:uuid:1";
    to3(uri, uri);
}

#[test]
fn genders() {
    equivalent("X-GENDER:F", "GENDER:F");
    equivalent("X-GENDER:;agenre", "GENDER:;agenre");
    to4("X-GENDER:Femme", "X-GENDER:Femme");
}

#[test]
fn postal_labels() {
    equivalent(
        "ADR;TYPE=HOME:;;1 rue A;Paris;;;\nLABEL;TYPE=HOME:1 rue A\\nParis\\, France\nADR:;;;;;;",
        "ADR;TYPE=HOME;LABEL=\"1 rue A^nParis, France\":;;1 rue A;Paris;;;\nADR:;;;;;;",
    );
    // Étiquette d'une autre sorte que l'adresse : gardée.
    let other = "ADR;TYPE=HOME:;;;;;;\nLABEL;TYPE=WORK:a";
    to4(other, other);
}

#[test]
fn what_has_no_equivalent_is_copied() {
    let lines = "NAME:a\nMAILER:b\nCLASS:PUBLIC\nSORT-STRING:c\nIMPP;TYPE=HOME:xmpp:a@example.org\n\
                 X-A;X-B=\"c;d\":e;f\\;g\\\\\nitem3.X-ABLABEL:h\nXML:<a/>\nCLIENTPIDMAP:1;urn:uuid:1";
    to4(lines, lines);
    to3(lines, lines);
    to3(
        "NOTE;PREF=2;ALTID=1;PID=1.1:a",
        "NOTE;PREF=2;ALTID=1;PID=1.1:a",
    );
}

/// La 3.0 n'a ni accent circonflexe, ni guillemet dans un paramètre.
#[test]
fn parameters_follow_the_rules_of_the_version() {
    to4("NOTE;X-A=a^nb:c", "NOTE;X-A=a^^nb:c");
    to3("NOTE;X-A=a^nb^'c^^:d", "NOTE;X-A=a b'c^:d");
}

#[test]
fn an_old_card_becomes_a_common_one() {
    old("TEL;HOME;PREF:0600000001", "TEL;TYPE=HOME,PREF:0600000001");
    old(
        "NOTE;ENCODING=QUOTED-PRINTABLE:a,b=0Ac;=C3=A9",
        "NOTE:a\\,b\\nc\\;é",
    );
    old(
        "PHOTO;ENCODING=BASE64;JPEG:AAAA",
        "PHOTO;ENCODING=b;TYPE=JPEG:AAAA",
    );
    old(
        "PHOTO;VALUE=URL;GIF:https://example.org/a",
        "PHOTO;TYPE=GIF;VALUE=uri:https://example.org/a",
    );
    old("ORG;CHARSET=UTF-8:a\\;b;c,d", "ORG:a\\;b;c\\,d");
    old("ADR;WORK:;;a\\b;c", "ADR;TYPE=WORK:;;a\\\\b;c");
    old("X-ANDROID-CUSTOM:vnd;a;1;;", "X-ANDROID-CUSTOM:vnd;a;1;;");
    old(
        "X-ANDROID-CUSTOM;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:vnd;=C3=A9;1;;",
        "X-ANDROID-CUSTOM:vnd;é;1;;",
    );
    assert_eq!(
        converted(
            "2.1",
            VcardVersion::V4,
            "TEL;CELL;PREF:0600000001\nBDAY:19850412"
        ),
        ["TEL;TYPE=CELL;PREF=1:0600000001", "BDAY:19850412"]
    );
}

#[test]
fn a_name_is_added_when_the_card_has_none() {
    let render = |text: &str, to| card(text).render(to).into_owned();
    assert_eq!(
        render("BEGIN:VCARD\nVERSION:4.0\nORG:Lilas\\, Cie;Essais\nEND:VCARD\n", VcardVersion::V3),
        "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Lilas\\, Cie\r\nN:;;;;\r\nORG:Lilas\\, Cie;Essais\r\nEND:VCARD\r\n"
    );
    assert_eq!(
        render(
            "BEGIN:VCARD\nVERSION:3.0\nNOTE:a\nEND:VCARD\n",
            VcardVersion::V4
        ),
        "BEGIN:VCARD\r\nVERSION:4.0\r\nNOTE:a\r\nEND:VCARD\r\n"
    );
}

/// Toute la carte d'un téléphone, à l'aller et au retour.
#[test]
fn a_whole_contact_survives_both_ways() {
    let bytes = include_str!("fixtures/vcard/v4_contact.vcf");
    let first = card(bytes);
    let three = first.render(VcardVersion::V3).into_owned();
    let four = card(&three).render(VcardVersion::V4).into_owned();
    // Un `tel:` simple est devenu un numéro ; un `VALUE` égal au type par défaut est retiré.
    let bytes = bytes.replace("KEY;TYPE=work;VALUE=uri:", "KEY;TYPE=work:");
    let expected = bytes.replace(
        "TEL;VALUE=uri;PREF=1;TYPE=\"voice,home\":tel:+33",
        "TEL;TYPE=voice,home;PREF=1:+33",
    );
    let mut expected: Vec<_> = card(&expected).entries().to_vec();
    let mut found: Vec<_> = card(&four).entries().to_vec();
    assert_eq!(expected.len(), found.len(), "{three}\n{four}");
    let key = |entry: &lyxal_dav::vcard::Entry| {
        let mut params: Vec<_> = entry
            .params()
            .iter()
            .map(|p| (p.name().to_string(), p.values().to_vec()))
            .collect();
        params.sort();
        (entry.name().as_str().to_string(), params)
    };
    expected.sort_by_key(key);
    found.sort_by_key(key);
    for (expected, found) in expected.iter().zip(&found) {
        assert_eq!(key(expected), key(found));
        assert_eq!(
            expected.value(),
            found.value(),
            "{}",
            expected.name().as_str()
        );
    }
}
