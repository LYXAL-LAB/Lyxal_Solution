"""Brouillon d'un paquet de connecteur `connectors/<id>/` depuis une description OpenAPI 3.

Outil hors exécution : il écrit un **point de départ** qu'une personne relit et retravaille
avant toute PR (opérations retenues, noms stables, libellés français traduits, pagination et
erreurs propres au fournisseur, débit, essai et « qui suis-je », cas enregistrés). Rien n'est
jamais généré à l'exécution, et le brouillon passe le contrôle des paquets
(`ConnectorPackage::check`) tel quel. Le générateur complet (services complets, pagination et
erreurs reconnues, cas générés, rapport de couverture) est la chaîne de génération à venir
(`ROADMAP.md`).

Ce que le brouillon contient :

* `connector.json` : identifiant et version, libellés (`connect.<id>.*`, à ajouter à
  `seeds/connect_i18n.surql`), hôte et adresse de base lus dans `servers[0].url`, moyens
  d'authentification lus dans `components.securitySchemes` (Bearer, Basic, clé d'API en en-tête
  ou en paramètre, OAuth 2.0 « authorizationCode » avec PKCE S256), un service par étiquette
  OpenAPI (première étiquette de chaque opération ; `api` sans étiquette) ;
* `services/<service>.json` : une **opération déclarée** par `operationId` (effet `read` pour
  GET, `write` sinon ; entrées : paramètres de chemin et de requête et propriétés de premier
  niveau d'un corps JSON, converties dans le format de règles de `lyxal_core` ; chemin en
  segments liés aux entrées, paramètres liés, corps JSON lié ; erreurs du style `http_status` ;
  sortie : le corps entier ; libellés : `en` depuis le résumé, `fr` marqué « à traduire »).

Usage :

    python3 -I scripts/connect/openapi_draft.py description.json --id exemple \\
        [--version 0.1.0] [--tag Clients] [--max-operations 20] [-o connectors/exemple]

La description est lue en JSON ; en YAML si le module `yaml` (PyYAML) est installé.
"""

import argparse
import json
import re
import sys
from pathlib import Path
from urllib.parse import urlparse

METHODS = ("get", "post", "put", "patch", "delete")
ISO_INSTANT = "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}(:[0-9]{2}(\\.[0-9]{1,9})?)?(Z|[+-][0-9]{2}:[0-9]{2})?$"


def snake(text: str) -> str:
    """Nom en snake_case de lyxal_core : segments `[a-z][a-z0-9]*` séparés par `_`."""
    text = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", text)
    text = re.sub(r"[^A-Za-z0-9]+", "_", text).strip("_").lower()
    text = re.sub(r"_+", "_", text)
    text = re.sub(r"_(?=[0-9])", "", text)
    if not text or not text[0].isalpha():
        text = "op" + text
    return text[:64].rstrip("_")


def load(path: Path) -> dict:
    text = path.read_text()
    if path.suffix in (".yaml", ".yml"):
        try:
            import yaml  # noqa: PLC0415 (facultatif)
        except ImportError:
            sys.exit("description YAML : le module yaml (PyYAML) n'est pas installé ; convertir en JSON")
        return yaml.safe_load(text)
    return json.loads(text)


def resolve(spec: dict, node: dict) -> dict:
    """Suit une référence locale `#/components/…`."""
    seen = 0
    while isinstance(node, dict) and "$ref" in node and seen < 20:
        target = spec
        for part in node["$ref"].lstrip("#/").split("/"):
            target = target.get(part, {})
        node, seen = target, seen + 1
    return node if isinstance(node, dict) else {}


