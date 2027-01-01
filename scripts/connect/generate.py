"""Générateur des paquets de connecteurs de lyxal_connect depuis la description d'une API (PR G1,
PR G2).

Outil hors exécution (plan `crates/lyxal_connect/implementation_plan.md` §6.1 à §6.3) : il n'est
jamais appelé par Lyxal en marche, ne fait aucun appel réseau et ne traduit rien. Il lit :

* la description de l'API : OpenAPI 3.0, 3.1 et 3.2 (JSON ; YAML si le module `yaml` (PyYAML) est
  installé), ou Swagger 2.0, converti en OpenAPI 3 avant la lecture ; et, PR G2, ramenés à la
  même forme avant la lecture (extensions `x-lyxal-*`) : un schéma GraphQL (SDL `.graphql`,
  `.graphqls`, `.gql`, ou résultat d'introspection JSON : une opération par requête et mutation
  racine, document minimal à relire, corps `graphql`, pagination `graphql_cursor`, erreurs
  `graphql_errors`), un document Google Discovery (`discovery#restDescription`) et des fichiers
  Dropbox Stone (un fichier `.stone` ou un répertoire de fichiers `.stone` : routes RPC en `POST`,
  suite `…/continue` en pagination `continue_operation`) ;
* le fichier de réglages du connecteur `connectors/<id>/generate.toml` (source et licence de la
  spécification, services par étiquette ou préfixe de chemin, opérations exclues avec leur raison,
  table des noms stables, libellés français, authentification, pagination, erreurs et sorties
  propres, débit, essai, « qui suis-je ») et, s'il le nomme (`[permissions]`), la table des
  permissions du fournisseur (Microsoft Graph : portée de moindre privilège par opération) ;

et écrit, conforme au contrôle des paquets (`ConnectorPackage::check`) sans retouche :

* le paquet `connectors/<id>/` : `connector.json`, `services/<service>.json` (toutes les
  opérations non exclues : service complet), libellés `en` (résumé de la spécification) et `fr`
  (table `[labels_fr]` des réglages ; à défaut le libellé anglais précédé de « (à traduire) »,
  refusé par la CI) ;
* les cas enregistrés `tests/fixtures/recorded/<id>/<opération>.json` (un par opération ; par
  service, un cas `404` et un cas `429` de plus, `<opération>.404.json`, `<opération>.429.json`),
  dont la requête attendue est calculée ici **indépendamment** des fonctions déclarées du module
  (deux chemins de calcul : un écart révèle un défaut), rejoués par `tests/it/execute.rs` ;
* le rapport `connectors/<id>/coverage.md` : version et empreinte de la spécification lue (PR G3,
  relues par `scripts/connect/spec_watch.py` et `scripts/connect/coverage.py`), opérations
  couvertes, exclues et pourquoi, écarts
  depuis la génération précédente, **points à relire** (cases à cocher, gardées d'une génération
  à l'autre ; la CI refuse un point non coché) ;
* la table `[names]` de `generate.toml` (noms stables : une régénération ne change jamais un nom
  publié).

`generate.toml` et `coverage.md` ne font pas partie du paquet (ni liasse, ni empreinte).

Sortie (lot F3) : une réponse à un seul tableau n'est réduite à ce tableau que si la liste est
désignée, si l'opération est paginée d'après sa propre description, ou si le reste n'est que
l'enveloppe de la liste (`[output] envelope`) ; sinon elle est rendue entière. Une pagination par
rang sans liste désignée arrête la génération (CONNECTORS.md §11).

Forme et bornes (lot F5) : une réponse de succès est du JSON, sauf forme décrite autre (texte,
fichier) ou absente (`output.format`, `[output] undescribed`, `[output.formats]`) ; une liste par
rang ne déclare sa taille de page que si son maximum est connu (`[pagination] size_max`,
`short_pages`, `max_rank`) ; `[paths] double_encode` nomme les paramètres de chemin encodés deux
fois au besoin.

Régénération : la version lue de la spécification est notée ; un écart (opération ajoutée,
retirée, modifiée) est affiché et noté dans le rapport, et la version du connecteur augmente :
une opération retirée ou une entrée obligatoire ajoutée est une rupture (version majeure ; en
pré-production, `0.y.z`, la mineure), le reste un ajout (mineure ; en pré-production, le
correctif). Les opérations écrites à la main (fonctions propres, ou listées par `keep`) et les
clés de l'en-tête que le générateur n'écrit pas (`triggers`, `address_labels`, `maintainers`…)
sont gardées telles quelles.

Usage :

    python3 -I scripts/connect/generate.py crates/lyxal_connect/connectors/<id> [--spec FICHIER]
    python3 -I scripts/connect/generate.py crates/lyxal_connect/connectors/<id> --check

`--check` régénère en mémoire et compare aux fichiers écrits (sortie 1 si un fichier diffère,
3 si la spécification n'est pas disponible localement).
"""

from __future__ import annotations

import argparse
import base64
import copy
import functools
import gzip
import hashlib
import importlib.util
import json
import re
import sys
import tomllib
from pathlib import Path
from urllib.parse import quote, quote_plus, urlparse

METHODS = ("get", "post", "put", "patch", "delete")
OTHER_METHODS = ("head", "options", "trace")
GENERATION_FILES = ("generate.toml", "coverage.md")
PLACEHOLDER_FR = "(à traduire) "
RESERVED_HEADERS = {
    "authorization", "proxy-authorization", "cookie", "host", "content-length",
    "transfer-encoding", "connection", "te", "upgrade", "content-type", "accept",
}
MAX_DEPTH = 4
# Type de contenu des documents JSON:API (https://jsonapi.org), exigé en requête par ces services
JSON_API = "application/vnd.api+json"
# Corps d'une modification partielle (RFC 7386), exigé par certains services (Systeme.io, 415 sinon)
MERGE_PATCH = "application/merge-patch+json"
# Moyens OAuth qui demandent des portées (portées offertes à l'autorisation : offered_scopes)
OAUTH_SCOPED = ("oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer")
# Types de SurrealDB (type::of) admis par une union oneOf / anyOf de formes mêlées
UNION_TYPES = {"string": "string", "integer": "int", "number": "number", "boolean": "bool", "object": "object", "array": "array"}
SURREAL_TYPES = {"string": ["string"], "int": ["int"], "number": ["decimal", "float", "int"], "bool": ["bool"],
                 "object": ["object"], "array": ["array"]}
MAX_STRING = 4096
# Contenu de fichier en Base64 dans un corps JSON ([inputs] base64_content) : caractères au plus.
# Le transport borne le corps sérialisé à 4 Mio (4 194 304 octets, MAX_BODY_BYTES de
# src/request.rs) : 4 000 000 de caractères (un fichier de 3 000 000 d'octets, 2,86 Mio) laissent
# 194 304 octets aux autres champs du corps
BASE64_CONTENT_MAX = 4_000_000
MAX_ARRAY = 1000
MAX_SERIALIZED = 65536
# Texte qui se lit comme un nombre (valeur d'une liste déclarée pour un type numérique)
NUMERIC_TEXT = re.compile(r"^-?\d+(?:\.\d+)?$")
# Portées offertes d'un moyen OAuth (offered_scopes), au plus (contrôle des paquets)
MAX_OFFERED_SCOPES = 500
# Ensembles de portées en alternatives d'une opération (scopes_any), au plus (contrôle des paquets)
MAX_SCOPE_SETS = 50
UUID_PATTERN = "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
# Forme attendue de l'exemple d'un format : un exemple qui la contredit fait écarter le format
DATE_OR_DATETIME_PATTERN = r"^\d{4}-\d{2}-\d{2}(?:[Tt ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:[Zz]|[+-]\d{2}:?\d{2})?)?$"
FORMAT_SHAPES = {"uuid": UUID_PATTERN, "date": r"^\d{4}-\d{2}-\d{2}$", "date-time": r"^\d{4}-\d{2}-\d{2}[Tt ]\d{2}:\d{2}"}
NAMES_MARKER = "# --- Noms stables : table tenue par generate.py (dernière table du fichier) ---"
TEST_SECRET = {"bearer": "jeton-essai", "api_key": "cle-essai", "session": "jeton-session-essai"}
# Identifiant du client de l'application d'essai du rejeu (tests/it/execute.rs) : valeur d'un champ
# supplémentaire de la demande de jeton (token_params) et identifiant de la clé d'une signature
TEST_CLIENT_ID = "client-essai"
# Identifiant et mot de passe de la connexion des cas d'un moyen basic (rejeu : tests/it/execute.rs)
TEST_BASIC = ("identifiant-essai", "mot-de-passe-essai")
# Préfixes de vrais jetons (même liste que regex_free_patterns de tests/it/execute.rs) : une valeur
# d'exemple de la spécification qui commence ainsi est remplacée dans les cas enregistrés.
TOKEN_PREFIXES = (
    "sk_live_", "sk_test_", "rk_live_", "rk_test_", "xoxb-", "xoxp-", "ya29.", "eyJ", "EwB",
    "ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_", "ntn_", "xkeysib-", "xsmtpsib-",
    "pat-na1-", "pat-eu1-", "whsec_", "ory_at_", "ory_rt_", "shpat_", "shpca_", "shppa_", "shpss_",
    "AKIA",  # identifiant de clé d'accès AWS (adresse présignée d'un exemple)
)
# Début de vrais jetons trop court pour être cherché partout (jetons d'accès de Meta : « EAA… ») :
# une valeur d'exemple qui commence ainsi est remplacée (tests/it/execute.rs cherche « "EAA »).
TOKEN_STARTS = ("EAA",)
TOKEN_STAND_IN = "jeton-exemple"
# Propriétés d'enveloppe d'une réponse de liste (lot F3) : à côté de la liste des éléments, elles ne
# disent que la page, le compte ou la réussite de l'appel. Toute autre propriété fait rendre la
# réponse entière (Generator.enveloped). Noms en snake_case, sans « _ » de tête.
ENVELOPE_CONTAINERS = {"meta", "pagination", "paging", "page_info", "links", "response_metadata", "cursor", "cursors"}
ENVELOPE_PAGE = {
    "cursor", "next", "next_page", "next_cursor", "next_page_token", "next_link", "next_url", "next_page_url", "next_sync_token",
    "prev", "previous", "prev_page", "prev_cursor", "prev_page_token", "previous_page", "previous_cursor",
    "has_more", "has_next", "has_prev", "has_previous", "has_next_page", "has_prev_page", "has_previous_page",
    "page", "pages", "page_number", "page_index", "page_size", "page_token", "current_page", "last_page", "total_pages",
    "per_page", "items_per_page", "limit", "offset",
}
ENVELOPE_COUNTS = {"count", "total", "total_items", "total_rows", "total_size", "total_results", "total_docs", "total_elements", "total_records"}
ENVELOPE_COUNT_PATTERN = re.compile(r"^total_(?:[a-z0-9]+_)*count$|^(?:[a-z0-9]+_)*list_count$")
ENVELOPE_OUTCOMES = {"success", "ok", "error", "asynchronous"}
# Contenu des cas de téléversement et de téléchargement de fichier (PR V1-3)
MEDIA_EXAMPLE_TEXT = "Bonjour !"
MEDIA_EXAMPLE_BASE64 = "Qm9uam91ciAh"


def load_sibling(name: str):
    """Module voisin de ce fichier (`python3 -I` n'ajoute pas ce répertoire au chemin d'import)."""
    key = f"lyxal_connect_{name}"
    if key not in sys.modules:
        found = importlib.util.spec_from_file_location(key, Path(__file__).resolve().parent / f"{name}.py")
        module = importlib.util.module_from_spec(found)
        sys.modules[key] = module
        found.loader.exec_module(module)
    return sys.modules[key]


# Reconnaissance des secrets d'une réponse, partagée avec la CI (lot F4)
secret_names = load_sibling("secret_names")
# Paramètres contraires au curseur de page, partagés avec la CI (lot C9 a)
paging_names = load_sibling("paging_names")


class GenerateError(Exception):
    """Réglages ou spécification inutilisables."""


class SpecUnavailable(GenerateError):
    """Spécification non disponible localement (non recopiée dans le dépôt), ou illisible sur le
    poste (description YAML sans le module PyYAML)."""


class YamlUnavailable(SpecUnavailable):
    """Description YAML sans le module PyYAML."""


# ---------------------------------------------------------------------------
# Noms
# ---------------------------------------------------------------------------

def snake(text: str) -> str:
    """Nom `snake_case` du contrôle des paquets : segments `[a-z][a-z0-9]*` séparés par `_`."""
    # Sigle au pluriel (addonIDs d'Acuity Scheduling, lot C10 a) : un seul segment
    text = re.sub(r"(?<=[a-z0-9])IDs(?![a-z])", "Ids", str(text))
    text = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", text)
    text = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", text)
    text = re.sub(r"[^A-Za-z0-9]+", "_", text).strip("_").lower()
    text = re.sub(r"_+", "_", text)
    text = re.sub(r"_(?=[0-9])", "", text)
    if not text or not text[0].isalpha():
        text = "n" + text
    return text[:64].rstrip("_")


def is_snake(text: str) -> bool:
    return bool(re.fullmatch(r"[a-z][a-z0-9]*(_[a-z][a-z0-9]*)*", text)) and len(text) <= 64


def singular(word: str) -> str:
    if word.endswith("ies") and len(word) > 4:
        return word[:-3] + "y"
    if word.endswith(("sses", "xes", "ches", "shes")):
        return word[:-2]
    if word.endswith("s") and not word.endswith(("ss", "us", "is")) and len(word) > 3:
        return word[:-1]
    return word


def omit_example(example, paths: list[list[str]]):
    """Exemple de corps sans les propriétés désignées ([inputs.body_omitted]) ; une liste
    d'objets est traversée : la propriété est retirée de chaque élément (lot C9 a, Zendesk)."""
    if isinstance(example, list):
        return [omit_example(item, paths) for item in example]
    if not isinstance(example, dict):
        return example
    kept = {}
    for name, value in example.items():
        below = [path[1:] for path in paths if path[0] == name]
        if [] not in below:
            kept[name] = omit_example(value, below) if below else value
    return kept


def plain_segments(segments: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """Segments pour le nommage et la sortie : un paramètre suivi d'un suffixe collé redevient
    un littéral (`{name}:batchUpdate`), comme un segment ordinaire du chemin."""
    plain: list[tuple[str, str]] = []
    before = ""
    for kind, text in segments:
        if kind == "prefix":
            before = text
        elif kind == "suffix":
            plain[-1] = ("lit", before + "{" + plain[-1][1] + "}" + text)
            before = ""
        else:
            plain.append((kind, text))
    return plain


def derived_name(method: str, segments: list[tuple[str, str]]) -> str:
    """Nom `<ressource>_<action>` dérivé du chemin et de la méthode (`GET /customers/{id}` →
    `customer_get`)."""
    segments = plain_segments(segments)
    # Segments de version écartés : v1, v2.1, et versions datées (2026-09, 2027-03-beta : HubSpot)
    literals = [snake(s) for kind, s in segments if kind == "lit" and not re.fullmatch(r"v[0-9]+(\.[0-9]+)*|[0-9]{4}-[0-9]{2}(-[a-z]+)?", s)]
    ends_param = bool(segments) and segments[-1][0] == "param"
    action = None
    if method == "post" and len(segments) >= 2 and segments[-1][0] == "lit" and segments[-2][0] == "param":
        action = literals.pop()
    elif method == "get":
        last = literals[-1] if literals else ""
        action = "get" if ends_param or not last.endswith("s") else "list"
    elif method == "post":
        action = "update" if ends_param else "create"
    elif method in ("put", "patch"):
        action = "update"
    else:
        action = "delete"
    words = [singular(w) for w in literals] or ["root"]
    name = snake("_".join(words + [action]))
    while len(name) > 64 and len(words) > 1:
        words = words[1:]
        name = snake("_".join(words + [action]))
    return name[:64].rstrip("_")


# ---------------------------------------------------------------------------
# Lecture de la spécification
# ---------------------------------------------------------------------------

def spec_bytes(path: Path) -> bytes:
    """Octets d'une description ; une description recopiée compressée (`<nom>.<suffixe>.gz`,
    PR V1-4 : Microsoft Graph, 45 Mio en YAML) est lue décompressée."""
    data = path.read_bytes()
    return gzip.decompress(data) if path.suffix.lower() == ".gz" else data


def spec_suffix(path: Path) -> str:
    """Suffixe qui dit la forme d'une description (`.yaml` pour `openapi.yaml.gz`)."""
    return Path(path.stem).suffix.lower() if path.suffix.lower() == ".gz" else path.suffix.lower()


def load_document(path: Path) -> dict:
    text = spec_bytes(path).decode("utf-8")
    if spec_suffix(path) in (".yaml", ".yml"):
        try:
            import yaml  # noqa: PLC0415 (facultatif : seules les descriptions YAML l'exigent)
        except ImportError as error:
            raise YamlUnavailable("description YAML : le module yaml (PyYAML) n'est pas installé ; convertir en JSON") from error
        # Lecteur en C quand il est compilé (même résultat, bien plus rapide sur une grande description)
        base = getattr(yaml, "CSafeLoader", yaml.SafeLoader)

        class Loader(base):  # type: ignore[misc, valid-type]
            """Dates et horodatages gardés en texte, tels qu'écrits (exemples de l'Insee : JSON sans
            type date) ; signe « = » seul lu comme un texte (Zendesk, lot C9 a : type « valeur » de
            YAML 1.1, sans équivalent JSON, que le lecteur sûr ne construit pas)."""

        Loader.yaml_implicit_resolvers = {
            first: [(tag, rx) for tag, rx in resolvers if tag not in ("tag:yaml.org,2002:timestamp", "tag:yaml.org,2002:value")]
            for first, resolvers in base.yaml_implicit_resolvers.items()
        }
        document = text_status_codes(yaml.load(text, Loader=Loader))  # noqa: S506 (SafeLoader ou CSafeLoader)
    else:
        document = json.loads(text)
    if not isinstance(document, dict):
        raise GenerateError("description : objet attendu")
    return discovery_canonical(document)


def discovery_canonical(document: dict) -> dict:
    """Document Google Discovery à clés triées : le service rend ses propriétés dans un ordre tiré à
    chaque téléchargement (lot F6), la génération et l'empreinte n'en dépendent pas. Toute autre
    description est rendue telle quelle."""
    if document.get("kind") != "discovery#restDescription":
        return document
    return json.loads(json.dumps(document, ensure_ascii=False, sort_keys=True))


def text_status_codes(node):
    """Codes de réponse écrits sans guillemets dans une description YAML (`200:` de l'API Géo, lot
    C2) : lus comme des entiers, ramenés au texte, comme en JSON."""
    if isinstance(node, dict):
        out = {}
        for key, value in node.items():
            if key == "responses" and isinstance(value, dict):
                value = {str(c) if isinstance(c, int) and not isinstance(c, bool) else c: r for c, r in value.items()}
            out[key] = text_status_codes(value)
        return out
    if isinstance(node, list):
        return [text_status_codes(v) for v in node]
    return node


def rewrite_refs(node, old: str, new: str):
    if isinstance(node, dict):
        return {k: (v.replace(old, new, 1) if k == "$ref" and isinstance(v, str) else rewrite_refs(v, old, new))
                for k, v in node.items()}
    if isinstance(node, list):
        return [rewrite_refs(v, old, new) for v in node]
    return node


def bracket_schema(form: dict, required: list) -> dict:
    """Schéma JSON d'un formulaire aux noms à crochets (écriture de Grape, Mapotempo, lot P6) :
    `ids[]` liste, `planning[ref]` objet, `quantities[][quantity]` liste d'objets. Le champ d'un
    élément de liste est décrit comme une liste de ses valeurs (`quantities[][quantity]`, type
    `array`) : son type est celui de `items`. Un fichier (type `file`) n'a pas de forme JSON : non
    repris."""
    root: dict = {"type": "object", "properties": {}, "required": []}
    for name, schema in form.items():
        if schema.get("type") == "file":
            continue
        tokens = [name.split("[", 1)[0], *re.findall(r"\[([^\]]*)\]", name)]
        if tokens[-1] == "":
            tokens.pop()
        elif "" in tokens and schema.get("type") == "array":
            schema = {**schema["items"], **({"description": schema["description"]} if "description" in schema else {})}
        node = root
        for index, token in enumerate(tokens[:-1]):
            if token == "":
                continue
            repeated = tokens[index + 1] == ""
            child = node["properties"].setdefault(token, {"type": "array", "items": {"type": "object", "properties": {}, "required": []}} if repeated else {"type": "object", "properties": {}, "required": []})
            node = child["items"] if repeated else child
        node["properties"][tokens[-1]] = schema
        if name in required:
            node["required"].append(tokens[-1])
    return root


def swagger_to_openapi(spec: dict, form_json: bool = False) -> dict:
    """Conversion d'une description Swagger 2.0 en OpenAPI 3.0 (ce que le générateur lit). Avec
    `form_json` ([source] form_json : service qui accepte aussi du JSON), les champs de formulaire
    deviennent un corps JSON (`bracket_schema`) ; ceux d'un `GET`, des paramètres de requête."""
    spec = rewrite_refs(copy.deepcopy(spec), "#/definitions/", "#/components/schemas/")
    spec = rewrite_refs(spec, "#/parameters/", "#/components/parameters/")
    spec = rewrite_refs(spec, "#/responses/", "#/components/responses/")
    scheme = (spec.get("schemes") or ["https"])[0]
    host = spec.get("host", "")
    servers = [{"url": f"{scheme}://{host}{spec.get('basePath', '')}"}] if host else []
    schemes = {}
    for name, definition in (spec.get("securityDefinitions") or {}).items():
        kind = definition.get("type")
        if kind == "basic":
            schemes[name] = {"type": "http", "scheme": "basic"}
        elif kind == "apiKey":
            schemes[name] = {"type": "apiKey", "in": definition.get("in"), "name": definition.get("name")}
        elif kind == "oauth2":
            flow = definition.get("flow")
            target = {"accessCode": "authorizationCode", "application": "clientCredentials",
                      "implicit": "implicit", "password": "password"}.get(flow, flow)
            body = {"scopes": definition.get("scopes", {})}
            if definition.get("authorizationUrl"):
                body["authorizationUrl"] = definition["authorizationUrl"]
            if definition.get("tokenUrl"):
                body["tokenUrl"] = definition["tokenUrl"]
            schemes[name] = {"type": "oauth2", "flows": {target: body}}
    consumes = spec.get("consumes") or ["application/json"]
    produces = spec.get("produces") or ["application/json"]

    def response(item: dict) -> dict:
        out = {"description": item.get("description", "")}
        if "schema" in item:
            out["content"] = {produces[0]: {"schema": item["schema"]}}
            if "examples" in item and produces[0] in item["examples"]:
                out["content"][produces[0]]["example"] = item["examples"][produces[0]]
        if "headers" in item:
            out["headers"] = {k: {"schema": v} for k, v in item["headers"].items()}
        return out

    reusable = spec.get("parameters") or {}

    def target(parameter: dict) -> dict:
        """Paramètre réutilisable remplacé par sa cible : son « in » décide de la conversion."""
        ref = parameter.get("$ref", "")
        prefix = "#/components/parameters/"
        if not ref:
            return parameter
        if not ref.startswith(prefix) or ref[len(prefix):] not in reusable:
            raise GenerateError(f"paramètre réutilisable introuvable : {ref}")
        return reusable[ref[len(prefix):]]

    def plain(parameter: dict) -> dict:
        schema = {k: v for k, v in parameter.items() if k in ("type", "format", "enum", "items", "minimum", "maximum", "minLength", "maxLength", "pattern", "default")}
        converted = {k: v for k, v in parameter.items() if k in ("name", "in", "required", "description")}
        converted["schema"] = schema
        if parameter.get("in") == "query" and parameter.get("type") == "array" and parameter.get("collectionFormat", "csv") in ("csv", "multi"):
            # Liste en paramètre de requête : « a,b » dans un seul paramètre (csv, défaut de
            # Swagger 2.0 ; lu en texte à virgules avec [inputs] comma_lists) ou répétée (multi)
            # ; un nom qui finit par « [] » (Grape) est toujours répété
            repeated = parameter.get("collectionFormat", "multi" if parameter["name"].endswith("[]") else "csv") == "multi"
            converted["style"], converted["explode"] = "form", repeated
        return converted

    def operation(item: dict, shared: list, method: str) -> dict:
        out = {k: v for k, v in item.items() if k not in ("parameters", "responses", "consumes", "produces")}
        parameters, form, body = [], {}, None
        types = item.get("consumes") or consumes
        for parameter in (target(p) for p in shared + item.get("parameters", [])):
            where = parameter.get("in")
            if where == "body":
                body = {"content": {types[0]: {"schema": parameter.get("schema", {})}}, "required": bool(parameter.get("required"))}
            elif where == "formData" and form_json and method == "get":
                parameters.append(plain({**parameter, "in": "query"}))
            elif where == "formData":
                form[parameter["name"]] = {k: v for k, v in parameter.items() if k not in ("in", "name", "required")}
                if parameter.get("required"):
                    form.setdefault("__required", []).append(parameter["name"])
            else:
                parameters.append(plain(parameter))
        if form:
            required = form.pop("__required", [])
            if form_json:
                if not any(t.split(";")[0].strip() == "application/json" for t in types):
                    raise GenerateError("[source] form_json : opération qui n'accepte pas de JSON")
                schema = bracket_schema(form, required)
                body = {"content": {"application/json": {"schema": schema}}} if schema["properties"] else None
            else:
                media = "multipart/form-data" if "multipart/form-data" in types or any(v.get("type") == "file" for v in form.values()) else "application/x-www-form-urlencoded"
                body = {"content": {media: {"schema": {"type": "object", "properties": form, "required": required}}}}
        if parameters:
            out["parameters"] = parameters
        if body:
            out["requestBody"] = body
        out["responses"] = {code: response(r) if "$ref" not in r else r for code, r in (item.get("responses") or {}).items()}
        return out

    paths = {}
    for path, item in (spec.get("paths") or {}).items():
        shared = item.get("parameters", [])
        paths[path] = {m: operation(item[m], shared, m) for m in METHODS + OTHER_METHODS if m in item}
    components = {
        "schemas": spec.get("definitions", {}),
        "securitySchemes": schemes,
        "responses": {k: response(v) for k, v in (spec.get("responses") or {}).items()},
        "parameters": {k: plain(v) for k, v in reusable.items() if v.get("in") not in ("body", "formData")},
    }
    converted = {
        "openapi": "3.0.3",
        "info": spec.get("info", {}),
        "servers": servers,
        "paths": paths,
        "components": components,
        "x-lyxal-converted-from": "swagger 2.0",
    }
    if "security" in spec:
        # Absent, il reste absent : une liste vide voudrait dire « sans authentification ».
        converted["security"] = spec["security"]
    return converted


def hybrid_to_swagger(document: dict) -> dict:
    """Description qui s'annonce OpenAPI 3.x mais garde la forme de Swagger 2.0 (Yuman, lot P6 :
    `host`, `basePath`, corps en paramètre `in: body`, réponses en `schema`, objets communs rangés
    sous `components`) : ramenée à Swagger 2.0. Six écritures fausses sont corrigées : `items` en
    liste d'un seul schéma ; type `float`, lu `number` ; paramètre de chemin de type `object`, dont
    le type est celui de son exemple (`12` : entier) ; nom d'un paramètre de chemin qui ne diffère
    du chemin que par la casse (`ID` pour `{id}`) ; paramètre de chemin oublié par une méthode et
    déclaré par une autre du même chemin (sinon ajouté sans type, donc lu comme un texte) ;
    corps déclaré par un `GET`, jamais envoyé."""
    out = {k: v for k, v in copy.deepcopy(document).items() if k not in ("openapi", "components")}
    common = copy.deepcopy(document.get("components") or {})
    out["swagger"] = "2.0"
    for source, target in (("schemas", "definitions"), ("parameters", "parameters"), ("responses", "responses")):
        out[target] = common.get(source) or {}

    def repair(value):
        if isinstance(value, list):
            return [repair(v) for v in value]
        if not isinstance(value, dict):
            return value
        if isinstance(value.get("items"), list) and len(value["items"]) == 1 and value.get("type") == "array":
            value = {**value, "items": value["items"][0]}
        if value.get("in") == "path" and value.get("type") == "object" and isinstance(value.get("example"), (int, str)):
            value = {**value, "type": "string" if isinstance(value["example"], str) else "integer"}
        if value.get("type") == "float":
            value = {**value, "type": "number"}
        return {k: repair(v) for k, v in value.items()}

    out = repair(out)
    for path, item in out["paths"].items():
        names = {n.lower(): n for n in re.findall(r"\{([^}]+)\}", path)}
        operations = [operation for method, operation in item.items() if method in METHODS]
        known: dict[str, dict] = {}
        for operation in operations:
            listed = []
            for parameter in operation.get("parameters") or []:
                if parameter.get("in") == "body" and operation is item.get("get"):
                    continue
                shared = out["parameters"].get(parameter.get("$ref", "").rsplit("/", 1)[-1], parameter)
                if shared.get("in") == "path":
                    parameter = {**shared, "name": names.get(shared["name"].lower(), shared["name"])}
                    known.setdefault(parameter["name"], parameter)
                listed.append(parameter)
            operation["parameters"] = listed
        for operation in operations:
            declared = {p.get("name") for p in operation["parameters"] if p.get("in") == "path"}
            operation["parameters"] += [known.get(n, {"name": n, "in": "path", "required": True}) for n in names.values() if n not in declared]
    return out


def read_spec(path: Path, settings: dict | None = None) -> tuple[dict, str]:
    """Description lue et ramenée à la forme OpenAPI 3 que lit le générateur : OpenAPI, Swagger
    2.0 (converti), GraphQL (schéma SDL ou résultat d'introspection), Google Discovery et Dropbox
    Stone (fichier `.stone` ou répertoire de fichiers `.stone`) : PR G2."""
    settings = settings or {}
    suffix = path.suffix.lower()
    if path.is_dir() and not any(path.glob("*.stone")):
        files = spec_files(path)
        if not files:
            raise GenerateError("répertoire de la spécification : ni fichier .stone, ni description OpenAPI (.json, .yaml)")
        if spec_suffix(files[0]) == ".json" and load_document(files[0]).get("kind") == "discovery#restDescription":
            return merge_discovery(files, settings), f"Google Discovery en {len(files)} documents"
        return merge_openapi(files, bool((settings.get("source") or {}).get("several_hosts"))), f"OpenAPI en {len(files)} fichiers"
    if path.is_dir() or suffix == ".stone":
        return stone_to_openapi(read_stone(path), settings), "Dropbox Stone"
    if suffix in GRAPHQL_SUFFIXES:
        return graphql_to_openapi(graphql_sdl(path.read_text(encoding="utf-8")), settings), "GraphQL (schéma SDL)"
    document = load_document(path)
    if "__schema" in document or "__schema" in (document.get("data") or {}):
        return graphql_to_openapi(graphql_introspection(document), settings), "GraphQL (introspection)"
    if document.get("kind") == "discovery#restDescription":
        return discovery_to_openapi(document), f"Google Discovery {document.get('id', '?')}"
    if str(document.get("swagger", "")).startswith("2."):
        return swagger_to_openapi(document, bool((settings.get("source") or {}).get("form_json"))), "Swagger 2.0 (converti)"
    version = openapi_version(document)
    if version and "host" in document and "servers" not in document:
        return swagger_to_openapi(hybrid_to_swagger(document)), f"OpenAPI {version} à la forme de Swagger 2.0 (converti)"
    if version is None:
        raise GenerateError("description : OpenAPI 3.0 à 3.2, Swagger 2.0, GraphQL, Google Discovery ou Dropbox Stone attendu")
    return document, f"OpenAPI {version}"


def openapi_version(document: dict) -> str | None:
    """Version OpenAPI 3.0, 3.1 ou 3.2 d'une description, sinon `None`. Les formes propres à 3.2 que
    le générateur ne lit pas (`query`, `additionalOperations`, paramètre `querystring`, `itemSchema`)
    arrêtent la génération plutôt que d'être ignorées (descriptions de PayPal, lot P3)."""
    version = str(document.get("openapi", ""))
    if not re.match(r"3\.[0-2]\.", version):
        return None
    if version.startswith("3.2."):
        for path, item in (document.get("paths") or {}).items():
            unread = sorted({"query", "additionalOperations"} & set(item if isinstance(item, dict) else {}))
            if unread:
                raise GenerateError(f"{path} : forme OpenAPI 3.2 non lue : {', '.join(unread)}")
        text = json.dumps([document.get("paths"), document.get("components")], default=str)
        if '"in": "querystring"' in text or '"itemSchema": {' in text:
            raise GenerateError("description : forme OpenAPI 3.2 non lue : paramètre querystring ou itemSchema")
    return version


def spec_files(path: Path) -> list[Path]:
    """Fichiers lus de la spécification : le fichier, ou les fichiers `.stone` d'un répertoire
    (ceux que lit `read_stone`), à défaut ses descriptions OpenAPI (`.json`, `.yaml`, `.yml`, ou
    compressées `.json.gz` :
    API décrite en plusieurs fichiers, réunis par `merge_openapi`)."""
    if path.is_dir():
        stone = sorted(path.glob("*.stone"))
        if stone:
            return stone
        return sorted(f for f in path.iterdir() if f.is_file() and spec_suffix(f) in (".json", ".yaml", ".yml"))
    return [path]


COMPONENT_KINDS = ("schemas", "parameters", "responses", "requestBodies", "headers", "examples", "links", "callbacks")


def prefixed_refs(node, prefix: str):
    """Références `#/components/<sorte>/<nom>` d'une description renommées `<prefix>__<nom>`."""
    if isinstance(node, dict):
        out = {}
        for key, value in node.items():
            if key == "$ref" and isinstance(value, str):
                match = re.fullmatch(r"#/components/([A-Za-z]+)/(.+)", value)
                out[key] = f"#/components/{match.group(1)}/{prefix}__{match.group(2)}" if match and match.group(1) in COMPONENT_KINDS else value
            else:
                out[key] = prefixed_refs(value, prefix)
        return out
    if isinstance(node, list):
        return [prefixed_refs(v, prefix) for v in node]
    return node


def merge_openapi(files: list[Path], several_hosts: bool = False) -> dict:
    """API décrite en plusieurs descriptions OpenAPI 3 (HubSpot : une par API) réunies en une
    seule : composants préfixés par le nom du fichier (`<fichier>__<nom>`, jamais de collision),
    moyens d'authentification fusionnés (portées réunies), opérations ajoutées dans l'ordre des
    noms de fichier ; une opération déjà présente (même méthode, même chemin) dans un fichier
    précédent est gardée telle quelle et notée (doublon). Les paramètres d'un chemin sont recopiés
    dans chacune de ses opérations. Les descriptions ont la même adresse ; à défaut (lot C2 :
    géocodage, autocomplétion et recherche de la Géoplateforme, une API par chemin d'un même
    hôte), des adresses HTTPS absolues du même hôte : adresse réunie au plus long chemin commun,
    chemins de chaque description préfixés par le reste du chemin de son adresse. Avec
    `several_hosts` ([source] several_hosts, lot C9 a : Twilio, une API par hôte), chaque
    opération garde l'adresse HTTPS de sa description (`servers`, écrite dans `http.base_url`
    hors de l'hôte de [connector] base_url) ; un même chemin et une même méthode sous deux hôtes
    arrêtent la lecture."""
    merged: dict = {"openapi": None, "info": {}, "servers": None, "paths": {}, "components": {"securitySchemes": {}}, "tags": []}
    versions, notes, owners = set(), [], {}
    documents = [(file, load_document(file)) for file in files]
    prefixes = merged_prefixes(documents)
    for file, document in documents:
        version = openapi_version(document)
        if version is None:
            raise GenerateError(f"{file.name} : OpenAPI 3.0 à 3.2 attendu")
        merged["openapi"] = merged["openapi"] or version
        servers = [s.get("url") for s in document.get("servers") or []][:1]
        if file.name in prefixes:
            servers = [prefixes[""]]
        if merged["servers"] is None:
            merged["servers"] = servers
        elif several_hosts and servers and urlparse(str(servers[0])).scheme == "https":
            pass
        elif servers != merged["servers"]:
            raise GenerateError(f"{file.name} : adresse {servers} différente de {merged['servers']}")
        versions.add(str((document.get("info") or {}).get("version", "?")))
        prefix = re.sub(r"[^A-Za-z0-9_]", "_", file.stem)
        document = prefixed_refs(document, prefix)
        for kind in COMPONENT_KINDS:
            for name, value in ((document.get("components") or {}).get(kind) or {}).items():
                merged["components"].setdefault(kind, {})[f"{prefix}__{name}"] = value
        for name, scheme in ((document.get("components") or {}).get("securitySchemes") or {}).items():
            known = merged["components"]["securitySchemes"].get(name)
            if known is None:
                merged["components"]["securitySchemes"][name] = copy.deepcopy(scheme)
            elif known.get("type") != scheme.get("type"):
                raise GenerateError(f"{file.name} : moyen {name} de sorte différente")
            elif scheme.get("type") == "oauth2":
                for flow, body in (scheme.get("flows") or {}).items():
                    target = known.setdefault("flows", {}).setdefault(flow, copy.deepcopy(body))
                    target.setdefault("scopes", {}).update(body.get("scopes") or {})
        for tag in document.get("tags") or []:
            if isinstance(tag, dict) and all(t.get("name") != tag.get("name") for t in merged["tags"]):
                merged["tags"].append(tag)
        for path, item in (document.get("paths") or {}).items():
            if prefixes.get(file.name):
                path = prefixes[file.name] + (path.rstrip("/") or "")
            shared = item.get("parameters") or []
            for method in METHODS + OTHER_METHODS:
                if method not in item:
                    continue
                key = f"{method.upper()} {path}"
                if key in owners:
                    if several_hosts and merged["paths"][path][method].get("servers") != [{"url": u} for u in servers]:
                        raise GenerateError(f"{file.name} : {key} décrite sous un autre hôte par {owners[key]}")
                    notes.append(("merge", f"{key} : aussi décrite par {file.name}, gardée de {owners[key]}"))
                    continue
                owners[key] = file.name
                operation = copy.deepcopy(item[method])
                own = {(p.get("in"), p.get("name")) for p in operation.get("parameters", []) if "$ref" not in p}
                extra = [p for p in shared if "$ref" in p or (p.get("in"), p.get("name")) not in own]
                if extra:
                    operation["parameters"] = extra + operation.get("parameters", [])
                operation["x-lyxal-file"] = file.name
                if several_hosts:
                    operation["servers"] = [{"url": u} for u in servers]
                merged["paths"].setdefault(path, {})[method] = operation
    merged["servers"] = [{"url": u} for u in merged["servers"] or []]
    merged["info"] = {"title": f"{len(files)} descriptions OpenAPI", "version": ", ".join(sorted(versions))}
    merged["x-lyxal-notes"] = notes
    return merged


def merged_prefixes(documents: list[tuple[Path, dict]]) -> dict[str, str]:
    """Descriptions réunies d'adresses différentes (`merge_openapi`) : aucune quand toutes ont la
    même adresse ; sinon `{ "": adresse réunie, <fichier>: préfixe de ses chemins }`, quand toutes
    sont des adresses HTTPS absolues du même hôte (adresse réunie : plus long chemin commun, par
    segments). Autrement : aucune (l'écart est refusé par `merge_openapi`)."""
    urls = [str(([s.get("url") for s in d.get("servers") or []][:1] or [""])[0]).rstrip("/") for _, d in documents]
    if len(set(urls)) <= 1:
        return {}
    parsed = [urlparse(u) for u in urls]
    if any(p.scheme != "https" or not p.hostname for p in parsed) or len({p.netloc for p in parsed}) != 1:
        return {}
    paths = [[s for s in p.path.split("/") if s] for p in parsed]
    common: list[str] = []
    for parts in zip(*paths):
        if len(set(parts)) != 1:
            break
        common.append(parts[0])
    out = {"": f"https://{parsed[0].netloc}" + "".join("/" + s for s in common)}
    for (file, _), parts in zip(documents, paths):
        out[file.name] = "".join("/" + s for s in parts[len(common):])
    return out


def spec_fingerprint(path: Path) -> str:
    """Empreinte de la spécification lue (PR G3), notée dans `coverage.md` et comparée par
    `scripts/connect/spec_watch.py` : SHA-256 du fichier, fins de ligne `CRLF` ramenées à `LF` (une
    extraction Windows ne change pas l'empreinte) ; répertoire Stone : SHA-256 de la liste triée des
    lignes `<nom>:<SHA-256 du fichier>` jointes par `LF` ; document Google Discovery : SHA-256 de
    sa forme à clés triées, sans son `etag` (il change à chaque téléchargement)."""
    def digest(file: Path) -> str:
        if spec_suffix(file) == ".json":
            document = json.loads(spec_bytes(file))
            if isinstance(document, dict) and document.get("kind") == "discovery#restDescription":
                document.pop("etag", None)
                return hashlib.sha256(json.dumps(document, ensure_ascii=False, sort_keys=True).encode("utf-8")).hexdigest()
        # Description compressée (`.gz`) : empreinte du contenu, égale à celle du fichier publié
        return hashlib.sha256(spec_bytes(file).replace(b"\r\n", b"\n")).hexdigest()
    if not path.is_dir():
        return "sha256:" + digest(path)
    lines = sorted(f"{file.name}:{digest(file)}" for file in spec_files(path))
    return "sha256:" + hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()


def first_sentence(text: str | None) -> str:
    """Résumé d'une description (libellé anglais) : première phrase, sur une ligne."""
    text = re.sub(r"\s+", " ", str(text or "")).strip()
    match = re.match(r"(.+?[.!?])(\s|$)", text)
    return (match.group(1) if match else text)[:200].rstrip(".")


# ---------------------------------------------------------------------------
# GraphQL (PR G2) : schéma SDL ou introspection → opérations GraphQL déclarées
# ---------------------------------------------------------------------------

GRAPHQL_SUFFIXES = (".graphql", ".graphqls", ".gql")
GRAPHQL_BUILTIN = {"Int", "Float", "String", "Boolean", "ID"}
GRAPHQL_TOKEN = re.compile(r'''
    (?P<skip>[\s,\ufeff]+|\#[^\n]*)
  | (?P<block>"""(?:\\"""|(?!""")[\s\S])*""")
  | (?P<string>"(?:\\.|[^"\\\n])*")
  | (?P<spread>\.\.\.)
  | (?P<number>-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)
  | (?P<name>[_A-Za-z][_0-9A-Za-z]*)
  | (?P<punct>[!$&():=@\[\]{|}])
''', re.X)
# Scalaires personnalisés courants : forme lue (le reste : taille sérialisée bornée, signalé)
GRAPHQL_SCALARS = {
    "DateTime": {"type": "string", "format": "date-time"},
    "Date": {"type": "string", "format": "date"},
    "URL": {"type": "string", "format": "uri"},
    "URI": {"type": "string", "format": "uri"},
    "Url": {"type": "string", "format": "uri"},
    "Email": {"type": "string", "format": "email"},
    "EmailAddress": {"type": "string", "format": "email"},
    "UUID": {"type": "string", "format": "uuid"},
}


def graphql_named(ref: dict) -> str:
    while ref["kind"] != "NAMED":
        ref = ref["of"]
    return ref["name"]


def graphql_text(ref: dict) -> str:
    if ref["kind"] == "NON_NULL":
        return graphql_text(ref["of"]) + "!"
    if ref["kind"] == "LIST":
        return "[" + graphql_text(ref["of"]) + "]"
    return ref["name"]


def graphql_is_list(ref: dict) -> bool:
    while ref["kind"] == "NON_NULL":
        ref = ref["of"]
    return ref["kind"] == "LIST"


class GraphqlSdl:
    """Lecture d'un schéma GraphQL en SDL (définitions de types seulement)."""

    def __init__(self, text: str):
        self.tokens: list[tuple[str, str]] = []
        position = 0
        while position < len(text):
            match = GRAPHQL_TOKEN.match(text, position)
            if not match:
                raise GenerateError(f"schéma GraphQL : caractère inattendu à la position {position}")
            position = match.end()
            if match.lastgroup != "skip":
                self.tokens.append((match.lastgroup, match.group()))
        self.at = 0
        self.schema = {"query": None, "mutation": None, "subscription": None, "types": {}}

    def peek(self, offset: int = 0) -> tuple[str, str]:
        index = self.at + offset
        return self.tokens[index] if index < len(self.tokens) else ("end", "")

    def take(self, expected: str | None = None) -> str:
        kind, text = self.peek()
        if kind == "end" or (expected is not None and text != expected):
            raise GenerateError(f"schéma GraphQL : « {expected} » attendu, trouvé « {text or 'fin'} »")
        self.at += 1
        return text

    def name(self) -> str:
        kind, text = self.peek()
        if kind != "name":
            raise GenerateError(f"schéma GraphQL : nom attendu, trouvé « {text or 'fin'} »")
        self.at += 1
        return text

    def description(self) -> str | None:
        kind, text = self.peek()
        if kind == "block":
            self.at += 1
            return text[3:-3]
        if kind == "string":
            self.at += 1
            return json.loads(text)
        return None

    def type_ref(self) -> dict:
        if self.peek()[1] == "[":
            self.take("[")
            inner = self.type_ref()
            self.take("]")
            ref = {"kind": "LIST", "of": inner}
        else:
            ref = {"kind": "NAMED", "name": self.name()}
        if self.peek()[1] == "!":
            self.take("!")
            ref = {"kind": "NON_NULL", "of": ref}
        return ref

    def value(self) -> None:
        """Valeur constante (valeur par défaut, argument de directive) : lue et écartée."""
        kind, text = self.peek()
        if text in ("[", "{"):
            close = "]" if text == "[" else "}"
            self.take(text)
            while self.peek()[1] != close:
                if close == "}":
                    self.name()
                    self.take(":")
                self.value()
            self.take(close)
        elif text == "$":
            self.take("$")
            self.name()
        elif kind in ("name", "number", "string", "block"):
            self.at += 1
        else:
            raise GenerateError(f"schéma GraphQL : valeur attendue, trouvé « {text or 'fin'} »")

    def directives(self) -> bool:
        """Directives d'une définition ; vrai si `@deprecated` en fait partie."""
        deprecated = False
        while self.peek()[1] == "@":
            self.take("@")
            deprecated = self.name() == "deprecated" or deprecated
            if self.peek()[1] == "(":
                self.take("(")
                while self.peek()[1] != ")":
                    self.name()
                    self.take(":")
                    self.value()
                self.take(")")
        return deprecated

    def input_values(self, close: str) -> list[dict]:
        values = []
        while self.peek()[1] != close:
            description = self.description()
            name = self.name()
            self.take(":")
            ref = self.type_ref()
            default = False
            if self.peek()[1] == "=":
                self.take("=")
                self.value()
                default = True
            deprecated = self.directives()
            values.append({"name": name, "type": ref, "default": default, "description": description, "deprecated": deprecated})
        self.take(close)
        return values

    def fields(self) -> list[dict]:
        fields = []
        self.take("{")
        while self.peek()[1] != "}":
            description = self.description()
            name = self.name()
            args = []
            if self.peek()[1] == "(":
                self.take("(")
                args = self.input_values(")")
            self.take(":")
            ref = self.type_ref()
            deprecated = self.directives()
            fields.append({"name": name, "args": args, "type": ref, "description": description, "deprecated": deprecated})
        self.take("}")
        return fields

    def add(self, name: str, kind: str, description: str | None, **parts) -> None:
        """Définition ou extension (`extend`) d'un type : champs, valeurs, membres ajoutés."""
        known = self.schema["types"].setdefault(name, {"kind": kind, "name": name, "description": description,
                                                       "fields": [], "inputFields": [], "enumValues": [], "interfaces": [],
                                                       "possibleTypes": []})
        if known["kind"] != kind:
            raise GenerateError(f"schéma GraphQL : {name} défini deux fois sous deux genres")
        for key, value in parts.items():
            known[key] = known[key] + value

    def parse(self) -> dict:
        while self.peek()[0] != "end":
            description = self.description()
            keyword = self.name()
            if keyword == "extend":
                keyword = self.name()
            if keyword == "schema":
                self.directives()
                self.take("{")
                while self.peek()[1] != "}":
                    operation = self.name()
                    self.take(":")
                    if operation not in ("query", "mutation", "subscription"):
                        raise GenerateError(f"schéma GraphQL : opération racine inconnue {operation}")
                    self.schema[operation] = self.name()
                self.take("}")
            elif keyword == "scalar":
                name = self.name()
                self.directives()
                self.add(name, "SCALAR", description)
            elif keyword in ("type", "interface"):
                name = self.name()
                interfaces = []
                if self.peek()[1] == "implements":
                    self.take("implements")
                    if self.peek()[1] == "&":
                        self.take("&")
                    interfaces.append(self.name())
                    while self.peek()[1] == "&":
                        self.take("&")
                        interfaces.append(self.name())
                self.directives()
                fields = self.fields() if self.peek()[1] == "{" else []
                self.add(name, "OBJECT" if keyword == "type" else "INTERFACE", description, fields=fields, interfaces=interfaces)
            elif keyword == "input":
                name = self.name()
                self.directives()
                values = []
                if self.peek()[1] == "{":
                    self.take("{")
                    values = self.input_values("}")
                self.add(name, "INPUT_OBJECT", description, inputFields=values)
            elif keyword == "enum":
                name = self.name()
                self.directives()
                values = []
                if self.peek()[1] == "{":
                    self.take("{")
                    while self.peek()[1] != "}":
                        self.description()
                        value = self.name()
                        if not self.directives():
                            values.append(value)
                    self.take("}")
                self.add(name, "ENUM", description, enumValues=values)
            elif keyword == "union":
                name = self.name()
                self.directives()
                members = []
                if self.peek()[1] == "=":
                    self.take("=")
                    if self.peek()[1] == "|":
                        self.take("|")
                    members.append(self.name())
                    while self.peek()[1] == "|":
                        self.take("|")
                        members.append(self.name())
                self.add(name, "UNION", description, possibleTypes=members)
            elif keyword == "directive":
                self.take("@")
                self.name()
                if self.peek()[1] == "(":
                    self.take("(")
                    self.input_values(")")
                if self.peek()[1] == "repeatable":
                    self.take("repeatable")
                self.take("on")
                if self.peek()[1] == "|":
                    self.take("|")
                self.name()
                while self.peek()[1] == "|":
                    self.take("|")
                    self.name()
            else:
                raise GenerateError(f"schéma GraphQL : définition {keyword} non prise en charge (schéma de types attendu)")
        types = self.schema["types"]
        for root, default in (("query", "Query"), ("mutation", "Mutation"), ("subscription", "Subscription")):
            if self.schema[root] is None and default in types:
                self.schema[root] = default
        return self.schema


def graphql_sdl(text: str) -> dict:
    return GraphqlSdl(text).parse()


def graphql_introspection(document: dict) -> dict:
    """Résultat d'une requête d'introspection (`{ data: { __schema } }` ou `{ __schema }`)."""
    raw = document.get("__schema") or (document.get("data") or {}).get("__schema")
    if not isinstance(raw, dict):
        raise GenerateError("introspection GraphQL : __schema attendu")

    def ref(node: dict) -> dict:
        if node.get("kind") in ("NON_NULL", "LIST"):
            if not isinstance(node.get("ofType"), dict):
                raise GenerateError("introspection GraphQL : ofType absent (requête d'introspection trop courte)")
            return {"kind": node["kind"], "of": ref(node["ofType"])}
        return {"kind": "NAMED", "name": node.get("name")}

    def values(items) -> list[dict]:
        return [{"name": v["name"], "type": ref(v["type"]), "default": v.get("defaultValue") is not None,
                 "description": v.get("description"), "deprecated": bool(v.get("isDeprecated"))} for v in items or []]

    types = {}
    for node in raw.get("types") or []:
        name = node.get("name", "")
        if name.startswith("__"):
            continue
        types[name] = {
            "kind": node.get("kind"), "name": name, "description": node.get("description"),
            "fields": [{"name": f["name"], "args": values(f.get("args")), "type": ref(f["type"]),
                        "description": f.get("description"), "deprecated": bool(f.get("isDeprecated"))}
                       for f in node.get("fields") or []],
            "inputFields": values(node.get("inputFields")),
            "enumValues": [v["name"] for v in node.get("enumValues") or [] if not v.get("isDeprecated")],
            "interfaces": [i.get("name") for i in node.get("interfaces") or []],
            "possibleTypes": [m.get("name") for m in node.get("possibleTypes") or []] if node.get("kind") == "UNION" else [],
        }
    root = {key: (raw.get(f"{key}Type") or {}).get("name") for key in ("query", "mutation", "subscription")}
    return {**root, "types": types}


class GraphqlConverter:
    """Schéma GraphQL → description OpenAPI d'opérations GraphQL (une par requête et mutation
    racine ; extensions `x-lyxal-*` lues par le générateur)."""

    def __init__(self, schema: dict, settings: dict):
        self.schema = schema
        self.types = schema["types"]
        for name in GRAPHQL_BUILTIN:
            self.types.setdefault(name, {"kind": "SCALAR", "name": name, "fields": [], "inputFields": [], "enumValues": []})
        self.settings = settings.get("graphql", {})
        self.components: dict = {}
        self.notes: list[list[str]] = []
        self.unknown_scalars: set[str] = set()
        self.unions: set[str] = set()
        self.connections_skipped: set[str] = set()
        # Réglages du lot C6 bis (Swan) : résultats en union développés par fragments, nœuds des
        # arêtes d'une connexion, implémentations d'interface choisies, types toujours
        # développés, champs jamais sélectionnés
        self.union_results = bool(self.settings.get("union_results"))
        self.rejection = self.pattern("rejections")
        self.implementations = self.pattern("implementations")
        self.results = self.table("results")
        self.expand = set(self.names("expand"))
        self.omit_fields = set(self.names("omit_fields"))
        self.scalars = self.table("scalars")
        for name, kind in self.scalars.items():
            if kind not in ("string", "integer", "number", "boolean"):
                raise GenerateError(f"[graphql.scalars] {name} : type string, integer, number ou boolean attendu")
            if self.types.get(name, {}).get("kind") != "SCALAR" or name in GRAPHQL_BUILTIN:
                raise GenerateError(f"[graphql.scalars] {name} : scalaire propre au schéma attendu")
        # Réglage du lot C10 a (Linear) : champ booléen de réussite du résultat d'une mutation
        self.success_field = self.settings.get("success_field")
        if self.success_field is not None and (not isinstance(self.success_field, str) or not self.success_field):
            raise GenerateError("[graphql] success_field : nom de champ attendu")
        self.success_read: list[str] = []
        self.excluded = set(settings.get("exclude") or {})
        self.rejected_results: list[str] = []
        self.open_results: list[str] = []
        self.fragments_added: set[str] = set()
        self.shape_dropped: set[str] = set()

    def pattern(self, key: str):
        text = self.settings.get(key)
        if text is None:
            return None
        if not isinstance(text, str) or not text:
            raise GenerateError(f"[graphql] {key} : expression régulière attendue")
        try:
            return re.compile(text)
        except re.error as error:
            raise GenerateError(f"[graphql] {key} : expression régulière invalide ({error})") from error

    def names(self, key: str) -> list[str]:
        value = self.settings.get(key) or []
        if not isinstance(value, list) or not all(isinstance(n, str) and n for n in value):
            raise GenerateError(f"[graphql] {key} : liste de noms attendue")
        return value

    def table(self, key: str) -> dict:
        value = self.settings.get(key) or {}
        if not isinstance(value, dict) or not all(isinstance(n, str) and n for n in value.values()):
            raise GenerateError(f"[graphql.{key}] : table de textes attendue")
        return value

    def kind(self, name: str) -> str:
        if name not in self.types:
            raise GenerateError(f"schéma GraphQL : type {name} inconnu")
        return self.types[name]["kind"]

    # -- entrées ------------------------------------------------------------

    def input_schema(self, ref: dict) -> dict:
        """Schéma d'une entrée ; un type sans `!` accepte `null` (`nullable`), qui n'équivaut pas
        à une entrée omise dans une mutation GraphQL."""
        if ref["kind"] == "NON_NULL":
            return self.non_null_input_schema(ref["of"])
        schema = self.non_null_input_schema(ref)
        if "$ref" in schema:
            return {"allOf": [schema], "nullable": True}
        return {**schema, "nullable": True}

    def non_null_input_schema(self, ref: dict) -> dict:
        if ref["kind"] == "LIST":
            return {"type": "array", "items": self.input_schema(ref["of"])}
        name = ref["name"]
        kind = self.kind(name)
        if kind == "ENUM":
            return {"type": "string", "enum": list(self.types[name]["enumValues"])}
        if kind == "INPUT_OBJECT":
            if name not in self.components:
                self.components[name] = {}
                fields = self.types[name]["inputFields"]
                self.components[name] = {
                    "type": "object",
                    "properties": {f["name"]: self.input_schema(f["type"]) for f in fields},
                    "required": sorted(f["name"] for f in fields if f["type"]["kind"] == "NON_NULL" and not f["default"]),
                }
            return {"$ref": f"#/components/schemas/{name}"}
        return self.scalar_schema(name, True)

    def scalar_schema(self, name: str, for_input: bool) -> dict:
        if name == "Int":
            return {"type": "integer", "minimum": -2147483648, "maximum": 2147483647} if for_input else {"type": "integer"}
        if name == "Float":
            return {"type": "number"}
        if name == "Boolean":
            return {"type": "boolean"}
        if name in ("String", "ID"):
            return {"type": "string"}
        if name in GRAPHQL_SCALARS:
            return dict(GRAPHQL_SCALARS[name])
        if name in self.scalars:
            return {"type": self.scalars[name]}
        if for_input:
            self.unknown_scalars.add(name)
            return {}
        return {"type": "string"}

    # -- sélection ----------------------------------------------------------

    def selectable(self, field: dict) -> bool:
        return not field["deprecated"] and not any(a["type"]["kind"] == "NON_NULL" and not a["default"] for a in field["args"])

    def is_connection(self, type_name: str) -> bool:
        """Type de connexion paginée (champ `pageInfo`)."""
        return self.kind(type_name) in ("OBJECT", "INTERFACE") and any(f["name"] == "pageInfo" for f in self.types[type_name]["fields"])

    def selection(self, type_name: str, depth: int) -> list[tuple[str, list | None, dict]]:
        """Champs choisis d'un objet : scalaires et énumérations ; objets liés développés jusqu'à
        la profondeur 2, au-delà leur seul identifiant `id`. Unions écartées (signalées) ;
        connexions imbriquées écartées avec `[graphql] skip_connections` (Shopify exige `first`
        ou `last` sur chacune, et chacune multiplie le coût de la requête)."""
        out = []
        for field in self.types[type_name]["fields"]:
            if not self.selectable(field) or f"{type_name}.{field['name']}" in self.omit_fields:
                continue
            target = graphql_named(field["type"])
            kind = self.kind(target)
            if kind in ("SCALAR", "ENUM"):
                out.append((field["name"], None, field))
            elif kind in ("OBJECT", "INTERFACE") and self.settings.get("skip_connections") and self.is_connection(target):
                self.connections_skipped.add(target)
            elif kind in ("OBJECT", "INTERFACE"):
                if depth < 2 or target in self.expand:
                    sub = self.selection(target, depth + 1) + self.implementation_fragments(target, depth + 1)
                    if sub:
                        out.append((field["name"], sub, field))
                elif f"{target}.id" not in self.omit_fields and any(f["name"] == "id" and self.kind(graphql_named(f["type"])) == "SCALAR" for f in self.types[target]["fields"]):
                    identifier = next(f for f in self.types[target]["fields"] if f["name"] == "id")
                    out.append((field["name"], [("id", None, identifier)], field))
            else:
                self.unions.add(f"{type_name}.{field['name']}")
        return out

    def implementation_fragments(self, type_name: str, depth: int) -> list:
        """Fragments des implémentations choisies d'une interface (`[graphql] implementations`,
        expression régulière sur le nom du type) : leurs champs propres, après `__typename`.
        Swan range l'adresse de consentement dans l'implémentation « consentement attendu » de
        l'état d'un objet (`statusInfo`), que les champs de l'interface ne portent pas."""
        if self.implementations is None or self.kind(type_name) != "INTERFACE":
            return []
        common = {f["name"] for f in self.types[type_name]["fields"]}
        out = []
        for name in sorted(self.types):
            node = self.types[name]
            if node["kind"] != "OBJECT" or type_name not in (node.get("interfaces") or []) or not self.implementations.search(name):
                continue
            own = [entry for entry in self.selection(name, depth) if entry[0] not in common]
            if own:
                out.append((f"... on {name}", own, {"type": {"kind": "NAMED", "name": name}}))
                self.fragments_added.add(name)
        return [self.typename()] + out if out else []

    @staticmethod
    def typename() -> tuple:
        return ("__typename", None, {"type": {"kind": "NAMED", "name": "String"}})

    def member_fragments(self, union: str, members: list[str], depth: int) -> list:
        """Sélection d'une union : `__typename` puis un fragment par membre (`... on Membre`)."""
        out = [self.typename()]
        for name in members:
            sub = self.selection(name, depth) + self.implementation_fragments(name, depth)
            if sub:
                out.append((f"... on {name}", sub, {"type": {"kind": "NAMED", "name": name}}))
        return out

    def value_selection(self, ref: dict, depth: int, where: str) -> list | None:
        """Sélection de la valeur d'un champ : rien pour un scalaire, champs d'un objet ou d'une
        interface, fragments par membre d'une union (`[graphql] union_results`)."""
        target = graphql_named(ref)
        kind = self.kind(target)
        if kind in ("SCALAR", "ENUM"):
            return None
        if kind == "UNION":
            if self.union_results:
                return self.member_fragments(target, self.types[target].get("possibleTypes") or [], depth)
            self.unions.add(where)
            return [self.typename()]
        return (self.selection(target, depth) + self.implementation_fragments(target, depth)) or [self.typename()]

    def render(self, selection: list) -> str:
        parts = []
        for name, sub, _ in selection:
            parts.append(name if sub is None else f"{name} {{ {self.render(sub)} }}")
        return " ".join(parts)

    def example(self, ref: dict, selection: list | None):
        """Réponse d'exemple d'une sélection (cas enregistrés) : un élément par liste."""
        if ref["kind"] == "NON_NULL":
            return self.example(ref["of"], selection)
        if ref["kind"] == "LIST":
            return [self.example(ref["of"], selection)]
        name = ref["name"]
        kind = self.kind(name)
        if kind == "ENUM":
            return self.types[name]["enumValues"][0] if self.types[name]["enumValues"] else "exemple"
        if kind == "SCALAR":
            fixed = {"ID": "id-1", "Int": 1, "Float": 1.5, "Boolean": False, "DateTime": "2026-01-15T10:00:00Z",
                     "Date": "2026-01-15", "URL": "https://exemple.test/a", "URI": "https://exemple.test/a",
                     "Url": "https://exemple.test/a", "Email": "client@exemple.test", "EmailAddress": "client@exemple.test",
                     "UUID": "0190a2b4-7c1e-7d3a-9f00-1234567890ab"}
            return fixed.get(name, "exemple")
        # Fragments (`... on Type`) : l'exemple est celui du premier, nommé par `__typename`
        first = next((n for n, _, _ in selection or [] if n.startswith("... on ")), None)
        out = {}
        for n, s, f in selection or []:
            if n.startswith("... on "):
                if n == first:
                    out.update(self.example(f["type"], s))
            elif n == "__typename" and first:
                out[n] = first[len("... on "):]
            else:
                out[n] = name if n == "__typename" and kind != "UNION" else self.example(f["type"], s)
        return out

    def output_schema(self, ref: dict, selection: list | None) -> dict:
        if ref["kind"] == "NON_NULL":
            return self.output_schema(ref["of"], selection)
        if ref["kind"] == "LIST":
            return {"type": "array", "items": self.output_schema(ref["of"], selection)}
        name = ref["name"]
        kind = self.kind(name)
        if kind == "ENUM":
            return {"type": "string", "enum": list(self.types[name]["enumValues"])}
        if kind == "SCALAR":
            return self.scalar_schema(name, False)
        properties = {}
        for n, s, f in selection or []:
            if n.startswith("... on "):
                properties.update(self.output_schema(f["type"], s)["properties"])
            else:
                node = self.output_schema(f["type"], s)
                # Description gardée : elle seule dit qu'une adresse est temporaire (`secret_leaf`)
                properties.setdefault(n, {**node, "description": f["description"]} if f.get("description") else node)
        return {"type": "object", "properties": properties}

    # -- opérations ---------------------------------------------------------

    def connection(self, field: dict) -> dict | None:
        """Pagination `graphql_cursor` d'une connexion (`pageInfo { hasNextPage endCursor }`,
        argument `after`) et pointeur de ses éléments (`nodes`, sinon `edges`)."""
        target = graphql_named(field["type"])
        if self.kind(target) not in ("OBJECT", "INTERFACE") or graphql_is_list(field["type"]):
            return None
        fields = {f["name"]: f for f in self.types[target]["fields"]}
        page_info = fields.get("pageInfo")
        if not page_info or not any(a["name"] == "after" for a in field["args"]):
            return None
        info = {f["name"] for f in self.types[graphql_named(page_info["type"])]["fields"]}
        items = next((k for k in ("nodes", "edges") if k in fields), None)
        if not {"hasNextPage", "endCursor"} <= info or items is None:
            return None
        return {"items": items}

    def operation(self, root: str, field: dict, endpoint: str) -> dict:
        name = field["name"]
        target = graphql_named(field["type"])
        kind = self.kind(target)
        connection = self.connection(field) if root == "query" else None
        # Connexion suivie vers l'avant : `last` et `before`, contraires au curseur, ne sont ni
        # déclarés ni remis (le sens de lecture se choisit par le tri de la connexion)
        offered = [a for a in field["args"] if not (connection and a["name"] in paging_names.contrary({"field": "after"}, ["last", "before"]))]
        args = [a for a in offered if not (connection and a["name"] == "after")]
        result_field = accepted = None
        if kind in ("OBJECT", "INTERFACE"):
            selection = (self.selection(target, 1) + self.implementation_fragments(target, 1)) or [self.typename()]
            if connection and connection["items"] == "edges" and self.settings.get("edge_nodes"):
                selection = [self.edge_nodes(entry) if entry[0] == "edges" else entry for entry in selection]
        elif kind == "UNION" and self.union_results and root == "mutation":
            selection, result_field, accepted = self.mutation_result(name, target, not field["deprecated"])
        elif kind == "UNION":
            selection = self.value_selection(field["type"], 1, f"{root}.{name}")
        else:
            selection = None
        if selection:
            selection = self.mergeable(selection, target)
        operation_name = name[0].upper() + name[1:]
        # Argument non nul à valeur par défaut : variable déclarée nullable, pour que l'omettre
        # laisse s'appliquer la valeur par défaut de l'argument (règle « All Variable Usages Are
        # Allowed » de la spécification GraphQL).
        variables = "".join(
            f"${a['name']}: {graphql_text(a['type']['of'] if a['default'] and a['type']['kind'] == 'NON_NULL' else a['type'])}, "
            for a in offered).rstrip(", ")
        arguments = ", ".join(f"{a['name']}: ${a['name']}" for a in offered)
        lines = [f"{root} {operation_name}" + (f"({variables})" if variables else "") + " {"]
        call = name + (f"({arguments})" if arguments else "")
        if selection is None:
            lines.append(f"  {call}")
        else:
            lines.append(f"  {call} {{")
            lines += [f"    {n}" if s is None else f"    {n} {{ {self.render(s)} }}" for n, s, _ in selection]
            lines.append("  }")
        lines.append("}")
        lowered = snake(name)
        if root == "mutation":
            stable = lowered
        elif connection or graphql_is_list(field["type"]):
            stable = singular(lowered) + "_list"
        else:
            stable = lowered + "_get"
        graphql = {"document": "\n".join(lines), "operation_name": operation_name}
        if connection:
            graphql["pagination"] = {"style": "graphql_cursor", "field": "after",
                                     "next": f"/data/{name}/pageInfo/endCursor", "has_more": f"/data/{name}/pageInfo/hasNextPage"}
            graphql["output"] = {"pointer": f"/data/{name}/{connection['items']}", "key": snake(name)}
        else:
            graphql["output"] = {"pointer": f"/data/{name}", "key": snake(name)}
            # Mutation : l'objet rendu par une enveloppe de résultat (userErrors sélectionné, ou
            # type nommé *Payload) quand il y est seul ; sinon le résultat entier est gardé.
            objects = [n for n, s, _ in selection or [] if s is not None and n != "userErrors" and not n.startswith("... on ")]
            wrapper = target.endswith("Payload") or any(n == "userErrors" for n, _, _ in selection or [])
            if root == "mutation" and wrapper and len(objects) == 1:
                graphql["output"] = {"pointer": f"/data/{name}/{objects[0]}", "key": snake(objects[0])}
            if result_field:
                graphql["output"] = {"pointer": f"/data/{name}/{result_field}", "key": snake(result_field)}
        errors = {"style": "graphql_errors"}
        if root == "mutation" and selection and any(n == "userErrors" for n, _, _ in selection):
            errors["user_errors"] = f"/data/{name}/userErrors"
        if accepted:
            # Résultat en union : tout membre rendu hors des succès est un rejet typé du service
            errors["rejection"] = {"pointer": f"/data/{name}", "success": accepted}
        if self.success_flag(root, kind, target, selection) and list(errors) == ["style"]:
            # Champ booléen de réussite (Linear : success) : toute autre valeur que vrai, rendue
            # dans une réponse 200, est un refus. Une réponse à `errors` n'a pas de `data` lisible
            # (résultat non nul) : la sortie manque, CONNECT_RESPONSE_INVALID, jamais un succès
            errors = {"style": "success_code", "code": f"/data/{name}/{self.success_field}", "success": True}
            if not field["deprecated"] and f"{root} {name}" not in self.excluded:
                self.success_read.append(name)
        properties = {a["name"]: self.input_schema(a["type"]) for a in args}
        required = sorted(a["name"] for a in args if a["type"]["kind"] == "NON_NULL" and not a["default"])
        # Taille de page par défaut d'une connexion (`[graphql] page_size` : Shopify exige `first`
        # ou `last`) : valeur donnée à `first` quand l'appelant n'en donne pas
        page_size = self.settings.get("page_size")
        first = next((a for a in args if a["name"] == "first"), None)
        if connection and page_size and first is not None and not first["default"] and "first" not in required:
            properties["first"] = {**properties["first"], "x-lyxal-default": int(page_size)}
        response ={"type": "object", "properties": {"data": {"type": "object", "properties": {
            name: self.output_schema(field["type"], selection)}}}}
        return {
            "summary": first_sentence(field.get("description")) or f"{root} {name}",
            "operationId": stable,
            "tags": [],
            "deprecated": field["deprecated"],
            "x-lyxal-key": f"{root} {name}",
            "x-lyxal-path": endpoint,
            "x-lyxal-effect": "read" if root == "query" else "write",
            "x-lyxal-graphql": graphql,
            "x-lyxal-errors": errors,
            "requestBody": {"content": {"application/json": {"schema": {"type": "object", "properties": properties, "required": required}}}},
            "responses": {"200": {"description": "ok", "content": {"application/json": {
                "schema": response, "example": {"data": {name: self.example(field["type"], selection)}}}}}},
        }

    def success_flag(self, root: str, kind: str, target: str, selection: list | None) -> bool:
        """Mutation dont le résultat, non nul, porte le champ booléen `[graphql] success_field`."""
        if not self.success_field or root != "mutation" or kind != "OBJECT" or not selection:
            return False
        flag = next((f for f in self.types[target]["fields"] if f["name"] == self.success_field), None)
        return flag is not None and graphql_text(flag["type"]) == "Boolean!" and any(n == self.success_field for n, _, _ in selection)

    def mergeable(self, selection: list, owner: str, seen: dict | None = None) -> list:
        """Règle « Field Selection Merging » de la spécification GraphQL : dans un même ensemble
        de sélection, les fragments (`... on Type`) ne portent un champ de même nom que s'il a
        la même forme (mêmes listes et non-nullités, même type pour un scalaire ou une
        énumération), sans quoi le serveur refuse le document. Un champ d'une autre forme que
        celui d'un fragment précédent est écarté de son fragment (signalé au rapport)."""
        seen = {} if seen is None else seen
        out = []
        for n, s, f in selection:
            if n.startswith("... on "):
                sub = self.mergeable(s, n[len("... on "):], seen)
                if sub:
                    out.append((n, sub, f))
                continue
            if n == "__typename":
                out.append((n, s, f))
                continue
            text = graphql_text(f["type"])
            shape = (text if s is None else re.sub(r"[A-Za-z_][A-Za-z0-9_]*", "", text), s is None)
            known = seen.setdefault(n, (shape, {}))
            if known[0] != shape:
                self.shape_dropped.add(f"{owner}.{n}")
                continue
            if s is None:
                out.append((n, s, f))
                continue
            sub = self.mergeable(s, graphql_named(f["type"]), known[1])
            if sub:
                out.append((n, sub, f))
        return out

    def edge_nodes(self, entry: tuple) -> tuple:
        """Arêtes d'une connexion (`[graphql] edge_nodes`) : le nœud de chaque arête est
        sélectionné comme un objet de premier niveau (sans ce réglage : son seul identifiant)."""
        name, _, field = entry
        edge = graphql_named(field["type"])
        sub = []
        for inner in self.types[edge]["fields"]:
            if not self.selectable(inner):
                continue
            if inner["name"] == "node":
                sub.append(("node", self.value_selection(inner["type"], 1, f"{edge}.node"), inner))
            elif self.kind(graphql_named(inner["type"])) in ("SCALAR", "ENUM"):
                sub.append((inner["name"], None, inner))
        return (name, sub, field)

    def mutation_result(self, name: str, union: str, reported: bool) -> tuple[list, str | None, list[str] | None]:
        """Mutation dont le résultat est une union de succès et de rejets typés (`[graphql]
        union_results`, rejets reconnus par `rejections`). Seuls `__typename` et les membres de
        succès sont sélectionnés : le style `graphql_errors` lit le membre rendu
        (`errors.rejection` : pointeur du résultat et noms des succès) et rend tout autre membre
        en refus du service, avec le nom de son type ; rien d'un rejet n'est sélectionné (son
        libellé peut porter des données personnelles). La sortie pointe le champ du succès
        (`[graphql.results]`, sinon son seul champ) ; sans champ de succès unique, le membre de
        succès rendu sort entier. Rend la sélection, le champ de la sortie et les noms des
        succès (`None` pour une union sans rejet)."""
        members = self.types[union].get("possibleTypes") or []
        success = [m for m in members if not (self.rejection and self.rejection.search(m))]
        accepted = success if success and len(success) != len(members) else None
        key = f"mutation {name}"
        reported = reported and key not in self.excluded and accepted is not None
        chosen = self.results.get(key)
        if chosen is None and len(success) == 1:
            fields = [f for f in self.types[success[0]]["fields"] if self.selectable(f)]
            if len(fields) == 1:
                chosen = fields[0]["name"]
        if chosen is None:
            if reported:
                self.open_results.append(name)
            return self.member_fragments(union, success if accepted else members, 1), None, accepted
        fragments = [self.typename()]
        for member in success:
            inner = next((f for f in self.types[member]["fields"] if f["name"] == chosen), None)
            if inner is None or not self.selectable(inner) or f"{member}.{chosen}" in self.omit_fields:
                raise GenerateError(f"[graphql.results] {key} : champ {chosen} absent du succès {member}")
            fragments.append((f"... on {member}", [(chosen, self.value_selection(inner["type"], 1, f"{member}.{chosen}"), inner)],
                              {"type": {"kind": "NAMED", "name": member}}))
        if reported:
            self.rejected_results.append(name)
        return fragments, chosen, accepted

    def convert(self) -> dict:
        mutations = {f"mutation {f['name']}" for f in self.types[self.schema["mutation"]]["fields"]} if self.schema.get("mutation") else set()
        unknown = sorted(k for k in self.results if k not in mutations)
        if unknown:
            raise GenerateError("[graphql.results] : mutation inconnue (clé « mutation <champ> ») : " + ", ".join(unknown))
        endpoint = "/" + str(self.settings.get("path", "graphql")).strip("/")
        paths: dict = {}
        for root in ("query", "mutation", "subscription"):
            type_name = self.schema.get(root)
            if not type_name:
                continue
            for field in self.types[type_name]["fields"]:
                pseudo = f"{endpoint}#{root}.{field['name']}"
                if root == "subscription":
                    paths[pseudo] = {"post": {"x-lyxal-key": f"subscription {field['name']}", "x-lyxal-path": endpoint,
                                              "x-lyxal-exclude": "abonnement GraphQL (subscription) : jamais déclaré (décision L44)",
                                              "responses": {}}}
                    continue
                paths[pseudo] = {"post": self.operation(root, field, endpoint)}
        if not self.schema.get("query") and not self.schema.get("mutation"):
            raise GenerateError("schéma GraphQL : ni requête ni mutation racine")
        notes = [["graphql", "documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis"]]
        if self.unknown_scalars:
            notes.append(["inputs", "scalaires GraphQL sans règle connue (taille sérialisée bornée) : " + ", ".join(sorted(self.unknown_scalars))])
        if self.unions:
            notes.append(["graphql", "unions GraphQL non développées (fragments à écrire à la main) : " + ", ".join(sorted(self.unions))])
        if self.connections_skipped:
            notes.append(["graphql", f"connexions imbriquées non sélectionnées ([graphql] skip_connections) : {len(self.connections_skipped)} types, à lire par leur propre requête"])
        if self.settings.get("page_size"):
            notes.append(["graphql", f"taille de page par défaut des connexions : first = {int(self.settings['page_size'])} ([graphql] page_size)"])
        if self.rejected_results or self.open_results:
            notes.append(["graphql", f"mutations à résultat en union ([graphql] union_results) : {len(self.rejected_results) + len(self.open_results)} dont les rejets typés "
                          "sont lus par errors.rejection (membre rendu hors des succès : CONNECT_REMOTE_REJECTED, nom du type en provider_code ; rien d'un rejet n'est sélectionné) ; "
                          f"{len(self.rejected_results)} dont la sortie pointe le champ du succès"])
        if self.open_results:
            notes.append(["graphql", "mutations à résultat en union sans champ de succès unique (membre de succès rendu entier, avec __typename ; "
                          "un champ se choisit par [graphql.results]) : " + ", ".join(sorted(self.open_results))])
        if self.fragments_added:
            notes.append(["graphql", "implémentations d'interface sélectionnées par fragment ([graphql] implementations) : " + ", ".join(sorted(self.fragments_added))])
        if self.shape_dropped:
            notes.append(["graphql", "champs écartés d'un fragment (même nom et autre forme que dans un fragment de la même sélection, que GraphQL refuse) : "
                          + ", ".join(sorted(self.shape_dropped))])
        if self.success_read:
            notes.append(["graphql", f"mutations dont la réussite est lue dans {self.success_field} ([graphql] success_field, style success_code) : {len(self.success_read)}"])
        if self.expand:
            notes.append(["graphql", "types toujours développés ([graphql] expand) : " + ", ".join(sorted(self.expand))])
        if self.omit_fields:
            notes.append(["graphql", "champs jamais sélectionnés ([graphql] omit_fields) : " + ", ".join(sorted(self.omit_fields))])
        if self.scalars:
            notes.append(["inputs", "scalaires propres au schéma typés par [graphql.scalars] : " + ", ".join(f"{n} ({k})" for n, k in sorted(self.scalars.items()))])
        if self.settings.get("edge_nodes"):
            notes.append(["graphql", "nœuds des arêtes des connexions sélectionnés comme des objets de premier niveau ([graphql] edge_nodes)"])
        return {
            "openapi": "3.0.3",
            "info": {"title": self.settings.get("title", "GraphQL"), "version": self.settings.get("version", "?")},
            "paths": paths,
            "components": {"schemas": self.components},
            "x-lyxal-names-from": "operation_id",
            "x-lyxal-notes": notes,
        }


def graphql_to_openapi(schema: dict, settings: dict) -> dict:
    return GraphqlConverter(schema, settings).convert()


# ---------------------------------------------------------------------------
# Google Discovery (PR G2) : document discovery#restDescription → OpenAPI 3
# ---------------------------------------------------------------------------

DISCOVERY_STRING_FORMATS = {
    "int64": "^-?[0-9]+$",
    "uint64": "^[0-9]+$",
    "google-duration": "^-?[0-9]+(\\.[0-9]{1,9})?s$",
}


# Marque d'un champ exigé d'un document Discovery, jamais écrite dans un paquet (lot F6)
DISCOVERY_REQUIRED = "x-lyxal-required"


def required_text(node: dict) -> bool:
    """Vrai si la description Discovery commence par « Required. » (convention field_behavior des
    API de Google) ; « Required. Identifier. » désigne le nom de la ressource, que l'adresse ou le
    service donne : écarté, comme un paramètre obsolète ou un champ dont la même phrase donne la valeur
    par défaut (« Defaults to… », « if known »)."""
    text = str(node.get("description") or "").strip()
    if not re.match(r"required[.:]", text, re.I) or node.get("deprecated") \
            or re.search(r"\bdeprecated\b|\bdefaults to\b|\bif known\b|\bis left empty\b", text, re.I):
        return False
    return not re.match(r"required[.:]\s+(identifier\b|(immutable\.\s+)?(the\s+)?resource name\b)", text, re.I)


def discovery_required(document: dict, method: dict, path: str) -> list[str]:
    """Propriétés de premier niveau du corps que la méthode exige (lot F6) : annotation
    `annotations.required` qui la nomme, ou « Required. » dans la description — sauf pour une
    modification partielle (PATCH : l'appelant ne donne que ce qu'il change) et pour une valeur
    déjà donnée par le chemin (`packageName`, `model`)."""
    request = method.get("request")
    schema = (document.get("schemas") or {}).get(request.get("$ref")) if isinstance(request, dict) else None
    if not isinstance(schema, dict):
        return []
    in_path = {k for k, v in (method.get("parameters") or {}).items() if v.get("location") == "path"}
    # Chemin développé : « models/{modelsId} » porte la valeur de `model`
    in_path |= {re.sub(r"sId$", "", name) for name in re.findall(r"\{\+?([^}]+)\}", path)}
    out = []
    for name, node in (schema.get("properties") or {}).items():
        asked = (node.get("annotations") or {}).get("required") or []
        if method.get("id") in asked or (not asked and method.get("httpMethod") != "PATCH" and name not in in_path and required_text(node)):
            out.append(name)
    return out


def discovery_schema(node, prefix: str = ""):
    """Schéma Discovery (JSON Schema draft 3 de Google) → schéma OpenAPI ; `prefix` : préfixe des
    composants d'un document parmi plusieurs (`<document>__<nom>`, PR V1-3)."""
    if not isinstance(node, dict):
        return node
    if "$ref" in node:
        return {"$ref": f"#/components/schemas/{prefix}{node['$ref']}"}
    out: dict = {}
    kind = node.get("type")
    if kind and kind != "any":
        out["type"] = kind
    fmt = node.get("format")
    if kind == "string" and fmt in DISCOVERY_STRING_FORMATS:
        out["pattern"] = DISCOVERY_STRING_FORMATS[fmt]
    elif kind == "string" and fmt == "google-datetime":
        out["format"] = "date-time"
    elif kind == "string" and fmt in ("date", "date-time", "byte", "uri", "email"):
        out["format"] = fmt
        if fmt == "byte":
            # ProtoJSON : base64 ordinaire ou « url safe », avec ou sans remplissage
            out["x-lyxal-base64-any"] = True
    for key in ("minimum", "maximum"):
        if key in node:
            value = float(node[key])
            out[key] = int(value) if kind == "integer" or value.is_integer() else value
    for key in ("pattern", "enum", "default", "readOnly"):
        if key in node and key not in out:
            out[key] = node[key]
    asked = (node.get("annotations") or {}).get("required")
    if asked or required_text(node):
        # Champ que Google exige (lot F6) : méthodes nommées par annotations.required, ou
        # description qui commence par « Required. » ; lu par discovery_required
        out[DISCOVERY_REQUIRED] = sorted(asked) if asked else True
    if "properties" in node:
        out["properties"] = {k: discovery_schema(v, prefix) for k, v in node["properties"].items()}
        out.setdefault("type", "object")
    if "items" in node:
        out["items"] = discovery_schema(node["items"], prefix)
    if isinstance(node.get("additionalProperties"), dict):
        out["additionalProperties"] = discovery_schema(node["additionalProperties"], prefix)
    return out


def discovery_to_openapi(document: dict, options: dict | None = None) -> dict:
    """Document Discovery → OpenAPI 3. `options` (documents réunis par `merge_discovery`, PR
    V1-3) : `file` (nom du fichier), `name` (préfixe des noms d'opération), `common` (paramètres
    communs de Google repris en entrées), `only` (préfixes des ressources gardées, autres exclues
    avec `only_reason`), `media` (téléversement multipart et téléchargement alt=media en
    opérations à part), `scopes_one` (portées d'une méthode lues comme des alternatives).
    Sans `options` : un seul document, comportement de la PR G2."""
    multi = options is not None
    options = options or {}
    root = str(document.get("rootUrl", "")).rstrip("/")
    service_path = str(document.get("servicePath", "")).strip("/")
    if not root:
        raise GenerateError("description Discovery : rootUrl absent")
    prefix = "/" + service_path if service_path else ""
    host = urlparse(root).hostname or ""
    stem = re.sub(r"[^A-Za-z0-9_]", "_", Path(options.get("file", "")).stem) if multi else ""
    ref_prefix = f"{stem}__" if multi else ""
    name_prefix = options.get("name") or ""
    common = [c for c in options.get("common", []) if c in (document.get("parameters") or {})]
    only = list(options.get("only") or [])
    # Ressources de structure écartées des noms (projects, locations des API récentes)
    drop = set(options.get("drop") or [])
    notes: list[list[str]] = []
    flattened, media = [], []
    skipped_common = sorted(k for k in (document.get("parameters") or {}) if k not in common)
    if skipped_common:
        what = f"{document.get('name')} : " if multi else ""
        notes.append(["inputs", f"{what}paramètres communs de Google (" + ", ".join(skipped_common) + ") non repris"])
    paths: dict = {}
    api = str(document.get("name") or "")

    def add(full: str, http: str, operation: dict, key_path: str) -> None:
        if multi:
            operation["servers"] = [{"url": operation.pop("x-lyxal-server", f"{root}{prefix}")}]
            operation["x-lyxal-file"] = options.get("file")
            operation["x-lyxal-path"] = full
            operation["x-lyxal-key"] = f"{http.upper()} {host}{key_path}"
            slot = f"/{stem}{key_path}"
        else:
            slot = full
        paths.setdefault(slot, {})
        if http in paths[slot]:
            raise GenerateError(f"description Discovery : deux méthodes {http.upper()} {slot}")
        paths[slot][http] = operation

    def walk(resources: dict, chain: list[str]) -> None:
        for resource, content in sorted(resources.items()):
            for method_name, method in sorted((content.get("methods") or {}).items()):
                identifier = method.get("id") or ".".join([api, *chain, resource, method_name])
                path = str(method.get("path", ""))
                parameters = dict(method.get("parameters") or {})
                if "{+" in path:
                    flat = method.get("flatPath")
                    if not flat:
                        path = None
                    else:
                        reserved = re.findall(r"\{\+([^}]+)\}", path)
                        for name in reserved:
                            parameters.pop(name, None)
                        for name in re.findall(r"\{([^}+]+)\}", flat):
                            parameters.setdefault(name, {"type": "string", "location": "path", "required": True})
                        flattened.append(identifier)
                        path = flat
                http = str(method.get("httpMethod", "GET")).lower()
                words = [singular(snake(w)) for w in [*chain, resource] if w and w not in drop]
                stable = snake("_".join(words + [snake(method_name)]))
                if name_prefix:
                    stable = f"{name_prefix}_{stable}"
                operation: dict = {
                    "summary": first_sentence(method.get("description")) or identifier,
                    "operationId": stable,
                    "tags": [chain[0] if chain else resource],
                    "x-lyxal-discovery-id": identifier,
                }
                if method.get("deprecated"):
                    operation["deprecated"] = True
                if path is None:
                    operation["x-lyxal-exclude"] = "chemin à expansion réservée {+…} sans flatPath : fonction propre à écrire"
                    path = str(method.get("path", "")).replace("{+", "{")
                resource_path = ".".join([*chain, resource]) if resource else ""
                if only and not any(resource_path == o or resource_path.startswith(o + ".") for o in only):
                    operation["x-lyxal-exclude"] = options.get("only_reason") or "ressource hors du périmètre retenu ([discovery.apis] only)"
                if not multi and (method.get("supportsMediaUpload") or method.get("supportsMediaDownload")):
                    media.append(identifier)
                operation["parameters"] = []
                for name, parameter in parameters.items():
                    location = parameter.get("location")
                    if location not in ("path", "query"):
                        continue
                    schema = discovery_schema({k: v for k, v in parameter.items() if k not in ("location", "required", "repeated", "description")}, ref_prefix)
                    asked = bool(parameter.get("required")) or location == "path" or required_text(parameter)
                    if parameter.get("repeated"):
                        schema = {"type": "array", "items": schema}
                    operation["parameters"].append({"name": name, "in": location, "required": asked, "schema": schema})
                for name in common:
                    if name not in parameters:
                        parameter = document["parameters"][name]
                        schema = discovery_schema({k: v for k, v in parameter.items() if k not in ("location", "required", "repeated", "description")}, ref_prefix)
                        operation["parameters"].append({"name": name, "in": "query", "required": False, "schema": schema})
                if isinstance(method.get("request"), dict):
                    operation["requestBody"] = {"required": True, "content": {"application/json": {"schema": discovery_schema(method["request"], ref_prefix)}}}
                    asked = discovery_required(document, method, path)
                    if asked:
                        operation["x-lyxal-required-body"] = asked
                response = {"description": "ok"}
                if isinstance(method.get("response"), dict):
                    response["content"] = {"application/json": {"schema": discovery_schema(method["response"], ref_prefix)}}
                operation["responses"] = {"200": response}
                # Portées données par la documentation quand le document n'en déclare aucune
                # ([discovery.apis.<document>] scopes, Business Profile, lot F6)
                listed = method.get("scopes") or options.get("scopes")
                if listed:
                    operation["security"] = [{"oauth2": list(listed)}]
                    if options.get("scopes_one"):
                        operation["x-lyxal-scope-alternatives"] = True
                full = prefix + "/" + path.lstrip("/")
                add(full, http, operation, full)
                if multi and options.get("media"):
                    media_variants(method, operation, http, full, stable)
            walk(content.get("resources") or {}, [*chain, resource])

    def media_variants(method: dict, operation: dict, http: str, full: str, stable: str) -> None:
        """Téléversement multipart (multipart_related, 4 Mio) et téléchargement (alt=media) d'une
        méthode qui les offre : opérations à part, noms <nom>_upload et <nom>_download."""
        protocols = ((method.get("mediaUpload") or {}).get("protocols") or {}).get("simple") or {}
        if method.get("supportsMediaUpload"):
            upload = copy.deepcopy(operation)
            upload["operationId"] = f"{stable}_upload"
            upload["summary"] = f"{operation['summary']} (upload)"
            upload["x-lyxal-media"] = "upload"
            upload.pop("deprecated", None)
            upath = str(protocols.get("path") or "")
            upload.pop("x-lyxal-exclude", None)
            if not protocols.get("multipart") or not upath:
                upload["x-lyxal-exclude"] = "téléversement sans protocole multipart : fonction propre à écrire"
                upath = full + ":upload"
            elif "{+" in upath:
                upload["x-lyxal-exclude"] = "téléversement à chemin à expansion réservée {+…} : fonction propre à écrire"
                upath = upath.replace("{+", "{")
            elif operation.get("x-lyxal-exclude"):
                upload["x-lyxal-exclude"] = operation["x-lyxal-exclude"]
            if "requestBody" not in upload:
                upload["requestBody"] = {"required": True, "content": {"application/json": {"schema": {"type": "object"}}}}
            upload["x-lyxal-server"] = root
            add(upath, http, upload, upath)
        if method.get("supportsMediaDownload") and http == "get" and not isinstance(method.get("response"), dict):
            # Méthode qui rend le contenu lui-même (sous-titres de YouTube, export de Drive) :
            # sortie binaire, sans alt=media
            operation["x-lyxal-media"] = "content"
        if method.get("supportsMediaDownload") and http == "get" and isinstance(method.get("response"), dict):
            download = copy.deepcopy(operation)
            download["operationId"] = f"{stable}_download"
            download["summary"] = f"{operation['summary']} (download)"
            download["x-lyxal-media"] = "download"
            download["responses"] = {"200": {"description": "contenu"}}
            add(full, http, download, full + "?alt=media")

    walk(document.get("resources") or {}, [])
    if document.get("methods"):
        walk({"": {"methods": document["methods"]}}, [])
    if flattened:
        what = f"{api} : " if multi else ""
        notes.append(["paths", f"{what}chemins à expansion réservée {{+…}} remplacés par flatPath (paramètres de chemin ajoutés) : " + ", ".join(sorted(flattened))])
    if media:
        notes.append(["inputs", "envoi ou téléchargement de fichier (mediaUpload, supportsMediaDownload) non repris, seules les métadonnées le sont : " + ", ".join(sorted(media))])
    scopes = ((document.get("auth") or {}).get("oauth2") or {}).get("scopes") or {}
    if not multi:
        notes.append(["auth", "Discovery ne donne pas les adresses d'autorisation ni de jeton : moyens à écrire dans [auth] entries"])
    return {
        "openapi": "3.0.3",
        "info": {"title": document.get("title") or document.get("name", "?"), "version": document.get("revision") or document.get("version", "?")},
        "servers": [{"url": f"{root}{prefix}"}],
        "paths": paths,
        "components": {
            "schemas": {f"{ref_prefix}{k}": discovery_schema(v, ref_prefix) for k, v in (document.get("schemas") or {}).items()},
            "securitySchemes": {"oauth2": {"type": "oauth2", "flows": {}}} if scopes or options.get("scopes") else {},
        },
        "x-lyxal-names-from": "operation_id",
        "x-lyxal-errors": {"style": "google"},
        "x-lyxal-notes": notes,
    }


def merge_discovery(files: list[Path], settings: dict) -> dict:
    """Plusieurs documents Google Discovery (PR V1-3 : une API par document, chacune servie par
    son hôte) réunis en une description : composants préfixés par le nom du fichier, chaque
    opération avec son adresse (`servers` de l'opération : rootUrl et servicePath), sa clé
    `<MÉTHODE> <hôte><chemin>` (`?alt=media` pour un téléchargement) et son fichier source
    (`[services.files]`). Réglages `[discovery]` : `common_parameters`, `scopes` (`one`),
    `scope_order`, `media`, `[discovery.apis.<fichier>]` (`name` : préfixe des noms ; `only`,
    `only_reason` ; `name_skip` : ressources de structure écartées des noms, `projects`…)."""
    config = settings.get("discovery") or {}
    apis = config.get("apis") or {}
    merged: dict = {"openapi": "3.0.3", "info": {}, "servers": None, "paths": {}, "components": {"schemas": {}, "securitySchemes": {}}}
    revisions, notes = [], []
    for file in files:
        document = load_document(file)
        if document.get("kind") != "discovery#restDescription":
            raise GenerateError(f"{file.name} : document Google Discovery attendu")
        own = apis.get(file.stem) or {}
        unknown = sorted(set(own) - {"name", "only", "only_reason", "name_skip", "scopes"})
        if unknown:
            raise GenerateError(f"[discovery.apis.{file.stem}] : clés inconnues {unknown}")
        converted = discovery_to_openapi(document, {
            "file": file.name,
            "name": own.get("name") or snake(str(document.get("name") or file.stem)),
            "common": list(config.get("common_parameters") or []),
            "only": own.get("only"),
            "only_reason": own.get("only_reason"),
            "media": bool(config.get("media")),
            "scopes_one": config.get("scopes") == "one",
            "drop": list(own.get("name_skip") or []),
            "scopes": list(own.get("scopes") or []),
        })
        revisions.append(str(converted["info"]["version"]))
        if merged["servers"] is None:
            merged["servers"] = converted["servers"]
        for slot, item in converted["paths"].items():
            if slot in merged["paths"]:
                raise GenerateError(f"{file.name} : chemin {slot} déjà décrit")
            merged["paths"][slot] = item
        merged["components"]["schemas"].update(converted["components"]["schemas"])
        merged["components"]["securitySchemes"].update(converted["components"]["securitySchemes"])
        notes += converted["x-lyxal-notes"]
    unknown = sorted(set(apis) - {f.stem for f in files})
    if unknown:
        raise GenerateError(f"[discovery.apis] : documents absents {unknown}")
    merged["info"] = {"title": f"{len(files)} documents Google Discovery", "version": max(revisions) if revisions else "?"}
    merged["x-lyxal-names-from"] = "operation_id"
    merged["x-lyxal-errors"] = {"style": "google"}
    notes.append(["auth", "Discovery ne donne pas les adresses d'autorisation ni de jeton : moyens à écrire dans [auth] entries"])
    merged["x-lyxal-notes"] = notes
    return merged


# ---------------------------------------------------------------------------
# Dropbox Stone (PR G2) : fichiers .stone → OpenAPI 3 (routes RPC en POST)
# ---------------------------------------------------------------------------

STONE_TOKEN = re.compile(r'\s*(?:(?P<string>"(?:\\.|[^"\\])*")|(?P<number>-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)(?![A-Za-z_])'
                         r'|(?P<name>[A-Za-z_][A-Za-z0-9_./]*)|(?P<punct>[()=,?@*:\[\]]))')
STONE_INTEGERS = {"Int32": (-2147483648, 2147483647), "UInt32": (0, 4294967295), "Int64": (None, None), "UInt64": (0, None)}


def stone_lines(text: str) -> list[tuple[int, str]]:
    """Lignes logiques (indentation, texte) : commentaires retirés, chaînes sur plusieurs lignes
    gardées entières."""
    lines, current, indent, in_string, start = [], [], 0, False, True
    index = 0
    while index < len(text):
        char = text[index]
        if start:
            spaces = 0
            while index < len(text) and text[index] in " \t":
                spaces += 4 if text[index] == "\t" else 1
                index += 1
            indent, start = spaces, False
            continue
        if in_string:
            current.append(char)
            if char == "\\" and index + 1 < len(text):
                current.append(text[index + 1])
                index += 1
            elif char == '"':
                in_string = False
        elif char == '"':
            in_string = True
            current.append(char)
        elif char == "#":
            while index < len(text) and text[index] != "\n":
                index += 1
            continue
        elif char == "\n":
            if "".join(current).strip():
                lines.append((indent, "".join(current).strip()))
            current, start = [], True
        else:
            current.append(char)
        index += 1
    if in_string:
        raise GenerateError("fichier Stone : chaîne non fermée")
    if "".join(current).strip():
        lines.append((indent, "".join(current).strip()))
    return lines


def stone_tree(lines: list[tuple[int, str]]) -> list[dict]:
    root: dict = {"indent": -1, "children": []}
    stack = [root]
    for indent, text in lines:
        while stack[-1]["indent"] >= indent:
            stack.pop()
        node = {"indent": indent, "text": text, "children": []}
        stack[-1]["children"].append(node)
        stack.append(node)
    return root["children"]


def stone_tokens(text: str) -> list[tuple[str, str]]:
    tokens, position = [], 0
    text = text.rstrip()
    while position < len(text):
        match = STONE_TOKEN.match(text, position)
        if not match or match.end() == position:
            raise GenerateError(f"fichier Stone : ligne illisible « {text[:80]} »")
        tokens.append((match.lastgroup, match.group(match.lastgroup)))
        position = match.end()
    return tokens


def stone_value(token: tuple[str, str]):
    kind, text = token
    if kind == "string":
        return json.loads(text, strict=False)
    if kind == "number":
        return float(text) if re.search(r"[.eE]", text) else int(text)
    return {"true": True, "false": False, "null": None}.get(text, {"$tag": text})


def stone_example_value(parts: list[tuple[str, str]]):
    """Valeur d'un champ d'exemple : scalaire, ou liste de scalaires `[a, b]` ; `None` sinon
    (référence à un autre exemple, liste d'objets : ignorées)."""
    if len(parts) == 1:
        value = stone_value(parts[0])
        return None if isinstance(value, dict) else value
    if len(parts) >= 2 and parts[0][1] == "[" and parts[-1][1] == "]":
        inner = parts[1:-1]
        values = [stone_value(token) for token in inner[0::2]]
        if all(token[1] == "," for token in inner[1::2]) and not any(isinstance(v, dict) for v in values):
            return values
    return None


class StoneReader:
    """Lecture des espaces de noms Stone : alias, structures, unions, routes."""

    def __init__(self):
        self.namespaces: dict[str, dict] = {}
        self.notes: list[list[str]] = []

    @staticmethod
    def docstring(node: dict) -> str | None:
        for child in node["children"]:
            tokens = stone_tokens(child["text"])
            if len(tokens) == 1 and tokens[0][0] == "string":
                return json.loads(tokens[0][1], strict=False)
        return None

    def type_expr(self, tokens: list, at: int) -> tuple[dict, int]:
        kind, name = tokens[at]
        if kind != "name":
            raise GenerateError(f"fichier Stone : type attendu, trouvé « {name} »")
        expr: dict = {"name": name, "args": [], "options": {}, "nullable": False}
        at += 1
        if at < len(tokens) and tokens[at][1] == "(":
            at += 1
            while tokens[at][1] != ")":
                if tokens[at][0] == "name" and at + 1 < len(tokens) and tokens[at + 1][1] == "=":
                    expr["options"][tokens[at][1]] = stone_value(tokens[at + 2])
                    at += 3
                elif tokens[at][0] == "name":
                    sub, at = self.type_expr(tokens, at)
                    expr["args"].append(sub)
                else:
                    expr["args"].append(stone_value(tokens[at]))
                    at += 1
                if tokens[at][1] == ",":
                    at += 1
            at += 1
        if at < len(tokens) and tokens[at][1] == "?":
            expr["nullable"] = True
            at += 1
        return expr, at

    def members(self, node: dict, where: str, union: bool, namespace: dict | None = None) -> tuple[list[dict], dict]:
        members, examples = [], {}
        for child in node["children"]:
            tokens = stone_tokens(child["text"])
            if len(tokens) == 1 and tokens[0][0] == "string":
                continue
            head = tokens[0][1]
            if head == "example" and len(tokens) >= 2:
                values = {}
                for line in child["children"]:
                    parts = stone_tokens(line["text"])
                    if len(parts) >= 3 and parts[1][1] == "=" and parts[0][0] == "name":
                        value = stone_example_value(parts[2:])
                        if value is not None:
                            values[parts[0][1]] = value
                examples[tokens[1][1]] = values
                continue
            if head in ("union", "union_closed") and not union and len(tokens) <= 2:
                self.notes.append(["inputs", f"{where} : sous-types énumérés lus par les seuls champs du type de base"])
                continue
            catch_all = len(tokens) >= 2 and tokens[1][1] == "*"
            member: dict = {"name": head, "doc": self.docstring(child), "type": None, "default": None, "has_default": False}
            at = 2 if catch_all else 1
            if at < len(tokens) and tokens[at][0] == "name":
                member["type"], at = self.type_expr(tokens, at)
            while at < len(tokens) and tokens[at][1] == "@":
                at += 2
            if at < len(tokens) and tokens[at][1] == "=":
                member["has_default"], member["default"] = True, stone_value(tokens[at + 1])
                at += 2
            if at != len(tokens) or (member["type"] is None and not union):
                raise GenerateError(f"fichier Stone : {where} : membre illisible « {child['text'][:80]} »")
            # Type défini sur place sous le membre (`type PropertyType` suivi d'un bloc `union`) :
            # rangé dans l'espace de noms sous le nom `<Type>_<Nom>`, propre à ce membre
            inline = [c for c in child["children"] if c["text"] in ("struct", "union", "union_closed")]
            if inline and member["type"] is not None and namespace is not None:
                local = where.rsplit(".", 1)[-1] + "_" + member["type"]["name"]
                inner, inner_examples = self.members(inline[0], f"{where.rsplit('.', 1)[0]}.{local}", inline[0]["text"] != "struct", namespace)
                namespace["types"][local] = {"kind": "struct" if inline[0]["text"] == "struct" else "union", "name": local,
                                             "extends": None, "members": inner, "examples": inner_examples,
                                             "closed": inline[0]["text"] == "union_closed"}
                member["type"] = {**member["type"], "name": local}
            members.append(member)
        return members, examples

    def read(self, text: str, source: str) -> None:
        namespace = None
        for node in stone_tree(stone_lines(text)):
            tokens = stone_tokens(node["text"])
            keyword = tokens[0][1]
            if keyword == "namespace":
                namespace = self.namespaces.setdefault(tokens[1][1], {"name": tokens[1][1], "aliases": {}, "types": {}, "routes": [], "doc": None})
                namespace["doc"] = namespace["doc"] or self.docstring(node)
                continue
            if namespace is None:
                raise GenerateError(f"{source} : namespace attendu en tête")
            if keyword == "import" or keyword.startswith("annotation"):
                continue
            if keyword == "alias":
                expr, _ = self.type_expr(tokens, 3)
                namespace["aliases"][tokens[1][1]] = expr
            elif keyword in ("struct", "union", "union_closed"):
                name = tokens[1][1]
                parent = tokens[3][1] if len(tokens) >= 4 and tokens[2][1] == "extends" else None
                members, examples = self.members(node, f"{namespace['name']}.{name}", keyword != "struct", namespace)
                namespace["types"][name] = {"kind": "struct" if keyword == "struct" else "union", "name": name,
                                            "extends": parent, "members": members, "examples": examples,
                                            "closed": keyword == "union_closed"}
            elif keyword == "route":
                name, version, at = tokens[1][1], 1, 2
                if tokens[at][1] == ":":
                    version, at = int(tokens[at + 1][1]), at + 2
                if tokens[at][1] != "(":
                    raise GenerateError(f"{source} : route {name} : (argument, résultat, erreur) attendus")
                types, at = [], at + 1
                while tokens[at][1] != ")":
                    expr, at = self.type_expr(tokens, at)
                    types.append(expr)
                    if tokens[at][1] == ",":
                        at += 1
                deprecated = any(t[1] == "deprecated" for t in tokens[at:])
                attrs = {}
                for child in node["children"]:
                    if child["text"] == "attrs":
                        for line in child["children"]:
                            parts = stone_tokens(line["text"])
                            if len(parts) >= 3 and parts[1][1] == "=":
                                value = stone_value(parts[2])
                                attrs[parts[0][1]] = value["$tag"] if isinstance(value, dict) else value
                if len(types) != 3:
                    raise GenerateError(f"{source} : route {name} : trois types attendus")
                namespace["routes"].append({"name": name, "version": version, "arg": types[0], "result": types[1],
                                            "error": types[2], "deprecated": deprecated, "attrs": attrs,
                                            "doc": self.docstring(node)})
            else:
                raise GenerateError(f"{source} : définition Stone {keyword} non prise en charge")


def read_stone(path: Path) -> StoneReader:
    files = sorted(path.glob("*.stone")) if path.is_dir() else [path]
    if not files:
        raise GenerateError(f"{path} : aucun fichier .stone")
    reader = StoneReader()
    for file in files:
        reader.read(file.read_text(encoding="utf-8"), file.name)
    return reader


class StoneConverter:
    def __init__(self, reader: StoneReader, settings: dict):
        self.reader = reader
        self.settings = settings.get("stone", {})
        self.components: dict = {}
        self.notes = list(reader.notes)

    def lookup(self, name: str, namespace: str) -> tuple[str, str]:
        if "." in name:
            space, name = name.split(".", 1)
        else:
            space = namespace
        if space not in self.reader.namespaces:
            raise GenerateError(f"fichier Stone : espace de noms {space} inconnu")
        return space, name

    def schema(self, expr: dict, namespace: str) -> dict | None:
        """Schéma OpenAPI d'un type Stone (`None` : `Void`)."""
        name, options = expr["name"], expr["options"]
        if name == "Void":
            return None
        if name == "String":
            out: dict = {"type": "string"}
            if "min_length" in options:
                out["minLength"] = options["min_length"]
            if "max_length" in options:
                out["maxLength"] = options["max_length"]
            if "pattern" in options:
                out["pattern"] = "^(?:" + options["pattern"] + ")$"
            return out
        if name == "Boolean":
            return {"type": "boolean"}
        if name in STONE_INTEGERS:
            low, high = STONE_INTEGERS[name]
            out = {"type": "integer"}
            low, high = options.get("min_value", low), options.get("max_value", high)
            if low is not None:
                out["minimum"] = low
            if high is not None:
                out["maximum"] = high
            return out
        if name in ("Float32", "Float64"):
            out = {"type": "number"}
            if "min_value" in options:
                out["minimum"] = options["min_value"]
            if "max_value" in options:
                out["maximum"] = options["max_value"]
            return out
        if name == "Timestamp":
            if expr["args"] and expr["args"][0] != "%Y-%m-%dT%H:%M:%SZ":
                self.notes.append(["inputs", f"horodatage Stone au format {expr['args'][0]} lu comme un texte"])
                return {"type": "string"}
            return {"type": "string", "format": "date-time"}
        if name == "Bytes":
            return {"type": "string", "format": "byte"}
        if name == "List":
            item = self.schema(expr["args"][0], namespace) or {}
            out = {"type": "array", "items": item}
            if "min_items" in options:
                out["minItems"] = options["min_items"]
            if "max_items" in options:
                out["maxItems"] = options["max_items"]
            return out
        if name == "Map":
            return {"type": "object", "additionalProperties": self.schema(expr["args"][1], namespace) or {}}
        space, local = self.lookup(name, namespace)
        found = self.reader.namespaces[space]
        if local in found["aliases"]:
            alias = dict(found["aliases"][local])
            return self.schema(alias, space)
        if local not in found["types"]:
            raise GenerateError(f"fichier Stone : type {space}.{local} inconnu")
        key = f"{space}.{local}"
        if key not in self.components:
            self.components[key] = {}
            self.components[key] = self.definition(found["types"][local], space)
        return {"$ref": f"#/components/schemas/{key}"}

    def fields(self, definition: dict, space: str) -> list[dict]:
        if definition["extends"]:
            parent_space, parent = self.lookup(definition["extends"], space)
            inherited = self.fields(self.reader.namespaces[parent_space]["types"][parent], parent_space)
        else:
            inherited = []
        return inherited + [{**m, "space": space} for m in definition["members"]]

    def definition(self, definition: dict, space: str) -> dict:
        members = self.fields(definition, space)
        if definition["kind"] == "struct":
            properties, required = {}, []
            for member in members:
                schema = self.schema(member["type"], member["space"]) or {}
                if member["has_default"] and not isinstance(member["default"], dict):
                    schema = {**schema, "default": member["default"]}
                if member["doc"]:  # elle seule dit qu'une adresse est temporaire (`secret_leaf`)
                    schema = {**schema, "description": member["doc"]}
                properties[member["name"]] = schema
                if not member["type"]["nullable"] and not member["has_default"]:
                    required.append(member["name"])
            out = {"type": "object", "properties": properties}
            if required:
                out["required"] = required
            example = definition["examples"].get("default")
            if example and all(k in example for k in required):
                out["example"] = example
            return out
        tags = [m["name"] for m in members]
        if all(m["type"] is None or m["type"]["name"] == "Void" for m in members):
            # Union sans valeur : forme courte acceptée par le service, le nom de l'étiquette
            return {"type": "string", "enum": tags}
        return {"type": "object", "properties": {".tag": {"type": "string", "enum": tags}}, "required": [".tag"], "additionalProperties": True}

    def convert(self) -> dict:
        paths: dict = {}
        # Route de suite (`<route>/continue`) : clé de l'opération qui reprend la liste
        continued: dict[str, str] = {}
        for space in sorted(self.reader.namespaces):
            for route in self.reader.namespaces[space]["routes"]:
                if route["name"].endswith("/continue") and not route["deprecated"]:
                    suffix = f"_v{route['version']}" if route["version"] > 1 else ""
                    continued[f"{space}/{route['name'][:-len('/continue')]}"] = f"POST /{space}/{route['name']}{suffix}"
        for space in sorted(self.reader.namespaces):
            for route in sorted(self.reader.namespaces[space]["routes"], key=lambda r: (r["name"], r["version"])):
                suffix = f"_v{route['version']}" if route["version"] > 1 else ""
                path = f"/{space}/{route['name']}{suffix}"
                attrs = route["attrs"]
                scope = attrs.get("scope")
                operation: dict = {
                    "summary": first_sentence(re.sub(r":(?:field|route|type|val|link):`([^`]*)`", r"\1", route["doc"] or "")) or path,
                    "operationId": snake(f"{space}_{route['name']}{suffix}"),
                    "tags": [space],
                    "x-lyxal-effect": "read" if isinstance(scope, str) and scope.endswith(".read") else "write",
                    "x-lyxal-rpc": True,
                }
                if route["deprecated"]:
                    operation["deprecated"] = True
                style, host = attrs.get("style", "rpc"), attrs.get("host", "api")
                if style != "rpc" or host != "api":
                    operation["x-lyxal-exclude"] = f"route {style} sur l'hôte {host} (Dropbox-API-Arg, contenu binaire) : fonction propre à écrire"
                elif attrs.get("is_preview"):
                    operation["x-lyxal-exclude"] = "route en aperçu (is_preview) : contrat instable"
                if scope:
                    operation["security"] = [{"oauth2": [scope]}]
                if attrs.get("auth") == "noauth":
                    operation["security"] = []
                elif attrs.get("auth") not in (None, "user"):
                    self.notes.append(["auth", f"{space}/{route['name']} : authentification {attrs['auth']} (compte d'équipe ou d'application) à relire"])
                argument = self.schema(route["arg"], space)
                if argument is not None:
                    body: dict = {"schema": argument}
                    resolved = self.components.get(argument.get("$ref", "").rsplit("/", 1)[-1], {})
                    if "example" in resolved:
                        body["example"] = resolved["example"]
                    operation["requestBody"] = {"required": True, "content": {"application/json": body}}
                result = self.schema(route["result"], space)
                response = {"description": "ok"}
                if result is not None:
                    response["content"] = {"application/json": {"schema": result}}
                operation["responses"] = {"200": response}
                continuation = continued.get(f"{space}/{route['name'].removesuffix('/continue')}")
                target = self.components.get((result or {}).get("$ref", "").rsplit("/", 1)[-1], {})
                fields = target.get("properties") or {}
                if continuation and fields.get("cursor", {}).get("type") == "string" and fields.get("has_more", {}).get("type") == "boolean":
                    operation["x-lyxal-pagination"] = {"style": "continue_operation", "operation_key": continuation,
                                                       "next": "/cursor", "has_more": "/has_more"}
                paths[path] = {"post": operation}
        self.notes.append(["auth", "Stone ne donne pas les adresses d'autorisation ni de jeton : moyens à écrire dans [auth] entries"])
        title = self.settings.get("title", "Dropbox Stone")
        return {
            "openapi": "3.0.3",
            "info": {"title": title, "version": self.settings.get("version", "?")},
            "paths": paths,
            "components": {"schemas": self.components, "securitySchemes": {"oauth2": {"type": "oauth2", "flows": {}}}},
            "x-lyxal-names-from": "operation_id",
            "x-lyxal-errors": {"style": "json_pointer", "code": "/error/.tag"},
            "x-lyxal-notes": self.notes,
        }


def stone_to_openapi(reader: StoneReader, settings: dict) -> dict:
    return StoneConverter(reader, settings).convert()


# ---------------------------------------------------------------------------
# Schémas
# ---------------------------------------------------------------------------

def typed_text(forms: list[dict]) -> dict | None:
    """Forme typée d'un choix « entier ou texte », ou « booléen ou texte true / false » ; texte d'un
    choix « texte ou liste sans éléments décrits » (valeurs séparées par des virgules)."""
    by_type = {form.get("type"): form for form in forms}
    if len(forms) != 2 or "string" not in by_type:
        return None
    if "integer" in by_type and "enum" not in by_type["string"]:
        return by_type["integer"]
    if "boolean" in by_type and by_type["string"].get("enum") in (None, ["true", "false"], ["false", "true"]):
        return by_type["boolean"]
    if "array" in by_type and not by_type["array"].get("items"):
        return by_type["string"]
    return None


class Spec:
    def __init__(self, document: dict):
        self.document = document
        # Propriétés jamais reprises en entrée outre celles en lecture seule ([inputs] skip_marked :
        # extensions qui les marquent, navigations de Microsoft Graph) et jamais exigées
        # ([inputs] never_required : « @odata.type » que Graph déclare exigé pour le polymorphisme)
        self.skip_marks: tuple[str, ...] = ()
        self.never_required: frozenset[str] = frozenset()
        # Propriétés lues comme un texte ordinaire, sans règle d'identifiant déduite du nom
        # ([inputs] plain : « siret_address », adresse d'un établissement et non un SIRET)
        self.plain_names: frozenset[str] = frozenset()
        # Propriétés dont la liste de valeurs déclarée n'est pas reprise ([inputs] open_values,
        # lot C7, Procore : la « liste » d'une unité de mesure est une phrase qui renvoie au
        # référentiel de l'entreprise) : type seul contrôlé
        self.open_value_names: frozenset[str] = frozenset()
        # Propriétés de texte qui portent le contenu d'un fichier en Base64 ([inputs]
        # base64_content : « fichierFacture » de Chorus Pro, que la description déclare en texte
        # sans format) et noms où le réglage a servi
        self.base64_names: frozenset[str] = frozenset()
        self.base64_used: set[str] = set()
        # Motifs des champs de corps des réglages ([inputs.body_patterns]) et noms où ils ont servi
        self.body_patterns: dict[str, str] = {}
        # Partie d'un `allOf` qui n'est qu'un `oneOf` / `anyOf` d'objets ([inputs]
        # merge_alternatives, lot C7 bis, Sendcloud : commande désignée par son identifiant ou par
        # son numéro) : propriétés de toutes les formes admises, aucune exigée
        self.merge_alternatives: bool | str = False
        # Listes au choix dont les éléments n'ont pas le même type : tous admis ([inputs] mixed_items)
        self.mixed_items = False
        # Nombre entier ou booléen, ou le même écrit en texte : lu typé ([inputs] typed_texts)
        self.typed_texts = False
        self.body_patterns_used: set[str] = set()
        # Longueur admise d'un texte de corps sans maxLength ([inputs.text_lengths], lot C8 b :
        # contenu HTML d'une campagne ou d'un article, au-delà de MAX_STRING) et noms où elle a servi
        self.text_lengths: dict[str, int] = {}
        self.text_lengths_used: set[str] = set()
        # Nombre d'éléments admis d'une liste d'un corps ([inputs.list_lengths], lot C11 a, Klaviyo :
        # travaux qui ne rendent aucun résultat par élément), par « <opération>.<champ> »
        self.list_lengths: dict[str, int] = {}
        self.list_lengths_used: set[str] = set()
        self.skip_binary = False
        # Corps multipart/form-data sans fichier exigé lus en formulaire simple ([body]
        # multipart_as_form) ; listes et objets d'un formulaire donnés en un texte ([inputs] form_texts)
        self.multipart_as_form = False
        self.form_texts_used: set[str] = set()
        # Champs de chaque schéma nommé lu par `response_fields` (lot F4)
        self.fields_of_ref: dict[str, tuple[dict[str, bool], set[str]]] = {}

    def skipped(self, node) -> bool:
        """Propriété non reprise en entrée : lecture seule, ou marquée par une extension de
        `[inputs] skip_marked`."""
        resolved = self.resolve(node)
        if resolved.get("readOnly"):
            return True
        if self.skip_binary:
            # Contenu binaire déclaré dans un corps JSON ([inputs] skip_binary, lot C7 quinquies : pièces
            # jointes de Front, envoyées en multipart seulement) : propriété non reprise
            items = self.resolve(resolved.get("items")) if isinstance(resolved.get("items"), dict) else {}
            if resolved.get("format") == "binary" or items.get("format") == "binary":
                return True
        return any((isinstance(node, dict) and node.get(mark)) or resolved.get(mark) for mark in self.skip_marks)

    def required_files(self, schema: dict) -> bool:
        """Vrai si un corps de formulaire exige un contenu binaire, ou n'est fait que de lui."""
        flat = self.flatten(schema)[0]
        properties = flat.get("properties") or {}

        def binary(node) -> bool:
            resolved = self.resolve(node)
            items = self.resolve(resolved.get("items")) if isinstance(resolved.get("items"), dict) else {}
            return resolved.get("format") == "binary" or items.get("format") == "binary"

        files = {name for name, node in properties.items() if binary(node)}
        return not properties or bool(files & set(flat.get("required") or [])) or files == set(properties)

    def required(self, schema: dict) -> set[str]:
        """Propriétés exigées d'un objet, sans celles de `[inputs] never_required`."""
        return set(schema.get("required", [])) - self.never_required

    def resolve(self, node, depth: int = 0):
        seen = 0
        while isinstance(node, dict) and "$ref" in node and seen < 32:
            ref = node["$ref"]
            if not ref.startswith("#/"):
                raise GenerateError(f"référence externe non prise en charge : {ref}")
            target = self.document
            for part in ref[2:].split("/"):
                part = part.replace("~1", "/").replace("~0", "~")
                target = target.get(part, {}) if isinstance(target, dict) else {}
            extra = {k: v for k, v in node.items() if k != "$ref"}
            if "schema" in extra and isinstance(target, dict) and isinstance(target.get("schema"), dict):
                # Paramètre référencé dont le schéma est précisé à côté de la référence (OpenAPI
                # 3.1 : `{"$ref": ".../Page", "schema": {"default": 1}}`, Infomaniak) : le schéma
                # écrit à côté complète celui du paramètre, il ne le remplace pas ; un schéma
                # qui n'est pas un objet (`"schema": []`) ne dit rien, celui du paramètre reste
                extra["schema"] = {**target["schema"], **(extra["schema"] if isinstance(extra["schema"], dict) else {})}
            node = {**target, **extra} if extra and isinstance(target, dict) else target
            seen += 1
        return node if isinstance(node, dict) else {}

    def secret_leaf(self, name: str, node, depth: int = 0) -> bool:
        """Vrai si la propriété `name`, décrite par `node`, porte la valeur d'un secret : nom secret
        d'un texte libre (ni énumération, ni date), d'une liste de textes, d'un code PIN en nombre
        ou d'une valeur sans type ; ou adresse que sa description dit signée ou temporaire."""
        schema = self.resolve(node)
        parts = [p for key in ("allOf", "oneOf", "anyOf") for p in schema.get(key) or []]
        if parts and depth < 4:
            return any(self.secret_leaf(name, {**self.resolve(p), "description": self.resolve(p).get("description") or schema.get("description")}, depth + 1)
                       for p in parts if self.resolve(p).get("type") != "null")
        kinds = schema.get("type")
        kinds = {k for k in (kinds if isinstance(kinds, list) else [kinds]) if k not in ("null", None)}
        if "enum" in schema or "const" in schema or schema.get("format") in ("date", "date-time", "time", "duration"):
            return False
        words = set(secret_names.words(name))
        text = not kinds and not schema.get("properties") and "additionalProperties" not in schema or "string" in kinds
        if text and words & secret_names.ADDRESS_WORDS and secret_names.SIGNED_TEXT.search(str(schema.get("description") or "")):
            return True
        if "array" in kinds and depth < 4:
            return self.secret_leaf(name, schema.get("items") or {}, depth + 1)
        if kinds & {"integer", "number"} and words & secret_names.NUMERIC_WORDS:
            text = True
        return text and secret_names.secret_name(name)

    def secrets_left(self, schema, declared: list[str]) -> set[str]:
        """Champs secrets d'une réponse qu'un retrait déclaré ne couvre pas, lus par leur chemin
        complet : `/left/token` ne traite pas `right.token`, même absent de l'exemple. Un schéma
        récursif est relu pour chaque ensemble de chemins en cours (nombre fini)."""
        names = {e for e in declared if not e.startswith("/")}
        floating = frozenset(tuple(secret_names.segments(e)[1:]) for e in declared if e.startswith("/**/"))
        start = frozenset(tuple(secret_names.segments(e)) for e in declared if e.startswith("/") and not e.startswith("/**/"))
        left: set[str] = set()
        seen: set[tuple[str, frozenset]] = set()
        stack = [(schema, start)]
        while stack:
            node, active = stack.pop()
            if isinstance(node, list):
                stack.extend((part, active) for part in node)
                continue
            if not isinstance(node, dict):
                continue
            if isinstance(node.get("$ref"), str) and (node["$ref"], active) not in seen:
                seen.add((node["$ref"], active))
                stack.append((self.resolve({"$ref": node["$ref"]}), active))
            for key in ("allOf", "oneOf", "anyOf"):
                stack.append((node.get(key), active))
            paths = active | floating
            each = frozenset(p[1:] for p in paths if p[0] == "*" and len(p) > 1)
            for key in ("items", "prefixItems", "additionalProperties"):
                stack.append((node.get(key), each))
            properties = node.get("properties")
            if not isinstance(properties, dict):
                continue
            expiring = secret_names.expiring_addresses(properties)
            for name, value in properties.items():
                following = frozenset(p[1:] for p in paths if p[0] in ("*", name))
                if name in names or () in following:
                    continue
                if name in expiring or self.secret_leaf(name, value):
                    left.add(name)
                stack.append((value, following))
        return left

    def response_fields(self, schema) -> dict[str, bool]:
        """Propriétés d'une réponse à toute profondeur (références récursives comprises) : nom →
        vrai si une de ses descriptions en fait un secret (`secret_leaf`)."""
        def direct(root) -> tuple[dict[str, bool], set[str]]:
            fields: dict[str, bool] = {}
            references: set[str] = set()
            stack = [root]
            while stack:
                node = stack.pop()
                if isinstance(node, list):
                    stack.extend(node)
                    continue
                if not isinstance(node, dict):
                    continue
                if isinstance(node.get("$ref"), str):
                    references.add(node["$ref"])
                for key in ("items", "prefixItems", "additionalProperties", "allOf", "oneOf", "anyOf"):
                    if key in node:
                        stack.append(node[key])
                properties = node.get("properties")
                if isinstance(properties, dict):
                    expiring = secret_names.expiring_addresses(properties)
                    for name, value in properties.items():
                        fields[name] = fields.get(name, False) or name in expiring or self.secret_leaf(name, value)
                        stack.append(value)
            return fields, references

        fields, waiting = direct(schema)
        fields, seen = dict(fields), set()
        while waiting:
            reference = waiting.pop()
            if reference in seen:
                continue
            seen.add(reference)
            if reference not in self.fields_of_ref:
                self.fields_of_ref[reference] = direct(self.resolve({"$ref": reference}))
            found, following = self.fields_of_ref[reference]
            for name, secret in found.items():
                fields[name] = fields.get(name, False) or secret
            waiting |= following - seen
        return fields

    def alternatives(self, part: dict) -> dict | None:
        """Propriétés réunies des formes d'une partie d'`allOf` qui n'est qu'un `oneOf` / `anyOf`
        d'objets décrits ; `None` pour toute autre partie."""
        part = self.resolve(part)
        for key in ("oneOf", "anyOf"):
            if key in part and set(part) <= {key, "title", "description"}:
                branches = [self.flatten(branch)[0] for branch in part[key]]
                if branches and all(b.get("type") == "object" and b.get("properties") for b in branches):
                    properties: dict = {}
                    for branch in branches:
                        for name, value in branch["properties"].items():
                            properties[name] = self.either(properties[name], value) if name in properties else value
                    return properties
        return None

    def either(self, first: dict, second: dict) -> dict:
        """Même propriété décrite par deux formes au choix (lot C10 a, Intercom : `type` vaut `user`
        ou `admin` selon la forme) : valeurs admises réunies, bornes les plus larges, objets et
        listes réunis ; le reste, qui ne vaut que pour une forme, n'est pas gardé."""
        words = ("title", "description", "example", "examples", "default", "deprecated")
        bare = [{k: v for k, v in each.items() if k not in words} if isinstance(each, dict) else each for each in (first, second)]
        if bare[0] == bare[1]:
            return first
        a, null_a, _ = self.flatten(first)
        b, null_b, _ = self.flatten(second)
        for form in (a, b):
            # Liste de valeurs écrite sans type
            if "type" not in form and form.get("enum") and all(isinstance(value, str) for value in form["enum"]):
                form["type"] = "string"
        kind = a.get("type")
        if kind is None or kind != b.get("type"):
            return {"oneOf": [first, second]}
        if kind == "object":
            return {"anyOf": [first, second]}
        joined = {k: v for k, v in a.items() if k in words or (k in b and b[k] == v)}
        if kind == "array":
            joined["items"] = self.either(a.get("items") or {}, b.get("items") or {})
        if isinstance(a.get("enum"), list) and isinstance(b.get("enum"), list):
            joined["enum"] = a["enum"] + [value for value in b["enum"] if value not in a["enum"]]
        for bound, widest in (("minLength", min), ("maxLength", max), ("minimum", min), ("maximum", max), ("minItems", min), ("maxItems", max)):
            if bound in a and bound in b:
                joined[bound] = widest(a[bound], b[bound])
        if null_a or null_b:
            joined["nullable"] = True
        return joined

    def flatten(self, schema: dict) -> tuple[dict, bool, list[str]]:
        """Schéma ramené à une forme : `allOf` fusionné, `null` retiré (nullable), `oneOf` /
        `anyOf` pris par la forme la plus large (signalé)."""
        schema = self.resolve(schema)
        notes: list[str] = []
        nullable = bool(schema.get("nullable"))
        kind = schema.get("type")
        if isinstance(kind, list):
            # `null` écrit sans guillemets dans la liste (`["string", null]`, Weezevent) : lu comme "null"
            nullable = nullable or "null" in kind or None in kind
            kinds = [k for k in kind if k not in ("null", None)]
            schema = {**schema, "type": kinds[0] if len(kinds) == 1 else None}
            if len(kinds) > 1:
                notes.append("plusieurs types : forme la plus large")
                schema = {k: v for k, v in schema.items() if k != "type"}
                if set(kinds) <= set(UNION_TYPES):
                    # Types déclarés ensemble (`type: [string, object]`, OpenAPI 3.1) : admis tels
                    # quels quand l'un est un scalaire (lot C7 bis, Sendcloud et Weezevent)
                    schema["x-lyxal-types"] = sorted(UNION_TYPES[k] for k in kinds)
        if "allOf" in schema:
            merged: dict = {k: v for k, v in schema.items() if k != "allOf"}
            properties, required = dict(merged.get("properties", {})), list(merged.get("required", []))
            for part in schema["allOf"]:
                alternatives = self.alternatives(part) if self.merge_alternatives else None
                if alternatives is not None:
                    for name, value in alternatives.items():
                        properties.setdefault(name, value)
                    notes.append("allOf : formes au choix, propriétés de toutes les formes admises, aucune exigée")
                    continue
                part, part_nullable, part_notes = self.flatten(part)
                notes += part_notes
                for key, value in part.items():
                    if key == "properties":
                        properties.update(value)
                    elif key == "required":
                        required += value
                    else:
                        merged.setdefault(key, value)
            if properties:
                merged["properties"], merged["type"] = properties, "object"
            if required:
                merged["required"] = sorted(set(required))
            schema = merged
        for key in ("oneOf", "anyOf"):
            if key in schema:
                branches = [self.flatten(b) for b in schema[key]]
                real = [b for b, _, _ in branches if b.get("type") != "null"]
                nullable = nullable or any(b.get("type") == "null" for b, _, _ in branches)
                kinds = {b.get("type") for b in real}
                rest = {k: v for k, v in schema.items() if k != key}
                if self.merge_alternatives == "all" and rest.get("type") in (None, "object"):
                    if rest.get("type") == "object" or rest.get("properties"):
                        # Forme sans type qui ne fait qu'exiger ou décrire des propriétés de l'objet
                        # (`anyOf: [{ required: [email] }]`, lot C10 a, Intercom) : un objet
                        real = [{**b, "type": "object"} if "type" not in b and set(b) <= {"title", "description", "required", "properties", "additionalProperties"} else b for b in real]
                        kinds = {b.get("type") for b in real}
                    # Schéma qui n'est qu'un choix d'objets ([inputs] merge_alternatives = "all", lot
                    # C9 a, Zendesk : personne créée ou fusionnée) : propriétés de toutes les formes
                    # et du schéma lui-même, exigées quand toutes les exigent. Une forme sans
                    # propriétés décrites (« body exigé », objet libre) ne fait que contraindre
                    described = [b for b in real if b.get("properties")]
                    if kinds == {"object"} and (rest.get("properties") or described) and (len(real) > 1 or not described):
                        properties = {}
                        for branch in described:
                            for name, value in branch["properties"].items():
                                properties[name] = self.either(properties[name], value) if name in properties else value
                        # Propriété du schéma lui-même : sa description vaut pour toutes les formes
                        properties = {**(rest.get("properties") or {}), **{n: v for n, v in properties.items() if n not in (rest.get("properties") or {})}}
                        always = set.intersection(*(set(b.get("required") or []) for b in real))
                        schema = {**rest, "type": "object", "properties": properties,
                                  "required": sorted((set(rest.get("required") or []) | always) & set(properties))}
                        notes.append(f"{key} : formes au choix, propriétés de toutes les formes admises")
                        continue
                consts = [b["const"] for b in real if "const" in b]
                if real and len(consts) == len(real) and all(isinstance(c, (str, int)) and not isinstance(c, bool) for c in consts):
                    # Énumération écrite en `oneOf` de `const` (codes de refus AFNOR de Qonto)
                    schema = {**rest, "enum": consts}
                    if "type" not in schema:
                        schema["type"] = "string" if all(isinstance(c, str) for c in consts) else "integer"
                    continue
                if len(kinds) == 1 and None not in kinds and next(iter(kinds)) != "object":
                    schema = {**real[0], **rest}
                    if kinds == {"array"} and self.mixed_items and len({self.flatten(b.get("items") or {})[0].get("type") for b in real}) > 1:
                        # Listes dont les éléments n'ont pas le même type d'une forme à l'autre
                        # ([inputs] mixed_items, lot C12 a, Attio : fiches liées par adresse ou par
                        # identifiant) : chaque élément prend l'une des formes
                        schema["items"] = {"anyOf": [form for b in real for form in ((b.get("items") or {}).get("anyOf") or (b.get("items") or {}).get("oneOf") or [b.get("items") or {}])]}
                        notes.append(f"{key} : listes d'éléments de types différents, tous admis")
                    elif kinds == {"string"} and {b.get("format") for b in real} == {"date", "date-time"} and not any("enum" in b for b in real):
                        # Jour seul ou jour et heure (lot P2, Close) : les deux écritures admises
                        schema = {"type": "string", "pattern": DATE_OR_DATETIME_PATTERN, "example": "2026-01-15", **rest}
                        notes.append(f"{key} : jour, ou jour et heure, admis")
                    elif len(real) > 1:
                        notes.append(f"{key} : première forme retenue")
                elif len(real) == 1:
                    schema = {**real[0], **rest}
                elif self.typed_texts and (typed := typed_text(real)):
                    # Entier ou booléen, ou le même en texte ([inputs] typed_texts, lot P3,
                    # GoCardless : montants en centimes) : la seule forme typée, contrôlée
                    schema = {**{k: v for k, v in rest.items() if k != "type"}, **typed}
                    if isinstance(schema.get("example"), str):
                        try:
                            schema["example"] = json.loads(schema["example"])
                        except ValueError:
                            schema.pop("example")
                    notes.append(f"{key} : " + ("texte ou liste, texte seul admis" if typed["type"] == "string" else f"{typed['type']} ou texte, forme typée seule admise"))
                else:
                    # Formes mêlées : types admis (contrôlés par allowed_types), forme non contrôlée
                    schema = {k: v for k, v in rest.items() if k not in ("type", "properties")}
                    union = sorted(UNION_TYPES[k] for k in kinds) if None not in kinds and kinds <= set(UNION_TYPES) else None
                    schema["x-lyxal-union"] = union
                    if union and not set(union) <= {"object", "array"}:
                        notes.append(f"{key} : formes mêlées, types admis contrôlés (forme non contrôlée)")
                    else:
                        notes.append(f"{key} : forme la plus large (taille sérialisée bornée)")
        if schema.get("nullable"):
            nullable = True
        return schema, nullable, notes


class GraphPermissions:
    """Table des permissions de Microsoft Graph (`[permissions]`, format de Kibali : dépôt
    microsoftgraph/microsoft-graph-devx-content, `permissions/new/permissions.json`, licence MIT) :
    pour chaque permission, ses moyens (`DelegatedWork`, `DelegatedPersonal`, `Application`) et
    les chemins qu'elle ouvre par méthode, la moins privilégiée marquée `least=<moyens>`. Lue
    pour donner à chaque opération sa permission déléguée de moindre privilège (portée exigée) ;
    les autres permissions déléguées du même chemin sont offertes à l'autorisation."""

    def __init__(self, path: Path, aliases: list):
        document = json.loads(spec_bytes(path).decode("utf-8"))
        permissions = document.get("permissions")
        if not isinstance(permissions, dict) or not permissions:
            raise GenerateError(f"[permissions] {path.name} : objet permissions attendu (format de Kibali)")
        if not isinstance(aliases, list) or not all(isinstance(a, list) and len(a) == 2 and all(isinstance(p, str) and p.startswith("/") for p in a) for a in aliases):
            raise GenerateError("[permissions] aliases : liste de paires de préfixes de chemin attendue")
        self.aliases = [(self.normalize(a), self.normalize(b)) for a, b in aliases]
        # Niveau de privilège d'une permission déléguée (1 le plus étroit), pour départager
        self.levels: dict[str, int] = {}
        self.index: dict[tuple[str, str], list[tuple[str, tuple[str, ...], dict]]] = {}
        for name, permission in permissions.items():
            schemes = permission.get("schemes") or {}
            delegated = [schemes[s].get("privilegeLevel") for s in ("DelegatedWork", "DelegatedPersonal") if isinstance(schemes.get(s), dict)]
            self.levels[name] = min((int(level) for level in delegated if isinstance(level, int)), default=9)
            for path_set in permission.get("pathSets") or []:
                keys = tuple(path_set.get("schemeKeys") or ())
                for method in path_set.get("methods") or []:
                    for found, marks in (path_set.get("paths") or {}).items():
                        self.index.setdefault((method.upper(), self.normalize(found)), []).append((name, keys, self.marks(marks)))

    @staticmethod
    def normalize(path: str) -> str:
        """Chemin comparable : paramètres ramenés à `{id}`, minuscules, appel de fonction sans
        `()`, référence `/$ref` retirée (même permission que la navigation)."""
        path = re.sub(r"\{[^}]+\}", "{id}", path).lower().replace("()", "")
        return re.sub(r"/\$ref$", "", path)

    @staticmethod
    def marks(text: str) -> dict[str, list[str]]:
        """Marques d'un chemin (`least=DelegatedWork,Application;AlsoRequires=X`)."""
        out: dict[str, list[str]] = {}
        for part in str(text or "").split(";"):
            if "=" in part:
                key, value = part.split("=", 1)
                out[key.strip()] = [v.strip() for v in value.split(",") if v.strip()]
        return out

    def variants(self, path: str) -> list[str]:
        out = [path]
        for left, right in self.aliases:
            for known in list(out):
                for a, b in ((left, right), (right, left)):
                    if known == a or known.startswith(a + "/"):
                        candidate = b + known[len(a):]
                        if candidate not in out:
                            out.append(candidate)
        return out

    def delegated(self, method: str, path: str) -> list[tuple[str, tuple[str, ...], dict]]:
        for variant in self.variants(path):
            found = [e for e in self.index.get((method, variant), []) if any(k.startswith("Delegated") for k in e[1])]
            if found:
                return found
        return []

    def known(self, method: str, path: str) -> bool:
        return any((method, variant) in self.index for variant in self.variants(path))

    def lookup(self, method: str, path: str) -> tuple[str, list]:
        """Permissions déléguées d'une opération : `exact` (chemin de la table, ou son alias
        `/me` ↔ `/users/{id}`), `parent` (élément absent de la table : permissions de sa
        collection, même méthode, ou la création pour une modification ou une suppression),
        `application` (permissions d'application seulement), `absent`."""
        path = self.normalize(path)
        found = self.delegated(method, path)
        if found:
            return "exact", found
        if path.endswith("/{id}"):
            parent = path[: -len("/{id}")]
            found = self.delegated(method, parent) or (self.delegated("POST", parent) if method in ("PATCH", "PUT", "DELETE") else [])
            if found:
                return "parent", found
        return ("application" if self.known(method, path) else "absent"), []

    def least(self, entries: list) -> str | None:
        """Permission déléguée de moindre privilège : marquée `least` pour `DelegatedWork`, sinon
        pour `DelegatedPersonal`, sinon la plus étroite ; plusieurs : niveau de privilège le plus
        bas, puis l'ordre des noms."""
        for scheme in ("DelegatedWork", "DelegatedPersonal"):
            marked = sorted({e[0] for e in entries if scheme in e[2].get("least", []) and scheme in e[1]},
                            key=lambda n: (self.levels.get(n, 9), n))
            if marked:
                return marked[0]
        names = sorted({e[0] for e in entries}, key=lambda n: (self.levels.get(n, 9), n))
        return names[0] if names else None


# Marque du schéma texte d'une liste à virgules ([inputs] comma_lists), jamais écrite dans un paquet
COMMA_LIST = "x-lyxal-comma-list"


def identifier_rule(name: str, schema: dict, plain: frozenset[str] = frozenset()) -> dict | None:
    """Identifiant propre déduit du nom (à relire) ; aucun pour un nom de `plain` ([inputs] plain)."""
    if name in plain or schema.get(COMMA_LIST):
        # Liste à virgules ([inputs] comma_lists) : plusieurs valeurs, jamais un identifiant seul
        return None
    low = name.lower()
    if re.search(r"(^|_)iban($|_)", low):
        return {"rule": "iban"}
    if re.search(r"(^|_)(bic|swift)($|_)", low):
        return {"rule": "bic"}
    if re.search(r"(^|_)siret($|_)", low):
        # Clé de Luhn sur 14 chiffres, contrôle de la règle siret du Core, qui rend le numéro
        # décomposé en objet ({ siret, siren, nic }) : la valeur envoyée reste le texte
        return {"rule": "luhn", "options": {"min_length": 14, "max_length": 14}}
    if re.search(r"(^|_)siren($|_)", low):
        return {"rule": "siren"}
    if re.search(r"(^|_)(tva|vat_number_fr|tva_intracom)", low):
        return {"rule": "vat_number_fr", "options": {"validate_numeric_key": True}}
    # Identifiant d'un numéro chez le fournisseur (phone_number_id de Meta) : pas un numéro ;
    # motif déclaré par la spécification (numéro sans « + » de Meta, par exemple) : il prévaut
    if re.search(r"(^|_)(phone|telephone|mobile)($|_|_number)", low) and not low.endswith("number_id") \
            and "pattern" not in schema:
        return {"rule": "phone"}
    # Code de devise ou de pays : écarté quand l'exemple de la spécification le contredit (nom du
    # pays en toutes lettres, par exemple)
    example = schema.get("example")
    if re.search(r"(^|_)currency($|_code)", low) and schema.get("maxLength", 3) == 3 \
            and (not isinstance(example, str) or len(example) == 3):
        return {"rule": "currency_code"}
    if re.search(r"(^|_)country($|_code)", low) and schema.get("maxLength", 2) == 2 \
            and (not isinstance(example, str) or len(example) == 2):
        return {"rule": "country_code_iso2"}
    return None


class Context:
    """Constats d'une génération : points à relire et règles du Core manquantes."""

    def __init__(self, spec: Spec):
        self.spec = spec
        self.notes: dict[str, set[str]] = {}
        self.missing_core: set[str] = set()
        # Texte vide accepté dans un champ facultatif d'un corps d'écriture ([inputs]
        # empty_strings, Stripe : « "" » efface la valeur) ; in_body vrai pendant la lecture d'un
        # tel champ seulement
        self.empty_strings = False
        self.in_body = False
        # Vrai pendant la lecture d'un champ de corps, à tout niveau ([inputs.body_patterns])
        self.body_field = False
        # Valeur sans type déclaré ([inputs] untyped_values, Lucca : valeur d'un attribut, texte,
        # nombre ou objet selon sa définition) : tout type JSON admis, au lieu d'un objet ou d'une
        # liste bornés par leur taille sérialisée
        self.untyped_values = False
        # Objets à clés libres ([inputs] free_objects, lot C4, Axonaut : champs personnalisés dont
        # la description ne déclare qu'un nom d'exemple) : bornés par leur taille sérialisée
        self.free_objects: set[str] = set()
        self.free_objects_used: set[str] = set()
        # Profondeur des objets décrits champ par champ dans les entrées ([inputs] max_depth,
        # au plus MAX_DEPTH : bornée pour tenir la taille d'un paquet, Google)
        self.max_depth = MAX_DEPTH
        # Taille sérialisée admise d'un objet borné par elle ([inputs.object_sizes], lot F6 : pièces
        # jointes d'un message en Base64, au-delà de MAX_SERIALIZED)
        self.object_sizes: dict[str, int] = {}
        self.object_sizes_used: set[str] = set()

    def serialized(self, name: str) -> dict:
        """Règle de taille sérialisée d'un objet repris sans description champ par champ."""
        if name in self.object_sizes:
            self.object_sizes_used.add(name)
        return {"rule": "max_serialized_length", "options": {"max_length": self.object_sizes.get(name, MAX_SERIALIZED)}}

    def note(self, key: str, text: str) -> None:
        self.notes.setdefault(key, set()).add(text)


# Formats traduits par une règle du Core, sans longueur à fixer ([inputs.text_lengths])
FORMATS_WITH_RULE = ("email", "uri", "url", "date", "date-time", "uuid", "ipv4", "ipv6", "byte")


def string_pipeline(ctx: Context, schema: dict, name: str, where: str) -> list[dict]:
    if ctx.spec and name in ctx.spec.base64_names:
        # Contenu d'un fichier en Base64 ([inputs] base64_content) : borné par la taille du corps
        # que le transport admet, jamais par la longueur par défaut d'un texte
        ctx.spec.base64_used.add(name)
        ctx.note("inputs", f"{where} : contenu de fichier en Base64, {BASE64_CONTENT_MAX} caractères au plus (réglages [inputs] base64_content)")
        return [{"rule": "max_length", "options": {"max_length": BASE64_CONTENT_MAX}},
                {"rule": "base64", "options": {"url_safe": False, "require_padding": True}}]
    fmt = schema.get("format")
    low, high = schema.get("minLength"), schema.get("maxLength")
    steps: list[dict] = []
    example = schema.get("example")
    shape = FORMAT_SHAPES.get(fmt)
    if shape and isinstance(example, str) and not re.match(shape, example):
        # Format contredit par l'exemple de la spécification (IBAN déclaré en uuid, période
        # « 01-2023 » déclarée en date par Qonto) : écarté, la règle est déduite du nom ou de la
        # longueur
        ctx.note("inputs", f"{where} : format {fmt} contredit par l'exemple, écarté")
        fmt = None
    if fmt in ("date", "date-time") and ctx.spec and name in ctx.spec.plain_names:
        # Filtre écrit « opérateur.valeur » sur une colonne de date ([inputs] plain, lot C3 :
        # tables PostgREST de la BDNB, « gte.2020-01-01 ») : texte libre, format écarté
        ctx.note("inputs", f"{where} : format {fmt} écarté (réglages [inputs] plain)")
        fmt = None
    if high is None and ctx.body_field and ctx.spec and name in ctx.spec.text_lengths and fmt not in FORMATS_WITH_RULE:
        # Texte long que la description ne borne pas ([inputs.text_lengths])
        high = ctx.spec.text_lengths[name]
        ctx.spec.text_lengths_used.add(name)
        ctx.note("inputs", f"{where} : longueur admise {high} (réglages [inputs.text_lengths])")
    if fmt is None and not low and ctx.empty_strings and ctx.in_body and not where.endswith("[]"):
        # Champ facultatif d'un corps d'écriture sans longueur minimale ([inputs]
        # empty_strings) : « "" » efface la valeur chez le fournisseur ; seule la longueur
        # maximale est contrôlée (aucune règle déduite du nom, qui refuserait le texte vide)
        steps = [{"rule": "max_length", "options": {"max_length": max(1, min(int(high or MAX_STRING), 1_000_000))}}]
        ctx.note("inputs", "texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings)")
    elif fmt == "email":
        steps = [{"rule": "email", "options": {"max_length": min(int(high or 254), 254)}}]
    elif fmt in ("uri", "url"):
        steps = [{"rule": "url", "options": {"max_length": min(int(high or 2048), 8192)}}]
    elif fmt == "date":
        steps = [{"rule": "date_string"}]
    elif fmt == "date-time":
        steps = [{"rule": "iso8601", "options": {"allow_fractional_seconds": True}}]
    elif fmt == "uuid":
        steps = [{"rule": "regex", "options": {"pattern": UUID_PATTERN}}]
        ctx.missing_core.add("uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex")
    elif fmt in ("ipv4", "ipv6"):
        steps = [{"rule": "ip", "options": {"version": fmt}}]
    elif fmt == "byte" and schema.get("x-lyxal-base64-any"):
        steps = [{"rule": "max_length", "options": {"max_length": BASE64_CONTENT_MAX}},
                 {"rule": "regex", "options": {"pattern": "^[A-Za-z0-9+/_-]*={0,2}$"}}]
    elif fmt == "byte":
        steps = [{"rule": "base64", "options": {"url_safe": False, "require_padding": True}}]
    else:
        found = identifier_rule(name, schema, ctx.spec.plain_names if ctx.spec else frozenset())
        if found:
            steps = [found]
            ctx.note("inputs", f"{where} : règle {found['rule']} déduite du nom")
        else:
            if fmt == "binary":
                ctx.note("inputs", f"{where} : format binary lu comme un texte")
            options = {"min_length": max(1, int(low or 1)), "max_length": max(1, min(int(high or MAX_STRING), 1_000_000))}
            steps = [{"rule": "required_string", "options": options}]
    pattern = schema.get("pattern")
    if isinstance(pattern, str) and ctx.body_field and ctx.spec and name in ctx.spec.body_patterns:
        # Motif des réglages ([inputs.body_patterns]) à la place de celui d'un champ de corps
        # (lot C5 : numéro de voie de l'Urssaf, écrit avec une anticipation que SurrealDB refuse)
        pattern = ctx.spec.body_patterns[name]
        ctx.spec.body_patterns_used.add(name)
        ctx.note("inputs", f"{where} : motif remplacé par les réglages ([inputs.body_patterns])")
    if isinstance(pattern, str) and not any(s["rule"] == "regex" for s in steps):
        trimmed = trimmed_pattern(pattern)
        if trimmed:
            ctx.note("inputs", f"{where} : motif sans espace en tête ni en fin réécrit sans anticipation (refusée par SurrealDB)")
            pattern = trimmed
        steps.append({"rule": "regex", "options": {"pattern": pattern}})
        if re.search(r"\(\?[=!<]|\\[1-9]|\\k<", pattern):
            ctx.note("inputs", f"{where} : motif à relire (anticipation ou référence arrière, refusées par SurrealDB)")
    return steps


def bounds(schema: dict, integer: bool) -> dict:
    options = {}
    low, high = schema.get("minimum"), schema.get("maximum")
    if isinstance(schema.get("exclusiveMinimum"), (int, float)) and not isinstance(schema.get("exclusiveMinimum"), bool):
        low = schema["exclusiveMinimum"] + (1 if integer else 0)
    elif schema.get("exclusiveMinimum") is True and low is not None and integer:
        low += 1
    if isinstance(schema.get("exclusiveMaximum"), (int, float)) and not isinstance(schema.get("exclusiveMaximum"), bool):
        high = schema["exclusiveMaximum"] - (1 if integer else 0)
    elif schema.get("exclusiveMaximum") is True and high is not None and integer:
        high -= 1
    if integer:
        # Borne hors de l'intervalle signé de 64 bits (lot C8 a, Todoist : maximum 2^64 - 1) : un
        # entier de SurrealDB ne la porte pas et ne peut pas la dépasser
        low = low if low is not None and -2**63 <= int(low) < 2**63 else None
        high = high if high is not None and -2**63 <= int(high) < 2**63 else None
    if low is not None:
        options["min_value"] = int(low) if integer else low
    if high is not None:
        options["max_value"] = int(high) if integer else high
    return options


def numeric_text_properties(spec: Spec, names: set[str]) -> set[str]:
    """Propriétés de `names` ([inputs] numeric_texts) dont la liste de valeurs est faite d'entiers
    écrits en texte (`enum: ["1"]`, que le service attend et rend en nombres : Calendly, lot C8 a) :
    relues dans la description comme des entiers. Rend les noms trouvés."""
    found: set[str] = set()
    todo: list = [spec.document]
    while todo:
        node = todo.pop()
        if isinstance(node, list):
            todo.extend(node)
            continue
        if not isinstance(node, dict):
            continue
        properties = node.get("properties")
        for name in names & set(properties if isinstance(properties, dict) else ()):
            if not isinstance(properties[name], dict):
                continue
            schema = spec.flatten(properties[name])[0]
            values = schema.get("enum")
            if schema.get("type") == "string" and isinstance(values, list) and values and all(
                    isinstance(v, str) and re.fullmatch(r"0|-?[1-9][0-9]{0,17}", v) for v in values):
                properties[name] = {**schema, "type": "integer", "enum": [int(v) for v in values]}
                found.add(name)
        todo.extend(node.values())
    return found


def pipeline(ctx: Context, schema: dict, name: str, where: str, depth: int = 0) -> tuple[list[dict], bool]:
    """Pipeline de règles de `lyxal_core` d'un schéma (et s'il admet `null`)."""
    schema, nullable, notes = ctx.spec.flatten(schema)
    for note in notes:
        ctx.note("inputs", f"{where} : {note}")
    kind = schema.get("type")
    if kind is None and "properties" in schema:
        kind = "object"
    if kind == "date":
        # « type: date » (type inconnu d'OpenAPI, dates de projection de l'API Métadonnées de
        # l'Insee, lot C3) : lu comme un texte au format date, jamais comme une valeur sans type
        kind, schema = "string", {**schema, "type": "string", "format": "date"}
        ctx.note("inputs", f"{where} : type date de la spécification lu comme un texte au format date")
    enum = [v for v in schema.get("enum") or [] if v is not None]
    if schema.get("enum") is not None and None in schema["enum"]:
        nullable = True
    if enum and ctx.spec and name in ctx.spec.open_value_names:
        ctx.note("inputs", f"{where} : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé")
        schema = {k: v for k, v in schema.items() if k != "enum"}
        enum = []
    if enum and kind == "string" and all(isinstance(v, str) and len(v) > 2 and v[0] == v[-1] == '"' and '"' not in v[1:-1] for v in enum):
        # Valeurs d'un texte écrites avec leurs guillemets (lot C7 quater, Infomaniak :
        # « enum: ['"dbaas"', '"kaas"'] ») : les guillemets sont ceux de la notation, pas de la
        # valeur ; le service attend le texte nu
        ctx.note("inputs", f"{where} : valeurs admises écrites entre guillemets, guillemets retirés")
        enum = [v[1:-1] for v in enum]
        schema = {**schema, "enum": enum}
    if enum and kind in ("integer", "number") and all(isinstance(v, str) and not NUMERIC_TEXT.match(v) for v in enum):
        # Libellés donnés pour valeurs d'un nombre (lot C4, Axonaut : « 1: Debit ») : la liste ne
        # décrit pas les valeurs admises, le type déclaré seul est contrôlé
        ctx.note("inputs", f"{where} : liste de libellés déclarée pour un {'entier' if kind == 'integer' else 'nombre'}, non reprise (type seul contrôlé)")
        enum = []
    if enum and kind == "array" and not any(isinstance(v, list) for v in enum):
        # Valeurs admises déclarées sur le tableau au lieu de ses éléments (lot C5, filtres de
        # Factorial : « type: array, enum: [a, b], items: { type: string } ») : aucune n'est un
        # tableau, la liste est celle des éléments
        items = schema.get("items") if isinstance(schema.get("items"), dict) else {}
        if "$ref" not in items and not items.get("enum"):
            schema = {**schema, "items": {**items, "enum": schema["enum"]}}
        schema = {k: v for k, v in schema.items() if k != "enum"}
        ctx.note("inputs", f"{where} : valeurs admises déclarées sur le tableau, lues comme celles de ses éléments")
        enum = []
    if enum and all(isinstance(v, str) for v in enum) and all(v.strip() for v in enum):
        return [{"rule": "enum", "options": {"allowed": enum, "case_sensitive": True}}], nullable
    if enum:
        # Nombres, booléens, ou liste de textes dont un texte vide (Stripe : « "" » efface la
        # valeur) : la règle enum du Core refuse une liste à texte vide, enum_any compare la
        # valeur telle quelle et l'admet
        return [{"rule": "enum_any", "options": {"allowed_values": enum}}], nullable
    if kind == "string":
        return string_pipeline(ctx, schema, name, where), nullable
    if kind == "integer":
        options = bounds(schema, True)
        return ([{"rule": "integer", "options": options}] if options else [{"rule": "integer"}]), nullable
    if kind == "number":
        options = bounds(schema, False)
        return ([{"rule": "number", "options": options}] if options else [{"rule": "number"}]), nullable
    if kind == "boolean":
        return [{"rule": "boolean"}], nullable
    if kind == "array":
        items, _, _ = ctx.spec.flatten(schema.get("items", {}))
        if items.get("type") == "object" and not items.get("properties") and isinstance(schema.get("example"), list) \
                and schema["example"] and all(isinstance(v, str) and v for v in schema["example"]):
            # Éléments décrits comme des objets sans champ, donnés en textes par l'exemple
            # (identifiants de logements des promotions, Guesty, lot P9) : lus comme des textes
            items = {"type": "string"}
            schema = {**schema, "items": items}
            ctx.note("inputs", f"{where} : éléments décrits en objets sans champ, textes selon l'exemple")
        length = {"max_length": int(schema.get("maxItems", MAX_ARRAY))}
        if schema.get("minItems"):
            length["min_length"] = int(schema["minItems"])
        if ctx.spec and where in ctx.spec.list_lengths:
            length = {"max_length": ctx.spec.list_lengths[where], "min_length": 1}
            ctx.spec.list_lengths_used.add(where)
            ctx.note("inputs", f"{where} : {length['max_length']} élément(s) au plus par appel (réglages [inputs.list_lengths])")
        item_kind = items.get("type") or ("object" if "properties" in items else None)
        item_steps, _ = pipeline(ctx, items, name, f"{where}[]", depth + 1)
        if item_kind == "string":
            steps = [{"rule": "array_of_strings", "options": {"allow_empty": True}}, {"rule": "array_length", "options": length}]
            if item_steps != [{"rule": "required_string", "options": {"min_length": 1, "max_length": MAX_STRING}}]:
                steps.append({"rule": "each", "options": {"pipeline": item_steps}})
            return steps, nullable
        if item_kind == "integer":
            steps = [{"rule": "array_integers"}, {"rule": "array_length", "options": length}]
            if item_steps != [{"rule": "integer"}]:
                steps.append({"rule": "each", "options": {"pipeline": item_steps}})
            return steps, nullable
        if item_kind == "object":
            return [{"rule": "array_objects", "options": {"allow_empty_objects": True}},
                    {"rule": "array_length", "options": length},
                    {"rule": "each", "options": {"pipeline": item_steps}}], nullable
        return [{"rule": "array"}, {"rule": "array_length", "options": length},
                {"rule": "each", "options": {"pipeline": item_steps}}], nullable
    if kind == "object":
        properties = schema.get("properties") or {}
        if name in ctx.free_objects:
            ctx.free_objects_used.add(name)
            ctx.note("inputs", f"{where} : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)")
            return [{"rule": "is_object"}, ctx.serialized(name)], nullable
        if set(properties) == {"@odata.type"}:
            # Type de base abstrait (lot F6 : clients d'un rendez-vous, plages d'adresses d'un
            # emplacement nommé) : seuls ses types dérivés portent des champs, tous seraient refusés
            ctx.note("inputs", f"{where} : type de base sans champ, types dérivés admis, taille sérialisée bornée")
            return [{"rule": "is_object"}, ctx.serialized(name)], nullable
        if properties and depth < ctx.max_depth:
            fields = {}
            required = ctx.spec.required(schema)
            for key, sub in properties.items():
                if ctx.spec.skipped(sub):
                    continue
                steps, sub_nullable = pipeline(ctx, sub, key, f"{where}.{key}", depth + 1)
                field = {"pipeline": steps}
                if key in required:
                    field["required"] = True
                if sub_nullable:
                    field["nullable"] = True
                fields[key] = field
            if not fields:
                # Propriétés toutes en lecture seule : un schéma d'objet sans champ est refusé par
                # lyxal_core ; objet borné par sa taille sérialisée
                ctx.note("inputs", f"{where} : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée")
                return [{"rule": "is_object"}, ctx.serialized(name)], nullable
            extra = schema.get("additionalProperties")
            unknown = "keep" if extra not in (None, False) else "reject"
            return [{"rule": "is_object"}, {"rule": "object", "options": {"schema": {"fields": fields, "unknown_keys": unknown}}}], nullable
        if properties:
            ctx.note("inputs", f"{where} : objet de plus de {ctx.max_depth} niveaux, taille sérialisée bornée")
        return [{"rule": "is_object"}, ctx.serialized(name)], nullable
    union = schema.get("x-lyxal-union")
    if union and not set(union) <= {"object", "array"}:
        # Union de formes mêlées dont un scalaire : types admis seulement (taille bornée par le transport)
        allowed = sorted({name for kind in union for name in SURREAL_TYPES[kind]})
        return [{"rule": "allowed_types", "options": {"allowed_types": allowed}}], nullable
    if ctx.untyped_values:
        # Valeur sans type ([inputs] untyped_values) : tout type JSON admis (taille bornée par le
        # transport)
        ctx.note("inputs", f"{where} : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values)")
        allowed = sorted({name for names in SURREAL_TYPES.values() for name in names})
        return [{"rule": "allowed_types", "options": {"allowed_types": allowed}}], nullable
    declared = schema.get("x-lyxal-types")
    if declared and not set(declared) <= {"object", "array"}:
        # Plusieurs types déclarés dont un scalaire : types admis seulement (taille bornée par le
        # transport) ; une taille sérialisée bornée refuserait le scalaire
        ctx.note("inputs", f"{where} : plusieurs types déclarés, types admis contrôlés (forme non contrôlée)")
        allowed = sorted({name for kind in declared for name in SURREAL_TYPES[kind]})
        return [{"rule": "allowed_types", "options": {"allowed_types": allowed}}], nullable
    return [ctx.serialized(name)], nullable


TRIMMED_PATTERN = re.compile(r"\^\(\?!\\s\)(\[(?:\\.|[^\]\\])+\])\+\(\?<!\\s\)\$")


def trimmed_pattern(pattern: str) -> str | None:
    """Motif `^(?!\\s)[…]+(?<!\\s)$` (un caractère de la classe, sans espace en tête ni en fin,
    Yousign) réécrit sans anticipation, refusée par les expressions de SurrealDB :
    `^[…sans espace](?:[…]*[…sans espace])?$` (`^[…]+$` pour une classe sans espace). Rend None
    pour toute autre forme, ou une classe dont les espaces ne sont pas seulement des caractères
    espace littéraux hors d'un intervalle."""
    found = TRIMMED_PATTERN.fullmatch(pattern)
    if not found:
        return None
    klass = found.group(1)
    if klass.startswith("[^"):
        strict = klass[:-1] + "\\s]"
    else:
        inner = klass[1:-1]
        if re.search(r"\\[sStnrfv]|[\t\n\r\f\v]| -[^\]]|- ", inner + "]"):
            return None
        if " " not in inner:
            return f"^{klass}+$"
        inner = inner.replace(" ", "")
        if not inner or inner.startswith("^"):
            return None
        strict = f"[{inner}]"
    return f"^{strict}(?:{klass}*{strict})?$"


def opaque_pipeline(ctx: Context, schema: dict, name: str) -> list[dict]:
    """Pipeline d'une propriété reprise sans description champ par champ (navigation gardée par
    `[inputs.keep_marked]`) : liste d'objets ou objet, chacun borné par sa taille sérialisée."""
    if schema.get("type") == "array":
        return [{"rule": "array_objects", "options": {"allow_empty_objects": True}},
                {"rule": "array_length", "options": {"max_length": int(schema.get("maxItems", MAX_ARRAY))}},
                {"rule": "each", "options": {"pipeline": [ctx.serialized(name)]}}]
    return [{"rule": "is_object"}, ctx.serialized(name)]


# ---------------------------------------------------------------------------
# Valeurs d'exemple
# ---------------------------------------------------------------------------

def without_tokens(value):
    """Valeur d'exemple sans chaîne à l'allure d'un vrai jeton (préfixes de TOKEN_PREFIXES)."""
    if isinstance(value, str):
        return TOKEN_STAND_IN if any(p in value for p in TOKEN_PREFIXES) or value.startswith(TOKEN_STARTS) else value
    if isinstance(value, list):
        return [without_tokens(v) for v in value]
    if isinstance(value, dict):
        return {k: without_tokens(v) for k, v in value.items()}
    return value


INT64_MIN, INT64_MAX = -(2 ** 63), 2 ** 63 - 1


def example_fits(schema: dict, value) -> bool:
    """Exemple d'un paramètre conforme au type et à l'énumération de son schéma (aplati)."""
    if value is None:
        return True
    kind = schema.get("type")
    if isinstance(kind, list):
        kind = next((k for k in kind if k != "null"), None)
    expected = {"string": str, "array": list, "object": dict, "boolean": bool}.get(kind)
    if expected is not None and not isinstance(value, expected):
        return False
    if kind in ("integer", "number") and (isinstance(value, bool) or not isinstance(value, (int, float))):
        return False
    if isinstance(schema.get("enum"), list) and not isinstance(value, (list, dict)) and value not in schema["enum"]:
        return False
    items = schema.get("items")
    if kind == "array" and isinstance(items, dict) and isinstance(items.get("enum"), list):
        return all(v in items["enum"] for v in value)
    return True


def schema_example(schema: dict):
    kind = schema.get("type")
    if "example" in schema and schema["example"] is None and isinstance(kind, str) and kind != "null" and not schema.get("nullable"):
        # « example: null » d'un schéma qui n'admet pas null (Chargebee) : aucun exemple
        return False, None
    if "example" in schema:
        return True, schema["example"]
    examples = schema.get("examples")
    if isinstance(examples, list) and examples:
        return True, examples[0]
    return False, None


def synthesize(spec: Spec, schema: dict, name: str = "", depth: int = 0, full: bool = False):
    """Valeur conforme au schéma : exemple de la spécification, sinon valeur minimale. `full` :
    toutes les propriétés (réponses), sinon les obligatoires et celles qui ont un exemple."""
    schema, _, _ = spec.flatten(schema)
    found, value = schema_example(schema)
    # Un entier d'exemple hors de l'intervalle signé de 64 bits (identifiant uint64) est écarté :
    # SurrealDB le lirait comme un flottant arrondi et le cas ne se rejouerait pas à l'identique
    if found and not (isinstance(value, int) and not isinstance(value, bool) and not INT64_MIN <= value <= INT64_MAX):
        return value
    enum = [v for v in schema.get("enum") or [] if v is not None]
    if enum and name not in spec.open_value_names:
        return enum[0]
    kind = schema.get("type") or ("object" if "properties" in schema else None)
    if kind == "string":
        fmt = "byte" if name in spec.base64_names else schema.get("format")
        rule = identifier_rule(name, schema, spec.plain_names)
        by_rule = {"iban": "FR7630006000011234567890189", "bic": "BNPAFRPP", "siret": "73282932000074",
                   "siren": "732829320", "vat_number_fr": "FR44732829320", "phone": "+33612345678",
                   "currency_code": "EUR", "country_code_iso2": "FR"}
        by_format = {"email": "client@exemple.test", "uri": "https://exemple.test/a", "url": "https://exemple.test/a",
                     "date": "2026-01-15", "date-time": "2026-01-15T10:00:00Z",
                     "uuid": "0190a2b4-7c1e-7d3a-9f00-1234567890ab", "ipv4": "192.0.2.1", "ipv6": "2001:db8::1",
                     "byte": "ZXhlbXBsZQ=="}
        if fmt in by_format:
            return by_format[fmt]
        if rule and rule["rule"] == "luhn":
            return by_rule["siret"]
        if rule and rule["rule"] in by_rule:
            return by_rule[rule["rule"]]
        low, high = int(schema.get("minLength") or 1), int(schema.get("maxLength") or MAX_STRING)
        text = "exemple"
        if len(text) > high:
            text = "x" * max(low, 1)
        if len(text) < low:
            text = text + "x" * (low - len(text))
        pattern = schema.get("pattern")
        if isinstance(pattern, str):
            # Valeur conforme au motif quand le texte d'exemple ne l'est pas (chemin, préfixe, adresse)
            candidates = [text, "/" + text, "id:" + text, "1", "a", "client@exemple.test"]
            # Identifiant « préfixe et chiffres hexadécimaux » (`^SM[0-9a-fA-F]{32}$` de Twilio)
            hexadecimal = re.fullmatch(r"\^\(?([A-Za-z_-]*)(?:\|[A-Za-z_|-]*)?\)?\[0-9a-f(?:A-F)?\]\{(\d{1,3})\}\$", pattern)
            if hexadecimal:
                candidates.append(hexadecimal.group(1) + "a" * int(hexadecimal.group(2)))
            for candidate in candidates:
                try:
                    if re.search(pattern, candidate) and low <= len(candidate) <= high:
                        return candidate
                except re.error:
                    break
        return text
    if kind == "integer":
        options = bounds(schema, True)
        value = max(options.get("min_value", 1), 1) if options.get("max_value", 1) >= 1 else options.get("max_value")
        return value
    if kind == "number":
        options = bounds(schema, False)
        return options.get("min_value", 2) if options.get("min_value", 2) is not None else 2
    if kind == "boolean":
        return False
    # Au-delà de MAX_DEPTH, seuls les membres obligatoires et les listes non vides obligatoires
    # sont écrits (étiquette .tag d'une union Stone imbriquée), jusqu'à MAX_DEPTH + 4
    if kind == "array":
        if depth >= MAX_DEPTH + 4 or (depth >= MAX_DEPTH and not schema.get("minItems")):
            return []
        count = max(1, int(schema.get("minItems") or 1))
        return [synthesize(spec, schema.get("items", {}), name, depth + 1, full) for _ in range(count)]
    if kind == "object":
        if depth >= MAX_DEPTH + 4:
            return {}
        deep = depth >= MAX_DEPTH
        out = {}
        required = spec.required(schema)
        for key, sub in (schema.get("properties") or {}).items():
            resolved = spec.resolve(sub)
            if not full and spec.skipped(sub):
                continue
            if key in required or (not deep and (full or schema_example(resolved)[0])):
                out[key] = synthesize(spec, sub, key, depth + 1, full)
        return out
    union = schema.get("x-lyxal-union") or schema.get("x-lyxal-types")
    if union:
        # Première forme admise d'une union de formes mêlées, objet de préférence
        first = next((k for k in ("object", "array", "string", "int", "number", "bool") if k in union), "object")
        return {"object": {}, "array": [], "string": "exemple", "int": 1, "number": 2, "bool": False}[first]
    if kind is None:
        # Forme libre (taille sérialisée bornée) : objet
        return {}
    return "exemple"


# ---------------------------------------------------------------------------
# Opérations
# ---------------------------------------------------------------------------

def media_body(content: dict) -> tuple[str | None, dict]:
    for media in ("application/json", "application/x-www-form-urlencoded"):
        for key, value in (content or {}).items():
            if key.split(";")[0].strip().lower() == media or (media == "application/json" and key.endswith("+json")):
                return media, value
    if list(content or {}) == ["*/*"]:
        # Corps décrit sans type de contenu (Typeform) : JSON, seule forme de ses exemples
        return "application/json", content["*/*"]
    if content:
        return next(iter(content)), next(iter(content.values()))
    return None, {}


def is_json_api(content: dict) -> bool:
    """Vrai si un contenu est décrit en JSON:API (`application/vnd.api+json`)."""
    return any(key.split(";")[0].strip().lower() == JSON_API for key in content or {})


def json_api_envelope(shape: dict, flat: dict, template: bool = False) -> dict:
    """Document JSON:API d'une ressource à partir de ses membres à plat : `data.type` fixe,
    attributs et relations à leur place. Sert au gabarit du corps (liaisons) et au corps attendu
    des cas (valeurs). Un membre facultatif dont aucune valeur n'est donnée n'est pas envoyé vide :
    `{ "$optional": … }` dans le gabarit, omis du corps attendu."""
    data: dict = {"type": shape["type"]} if shape["type"] else {}
    if shape["id"]:
        data["id"] = shape["id"]
    for container in shape["containers"]:
        data[container] = {}
    for key, value in flat.items():
        container = shape["members"][key]
        (data[container] if container else data)[key] = value
    for container in shape["optional"]:
        if not data[container]:
            del data[container]
        elif template:
            data[container] = {"$optional": data[container]}
    return {"data": data}


# Formes du corps d'une réponse 2xx (`output.format`, lot F5) ; `json` : aucune déclaration
RESPONSE_FORMATS = ("json", "text", "binary", "any", "multipart")


def described_format(spec: "Spec", operation: dict) -> str:
    """Forme du corps d'une réponse de succès d'après la description : `json` ; `text` (CSV, XML,
    texte) ou `binary` (PDF, image, classeur, archive) si aucun contenu JSON n'est décrit ; `any` si
    la description annonce un succès sans dire ce qu'il porte (jamais une page HTML). Une opération
    lue dans un document Discovery, un schéma GraphQL ou une description Stone ne rend que du JSON
    ou rien."""
    if any(key in operation for key in ("x-lyxal-discovery-id", "x-lyxal-graphql", "x-lyxal-rpc")):
        return "json"
    responses = operation.get("responses") or {}
    codes = [c for c in responses if re.fullmatch(r"2(\d\d|XX|xx)", str(c))]
    if codes and {str(c) for c in codes} <= {"204", "205"}:
        return "json"
    kinds = set()
    for code in codes:
        kinds |= {k.split(";")[0].strip().lower() for k in (spec.resolve(responses[code]).get("content") or {})}
    if not kinds:
        return "any"
    if any(k.endswith("json") or k == "*/*" for k in kinds):
        return "json"
    return "text" if all(k.startswith("text/") or k.endswith("xml") for k in kinds) else "binary"


def success_response(spec: Spec, operation: dict) -> tuple[dict, dict]:
    responses = operation.get("responses") or {}
    for code in ("200", "201", "202", "203", "2XX", "2xx"):
        if code in responses:
            response = spec.resolve(responses[code])
            _, media = media_body(response.get("content", {}))
            return response, media
    return {}, {}


def error_schema(spec: Spec, operation: dict) -> dict:
    responses = operation.get("responses") or {}
    for code in sorted(responses):
        if code.startswith(("4", "5")) or code == "default":
            response = spec.resolve(responses[code])
            _, media = media_body(response.get("content", {}))
            if media.get("schema"):
                return spec.flatten(media["schema"])[0]
    return {}


def path_segments(path: str, base_path: str) -> list[tuple[str, str]]:
    relative = path
    if base_path and (relative == base_path or relative.startswith(base_path + "/")):
        relative = relative[len(base_path):]
    segments = []
    for part in relative.strip("/").split("/"):
        if not part:
            continue
        match = re.fullmatch(r"\{([^}]+)\}", part)
        joined = re.fullmatch(r"\{([^}]+)\}([:.][A-Za-z0-9_.~-]+)", part)
        if joined:
            # Identifiant suivi d'une action ({name}:batchUpdate de Google) ou d'une extension
            # ({annee}.json des jours fériés, lot C2) : paramètre puis suffixe collé, segment
            # composé { join: [...] } dans la déclaration
            segments += [("param", joined.group(1)), ("suffix", joined.group(2))]
            continue
        called = re.fullmatch(r"([A-Za-z][A-Za-z0-9_.]*\([A-Za-z]+='?)\{([^}]+)\}('?\))", part)
        if called and called.group(1).endswith("'") == called.group(3).startswith("'"):
            # Appel de fonction OData à un argument (range(address='{address}') d'Excel, lot F6) :
            # texte collé avant et après le paramètre, segment composé
            segments += [("prefix", called.group(1)), ("param", called.group(2)), ("suffix", called.group(3))]
            continue
        inside = re.fullmatch(r"([^{}]*)\{([^{}]+)\}([^{}]*)", part)
        if inside and not match:
            # Paramètre au milieu d'un segment ({contentType}-ids de 360Learning) : texte collé
            # avant ou après, segment composé. Plusieurs paramètres dans un même segment : laissés
            # en texte, la déclaration s'arrête
            before, name, after = inside.groups()
            segments += ([("prefix", before)] if before else []) + [("param", name), ("suffix", after)]
            continue
        segments.append(("param", match.group(1)) if match else ("lit", part))
    return segments


def path_names(path: str, parameters: list[dict]) -> tuple[list[dict], list[str]]:
    """Paramètres de chemin ramenés aux étiquettes du chemin : un paramètre absent du chemin mais
    écrit autrement (« Workorder ID » pour `{workorder_id}`, Yuman) prend le nom de l'étiquette
    que rien d'autre ne décrit ; sinon il est retiré, l'appelant le donnerait pour rien (`id` à côté
    de `/proposals/{code}`, Wedof). Rend aussi les noms retirés."""
    labels = re.findall(r"\{([^{}]+)\}", path)
    described = {p.get("name") for p in parameters if p.get("in") == "path" and (p.get("schema") or p.get("content"))}
    kept, dropped = [], []
    for parameter in parameters:
        name = parameter.get("name")
        if parameter.get("in") != "path" or name in labels:
            kept.append(parameter)
            continue
        label = next((n for n in labels if n not in described and snake(n) == snake(str(name))), None)
        if label is None:
            dropped.append(str(name))
            continue
        described.add(label)
        kept = [p for p in kept if not (p.get("in") == "path" and p.get("name") == label)] + [{**parameter, "name": label}]
    renamed = {p.get("name") for p in kept if p.get("in") == "path" and (p.get("schema") or p.get("content"))}
    # Étiquette ajoutée sans description à côté de celle qui la décrit : une seule reste
    kept = [p for p in kept if p.get("in") != "path" or p.get("schema") or p.get("content") or p.get("name") not in renamed]
    return kept, dropped


class Operation:
    """Opération lue dans la spécification (modèle commun à la déclaration et aux cas)."""

    def __init__(self, key: str, method: str, path: str, item: dict, spec: Spec, base_path: str, fixed: dict | None = None):
        operation = item[method]
        self.key, self.method, self.path = key, method, path
        self.raw = operation
        # Paramètres de chemin fixés par les réglages ([paths.fixed] : version de l'API dans le
        # chemin, `/{Version}/…` de Meta) : remplacés avant la lecture des segments
        fixed = fixed or {}
        for name, value in fixed.items():
            path = path.replace("{" + name + "}", value)
        self.segments = path_segments(path, base_path)
        self.tags = operation.get("tags") or []
        self.summary = (operation.get("summary") or operation.get("operationId") or f"{method.upper()} {path}").strip()
        self.operation_id = operation.get("operationId")
        self.deprecated = bool(operation.get("deprecated"))
        shared = {(p.get("in"), p.get("name")): p for p in (spec.resolve(x) for x in item.get("parameters", []))}
        for parameter in (spec.resolve(x) for x in operation.get("parameters", [])):
            shared[(parameter.get("in"), parameter.get("name"))] = parameter
        self.parameters, self.dropped_path = path_names(path, [p for k, p in shared.items() if not (k[0] == "path" and k[1] in fixed)])
        body = spec.resolve(operation.get("requestBody", {}))
        content = body.get("content", {})
        self.body_media, media = media_body(content)
        if self.body_media == "application/json" and spec.multipart_as_form \
                and spec.flatten(media.get("schema", {}))[0].get("type") == "array":
            # Liste JSON (envoi groupé) à côté d'un formulaire d'un seul élément (listes de
            # suppression de Mailgun) : un seul élément par appel
            forms = [(k, v) for k, v in content.items() if k in ("multipart/form-data", "application/form-data")]
            self.body_media, media = forms[0] if forms else (self.body_media, media)
        if self.body_media in ("multipart/form-data", "application/form-data") and spec.multipart_as_form:
            # Formulaire à parties texte ([body] multipart_as_form, lot C10 b, Mailgun) : fichiers
            # facultatifs non repris, opération à fichier exigé laissée au contrôle suivant
            if media.get("schema") and not spec.required_files(media["schema"]):
                self.body_media = "application/x-www-form-urlencoded"
        self.body_schema = spec.flatten(media.get("schema", {}))[0] if self.body_media else {}
        if self.body_media and not body.get("required") and self.body_schema.get("type") == "object" \
                and self.body_schema.get("properties") == {} and self.body_schema.get("additionalProperties") is False:
            # Corps facultatif déclaré vide et fermé (GET et DELETE de Stripe) : aucun corps
            self.body_media, self.body_schema = None, {}
        if self.body_media == "application/x-www-form-urlencoded" and self.body_schema.get("type") == "object" \
                and self.body_schema.get("properties") == {} and not self.body_schema.get("additionalProperties"):
            # Formulaire décrit sans aucun champ (Chargebee) : aucun corps
            self.body_media, self.body_schema = None, {}
        self.json_api_body = bool(self.body_media) and is_json_api(body.get("content", {}))
        # Type de contenu déclaré à la place d'application/json, s'il est le seul décrit
        self.json_body_type = JSON_API if self.json_api_body else (
            MERGE_PATCH if [key.split(";")[0].strip().lower() for key in body.get("content") or {}] == [MERGE_PATCH] else None)
        self.json_api: dict | None = None
        # Listes du corps ramenées à un seul élément ([inputs] single_items)
        self.single_items: set[str] = set()
        # Corps qui est une liste, ramené à un seul élément ([inputs] single_root)
        self.single_root = False
        found, self.body_example = (True, media["example"]) if "example" in media else (False, None)
        if not found and isinstance(media.get("examples"), dict) and media["examples"]:
            first = spec.resolve(next(iter(media["examples"].values())))
            self.body_example = first.get("value")
        self.response, self.response_media = success_response(spec, operation)
        self.response_schema = spec.flatten(self.response_media.get("schema", {}))[0] if self.response_media else {}
        self.json_api_response = is_json_api(self.response.get("content", {}))
        self.error_schema = error_schema(spec, operation)
        self.security = operation.get("security")
        self.callbacks = sorted((operation.get("callbacks") or {}).keys())
        # Extensions des descriptions converties (PR G2 : GraphQL, Discovery, Stone)
        self.effect = operation.get("x-lyxal-effect") or ("read" if method == "get" else "write")
        self.graphql = operation.get("x-lyxal-graphql")
        self.rpc = bool(operation.get("x-lyxal-rpc"))
        self.pagination_hint = operation.get("x-lyxal-pagination")
        self.errors_hint = operation.get("x-lyxal-errors")
        # Adresse propre à l'opération (servers de l'opération : documents Discovery réunis, une
        # API par hôte) et téléversement / téléchargement de fichier (PR V1-3)
        servers = operation.get("servers") or []
        self.server = str(servers[0].get("url", "")).rstrip("/") if servers else None
        self.media = operation.get("x-lyxal-media")
        # Membres fixes du corps, jamais une entrée ([inputs.fixed], lot F6)
        self.fixed_body: dict = {}

    def params(self, where: str) -> list[dict]:
        return [p for p in self.parameters if p.get("in") == where]


# ---------------------------------------------------------------------------
# Génération
# ---------------------------------------------------------------------------

def pointer_get(document, pointer: str | None):
    if pointer in (None, ""):
        return document
    at = document
    for raw in pointer.split("/")[1:]:
        segment = raw.replace("~1", "/").replace("~0", "~")
        if isinstance(at, list):
            if segment == "-1":
                at = at[-1] if at else None
            elif segment.isdigit():
                index = int(segment)
                at = at[index] if index < len(at) else None
            else:
                return None
        elif isinstance(at, dict):
            at = at.get(segment)
        else:
            return None
        if at is None:
            return None
    return at


def pointer_set(document: dict, pointer: str, value) -> None:
    parts = [p.replace("~1", "/").replace("~0", "~") for p in pointer.split("/")[1:]]
    at = document
    for index, part in enumerate(parts):
        last = index == len(parts) - 1
        if isinstance(at, list):
            if not at:
                return
            position = len(at) - 1 if part == "-1" else int(part) if part.isdigit() else None
            if position is None or position >= len(at):
                return
            if last:
                at[position] = value
                return
            at = at[position]
        else:
            if last:
                at[part] = value
                return
            if not isinstance(at.get(part), (dict, list)):
                at[part] = {}
            at = at[part]


class Generator:
    def __init__(self, directory: Path, settings: dict, spec_path: Path):
        self.directory = directory
        self.settings = settings
        self.spec_path = spec_path
        # Listes trouvées par output() ({ opération : (propriété, propriétés de la réponse) }) et
        # opérations paginées sans liste désignée (lot F3)
        self.listed_properties: dict[str, tuple[str, dict]] = {}
        # Paramètres de chemin encodés deux fois au besoin ([paths] double_encode, lot F5 : Zoom)
        self.double_encoded = set((self.settings.get("paths") or {}).get("double_encode") or [])
        self.double_encoded_used: set[str] = set()
        # Succès dont la description ne dit pas le contenu (output.format any)
        self.undescribed: list[str] = []
        # Listes dont la taille de page n'a pas de maximum connu, ou n'est pas tenue par le service
        self.unsized: list[str] = []
        self.unlisted: list[str] = []
        document, self.spec_kind = read_spec(spec_path, settings)
        self.spec = Spec(document)
        inputs_settings = settings.get("inputs") or {}
        marks = inputs_settings.get("skip_marked", [])
        never = inputs_settings.get("never_required", [])
        if not isinstance(marks, list) or not all(isinstance(m, str) and m.startswith("x-") for m in marks):
            raise GenerateError("[inputs] skip_marked : liste d'extensions x-… attendue")
        if not isinstance(never, list) or not all(isinstance(n, str) and n for n in never):
            raise GenerateError("[inputs] never_required : liste de noms de propriétés attendue")
        self.spec.skip_marks, self.spec.never_required = tuple(marks), frozenset(never)
        if not isinstance(inputs_settings.get("skip_binary", False), bool):
            raise GenerateError("[inputs] skip_binary : true ou false attendu")
        self.spec.skip_binary = inputs_settings.get("skip_binary", False)
        self.spec.multipart_as_form = (self.settings.get("body") or {}).get("multipart_as_form", False)
        if not isinstance(self.spec.multipart_as_form, bool):
            raise GenerateError("[body] multipart_as_form : true ou false attendu")
        # Un fichier facultatif d'un formulaire n'est pas repris
        self.spec.skip_binary = self.spec.skip_binary or self.spec.multipart_as_form
        plain = inputs_settings.get("plain", [])
        if not isinstance(plain, list) or not all(isinstance(n, str) and n for n in plain):
            raise GenerateError("[inputs] plain : liste de noms de propriétés attendue")
        self.spec.plain_names = frozenset(plain)
        open_values = inputs_settings.get("open_values", [])
        if not isinstance(open_values, list) or not all(isinstance(n, str) and n for n in open_values):
            raise GenerateError("[inputs] open_values : liste de noms de propriétés attendue")
        self.spec.open_value_names = frozenset(open_values)
        numeric_texts = inputs_settings.get("numeric_texts", [])
        if not isinstance(numeric_texts, list) or not all(isinstance(n, str) and n for n in numeric_texts):
            raise GenerateError("[inputs] numeric_texts : liste de noms de propriétés attendue")
        unused = set(numeric_texts) - numeric_text_properties(self.spec, set(numeric_texts))
        if unused:
            raise GenerateError(f"[inputs] numeric_texts : aucune liste d'entiers écrits en texte pour {', '.join(sorted(unused))}")
        base64_content = inputs_settings.get("base64_content", [])
        if not isinstance(base64_content, list) or not all(isinstance(n, str) and n for n in base64_content):
            raise GenerateError("[inputs] base64_content : liste de noms de propriétés attendue")
        self.spec.base64_names = frozenset(base64_content)
        # Remplacements des textes d'exemple dans les cas enregistrés ([cases.replace] : texte de
        # la spécification → texte fictif ; noms, adresses et numéros de vraies personnes)
        self.case_replace: dict[str, str] = (settings.get("cases") or {}).get("replace", {})
        if not isinstance(self.case_replace, dict) or not all(
                isinstance(k, str) and k and isinstance(v, str) for k, v in self.case_replace.items()):
            raise GenerateError("[cases.replace] : { \"<texte de l'exemple>\" = \"<texte fictif>\" } attendu")
        headers_fixed = inputs_settings.get("headers_fixed", [])
        if not isinstance(headers_fixed, list) or not all(isinstance(h, str) and h for h in headers_fixed):
            raise GenerateError("[inputs] headers_fixed : liste de noms d'en-têtes attendue")
        self.headers_fixed = {h.lower() for h in headers_fixed}
        self.headers_fixed_used: set[str] = set()
        # Opérations dont des propriétés de corps ont été écartées ([inputs.body_omitted])
        self.body_omitted_used: set[str] = set()
        self.single_items_used: set[str] = set()
        self.single_root_used = False
        # Propriétés marquées gardées pour une opération ([inputs.keep_marked."<méthode> <chemin>"] :
        # { <propriété> = "required" | "optional" } ; navigations que le fournisseur exige ou
        # accepte à la création, members d'une conversation de Microsoft Graph) et liaisons OData
        # ajoutées au corps ([inputs.odata_bind."<méthode> <chemin>"] : { <navigation> = { many,
        # required, max_items } }, clé « <navigation>@odata.bind » : une adresse, ou une liste)
        self.keep_marked: dict[str, dict[str, str]] = inputs_settings.get("keep_marked", {})
        if not isinstance(self.keep_marked, dict) or not all(
                isinstance(v, dict) and v and all(isinstance(k, str) and m in ("required", "optional") for k, m in v.items())
                for v in self.keep_marked.values()):
            raise GenerateError("[inputs.keep_marked] : { \"<méthode> <chemin>\" = { <propriété> = \"required\" | \"optional\" } } attendu")
        self.odata_bind: dict[str, dict[str, dict]] = inputs_settings.get("odata_bind", {})
        if not isinstance(self.odata_bind, dict) or not all(
                isinstance(v, dict) and v and all(isinstance(k, str) and re.fullmatch(r"[A-Za-z][A-Za-z0-9]*", k) and isinstance(b, dict)
                                                  and set(b) <= {"many", "required", "max_items"}
                                                  and all(isinstance(b.get(f, False), bool) for f in ("many", "required"))
                                                  and (isinstance(b.get("max_items", 1), int) and not isinstance(b.get("max_items", 1), bool) and 1 <= b.get("max_items", 1) <= MAX_ARRAY)
                                                  for k, b in v.items())
                for v in self.odata_bind.values()):
            raise GenerateError("[inputs.odata_bind] : { \"<méthode> <chemin>\" = { <navigation> = { many, required, max_items } } } attendu")
        # Valeurs par défaut de paramètres ([inputs.defaults.<opération>] : { <entrée> = valeur })
        self.input_defaults: dict[str, dict] = inputs_settings.get("defaults", {})
        if not isinstance(self.input_defaults, dict) or not all(
                isinstance(v, dict) and v and all(isinstance(k, str) and isinstance(d, (str, int, float, bool)) for k, d in v.items())
                for v in self.input_defaults.values()):
            raise GenerateError("[inputs.defaults] : { <opération> = { <entrée> = <texte, nombre ou booléen> } } attendu")
        self.defaults_used: set[tuple[str, str]] = set()
        # Plus grande valeur admise d'un entier de requête que la spécification n'écrit que dans son
        # texte ([inputs.maximums] : { "<opération>.<entrée>" = entier }, lot C12 a : taille de page
        # au-delà de laquelle le service sert moins d'éléments, ce qui couperait la suite)
        self.input_maximums: dict[str, int] = inputs_settings.get("maximums", {})
        if not isinstance(self.input_maximums, dict) or not all(
                re.fullmatch(r"[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*", key) and isinstance(v, int) and not isinstance(v, bool) and v >= 1
                for key, v in self.input_maximums.items()):
            raise GenerateError('[inputs.maximums] : { "<opération>.<entrée>" = entier de 1 ou plus } attendu')
        self.maximums_used: set[str] = set()
        self.keep_used: set[str] = set()
        self.bind_used: set[str] = set()
        self.ctx = Context(self.spec)
        depth = (settings.get("inputs") or {}).get("max_depth", MAX_DEPTH)
        if not isinstance(depth, int) or isinstance(depth, bool) or not 1 <= depth <= MAX_DEPTH:
            raise GenerateError(f"[inputs] max_depth : entier de 1 à {MAX_DEPTH} attendu")
        self.ctx.max_depth = depth
        integers = inputs_settings.get("integers", [])
        if not isinstance(integers, list) or not all(isinstance(n, str) and n for n in integers):
            raise GenerateError("[inputs] integers : liste de noms de paramètres de requête attendue")
        # Bornes d'un paramètre de [inputs] integers quand la spécification n'en déclare pas
        # ([inputs.integer_bounds] : { <paramètre> = { minimum, maximum } } ; rang debut de
        # l'Insee compté depuis 0)
        self.integer_bounds: dict[str, dict[str, int]] = inputs_settings.get("integer_bounds", {})
        if not isinstance(self.integer_bounds, dict) or not all(
                name in integers and isinstance(b, dict) and b and set(b) <= {"minimum", "maximum"}
                and all(isinstance(v, int) and not isinstance(v, bool) for v in b.values())
                and ("minimum" not in b or "maximum" not in b or b["minimum"] <= b["maximum"])
                for name, b in self.integer_bounds.items()):
            raise GenerateError("[inputs.integer_bounds] : { <paramètre de [inputs] integers> = { minimum, maximum } } attendu")
        # Motif d'un paramètre de chemin, de requête ou d'en-tête qui remplace celui de la
        # spécification ([inputs.patterns] : { <paramètre> = "^…$" } ; lot C2 : codes INSEE et de
        # département de la Corse, 2A et 2B, refusés par les motifs à chiffres seuls de l'IGN).
        # Motif ancré (la règle regex de lyxal_core cherche le motif dans la valeur), compilé, sans
        # anticipation ni référence arrière (refusées par les expressions de SurrealDB) ; un
        # paramètre jamais rencontré en texte arrête la génération
        self.input_patterns: dict[str, str] = self.checked_patterns(inputs_settings.get("patterns", {}), "[inputs.patterns]")
        self.patterns_used: set[str] = set()
        # Motif d'un champ de corps (à tout niveau, par son nom dans la description) qui remplace
        # celui de la spécification ([inputs.body_patterns], lot C5) : mêmes contrôles ; un champ
        # jamais rencontré avec un motif arrête la génération
        self.spec.body_patterns = self.checked_patterns(inputs_settings.get("body_patterns", {}), "[inputs.body_patterns]")
        # Longueur admise d'un texte de corps que la description ne borne pas ([inputs.text_lengths],
        # lot C8 b) : de MAX_STRING à 1 000 000 de caractères ; un maxLength déclaré l'emporte
        text_lengths = inputs_settings.get("text_lengths", {})
        if not isinstance(text_lengths, dict) or not all(isinstance(v, int) and not isinstance(v, bool) and MAX_STRING < v <= 1_000_000 for v in text_lengths.values()):
            raise GenerateError(f"[inputs.text_lengths] : table {{ champ = nombre de {MAX_STRING + 1} à 1000000 }} attendue")
        self.spec.text_lengths = text_lengths
        # Listes d'un corps ramenées à peu d'éléments ([inputs.list_lengths], lot C11 a, Klaviyo)
        list_lengths = inputs_settings.get("list_lengths", {})
        if not isinstance(list_lengths, dict) or not all(isinstance(v, int) and not isinstance(v, bool) and 1 <= v <= MAX_ARRAY for v in list_lengths.values()):
            raise GenerateError(f"[inputs.list_lengths] : table {{ \"<opération>.<champ>\" = nombre de 1 à {MAX_ARRAY} }} attendue")
        self.spec.list_lengths = list_lengths
        self.brackets_used: set[str] = set()
        self.commas_used: set[str] = set()
        self.commas_unset: set[str] = set()
        merge_alternatives = (settings.get("inputs") or {}).get("merge_alternatives", False)
        if not isinstance(merge_alternatives, bool) and merge_alternatives != "all":
            raise GenerateError('[inputs] merge_alternatives : booléen ou "all" attendu')
        self.spec.merge_alternatives = merge_alternatives
        mixed_items = (settings.get("inputs") or {}).get("mixed_items", False)
        if not isinstance(mixed_items, bool):
            raise GenerateError("[inputs] mixed_items : booléen attendu")
        self.spec.mixed_items = mixed_items
        typed_texts = (settings.get("inputs") or {}).get("typed_texts", False)
        if not isinstance(typed_texts, bool):
            raise GenerateError("[inputs] typed_texts : booléen attendu")
        self.spec.typed_texts = typed_texts
        untyped = (settings.get("inputs") or {}).get("untyped_values", False)
        if not isinstance(untyped, bool):
            raise GenerateError("[inputs] untyped_values : booléen attendu")
        self.ctx.untyped_values = untyped
        free_objects = (settings.get("inputs") or {}).get("free_objects", [])
        if not isinstance(free_objects, list) or not all(isinstance(n, str) and n for n in free_objects):
            raise GenerateError("[inputs] free_objects : liste de noms de propriétés attendue")
        self.ctx.free_objects = set(free_objects)
        for key, text in document.get("x-lyxal-notes", []):
            self.ctx.note(key, text)
        self.read_extras(inputs_settings)
        self.names_by_key: dict[str, str] = {}
        # Opérations réservées aux connexions d'un moyen ([auth.operations] : { <opération> =
        # "<application du moyen>" }, lot CM2 : opérations de Bridge qui exigent le jeton d'un
        # utilisateur, refusées à une connexion par les seuls identifiants de l'application)
        # Secrets rendus dans une réponse (lot F4) : champs retirés partout où une réponse les porte,
        # champs retirés d'une opération (noms ou pointeurs), champs que la description ne dit pas
        # (retirés partout où la réponse porte le champ témoin donné), exceptions avec leur raison
        secrets = settings.get("secrets") or {}
        unknown = sorted(set(secrets) - {"redact", "operations", "undeclared", "exceptions", "inputs"})
        if unknown:
            raise GenerateError(f"[secrets] : clés inconnues : {', '.join(unknown)}")
        self.secret_redact: list[str] = secrets.get("redact", [])
        self.secret_operations: dict[str, list[str]] = secrets.get("operations", {})
        self.secret_undeclared: dict[str, str] = secrets.get("undeclared", {})
        for entries in ([self.secret_redact] if "redact" in secrets else []) + list(self.secret_operations.values()):
            if not isinstance(entries, list) or not entries or not all(isinstance(e, str) and e for e in entries):
                raise GenerateError("[secrets] redact et [secrets.operations] : listes non vides de noms de propriétés (ou de pointeurs, par opération)")
        try:
            self.secret_exceptions: dict[str, str] = secret_names.exceptions_of(settings)
            # Entrées au nom secret acceptées avec leur raison (lot P5)
            self.secret_inputs: dict[str, str] = secret_names.exceptions_of(settings, "inputs")
        except ValueError as error:
            raise GenerateError(str(error)) from error
        self.secret_used: set[str] = set()
        self.secret_operations_used: set[str] = set()
        self.undecided: dict[str, set[str]] = {}
        auth_settings = settings.get("auth") or {}
        self.auth_operations: dict[str, str] = auth_settings.get("operations", {})
        applied = {entry.get("apply") for entry in auth_settings.get("entries") or []}
        if not isinstance(self.auth_operations, dict) or not all(
                isinstance(k, str) and is_snake(k) and v in applied for k, v in self.auth_operations.items()):
            raise GenerateError("[auth.operations] : { <opération> = \"<application d'un moyen de [auth] entries>\" } attendu")
        self.auth_operations_used: set[str] = set()
        # Portées lues dans les exigences des opérations : exigées (déclarées par une opération)
        # et offertes (toutes celles d'une exigence, alternatives comprises)
        self.required_scopes: set[str] = set()
        self.alternative_scopes: set[str] = set()
        # Table des permissions du fournisseur ([permissions], PR V1-4 : Microsoft Graph, dont la
        # description ne déclare aucune portée) : portée exigée par opération, autres offertes
        self.permissions: GraphPermissions | None = None
        self.permissions_path: Path | None = None
        self.permission_counts: dict[str, int] = {}
        table = settings.get("permissions")
        if table is not None:
            if not isinstance(table, dict) or not isinstance(table.get("path"), str):
                raise GenerateError("[permissions] path : chemin de la table des permissions attendu")
            self.permissions_path = (directory / "generate.toml").parent.joinpath(table["path"]).resolve()
            if not self.permissions_path.exists():
                raise SpecUnavailable(f"table des permissions absente : {self.permissions_path}")
            self.permissions = GraphPermissions(self.permissions_path, table.get("aliases", []))
        connector = settings.get("connector", {})
        self.id = connector.get("id") or directory.name
        if not is_snake(self.id) or self.id != directory.name:
            raise GenerateError(f"[connector] id : snake_case égal au nom du répertoire ({directory.name})")
        self.info = document.get("info", {})

    # -- réglages du lot F6 ------------------------------------------------

    def read_extras(self, inputs: dict) -> None:
        """Réglages du lot F6, contrôlés : entrées exigées ou non (`[inputs.required]`,
        `[inputs.not_required]`), valeurs admises (`[inputs.values]`), propriétés ajoutées ou fixées
        d'un corps (`[inputs.added]`, `[inputs.fixed]`), type dérivé d'un corps
        (`[inputs.body_types]`), entrée qui en exige d'autres (`[inputs.requires]`), corps à clés libres (`[inputs]
        free_bodies`), tailles sérialisées (`[inputs.object_sizes]`), en-têtes d'entrée
        (`[[inputs.headers]]`), champs gardés à côté des listes (`[output] keep`), listes vides (`[output] empty_lists`), en-têtes de réponse
        (`[output.headers]`), refus partiels (`[errors] partial`), redirections (`[redirect]`) et
        reprises d'une lecture delta (`[pagination.resume]`). Un réglage jamais rencontré arrête la
        génération (`check_extras`)."""
        self.extras_used: set[tuple[str, str]] = set()
        self.required_types: set[str] = set()

        def table(name: str, value, valid) -> dict:
            if not isinstance(value, dict) or not all(isinstance(k, str) and k and valid(v) for k, v in value.items()):
                raise GenerateError(f"{name} : table attendue ({{ <opération> = <réglage> }})")
            return value

        def names(value) -> bool:
            return isinstance(value, list) and bool(value) and all(isinstance(n, str) and n for n in value)

        def size(value) -> bool:
            return isinstance(value, int) and not isinstance(value, bool) and MAX_SERIALIZED < value <= BASE64_CONTENT_MAX

        def texts(value) -> bool:
            return isinstance(value, dict) and bool(value) and all(isinstance(k, str) and isinstance(v, str) and v for k, v in value.items())

        output, errors = self.settings.get("output") or {}, self.settings.get("errors") or {}
        self.required_extra = table("[inputs.required]", inputs.get("required", {}), names)
        self.not_required = table("[inputs.not_required]", inputs.get("not_required", {}), names)
        self.input_values = table("[inputs.values]", inputs.get("values", {}), names)
        self.body_added = table("[inputs.added]", inputs.get("added", {}), lambda v: isinstance(v, dict) and v and all(isinstance(s, dict) for s in v.values()))
        self.body_fixed = table("[inputs.fixed]", inputs.get("fixed", {}), lambda v: isinstance(v, dict) and v and all(isinstance(s, (str, bool, int)) for s in v.values()))
        self.body_types = table("[inputs.body_types]", inputs.get("body_types", {}), names)
        self.needs = table("[inputs.requires]", inputs.get("requires", {}), names)
        self.free_bodies = inputs.get("free_bodies", [])
        if self.free_bodies and not names(self.free_bodies):
            raise GenerateError('[inputs] free_bodies : liste de « MÉTHODE /chemin » attendue')
        self.ctx.object_sizes = table("[inputs.object_sizes]", inputs.get("object_sizes", {}), size)
        self.header_inputs = inputs.get("headers", [])
        for one in self.header_inputs if isinstance(self.header_inputs, list) else [None]:
            allowed = {"header", "operations", "service", "required", "pattern", "values", "max_length", "default"}
            if not isinstance(one, dict) or set(one) - allowed or not re.fullmatch(r"[a-z0-9-]{1,64}", str(one.get("header"))) \
                    or one["header"] in RESERVED_HEADERS or not isinstance(one.get("operations"), str):
                raise GenerateError(f"[[inputs.headers]] : {{ header (en minuscules, non réservé), operations (expression sur tout le nom), {', '.join(sorted(allowed - {'header', 'operations'}))} }} attendu")
            if "pattern" in one:
                self.checked_patterns({one["header"]: one["pattern"]}, "[[inputs.headers]] pattern")
        self.keep_names = output.get("keep", [])
        if self.keep_names and not names(self.keep_names):
            raise GenerateError("[output] keep : liste de noms de propriétés attendue")
        self.empty_lists = output.get("empty_lists", self.spec_kind.startswith("Google Discovery"))
        if not isinstance(self.empty_lists, bool):
            raise GenerateError("[output] empty_lists : booléen attendu")
        self.response_headers = table("[output.headers]", output.get("headers", {}), texts)
        self.partial_names = errors.get("partial", [])
        if self.partial_names and not names(self.partial_names):
            raise GenerateError("[errors] partial : liste de noms de propriétés attendue")
        self.redirects = self.settings.get("redirect") or {}
        if self.redirects and not (set(self.redirects) == {"operations", "suffixes"} and names(self.redirects["operations"]) and names(self.redirects["suffixes"])):
            raise GenerateError("[redirect] : { operations = [...], suffixes = [...] } attendu")
        self.resume = (self.settings.get("pagination") or {}).get("resume") or {}
        if self.resume and not (
                {"path", "input", "keep"} <= set(self.resume) <= {"path", "input", "keep", "namespace", "aliases", "paths"}
                and is_snake(self.resume["input"]) and texts(self.resume["keep"]) and isinstance(self.resume.get("namespace", ""), str)
                and all(names(v) for key in ("aliases", "paths") for v in self.resume.get(key, {}).values())):
            raise GenerateError("[pagination.resume] : { path (expression sur tout le chemin), input, keep = { <clé> = <pointeur> }, namespace, "
                                "aliases = { <premier segment> = [<chemins>] }, paths = { \"<chemin>\" = [<chemins>] } } attendu")

    def check_extras(self) -> None:
        """Réglages du lot F6 jamais rencontrés : la génération s'arrête (réglage périmé)."""
        configured = {
            "[inputs.required]": self.required_extra, "[inputs.not_required]": self.not_required, "[inputs.values]": self.input_values,
            "[inputs.body_types]": self.body_types, "[inputs.requires]": self.needs, "[inputs.added]": self.body_added, "[inputs.fixed]": self.body_fixed, "[inputs] free_bodies": self.free_bodies,
            "[[inputs.headers]]": [f"{o['header']} {o['operations']}" for o in self.header_inputs], "[output] keep": self.keep_names,
            "[output.headers]": self.response_headers, "[errors] partial": self.partial_names, "[redirect]": self.redirects.get("operations", []),
            "[pagination.resume]": [self.resume["path"]] if self.resume else [],
            "[pagination.resume.aliases]": self.resume.get("aliases", {}), "[pagination.resume.paths]": self.resume.get("paths", {}),
        }
        for section, entries in configured.items():
            unused = sorted(set(entries) - {key for used, key in self.extras_used if used == section})
            if unused:
                raise GenerateError(f"{section} : jamais rencontrés : {', '.join(unused)}")
        unused = sorted(set(self.ctx.object_sizes) - self.ctx.object_sizes_used)
        if unused:
            raise GenerateError(f"[inputs.object_sizes] : objets jamais rencontrés : {', '.join(unused)}")

    def shape_body(self, operation: Operation) -> None:
        """Corps complété ou ouvert par les réglages (lot F6) sans toucher au schéma partagé :
        propriétés que le service lit et que la description tait (`[inputs.added]` : schéma OpenAPI,
        `required` facultatif), membres fixes jamais donnés par l'appelant (`[inputs.fixed]` :
        « @odata.type » d'une pièce jointe ; sous la clé `"*"`, à chaque opération qui décrit la
        propriété : `Client` de Mews), corps d'objet à clés libres (`[inputs] free_bodies` :
        colonnes d'une liste SharePoint). Champs secrets d'un moyen `body_key` : jamais une
        entrée, posés par Rust."""
        key = operation.key
        self.drop_secret_fields(operation)
        if key in self.free_bodies:
            self.extras_used.add(("[inputs] free_bodies", key))
            operation.body_schema, operation.body_example = {"type": "object"}, None
            self.ctx.note("inputs", f"{key} : corps à clés libres, taille sérialisée bornée (réglages [inputs] free_bodies)")
            return
        if key in self.body_types:
            self.derive_body(operation, self.body_types[key])
        described = operation.body_schema.get("properties") if isinstance(operation.body_schema, dict) else None
        shared = {k: v for k, v in self.body_fixed.get("*", {}).items() if k in (described or {})}
        if shared:
            self.extras_used.add(("[inputs.fixed]", "*"))
        added, fixed = self.body_added.get(key, {}), {**shared, **self.body_fixed.get(key, {})}
        if not added and not fixed:
            return
        if not operation.body_media or not isinstance(operation.body_schema.get("properties"), dict):
            raise GenerateError(f"[inputs.added], [inputs.fixed] {key} : opération sans corps objet décrit")
        known = operation.body_schema["properties"]
        clash = sorted(n for n in added if n in known and not self.spec.skipped(known[n]))
        if clash:
            raise GenerateError(f"[inputs.added] {key} : propriétés déjà décrites : {', '.join(clash)}")
        properties = {k: v for k, v in known.items() if k not in fixed}
        properties.update({n: {k: v for k, v in s.items() if k != "required" or isinstance(v, list)} for n, s in added.items()})
        required = [n for n in operation.body_schema.get("required") or [] if n not in fixed] + [n for n, s in added.items() if s.get("required") is True]
        operation.body_schema = {**operation.body_schema, "properties": properties, "required": required}
        if isinstance(operation.body_example, dict):
            operation.body_example = {k: v for k, v in operation.body_example.items() if k not in fixed}
        operation.fixed_body = {**operation.fixed_body, **fixed}
        for section, entries in (("[inputs.added]", added), ("[inputs.fixed]", fixed)):
            if entries:
                if key in (self.body_added if section == "[inputs.added]" else self.body_fixed):
                    self.extras_used.add((section, key))
                self.ctx.note("inputs", f"{key} : {', '.join(sorted(entries))} (réglages {section})")

    def drop_secret_fields(self, operation: Operation) -> None:
        """Propriétés du corps où Rust pose les parties saisies d'un moyen `body_key`
        (CONNECTORS.md §8.4) : retirées du schéma et de l'exemple, à l'insu du schéma partagé."""
        names = {field for entry in self.settings.get("auth", {}).get("entries") or [] if entry.get("kind") == "body_key"
                 for field in entry["body_key"]["fields"]}
        known = operation.body_schema.get("properties") if isinstance(operation.body_schema, dict) else None
        if not names or not isinstance(known, dict) or not names & set(known):
            return
        operation.body_schema = {**operation.body_schema, "properties": {k: v for k, v in known.items() if k not in names},
                                 "required": [n for n in operation.body_schema.get("required") or [] if n not in names]}
        if isinstance(operation.body_example, dict):
            operation.body_example = {k: v for k, v in operation.body_example.items() if k not in names}

    def derive_body(self, operation: Operation, names: list[str]) -> None:
        """Corps d'un type dérivé (`[inputs.body_types]`, lot F6) : la description déclare le type
        de base (« attachment ») et le service n'accepte que ses dérivés (« fileAttachment »,
        dont `contentBytes`). Un seul type : `@odata.type` fixe ; plusieurs : leurs propriétés
        réunies, `@odata.type` exigé parmi eux."""
        properties, kinds = {}, []
        for name in names:
            schema = (self.spec.document.get("components", {}).get("schemas") or {}).get(name)
            if schema is None:
                raise GenerateError(f"[inputs.body_types] {operation.key} : schéma inconnu {name}")
            flat = self.spec.flatten(schema)[0]
            properties.update(flat.get("properties") or {})
            kinds.append(schema.get("x-ms-discriminator-value") or f"#{name}")
        required = [n for n in operation.body_schema.get("required") or [] if n != "@odata.type"]
        if len(kinds) == 1:
            properties.pop("@odata.type", None)
            operation.fixed_body = {"@odata.type": kinds[0]}
        else:
            properties["@odata.type"] = {"type": "string", "enum": kinds}
            self.required_types.add(operation.key)
        operation.body_media = operation.body_media or "application/json"
        operation.body_schema = {"type": "object", "properties": properties, "required": required}
        operation.body_example = None
        self.extras_used.add(("[inputs.body_types]", operation.key))
        self.ctx.note("inputs", f"{operation.key} : corps de type {', '.join(names)} (réglages [inputs.body_types])")

    def asked_body(self, name: str, operation: Operation, inputs: dict) -> set[str]:
        """Propriétés de premier niveau du corps exigées au-delà de `required` du schéma :
        lues dans un document Discovery ou données par `[inputs.required]`, sans celles de
        `[inputs.not_required]` (exigence conditionnelle ou contredite par la documentation)."""
        asked = set(operation.raw.get("x-lyxal-required-body") or [])
        if operation.key in self.required_types:
            asked.add("@odata.type")
        found = {k: inputs[("body", k)] for k in operation.body_schema.get("properties") or {} if ("body", k) in inputs}
        for key, field in found.items():
            if field in self.required_extra.get(name, []):
                asked.add(key)
        return {k for k in asked if k in found and found[k] not in self.not_required.get(name, [])}

    def settle_fields(self, name: str, fields: dict) -> None:
        """Entrées réglées par `[inputs.required]`, `[inputs.not_required]` et `[inputs.values]`."""
        for section, entries, value in (("[inputs.required]", self.required_extra, True), ("[inputs.not_required]", self.not_required, False)):
            for field in entries.get(name, []):
                if field not in fields:
                    raise GenerateError(f"{section} {name} : entrée inconnue {field}")
                fields[field].pop("required", None)
                if value:
                    fields[field]["required"] = True
                self.extras_used.add((section, name))
        for field, given in self.input_defaults.get(name, {}).items():
            if field in fields and (name, field) not in self.defaults_used:
                # Valeur par défaut d'un champ de corps (useLegacySql de BigQuery, lot F6)
                fields[field].pop("required", None)
                fields[field]["default"] = given
                self.defaults_used.add((name, field))
                self.ctx.note("inputs", f"{name}.{field} : valeur par défaut {json.dumps(given, ensure_ascii=False)} (réglages [inputs.defaults])")
        for field in fields:
            allowed = self.input_values.get(f"{name}.{field}")
            if allowed:
                fields[field]["pipeline"] = [{"rule": "enum", "options": {"allowed": list(allowed), "case_sensitive": True}}]
                self.extras_used.add(("[inputs.values]", f"{name}.{field}"))

    def add_headers(self, name: str, service: str, fields: dict, headers: dict, model: dict) -> None:
        """En-têtes de requête que la description tait, donnés par l'appelant
        (`[[inputs.headers]]` : `if-match` de Planner, `workbook-session-id` d'Excel)."""
        for one in self.header_inputs:
            if one.get("service", service) != service or not re.fullmatch(one["operations"], name):
                continue
            header = one["header"]
            self.extras_used.add(("[[inputs.headers]]", f"{header} {one['operations']}"))
            field = model["headers"].get(header) or snake(header)
            if field in fields and header not in model["headers"]:
                field = f"header_{field}"
            if one.get("values"):
                steps = [{"rule": "enum", "options": {"allowed": list(one["values"]), "case_sensitive": True}}]
            else:
                steps = [{"rule": "required_string", "options": {"min_length": 1, "max_length": int(one.get("max_length", 1024))}}]
                if one.get("pattern"):
                    steps.append({"rule": "regex", "options": {"pattern": one["pattern"]}})
            fields[field] = {"pipeline": steps}
            if one.get("required"):
                fields[field]["required"] = True
            if "default" in one:
                fields[field]["default"] = one["default"]
            headers[header] = f"input.{field}"
            model["headers"][header] = field

    def output_extras(self, name: str, operation: Operation, output: dict | None) -> dict | None:
        """Sortie complétée (lot F6) : liste vide que le service omet (`empty`), champs gardés à
        côté de la liste (`keep`), en-têtes de réponse rendus (`headers`)."""
        properties = {k: self.spec.flatten(v)[0] for k, v in (operation.response_schema.get("properties") or {}).items()}
        more = dict(output or {})
        pointed = str(more.get("pointer") or "")[1:].replace("~1", "/").replace("~0", "~")
        if self.empty_lists and pointed and (properties.get(pointed) or {}).get("type") == "array":
            more["empty"] = []
        kept = {}
        if more.get("key"):
            for key in self.keep_names:
                if key in properties and key != pointed:
                    kept[snake(key)] = "/" + key.replace("~", "~0").replace("/", "~1")
                    self.extras_used.add(("[output] keep", key))
            if self.resume and self.resumes(operation):
                kept.update(self.resume["keep"])
        if kept:
            more["keep"] = {**kept, **more.get("keep", {})}
        if name in self.response_headers:
            more["headers"] = dict(self.response_headers[name])
            self.extras_used.add(("[output.headers]", name))
        return more or None

    def resumes(self, operation: Operation) -> bool:
        return bool(self.resume) and re.fullmatch(self.resume["path"], operation.path) is not None

    def resume_pattern(self, operation: Operation) -> str:
        """Motif de l'adresse gardée d'une lecture « delta », lié à la collection de l'opération :
        son chemin (littéraux sans casse, identifiants en `/x` ou `('x')`), ses variantes déclarées
        (`paths`, `aliases` du premier segment), la fonction puis une chaîne de requête seulement.
        Un identifiant n'est fait que de caractères permis : ni `..`, ni `%2e`, ni `%2f`, ni `\\`."""
        identifier = r"[a-z0-9_-](?:[a-z0-9_.,:=@!+$~-]|%(?:2[17bc]|3[ad]|40))*"
        collection, _, function = operation.path.strip("/").rpartition("/")
        extra = self.resume.get("paths", {}).get(operation.path, [])
        if extra:
            self.extras_used.add(("[pagination.resume.paths]", operation.path))
        found = [collection, *(path.strip("/") for path in extra)]
        for path in list(found):
            head, _, rest = path.partition("/")
            if head in self.resume.get("aliases", {}):
                self.extras_used.add(("[pagination.resume.aliases]", head))
                found += [f"{other}/{rest}" for other in self.resume["aliases"][head]]
        shapes = []
        for path in found:
            shape = ""
            for segment in path.split("/"):
                if segment.startswith("{"):
                    shape += rf"(?:/{identifier}|\('{identifier}'\))"
                else:
                    shape += ("/" if shape else "") + segment.replace(".", r"\.")
            shapes.append(shape)
        base = self.base.rstrip("/").replace(".", r"\.")
        space = self.resume.get("namespace")
        named = (f"(?:{space}.)?".replace(".", r"\.") if space else "") + function.removesuffix("()")
        pattern = rf"^{base}/(?i:(?:{'|'.join(shapes)})/{named})(?:\([^/?#\\\s]*\))?(?:\?[^#\\\s]*)?$"
        return self.checked_patterns({operation.path: pattern}, "[pagination.resume]")[operation.path]

    def add_resume(self, name: str, operation: Operation, pagination: dict | None, fields: dict) -> None:
        """Lecture « delta » : adresse de la dernière lecture (`cursor`) appelée telle quelle à la
        place de la première page (`pagination.resume`)."""
        if not self.resumes(operation):
            return
        field = self.resume["input"]
        if not pagination or pagination.get("style") != "next_url" or field in fields:
            raise GenerateError(f"[pagination.resume] {name} : liste suivie par next_url et entrée {field} libre attendues")
        fields[field] = {"pipeline": [{"rule": "required_string", "options": {"min_length": 1, "max_length": 8192}},
                                      {"rule": "regex", "options": {"pattern": self.resume_pattern(operation)}}]}
        pagination["resume"] = f"input.{field}"
        self.extras_used.add(("[pagination.resume]", self.resume["path"]))

    def alternatives(self, operation: Operation, chosen: list[str]) -> list[list[str]] | None:
        """Ensembles de portées dont un seul suffit (`scopes_any`, lot F6), la portée retenue
        d'abord : portées d'une méthode Discovery (`[discovery] scopes = "one"`), ou permissions
        déléguées du chemin dans la table du fournisseur (`[permissions]`)."""
        if len(chosen) != 1 or operation.key in self.settings.get("scopes", {}):
            return None
        if operation.raw.get("x-lyxal-scope-alternatives"):
            listed = [[s] for r in operation.security or [] for scopes in r.values() for s in scopes]
            if operation.media in ("download", "content"):
                listed = [one for one in listed if not re.search(r"\.metadata(\.readonly)?$", one[0])]
        elif self.permissions is not None and operation.security is None:
            listed = [[e[0], *e[2].get("AlsoRequires", [])] for e in self.permissions.lookup(operation.method.upper(), operation.path)[1]]
        else:
            return None
        found: list[list[str]] = []
        for one in sorted(listed, key=lambda s: s != chosen):
            if one not in found:
                found.append(one)
        if chosen not in found:
            found.insert(0, chosen)
        if len(found) > MAX_SCOPE_SETS:
            raise GenerateError(f"{operation.key} : {len(found)} ensembles de portées, {MAX_SCOPE_SETS} au plus")
        return found if len(found) > 1 else None

    # -- en-tête -----------------------------------------------------------

    def base_url(self) -> str:
        configured = self.settings.get("connector", {}).get("base_url")
        if configured:
            return configured.rstrip("/")
        servers = self.spec.document.get("servers") or []
        if not servers:
            raise GenerateError("servers : aucune adresse ; la donner par [connector] base_url")
        server = servers[0]
        url = server.get("url", "")
        for name, variable in (server.get("variables") or {}).items():
            url = url.replace("{" + name + "}", str(variable.get("default", "")))
            self.ctx.note("servers", f"variable d'adresse {name} remplacée par sa valeur par défaut (adresse paramétrée à déclarer, §3.1 de CONNECTORS.md)")
        parsed = urlparse(url)
        if parsed.scheme != "https" or not parsed.hostname:
            raise GenerateError("servers[0].url : adresse HTTPS absolue attendue (sinon [connector] base_url)")
        return url.rstrip("/")

    def auth(self, hosts: set[str]) -> list[dict]:
        configured = self.settings.get("auth", {}).get("entries")
        if configured:
            for entry in configured:
                for key in ("authorize_url", "token_url", "revoke_url"):
                    if entry.get(key) and "{" not in entry[key]:
                        hosts.add(urlparse(entry[key]).hostname)
            return configured
        entries = []
        schemes = (self.spec.document.get("components") or {}).get("securitySchemes") or {}
        for scheme in schemes.values():
            scheme = self.spec.resolve(scheme)
            kind = scheme.get("type")
            if kind == "http" and scheme.get("scheme", "").lower() == "bearer":
                entries.append({"kind": "bearer", "apply": "bearer"})
            elif kind == "http" and scheme.get("scheme", "").lower() == "basic":
                entries.append({"kind": "basic", "apply": "basic"})
            elif kind == "apiKey" and scheme.get("in") == "header":
                entries.append({"kind": "api_key_header", "apply": "api_key_header", "header": scheme["name"].lower()})
            elif kind == "apiKey" and scheme.get("in") == "query":
                entries.append({"kind": "api_key_query", "apply": "api_key_query", "param": scheme["name"]})
            elif kind == "oauth2":
                flows = scheme.get("flows", {})
                if "authorizationCode" in flows:
                    flow = flows["authorizationCode"]
                    urls = [flow.get("authorizationUrl", ""), flow.get("tokenUrl", "")]
                    if all(u.startswith("https://") for u in urls):
                        hosts.update(urlparse(u).hostname for u in urls)
                        entries.append({"kind": "oauth2_code", "apply": "bearer", "authorize_url": urls[0], "token_url": urls[1],
                                        "pkce": "S256", "scope_separator": " ", "default_scopes": []})
                if "clientCredentials" in flows:
                    token = flows["clientCredentials"].get("tokenUrl", "")
                    if token.startswith("https://"):
                        hosts.add(urlparse(token).hostname)
                        entries.append({"kind": "oauth2_client_credentials", "apply": "bearer", "token_url": token, "default_scopes": []})
            else:
                self.ctx.note("auth", f"moyen {kind} non repris (OpenID Connect, mutualTLS…)")
        unique = []
        for entry in entries:
            if entry not in unique:
                unique.append(entry)
        if not unique:
            self.ctx.note("auth", "aucun moyen lu dans securitySchemes : bearer supposé")
            unique = [{"kind": "bearer", "apply": "bearer"}]
        return unique

    # -- opérations ----------------------------------------------------------

    def scope_rules(self) -> list[dict] | None:
        """Périmètre retenu d'une grande API (`[scope]`, PR V1-4 : Microsoft Graph, 18 000
        opérations) : règles lues dans l'ordre, la première dont le motif (`path`, expression
        régulière sur tout le chemin ; ou `tag`, expression régulière sur toute une étiquette de
        l'opération, lot C7 : Procore, rangé par étiquettes et non par chemins ; les deux donnés,
        les deux exigés) trouve l'opération (et sa méthode, `methods`) décide ;
        `keep = true` la retient (dans le service `service` s'il est donné), sinon elle est exclue
        pour la raison `reason` ; sans règle, exclue pour `[scope] reason`."""
        scope = self.settings.get("scope")
        if scope is None:
            return None
        if not isinstance(scope.get("reason"), str) or not scope["reason"]:
            raise GenerateError("[scope] reason : raison des opérations hors du périmètre attendue")
        rules = []
        for index, rule in enumerate(scope.get("rules", [])):
            where = f"[[scope.rules]] n° {index + 1}"
            if not isinstance(rule.get("path"), str) and not isinstance(rule.get("tag"), str):
                raise GenerateError(f"{where} : path ou tag (expression régulière) attendu")
            compiled = {}
            for key in ("path", "tag"):
                if rule.get(key) is None:
                    continue
                if not isinstance(rule[key], str):
                    raise GenerateError(f"{where} : {key} (expression régulière) attendu")
                try:
                    compiled[key] = re.compile(rule[key])
                except re.error as error:
                    raise GenerateError(f"{where} : {key} illisible ({error})") from error
            methods = rule.get("methods")
            if methods is not None and (not isinstance(methods, list) or not all(m in [x.upper() for x in METHODS] for m in methods)):
                raise GenerateError(f"{where} : methods, liste de {', '.join(m.upper() for m in METHODS)} attendue")
            keep = rule.get("keep", True)
            if not isinstance(keep, bool):
                raise GenerateError(f"{where} : keep booléen attendu")
            if not keep and not (isinstance(rule.get("reason"), str) and rule["reason"]):
                raise GenerateError(f"{where} : reason attendue pour une règle d'exclusion")
            if keep and rule.get("service") is not None and not is_snake(str(rule["service"])):
                raise GenerateError(f"{where} : service snake_case attendu")
            rules.append({"pattern": compiled.get("path"), "tag": compiled.get("tag"), "methods": methods, "keep": keep,
                          "reason": rule.get("reason"), "service": rule.get("service")})
        return rules

    def scope_of(self, method: str, path: str, tags: list | None = None) -> dict | None:
        """Règle du périmètre qui décide d'une opération ; un dictionnaire `{ keep: False,
        reason }` quand aucune ne la trouve ; aucune sans `[scope]`."""
        if self.scope is None:
            return None
        for rule in self.scope:
            if rule["pattern"] is not None and not rule["pattern"].fullmatch(path):
                continue
            if rule["tag"] is not None and not any(isinstance(tag, str) and rule["tag"].fullmatch(tag) for tag in tags or []):
                continue
            if rule["methods"] is None or method.upper() in rule["methods"]:
                return rule
        return {"keep": False, "reason": self.settings["scope"]["reason"], "service": None}

    def add_list_query(self, operation: Operation) -> None:
        """Paramètres de requête communs des listes ([inputs.list_query], lot C7 quinquies : `Limit` et
        `Offset` de Mailjet), que la description documente en prose sans les déclarer : ajoutés
        aux requêtes GET dont le chemin se termine par un segment littéral, sauf si l'opération
        déclare déjà un paramètre de requête de ce nom ou si les réglages la disent sans
        pagination ([pagination.operations] `style = "none"` sous son nom stable, lu dans la
        table [names] : un nom pas encore écrit n'écarte rien, `--check` le signale)."""
        declared = (self.settings.get("inputs") or {}).get("list_query")
        if declared is None:
            return
        if not isinstance(declared, dict) or not declared:
            raise GenerateError("[inputs.list_query] : { <paramètre> = { type, minimum, maximum } } attendu")
        plain = plain_segments(operation.segments)
        if operation.method != "get" or not plain or plain[-1][0] == "param":
            return
        names = self.settings.get("names") or {}
        per_operation = (self.settings.get("pagination") or {}).get("operations") or {}
        if (per_operation.get(names.get(operation.key)) or {}).get("style") == "none":
            # Lecture d'une ressource unique au chemin littéral ([pagination.operations] none)
            return
        present = {p.get("name") for p in operation.params("query")}
        added = getattr(self, "list_query_added", None)
        if added is None:
            added = self.list_query_added = {}
        for name, schema in declared.items():
            if not isinstance(name, str) or not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]{0,63}(\[[A-Za-z0-9_]{1,63}\])?", name) \
                    or not isinstance(schema, dict) or set(schema) - {"type", "minimum", "maximum"} \
                    or schema.get("type") not in ("integer", "string", "boolean"):
                raise GenerateError(f"[inputs.list_query] {name} : {{ type = \"integer\" | \"string\" | \"boolean\", minimum, maximum }} attendu")
            if name in present:
                continue
            operation.parameters.append({"name": name, "in": "query", "schema": dict(schema)})
            added[name] = added.get(name, 0) + 1

    def type_bare_path_parameters(self, operation: Operation) -> None:
        """Paramètre de chemin déclaré sans schéma ni contenu (lot C7 quinquies, Agorapulse) : lu comme un
        texte, seule valeur qu'un segment de chemin porte ; sans cela l'entrée, sans type, ne
        serait contrôlée que par sa taille sérialisée et un texte y serait refusé. Noté dans le
        rapport."""
        for index, parameter in enumerate(operation.parameters):
            if parameter.get("in") == "path" and not parameter.get("schema") and not parameter.get("content"):
                operation.parameters[index] = {**parameter, "schema": {"type": "string"}}
                self.ctx.note("inputs", f"{operation.key} : paramètre de chemin {parameter.get('name')} sans schéma, lu comme un texte")

    def collect(self, base_path: str) -> tuple[list[Operation], list[tuple[str, str, str]]]:
        excluded_settings = self.settings.get("exclude", {})
        self.scope = self.scope_rules()
        self.scope_services: dict[str, str] = {}
        kept, excluded = [], []
        # Chemins décrits dans un autre fichier que la description ne contient pas (lot C11 a,
        # Grist : /scim/… renvoie à scim/users.yml) : écartés seulement sur réglage, avec sa raison
        external = (self.settings.get("paths") or {}).get("skip_external")
        skipped = 0
        for path, item in sorted((self.spec.document.get("paths") or {}).items()):
            if external and isinstance(item, dict) and not str(item.get("$ref", "#/")).startswith("#/"):
                excluded.append((f"* {path}", str(external), "réglages"))
                skipped += 1
                continue
            item = self.spec.resolve(item)
            for method in METHODS + OTHER_METHODS:
                if method not in item:
                    continue
                raw = item[method] if isinstance(item[method], dict) else {}
                # Opérations GraphQL : une clé par champ racine (« query products »), même chemin
                real_path = raw.get("x-lyxal-path", path)
                key = raw.get("x-lyxal-key") or f"{method.upper()} {real_path}"
                if key in excluded_settings:
                    excluded.append((key, str(excluded_settings[key]), "réglages"))
                    continue
                if method in OTHER_METHODS:
                    excluded.append((key, f"méthode {method.upper()} non prise en charge par le transport", "automatique"))
                    continue
                rule = self.scope_of(method, real_path, raw.get("tags"))
                if rule is not None and not rule["keep"]:
                    excluded.append((key, rule["reason"], "périmètre"))
                    continue
                if rule is not None and rule["service"]:
                    self.scope_services[key] = rule["service"]
                if raw.get("x-lyxal-exclude"):
                    excluded.append((key, str(raw["x-lyxal-exclude"]), "automatique"))
                    continue
                operation = Operation(key, method, real_path, item, self.spec, self.operation_base_path(raw, base_path), self.fixed_path_params())
                effect = (self.settings.get("effects") or {}).get(key)
                if effect is not None:
                    # Effet imposé par les réglages ([effects]) : requête POST qui ne fait que lire
                    # (recherche, requête filtrée), reprise comme une lecture
                    if effect not in ("read", "write"):
                        raise GenerateError(f"[effects] {key} : read ou write attendu")
                    if effect != operation.effect:
                        self.ctx.note("effects", f"{key} : effet {effect} imposé par les réglages")
                    operation.effect = effect
                if operation.deprecated:
                    excluded.append((key, "dépréciée par la spécification", "automatique"))
                    continue
                self.add_list_query(operation)
                self.type_bare_path_parameters(operation)
                self.flatten_json_api(operation)
                self.single_root(operation)
                self.omit_body_properties(operation)
                self.shape_body(operation)
                self.form_texts(operation)
                self.single_items(operation)
                if operation.body_media and operation.body_media not in ("application/json", "application/x-www-form-urlencoded"):
                    excluded.append((key, f"corps {operation.body_media} : fonction propre ou encodeur à écrire à la main", "automatique"))
                    continue
                if method == "get" and operation.body_media:
                    excluded.append((key, "corps de requête sur GET", "automatique"))
                    continue
                kept.append(operation)
        if external and not skipped:
            raise GenerateError("[paths] skip_external : aucun chemin décrit dans un autre fichier")
        seen = {o.key for o in kept} | {e[0] for e in excluded}
        for key in sorted(set(self.settings.get("effects") or {}) - seen):
            self.ctx.note("effects", f"effet des réglages sans opération dans la spécification : {key}")
        unknown = sorted(set(excluded_settings) - {e[0] for e in excluded})
        for key in unknown:
            self.ctx.note("excluded", f"exclusion des réglages sans opération dans la spécification : {key}")
        for name, count in sorted(getattr(self, "list_query_added", {}).items()):
            self.ctx.note("inputs", f"paramètre de requête {name} ajouté à {count} lectures de liste (réglages [inputs.list_query] : non déclaré par la description)")
        return kept, excluded

    def operation_base(self, raw: dict) -> str | None:
        """Adresse de base propre à une opération (`servers` de l'opération) quand son hôte n'est
        pas celui de l'adresse de base du connecteur ; sinon aucune (chemin relatif à celle-ci)."""
        servers = raw.get("servers") or []
        if not servers:
            return None
        server = str(servers[0].get("url", "")).rstrip("/")
        parsed = urlparse(server)
        if parsed.scheme != "https" or not parsed.hostname:
            raise GenerateError(f"servers de l'opération : adresse HTTPS absolue attendue ({server})")
        # Hôte à étiquettes d'adresse (`{environment}.exemple.fr`) : un serveur de l'opération qui
        # en est une valeur est celui du connecteur, sinon l'étiquette choisie par la connexion
        # serait ignorée
        template = re.escape(urlparse(self.base).netloc).replace(r"\{", "{").replace(r"\}", "}")
        # Choix fermé d'hôtes ({region.api}, lot M4) : les hôtes écrits dans l'étiquette
        # (à la place de tout l'hôte ; après une étiquette ordinaire, `{account}.{environment.domain}`
        # de Lucca, un serveur est reconnu par la fin de son hôte)
        choice = re.fullmatch(LABELS_HOST + CHOICE_HOST, urlparse(self.base).netloc)
        if choice:
            texts = [hosts.get(choice[2]) for hosts in self.host_choices.get(choice[1], {}).values()]
            before = re.escape(urlparse(self.base).netloc[:choice.start(1) - 1]).replace(r"\{", "{").replace(r"\}", "}")
            before = re.sub(r"\{[a-z0-9_]+\}", "[A-Za-z0-9-]+", before)
            return None if any(text and re.fullmatch(before + re.escape(text), parsed.netloc) for text in texts) else server
        same = re.fullmatch(re.sub(r"\{[a-z0-9_]+\}", "[A-Za-z0-9-]+", template), parsed.netloc)
        return None if same else server

    def case_base(self, base: str | None = None) -> str:
        """Adresse de base des cas enregistrés, ou adresse propre à une opération : un choix fermé d'hôtes
        ({region.api}, lot M4) y devient l'hôte de la valeur du cas ([cases] config), sinon de la valeur par défaut."""
        base = base or self.base
        choice = re.match("https://" + LABELS_HOST + CHOICE_HOST, base)
        if not choice:
            return base
        config = (self.settings.get("cases") or {}).get("config") or {}
        given = config.get(choice[1], self.host_defaults.get(choice[1]))
        host = self.host_choices.get(choice[1], {}).get(given, {}).get(choice[2])
        if host is None:
            raise GenerateError(f"[cases] config : valeur du choix d'hôtes {choice[1]} attendue, parmi "
                                f"{', '.join(sorted(self.host_choices.get(choice[1], {}))) or 'address_labels de connector.json'}")
        return base[:choice.start(1) - 1] + host + base[choice.end():]

    def case_host(self, model: dict) -> str | None:
        """Hôte appelé par le cas d'une opération, étiquettes ordinaires non remplies : les en-têtes
        réservés à certains hôtes (`hosts`) n'y sont attendus que s'il est l'un d'eux."""
        return urlparse(self.case_base(model.get("base"))).hostname

    def operation_base_path(self, raw: dict, base_path: str) -> str:
        own = self.operation_base(raw)
        return urlparse(own).path.rstrip("/") if own else base_path

    def fixed_path_params(self) -> dict[str, str]:
        """Paramètres de chemin fixés (`[paths.fixed]`, nom → segment littéral : version de
        l'API), jamais une entrée ; le segment obtenu peut être retiré par le chemin de
        l'adresse de base. Une étiquette de cette adresse (`{account_sid}` de Twilio, lot C9 a)
        est admise : le chemin de l'opération doit alors commencer par celui de l'adresse."""
        fixed = (self.settings.get("paths") or {}).get("fixed") or {}
        for name, value in fixed.items():
            label = isinstance(value, str) and re.fullmatch(r"\{[a-z][a-z0-9_]*\}", value) and value in urlparse(self.base).path.split("/")
            if not label and (not isinstance(value, str) or not re.fullmatch(r"[A-Za-z0-9._-]{1,64}", value)):
                raise GenerateError(f"[paths.fixed] {name} : segment littéral attendu")
        return dict(fixed)

    @functools.cached_property
    def path_prefix(self) -> list[str]:
        """Chemin de l'API sous l'adresse saisie (`[paths] prefix`, lot P1 : `/api/explore/v2.1` d'un
        portail Opendatasoft), posé devant chaque chemin de la description : la personne ne donne
        que l'adresse du site. Les noms viennent des chemins de la description, sans lui."""
        prefix = (self.settings.get("paths") or {}).get("prefix", "")
        if prefix and not (self.chosen_address and isinstance(prefix, str) and re.fullmatch(r"(/[A-Za-z0-9._-]*[A-Za-z0-9_-])+", prefix)):
            raise GenerateError("[paths] prefix : chemin littéral attendu (/api/v1), avec [connector] destination user_chosen")
        return prefix.split("/")[1:]

    def trailing_slash(self, operation: Operation) -> bool:
        """Barre oblique finale d'un chemin de la spécification gardée (`[paths] trailing_slash`,
        lot C2 : API de Django REST Framework, qui répond par une redirection sans elle) ;
        jamais pour un chemin sans segment."""
        keep = (self.settings.get("paths") or {}).get("trailing_slash", False)
        if not isinstance(keep, bool):
            raise GenerateError("[paths] trailing_slash : booléen attendu")
        return keep and operation.path.endswith("/") and bool(operation.segments)

    def service_of(self, operation: Operation) -> str:
        scoped = getattr(self, "scope_services", None)
        if scoped and operation.key in scoped:
            return scoped[operation.key]
        services = self.settings.get("services", {})
        for rule in services.get("prefix", []):
            if operation.path.startswith(rule["prefix"]):
                return rule["service"]
        # Opérations sans chemin propre (GraphQL : un seul chemin, aucune étiquette) : service
        # choisi par la première expression régulière qui trouve la clé (« query products »)
        for rule in services.get("pattern", []):
            if re.search(rule["pattern"], operation.key):
                return rule["service"]
        # Description en plusieurs fichiers (merge_openapi, HubSpot : une par API) : service choisi
        # par le nom du fichier source, sans son extension ([services.files])
        source = Path(str(operation.raw.get("x-lyxal-file") or "")).stem
        if source and source in services.get("files", {}):
            return services["files"][source]
        tag = operation.tags[0] if operation.tags else None
        if tag and tag in services.get("map", {}):
            return services["map"][tag]
        return snake(tag) if tag else services.get("default", "api")

    def names(self, operations: list[Operation]) -> dict[str, str]:
        table = dict(self.settings.get("names", {}))
        mode = self.settings.get("connector", {}).get("names_from") or self.spec.document.get("x-lyxal-names-from", "path")
        used = {v for k, v in table.items() if any(o.key == k for o in operations)}
        out = {}
        for operation in operations:
            if operation.key in table:
                out[operation.key] = table[operation.key]
                continue
            base = snake(operation.operation_id) if mode == "operation_id" and operation.operation_id else derived_name(operation.method, operation.segments)
            name, index = base, 2
            while name in used:
                # Chaque segment d'un nom commence par une lettre (is_snake) : _alt2, _alt3…
                name = f"{base[:57]}_alt{index}"
                index += 1
            if name != base:
                self.ctx.note("names", f"{operation.key} : nom {base} déjà pris, {name} retenu")
            used.add(name)
            out[operation.key] = name
        for key, name in out.items():
            if not is_snake(name):
                raise GenerateError(f"[names] {key} : {name} n'est pas un nom snake_case")
        if len(set(out.values())) != len(out):
            raise GenerateError("[names] : nom d'opération répété")
        return out

    def flatten_json_api(self, operation: Operation) -> None:
        """Corps JSON:API d'une seule ressource (`{ data: { type, id, attributes, relationships } }`,
        lot C7 septies) ramené à ses attributs et relations : une entrée par attribut et par
        relation, l'enveloppe étant écrite par le gabarit du corps. `type` est fixé quand la
        description lui donne une seule valeur (const, énumération d'une valeur, défaut), sinon il
        est une entrée ; `id` est lié au dernier segment du chemin d'un PATCH (JSON:API exige
        l'égalité), sinon il est une entrée. Tout autre document (liste de ressources, union,
        opérations atomiques, nom partagé par un attribut et une relation) garde son enveloppe.

        Un attribut ou une relation obligatoire ne l'est que si son conteneur l'est lui-même
        (`data.required`) : dans un conteneur facultatif, l'entrée est facultative et la contrainte
        (« fourni, il exige… ») est signalée, contrôlée par le fournisseur. Seule exception, les
        attributs obligatoires hors d'un `PATCH` : une création, un remplacement ou une suppression
        (étiquette `title` à retirer d'un événement de Livestorm) sans attributs n'a pas de sens, ou
        porterait sur plus que voulu, et des descriptions oublient d'exiger `attributes` ;
        l'obligation est gardée et signalée."""
        if not operation.json_api_body or operation.body_media != "application/json":
            return
        kept = f"{operation.key} : corps JSON:API gardé avec son enveloppe"
        if set(operation.body_schema.get("properties") or {}) != {"data"}:
            self.ctx.note("inputs", f"{kept} (autre forme que {{ data }})")
            return
        data = self.spec.flatten(operation.body_schema["properties"]["data"])[0]
        members = data.get("properties") or {}
        if data.get("type", "object") != "object" or "type" not in members or not set(members) <= {"type", "id", "attributes", "relationships"}:
            self.ctx.note("inputs", f"{kept} (liste, union ou membres hors de type, id, attributes, relationships)")
            return
        required = set(data.get("required") or [])
        properties: dict = {}
        wanted: list[str] = []
        shape: dict = {"type": None, "id": None, "containers": [], "optional": [], "members": {}}
        kind = self.spec.flatten(members["type"])[0]
        values = kind.get("enum") or ([kind["const"]] if "const" in kind else [])
        if len(values) == 1 or not values and isinstance(kind.get("default"), str):
            shape["type"] = values[0] if values else kind["default"]
        else:
            properties["type"], shape["members"]["type"] = members["type"], None
            wanted.append("type")
        last = operation.segments[-1] if operation.segments else ("lit", "")
        if "id" in members:
            if operation.method == "patch" and last[0] == "param":
                shape["id"] = last[1]
            else:
                properties["id"], shape["members"]["id"] = members["id"], None
                wanted += ["id"] if "id" in required else []
        for container in ("attributes", "relationships"):
            if container not in members:
                continue
            inner = self.spec.flatten(members[container])[0]
            if inner.get("type", "object") != "object" or not isinstance(inner.get("properties"), dict) or set(inner["properties"]) & set(properties):
                self.ctx.note("inputs", f"{kept} ({container} sans propriétés décrites, ou nom déjà pris)")
                return
            shape["containers"].append(container)
            for key, sub in inner["properties"].items():
                properties[key], shape["members"][key] = sub, container
            expected = [k for k in inner.get("required") or [] if k in inner["properties"]]
            if container in required:
                wanted += expected
            elif expected and container == "attributes" and operation.method != "patch":
                wanted += expected
                self.ctx.note("inputs", f"{operation.key} : attributes facultatif dans la description, attributs obligatoires gardés (écriture sans objet sinon) : {', '.join(expected)}")
            else:
                shape["optional"].append(container)
                if expected:
                    self.ctx.note("inputs", f"{operation.key} : {container} facultatif ; fourni, il exige {', '.join(expected)} (entrées facultatives, contrainte contrôlée par le fournisseur)")
        example = operation.body_example
        if isinstance(example, dict) and isinstance(example.get("data"), dict):
            source = example["data"]
            flat = {k: source[k] for k in ("type", "id") if k in source and k in properties}
            for container in shape["containers"]:
                flat.update({k: v for k, v in (source.get(container) or {}).items() if k in properties})
            operation.body_example = flat
        else:
            operation.body_example = None
        operation.body_schema = {"type": "object", "properties": properties, "required": wanted}
        operation.json_api = shape

    def form_texts(self, operation: Operation) -> None:
        """Listes et objets d'un formulaire donnés en un seul texte ([inputs] form_texts, lot C10 b,
        Mailgun : destinataires « a, b », étiquette unique, variables en JSON) : un champ de
        formulaire n'est envoyé qu'une fois. Un nom qui n'en désigne aucun arrête la génération."""
        names = (self.settings.get("inputs") or {}).get("form_texts") or []
        if not isinstance(names, list) or not all(isinstance(n, str) and n for n in names):
            raise GenerateError("[inputs] form_texts : liste de noms de champs attendue")
        if operation.body_media != "application/x-www-form-urlencoded" or not isinstance(operation.body_schema.get("properties"), dict):
            return
        properties = dict(operation.body_schema["properties"])
        example = dict(operation.body_example) if isinstance(operation.body_example, dict) else operation.body_example
        for name in names:
            node = self.spec.resolve(properties[name]) if name in properties else {}
            if node.get("type") not in ("array", "object") and "properties" not in node:
                continue
            properties[name] = {"type": "string", **({"description": node["description"]} if node.get("description") else {})}
            value = example.get(name) if isinstance(example, dict) else None
            if isinstance(value, list):
                example[name] = ", ".join(str(v) for v in value)
            elif isinstance(value, dict):
                example[name] = json.dumps(value, ensure_ascii=False, sort_keys=True)
            self.spec.form_texts_used.add(name)
            self.ctx.note("inputs", f"{operation.key} : {name} donné en un seul texte (réglages [inputs] form_texts)")
        operation.body_schema = {**operation.body_schema, "properties": {
            name: self.form_member_texts(node, names, operation.key, name) for name, node in properties.items()}}
        operation.body_example = example

    def form_member_texts(self, schema: dict, names: list[str], key: str, path: str) -> dict:
        """Membres d'un objet de formulaire que `[inputs] form_texts` nomme et que le formulaire ne
        sait pas écrire (objet à clés libres, liste d'objets ou de listes : Chargebee les attend en
        texte JSON) : un texte, ou une liste de textes quand le membre est une colonne (une valeur
        JSON par ligne). Une liste de valeurs simples est gardée."""
        node = self.spec.resolve(schema)
        members = node.get("properties")
        if not isinstance(members, dict):
            return schema
        out = {}
        for name, member in members.items():
            flat = self.spec.resolve(member)
            items = self.spec.resolve(flat.get("items")) if isinstance(flat.get("items"), dict) else {}
            label = {"description": flat["description"]} if flat.get("description") else {}
            if name in names and flat.get("type") == "array" and (items.get("type") in ("array", "object")):
                out[name] = {"type": "array", "items": {"type": "string"}, **label}
            elif name in names and (flat.get("type") == "object" and not flat.get("properties")
                                    or flat.get("type") == "array" and not items.get("type")):
                out[name] = {"type": "string", **label}
            else:
                out[name] = self.form_member_texts(member, names, key, f"{path}.{name}")
                continue
            self.spec.form_texts_used.add(name)
            self.ctx.note("inputs", f"{key} : {path}.{name} donné en texte JSON (réglages [inputs] form_texts)")
        return {**node, "properties": out}

    def single_root(self, operation: Operation) -> None:
        """Corps JSON qui est une liste d'objets, ramené à un seul élément ([inputs] single_root =
        true, lot P9, Beds24 : `[ { … } ]` dont le résultat est rendu par élément) : les entrées
        sont les propriétés de l'élément, le gabarit du corps écrit la liste, et le refus de
        l'élément se lit par success_code (`/0/success`). Jamais utilisé : la génération s'arrête."""
        wanted = (self.settings.get("inputs") or {}).get("single_root", False)
        if not isinstance(wanted, bool):
            raise GenerateError("[inputs] single_root : true ou false attendu")
        if not wanted or operation.body_media != "application/json" or operation.body_schema.get("type") != "array":
            return
        item = self.spec.flatten(operation.body_schema.get("items") or {})[0]
        if not item.get("properties"):
            return
        example = operation.body_example
        operation.body_schema = {**item, "type": "object"}
        operation.body_example = example[0] if isinstance(example, list) and example else None
        operation.single_root = self.single_root_used = True
        self.ctx.note("inputs", f"{operation.key} : liste ramenée à un seul élément par appel (réglages [inputs] single_root)")

    def single_items(self, operation: Operation) -> None:
        """Listes d'un corps JSON ramenées à un seul élément ([inputs] single_items = ["data"], lot
        C10 b, Zoho CRM : écritures `{ data: [ … ] }` dont le statut est rendu par élément) :
        l'entrée est l'élément, le gabarit du corps écrit la liste. Un appel porte ainsi un seul
        élément, dont le refus se lit par success_code (`/data/0/code`) : jamais une réussite
        annoncée pour un lot à moitié refusé. Un nom jamais rencontré arrête la génération."""
        names = (self.settings.get("inputs") or {}).get("single_items") or []
        if not isinstance(names, list) or not all(isinstance(n, str) and n for n in names):
            raise GenerateError("[inputs] single_items : liste de noms de propriétés attendue")
        if operation.body_media != "application/json" or not isinstance(operation.body_schema.get("properties"), dict):
            return
        properties = dict(operation.body_schema["properties"])
        example = dict(operation.body_example) if isinstance(operation.body_example, dict) else operation.body_example
        for name in names:
            node = self.spec.flatten(properties[name])[0] if name in properties else {}
            if node.get("type") != "array" or not isinstance(node.get("items"), dict):
                continue
            properties[name] = node["items"]
            if isinstance(example, dict) and isinstance(example.get(name), list):
                example[name] = example[name][0] if example[name] else {}
            operation.single_items.add(name)
            self.single_items_used.add(name)
            self.ctx.note("inputs", f"{operation.key} : {name}, un seul élément par appel (réglages [inputs] single_items)")
        if operation.single_items:
            # Élément exigé : une liste vide ne serait qu'un appel sans objet
            required = list(operation.body_schema.get("required") or [])
            operation.body_schema = {**operation.body_schema, "properties": properties,
                                     "required": required + sorted(operation.single_items - set(required))}
            operation.body_example = example

    def omit_body_properties(self, operation: Operation) -> None:
        """Propriétés du corps jamais reprises pour une opération
        ([inputs.body_omitted], lot C7 sexies, lemlist : `"MÉTHODE /chemin" = ["propriété"]` —
        adresse de rappel qu'une étape de séquence ferait appeler par le fournisseur ; propriété
        d'un objet du corps écrite « objet/propriété », lot C8 b, Zoom : mot de passe) : retirées
        du schéma lu et de l'exemple, sans toucher au schéma partagé de la spécification. Une
        opération sans corps objet, une propriété absente ou exigée arrêtent la génération."""
        omitted = ((self.settings.get("inputs") or {}).get("body_omitted") or {}).get(operation.key)
        if omitted is None:
            return
        where = f"[inputs.body_omitted] {operation.key}"
        if not isinstance(omitted, list) or not omitted or not all(isinstance(n, str) and n for n in omitted):
            raise GenerateError(f"{where} : liste de noms de propriétés attendue")
        if not operation.body_media or not isinstance(operation.body_schema.get("properties"), dict):
            raise GenerateError(f"{where} : opération sans corps objet décrit")
        # Propriété redécrite par `[inputs.added]` : elle remplace celle de la spécification, exigence
        # comprise (moyen de paiement réduit à un identifiant durable de Square, lot P3)
        replaced = set((((self.settings.get("inputs") or {}).get("added") or {}).get(operation.key)) or {})
        operation.body_schema = self.omit_properties(operation.body_schema, [n.split("/") for n in omitted], where, replaced)
        operation.body_example = omit_example(operation.body_example, [n.split("/") for n in omitted])
        fixed = ((self.settings.get("inputs") or {}).get("fixed") or {}).get(operation.key)
        if not operation.body_schema["properties"] and not replaced and not fixed:
            # Tout le corps est écarté : requête sans corps, jamais une entrée `body` libre
            operation.body_media, operation.body_schema, operation.body_example = None, {}, None
        self.body_omitted_used.add(operation.key)
        self.ctx.note("inputs", f"{operation.key} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : {', '.join(sorted(omitted))}")

    def omit_properties(self, schema: dict, paths: list[list[str]], where: str, replaced: set[str] = frozenset()) -> dict:
        """Copie du schéma d'objet sans les propriétés désignées (chemins de noms) : une propriété
        absente, ou exigée et sans remplaçante (`replaced`), ou un objet parent sans propriétés
        décrites, arrêtent la génération."""
        properties = dict(schema["properties"])
        names = {path[0] for path in paths}
        missing = sorted(names - set(properties))
        if missing:
            raise GenerateError(f"{where} : propriétés absentes du corps : {', '.join(missing)}")
        whole = {path[0] for path in paths if len(path) == 1}
        # Un secret n'est jamais une entrée, même exigé par la description (HubSpot : mot de passe
        # d'une page, comme toutes ses propriétés) ; une opération qui ne sert à rien sans lui est exclue
        # non plus qu'un membre fixe du corps ([inputs.fixed."*"]) répété à tort dans un élément
        # (« Client » de Mews)
        set_by_us = set(((self.settings.get("inputs") or {}).get("fixed") or {}).get("*") or {})
        required = sorted(n for n in (whole - replaced - set_by_us) & set(schema.get("required") or []) if not secret_names.secret_name(n))
        if required:
            raise GenerateError(f"{where} : propriétés exigées par la spécification : {', '.join(required)}")
        for name in names - whole:
            # Objet, liste d'objets (la propriété est retirée de chaque élément), ou formes
            # réunies par [inputs] merge_alternatives = "all" (lot C9 a, Zendesk)
            child = self.spec.resolve(properties[name])
            items = child.get("items") if child.get("type") == "array" else None
            described = self.spec.resolve(items) if isinstance(items, dict) else child
            if not isinstance(described.get("properties"), dict):
                described = self.spec.flatten(described)[0]
            if not isinstance(described.get("properties"), dict):
                raise GenerateError(f"{where} : {name} : objet sans propriétés décrites")
            # Objet fermé : la propriété retirée ne passe pas non plus comme clé inconnue
            described = {**self.omit_properties(described, [path[1:] for path in paths if path[0] == name], where),
                         "additionalProperties": False}
            properties[name] = {**child, "items": described} if isinstance(items, dict) else described
        return {**schema, "properties": {k: v for k, v in properties.items() if k not in whole}}

    def input_names(self, operation: Operation) -> dict[tuple[str, str], str]:
        names: dict[tuple[str, str], str] = {}
        taken: set[str] = set()
        # Paramètre écarté d'une seule opération ([inputs] query_omitted "<opération>:<nom>") : son
        # nom reste libre pour la propriété du corps qui le remplace
        own = self.names_by_key.get(operation.key)
        omitted = set((self.settings.get("inputs") or {}).get("query_omitted", []))
        entries = [(p.get("in"), p.get("name")) for p in operation.parameters if p.get("in") in ("path", "query", "header")
                   and not (p.get("in") == "query" and f"{own}:{p.get('name')}" in omitted)]
        if operation.graphql:
            # Variables GraphQL : une entrée par argument du champ racine
            entries += [("body", k) for k in operation.body_schema.get("properties") or {}]
        elif operation.body_media and operation.body_schema.get("type", "object") == "object" and operation.body_schema.get("properties"):
            kept = self.keep_marked.get(operation.key, {})
            entries += [("body", k) for k, v in operation.body_schema["properties"].items() if k in kept or not self.spec.skipped(v)]
            entries += [("body", f"{nav}@odata.bind") for nav in self.odata_bind.get(operation.key, {})]
        elif operation.body_media:
            entries.append(("body", None))
        for where, name in entries:
            # Filtres d'intervalle dont le nom se termine par le signe (`DateSent<`, `DateSent>` de
            # Twilio, lot C9 a) : `_before` et `_after`
            suffix = {"<": "_before", ">": "_after"}.get(str(name)[-1:], "") if name else ""
            field = snake(name) + suffix if name else "body"
            if field in taken:
                field = snake(f"{where}_{name}") + suffix
            if field in taken:
                raise GenerateError(f"{operation.key} : le paramètre « {name} » donnerait la même entrée {field} qu'un autre "
                                    "(les deux recevraient la même valeur)")
            taken.add(field)
            names[(where, name)] = field
        return names

    def output(self, name: str, operation: Operation) -> dict | None:
        overrides = self.settings.get("output", {}).get("operations", {})
        if name in overrides:
            return overrides[name] or None
        if operation.graphql:
            return dict(operation.graphql["output"])
        schema = operation.response_schema
        plain = plain_segments(operation.segments)
        ends_param = bool(plain) and plain[-1][0] == "param"
        if operation.effect != "read" or ends_param or schema.get("type") == "array":
            return None
        properties = {k: self.spec.flatten(v)[0] for k, v in (schema.get("properties") or {}).items()}
        arrays = [k for k, v in properties.items() if v.get("type") == "array"]
        if not arrays:
            return None
        list_keys = self.settings.get("output", {}).get("list_keys")
        if list_keys is not None:
            # Clés des réponses de collection déclarées ([output] list_keys : « value » de
            # Microsoft Graph) : seules projetées ; une ressource unique (lecteur, plan, profil)
            # dont une propriété est une liste rend tout le corps
            if not isinstance(list_keys, list) or not list_keys or not all(isinstance(k, str) and k for k in list_keys):
                raise GenerateError("[output] list_keys : liste de noms de propriétés attendue")
            chosen = next((k for k in list_keys if k in arrays), None)
            if chosen is None:
                return None
        else:
            chosen = next((k for k in ("data", "items", "results", "value", "records", "entries") if k in arrays), None)
        if chosen is None and len(arrays) == 1:
            chosen = arrays[0]
        if chosen is None:
            return None
        self.listed_properties[name] = (chosen, properties)
        literal = [s for kind, s in plain if kind == "lit"]
        # Route RPC (Stone) : le dernier segment est un verbe, la clé est le champ de la liste
        key = snake(re.sub(r"\.json$", "", literal[-1])) if literal and not operation.rpc else snake(chosen)
        return {"pointer": "/" + chosen.replace("~", "~0").replace("/", "~1"), "key": key}

    def enveloped(self, chosen: str, properties: dict[str, dict]) -> tuple[bool, list[str]]:
        """Vrai si la réponse n'est que l'enveloppe de la liste `chosen` : toutes ses autres
        propriétés sont des métadonnées de page, de compte ou de réussite (ENVELOPE_*), ou nommées
        par `[output] envelope`. Sinon, les propriétés que la réduction ferait perdre."""
        declared = self.settings.get("output", {}).get("envelope", [])
        if not isinstance(declared, list) or not all(isinstance(k, str) and k for k in declared):
            raise GenerateError("[output] envelope : liste de noms de propriétés attendue")

        def metadata(name: str, schema: dict) -> bool:
            if name in declared or name.startswith("@odata."):
                return True
            plain = snake(name.lstrip("_"))
            kind = schema.get("type")
            values = {str(v).lower() for v in schema.get("enum") or ([schema["const"]] if "const" in schema else [])}
            if plain in ENVELOPE_CONTAINERS:
                return True
            if kind in ("object", "array") or schema.get("properties"):
                return False
            if plain in ENVELOPE_PAGE or plain in ENVELOPE_COUNTS or ENVELOPE_COUNT_PATTERN.match(plain):
                return True
            if plain in ("ok", "success") and kind == "boolean":
                return True
            if plain in ("result", "status") and values and values <= ENVELOPE_OUTCOMES:
                return True
            if plain in ("kind", "etag"):
                return True
            if plain == "type":
                # Collection GeoJSON { type: "FeatureCollection", features: […] }
                return chosen == "features"
            if plain in ("object", "url"):
                # Liste de Stripe { object: "list", url, has_more, data }
                return [str(v) for v in (properties.get("object") or {}).get("enum") or []] == ["list"]
            return False

        lost = sorted(k for k, v in properties.items() if k != chosen and not metadata(k, v))
        return not lost, lost

    def shape(self, name: str, operation: Operation, inputs: dict) -> tuple[dict | None, dict | None]:
        """Sortie et pagination d'une opération (lot F3). La sortie trouvée par `output` n'est
        gardée que si elle est désignée (réglages, `list_keys`, GraphQL), si l'opération est paginée
        d'après sa propre description, ou si la réponse n'est que l'enveloppe de la liste ; sinon la
        réponse est rendue entière : une ressource unique dont une propriété est une liste."""
        output = self.output(name, operation)
        found = self.listed_properties.get(name)
        if output is None or found is None or self.settings.get("output", {}).get("list_keys") is not None:
            return output, self.pagination(name, operation, inputs, output)
        if operation.json_api_response and ("included" in found[1] or any(p.get("name") == "include" for p in operation.params("query"))):
            # Ressources liées d'un document JSON:API (membre `included` décrit, ou demandé par le
            # paramètre `include` ; lot C7 septies) : la réponse est rendue entière, la liste
            # restant comptée dans /data par la pagination
            pagination = self.pagination(name, operation, inputs, output)
            if pagination and (pagination["style"] in ("offset_limit", "page_number") or pagination.get("stop_on_empty") or pagination.get("increasing")):
                pagination.setdefault("items", output["pointer"])
            return None, pagination
        whole, lost = self.enveloped(*found)
        if whole:
            return output, self.pagination(name, operation, inputs, output)
        pagination = self.pagination(name, operation, inputs, output, quiet=True)
        if pagination and self.pagination_described(name, operation, pagination, found[1]):
            return output, pagination
        self.ctx.note("output", f"{name} : réponse entière ({', '.join(lost[:6])}{'…' if len(lost) > 6 else ''} à côté de {found[0]})")
        return None, self.pagination(name, operation, inputs, None)

    def pagination_described(self, name: str, operation: Operation, pagination: dict, properties: dict) -> bool:
        """Vrai si la description de l'opération (ou ses réglages propres) dit la pagination : un
        style commun à toutes les listes ([pagination] default : next_url, link_header) ne prouve
        rien par lui-même."""
        if name in self.settings.get("pagination", {}).get("operations", {}):
            return True
        if pagination["style"] == "next_url":
            return pagination["next"].split("/")[1].replace("~1", "/").replace("~0", "~") in properties
        if pagination["style"] == "link_header":
            return "link" in {h.lower() for h in (operation.response.get("headers") or {})}
        return True

    def check_listed(self, name: str, operation: Operation, pagination: dict | None, output: dict | None) -> None:
        """Une pagination par rang (`offset_limit`, `page_number`) ou arrêtée par une page vide
        (`stop_on_empty`) compte les éléments de la page : sans liste désignée, la page suivante ne
        serait jamais demandée, sans erreur. Les opérations en défaut arrêtent la génération."""
        if not pagination or not (pagination["style"] in ("offset_limit", "page_number") or pagination.get("stop_on_empty") or pagination.get("increasing")):
            return
        if pagination.get("items") is not None or (output or {}).get("pointer") is not None:
            return
        schema = operation.response_schema
        if schema.get("type") == "array":
            return
        if not schema.get("type") and not schema.get("properties"):
            # Réponse non décrite : l'exemple de la description fait foi
            for media in (operation.response.get("content") or {}).values():
                examples = [media["example"]] if "example" in media else \
                    [self.spec.resolve(e).get("value") for e in (media.get("examples") or {}).values()]
                if examples and all(isinstance(e, list) for e in examples):
                    return
        self.unlisted.append(f"{name} ({pagination['style']} ; réponse : {', '.join(sorted(schema.get('properties') or {})) or schema.get('type') or 'non décrite'})")

    @staticmethod
    def checked_patterns(patterns, table: str) -> dict[str, str]:
        """Motifs des réglages : ancrés (la règle regex de lyxal_core cherche le motif dans la
        valeur), compilés, sans anticipation ni référence arrière (refusées par SurrealDB)."""
        if not isinstance(patterns, dict) or not all(isinstance(k, str) and k and isinstance(v, str) for k, v in patterns.items()):
            raise GenerateError(f"{table} : {{ <paramètre> = \"^<motif>$\" }} attendu")
        for name, motif in patterns.items():
            if not (motif.startswith("^") and motif.endswith("$") and not motif.endswith("\\$")):
                raise GenerateError(f"{table} {name} : motif ancré ^…$ attendu")
            if re.search(r"\(\?[=!<]|\\[1-9]|\\k<", motif):
                raise GenerateError(f"{table} {name} : anticipation ou référence arrière refusées par SurrealDB")
            try:
                re.compile(motif)
            except re.error as error:
                raise GenerateError(f"{table} {name} : motif invalide ({error})") from None
        return patterns

    def pagination(self, name: str, operation: Operation, inputs: dict, output: dict | None, quiet: bool = False) -> dict | None:
        settings = self.settings.get("pagination", {})
        if name in settings.get("operations", {}):
            found = dict(settings["operations"][name])
            return None if found.get("style") == "none" else found
        if operation.graphql:
            return dict(operation.graphql["pagination"]) if operation.graphql.get("pagination") else None
        if operation.pagination_hint:
            found = {k: v for k, v in operation.pagination_hint.items() if k != "operation_key"}
            if "operation_key" in operation.pagination_hint:
                target = self.names_by_key.get(operation.pagination_hint["operation_key"])
                if target is None:
                    self.ctx.note("pagination", f"{name} : opération de suite {operation.pagination_hint['operation_key']} exclue (none)")
                    return None
                found["operation"] = target
            return found
        if operation.effect != "read":
            return None
        query = {p.get("name"): p for p in operation.params("query")}
        default = settings.get("default")
        if default and (default.get("param") in query or default.get("style") in ("next_url", "link_header")) and output is not None:
            return dict(default)
        schema = operation.response_schema
        properties = {k: self.spec.flatten(v)[0] for k, v in (schema.get("properties") or {}).items()}
        has_more = next((f"/{k}" for k in ("has_more", "hasMore", "has_next", "hasNext") if properties.get(k, {}).get("type") == "boolean"), None)

        def nested(*names: str) -> str | None:
            for k in names:
                if k in properties and properties[k].get("type") in ("string", "integer"):
                    return f"/{k}"
            for container in ("meta", "pagination", "paging", "response_metadata", "cursor", "page_info", "pageInfo"):
                inner = (properties.get(container) or {}).get("properties") or {}
                for k in names:
                    if k in inner and self.spec.flatten(inner[k])[0].get("type") in ("string", "integer"):
                        return f"/{container}/{k}"
            return None

        def with_more(found: dict) -> dict:
            if has_more:
                found["has_more"] = has_more
            return found

        for param in ("pageToken", "page_token"):
            if param in query:
                # pageToken seul : tabledata.list de BigQuery (lot F6)
                next_ptr = nested("nextPageToken", "next_page_token", "pageToken")
                if next_ptr:
                    return with_more({"style": "page_token", "param": param, "next": next_ptr})
        for param in ("starting_after", "cursor", "after", "next_cursor", "page_cursor", "continuation"):
            if param in query:
                next_ptr = nested("next_cursor", "nextCursor", "cursor", "next", "after", "end_cursor", "endCursor")
                if next_ptr is None and param == "starting_after" and output and has_more:
                    items = self.spec.flatten((properties.get(output["pointer"][1:]) or {}).get("items", {}))[0]
                    if "id" in (items.get("properties") or {}):
                        next_ptr = output["pointer"] + "/-1/id"
                if next_ptr:
                    return with_more({"style": "cursor_param", "param": param, "next": next_ptr})
        for k in ("@odata.nextLink", "next", "next_url", "nextLink", "next_page_url"):
            if k in properties and properties[k].get("type") == "string" and (k.startswith("@") or properties[k].get("format") in ("uri", "url") or k != "next"):
                return {"style": "next_url", "next": "/" + k.replace("~", "~0").replace("/", "~1")}
        headers = {h.lower() for h in (operation.response.get("headers") or {})}
        if "link" in headers:
            return {"style": "link_header"}
        size_names = ("limit", "per_page", "page_size", "pageSize", "size", "count")
        if "offset" in query:
            size = next((s for s in size_names if s in query), None)
            if size:
                return with_more({"style": "offset_limit", "param": "offset", "size": f"input.{inputs[('query', size)]}"})
        if "page" in query:
            size = next((s for s in size_names if s in query), None)
            if size:
                return with_more({"style": "page_number", "param": "page", "size": f"input.{inputs[('query', size)]}"})
        if output is not None and not quiet:
            self.ctx.note("pagination", f"{name} : liste sans pagination reconnue (none)")
        return None

    def errors(self, name: str, operation: Operation) -> dict:
        settings = self.settings.get("errors", {})
        if name in settings.get("operations", {}):
            return dict(settings["operations"][name])
        if settings.get("style"):
            return {k: v for k, v in settings.items() if k in ("style", "code", "user_errors", "success")}
        if operation.errors_hint:
            return dict(operation.errors_hint)
        if self.spec.document.get("x-lyxal-errors"):
            return dict(self.spec.document["x-lyxal-errors"])
        schema = operation.error_schema
        properties = {k: self.spec.flatten(v)[0] for k, v in (schema.get("properties") or {}).items()}
        error = properties.get("error", {})
        inner = error.get("properties") or {}
        if properties.get("ok", {}).get("type") == "boolean" and error.get("type") == "string":
            return {"style": "slack_ok"}
        if error.get("type") == "object" or inner:
            if "errors" in inner or "status" in inner:
                return {"style": "google"}
            if "innerError" in inner or "innererror" in inner:
                return {"style": "graph"}
            if "code" in inner:
                return {"style": "json_pointer", "code": "/error/code"}
        for key in ("code", "error_code", "errorCode"):
            if key in properties:
                return {"style": "json_pointer", "code": f"/{key}"}
        self.ctx.note("errors", f"{name} : aucune forme d'erreur reconnue (http_status)")
        return {"style": "http_status"}

    def integer_schema(self, name: str, source: dict) -> dict:
        """Schéma entier d'un paramètre de requête déclaré en texte ([inputs] integers)."""
        schema: dict = {"type": "integer"}
        # Bornes portées par le schéma texte de la spécification (minimum et maximum de l'Insee)
        for key in ("minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"):
            value = source.get(key)
            if isinstance(value, (int, float)) and not isinstance(value, bool):
                schema[key] = value
        configured = self.integer_bounds.get(name, {})
        if "minimum" not in schema and "exclusiveMinimum" not in schema:
            schema["minimum"] = configured.get("minimum", 1)
        if "maximum" not in schema and "exclusiveMaximum" not in schema and "maximum" in configured:
            schema["maximum"] = configured["maximum"]
        return schema

    def fixed_headers(self) -> dict[str, str]:
        """En-têtes littéraux ajoutés à chaque opération (`[headers]` : version de l'API, type
        accepté), noms en minuscules ; jamais un en-tête réservé au transport ni une liaison."""
        fixed: dict[str, str] = {}
        for name, value in sorted((self.settings.get("headers") or {}).items()):
            lower = str(name).lower()
            if lower in RESERVED_HEADERS - {"accept"} or not re.fullmatch(r"[a-z0-9-]{1,64}", lower):
                raise GenerateError(f"[headers] {name} : en-tête réservé ou nom refusé")
            if not isinstance(value, str) or not value or re.match(r"(input|config|account|page)\.", value):
                raise GenerateError(f"[headers] {name} : texte littéral attendu")
            fixed[lower] = value
        return fixed

    def form_object_query(self, parameter: dict, flat: dict, where_label: str, fields: dict, query: dict, model: dict) -> None:
        """Paramètre de requête objet de style `form` éclaté ([inputs] form_objects) : une entrée et
        un paramètre de requête par membre simple déclaré, au nom du membre (`GEO=DEP-44`)."""
        original = parameter["name"]
        for member, sub in (flat.get("properties") or {}).items():
            sub_flat = self.spec.flatten(sub)[0]
            if sub_flat.get("type") in ("object", "array", None) or "properties" in sub_flat:
                self.ctx.note("inputs", f"{where_label} : membre {member} de l'objet {original} non simple non repris")
                continue
            name = snake(member)
            if name in fields or member in query:
                self.ctx.note("inputs", f"{where_label} : entrée {name} déjà prise, membre {member} de l'objet {original} non repris")
                continue
            steps, nullable = pipeline(self.ctx, sub, member, f"{where_label}.{name}")
            entry = {"pipeline": steps}
            if nullable:
                entry["nullable"] = True
            fields[name] = entry
            query[member] = f"input.{name}"
            model["query"][member] = name
        self.ctx.note("inputs", f"{where_label} : objet {original} éclaté en paramètres de requête (réglages [inputs] form_objects)")

    def deep_query(self, parameter: dict, field_name: str, where_label: str, fields: dict, query: dict, model: dict, omitted: set[str]) -> None:
        """Paramètre de requête `deepObject` en clés à crochets ([inputs] deep_object) : liste de
        valeurs simples en `nom[]` (paramètre répété), objet en `nom[membre]` (une entrée
        `<nom>_<membre>` par membre simple ; membre objet non repris), forme simple d'une union
        `anyOf` / `oneOf` en `nom` ; membres de `omitted` (`nom[membre]`, [inputs] query_omitted) écartés."""
        original = parameter["name"]
        schema = self.spec.resolve(parameter.get("schema") or {})
        branches = schema.get("anyOf") or schema.get("oneOf") or [schema]
        simple_taken = False
        for branch in branches:
            flat, _, _ = self.spec.flatten(branch)
            kind = flat.get("type") or ("object" if "properties" in flat else None)
            if kind == "object":
                for member, sub in (flat.get("properties") or {}).items():
                    if f"{original}[{member}]" in omitted:
                        self.ctx.note("inputs", f"{where_label} : {original}[{member}] non repris (réglages [inputs] query_omitted)")
                        continue
                    sub_flat = self.spec.flatten(sub)[0]
                    if sub_flat.get("type") in ("object", None) or "properties" in sub_flat or sub_flat.get("type") == "array":
                        self.ctx.note("inputs", f"{where_label} : membre {original}[{member}] non simple non repris")
                        continue
                    name = snake(f"{original}_{member}")
                    if name in fields:
                        self.ctx.note("inputs", f"{where_label} : entrée {name} déjà prise, {original}[{member}] non repris")
                        continue
                    steps, nullable = pipeline(self.ctx, sub, member, f"{where_label}.{name}")
                    entry = {"pipeline": steps}
                    if nullable:
                        entry["nullable"] = True
                    fields[name] = entry
                    query[f"{original}[{member}]"] = f"input.{name}"
                    model["query"][f"{original}[{member}]"] = name
                continue
            if simple_taken or field_name in fields:
                self.ctx.note("inputs", f"{where_label} : {original}, autre forme simple non reprise")
                continue
            simple_taken = True
            if kind == "array":
                items = self.spec.flatten(flat.get("items") or {})[0]
                if items.get("type") in ("object", None) or "properties" in items:
                    self.ctx.note("inputs", f"{where_label} : liste d'objets {original} non reprise")
                    continue
                key = f"{original}[]"
            else:
                key = original
            steps, nullable = pipeline(self.ctx, branch, original, f"{where_label}.{field_name}")
            entry = {"pipeline": steps}
            if parameter.get("required") and len(branches) == 1:
                entry["required"] = True
            if nullable:
                entry["nullable"] = True
            fields[field_name] = entry
            query[key] = f"input.{field_name}"
            model["query"][key] = field_name

    def unauthenticated(self, operation: Operation) -> bool:
        """Opération déclarée sans authentification (security: [] sur elle ou sur la description)."""
        security = operation.security if operation.security is not None else self.spec.document.get("security")
        return security == []

    def chosen_scope(self, operation: Operation, scopes: list[str]) -> str:
        """Portée exigée d'une méthode Discovery dont les portées sont des alternatives (une seule
        suffit chez Google ; `[discovery] scopes = "one"`) : la première de `[discovery]
        scope_order` (de la plus étroite à la plus large) qu'accepte la méthode ; à défaut, hors
        cloud-platform, une portée de lecture pour une lecture, sinon la première."""
        order = list((self.settings.get("discovery") or {}).get("scope_order") or [])
        if operation.media in ("download", "content"):
            # Contenu d'un fichier : une portée des seules métadonnées (drive.metadata.readonly)
            # ne le donne pas, même si la méthode de métadonnées l'accepte
            scopes = [s for s in scopes if not re.search(r"\.metadata(\.readonly)?$", s)] or scopes
        for wanted in order:
            for scope in scopes:
                if scope == wanted or scope.endswith("/" + wanted):
                    return scope
        others = [s for s in scopes if not re.search(r"/auth/cloud-platform(\.read-only)?$", s)] or scopes
        if operation.effect == "read":
            readonly = [s for s in others if re.search(r"\.(readonly|read-only|read)$", s)]
            if readonly:
                return readonly[0]
        return others[0]

    def scopes(self, operation: Operation, oauth_schemes: set[str]) -> list[str]:
        if getattr(operation, "raw", {}).get("x-lyxal-scope-alternatives") and operation.key not in self.settings.get("scopes", {}):
            listed = [s for r in operation.security or [] for scopes in r.values() for s in scopes]
            if listed:
                chosen = self.chosen_scope(operation, listed)
                self.required_scopes.add(chosen)
                self.alternative_scopes.update(listed)
                if len(listed) > 1:
                    self.ctx.note("scopes", "portées de Discovery lues comme des alternatives (une seule suffit) : une portée exigée par méthode, la première de [discovery] scope_order qu'elle accepte (sinon une portée de lecture pour une lecture, hors cloud-platform), les autres offertes à l'autorisation (offered_scopes)")
                return [chosen]
        security = operation.security if operation.security is not None else self.spec.document.get("security", [])
        # Exigences alternatives (plusieurs objets de security, une seule suffit) : seules les
        # portées communes à toutes sont exigées (le contrôle de lyxal_connect exige chaque
        # portée déclarée). Une exigence unique : toutes ses portées.
        alternatives = [[s for scheme, scopes in r.items() if scheme in oauth_schemes for s in scopes]
                        for r in security or [] if any(scheme in oauth_schemes for scheme in r)]
        # Portées d'une même exigence données comme des alternatives par le fournisseur
        # ([scopes_any] = true, Pennylane : « x:readonly » ou « x:all ») : une alternative par portée
        if self.settings.get("scopes_any") and len(alternatives) == 1 and len(alternatives[0]) > 1:
            alternatives = [[s] for s in alternatives[0]]
        found: list[str] = []
        for scope in alternatives[0] if alternatives else []:
            if scope not in found and all(scope in other for other in alternatives[1:]):
                found.append(scope)
        if len(alternatives) > 1 and len(found) < len(set(alternatives[0])):
            self.ctx.note("scopes", f"{operation.key} : {len(alternatives)} exigences alternatives, portées communes seules exigées")
        overrides = self.settings.get("scopes", {})
        if not alternatives and self.permissions is not None and operation.key not in overrides:
            # Description sans exigence (Microsoft Graph) : permission déléguée de moindre
            # privilège lue dans la table ([permissions]) exigée ; les autres permissions
            # déléguées du chemin (plus larges) et celles qu'il exige en plus (AlsoRequires)
            # offertes à l'autorisation
            how, entries = self.permissions.lookup(operation.method.upper(), operation.path)
            self.permission_counts[how] = self.permission_counts.get(how, 0) + 1
            least = self.permissions.least(entries)
            if least:
                found = [least]
                alternatives = [[e[0] for e in entries] + [s for e in entries for s in e[2].get("AlsoRequires", [])]]
        required = list(overrides.get(operation.key, found))
        self.required_scopes.update(required)
        self.alternative_scopes.update(s for alternative in alternatives for s in alternative)
        return required

    def offered_scopes(self, entries: list[dict]) -> list[dict]:
        """Moyens OAuth complétés des portées offertes à l'autorisation (`offered_scopes`) :
        portées des exigences alternatives qu'aucune opération n'exige (une opération à
        exigences alternatives n'exige que leurs portées communes), sans celles demandées par
        défaut. Sans elles, une portée qui ne figure que dans une alternative ne pourrait pas être
        demandée (`fn::connect_oauth_begin` refuse une portée inconnue du connecteur)."""
        extra = sorted(self.alternative_scopes - self.required_scopes)
        out = []
        for entry in entries:
            offered = [s for s in extra if s not in (entry.get("default_scopes") or [])]
            if entry.get("kind") in OAUTH_SCOPED and offered and "offered_scopes" not in entry:
                if self.permissions is not None and entry.get("kind") == "oauth2_client_credentials":
                    # Connexion d'application (portée .default) : les permissions déléguées de la
                    # table ne s'y demandent pas
                    out.append(entry)
                    continue
                if len(offered) > MAX_OFFERED_SCOPES:
                    raise GenerateError(f"moyen {entry['kind']} : {len(offered)} portées offertes, {MAX_OFFERED_SCOPES} au plus")
                entry = {**entry, "offered_scopes": offered}
                self.ctx.note("scopes", f"moyen {entry['kind']} : {len(offered)} portées offertes à l'autorisation (offered_scopes), exigées par aucune opération")
            out.append(entry)
        return out

    def declare(self, name: str, operation: Operation, service: str, oauth_schemes: set[str], secret_header: str | None) -> tuple[dict, dict]:
        """Déclaration d'une opération et son modèle (champs d'entrée, liaisons) pour les cas."""
        where_label = name
        body_format = self.body_format(name, operation)
        inputs = self.input_names(operation)
        fields: dict = {}
        http: dict = {"method": operation.method.upper()}
        own_base = self.operation_base(operation.raw)
        if own_base:
            http["base_url"] = own_base
        http["path"] = list(self.path_prefix)
        before: list[str] = []
        for kind, text in operation.segments:
            if kind == "prefix":
                before = [text]
                continue
            if kind == "suffix":
                # Texte collé autour du paramètre précédent : segment composé
                parts = [*before, http["path"][-1], *([text] if text else [])]
                http["path"][-1] = {"join": parts}
                before = []
                continue
            if kind == "lit" and re.search(r"[{}]", text):
                raise GenerateError(f"{operation.key} : segment « {text} » à plusieurs paramètres non lu (exclure l'opération, ou la déclarer à la main)")
            http["path"].append(f"input.{inputs[('path', text)]}" if kind == "param" and ("path", text) in inputs else text)
            if kind == "param" and ("path", text) not in inputs:
                raise GenerateError(f"{operation.key} : paramètre de chemin {text} non déclaré")
        if self.trailing_slash(operation):
            # Barre oblique finale du chemin de la spécification gardée ([paths] trailing_slash :
            # Django REST Framework, qui redirige sans elle, RNB)
            http["trailing_slash"] = True
        query, headers = {}, {}
        idempotency = None
        fixed = self.fixed_headers()
        # En-têtes écartés par les réglages ([inputs] headers_omitted : jeton du bac à sable,
        # session d'authentification forte) : jamais une entrée de l'opération
        omitted = {str(h).lower() for h in (self.settings.get("inputs") or {}).get("headers_omitted", [])}
        # Paramètres de requête écartés ([inputs] query_omitted : curseur arrière ending_before de
        # Stripe, la suite des pages n'allant qu'en avant) : jamais une entrée de l'opération ;
        # « <opération>:<nom> » l'écarte de cette seule opération (lot C10 b, Zoho CRM)
        query_omitted = {str(q) for q in (self.settings.get("inputs") or {}).get("query_omitted", [])}
        integers = {str(n) for n in (self.settings.get("inputs") or {}).get("integers", [])}
        deep_object = bool((self.settings.get("inputs") or {}).get("deep_object"))
        # Listes de requête à crochets ([inputs] bracket_lists, lot C4 : field[] et embed[] de
        # Sellsy) : paramètre liste déclaré sous son nom nu, que le fournisseur lit en `nom[]`
        bracket_lists = (self.settings.get("inputs") or {}).get("bracket_lists", [])
        if not isinstance(bracket_lists, list) or not all(isinstance(n, str) and n for n in bracket_lists):
            raise GenerateError("[inputs] bracket_lists : liste de noms de paramètres attendue")
        # Listes à virgules ([inputs] comma_lists) : `true` pour celles que la description déclare
        # sans explode ; liste de noms (lot C9 a, Typeform) pour celles qu'elle déclare éclatées
        # alors que le service les lit « a,b,c »
        comma_lists = (self.settings.get("inputs") or {}).get("comma_lists") or []
        if comma_lists is not True and (not isinstance(comma_lists, list) or not all(isinstance(n, str) and n for n in comma_lists)):
            raise GenerateError("[inputs] comma_lists : true ou liste de noms de paramètres attendue")
        # Valeurs admises gardées aussi avec comma_lists = true ([inputs] comma_enums) ; à part, car
        # les listes de Microsoft Graph ($select) sont trop longues pour un motif
        comma_enums = (self.settings.get("inputs") or {}).get("comma_enums", False)
        if not isinstance(comma_enums, bool) or (comma_enums and comma_lists is not True):
            raise GenerateError("[inputs] comma_enums : booléen, avec comma_lists = true")
        form_objects = bool((self.settings.get("inputs") or {}).get("form_objects"))
        model = {"query": {}, "headers": {}, "path": {}, "body": {}, "body_kind": None, "fixed_headers": fixed, "comma_lists": set()}
        for original in operation.dropped_path:
            self.ctx.note("inputs", f"{where_label} : paramètre de chemin {original} absent du chemin, non repris")
        for parameter in operation.parameters:
            where, original = parameter.get("in"), parameter.get("name")
            if where == "cookie":
                self.ctx.note("inputs", f"{where_label} : paramètre cookie {original} non repris")
                continue
            if where not in ("path", "query", "header"):
                continue
            lower = original.lower()
            if where == "header" and lower in fixed:
                # En-tête fixé par les réglages ([headers]) : jamais une entrée de l'opération
                continue
            if where == "query" and (original in query_omitted or f"{name}:{original}" in query_omitted):
                self.ctx.note("inputs", f"paramètre {original} non repris (réglages [inputs] query_omitted)")
                continue
            if where == "header" and lower in self.headers_fixed:
                # En-tête dont la valeur est imposée par la description, opération par opération
                # ([inputs] headers_fixed, lot C12 a, Cal.com : cal-api-version) : écrit tel quel
                sample = {**parameter, **self.spec.flatten(parameter.get("schema") or {})[0]}
                value = sample.get("default", sample.get("example"))
                if lower in RESERVED_HEADERS or not isinstance(value, str) or not re.fullmatch(r"[A-Za-z0-9._-]{1,64}", value):
                    raise GenerateError(f"[inputs] headers_fixed {original} : {where_label} n'en donne pas la valeur (default ou example)")
                fixed[lower] = value
                self.headers_fixed_used.add(lower)
                continue
            if where == "header" and lower in omitted:
                self.ctx.note("inputs", f"en-tête {original} non repris (réglages [inputs] headers_omitted)")
                continue
            if where == "header":
                if "idempotency" in lower and operation.effect == "write":
                    idempotency = lower
                    continue
                if lower == (secret_header or "") or lower in RESERVED_HEADERS or not re.fullmatch(r"[a-z0-9-]{1,64}", lower):
                    self.ctx.note("inputs", f"{where_label} : en-tête {original} non repris (réservé ou nom refusé)")
                    continue
            schema = parameter.get("schema") or {}
            resolved = self.spec.flatten(schema)[0]
            if where == "query" and original in integers and (
                    resolved.get("type") == "string" or (resolved.get("type") == "integer" and original in self.integer_bounds)):
                # Numéro, taille ou rang de page déclaré en texte par la spécification ([inputs]
                # integers) : lu comme un entier, bornes de la spécification gardées, sinon celles
                # des réglages ([inputs.integer_bounds]), sinon entier positif (page_number)
                schema = resolved = self.integer_schema(original, resolved)
                self.ctx.note("inputs", f"{where_label}.{original} : texte de la spécification lu comme un entier (réglages [inputs] integers)")
            named = where == "query" and comma_lists is not True and original in comma_lists
            if named and resolved.get("type") != "array":
                raise GenerateError(f"[inputs] comma_lists {original} : paramètre {where_label} qui n'est pas une liste")
            if named or (where == "query" and comma_lists is True and resolved.get("type") == "array" and parameter.get("explode") is False
                         and parameter.get("style", "form") == "form"):
                # Liste écrite « a,b,c » dans un seul paramètre ([inputs] comma_lists ; style form
                # sans explode : $select, $orderby, $expand de Microsoft Graph) : entrée texte,
                # jamais un paramètre répété
                allowed = self.spec.flatten(resolved.get("items") or {})[0].get("enum") if named or comma_enums else None
                schema = resolved = {"type": "string", "minLength": 1, COMMA_LIST: True}
                if named:
                    self.commas_used.add(original)
                if allowed and all(isinstance(v, str) and v and "," not in v for v in allowed):
                    # Valeurs admises gardées : chaque valeur du texte à virgules est l'une d'elles
                    one = "(?:" + "|".join(re.escape(v) for v in allowed) + ")"
                    schema = resolved = {**schema, "pattern": f"^{one}(?:,{one})*$"}
                model["comma_lists"].add((where, original))
                self.ctx.note("inputs", f"{where_label}.{original} : liste sans explode lue comme un texte à virgules")
            elif where == "query" and original not in bracket_lists and resolved.get("type") == "array" and parameter.get("explode") is False \
                    and parameter.get("style", "form") == "form":
                # Un paramètre répété serait mal lu (souvent sa dernière valeur seule), sans erreur
                self.commas_unset.add(f"{name}:{original}")
            if where == "query" and original in bracket_lists and resolved.get("type") != "array":
                # « Une valeur ou une liste » (lot C9 a, ActiveCampaign : filters[stage]) : la
                # liste, que le service lit sous `nom[]`, couvre la valeur seule
                listed = next((s for s in (self.spec.flatten(a)[0] for k in ("oneOf", "anyOf") for a in schema.get(k) or []) if s.get("type") == "array"), None)
                if listed:
                    schema = resolved = listed
                    self.ctx.note("inputs", f"{where_label}.{original} : une valeur ou une liste, liste retenue (réglages [inputs] bracket_lists)")
            if where == "query" and deep_object and parameter.get("style") == "deepObject":
                # Paramètre deepObject lu en clés à crochets ([inputs] deep_object, Stripe) :
                # liste en « nom[] » (répétée), objet en « nom[clé] » (une entrée nom_clé par
                # membre simple), forme simple d'une union en « nom »
                self.deep_query(parameter, inputs[(where, original)], where_label, fields, query, model,
                                {q.removeprefix(f"{name}:") for q in query_omitted})
                continue
            if where == "query" and form_objects and resolved.get("type") == "object" and resolved.get("properties") \
                    and parameter.get("style", "form") == "form" and parameter.get("explode", True) is not False:
                # Objet de style form éclaté ([inputs] form_objects, lot C3 : filtres de Melodi) :
                # chaque membre simple déclaré est un paramètre de requête à son nom ; un membre
                # non déclaré (additionalProperties) n'est pas une entrée
                self.form_object_query(parameter, resolved, where_label, fields, query, model)
                continue
            if where == "query" and resolved.get("type") == "object":
                self.ctx.note("inputs", f"{where_label} : paramètre objet {original} (deepObject) non repris")
                continue
            if original in self.input_patterns:
                if resolved.get("type") != "string":
                    raise GenerateError(f"[inputs.patterns] {original} : paramètre {where_label} qui n'est pas un texte")
                # Motif des réglages ([inputs.patterns]) à la place de celui de la spécification, son
                # format compris (`uid_or_remote_id` : `anyOf` d'un UUID et d'un texte libre, Dashdoc),
                # sauf une date, que seul [inputs] plain lit comme un texte
                flat, flat_nullable, _ = self.spec.flatten(schema)
                if flat.get("format") not in ("date", "date-time"):
                    flat = {key: value for key, value in flat.items() if key != "format"}
                schema = resolved = {**flat, "pattern": self.input_patterns[original], **({"nullable": True} if flat_nullable else {})}
                self.patterns_used.add(original)
                self.ctx.note("inputs", f"{where_label}.{original} : motif remplacé par les réglages ([inputs.patterns])")
            field_name = inputs[(where, original)]
            capped = f"{name}.{field_name}"
            if where == "query" and capped in self.input_maximums:
                flat = self.spec.flatten(schema)[0]
                most = self.input_maximums[capped]
                if flat.get("type") != "integer" or (flat.get("maximum") or most + 1) <= most or (flat.get("minimum") or 1) > most:
                    raise GenerateError(f"[inputs.maximums] {capped} : entier sans plus grande valeur plus petite attendu")
                schema = resolved = {**flat, "minimum": flat.get("minimum", 1), "maximum": most}
                self.maximums_used.add(capped)
                self.ctx.note("inputs", f"{where_label}.{field_name} : {most} au plus (réglages [inputs.maximums])")
            steps, nullable = pipeline(self.ctx, schema, field_name, f"{where_label}.{field_name}")
            entry = {"pipeline": steps}
            if parameter.get("required") or where == "path":
                entry["required"] = True
            if nullable and where != "path":
                # Un segment de chemin n'est jamais nul (lot F6)
                entry["nullable"] = True
            given = self.input_defaults.get(name, {})
            if field_name in given:
                # Valeur par défaut d'un paramètre ([inputs.defaults.<opération>], lot C2 : zone
                # des jours fériés) : entrée facultative, opération d'essai appelable sans entrée
                entry.pop("required", None)
                entry["default"] = given[field_name]
                self.defaults_used.add((name, field_name))
                self.ctx.note("inputs", f"{where_label}.{field_name} : valeur par défaut {json.dumps(given[field_name], ensure_ascii=False)} (réglages [inputs.defaults])")
            fields[field_name] = entry
            binding = f"input.{field_name}"
            if where == "query":
                key = original
                # Même nom porté par une valeur simple dans une autre opération : gardé tel quel
                if original in bracket_lists and resolved.get("type") == "array":
                    key = f"{original}[]"
                    self.brackets_used.add(original)
                query[key] = binding
                model["query"][key] = field_name
            elif where == "header":
                headers[lower] = binding
                model["headers"][lower] = field_name
            else:
                model["path"][original] = field_name
        if operation.effect == "write":
            settings_header = self.settings.get("writes", {}).get("idempotency_header")
            # Clé lue par certaines écritures seulement ([writes] idempotent, lot C9 a : création d'un
            # ticket Zendesk) : l'en-tête n'est jamais déclaré là où le service l'ignorerait
            only = self.settings.get("writes", {}).get("idempotent")
            if idempotency is None and settings_header and (only is None or name in only):
                idempotency = settings_header.lower()
        fixed_query = {"upload": {"uploadType": "multipart"}, "download": {"alt": "media"}}.get(operation.media, {})
        query.update(fixed_query)
        model["fixed_query"] = fixed_query
        if query:
            http["query"] = query
        self.add_headers(name, service, fields, headers, model)
        headers.update(fixed)
        if operation.json_body_type:
            # Type de contenu exigé (415 sinon) : déclaré, gardé par le client Rust
            headers["content-type"] = operation.json_body_type
        if headers:
            http["headers"] = dict(sorted(headers.items()))
        if operation.media == "upload":
            # Téléversement en une requête (uploadType=multipart) : métadonnées JSON et contenu
            # en Base64, corps multipart/related fabriqué par l'encodeur (4 Mio au plus)
            steps, _ = pipeline(self.ctx, operation.body_schema or {"type": "object"}, "metadata", f"{where_label}.metadata")
            fields["metadata"] = {"pipeline": steps, "required": True}
            fields["content_base64"] = {"pipeline": [{"rule": "max_length", "options": {"max_length": 5_600_000}},
                                                     {"rule": "base64", "options": {"require_padding": False, "url_safe": False}}],
                                        "required": True}
            fields["content_type"] = {"pipeline": [{"rule": "mime_type"}], "required": True}
            http["body"] = {"encoder": "multipart_related", "value": {
                "metadata": "input.metadata", "content_base64": "input.content_base64", "content_type": "input.content_type"}}
            model["body_kind"] = "multipart_related"
        elif operation.body_media:
            schema = operation.body_schema
            required = self.spec.required(schema) | self.asked_body(name, operation, inputs)
            form = operation.body_media == "application/x-www-form-urlencoded"
            # Formulaire à clés imbriquées ([body] form_encoder = "form_brackets", Stripe) : objets
            # et listes gardés, encodés par Rust en clés à crochets (a[b][0]=x)
            brackets = form and (self.settings.get("body") or {}).get("form_encoder") == "form_brackets"
            model["body_kind"] = "graphql" if operation.graphql else "form_brackets" if brackets else "form" if form else "json"
            template: dict | str = {}
            self.ctx.empty_strings = bool((self.settings.get("inputs") or {}).get("empty_strings"))
            if operation.graphql or operation.json_api or operation.fixed_body or (schema.get("properties") and schema.get("type", "object") == "object"):
                kept = self.keep_marked.get(operation.key, {})
                missing = sorted(set(kept) - set(schema.get("properties") or {}))
                if missing:
                    raise GenerateError(f"[inputs.keep_marked] {operation.key} : propriétés absentes du corps : {', '.join(missing)}")
                for key, sub in (schema.get("properties") or {}).items():
                    if self.spec.skipped(sub) and key not in kept:
                        continue
                    field_name = inputs[("body", key)]
                    sub_flat = self.spec.flatten(sub)[0]
                    if form and not brackets and (sub_flat.get("type") == "object" or "properties" in sub_flat):
                        self.ctx.note("inputs", f"{where_label}.{key} : objet dans un formulaire non repris (fonction propre)")
                        continue
                    if key in kept:
                        # Navigation gardée ([inputs.keep_marked]) : ses membres portent des
                        # annotations que le schéma ne décrit pas (« user@odata.bind ») ; objets
                        # bornés par leur taille sérialisée, contrôlés par le fournisseur
                        items = self.spec.flatten(sub_flat.get("items") or {})[0]
                        shaped = items if sub_flat.get("type") == "array" else sub_flat
                        if shaped.get("type") == "object" or shaped.get("properties") or not shaped.get("type"):
                            steps, nullable = opaque_pipeline(self.ctx, sub_flat, key), False
                        else:
                            # Valeur simple marquée en lecture seule que le service lit pourtant à
                            # la création (emailAddress et domain d'un partage Drive, lot F6)
                            self.ctx.body_field = True
                            steps, nullable = pipeline(self.ctx, {k: v for k, v in sub_flat.items() if k != "readOnly"}, key, f"{where_label}.{field_name}")
                            self.ctx.body_field = False
                        if kept[key] == "required":
                            required = required | {key}
                        self.ctx.note("inputs", f"propriétés marquées gardées en entrée (réglages [inputs.keep_marked], objets bornés par leur taille sérialisée) : {operation.key} ({', '.join(sorted(kept))})")
                        self.keep_used.add(operation.key)
                    else:
                        self.ctx.in_body = operation.effect == "write" and key not in required
                        self.ctx.body_field = True
                        steps, nullable = pipeline(self.ctx, sub, key, f"{where_label}.{field_name}")
                        self.ctx.in_body = self.ctx.body_field = False
                    entry = {"pipeline": steps}
                    if key in required:
                        entry["required"] = True
                    if nullable:
                        entry["nullable"] = True
                    if isinstance(sub, dict) and "x-lyxal-default" in sub:
                        # Valeur par défaut posée par la conversion ([graphql] page_size)
                        entry["default"] = sub["x-lyxal-default"]
                    fields[field_name] = entry
                    template[key] = [f"input.{field_name}"] if key in operation.single_items else f"input.{field_name}"
                    model["body"][key] = field_name
                for nav, bind in self.odata_bind.get(operation.key, {}).items():
                    # Liaison OData ([inputs.odata_bind]) : « <navigation>@odata.bind », adresse
                    # de la ressource liée (une, ou une liste), absente du schéma
                    key = f"{nav}@odata.bind"
                    field_name = inputs[("body", key)]
                    url = {"rule": "url", "options": {"max_length": 2048}}
                    if bind.get("many"):
                        steps = [{"rule": "array_of_strings", "options": {"allow_empty": False}},
                                 {"rule": "array_length", "options": {"min_length": 1, "max_length": int(bind.get("max_items", MAX_ARRAY))}},
                                 {"rule": "each", "options": {"pipeline": [url]}}]
                    else:
                        steps = [url]
                    entry = {"pipeline": steps}
                    if bind.get("required"):
                        entry["required"] = True
                    fields[field_name] = entry
                    template[key] = f"input.{field_name}"
                    model["body"][key] = field_name
                    model.setdefault("binds", {})[field_name] = (nav, bool(bind.get("many")))
                    self.bind_used.add(operation.key)
                    self.ctx.note("inputs", f"liaisons OData ajoutées au corps (réglages [inputs.odata_bind], adresses de ressources) : {operation.key} ({', '.join(sorted(k + '@odata.bind' for k in self.odata_bind[operation.key]))})")
                for key in kept:
                    model.setdefault("kept", {})[inputs[("body", key)]] = schema["properties"][key]
                for key in sorted(self.asked_body(name, operation, inputs) | set(self.body_added.get(operation.key, {}))):
                    model.setdefault("kept", {})[inputs[("body", key)]] = schema["properties"][key]
                template.update(operation.fixed_body)
                model["fixed_body"] = operation.fixed_body
            else:
                self.ctx.body_field = True
                steps, nullable = pipeline(self.ctx, schema, "body", f"{where_label}.body")
                self.ctx.body_field = False
                entry = {"pipeline": steps, "required": True}
                if nullable:
                    entry["nullable"] = True
                fields["body"] = entry
                template = "input.body"
                model["body"] = "body"
            if operation.graphql:
                graphql = {"query": operation.graphql["document"]}
                if template:
                    graphql["variables"] = template
                graphql["operation_name"] = operation.graphql["operation_name"]
                model["graphql"] = graphql
                http["body"] = {"graphql": graphql}
            else:
                if operation.json_api:
                    shape = operation.json_api
                    if shape["id"]:
                        shape = {**shape, "id": f"input.{inputs[('path', shape['id'])]}"}
                    template = json_api_envelope(shape, template, template=True)
                if operation.single_root:
                    template = [template]
                http["body"] = {"encoder": "form_brackets", "value": template} if brackets else {"form": template} if form else {"json": template}
        if self.unauthenticated(operation):
            http["auth"] = "none"
        elif name in self.auth_operations:
            # Opération réservée aux connexions d'un moyen ([auth.operations]) : refusée avant
            # tout envoi pour une connexion d'un autre moyen
            self.auth_operations_used.add(name)
            http["auth"] = self.auth_operations[name]
        self.settle_fields(name, fields)
        declaration: dict = {"id": name, "effect": operation.effect}
        scopes = self.scopes(operation, oauth_schemes)
        if scopes:
            declaration["scopes"] = scopes
            alternatives = self.alternatives(operation, scopes)
            if alternatives:
                declaration["scopes_any"] = alternatives
        # Libellé anglais : résumé de la spécification, sauf libellé relu ([labels_en] : résumé
        # absent, trompeur ou recopié d'une autre opération, PR V1-4 : Microsoft Graph)
        en = self.settings.get("labels_en", {}).get(name) or re.sub(r"\s+", " ", operation.summary).strip()[:200] or name
        fr = self.settings.get("labels_fr", {}).get(name)
        if not fr:
            fr = (PLACEHOLDER_FR + en)[:200]
        declaration["labels"] = {"fr": fr, "en": en}
        declaration["input"] = {"fields": fields, "unknown_keys": "reject"}
        requires = {}
        for field, needed in self.needs.items():
            if field in fields and all(n in fields for n in needed):
                requires[field] = list(needed)
                self.extras_used.add(("[inputs.requires]", field))
        if requires:
            declaration["input"]["requires"] = requires
        declaration["http"] = http
        output, pagination = self.shape(name, operation, inputs)
        pagination = dict(pagination) if pagination else None
        bound = {m for m in re.findall(r'"input\.([a-z0-9_]+)', json.dumps([http, pagination]))}
        unused = sorted(k for k in fields if k not in bound)
        if unused:
            raise GenerateError(f"{name} : entrée(s) jamais employée(s) par la requête : {', '.join(unused)}")
        output = self.output_extras(name, operation, output)
        self.add_resume(name, operation, pagination, fields)
        self.bound_pages(name, pagination, fields)
        for kind, text in operation.segments:
            # Identifiant à encoder deux fois quand il porte un « / » gênant ([paths]
            # double_encode) ; un entier n'en porte jamais
            if kind == "param" and text in self.double_encoded and ("path", text) in inputs:
                self.double_encoded_used.add(text)
                bound = inputs[("path", text)]
                if fields[bound]["pipeline"][0]["rule"] != "integer":
                    http["path"] = [{"double_encode": s} if s == f"input.{bound}" else s for s in http["path"]]
        self.check_listed(name, operation, pagination, output)
        self.drop_contrary(name, pagination, fields, http, model)
        redact = self.redaction(name, operation)
        if pagination:
            declaration["pagination"] = pagination
            # Plafond propre à une liste ([pagination.operations] max_pages, lot C9 a : recherches de
            # Freshdesk, qui refusent la onzième page)
            declaration["max_pages"] = int(pagination.pop("max_pages", None) or self.settings.get("connector", {}).get("max_pages", 50))
        errors = self.errors(name, operation)
        for key in self.partial_names if operation.effect == "write" else []:
            # Lot en partie refusé dans un 2xx : la propriété qui le dit est lue comme un refus
            if key in (operation.response_schema.get("properties") or {}):
                errors["partial"] = f"/{key}"
                self.extras_used.add(("[errors] partial", key))
                break
        if name in self.redirects.get("operations", []):
            http["redirect"] = {"suffixes": list(self.redirects["suffixes"])}
            self.extras_used.add(("[redirect]", name))
        if redact and body_format == "any":
            body_format = "json"  # secrets à retirer : lisible en JSON, sinon refusée
        if output or redact or body_format != "json":
            declaration["output"] = {**(output or {}), **({"redact": redact} if redact else {}),
                                     **({"format": body_format} if body_format != "json" else {})}
        declaration["errors"] = errors
        if idempotency and operation.effect == "write":
            declaration["idempotency_header"] = idempotency
        model.update({"media": operation.media, "base": own_base,
                      "inputs": inputs, "fields": fields, "pagination": pagination, "output": output, "redact": redact,
                      "errors": errors, "idempotency": declaration.get("idempotency_header"),
                      "auth": http.get("auth", "default"), "scopes": scopes, "service": service,
                      "redirect": http.get("redirect"), "fields_required": {k: bool(f.get("required")) for k, f in fields.items()}})
        return declaration, model

    def body_format(self, name: str, operation: Operation) -> str:
        """Forme du corps d'une réponse de succès (`output.format`, lot F5) : celle des réglages
        (`[output.formats]` par opération, `[output] undescribed` pour les succès dont la description
        ne dit pas le contenu), sinon celle de la description."""
        settings = self.settings.get("output", {})
        if operation.media in ("download", "content"):
            found = "binary"
        else:
            found = described_format(self.spec, operation.raw)
            if found == "any":
                found = settings.get("undescribed", "any")
            found = (settings.get("formats") or {}).get(name, found)
        if found not in RESPONSE_FORMATS:
            raise GenerateError(f"[output] formats, undescribed : {found} inconnu ({', '.join(RESPONSE_FORMATS)})")
        if found == "binary":
            operation.media = operation.media or "content"
            self.ctx.note("output", f"{name} : réponse binaire, rendue {{ size, content_type, content_base64 }}")
        elif found == "text":
            operation.media = "text"
            self.ctx.note("output", f"{name} : réponse en texte (output.format)")
        elif found == "any":
            self.undescribed.append(name)
        return found

    def bound_pages(self, name: str, pagination: dict | None, fields: dict) -> None:
        """Taille et plafond d'une liste par décalage ou par numéro de page (lot F5). Une page plus
        courte que demandé n'est la dernière que si la taille demandée ne dépasse pas le maximum du
        service : sans maximum déclaré par la description ni par les réglages (`[pagination]
        size_max`), ou pour un service qui rend moins que demandé (`short_pages`), la taille n'est pas
        déclarée et seule une page vide termine la liste. `max_rank` : rang au-delà duquel le
        service refuse de lire."""
        settings = self.settings.get("pagination", {})
        if not pagination or pagination.get("style") not in ("offset_limit", "page_number"):
            return
        size = pagination.get("size")
        if isinstance(size, str) and size.startswith("input."):
            rule = next((r for r in fields.get(size[len("input."):], {}).get("pipeline", []) if r["rule"] in ("integer", "number")), None)
            maximum = settings.get("size_max")
            if maximum is not None and rule is not None and "max_value" not in rule.get("options", {}):
                rule.setdefault("options", {})["max_value"] = int(maximum)
            bounded = rule is not None and "max_value" in rule.get("options", {})
            if not bounded and pagination["style"] == "page_number" and pagination.get("total"):
                raise GenerateError(f"{name} : pagination par total sans maximum de taille de page (réglages [pagination] size_max)")
            if (not bounded or settings.get("short_pages")) and not pagination.get("total"):
                del pagination["size"]
                self.unsized.append(name)
        if settings.get("max_rank") and "size" in pagination:
            pagination.setdefault("max_rank", int(settings["max_rank"]))

    def drop_contrary(self, name: str, pagination: dict | None, fields: dict, http: dict, model: dict) -> None:
        """Paramètres contraires au curseur de la page suivante (`paging_names`, lot C9 a) : jamais
        repris, le curseur s'ajouterait au repère de l'appelant. Une opération dont ces filtres
        sont l'usage courant se déclare sans pagination (`[pagination.operations]`)."""
        body = http.get("body") or {}
        for place, declared in (("query", http.get("query")), ("body", body.get("json")), ("body", body.get("form")), ("body", body.get("value"))):
            if not isinstance(declared, dict) or not isinstance(model[place], dict):
                continue
            for original in paging_names.contrary(pagination, declared):
                if original not in model[place]:
                    continue
                field_name = model[place].pop(original)
                del declared[original]
                if fields.pop(field_name).get("required"):
                    raise GenerateError(f"{name} : {original}, contraire au curseur de la pagination, est obligatoire : déclarer l'opération sans pagination ([pagination.operations])")
                self.ctx.note("inputs", f"{name}.{field_name} : non repris, contraire au curseur de la pagination")

    def redaction(self, name: str, operation: Operation) -> list[str]:
        """Champs secrets que l'opération retire de sa réponse (`output.redact`, lot F4). Chaque
        champ secret trouvé dans la description de la réponse (à toute profondeur) ou dans son
        exemple demande un choix des réglages : retiré (`[secrets] redact`, partout, ou
        `[secrets.operations]`, pour cette opération), accepté avec sa raison
        (`[secrets.exceptions]`), ou opération exclue. Un champ sans choix arrête la génération."""
        declared = list(self.secret_operations.get(name, []))
        if name in self.secret_operations:
            self.secret_operations_used.add(name)
        if operation.media in ("download", "content", "text"):  # octets d'un fichier, jamais lus comme des propriétés
            return sorted(declared)
        fields = self.spec.response_fields(operation.response_media.get("schema") or {})
        found = {field for field, secret in fields.items() if secret}
        for media in (operation.response.get("content") or {}).values():
            examples = [media["example"]] if "example" in media else \
                [self.spec.resolve(e).get("value") for e in (media.get("examples") or {}).values()]
            for example in examples:
                found |= set(secret_names.in_value(example))
        found |= set(secret_names.operation_addresses(name, fields))
        scoped = {k: v for k, v in self.secret_exceptions.items() if ":" in k}
        for hidden, witness in self.secret_undeclared.items():
            if witness in fields:
                key = secret_names.accepted(hidden, name, scoped)
                self.secret_used.add(key or hidden)
                if key is None:
                    declared.append(hidden)
        # Champ que son nom seul ne dit pas secret (avatar à adresse signée) : retiré de toutes les
        # réponses qui le portent, l'exemple ou la description ne l'avouant pas partout
        found |= {field for field in self.secret_redact if field in fields and not secret_names.secret_name(field)}
        # Un pointeur ne traite un nom que si aucun autre endroit de la réponse ne porte ce secret
        left = self.spec.secrets_left(operation.response_media.get("schema") or {}, declared) if any(e.startswith("/") for e in declared) else set()
        treated = {e for e in declared if not e.startswith("/")} | {secret_names.segments(e)[-1] for e in declared if e.startswith("/")} - left
        for field in sorted(found - treated):
            key = secret_names.accepted(field, name, scoped)
            if key is None and field in self.secret_redact:
                self.secret_used.add(field)
                declared.append(field)
                continue
            key = key or secret_names.accepted(field, name, self.secret_exceptions)
            if key is None:
                self.undecided.setdefault(field, set()).add(name)
            else:
                self.secret_used.add(key)
        return sorted(declared)

    def check_secrets(self, cases: dict[str, dict], models: dict, kept: set[str]) -> None:
        """Choix faits pour tous les champs secrets, cas générés compris, et aucun réglage inutile."""
        for file, case in cases.items():
            name = file.split(".")[0]
            for field in secret_names.in_case(case, {"id": name, "output": {"redact": models[name]["redact"]}}, {}):
                key = secret_names.accepted(field, name, self.secret_exceptions)
                if key is None:
                    self.undecided.setdefault(field, set()).add(name)
                else:
                    self.secret_used.add(key)
        if self.undecided:
            lines = []
            for field, names in sorted(self.undecided.items()):
                listed = sorted(names)
                lines.append(f"  {field} : {len(listed)} opération(s), {', '.join(listed[:5])}{'…' if len(listed) > 5 else ''}")
            raise GenerateError("champs secrets rendus par une réponse, sans choix :\n" + "\n".join(lines)
                                + "\nPour chacun : le retirer ([secrets] redact = [\"<champ>\"], ou [secrets.operations] <opération> = [\"<champ ou pointeur>\"]),"
                                  " exclure l'opération dont il est tout l'objet ([exclude]), ou l'accepter avec sa raison"
                                  " ([secrets.exceptions] \"<champ>\" ou \"<opération>:<champ>\" = \"raison\")")
        useless = sorted((set(self.secret_redact) | set(self.secret_undeclared)
                          | {k for k in self.secret_exceptions if k.rpartition(":")[0] not in kept}) - self.secret_used)
        useless += sorted(set(self.secret_operations) - self.secret_operations_used)
        if useless:
            raise GenerateError(f"[secrets] : champs ou opérations jamais rencontrés : {', '.join(useless)}")

    def check_secret_inputs(self, operations: list[dict]) -> None:
        """Choix fait pour chaque entrée au nom secret (lot P5), opérations écrites à la main
        comprises : un secret ne passe jamais par une opération déclarée."""
        left, used = secret_names.undecided_inputs(operations, self.secret_inputs)
        if left:
            lines = [f"  {path} : {len(ids)} opération(s), {', '.join(sorted(ids)[:5])}{'…' if len(ids) > 5 else ''}" for path, ids in sorted(left.items())]
            raise GenerateError("entrées au nom secret, sans choix :\n" + "\n".join(lines)
                                + "\nPour chacune : la retirer ([inputs] query_omitted ou headers_omitted, [inputs.body_omitted]),"
                                  " exclure l'opération qui ne sert à rien sans elle ([exclude]), ou l'accepter avec sa raison"
                                  " ([secrets.inputs] \"<entrée>\" ou \"<opération>:<entrée>\" = \"raison\")")
        useless = sorted(set(self.secret_inputs) - used)
        if useless:
            raise GenerateError(f"[secrets.inputs] : entrées jamais rencontrées : {', '.join(useless)}")

    # -- cas enregistrés ----------------------------------------------------

    def example_input(self, operation: Operation, model: dict) -> dict:
        values: dict = {}
        fields = model["fields"]
        # Entrées fixées par les réglages ([cases.input.<opération>]) : remplacées plus loin, leur
        # exemple n'est ni contrôlé ni noté
        given = (self.settings.get("cases", {}).get("input") or {}).get(model["name"]) or {}
        for parameter in operation.parameters:
            key = (parameter.get("in"), parameter.get("name"))
            if key not in model["inputs"] or model["inputs"][key] not in fields:
                continue
            field_name = model["inputs"][key]
            found = (True, parameter["example"]) if "example" in parameter else schema_example(self.spec.resolve(parameter.get("schema") or {}))
            if isinstance(parameter.get("examples"), dict) and parameter["examples"] and not found[0]:
                found = (True, self.spec.resolve(next(iter(parameter["examples"].values()))).get("value"))
            if found[0] and field_name not in given and not example_fits(self.spec.flatten(parameter.get("schema") or {})[0], found[1]):
                # Exemple contraire au schéma du paramètre (fragment d'adresse « a[]=x&a[]=y »
                # pour une liste, valeur hors énumération) : écarté, valeur construite au besoin
                self.ctx.note("cases", f"{model['name']} : exemple du paramètre {parameter.get('name')} contraire à son schéma, écarté")
                found = (False, None)
            if found[0]:
                values[field_name] = found[1]
            elif fields[field_name].get("required"):
                values[field_name] = synthesize(self.spec, parameter.get("schema") or {}, field_name)
            if key in model.get("comma_lists", ()) and isinstance(values.get(field_name), list):
                # Liste à virgules ([inputs] comma_lists) : valeurs de l'exemple écrites « a,b »,
                # sans dépasser la longueur d'un texte (opt_fields d'Asana liste plus de 200 champs)
                written = ""
                for item in (as_text(v) for v in values[field_name] if v is not None):
                    longer = f"{written},{item}" if written else item
                    if len(longer) > MAX_STRING:
                        break
                    written = longer
                values[field_name] = written
        pagination = model["pagination"] or {}
        size = pagination.get("size")
        if isinstance(size, str) and size.startswith("input."):
            values[size[len("input."):]] = 1
        if model["body_kind"] == "multipart_related":
            values.update({"metadata": {}, "content_base64": MEDIA_EXAMPLE_BASE64, "content_type": "text/plain"})
        elif model["body_kind"]:
            body = operation.body_example
            if body is None:
                body = synthesize(self.spec, operation.body_schema, "body")
            if model["body"] == "body":
                values["body"] = body
            elif isinstance(body, dict):
                for key, field_name in model["body"].items():
                    if key in body and field_name in fields:
                        if model["body_kind"] == "form" and isinstance(body[key], (dict, list)):
                            continue
                        values[field_name] = body[key]
                        if model["body_kind"] == "form" and body[key] in ("true", "false") and fields[field_name]["pipeline"][:1] == [{"rule": "boolean"}]:
                            # Exemple écrit comme le formulaire l'envoie : l'entrée est un booléen
                            values[field_name] = body[key] == "true"
        # Navigations gardées et liaisons OData obligatoires, absentes de l'exemple (le schéma les
        # tait) : valeur construite
        for field_name, sub in (model.get("kept") or {}).items():
            if fields[field_name].get("required") and field_name not in values:
                values[field_name] = synthesize(self.spec, sub, field_name)
        for field_name, (nav, many) in (model.get("binds") or {}).items():
            if fields[field_name].get("required") and field_name not in values:
                url = f"{self.case_base()}/{nav}('exemple')"
                values[field_name] = [url] if many else url
        return values

    def decoded_example(self, operation: Operation, model: dict, text: str):
        """Exemple de réponse que la description écrit en texte JSON (Jira) alors que son schéma
        décrit un objet ou une liste : la valeur décodée ; illisible : réponse synthétisée. Le texte
        d'une réponse que le schéma décrit comme un texte est gardé. Rend (valeur, synthétisée)."""
        schema, _, _ = self.spec.flatten(operation.response_schema or {})
        kind = schema.get("type")
        kinds = set(kind if isinstance(kind, list) else [kind] if kind else [])
        structured = bool(kinds & {"object", "array"}) or (not kinds and bool(schema.get("properties") or schema.get("items")))
        if not structured and kinds:
            return text, False
        try:
            value = json.loads(text)
        except ValueError:
            value = None
        if isinstance(value, (dict, list)):
            return value, False
        if not structured:
            return text, False
        self.ctx.note("cases", f"{model['name']} : exemple de réponse en texte illisible : réponse synthétisée")
        return synthesize(self.spec, operation.response_schema, "", 0, full=True), True

    def response_body(self, operation: Operation, model: dict):
        media = operation.response_media
        synthesized = False
        if "example" in media:
            body = copy.deepcopy(media["example"])
        elif isinstance(media.get("examples"), dict) and media["examples"]:
            body = copy.deepcopy(self.spec.resolve(next(iter(media["examples"].values()))).get("value"))
        elif operation.response_schema:
            body = synthesize(self.spec, operation.response_schema, "", 0, full=True)
            synthesized = True
        else:
            body = {}
        if isinstance(body, str) and not synthesized:
            body, synthesized = self.decoded_example(operation, model, body)
        pagination = model["pagination"] or {}
        output = model["output"] or {}
        if output.get("pointer") and not isinstance(body, dict):
            # Exemple de la spécification d'une autre forme que son schéma : réponse synthétisée
            body = synthesize(self.spec, operation.response_schema, "", 0, full=True)
            synthesized = True
            self.ctx.note("cases", f"{model['name']} : exemple de réponse d'une autre forme que le schéma : réponse synthétisée")
        if isinstance(body, dict) and output.get("pointer") and pointer_get(body, output["pointer"]) is None:
            # Exemple de la spécification incomplet : la liste de la sortie est ajoutée (vide)
            pointer_set(body, output["pointer"], [])
            self.ctx.note("cases", f"{model['name']} : exemple de réponse sans {output['pointer']} : liste vide ajoutée au cas")
        declared = (self.settings.get("output", {}).get("operations") or {}).get(model["name"]) or {}
        if isinstance(body, dict) and pagination and declared.get("pointer"):
            # Liste paginée dont la sortie est déclarée par les réglages ([output.operations]) parce
            # que la description ne décrit pas une liste à ce pointeur : le cas porte la forme
            # déclarée (un objet décrit devient la liste d'un élément, toute autre valeur une liste
            # vide), pas celle de la description
            listed = pointer_get(body, declared["pointer"])
            if not isinstance(listed, list):
                pointer_set(body, declared["pointer"], [listed] if isinstance(listed, dict) else [])
                self.ctx.note("cases", f"{model['name']} : exemple de réponse dont {declared['pointer']} n'est pas une liste : mis en liste dans le cas ([output.operations])")
        user_errors = model["errors"].get("user_errors")
        if isinstance(body, dict) and user_errors:
            # Réponse réussie d'une mutation GraphQL : aucune erreur d'utilisateur
            pointer_set(body, user_errors, [])
        errors = model["errors"]
        if isinstance(body, dict) and errors.get("style") == "success_code":
            # Code rendu dans un succès : la réponse réussie du cas porte la valeur de réussite
            pointer_set(body, errors["code"], errors["success"])
        elif isinstance(body, list) and body and isinstance(body[0], dict) and errors.get("style") == "success_code" and errors["code"].startswith("/0/"):
            # Résultat rendu par élément, un seul élément envoyé ([inputs] single_root)
            pointer_set(body[0], errors["code"][2:], errors["success"])
        if isinstance(body, dict) and pagination:
            if pagination.get("total"):
                # Total d'une liste non vide : assez grand pour que le cas annonce une page suivante
                listed = pointer_get(body, pagination.get("items") or output.get("pointer"))
                if isinstance(listed, list) and listed:
                    pointer_set(body, pagination["total"], CASE_TOTAL)
            if pagination.get("has_more"):
                pointer_set(body, pagination["has_more"], True)
            style = pagination["style"]
            if style in ("cursor_param", "page_token", "body_cursor", "continue_operation", "graphql_cursor") and "next" in pagination and pointer_get(body, pagination["next"]) in (None, ""):
                pointer_set(body, pagination["next"], 20 if pagination.get("increasing") else "c2")
            if style == "next_url":
                # Adresse de la page suivante : ajoutée quand elle manque, et à la place du mot
                # d'une réponse synthétisée (un mot nu n'annonce aucune suite) ; le texte d'un
                # exemple de la spécification est gardé
                following = pointer_get(body, pagination["next"])
                if not isinstance(following, str) or (synthesized and not (following.startswith("/") or "://" in following)):
                    pointer_set(body, pagination["next"], f"{self.case_base()}/page-2")
        return body

    def expected_request(self, operation: Operation, model: dict, values: dict, auth: dict) -> dict:
        """Requête attendue, calculée depuis la spécification et les entrées (sans les fonctions
        déclarées du module)."""
        # Valeurs par défaut des entrées non données : envoyées comme des valeurs données
        values = {**{name: field["default"] for name, field in model["fields"].items() if "default" in field}, **values}
        base_path = urlparse(model.get("base") or self.base).path.rstrip("/")
        # Étiquette d'adresse dans le chemin de l'adresse de base (environnement de Swan) : la
        # valeur de la connexion du cas ([cases] config)
        for label, value in ((self.settings.get("cases") or {}).get("config") or {}).items():
            base_path = base_path.replace("{" + label + "}", quote(as_text(value), safe="-._~"))
        segments = list(self.path_prefix)
        before = ""
        for kind, text in operation.segments:
            value = values.get(model["path"][text]) if kind == "param" else text
            if kind == "prefix":
                before = quote(text, safe="!$&'()*+,;=:@-._~")
                continue
            if kind == "suffix":
                segments[-1] = before + segments[-1] + quote(text, safe="!$&'()*+,;=:@-._~")
                before = ""
                continue
            value = as_text(value)
            if kind == "param" and text in self.double_encoded and (value.startswith("/") or "//" in value):
                value = quote(value, safe="-._~")
            segments.append(quote(value, safe="!$&'()*+,;=:@-._~"))
        request: dict = {"method": operation.method.upper(), "path": base_path + "/" + "/".join(segments) if segments else base_path or "/"}
        if self.trailing_slash(operation):
            request["path"] += "/"
        query = {}
        for original, field_name in model["query"].items():
            if values.get(field_name) is not None:
                query[original] = as_text(values[field_name])
        if self.unauthenticated(operation):
            auth = {**auth, "apply": "none"}
        elif model["auth"] not in ("default", auth["apply"]):
            raise GenerateError(f"[cases] auth : le moyen {auth['kind']} des cas n'appelle pas une opération réservée au moyen {model['auth']} ([auth.operations])")
        if auth["apply"] == "api_key_query":
            query[auth["param"]] = TEST_SECRET["api_key"]
        query.update(model.get("fixed_query") or {})
        request["query"] = query
        if model.get("base"):
            # Hôte propre à l'opération : contrôlé par le rejeu (en-tête Host reçu)
            request["host"] = self.case_host(model)
        headers = {}
        if auth["apply"] in ("bearer",):
            # Gabarit déclaré de l'en-tête (token_template : « Alma-Auth {token} »), sinon Bearer ;
            # moyen session : jeton rendu par l'appel de connexion du cas
            secret = TEST_SECRET["session" if auth["kind"] == "session" else "bearer"]
            headers["authorization"] = (auth.get("token_template") or "Bearer {token}").replace("{token}", secret)
        elif auth["apply"] == "api_key_header":
            # Jeton posé dans un en-tête propre : moyen session (Beds24), OAuth 2.0 (HubRise)
            secret = "session" if auth["kind"] == "session" else "bearer" if auth["kind"].startswith("oauth2_") else "api_key"
            headers[auth["header"]] = TEST_SECRET[secret]
        elif auth["apply"] == "basic":
            headers["authorization"] = "Basic " + base64.b64encode(":".join(TEST_BASIC).encode()).decode()
        if auth["apply"] != "none":
            headers.update(self.joined_headers(auth, self.case_host(model)))
        for name, field_name in model["headers"].items():
            if values.get(field_name) is not None:
                headers[name] = as_text(values[field_name])
        headers.update(model.get("fixed_headers") or {})
        if model["body_kind"] == "json":
            headers["content-type"] = operation.json_body_type or "application/json"
            if model["body"] == "body":
                request["body_json"] = values.get("body")
            else:
                request["body_json"] = {k: [values[f]] if k in operation.single_items else values[f]
                                        for k, f in model["body"].items() if values.get(f) is not None}
                request["body_json"].update(model.get("fixed_body") or {})
                if operation.json_api:
                    shape = operation.json_api
                    request["body_json"] = json_api_envelope({**shape, "id": shape["id"] and values[model["path"][shape["id"]]]}, request["body_json"])
                if operation.single_root:
                    request["body_json"] = [request["body_json"]]
        elif model["body_kind"] == "graphql":
            # Corps GraphQL envoyé : { query, variables (absentes omises), operationName }
            headers["content-type"] = "application/json"
            request["body_json"] = {
                "query": model["graphql"]["query"],
                "variables": {k: values[f] for k, f in model["body"].items() if values.get(f) is not None},
                "operationName": model["graphql"]["operation_name"],
            }
        elif model["body_kind"] == "multipart_related":
            # Séparation tirée au hasard par l'encodeur : parties cherchées dans le corps
            metadata = json.dumps(values.get("metadata"), ensure_ascii=False, sort_keys=True, separators=(",", ":"))
            content = base64.b64decode(values["content_base64"]).decode("utf-8")
            request["body_contains"] = [
                f"Content-Type: application/json; charset=UTF-8\r\n\r\n{metadata}",
                f"Content-Type: {values['content_type']}\r\n\r\n{content}\r\n--lyxal_",
            ]
        elif model["body_kind"] == "form":
            headers["content-type"] = "application/x-www-form-urlencoded"
            request["body_form"] = {k: as_text(values[f]) for k, f in model["body"].items() if values.get(f) is not None}
        elif model["body_kind"] == "form_brackets":
            headers["content-type"] = "application/x-www-form-urlencoded"
            request["body_form"] = bracket_pairs({k: values[f] for k, f in model["body"].items() if values.get(f) is not None})
        if auth["apply"] == "body_key":
            # Champs secrets posés par Rust au premier niveau du corps
            parts = self.case_parts(auth)
            kind = "body_json" if auth["body_key"]["format"] == "json" else "body_form"
            if not isinstance(request.get(kind), dict):
                raise GenerateError(f"[auth] body_key : {operation.key} sans corps {auth['body_key']['format']}")
            request[kind].update({field: parts[part] for field, part in auth["body_key"]["fields"].items()})
        request["headers"] = headers
        if model["idempotency"]:
            request["headers_present"] = [model["idempotency"]]
        return request

    def expected_output(self, model: dict, body, headers: dict, values: dict) -> tuple[dict, object, object]:
        output = model["output"] or {}
        # Champs secrets retirés avant la lecture (output.redact) : la réponse du cas reste entière
        body = secret_names.redacted(body, model["redact"])
        data = pointer_get(body, output.get("pointer"))
        if data is None and "empty" in output and isinstance(body, dict):
            data = output["empty"]
        if output.get("pointer") and data is None:
            raise GenerateError(f"{model['name']} : exemple de réponse sans valeur au pointeur {output['pointer']}")
        result = {output["key"]: data} if output.get("key") else data
        # Champs gardés et en-têtes de réponse rendus (lot F6) : absents, omis
        kept = {k: pointer_get(body, p) for k, p in (output.get("keep") or {}).items()}
        kept.update({k: headers.get(h) for k, h in (output.get("headers") or {}).items()})
        kept = {k: v for k, v in kept.items() if v is not None}
        if kept:
            result = {**(result if isinstance(result, dict) else {}), **kept}
        # Valeurs par défaut des entrées : liées comme des valeurs données (taille d'une page)
        defaults = {name: field["default"] for name, field in model["fields"].items() if "default" in field}
        return result, expected_next(model["pagination"], body, headers, data, {**defaults, **values}, model["body"] if (model["pagination"] or {}).get("field") else model["query"]), data

    def fictional(self, value):
        """Valeur d'exemple dont les textes de `[cases.replace]` sont remplacés (les plus longs
        d'abord) ; un remplacement jamais appliqué arrête la génération (réglage périmé)."""
        if isinstance(value, str):
            for old in sorted(self.case_replace, key=lambda k: (-len(k), k)):
                if old in value:
                    self.replace_used.add(old)
                    value = value.replace(old, self.case_replace[old])
            return value
        if isinstance(value, list):
            return [self.fictional(v) for v in value]
        if isinstance(value, dict):
            return {k: self.fictional(v) for k, v in value.items()}
        return value

    def case_auth(self, auth_entries: list[dict]) -> dict:
        preferred = self.settings.get("cases", {}).get("auth")
        order = [preferred] if preferred else ["bearer", "api_key_header", "api_key_query", "body_key", "oauth2_code", "session"]
        for kind in order:
            for entry in auth_entries:
                if entry["kind"] == kind:
                    return entry
        self.ctx.note("cases", "aucun moyen rejouable par les cas enregistrés (bearer, clé, OAuth, session) : cas à écrire à la main")
        return auth_entries[0]

    @staticmethod
    def case_parts(auth: dict) -> dict[str, str]:
        """Parties saisies fictives d'un cas (`credentials.parts`) : `<partie>-essai`."""
        return {name: f"{name.replace('_', '-')}-essai" for name in auth.get("parts") or []}

    @staticmethod
    def composed_header(header: dict, parts: dict[str, str]) -> str:
        """Valeur d'un en-tête composé `{ name, template, encoding }` aux parties `parts`."""
        text = header["template"]
        for name, value in parts.items():
            text = text.replace("{" + name + "}", value)
        if header.get("encoding") == "base64":
            return base64.b64encode(text.encode("utf-8")).decode("ascii")
        if header.get("encoding") is not None:
            raise GenerateError(f"[auth] en-tête {header['name']} : encodage inconnu {header['encoding']}")
        return text

    def joined_headers(self, auth: dict, host: str | None) -> dict[str, str]:
        """En-têtes secrets joints au jeton d'un moyen à jeton (CONNECTORS.md §8.2), à l'hôte de
        l'appel s'ils nomment leurs hôtes (lot F6), ou en-têtes d'une clé composée
        (`composite_key`, lot C7 sexies), attendus dans la requête de chaque cas."""
        if auth["kind"] not in ("session", "oauth2_client_credentials", "composite_key", "oauth2_code", "oauth2_jwt_bearer"):
            return {}
        parts = self.case_parts(auth)
        return {header["name"].lower(): self.composed_header(header, parts) for header in auth.get("headers") or []
                if not header.get("hosts") or host in header["hosts"]}

    def application_token(self, auth: dict) -> dict:
        """Parties saisies et demande de jeton d'un cas d'une connexion d'application à en-têtes
        joints (`oauth2_client_credentials` avec `parts`) ou à champs supplémentaires de la demande
        de jeton (`token_params`) : `credentials.parts` fictives s'il y a des parties, demande
        attendue au point de jeton déclaré (champs supplémentaires cherchés dans son formulaire :
        identifiant du client d'essai `client-essai` ou texte fixe déclaré) et réponse servie (jeton `jeton-essai` d'une
        heure)."""
        config = (self.settings.get("cases") or {}).get("config") or {}
        path = urlparse(str(auth.get("token_url") or "")).path or "/"
        for label, value in config.items():
            path = path.replace("{" + label + "}", quote(as_text(value), safe="-._~"))
        if "{" in path:
            raise GenerateError("[auth] oauth2_client_credentials : étiquette du point de jeton à donner dans [cases] config")
        request: dict = {"method": "POST", "path": path}
        params = auth.get("token_params") or []
        if params:
            unknown = sorted({str(p.get("source")) for p in params if "value" not in p} - {"client_id"})
            if unknown:
                raise GenerateError(f"[auth] token_params : source inconnue {', '.join(unknown)} (client_id ou texte fixe value attendu)")
            request["body_contains"] = ["grant_type=client_credentials"] + [f"{p['name']}={quote_plus(str(p.get('value', TEST_CLIENT_ID)), safe='*')}" for p in params]
        token = {
            "token": {
                "request": request,
                "response": {"status": 200, "headers": {"content-type": "application/json"},
                             "body": {"access_token": TEST_SECRET["bearer"], "token_type": "Bearer", "expires_in": 3600}},
            },
        }
        if auth.get("parts"):
            token = {"credentials": {"parts": self.case_parts(auth)}, **token}
        return token

    @staticmethod
    def case_signature(auth: dict, request: dict) -> dict | None:
        """Signature HTTP attendue d'un cas dont le moyen signe ses requêtes (`request_signature`,
        CONNECTORS.md §8.3) : identifiant de la clé (identifiant du client d'essai) et composants
        signés, `digest` quand la requête a un corps, identifiant de requête s'il est déclaré."""
        declared = auth.get("request_signature")
        if not declared:
            return None
        components = ["(request-target)", "date"]
        if any(key.startswith("body_") and value is not None for key, value in request.items()):
            components.append("digest")
        if declared.get("request_id_header"):
            components.append(declared["request_id_header"].lower())
        return {"key_id": TEST_CLIENT_ID, "headers": " ".join(components)}

    def session_login(self, auth: dict) -> dict:
        """Parties saisies et appel de connexion d'un cas du moyen `session` (CONNECTORS.md §8.1,
        §10) : `credentials.parts` fictives, requête de connexion attendue (gabarit du corps rempli
        par les parties et la configuration du cas, en-têtes déclarés) et réponse servie (jeton au
        pointeur déclaré, durée `ttl_seconds` ou échéance `{window_end}` remplacée au rejeu)."""
        login = auth.get("login") or {}
        config = (self.settings.get("cases") or {}).get("config") or {}
        parts = self.case_parts(auth)

        def leaf(value):
            if isinstance(value, str) and value.startswith("secret."):
                if value[7:] not in parts:
                    raise GenerateError(f"[auth] session : partie {value[7:]} absente de parts")
                return parts[value[7:]]
            if isinstance(value, str) and value.startswith("config."):
                if value[7:] not in config:
                    raise GenerateError(f"[auth] session : champ {value[7:]} à donner dans [cases] config")
                return config[value[7:]]
            if isinstance(value, dict) and set(value) == {"$value"}:
                return value["$value"]
            if isinstance(value, dict):
                return {k: leaf(v) for k, v in value.items()}
            if isinstance(value, list):
                return [leaf(v) for v in value]
            return value

        body = login.get("body") or {}
        get = login.get("method") == "GET"
        url = str(login.get("url") or "")
        path = urlparse(url).path or "/"
        for label, value in config.items():
            path = path.replace("{" + label + "}", quote(as_text(value), safe="-._~"))
        if "{" in path:
            raise GenerateError("[auth] session : étiquette de l'adresse de connexion à donner dans [cases] config")
        request: dict = {"method": "GET" if get else "POST", "path": path}
        headers = {}
        for header in login.get("headers") or []:
            headers[header["name"].lower()] = self.composed_header(header, parts)
        if get and not body:
            # Appel de connexion en GET : valeurs saisies dans les en-têtes seulement
            request["headers"] = headers
        elif "json" in body:
            headers["content-type"] = "application/json"
            request["headers"] = headers
            request["body_json"] = leaf(body["json"])
        elif "form" in body:
            headers["content-type"] = "application/x-www-form-urlencoded"
            request["headers"] = headers
            request["body_form"] = {k: as_text(leaf(v)) for k, v in body["form"].items()}
        else:
            raise GenerateError("[auth] session : corps de connexion json ou form attendu")
        served: dict = {}
        for pointer in (login.get("token"), login.get("expires_in"), login.get("expires_at")):
            if pointer is not None and (not str(pointer).startswith("/") or "" in str(pointer).split("/")[1:]):
                raise GenerateError(f"[auth] session : pointeur JSON refusé : {pointer!r}")
        if not login.get("token"):
            raise GenerateError("[auth] session : pointeur du jeton attendu (login.token)")
        pointer_set(served, login["token"], TEST_SECRET["session"])
        if login.get("expires_in"):
            pointer_set(served, login["expires_in"], login.get("ttl_seconds"))
        if login.get("expires_at"):
            pointer_set(served, login["expires_at"], "{window_end}")
        return {
            "credentials": {"parts": parts},
            "login": {"request": request, "response": {"status": 200, "headers": {"content-type": "application/json"}, "body": served}},
        }

    def resumed_case(self, out: dict, name: str, case: dict, field: str, model: dict) -> None:
        """Cas d'une lecture « delta » reprise : l'adresse gardée est appelée telle quelle, la
        dernière page rend la suivante ([pagination.resume])."""
        path = case["request"]["path"]
        base = f"https://{urlparse(self.base).hostname}{path}"
        resumed = {k: copy.deepcopy(v) for k, v in case.items() if k not in ("output", "next", "response", "input", "request")}
        required = {k: v for k, v in case["input"].items() if model["fields_required"].get(k)}
        kept = self.resume["keep"]
        body: dict = {}
        pointer_set(body, model["output"]["pointer"], [])
        for pointer in kept.values():
            pointer_set(body, pointer, f"{base}?suite=suivante")
        out[f"{name}.resume.json"] = {
            **resumed, "input": {**required, field: f"{base}?suite=gardee"},
            "request": {**{k: v for k, v in case["request"].items() if k != "query"}, "query": {"suite": "gardee"}},
            "response": {"status": 200, "headers": {"content-type": "application/json"}, "body": body},
            "output": {model["output"]["key"]: [], **{key: f"{base}?suite=suivante" for key in kept}},
        }

    def cases(self, names: dict, models: dict, operations: list[Operation], auth_entries: list[dict]) -> dict[str, dict]:
        auth = self.case_auth(auth_entries)
        session = self.session_login(auth) if auth["kind"] == "session" else None
        self.replace_used: set[str] = set()
        # Connexion d'application à en-têtes joints ou à champs supplémentaires de la demande de
        # jeton : créée par le rejeu (avec ses parties), jeton demandé au point de jeton servi
        # par le cas (jamais un jeton OAuth rangé)
        application = (self.application_token(auth)
                       if auth["kind"] == "oauth2_client_credentials" and (auth.get("parts") or auth.get("token_params")) else None)
        connection = "application" if application else "oauth" if auth["kind"].startswith("oauth2") else "static"
        out: dict[str, dict] = {}
        first_of_service: dict[str, str] = {}
        emptied: set[str] = set()
        resumable: set[str] = set()
        for operation in operations:
            name = names[operation.key]
            model = models[name]
            # Entrée de premier niveau à null : liée comme absente par les opérations déclarées
            values = {k: v for k, v in self.fictional(without_tokens(self.example_input(operation, model))).items() if v is not None}
            for one in self.header_inputs:
                # En-tête exigé que la description tait ([[inputs.headers]]) : valeur fictive
                field = model["headers"].get(one["header"])
                if field and model["fields_required"].get(field):
                    values.setdefault(field, (one.get("values") or ["exemple"])[0])
            # Entrées du cas fixées par les réglages ([cases.input.<opération>]) : exemple de la
            # spécification contraire à son propre schéma (motif, énumération, type)
            given = (self.settings.get("cases", {}).get("input") or {}).get(name)
            if given is not None:
                values.update(given)
                self.ctx.note("cases", f"{name} : entrées du cas fixées par les réglages ({', '.join(sorted(given))})")
            body = self.fictional(without_tokens(self.response_body(operation, model)))
            if model["errors"].get("partial") and isinstance(body, dict):
                # Réussite : sans la propriété qui dit un refus partiel
                body.pop(model["errors"]["partial"][1:], None)
            status = next((int(c) for c in ("200", "201", "202", "203") if c in (operation.raw.get("responses") or {})), 200)
            headers = {"content-type": JSON_API if operation.json_api_response else "application/json"}
            if model.get("media") in ("download", "content"):
                # Contenu binaire : rendu { size, content_type, content_base64 } (le faux
                # fournisseur sert le texte JSON du corps du cas)
                body, headers = MEDIA_EXAMPLE_TEXT, {"content-type": "application/octet-stream"}
            elif model.get("media") == "text":
                body, headers = MEDIA_EXAMPLE_TEXT, {"content-type": "text/plain; charset=utf-8"}
            for header in ((model["output"] or {}).get("headers") or {}).values():
                headers.setdefault(header, f"{self.case_base()}/operations/essai")
            if (model["pagination"] or {}).get("next_header"):
                headers[model["pagination"]["next_header"]] = "c2"
            if (model["pagination"] or {}).get("style") == "link_header":
                headers["link"] = f"<{self.case_base()}/page-2>; rel=\"next\""
            case: dict = {"connection": connection}
            if connection == "oauth":
                case["scopes"] = model["scopes"]
            else:
                case["auth_mode"] = auth["kind"]
            # Configuration de la connexion des cas ([cases] config : étiquettes d'adresse,
            # boutique de l'adresse de base de Shopify, compte et environnement de Lucca ; pour une
            # connexion OAuth, valeurs des étiquettes d'adresse de la connexion)
            if self.settings.get("cases", {}).get("config"):
                case["config"] = dict(self.settings["cases"]["config"])
            if self.chosen_address:
                case["config"] = {**case.get("config", {}), "base_url": self.base}
            if session is not None and not self.unauthenticated(operation):
                case.update(copy.deepcopy(session))
            if application is not None:
                case.update(copy.deepcopy(application))
            if auth["kind"] == "oauth2_code" and self.joined_headers(auth, self.case_host(model)):
                # En-tête secret joint au jeton délégué (developer-token de Google Ads) : parties
                # rangées avec le secret client de l'application du cas
                case["credentials"] = {"parts": self.case_parts(auth)}
            if auth["kind"] in ("composite_key", "body_key") and not self.unauthenticated(operation):
                # Clé composée ou champs du corps : parties fictives saisies à la création de la connexion du cas
                case["credentials"] = {"parts": self.case_parts(auth)}
            case["input"] = values
            case["request"] = self.expected_request(operation, model, values, auth)
            signature = self.case_signature(auth, case["request"])
            if signature is not None:
                case["signature"] = signature
            case["response"] = {"status": status, "headers": headers, "body": body}
            if model.get("media") == "text":
                result, following = json.dumps(body, ensure_ascii=False), None
            elif model.get("media") in ("download", "content"):
                served = json.dumps(body).encode("utf-8")
                result, following = {"size": len(served), "content_type": "application/octet-stream",
                                     "content_base64": base64.b64encode(served).decode("ascii")}, None
            else:
                result, following, _ = self.expected_output(model, body, headers, values)
            case["output"] = result
            if following is not None:
                case["next"] = following
            out[f"{name}.json"] = case
            suffixes = (model.get("redirect") or {}).get("suffixes")
            if suffixes:
                # Contenu servi par l'adresse d'une redirection (302), suivie une fois sans le jeton
                served = f"essai.{suffixes[0]}"
                case["redirect"] = {"request": {"method": "GET", "path": f"/contenu/{name}", "query": {"cle": "exemple"}, "host": served},
                                    "response": {"status": 200, "headers": headers, "body": body}}
                case["response"] = {"status": 302, "headers": {"location": f"https://{served}/contenu/{name}?cle=exemple"}, "body": {}}
            resumed = str((model["pagination"] or {}).get("resume") or "")[len("input."):]
            if resumed and resumed not in resumable:
                resumable.add(resumed)
                self.resumed_case(out, name, case, resumed, model)
            if "empty" in (model["output"] or {}) and model["service"] not in emptied:
                # Liste vide omise par le service (protobuf en JSON) : un cas par service
                emptied.add(model["service"])
                out[f"{name}.empty.json"] = {**{k: copy.deepcopy(v) for k, v in case.items() if k not in ("output", "next", "response")},
                                             "response": {"status": status, "headers": dict(headers), "body": {}},
                                             "output": {model["output"]["key"]: []} if model["output"].get("key") else []}
            if model["errors"].get("partial"):
                # Lot en partie refusé, rendu dans un 2xx : un refus, jamais un succès
                refused: dict = {}
                told = self.spec.flatten((operation.response_schema.get("properties") or {}).get(model["errors"]["partial"][1:]) or {})[0]
                pointer_set(refused, model["errors"]["partial"],
                            [{"index": 0, "errors": [{"reason": "invalid"}]}] if told.get("type") == "array" else {"code": 3, "message": "exemple"})
                out[f"{name}.partial.json"] = {**{k: copy.deepcopy(v) for k, v in case.items() if k not in ("output", "next", "response")},
                                               "response": {"status": status, "headers": dict(headers), "body": refused},
                                               "error": "CONNECT_REMOTE_REJECTED"}
            first_of_service.setdefault(model["service"], name)
        unknown = sorted(set(self.settings.get("cases", {}).get("input") or {}) - {names[o.key] for o in operations})
        if unknown:
            raise GenerateError(f"[cases.input] opérations inconnues : {', '.join(unknown)}")
        unused = sorted(set(self.case_replace) - self.replace_used)
        if unused:
            raise GenerateError(f"[cases.replace] textes absents des exemples : {', '.join(unused)}")
        if self.case_replace:
            self.ctx.note("cases", f"textes d'exemple remplacés par des textes fictifs ([cases.replace]) : {len(self.case_replace)}")
        for service, name in first_of_service.items():
            base = out[f"{name}.json"]
            style = models[name]["errors"]
            for status, code in ((404, "CONNECT_REMOTE_REJECTED"), (429, "CONNECT_REMOTE_RATE_LIMITED")):
                case = {k: copy.deepcopy(v) for k, v in base.items() if k not in ("output", "next", "response")}
                headers = {"content-type": JSON_API if base["response"]["headers"]["content-type"] == JSON_API else "application/json"}
                if status == 429:
                    headers["retry-after"] = "0"
                    case["requests"] = 3
                body = error_body(style, status)
                if headers["content-type"] == JSON_API:
                    # Erreurs JSON:API : liste d'objets { status, code }
                    body = {"errors": [{"status": str(status), "code": "not_found" if status == 404 else "rate_limited"}]}
                case["response"] = {"status": status, "headers": headers, "body": body}
                case["error"] = code
                out[f"{name}.{status}.json"] = case
        return out

    # -- assemblage ----------------------------------------------------------

    def run(self, previous: "Previous") -> "Result":
        connector = self.settings.get("connector", {})
        self.base = self.base_url()
        self.chosen_address = connector.get("destination") == "user_chosen"
        if connector.get("destination") not in (None, "user_chosen"):
            raise GenerateError("[connector] destination : user_chosen, ou absente")
        parsed = urlparse(self.base)
        if self.chosen_address and "{" in self.base:
            raise GenerateError("[connector] destination user_chosen : adresse d'exemple sans étiquette attendue")
        hosts = {parsed.hostname}
        # Choix fermés d'hôtes ({region.api}, lot M4 ; étiquettes écrites dans connector.json) :
        # chaque hôte d'un choix est un hôte exact du connecteur
        labels = previous.header.get("address_labels") or {}
        self.host_choices = {name: label["hosts"] for name, label in labels.items() if label.get("hosts")}
        self.host_defaults = {name: label.get("default") for name, label in labels.items() if label.get("hosts")}
        for choices in self.host_choices.values():
            for texts in choices.values():
                hosts.update(texts.values())
        auth_entries = self.auth(hosts)
        secret_header = next((a.get("header") for a in auth_entries if a.get("apply") == "api_key_header"), None)
        schemes = (self.spec.document.get("components") or {}).get("securitySchemes") or {}
        oauth_schemes = {k for k, v in schemes.items() if self.spec.resolve(v).get("type") == "oauth2"}
        operations, excluded = self.collect(parsed.path.rstrip("/"))
        names = self.names(operations)
        self.names_by_key = names
        for operation in operations:
            own = self.operation_base(operation.raw)
            if own:
                hosts.add(urlparse(own).hostname)
        services: dict[str, list[dict]] = {}
        models: dict[str, dict] = {}
        rows = []
        for operation in operations:
            name = names[operation.key]
            service = self.service_of(operation)
            declaration, model = self.declare(name, operation, service, oauth_schemes, secret_header)
            model["name"] = name
            services.setdefault(service, []).append(declaration)
            models[name] = model
            rows.append((service, name, operation))
        if self.unlisted:
            raise GenerateError("pagination sans liste d'éléments désignée (la page suivante ne serait jamais demandée) : "
                                + " ; ".join(self.unlisted)
                                + ". Désigner la liste ([output.operations] { pointer, key }, ou [pagination.operations] items),"
                                  " ou retirer la pagination ([pagination.operations] style = \"none\")")
        unknown_defaults = sorted(f"{o}.{f}" for o, given in self.input_defaults.items() for f in given if (o, f) not in self.defaults_used)
        if unknown_defaults:
            raise GenerateError(f"[inputs.defaults] : entrées inconnues : {', '.join(unknown_defaults)}")
        if self.headers_fixed - self.headers_fixed_used:
            raise GenerateError(f"[inputs] headers_fixed : en-têtes jamais rencontrés : {', '.join(sorted(self.headers_fixed - self.headers_fixed_used))}")
        unknown_maximums = sorted(set(self.input_maximums) - self.maximums_used)
        if unknown_maximums:
            raise GenerateError(f"[inputs.maximums] : entrées inconnues : {', '.join(unknown_maximums)}")
        unknown_patterns = sorted(set(self.input_patterns) - self.patterns_used)
        if unknown_patterns:
            raise GenerateError(f"[inputs.patterns] : paramètres inconnus : {', '.join(unknown_patterns)}")
        unknown_omitted = sorted(set((self.settings.get("inputs") or {}).get("body_omitted") or {}) - self.body_omitted_used)
        if unknown_omitted:
            raise GenerateError(f"[inputs.body_omitted] : opérations inconnues ou exclues : {', '.join(unknown_omitted)}")
        scoped = [q for q in (self.settings.get("inputs") or {}).get("query_omitted", []) if re.match(r"[a-z][a-z0-9_]*:", str(q))]
        unknown_scoped = sorted(q for q in scoped if q.split(":", 1)[0] not in set(names.values()))
        if unknown_scoped:
            raise GenerateError(f"[inputs] query_omitted : opérations inconnues ou exclues : {', '.join(unknown_scoped)}")
        if (self.settings.get("inputs") or {}).get("single_root") and not self.single_root_used:
            raise GenerateError("[inputs] single_root : aucun corps qui soit une liste d'objets")
        unknown_items = sorted(set((self.settings.get("inputs") or {}).get("single_items") or []) - self.single_items_used)
        if unknown_items:
            raise GenerateError(f"[inputs] single_items : aucune liste de ce nom dans un corps JSON : {', '.join(unknown_items)}")
        unknown_texts = sorted(set((self.settings.get("inputs") or {}).get("form_texts") or []) - self.spec.form_texts_used)
        if unknown_texts:
            raise GenerateError(f"[inputs] form_texts : listes ou objets d'un formulaire jamais rencontrés : {', '.join(unknown_texts)}")
        unknown_base64 = sorted(self.spec.base64_names - self.spec.base64_used)
        if unknown_base64:
            raise GenerateError(f"[inputs] base64_content : propriétés jamais rencontrées : {', '.join(unknown_base64)}")
        unknown_patterns = sorted(set(self.spec.body_patterns) - self.spec.body_patterns_used)
        if unknown_patterns:
            raise GenerateError(f"[inputs.body_patterns] : champs inconnus : {', '.join(unknown_patterns)}")
        unknown_lists = sorted(set(self.spec.list_lengths) - self.spec.list_lengths_used)
        if unknown_lists:
            raise GenerateError(f"[inputs.list_lengths] : listes jamais rencontrées : {', '.join(unknown_lists)}")
        unknown_lengths = sorted(set(self.spec.text_lengths) - self.spec.text_lengths_used)
        if unknown_lengths:
            raise GenerateError(f"[inputs.text_lengths] : champs de texte sans maxLength jamais rencontrés : {', '.join(unknown_lengths)}")
        self.check_extras()
        unknown_double = sorted(self.double_encoded - self.double_encoded_used)
        if unknown_double:
            raise GenerateError(f"[paths] double_encode : paramètres de chemin inconnus : {', '.join(unknown_double)}")
        if self.unsized:
            self.ctx.note("pagination", f"{len(self.unsized)} listes sans maximum connu de taille de page, terminées sur une page vide : {', '.join(sorted(self.unsized))}")
        if self.undescribed:
            self.ctx.note("output", f"{len(self.undescribed)} succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : {', '.join(sorted(self.undescribed))}")
        unknown_formats = sorted(set((self.settings.get("output") or {}).get("formats") or {}) - set(models))
        if unknown_formats:
            raise GenerateError(f"[output.formats] : opérations inconnues : {', '.join(unknown_formats)}")
        declared_brackets = (self.settings.get("inputs") or {}).get("bracket_lists", [])
        unknown_brackets = sorted(set(declared_brackets) - self.brackets_used)
        if unknown_brackets:
            raise GenerateError(f"[inputs] bracket_lists : paramètres inconnus ou qui ne sont pas des listes : {', '.join(unknown_brackets)}")
        if declared_brackets:
            self.ctx.note("inputs", "listes de requête écrites à crochets (réglages [inputs] bracket_lists) : " + ", ".join(f"{n}[]" for n in sorted(declared_brackets)))
        named_commas = (self.settings.get("inputs") or {}).get("comma_lists")
        unknown_commas = sorted(set(named_commas) - self.commas_used) if isinstance(named_commas, list) else []
        if unknown_commas:
            raise GenerateError(f"[inputs] comma_lists : paramètres inconnus : {', '.join(unknown_commas)}")
        if self.commas_unset:
            raise GenerateError("listes de requête que la description écrit « a,b,c » (explode: false), à régler par [inputs] comma_lists = true : "
                                + ", ".join(sorted(self.commas_unset)))
        unknown_free = sorted(self.ctx.free_objects - self.ctx.free_objects_used)
        if unknown_free:
            raise GenerateError(f"[inputs] free_objects : propriétés objets inconnues : {', '.join(unknown_free)}")
        for section, configured, used in (("[inputs.keep_marked]", self.keep_marked, self.keep_used),
                                          ("[inputs.odata_bind]", self.odata_bind, self.bind_used)):
            unknown = sorted(set(configured) - used)
            if unknown:
                raise GenerateError(f"{section} : opérations inconnues ou sans corps d'objet : {', '.join(unknown)}")
        unknown_auth = sorted(set(self.auth_operations) - self.auth_operations_used)
        if unknown_auth:
            raise GenerateError(f"[auth.operations] : opérations inconnues ou sans authentification : {', '.join(unknown_auth)}")
        keep = set(self.settings.get("keep", []))
        kept_ops = previous.hand_written(keep)
        for service, ops in kept_ops.items():
            for op in ops:
                if any(op["id"] == d["id"] for s in services.values() for d in s):
                    raise GenerateError(f"opération écrite à la main {op['id']} : même nom qu'une opération générée")
            services.setdefault(service, []).extend(ops)
        order = [s.get("id") for s in self.settings.get("services", {}).get("labels_order", [])] or list(self.settings.get("services", {}).get("labels", {}))
        service_ids = sorted(services, key=lambda s: (order.index(s) if s in order else len(order), s))
        if not service_ids:
            raise GenerateError("aucune opération retenue")
        for service in service_ids:
            if not is_snake(service):
                raise GenerateError(f"service {service} : snake_case attendu ([services.map] ou [[services.prefix]])")
        tag_texts = {snake(t.get("name", "")): t for t in self.spec.document.get("tags", []) if isinstance(t, dict)}
        service_entries = []
        for service in service_ids:
            labels = dict(self.settings.get("services", {}).get("labels", {}).get(service, {}))
            if not labels.get("en"):
                labels["en"] = (tag_texts.get(service, {}).get("name") or previous.service_label(service, "en") or service)[:200]
            if not labels.get("fr"):
                labels["fr"] = previous.service_label(service, "fr") if service in kept_ops else None
            if not labels.get("fr"):
                labels["fr"] = (PLACEHOLDER_FR + labels["en"])[:200]
            service_entries.append({"id": service, "labels": {"fr": labels["fr"], "en": labels["en"]}})
        header: dict = {
            "id": self.id,
            "version": "0.0.0",
            "labels": {"name": f"connect.{self.id}.name", "description": f"connect.{self.id}.description"},
            "categories": list(connector.get("categories", [])),
            "stability": connector.get("stability", "beta"),
        }
        if connector.get("documentation"):
            header["documentation"] = connector["documentation"]
        for key, value in previous.header.items():
            if key in ("maintainers",):
                header[key] = value
        suffixes = list(connector.get("host_suffixes", []))
        # Hôte à étiquettes d'adresse ({account}.{environment}.net de Lucca) : jamais un hôte
        # exact, couvert par les suffixes déclarés (host_suffixes, contrôlés à chaque appel)
        header["hosts"] = {"exact": sorted(h for h in hosts if h and "{" not in h and not any(h == s or h.endswith("." + s) for s in suffixes)), "suffixes": suffixes}
        header["base_url"] = self.base
        if self.chosen_address:
            # Adresse saisie à la connexion (config.base_url, hôte permis par l'installation)
            header["destination"] = "user_chosen"
            del header["hosts"], header["base_url"]
        for key in ("destination", "address_labels"):
            if key in previous.header:
                header[key] = previous.header[key]
        auth_entries = self.offered_scopes(auth_entries)
        header["auth"] = auth_entries
        if "rate_limit" in self.settings:
            header["rate_limit"] = dict(self.settings["rate_limit"])
        generated_ids = {d["id"] for s in services.values() for d in s}
        test = self.settings.get("test", {}).get("operation")
        if test is None:
            test = next((names[o.key] for o in operations if o.effect == "read" and not any(f.get("required") for f in models[names[o.key]]["fields"].values())), None)
        if test:
            header["test"] = {"operation": test}
        whoami = self.settings.get("whoami", {}).get("operation")
        if whoami:
            header["whoami"] = {"operation": whoami}
        for reference in (test, whoami):
            if reference and reference not in generated_ids:
                raise GenerateError(f"[test] / [whoami] : opération inconnue {reference}")
        header["services"] = service_entries
        # Déclencheurs écrits à la main (webhooks, interrogation) : gardés tels quels
        if "triggers" in previous.header:
            header["triggers"] = previous.header["triggers"]
        files: dict[str, str] = {}
        service_files = {s: {"operations": services[s]} for s in service_ids}
        changes = previous.diff(service_files, header, keep_ids={op["id"] for ops in kept_ops.values() for op in ops})
        header["version"] = previous.next_version(changes, connector.get("version", "0.1.0"))
        files["connector.json"] = dump(header)
        for service in service_ids:
            files[f"services/{service}.json"] = dump(service_files[service])
        cases = self.cases(names, models, operations, auth_entries)
        self.check_secrets(cases, models, {op["id"] for ops in kept_ops.values() for op in ops})
        self.check_secret_inputs([op for ops in services.values() for op in ops])
        cases = {name: dump(case) for name, case in cases.items()}
        self.review(operations, names, models, header, auth_entries)
        declared = {d["id"]: d for ops in services.values() for d in ops}
        files["coverage.md"] = self.coverage(header, rows, declared, excluded, changes, previous)
        files["generate.toml"] = update_names(previous.settings_text, {o.key: names[o.key] for o in operations})
        return Result(files, cases, changes, header["version"])

    def review(self, operations, names, models, header, auth_entries) -> None:
        kinds = ", ".join(a["kind"] for a in auth_entries)
        self.ctx.note("auth", f"moyens {kinds} : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai {header.get('test', {}).get('operation', 'absent')} ; « qui suis-je » {header.get('whoami', {}).get('operation', 'absent')}")
        rate = header.get("rate_limit")
        self.ctx.note("rate_limit", f"débit {'déclaré : ' + json.dumps(rate, ensure_ascii=False, sort_keys=True) if rate else 'non déclaré'} (documentation du service) et limites des réponses (4 Mio)")
        source = self.settings.get("source", {})
        self.ctx.note("license", f"licence de la spécification : {source.get('license', 'non notée')}")
        if self.permissions is not None:
            table = self.settings["permissions"]
            counts = self.permission_counts
            self.ctx.note("license", f"licence de la table des permissions : {table.get('license', 'non notée')}")
            self.ctx.note("scopes", "portées déléguées lues dans la table des permissions ([permissions]) : "
                          f"{counts.get('exact', 0)} opérations à permission exigée lue pour leur chemin, "
                          f"{counts.get('parent', 0)} lue pour la collection parente, "
                          f"{counts.get('application', 0)} à permissions d'application seulement et "
                          f"{counts.get('absent', 0)} absentes de la table (aucune portée exigée : un refus du fournisseur rend CONNECT_SCOPE_MISSING) ; "
                          "permission de moindre privilège exigée (least, sinon la plus étroite), les plus larges offertes à l'autorisation (offered_scopes) ; "
                          "connexion d'application (client_credentials, portée .default) : aucune portée contrôlée à l'appel")
        redacted: dict[str, int] = {}
        for model in models.values():
            for field in model["redact"]:
                redacted[field] = redacted.get(field, 0) + 1
        if redacted:
            self.ctx.note("secrets", "champs secrets retirés des réponses (output.redact) : " + ", ".join(f"{f} ({n})" for f, n in sorted(redacted.items())))
        if self.secret_exceptions:
            self.ctx.note("secrets", "champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : " + ", ".join(sorted(self.secret_exceptions)))
        if self.secret_inputs:
            self.ctx.note("secrets", "entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : " + ", ".join(sorted(self.secret_inputs)))
        self.ctx.note("i18n", f"clés lyxal_i18n connect.{self.id}.name, connect.{self.id}.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)")
        sensitive = sorted(names[o.key] for o in operations if o.effect == "write" and
                           (o.method == "delete" or re.search(r"pay|refund|transfer|charge|virement|paiement|remboursement|payout",
                                                              o.path + " " + (o.operation_id or ""), re.I)
                            or ((o.rpc or o.graphql) and re.search(r"delete|remove|destroy|purge", o.key, re.I))))
        # Écritures sensibles que ni la méthode ni le chemin ne désignent ([writes] sensitive, lot
        # C4 : création d'une facture, envoi d'un document au client) : nommées par les réglages
        declared = self.settings.get("writes", {}).get("sensitive") or []
        if not isinstance(declared, list) or not all(isinstance(n, str) for n in declared):
            raise GenerateError("[writes] sensitive : liste de noms d'opérations attendue")
        writes = {names[o.key] for o in operations if o.effect == "write"}
        idempotent = self.settings.get("writes", {}).get("idempotent")
        if idempotent is not None and (not isinstance(idempotent, list) or not idempotent or set(idempotent) - writes
                                       or not self.settings["writes"].get("idempotency_header")):
            raise GenerateError("[writes] idempotent : liste d'écritures générées attendue, avec idempotency_header")
        for entry in declared:
            if entry not in writes:
                raise GenerateError(f"[writes] sensitive : {entry} n'est pas une écriture générée")
        sensitive = sorted(set(sensitive) | set(declared))
        if sensitive:
            self.ctx.note("sensitive", "écritures sensibles (portées distinctes, désactivables, idempotence) : " + ", ".join(sensitive))
        polling = []
        for operation in operations:
            if operation.effect != "read" or models[names[operation.key]]["output"] is None:
                continue
            filters = [p.get("name") for p in operation.params("query")
                       if re.search(r"(created|updated|modified)(\[gte?\]|_since|_after|_from|Since|After)|^since$|^updated_after$", p.get("name", ""))]
            if filters:
                polling.append(f"{names[operation.key]} ({', '.join(filters)})")
        if polling:
            self.ctx.note("polling", "déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : " + "; ".join(polling))
        webhooks = sorted((self.spec.document.get("webhooks") or {}).keys())
        callbacks = sorted({c for o in operations for c in o.callbacks})
        if webhooks or callbacks:
            self.ctx.note("webhooks", "webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : " + ", ".join(webhooks + [f"rappel {c}" for c in callbacks]))
        missing = sorted(n for n in models if n not in self.settings.get("labels_fr", {}))
        if missing:
            self.ctx.note("labels_fr", "libellés français à écrire dans [labels_fr] (verbe à l'infinitif, scripts/connect/glossaire.toml) : " + ", ".join(missing))
        services_fr = sorted(s for s in {m["service"] for m in models.values()} if not self.settings.get("services", {}).get("labels", {}).get(s, {}).get("fr"))
        if services_fr:
            self.ctx.note("labels_fr", "libellés français des services à écrire dans [services.labels.<service>] : " + ", ".join(services_fr))
        for missing_rule in sorted(self.ctx.missing_core):
            self.ctx.note("core", f"règle manquante du Core (signalée au CTO, non ajoutée) : {missing_rule}")

    def coverage(self, header, rows, declared, excluded, changes, previous) -> str:
        info = self.info
        source = self.settings.get("source", {})
        lines = [
            f"# Couverture du connecteur `{self.id}`",
            "",
            "Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf",
            "les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).",
            "",
            f"* Spécification : {info.get('title', '?')}, version `{info.get('version', '?')}` ({self.spec_kind})",
            f"* Empreinte de la spécification : `{spec_fingerprint(self.spec_path)}`",
            f"* Source : {source.get('url', 'non notée')}",
            f"* Licence de la spécification : {source.get('license', 'non notée')}",
        ]
        if self.permissions_path is not None:
            lines.append(f"* Table des permissions : {self.settings['permissions'].get('url', 'non notée')}, "
                         f"empreinte `{spec_fingerprint(self.permissions_path)}`")
        lines += [
            f"* Version du connecteur : `{header['version']}`",
            f"* Opérations : {len(rows)} générées, {len(excluded)} exclues",
            "",
            "## Opérations couvertes",
            "",
            "| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |",
            "| :--- | :--- | :--- | :--- | :--- | :--- |",
        ]
        for service, name, operation in sorted(rows, key=lambda r: (r[0], r[1])):
            declaration = declared[name]
            paging = declaration.get("pagination", {}).get("style", "—")
            lines.append(f"| `{service}` | `{name}` | `{operation.key}` | "
                         f"{declaration['effect']} | {paging} | {declaration['errors']['style'] if 'errors' in declaration else 'fonction propre'} |")
        kept = sorted(set(declared) - {name for _, name, _ in rows})
        if kept:
            lines += ["", "Écrites à la main et gardées : " + ", ".join(f"`{k}`" for k in kept) + "."]
        lines += ["", "## Opérations exclues", ""]
        listed = [e for e in excluded if e[2] != "périmètre"]
        if listed:
            lines += ["| Méthode et chemin | Raison | Origine |", "| :--- | :--- | :--- |"]
            lines += [f"| `{key}` | {reason} | {origin} |" for key, reason, origin in sorted(listed)]
        # Hors du périmètre retenu ([scope]) : comptées par raison, non listées une à une
        outside: dict[str, int] = {}
        for _, reason, origin in excluded:
            if origin == "périmètre":
                outside[reason] = outside.get(reason, 0) + 1
        if outside:
            if listed:
                lines.append("")
            lines += ["Hors du périmètre retenu (`[scope]` des réglages), par raison :", "",
                      "| Raison | Opérations |", "| :--- | ---: |"]
            lines += [f"| {reason} | {count} |" for reason, count in sorted(outside.items(), key=lambda item: (-item[1], item[0]))]
        if not excluded:
            lines.append("Aucune.")
        automatic = [key for key, _, origin in excluded if origin == "automatique"]
        if automatic:
            self.ctx.note("excluded", "exclusions automatiques à confirmer (ou opérations à écrire à la main) : " + ", ".join(sorted(automatic)))
        lines += ["", "## Écarts depuis la génération précédente", ""]
        if changes.changed or previous.changes_section is None:
            lines += changes.describe(header["version"], info.get("version", "?"))
        else:
            lines += previous.changes_section
        lines += ["", "## Points à relire", ""]
        checked = previous.checked
        for key in sorted(self.ctx.notes):
            text = f"`{key}` : " + " ; ".join(sorted(self.ctx.notes[key]))
            mark = "x" if text in checked else " "
            lines.append(f"- [{mark}] {text}")
        return "\n".join(lines) + "\n"


def as_text(value) -> str:
    """Texte d'un paramètre, d'un en-tête ou d'un segment (règle des opérations déclarées)."""
    if value is True:
        return "true"
    if value is False:
        return "false"
    if isinstance(value, list):
        return [as_text(v) for v in value if v is not None]  # type: ignore[return-value]
    return str(value)


def bracket_pairs(value, prefix: str = "") -> dict[str, str]:
    """Champs d'un formulaire à clés imbriquées (encodeur form_brackets, calcul indépendant de
    celui de Rust) : objet en clé[membre], liste en clé[rang], booléen true / false, nombre en
    texte ; valeur nulle, objet ou liste vides omis."""
    out: dict[str, str] = {}
    if isinstance(value, dict):
        for key, item in value.items():
            out.update(bracket_pairs(item, f"{prefix}[{key}]" if prefix else str(key)))
    elif isinstance(value, list):
        for index, item in enumerate(value):
            out.update(bracket_pairs(item, f"{prefix}[{index}]"))
    elif value is not None:
        out[prefix] = as_text(value)
    return out


def expected_next(pagination: dict | None, body, headers: dict, data, values: dict, query: dict | None = None):
    """Page suivante attendue (contrat de la pagination déclarée, CONNECTORS.md §5).

    `query` : paramètres de requête, ou champs du corps (`field`), liés à une entrée ({ paramètre :
    entrée }) ; un décalage ou un numéro de page donné en entrée sert de départ à la première page.
    """
    if not pagination or pagination.get("style") == "none":
        return None
    style = pagination["style"]
    # Paramètre de requête, champ du corps JSON ou variable GraphQL de la page suivante
    slot = pagination.get("param") or pagination.get("field")
    if pagination.get("has_more") and pointer_get(body, pagination["has_more"]) is not True:
        return None
    if style in ("cursor_param", "page_token", "body_cursor", "continue_operation", "graphql_cursor"):
        # Curseur dans un en-tête de la réponse (next_header)
        cursor = headers.get(pagination["next_header"]) if "next_header" in pagination else pointer_get(body, pagination["next"])
        if cursor is None or isinstance(cursor, (dict, list)):
            return None
        cursor = as_text(cursor)
        if cursor == "":
            return None
        if pagination.get("stop_on_empty"):
            listed = pointer_get(body, pagination["items"]) if pagination.get("items") else data
            if not isinstance(listed, list) or not listed:
                return None
        if pagination.get("increasing"):
            # Borne entière qui dépasse celle de la page lue, ou l'entrée de l'appelant sur la première
            reached = values.get((query or {}).get(slot))
            floor = reached if isinstance(reached, int) and not isinstance(reached, bool) else 0
            if not cursor.isdigit() or int(cursor) <= floor:
                return None
        if pagination.get("tie"):
            # Curseur et départage, toujours ensemble
            second = as_text(pointer_get(body, pagination["tie"]["next"]))
            return {slot: cursor, pagination["tie"]["param"]: second}
        if style == "body_cursor" and pagination.get("increasing"):
            return {slot: int(cursor)}
        return {"cursor" if style == "continue_operation" else slot: cursor}
    if style == "next_url":
        # Adresse complète ou chemin absolu ; un mot nu (« null » d'un exemple) n'annonce aucune suite
        url = pointer_get(body, pagination["next"])
        return {"url": url} if isinstance(url, str) and (url.startswith("/") or "://" in url) else None
    if style == "link_header":
        link = headers.get("link", "")
        for part in link.split(","):
            if 'rel="next"' in part.lower() and "<" in part:
                url = part.split("<", 1)[1].split(">", 1)[0]
                return {"url": url} if url else None
        return None
    if pagination.get("step_by_size"):
        # Rang et total comptés avant que le service réunisse des lignes : seul le total finit
        size, total = pagination.get("size"), pointer_get(body, pagination["total"])
        if isinstance(size, str) and size.startswith("input."):
            size = values.get(size[len("input."):])
        first = values.get((query or {}).get(slot))
        if not isinstance(size, int) or size <= 0 or not isinstance(total, (int, float)) or isinstance(total, bool):
            return None
        rank = (first if isinstance(first, int) and not isinstance(first, bool) else pagination.get("start", 0)) + size
        return {slot: rank} if rank < total else None
    if style in ("offset_limit", "page_number"):
        items = pointer_get(body, pagination["items"]) if pagination.get("items") else data
        if not isinstance(items, list) or not items:
            return None
        size = pagination.get("size")
        if isinstance(size, str) and size.startswith("input."):
            size = values.get(size[len("input."):])
        sized = isinstance(size, (int, float)) and not isinstance(size, bool)
        first = values.get((query or {}).get(slot))
        given = isinstance(first, int) and not isinstance(first, bool)
        if pagination.get("total"):
            # Total déclaré : suite tant que les éléments lus restent sous le total
            total = pointer_get(body, pagination["total"])
            if not isinstance(total, (int, float)) or isinstance(total, bool):
                return None
            if style == "offset_limit":
                seen = (first if given else pagination.get("start", 0)) + len(items)
                return {slot: seen} if seen < total else None
            if not sized or size <= 0:
                return None
            start = pagination.get("start", 1)
            number = first if given else start
            return {slot: number + 1} if (number - start + 1) * size < total else None
        if sized and len(items) < size:
            return None
        if style == "offset_limit":
            return {slot: (first if given else pagination.get("start", 0)) + len(items)}
        return {slot: (first if given else pagination.get("start", 1)) + 1}
    return None


# Total d'une liste dans la réponse d'un cas enregistré (pagination.total)
CASE_TOTAL = 1000


def error_body(style: dict, status: int) -> dict:
    code = "not_found" if status == 404 else "rate_limited"
    kind = style.get("style")
    if kind == "stripe":
        return {"error": {"type": "invalid_request_error", "code": code, "message": "Erreur d'essai"}}
    if kind == "google":
        return {"error": {"code": status, "status": "NOT_FOUND" if status == 404 else "RESOURCE_EXHAUSTED", "message": "Erreur d'essai"}}
    if kind == "graph":
        return {"error": {"code": "itemNotFound" if status == 404 else "TooManyRequests", "message": "Erreur d'essai"}}
    if kind == "slack_ok":
        return {"ok": False, "error": code}
    if kind == "graphql_errors":
        return {"errors": [{"message": "Erreur d'essai", "extensions": {"code": "NOT_FOUND" if status == 404 else "THROTTLED"}}]}
    if kind == "json_pointer":
        body: dict = {}
        pointer_set(body, style["code"], code)
        return body
    return {"message": "Erreur d'essai"}


def dump(value) -> str:
    return json.dumps(value, ensure_ascii=False, indent=2) + "\n"


def toml_string(text: str) -> str:
    return json.dumps(text, ensure_ascii=False)


def update_names(settings_text: str, names: dict[str, str]) -> str:
    """Réécrit la table `[names]` (dernière table de `generate.toml`) : noms stables."""
    head = settings_text.split(NAMES_MARKER)[0].rstrip("\n")
    if re.search(r"^\[names\]", head, re.M):
        raise GenerateError(f"generate.toml : la table [names] doit suivre la ligne « {NAMES_MARKER} »")
    lines = [head, "", NAMES_MARKER, "[names]"]
    lines += [f"{toml_string(key)} = {toml_string(names[key])}" for key in sorted(names)]
    return "\n".join(lines) + "\n"


# ---------------------------------------------------------------------------
# Génération précédente, écarts, versions
# ---------------------------------------------------------------------------

class Changes:
    def __init__(self, first: bool):
        self.first = first
        self.added: list[str] = []
        self.removed: list[str] = []
        self.modified: list[str] = []
        self.new_required: list[str] = []
        self.header = False

    @property
    def changed(self) -> bool:
        return self.first or bool(self.added or self.removed or self.modified or self.header)

    @property
    def breaking(self) -> bool:
        return bool(self.removed or self.new_required)

    def describe(self, version: str, spec_version: str) -> list[str]:
        if self.first:
            return [f"Première génération (version `{version}`, spécification `{spec_version}`)."]
        lines = [f"Version `{version}` (spécification `{spec_version}`) : "
                 + ("rupture (opération retirée ou entrée obligatoire ajoutée)." if self.breaking else "ajouts ou modifications compatibles.")]
        for label, items in (("Ajoutées", self.added), ("Retirées", self.removed), ("Modifiées", self.modified),
                             ("Entrées obligatoires ajoutées", self.new_required)):
            if items:
                lines.append(f"* {label} : " + ", ".join(f"`{i}`" for i in items))
        if self.header:
            lines.append("* En-tête modifié (`connector.json`).")
        return lines

    def text(self) -> str:
        if self.first:
            return "première génération"
        if not self.changed:
            return "aucun écart"
        return "\n".join(self.describe("…", "…")[1:]) or "en-tête modifié"


# Choix fermé d'hôtes d'une étiquette d'adresse, à la place de tout l'hôte ({region.api}, lot M4)
LABELS_HOST = r"(?:\{[a-z][a-z0-9_]*\}\.)*"
CHOICE_HOST = r"\{([a-z][a-z0-9_]*)\.([a-z][a-z0-9_]*)\}"


class Previous:
    """Paquet déjà écrit (régénération) : version, opérations, rapport."""

    def __init__(self, directory: Path, settings_text: str):
        self.directory = directory
        self.settings_text = settings_text
        self.header: dict = {}
        self.services: dict[str, dict] = {}
        self.changes_section: list[str] | None = None
        self.checked: set[str] = set()
        header_file = directory / "connector.json"
        if header_file.exists():
            self.header = json.loads(header_file.read_text(encoding="utf-8"))
            for path in sorted((directory / "services").glob("*.json")):
                self.services[path.stem] = json.loads(path.read_text(encoding="utf-8"))
        coverage = directory / "coverage.md"
        if coverage.exists():
            text = coverage.read_text(encoding="utf-8")
            section = re.search(r"^## Écarts depuis la génération précédente\n\n(.*?)\n\n## ", text, re.S | re.M)
            if section:
                self.changes_section = section.group(1).split("\n")
            self.checked = {m.group(1) for m in re.finditer(r"^- \[x\] (.*)$", text, re.M)}

    def service_label(self, service: str, language: str) -> str | None:
        for entry in self.header.get("services", []):
            if entry.get("id") == service:
                return entry.get("labels", {}).get(language)
        return None

    def operations(self) -> dict[str, dict]:
        return {op["id"]: op for content in self.services.values() for op in content.get("operations", [])}

    def hand_written(self, keep: set[str]) -> dict[str, list[dict]]:
        """Opérations écrites à la main (fonctions propres, ou nommées par `keep`)."""
        out: dict[str, list[dict]] = {}
        for service, content in self.services.items():
            for op in content.get("operations", []):
                if op.get("functions") or op["id"] in keep:
                    out.setdefault(service, []).append(op)
        return out

    def diff(self, service_files: dict, header: dict, keep_ids: set[str]) -> Changes:
        changes = Changes(first=not self.header)
        if changes.first:
            return changes
        old = {k: v for k, v in self.operations().items() if k not in keep_ids}
        new = {op["id"]: op for content in service_files.values() for op in content["operations"] if op["id"] not in keep_ids}
        changes.added = sorted(set(new) - set(old))
        changes.removed = sorted(set(old) - set(new))
        for name in sorted(set(old) & set(new)):
            if old[name] != new[name]:
                changes.modified.append(name)
                before = old[name].get("input", {}).get("fields", {})
                after = new[name].get("input", {}).get("fields", {})
                for field, entry in after.items():
                    if entry.get("required") and not before.get(field, {}).get("required"):
                        changes.new_required.append(f"{name}.{field}")
        compared = {k: v for k, v in header.items() if k != "version"}
        changes.header = compared != {k: v for k, v in self.header.items() if k != "version"}
        return changes

    def next_version(self, changes: Changes, initial: str) -> str:
        if changes.first:
            return initial
        current = self.header.get("version", initial)
        if not changes.changed:
            return current
        major, minor, patch = (int(p) for p in current.split("."))
        if major == 0:
            # Pré-production (AGENTS.md §0.3) : versions 0.y.z ; rupture → mineure, ajout → correctif
            return f"0.{minor + 1}.0" if changes.breaking else f"0.{minor}.{patch + 1}"
        return f"{major + 1}.0.0" if changes.breaking else f"{major}.{minor + 1}.0"


class Result:
    def __init__(self, files: dict[str, str], cases: dict[str, str], changes: Changes, version: str):
        self.files, self.cases, self.changes, self.version = files, cases, changes, version


# ---------------------------------------------------------------------------
# Entrée
# ---------------------------------------------------------------------------

def connect_root(directory: Path) -> Path:
    """Racine du module (`crates/lyxal_connect`) d'un répertoire `connectors/<id>`."""
    return directory.resolve().parent.parent


def generate(directory: Path, spec: Path | None = None) -> Result:
    settings_file = directory / "generate.toml"
    if not settings_file.exists():
        raise GenerateError(f"{settings_file} : fichier de réglages absent")
    settings_text = settings_file.read_text(encoding="utf-8")
    settings = tomllib.loads(settings_text)
    if spec is None:
        local = settings.get("source", {}).get("path")
        if not local:
            raise SpecUnavailable("[source] path absent : donner la spécification par --spec")
        spec = (settings_file.parent / local).resolve()
    if not spec.exists():
        raise SpecUnavailable(f"spécification absente : {spec}")
    generator = Generator(directory, settings, spec)
    return generator.run(Previous(directory, settings_text))


def targets(directory: Path, result: Result) -> dict[Path, str]:
    out = {directory / path: text for path, text in result.files.items()}
    cases_dir = connect_root(directory) / "tests" / "fixtures" / "recorded" / directory.name
    out.update({cases_dir / name: text for name, text in result.cases.items()})
    return out


def stale(directory: Path, result: Result) -> list[Path]:
    """Fichiers générés auparavant et plus produits (services retirés, cas d'opérations retirées)."""
    found = []
    for path in sorted((directory / "services").glob("*.json")):
        if f"services/{path.name}" not in result.files:
            found.append(path)
    cases_dir = connect_root(directory) / "tests" / "fixtures" / "recorded" / directory.name
    operations = {op["id"] for p, t in result.files.items() if p.startswith("services/") for op in json.loads(t)["operations"]}
    for path in sorted(cases_dir.glob("*.json")):
        if path.name not in result.cases and path.name.split(".")[0] not in operations:
            found.append(path)
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("directory", type=Path, help="répertoire du connecteur (connectors/<id>, avec generate.toml)")
    parser.add_argument("--spec", type=Path, help="description OpenAPI, Swagger, GraphQL, Discovery ou Stone (sinon [source] path des réglages)")
    parser.add_argument("--check", action="store_true", help="comparer à ce qui est écrit, sans rien écrire")
    arguments = parser.parse_args(argv)
    directory = arguments.directory.resolve()
    try:
        result = generate(directory, arguments.spec)
    except SpecUnavailable as error:
        print(f"{directory.name} : {error}", file=sys.stderr)
        return 3
    except GenerateError as error:
        print(f"{directory.name} : {error}", file=sys.stderr)
        return 2
    files = targets(directory, result)
    if arguments.check:
        different = [path for path, text in files.items() if not path.exists() or path.read_text(encoding="utf-8") != text]
        different += stale(directory, result)
        for path in different:
            print(f"{path} : diffère de la génération (relancer scripts/connect/generate.py)", file=sys.stderr)
        return 1 if different else 0
    for path in stale(directory, result):
        path.unlink()
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"{directory.name} : version {result.version} ; {result.changes.text()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
