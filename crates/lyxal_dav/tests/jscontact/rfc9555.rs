// SPDX-License-Identifier: AGPL-3.0-only

//! Exemples de la RFC 9555, dans les deux sens. Les clés des exemples sont mises en `PROP-ID` : la
//! norme les laisse libres. Écarts voulus : `LANGUAGE` de la ligne principale est dit dans
//! `vCardParams` ; un groupe qui ne lie rien n'est pas dit.

use super::*;

/// Lignes vCard, et propriétés de la carte.
fn both_ways(lines: &str, expected: Value) {
    let card = v4(&format!("{lines}\nUID:u"));
    let view = view(&card);
    let mut wanted = object(expected.clone());
    wanted.insert("uid".into(), json!("u"));
    assert_eq!(plain(view.object()), plain(&wanted), "{lines}");
    assert!(view.edits(&wanted).unwrap().is_empty(), "{lines}");
    let text = created(&wanted).unwrap();
    assert_eq!(
        plain(self::view(&self::card(&text)).object()),
        plain(&wanted),
        "{text}"
    );
}

/// Sans les `@type` et la version, que les exemples de la norme taisent.
fn plain(object: &Object) -> Value {
    fn strip(value: &Value) -> Value {
        match value {
            Value::Object(fields) => {
                let fields = fields.iter().filter(|(name, _)| *name != "@type");
                let fields = fields.map(|(name, value)| (name.clone(), strip(value)));
                Value::Object(fields.collect())
            }
            Value::Array(items) => items.iter().map(strip).collect(),
            other => other.clone(),
        }
    }
    let mut value = strip(&Value::Object(object.clone()));
    value.as_object_mut().unwrap().remove("version");
    value
}

#[test]
fn groups_and_unknown_properties() {
    // Figures 1, 2, 45 et 46 : le groupe lie ici les deux lignes.
    both_ways(
        "item1.TEL;PROP-ID=p1;VALUE=uri:tel:+1-555-555-5555\nitem1.X-FOO;X-BAR=Hello:World!",
        json!({
            "phones": { "p1": {
                "number": "tel:+1-555-555-5555", "vCardParams": { "group": "item1" }
            } },
            "vCardProps": [["x-foo", { "x-bar": "Hello", "group": "item1" }, "unknown", "World!"]]
        }),
    );
    both_ways(
        "EMAIL;PROP-ID=email1;X-FOO=Bar:jane_doe@example.com",
        json!({ "emails": { "email1": {
            "address": "jane_doe@example.com", "vCardParams": { "x-foo": "Bar" }
        } } }),
    );
}

#[test]
fn localizations() {
    // Figures 3, 4 et 5.
    both_ways(
        "LANGUAGE:en\nFN;LANGUAGE=EN:John Doe\nTITLE;ALTID=1;PROP-ID=t1;LANGUAGE=EN:Boss\n\
         TITLE;ALTID=1;LANGUAGE=fr:Patron",
        json!({
            "language": "en",
            "name": { "full": "John Doe" },
            "titles": { "t1": {
                "kind": "title", "name": "Boss", "vCardParams": { "language": "EN" }
            } },
            "localizations": { "fr": { "titles/t1/name": "Patron" } }
        }),
    );
    both_ways(
        "FN:John Doe\nTITLE;ALTID=1;PROP-ID=t1:Boss\nTITLE;ALTID=1;LANGUAGE=fr:Patron",
        json!({
            "name": { "full": "John Doe" },
            "titles": { "t1": { "kind": "title", "name": "Boss" } },
            "localizations": { "fr": { "titles/t1/name": "Patron" } }
        }),
    );
    both_ways(
        "LANGUAGE:zh-Hant\nN;ALTID=1;LANGUAGE=zh-Hant:孫;中山;文,逸仙;;\n\
         N;ALTID=1;PHONETIC=jyut;SCRIPT=Latn;LANGUAGE=yue:syun1;zung1saan1;man4,jat6sin1;;",
        json!({
            "language": "zh-Hant",
            "name": {
                "components": [
                    { "kind": "surname", "value": "孫" },
                    { "kind": "given", "value": "中山" },
                    { "kind": "given2", "value": "文" },
                    { "kind": "given2", "value": "逸仙" }
                ],
                "vCardParams": { "language": "zh-Hant" }
            },
            "localizations": { "yue": {
                "name/phoneticSystem": "jyut",
                "name/phoneticScript": "Latn",
                "name/components/0/phonetic": "syun1",
                "name/components/1/phonetic": "zung1saan1",
                "name/components/2/phonetic": "man4",
                "name/components/3/phonetic": "jat6sin1"
            } }
        }),
    );
}

