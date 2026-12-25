// SPDX-License-Identifier: AGPL-3.0-only

//! Corpus CalDAVTester (Apache-2.0, jamais versé dans le dépôt), lancé à la demande :
//!
//! ```text
//! scripts/sources/fetch_sources.sh caldavtester
//! cargo test -p lyxal_dav --test ical_corpus -- --ignored --nocapture
//! ```

use lyxal_dav::{ical::parse_calendar, Limits};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

fn collect(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "ics") {
            files.push(path);
        }
    }
}

#[test]
#[ignore = "corpus extérieur : scripts/sources/fetch_sources.sh caldavtester"]
fn every_file_is_read_and_rendered_byte_for_byte() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.sources/caldavtester/Resource");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let mut refused = Vec::new();
    let mut diagnostics: BTreeMap<String, usize> = BTreeMap::new();
    for path in &files {
        let input = std::fs::read(path).unwrap();
        match parse_calendar(&input, &Limits::default()) {
            Ok(parsed) => {
                assert_eq!(parsed.value.source().as_str().as_bytes(), input);
                for diagnostic in parsed.diagnostics {
                    *diagnostics
                        .entry(format!("{:?}", diagnostic.kind))
                        .or_default() += 1;
                }
            }
            Err(error) => refused.push((path.strip_prefix(&root).unwrap().to_owned(), error)),
        }
    }
    println!("{} fichiers, {} refusés", files.len(), refused.len());
    for (path, error) in &refused {
        println!("  {} : {error}", path.display());
    }
    println!("{diagnostics:#?}");
    assert!(files.len() > 1_900, "corpus incomplet");
}
