# Couverture du connecteur `hubrise`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : HubRise API, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:2964462d31fe53beb3b93d2a4bf554c758c594a18781b7e14893de5f73c66c8f`
* Source : https://www.hubrise.com/developers/api/general-concepts (pages lues le 2026-12-31 ; description composée depuis les tables et les exemples)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 60 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalogs` | `catalog_create` | `POST /location/catalogs` | write | — | json_pointer |
| `catalogs` | `catalog_delete` | `DELETE /catalogs/{catalog_id}` | write | — | json_pointer |
| `catalogs` | `catalog_get` | `GET /catalogs/{catalog_id}` | read | — | json_pointer |
| `catalogs` | `catalog_list` | `GET /location/catalogs` | read | — | json_pointer |
| `catalogs` | `catalog_replace` | `PUT /catalogs/{catalog_id}` | write | — | json_pointer |
| `catalogs` | `category_get` | `GET /catalogs/{catalog_id}/categories/{category_id}` | read | — | json_pointer |
| `catalogs` | `category_list` | `GET /catalogs/{catalog_id}/categories` | read | cursor_param | json_pointer |
| `catalogs` | `charge_get` | `GET /catalogs/{catalog_id}/charges/{charge_id}` | read | — | json_pointer |
| `catalogs` | `charge_list` | `GET /catalogs/{catalog_id}/charges` | read | cursor_param | json_pointer |
| `catalogs` | `deal_get` | `GET /catalogs/{catalog_id}/deals/{deal_id}` | read | — | json_pointer |
| `catalogs` | `deal_list` | `GET /catalogs/{catalog_id}/deals` | read | cursor_param | json_pointer |
| `catalogs` | `discount_get` | `GET /catalogs/{catalog_id}/discounts/{discount_id}` | read | — | json_pointer |
| `catalogs` | `discount_list` | `GET /catalogs/{catalog_id}/discounts` | read | cursor_param | json_pointer |
| `catalogs` | `image_get` | `GET /catalogs/{catalog_id}/images/{image_id}` | read | — | json_pointer |
| `catalogs` | `image_list` | `GET /catalogs/{catalog_id}/images` | read | — | json_pointer |
| `catalogs` | `option_get` | `GET /catalogs/{catalog_id}/option_lists/{option_list_id}/options/{option_id}` | read | — | json_pointer |
| `catalogs` | `option_list_get` | `GET /catalogs/{catalog_id}/option_lists/{option_list_id}` | read | — | json_pointer |
| `catalogs` | `option_list_list` | `GET /catalogs/{catalog_id}/option_lists` | read | cursor_param | json_pointer |
| `catalogs` | `option_search` | `GET /catalogs/{catalog_id}/option_lists/{option_list_id}/options` | read | cursor_param | json_pointer |
| `catalogs` | `product_get` | `GET /catalogs/{catalog_id}/products/{product_id}` | read | — | json_pointer |
| `catalogs` | `product_list` | `GET /catalogs/{catalog_id}/products` | read | cursor_param | json_pointer |
| `catalogs` | `sku_get` | `GET /catalogs/{catalog_id}/products/{product_id}/skus/{sku_id}` | read | — | json_pointer |
| `catalogs` | `sku_list` | `GET /catalogs/{catalog_id}/products/{product_id}/skus` | read | cursor_param | json_pointer |
| `customers` | `customer_anonymise` | `POST /customer_lists/{customer_list_id}/customers/{customer_id}/anonymise` | write | — | json_pointer |
| `customers` | `customer_create` | `POST /customer_lists/{customer_list_id}/customers` | write | — | json_pointer |
| `customers` | `customer_get` | `GET /customer_lists/{customer_list_id}/customers/{customer_id}` | read | — | json_pointer |
| `customers` | `customer_list_create` | `POST /location/customer_lists` | write | — | json_pointer |
| `customers` | `customer_list_delete` | `DELETE /customer_lists/{customer_list_id}` | write | — | json_pointer |
| `customers` | `customer_list_get` | `GET /customer_lists/{customer_list_id}` | read | — | json_pointer |
| `customers` | `customer_list_list` | `GET /location/customer_lists` | read | cursor_param | json_pointer |
| `customers` | `customer_list_update` | `PATCH /customer_lists/{customer_list_id}` | write | — | json_pointer |
| `customers` | `customer_search` | `GET /customer_lists/{customer_list_id}/customers` | read | cursor_param | json_pointer |
| `customers` | `customer_update` | `PATCH /customer_lists/{customer_list_id}/customers/{customer_id}` | write | — | json_pointer |
| `customers` | `loyalty_card_create` | `POST /customer_lists/{customer_list_id}/loyalty_cards` | write | — | json_pointer |
| `customers` | `loyalty_card_get` | `GET /customer_lists/{customer_list_id}/loyalty_cards/{loyalty_card_id}` | read | — | json_pointer |
| `customers` | `loyalty_card_list` | `GET /customer_lists/{customer_list_id}/loyalty_cards` | read | cursor_param | json_pointer |
| `customers` | `loyalty_card_update` | `PATCH /customer_lists/{customer_list_id}/loyalty_cards/{loyalty_card_id}` | write | — | json_pointer |
| `customers` | `loyalty_operation_create` | `POST /customer_lists/{customer_list_id}/loyalty_cards/{loyalty_card_id}/operations` | write | — | json_pointer |
| `customers` | `loyalty_operation_get` | `GET /customer_lists/{customer_list_id}/loyalty_cards/{loyalty_card_id}/operations/{operation_id}` | read | — | json_pointer |
| `customers` | `loyalty_operation_list` | `GET /customer_lists/{customer_list_id}/loyalty_cards/{loyalty_card_id}/operations` | read | cursor_param | json_pointer |
| `deliveries` | `delivery_create` | `POST /location/orders/{order_id}/delivery` | write | — | json_pointer |
| `deliveries` | `delivery_get` | `GET /location/orders/{order_id}/delivery` | read | — | json_pointer |
| `deliveries` | `delivery_quote_accept` | `POST /location/orders/{order_id}/delivery_quotes/{delivery_quote_id}/accept` | write | — | json_pointer |
| `deliveries` | `delivery_quote_create` | `POST /location/orders/{order_id}/delivery_quotes` | write | — | json_pointer |
| `deliveries` | `delivery_quote_get` | `GET /location/orders/{order_id}/delivery_quotes/{delivery_quote_id}` | read | — | json_pointer |
| `deliveries` | `delivery_quote_list` | `GET /location/orders/{order_id}/delivery_quotes` | read | — | json_pointer |
| `deliveries` | `delivery_update` | `PATCH /location/orders/{order_id}/delivery` | write | — | json_pointer |
| `inventory` | `catalog_inventory_get` | `GET /catalogs/{catalog_id}/location/inventory` | read | — | json_pointer |
| `inventory` | `catalog_inventory_replace` | `PUT /catalogs/{catalog_id}/location/inventory` | write | — | json_pointer |
| `inventory` | `catalog_inventory_update` | `PATCH /catalogs/{catalog_id}/location/inventory` | write | — | json_pointer |
| `inventory` | `inventory_get` | `GET /location/inventory` | read | — | json_pointer |
| `inventory` | `inventory_replace` | `PUT /location/inventory` | write | — | json_pointer |
| `inventory` | `inventory_update` | `PATCH /location/inventory` | write | — | json_pointer |
| `location` | `location_get` | `GET /location` | read | — | json_pointer |
| `location` | `location_update` | `PATCH /location` | write | — | json_pointer |
| `location` | `user_get` | `GET /user` | read | — | json_pointer |
| `orders` | `order_create` | `POST /location/orders` | write | — | json_pointer |
| `orders` | `order_get` | `GET /location/orders/{order_id}` | read | — | json_pointer |
| `orders` | `order_list` | `GET /location/orders` | read | cursor_param | json_pointer |
| `orders` | `order_update` | `PATCH /location/orders/{order_id}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`, `order_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /catalogs/{catalog_id}/images/{image_id}/data` | image rendue en octets bruts | réglages |
| `POST /catalogs/{catalog_id}/images` | image envoyée en octets bruts : à charger dans HubRise | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1`) : ajouts ou modifications compatibles.
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `i18n` : clés lyxal_i18n connect.hubrise.name, connect.hubrise.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : catalog_create.data.deals[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; catalog_create.data.option_lists[].options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_create.data.products[].nutrition : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; catalog_create.data.products[].skus[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_replace.data.deals[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; catalog_replace.data.option_lists[].options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; catalog_replace.data.products[].nutrition : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; catalog_replace.data.products[].skus[] : objet de plus de 4 niveaux, taille sérialisée bornée ; customer_create.country : règle country_code_iso2 déduite du nom ; customer_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; customer_create.phone : règle phone déduite du nom ; customer_search.phone : règle phone déduite du nom ; customer_update.country : règle country_code_iso2 déduite du nom ; customer_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; customer_update.phone : règle phone déduite du nom ; delivery_create.driver_phone : règle phone déduite du nom ; delivery_update.driver_phone : règle phone déduite du nom ; location_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; location_update.opening_hours : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_create.customer.country : règle country_code_iso2 déduite du nom ; order_create.customer.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_create.customer.phone : règle phone déduite du nom ; order_create.deals : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_create.payments[].info : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_update.customer.country : règle country_code_iso2 déduite du nom ; order_update.customer.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_update.customer.phone : règle phone déduite du nom ; order_update.deals : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_update.payments[].info : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 4 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : catalog_delete, customer_anonymise, customer_list_delete, delivery_quote_accept ; user_get : réponse entière (email, first_name, id, last_name, timezone à côté de locales)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : driver_phone_access_code (6), phone_access_code (6)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : catalog_delete, catalog_inventory_replace, catalog_inventory_update, catalog_replace, customer_anonymise, customer_list_delete, delivery_quote_accept, inventory_replace, inventory_update, location_update, loyalty_operation_create, order_create, order_update
