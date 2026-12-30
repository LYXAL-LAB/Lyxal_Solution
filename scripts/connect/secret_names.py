"""Secrets rendus dans la réponse d'une opération de connecteur (lot F4 de lyxal_connect), ou
demandés en entrée (lot P5).

Règle du module : un secret (mot de passe, clé, jeton d'accès, code d'accès, adresse signée) ne
passe jamais par une opération déclarée. Une opération utile dont la réponse en porte un déclare
`output.redact` : Rust retire ces propriétés de la réponse avant toute fonction SurrealQL
(`crates/lyxal_connect/src/redact.rs`).

Ce fichier est le seul endroit qui dit à quoi un secret se reconnaît, pour les deux gardes :

* le générateur (`generate.py`) lit la **description** de la réponse et arrête la génération tant
  qu'un champ trouvé n'est ni retiré, ni exclu avec son opération, ni accepté avec sa raison
  (`[secrets]` des réglages) ;
* la CI (`scripts/ci/check_connectors.py`) relit les **cas enregistrés** de tous les connecteurs,
  écrits à la main compris : après le retrait déclaré, aucune réponse ni aucune sortie ne porte un
  champ au nom secret ou une adresse signée qui ne soit pas accepté avec sa raison.

Les **entrées** suivent la même règle (`in_inputs`) : toute entrée au nom secret, à toute
profondeur, est retirée, exclue avec son opération, ou acceptée avec sa raison
(`[secrets.inputs]`). Le générateur et la CI lisent les opérations du paquet, donc le même endroit.
Une entrée en JSON libre, bornée par sa seule taille, ne dit pas ses clés : hors de ce contrôle.

Un nom est secret par ses mots (`SECRET_WORDS`, `SECRET_PAIRS`), sauf quand son dernier mot dit
autre chose que la valeur (`QUALIFIERS` : date, compte, état, règle…). La reconnaissance est
volontairement large : un faux positif coûte une ligne avec sa raison, un oubli coûte un secret.
"""

from __future__ import annotations

import re
from fnmatch import fnmatchcase

# Mots qui désignent un secret, où qu'ils soient dans le nom
SECRET_WORDS = frozenset({
    "secret", "secrets", "password", "passwords", "passwd", "pwd", "passphrase", "passcode", "psk",
    "token", "tokens", "jwt", "otp", "totp", "cvv", "cvc", "kubeconfig", "credential", "credentials",
    "apikey", "apikeys", "passkey", "pin",
})
# Paires de mots qui désignent un secret
SECRET_PAIRS = frozenset(
    [(a, b) for a in ("api", "private", "secret", "access", "signing", "encryption", "hmac", "shared", "master",
                      "account", "storage", "license", "licence", "product", "symmetric", "webhook", "client", "sign", "recovery",
                      "encrypted", "auth", "authentication", "environment")
     for b in ("key", "keys")]
    + [(a, b) for a in ("access", "verification", "recovery", "backup", "bypass", "enrollment", "enrolment", "security",
                        "rescue", "confirmation", "invitation", "invite", "unlock", "activation", "redemption", "login",
                        "meeting", "transfer", "pairing", "pass", "door", "pickup")
       for b in ("code", "codes")]
    + [("time", "code"), ("time", "codes"), ("card", "code"), ("jit", "config"), ("auth", "info"), ("auth", "header"), ("basic", "auth")]
    + [(a, b) for a in ("signed", "presigned", "sas", "upload", "download", "temporary", "temp", "magic", "signature", "signing")
       for b in ("url", "urls", "uri", "link", "links")]
)
# Jeton de page, de suite ou de synchronisation : il ne donne accès à rien sans les identifiants
PAGE_WORDS = frozenset({"next", "page", "pages", "sync", "prev", "previous", "continuation", "cursor", "pagination", "paging"})
# Derniers mots qui disent autre chose que la valeur du secret
QUALIFIERS = frozenset({
    "id", "ids", "uuid", "at", "on", "by", "date", "time", "type", "types", "kind", "name", "names", "label",
    "labels", "title", "status", "state", "states", "count", "counts", "total", "length", "limit", "size",
    "policy", "policies", "enabled", "disabled", "required", "method", "methods", "mode", "format",
    "algorithm", "version", "expiry", "expiration", "expires", "expired", "days", "hours", "seconds",
    "minutes", "description", "thumbprint", "fingerprint", "last4", "scope", "scopes", "provider", "reason",
    "strength", "hint", "details", "configured", "charged", "used", "check", "failure",
})
# Adresse d'une source distante, où les services admettent un identifiant et un mot de passe
# (`https://nom:mot@hôte/depot.git`) : pour les entrées seulement
INPUT_PAIRS = frozenset((a, b) for a in ("import", "mirror", "clone") for b in ("url", "uri"))
# Règles dont la valeur n'est jamais un secret (choix, drapeau) ou seulement si le nom dit un code
PLAIN_RULES = frozenset({"boolean", "enum"})
NUMBER_RULES = frozenset({"integer", "number"})
# Mots de sept lettres au plus dont un nombre est une valeur secrète (code PIN, code à usage unique)
NUMERIC_WORDS = frozenset({"pin", "otp", "cvv", "cvc", "passcode"})

