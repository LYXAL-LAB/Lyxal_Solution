// SPDX-License-Identifier: AGPL-3.0-only

//! Réponses `207` et `DAV:error`.

use lyxal_dav::{
    webdav::{
        property_statuses, DavCondition, DavStatus, Multistatus, ResourcePath, ResponseWriter,
    },
    xml::{XmlEvent, XmlLimits, XmlName, XmlNamespace, XmlReader, XmlValue},
};
use proptest::prelude::*;

fn dav(local: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::Dav, local)
}

fn parse(text: &str) -> XmlValue {
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).unwrap();
    let Ok(Some(XmlEvent::Start(start))) = reader.next() else {
        panic!("{text}")
    };
    let value = reader.read_value(start).unwrap();
    assert_eq!(reader.next(), Ok(None));
    value
}

/// Contenu du document, sans sa première ligne.
fn body(text: &str) -> &str {
    let declaration = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n";
    text.strip_prefix(declaration).unwrap()
}

fn one_response(minimal: bool, write: impl FnOnce(&mut ResponseWriter<'_>)) -> String {
    let mut all = Multistatus::new(&[XmlNamespace::Dav], minimal).unwrap();
    let mut response = all.response("/a/").unwrap();
    write(&mut response);
    response.finish().unwrap();
    let text = all.finish(None).unwrap();
    let text = body(&text)
        .strip_prefix("<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/a/</d:href>");
    let text = text.unwrap().strip_suffix("</d:response></d:multistatus>");
    text.unwrap().to_string()
}

#[test]
fn values_first_then_one_propstat_per_status() {
    let text = one_response(false, |response| {
        let statuses = response.properties();
        statuses.refused(dav("x"), DavStatus::NotFound, None);
        statuses
            .found(&dav("displayname"), |xml| xml.text("A & B"))
            .unwrap();
        statuses.refused(dav("y"), DavStatus::NotFound, None);
        let protected = Some(DavCondition::ProtectedProperty);
        statuses.refused(dav("getetag"), DavStatus::Forbidden, protected);
        statuses.refused(dav("z"), DavStatus::FailedDependency, None);
        statuses.found(&dav("resourcetype"), |_| Ok(())).unwrap();
    });
    assert_eq!(
        text,
        "<d:propstat><d:prop><d:displayname>A &amp; B</d:displayname><d:resourcetype/></d:prop>\
         <d:status>HTTP/1.1 200 OK</d:status></d:propstat>\
         <d:propstat><d:prop><d:x/><d:y/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status>\
         </d:propstat><d:propstat><d:prop><d:getetag/></d:prop>\
         <d:status>HTTP/1.1 403 Forbidden</d:status>\
         <d:error><d:cannot-modify-protected-property/></d:error></d:propstat>\
         <d:propstat><d:prop><d:z/></d:prop>\
         <d:status>HTTP/1.1 424 Failed Dependency</d:status></d:propstat>"
    );
}

#[test]
fn a_response_always_has_a_propstat() {
    let empty = "<d:propstat><d:prop/><d:status>HTTP/1.1 200 OK</d:status></d:propstat>";
    assert_eq!(one_response(false, |_| ()), empty);
    // RFC 8144 §2.1 : les propriétés absentes ne sont pas nommées, les autres refus le sont.
    let missing = |response: &mut ResponseWriter<'_>| {
        response
            .properties()
            .refused(dav("x"), DavStatus::NotFound, None);
    };
    assert_eq!(one_response(true, missing), empty);
    assert!(one_response(false, missing).starts_with("<d:propstat><d:prop><d:x/>"));
    let forbidden = one_response(true, |response| {
        let statuses = response.properties();
        statuses.refused(dav("x"), DavStatus::Forbidden, None);
    });
    assert!(forbidden.contains("403 Forbidden") && !forbidden.contains("200 OK"));
}

