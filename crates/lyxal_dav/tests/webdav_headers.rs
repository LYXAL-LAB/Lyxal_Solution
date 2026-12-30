// SPDX-License-Identifier: AGPL-3.0-only
//
// Cas repris de sabre/dav (commit be1d58d, BSD-3-Clause) : tests/Sabre/DAV/GetIfConditionsTest.php,
// ServerPreconditionsTest.php, HTTPPreferParsingTest.php ; exemples de la RFC 4918 §10.4 et de la
// RFC 6578 §5.

//! En-têtes de WebDAV : adresses, `If`, `ETag`, `Depth`, `Destination`, `Overwrite`, `Prefer`.

use lyxal_dav::webdav::{
    DavHeader, DavHeaders, DavLimit, DavRequestError, Depth, ETag, ETagCondition, ETagOutcome,
    IfState, PathError, Prefer, ResourcePath, ReturnPreference,
};
use proptest::prelude::*;

const SERVER: &str = "dav.example.org";

fn read(headers: &[(&str, &str)]) -> Result<DavHeaders, DavRequestError> {
    let headers = headers
        .iter()
        .map(|(name, value)| (*name, value.as_bytes()));
    DavHeaders::read(headers, SERVER)
}

fn one(name: &str, value: &str) -> DavHeaders {
    read(&[(name, value)]).unwrap_or_else(|error| panic!("{name}: {value} : {error}"))
}

fn refused(name: &str, value: &str, header: DavHeader) {
    let error = read(&[(name, value)]).unwrap_err();
    assert_eq!(error, DavRequestError::Header(header), "{name}: {value}");
}

/// Applique `If` : `states` dit quels états sont vrais, chacun avec l'adresse de sa ressource.
fn holds(value: &str, states: &[(&str, &str)]) -> bool {
    let condition = one("If", value).condition.unwrap();
    condition.holds(|path, state| {
        let path = path.map_or("/request".to_string(), ToString::to_string);
        states.iter().any(|(resource, expected)| {
            *resource == path
                && match state {
                    IfState::Token(token) => token == expected,
                    IfState::ETag(tag) => tag.to_string() == *expected,
                }
        })
    })
}

#[test]
fn if_header_examples_of_the_standard() {
    let lock = "urn:uuid:181d4fae-7d8c-11d0-a765-00a0c91e6bf2";
    let other = "urn:uuid:58f202ac-22cf-11d1-b12d-002035b29092";
    // §10.4.6
    let value = format!("(<{lock}> [\"I am an ETag\"]) ([\"I am another ETag\"])");
    let first = ("/request", lock);
    assert!(holds(&value, &[first, ("/request", "\"I am an ETag\"")]));
    assert!(holds(&value, &[("/request", "\"I am another ETag\"")]));
    assert!(!holds(&value, &[first]));
    // §10.4.7
    let value = format!("(Not <{lock}> <{other}>)");
    assert!(holds(&value, &[("/request", other)]));
    assert!(!holds(&value, &[first, ("/request", other)]));
    assert!(!holds(&value, &[]));
    // §10.4.8
    let value = format!("(<{lock}>) (Not <DAV:no-lock>)");
    assert!(holds(&value, &[]));
    // §10.4.9
    let value = format!("</resource1> (<{lock}> [W/\"A weak ETag\"]) ([\"strong ETag\"])");
    assert!(holds(&value, &[("/resource1", "\"strong ETag\"")]));
    assert!(holds(
        &value,
        &[("/resource1", lock), ("/resource1", "W/\"A weak ETag\"")]
    ));
    assert!(!holds(&value, &[("/request", "\"strong ETag\"")]));
    // §10.4.10
    let value = format!("<https://{SERVER}/specs/> (<{lock}>)");
    assert!(holds(&value, &[("/specs/", lock)]));
    // §10.4.11
    assert!(!holds("</specs/rfc2518.doc> ([\"4217\"])", &[]));
    assert!(holds("</specs/rfc2518.doc> (Not [\"4217\"])", &[]));
    // RFC 6578 §5.1
    let value = "</home/collection/>\t(<http://example.com/ns/sync/12345>)";
    assert!(holds(
        value,
        &[("/home/collection/", "http://example.com/ns/sync/12345")]
    ));
}

