"""Paramètres contraires au curseur de page d'une opération (lot C9 a).

La suite des pages ajoute le curseur (`pagination.param`, `field`) aux entrées de l'appelant. Un
second repère de position offert en entrée (`before` à côté de `after`, `page` à côté de `cursor`,
`last` d'une connexion GraphQL) contredit alors ce curseur : le fournisseur refuse la page suivante,
ou rend sans fin la même. Une opération paginée ne garde donc que le repère de son curseur, ou n'est
pas paginée. Une seule définition, partagée par le générateur (qui ne reprend pas ces paramètres) et
par la CI (`scripts/ci/check_connectors.py`, connecteurs écrits à la main compris).

Seuls des noms sans ambiguïté sont reconnus : `before` et `after` ne se contredisent que l'un
l'autre, car à côté d'une page numérotée ou d'un jeton ce sont des bornes de date (Slack
`team.accessLogs`, Trello, ActiveCampaign).
"""

# Repères de position d'une liste : un seul à la fois
POSITIONS = frozenset({
    "page", "pageindex", "pagenumber", "pagenum", "offset", "skip", "cursor", "nextcursor", "pagecursor", "startcursor",
    "pagetoken", "nextpagetoken", "continuationtoken", "startingafter", "endingbefore", "startafter", "endbefore",
})
# Sens de lecture contraires (`last` : taille de page comptée depuis la fin, connexions Relay)
OPPOSITE = {"after": frozenset({"before", "last"}), "before": frozenset({"after", "around", "first"})}


def normal(name: str) -> str:
    return name.replace("_", "").replace("-", "").lower()


def contrary(pagination: dict | None, names) -> list[str]:
    """Noms de `names` (paramètres de requête, champs du corps ou variables GraphQL remis par
    l'appelant) contraires au curseur de la pagination déclarée."""
    cursor = (pagination or {}).get("param") or (pagination or {}).get("field")
    if not cursor:
        return []  # aucune pagination, ou page suivante donnée par une adresse complète
    own = normal(cursor)
    refused = OPPOSITE.get(own) or (POSITIONS - {own} if own in POSITIONS else frozenset())
    return sorted(n for n in names if n != cursor and normal(n) in refused)


def given_names(http: dict) -> set[str]:
    """Noms des paramètres d'une requête déclarée remplis par une entrée de l'appelant."""
    body = http.get("body") or {}
    parts = [http.get("query"), body.get("json"), body.get("form"), body.get("value"), (body.get("graphql") or {}).get("variables")]
    return {name for part in parts if isinstance(part, dict)
            for name, value in part.items() if isinstance(value, str) and value.startswith("input.")}


def in_operation(operation: dict) -> list[str]:
    """Paramètres contraires au curseur qu'une opération déclarée offre encore."""
    return contrary(operation.get("pagination"), given_names(operation.get("http") or {}))
