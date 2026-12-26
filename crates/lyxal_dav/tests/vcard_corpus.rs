// SPDX-License-Identifier: AGPL-3.0-only

//! Cartes de CalDAVTester (Apache-2.0, jamais versé dans le dépôt), lues à la demande :
//!
//! ```text
//! scripts/sources/fetch_sources.sh caldavtester
//! cargo test -p lyxal_dav --test vcard_corpus -- --ignored --nocapture
//! ```

use lyxal_dav::{
    vcard::{parse_vcards, VcardVersion},
    Limits,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

fn collect(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "vcf") {
            files.push(path);
        }
    }
}

#[test]
#[ignore = "corpus extérieur : scripts/sources/fetch_sources.sh caldavtester"]
fn every_card_is_read_and_converted_both_ways() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.sources/caldavtester/Resource");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let limits = Limits::default();
    let mut cards = 0;
    let mut diagnostics: BTreeMap<String, usize> = BTreeMap::new();
    for path in &files {
        let name = path.strip_prefix(&root).unwrap().display();
        let parsed = match parse_vcards(&std::fs::read(path).unwrap(), &limits) {
            Ok(parsed) => parsed,
            Err(error) => {
                println!("refusé, {name} : {error}");
                continue;
            }
        };
        for diagnostic in parsed.diagnostics {
            let kind = format!("{:?}", diagnostic.kind);
            *diagnostics.entry(kind).or_default() += 1;
        }
        for card in parsed.value {
            cards += 1;
            assert!(!card.projection().display_name.is_empty(), "{name}");
            for version in [VcardVersion::V3, VcardVersion::V4] {
                let text = card.render(version);
                let again = parse_vcards(text.as_bytes(), &limits).unwrap();
                assert_eq!(again.value.len(), 1, "{name}");
                let (one, other) = (card.projection(), again.value[0].projection());
                assert_eq!(one, other, "{name}");
            }
        }
    }
    println!(
        "{} fichiers, {cards} cartes ; {diagnostics:#?}",
        files.len()
    );
    assert!(files.len() > 160, "corpus incomplet");
}
