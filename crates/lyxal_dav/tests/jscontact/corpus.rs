// SPDX-License-Identifier: AGPL-3.0-only

//! Cartes réelles : celles du dépôt, celles du fuzz si elles sont là, et CalDAVTester à la
//! demande.

use super::{card, check, created, object};
use lyxal_dav::{vcard::parse_vcards, Limits};
use std::path::{Path, PathBuf};

fn files(folder: &Path, extension: Option<&str>) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for path in entries.map(|entry| entry.unwrap().path()) {
        if path.is_dir() {
            found.extend(files(&path, extension));
        } else if extension.is_none() || path.extension().and_then(|e| e.to_str()) == extension {
            found.push(path);
        }
    }
    found.sort();
    found
}

fn check_files(paths: &[PathBuf]) -> usize {
    let mut cards = 0;
    for path in paths {
        // Un fuzz en cours remplace ses entrées.
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(parsed) = parse_vcards(&bytes, &Limits::default()) else {
            continue;
        };
        for card in parsed.value {
            cards += 1;
            let result = std::panic::catch_unwind(|| check(&card));
            assert!(result.is_ok(), "{}", path.display());
        }
    }
    cards
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn repository_cards() {
    let cards = check_files(&files(&root().join("tests/fixtures"), Some("vcf")));
    assert!(cards >= 5, "{cards}");
}

/// Une carte moderne s'édite dans son propre texte, sans conversion.
#[test]
fn a_modern_card_keeps_its_text() {
    for text in [
        include_str!("../fixtures/vcard/v4_contact.vcf"),
        include_str!("../fixtures/vcard/apple_contact.vcf"),
    ] {
        assert_eq!(super::view(&card(text)).card().source().as_str(), text);
    }
}

/// Entrées que le fuzz a gardées sur cette machine ; aucune en CI.
#[test]
fn fuzzing_corpus() {
    let corpus = root().join("fuzz/corpus");
    for target in ["vcard_parse", "vcard_convert", "jscontact_read"] {
        let cards = check_files(&files(&corpus.join(target), None));
        println!("{target} : {cards} cartes");
    }
}

#[test]
#[ignore = "corpus extérieur : scripts/sources/fetch_sources.sh caldavtester"]
fn caldavtester_cards() {
    let folder = std::env::var_os("LYXAL_SOURCES")
        .map_or_else(|| root().join("../../.sources"), PathBuf::from);
    let paths = files(&folder.join("caldavtester/Resource"), Some("vcf"));
    let cards = check_files(&paths);
    println!("{} fichiers, {cards} cartes", paths.len());
    assert!(paths.len() > 160, "corpus incomplet");
}

/// Un objet de toutes les propriétés, graine du fuzzing.
#[test]
fn a_full_object() {
    let text = include_str!("../fixtures/jscontact/contact.json");
    let wanted = object(serde_json::from_str(text).unwrap());
    check(&card(&created(&wanted).unwrap()));
}
