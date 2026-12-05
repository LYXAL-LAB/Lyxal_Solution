"""Tableau de bord du catalogue de lyxal_connect (PR G3).

Outil hors exécution (plan `crates/lyxal_connect/implementation_plan.md` §6.4) : il n'est jamais
appelé par Lyxal en marche, ne fait aucun appel réseau et n'écrit rien dans le dépôt. Il lit les
paquets `connectors/<id>/` (`connector.json`, `services/*.json`), pour un connecteur généré ses
fichiers de génération (`generate.toml`, `coverage.md`, écrits par `scripts/connect/generate.py`)
et les cas enregistrés `tests/fixtures/recorded/<id>/`, puis rend :

* par connecteur : version, origine (spécification lue et son entrée, ou écrit à la main),
  version et empreinte de la spécification notées à la dernière génération, opérations déclarées
  (générées, écrites à la main et gardées, exclues), opérations rejouées par au moins un cas
  enregistré, points à relire non cochés, écarts depuis la génération précédente ;
* par entrée de spécification (OpenAPI, Swagger, GraphQL, Google Discovery, Dropbox Stone, écrit à
  la main) : connecteurs et opérations ;
* les anomalies : connecteur généré sans rapport, rapport illisible, compte d'opérations du rapport
  différent du paquet, opération sans cas enregistré dans un connecteur généré.

Usage :

    python3 -I scripts/connect/coverage.py [--json] [--output FICHIER] [--root crates/lyxal_connect]

Sortie 0 sans anomalie, 1 avec au moins une anomalie, 2 si un paquet est illisible.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_ROOT = HERE.parents[1] / "crates" / "lyxal_connect"
CHANGES_HEADING = "## Écarts depuis la génération précédente"
SPEC_LINE = re.compile(r"^\* Spécification : (?P<title>.*), version `(?P<version>[^`]*)` \((?P<kind>[^()]*(?:\([^()]*\))?[^()]*)\)$", re.M)
FINGERPRINT_LINE = re.compile(r"^\* Empreinte de la spécification : `(?P<fingerprint>sha256:[0-9a-f]{64})`$", re.M)
CONNECTOR_LINE = re.compile(r"^\* Version du connecteur : `(?P<version>[^`]*)`$", re.M)
COUNT_LINE = re.compile(r"^\* Opérations : (?P<generated>\d+) générées, (?P<excluded>\d+) exclues$", re.M)
KEPT_LINE = re.compile(r"^Écrites à la main et gardées : (?P<names>.*)\.$", re.M)
ROW = re.compile(r"^\| `(?P<service>[^`]+)` \| `(?P<operation>[^`]+)` \| `(?P<key>[^`]+)` \| (?P<effect>\w+) \|", re.M)
UNCHECKED = re.compile(r"^- \[ \] (.*)$", re.M)
CHECKED = re.compile(r"^- \[x\] (.*)$", re.M)
FAMILIES = (
    ("OpenAPI", "OpenAPI"),
    ("Swagger", "Swagger 2.0"),
    ("GraphQL", "GraphQL"),
    ("Google Discovery", "Google Discovery"),
    ("Dropbox Stone", "Dropbox Stone"),
)
HAND_WRITTEN = "écrit à la main"


class CoverageError(Exception):
    """Paquet ou rapport illisible."""


def read_report(text: str) -> dict:
    """Lecture d'un rapport `coverage.md` écrit par `generate.py` (format de `Generator.coverage`)."""
    spec = SPEC_LINE.search(text)
    connector = CONNECTOR_LINE.search(text)
    count = COUNT_LINE.search(text)
    if not (spec and connector and count):
        raise CoverageError("rapport coverage.md illisible (lignes Spécification, Version du connecteur ou Opérations absentes)")
    fingerprint = FINGERPRINT_LINE.search(text)
    kept = KEPT_LINE.search(text)
    changes: list[str] = []
    if CHANGES_HEADING in text:
        section = text.split(CHANGES_HEADING, 1)[1].split("\n## ", 1)[0]
        changes = [line for line in section.strip().split("\n") if line.strip()]
    return {
        "spec_title": spec.group("title"),
        "spec_version": spec.group("version"),
        "spec_kind": spec.group("kind"),
        "spec_fingerprint": fingerprint.group("fingerprint") if fingerprint else None,
        "connector_version": connector.group("version"),
        "generated": int(count.group("generated")),
        "excluded": int(count.group("excluded")),
        "kept": re.findall(r"`([^`]+)`", kept.group("names")) if kept else [],
        "rows": [m.groupdict() for m in ROW.finditer(text)],
        "changes": changes,
        "unchecked": UNCHECKED.findall(text),
        "checked": len(CHECKED.findall(text)),
    }


