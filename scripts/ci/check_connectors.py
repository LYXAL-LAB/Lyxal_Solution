"""Contrôle des paquets de connecteurs de lyxal_connect (décisions L29, L33 à L35).

Le contrôle lui-même vit à un seul endroit, en Rust (`ConnectorPackage`, `ConnectorChecker`) :
ce script lance le binaire `lyxal-connect-check` et vérifie que

1. chaque paquet `crates/lyxal_connect/connectors/<id>/` est accepté (disposition des fichiers,
   JSON fermé, déclarations des opérations, fonctions propres sur liste blanche), ainsi que le
   brouillon écrit par `scripts/connect/openapi_draft.py` depuis chaque description de
   `crates/lyxal_connect/tests/fixtures/openapi/` (le générateur reste dans le format) ;
2. chaque fichier SurrealQL de `crates/lyxal_connect/tests/fixtures/connectors_refused/` est
   refusé avec la règle annoncée par sa ligne `-- refus attendu : <règle>` ;
3. chaque fichier de `crates/lyxal_connect/tests/fixtures/connectors_accepted/` est accepté
   (mots-clés cachés dans une chaîne, un commentaire ou une clé d'objet) ;
3 bis. chaque paquet de `crates/lyxal_connect/tests/fixtures/packages_refused/<id>/` est refusé
   avec la règle annoncée par une ligne `-- refus attendu : <règle>` de l'un de ses fichiers
   SurrealQL (règles du paquet entier, comme un appel croisé entre deux fichiers) ;
4. la liste des primitives de `lyxal_core` permises aux connecteurs (`core_allowlist.txt`) est
   exactement celle des fonctions pures du Core (ni lecture ni écriture de table, ni fonction de
   réseau, d'enregistrement, de session ou de recherche, n'appelant que des fonctions pures).
   Une fonction qui fabrique ou désigne un enregistrement n'est pas pure : `type::record`,
   `type::thing`, `type::table`, `type::field(s)`, `type::file`, conversion `<record>`, type
   `record` d'un paramètre ou du retour, identifiant littéral `table:clé`, `r"…"`, `⟨…⟩`,
   parcours de graphe ; l'accès à un champ d'un enregistrement lit la ligne en base.
"""

import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONNECT = ROOT / "crates" / "lyxal_connect"
CORE = ROOT / "crates" / "lyxal_core" / "functions"
EXPECTED = re.compile(r"^--\s*refus attendu\s*:\s*([a-z_]+)\s*$", re.M)

DEF = re.compile(r"DEFINE\s+FUNCTION\s+OVERWRITE\s+fn::([a-z0-9_]+)\s*\(", re.I)
NOISE = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|--[^\n]*|//[^\n]*|/\*.*?\*/', re.S)
IMPURE = re.compile(
    r"(?<![:$.])\b(SELECT|FROM|CREATE|UPDATE|UPSERT|DELETE|INSERT|RELATE|DEFINE|REMOVE|ALTER|LIVE|KILL|SLEEP|INFO|SHOW)\b"
    r"|\b(record|http|session|search|sleep)::|\$(auth|session|token|access)\b|->|<-|\bsleep\s*\(|\bcount\s*\(",
    re.I,
)
# Enregistrements : fabrication, conversion, type (signature comprise), `⟨…⟩`, `r"…"`
RECORD = re.compile(
    r"\btype::(record|thing|table|field|fields|file)\b"
    r"|(?<![.$\w:])(record|thing)\b(?!\s*:(?!:))"
    r"|⟨|RECORD_STRING",
    re.I,
)
# Chaîne d'enregistrement ou de fichier (`r"…"`, `f"…"`) : marquée avant d'écarter les chaînes
RECORD_STRING = re.compile(r"(?<![\w])[rf](?=[\"'])")
# `table:clé` collé ; une clé d'objet (`{ clé:valeur`, `, clé:valeur`) n'en est pas un
LITERAL = re.compile(r"(?<![\w:$.])[A-Za-z_]\w*:(?![:\s])(?:⟨|[\w\[{(`])")
CALL = re.compile(r"fn::([a-z0-9_]+)\s*\(")


def record_literal(chunk: str) -> bool:
    """Identifiant d'enregistrement littéral hors position de clé d'objet."""
    return any(
        not chunk[:match.start()].rstrip().endswith(("{", ","))
        for match in LITERAL.finditer(chunk)
    )


def core_pure() -> list[str]:
    """Fonctions pures de lyxal_core permises aux connecteurs (validation, sanitize, utils)."""
    bodies = {}
    signatures = {}
    for domain in ("validations", "sanitize", "utils", "security"):
        for file in (CORE / domain / "functions").rglob("*.surql"):
            text = file.read_text()
            definitions = list(DEF.finditer(text))
            for i, match in enumerate(definitions):
                end = definitions[i + 1].start() if i + 1 < len(definitions) else len(text)
                chunk = text[match.end():end]
                body = chunk[chunk.index("{"):]
                bodies[match.group(1)] = NOISE.sub(" ", body)
                signatures[match.group(1)] = NOISE.sub(" ", RECORD_STRING.sub(" RECORD_STRING ", chunk))
    impure = {name for name, body in bodies.items() if IMPURE.search(body)}
    impure |= {name for name, chunk in signatures.items() if RECORD.search(chunk) or record_literal(chunk)}
    changed = True
    while changed:
        changed = False
        for name, body in bodies.items():
            if name in impure:
                continue
            if any(c not in bodies or c in impure for c in CALL.findall(body) if c not in ("result_ok", "error_result")):
                impure.add(name)
                changed = True
    return sorted(n for n in bodies if n not in impure and n.split("_")[0] in ("validation", "sanitize", "utils"))


