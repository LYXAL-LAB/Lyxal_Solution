# Couverture du connecteur `dropcontact`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Enrich API Service, version `0.1.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:9a1b32b5de062effccdf03c30423facdbb0db3aa50184b219e411d56c959c8c4`
* Source : https://developer.dropcontact.com/openapi.json (téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 6 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_credit_list` | `GET /v1/account/credits` | read | — | http_status |
| `enrich` | `enrich_all_create` | `POST /v1/enrich/all` | write | — | http_status |
| `enrich` | `enrich_all_get` | `GET /v1/enrich/all/{request_id}` | read | — | http_status |
| `enrich` | `enrich_webhook_delete` | `DELETE /v1/enrich/webhook` | write | — | http_status |
| `enrich` | `enrich_webhook_get` | `GET /v1/enrich/webhook` | read | — | http_status |
| `enrich` | `enrich_webhook_update` | `PUT /v1/enrich/webhook` | write | — | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `0.1.0`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_credit_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 4
- [x] `errors` : account_credit_list : aucune forme d'erreur reconnue (http_status) ; enrich_all_create : aucune forme d'erreur reconnue (http_status) ; enrich_all_get : aucune forme d'erreur reconnue (http_status) ; enrich_webhook_delete : aucune forme d'erreur reconnue (http_status) ; enrich_webhook_get : aucune forme d'erreur reconnue (http_status) ; enrich_webhook_update : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.dropcontact.name, connect.dropcontact.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : enrich_all_create.data[].num_siren : règle siren déduite du nom ; enrich_all_create.data[].siret : règle luhn déduite du nom
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 60} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : enrich_webhook_delete