#[test]
fn a_tag_applies_to_all_the_lists_that_follow() {
    // sabre/dav, testComplexIf.
    let value = "</node1> (<opaquelocktoken:token1> [\"etag1\"]) (Not <opaquelocktoken:token2>) \
                 ([\"etag2\"]) </node2> (<opaquelocktoken:token3>) (Not <opaquelocktoken:token4>) \
                 ([\"etag3\"])";
    let condition = one("If", value).condition.unwrap();
    let found: Vec<_> = condition
        .states()
        .map(|(path, state)| {
            let state = match state {
                IfState::Token(token) => token.clone(),
                IfState::ETag(tag) => tag.to_string(),
            };
            (path.unwrap().to_string(), state)
        })
        .collect();
    let expected = [
        ("/node1", "opaquelocktoken:token1"),
        ("/node1", "\"etag1\""),
        ("/node1", "opaquelocktoken:token2"),
        ("/node1", "\"etag2\""),
        ("/node2", "opaquelocktoken:token3"),
        ("/node2", "opaquelocktoken:token4"),
        ("/node2", "\"etag3\""),
    ];
    assert_eq!(
        found,
        expected.map(|(path, state)| (path.to_string(), state.to_string()))
    );
}

#[test]
fn a_resource_of_another_server_is_in_no_state() {
    let value = "<http://www.example.com/> (<a:b>)";
    let condition = one("If", value).condition.unwrap();
    assert_eq!(condition.states().count(), 0);
    assert!(!condition.holds(|_, _| true));
    let condition = one("If", "<http://www.example.com/> (Not <a:b>)").condition;
    assert!(condition.unwrap().holds(|_, _| true));
}

#[test]
fn a_malformed_condition_is_never_ignored() {
    for value in [
        "",
        "()",
        "(",
        "(<a:b>",
        "<a:b>",
        "</a>",
        "</a> </b> (<a:b>)",
        // Une étiquette et une liste sans étiquette ne se mêlent pas.
        "(<a:b>) </a> (<a:b>)",
        "</a> (<a:b>) </b>",
        "(Not)",
        "(Not Not <a:b>)",
        "(<sans-schéma>)",
        "(<a: b>)",
        "([etag])",
        "([ \"etag\"])",
        "([\"etag\" ])",
        "(\"etag\")",
        "(<a:b>), (<c:d>)",
        "(<a:b>) x",
        "<../a> (<a:b>)",
    ] {
        refused("If", value, DavHeader::If);
    }
    assert_eq!(
        read(&[("If", "(<a:b>)"), ("if", "(<a:b>)")]),
        Err(DavRequestError::Header(DavHeader::If))
    );
    assert!(one("If", "(not<a:b>[\"c\"])").condition.is_some());
    assert!(one("If", &format!("({})", "<a:b>".repeat(64)))
        .condition
        .is_some());
    assert_eq!(
        read(&[("If", &format!("({})", "<a:b>".repeat(65)))]),
        Err(DavRequestError::TooLarge(DavLimit::Conditions))
    );
}

#[test]
fn etag_conditions_of_sabre_dav() {
    let current = ETag::strong("abc123").unwrap();
    let check = |name: &str, value: &str, exists: bool, read: bool| {
        one(name, value).check_etags(exists, exists.then_some(&current), read)
    };
    use ETagOutcome::{Failed, NotModified, Proceed};
    for (name, value, exists, read, expected) in [
        ("If-Match", "*", true, true, Proceed),
        ("If-Match", "*", false, false, Failed),
        ("If-Match", "\"1234\"", true, true, Failed),
        ("If-Match", "\"abc123\"", true, true, Proceed),
        ("If-Match", "\"abc123\"", false, false, Failed),
        // Evolution.
        ("If-Match", "\\\"abc123\\\"", true, true, Proceed),
        (
            "If-Match",
            "\"hellothere\", \"abc123\"",
            true,
            true,
            Proceed,
        ),
        // Comparaison forte.
        ("If-Match", "W/\"abc123\"", true, false, Failed),
        ("If-None-Match", "*", false, true, Proceed),
        ("If-None-Match", "*", true, false, Failed),
        ("If-None-Match", "*", true, true, NotModified),
        ("If-None-Match", "\"1234\"", true, false, Proceed),
        ("If-None-Match", "\"1234\", \"5678\"", true, false, Proceed),
        ("If-None-Match", "\"abc123\"", true, false, Failed),
        ("If-None-Match", "\"1234\", \"abc123\"", true, false, Failed),
        ("If-None-Match", "\"abc123\"", true, true, NotModified),
        ("If-None-Match", "W/\"abc123\"", true, true, NotModified),
        ("Accept", "*/*", true, true, Proceed),
    ] {
        assert_eq!(
            check(name, value, exists, read),
            expected,
            "{name}: {value}"
        );
    }
    // Une ressource sans `ETag` existe quand même.
    assert_eq!(one("If-Match", "*").check_etags(true, None, false), Proceed);
    assert_eq!(
        one("If-None-Match", "*").check_etags(true, None, false),
        Failed
    );
}

