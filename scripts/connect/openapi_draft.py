"""Brouillon d'un fichier de connecteur `connectors/<id>.surql` depuis une description OpenAPI 3.

Outil hors exécution (plan des connecteurs §7.6) : il écrit un **point de départ** qu'une
personne relit et retravaille avant toute PR (une vingtaine d'opérations utiles, noms stables,
libellés traduits, pagination, erreurs propres au fournisseur, cas enregistrés). Rien n'est
jamais généré à l'exécution, et le brouillon passe le contrôle des fichiers de connecteurs
(`ConnectorChecker`) tel quel.

Ce que le brouillon contient :

* la fonction de données : identifiant et version, libellés (`connect.<id>.*`, à ajouter à
  `seeds/connect_i18n.surql`), hôte et adresse de base lus dans `servers[0].url`, moyens
  d'authentification lus dans `components.securitySchemes` (Bearer, Basic, clé d'API en
  en-tête ou en paramètre, OAuth 2.0 « authorizationCode » avec PKCE S256), une opération par
  `operationId` (effet `read` pour GET, `write` sinon ; entrées : paramètres de chemin et de
  requête et propriétés de premier niveau d'un corps JSON, converties dans le format de règles
  de `lyxal_core`) ;
* pour chaque opération, une fonction de requête (chemin en segments, paramètres en texte,
  corps JSON sans les champs absents) et une fonction de réponse simple (2xx : corps rendu ;
  401 et 403 : identifiants refusés ; 429 : débit avec `Retry-After` ; 5xx : indisponible ;
  autre : refus).

Usage :

    python3 -I scripts/connect/openapi_draft.py description.json --id exemple \\
        [--version 0.1.0] [--tag Clients] [--max-operations 20] [-o connectors/exemple.surql]

La description est lue en JSON ; en YAML si le module `yaml` (PyYAML) est installé.
"""

import argparse
import json
import re
import sys
from pathlib import Path
from urllib.parse import urlparse

METHODS = ("get", "post", "put", "patch", "delete")
ISO_INSTANT = "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}(:[0-9]{2}(\\\\.[0-9]{1,9})?)?(Z|[+-][0-9]{2}:[0-9]{2})?$"


def snake(text: str) -> str:
    """Nom en snake_case (lettres minuscules, chiffres, `_`), commençant par une lettre."""
    text = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", text)
    text = re.sub(r"[^A-Za-z0-9]+", "_", text).strip("_").lower()
    text = re.sub(r"_+", "_", text)
    if not text or not text[0].isalpha():
        text = "op_" + text
    return text[:64]


def quote(text: str) -> str:
    """Chaîne SurrealQL entre guillemets doubles."""
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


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


def rule(spec: dict, schema: dict) -> str:
    """Pipeline de règles de `lyxal_core` pour un schéma OpenAPI (sans `required`)."""
    schema = resolve(spec, schema)
    kind, fmt = schema.get("type"), schema.get("format")
    if "enum" in schema and all(isinstance(v, str) for v in schema["enum"]):
        allowed = ", ".join(quote(v) for v in schema["enum"])
        return f'{{ rule: "enum", options: {{ allowed: [{allowed}], case_sensitive: true }} }}'
    if kind == "string":
        if fmt == "email":
            return '{ rule: "email", options: { max_length: 254 } }'
        if fmt == "date-time":
            return f'{{ rule: "regex", options: {{ pattern: "{ISO_INSTANT}" }} }}'
        if fmt == "uri":
            return '{ rule: "http_url", options: { allow_http: false, allow_https: true } }'
        low = max(1, int(schema.get("minLength", 1)))
        high = min(int(schema.get("maxLength", 4096)), 1_000_000)
        return f'{{ rule: "required_string", options: {{ min_length: {low}, max_length: {high} }} }}'
    if kind == "integer":
        bounds = []
        if "minimum" in schema:
            bounds.append(f"min_value: {int(schema['minimum'])}")
        if "maximum" in schema:
            bounds.append(f"max_value: {int(schema['maximum'])}")
        options = f", options: {{ {', '.join(bounds)} }}" if bounds else ""
        return f'{{ rule: "integer"{options} }}'
    if kind == "number":
        return '{ rule: "number" }'
    if kind == "boolean":
        return '{ rule: "boolean" }'
    if kind == "array" and resolve(spec, schema.get("items", {})).get("type") == "string":
        return '{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 100 } }'
    return '{ rule: "max_serialized_length", options: { max_length: 65536 } }'


def field(spec: dict, schema: dict, required: bool) -> str:
    suffix = ", required: true" if required else ""
    return f"{{ pipeline: [{rule(spec, schema)}]{suffix} }}"


