//! Liasses des paquets de connecteurs embarqués (décision L46, plan §4.13) : chaque répertoire
//! `connectors/<id>/` devient `$OUT_DIR/connectors/<id>.bundle`, objet JSON `{ <chemin>:
//! <texte> }` des fichiers du paquet compressé (deflate, `miniz_oxide`), inclus par
//! `src/module.rs` (`include_bytes!`). Le contrôle du paquet n'est pas fait ici : il est fait
//! par `ConnectorPackage::check` à l'enregistrement, et par la CI
//! (`scripts/ci/check_connectors.py`). Les fichiers de la chaîne de génération à la racine du
//! répertoire (`GENERATION_FILES` : `generate.toml`, `coverage.md`) ne font pas partie du paquet.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "src/package/generation.rs"]
mod generation;

fn collect(root: &Path, dir: &Path, files: &mut BTreeMap<String, String>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("{} : {error}", dir.display()))
        .map(|entry| entry.expect("entrée de répertoire").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(root, &path, files);
        } else if dir == root
            && path
                .file_name()
                .is_some_and(|name| generation::GENERATION_FILES.iter().any(|g| name == *g))
        {
            continue;
        } else {
            let relative = path
                .strip_prefix(root)
                .expect("chemin du paquet")
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join("/");
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{} : {error}", path.display()));
            files.insert(relative, text);
        }
    }
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let connectors = manifest.join("connectors");
    println!("cargo:rerun-if-changed=connectors");
    println!("cargo:rerun-if-changed=src/package/generation.rs");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("connectors");
    fs::create_dir_all(&out).expect("dossier des liasses");
    let mut dirs: Vec<PathBuf> = fs::read_dir(&connectors)
        .expect("connectors/")
        .map(|entry| entry.expect("entrée").path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let id = dir
            .file_name()
            .expect("nom du paquet")
            .to_string_lossy()
            .to_string();
        let mut files = BTreeMap::new();
        collect(&dir, &dir, &mut files);
        let json = serde_json::to_vec(&files).expect("liasse JSON");
        let bundle = miniz_oxide::deflate::compress_to_vec(&json, 9);
        fs::write(out.join(format!("{id}.bundle")), bundle).expect("écriture de la liasse");
    }
}
