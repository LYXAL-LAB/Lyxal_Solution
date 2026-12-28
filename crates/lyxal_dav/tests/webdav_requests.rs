// SPDX-License-Identifier: AGPL-3.0-only
//
// Cas repris de sabre/dav (commit be1d58d, BSD-3-Clause) : tests/Sabre/DAV/Xml/Request/,
// tests/Sabre/DAVACL/ ; exemples des RFC 4918, 3253, 3744, 5689 et 6578.

//! Corps des requêtes WebDAV.

use lyxal_dav::{
    webdav::{
        parse_mkcol, parse_propfind, parse_proppatch, parse_report, DavHeader, DavLimit, DavLimits,
        DavRequestError, Depth, PropertyChange, PropertyDetail, PropertyQuery, Report,
        RequestedProperty, SyncLevel,
    },
    xml::{XmlErrorKind, XmlName, XmlNamespace},
};

const NAMESPACES: &str = "xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\" \
                          xmlns:V=\"urn:ietf:params:xml:ns:carddav\" xmlns:X=\"urn:x\"";

/// Document dont la racine déclare les espaces de noms.
fn document(root: &str, content: &str) -> String {
    let name = root.split(' ').next().unwrap();
    format!("<?xml version=\"1.0\"?>\n<{root} {NAMESPACES}>{content}</{name}>")
}

fn propfind(content: &str) -> Result<PropertyQuery, DavRequestError> {
    let text = document("D:propfind", content);
    parse_propfind(text.as_bytes(), &DavLimits::default())
}

fn proppatch(content: &str) -> Result<Vec<PropertyChange>, DavRequestError> {
    let text = document("D:propertyupdate", content);
    parse_proppatch(text.as_bytes(), &DavLimits::default())
}

fn report(root: &str, content: &str) -> Result<Report, DavRequestError> {
    parse_report(document(root, content).as_bytes(), &DavLimits::default())
}

fn is_grammar<T: std::fmt::Debug>(result: Result<T, DavRequestError>) -> bool {
    matches!(result, Err(DavRequestError::Grammar { .. }))
}

fn names(properties: &[RequestedProperty]) -> Vec<&str> {
    let names = properties.iter().map(|property| property.name.local());
    names.collect()
}

#[test]
fn propfind_forms() {
    let limits = DavLimits::default();
    assert_eq!(
        parse_propfind(b"", &limits),
        Ok(PropertyQuery::All(Vec::new()))
    );
    assert_eq!(propfind("<D:propname/>"), Ok(PropertyQuery::Names));
    assert_eq!(propfind(" <D:allprop/> "), Ok(PropertyQuery::All(vec![])));
    let query = propfind("<D:include><D:supported-report-set/></D:include><D:allprop/>");
    let Ok(PropertyQuery::All(include)) = query else {
        panic!("{query:?}")
    };
    assert_eq!(names(&include), ["supported-report-set"]);
    // Chaque propriété une fois, dans l'ordre ; le contenu ne compte pas.
    let query = propfind("<D:prop><D:a>x<D:b/></D:a><X:a/><D:a/><D:c/></D:prop>");
    let Ok(PropertyQuery::Named(properties)) = query else {
        panic!("{query:?}")
    };
    assert_eq!(names(&properties), ["a", "a", "c"]);
    assert_eq!(properties[1].name.namespace().uri(), "urn:x");
    assert!(properties.iter().all(|property| property.detail.is_none()));
    assert_eq!(propfind("<D:prop/>"), Ok(PropertyQuery::Named(vec![])));
}

#[test]
fn unknown_elements_are_ignored_as_the_standard_says() {
    // RFC 4918, annexe A.4.
    assert!(is_grammar(propfind("<X:expired-props/>")));
    assert_eq!(
        propfind("<D:propname/><X:leave-out>*boss*</X:leave-out>"),
        Ok(PropertyQuery::Names)
    );
    // Même nom, autre espace.
    assert!(is_grammar(propfind("<X:propname/>")));
}

#[test]
fn illegal_combinations_are_refused() {
    for content in [
        "",
        // RFC 4918, annexe A.3.
        "<D:allprop/><D:propname/>",
        "<D:prop/><D:prop/>",
        "<D:prop/><D:allprop/>",
        "<D:include/>",
        "<D:prop/><D:include/>",
        "<D:allprop/><D:include/><D:include/>",
        "texte<D:allprop/>",
    ] {
        assert!(is_grammar(propfind(content)), "{content}");
    }
    let limits = DavLimits::default();
    let other = document("D:mkcol", "<D:allprop/>");
    assert!(is_grammar(parse_propfind(other.as_bytes(), &limits)));
    let Err(DavRequestError::Xml(error)) = parse_propfind(b"BEGIN:VCALENDAR", &limits) else {
        panic!("pas du XML")
    };
    assert_eq!(error.kind, XmlErrorKind::Malformed);
    let Err(DavRequestError::Grammar { line }) = propfind("\n\n<D:prop/>\n<D:prop/>") else {
        panic!("deux `prop`")
    };
    assert_eq!(line, 5);
}

