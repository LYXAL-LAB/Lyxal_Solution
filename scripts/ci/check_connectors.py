"""Contrôle des paquets de connecteurs de lyxal_connect (décisions L29, L33 à L35).

Le contrôle lui-même vit à un seul endroit, en Rust (`ConnectorPackage`, `ConnectorChecker`) :
ce script lance le binaire `lyxal-connect-check` et vérifie que

1. chaque paquet `crates/lyxal_connect/connectors/<id>/` est accepté (disposition des fichiers,
   JSON fermé, déclarations des opérations, fonctions propres sur liste blanche) ;
1 bis. chaque connecteur généré (répertoire avec `generate.toml`, chaîne de génération du plan §6)
   est reproduit à l'identique par `scripts/connect/generate.py --check` (quand sa spécification
   est disponible dans le dépôt), son rapport `coverage.md` n'a aucun point « à relire » non
   coché, aucun libellé n'est resté « (à traduire) … », et chaque opération a au moins un cas
   enregistré dans `crates/lyxal_connect/tests/fixtures/recorded/<id>/` (`<opération>.json` ou
   `<opération>.<cas>.json`), aucun cas ne visant une opération inconnue ;
1 ter. aucun cas enregistré, de connecteur généré ou écrit à la main, ne porte un secret non
   traité (`scripts/connect/secret_names.py`, lot F4) : champ au nom secret ou adresse signée qui
   n'est ni retiré par `output.redact`, ni accepté avec sa raison ;
1 quater. aucune opération paginée, de connecteur généré ou écrit à la main, n'offre un paramètre
   contraire à son curseur de page (`scripts/connect/paging_names.py`, lot C9 a) ; toute liste
   suivie page par page déclare `max_pages` (absent, il vaut 1 : une seule page rendue) ;
   Une liste déclarée (`pagination.items`, sinon la sortie) est une liste dans la réponse
   enregistrée de l'opération, sauf exception motivée (`[pagination.exceptions]` des réglages) :
   une pagination par défaut héritée par une réponse d'une autre forme finirait sans erreur dès la
   première page ;
1 quinquies. tout paquet à destination déclarée nomme ses hôtes, et chacune de ses adresses (base,
   autorisation, jeton, révocation, connexion, déconnexion, hôtes d'un choix fermé) est sur l'un
   d'eux : sinon son installation serait refusée par `fn::connect_definition_check` ;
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
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONNECT = ROOT / "crates" / "lyxal_connect"
CORE = ROOT / "crates" / "lyxal_core" / "functions"
EXPECTED = re.compile(r"^--\s*refus attendu\s*:\s*([a-z_]+)\s*$", re.M)
GENERATE = ROOT / "scripts" / "connect" / "generate.py"
UNCHECKED = re.compile(r"^- \[ \] (.*)$", re.M)
PLACEHOLDER_FR = "(à traduire)"

# Ce à quoi un secret se reconnaît : une seule définition, partagée avec le générateur
sys.path.insert(0, str(GENERATE.parent))
import paging_names  # noqa: E402
import secret_names  # noqa: E402

# Champs au nom secret acceptés, avec leur raison, pour les connecteurs sans réglages
# (`generate.toml`) : { connecteur : { "<champ>" ou "<opération>:<champ>" : raison } }
SECRET_EXCEPTIONS: dict[str, dict[str, str]] = {}
# Entrées au nom secret acceptées, même règle : { "<connecteur>": { "<opération>:<entrée>": "raison" } }
SECRET_INPUTS: dict[str, dict[str, str]] = {}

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


def generated_checks(directory: Path) -> list[str]:
    """Contrôles d'un connecteur généré (plan §6.2, §6.3) : génération reproduite, points à relire
    cochés, libellés français écrits, un cas enregistré au moins par opération."""
    failures: list[str] = []
    label = directory.relative_to(ROOT)
    run = subprocess.run([sys.executable, "-I", str(GENERATE), str(directory), "--check"], capture_output=True, text=True)
    if run.returncode == 3:
        print(f"{label} : spécification absente du dépôt, génération non rejouée")
    elif run.returncode != 0:
        failures.append(f"{label} : génération non reproduite ({run.stderr.strip()[-1500:]})")
    coverage = directory / "coverage.md"
    if not coverage.exists():
        failures.append(f"{label} : rapport coverage.md absent")
    else:
        for item in UNCHECKED.findall(coverage.read_text(encoding="utf-8")):
            failures.append(f"{label}/coverage.md : point à relire non coché : {item[:300]}")
    header = json.loads((directory / "connector.json").read_text(encoding="utf-8"))
    labels = [(f"service {s['id']}", s["labels"]["fr"]) for s in header.get("services", [])]
    operations = []
    for service in sorted((directory / "services").glob("*.json")):
        for operation in json.loads(service.read_text(encoding="utf-8"))["operations"]:
            operations.append(operation["id"])
            labels.append((f"opération {operation['id']}", operation["labels"]["fr"]))
    for what, text in labels:
        if text.startswith(PLACEHOLDER_FR):
            failures.append(f"{label} : libellé français à écrire ({what})")
    cases = CONNECT / "tests" / "fixtures" / "recorded" / directory.name
    played = {case.name.split(".")[0] for case in cases.glob("*.json")} if cases.is_dir() else set()
    for operation in sorted(set(operations) - played):
        failures.append(f"{label} : opération {operation} sans cas enregistré")
    for stem in sorted(played - set(operations)):
        failures.append(f"{label} : cas enregistré d'une opération inconnue ({stem})")
    return failures


def recorded_secrets(directory: Path, name: str | None = None, cases: Path | None = None) -> list[str]:
    """Secrets non traités des cas enregistrés d'un connecteur, écrit à la main ou généré (lot F4) :
    la réponse après le retrait déclaré (`output.redact`), et la sortie attendue, ne portent aucun
    champ au nom secret ni adresse signée qui ne soit accepté avec sa raison."""
    name = name or directory.name
    cases = cases or CONNECT / "tests" / "fixtures" / "recorded" / name
    settings = directory / "generate.toml"
    try:
        exceptions = secret_names.exceptions_of(tomllib.loads(settings.read_text(encoding="utf-8"))) \
            if settings.exists() else SECRET_EXCEPTIONS.get(name, {})
    except ValueError as error:
        return [f"{name} : {error}"]
    operations = {operation["id"]: operation for service in sorted((directory / "services").glob("*.json"))
                  for operation in json.loads(service.read_text(encoding="utf-8"))["operations"]}
    failures, used = [], set()
    for file in sorted(cases.glob("*.json")) if cases.is_dir() else []:
        operation = operations.get(file.name.split(".")[0])
        if operation is None:
            continue  # signalé par generated_checks
        for field, where in secret_names.in_case(json.loads(file.read_text(encoding="utf-8")), operation, {}).items():
            key = secret_names.accepted(field, operation["id"], exceptions)
            if key is None:
                failures.append(f"{name}/{file.name} : secret rendu sans choix, {field} ({where}) : le retirer (output.redact), "
                                "exclure l'opération, ou l'accepter avec sa raison ([secrets.exceptions] des réglages, "
                                "SECRET_EXCEPTIONS de check_connectors.py pour un connecteur sans réglages)")
            used.add(key)
    if not settings.exists():
        failures += [f"{name} : exception de SECRET_EXCEPTIONS jamais rencontrée ({key})" for key in sorted(set(exceptions) - used)]
    return failures


def secret_inputs(directory: Path) -> list[str]:
    """Entrées au nom secret sans choix (lot P5) : opérations, configuration d'une connexion et des
    déclencheurs. Un secret se saisit avec les identifiants de la connexion, rangés dans
    `lyxal_secrets`, jamais dans une opération."""
    settings = directory / "generate.toml"
    try:
        exceptions = secret_names.exceptions_of(tomllib.loads(settings.read_text(encoding="utf-8")), "inputs") \
            if settings.exists() else SECRET_INPUTS.get(directory.name, {})
    except ValueError as error:
        return [f"{directory.name} : {error}"]
    header = json.loads((directory / "connector.json").read_text(encoding="utf-8"))
    schemas = [operation for service in sorted((directory / "services").glob("*.json"))
               for operation in json.loads(service.read_text(encoding="utf-8"))["operations"]]
    schemas.append({"id": "connexion", "input": {"fields": header.get("address_labels") or {}}})
    schemas += [{"id": f"déclencheur {trigger['id']}", "input": trigger.get("config") or {}} for trigger in header.get("triggers") or []]
    left, used = secret_names.undecided_inputs(schemas, exceptions)
    failures = [f"{directory.name} : entrée secrète sans choix, {path} ({', '.join(ids[:5])}{'…' if len(ids) > 5 else ''}) : la retirer, "
                "exclure l'opération, ou l'accepter avec sa raison ([secrets.inputs] des réglages, SECRET_INPUTS de "
                "check_connectors.py pour un connecteur sans réglages)" for path, ids in sorted(left.items())]
    return failures + [f"{directory.name} : exception d'entrée jamais rencontrée ({key})" for key in sorted(set(exceptions) - used)]


def contrary_filters(directory: Path) -> list[str]:
    """Opérations paginées qui offrent un paramètre contraire à leur curseur de page (lot C9 a)."""
    return [f"{directory.name} : opération {operation['id']} paginée par {operation['pagination'].get('param') or operation['pagination'].get('field')} "
            f"et offrant {', '.join(found)} : ne garder que le repère du curseur, ou la déclarer sans pagination"
            for service in sorted((directory / "services").glob("*.json"))
            for operation in json.loads(service.read_text(encoding="utf-8"))["operations"]
            if (found := paging_names.in_operation(operation))]


# Liste ou suivi lus par une fonction de réponse propre, qui rend elle-même la page suivante
FOLLOWED = re.compile(r"_(?:list|search|changes)$")


def missing_max_pages(directory: Path) -> list[str]:
    """Listes suivies page par page sans `max_pages` : le plafond vaudrait 1 et l'appelant
    n'obtiendrait que la première page sans le savoir (lot C9 a). Une liste à fonction de réponse
    propre réellement rendue en une page le dit par `max_pages: 1`."""
    return [f"{directory.name} : opération {operation['id']} suivie page par page sans max_pages (1 par défaut)"
            for service in sorted((directory / "services").glob("*.json"))
            for operation in json.loads(service.read_text(encoding="utf-8"))["operations"]
            if "max_pages" not in operation
            and ((operation.get("pagination") or {}).get("style", "none") != "none"
                 or ((operation.get("functions") or {}).get("response") and FOLLOWED.search(operation["id"])))]


def pointed(value, pointer: str):
    """Valeur d'un pointeur JSON ; `None` si un nom manque."""
    for key in pointer.split("/")[1:]:
        key = key.replace("~1", "/").replace("~0", "~")
        if isinstance(value, list) and key.lstrip("-").isdigit() and -len(value) <= int(key) < len(value):
            value = value[int(key)]
        elif isinstance(value, dict):
            value = value.get(key)
        else:
            return None
    return value


