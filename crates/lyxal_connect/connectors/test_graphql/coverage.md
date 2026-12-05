# Couverture du connecteur `test_graphql`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Vitrine (essai), version `2026-12` (GraphQL (schéma SDL))
* Empreinte de la spécification : `sha256:28020a6e6fbf5efc813e5386af702d2fc1fc97e2bfc39be058d514950b283878`
* Source : crates/lyxal_connect/tests/fixtures/graphql/test_graphql.graphql (écrit pour les essais)
* Licence de la spécification : écrit pour Lyxal (essais), MIT OR Apache-2.0
* Version du connecteur : `0.1.0`
* Opérations : 8 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `shop` | `customer_create` | `mutation customerCreate` | write | — | graphql_errors |
| `shop` | `customer_delete` | `mutation customerDelete` | write | — | graphql_errors |
| `shop` | `customer_get` | `query customer` | read | — | graphql_errors |
| `shop` | `customer_list` | `query customers` | read | graphql_cursor | graphql_errors |
| `shop` | `order_create` | `mutation orderCreate` | write | — | graphql_errors |
| `shop` | `order_list` | `query orders` | read | graphql_cursor | graphql_errors |
| `shop` | `search_list` | `query search` | read | — | graphql_errors |
| `shop` | `shop_get` | `query shop` | read | — | graphql_errors |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `query legacySearch` | dépréciée par la spécification | automatique |
| `subscription orderPaid` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai shop_get ; « qui suis-je » shop_get
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : query legacySearch, subscription orderPaid
- [x] `graphql` : documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis ; unions GraphQL non développées (fragments à écrire à la main) : query.search
- [x] `i18n` : clés lyxal_i18n connect.test_graphql.name, connect.test_graphql.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : scalaires GraphQL sans règle connue (taille sérialisée bornée) : Metadata
- [x] `license` : licence de la spécification : écrit pour Lyxal (essais), MIT OR Apache-2.0
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : customer_delete