#[test]
fn a_synchronisation_cut_short() {
    // RFC 6578 §3.6 et §3.10.
    let mut all = Multistatus::new(&[XmlNamespace::Dav], false).unwrap();
    all.status("/a/b.ics", DavStatus::NotFound, None).unwrap();
    let limit = DavCondition::MatchesWithinLimits;
    all.status("/a/", DavStatus::InsufficientStorage, Some(&limit))
        .unwrap();
    let text = all.finish(Some("urn:x:sync:2")).unwrap();
    assert_eq!(
        body(&text),
        "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/a/b.ics</d:href>\
         <d:status>HTTP/1.1 404 Not Found</d:status></d:response>\
         <d:response><d:href>/a/</d:href><d:status>HTTP/1.1 507 Insufficient Storage</d:status>\
         <d:error><d:number-of-matches-within-limits/></d:error></d:response>\
         <d:sync-token>urn:x:sync:2</d:sync-token></d:multistatus>"
    );
    let empty = Multistatus::new(&[XmlNamespace::Dav], false).unwrap();
    assert_eq!(
        body(&empty.finish(None).unwrap()),
        "<d:multistatus xmlns:d=\"DAV:\"/>"
    );
}

#[test]
fn an_expanded_address_holds_its_own_response() {
    // RFC 3253 §3.8.1.
    let text = one_response(false, |response| {
        let expand = |xml: &mut _| {
            let mut nested = ResponseWriter::open(xml, "/b/", false)?;
            nested
                .properties()
                .found(&dav("displayname"), |xml| xml.text("B"))?;
            nested.finish()
        };
        response.properties().found(&dav("owner"), expand).unwrap();
    });
    assert_eq!(
        text,
        "<d:propstat><d:prop><d:owner><d:response><d:href>/b/</d:href><d:propstat><d:prop>\
         <d:displayname>B</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status>\
         </d:propstat></d:response></d:owner></d:prop><d:status>HTTP/1.1 200 OK</d:status>\
         </d:propstat>"
    );
}

#[test]
fn error_documents() {
    let text = DavCondition::ValidSyncToken.document().unwrap();
    assert_eq!(
        body(&text),
        "<d:error xmlns:d=\"DAV:\"><d:valid-sync-token/></d:error>"
    );
    // RFC 3744 §7.1.1.
    let path = ResourcePath::parse("/a/").unwrap();
    let missing = DavCondition::NeedPrivileges(vec![(path, dav("unbind"))]);
    assert_eq!(
        body(&missing.document().unwrap()),
        "<d:error xmlns:d=\"DAV:\"><d:need-privileges><d:resource><d:href>/a/</d:href>\
         <d:privilege><d:unbind/></d:privilege></d:resource></d:need-privileges></d:error>"
    );
    assert!(!format!("{missing:?}").contains("/a/"));
    // RFC 4791 §5.3.2.1 : l'objet qui porte déjà cet UID.
    let holder = ResourcePath::parse("/a/b.ics").unwrap();
    let conflict = DavCondition::NoUidConflict(holder);
    assert_eq!(
        body(&conflict.document().unwrap()),
        "<d:error xmlns:d=\"DAV:\"><cal:no-uid-conflict xmlns:cal=\"urn:ietf:params:xml:ns:caldav\">\
         <d:href>/a/b.ics</d:href></cal:no-uid-conflict></d:error>"
    );
    assert!(!format!("{conflict:?}").contains("b.ics"));
}

#[test]
fn mkcol_response() {
    // RFC 5689 §3.6.
    let text = property_statuses(&dav("mkcol-response"), |statuses| {
        let condition = Some(DavCondition::ValidResourceType);
        statuses.refused(dav("resourcetype"), DavStatus::Forbidden, condition);
        statuses.refused(dav("displayname"), DavStatus::FailedDependency, None);
        Ok(())
    });
    let text = text.unwrap();
    assert!(body(&text).starts_with("<d:mkcol-response xmlns:d=\"DAV:\"><d:propstat>"));
    assert!(text.contains("<d:error><d:valid-resourcetype/></d:error>"));
}

