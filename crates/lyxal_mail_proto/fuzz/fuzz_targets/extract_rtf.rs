// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'un RTF quelconque (en-tête `{\rtf1` ajouté si absent) : aucun arrêt, bornes tenues.

#![no_main]

#[path = "extract_common.rs"]
mod extract_common;

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::extract::Hints;

fuzz_target!(|data: &[u8]| {
    let mut rtf = b"{\\rtf1 ".to_vec();
    rtf.extend_from_slice(data);
    extract_common::check(&rtf, Hints::new());
});
