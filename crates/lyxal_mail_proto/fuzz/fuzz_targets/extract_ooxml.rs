// SPDX-License-Identifier: AGPL-3.0-only

//! Parties XML quelconques dans un paquet Office Open XML valide : document Word, classeur
//! (feuille, chaînes partagées, styles), présentation (diapositive), selon le premier octet ;
//! aucun arrêt, bornes tenues.

#![no_main]

#[path = "extract_common.rs"]
mod extract_common;

use extract_common::{rels, zip};
use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::extract::Hints;

fuzz_target!(|data: &[u8]| {
    let Some((&selector, xml)) = data.split_first() else {
        return;
    };
    let archive = match selector % 4 {
        0 => zip(&[
            ("_rels/.rels", &rels("officeDocument", "word/document.xml")),
            ("word/document.xml", xml),
        ]),
        1 => zip(&[
            ("_rels/.rels", &rels("officeDocument", "xl/workbook.xml")),
            ("xl/workbook.xml", br#"<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="F" r:id="rId1"/></sheets></workbook>"#),
            ("xl/_rels/workbook.xml.rels", &rels("worksheet", "worksheets/sheet1.xml")),
            ("xl/worksheets/sheet1.xml", xml),
        ]),
        2 => zip(&[
            ("_rels/.rels", &rels("officeDocument", "xl/workbook.xml")),
            ("xl/workbook.xml", b"<workbook/>"),
            ("xl/_rels/workbook.xml.rels", &rels("sharedStrings", "sharedStrings.xml")),
            ("xl/sharedStrings.xml", xml),
        ]),
        _ => zip(&[
            ("_rels/.rels", &rels("officeDocument", "ppt/presentation.xml")),
            ("ppt/presentation.xml", br#"<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><p:sldIdLst><p:sldId r:id="rId1"/></p:sldIdLst></p:presentation>"#),
            ("ppt/_rels/presentation.xml.rels", &rels("slide", "slides/slide1.xml")),
            ("ppt/slides/slide1.xml", xml),
        ]),
    };
    extract_common::check(&archive, Hints::new());
});
