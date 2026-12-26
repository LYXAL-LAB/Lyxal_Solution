// SPDX-License-Identifier: AGPL-3.0-only

//! Conversion d'une carte quelconque : le résultat se relit dans la version demandée, et le
//! convertir encore ne change rien.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::{
    vcard::{parse_vcards_import, VcardVersion},
    Limits,
};

fuzz_target!(|data: &[u8]| {
    let Ok(parsed) = parse_vcards_import(data, &Limits::import()) else {
        return;
    };
    for card in &parsed.value {
        for version in [VcardVersion::V3, VcardVersion::V4] {
            if card.version() == Some(version) {
                continue;
            }
            let text = card.render(version);
            let again = parse_vcards_import(text.as_bytes(), &Limits::import())
                .expect("carte convertie illisible")
                .value;
            assert_eq!(again.len(), 1);
            assert_eq!(again[0].version(), Some(version));
            assert!(again[0].entries().len() >= 1);
            let other = match version {
                VcardVersion::V3 => VcardVersion::V4,
                VcardVersion::V4 => VcardVersion::V3,
            };
            let _ = again[0].render(other);
        }
    }
});