# Entrées par lesquelles un service fait demander la page suivante (nom ramené en minuscules soulignées)
PAGE_INPUTS = {"after", "before", "cursor", "offset", "page", "page_number", "page_index", "page_token", "page_cursor",
               "skip", "start", "start_at", "start_index", "starting_after", "next_token", "next_page", "next_cursor",
               "from_id", "since_id", "continuation_token"}
# Raisons des connecteurs écrits à la main, qui n'ont pas de generate.toml
WRITTEN_BY_HAND = {
    "moodle": {"assignment_submission_list": "before est la date de remise la plus récente demandée, pas une page : liste entière"},
    "salesforce": {
        "deleted_record_list": "start et end sont les dates d'un intervalle, pas une page : liste entière",
        "updated_record_list": "start et end sont les dates d'un intervalle, pas une page : liste entière",
    },
}


def pagination_exceptions(directory: Path):
    """Raisons écrites d'un connecteur : `[pagination.exceptions]` de ses réglages, ou `WRITTEN_BY_HAND`."""
    settings = directory / "generate.toml"
    if not settings.exists():
        return WRITTEN_BY_HAND.get(directory.name, {})
    return tomllib.loads(settings.read_text(encoding="utf-8")).get("pagination", {}).get("exceptions", {})


def page_inputs(operation: dict) -> list[str]:
    """Paramètres de page d'une opération déclarée, liés à une entrée de l'appelant."""
    bound = set()

    def walk(value) -> None:
        for key, item in value.items() if isinstance(value, dict) else enumerate(value) if isinstance(value, list) else ():
            if isinstance(item, str) and item.startswith("input."):
                last = re.sub(r".*\[(?=.)|\]$", "", str(key))
                bound.add(re.sub(r"(?<=[a-z])(?=[A-Z])", "_", last).lower())
            else:
                walk(item)

    http = operation.get("http") or {}
    walk({"query": http.get("query"), "body": http.get("body")})
    return sorted(bound & PAGE_INPUTS)