#[test]
fn a_value_left_open_or_a_response_left_open_is_an_error() {
    let mut all = Multistatus::new(&[], false).unwrap();
    let mut response = all.response("/a").unwrap();
    let left_open = |xml: &mut lyxal_dav::xml::XmlWriter<String>| xml.start(&dav("b"), &[]);
    assert!(response.properties().found(&dav("a"), left_open).is_err());
    let mut all = Multistatus::new(&[], false).unwrap();
    drop(all.response("/a").unwrap());
    assert!(all.finish(None).is_err());
}

#[test]
fn a_long_response_leaves_by_pieces() {
    let mut all = Multistatus::new(&[XmlNamespace::Dav], false).unwrap();
    let (mut sent, mut highest) = (String::new(), 0);
    for number in 0..20_000 {
        let mut response = all.response(&format!("/a/{number}.ics")).unwrap();
        response
            .properties()
            .found(&dav("getetag"), |xml| xml.text("\"1\""))
            .unwrap();
        response.finish().unwrap();
        highest = highest.max(all.pending());
        if all.pending() >= 16 * 1024 {
            sent += &all.take();
            assert_eq!(all.pending(), 0);
        }
    }
    sent += &all.finish(None).unwrap();
    assert!(highest < 17 * 1024, "{highest}");
    let limits = XmlLimits {
        max_input_bytes: usize::MAX,
        max_elements: usize::MAX,
        ..XmlLimits::default()
    };
    let mut reader = XmlReader::new(sent.as_bytes(), limits).unwrap();
    let mut responses = 0;
    while let Some(event) = reader.next().unwrap() {
        responses +=
            usize::from(matches!(event, XmlEvent::Start(start) if start.name == dav("response")));
    }
    assert_eq!(responses, 20_000);
}

proptest! {
    /// Quoi qu'on y écrive, la réponse se relit, et chaque propriété y est une fois.
    #[test]
    fn a_response_is_always_well_formed(
        resources in prop::collection::vec(
            prop::collection::vec((0..4u8, "\\PC{0,12}", any::<bool>()), 0..6), 0..5,
        ),
        minimal in any::<bool>(),
        cut in 1..200usize,
    ) {
        let mut all = Multistatus::new(&[XmlNamespace::Dav, XmlNamespace::CalDav], minimal).unwrap();
        let mut text = String::new();
        let mut expected = 0;
        for properties in &resources {
            let mut response = all.response("/é/<&>").unwrap();
            let statuses = response.properties();
            for (index, (status, value, foreign)) in properties.iter().enumerate() {
                let space = if *foreign { XmlNamespace::from_uri("urn:x") } else { XmlNamespace::CalDav };
                let name = XmlName::new(space, format!("p{index}"));
                let status = match status {
                    0 => {
                        statuses.found(&name, |xml| xml.text(value)).unwrap();
                        expected += 1;
                        continue;
                    }
                    1 => DavStatus::NotFound,
                    2 => DavStatus::Forbidden,
                    _ => DavStatus::FailedDependency,
                };
                expected += usize::from(!(minimal && status == DavStatus::NotFound));
                statuses.refused(name, status, None);
            }
            response.finish().unwrap();
            if all.pending() > cut {
                text += &all.take();
            }
        }
        text += &all.finish(None).unwrap();
        let root = parse(&text);
        prop_assert_eq!(root.children.len(), resources.len());
        prop_assert_eq!(count_properties(&root), expected);
    }
}

/// Enfants de tous les `prop`.
fn count_properties(value: &XmlValue) -> usize {
    use lyxal_dav::xml::XmlNode::Element;
    let children = value.children.iter().filter_map(|child| match child {
        Element(child) => Some(child),
        _ => None,
    });
    if value.start.name == dav("prop") {
        return children.count();
    }
    children.map(count_properties).sum()
}
