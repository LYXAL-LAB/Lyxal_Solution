# Couverture du connecteur `lengow`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Lengow API - Channel Execution, version `1.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:28823ff443187a73333b0256042f67a8f2dec3b202650b3367f6da32b671bdf1`
* Source : https://api.lengow.io/docs/ (lue le 2026-12-31)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 19 générées, 5 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `rate_limit_list` | `GET /rate-limits` | read | — | http_status |
| `account` | `session_get` | `GET /me` | read | — | http_status |
| `catalogues` | `catalogue_attribute_list` | `GET /v1.0/catalogues/{catalogue_id}/attributes` | read | page_number | http_status |
| `catalogues` | `catalogue_get` | `GET /v1.0/catalogues/{catalogue_id}` | read | — | http_status |
| `catalogues` | `catalogue_list` | `GET /v1.0/catalogues` | read | page_number | http_status |
| `catalogues` | `product_delete` | `DELETE /v1.0/catalogues/{catalogue_id}/products/{product_id_value}` | write | — | http_status |
| `catalogues` | `product_get` | `GET /v1.0/catalogues/{catalogue_id}/products/{product_id_value}` | read | — | http_status |
| `catalogues` | `product_list` | `GET /v1.0/catalogues/{catalogue_id}/products` | read | page_number | http_status |
| `catalogues` | `product_update` | `PATCH /v1.0/catalogues/{catalogue_id}/products/{product_id_value}` | write | — | http_status |
| `documents` | `document_get` | `GET /v3.0/document/{doc_id}` | read | — | http_status |
| `documents` | `feed_document_list` | `GET /v3.0/document/{feed_id}/{doc_type}/list` | read | — | http_status |
| `logistics` | `shipping_notice_create` | `POST /v3.0/logistics/feed/{feed_id}/shipping_notices/` | write | — | http_status |
| `logistics` | `shipping_notice_list` | `GET /v3.0/logistics/feed/{feed_id}/shipping_notices/` | read | next_url | http_status |
| `marketplaces` | `marketplace_list` | `GET /v3.1/marketplaces/` | read | — | http_status |
| `marketplaces` | `product_report_get` | `GET /v3.0/report/export` | read | — | http_status |
| `orders` | `order_action_create` | `POST /v3.0/orders/actions/` | write | — | http_status |
| `orders` | `order_action_list` | `GET /v3.0/orders/actions/` | read | next_url | http_status |
| `orders` | `order_list` | `GET /v3.0/orders/` | read | next_url | http_status |
| `orders` | `order_merchant_id_set` | `PATCH /v3.0/orders/moi/` | write | — | http_status |

Écrites à la main et gardées : `order_changes`, `product_upsert`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1.0/catalogues/{catalogue_id}/products` | lot dont les refus sont rendus élément par élément dans un 207 : product_delete, un produit par appel | réglages |
| `GET /v3.0/marketplaces/` | remplacée par la version 3.1, qui rend aussi les flux | réglages |
| `PATCH /v1.0/catalogues/{catalogue_id}/products` | lot dont les refus sont rendus élément par élément dans un 207 : product_update, un produit par appel | réglages |
| `POST /access/get_token` | demande du jeton : moyen d'authentification | réglages |
| `POST /v1.0/catalogues/{catalogue_id}/products` | écrite à la main (product_upsert) : un produit par appel, son refus est rendu dans un 207 | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0`).

## Points à relire

- [x] `auth` : moyens session : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai session_get ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.lengow.name, connect.lengow.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : order_action_create.currency_code : règle currency_code déduite du nom ; order_action_create.expedition_country_code : règle country_code_iso2 déduite du nom ; order_action_create.from_address_country_code : règle country_code_iso2 déduite du nom ; order_action_create.import_country : règle country_code_iso2 déduite du nom ; order_action_create.shipping_from_country : règle country_code_iso2 déduite du nom ; order_list.set_currency : règle currency_code déduite du nom ; paramètre format non repris (réglages [inputs] query_omitted)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : document_get : réponse binaire, rendue { size, content_type, content_base64 } ; product_report_get : réponse en texte (output.format)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : order_list (updated_from); order_action_list (created_from, updated_from)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : order_action_create, product_delete, shipping_notice_create