def unlisted_pages(directory: Path, cases: Path | None = None) -> list[str]:
    """Listes paginées dont le pointeur ne désigne pas une liste dans la réponse enregistrée, et opérations `*_list` qui
    ont une entrée de page sans suite déclarée (lot P12). Une réponse lue par une fonction propre trouve elle-même ses
    éléments et sa suite : elle n'est pas concernée."""
    cases = cases or CONNECT / "tests" / "fixtures" / "recorded" / directory.name
    exceptions = pagination_exceptions(directory)
    if not isinstance(exceptions, dict) or not all(isinstance(reason, str) and reason.strip() for reason in exceptions.values()):
        return [f"{directory.name} : [pagination.exceptions] : {{ <opération> = \"<raison>\" }} attendu"]
    failures, used = [], set()
    for service in sorted((directory / "services").glob("*.json")):
        for operation in json.loads(service.read_text(encoding="utf-8"))["operations"]:
            pagination, case = operation.get("pagination") or {}, cases / f"{operation['id']}.json"
            if (operation.get("functions") or {}).get("response"):
                continue
            if pagination.get("style", "none") == "none":
                if operation["id"].endswith("_list") and (asked := page_inputs(operation)):
                    used.add(operation["id"])
                    if operation["id"] not in exceptions:
                        failures.append(f"{directory.name} : opération {operation['id']}, entrée de page ({', '.join(asked)}) sans suite déclarée : "
                                        "l'écrire ([pagination.operations]), ou en donner la raison ([pagination.exceptions])")
                continue
            if not case.exists():
                continue
            pointer = pagination.get("items") or (operation.get("output") or {}).get("pointer")
            counted = pagination["style"] in ("offset_limit", "page_number") or pagination.get("stop_on_empty")
            if pointer is None and not counted:
                continue
            if isinstance(pointed(json.loads(case.read_text(encoding="utf-8"))["response"].get("body"), pointer or ""), list):
                continue
            used.add(operation["id"])
            if operation["id"] not in exceptions:
                failures.append(f"{directory.name} : opération {operation['id']}, {pointer or 'la réponse'} n'est pas une liste dans sa réponse "
                                "enregistrée : corriger la pagination ([pagination.operations]), ou l'accepter avec sa raison ([pagination.exceptions])")
    return failures + [f"{directory.name} : exception de pagination jamais rencontrée ({name})" for name in sorted(set(exceptions) - used)]


