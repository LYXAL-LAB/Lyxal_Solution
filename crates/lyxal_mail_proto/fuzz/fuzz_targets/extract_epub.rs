// SPDX-License-Identifier: AGPL-3.0-only

//! Chapitre XHTML quelconque (ou paquet OPF, selon le premier octet) dans un livre EPUB : aucun
//! arrêt, bornes tenues.

#![no_main]

#[path = "extract_common.rs"]
mod extract_common;

use extract_common::zip;
use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::extract::Hints;

const CONTAINER: &[u8] = br#"<container><rootfiles><rootfile full-path="c.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;
const OPF: &[u8] = br#"<package><manifest><item id="a" href="a.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="a"/></spine></package>"#;

fuzz_target!(|data: &[u8]| {
    let Some((&selector, xml)) = data.split_first() else {
        return;
    };
    let (opf, chapter) = if selector % 2 == 0 {
        (OPF, xml)
    } else {
        (xml, &b"<html><body><p>texte</p></body></html>"[..])
    };
    let archive = zip(&[
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("c.opf", opf),
        ("a.xhtml", chapter),
    ]);
    extract_common::check(&archive, Hints::new());
});