#[test]
fn general_and_identification_properties() {
    // Figures 7 à 14.
    both_ways("KIND:individual", json!({ "kind": "individual" }));
    both_ways(
        "SOURCE;PROP-ID=ENTRY-1:https://dir.example.com/addrbook/jdoe/Jean%20Dupont.vcf",
        json!({ "directories": { "ENTRY-1": {
            "kind": "entry", "uri": "https://dir.example.com/addrbook/jdoe/Jean%20Dupont.vcf"
        } } }),
    );
    both_ways(
        "BDAY;PROP-ID=a1:19531015T231000Z\n\
         BIRTHPLACE:123 Main Street\\nAny Town\\, CA 91921-1234\\nU.S.A.\n\
         DEATHDATE;PROP-ID=a2:19960415\n\
         DEATHPLACE:5 Court Street\\nNew England\\, ND 58647\\nU.S.A.\n\
         ANNIVERSARY;PROP-ID=a3:19860201",
        json!({ "anniversaries": {
            "a1": {
                "kind": "birth",
                "date": { "utc": "1953-10-15T23:10:00Z" },
                "place": { "full": "123 Main Street\nAny Town, CA 91921-1234\nU.S.A." }
            },
            "a2": {
                "kind": "death",
                "date": { "year": 1996, "month": 4, "day": 15 },
                "place": { "full": "5 Court Street\nNew England, ND 58647\nU.S.A." }
            },
            "a3": { "kind": "wedding", "date": { "year": 1986, "month": 2, "day": 1 } }
        } }),
    );
    both_ways(
        "FN:John Q. Public\\, Esq.",
        json!({ "name": { "full": "John Q. Public, Esq." } }),
    );
    both_ways(
        "GRAMGENDER:NEUTER\nPRONOUNS;PROP-ID=p1;PREF=2:they/them\nPRONOUNS;PROP-ID=p2;PREF=1:xe/xir",
        json!({ "speakToAs": {
            "grammaticalGender": "neuter",
            "pronouns": {
                "p1": { "pronouns": "they/them", "pref": 2 },
                "p2": { "pronouns": "xe/xir", "pref": 1 }
            }
        } }),
    );
    both_ways(
        "N;SORT-AS=\"Stevenson,John Philip\":\
         Stevenson;John;Philip,Paul;Dr.;Jr.,M.D.,A.C.P.;;Jr.",
        json!({ "name": {
            "components": [
                { "kind": "surname", "value": "Stevenson" },
                { "kind": "given", "value": "John" },
                { "kind": "given2", "value": "Philip" },
                { "kind": "given2", "value": "Paul" },
                { "kind": "title", "value": "Dr." },
                { "kind": "credential", "value": "M.D." },
                { "kind": "credential", "value": "A.C.P." },
                { "kind": "generation", "value": "Jr." }
            ],
            "sortAs": { "surname": "Stevenson", "given": "John Philip" }
        } }),
    );
    both_ways(
        "NICKNAME;PROP-ID=NICK-1:Johnny",
        json!({ "nicknames": { "NICK-1": { "name": "Johnny" } } }),
    );
    both_ways(
        "PHOTO;PROP-ID=p:https://www.example.com/pub/photos/jqpublic.gif",
        json!({ "media": { "p": {
            "kind": "photo", "uri": "https://www.example.com/pub/photos/jqpublic.gif"
        } } }),
    );
}

