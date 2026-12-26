# Couverture du connecteur `prestashop`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : PrestaShop Admin API (description minimale), version `9.2` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:cca46c873c88bc855e48976ac4d201604b505e212a2773efd2bda82f07049435`
* Source : https://devdocs.prestashop-project.org/9/admin-api/ (documentation publique lue le 2026-12-25 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 44 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalog` | `category_create` | `POST /admin-api/categories` | write | — | http_status |
| `catalog` | `category_get` | `GET /admin-api/categories/{categoryId}` | read | — | http_status |
| `catalog` | `category_list` | `GET /admin-api/categories` | read | offset_limit | http_status |
| `catalog` | `category_update` | `PATCH /admin-api/categories/{categoryId}` | write | — | http_status |
| `catalog` | `manufacturer_create` | `POST /admin-api/manufacturers` | write | — | http_status |
| `catalog` | `manufacturer_delete` | `DELETE /admin-api/manufacturers/{manufacturerId}` | write | — | http_status |
| `catalog` | `manufacturer_get` | `GET /admin-api/manufacturers/{manufacturerId}` | read | — | http_status |
| `catalog` | `manufacturer_list` | `GET /admin-api/manufacturers` | read | offset_limit | http_status |
| `catalog` | `manufacturer_update` | `PATCH /admin-api/manufacturers/{manufacturerId}` | write | — | http_status |
| `catalog` | `supplier_create` | `POST /admin-api/suppliers` | write | — | http_status |
| `catalog` | `supplier_delete` | `DELETE /admin-api/suppliers/{supplierId}` | write | — | http_status |
| `catalog` | `supplier_get` | `GET /admin-api/suppliers/{supplierId}` | read | — | http_status |
| `catalog` | `supplier_list` | `GET /admin-api/suppliers` | read | offset_limit | http_status |
| `catalog` | `supplier_update` | `PATCH /admin-api/suppliers/{supplierId}` | write | — | http_status |
| `customers` | `address_delete` | `DELETE /admin-api/addresses/{addressId}` | write | — | http_status |
| `customers` | `address_list` | `GET /admin-api/addresses` | read | offset_limit | http_status |
| `customers` | `customer_address_create` | `POST /admin-api/addresses/customers` | write | — | http_status |
| `customers` | `customer_address_get` | `GET /admin-api/addresses/customers/{addressId}` | read | — | http_status |
| `customers` | `customer_address_update` | `PATCH /admin-api/addresses/customers/{addressId}` | write | — | http_status |
| `customers` | `customer_cart_list` | `GET /admin-api/customers/{customerId}/carts` | read | — | http_status |
| `customers` | `customer_get` | `GET /admin-api/customers/{customerId}` | read | — | http_status |
| `customers` | `customer_group_get` | `GET /admin-api/customers/groups/{customerGroupId}` | read | — | http_status |
| `customers` | `customer_group_list` | `GET /admin-api/customers/groups` | read | offset_limit | http_status |
| `customers` | `customer_list` | `GET /admin-api/customers` | read | offset_limit | http_status |
| `customers` | `customer_order_list` | `GET /admin-api/customers/{customerId}/orders` | read | — | http_status |
| `customers` | `customer_update` | `PATCH /admin-api/customers/{customerId}` | write | — | http_status |
| `products` | `combination_get` | `GET /admin-api/products/combinations/{combinationId}` | read | — | http_status |
| `products` | `combination_list` | `GET /admin-api/products/{productId}/combinations` | read | offset_limit | http_status |
| `products` | `combination_stock_update` | `PATCH /admin-api/products/combinations/{combinationId}/stock` | write | — | http_status |
| `products` | `product_create` | `POST /admin-api/products` | write | — | http_status |
| `products` | `product_delete` | `DELETE /admin-api/products/{productId}` | write | — | http_status |
| `products` | `product_get` | `GET /admin-api/products/{productId}` | read | — | http_status |
| `products` | `product_image_list` | `GET /admin-api/products/{productId}/images` | read | — | http_status |
| `products` | `product_list` | `GET /admin-api/products` | read | offset_limit | http_status |
| `products` | `product_stock_movement_list` | `GET /admin-api/products/{productId}/stock-movements` | read | offset_limit | http_status |
| `products` | `product_stock_update` | `PATCH /admin-api/products/{productId}/stock` | write | — | http_status |
| `products` | `product_update` | `PATCH /admin-api/products/{productId}` | write | — | http_status |
| `settings` | `carrier_list` | `GET /admin-api/carriers` | read | offset_limit | http_status |
| `settings` | `country_list` | `GET /admin-api/countries` | read | offset_limit | http_status |
| `settings` | `order_return_get` | `GET /admin-api/order-returns/{orderReturnId}` | read | — | http_status |
| `settings` | `order_return_update` | `PATCH /admin-api/order-returns/{orderReturnId}` | write | — | http_status |
| `settings` | `order_state_get` | `GET /admin-api/order-states/{orderStateId}` | read | — | http_status |
| `settings` | `tax_list` | `GET /admin-api/taxes` | read | offset_limit | http_status |
| `settings` | `tax_rules_group_list` | `GET /admin-api/tax-rules-groups` | read | offset_limit | http_status |

Écrites à la main et gardées : `client_whoami`, `webservice_access_get`, `webservice_record_list`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `9.2`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials, basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai client_whoami ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.prestashop.name, connect.prestashop.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; carrier_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; category_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; combination_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; country_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; customer_group_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; customer_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; manufacturer_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; product_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; product_stock_movement_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; supplier_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; tax_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; tax_rules_group_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings)
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : address_delete, combination_stock_update, customer_update, manufacturer_delete, order_return_update, product_delete, product_stock_update, product_update, supplier_delete