def possible_hosts(url: str, labels: dict) -> list[str | None]:
    """Hôtes que peut donner une adresse : un par valeur d'un choix fermé (`{region.api}`), sinon
    celui de l'adresse dont chaque étiquette (`{shop}`, `{instance.*}`) reçoit une valeur d'exemple."""
    host = url.removeprefix("https://").split("/", 1)[0]
    hosts: list[str | None] = [host]
    if choice := re.search(r"\{([a-z0-9_]+)\.([a-z0-9_]+)\}", host):
        values = ((labels.get(choice[1]) or {}).get("hosts") or {}).values()
        hosts = [host.replace(choice[0], texts[choice[2]]) if choice[2] in texts else None for texts in values] or [None]
    return [h and re.sub(r"\{[^}]*\}", "exemple", h) for h in hosts]


def undeclared_hosts(directory: Path) -> list[str]:
    """Adresses d'un paquet hors des hôtes déclarés (`hosts`), ou hôtes absents (lot P6 : Dashdoc et
    Samsara, dont l'installation était refusée)."""
    header = json.loads((directory / "connector.json").read_text(encoding="utf-8"))
    if header.get("destination", "declared") != "declared":
        return []
    exact = {h.lower() for h in header.get("hosts", {}).get("exact") or []}
    suffixes = [s.lower() for s in header.get("hosts", {}).get("suffixes") or []]
    if not exact and not suffixes:
        return [f"{directory.name} : aucun hôte déclaré (hosts)"]
    labels = header.get("address_labels") or {}
    urls = {"base_url": header.get("base_url")}
    for index, entry in enumerate(header.get("auth") or []):
        for key in ("authorize_url", "token_url", "revoke_url"):
            urls[f"auth[{index}].{key}"] = entry.get(key)
        for key in ("login", "logout"):
            urls[f"auth[{index}].{key}.url"] = (entry.get(key) or {}).get("url")
    for service in sorted((directory / "services").glob("*.json")):
        for operation in json.loads(service.read_text(encoding="utf-8"))["operations"]:
            urls[f"opération {operation['id']}"] = (operation.get("http") or {}).get("base_url")
    failures = []
    for place, url in urls.items():
        for host in possible_hosts(url, labels) if url else []:
            if host is None or not (host.lower() in exact or any(host.lower() == s or host.lower().endswith("." + s) for s in suffixes)):
                failures.append(f"{directory.name} : {place} : hôte {host or 'absent du choix'} non déclaré (hosts)")
    return failures


