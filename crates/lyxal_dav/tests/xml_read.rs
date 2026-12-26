// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture et écriture XML bornées (sous-lot 14d) : requêtes écrites pour Lyxal d'après celles des
//! logiciels, documents hostiles, écriture relue.

use lyxal_dav::xml::{
    XmlAttribute, XmlError, XmlErrorKind, XmlEvent, XmlLimit, XmlLimits, XmlName, XmlNamespace,
    XmlNode, XmlReader, XmlStart, XmlValue, XmlWriter,
};
use proptest::prelude::*;
use XmlErrorKind::*;

fn events(text: &[u8], limits: XmlLimits) -> Result<Vec<XmlEvent<'_>>, XmlError> {
    let mut reader = XmlReader::new(text, limits)?;
    let mut events = Vec::new();
    while let Some(event) = reader.next()? {
        events.push(event);
    }
    assert_eq!(reader.next(), Ok(None));
    Ok(events)
}

fn read(text: &str) -> Vec<XmlEvent<'_>> {
    events(text.as_bytes(), XmlLimits::default()).unwrap()
}

fn error(text: &str) -> XmlError {
    events(text.as_bytes(), XmlLimits::default()).unwrap_err()
}

fn kind(text: &str) -> XmlErrorKind {
    error(text).kind
}

fn value(text: &str) -> XmlValue {
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).unwrap();
    let Some(XmlEvent::Start(start)) = reader.next().unwrap() else {
        panic!("début attendu");
    };
    let value = reader.read_value(start).unwrap();
    assert_eq!(reader.next(), Ok(None));
    value
}

fn fragment(value: &XmlValue) -> String {
    let mut writer = XmlWriter::fragment(String::new());
    writer.value(value).unwrap();
    writer.finish().unwrap()
}

fn name(event: &XmlEvent) -> XmlName {
    match event {
        XmlEvent::Start(start) => start.name.clone(),
        other => panic!("début attendu, {other:?}"),
    }
}

/// Un même nom, quel que soit le préfixe choisi par le logiciel.
#[test]
fn names_are_compared_by_namespace() {
    let href = XmlName::new(XmlNamespace::Dav, "href");
    for text in [
        "<href xmlns=\"DAV:\"/>",
        "<D:href xmlns:D=\"DAV:\"/>",
        "<a:href xmlns:a=\"DAV:\" xmlns:D=\"autre\"></a:href>",
        "<x:href xmlns:x='DAV&#58;'/>",
    ] {
        assert_eq!(name(&read(text)[0]), href, "{text}");
    }
    assert_ne!(name(&read("<href/>")[0]), href);
    assert_ne!(name(&read("<href xmlns=\"dav:\"/>")[0]), href);
    // Portée : un enfant redéfinit le préfixe, puis l'ancien sens revient.
    let found = read(
        "<p:a xmlns:p=\"DAV:\"><p:b xmlns:p=\"u\"/><c xmlns=\"v\"><d xmlns=\"\"/></c><p:e/></p:a>",
    );
    let uris: Vec<String> = found
        .iter()
        .filter(|event| matches!(event, XmlEvent::Start(_)))
        .map(|event| name(event).namespace().uri().to_string())
        .collect();
    assert_eq!(uris, ["DAV:", "u", "v", "", "DAV:"]);
}

/// Demande d'agenda d'iOS, avec déclaration, commentaire, instruction et espaces.
#[test]
fn a_report_is_read_in_order() {
    let text = "\u{feff}<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<!-- a -->\n\
        <B:calendar-multiget xmlns:B=\"urn:ietf:params:xml:ns:caldav\">\n\
          <A:prop xmlns:A=\"DAV:\"><A:getetag/><?x y?></A:prop>\n\
          <A:href xmlns:A=\"DAV:\">/a&amp;b/<![CDATA[<c>]]><!-- d -->&#233;&#xe9;.ics</A:href>\n\
        </B:calendar-multiget>\n<!-- fin -->\n";
    let found = read(text);
    let shown: Vec<String> = found
        .iter()
        .filter(|event| !matches!(event, XmlEvent::Text(text) if text.trim().is_empty()))
        .map(|event| match event {
            XmlEvent::Start(start) => format!("<{}", start.name.local()),
            XmlEvent::Text(text) => text.to_string(),
            XmlEvent::End => ">".into(),
        })
        .collect();
    let expected = "<calendar-multiget <prop <getetag > > <href /a&b/<c>éé.ics > >";
    assert_eq!(shown.join(" "), expected);
}

