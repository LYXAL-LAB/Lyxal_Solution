// SPDX-License-Identifier: AGPL-3.0-only

//! `addressbook-query`, `address-data` et version des fiches (RFC 6352 §8.6, §10.4 et §10.5),
//! demandés au moteur.

mod support;

use std::sync::Arc;
use support::{
    client::{send, Reply},
    memory_store::{MemoryStore, Node, NodeKind},
};

const BOOK: &str = "/dav/alpha/contacts/jean/amis/";
const SPACES: &str = "xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:carddav\"";

fn card(version: &str, content: &str) -> String {
    format!("BEGIN:VCARD\nVERSION:{version}\n{content}END:VCARD\n").replace('\n', "\r\n")
}

fn store() -> Arc<MemoryStore> {
    let store = MemoryStore::paged(2);
    store.add(BOOK, Node::new(NodeKind::AddressBook).named("Amis"));
    let cards = [
        ("a", card("3.0", "UID:1\nFN:Élodie Martin\nN:Martin;Élodie;;;\nEMAIL;TYPE=WORK:elodie@exemple.fr\n")),
        ("b", card("3.0", "UID:2\nFN:Paul Durand\nN:Durand;Paul;;;\nitem1.EMAIL:paul@exemple.org\nitem1.X-ABLabel:Perso\nNOTE:un\\, deux\n")),
        ("c", card("4.0", "UID:urn:uuid:3\nFN:Zoé\nBDAY:--0412\nEMAIL;PREF=1:zoe@exemple.fr\n")),
    ];
    for (name, text) in cards {
        store.add_object(&format!("{BOOK}{name}.vcf"), &text);
    }
    Arc::new(store)
}

fn query(data: &str, filter: &str) -> Reply {
    let body = format!(
        "<C:addressbook-query {SPACES}><D:prop><D:getetag/>{data}</D:prop>{filter}</C:addressbook-query>"
    );
    send(&store(), "REPORT", BOOK, &[("Depth", "1")], &body)
}

/// Noms trouvés, sans extension.
fn found(filter: &str) -> String {
    let reply = query("", &format!("<C:filter{filter}</C:filter>"));
    assert_eq!(reply.status, 207, "{}", reply.body);
    names(&reply)
}

fn names(reply: &Reply) -> String {
    let named = |name: &str| reply.body.contains(&format!("amis/{name}.vcf"));
    ["a", "b", "c"]
        .into_iter()
        .filter(|name| named(name))
        .collect()
}

#[test]
fn a_filter_keeps_the_cards_that_match() {
    let text = |name: &str, attributes: &str, text: &str| {
        format!("<C:prop-filter name=\"{name}\"><C:text-match {attributes}>{text}</C:text-match></C:prop-filter>")
    };
    let cases = [
        (">".to_string(), "abc"),
        // Sans casse, accents compris
        (format!(">{}", text("FN", "", "ÉLODIE")), "a"),
        (format!(">{}", text("fn", "collation=\"i;ascii-casemap\"", "Élodie M")), "a"),
        (format!(">{}", text("FN", "collation=\"i;octet\"", "élodie")), ""),
        (format!(">{}", text("FN", "match-type=\"starts-with\"", "paul")), "b"),
        (format!(">{}", text("FN", "match-type=\"ends-with\"", "zoé")), "c"),
        (format!(">{}", text("FN", "match-type=\"equals\"", "paul")), ""),
        (format!(">{}", text("EMAIL", "", "exemple.fr")), "ac"),
        (format!(">{}", text("item1.EMAIL", "", "exemple")), "b"),
        (format!(">{}", text("NOTE", "", "un, deux")), "b"),
        (format!(">{}", text("FN", "negate-condition=\"yes\"", "paul")), "ac"),
        // `anyof` par défaut
        (format!(">{}{}", text("FN", "", "paul"), text("EMAIL", "", "zoe")), "bc"),
        (format!(" test=\"allof\">{}{}", text("FN", "", "paul"), text("EMAIL", "", "zoe")), ""),
        (">\n<C:prop-filter name=\"BDAY\"/>".to_string(), "c"),
        (">\n<C:prop-filter name=\"NOTE\"><C:is-not-defined/></C:prop-filter>".to_string(), "ac"),
        (">\n<C:prop-filter name=\"EMAIL\"><C:param-filter name=\"TYPE\"><C:text-match>work</C:text-match></C:param-filter></C:prop-filter>".to_string(), "a"),
        (">\n<C:prop-filter name=\"EMAIL\"><C:param-filter name=\"PREF\"><C:is-not-defined/></C:param-filter></C:prop-filter>".to_string(), "ab"),
    ];
    for (filter, expected) in cases {
        assert_eq!(found(&filter), expected, "{filter}");
    }
}

