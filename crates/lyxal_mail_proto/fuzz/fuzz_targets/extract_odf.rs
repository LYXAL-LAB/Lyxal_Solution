// SPDX-License-Identifier: AGPL-3.0-only

//! `content.xml` quelconque dans un paquet OpenDocument (texte, classeur ou présentation selon
//! le premier octet) : aucun arrêt, bornes tenues.

#![no_main]

#[path = "extract_common.rs"]
mod extract_common;

use extract_common::zip;
use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::extract::Hints;

fuzz_target!(|data: &[u8]| {
    let Some((&selector, xml)) = data.split_first() else {
        return;
    };
    let mimetype: &[u8] = match selector % 3 {
        0 => b"application/vnd.oasis.opendocument.text",
        1 => b"application/vnd.oasis.opendocument.spreadsheet",
        _ => b"application/vnd.oasis.opendocument.presentation",
    };
    let archive = zip(&[("mimetype", mimetype), ("content.xml", xml), ("styles.xml", xml)]);
    extract_common::check(&archive, Hints::new());
});