# Motif d'une date complète dans une expression régulière d'une fonction propre
DATE_PATTERN = re.compile(r'fn::validation_regex\([^"]*"[^"]*\[0-9\]\{4\}-\[0-9\]\{2\}-\[0-9\]\{2\}')


def unchecked_dates(directory: Path) -> list[str]:
    """Dates reçues contrôlées par leur seule forme (lot F7) : « 2026-13-01 » passe l'expression régulière, puis
    `<datetime>` arrête l'interrogation, ou le curseur la garde. La même fonction appelle `fn::validation_iso8601`."""
    return [f"{directory.name} : {function.split('(')[0].strip()} contrôle une date par une expression régulière seule : "
            "ajouter fn::validation_iso8601 (date complétée par « Z » quand elle n'a pas de fuseau)"
            for file in sorted((directory / "functions").glob("*.surql"))
            for function in re.split(r"DEFINE FUNCTION OVERWRITE ", file.read_text(encoding="utf-8"))[1:]
            if DATE_PATTERN.search(function) and "fn::validation_iso8601(" not in function]


def main() -> int:
    failures: list[str] = []
    connectors = sorted(d for d in (CONNECT / "connectors").iterdir() if d.is_dir())
    generated = [d for d in connectors if (d / "generate.toml").exists()]
    for directory in generated:
        failures += generated_checks(directory)
    for directory in connectors:
        failures += recorded_secrets(directory)
        failures += secret_inputs(directory)
        failures += contrary_filters(directory)
        failures += missing_max_pages(directory)
        failures += unlisted_pages(directory)
        failures += undeclared_hosts(directory)
        failures += unchecked_dates(directory)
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
            failures.append(f"{file.relative_to(ROOT)} : refusé {verdict['violations']}")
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
    print(f"Paquets : {len(connectors)} acceptés attendus (dont {len(generated)} généré(s)), "
          f"{len(refused)} refus attendus, {len(packages_refused)} paquet(s) refusé(s) attendu(s), {len(accepted)} acceptés d'essai ; primitives du Core permises : {len(embedded)}.")
    print(f"Échecs : {len(failures)}.")
    for failure in failures:
        print(f"::error::{failure}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