def family(kind: str | None) -> str:
    if kind is None:
        return HAND_WRITTEN
    for prefix, name in FAMILIES:
        if kind.startswith(prefix):
            return name
    return kind


def changes_summary(lines: list[str]) -> str:
    """Écarts en une ligne (cellule du tableau)."""
    return " ; ".join(line.lstrip("* ").strip() for line in lines) or "—"


def connector_summary(directory: Path, root: Path) -> dict:
    """Résumé d'un paquet `connectors/<id>/`."""
    header_file = directory / "connector.json"
    if not header_file.exists():
        raise CoverageError(f"{directory.name} : connector.json absent")
    try:
        header = json.loads(header_file.read_text(encoding="utf-8"))
        services = {}
        for path in sorted((directory / "services").glob("*.json")):
            services[path.stem] = [op["id"] for op in json.loads(path.read_text(encoding="utf-8")).get("operations", [])]
    except (json.JSONDecodeError, KeyError, TypeError) as error:
        raise CoverageError(f"{directory.name} : paquet illisible ({error})") from error
    operations = sorted(op for ops in services.values() for op in ops)
    cases_dir = root / "tests" / "fixtures" / "recorded" / directory.name
    played = {case.name.split(".")[0] for case in cases_dir.glob("*.json")} if cases_dir.is_dir() else set()
    summary = {
        "id": directory.name,
        "version": header.get("version"),
        "generated": (directory / "generate.toml").exists(),
        "services": {service: len(ops) for service, ops in services.items()},
        "operations": len(operations),
        "operations_with_case": len(set(operations) & played),
        "source": None,
        "report": None,
        "family": HAND_WRITTEN,
        "anomalies": [],
    }
    if not summary["generated"]:
        return summary
    try:
        settings = tomllib.loads((directory / "generate.toml").read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as error:
        raise CoverageError(f"{directory.name} : generate.toml illisible ({error})") from error
    source = settings.get("source", {})
    summary["source"] = {key: source.get(key) for key in ("path", "url", "download", "license")}
    anomalies = summary["anomalies"]
    coverage = directory / "coverage.md"
    if not coverage.exists():
        anomalies.append("connecteur généré sans rapport coverage.md")
        return summary
    try:
        report = read_report(coverage.read_text(encoding="utf-8"))
    except CoverageError as error:
        anomalies.append(str(error))
        return summary
    summary["report"] = report
    summary["family"] = family(report["spec_kind"])
    if report["connector_version"] != summary["version"]:
        anomalies.append(f"version du rapport `{report['connector_version']}` différente du paquet `{summary['version']}`")
    if report["generated"] + len(report["kept"]) != len(operations):
        anomalies.append(f"rapport : {report['generated']} générées et {len(report['kept'])} gardées, paquet : {len(operations)} opérations")
    if report["spec_fingerprint"] is None:
        anomalies.append("empreinte de la spécification non notée (régénérer par scripts/connect/generate.py)")
    missing = sorted(set(operations) - played)
    if missing:
        anomalies.append("opérations sans cas enregistré : " + ", ".join(missing))
    return summary


def catalogue(root: Path) -> dict:
    """Tableau de bord de tous les paquets de `<root>/connectors/`."""
    directories = sorted(d for d in (root / "connectors").iterdir() if d.is_dir())
    connectors = [connector_summary(d, root) for d in directories]
    families: dict[str, dict] = {}
    for item in connectors:
        entry = families.setdefault(item["family"], {"connectors": 0, "operations": 0, "generated": 0, "excluded": 0})
        entry["connectors"] += 1
        entry["operations"] += item["operations"]
        if item["report"]:
            entry["generated"] += item["report"]["generated"]
            entry["excluded"] += item["report"]["excluded"]
    return {
        "connectors": connectors,
        "families": dict(sorted(families.items())),
        "totals": {
            "connectors": len(connectors),
            "generated_connectors": sum(1 for c in connectors if c["generated"]),
            "operations": sum(c["operations"] for c in connectors),
            "operations_with_case": sum(c["operations_with_case"] for c in connectors),
            "generated_operations": sum(c["report"]["generated"] for c in connectors if c["report"]),
            "excluded_operations": sum(c["report"]["excluded"] for c in connectors if c["report"]),
            "unchecked": sum(len(c["report"]["unchecked"]) for c in connectors if c["report"]),
            "anomalies": sum(len(c["anomalies"]) for c in connectors),
        },
    }


def cell(text: str) -> str:
    return str(text).replace("|", "\\|").replace("\n", " ")


def markdown(data: dict) -> str:
    totals = data["totals"]
    lines = [
        "# Tableau de bord du catalogue de lyxal_connect",
        "",
        "Écrit par `scripts/connect/coverage.py` depuis les paquets `connectors/<id>/` et les rapports",
        "`coverage.md` de `scripts/connect/generate.py`.",
        "",
        f"* Connecteurs : {totals['connectors']} ({totals['generated_connectors']} générés, "
        f"{totals['connectors'] - totals['generated_connectors']} écrits à la main)",
        f"* Opérations déclarées : {totals['operations']} (dont {totals['generated_operations']} générées ; "
        f"{totals['excluded_operations']} exclues des spécifications)",
        f"* Opérations rejouées par au moins un cas enregistré : {totals['operations_with_case']} sur {totals['operations']}",
        f"* Points à relire non cochés : {totals['unchecked']}",
        f"* Anomalies : {totals['anomalies']}",
        "",
        "## Par entrée de spécification",
        "",
        "| Entrée | Connecteurs | Opérations déclarées | Générées | Exclues |",
        "| :--- | ---: | ---: | ---: | ---: |",
    ]
    for name, entry in data["families"].items():
        lines.append(f"| {name} | {entry['connectors']} | {entry['operations']} | {entry['generated']} | {entry['excluded']} |")
    lines += [
        "",
        "## Connecteurs",
        "",
        "| Connecteur | Version | Spécification | Version lue | Empreinte | Opérations | Générées / gardées / exclues | Avec cas | À relire | Écarts depuis la génération précédente |",
        "| :--- | :--- | :--- | :--- | :--- | ---: | :--- | ---: | ---: | :--- |",
    ]
    for item in data["connectors"]:
        report = item["report"]
        if report:
            fingerprint = report["spec_fingerprint"][7:19] if report["spec_fingerprint"] else "non notée"
            spec = f"{report['spec_title']} ({report['spec_kind']})"
            counts = f"{report['generated']} / {len(report['kept'])} / {report['excluded']}"
            lines.append(f"| `{item['id']}` | `{item['version']}` | {cell(spec)} | `{cell(report['spec_version'])}` | `{fingerprint}` | "
                         f"{item['operations']} | {counts} | {item['operations_with_case']} | {len(report['unchecked'])} | "
                         f"{cell(changes_summary(report['changes']))} |")
        else:
            origin = "généré, rapport absent ou illisible" if item["generated"] else HAND_WRITTEN
            lines.append(f"| `{item['id']}` | `{item['version']}` | {origin} | — | — | {item['operations']} | — | "
                         f"{item['operations_with_case']} | — | — |")
    lines += ["", "## Anomalies", ""]
    anomalies = [(item["id"], text) for item in data["connectors"] for text in item["anomalies"]]
    lines += [f"* `{name}` : {cell(text)}" for name, text in anomalies] or ["Aucune."]
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=DEFAULT_ROOT, help="racine du module (crates/lyxal_connect)")
    parser.add_argument("--json", action="store_true", help="sortie JSON (outils) au lieu du tableau Markdown")
    parser.add_argument("--output", type=Path, help="fichier écrit (sinon la sortie standard)")
    arguments = parser.parse_args(argv)
    try:
        data = catalogue(arguments.root.resolve())
    except (CoverageError, OSError) as error:
        print(f"coverage : {error}", file=sys.stderr)
        return 2
    text = json.dumps(data, ensure_ascii=False, indent=2) + "\n" if arguments.json else markdown(data)
    if arguments.output:
        arguments.output.write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)
    return 1 if data["totals"]["anomalies"] else 0


if __name__ == "__main__":
    sys.exit(main())
