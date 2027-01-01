// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas réels : ceux du dépôt, ceux du fuzz s'ils sont là, et CalDAVTester à la demande.

use super::check;
use lyxal_dav::{ical::parse_calendar, Limits};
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

/// Agendas lus, et ceux dont les dates ont été comparées.
fn check_files(paths: &[PathBuf]) -> (usize, usize) {
    let (mut read, mut compared) = (0, 0);
    let mut failed = Vec::new();
    for path in paths {
        // Un fuzz en cours remplace ses entrées.
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(parsed) = parse_calendar(&bytes, &Limits::default()) else {
            continue;
        };
        read += 1;
        let result = std::panic::catch_unwind(|| check(&parsed.value));
        if result.is_err() {
            failed.push(path);
        }
        compared += usize::from(result.unwrap_or_default());
    }
    assert!(failed.is_empty(), "{failed:#?}");
    (read, compared)
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn repository_calendars() {
    let (read, compared) = check_files(&files(&root().join("tests/fixtures"), Some("ics")));
    assert!(read >= 12 && compared >= 8, "{read} {compared}");
}

/// Entrées que le fuzz a gardées sur cette machine ; aucune en CI.
#[test]
fn fuzzing_corpus() {
    let corpus = root().join("fuzz/corpus");
    for target in [
        "ical_parse",
        "ical_edit",
        "ical_roundtrip",
        "ical_merge",
        "itip",
        "recur_expand",
        "tz_custom",
    ] {
        let counts = check_files(&files(&corpus.join(target), None));
        println!("{target} : {counts:?}");
    }
}

#[test]
#[ignore = "corpus extérieur : scripts/sources/fetch_sources.sh caldavtester"]
fn caldavtester_calendars() {
    let folder = std::env::var_os("LYXAL_SOURCES")
        .map_or_else(|| root().join("../../.sources"), PathBuf::from);
    let paths = files(&folder.join("caldavtester/Resource"), Some("ics"));
    let counts = check_files(&paths);
    println!("{} fichiers, {counts:?}", paths.len());
    assert!(paths.len() > 1_900, "corpus incomplet");
}