#[test]
fn the_detail_of_a_calendar_or_a_card_is_kept() {
    let query = propfind(
        "<D:prop><C:calendar-data><C:expand start=\"20260101T000000Z\" end=\"20260201T000000Z\"/></C:calendar-data>\
         <V:address-data version=\"4.0\"/></D:prop>",
    );
    let Ok(PropertyQuery::Named(properties)) = query else {
        panic!("{query:?}")
    };
    let details: Vec<_> = properties
        .iter()
        .map(|property| property.detail.as_ref().unwrap())
        .collect();
    let [PropertyDetail::Calendar(_), PropertyDetail::Address(card)] = details[..] else {
        panic!("{details:?}")
    };
    let version = card.start.attribute(&XmlNamespace::None, "version");
    assert_eq!(version, Some("4.0"));
}

#[test]
fn proppatch_keeps_the_order_and_the_values() {
    // sabre/dav, PropPatchTest.
    let changes = proppatch(
        "<D:set><D:prop xml:lang=\"fr\"><D:displayname>Bonjour</D:displayname></D:prop></D:set>
         <D:remove><D:prop><D:delete-me/></D:prop></D:remove>
         <D:set><D:prop><D:some-url><D:href>/foo/bar</D:href></D:some-url></D:prop></D:set>",
    )
    .unwrap();
    let [PropertyChange::Set(name), PropertyChange::Remove(removed), PropertyChange::Set(url)] =
        changes.as_slice()
    else {
        panic!("{changes:?}")
    };
    assert_eq!(
        (name.text().as_ref(), name.language()),
        ("Bonjour", Some("fr"))
    );
    assert_eq!(*removed, XmlName::new(XmlNamespace::Dav, "delete-me"));
    assert_eq!(url.children.len(), 1);
    assert_eq!(proppatch("<D:set><D:prop/></D:set>"), Ok(vec![]));
    for content in [
        "",
        "<X:set/>",
        "<D:set/>",
        "<D:remove/>",
        "<D:set><D:prop/><D:prop/></D:set>",
        "<D:prop/>",
    ] {
        assert!(is_grammar(proppatch(content)), "{content}");
    }
}

#[test]
fn mkcol_properties() {
    let limits = DavLimits::default();
    assert_eq!(parse_mkcol(b"", &limits), Ok(vec![]));
    // RFC 5689 §3.5.
    let text = document(
        "D:mkcol",
        "<D:set><D:prop><D:resourcetype><D:collection/><C:calendar/></D:resourcetype>\
         <D:displayname>Essai</D:displayname></D:prop></D:set>",
    );
    let properties = parse_mkcol(text.as_bytes(), &limits).unwrap();
    assert_eq!(properties.len(), 2);
    assert_eq!(properties[0].children.len(), 2);
    for text in [document("D:mkcol", ""), document("D:propfind", "<D:set/>")] {
        assert!(is_grammar(parse_mkcol(text.as_bytes(), &limits)));
    }
}

