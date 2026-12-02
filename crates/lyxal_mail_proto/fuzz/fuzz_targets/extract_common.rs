// SPDX-License-Identifier: AGPL-3.0-only

//! Outils communs des cibles `extract_*` : archive ZIP rangée (sans compression) autour d'un
//! contenu donné par le fuzzer, et lecture sous de petites bornes (aucun arrêt attendu, texte et
//! décompression dans les bornes).

// Module inclus par chaque cible : toutes n'en emploient pas toutes les fonctions.
#![allow(dead_code)]

use lyxal_mail_proto::extract::{Extractor, Hints, Limits};

/// Bornes réduites : une bombe s'arrête vite, le fuzzer garde son débit.
pub fn limits() -> Limits {
    Limits {
        max_input_bytes: 4 << 20,
        max_output_bytes: 64 << 10,
        max_entries: 256,
        max_parts: 64,
        max_part_bytes: 1 << 20,
        max_total_bytes: 4 << 20,
        max_rtf_depth: 64,
        max_pdf_objects: 4_096,
    }
}

/// Lit `data` et contrôle les invariants des bornes.
pub fn check(data: &[u8], hints: Hints<'_>) {
    let limits = limits();
    let mut out = String::new();
    match Extractor::new(limits).extract(data, hints, &mut out) {
        Ok(extraction) => {
            assert!(out.len() <= limits.max_output_bytes);
            assert_eq!(extraction.bytes_written, out.len());
            assert!(extraction.bytes_decompressed <= limits.max_total_bytes + (1 << 20));
        }
        Err(failure) => {
            assert!(out.is_empty());
            assert!(failure.bytes_decompressed <= limits.max_total_bytes + (1 << 20));
        }
    }
}

/// Archive ZIP rangée de ces membres (CRC non vérifié par le lecteur : laissé à zéro).
pub fn zip(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in members {
        let offset = out.len() as u32;
        let size = data.len() as u32;
        let mut fields = Vec::new();
        fields.extend_from_slice(&0u16.to_le_bytes());
        fields.extend_from_slice(&0u16.to_le_bytes());
        fields.extend_from_slice(&0u32.to_le_bytes());
        fields.extend_from_slice(&0u32.to_le_bytes());
        fields.extend_from_slice(&size.to_le_bytes());
        fields.extend_from_slice(&size.to_le_bytes());
        fields.extend_from_slice(&(name.len() as u16).to_le_bytes());
        fields.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(b"PK\x03\x04\x14\x00");
        out.extend_from_slice(&fields);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        central.extend_from_slice(b"PK\x01\x02\x14\x00\x14\x00");
        central.extend_from_slice(&fields);
        central.extend_from_slice(&[0; 10]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let start = out.len() as u32;
    let count = members.len() as u16;
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00");
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

/// Relations d'un paquet Office Open XML.
pub fn rels(target_kind: &str, target: &str) -> Vec<u8> {
    format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{target_kind}" Target="{target}"/></Relationships>"#
    )
    .into_bytes()
}