def operations(spec: dict, tag: str | None, limit: int) -> list[dict]:
    found = []
    for path, item in sorted(spec.get("paths", {}).items()):
        shared = item.get("parameters", [])
        for method in METHODS:
            operation = item.get(method)
            if not operation or operation.get("deprecated"):
                continue
            if tag and tag not in operation.get("tags", []):
                continue
            name = snake(operation.get("operationId") or f"{method}_{path}")
            parameters = [resolve(spec, p) for p in shared + operation.get("parameters", [])]
            body = resolve(spec, operation.get("requestBody", {}))
            content = body.get("content", {})
            body_schema = resolve(spec, content.get("application/json", {}).get("schema", {}))
            found.append({
                "id": name,
                "method": method.upper(),
                "path": path,
                "summary": operation.get("summary", ""),
                "path_params": [p for p in parameters if p.get("in") == "path"],
                "query_params": [p for p in parameters if p.get("in") == "query"],
                "body": body_schema if body_schema.get("type") == "object" else None,
                "body_required": set(body_schema.get("required", [])),
            })
    unique, names = [], set()
    for operation in found:
        if operation["id"] in names:
            continue
        names.add(operation["id"])
        unique.append(operation)
    return unique[:limit]


def auth_entries(spec: dict, hosts: set[str]) -> list[str]:
    entries = []
    for scheme in spec.get("components", {}).get("securitySchemes", {}).values():
        scheme = resolve(spec, scheme)
        kind = scheme.get("type")
        if kind == "http" and scheme.get("scheme", "").lower() == "bearer":
            entries.append('{ kind: "bearer", apply: "bearer" }')
        elif kind == "http" and scheme.get("scheme", "").lower() == "basic":
            entries.append('{ kind: "basic", apply: "basic" }')
        elif kind == "apiKey" and scheme.get("in") == "header":
            entries.append(f'{{ kind: "api_key_header", apply: "api_key_header", header: {quote(scheme["name"].lower())} }}')
        elif kind == "apiKey" and scheme.get("in") == "query":
            entries.append(f'{{ kind: "api_key_query", apply: "api_key_query", param: {quote(scheme["name"])} }}')
        elif kind == "oauth2" and "authorizationCode" in scheme.get("flows", {}):
            flow = scheme["flows"]["authorizationCode"]
            urls = [flow.get("authorizationUrl", ""), flow.get("tokenUrl", "")]
            if not all(u.startswith("https://") for u in urls):
                continue
            hosts.update(urlparse(u).hostname for u in urls)
            scopes = ", ".join(quote(s) for s in list(flow.get("scopes", {}))[:20])
            entries.append(
                "{\n"
                '                kind: "oauth2_code",\n'
                '                apply: "bearer",\n'
                f"                authorize_url: {quote(urls[0])},\n"
                f"                token_url: {quote(urls[1])},\n"
                '                pkce: "S256",\n'
                '                scope_separator: " ",\n'
                f"                default_scopes: [{scopes}]\n"
                "            }"
            )
    return list(dict.fromkeys(entries)) or ['{ kind: "bearer", apply: "bearer" }']


def request_function(prefix: str, operation: dict, base_path: str) -> str:
    relative = operation["path"]
    if base_path and relative.startswith(base_path):
        relative = relative[len(base_path):]
    segments = []
    for part in relative.strip("/").split("/"):
        if not part:
            continue
        match = re.fullmatch(r"\{([^}]+)\}", part)
        segments.append(f"<string> $p.input.{snake(match.group(1))}" if match else quote(part))
    lines = [f"DEFINE FUNCTION OVERWRITE fn::{prefix}_{operation['id']}_request($p: object) -> object {{"]
    description = [
        f'        method: "{operation["method"]}"',
        f"        path: [{', '.join(segments)}]",
    ]
    if operation["query_params"]:
        pairs = ", ".join(f"{quote(p['name'])}: $p.input.{snake(p['name'])}" for p in operation["query_params"])
        lines.append(f"    LET $query = object::from_entries(array::map(array::filter(object::entries({{ {pairs} }}), |$e| $e[1] IS NOT NONE), |$e| [$e[0], <string> $e[1]]));")
        description.append("        query: $query")
    if operation["body"]:
        properties = operation["body"].get("properties", {})
        pairs = ", ".join(f"{quote(name)}: $p.input.{snake(name)}" for name in properties)
        lines.append(f"    LET $body = object::from_entries(array::filter(object::entries({{ {pairs} }}), |$e| $e[1] IS NOT NONE));")
        description.append("        body: { json: $body }")
    description.append('        auth: "default"')
    lines.append("    RETURN {\n" + ",\n".join(description) + "\n    };")
    summary = operation["summary"].replace('"', "'")[:200] or operation["id"]
    lines.append(f'}} COMMENT {quote("Brouillon : " + operation["method"] + " " + operation["path"] + " — " + summary)} PERMISSIONS FULL;')
    return "\n".join(lines)


def response_function(prefix: str, operation: dict) -> str:
    return f'''DEFINE FUNCTION OVERWRITE fn::{prefix}_{operation["id"]}_response($p: object) -> object {{
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status >= 200 AND $status < 300 {{ RETURN fn::result_ok({{ output: $p.response.body }}); }};
    IF $status = 401 OR $status = 403 {{ RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, {{ status: $status }}); }};
    IF $status = 429 {{ RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, {{ status: $status, retry_after: $p.response.headers["retry-after"] }}); }};
    IF $status >= 500 {{ RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, {{ status: $status }}); }};
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, {{ status: $status }});
}} COMMENT "Brouillon : lit la réponse de {operation["id"]} (à préciser : sortie utile, pagination, erreurs du fournisseur)" PERMISSIONS FULL;'''