#[test]
fn a_malformed_etag_list_is_refused_and_never_ignored() {
    for value in [
        "",
        ",",
        "1234",
        "\"1234, \"abc123\"",
        "\"a\" \"b\"",
        "\"a\", *",
        "w/\"a\"",
    ] {
        refused("If-Match", value, DavHeader::IfMatch);
        refused("If-None-Match", value, DavHeader::IfNoneMatch);
    }
    let two = read(&[("If-Match", "\"a\""), ("if-match", "\"b\"")]).unwrap();
    let tags = ["a", "b"].map(|tag| ETag::strong(tag).unwrap());
    assert_eq!(two.if_match, Some(ETagCondition::OneOf(tags.to_vec())));
    assert_eq!(ETag::strong("a\"b"), None);
    assert_eq!(ETag::strong("a\r\nb"), None);
}

#[test]
fn depth_overwrite_and_destination() {
    assert_eq!(one("Depth", "0").depth, Some(Depth::Zero));
    assert_eq!(one("Depth", " 1 ").depth, Some(Depth::One));
    assert_eq!(one("Depth", "Infinity").depth, Some(Depth::Infinity));
    for value in ["", "2", "-1", "infinite", "0, 0", "1,noroot"] {
        refused("Depth", value, DavHeader::Depth);
    }
    assert_eq!(
        read(&[("Depth", "0"), ("Depth", "0")]),
        Err(DavRequestError::Header(DavHeader::Depth))
    );
    assert!(one("Accept", "*/*").overwrite);
    assert!(one("Overwrite", "T").overwrite);
    assert!(!one("Overwrite", "F").overwrite);
    refused("Overwrite", "", DavHeader::Overwrite);
    refused("Overwrite", "false", DavHeader::Overwrite);

    for value in [
        "/a/b%20c",
        "https://dav.example.org/a/b%20c",
        "HTTPS://DAV.example.org:443/a/b%20c",
    ] {
        let path = one("Destination", value).destination.unwrap();
        assert!(path.segments().eq(["a", "b c"]), "{value}");
    }
    refused("Destination", "a/b", DavHeader::Destination);
    refused("Destination", "//dav.example.org/a", DavHeader::Destination);
    for value in [
        "https://other.example.org/a",
        "https://dav.example.org:8443/a",
    ] {
        assert_eq!(
            read(&[("Destination", value)]),
            Err(DavRequestError::OtherServer)
        );
    }
    let bytes = [("Destination", &b"/\xff"[..])];
    assert_eq!(
        DavHeaders::read(bytes, SERVER),
        Err(DavRequestError::Header(DavHeader::Destination))
    );
}

#[test]
fn a_guest_may_delete_without_answering() {
    assert!(read(&[]).unwrap().schedule_reply);
    assert!(one("Schedule-Reply", "T").schedule_reply);
    assert!(!one("Schedule-Reply", " f ").schedule_reply);
    refused("Schedule-Reply", "no", DavHeader::ScheduleReply);
}

#[test]
fn preferences() {
    let minimal = Prefer {
        returns: Some(ReturnPreference::Minimal),
        depth_noroot: false,
    };
    for (name, value) in [
        ("Prefer", "return=minimal"),
        ("Prefer", "Return = \"Minimal\""),
        ("Prefer", "return-minimal, strict,lenient"),
        ("Prefer", "wait=10, return=minimal; foo=bar"),
        ("Prefer", "return=minimal, return=representation"),
        ("Brief", "t"),
    ] {
        assert_eq!(one(name, value).prefer, minimal, "{name}: {value}");
    }
    for (name, value) in [
        ("Prefer", "BOOOH"),
        ("Prefer", ""),
        ("Prefer", "return=other"),
        ("Brief", "f"),
    ] {
        assert_eq!(one(name, value).prefer, Prefer::default());
    }
    let both = read(&[
        ("Prefer", "depth-noroot"),
        ("Prefer", "return=representation"),
        ("Brief", "t"),
    ]);
    let expected = Prefer {
        returns: Some(ReturnPreference::Representation),
        depth_noroot: true,
    };
    assert_eq!(both.unwrap().prefer, expected);
}