#[test]
fn addresses_and_communications() {
    // Figures 15 à 21. La figure 15 dit les composants dans un autre ordre, qui ne compte pas ;
    // ici, l'ordre des places, que la norme exige.
    both_ways(
        "ADR;PROP-ID=a;TYPE=work;CC=US:;;54321 Oak St;Reston;VA;20190;USA;;;;54321;Oak St;;;;;;",
        json!({ "addresses": { "a": {
            "contexts": { "work": true },
            "components": [
                { "kind": "locality", "value": "Reston" },
                { "kind": "region", "value": "VA" },
                { "kind": "postcode", "value": "20190" },
                { "kind": "country", "value": "USA" },
                { "kind": "number", "value": "54321" },
                { "kind": "name", "value": "Oak St" }
            ],
            "countryCode": "US"
        } } }),
    );
    both_ways(
        "EMAIL;PROP-ID=e1;TYPE=work:jqpublic@xyz.example.com\n\
         EMAIL;PROP-ID=e2;PREF=1:jane_doe@example.com",
        json!({ "emails": {
            "e1": { "contexts": { "work": true }, "address": "jqpublic@xyz.example.com" },
            "e2": { "address": "jane_doe@example.com", "pref": 1 }
        } }),
    );
    both_ways(
        "IMPP;PROP-ID=o1;PREF=1:xmpp:alice@example.com\n\
         SOCIALPROFILE;PROP-ID=o2;SERVICE-TYPE=Mastodon:https://example.com/@foo",
        json!({ "onlineServices": {
            "o1": { "uri": "xmpp:alice@example.com", "pref": 1, "vCardName": "impp" },
            "o2": { "service": "Mastodon", "uri": "https://example.com/@foo" }
        } }),
    );
    both_ways(
        "LANG;PROP-ID=l1;TYPE=work;PREF=1:en\nLANG;PROP-ID=l2;TYPE=work;PREF=2:fr\n\
         LANG;PROP-ID=l3;TYPE=home:fr\nLANGUAGE:de-AT",
        json!({
            "language": "de-AT",
            "preferredLanguages": {
                "l1": { "language": "en", "contexts": { "work": true }, "pref": 1 },
                "l2": { "language": "fr", "contexts": { "work": true }, "pref": 2 },
                "l3": { "language": "fr", "contexts": { "private": true } }
            }
        }),
    );
    both_ways(
        "TEL;PROP-ID=PHONE-A;VALUE=uri;PREF=1;TYPE=\"voice,home\":tel:+1-555-555-5555;ext=5555\n\
         TEL;PROP-ID=PHONE-B;VALUE=uri;TYPE=home:tel:+33-01-23-45-67",
        json!({ "phones": {
            "PHONE-A": {
                "contexts": { "private": true }, "features": { "voice": true },
                "number": "tel:+1-555-555-5555;ext=5555", "pref": 1
            },
            "PHONE-B": { "contexts": { "private": true }, "number": "tel:+33-01-23-45-67" }
        } }),
    );
}

#[test]
fn organizational_properties() {
    // Figures 22 à 27.
    both_ways(
        "CONTACT-URI;PROP-ID=c;PREF=1:mailto:contact@example.com\n\
         LOGO;PROP-ID=l:https://www.example.com/pub/logos/abccorp.jpg",
        json!({
            "links": { "c": { "kind": "contact", "uri": "mailto:contact@example.com", "pref": 1 } },
            "media": { "l": {
                "kind": "logo", "uri": "https://www.example.com/pub/logos/abccorp.jpg"
            } }
        }),
    );
    both_ways(
        "KIND:group\nFN:The Doe family\nMEMBER:urn:uuid:03a0e51f-d1aa-4385-8a53-e29025acd8af\n\
         MEMBER:urn:uuid:b8767877-b4a1-4c70-9acc-505d3819e519",
        json!({
            "kind": "group",
            "name": { "full": "The Doe family" },
            "members": {
                "urn:uuid:03a0e51f-d1aa-4385-8a53-e29025acd8af": true,
                "urn:uuid:b8767877-b4a1-4c70-9acc-505d3819e519": true
            }
        }),
    );
    both_ways(
        "ORG;PROP-ID=o;SORT-AS=\"ABC\":ABC\\, Inc.;North American Division;Marketing",
        json!({ "organizations": { "o": {
            "name": "ABC, Inc.",
            "units": [{ "name": "North American Division" }, { "name": "Marketing" }],
            "sortAs": "ABC"
        } } }),
    );
    both_ways(
        "RELATED;TYPE=friend:urn:uuid:f81d4fae-7dec-11d0-a765-00a0c91e6bf6\n\
         RELATED;TYPE=contact:https://example.com/directory/john.vcf\n\
         RELATED;VALUE=text:Please contact my deputy John for any inquiries.",
        json!({ "relatedTo": {
            "urn:uuid:f81d4fae-7dec-11d0-a765-00a0c91e6bf6": { "relation": { "friend": true } },
            "https://example.com/directory/john.vcf": { "relation": { "contact": true } },
            "Please contact my deputy John for any inquiries.": {}
        } }),
    );
    both_ways(
        "TITLE;PROP-ID=t1:Research Scientist\ngroup1.ROLE;PROP-ID=t2:Project Leader\n\
         group1.ORG;PROP-ID=ORG-1:ABC\\, Inc.",
        json!({
            "titles": {
                "t1": { "kind": "title", "name": "Research Scientist" },
                "t2": { "kind": "role", "name": "Project Leader", "organizationId": "ORG-1" }
            },
            "organizations": { "ORG-1": { "name": "ABC, Inc." } }
        }),
    );
}