# Adresse qui porte sa propre autorisation : signature d'un stockage, jeton ou clé en paramètre,
# identifiants dans l'adresse
SIGNED_ADDRESS = re.compile(
    r"^[a-z][a-z0-9+.-]*://(?:"
    r"[^/?#\s]*:[^/?#@\s]+@"
    r"|[^\s]*[?&](?:x-amz-signature|x-goog-signature|x-amz-security-token|signature|sig|token|access_token|auth_token"
    r"|api_key|apikey|key-pair-id|hmac|jwt|secret|verify)=[^&\s]"
    r")", re.I)
PRIVATE_KEY = re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")
# Description d'une adresse signée ou à durée courte
SIGNED_TEXT = re.compile(r"\bpre-?signed\b|\bsigned (?:url|uri|link)\b|\b(?:temporary|short-?lived|expiring|time-limited) (?:\w+ ){0,2}(?:url|uri|link|location)\b|\bSAS\b|\bshared access signature\b"
                         r"|\b(?:url|uri|link) (?:\w+ ){0,3}expires?\b|\badresse signée\b|\blien (?:signé|temporaire)\b", re.I)
ADDRESS_WORDS = frozenset({"url", "urls", "uri", "uris", "link", "links", "href", "location", "address", "src"})
EXPIRY_WORDS = frozenset({"expiry", "expires", "expired", "expiration", "expire"})
SIGNED_OPERATIONS = frozenset((a, b) for a in ("signed", "presigned", "temporary", "upload", "download") for b in ("url", "link"))
# Réponse sans nom de propriété (texte ou liste nue)
ROOT = "$"


def words(name: str) -> list[str]:
    """Mots d'un nom de propriété (`clientSecret`, `client_secret`, `Client-Secret`)."""
    text = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", str(name))
    text = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", text)
    return [w for w in re.split(r"[^a-z0-9]+", text.lower()) if w]


def secret_name(name: str) -> bool:
    """Vrai si le nom désigne la valeur d'un secret."""
    parts = words(name)
    if not parts or parts[-1] in QUALIFIERS:
        return False
    if any(pair in SECRET_PAIRS for pair in zip(parts, parts[1:])):
        return True
    found = SECRET_WORDS.intersection(parts)
    if found <= {"token", "tokens"} and PAGE_WORDS.intersection(parts):
        return False
    return bool(found)


def secret_text(value) -> bool:
    """Vrai si un texte porte par lui-même un secret : adresse signée, clé privée."""
    return isinstance(value, str) and bool(SIGNED_ADDRESS.search(value) or PRIVATE_KEY.search(value))


def expiring_addresses(properties: dict) -> list[str]:
    """Adresse d'un petit objet qui ne porte guère que son échéance (`{ url, expiry_time }`) :
    adresse à durée courte, donc signée."""
    if len(properties) > 3:
        return []
    names = {name: words(name) for name in properties}
    if not any(EXPIRY_WORDS.intersection(parts) and len(parts) <= 3 for parts in names.values()):
        return []
    return [name for name, parts in names.items() if parts and parts[-1] in ("url", "uri", "link", "href")
            and not {"return", "callback", "redirect", "success", "cancel", "self", "webhook"}.intersection(parts)]