#[test]
fn sync_collection() {
    // sabre/dav, SyncCollectionTest.
    let read = |content: &str| report("D:sync-collection", content);
    let sync = |content: &str| match read(content) {
        Ok(Report::SyncCollection(sync)) => sync,
        other => panic!("{other:?}"),
    };
    let first = sync(
        "<D:sync-token/><D:sync-level>1</D:sync-level><D:prop><D:foo/></D:prop>
         <D:limit><D:nresults>5</D:nresults></D:limit>",
    );
    assert_eq!((first.token.clone(), first.limit), (None, Some(5)));
    assert_eq!(names(&first.properties), ["foo"]);
    assert_eq!(first.level(None), Ok(SyncLevel::One));
    assert_eq!(first.level(Some(Depth::Zero)), Ok(SyncLevel::One));
    // Thunderbird écrit les deux
    assert_eq!(first.level(Some(Depth::One)), Ok(SyncLevel::One));
    let next = sync("<D:sync-token> urn:x:1 </D:sync-token><D:prop/><D:limit><D:nresults>99999999999</D:nresults></D:limit>");
    assert_eq!(next.token.as_deref(), Some("urn:x:1"));
    assert_eq!(next.limit, Some(u32::MAX));
    // Vieux logiciel : la portée est dans `Depth`.
    assert_eq!(next.level(Some(Depth::One)), Ok(SyncLevel::One));
    assert_eq!(next.level(Some(Depth::Infinity)), Ok(SyncLevel::Infinite));
    let depth = Err(DavRequestError::Header(DavHeader::Depth));
    assert_eq!(next.level(None), depth);
    for level in ["infinite", "infinity"] {
        let all = sync(&format!(
            "<D:sync-token/><D:sync-level>{level}</D:sync-level><D:prop/>"
        ));
        assert_eq!(all.level(None), Ok(SyncLevel::Infinite));
    }
    for content in [
        "<D:sync-token/>",
        "<D:prop/>",
        "<D:sync-token/><D:sync-level>2</D:sync-level><D:prop/>",
        "<D:sync-token/><D:sync-token/><D:prop/>",
        "<D:sync-token/><D:prop/><D:limit/>",
        "<D:sync-token/><D:prop/><D:limit><D:nresults>0</D:nresults></D:limit>",
        "<D:sync-token/><D:prop/><D:limit><D:nresults>-1</D:nresults></D:limit>",
    ] {
        assert!(is_grammar(read(content)), "{content}");
    }
}

#[test]
fn multiget() {
    let content = "<D:prop><D:getetag/></D:prop><D:href>/a.ics</D:href><D:href>
         https://dav.example.org/b%20c.ics </D:href><D:href></D:href>";
    let Ok(Report::CalendarMultiget(calendar)) = report("C:calendar-multiget", content) else {
        panic!()
    };
    assert_eq!(
        calendar.addresses,
        ["/a.ics", "https://dav.example.org/b%20c.ics", ""]
    );
    let read = report("V:addressbook-multiget", "<D:href>/a.vcf</D:href>");
    let Ok(Report::AddressbookMultiget(cards)) = read else {
        panic!("{read:?}")
    };
    assert_eq!(cards.properties, PropertyQuery::All(vec![]));
    assert!(is_grammar(report("C:calendar-multiget", "<D:prop/>")));
}

#[test]
fn expand_property() {
    // RFC 3253 §3.8.1.
    let content = "<D:property name=\"version-history\"><D:property name=\"version-set\">\
         <D:property name=\"creator-displayname\"/><D:property name=\"activity-set\"/>\
         </D:property></D:property><D:property name=\"b\" namespace=\"urn:x\"/>";
    let Ok(Report::ExpandProperty(tree)) = report("D:expand-property", content) else {
        panic!()
    };
    assert_eq!(tree.len(), 2);
    assert_eq!(tree[1].name.namespace().uri(), "urn:x");
    let set = &tree[0].nested[0];
    assert_eq!(set.name, XmlName::new(XmlNamespace::Dav, "version-set"));
    let nested: Vec<_> = set.nested.iter().map(|p| p.name.local()).collect();
    assert_eq!(nested, ["creator-displayname", "activity-set"]);
    for content in ["<D:property/>", "<D:property name=\"a b\"/>"] {
        assert!(is_grammar(report("D:expand-property", content)));
    }
    let nested = |depth: usize| {
        let open = "<D:property name=\"a\">".repeat(depth);
        let close = "</D:property>".repeat(depth);
        report("D:expand-property", &format!("{open}{close}"))
    };
    assert!(nested(4).is_ok());
    assert_eq!(
        nested(5),
        Err(DavRequestError::TooLarge(DavLimit::Expansion))
    );
}

