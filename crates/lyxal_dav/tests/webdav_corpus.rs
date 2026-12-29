// SPDX-License-Identifier: AGPL-3.0-only

//! Requêtes WebDAV d'un corpus extérieur (CalDAVTester), lancées à la demande : chaque `.xml` dont
//! la racine est une requête lue par ce crate doit l'être ; les refus sont écrits.
//!
//! ```text
//! LYXAL_DAV_CORPUS=<répertoire> cargo test -p lyxal_dav --test webdav_corpus -- --ignored --nocapture
//! ```

use lyxal_dav::{
    webdav::{
        parse_mkcalendar, parse_mkcol, parse_propfind, parse_proppatch, parse_report, DavLimits,
        DavRequestError, Report,
    },
    xml::{XmlEvent, XmlLimits, XmlReader},
};
use std::{collections::BTreeMap, fs, path::PathBuf};

fn read(body: &[u8]) -> Option<(String, Result<(), DavRequestError>)> {
    let limits = DavLimits::default();
    let mut reader = XmlReader::new(body, XmlLimits::default()).ok()?;
    let Ok(Some(XmlEvent::Start(root))) = reader.next() else {
        return None;
    };
    let result = match root.name.local() {
        "propfind" => parse_propfind(body, &limits).map(drop),
        "propertyupdate" => parse_proppatch(body, &limits).map(drop),
        "mkcalendar" => parse_mkcalendar(body, &limits).map(drop),
        "mkcol" => parse_mkcol(body, &limits).map(drop),
        _ => match parse_report(body, &limits) {
            Ok(Report::Unknown) => return None,
            other => other.map(drop),
        },
    };
    Some((root.name.local().to_string(), result))
}

#[test]
#[ignore = "corpus extérieur"]
fn requests_of_a_corpus() {
    let root = std::env::var_os("LYXAL_DAV_CORPUS").expect("LYXAL_DAV_CORPUS");
    let mut folders = vec![PathBuf::from(root)];
    let mut found: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "xml") {
                continue;
            }
            let Some((name, result)) = read(&fs::read(&path).unwrap()) else {
                continue;
            };
            let counts = found.entry(name).or_default();
            match result {
                Ok(()) => counts.0 += 1,
                Err(error) => {
                    counts.1 += 1;
                    println!("refusé\t{}\t{error:?}", path.display());
                }
            }
        }
    }
    for (name, (accepted, refused)) in &found {
        println!("{name} : {accepted} lues, {refused} refusées");
    }
    assert!(!found.is_empty());
}