def checker(arguments: list[str]) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["cargo", "run", "--quiet", "-p", "lyxal_connect", "--bin", "lyxal-connect-check", "--", *arguments],
        cwd=ROOT, capture_output=True, text=True,
    )


def drafts(directory: Path) -> list[Path]:
    """Paquets brouillons écrits par openapi_draft.py depuis les descriptions OpenAPI d'essai."""
    written = []
    for description in sorted((CONNECT / "tests" / "fixtures" / "openapi").glob("*.json")):
        target = directory / description.stem
        subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "connect" / "openapi_draft.py"), str(description),
             "--id", description.stem, "-o", str(target)],
            check=True,
        )
        written.append(target)
    return written


def main() -> int:
    with tempfile.TemporaryDirectory() as directory:
        return check(drafts(Path(directory)))


def check(generated: list[Path]) -> int:
    failures: list[str] = []
    connectors = sorted(d for d in (CONNECT / "connectors").iterdir() if d.is_dir()) + generated
    refused = sorted((CONNECT / "tests" / "fixtures" / "connectors_refused").glob("*.surql"))
    accepted = sorted((CONNECT / "tests" / "fixtures" / "connectors_accepted").glob("*.surql"))
    packages_refused = sorted(d for d in (CONNECT / "tests" / "fixtures" / "packages_refused").iterdir() if d.is_dir())
    verdicts = {}
    # Paquets : identifiant attendu = nom du répertoire ; fichiers d'essai : fonctions du
    # connecteur « essai », nommés d'après la règle qu'ils éprouvent
    for arguments in ([str(f) for f in connectors + packages_refused], ["--surql", *[str(f) for f in refused + accepted]]):
        run = checker(arguments)
        if run.returncode not in (0, 1) or not run.stdout.strip():
            print(run.stderr[-3000:])
            print("::error::lyxal-connect-check n'a pas pu s'exécuter")
            return 1
        verdicts |= {Path(v["path"]).resolve(): v for v in json.loads(run.stdout)}
    for file in connectors + accepted:
        verdict = verdicts[file.resolve()]
        if not verdict["ok"]:
            label = file.relative_to(ROOT) if file.is_relative_to(ROOT) else f"brouillon OpenAPI {file.name}"
            failures.append(f"{label} : refusé {verdict['violations']}")
    for file in refused:
        expected = EXPECTED.search(file.read_text())
        verdict = verdicts[file.resolve()]
        if expected is None:
            failures.append(f"{file.relative_to(ROOT)} : ligne « -- refus attendu : <règle> » absente")
        elif verdict["ok"]:
            failures.append(f"{file.relative_to(ROOT)} : accepté, aurait dû être refusé ({expected.group(1)})")
        elif expected.group(1) not in {v["rule"] for v in verdict["violations"]}:
            failures.append(f"{file.relative_to(ROOT)} : règle {expected.group(1)} attendue, trouvé {verdict['violations']}")
    for package in packages_refused:
        texts = "\n".join(f.read_text() for f in sorted(package.rglob("*.surql")))
        expected = EXPECTED.search(texts)
        verdict = verdicts[package.resolve()]
        if expected is None:
            failures.append(f"{package.relative_to(ROOT)} : ligne « -- refus attendu : <règle> » absente")
        elif verdict["ok"]:
            failures.append(f"{package.relative_to(ROOT)} : accepté, aurait dû être refusé ({expected.group(1)})")
        elif expected.group(1) not in {v["rule"] for v in verdict["violations"]}:
            failures.append(f"{package.relative_to(ROOT)} : règle {expected.group(1)} attendue, trouvé {verdict['violations']}")
    allowlist = checker(["--core-allowlist"])
    embedded = [line for line in allowlist.stdout.splitlines() if line.strip()]
    pure = core_pure()
    if embedded != pure:
        missing = sorted(set(pure) - set(embedded))
        extra = sorted(set(embedded) - set(pure))
        failures.append(
            "crates/lyxal_connect/src/checker/core_allowlist.txt diffère des fonctions pures de lyxal_core "
            f"(à ajouter : {missing[:10]}, à retirer : {extra[:10]})"
        )
    print(f"Paquets : {len(connectors)} acceptés attendus (dont {len(generated)} brouillon(s) OpenAPI), "
          f"{len(refused)} refus attendus, {len(packages_refused)} paquet(s) refusé(s) attendu(s), {len(accepted)} acceptés d'essai ; primitives du Core permises : {len(embedded)}.")
    print(f"Échecs : {len(failures)}.")
    for failure in failures:
        print(f"::error::{failure}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