#[test]
fn personal_and_explanatory_properties() {
    // Figures 28 à 44.
    both_ways(
        "EXPERTISE;PROP-ID=p1;LEVEL=beginner;INDEX=2:Chinese literature\n\
         EXPERTISE;PROP-ID=p2;INDEX=1;LEVEL=expert:chemistry\n\
         HOBBY;PROP-ID=p3;INDEX=1;LEVEL=high:reading\n\
         INTEREST;PROP-ID=p4;INDEX=1;LEVEL=medium:r&b music",
        json!({ "personalInfo": {
            "p1": {
                "kind": "expertise", "value": "Chinese literature", "level": "low", "listAs": 2
            },
            "p2": { "kind": "expertise", "value": "chemistry", "level": "high", "listAs": 1 },
            "p3": { "kind": "hobby", "value": "reading", "level": "high", "listAs": 1 },
            "p4": { "kind": "interest", "value": "r&b music", "level": "medium", "listAs": 1 }
        } }),
    );
    both_ways(
        "ORG-DIRECTORY;PROP-ID=d1;INDEX=1:https://directory.mycompany.example.com\n\
         ORG-DIRECTORY;PROP-ID=d2;PREF=1:ldap://ldap.tech.example/o=Tech,ou=Engineering",
        json!({ "directories": {
            "d1": {
                "kind": "directory", "uri": "https://directory.mycompany.example.com", "listAs": 1
            },
            "d2": {
                "kind": "directory", "uri": "ldap://ldap.tech.example/o=Tech,ou=Engineering",
                "pref": 1
            }
        } }),
    );
    both_ways(
        "CATEGORIES:internet,IETF,Industry,Information Technology\nCREATED:19940930T143510Z\n\
         NOTE;PROP-ID=n;CREATED=20221123T150132Z;AUTHOR-NAME=\"John\":\
         Office hours are from 0800 to 1715 EST\\, Mon-Fri.\n\
         PRODID:ACME Contacts App version 1.23.5\nREV:19951031T222710Z",
        json!({
            "keywords": {
                "internet": true, "IETF": true, "Industry": true, "Information Technology": true
            },
            "created": "1994-09-30T14:35:10Z",
            "notes": { "n": {
                "note": "Office hours are from 0800 to 1715 EST, Mon-Fri.",
                "created": "2022-11-23T15:01:32Z",
                "author": { "name": "John" }
            } },
            "prodId": "ACME Contacts App version 1.23.5",
            "updated": "1995-10-31T22:27:10Z"
        }),
    );
    both_ways(
        "SOUND;PROP-ID=s:CID:JOHNQPUBLIC.19960229T080000.xyzMail@example.com\n\
         URL;PROP-ID=u:https://example.org/restaurant.french/~chezchic.html\n\
         KEY;PROP-ID=k:https://www.example.com/keys/jdoe.cer",
        json!({
            "media": { "s": {
                "kind": "sound", "uri": "CID:JOHNQPUBLIC.19960229T080000.xyzMail@example.com"
            } },
            "links": { "u": { "uri": "https://example.org/restaurant.french/~chezchic.html" } },
            "cryptoKeys": { "k": { "uri": "https://www.example.com/keys/jdoe.cer" } }
        }),
    );
    both_ways(
        "item1.TEL;PROP-ID=p1;VALUE=uri:tel:+1-555-555-5555\nitem1.X-ABLabel:foo",
        json!({ "phones": { "p1": { "number": "tel:+1-555-555-5555", "label": "foo" } } }),
    );
    both_ways(
        "CALADRURI;PROP-ID=c1;PREF=1:mailto:janedoe@example.com\n\
         CALADRURI;PROP-ID=c2:https://example.com/calendar/jdoe\n\
         CALURI;PROP-ID=c3;PREF=1:https://cal.example.com/calA\n\
         CALURI;PROP-ID=c4;MEDIATYPE=text/calendar:https://ftp.example.com/calA.ics\n\
         FBURL;PROP-ID=c5;MEDIATYPE=text/calendar:https://example.com/busy/project-a.ifb",
        json!({
            "schedulingAddresses": {
                "c1": { "uri": "mailto:janedoe@example.com", "pref": 1 },
                "c2": { "uri": "https://example.com/calendar/jdoe" }
            },
            "calendars": {
                "c3": { "kind": "calendar", "uri": "https://cal.example.com/calA", "pref": 1 },
                "c4": {
                    "kind": "calendar", "uri": "https://ftp.example.com/calA.ics",
                    "mediaType": "text/calendar"
                },
                "c5": {
                    "kind": "freeBusy", "uri": "https://example.com/busy/project-a.ifb",
                    "mediaType": "text/calendar"
                }
            }
        }),
    );
}

