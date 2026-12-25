// SPDX-License-Identifier: AGPL-3.0-only

//! Corpus CalDAVTester (Apache-2.0, jamais versé dans le dépôt), lancé à la demande :
//!
//! ```text
//! scripts/sources/fetch_sources.sh caldavtester
//! cargo test -p lyxal_dav --test ical_corpus -- --ignored --nocapture
//! ```

use lyxal_dav::{
    ical::{check_resource, parse_calendar, CalendarProjection},
    recur::{expand, Window},
    tz::{Zone, ZoneResolver},
    Budget, Limits,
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

/// Remplace les dates relatives du banc d'Apple : `$now.year.1:` (année) et `$now.-3:` (jour).
fn with_dates(text: &str) -> String {
    let today = jiff::civil::date(2026, 6, 15);
    let mut parts = text.split("$now");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (variable, rest) = part.split_once(':').unwrap_or((part, ""));
        let variable = variable.trim_start_matches('.');
        match variable.strip_prefix("year.") {
            Some(years) => out += &(2026 + years.parse::<i32>().unwrap_or(0)).to_string(),
            None => {
                let days = jiff::Span::new().days(variable.parse::<i32>().unwrap_or(0));
                out += &(today + days).strftime("%Y%m%d").to_string();
            }
        }
        out += rest;
    }
    out
}

/// Chaque agenda du corpus est développé sur cent ans, le budget d'une requête lui suffit et ses
/// bornes contiennent tout.
#[test]
#[ignore = "corpus extérieur : scripts/sources/fetch_sources.sh caldavtester"]
fn every_series_fits_the_budget_of_a_request() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.sources/caldavtester/Resource");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let (mut read, mut found, mut most) = (0, 0, 0);
    let mut diagnostics: BTreeMap<String, usize> = BTreeMap::new();
    let mut incomplete = Vec::new();
    for path in &files {
        let input = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
        let Ok(parsed) = parse_calendar(with_dates(&input).as_bytes(), &Limits::default()) else {
            continue;
        };
        let calendar = parsed.value;
        if check_resource(&calendar).is_err() {
            continue;
        }
        read += 1;
        let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
        let window = Window {
            start: Some("1950-01-01T00:00:00Z".parse().unwrap()),
            end: "2050-01-01T00:00:00Z".parse().unwrap(),
        };
        let expansion = expand(&calendar, &window, &zones, &mut Budget::default());
        found += expansion.occurrences.len();
        most = most.max(expansion.occurrences.len());
        if !expansion.complete {
            incomplete.push((path.clone(), expansion.occurrences.len()));
        }
        for diagnostic in expansion.diagnostics {
            *diagnostics
                .entry(format!("{:?}", diagnostic.kind))
                .or_default() += 1;
        }
        let projection = CalendarProjection::of(&calendar, &zones, &mut Budget::default()).unwrap();
        for occurrence in &expansion.occurrences {
            assert!(occurrence.start.timestamp >= projection.bounds.first);
            let last = projection.bounds.last;
            assert!(last.is_none_or(|last| occurrence.end.timestamp <= last));
        }
    }
    println!("{read} ressources, {found} occurrences, {most} au plus ; {diagnostics:#?}");
    for (path, count) in &incomplete {
        println!("incomplet après {count} : {}", path.display());
    }
    // Seules les séries quotidiennes sans fin dépassent 3 000 occurrences en cent ans.
    assert!(incomplete.iter().all(|(_, count)| *count == 3_000));
}