#[test]
fn attributes_have_no_default_namespace_and_are_decoded() {
    let text = "<time-range xmlns=\"DAV:\" xmlns:x=\"u\" start=\"2026&#x31;\" x:start='a\n\"b' xml:lang=\"fr\"/>";
    let XmlEvent::Start(start) = &read(text)[0] else {
        panic!("début attendu");
    };
    assert_eq!(start.attribute(&XmlNamespace::None, "start"), Some("20261"));
    assert_eq!(
        start.attribute(&XmlNamespace::from_uri("u"), "start"),
        Some("a \"b")
    );
    assert_eq!(start.attribute(&XmlNamespace::Xml, "lang"), Some("fr"));
    assert_eq!(start.attribute(&XmlNamespace::Dav, "start"), None);
    assert_eq!(start.attributes.len(), 3);
}

/// Fins de ligne réunies en `LF` (XML 1.0 §2.11), sauf celles écrites en référence.
#[test]
fn line_ends_are_normalized_unless_escaped() {
    assert_eq!(
        read("<a>1\r\n2\r3&#13;\n4</a>")[1],
        XmlEvent::Text("1\n2\n3\r\n4".into())
    );
}

#[test]
fn nothing_outside_the_document_is_reached() {
    for text in [
        "<!DOCTYPE a><a/>",
        "<!DOCTYPE a SYSTEM \"file:///etc/passwd\"><a/>",
        "<!DOCTYPE a [<!ENTITY b \"c\">]><a>&b;</a>",
        "<!DOCTYPE lolz [<!ENTITY l \"lol\"><!ENTITY m \"&l;&l;&l;\">]><lolz>&m;</lolz>",
        "<?xml version=\"1.0\"?><!DOCTYPE a [<!ENTITY % p SYSTEM \"http://example.org/\">%p;]><a/>",
    ] {
        assert_eq!(kind(text), DocumentType, "{text}");
    }
    assert_eq!(kind("<a>&b;</a>"), Entity);
    assert_eq!(kind("<a b=\"&c;\"/>"), Entity);
    assert_eq!(kind("<a>&nbsp;</a>"), Entity);
}

#[test]
fn malformed_documents_are_refused() {
    for text in [
        "",
        " ",
        "<a>",
        "<a><b></a></b>",
        "</a>",
        "<a/><b/>",
        "<a/>x",
        "x<a/>",
        "<a></b>",
        "<a",
        "<a>&lt</a>",
        "<a>a & b</a>",
        "<a b/>",
        "<a b=c/>",
        "<a b=\"<\"/>",
        "<1a/>",
        "<a:/>",
        "<:a/>",
        "<a 1b=\"\"/>",
        "<a/><![CDATA[x]]>",
        "&#65;<a/>",
        "<a>]]></a>",
        "<a><!-- b -- c --></a>",
        "<a><!-- </a>",
        "<a><![CDATA[</a>",
        " <?xml version=\"1.0\"?><a/>",
        "<a><?xml version=\"1.0\"?></a>",
        "<!-- a -->",
        "\u{feff}\u{feff}<a/>",
        "<a b=\"\"c=\"\"/>",
        "<a xmlns:=\"u\"/>",
        "<a><? ?></a>",
        "<a><?xML b?></a>",
        "<?b:c d?><a/>",
        "<?xml version=\"1.0\"encoding=\"UTF-8\"?><a/>",
        "<?xml encoding=\"UTF-8\"?><a/>",
        "<?xml version=\"2.0\"?><a/>",
        "<?xml version=\"1.0\" standalone=\"YES\"?><a/>",
        "<?xml version=\"1.0\" version=\"1.0\"?><a/>",
    ] {
        assert_eq!(kind(text), Malformed, "{text}");
    }
    assert_eq!(kind("<p:a/>"), Prefix);
    assert_eq!(kind("<a p:b=\"\"/>"), Prefix);
    assert_eq!(kind("<a xmlns:p=\"\"/>"), Prefix);
    assert_eq!(kind("<a xmlns:xml=\"u\"/>"), Prefix);
    assert_eq!(kind("<a xmlns:xmlns=\"u\"/>"), Prefix);
    let xml = "xmlns:xml=\"http://www.w3.org/XML/1998/namespace\"";
    assert_eq!(read(&format!("<a {xml}/>")).len(), 2);
    assert_eq!(kind(&format!("<a {xml} {xml}/>")), DuplicateAttribute);
    assert_eq!(
        kind("<a xmlns:p=\"http://www.w3.org/XML/1998/namespace\"/>"),
        Prefix
    );
    assert_eq!(kind("<a b=\"\" b=\"\"/>"), DuplicateAttribute);
    assert_eq!(
        kind("<a xmlns:p=\"u\" xmlns:q=\"u\" p:b=\"\" q:b=\"\"/>"),
        DuplicateAttribute
    );
    assert_eq!(kind("<a xmlns=\"u\" xmlns=\"v\"/>"), DuplicateAttribute);
    for text in [
        "<a>\u{1}</a>",
        "<a>&#1;</a>",
        "<a>&#0;</a>",
        "<a b=\"&#x1f;\"/>",
        "<a>\u{ffff}</a>",
    ] {
        assert_eq!(kind(text), ForbiddenCharacter, "{text:?}");
    }
}