def operation_addresses(operation: str, names) -> list[str]:
    """Adresses rendues par une opération dont le nom dit qu'elle demande une adresse signée
    (`files_get_temporary_link`, `file_signed_url_get`), même quand rien d'autre ne l'avoue."""
    parts = words(operation)
    if not any(pair in SIGNED_OPERATIONS for pair in zip(parts, parts[1:])):
        return []
    return [name for name in names if words(name)[-1:] and words(name)[-1] in ADDRESS_WORDS]


def _secret_leaf(name: str, value) -> bool:
    """Valeur secrète par son nom : texte non vide, liste de textes, nombre d'un code PIN. Un
    booléen, un objet ou un compte de jetons n'en est pas une (un objet est lu en profondeur)."""
    if isinstance(value, bool) or value in (None, ""):
        return False
    if isinstance(value, str):
        return secret_name(name)
    if isinstance(value, (int, float)):
        return bool(NUMERIC_WORDS.intersection(words(name))) and secret_name(name)
    if isinstance(value, list):
        return any(isinstance(v, str) and v for v in value) and secret_name(name)
    return False


def in_value(value, name: str = ROOT, where: str = "", found: dict[str, str] | None = None) -> dict[str, str]:
    """Champs secrets d'une valeur (réponse ou sortie d'un cas) : nom → premier pointeur."""
    found = {} if found is None else found
    if name != ROOT and _secret_leaf(name, value) or secret_text(value):
        found.setdefault(name, where or "/")
    if isinstance(value, dict):
        for key in expiring_addresses(value):
            if isinstance(value[key], str) and value[key]:
                found.setdefault(key, f"{where}/{key}")
        # Paire nom / valeur (`{ key: "X-Api-Key", value: "…" }` : en-tête d'un webhook, variable)
        label = next((value[k] for k in ("key", "name") if isinstance(value.get(k), str)), None)
        if label and isinstance(value.get("value"), str) and value["value"] and (secret_name(label) or label.lower() == "authorization"):
            found.setdefault("value", f"{where}/value")
        for key, item in value.items():
            in_value(item, key, f"{where}/{key}", found)
    elif isinstance(value, list):
        for item in value:
            in_value(item, name, f"{where}/*", found)
    return found


def segments(pointer: str) -> list[str]:
    return [p.replace("~1", "/").replace("~0", "~") for p in pointer.split("/")[1:]]


def redacted(value, entries: list[str]):
    """Valeur sans les propriétés de `output.redact` (nom : à toute profondeur ; pointeur : à cet
    endroit, `*` pour chaque élément ou chaque clé ; `/**/…` : ce chemin à toute profondeur).
    Calcul indépendant de celui de Rust : le rejeu des cas compare les deux."""
    names = {e for e in entries if not e.startswith("/")}
    pointers = [segments(e) for e in entries if e.startswith("/") and not e.startswith("/**/")]
    floating = [segments(e)[1:] for e in entries if e.startswith("/**/")]

    def walk(node, active):
        active = active + floating
        if isinstance(node, dict):
            out = {}
            for key, item in node.items():
                following = [p[1:] for p in active if p[0] in ("*", key)]
                if key in names or any(not p for p in following):
                    continue
                out[key] = walk(item, following)
            return out
        if isinstance(node, list):
            following = [p[1:] for p in active if p[0] == "*" and len(p) > 1]
            return [walk(item, following) for item in node]
        return node

    return walk(value, pointers)


def accepted(name: str, operation: str, exceptions: dict[str, str]) -> str | None:
    """Clé de l'exception qui accepte ce champ : `<opération>:<champ>` puis `<champ>`, `*` admis."""
    for key in exceptions:
        scope, _, field = key.rpartition(":")
        if fnmatchcase(name, field) and (not scope or fnmatchcase(operation, scope)):
            return key
    return None


def exceptions_of(settings: dict, table: str = "exceptions") -> dict[str, str]:
    """Exceptions des réglages (`[secrets.exceptions]` pour les réponses, `[secrets.inputs]` pour les
    entrées), chacune avec sa raison ; `ValueError` si une raison manque."""
    declared = (settings.get("secrets") or {}).get(table) or {}
    if not isinstance(declared, dict) or not all(isinstance(v, str) and len(v.strip()) >= 10 for v in declared.values()):
        raise ValueError(f"[secrets.{table}] : {{ \"<champ>\" ou \"<opération>:<champ>\" = \"raison\" }} attendu, raison de 10 caractères au moins")
    return declared