#[test]
fn addresses_are_compared_decoded_and_written_one_way() {
    for (text, written, collection) in [
        ("/", "/", true),
        ("/dav", "/dav", false),
        ("/dav/", "/dav/", true),
        ("/a%40b/%c3%a9.ics", "/a%40b/%C3%A9.ics", false),
        ("/a@b/é.ics", "/a%40b/%C3%A9.ics", false),
        ("/a%2Bb+c", "/a%2Bb%2Bc", false),
    ] {
        let path = ResourcePath::parse(text).unwrap();
        assert_eq!(path.to_string(), written);
        assert_eq!(path.is_collection(), collection);
    }
    for text in [
        "",
        "a",
        "//",
        "/a//b",
        "/a//",
        "/./a",
        "/a/../b",
        "/a/%2e%2E/b",
        "/a%2Fb",
        "/a%00b",
        "/a%0d%0ab",
        "/a%",
        "/a%4",
        "/a%zz",
        "/a%ff",
        "/a?b",
        "/a#b",
        "*",
    ] {
        assert_eq!(ResourcePath::parse(text), Err(PathError::Invalid), "{text}");
    }
    assert!(ResourcePath::parse(&"/a".repeat(16)).is_ok());
    assert!(ResourcePath::parse(&"/a".repeat(17)).is_err());
    assert!(ResourcePath::parse(&format!("/{}", "a".repeat(4096))).is_err());
    let written = ResourcePath::collection(["dav", "org", "é b"]).unwrap();
    assert_eq!(written.to_string(), "/dav/org/%C3%A9%20b/");
    assert_eq!(ResourcePath::parse(&written.to_string()), Ok(written));
    for segment in ["", ".", "..", "a/b", "a\n"] {
        assert_eq!(ResourcePath::collection(["dav", segment]), None);
    }
    assert_eq!(ResourcePath::collection(["a"; 17]), None);
    let resolve = |text| ResourcePath::resolve(text, "dav.example.org:443");
    assert_eq!(resolve("https://dav.example.org").unwrap().to_string(), "/");
    assert_eq!(resolve(" /a\n").unwrap().to_string(), "/a");
    for text in ["ftp://dav.example.org/", "mailto:a@b", "https:///a?b"] {
        assert!(resolve(text).is_err(), "{text}");
    }
    assert_eq!(
        resolve("https://dav.example.org@evil.example/a"),
        Err(PathError::OtherServer)
    );
}

#[test]
fn debug_writes_no_content() {
    let headers = read(&[
        ("Destination", "/secret/secret"),
        ("If", "</secret> (<secret:secret> [\"secret\"])"),
        ("If-Match", "\"secret\""),
    ]);
    let text = format!("{:?}", headers.unwrap());
    assert!(!text.contains("secret"), "{text}");
}

proptest! {
    #[test]
    fn a_path_is_read_back_from_its_address(
        segments in prop::collection::vec("[^/\\p{Cc}]{1,20}", 1..8),
        slash in any::<bool>(),
    ) {
        prop_assume!(segments.iter().all(|segment| segment != "." && segment != ".."));
        let encoded: Vec<String> = segments
            .iter()
            .map(|segment| segment.bytes().map(|byte| format!("%{byte:02x}")).collect())
            .collect();
        let text = format!("/{}{}", encoded.join("/"), if slash { "/" } else { "" });
        let path = ResourcePath::parse(&text).unwrap();
        prop_assert!(path.segments().eq(segments.iter().map(String::as_str)));
        prop_assert_eq!(path.is_collection(), slash);
        let written = path.to_string();
        prop_assert!(written.is_ascii());
        prop_assert_eq!(ResourcePath::parse(&written), Ok(path));
    }

    #[test]
    fn any_header_is_read_or_refused(
        name in prop::sample::select(vec![
            "Depth", "Destination", "Overwrite", "If", "If-Match", "If-None-Match", "Prefer",
        ]),
        value in "[()<>\\[\\]\"\\\\ ,:/%WNotinfy0-1*=;-]{0,40}",
    ) {
        let _ = read(&[(name, &value)]);
    }
}

/// Une adresse acceptée se relit toujours telle qu'elle est écrite : `%XX` compte dans la borne.
#[test]
fn an_accepted_address_can_be_written_and_read_again() {
    let received = format!("/{}", ":".repeat(1_400));
    assert_eq!(ResourcePath::parse(&received), Err(PathError::Invalid));
    assert!(ResourcePath::collection([":".repeat(1_400).as_str()]).is_none());
    // La plus longue : 4 096 octets écrits, barres comprises.
    let longest = format!("{}aa", ":".repeat(1_364));
    let path = ResourcePath::collection([longest.as_str()]).unwrap();
    assert_eq!(path.to_string().len(), 4 * 1024);
    assert_eq!(ResourcePath::parse(&path.to_string()), Ok(path));
    let longer = format!("{longest}a");
    assert!(ResourcePath::collection([longer.as_str()]).is_none());
    assert!(ResourcePath::parse(&format!("/{longer}/")).is_err());
    assert!(ResourcePath::parse(&format!("/{longer}")).is_ok());
}
