//! Contrôle des fichiers de connecteurs pour la CI (`scripts/ci/check_connectors.py`), avec le
//! même [`ConnectorChecker`] que l'installation et la publication.
//!
//! * `lyxal-connect-check <fichier>…` : rend, en JSON, le verdict de chaque fichier
//!   (`{ file, ok, id, version, functions, violations: [{ rule, line, detail }] }`) ; l'identifiant
//!   attendu est le nom du fichier sans `.surql`, sauf après `--any-id` (fichiers d'essai nommés
//!   d'après la règle qu'ils éprouvent). Sortie 0 si tous sont acceptés, 1 sinon.
//! * `lyxal-connect-check --core-allowlist` : rend les primitives de `lyxal_core` permises aux
//!   connecteurs, une par ligne (la CI la compare aux sources du Core).

use std::path::Path;
use std::process::ExitCode;

use lyxal_connect::ConnectorChecker;
use serde_json::json;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let checker = ConnectorChecker::new();
    if args.first().map(String::as_str) == Some("--core-allowlist") {
        for name in checker.core_allowlist() {
            println!("{name}");
        }
        return ExitCode::SUCCESS;
    }
    let any_id = args.first().map(String::as_str) == Some("--any-id");
    if any_id {
        args.remove(0);
    }
    if args.is_empty() {
        eprintln!("usage : lyxal-connect-check [--any-id] <fichier.surql>… | --core-allowlist");
        return ExitCode::from(2);
    }
    let mut all_ok = true;
    let mut verdicts = Vec::new();
    for file in &args {
        let path = Path::new(file);
        let expected = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|_| !any_id);
        let verdict = match std::fs::read_to_string(path) {
            Err(error) => {
                all_ok = false;
                json!({ "file": file, "ok": false, "violations": [{ "rule": "io", "line": 0, "detail": error.to_string() }] })
            }
            Ok(source) => match checker.check(&source, expected) {
                Ok(checked) => json!({
                    "file": file, "ok": true, "id": checked.id, "version": checked.version,
                    "functions": checked.functions, "violations": []
                }),
                Err(violations) => {
                    all_ok = false;
                    json!({
                        "file": file, "ok": false,
                        "violations": violations.iter().map(|v| json!({ "rule": v.rule, "line": v.line, "detail": v.detail })).collect::<Vec<_>>()
                    })
                }
            },
        };
        verdicts.push(verdict);
    }
    println!("{}", serde_json::Value::Array(verdicts));
    if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