#[test]
fn only_utf8_is_read() {
    let refused = |bytes: &[u8]| events(bytes, XmlLimits::default()).unwrap_err().kind;
    assert_eq!(refused(b"<a>\xe9</a>"), Encoding);
    assert_eq!(refused(b"\xff\xfe<\0a\0/\0>\0"), Encoding);
    assert_eq!(
        kind("<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a/>"),
        Encoding
    );
    assert_eq!(
        read("<?xml version='1.0' encoding='utf-8' standalone='yes'?><a/>").len(),
        2
    );
}

#[test]
fn an_error_names_its_line_and_stays() {
    let mut reader = XmlReader::new(b"<a>\n\n<b>&c;</b></a>", XmlLimits::default()).unwrap();
    let found = loop {
        if let Err(error) = reader.next() {
            break error;
        }
    };
    assert_eq!(
        found,
        XmlError {
            kind: Entity,
            line: 3
        }
    );
    assert_eq!(reader.next(), Err(found));
    assert_eq!(reader.skip_element(), Err(found));
}

#[test]
fn every_limit_stops_the_reading() {
    let limits = XmlLimits {
        max_input_bytes: 500,
        max_depth: 3,
        max_elements: 6,
        max_attributes: 3,
        max_total_attributes: 4,
        max_namespaces: 2,
        max_text_bytes: 10,
    };
    let check = |accepted: &str, refused: &str, limit| {
        events(accepted.as_bytes(), limits.clone()).unwrap();
        let error = events(refused.as_bytes(), limits.clone()).unwrap_err();
        assert_eq!(error.kind, TooLarge(limit), "{refused}");
    };
    let long = |count| format!("<a><!--{}--></a>", "x".repeat(count));
    check(&long(400), &long(500), XmlLimit::InputBytes);
    check(
        "<a><b><c/></b></a>",
        "<a><b><c><d/></c></b></a>",
        XmlLimit::Depth,
    );
    check(
        "<a><b/><b/><b/><b/><b/></a>",
        "<a><b/><b/><b/><b/><b/><b/></a>",
        XmlLimit::Elements,
    );
    check(
        "<a b='' c='' d=''/>",
        "<a b='' c='' d='' e=''/>",
        XmlLimit::Attributes,
    );
    check(
        "<a b='' c='' xmlns='u'/>",
        "<a b='' c='' xmlns='u' xmlns:p='v'/>",
        XmlLimit::Attributes,
    );
    check(
        "<a b='' c=''><d b='' c='' xmlns='u'/></a>",
        "<a b='' c=''><d b='' c=''/><d b=''/></a>",
        XmlLimit::Attributes,
    );
    check(
        "<a xmlns='u'><b xmlns='v'/><b xmlns='v'/></a>",
        "<a xmlns='u'><b xmlns='v'><c xmlns='w'/></b></a>",
        XmlLimit::Namespaces,
    );
    check(
        "<a>12345<b>1234567890</b>67890</a>",
        "<a>12345<b/>678901</a>",
        XmlLimit::TextBytes,
    );
    let uri = |count| format!("<a xmlns=\"{}\"/>", "u".repeat(count));
    let language = |count| format!("<a xml:lang=\"{}\"/>", "u".repeat(count));
    read(&uri(1024));
    assert_eq!(kind(&uri(1025)), TooLarge(XmlLimit::LabelBytes));
    read(&language(100));
    assert_eq!(kind(&language(101)), TooLarge(XmlLimit::LabelBytes));
}

