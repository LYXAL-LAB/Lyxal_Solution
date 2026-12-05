//! Contrôle des paquets de connecteurs pour la CI (`scripts/ci/check_connectors.py`), avec le
//! même [`ConnectorPackage::check`] que l'enregistrement, l'installation et la publication.
//!
//! * `lyxal-connect-check <répertoire>…` : rend, en JSON, le verdict de chaque paquet
//!   (`{ path, ok, id, version, fingerprint, services, operations, functions, violations:
//!   [{ rule, file, line, detail }] }`) ; l'identifiant attendu est le nom du répertoire. Sortie
//!   0 si tous sont acceptés, 1 sinon. Les fichiers de la chaîne de génération à la racine du
//!   répertoire ([`GENERATION_FILES`]) ne font pas partie du paquet et ne sont pas lus.
//! * `lyxal-connect-check --surql <fichier>…` : contrôle de fichiers SurrealQL isolés sur liste
//!   blanche, pour le connecteur `essai` de majeure 0 (fichiers d'essai nommés d'après la règle
//!   qu'ils éprouvent) : `{ path, ok, functions, violations }`.
//! * `lyxal-connect-check --core-allowlist` : rend les primitives de `lyxal_core` permises aux
//!   connecteurs, une par ligne (la CI la compare aux sources du Core).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use lyxal_connect::{ConnectorChecker, ConnectorPackage, Violation, GENERATION_FILES};
use serde_json::{json, Value};

fn violations(found: &[Violation]) -> Vec<Value> {
    found
        .iter()
        .map(|v| json!({ "rule": v.rule, "file": v.file, "line": v.line, "detail": v.detail }))
        .collect()
}

fn io_failure(path: &str, error: &std::io::Error) -> Value {
    json!({ "path": path, "ok": false, "violations": [{ "rule": "io", "file": "", "line": 0, "detail": error.to_string() }] })
}

/// Fichiers d'un répertoire de paquet (chemins relatifs avec `/`), sans les fichiers de génération.
fn read_package(root: &Path) -> std::io::Result<BTreeMap<String, String>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .map_err(|_| std::io::Error::other("chemin hors du paquet"))?
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join("/");
                if GENERATION_FILES.contains(&relative.as_str()) {
                    continue;
                }
                files.insert(relative, std::fs::read_to_string(&path)?);
            }
        }
    }
    Ok(files)
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let checker = ConnectorChecker::new();
    if args.first().map(String::as_str) == Some("--core-allowlist") {
        for name in checker.core_allowlist() {
            println!("{name}");
        }
        return ExitCode::SUCCESS;
    }
    let surql = args.first().map(String::as_str) == Some("--surql");
    if surql {
        args.remove(0);
    }
    if args.is_empty() {
        eprintln!(
            "usage : lyxal-connect-check <répertoire>… | --surql <fichier.surql>… | --core-allowlist"
        );
        return ExitCode::from(2);
    }
    let mut all_ok = true;
    let mut verdicts = Vec::new();
    for path in &args {
        let verdict = if surql {
            match std::fs::read_to_string(path) {
                Err(error) => io_failure(path, &error),
                Ok(source) => match checker.check_functions(&source, "essai", 0) {
                    Ok(functions) => {
                        json!({ "path": path, "ok": true, "functions": functions, "violations": [] })
                    }
                    Err(found) => {
                        json!({ "path": path, "ok": false, "violations": violations(&found) })
                    }
                },
            }
        } else {
            let root = Path::new(path);
            let expected = root.file_name().and_then(|s| s.to_str());
            match read_package(root) {
                Err(error) => io_failure(path, &error),
                Ok(files) => match ConnectorPackage::check(files, expected) {
                    Ok(package) => json!({
                        "path": path, "ok": true, "id": package.id, "version": package.version,
                        "fingerprint": package.fingerprint, "services": package.services,
                        "operations": package.operations.len(), "functions": package.functions,
                        "violations": []
                    }),
                    Err(found) => {
                        json!({ "path": path, "ok": false, "violations": violations(&found) })
                    }
                },
            }
        };
        all_ok &= verdict["ok"] == json!(true);
        verdicts.push(verdict);
    }
    println!("{}", Value::Array(verdicts));
    if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
