# Couverture du connecteur `judilibre`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : JUDILIBRE-public, version `1.2.5` (OpenAPI 3.0.2)
* Empreinte de la spécification : `sha256:89824bd097eff215effd7b81d91c4ee92b12a46c548f2f49d69987338bae850b`
* Source : https://raw.githubusercontent.com/Cour-de-cassation/judilibre-search/dev/public/JUDILIBRE-public.json (version 1.2.5, téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description ni par le dépôt (Licence Ouverte 2.0 pour les décisions, conditions générales d'utilisation de PISTE) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 7 générées, 1 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `decisions` | `decision_get` | `GET /decision` | read | — | http_status |
| `decisions` | `decision_scan` | `GET /scan` | read | — | http_status |
| `decisions` | `decision_search` | `GET /search` | read | page_number | http_status |
| `decisions` | `healthcheck_get` | `GET /healthcheck` | read | — | http_status |
| `decisions` | `stats_get` | `GET /stats` | read | — | http_status |
| `decisions` | `taxonomy_get` | `GET /taxonomy` | read | — | http_status |
| `decisions` | `transaction_history_list` | `GET /transactionalhistory` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /export` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Version `0.1.2` (spécification `1.2.5`) : ajouts ou modifications compatibles.
* Modifiées : `decision_search`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai healthcheck_get ; « qui suis-je » absent
- [x] `errors` : decision_get : aucune forme d'erreur reconnue (http_status) ; decision_scan : aucune forme d'erreur reconnue (http_status) ; decision_search : aucune forme d'erreur reconnue (http_status) ; healthcheck_get : aucune forme d'erreur reconnue (http_status) ; stats_get : aucune forme d'erreur reconnue (http_status) ; taxonomy_get : aucune forme d'erreur reconnue (http_status) ; transaction_history_list : aucune forme d'erreur reconnue (http_status)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /export
- [x] `i18n` : clés lyxal_i18n connect.judilibre.name, connect.judilibre.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : transaction_history_list.date : format date écarté (réglages [inputs] plain)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description ni par le dépôt (Licence Ouverte 2.0 pour les décisions, conditions générales d'utilisation de PISTE) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : decision_scan : réponse entière (batch, batch_size, next_batch, previous_batch, query, took à côté de results) ; transaction_history_list : réponse entière (query_date à côté de transactions)
- [x] `pagination` : 1 listes sans maximum connu de taille de page, terminées sur une page vide : decision_search
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