def in_case(case: dict, operation: dict, exceptions: dict[str, str]) -> dict[str, str]:
    """Secrets non traités d'un cas enregistré : la réponse **après** le retrait déclaré (ce que
    reçoit la fonction de réponse, propre ou déclarée) et la sortie attendue. Nom → pointeur."""
    redact = (operation.get("output") or {}).get("redact") or []
    body = (case.get("response") or {}).get("body")
    body = redacted(body, redact)
    found = in_value(body)
    if isinstance(body, dict):
        for name in operation_addresses(operation["id"], [k for k, v in body.items() if isinstance(v, str) and v]):
            found.setdefault(name, f"/{name}")
    for name, where in in_value(case.get("output")).items():
        found.setdefault(name, where)
    return {name: where for name, where in found.items() if accepted(name, operation["id"], exceptions) is None}


def secret_input(name: str, rules: set[str]) -> bool:
    """Vrai si une entrée de ce nom, contrôlée par ces règles, peut porter un secret."""
    parts = words(name)
    if rules & PLAIN_RULES:
        return False
    if rules & NUMBER_RULES:
        return bool(NUMERIC_WORDS.intersection(parts)) and secret_name(name)
    return secret_name(name) or any(pair in INPUT_PAIRS for pair in zip(parts, parts[1:]))


def in_fields(schema, where: str = "", found: dict[str, dict] | None = None) -> dict[str, dict]:
    """Champs d'un schéma d'entrée à toute profondeur : chemin (`webhook.secret`) → règles."""
    found = {} if found is None else found
    if isinstance(schema, dict):
        for key, value in schema.items():
            if key == "fields" and isinstance(value, dict):
                for name, entry in value.items():
                    found[where + name] = entry
                    in_fields(entry, f"{where}{name}.", found)
            else:
                in_fields(value, where, found)
    elif isinstance(schema, list):
        for value in schema:
            in_fields(value, where, found)
    return found


def _sent_names(node, name: str, found: dict[str, set[str]]) -> dict[str, set[str]]:
    """Noms sous lesquels la requête envoie chaque entrée (`password: "input.valeur"`)."""
    if isinstance(node, dict):
        for key, value in node.items():
            _sent_names(value, key, found)
    elif isinstance(node, list):
        for value in node:
            _sent_names(value, name, found)
    elif isinstance(node, str) and node.startswith("input."):
        found.setdefault(node.removeprefix("input."), set()).add(name)
    return found


def in_inputs(operation: dict) -> list[str]:
    """Entrées d'une opération du paquet qui portent un secret, par leur nom ou par celui sous
    lequel la requête les envoie (paramètre, en-tête, propriété du corps) : chemins triés."""
    http = operation.get("http") or {}
    sent = _sent_names([http.get(part) for part in ("query", "headers", "body")], "", {})
    page = (operation.get("pagination") or {}).get("param")
    found = []
    for path, entry in in_fields(operation.get("input") or {}).items():
        if page and page in sent.get(path, ()):
            continue  # Suite d'une liste, déclarée par la pagination elle-même
        rules = {step.get("rule") for step in (entry or {}).get("pipeline") or [] if isinstance(step, dict)}
        if any(secret_input(name, rules) for name in {path.rsplit(".", 1)[-1], *sent.get(path, ())}):
            found.append(path)
    return sorted(found)


def accepted_input(path: str, operation: str, exceptions: dict[str, str]) -> str | None:
    """Clé de l'exception d'une entrée : son chemin entier, ou son dernier nom."""
    return accepted(path, operation, exceptions) or accepted(path.rsplit(".", 1)[-1], operation, exceptions)


def undecided_inputs(operations: list[dict], exceptions: dict[str, str]) -> tuple[dict[str, list[str]], set[str]]:
    """Entrées secrètes sans choix (chemin → opérations), et exceptions qui ont servi."""
    left: dict[str, list[str]] = {}
    used: set[str] = set()
    for operation in operations:
        for path in in_inputs(operation):
            key = accepted_input(path, operation["id"], exceptions)
            if key is None:
                left.setdefault(path, []).append(operation["id"])
            else:
                used.add(key)
    return left, used
