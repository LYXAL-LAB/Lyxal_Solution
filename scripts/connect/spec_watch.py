"""Suivi des spécifications des connecteurs générés de lyxal_connect (PR G3).

Outil hors exécution (plan `crates/lyxal_connect/implementation_plan.md` §6.4), lancé à la main
ou par une tâche planifiée **hors production** (poste ou machine d'outillage) ; il n'est jamais
appelé par Lyxal en marche ni par la CI, n'écrit rien dans le dépôt et ne régénère rien.

Pour chaque connecteur généré (`connectors/<id>/generate.toml`), il relit la spécification
déclarée dans `[source]`, en calcule l'empreinte (`spec_fingerprint` de `generate.py`) et la
version, et les compare à celles que `coverage.md` a notées à la dernière génération. Quand
l'empreinte diffère, il rejoue la génération **en mémoire** pour dire ce qui changerait :
opérations ajoutées, retirées, modifiées, entrées obligatoires ajoutées, version du connecteur
qui en résulterait. La personne qui suit le connecteur régénère ensuite par
`scripts/connect/generate.py` et relit (plan §6.3).

Source lue :

* par défaut, `[source] path` (fichier ou répertoire Stone, relatif au répertoire du connecteur) ;
* avec `--fetch`, `[source] download` (adresse HTTPS du fichier publié par le service),
  téléchargée par la bibliothèque standard : HTTPS seulement, délai (`--timeout`), taille bornée
  (`--max-bytes`), redirections suivies vers le **même hôte** en HTTPS seulement (3 au plus),
  réponse `200` exigée. Le fichier est lu dans un répertoire temporaire, ou gardé dans
  `--download-dir` pour une régénération par `generate.py --spec`. Un répertoire Stone ne se
  télécharge pas.

Usage :

    python3 -I scripts/connect/spec_watch.py [connectors/<id> …] [--fetch] [--json]

Sortie 0 si aucune spécification n'a changé, 1 si au moins un changement est signalé (empreinte
ou version différente, empreinte non notée), 2 sur une erreur (réglages, spécification ou
téléchargement).
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import sys
import tempfile
import tomllib
import urllib.error
import urllib.request
from pathlib import Path
from urllib.parse import unquote, urlparse

HERE = Path(__file__).resolve().parent
DEFAULT_ROOT = HERE.parents[1] / "crates" / "lyxal_connect"
SUFFIXES = (".json", ".yaml", ".yml", ".graphql", ".graphqls", ".gql", ".stone")
DEFAULT_TIMEOUT = 30.0
DEFAULT_MAX_BYTES = 32 * 1024 * 1024
MAX_REDIRECTS = 3
CHUNK = 64 * 1024


def load(name: str):
    """Module voisin chargé par son chemin (`python3 -I` ne met pas ce répertoire dans le chemin)."""
    key = f"lyxal_connect_{name}"  # jamais un paquet installé du même nom (`coverage`)
    if key in sys.modules:
        return sys.modules[key]
    spec = importlib.util.spec_from_file_location(key, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[key] = module
    spec.loader.exec_module(module)
    return module


generate = load("generate")
coverage = load("coverage")


class WatchError(Exception):
    """Réglages, spécification ou téléchargement inutilisables."""


# ---------------------------------------------------------------------------
# Téléchargement (jamais lancé par la CI)
# ---------------------------------------------------------------------------

class SameHostRedirect(urllib.request.HTTPRedirectHandler):
    """Redirections suivies vers le même hôte, en HTTPS, 3 au plus ; toute autre est refusée."""

    max_redirections = MAX_REDIRECTS

    def __init__(self, host: str):
        super().__init__()
        self.host = host

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        target = urlparse(newurl)
        if target.scheme != "https" or (target.hostname or "").lower() != self.host:
            raise WatchError(f"redirection {code} refusée : autre hôte ou hors HTTPS")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def https_host(url: str) -> str:
    parsed = urlparse(url)
    if parsed.scheme != "https" or not parsed.hostname or parsed.username or parsed.password:
        raise WatchError("[source] download : adresse HTTPS absolue sans identifiants attendue")
    return parsed.hostname.lower()


def fetch(url: str, timeout: float = DEFAULT_TIMEOUT, max_bytes: int = DEFAULT_MAX_BYTES, opener=None) -> bytes:
    """Contenu d'une spécification publiée, borné en taille et en durée. `opener` : remplacé par
    les essais (aucun appel réseau)."""
    host = https_host(url)
    if opener is None:
        opener = urllib.request.build_opener(SameHostRedirect(host))
    request = urllib.request.Request(url, headers={"User-Agent": "lyxal-spec-watch", "Accept": "*/*"})
    try:
        with opener.open(request, timeout=timeout) as response:
            status = getattr(response, "status", None) or response.getcode()
            if status != 200:
                raise WatchError(f"réponse {status} (200 attendu)")
            length = response.headers.get("Content-Length")
            if length is not None and length.isdigit() and int(length) > max_bytes:
                raise WatchError(f"spécification de {length} octets, plus de {max_bytes} permis")
            final = urlparse(response.geturl() if hasattr(response, "geturl") else url)
            if final.scheme != "https" or (final.hostname or "").lower() != host:
                raise WatchError("réponse servie par un autre hôte ou hors HTTPS")
            data = bytearray()
            while True:
                chunk = response.read(CHUNK)
                if not chunk:
                    break
                data += chunk
                if len(data) > max_bytes:
                    raise WatchError(f"spécification de plus de {max_bytes} octets")
            return bytes(data)
    except urllib.error.HTTPError as error:
        raise WatchError(f"réponse {error.code} (200 attendu)") from error
    except (urllib.error.URLError, TimeoutError, OSError) as error:
        reason = getattr(error, "reason", error)
        raise WatchError(f"téléchargement impossible ({type(reason).__name__})") from error


def download_name(url: str, local: str | None, suffix: str | None = None) -> str:
    """Nom du fichier téléchargé : celui de l'adresse si son suffixe est lu par le générateur,
    sinon celui de `[source] path`, sinon celui de `[source] suffix` (adresse sans suffixe qui
    sert une description YAML : `.yaml`), sinon `spec.json`."""
    name = Path(unquote(urlparse(url).path)).name
    if Path(name).suffix.lower() in SUFFIXES and re.fullmatch(r"[A-Za-z0-9._-]{1,128}", name):
        return name
    if local and Path(local).suffix.lower() in SUFFIXES:
        return "spec" + Path(local).suffix.lower()
    if suffix and suffix.lower() in SUFFIXES:
        return "spec" + suffix.lower()
    return "spec.json"


# ---------------------------------------------------------------------------
# Comparaison
# ---------------------------------------------------------------------------

def watched(root: Path) -> list[Path]:
    return sorted(d for d in (root / "connectors").iterdir() if d.is_dir() and (d / "generate.toml").exists())


def recorded(directory: Path) -> dict:
    report = directory / "coverage.md"
    if not report.exists():
        raise WatchError("coverage.md absent (générer d'abord par scripts/connect/generate.py)")
    try:
        return coverage.read_report(report.read_text(encoding="utf-8"))
    except coverage.CoverageError as error:
        raise WatchError(str(error)) from error


def compare(directory: Path, spec: Path, settings: dict, before: dict) -> dict:
    """Empreinte et version de `spec` comparées à la dernière génération ; écarts en mémoire."""
    try:
        fingerprint = generate.spec_fingerprint(spec)
        document, kind = generate.read_spec(spec, settings)
    except (generate.GenerateError, OSError, ValueError) as error:
        raise WatchError(f"spécification illisible ({error})") from error
    version = str((document.get("info") or {}).get("version", "?"))
    result = {
        "spec_kind": kind,
        "spec_version": version,
        "spec_fingerprint": fingerprint,
        "recorded_version": before["spec_version"],
        "recorded_fingerprint": before["spec_fingerprint"],
        "connector_version": before["connector_version"],
    }
    if before["spec_fingerprint"] is None:
        result["status"] = "empreinte non notée"
    elif fingerprint == before["spec_fingerprint"] and version == before["spec_version"]:
        result["status"] = "à jour"
        return result
    else:
        result["status"] = "changée"
    try:
        generated = generate.generate(directory, spec)
    except (generate.GenerateError, OSError, ValueError) as error:
        result["status"] = "changée, génération impossible"
        result["generation_error"] = str(error)
        return result
    changes = generated.changes
    result.update({
        "next_connector_version": generated.version,
        "breaking": changes.breaking,
        "added": changes.added,
        "removed": changes.removed,
        "modified": changes.modified,
        "new_required": changes.new_required,
        "header_changed": changes.header,
    })
    return result


def watch_one(directory: Path, fetch_remote: bool, keep: Path | None, timeout: float, max_bytes: int, opener=None) -> dict:
    entry = {"id": directory.name}
    try:
        try:
            settings = tomllib.loads((directory / "generate.toml").read_text(encoding="utf-8"))
        except tomllib.TOMLDecodeError as error:
            raise WatchError(f"generate.toml illisible ({error})") from error
        source = settings.get("source", {})
        before = recorded(directory)
        if fetch_remote:
            url = source.get("download")
            if not url:
                entry.update(status="indisponible", reason="[source] download absent")
                return entry
            local = source.get("path")
            if local and (directory / local).is_dir():
                raise WatchError("répertoire Stone : téléchargement non pris en charge (lire [source] path)")
            content = fetch(url, timeout, max_bytes, opener)
            name = download_name(url, local, source.get("suffix"))
            if keep is not None:
                target = keep / directory.name / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(content)
                entry["downloaded"] = str(target)
                entry.update(compare(directory, target, settings, before))
            else:
                with tempfile.TemporaryDirectory(prefix="lyxal-spec-watch-") as temporary:
                    target = Path(temporary) / name
                    target.write_bytes(content)
                    entry.update(compare(directory, target, settings, before))
            return entry
        local = source.get("path")
        if not local:
            entry.update(status="indisponible", reason="[source] path absent (spécification hors du dépôt : --fetch)")
            return entry
        spec = (directory / local).resolve()
        if not spec.exists():
            entry.update(status="indisponible", reason="spécification absente du poste")
            return entry
        entry.update(compare(directory, spec, settings, before))
    except WatchError as error:
        entry.update(status="erreur", reason=str(error))
    return entry


def describe(entry: dict) -> list[str]:
    status = entry["status"]
    head = f"{entry['id']} : {status}"
    if status in ("indisponible", "erreur"):
        return [f"{head} ({entry['reason']})"]
    lines = [f"{head} (spécification `{entry['spec_version']}`, {entry['spec_fingerprint'][:19]}…)"]
    if status == "à jour":
        return lines
    if entry["recorded_version"] != entry["spec_version"]:
        lines.append(f"  version : `{entry['recorded_version']}` → `{entry['spec_version']}`")
    if entry["recorded_fingerprint"] and entry["recorded_fingerprint"] != entry["spec_fingerprint"]:
        lines.append(f"  empreinte : {entry['recorded_fingerprint'][:19]}… → {entry['spec_fingerprint'][:19]}…")
    if "generation_error" in entry:
        lines.append(f"  génération : {entry['generation_error']}")
        return lines
    for label, key in (("opérations ajoutées", "added"), ("opérations retirées", "removed"),
                       ("opérations modifiées", "modified"), ("entrées obligatoires ajoutées", "new_required")):
        if entry.get(key):
            lines.append(f"  {label} : " + ", ".join(entry[key]))
    if entry.get("header_changed"):
        lines.append("  en-tête (connector.json) modifié")
    if entry.get("next_connector_version") != entry["connector_version"]:
        kind = "rupture" if entry.get("breaking") else "compatible"
        lines.append(f"  version du connecteur : `{entry['connector_version']}` → `{entry['next_connector_version']}` ({kind})")
    else:
        lines.append("  paquet inchangé (seul le rapport changerait)")
    lines.append(f"  régénérer : python3 -I scripts/connect/generate.py crates/lyxal_connect/connectors/{entry['id']}"
                 + (f" --spec {entry['downloaded']}" if entry.get("downloaded") else ""))
    return lines


def exit_code(entries: list[dict]) -> int:
    if any(e["status"] == "erreur" for e in entries):
        return 2
    if any(e["status"] not in ("à jour", "indisponible") for e in entries):
        return 1
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("connectors", nargs="*", type=Path, help="répertoires connectors/<id> (défaut : tous les connecteurs générés)")
    parser.add_argument("--root", type=Path, default=DEFAULT_ROOT, help="racine du module (crates/lyxal_connect)")
    parser.add_argument("--fetch", action="store_true", help="télécharger [source] download au lieu de lire [source] path")
    parser.add_argument("--download-dir", type=Path, help="garder les fichiers téléchargés ici (<dir>/<id>/<fichier>)")
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT, help="délai d'un téléchargement, en secondes")
    parser.add_argument("--max-bytes", type=int, default=DEFAULT_MAX_BYTES, help="taille maximale d'une spécification téléchargée")
    parser.add_argument("--json", action="store_true", help="sortie JSON (outils)")
    arguments = parser.parse_args(argv)
    if arguments.timeout <= 0 or arguments.max_bytes <= 0:
        parser.error("--timeout et --max-bytes : valeurs positives attendues")
    directories = [d.resolve() for d in arguments.connectors] or watched(arguments.root.resolve())
    entries = []
    for directory in directories:
        if not (directory / "generate.toml").exists():
            entries.append({"id": directory.name, "status": "erreur", "reason": "generate.toml absent (connecteur non généré)"})
            continue
        entries.append(watch_one(directory, arguments.fetch, arguments.download_dir, arguments.timeout, arguments.max_bytes))
    if arguments.json:
        sys.stdout.write(json.dumps(entries, ensure_ascii=False, indent=2) + "\n")
    else:
        for entry in entries:
            print("\n".join(describe(entry)))
        changed = sum(1 for e in entries if e["status"] not in ("à jour", "indisponible", "erreur"))
        print(f"Spécifications suivies : {len(entries)} ; changées : {changed}.")
    return exit_code(entries)


if __name__ == "__main__":
    sys.exit(main())