#[test]
fn an_element_can_be_skipped() {
    let text = "<a>x<b>1<c>2</c><c/>3</b><d/></a>";
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).unwrap();
    for _ in 0..3 {
        reader.next().unwrap();
    }
    reader.skip_element().unwrap();
    assert_eq!(name(&reader.next().unwrap().unwrap()).local(), "d");
    reader.skip_element().unwrap();
    assert_eq!(reader.next(), Ok(Some(XmlEvent::End)));
    assert_eq!(reader.next(), Ok(None));
    assert_eq!(reader.skip_element(), Ok(()));
    // Ce qui est passé est contrôlé.
    let mut reader = XmlReader::new(b"<a><b>&c;</b></a>", XmlLimits::default()).unwrap();
    reader.next().unwrap();
    assert_eq!(reader.skip_element().unwrap_err().kind, Entity);
}

/// Une propriété inconnue garde nom, attributs, contenu et langue héritée (RFC 4918 §4.3).
#[test]
fn an_unknown_property_is_kept() {
    let text = "<D:prop xmlns:D=\"DAV:\" xmlns:x=\"http://example.org/ns\" xml:lang=\"fr\">\
        <x:couleur x:ton=\"clair\" D:a=\"b\"> bleu <D:b xml:lang=\"\">1</D:b> ciel</x:couleur></D:prop>";
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).unwrap();
    reader.next().unwrap();
    let Some(XmlEvent::Start(start)) = reader.next().unwrap() else {
        panic!("début attendu");
    };
    let kept = reader.read_value(start).unwrap();
    assert_eq!(reader.next(), Ok(Some(XmlEvent::End)));
    assert_eq!(
        (kept.language(), kept.text().as_ref()),
        (Some("fr"), " bleu  ciel")
    );
    let stored = fragment(&kept);
    assert_eq!(
        stored,
        "<couleur xmlns=\"http://example.org/ns\" xmlns:d=\"DAV:\" xmlns:n0=\"http://example.org/ns\" \
         n0:ton=\"clair\" d:a=\"b\" xml:lang=\"fr\"> bleu <d:b xml:lang=\"\">1</d:b> ciel</couleur>"
    );
    assert_eq!(value(&stored), kept);
    let shown = format!("{kept:?}");
    for secret in ["bleu", "clair", "couleur", "example"] {
        assert!(!shown.contains(secret), "{shown}");
    }
}

#[test]
fn a_document_declares_its_prefixes_once() {
    let dav = |local: &'static str| XmlName::new(XmlNamespace::Dav, local);
    let mut writer =
        XmlWriter::document(String::new(), &[XmlNamespace::Dav, XmlNamespace::CalDav]).unwrap();
    writer.start(&dav("multistatus"), &[]).unwrap();
    writer.start(&dav("href"), &[]).unwrap();
    writer.text("/a&b/").unwrap();
    writer.end().unwrap();
    let data = XmlName::new(XmlNamespace::CalDav, "calendar-data");
    writer.start(&data, &[]).unwrap();
    writer.text("A:<1>\r\nB:\u{0}\u{b}2\r\n").unwrap();
    writer.end().unwrap();
    let color = XmlName::new(XmlNamespace::Apple, "calendar-color");
    let attribute = XmlAttribute {
        name: XmlName::new(XmlNamespace::None, "nom"),
        value: "\"a\"\n\t".into(),
    };
    writer.start(&color, &[attribute]).unwrap();
    writer.end().unwrap();
    writer.end().unwrap();
    let text = writer.finish().unwrap();
    assert_eq!(
        text,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <d:multistatus xmlns:d=\"DAV:\" xmlns:cal=\"urn:ietf:params:xml:ns:caldav\">\
         <d:href>/a&amp;b/</d:href><cal:calendar-data>A:&lt;1&gt;&#13;\nB:2&#13;\n</cal:calendar-data>\
         <ical:calendar-color xmlns:ical=\"http://apple.com/ns/ical/\" nom=\"&quot;a&quot;&#10;&#9;\"/>\
         </d:multistatus>"
    );
    // Les fins de ligne d'un agenda survivent à la lecture.
    assert!(read(&text).contains(&XmlEvent::Text("A:<1>\r\nB:2\r\n".into())));
}

