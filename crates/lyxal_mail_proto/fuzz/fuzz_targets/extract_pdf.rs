// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'un PDF quelconque (signature ajoutée si absente) : aucun arrêt, bornes tenues.

#![no_main]

#[path = "extract_common.rs"]
mod extract_common;

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::extract::Hints;

fuzz_target!(|data: &[u8]| {
    if data.starts_with(b"%PDF-") {
        extract_common::check(data, Hints::new());
    } else {
        let mut pdf = b"%PDF-1.7\n".to_vec();
        pdf.extend_from_slice(data);
        extract_common::check(&pdf, Hints::new());
    }
});