#[test]
fn a_filter_that_is_not_understood_is_refused() {
    let refused = [
        "<C:prop-filter/>",
        "<C:comp-filter name=\"FN\"/>",
        "<C:prop-filter name=\"FN\"><C:is-not-defined/><C:text-match>a</C:text-match></C:prop-filter>",
        "<C:prop-filter name=\"FN\"><C:text-match collation=\"x\">a</C:text-match></C:prop-filter>",
        "<C:prop-filter name=\"FN\"><C:text-match match-type=\"x\">a</C:text-match></C:prop-filter>",
    ];
    for filter in refused {
        let reply = query("", &format!("<C:filter>{filter}</C:filter>"));
        assert_eq!(reply.status, 403, "{filter}");
    }
    assert_eq!(query("", "").status, 400);
    assert_eq!(
        query("<C:address-data version=\"2.1\"/>", "<C:filter/>").status,
        403
    );
}

#[test]
fn a_limit_stops_the_answer_and_says_so() {
    let limited = |count: u32| {
        let reply = query("", &format!("<C:filter><C:prop-filter name=\"FN\"/></C:filter><C:limit><C:nresults>{count}</C:nresults></C:limit>"));
        let short = reply.body.contains("number-of-matches-within-limits");
        assert_eq!(short, reply.body.contains("507"));
        (names(&reply), short)
    };
    assert_eq!(limited(1), ("a".to_string(), true));
    assert_eq!(limited(2), ("ab".to_string(), true));
    assert_eq!(limited(3), ("abc".to_string(), false));
}

#[test]
fn a_card_is_written_in_the_version_asked_for() {
    let all = query("<C:address-data/>", "<C:filter/>").body;
    assert_eq!(all.matches("VERSION:3.0").count(), 3, "{all}");
    let all = query("<C:address-data version=\"4.0\"/>", "<C:filter/>").body;
    assert_eq!(all.matches("VERSION:4.0").count(), 3, "{all}");
    let part = "<C:address-data><C:prop name=\"FN\"/><C:prop name=\"EMAIL\" novalue=\"yes\"/></C:address-data>";
    let part = query(part, "<C:filter><C:prop-filter name=\"BDAY\"/></C:filter>").body;
    let text = "BEGIN:VCARD\nVERSION:3.0\nFN:Zoé\nEMAIL:\nEND:VCARD";
    assert!(
        part.replace("&#13;", "").replace('\r', "").contains(text),
        "{part}"
    );

    let store = store();
    let get = |name: &str, accept: &str| {
        let address = format!("{BOOK}{name}.vcf");
        let reply = send(&store, "GET", &address, &[("Accept", accept)], "");
        let head = send(&store, "HEAD", &address, &[("Accept", accept)], "");
        assert_eq!(reply.header("content-type"), head.header("content-type"));
        let four = reply.body.contains("VERSION:4.0");
        let kind = reply.header("content-type").unwrap();
        assert_eq!(four, kind.contains("version=4.0"), "{kind}");
        four
    };
    for name in ["a", "c"] {
        assert!(!get(name, "*/*"));
        assert!(!get(
            name,
            "text/vcard;version=3.0, text/vcard;version=4.0;q=0.5"
        ));
        assert!(!get(name, "text/vcard;version=4.0;q=0"));
        assert!(get(name, "text/vcard; version=4.0, text/vcard"));
    }
}

#[test]
fn a_whole_address_book_is_one_file() {
    let reply = send(&store(), "GET", BOOK, &[], "");
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.header("content-type"),
        Some("text/vcard; charset=utf-8")
    );
    let name = reply.header("content-disposition").unwrap();
    assert!(
        name.contains("contacts.vcf") && name.contains("Amis.vcf"),
        "{name}"
    );
    assert_eq!(reply.body.matches("BEGIN:VCARD\r\nVERSION:3.0").count(), 3);
    assert!(reply.body.ends_with("END:VCARD\r\n"));
    let head = send(&store(), "HEAD", BOOK, &[], "");
    assert_eq!(head.status, 200);
}