def draft(spec: dict, connector: str, version: str, tag: str | None, limit: int) -> str:
    servers = spec.get("servers") or [{}]
    base = servers[0].get("url", "")
    parsed = urlparse(base)
    if parsed.scheme != "https" or not parsed.hostname:
        sys.exit("servers[0].url : adresse HTTPS absolue attendue")
    hosts = {parsed.hostname}
    auth = auth_entries(spec, hosts)
    major = version.split(".")[0]
    prefix = f"connect_op_{connector}_v{major}"
    found = operations(spec, tag, limit)
    if not found:
        sys.exit("aucune opération retenue")
    title = spec.get("info", {}).get("title", connector)
    blocks = []
    for operation in found:
        fields = []
        for parameter in operation["path_params"] + operation["query_params"]:
            fields.append(f"{snake(parameter['name'])}: {field(spec, parameter.get('schema', {}), bool(parameter.get('required')))}")
        if operation["body"]:
            for name, schema in operation["body"].get("properties", {}).items():
                fields.append(f"{snake(name)}: {field(spec, schema, name in operation['body_required'])}")
        joined = ",\n                        ".join(fields)
        inputs = f"{{\n                        {joined}\n                    }}" if fields else "{}"
        effect = "read" if operation["method"] == "GET" else "write"
        blocks.append(
            "            {\n"
            f'                id: "{operation["id"]}",\n'
            f'                effect: "{effect}",\n'
            f'                labels: {{ name: "connect.{connector}.{operation["id"]}" }},\n'
            f"                input: {{ fields: {inputs}, unknown_keys: \"reject\" }}\n"
            "            }"
        )
    first_read = next((o["id"] for o in found if o["method"] == "GET" and not o["path_params"]), None)
    test = f'\n        test: {{ operation: "{first_read}" }},' if first_read else ""
    exact = ", ".join(quote(h) for h in sorted(hosts))
    data = f'''DEFINE FUNCTION OVERWRITE fn::{prefix}_definition() -> object {{
    RETURN {{
        id: "{connector}",
        version: "{version}",
        labels: {{ name: "connect.{connector}.name", description: "connect.{connector}.description" }},
        categories: [],
        stability: "beta",
        hosts: {{ exact: [{exact}], suffixes: [] }},
        base_url: {quote(base.rstrip("/"))},
        auth: [
            {(",\n            ").join(auth)}
        ],{test}
        operations: [
{",\n".join(blocks)}
        ]
    }};
}} COMMENT {quote(f"{title} {version} : données du connecteur (brouillon généré depuis OpenAPI, à relire)")} PERMISSIONS FULL;'''
    header = f"""-- ============================================================================
-- CONNECTEUR : {connector}, version {version} (BROUILLON généré depuis OpenAPI)
-- MODULE     : lyxal_connect
-- ============================================================================
-- {title} : brouillon écrit par scripts/connect/openapi_draft.py, à relire avant toute PR
-- (CONNECTORS.md, « Brouillon depuis OpenAPI ») : opérations utiles seulement, noms stables,
-- libellés dans seeds/connect_i18n.surql, catégories, débit, opération d'essai et « qui
-- suis-je », pagination (next), erreurs propres au fournisseur, cas enregistrés
-- (tests/connectors/{connector}.test.surql, tests/fixtures/recorded/{connector}/).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).
"""
    functions = [data]
    for operation in found:
        functions.append(request_function(prefix, operation, parsed.path.rstrip("/")))
        functions.append(response_function(prefix, operation))
    return header + "\n" + "\n\n".join(functions) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("description", type=Path, help="description OpenAPI 3 (JSON, ou YAML avec PyYAML)")
    parser.add_argument("--id", required=True, help="identifiant du connecteur (snake_case, nom du fichier)")
    parser.add_argument("--version", default="0.1.0", help="version MAJEURE.MINEURE.CORRECTIF (0.1.0)")
    parser.add_argument("--tag", help="ne garder que les opérations de cette étiquette OpenAPI")
    parser.add_argument("--max-operations", type=int, default=20, help="opérations au plus (20)")
    parser.add_argument("-o", "--output", type=Path, help="fichier écrit (sinon la sortie standard)")
    arguments = parser.parse_args()
    if snake(arguments.id) != arguments.id:
        sys.exit(f"--id : snake_case attendu ({snake(arguments.id)})")
    if not re.fullmatch(r"[0-9]{1,6}\.[0-9]{1,6}\.[0-9]{1,6}", arguments.version):
        sys.exit("--version : MAJEURE.MINEURE.CORRECTIF attendu")
    text = draft(load(arguments.description), arguments.id, arguments.version, arguments.tag, arguments.max_operations)
    if arguments.output:
        arguments.output.write_text(text)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