#[test]
fn principal_reports() {
    let search = "<D:property-search><D:prop><D:displayname/><X:title/></D:prop>\
         <D:match>doE</D:match></D:property-search><D:prop><D:displayname/></D:prop>\
         <D:apply-to-principal-collection-set/>";
    let Ok(Report::PrincipalSearch(all)) = report("D:principal-property-search", search) else {
        panic!()
    };
    assert!(!all.any && all.everywhere);
    assert_eq!(all.criteria[0].text, "doE");
    assert_eq!(all.criteria[0].properties.len(), 2);
    let any = report("D:principal-property-search test=\"anyof\"", search);
    assert!(matches!(any, Ok(Report::PrincipalSearch(any)) if any.any));
    for (root, content) in [
        ("D:principal-property-search test=\"one\"", search),
        ("D:principal-property-search", "<D:prop/>"),
        (
            "D:principal-property-search",
            "<D:property-search><D:match>a</D:match></D:property-search>",
        ),
        (
            "D:principal-property-search",
            "<D:property-search><D:prop/><D:match>a</D:match></D:property-search>",
        ),
        ("D:principal-match", "<D:prop/>"),
        ("D:principal-match", "<D:self/><D:self/>"),
        ("D:principal-match", "<D:principal-property/>"),
        (
            "D:principal-match",
            "<D:principal-property><D:a/><D:b/></D:principal-property>",
        ),
        ("D:acl-principal-prop-set", ""),
    ] {
        assert!(is_grammar(report(root, content)), "{root} {content}");
    }
    let owner = "<D:principal-property><D:owner/></D:principal-property>";
    let Ok(Report::PrincipalMatch(owner)) = report("D:principal-match", owner) else {
        panic!()
    };
    assert_eq!(
        owner.property,
        Some(XmlName::new(XmlNamespace::Dav, "owner"))
    );
    let own = report("D:principal-match", "<D:self/>");
    assert!(matches!(own, Ok(Report::PrincipalMatch(own)) if own.property.is_none()));
    assert_eq!(
        report("D:principal-search-property-set", ""),
        Ok(Report::PrincipalSearchProperties)
    );
    let set = report("D:acl-principal-prop-set", "<D:prop><D:a/></D:prop>");
    assert!(matches!(set, Ok(Report::AclPrincipals(p)) if names(&p) == ["a"]));
    // Un rapport inconnu est reconnu comme tel, pas comme une requête mal formée.
    assert_eq!(report("D:version-tree", "<D:a/>"), Ok(Report::Unknown));
    assert_eq!(report("X:sync-collection", ""), Ok(Report::Unknown));
}

#[test]
fn bounds_are_applied_while_reading() {
    let many = |count: usize| -> String { (0..count).map(|n| format!("<X:p{n}/>")).collect() };
    assert!(propfind(&format!("<D:prop>{}</D:prop>", many(256))).is_ok());
    let too_many = Err(DavRequestError::TooLarge(DavLimit::Properties));
    // La borne arrête la lecture : le reste, mal formé, n'est pas atteint.
    let content = format!("<D:prop>{}<", many(257));
    assert_eq!(propfind(&content), too_many);
    // Répétées, imbriquées ou réparties, elles comptent toutes.
    let repeated = "<D:a/>".repeat(257);
    assert_eq!(propfind(&format!("<D:prop>{repeated}</D:prop>")), too_many);
    let set = format!("<D:set><D:prop>{}</D:prop></D:set>", many(129));
    assert_eq!(
        proppatch(&set.repeat(2)),
        Err(DavRequestError::TooLarge(DavLimit::Properties))
    );
    let wide = "<D:property name=\"a\"/>".repeat(257);
    assert_eq!(
        report("D:expand-property", &wide),
        Err(DavRequestError::TooLarge(DavLimit::Properties))
    );
    let addresses = |count| report("C:calendar-multiget", &"<D:href>/a</D:href>".repeat(count));
    assert!(addresses(5_000).is_ok());
    assert_eq!(
        addresses(5_001),
        Err(DavRequestError::TooLarge(DavLimit::Addresses))
    );
    // Autant à rendre par membre : les éléments inconnus ne coûtent que la lecture.
    assert!(propfind(&format!("<D:propname/>{}", many(19_000))).is_ok());
}

#[test]
fn memory_to_reserve() {
    let limits = DavLimits::default();
    assert_eq!(limits.memory_for(0), 0);
    assert_eq!(limits.memory_for(2_000), 96_000);
    assert_eq!(limits.memory_for(1024 * 1024), 20 * 1024 * 1024);
    assert_eq!(limits.memory_for(usize::MAX), 20 * 1024 * 1024);
}

#[test]
fn errors_and_debug_write_no_content() {
    let error = propfind("<D:prop>secret</D:prop>").unwrap_err();
    assert!(!format!("{error:?} {error}").contains("secret"));
    let reports = [
        report(
            "D:sync-collection",
            "<D:sync-token>secret</D:sync-token><D:prop><X:secret/></D:prop>",
        ),
        report("C:calendar-multiget", "<D:href>secret</D:href>"),
        report(
            "D:principal-property-search",
            "<D:property-search><D:prop><D:a/></D:prop><D:match>secret</D:match></D:property-search>",
        ),
    ];
    let changes =
        proppatch("<D:set><D:prop><X:secret a=\"secret\">secret</X:secret></D:prop></D:set>");
    let text = format!("{reports:?} {changes:?}");
    assert!(!text.contains("secret"), "{text}");
}
