// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'un document XML quelconque : aucun arrêt, et un élément conservé se réécrit et se
//! relit à l'identique.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::xml::{XmlEvent, XmlLimits, XmlReader, XmlValue, XmlWriter};

fn read(text: &[u8]) -> Option<XmlValue> {
    let mut reader = XmlReader::new(text, XmlLimits::default()).ok()?;
    let Ok(Some(XmlEvent::Start(start))) = reader.next() else {
        return None;
    };
    let value = reader.read_value(start).ok()?;
    reader.next().ok()?.is_none().then_some(value)
}

fuzz_target!(|data: &[u8]| {
    if let Ok(mut reader) = XmlReader::new(data, XmlLimits::default()) {
        let _ = reader.next();
        let _ = reader.skip_element();
    }
    if let Some(value) = read(data) {
        let mut writer = XmlWriter::fragment(String::new());
        writer
            .value(&value)
            .expect("élément lu impossible à écrire");
        let text = writer.finish().expect("fragment inachevé");
        // La réécriture ajoute des déclarations : elle peut dépasser les bornes d'un document
        // hostile, jamais changer le contenu.
        if let Some(again) = read(text.as_bytes()) {
            assert_eq!(again, value);
        } else {
            assert!(data.len() > 256, "fragment illisible");
        }
    }
});