#[test]
fn a_writer_never_gives_a_broken_document() {
    let writer = || XmlWriter::fragment(String::new());
    let name = |local: &'static str| XmlName::new(XmlNamespace::None, local);
    assert!(writer().start(&name("a b"), &[]).is_err());
    assert!(writer().text("a").is_err());
    assert!(writer().end().is_err());
    assert!(writer().finish().is_err());
    let mut open = writer();
    open.start(&name("a"), &[]).unwrap();
    assert!(open.finish().is_err());
    let mut done = writer();
    done.start(&name("a"), &[]).unwrap();
    done.end().unwrap();
    assert!(done.text("a").is_err() && done.start(&name("a"), &[]).is_err());
    let attribute = |local: &'static str| XmlAttribute {
        name: name(local),
        value: String::new(),
    };
    assert!(writer().start(&name("a"), &[attribute("a=\"b\"")]).is_err());
    assert!(writer().start(&name("a"), &[attribute("xmlns")]).is_err());
    assert!(writer()
        .start(&name("a"), &[attribute("b"), attribute("b")])
        .is_err());
}

fn any_name() -> impl Strategy<Value = XmlName> {
    let uri = prop::sample::select(vec![
        "",
        "DAV:",
        "urn:ietf:params:xml:ns:carddav",
        "http://calendarserver.org/ns/",
        "u",
        "v&\"<",
    ]);
    (uri, "[a-zé_][a-z0-9.-]{0,3}")
        .prop_map(|(uri, local)| XmlName::new(XmlNamespace::from_uri(uri), local))
}

fn any_value() -> impl Strategy<Value = XmlValue> {
    let start = || {
        let attributes = prop::collection::hash_map(any_name(), "[ -~\t\r\né]{0,8}", 0..4);
        (any_name(), attributes).prop_map(|(name, attributes)| XmlStart {
            name,
            attributes: attributes
                .into_iter()
                .filter(|(name, _)| !name.is(&XmlNamespace::None, "xmlns"))
                .map(|(name, value)| XmlAttribute { name, value })
                .collect(),
        })
    };
    let leaf = start().prop_map(|start| XmlValue {
        start,
        children: Vec::new(),
    });
    leaf.prop_recursive(5, 40, 5, move |inner| {
        let text = "[ -~\t\r\né]{1,10}".prop_map(XmlNode::Text);
        let child = prop_oneof![text, inner.prop_map(XmlNode::Element)];
        (start(), prop::collection::vec(child, 0..5)).prop_map(|(start, mut children)| {
            // Deux textes voisins n'en font qu'un à la lecture.
            children.dedup_by(|a, b| matches!((a, b), (XmlNode::Text(_), XmlNode::Text(_))));
            XmlValue { start, children }
        })
    })
}

proptest! {
    /// Ce qui est écrit se relit à l'identique.
    #[test]
    fn a_written_value_is_read_back(kept in any_value()) {
        prop_assert_eq!(value(&fragment(&kept)), kept);
    }

    #[test]
    fn any_text_is_read_or_refused(text in "[<>/a-c:=\"' &;#x!\\[\\]?-]{0,60}") {
        if let Ok(found) = events(text.as_bytes(), XmlLimits::default()) {
            let starts = found.iter().filter(|event| matches!(event, XmlEvent::Start(_))).count();
            let ends = found.iter().filter(|event| **event == XmlEvent::End).count();
            prop_assert!(starts == ends && starts > 0);
        }
    }
}