def pipeline(spec: dict, schema: dict) -> list[dict]:
    """Pipeline de règles de `lyxal_core` pour un schéma OpenAPI."""
    schema = resolve(spec, schema)
    kind, fmt = schema.get("type"), schema.get("format")
    if "enum" in schema and all(isinstance(v, str) for v in schema["enum"]):
        return [{"rule": "enum", "options": {"allowed": schema["enum"], "case_sensitive": True}}]
    if kind == "string":
        if fmt == "email":
            return [{"rule": "email", "options": {"max_length": 254}}]
        if fmt == "date-time":
            return [{"rule": "regex", "options": {"pattern": ISO_INSTANT}}]
        if fmt == "uri":
            return [{"rule": "http_url", "options": {"allow_http": False, "allow_https": True}}]
        low = max(1, int(schema.get("minLength", 1)))
        high = min(int(schema.get("maxLength", 4096)), 1_000_000)
        return [{"rule": "required_string", "options": {"min_length": low, "max_length": high}}]
    if kind == "integer":
        options = {}
        if "minimum" in schema:
            options["min_value"] = int(schema["minimum"])
        if "maximum" in schema:
            options["max_value"] = int(schema["maximum"])
        return [{"rule": "integer", "options": options}] if options else [{"rule": "integer"}]
    if kind == "number":
        return [{"rule": "number"}]
    if kind == "boolean":
        return [{"rule": "boolean"}]
    if kind == "array" and resolve(spec, schema.get("items", {})).get("type") == "string":
        return [{"rule": "array_of_strings", "options": {"allow_empty": True}},
                {"rule": "array_length", "options": {"max_length": 100}}]
    return [{"rule": "max_serialized_length", "options": {"max_length": 65536}}]


def field(spec: dict, schema: dict, required: bool) -> dict:
    entry = {"pipeline": pipeline(spec, schema)}
    if required:
        entry["required"] = True
    return entry


def operations(spec: dict, tag: str | None, limit: int) -> list[dict]:
    found, names = [], set()
    for path, item in sorted(spec.get("paths", {}).items()):
        shared = item.get("parameters", [])
        for method in METHODS:
            operation = item.get(method)
            if not operation or operation.get("deprecated"):
                continue
            if tag and tag not in operation.get("tags", []):
                continue
            name = snake(operation.get("operationId") or f"{method}_{path}")
            if name in names:
                continue
            names.add(name)
            parameters = [resolve(spec, p) for p in shared + operation.get("parameters", [])]
            body = resolve(spec, operation.get("requestBody", {}))
            body_schema = resolve(spec, body.get("content", {}).get("application/json", {}).get("schema", {}))
            found.append({
                "id": name,
                "method": method.upper(),
                "path": path,
                "service": snake((operation.get("tags") or ["api"])[0]),
                "summary": operation.get("summary", "") or name,
                "path_params": [p for p in parameters if p.get("in") == "path"],
                "query_params": [p for p in parameters if p.get("in") == "query"],
                "body": body_schema if body_schema.get("type") == "object" else None,
                "body_required": set(body_schema.get("required", [])),
            })
    return found[:limit]


def auth_entries(spec: dict, hosts: set[str]) -> list[dict]:
    entries = []
    for scheme in spec.get("components", {}).get("securitySchemes", {}).values():
        scheme = resolve(spec, scheme)
        kind = scheme.get("type")
        if kind == "http" and scheme.get("scheme", "").lower() == "bearer":
            entries.append({"kind": "bearer", "apply": "bearer"})
        elif kind == "http" and scheme.get("scheme", "").lower() == "basic":
            entries.append({"kind": "basic", "apply": "basic"})
        elif kind == "apiKey" and scheme.get("in") == "header":
            entries.append({"kind": "api_key_header", "apply": "api_key_header", "header": scheme["name"].lower()})
        elif kind == "apiKey" and scheme.get("in") == "query":
            entries.append({"kind": "api_key_query", "apply": "api_key_query", "param": scheme["name"]})
        elif kind == "oauth2" and "authorizationCode" in scheme.get("flows", {}):
            flow = scheme["flows"]["authorizationCode"]
            urls = [flow.get("authorizationUrl", ""), flow.get("tokenUrl", "")]
            if not all(u.startswith("https://") for u in urls):
                continue
            hosts.update(urlparse(u).hostname for u in urls)
            entries.append({"kind": "oauth2_code", "apply": "bearer", "authorize_url": urls[0], "token_url": urls[1],
                            "pkce": "S256", "scope_separator": " ", "default_scopes": list(flow.get("scopes", {}))[:20]})
    unique = []
    for entry in entries:
        if entry not in unique:
            unique.append(entry)
    return unique or [{"kind": "bearer", "apply": "bearer"}]


