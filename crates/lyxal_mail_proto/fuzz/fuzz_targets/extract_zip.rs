// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'octets quelconques pris pour une archive (Office Open XML, OpenDocument, EPUB) :
//! répertoire central, membres rangés ou compressés, ZIP64 ; aucun arrêt, bornes tenues.

#![no_main]

#[path = "extract_common.rs"]
mod extract_common;

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::extract::Hints;

fuzz_target!(|data: &[u8]| {
    extract_common::check(data, Hints::new());
    extract_common::check(data, Hints::new().with_file_name("x.epub"));
});