#[test]
fn unknown_json_properties() {
    // RFC 9555 §3.2.1.
    both_ways(
        "JSPROP;JSPTR=\"someUnknownProperty\":true\n\
         JSPROP;JSPTR=\"example.com:foo\":{\"bar\":1234}\n\
         TEL;PROP-ID=phone1:1\n\
         JSPROP;JSPTR=\"phones/phone1/example.com:foo~1bar\":\"tux\"",
        json!({
            "someUnknownProperty": true,
            "example.com:foo": { "bar": 1234 },
            "phones": { "phone1": { "number": "1", "example.com:foo/bar": "tux" } }
        }),
    );
}

#[test]
fn ordered_components() {
    // Figures 51 à 53 : le texte écrit est celui de la norme.
    let line = |wanted: Value, start: &str| {
        let mut wanted = object(wanted);
        wanted.insert("uid".into(), json!("u"));
        let text = created(&wanted).unwrap().replace("\r\n ", "");
        let line = text.lines().find(|line| line.starts_with(start)).unwrap();
        line.to_string()
    };
    let jane = json!({ "name": {
        "components": [
            { "kind": "given", "value": "Jane" }, { "kind": "surname", "value": "Doe" }
        ],
        "isOrdered": true
    } });
    both_ways(
        "N;JSCOMPS=\";1;0\":Doe;Jane;;;;;;\nFN;DERIVED=TRUE:Jane Doe",
        jane.clone(),
    );
    assert_eq!(line(jane.clone(), "N;"), "N;JSCOMPS=\";1;0\":Doe;Jane;;;");
    assert_eq!(line(jane, "FN;"), "FN;DERIVED=TRUE:Jane Doe");
    let john = json!({ "name": {
        "components": [
            { "kind": "given", "value": "John" },
            { "kind": "given2", "value": "Philip" },
            { "kind": "given2", "value": "Paul" },
            { "kind": "surname", "value": "Stevenson" },
            { "kind": "generation", "value": "Jr." },
            { "kind": "credential", "value": "M.D." }
        ],
        "isOrdered": true
    } });
    let expected = "N;JSCOMPS=\";1;2;2,1;0;6;4,1\":Stevenson;John;Philip,Paul;;Jr.,M.D.;;Jr.";
    both_ways(expected, john.clone());
    assert_eq!(line(john, "N;"), expected);
    // L'exemple de la norme place le nom de la rue avant le numéro, à l'envers de la RFC 9554.
    let address = json!({ "addresses": { "a1": {
        "components": [
            { "kind": "number", "value": "54321" },
            { "kind": "separator", "value": " " },
            { "kind": "name", "value": "Oak St" },
            { "kind": "locality", "value": "Reston" }
        ],
        "defaultSeparator": ", ",
        "isOrdered": true
    } } });
    let expected = "ADR;JSCOMPS=\"s,\\, ;10;s, ;11;3\";PROP-ID=a1:\
                    ;;54321 Oak St;Reston;;;;;;;54321;Oak St;;;;;;";
    both_ways(expected, address.clone());
    assert_eq!(line(address, "ADR;"), expected);
}