def declared(spec: dict, operation: dict, base_path: str) -> dict:
    relative = operation["path"]
    if base_path and relative.startswith(base_path):
        relative = relative[len(base_path):]
    segments = []
    for part in relative.strip("/").split("/"):
        if part:
            match = re.fullmatch(r"\{([^}]+)\}", part)
            segments.append(f"input.{snake(match.group(1))}" if match else part)
    fields = {}
    for parameter in operation["path_params"] + operation["query_params"]:
        fields[snake(parameter["name"])] = field(spec, parameter.get("schema", {}), bool(parameter.get("required")))
    http = {"method": operation["method"], "path": segments}
    if operation["query_params"]:
        http["query"] = {p["name"]: f"input.{snake(p['name'])}" for p in operation["query_params"]}
    if operation["body"]:
        properties = operation["body"].get("properties", {})
        for name, schema in properties.items():
            fields[snake(name)] = field(spec, schema, name in operation["body_required"])
        http["body"] = {"json": {name: f"input.{snake(name)}" for name in properties}}
    summary = operation["summary"][:180]
    return {
        "id": operation["id"],
        "effect": "read" if operation["method"] == "GET" else "write",
        "labels": {"fr": f"(à traduire) {summary}"[:200], "en": summary},
        "input": {"fields": fields, "unknown_keys": "reject"},
        "http": http,
        "errors": {"style": "http_status"},
    }


def draft(spec: dict, connector: str, version: str, tag: str | None, limit: int) -> dict[str, str]:
    servers = spec.get("servers") or [{}]
    base = servers[0].get("url", "")
    parsed = urlparse(base)
    if parsed.scheme != "https" or not parsed.hostname:
        sys.exit("servers[0].url : adresse HTTPS absolue attendue")
    hosts = {parsed.hostname}
    auth = auth_entries(spec, hosts)
    found = operations(spec, tag, limit)
    if not found:
        sys.exit("aucune opération retenue")
    services: dict[str, list[dict]] = {}
    for operation in found:
        services.setdefault(operation["service"], []).append(declared(spec, operation, parsed.path.rstrip("/")))
    header = {
        "id": connector,
        "version": version,
        "labels": {"name": f"connect.{connector}.name", "description": f"connect.{connector}.description"},
        "categories": [],
        "stability": "beta",
        "hosts": {"exact": sorted(hosts), "suffixes": []},
        "base_url": base.rstrip("/"),
        "auth": auth,
    }
    first_read = next((o["id"] for o in found if o["method"] == "GET" and not o["path_params"]), None)
    if first_read:
        header["test"] = {"operation": first_read}
    header["services"] = [{"id": s, "labels": {"fr": f"(à traduire) {s}", "en": s}} for s in services]
    files = {"connector.json": json.dumps(header, ensure_ascii=False, indent=2) + "\n"}
    for service, ops in services.items():
        files[f"services/{service}.json"] = json.dumps({"operations": ops}, ensure_ascii=False, indent=2) + "\n"
    return files


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("description", type=Path, help="description OpenAPI 3 (JSON, ou YAML avec PyYAML)")
    parser.add_argument("--id", required=True, help="identifiant du connecteur (snake_case, nom du répertoire)")
    parser.add_argument("--version", default="0.1.0", help="version MAJEURE.MINEURE.CORRECTIF (0.1.0)")
    parser.add_argument("--tag", help="ne garder que les opérations de cette étiquette OpenAPI")
    parser.add_argument("--max-operations", type=int, default=20, help="opérations au plus (20)")
    parser.add_argument("-o", "--output", type=Path, help="répertoire écrit (sinon les fichiers en JSON sur la sortie standard)")
    arguments = parser.parse_args()
    if snake(arguments.id) != arguments.id:
        sys.exit(f"--id : snake_case attendu ({snake(arguments.id)})")
    if not re.fullmatch(r"[0-9]{1,6}\.[0-9]{1,6}\.[0-9]{1,6}", arguments.version):
        sys.exit("--version : MAJEURE.MINEURE.CORRECTIF attendu")
    files = draft(load(arguments.description), arguments.id, arguments.version, arguments.tag, arguments.max_operations)
    if arguments.output:
        for name, text in files.items():
            target = arguments.output / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)
    else:
        sys.stdout.write(json.dumps(files, ensure_ascii=False, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
