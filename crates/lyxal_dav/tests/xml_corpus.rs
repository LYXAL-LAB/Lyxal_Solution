// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'un corpus extérieur, lancée à la demande : écrit chaque fichier `.xml` lu ou refusé,
//! et contrôle qu'un document lu se réécrit et se relit à l'identique.
//!
//! ```text
//! LYXAL_DAV_CORPUS=<répertoire> cargo test -p lyxal_dav --test xml_corpus -- --ignored --nocapture
//! ```

use lyxal_dav::xml::{XmlError, XmlEvent, XmlLimits, XmlReader, XmlValue, XmlWriter};
use std::{fs, path::PathBuf};

fn read(text: &[u8]) -> Result<XmlValue, XmlError> {
    let mut reader = XmlReader::new(text, XmlLimits::default())?;
    let Some(XmlEvent::Start(start)) = reader.next()? else {
        panic!("un document accepté commence par sa racine");
    };
    let value = reader.read_value(start)?;
    assert_eq!(reader.next()?, None);
    Ok(value)
}

#[test]
#[ignore = "corpus extérieur"]
fn a_corpus_is_read_and_written_back() {
    let root = std::env::var_os("LYXAL_DAV_CORPUS").expect("LYXAL_DAV_CORPUS");
    let mut folders = vec![PathBuf::from(root)];
    let (mut accepted, mut refused) = (0, 0);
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
            match read(&fs::read(&path).unwrap()) {
                Ok(value) => {
                    let mut writer = XmlWriter::fragment(String::new());
                    writer.value(&value).unwrap();
                    let text = writer.finish().unwrap();
                    assert_eq!(read(text.as_bytes()), Ok(value), "{}", path.display());
                    println!("lu\t{}", path.display());
                    accepted += 1;
                }
                Err(error) => {
                    println!("refusé\t{}\t{:?}", path.display(), error.kind);
                    refused += 1;
                }
            }
        }
    }
    println!("{accepted} documents lus, {refused} refusés");
    assert!(accepted > 0);
}
